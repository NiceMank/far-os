#!/usr/bin/env bash
set -euo pipefail

# Lance une image ISO Far OS dans QEMU en mode UEFI (avec KVM si disponible).

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "${SCRIPT_DIR}/.." && pwd)"
OUT_DIR="${FAR_OUT_DIR:-${ROOT_DIR}/out}"

RAM_MB="${FAR_QEMU_RAM:-2048}"
CPUS="${FAR_QEMU_CPUS:-2}"
XRES="${FAR_QEMU_XRES:-1440}"
YRES="${FAR_QEMU_YRES:-900}"
DISPLAY_BACKEND="${FAR_QEMU_DISPLAY:-gtk,zoom-to-fit=off}"

if ! command -v qemu-system-x86_64 >/dev/null 2>&1; then
    echo "Erreur : qemu-system-x86_64 introuvable dans PATH." >&2
    exit 1
fi

ISO_PATH="${1:-}"
if [[ -z "${ISO_PATH}" ]]; then
    shopt -s nullglob
    candidates=("${OUT_DIR}"/faros-*.iso)
    shopt -u nullglob
    if [[ ${#candidates[@]} -eq 0 ]]; then
        echo "Erreur : aucune ISO fournie et aucun fichier ${OUT_DIR}/faros-*.iso trouvé." >&2
        echo "Usage : ./scripts/run-qemu.sh chemin/vers/faros.iso" >&2
        exit 1
    fi
    ISO_PATH="${candidates[-1]}"
fi

if [[ ! -f "${ISO_PATH}" ]]; then
    echo "Erreur : image ISO introuvable : ${ISO_PATH}" >&2
    exit 1
fi

find_ovmf() {
    local pair
    for pair in \
        "/usr/share/edk2/x64/OVMF_CODE.4m.fd:/usr/share/edk2/x64/OVMF_VARS.4m.fd" \
        "/usr/share/edk2/x64/OVMF_CODE.fd:/usr/share/edk2/x64/OVMF_VARS.fd" \
        "/usr/share/OVMF/OVMF_CODE_4M.fd:/usr/share/OVMF/OVMF_VARS_4M.fd" \
        "/usr/share/OVMF/OVMF_CODE.fd:/usr/share/OVMF/OVMF_VARS.fd" \
        "/usr/share/ovmf/OVMF.fd:"
    do
        local code="${pair%%:*}"
        local vars="${pair#*:}"
        if [[ -r "${code}" ]] && { [[ -z "${vars}" ]] || [[ -r "${vars}" ]]; }; then
            echo "${code}:${vars}"
            return 0
        fi
    done
    return 1
}

if ! OVMF_PAIR="$(find_ovmf)"; then
    echo "Erreur : firmware UEFI OVMF introuvable sur ce système." >&2
    exit 1
fi

OVMF_CODE="${OVMF_PAIR%%:*}"
OVMF_VARS_SRC="${OVMF_PAIR#*:}"
TMP_VARS=""

cleanup() {
    if [[ -n "${TMP_VARS}" ]] && [[ -f "${TMP_VARS}" ]]; then
        rm -f "${TMP_VARS}"
    fi
}
trap cleanup EXIT

QEMU_ARGS=(
    -machine "q35"
    -m "${RAM_MB}"
    -smp "${CPUS}"
    -boot "order=d"
    -cdrom "${ISO_PATH}"
    -device "virtio-vga,xres=${XRES},yres=${YRES}"
    -device "qemu-xhci"
    -device "usb-tablet"
    -nic "user,model=virtio-net-pci"
    -serial "stdio"
)

if [[ -r /dev/kvm ]] && [[ -w /dev/kvm ]]; then
    echo "Accélération KVM activée (/dev/kvm)."
    QEMU_ARGS+=(-enable-kvm -cpu host)
else
    echo "KVM indisponible : repli en émulation logicielle TCG."
    QEMU_ARGS+=(-accel tcg -cpu qemu64)
fi

if [[ -n "${OVMF_VARS_SRC}" ]]; then
    TMP_VARS="$(mktemp --tmpdir faros-ovmf-vars.XXXXXX.fd)"
    cp "${OVMF_VARS_SRC}" "${TMP_VARS}"
    QEMU_ARGS+=(
        -drive "if=pflash,format=raw,readonly=on,file=${OVMF_CODE}"
        -drive "if=pflash,format=raw,file=${TMP_VARS}"
    )
else
    QEMU_ARGS+=(-bios "${OVMF_CODE}")
fi

if [[ -n "${DISPLAY:-}" ]] || [[ -n "${WAYLAND_DISPLAY:-}" ]]; then
    QEMU_ARGS+=(-display "${DISPLAY_BACKEND}")
else
    echo "Aucun serveur d'affichage détecté : sortie curses/nographic."
    QEMU_ARGS+=(-nographic)
fi

echo "Démarrage UEFI de : ${ISO_PATH}"
exec qemu-system-x86_64 "${QEMU_ARGS[@]}"

#!/usr/bin/env bash
set -euo pipefail

# Construit l'image ISO de Far OS dans un conteneur Arch Linux via Docker ou Podman.
# Synchronise shell/ et branding/plymouth-theme/, compile bridge/ (far-bridge) en release,
# puis exécute mkarchiso.

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "${SCRIPT_DIR}/.." && pwd)"
PROFILE_DIR="${ROOT_DIR}/iso"
SHELL_DIR="${ROOT_DIR}/shell"
BRIDGE_DIR="${ROOT_DIR}/bridge"
PLYMOUTH_SRC="${ROOT_DIR}/branding/plymouth-theme"
WORK_DIR="${FAR_WORK_DIR:-${ROOT_DIR}/work}"
OUT_DIR="${FAR_OUT_DIR:-${ROOT_DIR}/out}"
ARCH_IMAGE="${FAR_ARCH_IMAGE:-archlinux:latest}"
KEEP_WORK=0

usage() {
    cat <<'EOF'
Usage: ./scripts/build-iso.sh [--keep-work] [--work-dir DIR] [--out-dir DIR]

Construit l'image ISO Far OS avec mkarchiso dans un conteneur archlinux.
Variables d'environnement optionnelles :
  FAR_CONTAINER_ENGINE   Forcer "docker" ou "podman"
  FAR_ARCH_IMAGE         Image de base (défaut : archlinux:latest)
  FAR_WORK_DIR           Répertoire de travail temporaire (défaut : ./work)
  FAR_OUT_DIR            Répertoire de sortie de l'ISO (défaut : ./out)
EOF
}

while [[ $# -gt 0 ]]; do
    case "$1" in
        --keep-work)
            KEEP_WORK=1
            shift
            ;;
        --work-dir)
            WORK_DIR="$2"
            shift 2
            ;;
        --out-dir)
            OUT_DIR="$2"
            shift 2
            ;;
        -h|--help)
            usage
            exit 0
            ;;
        *)
            echo "Option inconnue : $1" >&2
            usage >&2
            exit 2
            ;;
    esac
done

detect_engine() {
    if [[ -n "${FAR_CONTAINER_ENGINE:-}" ]]; then
        echo "${FAR_CONTAINER_ENGINE}"
        return 0
    fi
    if command -v docker >/dev/null 2>&1 && docker info >/dev/null 2>&1; then
        echo "docker"
        return 0
    fi
    if command -v podman >/dev/null 2>&1 && podman info >/dev/null 2>&1; then
        echo "podman"
        return 0
    fi
    return 1
}

if ! ENGINE="$(detect_engine)"; then
    echo "Erreur : aucun moteur de conteneur fonctionnel (docker ou podman) détecté." >&2
    echo "Installez et démarrez Docker ou Podman avant d'exécuter ce script." >&2
    exit 1
fi

if [[ ! -f "${SHELL_DIR}/index.html" ]]; then
    echo "Erreur : ${SHELL_DIR}/index.html est introuvable." >&2
    exit 1
fi

if [[ ! -f "${BRIDGE_DIR}/Cargo.toml" ]]; then
    echo "Erreur : ${BRIDGE_DIR}/Cargo.toml est introuvable." >&2
    exit 1
fi

cleanup() {
    if [[ "${KEEP_WORK}" -eq 0 ]] && [[ -d "${WORK_DIR}" ]]; then
        echo "Nettoyage du répertoire de travail temporaire : ${WORK_DIR}"
        rm -rf "${WORK_DIR}" 2>/dev/null || \
            "${ENGINE}" run --rm -v "${WORK_DIR}:/work" "${ARCH_IMAGE}" rm -rf /work/* 2>/dev/null || true
    fi
}
trap cleanup EXIT

echo "Synchronisation de shell/ et du thème Plymouth vers iso/airootfs/..."
mkdir -p "${PROFILE_DIR}/airootfs/usr/share/far-shell" "${PROFILE_DIR}/airootfs/usr/share/plymouth/themes/faros"
rm -rf "${PROFILE_DIR}/airootfs/usr/share/far-shell"/* "${PROFILE_DIR}/airootfs/usr/share/plymouth/themes/faros"/*
cp -a "${SHELL_DIR}/." "${PROFILE_DIR}/airootfs/usr/share/far-shell/"
cp -a "${PLYMOUTH_SRC}/." "${PROFILE_DIR}/airootfs/usr/share/plymouth/themes/faros/"

mkdir -p "${WORK_DIR}" "${OUT_DIR}"

echo "Compilation de far-bridge et construction ISO avec ${ENGINE} (${ARCH_IMAGE})..."
"${ENGINE}" run --rm --privileged \
    -v "${PROFILE_DIR}:/profile:ro" \
    -v "${BRIDGE_DIR}:/bridge:ro" \
    -v "${WORK_DIR}:/work" \
    -v "${OUT_DIR}:/out" \
    "${ARCH_IMAGE}" \
    bash -euxo pipefail -c '
        pacman-key --init
        pacman -Syu --noconfirm --needed archiso rust

        rm -rf /tmp/bridge-src /tmp/bridge-target /tmp/far-profile
        cp -a /bridge /tmp/bridge-src
        cargo test --manifest-path /tmp/bridge-src/Cargo.toml --offline --target-dir /tmp/bridge-target
        cargo build --release --manifest-path /tmp/bridge-src/Cargo.toml --offline --target-dir /tmp/bridge-target

        cp -a /profile /tmp/far-profile
        install -Dm755 /tmp/bridge-target/release/far-bridge /tmp/far-profile/airootfs/usr/local/bin/far-bridge
        mkarchiso -v -w /work -o /out /tmp/far-profile
        rm -rf /tmp/far-profile /tmp/bridge-src /tmp/bridge-target
    '

echo "Construction terminée. Images générées dans : ${OUT_DIR}"
ls -lh "${OUT_DIR}"/faros-*.iso

#!/usr/bin/env bash
set -euo pipefail

# Convertit le logo SVG de Far OS en PNG et génère les ressources visuelles GRUB et Plymouth.

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "${SCRIPT_DIR}/.." && pwd)"
LOGO_SVG="${ROOT_DIR}/branding/logo/faros-logo.svg"
LOGO_OUT="${ROOT_DIR}/branding/logo/rendered"
GRUB_DIR="${ROOT_DIR}/branding/grub-theme"
PLYMOUTH_DIR="${ROOT_DIR}/branding/plymouth-theme"

if [[ ! -f "${LOGO_SVG}" ]]; then
    echo "Erreur : fichier source SVG introuvable : ${LOGO_SVG}" >&2
    exit 1
fi

detect_renderer() {
    if command -v rsvg-convert >/dev/null 2>&1; then
        echo "rsvg-convert"
    elif command -v magick >/dev/null 2>&1; then
        echo "magick"
    elif command -v convert >/dev/null 2>&1; then
        echo "convert"
    elif command -v inkscape >/dev/null 2>&1; then
        echo "inkscape"
    else
        return 1
    fi
}

if ! RENDERER="$(detect_renderer)"; then
    echo "Erreur : aucun outil de rastérisation SVG trouvé (rsvg-convert, magick, convert ou inkscape)." >&2
    exit 1
fi

render_svg_png() {
    local size="$1"
    local dest="$2"
    case "${RENDERER}" in
        rsvg-convert)
            rsvg-convert -w "${size}" -h "${size}" "${LOGO_SVG}" -o "${dest}"
            ;;
        magick)
            magick -background none -density 384 "${LOGO_SVG}" -resize "${size}x${size}" "${dest}"
            ;;
        convert)
            convert -background none -density 384 "${LOGO_SVG}" -resize "${size}x${size}" "${dest}"
            ;;
        inkscape)
            inkscape "${LOGO_SVG}" --export-type=png --export-filename="${dest}" -w "${size}" -h "${size}" >/dev/null 2>&1
            ;;
    esac
}

mkdir -p "${LOGO_OUT}" "${GRUB_DIR}" "${PLYMOUTH_DIR}"

echo "Outil utilisé : ${RENDERER}"
for size in 64 128 256 512; do
    render_svg_png "${size}" "${LOGO_OUT}/faros-logo-${size}.png"
done

# Ressources Plymouth (logo centré + piste/barre de progression)
cp -f "${LOGO_OUT}/faros-logo-128.png" "${PLYMOUTH_DIR}/logo.png"

IM_CMD=""
if command -v magick >/dev/null 2>&1; then
    IM_CMD="magick"
elif command -v convert >/dev/null 2>&1; then
    IM_CMD="convert"
fi

if [[ -n "${IM_CMD}" ]]; then
    "${IM_CMD}" -size 1920x1080 "xc:#0a121a" "${LOGO_OUT}/faros-logo-128.png" \
        -gravity North -geometry +0+110 -composite "${GRUB_DIR}/background.png"
    "${IM_CMD}" -size 260x6 "xc:#152433" "${PLYMOUTH_DIR}/bar_track.png"
    "${IM_CMD}" -size 260x6 "xc:#f0b429" "${PLYMOUTH_DIR}/bar_fill.png"
fi

echo "Rendus PNG générés dans :"
ls -lh "${LOGO_OUT}"/*.png "${PLYMOUTH_DIR}"/*.png
[[ -f "${GRUB_DIR}/background.png" ]] && ls -lh "${GRUB_DIR}/background.png"

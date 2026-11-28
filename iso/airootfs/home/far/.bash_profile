# Démarre automatiquement la session graphique Wayland sur tty1 après autologin.
if [ -z "${WAYLAND_DISPLAY:-}" ] && [ -z "${DISPLAY:-}" ] && [ "$(tty)" = "/dev/tty1" ]; then
    exec /usr/local/bin/far-session
fi

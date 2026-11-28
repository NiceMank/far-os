# Pont système Rust (`bridge/` -> `far-bridge`)

Service local écrit en Rust pur (bibliothèque standard uniquement, aucune dépendance externe) qui relie le shell web (`shell/index.html`) aux composants Linux réels.

## Compilation et tests

```bash
cd bridge
cargo test
cargo build --release --offline
```

## Points de terminaison exposés (`127.0.0.1:47890`)

- `GET /health` : état du service.
- `GET /` : sert `shell/index.html` avec injection du jeton de session `FAR_BRIDGE_TOKEN`.
- Routes authentifiées (`Authorization: Bearer <jeton>`) :
  - `GET /api/system/info` : noyau, architecture, CPU, RAM, utilisateur et session Wayland réels.
  - `POST /api/power/poweroff` et `POST /api/power/reboot` : arrêt et redémarrage via `systemctl`.
  - `GET /api/display/outputs` et `POST /api/display/mode` : lecture et modification de résolution / échelle via `wlr-randr`.
  - `GET /api/audio/status` et `POST /api/audio/volume` : volume et sourdine PipeWire via `wpctl`.
  - `GET /api/network/status` et `POST /api/network/wifi` : état et bascule Wi-Fi via `nmcli`.
  - `GET /api/session/lock-status`, `POST /api/session/set-password`, `POST /api/session/verify-password` : gestion optionnelle d'un mot de passe de verrouillage de session (empreinte SHA-256 salée dans `XDG_RUNTIME_DIR`).

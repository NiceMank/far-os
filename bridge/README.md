# Pont système Rust (`bridge/`)

Ce répertoire est réservé au futur service local `far-bridge` écrit en Rust.

## Responsabilités prévues

- Exposer un canal local sécurisé (socket Unix / WebSocket local) consommé par `shell/`.
- Interroger et piloter `NetworkManager` (via D-Bus), `PipeWire`/`wpctl`, `UPower` et `systemd-timedated`.
- Fournir un accès contrôlé au système de fichiers utilisateur réel pour remplacer progressivement le VFS en mémoire/localStorage du prototype.

# Architecture de Far OS

Ce document rassemble les choix techniques retenus pour le système de base de Far OS, la trajectoire d'évolution prévue et le bilan strict des éléments vérifiés ou non vérifiés à ce stade.

## 1. Pile graphique : Wayland + Cage + Shell Web

- **Compositeur** : `cage` (paquet Arch `extra/cage`). C'est un compositeur Wayland fondé sur `wlroots` conçu pour exécuter une unique application plein écran sans gestionnaire de fenêtres externe.
- **Moteur d'affichage** : `chromium` (paquet Arch `extra/chromium`) lancé avec `--ozone-platform=wayland --kiosk` pointant vers `/usr/share/far-shell/index.html`.
- **Justification** :
  - Évite Xorg et tout environnement de bureau intermédiaire.
  - Permet d'itérer directement sur `shell/index.html` tout en conservant le gestionnaire de fenêtres simulé et les applications intégrées.
  - Le script `/usr/local/bin/far-session` sert de point d'entrée unique : il lit éventuellement un fichier de configuration/variables d'environnement afin de pouvoir remplacer ultérieurement `chromium` par un autre moteur (WebKitGTK, Tauri, Electron minimal ou binaire natif) sans modifier la session systemd.

## 2. Session automatique de démonstration (`tty1`)

- **Utilisateur live** : `far` (UID `1000`, membre de `wheel`, `video`, `audio`, `input`, sans mot de passe dans `iso/airootfs/etc/shadow`).
- **Avertissement de sécurité** : cet utilisateur sans mot de passe et l'autologin `agetty --autologin far` dans `iso/airootfs/etc/systemd/system/getty@tty1.service.d/autologin.conf` sont **strictement réservés à l'image live de démonstration**. Aucun secret réel n'est présent dans le dépôt. Un futur gestionnaire de connexion ou écran de verrouillage connecté à PAM devra remplacer ce mécanisme avant toute utilisation sur poste installé.
- **Chaîne de démarrage** :
  1. `systemd` démarre `getty@tty1.service` avec le drop-in `autologin.conf` pour `far`.
  2. Le profil shell de `far` (`/home/far/.bash_profile`) vérifie qu'il s'agit bien de `tty1` et qu'aucun `DISPLAY`/`WAYLAND_DISPLAY` n'est actif, puis exécute `/usr/local/bin/far-session` via `exec`.
  3. `/usr/local/bin/far-session` configure les variables Wayland (`XDG_SESSION_TYPE=wayland`, répertoire d'exécution `/run/user/...`) et lance `cage -- chromium ... file:///usr/share/far-shell/index.html`.

## 3. Profil archiso (`iso/`)

- Dérivé du profil officiel `releng` d'Arch Linux (`configs/releng` dans `archlinux/archiso`).
- **Démarrage supporté** (`bootmodes` dans `iso/profiledef.sh`) :
  - `bios.syslinux` (BIOS hérité via Syslinux)
  - `uefi.systemd-boot` (UEFI via `systemd-boot`)
  - Les répertoires `iso/grub/`, `iso/syslinux/` et `iso/efiboot/` suivent la structure du profil `releng`.
- **Réseau et audio** :
  - `networkmanager` remplace la pile par défaut `systemd-networkd` + `iwd` activée dans `releng` (pour offrir une gestion unifiée Wi-Fi/Ethernet prévue pour le futur pont système).
  - `pipewire` et `wireplumber` fournissent la couche audio/vidéo moderne.
- **Pilotes graphiques** :
  - `mesa` pour l'accélération OpenGL (QEMU virtio-gpu / llvmpipe, Intel, AMD).
  - `vulkan-intel` et `vulkan-radeon` commentés en option selon la cible matérielle souhaitée.

## 4. Trajectoire par étapes

1. **Étape 1 (présent dépôt)** : ISO live bootable sous QEMU affichant `shell/index.html` plein écran dans `cage`.
2. **Étape 2 — Pont système Rust (`bridge/`)** : démon local exposant une API (socket Unix ou WebSocket local authentifié par session) pour relier le shell web à `NetworkManager` (D-Bus), `PipeWire`/`wpctl`, `UPower` (batterie), `timedatectl` et à la persistance réelle des fichiers utilisateur.
3. **Étape 3 — Empaquetage Arch (`packages/`)** : création des `PKGBUILD` pour `far-branding`, `far-shell` et `far-bridge` afin d'installer les composants proprement par paquets plutôt que par copie brute dans `airootfs/`.
4. **Étape 4 — Habillage démarrage (`branding/`)** : intégration complète du thème GRUB et de l'animation Plymouth (hook `plymouth` dans `mkinitcpio` + `quiet splash`).
5. **Étape 5 — Installateur (`installer/`)** : configuration Calamares pour l'installation sur disque avec création d'utilisateur réel et mot de passe chiffré.

## 5. État de vérification (ce qui est vérifié vs non vérifié)

### Vérifié directement

- Structure et options du profil officiel `archiso` `releng` récupérées depuis `gitlab.archlinux.org/archlinux/archiso` (`configs/releng/profiledef.sh`, `packages.x86_64`, `pacman.conf`, `grub/`, `syslinux/`, `efiboot/`).
- Existence dans les dépôts Arch officiels (`archlinux.org/packages/.../json/` et recherche `archlinux.org/packages`) des paquets ajoutés : `cage`, `chromium`, `networkmanager`, `pipewire`, `wireplumber`, `mesa`, `noto-fonts`, `ttf-jetbrains-mono`, `ttf-liberation`, `noto-fonts-emoji`, `vulkan-intel`, `vulkan-radeon`, `seatd`, `polkit`.
- Conversion SVG vers PNG via `/usr/bin/magick` dans `scripts/render-branding.sh` (testée localement sur l'hôte).
- Syntaxe POSIX/Bash (`bash -n`) de tous les scripts `.sh` et de `iso/profiledef.sh`.

### Non vérifié localement (à marquer comme à valider en conteneur Arch)

- **Construction de l'ISO via `mkarchiso`** : non exécutée sur la machine courante (hôte Linux sans Docker, sans Podman et sans paquet `archiso`).
- **Démarrage réel de l'ISO dans QEMU (`scripts/run-qemu.sh`)** : non exécuté faute d'image `.iso` générée.
- **Vérification via `pacman -Si` en conteneur Arch** : les paquets ont été vérifiés via l'API web `archlinux.org`, pas via un `pacman -Si` dans un conteneur `archlinux:latest`.
- **Dépendances runtime de `cage` + `chromium` en session live sans Xwayland ni `dbus` explicite** : à tester au premier boot QEMU (en particulier le comportement du drapeau `--ozone-platform=wayland`, la présence du curseur sous QEMU virtio/stdvga avec `WLR_NO_HARDWARE_CURSORS`, et la nécessité éventuelle d'`egl-wayland` ou `xorg-xwayland` selon le GPU).
- **Workflow GitHub Actions (`.github/workflows/build-iso.yml`)** : non exécuté sur GitHub ; syntaxe YAML et contraintes d'espace disque des runners documentées à valider lors d'un push.
- **Thèmes GRUB et Plymouth (`branding/grub-theme/`, `branding/plymouth-theme/`)** : fournis sous forme de squelettes documentés ; non testés dans un véritable cycle de démarrage GRUB/initramfs.
- **`shellcheck`** : binaire non installé sur l'hôte (seul `bash -n` a été exécuté).

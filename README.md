# Far OS

Far OS est une distribution Linux expérimentale basée sur Arch Linux dont l'environnement graphique repose sur le compositeur Wayland en mode kiosque `cage` exécutant directement l'interface web sur mesure de Far OS en plein écran.

## Objectif du projet

- Boot minimaliste sur matériel x86_64 (UEFI et BIOS) et en machine virtuelle QEMU.
- Ouverture automatique de la session live de démonstration (`far`) sur `tty1` via `systemd` sans serveur X complet ni environnement de bureau traditionnel.
- Exécution plein écran du shell web (`shell/index.html`) via `cage` et un navigateur compatible Wayland (`chromium`).
- Évolution prévue vers un pont système en Rust (`bridge/`), des paquets Arch dédiés (`packages/`), une identité visuelle GRUB/Plymouth complète (`branding/`) et un installateur Calamares (`installer/`).

## État d'avancement

- Prototype d'interface (`prototype/far_os_1_0_harmattan.html`) : figé comme référence visuelle et fonctionnelle.
- Squelette du dépôt et documentation (`docs/`) : créés.
- Profil `archiso` (`iso/`) basé sur `releng` : configuré pour un utilisateur live de démonstration `far`, locale `fr_FR.UTF-8`, clavier `fr` et lancement de `/usr/local/bin/far-session`.
- Scripts de construction et de test (`scripts/build-iso.sh`, `scripts/run-qemu.sh`, `.github/workflows/build-iso.yml`) : prêts, mais **non exécutés localement** sur cette machine (Docker, Podman et `mkarchiso` absents de l'hôte).
- Habillage (`branding/`) : logo SVG créé et rendu PNG vérifié via ImageMagick (`magick`), squelettes GRUB et Plymouth documentés.

### Ce qui reste à finaliser pour l'habillage et la suite

- Finaliser les images PNG haute et basse résolution pour `branding/grub-theme/` et intégrer le thème dans `iso/grub/grub.cfg` ainsi que dans `iso/airootfs/`.
- Intégrer le module Plymouth (`branding/plymouth-theme/`) dans `packages.x86_64` (`plymouth`), dans les hooks `mkinitcpio` (`iso/airootfs/etc/mkinitcpio.conf.d/archiso.conf`) et dans les paramètres noyau (`quiet splash`).
- Remplacer l'utilisateur live sans mot de passe par un vrai écran de connexion / gestionnaire de session lors du passage à un système installable.
- Développer le pont Rust (`bridge/`) pour relier le shell web aux interfaces système réelles (NetworkManager, PipeWire, batterie, horloge).

## Arborescence

```text
far-os/
├── README.md
├── docs/
│   ├── architecture.md          # Décisions : cage, pont Rust, étapes, éléments non vérifiés
│   └── design-system.md         # Tokens extraits de far_os_1_0_harmattan.html
├── prototype/
│   └── far_os_1_0_harmattan.html # Référence visuelle figée (ne pas modifier)
├── shell/
│   └── index.html               # Copie de travail du shell web
├── bridge/                      # Futur service Rust (système)
├── branding/
│   ├── logo/                    # Logo vectoriel SVG et rendus PNG
│   ├── grub-theme/              # Squelette theme.txt GRUB
│   ├── plymouth-theme/          # Squelette Plymouth (logo + barre simple)
│   └── wallpapers/              # Emplacement réservé aux fonds d'écran
├── packages/                    # Emplacement réservé aux PKGBUILD (far-branding, far-shell, far-bridge)
├── installer/                   # Emplacement réservé à la configuration Calamares
├── iso/                         # Profil archiso dérivé de releng
├── scripts/
│   ├── build-iso.sh             # Construction ISO dans un conteneur archlinux
│   ├── run-qemu.sh              # Lancement UEFI de l'ISO dans QEMU
│   └── render-branding.sh       # Génération PNG depuis branding/logo/*.svg
└── .github/workflows/
    └── build-iso.yml            # Workflow GitHub Actions pour construire l'ISO
```

## Prérequis pour construire et tester

### Sur la machine de construction (build ISO)

- **Docker** (démon actif et utilisateur autorisé) ou **Podman** en mode rootless/rootful avec support du mode `--privileged` (requis par `mkarchiso` pour les montages `squashfs` / `chroot` / images loopback).
- Environ **15 Go d'espace disque libre** dans le répertoire de travail temporaire et de sortie.
- Connexion réseau vers les miroirs Arch Linux pour le téléchargement des paquets.

### Sur la machine de test (QEMU)

- `qemu-system-x86_64`
- Firmware UEFI OVMF (`OVMF_CODE.fd` / `OVMF_VARS.fd` sur Arch, ou `/usr/share/OVMF/OVMF_CODE_4M.fd` / `OVMF_VARS_4M.fd` sur Debian/Ubuntu/Kali).
- Accès `/dev/kvm` recommandé (bascule automatique en émulation logicielle TCG si absent).

## Construction et lancement

```bash
# 1. Construire l'ISO (nécessite Docker ou Podman fonctionnel)
./scripts/build-iso.sh

# 2. Tester l'ISO dans QEMU en mode UEFI
./scripts/run-qemu.sh out/faros-*.iso
```

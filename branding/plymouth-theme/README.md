# Thème Plymouth Far OS (squelette)

## État

Squelette minimaliste comprenant `faros.plymouth`, `faros.script` et `logo.png` (généré par `./scripts/render-branding.sh`). Non activé par défaut dans l'ISO initiale afin de garder le démarrage `archiso` minimaliste et lisible.

## Procédure d'installation et d'activation (Arch Linux / archiso)

1. Générer `logo.png` et les ressources :
   ```bash
   ./scripts/render-branding.sh
   ```
2. Ajouter `plymouth` dans `iso/packages.x86_64`.
3. Copier `branding/plymouth-theme/` vers `iso/airootfs/usr/share/plymouth/themes/faros/`.
4. Ajouter le hook `plymouth` juste après `base udev` dans `iso/airootfs/etc/mkinitcpio.conf.d/archiso.conf`.
5. Configurer `/etc/plymouth/plymouthd.conf` (ou exécuter `plymouth-set-default-theme -R faros` sur système cible) avec :
   ```ini
   [Daemon]
   Theme=faros
   ```
6. Vérifier que les entrées de démarrage (`iso/grub/grub.cfg`, `iso/efiboot/loader/entries/*.conf`, `iso/syslinux/archiso_sys-linux.cfg`) contiennent `quiet splash`.

## Ce qui reste à finaliser

- Ajouter les sprites PNG `bar_track.png` (`#152433`) et `bar_fill.png` (`#f0b429`) et finaliser leur redimensionnement dynamique dans `faros.script` lors du test en machine virtuelle QEMU.

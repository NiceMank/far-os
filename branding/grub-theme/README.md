# Thème GRUB Far OS (squelette)

## État

Squelette prêt (`theme.txt`) accompagné d'un fond `background.png` générable par `./scripts/render-branding.sh`. Non activé par défaut dans `iso/grub/grub.cfg` à ce stade.

## Procédure d'activation

1. Générer les ressources PNG :
   ```bash
   ./scripts/render-branding.sh
   ```
2. Copier le dossier `branding/grub-theme/` dans l'image ISO (par exemple sous `iso/airootfs/usr/share/grub/themes/faros/`) ou dans le répertoire GRUB de l'ISO.
3. Ajouter dans `iso/grub/grub.cfg` (après `insmod all_video` et `terminal_output gfxterm`) :
   ```text
   set theme=/usr/share/grub/themes/faros/theme.txt
   export theme
   ```
4. Sur un système installé sur disque, définir dans `/etc/default/grub` :
   ```text
   GRUB_TERMINAL_OUTPUT="gfxterm"
   GRUB_THEME="/usr/share/grub/themes/faros/theme.txt"
   ```
   puis régénérer avec `grub-mkconfig -o /boot/grub/grub.cfg`.

## Ce qui reste à finaliser

- Convertir des polices `.pf2` dédiées (`grub-mkfont`) pour l'affichage haute résolution HiDPI.
- Ajouter éventuellement des icônes `--class` si souhaité dans `boot_menu`.

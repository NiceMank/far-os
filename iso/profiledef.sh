#!/usr/bin/env bash
# shellcheck disable=SC2034

iso_name="faros"
iso_label="FAROS_$(date --date="@${SOURCE_DATE_EPOCH:-$(date +%s)}" +%Y%m)"
iso_publisher="Far OS Project <https://faros.local>"
iso_application="Far OS"
iso_version="1.0.$(date --date="@${SOURCE_DATE_EPOCH:-$(date +%s)}" +%Y%m%d)"
install_dir="faros"
buildmodes=('iso')
bootmodes=('bios.syslinux'
           'uefi.systemd-boot')
pacman_conf="pacman.conf"
airootfs_image_type="squashfs"
airootfs_image_tool_options=('-comp' 'xz' '-Xbcj' 'x86' '-b' '1M' '-Xdict-size' '1M')
bootstrap_tarball_compression=('zstd' '-c' '-T0' '--auto-threads=logical' '--long' '-19')
file_permissions=(
  ["/etc/shadow"]="0:0:400"
  ["/etc/gshadow"]="0:0:400"
  ["/root"]="0:0:750"
  ["/home/far"]="1000:1000:750"
  ["/home/far/.bash_profile"]="1000:1000:644"
  ["/home/far/.config"]="1000:1000:755"
  ["/home/far/.config/chromium-flags.conf"]="1000:1000:644"
  ["/etc/sudoers.d/far-live"]="0:0:440"
  ["/usr/local/bin/far-session"]="0:0:755"
  ["/usr/local/bin/far-session-inner"]="0:0:755"
  ["/usr/local/bin/far-bridge"]="0:0:755"
)

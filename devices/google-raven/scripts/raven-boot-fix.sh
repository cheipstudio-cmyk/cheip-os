#!/bin/sh
# Idempotent post-boot setup for Pixel 6 Pro (persistence + fluidity + NTP)
for d in proc sys dev dev/pts dev/snd run; do
  mkdir -p "/cheip_run/$d"
  mountpoint -q "/cheip_run/$d" 2>/dev/null || mount --bind "/$d" "/cheip_run/$d" 2>/dev/null || true
done

# Timezone Europe/Rome
[ -f /cheip_run/etc/localtime ] && cp -f /cheip_run/etc/localtime /etc/localtime && echo Europe/Rome > /etc/timezone

# Symlinks needed by cheip-shell (runs outside chroot)
mkdir -p /usr/share /usr/lib
[ ! -e /usr/share/applications ] && ln -s /cheip_run/usr/share/applications /usr/share/applications
[ ! -e /usr/lib/libcamera ] && ln -s /cheip_run/usr/lib/libcamera /usr/lib/libcamera

# Load extra kernel modules (DMA-BUF heaps for cameras + CS40L25A haptics)
for ko in system_heap.ko cma_heap.ko haptics-cs40l2x.ko; do
  mod_name="${ko%.ko}"
  if [ -f "/cheip_run/lib/modules/extra/$ko" ]; then
    grep -q "^${mod_name//-/_} " /proc/modules || insmod "/cheip_run/lib/modules/extra/$ko" 2>/dev/null || true
  fi
done

# Chroot app wrappers
for cmd in foot footclient btop htop nvim mpv raven-ai raven-live raven-notes raven-monitor raven-files raven-camera-ui raven-recorder raven-gallery raven-translate raven-focus raven-updater keysmith-run alligator-run kasts-run; do
  if [ -x "/cheip_run/usr/local/bin/$cmd" ]; then
    printf "#!/bin/sh
exec chroot /cheip_run /usr/local/bin/%s "\$@"
" "$cmd" > "/usr/bin/$cmd"
    chmod +x "/usr/bin/$cmd"
  elif [ -x "/cheip_run/usr/bin/$cmd" ]; then
    printf "#!/bin/sh
exec chroot /cheip_run /usr/bin/%s "\$@"
" "$cmd" > "/usr/bin/$cmd"
    chmod +x "/usr/bin/$cmd"
  fi
done

cat > /usr/bin/firefox << "FFEOF"
#!/bin/sh
mkdir -p /cheip_run/tmp/ff-root
exec chroot /cheip_run env HOME=/tmp/ff-root /usr/lib/firefox/firefox --no-remote "$@"
FFEOF
chmod +x /usr/bin/firefox

# Audio CS35L41 stereo setup
chroot /cheip_run /usr/local/bin/raven-audio-setup >/dev/null 2>&1 || true

# Fluidity & latency tuning (120 Hz responsiveness)
command -v iw >/dev/null && iw dev wlan0 set power_save off 2>/dev/null || true
sysctl -w vm.swappiness=10 vm.vfs_cache_pressure=50 vm.dirty_ratio=10 vm.dirty_background_ratio=5 >/dev/null 2>&1 || true

# Non-blocking NTP clock sync (fixes HTTPS certificates on boot)
(busybox ntpd -n -q -p pool.ntp.org >/dev/null 2>&1 || chroot /cheip_run ntpd -n -q -p pool.ntp.org >/dev/null 2>&1 || true) &

echo 455000000 > /sys/class/devfreq/1c500000.gpu/min_freq 2>/dev/null || true
echo 5 > /sys/bus/platform/devices/14700000.ufs/spm_lvl 2>/dev/null || true
echo "RAVEN_BOOT_FIX_V2_OK"
~ # [6n

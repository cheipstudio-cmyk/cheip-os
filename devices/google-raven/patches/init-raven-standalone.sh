#!/bin/sh
export PATH=/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin

mount -t proc proc /proc
mount -t sysfs sysfs /sys
mount -t devtmpfs devtmpfs /dev
mkdir -p /dev/pts /dev/shm /run/udev/data /run/user/0 /tmp /sys/kernel/config /www /cheip_run
chmod 700 /run/user/0
mount -t devpts devpts /dev/pts
mount -t tmpfs tmpfs /run
mkdir -p /run/udev/data /run/user/0
chmod 700 /run/user/0
mount -t tmpfs tmpfs /tmp
mount -t configfs configfs /sys/kernel/config 2>/dev/null || true

# Pre-seed udev input database for libinput (keys + s6sy791 touchscreen)
cat > /run/udev/data/c13:64 << 'EOF'
I:100
E:ID_INPUT=1
E:ID_INPUT_KEY=1
E:ID_INPUT_KEYBOARD=1
EOF
cat > /run/udev/data/c13:65 << 'EOF'
I:101
E:ID_INPUT=1
E:ID_INPUT_TOUCHSCREEN=1
EOF

# Load matching 7.2.0-rc3 modules (ACPM/PMIC + Mali-G78 Panfrost + USB-PD charging + battery)
for m in acpm-protocol.ko clk-acpm.ko sec-acpm.ko gpu-sched.ko panfrost.ko gpio-max77759.ko nvmem-max77759.ko max77759_charger.ko max17042_battery.ko; do
  [ -f "/lib/modules/plain/$m" ] && insmod "/lib/modules/plain/$m" 2>/dev/null || true
done

ip link set lo up 2>/dev/null || true

# Setup USB CDC NCM gadget (built-in)
UDC=$(ls /sys/class/udc 2>/dev/null | head -n 1)
if [ -n "$UDC" ] && [ -d /sys/kernel/config/usb_gadget ]; then
  G=/sys/kernel/config/usb_gadget/g1
  mkdir -p "$G/strings/0x409" "$G/configs/c.1/strings/0x409" "$G/functions/ncm.usb0"
  echo 0x18d1 > "$G/idVendor"
  echo 0xd001 > "$G/idProduct"
  echo "raven-cheip" > "$G/strings/0x409/serialnumber"
  echo "Google" > "$G/strings/0x409/manufacturer"
  echo "Pixel 6 Pro Cheip OS" > "$G/strings/0x409/product"
  echo "NCM Network" > "$G/configs/c.1/strings/0x409/configuration"
  echo 500 > "$G/configs/c.1/MaxPower"
  echo "02:aa:bb:cc:dd:01" > "$G/functions/ncm.usb0/dev_addr"
  echo "02:aa:bb:cc:dd:02" > "$G/functions/ncm.usb0/host_addr"
  ln -s "$G/functions/ncm.usb0" "$G/configs/c.1/"
  echo "$UDC" > "$G/UDC"
fi

# Start telnetd + httpd
/bin/busybox-extras telnetd -l /bin/sh -p 23 2>/dev/null &
/bin/busybox-extras httpd -p 80 -h /www 2>/dev/null &

# Keep usb0 UP with 172.16.42.1/24
(
  while true; do
    if ip link show usb0 >/dev/null 2>&1; then
      ip addr show usb0 | grep -q 172.16.42.1 || ip addr add 172.16.42.1/24 dev usb0 2>/dev/null || true
      ip link set usb0 up 2>/dev/null || true
    fi
    sleep 1
  done
) &

# Keep screen awake
(while true; do [ -e /sys/class/graphics/fb0/blank ] && echo 0 > /sys/class/graphics/fb0/blank 2>/dev/null || true; sleep 15; done) &

# Live status log
(
  while true; do
    {
      echo "=== UNAME ==="; uname -a
      echo "=== MEM ==="; free -h
      echo "=== DRM ==="; ls -la /dev/dri /dev/fb* 2>&1
      echo "=== INPUT ==="; cat /proc/bus/input/devices 2>&1 | grep -E "Name=|Handlers="
      echo "=== POWER ==="; for p in /sys/class/power_supply/*; do echo "--- $p ---"; grep -E "NAME|STATUS|ONLINE|CAP|VOLT|CURR" "$p/uevent" 2>/dev/null; done
      echo "=== CHEIP ==="; ps | grep cheip | grep -v grep; tail -n 10 /tmp/cheip.log 2>/dev/null
    } > /www/info.txt.tmp && mv /www/info.txt.tmp /www/info.txt
    sleep 3
  done
) &

# Retry s6sy761 touchscreen bind once regulators/ACPM have settled
for i in 1 2 3 4 5; do
  [ -e /sys/bus/spi/devices/spi11.0/driver ] && break
  sleep 1
  [ -e /sys/bus/spi/drivers/s6sy761/bind ] && echo spi11.0 > /sys/bus/spi/drivers/s6sy761/bind 2>/dev/null || true
done
[ -w /sys/bus/spi/devices/spi11.0/power/control ] && echo on > /sys/bus/spi/devices/spi11.0/power/control 2>/dev/null || true

# Balanced schedutil governor on all 3 CPU clusters (cooler + faster charging)
for c in 0 4 6; do
  [ -w "/sys/devices/system/cpu/cpu$c/cpufreq/scaling_governor" ] && echo schedutil > "/sys/devices/system/cpu/cpu$c/cpufreq/scaling_governor" 2>/dev/null || true
done

# Mount persistent userdata (/dev/sda27) if formatted with Cheip OS ext4 rootfs
(
  for i in 1 2 3 4 5 6 7 8; do
    if [ -b /dev/sda27 ]; then
      mount -t ext4 -o rw,noatime /dev/sda27 /cheip_run 2>/dev/null && break
    fi
    sleep 1
  done

  if [ -x /cheip_run/usr/bin/cheip-shell ]; then
    # Auto-load firmware path + rfkill first (required by both Bluetooth and Wi-Fi)
    [ -d /cheip_run/lib/firmware ] && echo -n /cheip_run/lib/firmware > /sys/module/firmware_class/parameters/path 2>/dev/null || true
    [ -f /cheip_run/lib/modules/plain/rfkill.ko ] && insmod /cheip_run/lib/modules/plain/rfkill.ko 2>/dev/null || true

    # Auto-load Bluetooth BCM4389C1 (hci0 on serial0-0)
    if [ -f /cheip_run/lib/modules/bt/hci_uart.ko ]; then
      for m in kpp.ko ecc.ko ecdh_generic.ko bluetooth.ko btbcm.ko btqca.ko hci_uart.ko; do
        [ -f "/cheip_run/lib/modules/bt/$m" ] && insmod "/cheip_run/lib/modules/bt/$m" 2>/dev/null || true
      done
    fi

    # Auto-load GPS BCM4775, NFC ST21NFC, Modem SPI, EEPROM, Camera PMIC, Dual Flash, MIPI CSIS, s5kgn1 (50MP), imx386 (UW)
    if [ -d /cheip_run/lib/modules/extra ]; then
      (
        for m in \
          tensor-tmu.ko \
          bbd_pps_gpio.ko bcm47765.ko \
          nfc.ko nci.ko st-nci.ko st-nci_i2c.ko \
          shm_ipc.ko boot_device_spi.ko \
          gpio-regmap.ko gpio-s2mpg1x.ko slg51000-regulator.ko at24.ko \
          mc.ko videodev.ko v4l2-async.ko v4l2-fwnode.ko v4l2-cci.ko \
          videobuf2-common.ko videobuf2-memops.ko videobuf2-dma-contig.ko videobuf2-v4l2.ko \
          lm3644.ko phy-exynos-mipi-gs101.ko gs101-mipi-csis.ko \
          s5kgn1.ko imx386.ko; do
          [ -f "/cheip_run/lib/modules/extra/$m" ] && insmod "/cheip_run/lib/modules/extra/$m" 2>/dev/null || true
        done
      ) &
    fi

    # Auto-load AoC + cs35l41dna stereo audio + samsung-iommu + trusty
    if [ -f /cheip_run/lib/modules/audio/aoc_core.ko ]; then
      (
        for m in \
          samsung-iommu-group.ko samsung_iommu.ko \
          soundcore.ko snd.ko snd-timer.ko snd-pcm.ko snd-pcm-dmaengine.ko \
          snd-compress.ko snd-soc-core.ko cs_dsp.ko snd-soc-wm-adsp.ko \
          trusty-core.ko trusty-log.ko trusty-virtio.ko trusty-ipc.ko \
          gsa.ko mailbox-wc.ko \
          aoc_core.ko aoc_char_dev.ko aoc_control_dev.ko aoc_channel_dev.ko \
          snd_soc_cs35l41dna.ko aoc_alsa_dev_util.ko aoc_alsa_dev.ko; do
          [ -f "/cheip_run/lib/modules/audio/$m" ] && insmod "/cheip_run/lib/modules/audio/$m" 2>/dev/null || true
        done
      ) &
    fi

    # Auto-load BCM4389 Wi-Fi (bcmdhd + stock firmware on /cheip_run/lib/firmware)
    if [ -f /cheip_run/lib/modules/plain/bcmdhd.ko ]; then
      insmod /cheip_run/lib/modules/plain/cfg80211.ko 2>/dev/null || true
      insmod /cheip_run/lib/modules/plain/bcmdhd.ko firmware_path=fw_bcmdhd.bin nvram_path=bcmdhd.cal clm_path=bcmdhd_clm.blob 2>/dev/null || true
      (
        sleep 2
        ip link set wlan0 up 2>/dev/null || true
        if [ -f /cheip_run/etc/wpa.conf ] && [ -x /cheip_run/sbin/wpa_supplicant ]; then
          mkdir -p /var/run/wpa_supplicant
          LD_LIBRARY_PATH=/cheip_run/usr/lib:/cheip_run/lib:/usr/lib:/lib \
            /cheip_run/sbin/wpa_supplicant -Dnl80211 -i wlan0 -c /cheip_run/etc/wpa.conf >/tmp/wpa.log 2>&1 &
          sleep 6
          udhcpc -i wlan0 -b -q 2>/dev/null || true
        fi
      ) &
    fi

    mkdir -p /usr/share /usr/lib /cheip_run/root/.config /cheip_run/root/.local/share /cheip_run/root/.local/state /cheip_run/var/lib /dev/binderfs /cheip_run/proc /cheip_run/sys /cheip_run/dev /cheip_run/dev/pts /cheip_run/dev/snd /cheip_run/run
    mount -t binder binder /dev/binderfs 2>/dev/null || true
    mount -t proc proc /cheip_run/proc 2>/dev/null || true
    mount -t sysfs sysfs /cheip_run/sys 2>/dev/null || true
    mount --bind /dev /cheip_run/dev 2>/dev/null || true
    mount --bind /dev/pts /cheip_run/dev/pts 2>/dev/null || true
    mount --bind /dev/snd /cheip_run/dev/snd 2>/dev/null || true
    mount --bind /run /cheip_run/run 2>/dev/null || true
    # Bring up verified CS35L41 stereo speakers + internal mic routing and keep Wi-Fi responsive
    (sleep 3; chroot /cheip_run /usr/local/bin/raven-audio-setup >/dev/null 2>&1 || true; chroot /cheip_run iw dev wlan0 set power_save off >/dev/null 2>&1 || true) &
    ln -sfn /cheip_run/usr/share/xkeyboard-config-2 /usr/share/xkeyboard-config-2 2>/dev/null || true
    ln -sfn /cheip_run/usr/share/fonts /usr/share/fonts 2>/dev/null || true
    ln -sfn /cheip_run/usr/share/libinput /usr/share/libinput 2>/dev/null || true
    ln -sfn /cheip_run/usr/share/applications /usr/share/applications 2>/dev/null || true
    ln -sfn /cheip_run/usr/lib/libcamera /usr/lib/libcamera 2>/dev/null || true
    insmod /cheip_run/lib/modules/extra/system_heap.ko 2>/dev/null || true
    insmod /cheip_run/lib/modules/extra/cma_heap.ko 2>/dev/null || true
    insmod /cheip_run/lib/modules/extra/haptics-cs40l2x.ko 2>/dev/null || true
    ln -sfn /cheip_run/usr/lib/gbm /usr/lib/gbm 2>/dev/null || true
    ln -sfn /cheip_run/usr/lib/dri /usr/lib/dri 2>/dev/null || true
    ln -sfn /cheip_run/root/.config /root/.config 2>/dev/null || true
    ln -sfn /cheip_run/root/.local /root/.local 2>/dev/null || true
    echo 0 > /sys/class/graphics/fb0/blank 2>/dev/null || true

    # Ensure s6sy761 touch stays awake
    [ -w /sys/bus/spi/devices/spi11.0/power/control ] && echo on > /sys/bus/spi/devices/spi11.0/power/control 2>/dev/null || true

    # Load dedicated Pixel 6 Pro (raven) panel-samsung-s6e3hc3 + gs101-drm BEFORE cheip-shell
    if [ -f /cheip_run/lib/modules/drm/panel-samsung-s6e3hc3.ko ] && [ -f /cheip_run/lib/modules/drm/gs101-drm.ko ]; then
      insmod /cheip_run/lib/modules/drm/drm_dma_helper.ko 2>/dev/null || true
      insmod /cheip_run/lib/modules/drm/backlight.ko 2>/dev/null || true
      insmod /cheip_run/lib/modules/drm/panel-samsung-s6e3hc3.ko 2>/dev/null || true
      insmod /cheip_run/lib/modules/drm/gs101-drm.ko modeset=1 2>/dev/null || true
      for i in 1 2 3 4 5 6 7 8 9 10 11 12; do
        for c in /sys/class/drm/card[0-9]; do
          [ "$(basename "$(readlink -f "$c/device/driver" 2>/dev/null)" 2>/dev/null)" = "gs101-drm" ] && break 2
        done
        sleep 1
      done
    fi

    # Pick gs101-drm card if present, else fall back to card0 (simpledrm)
    KMS_CARD=/dev/dri/card0
    BACKEND=linuxkms-software
    for c in /sys/class/drm/card[0-9]; do
      DRV=$(basename "$(readlink -f "$c/device/driver" 2>/dev/null)" 2>/dev/null)
      if [ "$DRV" = "gs101-drm" ]; then
        KMS_CARD="/dev/dri/$(basename "$c")"
        BACKEND=linuxkms-femtovg
        export PAN_MESA_DEBUG=nocrc
        echo 151000000 > /sys/class/devfreq/1c500000.gpu/min_freq 2>/dev/null || true
        break
      fi
    done

    export HOME=/cheip_run/root
    export XDG_CONFIG_HOME=/cheip_run/root/.config
    export XDG_DATA_HOME=/cheip_run/root/.local/share
    export XDG_STATE_HOME=/cheip_run/root/.local/state
    export XDG_RUNTIME_DIR=/run/user/0
    export LIBSEAT_BACKEND=noop
    export SLINT_BACKEND="$BACKEND"
    export SLINT_SCALE_FACTOR=3
    export WLR_DRM_DEVICES="$KMS_CARD"
    export SLINT_KMS_DEVICE="$KMS_CARD"
    export LD_LIBRARY_PATH=/cheip_run/usr/lib:/cheip_run/usr/lib/llvm23/lib:/cheip_run/lib:/usr/lib:/lib
    export XKB_CONFIG_ROOT=/cheip_run/usr/share/xkeyboard-config-2
    export FONTCONFIG_PATH=/cheip_run/etc/fonts
    export LIBINPUT_QUIRKS_DIR=/cheip_run/usr/share/libinput

    while true; do
      /cheip_run/usr/bin/cheip-shell >/tmp/cheip.log 2>&1
      sleep 1
    done
  fi
) &

while true; do /bin/sh; done

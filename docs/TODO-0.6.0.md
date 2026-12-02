# Cheip OS 0.6.0: list from Eugenio (02/12)

Status: [x] done in code (not yet on the phone), [ ] to do

## Battery
- [x] Screen off: CPU at 300 MHz on two cores (the 10 s loop put 787 MHz on four back)
- [x] Tower: 60 fps only while on screen
- [x] Charger poll once a second with the screen off
- [ ] Measure with Cheip Link: current screen on/off, real capacity vs design (gauge)

## Settings kept after restart or power off
- [x] 0.5.9: ring/vibrate/silent, ringtone, volume, brightness, vibrate on ring, Do Not Disturb, Bluetooth, mobile data, airplane, Detox night clock (saved at once, fsync)
- [ ] Wi-Fi on/off and saved networks (passwords) after a restart: check on the phone where NetworkManager keeps them, fix if they are lost
- [ ] Every other toggle and choice: walk all Settings pages and system apps, restart, compare (Battery Saver, auto saver, standby, keyboard, style, timeout, 24 h, night light, lock)

## Settings
- [x] Reopen on the page you left (Battery stays Battery), from the top after closing from recents
- [ ] Every row does something real: fake ones wired or removed (tap to wake, pinning, camera/mic access, clipboard, passwords, Wi-Fi/BT scanning, lift, show taps, animation scale, SSH toggle, reset network only toasted)
- [ ] Do Not Disturb really silences (today it does nothing)
- [ ] Night Light in Display: switch, intensity slider, schedule (sunset to sunrise or custom times)
- [ ] Hotspot (Connections), Auto-rotate and Adaptive brightness (Display): shown, disabled, reason underneath, until the drivers exist
- [ ] Double press power opens the camera (row exists, does nothing)
- [ ] USB File transfer toggle does not work: read the log on the phone first
- [ ] Wallpaper & style preview identical to the real home (our icons, shapes)
- [ ] Lock screen: PIN and pattern

## Home
- [ ] Less crowded: smaller icons, more space, max 4 rows, page dots between grid and dock, dock apart

## Store
- [x] First tab named Android
- [x] App info: Linux app / Android app / System app (+ Uninstall for Linux)
- [ ] Search bar on Linux and System tabs too
- [ ] Animated switch between tabs

## Look and feel (shell, system apps, future Rust/Slint apps)
- [ ] One loader everywhere: the Cheip OS logo turning, very smooth (Store loading, app opening, Wi-Fi scan, anything that waits)
- [ ] Every tap gives perfect feedback (press state, ripple or scale, haptic where it fits)
- [ ] Music empty state redone
- [ ] No more "..." cut texts: subtitles and summaries wrap on two lines, status texts short ("Starting Android", "Installing 75%"), check every system app and the shell at 360 dp
- [ ] Store: the list scrolls under the search bar and tabs without being cut (K-9 row shows behind the tabs)

## Apps
- [x] Linux apps: keyboard closes with the check key and with the screen off
- [ ] Browser: GPU drawing back on, measured with Cheip Link (Chrome on a Nokia 2 is smoother today)

## Next decision
- Android after the 0.5.9 test: keep, or remove and build the Rust/Slint app store (Telegram with TDLib, YouTube via Invidious/Piped, Discord risky: unofficial clients break its terms)

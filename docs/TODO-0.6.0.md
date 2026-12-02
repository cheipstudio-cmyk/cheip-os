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
- [ ] Hotspot (Connections), Auto-rotate and Adaptive brightness (Display): shown, disabled, reason underneath. Reasons generic, from what the device really has (Cheip OS goes on many devices), never Lumia names: "Needs a light sensor driver", "Needs an accelerometer driver", "Needs mobile data", "Needs an audio codec driver". Detected at run time (iio sensors, sound cards, modem), so a device that has the driver gets the feature on. Lumia 735: kx022 accelerometer and ak09911 compass already seen on i2c, so auto-rotate may work
- [ ] Double press power opens the camera (row exists, does nothing)
- [ ] USB File transfer toggle does not work: read the log on the phone first
- [ ] Wallpaper & style preview identical to the real home (our icons, shapes)
- [ ] Lock screen: PIN and pattern

## Home edit and widgets
- [ ] Edit mode also from a long press on an empty spot of the home
- [ ] Widgets move like apps in edit mode
- [ ] More widgets, same size as today's, for several apps (weather, music, calendar, clock, notes, ...)

## Media
- [ ] Music, radio, podcast player stays in the notification shade until the app is closed, as on Android
- [ ] The same player on the lock screen

## Status bar and lock screen
- [ ] Opening an app (system ones too) the status bar redraws together with the app: it must stay the same, still, always on top
- [ ] Notification icons at the top left, right of the clock, as on Android
- [ ] Lock screen notifications as on Motorola: a row of app icons (one per app with notifications) centered above the lock; tap an icon and its notification preview opens above it; tapping the preview does nothing, unlock first. Same height and style as the photo of 02/12 (clock big in the middle, date and weather under it)
- [ ] Lock screen settings page (with PIN and pattern): choose the two shortcuts (today flashlight and camera)

## Home
- [ ] Less crowded: smaller icons, more space, max 4 rows, page dots between grid and dock, dock apart
- [ ] Dock: a nicer pill background like the Pixel; a thin line under the apps that are open (as on the ChromeOS shelf)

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

## From the 0.5.9 test (02/12 evening)
- [ ] Android removed entirely (Waydroid, Store tab, Settings page, helper): decided by Eugenio
- [ ] Browser crashes at start, then unusable: must open at once, no "Opening", as fluid as the system apps
- [ ] RAM boost: choose the swap size; the widget shows swap too
- [ ] Radio & Podcasts (and every app): content by the country of the Clock time zone, never Italy by default
- [ ] Detox: app picker list glitches, check it all
- [ ] Detox: more clock styles and colors, nicer start animation (neon particles), no fixed white bar at the bottom (burn-in), landscape bedside-clock mode, screensaver shows next alarm and date, everything slowly moving against burn-in

## Release 0.6.0: site and GitHub
- [ ] Every text and every screenshot updated, on the site and in the GitHub README: no Android, the new features, the real look of 0.6.0
- [ ] Detox as the highlight: its own section with the new clock styles, the neon start, the bedside mode

## Apps as real packages (asked 02/12 23:11)
- [ ] Every system app except Phone, Clock and Messages can be uninstalled for real: its data deleted, the space back
- [ ] Install from the Store downloads the app's package (progress, like any app), updates come one app at a time from the OTA repository
- [ ] Needs each app as its own package and process (today they are inside the shell binary): split app by app, the shell keeps a launcher entry
- [ ] Store: the new Rust/Slint apps listed as they are made

## Mesh chat (asked 02/12 23:11)
- [ ] An app to chat between Cheip OS phones with no SIM, no Wi-Fi network, no internet: phones talk directly over Bluetooth (and Wi-Fi when the chip allows it), messages hop from phone to phone to reach farther, kept and passed on later when someone comes in range (store and forward)
- [ ] Encrypted end to end, no accounts: each phone a key, contacts added by QR or nearby discovery

## Native apps plan (not started)
- No automatic APK conversion: port app by app (logic from the FOSS source or a Rust library, UI in Slint with shared Cheip components)
- Libraries: rustypipe (YouTube), TDLib (Telegram), Mastodon/Matrix Rust SDKs, IMAP for mail
- Each app its own package in the OTA repository, updated one by one from the Store; separate process, crash never takes the shell
- Leave out services that ban unofficial clients (Discord ToS, WhatsApp, Instagram)

## Next decision
- Android after the 0.5.9 test: keep, or remove and build the Rust/Slint app store (Telegram with TDLib, YouTube via Invidious/Piped, Discord risky: unofficial clients break its terms)

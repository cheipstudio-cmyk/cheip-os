<p align="center">
  <img src="docs/banner.jpg" alt="Cheip OS on three Lumia phones: the first start home with the big clock, the lock screen and Messages" width="100%">
</p>

<h3 align="center"><a href="https://cheipstudio-cmyk.github.io/cheip-os/demo/">Try it in your browser</a></h3>
<p align="center">The real interface, compiled to WebAssembly: the same code that runs on the phone, with sample data. No download.</p>

<p align="center">
  <a href="https://cheipstudio-cmyk.github.io/cheip-os/"><b>Install from your browser</b></a> ·
  <a href="https://cheipstudio-cmyk.github.io/cheip-os/demo/"><b>Live demo</b></a> ·
  <a href="https://github.com/cheipstudio-cmyk/cheip-os/releases/latest">Latest release</a> ·
  <a href="https://cheipstudio-cmyk.github.io/cheip-os/#shop">Shop</a>
</p>

**Recycle your old phone.** **Cheip OS** is a free, private and calm system for old phones and tablets. Mainline Linux with a native interface written in Rust, smooth on 1 GB of RAM, installed from a web page. No account, no ads, no trackers. It runs today on the **Lumia 735**, next to Windows Phone; more Lumias (830, 640, 650), old Android phones and tablets with Snapdragon 400/410/210/212 come next.

**Latest: 0.6.16** (December 3, 2026). A new phone starts on one big clock with Settings, Files, Browser and Store under it and Phone, Messages and Camera in the dock. Hold the clock to customize it, add small widgets next to it, pick a grid of 4, 3 or 2 columns. Every switch in Settings works again, auto-rotate follows the accelerometer, Android wakes from sleep. [All changes](CHANGELOG.md).

<p align="center">
  <img src="site/img/first-home.webp" width="19%" alt="First start home: the big clock, four apps and the dock">
  <img src="site/img/first-glass.webp" width="19%" alt="Customizing the big clock: glass background">
  <img src="site/img/first-widgets.webp" width="19%" alt="The big clock with small widgets">
  <img src="site/img/lock-icons.webp" width="19%" alt="Lock screen with notifications and the player">
  <img src="site/img/new-switcher.webp" width="19%" alt="Recent apps with memory per app">
</p>
<p align="center">
  <img src="site/img/first-hold.webp" width="19%" alt="Holding the big clock: remove or edit">
  <img src="site/img/first-picker.webp" width="19%" alt="The widget picker with previews">
  <img src="site/img/first-grid3.webp" width="19%" alt="Home grid with three columns">
  <img src="site/img/qs-edit.webp" width="19%" alt="Quick settings you arrange">
  <img src="site/img/first-event.webp" width="19%" alt="New calendar event sheet">
</p>

## Why

Millions of phones sit in drawers because their software got too heavy, not because the hardware failed. Cheip OS gives them a light system again:

- **Private.** No account, no analytics, no ads. Nothing is sent anywhere: notes, calendar, photos and settings stay on the phone. The browser blocks ads and trackers by default.
- **Calm.** Detox turns the phone into one big clock, calls, messages and the three apps you pick.
- **Fast on old hardware.** The GPU draws the interface; the everyday apps are native and open at once.
- **Open.** Every line is on GitHub, updates are signed and arrive over the air.

## Detox

One big clock in twelve styles and your colour, the three apps you choose, calls and messages. A night clock that moves against burn-in and shows your next alarm. Hold the moon to leave.

<p align="center">
  <img src="site/img/detox-shapes.webp" width="24%" alt="Detox with the shapes clock">
  <img src="site/img/detox-pick.webp" width="24%" alt="Choosing the apps for Detox">
  <img src="site/img/detox-night.webp" width="24%" alt="Detox night clock">
  <img src="site/img/new-lock-detox.webp" width="24%" alt="Detox on the lock screen">
</p>

## Apps

Phone, messages, clock, calendar, notes, calculator, weather, music, radio, files, camera and Detox, written for Cheip OS. When you need more, the Store has Android apps (in their own space) and desktop Linux apps scaled for the phone.

<p align="center">
  <img src="site/img/new-phone.webp" width="24%" alt="Phone, recent calls">
  <img src="site/img/new-messages.webp" width="24%" alt="A conversation in Messages">
  <img src="site/img/new-notes.webp" width="24%" alt="A checklist note">
  <img src="site/img/new-files.webp" width="24%" alt="Files with two folders selected">
</p>
<p align="center">
  <img src="site/img/store-android.webp" width="24%" alt="Android apps in the Store">
  <img src="site/img/store-linux.webp" width="24%" alt="Linux apps in the Store">
  <img src="site/img/new-storage.webp" width="24%" alt="Storage, app by app">
  <img src="site/img/new-battery.webp" width="24%" alt="Battery since last charge">
  <img src="site/img/new-volume-two.webp" width="24%" alt="Ring and media volume">
</p>

## Make it yours

Twelve wallpapers, dark and light themes, colours that follow the wallpaper and four icon styles: themed, colorful, monochrome and outline.

<p align="center">
  <img src="site/img/wp1.webp" width="19%" alt="Lagoon wallpaper, themed icons">
  <img src="site/img/wp3.webp" width="19%" alt="Bloom wallpaper, themed icons">
  <img src="site/img/pack1-wp4.webp" width="19%" alt="Graphite wallpaper, colorful icons">
  <img src="site/img/pack2-wp2.webp" width="19%" alt="Dune wallpaper, monochrome icons">
  <img src="site/img/light-home.webp" width="19%" alt="Light theme">
</p>

## What works today

Tested on the Lumia 735, updated for Cheip OS 0.6.15 (December 3, 2026). Only what works on real hardware is listed as working.

| Working | Working, still slow | In testing | Not yet |
|---|---|---|---|
| Screen, touch, keyboard, vibration, GPU interface | Android apps: Android takes a while to start | Audio: speaker, earpiece, headphones and microphones. The sound chip is found since 0.6.14; in 0.6.15 it starts after the bus settles | Calls, SMS, mobile data |
| Charging and a real battery level | Browser: fine for reading, heavy pages lag | Auto-rotate with the accelerometer, new in 0.6.15 | Camera |
| Wi-Fi and Bluetooth | Bluetooth audio | | GPS |
| Built-in apps, widgets, quick settings you arrange | Battery life: deep sleep is now an opt-in switch in Settings | | |
| Lock screen with PIN or pattern | Overclock to 1.6 GHz: opt-in, off by itself after a crash | | |
| Detox and the night clock | | | |
| Store, uninstall any app but Phone, Messages and Clock | | | |
| Updates over the air, keeping your data | | | |
| Dual boot with Windows Phone | | | |

## Devices

| Device | Chip | Status |
|---|---|---|
| Lumia 735 | Snapdragon 400 | **Supported**, dual boot with Windows Phone |
| Lumia 830, 640 / 640 XL | Snapdragon 400 | Next |
| Lumia 650, 550 | Snapdragon 212 / 210 | Later |
| Android phones and tablets | Snapdragon 400 / 410 / 210 / 212 | Later |

Only the Lumia 735 is supported for now. The installer refuses other models, because the boot files for the 735 can stop another Lumia from starting.

## Install

Open **[cheipstudio-cmyk.github.io/cheip-os](https://cheipstudio-cmyk.github.io/cheip-os/)** in Chrome or Edge on a Windows PC and follow the steps. About 20 minutes the first time. Cheip OS runs from a microSD card and Windows Phone stays on the phone.

1. **Get ready:** phone charged above 50%, a microSD of 8 GB or more inside, a USB data cable.
2. **Unlock the bootloader** once with [WPInternals](https://github.com/ReneLergner/WPinternals). You need your phone's own FFU, the emergency programmer for your model and a donor FFU (a Lumia 550 FFU works for the 735), all on [LumiaDB](https://lumiadb.com/?model=RM-1038).
3. **Add Cheip OS to the boot menu** from the site, with the phone in Mass Storage mode.
4. **Install:** the site writes Cheip OS to the microSD over USB.

After that, updates arrive over the air and keep your data.

A Lumia 735 with Cheip OS already installed is available for preorder in the [shop](https://cheipstudio-cmyk.github.io/cheip-os/#shop).

## Build from source

The interface is in `shell/` (Rust and [Slint](https://slint.dev)). On a Linux PC:

```sh
cd shell
cargo run                                                    # the shell in a 360x640 window
cargo test --no-default-features --features screens --lib    # tests
cargo run --release --no-default-features --features screens --bin cheip-screens -- ../screens
```

The last command renders every screen to PNG at 720x1280 without a display; these are the screenshots on this page and on the site. The phone image, the armv7 packages and the signed update repository are built in GitHub Actions with pmbootstrap when a `vX.Y.Z` tag is pushed. More in [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md).

## Credits

- [postmarketOS](https://postmarketos.org) and mainline Linux
- [BootShim](https://github.com/imbushuo/boot-shim) and [lk2nd](https://github.com/msm8916-mainline/lk2nd) for the boot chain
- [WPInternals](https://github.com/ReneLergner/WPinternals) for the bootloader unlock
- [fastboot.js](https://github.com/kdrag0n/fastboot.js) (MIT) for the install over USB
- [Fluent UI System Icons](https://github.com/microsoft/fluentui-system-icons) (MIT) for the app icons
- [Slint](https://slint.dev) for the interface toolkit

## License

GPL-3.0-or-later. Made by [Cheip Studio](https://cheipstudio.org). Not affiliated with Microsoft or Nokia; Lumia is a trademark of its owner. Experimental software, use it at your own risk.

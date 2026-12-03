<p align="center">
  <img src="docs/banner.jpg" alt="Cheip OS" width="100%">
</p>

<p align="center">
  <a href="https://cheipstudio-cmyk.github.io/cheip-os/"><b>Install from your browser</b></a> ·
  <a href="https://cheipstudio-cmyk.github.io/cheip-os/demo/">Live demo</a> ·
  <a href="https://github.com/cheipstudio-cmyk/cheip-os/releases/latest">Latest release</a> ·
  <a href="https://cheipstudio-cmyk.github.io/cheip-os/#shop">Buy one ready to go</a>
</p>

---

**Cheip OS** is a free, private and calm system that brings old phones and tablets back to life. No account, no ads, no trackers, no endless feeds: a light, stable system that runs smooth on 1 GB of RAM, installed from a web page in a few clicks. Think ChromeOS Flex, for your pocket.

<p align="center"><img src="docs/gallery.jpg" alt="Cheip OS screens" width="100%"></p>

## Private, for real

No account, no analytics, no ads, no tracking. Cheip OS does not phone home: notes, calendar, photos and settings stay on the phone. The browser blocks ads and trackers by default, every line is on GitHub and updates are signed.

## Detox

One big clock, the three apps you choose, calls and messages. Nothing else. Twelve clock styles in your colour, a neon start, a night clock that moves against burn-in and shows your next alarm, a sideways bedside mode. Hold the moon to leave.

<p align="center"><img src="site/img/detox-neon.webp" width="24%"> <img src="site/img/detox-home.webp" width="24%"> <img src="site/img/detox-night.webp" width="24%"> <img src="site/img/detox-app2.webp" width="24%"></p>

## Native apps, Android and Linux too

The everyday apps are native, written in Rust: phone, messages, clock, calendar, notes, calculator, weather, music, radio, files, camera and Detox. Folders on the home, a big clock widget with what you pick, quick settings you arrange, recent apps that show how much memory each app takes and free it at once. When you need more, the Store has Android apps (in their own space, on the GPU) and real Linux desktop apps.

<p align="center"><img src="site/img/new-home-hero.webp" width="24%"> <img src="site/img/new-switcher.webp" width="24%"> <img src="site/img/new-folder-open.webp" width="24%"> <img src="site/img/new-volume-two.webp" width="24%"></p>
<p align="center"><img src="site/img/new-notes.webp" width="24%"> <img src="site/img/new-files.webp" width="24%"> <img src="site/img/new-phone.webp" width="24%"> <img src="site/img/new-messages.webp" width="24%"></p>
<p align="center"><img src="site/img/new-lock-detox.webp" width="24%"> <img src="site/img/new-battery.webp" width="24%"> <img src="site/img/new-storage.webp" width="24%"> <img src="site/img/store-android.webp" width="24%"></p>

## Devices

| Device | Chip | Status |
|---|---|---|
| Lumia 735 | Snapdragon 400 | **Available**, dual boot with Windows Phone |
| Lumia 830, 640 / 640 XL | Snapdragon 400 | Next |
| Lumia 650, 550 | Snapdragon 212 / 210 | Coming |
| Android phones and tablets | Snapdragon 400 / 410 / 210 / 212 | Later, with a tablet interface |

Want one ready to go? The Lumia 735 Cheip Edition comes with Cheip OS installed and a microSD of your choice: 16 GB €89, 32 GB €99, 64 GB €109, shipping included. Lumia 640, 650 and 830 coming soon. See the [shop](https://cheipstudio-cmyk.github.io/cheip-os/#shop).

## Install

Open **[cheipstudio-cmyk.github.io/cheip-os](https://cheipstudio-cmyk.github.io/cheip-os/)** in Chrome or Edge on a Windows PC and follow the steps. **Lumia 735 only for now**: the installer refuses other models, because the boot files for the 735 can stop another Lumia from starting. About 20 minutes the first time. Cheip OS runs from a microSD card and Windows Phone stays on the phone; Settings > System can restart into Windows Phone.

After that, updates arrive over the air: Cheip OS checks for a new version when it is online and offers to install it.

For the one-time bootloader unlock with [WPInternals](https://github.com/ReneLergner/WPinternals) you need your phone's own FFU firmware, the emergency programmer for your model and a donor FFU. For the Lumia 735: its own FFU plus a Lumia 550 donor, all on [LumiaDB](https://lumiadb.com/?model=RM-1038). Mass Storage mode works only from a running Windows Phone, not from flash mode.

## Status

| Working | Working, still slow | Not yet |
|---|---|---|
| Screen, touch, keyboard, vibration, GPU interface | Android apps: Android takes a while to start | Speaker, wired headphones, microphone |
| Charging and a real battery level | Browser: fine for reading, heavy pages lag | Calls, SMS, mobile data |
| Wi-Fi and Bluetooth | Bluetooth audio | Camera |
| Built-in apps, widgets, quick settings you arrange | Battery life: processor deep sleep is next | GPS |
| Lock screen with PIN or pattern | | |
| Detox and the night clock | | |
| Store, uninstall any app but Phone, Messages and Clock | | |
| Over-the-air updates keeping your data | | |
| Dual boot with Windows Phone | | |

Tested on the Lumia 735, Cheip OS 0.6.13. Only what works on real hardware is listed as working.

## Make it yours

<p align="center"><img src="docs/looks.jpg" alt="Wallpapers and icon styles" width="100%"></p>

Twelve wallpapers, twelve colours, Material You and four icon styles: themed, colorful, monochrome and outline.

## Goals

- **Simple:** plug in the cable, open a web page, follow the steps.
- **Wide support:** one system across as many older devices as possible.
- **Private:** no account, no ads, no trackers, nothing sent anywhere.
- **Calm:** a digital detox phone, only what you need.
- **Smooth and stable** on old hardware.
- **Free and open:** GPL, free forever.

## Under the hood

postmarketOS and mainline Linux · interface in Rust with [Slint](https://slint.dev) · Adreno 305 through freedreno · boot chain [BootShim](https://github.com/imbushuo/boot-shim) and [lk2nd](https://github.com/msm8916-mainline/lk2nd) · USB install with [fastboot.js](https://github.com/kdrag0n/fastboot.js).

Building and contributing: [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md).

## License

GPL-3.0-or-later. App icons from [Fluent UI System Icons](https://github.com/microsoft/fluentui-system-icons) (MIT). Made by [Cheip Studio](https://cheipstudio.org). Not affiliated with Microsoft or Nokia. Experimental software, use it at your own risk.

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

## Detox

One big clock, the three apps you choose, calls and messages. Nothing else. Twelve clock styles in your colour, a neon start, a night clock that moves against burn-in and shows your next alarm, a sideways bedside mode. Hold the moon to leave.

<p align="center"><img src="site/img/detox-neon.webp" width="24%"> <img src="site/img/detox-home.webp" width="24%"> <img src="site/img/detox-night.webp" width="24%"> <img src="site/img/lock-icons.webp" width="24%"></p>

## Devices

| Device | Chip | Status |
|---|---|---|
| Lumia 735 | Snapdragon 400 | **Available**, dual boot with Windows Phone |
| Lumia 830, 640 / 640 XL | Snapdragon 400 | Next |
| Lumia 650, 550 | Snapdragon 212 / 210 | Coming |
| Android phones and tablets | Snapdragon 400 / 410 / 210 / 212 | Later, with a tablet interface |

Ready to use phones with Cheip OS on a 32 GB microSD: Lumia 735 at €99 (preorder offer), Lumia 640 €89, Lumia 650 €119 and Lumia 830 €129 coming soon. See the [shop](https://cheipstudio-cmyk.github.io/cheip-os/#shop).

## Install

Open **[cheipstudio-cmyk.github.io/cheip-os](https://cheipstudio-cmyk.github.io/cheip-os/)** in Chrome or Edge on a Windows PC and follow the steps. About 20 minutes the first time. Cheip OS runs from a microSD card and Windows Phone stays on the phone; Settings > System can restart into Windows Phone.

After that, updates arrive over the air: Cheip OS checks for a new version when it is online and offers to install it.

For the one-time bootloader unlock with [WPInternals](https://github.com/ReneLergner/WPinternals) you need your phone's own FFU firmware, the emergency programmer for your model and a donor FFU. For the Lumia 735: its own FFU plus a Lumia 550 donor, all on [LumiaDB](https://lumiadb.com/?model=RM-1038). Mass Storage mode works only from a running Windows Phone, not from flash mode.

## Status

| Working | In progress | Next |
|---|---|---|
| GPU-drawn interface, 4 cores at 1.19 GHz | 60 fps everywhere | Speaker, wired headphones, microphone |
| Screen, touch, keyboard, vibration | Bluetooth headphones and speakers | Calls, SMS, mobile data |
| Charging and a real battery level | Browser with downloads | Camera and flash |
| Wi-Fi: scan, connect, saved networks | Android apps (start or suspend from quick settings) | GPS |
| Home with widgets, vertical recent apps, quick settings | | |
| Lock screen with PIN or pattern, notification icons, player | | |
| Settings, files, clock, calendar, notes, calculator, weather, music, radio, Detox | | |
| Store for system, Linux and Android apps; uninstall any app but Phone, Messages and Clock | | |
| Over-the-air updates keeping your data | | |
| Dual boot with Windows Phone | | |

Tested on the Lumia 735, Cheip OS 0.6.0. Only what works on real hardware is listed as working.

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

GPL-3.0-or-later. Made by [Cheip Studio](https://cheipstudio.org). Not affiliated with Microsoft or Nokia. Experimental software, use it at your own risk.

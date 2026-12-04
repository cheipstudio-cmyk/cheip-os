<p align="center">
  <img src="docs/banner.jpg" alt="Cheip OS on a grey Lumia 735: lock screen, widgets, colourful icons, and the back of the phone" width="100%">
</p>

<p align="center">
  <a href="https://cheipstudio-cmyk.github.io/cheip-os/"><b>Website</b></a> ·
  <a href="https://cheipstudio-cmyk.github.io/cheip-os/install.html"><b>Installer</b></a> ·
  <a href="https://cheipstudio-cmyk.github.io/cheip-os/it/">Italiano</a> ·
  <a href="https://cheipstudio-cmyk.github.io/cheip-os/demo/"><b>Live demo</b></a> ·
  <a href="https://github.com/cheipstudio-cmyk/cheip-os/releases/latest">Latest release</a> ·
  <a href="https://buymeacoffee.com/M12oPyJwty">Buy me a coffee</a>
</p>

**Recycle your old phone.** Cheip OS is an operating system written in Rust on mainline Linux and postmarketOS, tuned to bring end-of-life devices back to life. A healthy detox, a beautiful system, no more e-waste.

Any phone or tablet whose bootloader can be unlocked can run it. The Lumia 735 runs it today; each new device gets its own firmware, installed from a web page.

<p align="center">
  <img src="site/img/first-home.webp" width="19%" alt="First start home with the big clock">
  <img src="site/img/first-custom.webp" width="19%" alt="Customizing the big clock">
  <img src="site/img/first-widgets.webp" width="19%" alt="The big clock with small widgets">
  <img src="site/img/lock.webp" width="19%" alt="Lock screen">
  <img src="site/img/new-switcher.webp" width="19%" alt="Recent apps with the memory they use">
</p>
<p align="center">
  <img src="site/img/pack3-wp0.webp" width="19%" alt="Home on the Petal wallpaper">
  <img src="site/img/wp1.webp" width="19%" alt="Home on the Lagoon wallpaper">
  <img src="site/img/pack1-wp4.webp" width="19%" alt="Colourful icons">
  <img src="site/img/store-android.webp" width="19%" alt="Store, Android apps">
  <img src="site/img/store-linux.webp" width="19%" alt="Store, Linux apps">
</p>

## What you get

- **A real Linux.** The mainline kernel instead of a vendor kernel frozen years ago, with updates that keep coming over Wi-Fi.
- **Fast on 1 GB.** The home screen and the everyday apps are written in Rust and drawn on the GPU.
- **Android and Linux apps.** One Store with three shelves: Android apps through Waydroid (Aurora Store, F-Droid, VLC, NewPipe), Linux apps (Tuba, Dialect, Console, Chess) and the system's own apps.
- **Yours.** Eleven wallpapers, four icon styles, light and dark, widgets you move like apps, a home grid of 4, 3 or 2 columns.
- **Calm and private.** Detox turns the home quiet. No account, no ads, no analytics.

## Devices

| Device | Cheip OS |
| --- | --- |
| Lumia 735 | Ready |
| Lumia 830, 640 and 640 XL | Next |
| Lumia 550 and 650, Moto G (2013, 2014, 4G), Galaxy S3 Neo and Grand 2, HTC One mini 2, Galaxy Tab 4 | Planned |

Something else in a drawer? [Ask for it](https://github.com/cheipstudio-cmyk/cheip-os/issues/new?template=device.yml), or port it yourself.

## What works on the Lumia 735

**Works:** touch and the home screen, Wi-Fi, Bluetooth, charging, GPU graphics, auto-rotation, file transfer to a PC, updates over the air, vibration.

**Not yet:** sound, calls and SMS, camera, deep sleep. The browser, Android apps and Linux apps are fixed in 0.6.21 and being tested on the phone. Every update changes this list: see the [changelog](CHANGELOG.md).

## Install

Open the [installer](https://cheipstudio-cmyk.github.io/cheip-os/install.html) in Chrome or Edge on a Windows PC, connect the phone and press **Find my phone**: it reads the model and shows the steps for that phone. On the Lumia 735 you need a USB cable and a microSD card; Windows Phone stays on the phone. After the first install, updates arrive on the phone by themselves.

The installer always gives the stable version, the same one phones get over the air.

## Build from source

```sh
cd shell
cargo run                                                    # the shell in a window
cargo test --no-default-features --features screens --lib    # tests
cargo run --release --no-default-features --features screens --bin cheip-screens -- ../screens
```

The last command renders every screen to PNG without a display. The phone image, the armv7 packages and the signed update repository are built in GitHub Actions. More in [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) and [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## Port it, help build it

Cheip OS is one shell on top of a mainline kernel, so most of the work for a new device is the kernel and nothing else.

- **Bring it to another phone or tablet:** [porting guide](docs/PORTING.md). Lumia or Android, from an unlocked bootloader to a pull request.
- **Drivers:** calls and SMS, audio, deep sleep, camera, NFC and wireless charging are open. Where each one starts and how to test it: [contributing](CONTRIBUTING.md).
- **Shell, apps, translations:** [architecture](docs/ARCHITECTURE.md) and [development](docs/DEVELOPMENT.md).
- **How updates reach each device, and what forks should do:** [updates and channels](docs/OTA.md).

## Credits

[postmarketOS](https://postmarketos.org) and mainline Linux, [BootShim](https://github.com/imbushuo/boot-shim) and [lk2nd](https://github.com/msm8916-mainline/lk2nd) for the boot chain, [WPInternals](https://github.com/ReneLergner/WPinternals) for the unlock, [fastboot.js](https://github.com/kdrag0n/fastboot.js) for the install over USB, [Slint](https://slint.dev) for the interface toolkit, [Fluent UI System Icons](https://github.com/microsoft/fluentui-system-icons) for the app icons.

## License

[GPL-3.0-or-later](LICENSE). Made by [Cheip Studio](https://cheipstudio.org). Not affiliated with any phone maker; device names are trademarks of their owners. Experimental software, use it at your own risk.

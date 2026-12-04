# Updates, channels and ports

How a phone gets Cheip OS updates, and how that works once there are many
devices and many forks.

## Today

- One device (Lumia 735), one architecture (armv7).
- Two channels on GitHub Pages:
  - `ota/test`: every new release, for phones with Test updates on
    (Settings, Developer options).
  - `ota/stable`: the release named in the `STABLE` file, for everyone.
- The web installer always flashes the **stable** image, so a fresh
  install and an OTA update give the same version.
- A release is built by changing `RELEASE`. It lands on test only.
  It moves to stable when the owner writes its version in `STABLE`,
  after trying it on a real phone. Nothing else promotes a build.
- Packages and index are signed with one key. The private half exists
  only as the `CHEIP_APK_KEY` secret of `cheipstudio-cmyk/cheip-os`.
  The public half is `keys/cheip-os.rsa.pub`, installed on every phone.

## With more devices

Cheip OS splits into two layers, published separately:

| Layer | What | Published at |
|---|---|---|
| Common | `cheip-shell`, `postmarketos-ui-cheip`, the Store apps | `ota/<channel>/<arch>/` |
| Device | kernel, device package, boot files, firmware helpers, audio config | `ota/<channel>/devices/<codename>/<arch>/` |

- Each phone lists both repositories in `/etc/apk/repositories` and keeps
  its codename in `/etc/cheip/device`. `cheip-helper channel` switches both
  lines together.
- Each device has its own `manifest.json` next to its packages and its own
  installer image under `site/os/<codename>/`.
- One version number for the whole system. A release builds the common
  packages once per architecture and the device packages for every device
  whose folder in `devices/` changed (the others are reused).

### Device status

Every device folder has a `device.json` with a `status`:

| Status | Channel | Installer |
|---|---|---|
| `port` | test only | hidden, install by hand |
| `preview` | test only | listed as Preview |
| `ready` | test and stable | listed |

A device moves up only with the owner's approval, after its maintainer has
run the release on real hardware and filled in what works.

### Promotion to stable

1. A release goes to `test` for every device.
2. Each maintainer installs it and reports on the release issue.
3. The owner writes the version in `STABLE`. All `ready` devices move to it
   together. A device that fails stays on its previous stable kernel
   (pinned in its `device.json`) until fixed.

## Forks

Forking is welcome and the license allows it. To keep phones safe:

- A fork can't sign with the official key, so phones running official
  builds never install a fork's packages, and the other way round.
- A fork that publishes its own builds generates its own key
  (`scripts/gen-key.sh`), sets it as its own `CHEIP_APK_KEY` secret and
  points `DEFAULT_MANIFEST` in `shell/src/update.rs` and the repository in
  `packaging/postmarketos-ui-cheip/postmarketos-ui-cheip.post-install`
  at its own Pages URL. Without the secret, the release workflow uses a
  throwaway key, which is fine for test builds.
- Builds from a fork must say they are unofficial.
- To reach everyone through the official installer and OTA, send the port
  upstream as a pull request (see [PORTING.md](PORTING.md)).

## What still has to be built

The per-device split goes in with the second device:

- [ ] `devices/<codename>/` read by `release.yml` as a build matrix
- [ ] `ota/<channel>/devices/<codename>/` in `pages.yml`
- [ ] second repository line and `/etc/cheip/device` in the post-install
- [ ] per-device installer image and manifest in `site/app.js`
- [ ] the Lumia 735 moved into `devices/microsoft-superman-lte/`

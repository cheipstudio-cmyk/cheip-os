# Cheip OS: what's next

Updated with every request. Order = priority.

## 1. Fluidity (in progress)
- [ ] GPU at 450 MHz (kernel patch in 0.4.85): measure open/close app fps
- [ ] If still under 60: lighter frames (wallpaper on a display plane, fewer full-screen layers, home pages as ready-made pictures while swiping)
- [ ] Fast shell builds to the phone (shell-dev prerelease) for quick fps tests

## 2. Reliability
- [ ] Boot with the USB cable attached stays black: save the early boot log, find where it stops
- [ ] Updates: progress bar, kernel included, boot files kept (0.4.84/0.4.85): verify on the phone
- [ ] Wi-Fi list text sometimes cut (glitch), needs a photo when it happens

## 2b. Boot
- [ ] "Restart into Windows" must be one time only (now it switches the default for good)
- [x] Cheip OS logo during boot instead of kernel text (Plymouth theme, held until the shell draws). Debug: touch /var/lib/cheip/verbose-boot
- [ ] Nicer boot menu

## 3. System apps
- [x] Copy, cut, paste, select all (keyboard edit bar), to test on the phone
- [x] New contact: country prefix (+39 default, searchable list), to test
- [x] New message: contact list with search as soon as it opens, to test
- [x] One fixed status bar over apps (it moved and redrew with every page)
- [ ] All system apps at the level of Clock (Material 3 Expressive)

## 4. Platform
- [ ] Compositor (shell as Wayland compositor)
- [ ] System apps as separate packages: update and uninstall one by one from Cheip Store (Phone, Messages, Settings, Files, Store fixed)
- [ ] Cheip Store with utility apps
- [ ] Real browser with tabs and downloads
- [ ] Android apps (Waydroid, 32-bit ARM image), APK install, notifications in the shade (bridge + microG for push)
- [ ] File transfer PC <-> phone (USB MTP or a small Windows tool)
- [ ] Audio (WCD9306, no Linux driver)

## Site
- [ ] Real photos of the 735 (from Eugenio) for the shop
- [ ] Check the demo in the Lumia mockup on Android and iPhone (touch position)

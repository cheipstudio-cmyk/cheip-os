# Cheip OS: what's next

Updated with every request. Order = priority.

## 1. Fluidity (in progress)
- [x] Skia renderer on the MDP pipe (cpu per frame 23 -> 13 ms measured); releases ship it cross-compiled
- [ ] Touch events late while drawing (libinput lag 50-180 ms): input on its own thread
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
- [x] Compositor (shell as Wayland compositor, smithay thread, shm + linear dmabuf): tested on PC with weston-terminal, to test on the phone
- [x] System apps: remove and put back from the Store (Phone, Messages, Settings, Files, Store fixed)
- [x] Cheip Store: F-Droid apps (32-bit), system apps remove/put back, phones. System apps stay in the shell (fluid), updated with it (Eugenio chose this)
- [x] Real browser: Firefox ESR with the mobile config, in the compositor (keyboard button until text-input is done). To test on the phone
- [x] Android: set up from Settings (Waydroid ARM image download), apps open in their own windows. To test on the phone
- [ ] Android: APK install from Files/Store, notifications in the shade (bridge + microG for push), GPU buffers (tiled dmabuf via EGL)
- [x] File transfer PC <-> phone: MTP over the cable (umtprd). To test on the phone
- [ ] Audio (WCD9306, no Linux driver): speaker, earpiece, headphones, microphone (calls and voice messages)
- [ ] Modem: SMS, then calls (voice through the audio path)
- [ ] Sensors: proximity (screen off at the ear in calls), ambient light (auto brightness), accelerometer (rotation). Check which chips the 735 has and the drivers
- [ ] Camera (rear and front): check mainline support for the MSM8226 camera block and the sensors
- [ ] Android sees the hardware like on a phone: sensors (waydroid-sensors), microphone, camera, location
- [ ] Android notifications in the shade; microG optional in Settings (push notifications without Google)
- [ ] Update channels: "test" only on Eugenio's phone, "stable" for everyone only after his OK. Site online when audio, calls and sensors work

## Site
- [ ] Real photos of the 735 (from Eugenio) for the shop
- [ ] Check the demo in the Lumia mockup on Android and iPhone (touch position)

# Cheip OS changelog

## 0.4.84
- GPU at its full speed: the graphics clock is now really set to 450 MHz (it stayed at the value left by the boot)

## 0.4.83
- Updates never leave the phone without its Lumia setup: the boot files (device tree for 4 cores, GPU and Wi-Fi, boot options) are put back after every update, before every restart and at boot
- Update download: the package missing from the update channel is published where the phone looks for it

## 0.4.82
- Opening an app: the window grows from the icon with the app's icon on its background, the app appears once full screen. Much lighter for the GPU
- Closing an app and the multitasking: the window moves as a picture of the app
- The home under an app is dimmed with one layer instead of being redrawn semi-transparent

## 0.4.81
- The clock survives restarts and is set from the internet: websites open right after every restart
- No more reading of the charger registers at boot (it slowed the start)

## 0.4.80
- Wi-Fi freeze fixed: the Lumia Wi-Fi chip cannot search for networks while connected, and that hung the whole phone. No more searches while connected
- Battery reaches 100%
- Lighter over-the-air update (only the Cheip OS packages)
- Wi-Fi page: list hidden when Wi-Fi is off, Scanning and Connecting with moving dots, "Connected to" the network
- The Wi-Fi password is no longer visible to other programs

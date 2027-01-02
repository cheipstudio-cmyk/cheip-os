#!/usr/bin/env python3
"""A50 hardware fallbacks for cheip-shell (flashlight + vibration).
Usage: a50_patch.py <cheip-os checkout>. Idempotent. Prints a WARNING and skips a patch if upstream code changed."""
import sys

r = sys.argv[1] + "/shell/src/"


def patch(fn, marker, old, new, label):
    t = open(r + fn).read()
    if marker in t:
        print("already patched:", label)
        return
    if old not in t:
        print("WARNING: pattern not found, skipped:", label)
        return
    open(r + fn, "w").write(t.replace(old, new, 1))
    print("patched:", label)


# 1. torch: Samsung has no /sys/class/leds/*torch*; the flash is /sys/class/camera/flash/rear_flash
patch(
    "system.rs",
    "A50_TORCH_FALLBACK",
    '''        let _ = fs::write(d.join("brightness"), if on { max } else { "0".into() });
    }
}''',
    '''        let _ = fs::write(d.join("brightness"), if on { max } else { "0".into() });
        return;
    }
    // A50_TORCH_FALLBACK: Samsung camera flash node (Galaxy A50 and other Exynos Samsung phones)
    let p = "/sys/class/camera/flash/rear_flash";
    if Path::new(p).exists() {
        let _ = fs::write(p, if on { "1" } else { "0" });
    }
}''',
    "torch fallback",
)

# 2. vibration: no FF_RUMBLE device on Samsung; use timed_output
patch(
    "feedback.rs",
    "A50_VIB_FALLBACK",
    '''                        if motor.is_none() {
                            motor = crate::evdev_lite::enumerate().into_iter().find(|d| d.has_rumble());
                        }
                        if let Some(d) = motor.as_mut() {
                            if !d.rumble(ms) {
                                motor = None;
                            }
                        }''',
    '''                        if motor.is_none() && !no_ff {
                            motor = crate::evdev_lite::enumerate().into_iter().find(|d| d.has_rumble());
                            if motor.is_none() {
                                no_ff = true;
                            }
                        }
                        if let Some(d) = motor.as_mut() {
                            if !d.rumble(ms) {
                                motor = None;
                            }
                        } else {
                            // A50_VIB_FALLBACK: Samsung timed_output vibrator
                            let _ = std::fs::write("/sys/class/timed_output/vibrator/enable", ms.to_string());
                        }''',
    "vibration fallback (loop)",
)
patch(
    "feedback.rs",
    "let mut no_ff",
    '''                    let mut motor: Option<crate::evdev_lite::Device> = None;
                    while let Ok(mut ms) = rx.recv() {''',
    '''                    let mut motor: Option<crate::evdev_lite::Device> = None;
                    let mut no_ff = false;
                    while let Ok(mut ms) = rx.recv() {''',
    "vibration fallback (state)",
)

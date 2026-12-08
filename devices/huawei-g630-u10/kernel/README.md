# Kernel directory — intentionally empty of patches/config additions

There are **no numbered patches and no `*.config` additions** in this folder, on purpose.

Cheip OS runs on a **mainline** Linux kernel with DRM/KMS and Mesa (see `../../docs/PORTING.md`). For the MSM8610 / G630-U10 there is no such kernel to patch:

- `torvalds/linux` contains no `msm8610`, `msm8212` or `msm8x12` device tree.
- There is no postmarketOS `qcom-msm8610-g630-u10` package and no `linux-postmarketos-qcom-msm8610` kernel.
- The only available kernel source is the downstream Huawei `kernel/huawei/msm8610/` Linux 3.4 tree, which cannot run Cheip OS.
- `lk2nd` has no msm8610 target, and no bootloader unlock path is verified.

Writing speculative DTS or driver patches here would imply a working base and a verified port that do not exist; it would be misleading. This folder therefore contains only this explanation. Nothing here has been tested on hardware.

## Required convention when a real port eventually starts

Follow `docs/PORTING.md`: each fix becomes a separate, numbered kernel patch in this directory, named with four digits followed by a hyphen and a description, for example `0001-ARM-qcom-msm8610-add-G630-U10-dts.patch`. The `tools/device_check.py` rule rejects any `kernel/*.patch` whose name does not start with `\d{4}-`. Each patch needs a header stating what it does and why; generic fixes belong upstream. Do not add private keys, vendor blobs, firmware images or ROM images here.

Until a mainline MSM8610 base, DRM/KMS and a boot chain exist, this port remains `status: port`, `install: blocked`, `works: []`.

# Device-scoped changes — Huawei Ascend G630-U10

## port1 — documentation-only port candidate

- Base Cheip OS version: **0.6.34** (same as repository `RELEASE` and `STABLE`).
- Added a best-effort, explicitly **non-bootable** port candidate for firmware build
  `G630-U10V100R001C00B119`. Files added:
  `device.json`, `install.json`, `README.md`, `RESEARCH.md`, `CHANGES.md`,
  `PORT_VERSION`, `build.sh`, `kernel/README.md` (placeholder, no patches),
  `INSTALL.md` (backup-only, examples not executed).
- Recorded evidence from the supplied stock ROM and community recovery in
  `RESEARCH.md`, including the added panel-selection and touch-controller
  evidence rows (multi-vendor panel/touch, unit-dependent), separating verified
  facts from inferences.
- `status: port`, `works: []`, `install: blocked`, `pmos_device: qcom-msm8610-g630-u10`
  marked as intended/aspirational. No `tested` field was added.
- `install.json` provides a backup-only procedure and instructs the user not to flash
  any file. No vendor blob, firmware binary, ROM image or private key was added.
- `build.sh` defaults to a preflight blocker report and refuses artifact mode.

**No global `RELEASE` / `STABLE` change. No hardware verification, no boot attempt,
no verified release.** This entry must not be read as claiming the device boots.

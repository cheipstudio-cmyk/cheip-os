#!/bin/sh
# apply.sh <path-to-cheip-os-checkout>: adds the A50 backend (feature `a50`) to cheip-shell without touching anything else
set -e
R="$1"; D="$(cd "$(dirname "$0")" && pwd)"
[ -f "$R/shell/Cargo.toml" ] || { echo "usage: apply.sh <cheip-os dir>"; exit 1; }
cp "$D/a50_backend.rs" "$R/shell/src/a50_backend.rs"
python3 - "$R" <<'PY'
import sys, re
r = sys.argv[1] + "/shell/"
t = open(r + "Cargo.toml").read()
if "\na50 = [" not in t:
    t = t.replace("[features]\n", "[features]\n# Samsung Galaxy A50: software renderer into an ION buffer shown through DECON, no DRM\na50 = [\"native\", \"slint/renderer-software\", \"slint/software-renderer-path\", \"dep:i-slint-core\"]\n", 1)
open(r + "Cargo.toml", "w").write(t)
l = open(r + "src/lib.rs").read()
if "a50_backend" not in l:
    l = '#[cfg(feature = "a50")]\npub mod a50_backend;\n' + l
open(r + "src/lib.rs", "w").write(l)
m = open(r + "src/main.rs").read()
if "a50_backend" not in m:
    m = m.replace("    cheip_shell::controller::display_size_env();\n", '    #[cfg(feature = "a50")]\n    cheip_shell::a50_backend::init()?;\n    cheip_shell::controller::display_size_env();\n', 1)
open(r + "src/main.rs", "w").write(m)
print("patched")
PY
# A50 hardware fallbacks (flashlight, vibration); warns and continues if upstream code changed
python3 "$D/a50_patch.py" "$R"

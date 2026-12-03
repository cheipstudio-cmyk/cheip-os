#!/usr/bin/env python3
"""Lumia 735 additions to the upstream device tree, applied to the compiled DTB.

Usage: dtb-lumia.py in.dtb out.dtb

1. All four cores: the Windows Phone UEFI parks CPU1-3 with the parking
   protocol (mailbox 0x301000 + n * 0x1000, from the MSM8x26 Lumia ACPI MADT).
   The MPPark memory stays reserved so Linux never overwrites the parked cores.
2. Wi-Fi: the msm8226 dtsi already describes the Pronto core and the WCN3660
   radio but leaves them disabled. Enable them with the PM8226 supplies used by
   the reference design (same as other MSM8926 phones) and the firmware the
   cheip-firmware service copies from the Windows partition.
"""
import os
import re
import subprocess
import sys

FIRMWARE = "qcom/msm8926/microsoft/superman/wcnss.mbn"
ADSP_FIRMWARE = "qcom/msm8926/microsoft/superman/adsp.mbn"


def block(dts, start):
    """End index (after the closing '};') of the node whose '{' is at or after start."""
    i = dts.index("{", start)
    depth = 0
    for j in range(i, len(dts)):
        if dts[j] == "{":
            depth += 1
        elif dts[j] == "}":
            depth -= 1
            if depth == 0:
                return j + 2
    raise ValueError("unbalanced node")


def set_prop(body, name, value):
    """Set or add 'name = value;' right inside the node text body (first level only)."""
    head_end = body.index("{") + 1
    # only look at properties before the first child node
    first_child = re.search(r"\n\t+[\w@,.-]+ \{", body[head_end:])
    limit = head_end + (first_child.start() if first_child else len(body))
    pat = re.compile(r"\n(\t+)" + re.escape(name) + r"( = [^;]*)?;")
    m = pat.search(body, head_end, limit)
    line = f"{name} = {value};" if value is not None else f"{name};"
    if m:
        return body[: m.start()] + f"\n{m.group(1)}{line}" + body[m.end():]
    indent = re.match(r"\n(\t+)", body[head_end:])
    ind = indent.group(1) if indent else "\t"
    return body[:head_end] + f"\n{ind}{line}" + body[head_end:]


def edit_node(dts, header_regex, fn, start=0):
    m = re.compile(header_regex, re.M).search(dts, start)
    if not m:
        raise SystemExit(f"node not found: {header_regex}")
    end = block(dts, m.start())
    return dts[: m.start()] + fn(dts[m.start():end]) + dts[end:], m.start()


def main():
    src, dst = sys.argv[1], sys.argv[2]
    dts = subprocess.run(["dtc", "-q", "-I", "dtb", "-O", "dts", src], check=True, capture_output=True, text=True).stdout

    used = {int(x, 16) for x in re.findall(r"phandle = <0x([0-9a-f]+)>", dts)}
    nxt = max(used or {0}) + 1

    # --- 1. SMP through the parking protocol --------------------------------
    for n in range(4):
        def cpu(body, n=n):
            body = set_prop(body, "enable-method", '"microsoft,parking-protocol"')
            return set_prop(body, "cpu-release-addr", f"<{0x301000 + n * 0x1000:#x}>")
        dts, _ = edit_node(dts, rf"^\t\tcpu@{n} \{{", cpu)
    if "mppark@300000" not in dts:
        dts, _ = edit_node(dts, r"^\treserved-memory \{", lambda b: b[:-3] + "\n\t\tmppark@300000 {\n\t\t\treg = <0x300000 0x40000>;\n\t\t\tno-map;\n\t\t};\n\t};\n")

    # --- 2. Wi-Fi (Pronto + WCN3660) ----------------------------------------
    # Phandles of the PM8226 LDOs in the RPM regulators node
    reg_start = dts.index("qcom,rpm-pm8226-regulators")
    reg_node_start = dts.rfind("regulators {", 0, reg_start)
    reg_end = block(dts, reg_node_start)
    # Windows (DSDT, \_SB.RIVA power votes) also keeps L13 at 1.8 V for the
    # Wi-Fi chip; the Linux DT leaves it out, so add it
    if not re.compile(r"^\t+l13 \{", re.M).search(dts, reg_node_start, reg_end):
        l8 = re.compile(r"^(\t+)l8 \{", re.M).search(dts, reg_node_start, reg_end)
        ind = l8.group(1)
        node = (f"{ind}l13 {{\n{ind}\tregulator-min-microvolt = <1800000>;\n"
                f"{ind}\tregulator-max-microvolt = <1800000>;\n{ind}\tregulator-always-on;\n{ind}}};\n")
        dts = dts[: l8.start()] + node + dts[l8.start():]
        reg_end += len(node)
    ph = {}
    for ldo in ["l3", "l6", "l8", "l10", "l16", "l24"]:
        m = re.compile(rf"^(\t+){ldo} \{{", re.M).search(dts, reg_node_start, reg_end)
        if not m:
            raise SystemExit(f"regulator {ldo} missing")
        end = block(dts, m.start())
        body = dts[m.start():end]
        p = re.search(r"phandle = <0x([0-9a-f]+)>", body)
        if p:
            ph[ldo] = int(p.group(1), 16)
        else:
            ph[ldo] = nxt
            nxt += 1
            body = set_prop(body, "phandle", f"<{ph[ldo]:#x}>")
            dts = dts[: m.start()] + body + dts[end:]
            reg_end += len(body) - (end - m.start())

    def pronto(body):
        body = set_prop(body, "status", '"okay"')
        body = set_prop(body, "firmware-name", f'"{FIRMWARE}"')
        body = set_prop(body, "vddmx-supply", f"<{ph['l3']:#x}>")
        body = set_prop(body, "vddpx-supply", f"<{ph['l6']:#x}>")
        i = body.index("iris {")
        e = block(body, i)
        iris = body[i:e]
        iris = set_prop(iris, "vddxo-supply", f"<{ph['l10']:#x}>")
        iris = set_prop(iris, "vddrfa-supply", f"<{ph['l24']:#x}>")
        iris = set_prop(iris, "vddpa-supply", f"<{ph['l16']:#x}>")
        # Lumia 735 Wi-Fi is single band 2.4 GHz: WCN3620, 19.2 MHz XO (the
        # SoC default "wcn3660a" programs the 48 MHz XO). Digital rail 1.8 V
        # like the other WCN3620 phones, from L8 (Windows votes L8 and L13)
        iris = set_prop(iris, "compatible", '"qcom,wcn3620"')
        iris = set_prop(iris, "vdddig-supply", f"<{ph['l8']:#x}>")
        body = body[:i] + iris + body[e:]
        i = body.index("wcnss {")
        e = block(body, i)
        body = body[:i] + set_prop(body[i:e], "status", '"okay"') + body[e:]
        return body

    dts, _ = edit_node(dts, r"^\t\tremoteproc@fb204000 \{", pronto)

    # --- 2b. Charger: the same settings as the other MSM8226 phones upstream --
    # Without them the PMIC keeps what Windows left, including a minimum input
    # voltage that makes it throttle the charger current to almost nothing.
    # Values from Nokia's own charging profile for the BV-T5A (EFIESP
    # battery.json / BATTERY.PROVISION): VBAT max 4350 mV, IBAT max 1100 mA,
    # 1050 mA between 10 and 45 C, input collapse limit 4300 mV. The stop
    # voltage is kept at 4300 mV (about 98%) in case the battery is not original.
    def charger(body):
        body = set_prop(body, "qcom,fast-charge-safe-voltage", "<4350000>")
        body = set_prop(body, "qcom,fast-charge-high-threshold-voltage", "<4300000>")
        body = set_prop(body, "qcom,fast-charge-safe-current", "<1050000>")
        body = set_prop(body, "qcom,auto-recharge-threshold-voltage", "<4200000>")
        body = set_prop(body, "qcom,minimum-input-voltage", "<4300000>")
        body = set_prop(body, "qcom,fast-charge-current-limit", "<1000000>")
        return set_prop(body, "usb-charge-current-limit", "<1000000>")
    dts, _ = edit_node(dts, r"^\t+charger@1000 \{", charger)

    # --- 3. Real battery voltage (VBAT_SNS) for the battery level -----------
    # Upstream only lists vph_pwr, the system rail: on the charger it reads the
    # charger output instead of the battery, so the level was guesswork.
    if "vbat_sns" not in dts:
        def vadc(body):
            return body[:-3] + "\n\t\t\t\t\tchannel@6 {\n\t\t\t\t\t\treg = <0x06>;\n\t\t\t\t\t\tqcom,pre-scaling = <0x01 0x03>;\n\t\t\t\t\t\tlabel = \"vbat_sns\";\n\t\t\t\t\t};\n\t\t\t\t};\n"
        dts, _ = edit_node(dts, r"^\t+adc@3100 \{", vadc)

    # --- 3b. CPU up to 1.19 GHz (MSM8926): upstream stops the table at
    # 787.2 MHz although the A7 PLL table goes to 1.4 GHz. The shell caps the
    # speed at 787.2 MHz again at boot until /var/lib/cheip/cpu-fast exists
    # (tested on the phone first: a wrong voltage would hang it)
    # --- 3b'. Overclock (0.6.13): 1.3, 1.4, 1.5 and 1.6 GHz as "turbo" steps (the
    # A7 PLL table in the same device tree goes to 1.78 GHz). The kernel
    # only uses them while cpufreq boost is on (Settings > System > Overclock);
    # off by default, and the shell turns it off again after a crash
    def cpu_opp(body):
        for hz in (998400000, 1094400000, 1190400000):
            if f"opp-{hz} " not in body:
                body = body[:-3] + f"\n\t\topp-{hz} {{\n\t\t\topp-hz = <0x00 {hz:#x}>;\n\t\t}};\n\t}};\n"
        for hz in (1305600000, 1401600000, 1497600000, 1593600000):
            if f"opp-{hz} " not in body:
                body = body[:-3] + f"\n\t\topp-{hz} {{\n\t\t\topp-hz = <0x00 {hz:#x}>;\n\t\t\tturbo-mode;\n\t\t}};\n\t}};\n"
        return body
    try:
        dts, _ = edit_node(dts, r"^\topp-table-cpu \{", cpu_opp)
    except (Exception, SystemExit) as e:  # never lose SMP and Wi-Fi over this
        print(f"CPU OPP not added: {e}", file=sys.stderr)

    # --- 3b''. Deep sleep (opt-in, Settings > System): the CPU cores power
    # down when idle (SPM "standalone power collapse") instead of only
    # waiting for interrupts. The SAW nodes are already in the tree; this adds
    # the idle state. Off by default and off again by itself after a crash
    if os.path.exists("/var/lib/cheip/deepsleep") and "qcom,idle-state-spc" not in dts:
        spc_ph = max(used | {0x100}) + 0x50
        used.add(spc_ph)
        def cpus(body):
            body = body[:-3] + (f"\n\t\tidle-states {{\n\t\t\tspc {{\n\t\t\t\tcompatible = \"qcom,idle-state-spc\";\n"
                                f"\t\t\t\tentry-latency-us = <0x96>;\n\t\t\t\texit-latency-us = <0xc8>;\n"
                                f"\t\t\t\tmin-residency-us = <0x7d0>;\n\t\t\t\tphandle = <{spc_ph:#x}>;\n\t\t\t}};\n\t\t}};\n") + body[-3:]
            return re.sub(r"(\n(\t\t)cpu@[0-3] \{)", lambda m: m.group(1) + f"\n\t\t\tcpu-idle-states = <{spc_ph:#x}>;", body)
        try:
            dts, _ = edit_node(dts, r"^\tcpus \{", cpus)
        except (Exception, SystemExit) as e:
            print(f"deep sleep not added: {e}", file=sys.stderr)
    elif not os.path.exists("/var/lib/cheip/deepsleep") and "qcom,idle-state-spc" in dts:
        dts = re.sub(r"\n\t*cpu-idle-states = <0x[0-9a-f]+>;", "", dts)
        dts = re.sub(r"\n\t*idle-states \{\s*spc \{[^}]*\};\s*\};", "", dts)

    # --- 3d. The other two I2C buses Windows uses (BLSP1 QUP4 and QUP5): on,
    # so the light and proximity sensor can be found (Settings, scan on boot)
    for addr in ("f9926000", "f9927000"):
        try:
            dts, _ = edit_node(dts, rf"^\t\ti2c@{addr} \{{", lambda b: set_prop(b, "status", '"okay"'))
        except (Exception, SystemExit) as e:
            print(f"i2c {addr} not enabled: {e}", file=sys.stderr)

    # --- 3c. Touchscreen: give the Synaptics chip time after power on. Without
    # it the first read after a warm reboot got no answer (-ENXIO) and there
    # was no touch at all until a cold start
    try:
        dts, _ = edit_node(dts, r"^\t+touchscreen@4b \{", lambda b: set_prop(b, "syna,startup-delay-ms", "<0xc8>"))
    except (Exception, SystemExit) as e:
        print(f"touch delay not added: {e}", file=sys.stderr)

    # --- 4. GPU: Adreno 305B, render only -------------------------------------
    # MDSS stays off (the screen is the UEFI framebuffer); the kernel patch
    # 0002 registers the GPU as a headless msm device
    # Graphics overclock (Settings > System > Overclock, applied at the next
    # restart): the Adreno 305 core clock comes from the RPM; one step above
    # the stock 450 MHz. Off again by itself after a crash (cheip-helper)
    def gpu(b):
        b = set_prop(b, "status", '"okay"')
        if os.path.exists("/var/lib/cheip/oc-gpu") and "opp-533333333" not in b:
            i = b.index("opp-table {")
            e = block(b, i)
            t = b[i:e]
            t = t[:-3] + "\n\t\t\t\topp-533333333 {\n\t\t\t\t\topp-hz = <0x00 0x1fca0555>;\n\t\t\t\t};\n" + t[-3:]
            b = b[:i] + t + b[e:]
        elif not os.path.exists("/var/lib/cheip/oc-gpu") and "opp-533333333" in b:
            # overclock switched off: the extra step goes away again
            b = re.sub(r"\n\t*opp-533333333 \{[^}]*\};", "", b)
        return b
    try:
        dts, _ = edit_node(dts, r"^\t\tgpu@fdb00000 \{", gpu)
    except (Exception, SystemExit) as e:
        print(f"GPU overclock not added: {e}", file=sys.stderr)
        dts, _ = edit_node(dts, r"^\t\tgpu@fdb00000 \{", lambda b: set_prop(b, "status", '"okay"'))

    # --- 5. Audio DSP (LPASS / ADSP) and its APR services ---------------------
    # The msm8226 dtsi describes the ADSP but leaves it disabled. Windows keeps
    # its firmware (qcadsp8626.mbn) in MainOS: cheip-firmware copies it. The
    # codec (WCD9306) sits behind it on SLIMbus (DSDT \_SB.ADSP.SLM1 at
    # 0xfe12f000, IRQ 163), so the DSP and APR have to run first.
    try:
        def adsp(body):
            body = set_prop(body, "status", '"okay"')
            body = set_prop(body, "firmware-name", f'"{ADSP_FIRMWARE}"')
            i = body.index("smd-edge {")
            e = block(body, i)
            edge = body[i:e]
            if "apr {" not in edge:
                apr = ("\n\t\t\t\tapr {\n"
                       "\t\t\t\t\tcompatible = \"qcom,apr-v2\";\n"
                       "\t\t\t\t\tqcom,smd-channels = \"apr_audio_svc\";\n"
                       "\t\t\t\t\tqcom,domain = <0x04>;\n"
                       "\t\t\t\t\t#address-cells = <0x01>;\n"
                       "\t\t\t\t\t#size-cells = <0x00>;\n"
                       "\t\t\t\t\tservice@3 {\n"
                       "\t\t\t\t\t\treg = <0x03>;\n"
                       "\t\t\t\t\t\tcompatible = \"qcom,q6core\";\n"
                       "\t\t\t\t\t};\n"
                       # 0.6.13: the Windows ADSP firmware answers APR (q6core
                       # came up on the phone), so the audio services follow:
                       # front end streams (asm), routing (adm), ports (afe)
                       "\t\t\t\t\tservice@4 {\n"
                       "\t\t\t\t\t\treg = <0x04>;\n"
                       "\t\t\t\t\t\tcompatible = \"qcom,q6afe\";\n"
                       "\t\t\t\t\t\tdais {\n"
                       "\t\t\t\t\t\t\t#address-cells = <0x01>;\n"
                       "\t\t\t\t\t\t\t#size-cells = <0x00>;\n"
                       "\t\t\t\t\t\t\t#sound-dai-cells = <0x01>;\n"
                       "\t\t\t\t\t\t};\n"
                       "\t\t\t\t\t};\n"
                       "\t\t\t\t\tservice@7 {\n"
                       "\t\t\t\t\t\treg = <0x07>;\n"
                       "\t\t\t\t\t\tcompatible = \"qcom,q6asm\";\n"
                       "\t\t\t\t\t\tdais {\n"
                       "\t\t\t\t\t\t\t#address-cells = <0x01>;\n"
                       "\t\t\t\t\t\t\t#size-cells = <0x00>;\n"
                       "\t\t\t\t\t\t\t#sound-dai-cells = <0x01>;\n"
                       "\t\t\t\t\t\t};\n"
                       "\t\t\t\t\t};\n"
                       "\t\t\t\t\tservice@8 {\n"
                       "\t\t\t\t\t\treg = <0x08>;\n"
                       "\t\t\t\t\t\tcompatible = \"qcom,q6adm\";\n"
                       "\t\t\t\t\t\trouting {\n"
                       "\t\t\t\t\t\t\tcompatible = \"qcom,q6adm-routing\";\n"
                       "\t\t\t\t\t\t\t#sound-dai-cells = <0x00>;\n"
                       "\t\t\t\t\t\t};\n"
                       "\t\t\t\t\t};\n"
                       "\t\t\t\t};\n")
                edge = edge[:-3] + apr + edge[-3:]
            return body[:i] + edge + body[e:]
        dts, _ = edit_node(dts, r"^\t\tremoteproc@fe200000 \{", adsp)
        audio = "ADSP + APR"
        # SLIMbus to the WCD9306 codec: the ADSP frames the bus, Linux joins
        # as a satellite through the NGD controller, its messages over BAM.
        # Addresses and interrupts from the downstream msm8226 tree. No
        # codec node yet (the driver is being written): this brings up the
        # bus so the codec shows in /sys/bus/slimbus/devices
        if "qcom,slim-ngd-v1.5.0" not in dts:
            bam_ph = max(used | {0x100}) + 0x40
            used.add(bam_ph)
            def soc(body):
                nodes = (
                    f"\n\t\tdma-controller@fe104000 {{\n"
                    f"\t\t\tcompatible = \"qcom,bam-v1.4.0\";\n"
                    f"\t\t\treg = <0xfe104000 0x20000>;\n"
                    f"\t\t\tinterrupts = <0x00 0xa4 0x04>;\n"
                    f"\t\t\t#dma-cells = <0x01>;\n"
                    f"\t\t\tqcom,ee = <0x01>;\n"
                    f"\t\t\tqcom,num-ees = <0x02>;\n"
                    f"\t\t\tnum-channels = <0x1f>;\n"
                    f"\t\t\tqcom,controlled-remotely;\n"
                    f"\t\t\tphandle = <{bam_ph:#x}>;\n"
                    f"\t\t}};\n"
                    f"\n\t\tslim-ngd@fe12f000 {{\n"
                    f"\t\t\tcompatible = \"qcom,slim-ngd-v1.5.0\";\n"
                    f"\t\t\treg = <0xfe12f000 0x35000>;\n"
                    f"\t\t\tinterrupts = <0x00 0xa3 0x04>;\n"
                    f"\t\t\tdmas = <{bam_ph:#x} 0x03 {bam_ph:#x} 0x04>;\n"
                    f"\t\t\tdma-names = \"rx\", \"tx\";\n"
                    f"\t\t\t#address-cells = <0x01>;\n"
                    f"\t\t\t#size-cells = <0x00>;\n"
                    f"\t\t\tngd@1 {{\n"
                    f"\t\t\t\treg = <0x01>;\n"
                    f"\t\t\t\t#address-cells = <0x02>;\n"
                    f"\t\t\t\t#size-cells = <0x00>;\n"
                    f"\t\t\t}};\n"
                    f"\t\t}};\n"
                )
                return body[:-3] + nodes + body[-3:]
            try:
                dts, _ = edit_node(dts, r"^\tsoc \{", soc)
                audio += " + SLIMbus"
            except (Exception, SystemExit) as e:
                print(f"SLIMbus not added: {e}", file=sys.stderr)
    except (Exception, SystemExit) as e:
        audio = f"no ADSP ({e})"
        print(f"ADSP not enabled: {e}", file=sys.stderr)

    out = subprocess.run(["dtc", "-q", "-I", "dts", "-O", "dtb", "-o", dst, "-"], input=dts, text=True, capture_output=True)
    if out.returncode:
        raise SystemExit(out.stderr)
    print(f"DTB patched: SMP parking protocol, GPU, Wi-Fi pronto enabled (supplies {ph}), {audio}")


if __name__ == "__main__":
    main()

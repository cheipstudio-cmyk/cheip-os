#!/usr/bin/env python3
"""Cheip Store catalog: a curated list of Android apps from F-Droid (newest
build that runs on a 32-bit ARM phone with Android 13), plus the phones sold
in the shop. Written to site/store/catalog.json by the site workflow.
Usage: store-catalog.py OUT.json"""
import json, sys, urllib.request

# (package, category); names, summaries, icons and APKs come from F-Droid
APPS = [
    ("com.aurora.store", "Stores"),
    ("org.schabi.newpipe", "Video"),
    ("org.videolan.vlc", "Video"),
    ("app.organicmaps", "Maps"),
    ("org.telegram.messenger", "Chat"),
    ("im.vector.app", "Chat"),
    ("com.fsck.k9", "Mail"),
    ("de.danoeh.antennapod", "Podcasts"),
    ("org.fossify.gallery", "Photos"),
    ("org.fossify.musicplayer", "Music"),
    ("com.keylesspalace.tusky", "Social"),
    ("org.breezyweather", "Weather"),
    ("com.beemdevelopment.aegis", "Tools"),
    ("org.fdroid.fdroid", "Stores"),
]
PHONES = [
    {"name": "Lumia 735", "price": "€99", "note": "Preorder offer, with a 32 GB card", "url": "https://cheipstudio-cmyk.github.io/cheip-os/#shop"},
    {"name": "Lumia 640", "price": "€89", "note": "With a 32 GB card", "url": "https://cheipstudio-cmyk.github.io/cheip-os/#shop"},
    {"name": "Lumia 650", "price": "€119", "note": "With a 32 GB card", "url": "https://cheipstudio-cmyk.github.io/cheip-os/#shop"},
    {"name": "Lumia 830", "price": "€129", "note": "With a 32 GB card", "url": "https://cheipstudio-cmyk.github.io/cheip-os/#shop"},
]
REPO = "https://f-droid.org/repo"
MAX_SDK = 33  # LineageOS 20 in Waydroid


def text(v, lang="en-US"):
    if isinstance(v, dict):
        return v.get(lang) or v.get("en-US") or next(iter(v.values()), "")
    return v or ""


def main(out):
    idx = json.load(urllib.request.urlopen(REPO + "/index-v1.json", timeout=120))
    apps = {a["packageName"]: a for a in idx["apps"]}
    pkgs = idx["packages"]
    items = []
    for pkg, cat in APPS:
        a = apps.get(pkg)
        if not a:
            print("missing", pkg, file=sys.stderr)
            continue
        ok = []
        for v in pkgs.get(pkg, []):
            nc = v.get("nativecode") or []
            if nc and "armeabi-v7a" not in nc:
                continue
            if int(v.get("minSdkVersion", "1")) > MAX_SDK:
                continue
            ok.append(v)
        if not ok:
            print("no 32-bit build", pkg, file=sys.stderr)
            continue
        v = max(ok, key=lambda v: v["versionCode"])
        loc = a.get("localized", {}).get("en-US", {})
        icon = a.get("icon") or ""
        items.append({
            "id": pkg,
            "name": loc.get("name") or a.get("name") or pkg,
            "summary": loc.get("summary") or a.get("summary") or "",
            "category": cat,
            "version": v.get("versionName", ""),
            "code": v["versionCode"],
            "size": v.get("size", 0),
            "apk": f"{REPO}/{v['apkName']}",
            "sha256": v.get("hash", ""),
            "icon": f"{REPO}/icons-640/{icon}" if icon else "",
        })
    json.dump({"apps": items, "phones": PHONES}, open(out, "w"), indent=1)
    print(len(items), "apps")


if __name__ == "__main__":
    main(sys.argv[1])

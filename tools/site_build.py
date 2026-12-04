#!/usr/bin/env python3
"""Builds the Cheip OS site in English and Italian from one source.

    python3 tools/site_build.py

Writes site/index.html, site/install.html, site/it/index.html and
site/it/install.html. Every sentence is written once in both languages, so a
page is never half translated. The installer's long instructions come from
site/src/install-body.en.html, translated with site/src/it.json: any text
missing from it stops the build with the list.
"""
import html
import json
import os
import re
import sys
from html.parser import HTMLParser

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "site")
SRC = os.path.join(ROOT, "src")
DEVICES = json.load(open(os.path.join(ROOT, "devices.json")))["devices"]
IT = json.load(open(os.path.join(SRC, "it.json")))
GH = "https://github.com/cheipstudio-cmyk/cheip-os"

STAR = ("<svg viewBox='0 0 100 100' aria-hidden='true'><path fill='#9fe0cf' d='"
        + re.search(r'cookie: "([^"]+)"', open(os.path.join(ROOT, "..", "shell", "ui", "shapes.slint")).read()).group(1)
        + "'/></svg>")

STATUS = {
    "ready": ("Ready", "Pronto"),
    "preview": ("Preview", "Anteprima"),
    "next": ("Next", "Il prossimo"),
    "planned": ("Planned", "In programma"),
}


class Page:
    def __init__(self, lang):
        self.lang = lang
        self.up = "../" if lang == "it" else ""

    def t(self, en, it):
        return it if self.lang == "it" else en

    def other(self, name):
        # the same page in the other language
        return ("../" + name) if self.lang == "it" else ("it/" + name)


def head(p, title, desc, extra_css=""):
    canon = "https://cheipstudio-cmyk.github.io/cheip-os/" + ("it/" if p.lang == "it" else "")
    return f"""<!DOCTYPE html>
<html lang="{p.lang}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{html.escape(title)}</title>
<meta name="description" content="{html.escape(desc)}">
<meta name="theme-color" content="#062126">
<link rel="icon" href="{p.up}favicon.svg" type="image/svg+xml">
<link rel="apple-touch-icon" href="{p.up}apple-touch-icon.png">
<link rel="canonical" href="{canon}">
<link rel="alternate" hreflang="en" href="https://cheipstudio-cmyk.github.io/cheip-os/">
<link rel="alternate" hreflang="it" href="https://cheipstudio-cmyk.github.io/cheip-os/it/">
<meta property="og:type" content="website">
<meta property="og:title" content="{html.escape(title)}">
<meta property="og:description" content="{html.escape(desc)}">
<meta property="og:image" content="https://cheipstudio-cmyk.github.io/cheip-os/og.jpg">
<meta name="twitter:card" content="summary_large_image">
<link rel="preconnect" href="https://fonts.googleapis.com">
<link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
<link href="https://fonts.googleapis.com/css2?family=Google+Sans+Flex:opsz,wght,ROND@6..144,300..800,0..100&display=swap" rel="stylesheet">
{extra_css}<link rel="stylesheet" href="{p.up}style.css">
</head>
<body>
"""


def header(p, light=False, here="index.html"):
    lang_label = "English" if p.lang == "it" else "Italiano"
    return f"""<header class="top{' light' if light else ''}"><div class="wrap">
  <a class="brand" href="{p.up}{'it/' if p.lang == 'it' else ''}index.html">{STAR}Cheip OS</a>
  <nav>
    <a class="opt" href="{'index.html' if here != 'index.html' else ''}#devices">{p.t('Devices', 'Dispositivi')}</a>
    <a href="install.html">{p.t('Install', 'Installa')}</a>
    <a class="opt" href="{'index.html' if here != 'index.html' else ''}#build">{p.t('Build with us', 'Partecipa')}</a>
    <a class="opt" href="{GH}">GitHub</a>
    <a class="lang" href="{p.other(here)}" hreflang="{'en' if p.lang == 'it' else 'it'}" onclick="try{{localStorage.setItem('cheip-lang','{'en' if p.lang == 'it' else 'it'}')}}catch(e){{}}">{lang_label}</a>
  </nav>
</div></header>
"""


def footer(p):
    return f"""<footer><div class="wrap">
  <p>{p.t('Made by', 'Fatto da')} <a href="https://cheipstudio.org">Cheip Studio</a>. <a href="{GH}">{p.t('Source on GitHub', 'Codice su GitHub')}</a>, GPL-3.0-or-later. <a href="mailto:cheipstudio@gmail.com">cheipstudio@gmail.com</a></p>
  <p>{p.t('Not affiliated with any phone maker; device names are trademarks of their owners. Experimental software, use it at your own risk.', 'Non affiliato a nessun produttore; i nomi dei dispositivi sono marchi dei rispettivi proprietari. Software sperimentale, usalo a tuo rischio.')}</p>
</div></footer>
"""


LANG_REDIRECT = """<script>
// first visit from an Italian browser: the Italian page
try {
  const pick = localStorage.getItem("cheip-lang");
  if (!pick && (navigator.language || "").toLowerCase().startsWith("it")) location.replace("it/" + location.pathname.split("/").pop() + location.hash);
} catch (e) {}
</script>
"""


def device_list(p):
    rows = []
    for d in DEVICES:
        st = d["status"]
        rows.append(f'<li>{html.escape(d["name"])} <span class="m">{html.escape(d["maker"])}</span>'
                    f'<span class="st {st}">{p.t(*STATUS[st])}</span></li>')
    return "\n        ".join(rows)


def index(p):
    t = p.t
    looks = [
        ("out-front-lock", t("Lock screen", "Schermata di blocco")),
        ("out-front-first-widgets", t("Widgets you move like apps", "Widget che sposti come app")),
        ("out-front-pack1-wp4", t("Your wallpaper, your colours", "Il tuo sfondo, i tuoi colori")),
        ("out-front-new-switcher", t("Recent apps and memory", "App recenti e memoria")),
        ("out-front-light-settings", t("Light or dark", "Chiaro o scuro")),
    ]
    strip = "\n      ".join(f'<figure><img src="{p.up}img/r/{f}.webp" alt="{html.escape(c)}" loading="lazy" width="700" height="1300"><figcaption>{html.escape(c)}</figcaption></figure>' for f, c in looks)
    out = head(p, t("Cheip OS · Recycle your old phone", "Cheip OS · Ricicla il tuo vecchio telefono"),
               t("A new operating system for phones and tablets their makers stopped updating: mainline Linux, a home screen in Rust, updates that keep coming.",
                 "Un sistema operativo nuovo per telefoni e tablet che il produttore ha smesso di aggiornare: Linux mainline, una home in Rust, aggiornamenti che continuano."))
    out += (LANG_REDIRECT if p.lang == "en" else "") + header(p)
    out += f"""<main>
<section class="hero dark">
  <div class="wrap">
    <div>
      <h1>{t('<span>Recycle</span><span>your old</span><span>phone.</span>', '<span>Ricicla</span><span>il tuo vecchio</span><span>telefono.</span>')}</h1>
      <p class="lede">{t('A new system for phones their makers stopped updating. Fast on 1 GB, private, updated over the air.', 'Un sistema nuovo per i telefoni che il produttore ha smesso di aggiornare. Veloce con 1 GB, privato, aggiornato via rete.')}</p>
      <div class="btns">
        <a class="btn solid" href="install.html">{t('Install it', 'Installalo')}</a>
        <a class="btn ghost" href="{p.up}demo/">{t('Try it in your browser', 'Provalo nel browser')}</a>
      </div>
      <p class="meta">{t('Free and open source. Version', 'Libero e open source. Versione')} <span id="ver">0.4.88</span>.</p>
    </div>
    <div class="pair">
      <img class="back" src="{p.up}img/r/out-back.webp" alt="" width="1000" height="1700">
      <img class="front" src="{p.up}img/r/out-hero.webp" alt="{t('A grey Lumia 735 running Cheip OS', 'Un Lumia 735 grigio con Cheip OS')}" width="1000" height="1700" fetchpriority="high">
    </div>
  </div>
</section>

<section class="looks dark" id="looks">
  <div class="wrap">
    <h2>{t('It looks like this.', 'Ecco com’è.')}</h2>
    <p class="lede">{t('Real screens from a Lumia 735. Eleven wallpapers, four icon styles, light and dark.', 'Schermate vere da un Lumia 735. Undici sfondi, quattro stili di icone, chiaro e scuro.')}</p>
  </div>
  <div class="strip">
      {strip}
  </div>
</section>

<section class="apps" id="apps">
  <div class="wrap">
    <div>
      <h2>{t('Android and Linux apps, from one Store.', 'App Android e Linux, da un solo Store.')}</h2>
      <ul class="facts">
        <li><b>{t('Its own apps', 'Le sue app')}</b><span>{t('Phone, messages, files, music, weather, notes and the rest, written in Rust. They open at once.', 'Telefono, messaggi, file, musica, meteo, note e le altre, scritte in Rust. Si aprono subito.')}</span></li>
        <li><b>{t('Android apps', 'App Android')}</b><span>{t('Aurora Store, F-Droid, NewPipe, K-9 Mail and more, through Waydroid.', 'Aurora Store, F-Droid, NewPipe, K-9 Mail e altre, tramite Waydroid.')}</span></li>
        <li><b>{t('Linux apps', 'App Linux')}</b><span>{t('Real desktop apps made for phones: Tuba, Dialect, Console, Chess.', 'Vere app desktop fatte per telefono: Tuba, Dialect, Console, Scacchi.')}</span></li>
      </ul>
    </div>
    <div class="duo">
      <img src="{p.up}img/r/out-front-store-android.webp" alt="{t('Store, Android apps', 'Store, app Android')}" loading="lazy" width="700" height="1300">
      <img src="{p.up}img/r/out-front-store-linux.webp" alt="{t('Store, Linux apps', 'Store, app Linux')}" loading="lazy" width="700" height="1300">
    </div>
  </div>
</section>

<section id="devices">
  <div class="wrap">
    <h2>{t('One system for many old devices.', 'Un sistema per tanti vecchi dispositivi.')}</h2>
    <p class="lede">{t('Any phone or tablet with an unlockable bootloader can run Cheip OS. Each one gets its own build, and the installer finds yours on the cable.', 'Qualsiasi telefono o tablet con il bootloader sbloccabile può far girare Cheip OS. Ognuno ha la sua build, e l’installer riconosce il tuo dal cavo.')}</p>
    <ul class="devs">
        {device_list(p)}
    </ul>
    <p class="devnote">{t('Yours is not here?', 'Il tuo non c’è?')} <a href="{GH}/issues/new?template=device.yml">{t('Ask for it', 'Chiedilo')}</a>{t(', or', ', oppure')} <a href="{GH}/blob/main/docs/PORTING.md">{t('port it yourself', 'portalo tu')}</a>.</p>
  </div>
</section>

<section class="shop dark" id="shop">
  <div class="wrap">
    <img src="{p.up}img/r/out-back.webp" alt="{t('The back of a grey Lumia 735', 'Il retro di un Lumia 735 grigio')}" loading="lazy" width="1000" height="1700">
    <div>
      <h2>{t('Get one ready to go.', 'Prendine uno già pronto.')}</h2>
      <p class="lede">{t('A grey Lumia 735 in good shape, bootloader unlocked, Cheip OS installed and Windows Phone still on board. Free updates for as long as it lives.', 'Un Lumia 735 grigio in buono stato, bootloader sbloccato, Cheip OS installato e Windows Phone ancora a bordo. Aggiornamenti gratis per tutta la sua vita.')}</p>
      <div class="sd" role="group" aria-label="microSD">
        <button type="button" data-gb="16" data-eur="89">16 GB</button><button type="button" data-gb="32" data-eur="99" class="on">32 GB</button><button type="button" data-gb="64" data-eur="109">64 GB</button>
      </div>
      <p class="price">€<span id="price">99</span><small>{t('with a', 'con una microSD da')} <span id="sdgb">32</span> {t('GB microSD, shipping included', 'GB, spedizione inclusa')}</small></p>
      <div class="btns"><button class="btn solid" id="preorder-btn" type="button">{t('Preorder', 'Preordina')}</button></div>
      <p class="fine">{t('Wi-Fi, Bluetooth and charging work; sound, calls and camera do not yet. Limited units. After the preorder we email you the payment details; it ships about 15 days after payment.', 'Wi-Fi, Bluetooth e ricarica funzionano; audio, chiamate e fotocamera non ancora. Unità limitate. Dopo il preordine ti mandiamo via email i dati per il pagamento; parte circa 15 giorni dopo il pagamento.')}</p>
    </div>
  </div>
</section>

<section id="build">
  <div class="wrap">
    <h2>{t('Build it with us.', 'Costruiscilo con noi.')}</h2>
    <p class="lede">{t('The code is open. A new phone needs its kernel and nothing else: the system on top is the same everywhere.', 'Il codice è aperto. A un nuovo telefono serve il suo kernel e nient’altro: il sistema sopra è lo stesso ovunque.')}</p>
    <ul class="ways">
      <li><a href="{GH}/blob/main/docs/PORTING.md"><b>{t('Port a device', 'Porta un dispositivo')}</b><span>{t('Another Lumia, an Android phone or a tablet. From an unlocked bootloader to Cheip OS on screen.', 'Un altro Lumia, un telefono Android o un tablet. Dal bootloader sbloccato a Cheip OS sullo schermo.')}</span></a></li>
      <li><a href="{GH}/blob/main/CONTRIBUTING.md"><b>{t('Write a driver', 'Scrivi un driver')}</b><span>{t('Calls and SMS, sound, deep sleep, camera, NFC, wireless charging. Where each one starts and how to test it.', 'Chiamate e SMS, audio, sospensione profonda, fotocamera, NFC, ricarica wireless. Da dove parte ognuno e come provarlo.')}</span></a></li>
      <li><a href="{GH}/blob/main/docs/OTA.md"><b>{t('Updates and forks', 'Aggiornamenti e fork')}</b><span>{t('How every device gets its own updates, and how a port becomes official.', 'Come ogni dispositivo riceve i suoi aggiornamenti, e come un port diventa ufficiale.')}</span></a></li>
    </ul>
    <div class="coffee"><a class="btn" href="https://buymeacoffee.com/M12oPyJwty">{t('Buy me a coffee', 'Offrimi un caffè')}</a><span class="m">{t('One developer, spare time. A coffee pays for test devices.', 'Un solo sviluppatore, nel tempo libero. Un caffè paga i dispositivi di prova.')}</span></div>
  </div>
</section>
</main>
"""
    out += footer(p)
    out += f"""<dialog id="preorder">
  <form id="po-form" method="dialog">
    <h3>{t('Preorder a Lumia 735 with Cheip OS', 'Preordina un Lumia 735 con Cheip OS')}</h3>
    <p class="small" id="po-sub"></p>
    <label>{t('Full name', 'Nome e cognome')}<input name="name" required autocomplete="name"></label>
    <label>Email<input name="email" type="email" required autocomplete="email"></label>
    <label>{t('Address', 'Indirizzo')}<input name="address" required autocomplete="street-address"></label>
    <div class="row">
      <label>{t('City', 'Città')}<input name="city" required autocomplete="address-level2"></label>
      <label>{t('Postal code', 'CAP')}<input name="zip" required autocomplete="postal-code"></label>
    </div>
    <label>{t('Country', 'Paese')}<input name="country" required autocomplete="country-name"></label>
    <p class="small">{t('Your details are used only for this order. Sending opens your email app with the preorder ready to send to cheipstudio@gmail.com.', 'I tuoi dati servono solo per questo ordine. Inviando si apre la tua app email con il preordine pronto da mandare a cheipstudio@gmail.com.')}</p>
    <div class="btns">
      <button class="btn solid" type="submit">{t('Send preorder', 'Invia preordine')}</button>
      <button class="btn ghost" type="button" id="po-cancel">{t('Cancel', 'Annulla')}</button>
    </div>
    <p class="small" id="po-done" hidden>{t('Your email app should be open with the preorder. Press send there to confirm.', 'La tua app email dovrebbe essere aperta con il preordine. Premi invia lì per confermare.')}</p>
  </form>
</dialog>
<script>
(() => {{
  fetch("{p.up}os/manifest.json", {{ cache: "no-cache" }}).then((r) => r.json()).then((m) => {{ if (m.version) document.getElementById("ver").textContent = m.version; }}).catch(() => {{}});
  let sd = {{ gb: 32, eur: 99 }};
  document.querySelectorAll(".sd button").forEach((b) => b.onclick = () => {{
    sd = {{ gb: +b.dataset.gb, eur: +b.dataset.eur }};
    document.querySelectorAll(".sd button").forEach((x) => x.classList.toggle("on", x === b));
    document.getElementById("price").textContent = sd.eur;
    document.getElementById("sdgb").textContent = sd.gb;
  }});
  const dlg = document.getElementById("preorder");
  document.getElementById("preorder-btn").onclick = () => {{
    document.getElementById("po-done").hidden = true;
    document.getElementById("po-sub").textContent = {json.dumps(t('€{e} with a {g} GB microSD, shipping included. We email you the payment details, then it ships within about 15 days.', '€{e} con una microSD da {g} GB, spedizione inclusa. Ti mandiamo via email i dati per il pagamento, poi parte entro circa 15 giorni.'))}.replace("{{e}}", sd.eur).replace("{{g}}", sd.gb);
    dlg.showModal();
  }};
  document.getElementById("po-cancel").onclick = () => dlg.close();
  document.getElementById("po-form").addEventListener("submit", (e) => {{
    e.preventDefault();
    const f = new FormData(e.target);
    const body = `Preorder: Lumia 735 Cheip Edition, grey, ${{sd.gb}} GB microSD (EUR ${{sd.eur}}, shipping included)\\n\\nName: ${{f.get("name")}}\\nEmail: ${{f.get("email")}}\\nAddress: ${{f.get("address")}}\\nCity: ${{f.get("city")}}\\nPostal code: ${{f.get("zip")}}\\nCountry: ${{f.get("country")}}\\n`;
    location.href = "mailto:cheipstudio@gmail.com?subject=" + encodeURIComponent("Preorder Lumia 735 Cheip Edition") + "&body=" + encodeURIComponent(body);
    document.getElementById("po-done").hidden = false;
  }});
}})();
</script>
</body>
</html>
"""
    return out


class Translator(HTMLParser):
    """Copies the HTML, replacing each text node with its Italian version."""

    def __init__(self):
        super().__init__(convert_charrefs=False)
        self.out = []
        self.missing = []
        self.skip = 0

    def handle_starttag(self, tag, attrs):
        self.out.append(self.get_starttag_text())
        if tag in ("script", "style", "code"):
            self.skip += 1

    def handle_startendtag(self, tag, attrs):
        self.out.append(self.get_starttag_text())

    def handle_endtag(self, tag):
        if tag in ("script", "style", "code"):
            self.skip -= 1
        self.out.append(f"</{tag}>")

    def handle_data(self, data):
        s = data.strip()
        if not s or self.skip or not re.search(r"[A-Za-z]{2}", s):
            self.out.append(data)
            return
        if s in IT:
            self.out.append(data.replace(s, IT[s]))
        else:
            self.missing.append(s)
            self.out.append(data)

    def handle_entityref(self, name):
        self.out.append(f"&{name};")

    def handle_charref(self, name):
        self.out.append(f"&#{name};")

    def handle_comment(self, data):
        self.out.append(f"<!--{data}-->")


def install(p):
    t = p.t
    body = open(os.path.join(SRC, "install-body.en.html")).read()
    # the old section heading goes: the page has its own
    body = re.sub(r'<h2>Install it from your browser\.</h2>\s*<p class="lede">.*?</p>', "", body, count=1, flags=re.S)
    if p.lang == "it":
        tr = Translator()
        tr.feed(body)
        if tr.missing:
            print("Missing Italian for:\n  " + "\n  ".join(sorted(set(tr.missing))), file=sys.stderr)
            sys.exit(1)
        body = "".join(tr.out)
    devs = json.dumps([{k: d.get(k) for k in ("id", "name", "maker", "status", "install", "match", "works", "missing")} for d in DEVICES])
    st = json.dumps({k: t(*v) for k, v in STATUS.items()})
    pick = "".join(f'<button type="button" data-id="{d["id"]}">{html.escape(d["name"])}</button>' for d in DEVICES)
    out = head(p, t("Install Cheip OS", "Installa Cheip OS"),
               t("Connect your phone: the installer finds it and puts Cheip OS on it from the browser.", "Collega il telefono: l’installer lo riconosce e ci mette Cheip OS dal browser."),
               f'<link rel="stylesheet" href="{p.up}install.css">\n')
    out += (LANG_REDIRECT if p.lang == "en" else "") + header(p, here="install.html")
    out += f"""<main>
<section class="finder dark">
  <div class="wrap">
    <h1>{t('Which phone is it?', 'Che telefono è?')}</h1>
    <p class="lede">{t('Connect it to the PC with a USB cable and press Find my phone: the installer reads its model and shows what to do for that phone. Chrome or Edge on Windows.', 'Collegalo al PC con un cavo USB e premi Trova il mio telefono: l’installer legge il modello e ti mostra cosa fare per quel telefono. Chrome o Edge su Windows.')}</p>
    <div class="detect">
      <button class="btn solid" id="find" type="button">{t('Find my phone', 'Trova il mio telefono')}</button>
      <span id="find-msg" class="m"></span>
    </div>
    <div class="found" id="found"><h3 id="found-name"></h3><p id="found-text"></p><span class="st" id="found-st"></span></div>
    <p class="lede" style="margin-top:36px">{t('Or pick it:', 'Oppure sceglilo:')}</p>
    <div class="picker" id="picker">{pick}</div>
  </div>
</section>

<section class="devpanel" id="other" hidden>
  <div class="wrap">
    <h2 id="other-name"></h2>
    <p class="lede" id="other-text"></p>
    <div class="btns">
      <a class="btn ink" href="{GH}/issues/new?template=device.yml">{t('Ask for this phone', 'Chiedi questo telefono')}</a>
      <a class="btn ghost" style="color:var(--ink);box-shadow:inset 0 0 0 1.5px var(--line)" href="{GH}/blob/main/docs/PORTING.md">{t('Port it yourself', 'Portalo tu')}</a>
    </div>
  </div>
</section>

<div id="lumia-735-panel" hidden>
<section class="devpanel" style="padding-bottom:0">
  <div class="wrap">
    <h2>Lumia 735</h2>
    <p class="lede">{t('Cheip OS goes on the microSD; Windows Phone stays on the phone and starts from the boot menu. About 20 minutes the first time, then updates arrive by themselves.', 'Cheip OS va sulla microSD; Windows Phone resta sul telefono e parte dal menu di avvio. Circa 20 minuti la prima volta, poi gli aggiornamenti arrivano da soli.')}</p>
    <div class="lists">
      <div><h3>{t('Works', 'Funziona')}</h3><p id="works"></p></div>
      <div><h3>{t('Not yet', 'Non ancora')}</h3><p id="missing"></p></div>
    </div>
  </div>
</section>
{body}
</div>
</main>
"""
    out += footer(p)
    out += f"""<script>
window.CHEIP_LANG = "{p.lang}";
(() => {{
  const DEV = {devs};
  const ST = {st};
  const L = "{p.lang}";
  const $ = (s) => document.getElementById(s);
  const say = {{
    soon: {json.dumps(t('Cheip OS is not ready for this phone yet. Ask for it and you hear first when it is, or help bring it there.', 'Cheip OS non è ancora pronto per questo telefono. Chiedilo e lo saprai per primo, oppure aiuta a portarlo.'))},
    ready: {json.dumps(t('Cheip OS is ready for this phone. Follow the steps below.', 'Cheip OS è pronto per questo telefono. Segui i passaggi qui sotto.'))},
    unknown: {json.dumps(t('This phone is not in the list yet. Ask for it: any phone with an unlockable bootloader can get Cheip OS.', 'Questo telefono non è ancora nella lista. Chiedilo: qualsiasi telefono con bootloader sbloccabile può avere Cheip OS.'))},
    nousb: {json.dumps(t('This browser cannot see USB devices. Open the page in Chrome or Edge on a PC.', 'Questo browser non vede i dispositivi USB. Apri la pagina in Chrome o Edge su un PC.'))},
    none: {json.dumps(t('No phone picked. Connect it with a data cable, unlock it and try again.', 'Nessun telefono scelto. Collegalo con un cavo dati, sbloccalo e riprova.'))},
  }};
  function show(d, how) {{
    document.querySelectorAll("#picker button").forEach((b) => b.classList.toggle("on", d && b.dataset.id === d.id));
    $("lumia-735-panel").hidden = !(d && d.install === "lumia-sd");
    $("other").hidden = !d || d.install === "lumia-sd";
    if (!d) return;
    if (how) {{
      $("found").classList.add("on");
      $("found-name").textContent = d.name;
      $("found-text").textContent = d.status === "ready" ? say.ready : say.soon;
      $("found-st").textContent = ST[d.status];
      $("found-st").className = "st " + d.status;
    }}
    if (d.install === "lumia-sd") {{
      $("works").textContent = d.works[L];
      $("missing").textContent = d.missing[L];
      try {{ localStorage.setItem("cheip-model", JSON.stringify("735")); }} catch (e) {{}}
      const b = document.querySelector('#model-pick button[data-m="735"]');
      if (b) b.click();
      setTimeout(() => $("lumia-735-panel").scrollIntoView({{ behavior: "smooth" }}), 60);
    }} else {{
      $("other-name").textContent = d.name;
      $("other-text").textContent = say.soon;
      setTimeout(() => $("other").scrollIntoView({{ behavior: "smooth" }}), 60);
    }}
    history.replaceState(null, "", "#" + d.id);
  }}
  function match(text) {{
    const s = (text || "").toLowerCase();
    return DEV.find((d) => [...(d.match.usb || []), ...(d.match.fastboot || [])].some((m) => s.includes(m.toLowerCase())));
  }}
  document.querySelectorAll("#picker button").forEach((b) => b.onclick = () => show(DEV.find((d) => d.id === b.dataset.id)));
  $("find").onclick = async () => {{
    if (!navigator.usb) {{ $("find-msg").textContent = say.nousb; return; }}
    try {{
      // Nokia and Microsoft (Lumia), Google (fastboot), Motorola, Samsung, HTC, Qualcomm
      const u = await navigator.usb.requestDevice({{ filters: [0x0421, 0x045e, 0x18d1, 0x22b8, 0x04e8, 0x0bb4, 0x05c6].map((v) => ({{ vendorId: v }})) }});
      const text = [u.manufacturerName, u.productName, u.serialNumber].filter(Boolean).join(" ");
      const d = match(text);
      $("find-msg").textContent = "";
      if (d) show(d, true);
      else {{
        $("found").classList.add("on");
        $("found-name").textContent = u.productName || (u.manufacturerName || "USB") + " " + u.vendorId.toString(16) + ":" + u.productId.toString(16);
        $("found-text").textContent = say.unknown;
        $("found-st").textContent = "";
        $("found-st").className = "";
      }}
    }} catch (e) {{ $("find-msg").textContent = say.none; }}
  }};
  const h = location.hash.slice(1);
  const d0 = DEV.find((d) => d.id === h || (h === "install" && d.id === "lumia-735"));
  if (d0) show(d0);
}})();
</script>
<script type="module" src="{p.up}app.js"></script>
</body>
</html>
"""
    return out


def main():
    for lang in ("en", "it"):
        p = Page(lang)
        d = ROOT if lang == "en" else os.path.join(ROOT, "it")
        os.makedirs(d, exist_ok=True)
        open(os.path.join(d, "index.html"), "w").write(index(p))
        open(os.path.join(d, "install.html"), "w").write(install(p))
    print("site built")


if __name__ == "__main__":
    main()

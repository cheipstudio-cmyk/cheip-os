// The 3D phones of the page: the hero, the tour, the ring of wallpapers, the
// Store pair and the shop. Without WebGL the page still reads (empty boxes)
import { scene, screenTex } from "./phones3d.js";

const R = Math.PI / 180;
const $ = (id) => document.getElementById(id);
const ok = (() => { try { return !!document.createElement("canvas").getContext("webgl2"); } catch { return false; } })();

if (ok) {
  // hero: a Lumia 735 in front of a Moto G and an orange Lumia
  if ($("c-hero")) scene($("c-hero"), {
    tilt: 0.06,
    phones: [
      { model: "motog14", colour: "#1b1c1e", screen: "img/pack3-wp0.webp", pos: [-46, 10, -60], rot: [0, 28 * R, 4 * R] },
      { model: "lumia735", colour: "#f26b21", screen: "img/wp1.webp", pos: [48, 6, -52], rot: [0, -30 * R, -4 * R] },
      { model: "lumia735", colour: "#45b649", screen: "img/first-home.webp", pos: [0, -4, 26], rot: [4 * R, -12 * R, 0] },
    ],
  });

  // tour: one Lumia, the screen follows the chapter, the phone turns a little
  if ($("c-tour")) {
    const shots = ["first-home", "first-custom", "first-widgets", "lock", "new-switcher", "detox-home"];
    shots.forEach((s) => screenTex(`img/${s}.webp`));
    const angles = [-14, 12, -10, 14, -12, 10];
    let want = 0;
    const t = scene($("c-tour"), {
      float: true,
      phones: [{ model: "lumia735", colour: "#45b649", screen: "img/first-home.webp", rot: [4 * R, angles[0] * R, 0] }],
      onFrame: (_, items) => { const p = items[0]; p.rotation.y += (angles[want] * R - p.rotation.y) * 0.06; },
    });
    addEventListener("cheip-chapter", (e) => { want = e.detail; t.setScreen(0, `img/${shots[want]}.webp`); });
  }

  // ring: Lumias and Moto Gs with different wallpapers, turning slowly
  if ($("c-ring")) {
    const list = [
      ["lumia735", "#45b649", "wp1"], ["motog13", "#d23a2f", "pack3-wp0"], ["lumia735", "#f4f6f5", "wp0"], ["motog14", "#1b1c1e", "pack1-wp4"],
      ["lumia735", "#f26b21", "wp3"], ["motog13", "#1e5fb4", "pack2-wp2"], ["lumia735", "#3e4247", "light-home"], ["motog13", "#f2c230", "wp2"],
    ];
    const n = list.length, rad = 190;
    scene($("c-ring"), {
      tilt: 0.2, float: true, spin: 0.22,
      phones: list.map(([model, colour, s], i) => {
        const a = (i / n) * Math.PI * 2;
        return { model, colour, screen: `img/${s}.webp`, pos: [Math.sin(a) * rad, 0, Math.cos(a) * rad], rot: [0, a, 0] };
      }),
    });
  }

  // Store: Android on a Moto G, Linux on a white Lumia
  if ($("c-apps")) scene($("c-apps"), {
    tilt: 0.05,
    phones: [
      { model: "motog14", colour: "#1b1c1e", screen: "img/store-android.webp", pos: [-40, 8, 0], rot: [0, 18 * R, -3 * R] },
      { model: "lumia735", colour: "#f4f6f5", screen: "img/store-linux.webp", pos: [42, -6, 20], rot: [0, -20 * R, 3 * R] },
    ],
  });

  // shop: the phone you buy, turning; drag it, pick its colour
  if ($("c-shop")) {
    const s = scene($("c-shop"), {
      tilt: 0.06, drag: true, spin: 0.35, float: true,
      phones: [{ model: "lumia735", colour: "#45b649", screen: "img/first-home.webp", rot: [0, -20 * R, 0] }],
    });
    addEventListener("cheip-colour", (e) => s.setColour(0, e.detail));
  }
} else {
  document.documentElement.classList.add("no3d");
}

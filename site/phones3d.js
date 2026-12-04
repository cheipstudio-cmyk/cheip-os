// Real phones in 3D for the Cheip OS site: the Lumia 735 and the Moto G
// (2013 and 2014) at their real sizes in millimetres, polycarbonate shells,
// black glass fronts, the screen showing Cheip OS. Where a maker's logo was
// there is a small Cheip star. Each scene draws only while it is on screen.
import * as THREE from "three";
import { RoomEnvironment } from "./vendor/three/RoomEnvironment.js";

const STAR = "M100.00 50.00 L99.70 52.17 L98.86 54.27 L97.57 56.26 L96.02 58.11 L94.40 59.84 L92.90 61.50 L91.68 63.14 L90.84 64.86 L90.38 66.73 L90.25 68.77 L90.34 71.00 L90.47 73.36 L90.47 75.78 L90.17 78.13 L89.47 80.29 L88.30 82.14 L86.68 83.61 L84.68 84.68 L82.42 85.38 L80.04 85.80 L77.68 86.08 L75.48 86.38 L73.48 86.86 L71.73 87.64 L70.18 88.77 L68.77 90.25 L67.40 92.02 L65.98 93.91 L64.43 95.76 L62.69 97.37 L60.77 98.57 L58.68 99.24 L56.49 99.33 L54.27 98.86 L52.09 97.94 L50.00 96.73 L48.02 95.43 L46.13 94.25 L44.30 93.33 L42.45 92.80 L40.54 92.67 L38.50 92.90 L36.32 93.37 L34.02 93.91 L31.64 94.33 L29.27 94.45 L27.03 94.13 L25.00 93.30 L23.27 91.96 L21.87 90.17 L20.79 88.07 L19.96 85.80 L19.28 83.53 L18.59 81.41 L17.78 79.53 L16.71 77.93 L15.32 76.61 L13.62 75.48 L11.64 74.43 L9.53 73.36 L7.44 72.16 L5.55 70.73 L4.04 69.04 L3.02 67.10 L2.55 64.96 L2.63 62.69 L3.16 60.38 L3.98 58.11 L4.91 55.94 L5.75 53.87 L6.33 51.91 L6.54 50.00 L6.33 48.09 L5.75 46.13 L4.91 44.06 L3.98 41.89 L3.16 39.62 L2.63 37.31 L2.55 35.04 L3.02 32.90 L4.04 30.96 L5.55 29.27 L7.44 27.84 L9.53 26.64 L11.64 25.57 L13.62 24.52 L15.32 23.39 L16.71 22.07 L17.78 20.47 L18.59 18.59 L19.28 16.47 L19.96 14.20 L20.79 11.93 L21.87 9.83 L23.27 8.04 L25.00 6.70 L27.03 5.87 L29.27 5.55 L31.64 5.67 L34.02 6.09 L36.32 6.63 L38.50 7.10 L40.54 7.33 L42.45 7.20 L44.30 6.67 L46.13 5.75 L48.02 4.57 L50.00 3.27 L52.09 2.06 L54.27 1.14 L56.49 0.67 L58.68 0.76 L60.77 1.43 L62.69 2.63 L64.43 4.24 L65.98 6.09 L67.40 7.98 L68.77 9.75 L70.18 11.23 L71.73 12.36 L73.48 13.14 L75.48 13.62 L77.68 13.92 L80.04 14.20 L82.42 14.62 L84.68 15.32 L86.68 16.39 L88.30 17.86 L89.47 19.71 L90.17 21.87 L90.47 24.22 L90.47 26.64 L90.34 29.00 L90.25 31.23 L90.38 33.27 L90.84 35.14 L91.68 36.86 L92.90 38.50 L94.40 40.16 L96.02 41.89 L97.57 43.74 L98.86 45.73 L99.70 47.83 Z";

// ---------- shapes ----------
function roundRect(w, h, r) {
  const s = new THREE.Shape();
  const x = -w / 2, y = -h / 2;
  s.moveTo(x + r, y);
  s.lineTo(x + w - r, y); s.quadraticCurveTo(x + w, y, x + w, y + r);
  s.lineTo(x + w, y + h - r); s.quadraticCurveTo(x + w, y + h, x + w - r, y + h);
  s.lineTo(x + r, y + h); s.quadraticCurveTo(x, y + h, x, y + h - r);
  s.lineTo(x, y + r); s.quadraticCurveTo(x, y, x + r, y);
  return s;
}
function starShape(size) {
  const pts = STAR.replace(/[MZ]/g, "").split(" L").map((p) => p.trim().split(" ").map(Number));
  const s = new THREE.Shape();
  pts.forEach(([x, y], i) => {
    const px = (x / 100 - 0.5) * size, py = (0.5 - y / 100) * size;
    i ? s.lineTo(px, py) : s.moveTo(px, py);
  });
  return s;
}
// a slab with rounded corners in plan and rounded edges in profile,
// centred on z = 0, `depth` thick overall
function slab(w, h, depth, corner, edge, segs = 6) {
  const e = Math.min(edge, depth / 2 - 0.05);
  const g = new THREE.ExtrudeGeometry(roundRect(w - 2 * e, h - 2 * e, Math.max(0.5, corner - e)), {
    depth: depth - 2 * e, bevelEnabled: true, bevelThickness: e, bevelSize: e, bevelSegments: segs, curveSegments: 18,
  });
  g.translate(0, 0, -(depth - 2 * e) / 2);
  return g;
}

// ---------- materials ----------
const M = {
  plastic: (c) => new THREE.MeshPhysicalMaterial({ color: c, roughness: 0.42, metalness: 0, clearcoat: 0.25, clearcoatRoughness: 0.5, sheen: 0.2 }),
  glass: () => new THREE.MeshPhysicalMaterial({ color: 0x030405, roughness: 0.05, metalness: 0, clearcoat: 1, clearcoatRoughness: 0.02, reflectivity: 0.5, envMapIntensity: 0.18 }),
  dark: () => new THREE.MeshStandardMaterial({ color: 0x1c1f22, roughness: 0.6 }),
  metal: () => new THREE.MeshStandardMaterial({ color: 0x9aa0a6, roughness: 0.28, metalness: 1 }),
  lens: () => new THREE.MeshPhysicalMaterial({ color: 0x0b1420, roughness: 0.02, metalness: 0.2, clearcoat: 1, iridescence: 0.6, iridescenceIOR: 1.6 }),
  flash: () => new THREE.MeshStandardMaterial({ color: 0xf2ecd0, roughness: 0.3, emissive: 0x2a2616 }),
};

// ---------- the phones (millimetres) ----------
// screen: the image area; top / bottom: the bezels above and below it
export const MODELS = {
  lumia735: { w: 68.7, h: 134.7, d: 8.9, corner: 8.5, edge: 2.6, screen: [58.6, 104.2], screenY: -1.0, glassInset: 0.9, kind: "lumia" },
  motog13: { w: 65.9, h: 129.9, d: 11.6, corner: 9.5, edge: 4.4, screen: [56.0, 99.6], screenY: -0.6, glassInset: 0, kind: "motog13" },
  motog14: { w: 70.7, h: 141.5, d: 11.0, corner: 9.5, edge: 4.2, screen: [62.2, 110.6], screenY: 0, glassInset: 0, kind: "motog14" },
};

export function makePhone(model, colour, tex) {
  const m = MODELS[model];
  const g = new THREE.Group();
  const body = M.plastic(colour);
  const shell = new THREE.Mesh(slab(m.w, m.h, m.d, m.corner, m.edge), body);
  g.add(shell);
  const zf = m.d / 2;
  // the glass front: on the Lumia the coloured shell wraps it, a thin band
  // of colour all round; the Moto G is black glass to the edge
  const gi = m.glassInset;
  const glass = new THREE.Mesh(slab(m.w - 2 * gi - (gi ? 0 : 1.2), m.h - 2 * gi - (gi ? 0 : 1.2), 0.9, m.corner - gi - 0.6, 0.35, 3), M.glass());
  glass.position.z = zf - 0.25;
  g.add(glass);
  if (!gi) {
    // the black front of a Moto G meets the coloured back on the side
    const front = new THREE.Mesh(slab(m.w - 0.2, m.h - 0.2, m.d * 0.45, m.corner, m.edge * 0.6), new THREE.MeshPhysicalMaterial({ color: 0x0c0d0f, roughness: 0.35, clearcoat: 0.6 }));
    front.position.z = zf - m.d * 0.22;
    g.add(front);
  }
  // the screen, lit from inside
  const scrMat = new THREE.MeshStandardMaterial({ color: 0x000000, emissive: 0xffffff, emissiveIntensity: 1, emissiveMap: tex, roughness: 0.12, metalness: 0, toneMapped: false });
  const scr = new THREE.Mesh(new THREE.PlaneGeometry(m.screen[0], m.screen[1]), scrMat);
  scr.position.set(0, m.screenY, zf + 0.23);
  g.add(scr);
  g.userData.screen = scrMat;
  const front = (mesh, x, y, z = zf + 0.24) => { mesh.position.set(x, y, z); g.add(mesh); return mesh; };
  const top = m.h / 2;
  if (m.kind === "lumia") {
    front(new THREE.Mesh(new THREE.ShapeGeometry(roundRect(16, 1.3, 0.65)), M.dark()), 0, top - 7.2);
    front(new THREE.Mesh(new THREE.CircleGeometry(1.15, 24), M.lens()), 18.5, top - 7.4);
    front(new THREE.Mesh(new THREE.ShapeGeometry(starShape(3.4)), new THREE.MeshStandardMaterial({ color: 0x5f656b, roughness: 0.4 })), 0, top - 11.2);
  } else {
    // speaker grilles: one at the top (2013), one top and bottom (2014)
    const grille = (y) => front(new THREE.Mesh(new THREE.ShapeGeometry(roundRect(m.kind === "motog14" ? 30 : 13, m.kind === "motog14" ? 2.4 : 1.6, 1)), M.dark()), 0, y);
    grille(top - 7.5);
    if (m.kind === "motog14") grille(-top + 7.5);
    front(new THREE.Mesh(new THREE.CircleGeometry(1.2, 24), M.lens()), -12.5, top - 7.6);
  }
  // the back
  const zb = -m.d / 2;
  const back = (mesh, x, y, z = zb - 0.02) => { mesh.position.set(x, y, z); mesh.rotation.y = Math.PI; g.add(mesh); return mesh; };
  const ring = (r, len, mat, x, y, z) => { const c = new THREE.Mesh(new THREE.CylinderGeometry(r, r, len, 48), mat); c.rotation.x = Math.PI / 2; c.position.set(x, y, z); g.add(c); return c; };
  if (m.kind === "lumia") {
    const cy = top - 21;
    ring(5.4, 1.0, M.dark(), 0, cy, zb - 0.3);
    ring(4.1, 1.1, M.metal(), 0, cy, zb - 0.45);
    ring(3.3, 1.2, M.lens(), 0, cy, zb - 0.5);
    ring(1.5, 0.6, M.flash(), 11, cy + 0.3, zb - 0.15);
    ring(0.45, 0.4, M.dark(), 17.5, cy + 0.8, zb - 0.1);
    back(new THREE.Mesh(new THREE.ShapeGeometry(starShape(6.5)), new THREE.MeshStandardMaterial({ color: new THREE.Color(colour).multiplyScalar(0.72), roughness: 0.5 })), 0, 2);
    for (let i = -2; i <= 2; i++) for (let j = -2; j <= 2; j++) if (i * i + j * j <= 5)
      back(new THREE.Mesh(new THREE.CircleGeometry(0.28, 10), M.dark()), -20 + i * 0.95, -top + 13 + j * 0.95);
  } else {
    // the Moto G: camera and flash on the centre line, the round dimple
    // where the logo was (a small star in it)
    const cy = top - 16;
    ring(4.6, 0.6, M.metal(), 0, cy, zb - 0.15);
    ring(3.4, 0.8, M.lens(), 0, cy, zb - 0.25);
    ring(1.3, 0.5, M.flash(), 0, cy - 8.5, zb - 0.1);
    const dimple = ring(5.2, 0.3, M.plastic(new THREE.Color(colour).multiplyScalar(0.85)), 0, cy - 25, zb + 0.05);
    dimple.scale.set(1, 1, 1);
    back(new THREE.Mesh(new THREE.ShapeGeometry(starShape(5)), new THREE.MeshStandardMaterial({ color: new THREE.Color(colour).multiplyScalar(0.6), roughness: 0.4 })), 0, cy - 25, zb - 0.12);
  }
  // buttons on the right side
  const btn = (y, len) => { const b = new THREE.Mesh(slab(1.2, len, 2.6, 0.6, 0.5, 2), body); b.rotation.y = Math.PI / 2; b.position.set(m.w / 2 + 0.15, y, 0); g.add(b); };
  if (m.kind === "lumia") { btn(22, 18); btn(4, 9); } else { btn(26, 10); btn(8, 22); }
  g.userData.body = body;
  return g;
}

// ---------- scenes ----------
const loader = new THREE.TextureLoader();
const texCache = new Map();
export function screenTex(src) {
  if (texCache.has(src)) return texCache.get(src);
  const t = loader.load(src);
  t.colorSpace = THREE.SRGBColorSpace;
  t.anisotropy = 8;
  texCache.set(src, t);
  return t;
}

export function scene(canvas, { phones, fov = 22, tilt = 0, lift = 0, drag = false, spin = 0, float = true, margin = 1.06, onFrame }) {
  const renderer = new THREE.WebGLRenderer({ canvas, antialias: true, alpha: true, powerPreference: "high-performance" });
  renderer.setPixelRatio(Math.min(devicePixelRatio, 2));
  renderer.toneMapping = THREE.NeutralToneMapping;
  renderer.toneMappingExposure = 1.05;
  const sc = new THREE.Scene();
  const pm = new THREE.PMREMGenerator(renderer);
  sc.environment = pm.fromScene(new RoomEnvironment(), 0.03).texture;
  sc.environmentIntensity = 0.9;
  const key = new THREE.DirectionalLight(0xffffff, 1.6); key.position.set(120, 220, 260); sc.add(key);
  const rim = new THREE.DirectionalLight(0x9fe0cf, 1.2); rim.position.set(-260, 80, -200); sc.add(rim);
  const cam = new THREE.PerspectiveCamera(fov, 1, 1, 4000);
  const root = new THREE.Group(); root.rotation.x = tilt; sc.add(root);
  const items = phones.map((p) => {
    const ph = makePhone(p.model, p.colour, screenTex(p.screen));
    ph.position.set(...(p.pos || [0, 0, 0]));
    ph.rotation.set(...(p.rot || [0, 0, 0]));
    ph.userData.base = { pos: ph.position.clone(), rot: ph.rotation.clone(), phase: Math.random() * 6 };
    root.add(ph);
    return ph;
  });
  const still = matchMedia("(prefers-reduced-motion: reduce)").matches;
  let px = 0, py = 0, tx = 0, ty = 0, dragY = 0, dragging = false, lastX = 0, velo = 0, visible = false, t0 = performance.now();
  const host = canvas.parentElement;
  host.addEventListener("pointermove", (e) => {
    const r = host.getBoundingClientRect();
    tx = (e.clientX - r.left) / r.width - 0.5; ty = (e.clientY - r.top) / r.height - 0.5;
    if (dragging) { const dx = e.clientX - lastX; lastX = e.clientX; dragY += dx * 0.012; velo = dx * 0.012; }
  });
  host.addEventListener("pointerleave", () => { tx = 0; ty = 0; });
  if (drag) {
    canvas.style.touchAction = "pan-y";
    canvas.addEventListener("pointerdown", (e) => { dragging = true; lastX = e.clientX; velo = 0; canvas.setPointerCapture(e.pointerId); });
    canvas.addEventListener("pointerup", () => { dragging = false; });
    canvas.addEventListener("pointercancel", () => { dragging = false; });
  }
  // The camera backs off until every phone fits the box, whatever its
  // shape: nothing is ever cut at the edges (on a phone screen as well)
  const box = new THREE.Box3().setFromObject(root);
  const size = box.getSize(new THREE.Vector3());
  const centre = box.getCenter(new THREE.Vector3());
  root.position.y -= centre.y - lift;
  const turning = drag || spin > 0;
  const bw = (turning ? Math.max(size.x, size.z) : size.x) + 8, bh = size.y + 10, bd = turning ? Math.max(size.x, size.z) : size.z;
  const resize = () => {
    const w = canvas.clientWidth, h = canvas.clientHeight;
    if (!w || !h) return;
    renderer.setSize(w, h, false);
    cam.aspect = w / h;
    const tv = Math.tan((fov * Math.PI / 180) / 2);
    const dist = Math.max((bh / 2) / tv, (bw / 2) / (tv * cam.aspect)) * margin + bd * (turning ? 0.5 : 0.2);
    cam.position.set(0, 0, dist);
    cam.near = Math.max(1, dist - 600); cam.far = dist + 800;
    cam.updateProjectionMatrix();
  };
  new ResizeObserver(resize).observe(canvas);
  new IntersectionObserver((es) => { visible = es[0].isIntersecting; if (visible) loop(); }, { rootMargin: "100px" }).observe(canvas);
  let raf = 0;
  const loop = () => {
    if (!visible) { raf = 0; return; }
    if (raf) return;
    raf = requestAnimationFrame(frame);
  };
  const frame = (now) => {
    raf = 0;
    const t = (now - t0) / 1000;
    px += (tx - px) * 0.06; py += (ty - py) * 0.06;
    if (!dragging) { velo *= 0.95; dragY += velo + (still ? 0 : spin * 0.016); }
    root.rotation.y = dragY + px * 0.2;
    root.rotation.x = tilt + py * 0.2;
    for (const ph of items) {
      const b = ph.userData.base;
      if (float && !still) {
        ph.position.y = b.pos.y + Math.sin(t * 0.8 + b.phase) * 2.2;
        ph.rotation.z = b.rot.z + Math.sin(t * 0.6 + b.phase) * 0.02;
      }
    }
    if (onFrame) onFrame(t, items, root);
    renderer.render(sc, cam);
    loop();
  };
  resize();
  return { items, root, setScreen(i, src) { items[i].userData.screen.emissiveMap = screenTex(src); items[i].userData.screen.needsUpdate = true; }, setColour(i, c) { items[i].userData.body.color.set(c); } };
}

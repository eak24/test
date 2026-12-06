// view3d.js: the as-built 3D viewer (three.js). Geometry comes from the Rust core (`scene` query):
// one mesh per plan element with its id, so clicking an element opens the same drawer as in 2D,
// colouring follows status/trade, and issues are pinned in 3D.
import * as THREE from '../vendor/three/three.module.min.js';
import { OrbitControls } from '../vendor/three/OrbitControls.js';
import { S, call, q } from './core.js';
import { esc, chip, label, opt, toast, STATUS_COLOR, tradeColor } from './ui.js';
import { UI, register, saveUI, go, openDrawer, closeDrawer } from './state.js';

let V = null;
const SEV = { low: '#60a5fa', medium: '#fbbf24', high: '#f97316', critical: '#ef4444' };
const layers = { room: true, wall: true, opening: true, fixture: true, run: true, pins: true };
let tradeFilter = '';
let pinMode = false;
let sectionH = 100;

function ensure() {
  if (V) return V;
  const container = document.createElement('div');
  container.id = 'viewer';
  const renderer = new THREE.WebGLRenderer({ antialias: true, preserveDrawingBuffer: true });
  renderer.setPixelRatio(Math.min(2, window.devicePixelRatio || 1));
  renderer.localClippingEnabled = true;
  container.appendChild(renderer.domElement);
  const scene = new THREE.Scene();
  scene.background = new THREE.Color(getComputedStyle(document.body).getPropertyValue('--bg').trim() || '#f6f7f9');
  const camera = new THREE.PerspectiveCamera(45, 1, 1, 5000);
  const controls = new OrbitControls(camera, renderer.domElement);
  controls.enableDamping = false;
  scene.add(new THREE.HemisphereLight(0xffffff, 0x8a94a3, 1.05));
  const d1 = new THREE.DirectionalLight(0xffffff, 1.1); d1.position.set(200, 400, -300); scene.add(d1);
  const d2 = new THREE.DirectionalLight(0xffffff, 0.45); d2.position.set(-300, 200, 300); scene.add(d2);
  const group = new THREE.Group();
  group.rotation.x = -Math.PI / 2; // plan z-up -> three y-up (plan y becomes -z)
  scene.add(group);
  const clip = new THREE.Plane(new THREE.Vector3(0, -1, 0), 1000);
  V = { container, renderer, scene, camera, controls, group, meshes: new Map(), edges: [], pins: new THREE.Group(), key: '', clip, raycaster: new THREE.Raycaster(), data: null, framed: false, down: null };
  group.add(V.pins);
  controls.addEventListener('change', draw);
  renderer.domElement.addEventListener('pointerdown', (e) => { V.down = [e.clientX, e.clientY]; });
  renderer.domElement.addEventListener('pointerup', onPick);
  new ResizeObserver(resize).observe(container);
  return V;
}

function resize() {
  if (!V) return;
  const w = V.container.clientWidth, h = V.container.clientHeight;
  if (!w || !h) return;
  V.renderer.setSize(w, h, false);
  V.camera.aspect = w / h; V.camera.updateProjectionMatrix();
  draw();
}
let raf = 0;
export function draw() { if (!V || raf) return; raf = requestAnimationFrame(() => { raf = 0; V.renderer.render(V.scene, V.camera); }); }

function buildScene() {
  const p = S.project;
  const data = q('scene', { as_built: UI.asBuilt, color_by: UI.colorBy3d || 'status' });
  V.data = data;
  for (const m of V.meshes.values()) { V.group.remove(m); m.geometry.dispose(); m.material.dispose(); }
  for (const l of V.edges) { V.group.remove(l); l.geometry.dispose(); l.material.dispose(); }
  V.meshes.clear(); V.edges = [];
  for (const e of data.elements) {
    if (!e.positions.length) continue;
    const g = new THREE.BufferGeometry();
    g.setAttribute('position', new THREE.BufferAttribute(new Float32Array(e.positions), 3));
    g.setIndex(new THREE.BufferAttribute(new Uint32Array(e.indices), 1));
    g.computeVertexNormals();
    const transparent = e.kind === 'opening' && /window|egress/.test(e.sub);
    const mat = new THREE.MeshLambertMaterial({ color: new THREE.Color(e.color), side: THREE.DoubleSide, transparent, opacity: transparent ? 0.45 : 1, clippingPlanes: [V.clip], polygonOffset: true, polygonOffsetFactor: e.kind === 'room' ? 2 : 0, polygonOffsetUnits: e.kind === 'room' ? 2 : 0 });
    if (e.deviation > 0.5) { mat.emissive = new THREE.Color('#ff7a00'); mat.emissiveIntensity = 0.55; }
    const mesh = new THREE.Mesh(g, mat);
    mesh.userData = { id: e.id, kind: e.kind, trade: e.trade, status: e.status, deviation: e.deviation };
    V.group.add(mesh); V.meshes.set(e.id, mesh);
    if (e.kind !== 'room') {
      const lines = new THREE.LineSegments(new THREE.EdgesGeometry(g, 25), new THREE.LineBasicMaterial({ color: 0x1f2937, transparent: true, opacity: 0.55, clippingPlanes: [V.clip] }));
      V.group.add(lines); V.edges.push(lines); mesh.userData.lines = lines;
    }
  }
  buildPins();
  applyVisibility();
  if (!V.framed && data.bounds[0] < 1e8) { frame('iso'); V.framed = true; }
  V.key = key();
}

function buildPins() {
  V.group.remove(V.pins);
  V.pins.traverse((o) => { if (o.geometry) o.geometry.dispose(); });
  V.pins = new THREE.Group(); V.group.add(V.pins);
  for (const i of S.project.issues.filter((x) => x.pos && ['open', 'in_progress'].includes(x.status))) {
    const m = new THREE.Mesh(new THREE.SphereGeometry(3.5, 14, 10), new THREE.MeshBasicMaterial({ color: SEV[i.severity] || '#fbbf24' }));
    m.position.set(i.pos[0], i.pos[1], i.pos[2]);
    m.userData = { pin: i.id, id: i.element_id || null };
    const stick = new THREE.Mesh(new THREE.CylinderGeometry(0.5, 0.5, 14, 6), new THREE.MeshBasicMaterial({ color: SEV[i.severity] || '#fbbf24' }));
    stick.rotation.x = Math.PI / 2; stick.position.set(i.pos[0], i.pos[1], i.pos[2] + 9);
    m.position.z += 17;
    V.pins.add(m); V.pins.add(stick);
  }
  V.pins.visible = layers.pins;
}

const key = () => [S.project.rev, UI.asBuilt, UI.colorBy3d || 'status', S.project.today].join('|');

function applyVisibility() {
  const hideTrade = tradeFilter;
  for (const m of V.meshes.values()) {
    const u = m.userData;
    let vis = layers[u.kind] !== false;
    if (hideTrade && u.kind !== 'room' && u.trade !== hideTrade) vis = false;
    if (UI.sel === u.id) vis = true;
    m.visible = vis; if (u.lines) u.lines.visible = vis;
    if (m.material.emissive && u.deviation <= 0.5) { m.material.emissive.set(UI.sel === u.id ? '#3b82f6' : '#000000'); m.material.emissiveIntensity = UI.sel === u.id ? 0.7 : 0; }
  }
  V.pins.visible = layers.pins;
  const b = V.data?.bounds;
  const zmax = b ? b[5] : 100;
  V.clip.constant = (sectionH / 100) * (zmax + 2) + 0.01; // plane normal (0,-1,0): keeps y <= constant
  draw();
}

function frame(preset) {
  const b = V.data.bounds; if (b[0] > 1e8) return;
  const cx = (b[0] + b[3]) / 2, cy = (b[1] + b[4]) / 2, cz = (b[2] + b[5]) / 2;
  const r = Math.max(b[3] - b[0], b[4] - b[1]) * 0.9;
  const t = new THREE.Vector3(cx, cz, -cy);
  V.controls.target.copy(t);
  V.camera.up.set(0, 1, 0);
  if (preset === 'top') { V.camera.up.set(0, 0, 1); V.camera.position.set(cx, r * 1.7, -cy + 0.01); }
  else if (preset === 'south') V.camera.position.set(cx, cz + r * 0.15, -cy - r * 1.5);
  else if (preset === 'west') V.camera.position.set(cx - r * 1.5, cz + r * 0.15, -cy);
  else V.camera.position.set(cx + r * 0.7, r * 1.0, -cy - r * 1.1);
  V.camera.lookAt(t); V.controls.update(); draw();
}

function onPick(e) {
  if (!V.down || Math.hypot(e.clientX - V.down[0], e.clientY - V.down[1]) > 4) return;
  const r = V.renderer.domElement.getBoundingClientRect();
  const nd = new THREE.Vector2(((e.clientX - r.left) / r.width) * 2 - 1, -((e.clientY - r.top) / r.height) * 2 + 1);
  V.raycaster.setFromCamera(nd, V.camera);
  const targets = [...V.meshes.values()].filter((m) => m.visible).concat(V.pins.visible ? V.pins.children : []);
  const hits = V.raycaster.intersectObjects(targets, false).filter((h) => { const p = h.point; return p.y <= V.clip.constant; });
  const hit = hits[0];
  if (!hit) { UI.sel = null; closeDrawer(); applyVisibility(); return; }
  const u = hit.object.userData;
  if (pinMode) {
    pinMode = false;
    const lp = V.group.worldToLocal(hit.point.clone());
    const title = prompt('Issue title (pinned here)?'); if (!title) { go('model3d'); return; }
    const o = call('add_issue', { title, severity: 'medium', element: u.id && u.id.match(/^[WORFU]-/) ? u.id : undefined, pos: [lp.x, lp.y, lp.z] });
    if (!o.ok) toast(o.error, 'err'); else toast('Issue pinned'); return;
  }
  if (u.pin) { const i = S.project.issues.find((x) => x.id === u.pin); toast(`${i.id}: ${i.title}`); if (i.element_id) { UI.sel = i.element_id; import('./planview.js').then((m) => m.elementDrawer(i.element_id)); } return; }
  UI.sel = u.id;
  import('./planview.js').then((m) => m.elementDrawer(u.id));
  applyVisibility();
}

export function reset() { if (V) { V.key = ''; V.framed = false; } }
export function leave() { /* keep the canvas alive for quick return */ }

export function render(main) {
  const p = S.project;
  const v = ensure();
  const trades = [...new Set(p.plan.walls.concat(p.plan.fixtures, p.plan.openings, p.plan.runs).map((e) => e.trade).filter(Boolean))].sort();
  main.innerHTML = `<div class="row sp"><div><h1>3D as-built model</h1><div class="muted">Built from the plan. Colour shows progress; “as-built” swaps design positions for what was measured on site. Orange glow = deviates from design.</div></div>
   <div class="row"><select data-change="v3-color">${opt(['status', 'trade', 'plain'], UI.colorBy3d || 'status')}</select>
   <label class="small"><input type="checkbox" data-change="v3-asbuilt" ${UI.asBuilt ? 'checked' : ''}> as-built</label>
   <button class="small ${pinMode ? 'primary' : ''}" data-act="v3-pin">📍 Pin issue</button></div></div>
   <div id="viewer-slot"></div>
   <div class="legend small" style="margin-top:6px">${(UI.colorBy3d || 'status') === 'status' ? Object.entries(STATUS_COLOR).map(([k, c]) => `<span><i style="background:${c}"></i>${label(k)}</span>`).join('') : ''}<span id="dev-summary"></span></div>`;
  const slot = main.querySelector('#viewer-slot');
  slot.replaceWith(v.container);
  // toolbox overlay (rebuilt each render)
  v.container.querySelector('.viewer-tools')?.remove();
  const tools = document.createElement('div'); tools.className = 'viewer-tools';
  tools.innerHTML = `<div class="box small"><b>View</b><div class="row" style="margin-top:3px">${['iso', 'top', 'south', 'west'].map((k) => `<button class="small" data-act="v3-cam" data-k="${k}">${k}</button>`).join('')}</div></div>
   <div class="box small"><b>Layers</b><div>${Object.keys(layers).map((k) => `<label style="display:block"><input type="checkbox" data-change="v3-layer" data-k="${k}" ${layers[k] ? 'checked' : ''}> ${k === 'room' ? 'floors' : k === 'pins' ? 'issue pins' : k + 's'}</label>`).join('')}</div>
    <select data-change="v3-trade" style="width:100%;margin-top:4px"><option value="">all trades</option>${trades.map((t) => `<option ${tradeFilter === t ? 'selected' : ''}>${esc(t)}</option>`).join('')}</select></div>
   <div class="box small"><b>Section height</b><input type="range" min="2" max="100" value="${sectionH}" data-change="v3-section" style="width:100%"></div>`;
  v.container.appendChild(tools);
  if (v.key !== key()) buildScene(); else applyVisibility();
  resize();
  const dev = [...V.meshes.values()].filter((m) => m.userData.deviation > 0.5);
  const ds = document.getElementById('dev-summary');
  if (ds) ds.textContent = UI.asBuilt ? `· ${dev.length} element(s) deviate from design (max ${Math.max(0, ...dev.map((m) => m.userData.deviation)).toFixed(1)}")` : '';
}

register('v3-color', (el) => { UI.colorBy3d = el.value; saveUI(); V.key = ''; go('model3d'); });
register('v3-asbuilt', (el) => { UI.asBuilt = el.checked; saveUI(); V.key = ''; go('model3d'); });
register('v3-pin', () => { pinMode = !pinMode; toast(pinMode ? 'Click the model where the issue is' : 'Pin mode off'); go('model3d'); });
register('v3-cam', (el) => frame(el.dataset.k));
register('v3-layer', (el) => { layers[el.dataset.k] = el.checked; applyVisibility(); });
register('v3-trade', (el) => { tradeFilter = el.value; applyVisibility(); });
register('v3-section', (el) => { sectionH = +el.value; applyVisibility(); });
window.addEventListener('resize', () => resize());

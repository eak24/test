import { S, call, q, putBlob, blobUrl } from './core.js';
import { esc, money, shortDate, chip, label, opt, modal, closeModal, toast, formData, STATUS_COLOR, tradeColor } from './ui.js';
import { UI, register, saveUI, go, openDrawer, closeDrawer } from './state.js';

const FIX_KINDS = ['toilet', 'sink', 'vanity', 'shower', 'tub', 'water_heater', 'furnace', 'panel', 'sump', 'ejector', 'post', 'outlet', 'switch', 'light', 'smoke', 'stairs', 'sofa', 'bed', 'desk', 'tv', 'washer', 'dryer', 'fireplace', 'radon', 'drain'];
let tool = 'select', toolKind = 'outlet', wallStart = null, svgEl = null, drag = null;

export function render(main) {
  const p = S.project;
  const svg = q('plan_svg', { color_by: UI.colorBy, as_built: UI.asBuilt, selected: UI.sel || undefined, px_per_ft: UI.pxFt || fitScale() }).svg;
  const findings = q('validate_plan');
  const take = q('takeoff');
  main.innerHTML = `<div class="row sp"><div><h1>2D plan</h1><div class="muted">${esc(p.plan.name)} · ${p.plan.rooms.length} rooms · ${(+take.floor_sqft || 0).toFixed(0)} sq ft · ceiling ${p.plan.ceiling_height}". Click anything to inspect; elements are the same ones in the 3D view and the schedule.</div></div>
   <div class="row"><label class="small">Color <select data-change="plan-color">${opt(['status', 'trade', 'plain'], UI.colorBy)}</select></label>
   <label class="small"><input type="checkbox" data-change="plan-asbuilt" ${UI.asBuilt ? 'checked' : ''}> as-built</label>
   <button class="small" data-act="zoom" data-d="-4">−</button><button class="small" data-act="zoom" data-d="4">+</button><a class="btn small" download="plan.svg" href="data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}">SVG</a></div></div>
   <div class="row" style="margin:8px 0"><span class="small muted">Tool:</span>
    ${['select', 'fixture', 'wall', 'opening'].map((t) => `<button class="small ${tool === t ? 'primary' : ''}" data-act="plan-tool" data-t="${t}">${{ select: 'Select / drag', fixture: 'Place fixture', wall: 'Draw wall', opening: 'Add door/window' }[t]}</button>`).join('')}
    ${tool === 'fixture' ? `<select data-change="plan-kind">${opt(FIX_KINDS, toolKind)}</select>` : ''}
    <span class="small muted" id="plan-hint">${tool === 'wall' ? (wallStart ? 'Click the end point' : 'Click the start point') : tool === 'opening' ? 'Click a wall' : tool === 'fixture' ? 'Click to place' : 'Drag fixtures to move them'}</span></div>
   <div class="plan-wrap" id="plan-wrap" style="max-height:62vh">${svg}</div>
   <div class="legend small" style="margin:6px 0">${UI.colorBy === 'status' ? Object.entries(STATUS_COLOR).map(([k, c]) => `<span><i style="background:${c}"></i>${label(k)}</span>`).join('') : ''}</div>
   <div class="row" style="align-items:flex-start;gap:14px"><div class="grow panel" style="min-width:300px"><h3 style="margin-top:0">Code & sanity checks <span class="small muted">(guidance, verify with your local code)</span></h3>
    ${findings.map((f) => `<div class="small" style="margin:3px 0">${chip(f.severity, f.severity === 'error' ? 'bad' : f.severity === 'warn' ? 'warn' : '')} ${esc(f.message)} ${f.element ? `<a style="cursor:pointer;color:var(--accent)" data-act="select-el" data-id="${f.element}">${f.element}</a>` : ''}</div>`).join('') || '<div class="muted small">No findings.</div>'}</div>
    <div class="panel" style="width:300px"><h3 style="margin-top:0">Takeoff from the plan</h3><table class="small">${Object.entries(take).map(([k, v]) => `<tr><td>${esc(label(k))}</td><td style="text-align:right">${v}</td></tr>`).join('')}</table></div></div>`;
  svgEl = main.querySelector('svg');
  bindSvg();
}

function fitScale() {
  const pl = S.project.plan; let x0 = 1e9, y0 = 1e9, x1 = -1e9, y1 = -1e9;
  for (const w of pl.walls) for (const pt of [w.a, w.b]) { x0 = Math.min(x0, pt[0]); x1 = Math.max(x1, pt[0]); y0 = Math.min(y0, pt[1]); y1 = Math.max(y1, pt[1]); }
  if (x0 > x1) return 24;
  const cw = Math.max(320, (document.getElementById('main')?.clientWidth || 900) - 60), ch = Math.max(300, window.innerHeight * 0.6);
  const wf = (x1 - x0 + 20) / 12 + 10, hf = (y1 - y0 + 20) / 12 + 10;
  return Math.max(8, Math.min(40, Math.floor(Math.min(cw / wf, ch / hf))));
}
function toPlan(ev) {
  const r = svgEl.getBoundingClientRect();
  const vbw = +svgEl.dataset.w, vbh = +svgEl.dataset.h;
  const px = (ev.clientX - r.left) * vbw / r.width, py = (ev.clientY - r.top) * vbh / r.height;
  const s = +svgEl.dataset.s, pad = +svgEl.dataset.pad;
  return [(px - pad) / s + +svgEl.dataset.mnx, (py - pad) / s + +svgEl.dataset.mny];
}
const snap = (v, g = 1) => Math.round(v / g) * g;

function bindSvg() {
  if (!svgEl) return;
  svgEl.addEventListener('pointerdown', (ev) => {
    const el = ev.target.closest('.el');
    const id = el?.dataset.id;
    const pt = toPlan(ev);
    if (tool === 'fixture') { const o = call('add_fixture', { kind: toolKind, pos: [snap(pt[0]), snap(pt[1])] }); if (!o.ok) toast(o.error, 'err'); else { UI.sel = o.value.results[0].id; } return; }
    if (tool === 'wall') {
      if (!wallStart) { wallStart = [snap(pt[0], 3), snap(pt[1], 3)]; document.getElementById('plan-hint').textContent = 'Click the end point'; return; }
      let end = [snap(pt[0], 3), snap(pt[1], 3)];
      if (ev.shiftKey || Math.abs(end[0] - wallStart[0]) < 6) end[0] = wallStart[0]; else if (Math.abs(end[1] - wallStart[1]) < 6) end[1] = wallStart[1];
      const o = call('add_wall', { a: wallStart, b: end, kind: 'partition' }); wallStart = null; if (!o.ok) toast(o.error, 'err'); else UI.sel = o.value.results[0].id; return;
    }
    if (tool === 'opening') {
      if (!id || !id.startsWith('W-')) { toast('Click on a wall', 'err'); return; }
      const w = S.project.plan.walls.find((x) => x.id === id);
      const dx = w.b[0] - w.a[0], dy = w.b[1] - w.a[1], L = Math.hypot(dx, dy);
      const t = ((pt[0] - w.a[0]) * dx + (pt[1] - w.a[1]) * dy) / L;
      const kind = (prompt('Opening kind: door, window, egress, cased', 'door') || '').trim(); if (!kind) return;
      const dims = { door: [32, 80], window: [36, 36], egress: [44, 36], cased: [36, 80] }[kind] || [32, 80];
      const o = call('add_opening', { wall: id, center: Math.round(t), width: dims[0], height: dims[1], kind });
      if (!o.ok) toast(o.error, 'err'); else UI.sel = o.value.results[0].id; return;
    }
    if (id) {
      UI.sel = id;
      if (id.startsWith('F-')) { const f = S.project.plan.fixtures.find((x) => x.id === id); drag = { id, start: pt, orig: f.pos.slice(), moved: false, node: el }; svgEl.setPointerCapture(ev.pointerId); }
      elementDrawer(id); highlight();
    } else { UI.sel = null; closeDrawer(); highlight(); }
  });
  svgEl.addEventListener('pointermove', (ev) => {
    if (!drag) return;
    const pt = toPlan(ev);
    const dx = pt[0] - drag.start[0], dy = pt[1] - drag.start[1];
    if (Math.hypot(dx, dy) > 2) drag.moved = true;
    const s = +svgEl.dataset.s;
    drag.node.style.transform = `translate(${dx * s}px, ${dy * s}px)`;
    drag.dx = dx; drag.dy = dy;
  });
  svgEl.addEventListener('pointerup', () => {
    if (!drag) return;
    const d = drag; drag = null;
    if (d.moved) { const o = call('move_element', { id: d.id, pos: [snap(d.orig[0] + d.dx), snap(d.orig[1] + d.dy)] }); if (!o.ok) toast(o.error, 'err'); }
  });
}

function highlight() { svgEl?.querySelectorAll('.el.sel').forEach((n) => n.classList.remove('sel')); if (UI.sel) svgEl?.querySelectorAll(`[data-id="${UI.sel}"]`).forEach((n) => n.classList.add('sel')); }

register('plan-color', (el) => { UI.colorBy = el.value; saveUI(); go('plan'); });
register('plan-asbuilt', (el) => { UI.asBuilt = el.checked; saveUI(); go('plan'); });
register('plan-tool', (el) => { tool = el.dataset.t; wallStart = null; go('plan'); });
register('plan-kind', (el) => { toolKind = el.value; });
register('zoom', (el) => { UI.pxFt = Math.max(8, Math.min(60, (UI.pxFt || 24) + +el.dataset.d)); saveUI(); go('plan'); });
register('select-el', (el) => { UI.sel = el.dataset.id; elementDrawer(el.dataset.id); });

export function elementDrawer(id) {
  const p = S.project;
  let d;
  try { d = q('element', { id }); } catch { closeDrawer(); return; }
  const e = d.element;
  UI.sel = id;
  const kind = id[0];
  const m = e;
  const ab = m.as_built;
  const sizeTxt = kind === 'W' ? `${(Math.hypot(e.b[0] - e.a[0], e.b[1] - e.a[1])).toFixed(0)}" long, ${e.thickness}" thick, ${e.kind}` : kind === 'O' ? `${e.kind} ${e.width}"×${e.height}", sill ${e.sill}"` : kind === 'F' ? `${e.kind} at (${e.pos.map((v) => v.toFixed(0)).join(', ')})` : kind === 'R' ? `${e.name}, ${e.floor || 'floor tbd'}` : kind === 'U' ? `${e.kind} run, ${e.points.length} pts` : '';
  openDrawer(`<div class="drawer-h"><div><b>${esc(e.name || e.kind || id)}</b> <span class="muted small">${id}</span></div><button data-act="close-drawer">×</button></div><div class="drawer-b">
   <div class="small muted">${esc(sizeTxt)}</div>
   <div class="row" style="margin:8px 0"><select data-change="el-status" data-id="${id}" style="background:${STATUS_COLOR[m.status]};color:#fff;border:0">${opt(['planned', 'ordered', 'in_progress', 'installed', 'inspected', 'issue'], m.status)}</select>${m.trade ? chip(m.trade) : ''}</div>
   <h3>Work</h3>${d.tasks.map((t) => `<div class="small"><a style="cursor:pointer;color:var(--accent)" data-act="open-task-from-el" data-id="${t.id}">${esc(t.name)}</a> ${chip(label(t.status))}</div>`).join('') || '<div class="muted small">Not linked to a task</div>'}
   <h3>As-built</h3>
   ${ab ? `<div class="small">Recorded ${shortDate(ab.date)}${ab.verified_by ? ' by ' + esc(ab.verified_by) : ''}: ${esc(ab.note)}${ab.pos ? `<br>position (${ab.pos.map((v) => v.toFixed(1)).join(', ')}) vs design (${(e.pos || []).map((v) => v.toFixed(1)).join(', ')})` : ''}</div>` : '<div class="muted small">Nothing recorded: showing the design.</div>'}
   <form data-submit="as-built" data-id="${id}" class="grid" style="margin-top:6px">
     ${kind === 'F' ? `<label class="f">x (in)<input name="x" type="number" step="0.25" value="${(ab?.pos || e.pos)[0].toFixed(2)}"></label><label class="f">y (in)<input name="y" type="number" step="0.25" value="${(ab?.pos || e.pos)[1].toFixed(2)}"></label>` : ''}
     ${kind === 'W' ? `<label class="f">a (x,y)<input name="a" value="${(ab?.a || e.a).map((v) => v.toFixed(1)).join(',')}"></label><label class="f">b (x,y)<input name="b" value="${(ab?.b || e.b).map((v) => v.toFixed(1)).join(',')}"></label>` : ''}
     <label class="f" style="grid-column:1/-1">Note<input name="note" placeholder="e.g. shifted to clear stud, measured with tape"></label><button class="small primary">Record as-built</button></form>
   <h3>Issues</h3>${d.issues.map((i) => `<div class="small">${chip(i.severity, i.severity === 'high' || i.severity === 'critical' ? 'bad' : 'warn')} ${esc(i.title)} ${chip(label(i.status))}</div>`).join('') || '<div class="muted small">None</div>'}
   <form data-submit="el-issue" data-id="${id}" class="row" style="margin-top:6px"><input name="title" placeholder="Report an issue…" class="grow" required><select name="severity">${opt(['low', 'medium', 'high', 'critical'], 'medium')}</select><button class="small">Add</button></form>
   <h3>Photos</h3><div class="row">${d.attachments.map((a) => `<a href="${esc(blobUrl(a.key))}" target="_blank"><img src="${esc(blobUrl(a.key))}" style="width:80px;height:60px;object-fit:cover;border-radius:6px"></a>`).join('')}</div>
   <input type="file" accept="image/*" capture="environment" data-change="el-photo" data-id="${id}" style="margin-top:6px">
   <div class="row" style="margin-top:12px"><button class="small danger" data-act="rm-el" data-id="${id}">Delete element</button></div></div>`);
}

register('el-status', (el) => { call('set_element_status', { ids: [el.dataset.id], status: el.value }); });
register('open-task-from-el', (el) => { go('schedule'); UI.taskId = el.dataset.id; import('./schedule.js').then((m) => m.taskDrawer(el.dataset.id)); });
register('as-built', (f) => {
  const d = formData(f); const a = { id: f.dataset.id, note: d.note || '', verified_by: 'owner' };
  if (d.x !== undefined) a.pos = [+d.x, +d.y];
  if (d.a) { a.a = d.a.split(',').map(Number); a.b = d.b.split(',').map(Number); }
  const o = call('record_as_built', a); if (!o.ok) toast(o.error, 'err'); else toast('As-built recorded');
});
register('el-issue', (f) => { const d = formData(f); const o = call('add_issue', { title: d.title, severity: d.severity, element: f.dataset.id }); if (!o.ok) toast(o.error, 'err'); });
register('el-photo', async (el) => {
  const file = el.files[0]; if (!file) return;
  try { const key = await putBlob(file); call('add_attachment', { name: file.name, key, mime: file.type, element: el.dataset.id }); toast('Photo attached'); } catch (e) { toast(e.message, 'err'); }
});
register('rm-el', (el) => {
  const id = el.dataset.id; const coll = { W: 'walls', O: 'openings', R: 'rooms', F: 'fixtures', U: 'runs' }[id[0]];
  if (confirm(`Delete ${id}?`)) { call('remove', { collection: coll, id }); closeDrawer(); }
});

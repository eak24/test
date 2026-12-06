// core.js: loads the Rust/WASM engine, keeps the project cache, persists (localStorage or server) and
// notifies the UI. All logic lives in WASM; this file is plumbing.
import init, { Engine, tools_json } from '../pkg/bpm_wasm.js';

export const S = {
  engine: null, project: null, mode: 'local', projectId: null, serverRev: 0, pending: [], listeners: [],
  actor: 'user', todayOverride: localStorage.getItem('bpm:today') || '', online: false, tools: [], saving: false, lastError: '', undoable: false,
};

const lsGet = (k) => { try { return localStorage.getItem(k); } catch { return null; } };
const lsSet = (k, v) => { try { localStorage.setItem(k, v); } catch (e) { console.warn('localStorage', e); } };

export function nowIso() {
  const real = new Date().toISOString();
  return S.todayOverride ? S.todayOverride + 'T12:00:00Z' : real;
}
export function subscribe(fn) { S.listeners.push(fn); }
function notify(why) { for (const f of S.listeners) { try { f(why); } catch (e) { console.error(e); } } }

export function setToday(d) { S.todayOverride = d || ''; lsSet('bpm:today', S.todayOverride); notify('today'); }

function refresh() {
  S.project = JSON.parse(S.engine.project_json());
  S.undoable = S.engine.can_undo();
}

export async function boot() {
  await init();
  S.tools = JSON.parse(tools_json()).tools;
  try {
    const r = await fetch('/api/health', { cache: 'no-store' });
    S.online = r.ok;
  } catch { S.online = false; }
  S.mode = S.online ? 'server' : 'local';
  const params = new URLSearchParams(location.search);
  let id = params.get('project') || lsGet('bpm:current');
  const list = await listProjects();
  if (!id || !list.find((p) => p.id === id)) id = list[0]?.id || null;
  if (!id) { id = await createProject('basement', '700 sq ft basement', 'basement'); }
  await openProject(id);
  if (S.mode === 'server') setInterval(poll, 2500);
}

export async function listProjects() {
  if (S.mode === 'server') { const r = await fetch('/api/projects'); return r.ok ? r.json() : []; }
  return JSON.parse(lsGet('bpm:index') || '[]');
}

export async function createProject(id, name, template) {
  const today = nowIso().slice(0, 10);
  const slug = (id || name).toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '') || 'project';
  if (S.mode === 'server') {
    const r = await fetch('/api/projects', { method: 'POST', headers: { 'content-type': 'application/json', 'x-today': today }, body: JSON.stringify({ id: slug, name, template }) });
    if (!r.ok) throw new Error(await r.text());
    return slug;
  }
  const e = new Engine(slug, name, template, today);
  lsSet('bpm:p:' + slug, e.project_json());
  const idx = JSON.parse(lsGet('bpm:index') || '[]').filter((p) => p.id !== slug);
  idx.push({ id: slug, name, rev: 0 });
  lsSet('bpm:index', JSON.stringify(idx));
  return slug;
}

export async function openProject(id) {
  let json;
  if (S.mode === 'server') {
    const r = await fetch('/api/projects/' + id, { cache: 'no-store' });
    if (!r.ok) throw new Error(await r.text());
    json = await r.text();
  } else {
    json = lsGet('bpm:p:' + id);
    if (!json) throw new Error('project not found');
  }
  S.engine = Engine.from_json(json);
  S.projectId = id;
  lsSet('bpm:current', id);
  refresh();
  S.serverRev = S.project.rev;
  S.pending = [];
  notify('open');
}

/** Run any tool. Returns the parsed ToolOutput. Mutations persist automatically. */
export function call(name, args = {}) {
  const out = JSON.parse(S.engine.call(name, JSON.stringify(args), S.actor, nowIso()));
  if (out.mutated) {
    refresh();
    S.pending.push({ name, args });
    schedulePersist();
    notify('mutate');
  }
  if (!out.ok) S.lastError = out.error || 'error';
  return out;
}

/** Query that throws on error. */
export function q(name, args = {}) {
  const out = JSON.parse(S.engine.call(name, JSON.stringify(args), S.actor, nowIso()));
  if (!out.ok) throw new Error(out.error);
  return out.value;
}

export function undo() { if (S.engine.undo()) { refresh(); S.pending = []; schedulePersist(true); notify('mutate'); } }
export function redo() { if (S.engine.redo()) { refresh(); S.pending = []; schedulePersist(true); notify('mutate'); } }

let timer = null;
function schedulePersist(force) {
  clearTimeout(timer);
  timer = setTimeout(() => persist(force), 250);
}

async function persist(force) {
  const json = S.engine.project_json();
  if (S.mode === 'local') {
    lsSet('bpm:p:' + S.projectId, json);
    const idx = JSON.parse(lsGet('bpm:index') || '[]').filter((p) => p.id !== S.projectId);
    idx.push({ id: S.projectId, name: S.project.name, rev: S.project.rev });
    lsSet('bpm:index', JSON.stringify(idx));
    return;
  }
  if (S.saving) { schedulePersist(force); return; }
  S.saving = true;
  try {
    for (let attempt = 0; attempt < 3; attempt++) {
      const base = force ? '' : `?base_rev=${S.serverRev}`;
      const sentPending = S.pending.length;
      const sentBody = S.engine.project_json();
      const r = await fetch(`/api/projects/${S.projectId}${base}`, { method: 'PUT', headers: { 'content-type': 'application/json' }, body: sentBody });
      if (r.ok) {
        const ack = await r.json();
        S.serverRev = ack.rev;
        S.pending = S.pending.slice(sentPending);
        S.lastError = '';
        notify('saved');
        // edits made while the save was in flight still need to go out
        if (S.engine.project_json() !== sentBody) schedulePersist(false);
        return;
      }
      if (r.status === 409) {
        // someone else (an agent) changed it: take theirs and replay our unsynced calls on top
        const sj = await (await fetch('/api/projects/' + S.projectId, { cache: 'no-store' })).text();
        const pending = S.pending.slice();
        S.engine = Engine.from_json(sj);
        refresh();
        S.serverRev = S.project.rev;
        S.pending = [];
        for (const p of pending) { const o = JSON.parse(S.engine.call(p.name, JSON.stringify(p.args), S.actor, nowIso())); if (o.mutated) S.pending.push(p); else S.lastError = 'Could not re-apply your change after a concurrent edit: ' + o.error; }
        refresh();
        notify('rebased');
        continue;
      }
      S.lastError = 'Save failed: ' + (await r.text());
      notify('error');
      return;
    }
  } catch (e) {
    S.lastError = 'Offline: changes are kept in this tab (' + e.message + ')';
    notify('error');
  } finally { S.saving = false; }
}

async function poll() {
  if (S.mode !== 'server' || S.saving || S.pending.length) return;
  try {
    const r = await fetch('/api/projects', { cache: 'no-store' });
    if (!r.ok) return;
    const m = (await r.json()).find((p) => p.id === S.projectId);
    if (m && m.rev !== S.serverRev) {
      const pr = await fetch('/api/projects/' + S.projectId, { cache: 'no-store' });
      const txt = await pr.text();
      if (S.saving || S.pending.length) return; // the user edited while we were fetching
      S.engine = Engine.from_json(txt);
      refresh();
      S.serverRev = S.project.rev;
      notify('remote');
    }
  } catch { /* offline */ }
}

export async function importJson(text) {
  const e = Engine.from_json(text);
  const p = JSON.parse(e.project_json());
  S.engine = e;
  S.projectId = p.id;
  refresh();
  if (S.mode === 'server') await persist(true); else await persist();
  lsSet('bpm:current', p.id);
  notify('open');
}

/** Store a photo/document blob. Returns the key to reference in attachments. */
export async function putBlob(file) {
  const key = `photos/${Date.now()}-${file.name.replace(/[^a-zA-Z0-9._-]/g, '_')}`;
  if (S.mode === 'server') {
    const r = await fetch(`/api/projects/${S.projectId}/blob/${key}`, { method: 'PUT', headers: { 'content-type': file.type || 'application/octet-stream' }, body: file });
    if (!r.ok) throw new Error(await r.text());
    return key;
  }
  // local mode: downscale images into a data URL in localStorage
  const url = await new Promise((res, rej) => { const fr = new FileReader(); fr.onload = () => res(fr.result); fr.onerror = rej; fr.readAsDataURL(file); });
  let out = url;
  if (file.type.startsWith('image/')) {
    out = await new Promise((res) => { const im = new Image(); im.onload = () => { const k = Math.min(1, 800 / Math.max(im.width, im.height)); const c = document.createElement('canvas'); c.width = im.width * k; c.height = im.height * k; c.getContext('2d').drawImage(im, 0, 0, c.width, c.height); res(c.toDataURL('image/jpeg', 0.7)); }; im.onerror = () => res(url); im.src = url; });
  }
  lsSet(`bpm:blob:${S.projectId}:${key}`, out);
  return key;
}
export function blobUrl(key) {
  return S.mode === 'server' ? `/api/projects/${S.projectId}/blob/${key}` : (lsGet(`bpm:blob:${S.projectId}:${key}`) || '');
}

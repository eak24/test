import { boot, S, subscribe, call, q, undo, redo, listProjects, openProject, createProject, setToday } from './core.js';
import { $, $$, esc, toast, closeModal } from './ui.js';
import { UI, ACT, register, saveUI, go, openDrawer, closeDrawer, hooks } from './state.js';
import * as dashboard from './dashboard.js';
import * as directory from './directory.js';
import * as scope from './scope.js';
import * as deals from './deals.js';
import * as schedule from './schedule.js';
import * as planv from './planview.js';
import * as view3d from './view3d.js';
import * as tracking from './tracking.js';
import * as agent from './agent.js';

const VIEWS = {
  dashboard: { label: 'Dashboard', icon: '◧', mod: dashboard },
  directory: { label: 'Directory', icon: '☎', mod: directory },
  scope: { label: 'Scope', icon: '☰', mod: scope },
  quotes: { label: 'Quotes', icon: '＄', mod: deals },
  schedule: { label: 'Schedule', icon: '▤', mod: schedule },
  plan: { label: '2D Plan', icon: '⌗', mod: planv },
  model3d: { label: '3D As-built', icon: '⬡', mod: view3d },
  tracking: { label: 'Tracking', icon: '⚑', mod: tracking },
  agent: { label: 'Agent', icon: '⚙', mod: agent },
};

function refreshDrawer() { if (UI.partyId) directory.drawer(UI.partyId); else if (UI.taskId) schedule.taskDrawer(UI.taskId); else if (UI.sel && (UI.view === 'plan' || UI.view === 'model3d')) planv.elementDrawer(UI.sel); }

function renderNav() {
  let badge = 0;
  try { badge = q('next_actions').filter((a) => a.priority === 1).length; } catch {}
  $('#nav-items').innerHTML = Object.entries(VIEWS).map(([k, v]) => `<a data-act="go" data-view="${k}" class="${UI.view === k ? 'on' : ''}"><span>${v.icon}</span> ${v.label}${k === 'dashboard' && badge ? `<span class="badge">${badge}</span>` : ''}</a>`).join('');
  const projects = S.projectList || [];
  $('#project-switch').innerHTML = `<select data-change="switch-project" style="width:100%">${projects.map((p) => `<option value="${esc(p.id)}" ${p.id === S.projectId ? 'selected' : ''}>${esc(p.name)}</option>`).join('')}<option value="__new">+ New project…</option></select>`;
  $('#sync-state').innerHTML = `${S.mode === 'server' ? '● server' : '○ this browser'} · rev ${S.project.rev}${S.pending.length ? ' · saving…' : ''}<br>${esc(S.project.today)}${S.todayOverride ? ' (simulated)' : ''}`;
  $('#btn-undo').disabled = !S.undoable;
}

function render() {
  if (!S.project) return;
  renderNav();
  const v = VIEWS[UI.view] || VIEWS.dashboard;
  const main = $('#main');
  // the 3D view keeps its canvas; everything else rebuilds
  try { v.mod.render(main); } catch (e) { console.error(e); main.innerHTML = `<div class="panel"><b>Something went wrong rendering this view.</b><pre>${esc(e.stack || e.message)}</pre></div>`; }
}

document.addEventListener('click', (ev) => {
  const el = ev.target.closest('[data-act]');
  if (!el) return;
  const fn = ACT[el.dataset.act];
  if (fn) { ev.preventDefault?.(); try { fn(el, ev); } catch (e) { console.error(e); toast(e.message, 'err'); } }
});
document.addEventListener('change', (ev) => {
  const el = ev.target.closest('[data-change]');
  if (el && ACT[el.dataset.change]) { try { ACT[el.dataset.change](el, ev); } catch (e) { console.error(e); toast(e.message, 'err'); } }
});
document.addEventListener('submit', (ev) => {
  const f = ev.target.closest('[data-submit]');
  if (f && ACT[f.dataset.submit]) { ev.preventDefault(); try { ACT[f.dataset.submit](f, ev); } catch (e) { console.error(e); toast(e.message, 'err'); } }
});
document.addEventListener('keydown', (ev) => {
  if ((ev.ctrlKey || ev.metaKey) && ev.key === 'z' && !/INPUT|TEXTAREA|SELECT/.test(ev.target.tagName)) { ev.preventDefault(); ev.shiftKey ? redo() : undo(); }
  if (ev.key === 'Escape') { closeModal(); }
});

register('go', (el) => go(el.dataset.view));
register('close-modal', () => closeModal());
register('close-drawer', () => closeDrawer());
register('undo', () => undo());
register('redo', () => redo());
register('switch-project', async (el) => {
  if (el.value === '__new') {
    const name = prompt('Project name?'); if (!name) { render(); return; }
    const tpl = confirm('Start from the basement-finish template (plan + scope packages + 51-task schedule)?\nOK = basement template, Cancel = empty project') ? 'basement' : 'empty';
    const id = await createProject(name, name, tpl); S.projectList = await listProjects(); await openProject(id); return;
  }
  await openProject(el.value);
});

subscribe(async (why) => {
  if (why === 'open') { S.projectList = await listProjects(); view3d.reset?.(); }
  if (why === 'error') toast(S.lastError, 'err');
  render();
  refreshDrawer();
});

(async () => {
  try {
    await boot();
    S.projectList = await listProjects();
    const h = location.hash.slice(1);
    if (VIEWS[h]) UI.view = h;
    render();
  } catch (e) {
    console.error(e);
    $('#main').innerHTML = `<div class="panel"><b>Failed to start.</b><pre>${esc(e.stack || e.message)}</pre></div>`;
  }
})();
hooks.render = render;
hooks.leave = (next) => { if (UI.view === 'model3d' && next !== 'model3d') view3d.leave?.(); };
window.bpm = { S, call, q, go, UI, setToday };

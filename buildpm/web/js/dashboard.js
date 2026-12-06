import { S, call, q } from './core.js';
import { esc, money, shortDate, chip, label } from './ui.js';
import { UI, register, go, openDrawer } from './state.js';
import { openDraft } from './drafts.js';

export function render(main) {
  const b = q('brief');
  const sch = (() => { try { return q('schedule'); } catch { return null; } })();
  const p = S.project;
  const acts = q('next_actions');
  const pc = b.progress.percent;
  const over = b.budget.remaining.startsWith('-');
  main.innerHTML = `
  <div class="row sp"><div><h1>${esc(p.name)}</h1><div class="muted">${esc(p.address || 'Add an address in Agent → set_project')} · ${esc(p.description)}</div></div>
   <div class="row"><button data-act="open-report">Weekly report</button><button data-act="set-today" title="Simulate a different 'today' to see how the schedule and actions change">Date: ${esc(p.today)}${S.todayOverride ? ' ⏱' : ''}</button></div></div>
  <div class="cards">
    <div class="card"><div class="k">Progress</div><div class="v">${pc}%</div><div class="bar"><i style="width:${pc}%"></i></div><div class="small muted">${b.progress.tasks_done}/${b.progress.tasks_total} tasks</div></div>
    <div class="card"><div class="k">Projected finish</div><div class="v">${esc(shortDate(b.schedule.projected_finish))}</div><div class="small muted">${b.schedule.target_end ? 'target ' + shortDate(b.schedule.target_end) : 'no target set'}</div></div>
    <div class="card"><div class="k">Forecast vs budget</div><div class="v" style="color:var(${over ? '--bad' : '--good'})">${esc(b.budget.forecast)}</div><div class="small muted">budget ${esc(b.budget.budget)} · committed ${esc(b.budget.committed)}</div></div>
    <div class="card"><div class="k">Plan checks</div><div class="v">${b.plan.errors}<span class="small muted"> errors</span> ${b.plan.warnings}<span class="small muted"> warn</span></div><div class="small muted">${b.plan.floor_sqft} sq ft</div></div>
    <div class="card"><div class="k">Open</div><div class="v">${b.counts.open_issues}<span class="small muted"> issues</span> ${b.counts.open_rfis}<span class="small muted"> RFIs</span></div></div>
  </div>
  <div class="row" style="align-items:flex-start;gap:16px">
   <div class="grow" style="min-width:300px">
    <h2>Next actions <span class="muted small">(${acts.length}; an agent sees this same list via the <code>brief</code> tool)</span></h2>
    ${acts.slice(0, 14).map((a, i) => actionRow(a, i)).join('') || '<div class="panel muted">Nothing needs doing right now.</div>'}
    ${acts.length > 14 ? `<div class="muted small">+${acts.length - 14} more in the Agent view</div>` : ''}
   </div>
   <div style="width:340px;max-width:100%">
    <h2>Contractor pipeline</h2>
    <div class="panel">${b.pipeline.map((s) => `<div class="row sp small"><span>${label(s.status)}</span><b>${s.count}</b></div>`).join('')}</div>
    <h2>Critical path</h2>
    <div class="panel small">${b.schedule.critical_path.slice(0, 14).map((id) => { const t = p.tasks.find((x) => x.id === id); return chip(t ? t.name : id); }).join('') || '–'}</div>
    <h2>Top risks</h2>
    <div class="panel small">${b.top_risks.map((r) => `<div>(${r.score}) ${esc(r.title)}</div>`).join('') || '<span class="muted">None logged</span>'}</div>
    <h2>Recent activity</h2>
    <div class="panel small">${p.history.slice(-8).reverse().map((h) => `<div>${h.actor.startsWith('agent') ? `<span class="agent-tag">${esc(h.actor)}</span>` : `<span class="muted">${esc(h.actor)}</span>`} ${esc(h.summary)}</div>`).join('') || '<span class="muted">No changes yet</span>'}</div>
   </div>
  </div>`;
  if (UI.view === 'dashboard') bind(acts);
}

function actionRow(a, i) {
  const btn = a.suggest && a.suggest.tool === 'draft' ? `<button class="small primary" data-act="do-action" data-i="${i}">Draft</button>` : (a.party ? `<button class="small" data-act="do-action" data-i="${i}">Open</button>` : (a.package ? `<button class="small" data-act="do-action" data-i="${i}">Open</button>` : ''));
  return `<div class="action p${a.priority}"><div class="grow">${esc(a.text)}<div class="small muted">${esc(label(a.kind))}</div></div>${btn}</div>`;
}

let cached = [];
function bind(acts) { cached = acts; }
register('do-action', (el) => {
  const a = cached[+el.dataset.i];
  if (!a) return;
  if (a.suggest && a.suggest.tool === 'draft') return openDraft(a.suggest.args);
  if (a.party && a.kind !== 'order') { go('directory', { partyId: a.party }); import('./directory.js').then((m) => m.drawer(a.party)); return; }
  if (a.package) { go('scope', { pkgId: a.package }); }
});
register('open-report', () => {
  const md = q('report').markdown;
  import('./ui.js').then(({ modal }) => modal(`<h2 style="margin-top:0">Weekly report</h2><textarea style="min-height:420px">${esc(md)}</textarea><div class="row"><button class="primary" data-act="copy-report">Copy Markdown</button></div>`));
});
register('copy-report', async () => { await navigator.clipboard.writeText(q('report').markdown).catch(() => {}); });
register('set-today', async () => {
  const d = prompt('Simulate "today" (YYYY-MM-DD). Leave blank to use the real date.', S.todayOverride || S.project.today);
  if (d === null) return;
  const { setToday } = await import('./core.js');
  setToday(d.trim());
  if (d.trim()) call('set_project', { today: d.trim() });
});

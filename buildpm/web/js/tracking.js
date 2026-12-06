import { S, call, q } from './core.js';
import { esc, money, shortDate, chip, label, opt, modal, closeModal, toast, formData } from './ui.js';
import { UI, register, saveUI, go } from './state.js';

const TABS = [['budget', 'Budget & payments'], ['issues', 'Issues'], ['rfis', 'RFIs'], ['changes', 'Change orders'], ['risks', 'Risks'], ['decisions', 'Decisions']];

export function render(main) {
  const tab = UI.trackTab || 'budget';
  main.innerHTML = `<h1>Tracking</h1><div class="muted">Money, problems, questions and decisions: everything that isn't schedule or scope.</div>
   <div class="tabs">${TABS.map(([k, l]) => `<a data-act="track-tab" data-t="${k}" class="${tab === k ? 'on' : ''}">${l}</a>`).join('')}</div><div id="tbody"></div>`;
  document.getElementById('tbody').innerHTML = { budget, issues, rfis, changes, risks, decisions }[tab]();
}
register('track-tab', (el) => { UI.trackTab = el.dataset.t; saveUI(); go('tracking'); });

function budget() {
  const p = S.project; const b = q('budget');
  const over = b.remaining_cents < 0;
  return `<div class="cards"><div class="card"><div class="k">Budget</div><div class="v">${money(b.budget_cents)}</div><div class="small muted">+${money(b.contingency_cents)} contingency</div></div>
   <div class="card"><div class="k">Forecast</div><div class="v" style="color:var(--${over ? 'bad' : 'good'})">${money(b.forecast_cents)}</div><div class="small muted">${money(b.remaining_cents)} remaining</div></div>
   <div class="card"><div class="k">Committed</div><div class="v">${money(b.committed_cents)}</div><div class="small muted">incl. ${money(b.approved_changes_cents)} approved changes</div></div>
   <div class="card"><div class="k">Paid</div><div class="v">${money(b.paid_cents)}</div><div class="small muted">${money(b.pending_changes_cents)} changes pending</div></div></div>
  <div class="panel" style="padding:0;overflow:auto"><table><thead><tr><th>Package</th><th>Guide range</th><th>Best quote</th><th>Committed</th><th>Paid</th><th></th></tr></thead><tbody>
  ${b.lines.map((l) => `<tr><td>${esc(l.title)}</td><td class="small">${l.high_cents ? money(l.low_cents) + ' – ' + money(l.high_cents) : '–'}</td><td>${l.best_quote_cents ? money(l.best_quote_cents) : '–'}</td><td>${l.committed_cents ? money(l.committed_cents) : '–'}</td><td>${l.paid_cents ? money(l.paid_cents) : '–'}</td><td>${chip(l.status, l.status === 'committed' ? 'good' : l.status === 'quoted' ? 'info' : '')}</td></tr>`).join('')}</tbody></table></div>
  <h2>Payments <button class="small" data-act="add-payment">+ Payment</button></h2>
  <div class="panel" style="padding:0;overflow:auto"><table><thead><tr><th>Party</th><th>For</th><th>Amount</th><th>Due</th><th>Paid</th><th>Waiver</th><th></th></tr></thead><tbody>
  ${p.payments.map((x) => `<tr><td>${esc(p.parties.find((y) => y.id === x.party_id)?.name || x.party_id)}</td><td class="small">${esc(x.label)}</td><td>${money(x.amount_cents)}</td><td><input type="date" value="${x.due || ''}" data-change="pay-due" data-id="${x.id}"></td><td>${x.paid ? shortDate(x.paid) : ''}</td><td>${x.paid ? (x.waiver ? '✓' : chip('missing', 'warn')) : ''}</td><td>${x.paid ? '' : `<button class="small" data-act="mark-paid" data-id="${x.id}">Mark paid</button>`}</td></tr>`).join('') || '<tr><td colspan="7" class="muted">Payments appear when you accept a quote.</td></tr>'}</tbody></table></div>`;
}
register('pay-due', (el) => call('update', { collection: 'payments', id: el.dataset.id, set: { due: el.value || null } }));
register('mark-paid', (el) => { const w = confirm('Did you receive a lien waiver for this payment?\nOK = yes'); call('mark_paid', { payment: el.dataset.id, waiver: w }); });
register('add-payment', () => modal(`<h2 style="margin-top:0">Schedule a payment</h2><form data-submit="create-payment" class="grid"><label class="f">Party<select name="party">${S.project.parties.map((x) => `<option value="${x.id}">${esc(x.name)}</option>`).join('')}</select></label><label class="f">Label<input name="label" required></label><label class="f">Amount $<input name="amount" type="number" step="any" required></label><label class="f">Due<input name="due" type="date"></label><button class="primary">Add</button></form>`));
register('create-payment', (f) => { const d = formData(f); const o = call('add_payment', { party: d.party, label: d.label, amount: +d.amount, due: d.due || undefined }); if (!o.ok) return toast(o.error, 'err'); closeModal(); });

function issues() {
  const p = S.project;
  return `<div class="row sp"><span></span><button class="primary" data-act="add-issue">+ Issue</button></div>
  <div class="panel" style="padding:0;overflow:auto"><table><thead><tr><th>#</th><th>Issue</th><th>Severity</th><th>Where</th><th>Assignee</th><th>Status</th><th></th></tr></thead><tbody>
  ${p.issues.map((i) => `<tr><td>${i.id}</td><td>${esc(i.title)}<div class="small muted">${esc(i.detail)}</div></td><td>${chip(i.severity, i.severity === 'high' || i.severity === 'critical' ? 'bad' : 'warn')}</td><td>${i.element_id ? `<a style="cursor:pointer;color:var(--accent)" data-act="goto-el3d" data-id="${i.element_id}">${i.element_id}</a>` : ''}</td><td>${esc(p.parties.find((x) => x.id === i.assignee)?.name || '')}</td><td>${chip(label(i.status), i.status === 'resolved' ? 'good' : '')}</td><td>${['open', 'in_progress'].includes(i.status) ? `<button class="small" data-act="resolve-issue" data-id="${i.id}">Resolve</button>` : ''}</td></tr>`).join('') || '<tr><td colspan="7" class="muted">No issues. Pin them on the 3D model or add them here.</td></tr>'}</tbody></table></div>`;
}
register('goto-el3d', (el) => { UI.sel = el.dataset.id; go('model3d'); import('./planview.js').then((m) => m.elementDrawer(el.dataset.id)); });
register('resolve-issue', (el) => { const n = prompt('Resolution note?') ?? ''; call('resolve_issue', { issue: el.dataset.id, note: n }); });
register('add-issue', () => modal(`<h2 style="margin-top:0">New issue</h2><form data-submit="create-issue" class="grid"><label class="f" style="grid-column:1/-1">Title<input name="title" required></label><label class="f">Severity<select name="severity">${opt(['low', 'medium', 'high', 'critical'], 'medium')}</select></label><label class="f">Plan element id<input name="element" placeholder="e.g. O-001"></label><label class="f">Assignee<select name="assignee"><option value="">–</option>${S.project.parties.map((x) => `<option value="${x.id}">${esc(x.name)}</option>`).join('')}</select></label><label class="f" style="grid-column:1/-1">Detail<textarea name="detail" style="min-height:60px;font-family:inherit"></textarea></label><button class="primary">Open issue</button></form>`));
register('create-issue', (f) => { const d = formData(f); const o = call('add_issue', { title: d.title, severity: d.severity, element: d.element || undefined, assignee: d.assignee || undefined, detail: d.detail }); if (!o.ok) return toast(o.error, 'err'); closeModal(); });

function rfis() {
  const p = S.project;
  return `<div class="row sp"><span></span><button class="primary" data-act="add-rfi">+ RFI</button></div>
  <div class="panel" style="padding:0;overflow:auto"><table><thead><tr><th>#</th><th>Question</th><th>To</th><th>Due</th><th>Answer</th><th></th></tr></thead><tbody>
  ${p.rfis.map((r) => `<tr><td>${r.id}</td><td>${esc(r.question)}${r.impacts_cost ? ' ' + chip('cost', 'warn') : ''}${r.impacts_schedule ? ' ' + chip('schedule', 'warn') : ''}</td><td>${esc(p.parties.find((x) => x.id === r.to_party)?.name || '')}</td><td>${shortDate(r.due)}</td><td class="small">${esc(r.answer)}</td><td>${r.status === 'open' ? `<button class="small" data-act="answer-rfi" data-id="${r.id}">Answer</button> <button class="small" data-act="draft" data-kind="rfi" data-quote="${r.id}" data-party="${r.to_party}">Draft</button>` : chip('answered', 'good')}</td></tr>`).join('') || '<tr><td colspan="6" class="muted">No RFIs yet.</td></tr>'}</tbody></table></div>`;
}
register('answer-rfi', (el) => { const a = prompt('Answer?'); if (a) call('answer_rfi', { rfi: el.dataset.id, answer: a }); });
register('add-rfi', () => modal(`<h2 style="margin-top:0">New RFI</h2><form data-submit="create-rfi" class="grid"><label class="f" style="grid-column:1/-1">Question<textarea name="question" required style="min-height:60px;font-family:inherit"></textarea></label><label class="f">To<select name="to">${S.project.parties.map((x) => `<option value="${x.id}">${esc(x.name)}</option>`).join('')}</select></label><label class="f">Due<input type="date" name="due"></label><label class="small"><input type="checkbox" name="cost"> affects cost</label><label class="small"><input type="checkbox" name="sched"> affects schedule</label><button class="primary">Create</button></form>`));
register('create-rfi', (f) => { const d = formData(f); const o = call('add_rfi', { question: d.question, to: d.to, due: d.due || undefined, impacts_cost: !!d.cost, impacts_schedule: !!d.sched }); if (!o.ok) return toast(o.error, 'err'); closeModal(); });

function changes() {
  const p = S.project;
  return `<div class="row sp"><span></span><button class="primary" data-act="add-change">+ Change order</button></div>
  <div class="panel" style="padding:0;overflow:auto"><table><thead><tr><th>#</th><th>Change</th><th>Party</th><th>Cost</th><th>Days</th><th>Status</th><th></th></tr></thead><tbody>
  ${p.changes.map((c) => `<tr><td>${c.id}</td><td>${esc(c.title)}<div class="small muted">${esc(c.reason)}</div></td><td>${esc(p.parties.find((x) => x.id === c.party_id)?.name || '')}</td><td>${money(c.delta_cents)}</td><td>${c.delta_days}</td><td>${chip(label(c.status), c.status === 'approved' ? 'good' : c.status === 'rejected' ? 'bad' : 'warn')}</td><td>${c.status === 'proposed' ? `<button class="small primary" data-act="chg" data-id="${c.id}" data-s="approved">Approve</button> <button class="small" data-act="chg" data-id="${c.id}" data-s="rejected">Reject</button>` : ''}</td></tr>`).join('') || '<tr><td colspan="7" class="muted">No change orders. Never let work start on a change without a written price.</td></tr>'}</tbody></table></div>`;
}
register('chg', (el) => call('set_change_status', { change: el.dataset.id, status: el.dataset.s }));
register('add-change', () => modal(`<h2 style="margin-top:0">Change order</h2><form data-submit="create-change" class="grid"><label class="f" style="grid-column:1/-1">What changes<input name="title" required></label><label class="f">Party<select name="party">${S.project.parties.map((x) => `<option value="${x.id}">${esc(x.name)}</option>`).join('')}</select></label><label class="f">Cost Δ $<input name="delta" type="number" step="any" required></label><label class="f">Days Δ<input name="days" type="number" value="0"></label><label class="f" style="grid-column:1/-1">Why<input name="reason"></label><button class="primary">Add</button></form>`));
register('create-change', (f) => { const d = formData(f); const o = call('add_change', { title: d.title, party: d.party, delta: +d.delta, delta_days: +d.days, reason: d.reason }); if (!o.ok) return toast(o.error, 'err'); closeModal(); });

function risks() {
  const p = S.project;
  return `<div class="row sp"><span></span><button class="primary" data-act="add-risk">+ Risk</button></div>
  <div class="panel" style="padding:0;overflow:auto"><table><thead><tr><th>Score</th><th>Risk</th><th>L×I</th><th>Mitigation</th><th></th></tr></thead><tbody>
  ${p.risks.slice().sort((a, b) => b.likelihood * b.impact - a.likelihood * a.impact).map((r) => `<tr style="${r.open ? '' : 'opacity:.5'}"><td><b>${r.likelihood * r.impact}</b></td><td>${esc(r.title)}</td><td class="small">${r.likelihood}×${r.impact}</td><td class="small">${esc(r.mitigation)}</td><td>${r.open ? `<button class="small" data-act="close-risk" data-id="${r.id}">Close</button>` : ''}</td></tr>`).join('') || '<tr><td colspan="5" class="muted">No risks logged.</td></tr>'}</tbody></table></div>`;
}
register('close-risk', (el) => call('update', { collection: 'risks', id: el.dataset.id, set: { open: false } }));
register('add-risk', () => modal(`<h2 style="margin-top:0">New risk</h2><form data-submit="create-risk" class="grid"><label class="f" style="grid-column:1/-1">Risk<input name="title" required></label><label class="f">Likelihood 1-5<input name="l" type="number" min="1" max="5" value="3"></label><label class="f">Impact 1-5<input name="i" type="number" min="1" max="5" value="3"></label><label class="f" style="grid-column:1/-1">Mitigation<input name="m"></label><button class="primary">Add</button></form>`));
register('create-risk', (f) => { const d = formData(f); const o = call('add_risk', { title: d.title, likelihood: +d.l, impact: +d.i, mitigation: d.m }); if (!o.ok) return toast(o.error, 'err'); closeModal(); });

function decisions() {
  const p = S.project;
  return `<div class="row sp"><span></span><button class="primary" data-act="add-decision">+ Decision</button></div>
  <div class="panel"><div class="tl">${p.decisions.slice().reverse().map((d) => `<div class="it"><div class="small muted">${shortDate(d.date)}${d.by ? ' · ' + (d.by.startsWith('agent') ? `<span class="agent-tag">${esc(d.by)}</span>` : esc(d.by)) : ''}</div><b>${esc(d.title)}</b><div class="small">${esc(d.why)}</div></div>`).join('') || '<div class="muted">No decisions recorded.</div>'}</div></div>`;
}
register('add-decision', () => { const t = prompt('Decision?'); if (!t) return; const w = prompt('Why?') || ''; call('add_decision', { title: t, why: w }); });

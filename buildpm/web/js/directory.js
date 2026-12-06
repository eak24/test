import { S, call, q } from './core.js';
import { esc, money, shortDate, chip, label, opt, modal, closeModal, toast, formData, GRASP, GRASP_COLOR } from './ui.js';
import { UI, register, saveUI, openDrawer, closeDrawer } from './state.js';

const STATUSES = ['prospect', 'contacted', 'site_visit', 'quoted', 'negotiating', 'hired', 'complete', 'declined'];
const statusCls = { hired: 'good', complete: 'good', declined: 'bad', negotiating: 'warn', quoted: 'info' };

export function render(main) {
  const p = S.project;
  const trades = q('trades');
  const list = q('parties', { trade: UI.dirTrade || undefined, q: UI.dirText || undefined });
  main.innerHTML = `
  <div class="row sp"><div><h1>Contractors & consultants</h1><div class="muted">Everyone you've talked to, what they understand about the scope, and where each stands.</div></div>
   <button class="primary" data-act="add-party">+ Add</button></div>
  <div class="row" style="margin:10px 0">
    <select data-change="dir-trade"><option value="">All trades</option>${trades.map((t) => `<option value="${t.key}" ${UI.dirTrade === t.key ? 'selected' : ''}>${esc(t.label)}</option>`).join('')}</select>
    <input id="dir-text" placeholder="Search name, notes…" value="${esc(UI.dirText)}" data-change="dir-text">
    <span class="muted small">${list.length} shown</span>
  </div>
  <div class="panel" style="padding:0;overflow:auto"><table>
   <thead><tr><th>Name</th><th>Trades</th><th>Status</th><th>Scope understood</th><th>Quotes</th><th>Last contact</th><th>Follow-up</th></tr></thead>
   <tbody>${list.map(({ party: x, last_contact, quotes }) => {
     const fu = p.interactions.filter((i) => i.party_id === x.id && i.follow_up_on && !i.follow_up_done).map((i) => i.follow_up_on).sort()[0];
     const overdue = fu && fu <= p.today;
     const us = p.understandings.filter((u) => u.party_id === x.id);
     let cov = '–';
     if (us.length) { let c = 0, t = 0; for (const u of us) { try { const cv = q('scope_coverage', { package: u.package_id }); const r = cv.rows.find((r) => r.party_id === x.id); if (r) { c += r.covered; t += r.total; } } catch {} } cov = t ? `${c}/${t}` : '–'; }
     return `<tr class="click" data-act="open-party" data-id="${x.id}"><td><b>${esc(x.name)}</b><div class="small muted">${esc(x.company)}</div></td>
      <td>${x.trades.map((t) => chip(t)).join('')}</td><td>${chip(label(x.status), statusCls[x.status] || '')}</td><td>${cov}</td><td>${quotes}</td><td>${shortDate(last_contact)}</td>
      <td>${fu ? chip(shortDate(fu), overdue ? 'bad' : 'warn') : ''}</td></tr>`;
   }).join('') || '<tr><td colspan="7" class="muted">No one yet. Add contractors from referrals, then log each conversation.</td></tr>'}</tbody></table></div>`;
  const inp = document.getElementById('dir-text');
  if (inp && document.activeElement === document.body && UI.dirText) { /* keep focus behaviour simple */ }
  if (UI.partyId) drawer(UI.partyId);
}

register('dir-trade', (el) => { UI.dirTrade = el.value; saveUI(); window.bpm.go('directory'); });
register('dir-text', (el) => { UI.dirText = el.value; saveUI(); window.bpm.go('directory'); setTimeout(() => { const i = document.getElementById('dir-text'); i && (i.focus(), i.setSelectionRange(i.value.length, i.value.length)); }, 0); });
register('open-party', (el) => { UI.partyId = el.dataset.id; drawer(el.dataset.id); });

export function drawer(id) {
  const p = S.project;
  let d;
  try { d = q('party', { party: id }); } catch { closeDrawer(); return; }
  const x = d.party;
  UI.partyId = id;
  const pkgs = p.packages.filter((k) => x.trades.includes(k.trade));
  const allPk = p.packages;
  openDrawer(`
  <div class="drawer-h"><div><b>${esc(x.name)}</b> <span class="muted small">${esc(x.id)}</span></div><button data-act="close-drawer">×</button></div>
  <div class="drawer-b">
   <div class="row"><select data-change="party-status" data-id="${x.id}">${opt(STATUSES, x.status)}</select>
    <label class="small"><input type="checkbox" data-change="party-flag" data-id="${x.id}" data-k="licensed" ${x.licensed ? 'checked' : ''}> licensed</label>
    <label class="small"><input type="checkbox" data-change="party-flag" data-id="${x.id}" data-k="insured" ${x.insured ? 'checked' : ''}> insured</label></div>
   <div class="kv" style="margin:10px 0">
     <div>Company</div><div>${esc(x.company) || '–'}</div><div>Trades</div><div>${x.trades.map((t) => chip(t)).join('')}</div>
     <div>Phone</div><div>${esc(x.phone) || '–'}</div><div>Email</div><div>${esc(x.email) || '–'}</div>
     <div>Source</div><div>${esc(x.source) || '–'}</div><div>Available</div><div>${shortDate(x.available_from)}</div><div>Rating</div><div>${x.rating ?? '–'}</div>
     <div>Notes</div><div>${esc(x.notes) || '–'}</div></div>
   <div class="row"><button class="small" data-act="edit-party" data-id="${x.id}">Edit</button>
    <button class="small danger" data-act="archive-party" data-id="${x.id}">Archive</button></div>

   <h3>Log a conversation</h3>
   <form data-submit="log-interaction" class="grid" data-party="${x.id}">
     <label class="f">Channel<select name="channel">${opt(['call', 'email', 'text', 'site_visit', 'meeting', 'portal'], 'call')}</select></label>
     <label class="f">About<select name="package"><option value="">(general)</option>${allPk.map((k) => `<option value="${k.id}">${esc(k.title)}</option>`).join('')}</select></label>
     <label class="f" style="grid-column:1/-1">What was said<textarea name="summary" required style="min-height:54px;font-family:inherit"></textarea></label>
     <label class="f">Follow up on<input type="date" name="follow_up_on"></label>
     <button class="primary">Log</button></form>

   <h3>Scope understanding</h3>
   ${d.understanding.map((u) => understanding(u, x)).join('') || '<div class="muted small">Not briefed on any package yet.</div>'}
   <div class="row"><select id="brief-pkg">${pkgs.concat(allPk.filter((k) => !pkgs.includes(k))).map((k) => `<option value="${k.id}">${esc(k.title)}</option>`).join('')}</select>
    <button class="small" data-act="brief-party" data-id="${x.id}">Draft scope brief</button>
    <button class="small" data-act="track-party-scope" data-id="${x.id}">Track understanding…</button></div>

   <h3>Quotes</h3>
   ${d.quotes.map((qq) => `<div class="row sp small"><span>${esc(qq.id)} · ${esc(p.packages.find((k) => k.id === qq.package_id)?.title || '')}</span><span>${money(qq.lines.length ? qq.lines.filter((l) => !l.optional).reduce((s, l) => s + (l.total_cents || Math.round(l.qty * l.unit_cents)), 0) : qq.lump_sum_cents)} ${chip(label(qq.status))}</span></div>`).join('') || '<div class="muted small">No quotes yet.</div>'}

   <h3>History</h3>
   <div class="tl">${d.interactions.map((i) => `<div class="it"><div class="small muted">${shortDate(i.date)} · ${label(i.channel)}${i.package_id ? ' · ' + esc(p.packages.find((k) => k.id === i.package_id)?.title || '') : ''}${i.follow_up_on && !i.follow_up_done ? ` · follow up ${shortDate(i.follow_up_on)} <a data-act="done-followup" data-id="${i.id}" style="cursor:pointer;color:var(--accent)">done</a>` : ''}</div>${esc(i.summary)}${i.action_items.length ? '<div class="small muted">→ ' + i.action_items.map(esc).join('; ') + '</div>' : ''}</div>`).join('') || '<div class="muted small">No conversations logged.</div>'}</div>
   <div class="row" style="margin-top:8px"><button class="small" data-act="draft" data-kind="followup" data-party="${x.id}">Draft follow-up</button></div>
  </div>`);
}

function understanding(u, x) {
  const p = S.project;
  const pkg = p.packages.find((k) => k.id === u.package);
  const pct = u.total ? Math.round(100 * u.covered / u.total) : 0;
  return `<div class="panel" style="padding:8px"><div class="row sp"><b class="small">${esc(u.title)}</b><span class="small">${u.covered}/${u.total} ${u.mismatches ? chip(u.mismatches + ' mismatch', 'bad') : ''}${u.stale ? chip('stale', 'warn') : ''}</span></div>
   <div class="bar" style="margin:4px 0"><i style="width:${pct}%"></i></div>
   ${u.items.map((it) => `<div class="row small" style="margin:3px 0"><span class="grow" title="${esc(it.text)}">${esc(it.text.length > 54 ? it.text.slice(0, 54) + '…' : it.text)}</span>
     <select data-change="set-grasp" data-party="${x.id}" data-pkg="${u.package}" data-req="${it.requirement}" style="background:${GRASP_COLOR[it.grasp]};color:#fff;border:0">${opt(GRASP, it.grasp)}</select></div>
     ${it.their_version ? `<div class="small muted" style="margin-left:6px">“${esc(it.their_version)}”</div>` : ''}`).join('')}
   ${u.extra_assumptions.length ? `<div class="small muted">Extra assumptions: ${u.extra_assumptions.map(esc).join('; ')}</div>` : ''}</div>`;
}

register('party-status', (el) => { call('update', { collection: 'parties', id: el.dataset.id, set: { status: el.value } }); });
register('party-flag', (el) => { call('update', { collection: 'parties', id: el.dataset.id, set: { [el.dataset.k]: el.checked } }); });
register('archive-party', (el) => { if (confirm('Archive this party? They stay in history but leave the directory.')) { call('update', { collection: 'parties', id: el.dataset.id, set: { archived: true } }); closeDrawer(); } });
register('done-followup', (el) => { call('complete_follow_up', { interaction: el.dataset.id }); });
register('log-interaction', (f) => {
  const d = formData(f);
  const o = call('log_interaction', { party: f.dataset.party, channel: d.channel, summary: d.summary, package: d.package || undefined, follow_up_on: d.follow_up_on || undefined });
  if (!o.ok) toast(o.error, 'err'); else toast('Logged');
});
register('brief-party', (el) => { const pkg = document.getElementById('brief-pkg').value; import('./drafts.js').then((m) => m.openDraft({ kind: 'scope_brief', party: el.dataset.id, package: pkg })); });
register('set-grasp', (el) => {
  const o = call('record_understanding', { party: el.dataset.party, package: el.dataset.pkg, items: [{ requirement: el.dataset.req, grasp: el.value }] });
  if (!o.ok) toast(o.error, 'err');
});
register('track-party-scope', (el) => {
  const pkg = document.getElementById('brief-pkg').value;
  const k = S.project.packages.find((x) => x.id === pkg);
  modal(`<h2 style="margin-top:0">What did ${esc(S.project.parties.find((x) => x.id === el.dataset.id)?.name)} say about ${esc(k.title)}?</h2>
   <form data-submit="save-understanding" data-party="${el.dataset.id}" data-pkg="${pkg}">
   ${k.requirements.map((r, i) => `<div class="row" style="margin:6px 0"><div class="grow small">${esc(r.text)}</div>
     <select name="g${i}">${opt(GRASP, (S.project.understandings.find((u) => u.party_id === el.dataset.id && u.package_id === pkg)?.items.find((it) => it.requirement_id === r.id)?.grasp) || 'not_discussed')}</select>
     <input name="t${i}" placeholder="their words" style="width:200px"></div>`).join('')}
   <label class="f">Extra assumptions they made (one per line)<textarea name="extra" style="min-height:50px"></textarea></label>
   <label class="small"><input type="checkbox" name="briefed" checked> I briefed them on the current scope version</label>
   <div class="row" style="margin-top:8px"><button class="primary">Save</button></div></form>`);
});
register('save-understanding', (f) => {
  const d = formData(f); const k = S.project.packages.find((x) => x.id === f.dataset.pkg);
  const items = k.requirements.map((r, i) => ({ requirement: r.id, grasp: d['g' + i], their_version: d['t' + i] || '' })).filter((it, i) => it.grasp !== 'not_discussed' || it.their_version);
  const o = call('record_understanding', { party: f.dataset.party, package: f.dataset.pkg, items, extra_assumptions: (d.extra || '').split('\n').map((s) => s.trim()).filter(Boolean), briefed: !!d.briefed });
  if (!o.ok) toast(o.error, 'err'); else { toast(o.value.results[0].summary); closeModal(); }
});

function partyForm(x) {
  const trades = q('trades');
  x = x || { name: '', company: '', kind: 'contractor', trades: [], phone: '', email: '', source: '', notes: '' };
  return `<form data-submit="${x.id ? 'save-party' : 'create-party'}" data-id="${x.id || ''}" class="grid">
   <label class="f">Name<input name="name" required value="${esc(x.name)}"></label>
   <label class="f">Company<input name="company" value="${esc(x.company)}"></label>
   <label class="f">Kind<select name="kind">${opt(['contractor', 'consultant', 'supplier', 'inspector', 'authority'], x.kind)}</select></label>
   <label class="f">Phone<input name="phone" value="${esc(x.phone)}"></label><label class="f">Email<input name="email" type="email" value="${esc(x.email)}"></label>
   <label class="f">Source<input name="source" value="${esc(x.source)}" placeholder="referral, Google, HomeAdvisor…"></label>
   <label class="f" style="grid-column:1/-1">Trades<select name="trades" multiple size="6">${trades.map((t) => `<option value="${t.key}" ${x.trades.includes(t.key) ? 'selected' : ''}>${esc(t.label)}</option>`).join('')}</select></label>
   <label class="f" style="grid-column:1/-1">Notes<textarea name="notes" style="min-height:50px;font-family:inherit">${esc(x.notes)}</textarea></label>
   <button class="primary">${x.id ? 'Save' : 'Add'}</button></form>`;
}
register('add-party', () => modal('<h2 style="margin-top:0">Add contractor / consultant</h2>' + partyForm()));
register('edit-party', (el) => modal('<h2 style="margin-top:0">Edit</h2>' + partyForm(S.project.parties.find((x) => x.id === el.dataset.id))));
register('create-party', (f) => {
  const d = formData(f); const trades = [...f.querySelector('[name=trades]').selectedOptions].map((o) => o.value);
  const o = call('add_party', { name: d.name, company: d.company, kind: d.kind, phone: d.phone, email: d.email, source: d.source, notes: d.notes, trades });
  if (!o.ok) return toast(o.error, 'err'); closeModal(); UI.partyId = o.value.results[0].id; drawer(UI.partyId);
});
register('save-party', (f) => {
  const d = formData(f); const trades = [...f.querySelector('[name=trades]').selectedOptions].map((o) => o.value);
  const o = call('update', { collection: 'parties', id: f.dataset.id, set: { name: d.name, company: d.company, kind: d.kind, phone: d.phone, email: d.email, source: d.source, notes: d.notes, trades } });
  if (!o.ok) return toast(o.error, 'err'); closeModal();
});

import { S, call, q } from './core.js';
import { esc, money, shortDate, chip, label, opt, modal, closeModal, toast, formData, GRASP_COLOR } from './ui.js';
import { UI, register, saveUI, go } from './state.js';
import { openDraft } from './drafts.js';

export function render(main) {
  const p = S.project;
  if (!UI.pkgId || !p.packages.find((k) => k.id === UI.pkgId)) UI.pkgId = p.packages.find((k) => p.quotes.some((x) => x.package_id === k.id))?.id || p.packages[0]?.id;
  const quoted = new Set(p.quotes.map((x) => x.package_id));
  main.innerHTML = `<div class="row sp"><div><h1>Quotes & negotiation</h1><div class="muted">Bids leveled to the same scope, with counteroffers drafted from the numbers.</div></div>
   <div class="row"><select data-change="quote-pkg">${p.packages.map((k) => `<option value="${k.id}" ${k.id === UI.pkgId ? 'selected' : ''}>${quoted.has(k.id) ? '● ' : ''}${esc(k.title)}</option>`).join('')}</select>
   <button class="primary" data-act="add-quote">+ Quote</button></div></div>
   <div class="tabs"><a data-act="quote-tab" data-t="compare" class="${UI.quoteTab === 'compare' ? 'on' : ''}">Compare</a><a data-act="quote-tab" data-t="negotiate" class="${UI.quoteTab === 'negotiate' ? 'on' : ''}">Negotiate</a></div>
   <div id="deal-body"></div>`;
  const body = document.getElementById('deal-body');
  if (!UI.pkgId) { body.innerHTML = '<div class="panel muted">No packages.</div>'; return; }
  body.innerHTML = UI.quoteTab === 'compare' ? compare() : negotiate();
}

function compare() {
  const p = S.project;
  const c = q('compare_quotes', { package: UI.pkgId });
  if (!c.rows.length) return `<div class="panel muted">No quotes for this package yet. Use “+ Quote” after a contractor sends one. ${p.packages.find((k) => k.id === UI.pkgId)?.budget ? 'Guide range: ' + money(p.packages.find((k) => k.id === UI.pkgId).budget[0]) + ' – ' + money(p.packages.find((k) => k.id === UI.pkgId).budget[1]) : ''}</div>`;
  return `<div class="panel"><b>Recommendation:</b> ${esc(c.recommendation)}<div class="small muted">Range ${money(c.low_cents)} – ${money(c.high_cents)} · median ${money(c.median_cents)}</div></div>
  <div class="panel" style="padding:0;overflow:auto"><table><thead><tr><th>#</th><th>Party</th><th>Quoted</th><th>Leveled</th><th>Payment</th><th>Time</th><th>Flags</th><th>Status</th><th></th></tr></thead><tbody>
  ${c.rows.slice().sort((a, b) => a.rank - b.rank).map((r) => `<tr><td><b>${r.rank}</b></td><td><b>${esc(r.party_name)}</b><div class="small muted">${r.quote_id} · ${shortDate(r.date)}</div></td>
    <td>${money(r.total_cents)}${r.allowance_cents ? `<div class="small muted">${money(r.allowance_cents)} allowances</div>` : ''}</td>
    <td><b>${money(r.leveled_cents)}</b>${r.gap_cost_cents ? `<div class="small muted">+${money(r.gap_cost_cents)} gaps${r.gap_cost_known ? '' : ' (est.)'}</div>` : ''}</td>
    <td class="small">${r.deposit_percent ? r.deposit_percent + '% up front' : '–'}</td>
    <td class="small">${r.duration_days ?? '?'}d work${r.lead_days != null ? ` · starts in ${r.lead_days}d` : ''}${r.warranty_months ? ` · ${r.warranty_months}mo warranty` : ''}</td>
    <td class="small">${r.flags.map((f) => chip(f, /Front|Not licensed|No insurance|expired|not covered/.test(f) ? 'warn' : '')).join('')}</td>
    <td>${chip(label(r.status), r.status === 'accepted' ? 'good' : r.status === 'rejected' ? 'bad' : '')}</td>
    <td style="white-space:nowrap"><button class="small" data-act="quote-status" data-q="${r.quote_id}" data-s="shortlisted">★</button> <button class="small" data-act="counter" data-q="${r.quote_id}">Counter</button> ${r.status !== 'accepted' ? `<button class="small primary" data-act="accept-quote" data-q="${r.quote_id}">Accept</button>` : ''}</td></tr>`).join('')}
  </tbody></table></div>
  <h3>Requirement coverage</h3>
  <div class="panel" style="padding:0;overflow:auto"><table><thead><tr><th>Requirement</th>${c.rows.map((r) => `<th>${esc(r.party_name.split(' ')[0])}</th>`).join('')}</tr></thead><tbody>
  ${c.requirements.map((rq) => `<tr><td class="small">${esc(rq.text)}</td>${c.rows.map((r) => { const has = (c.matrix[r.quote_id] || []).includes(rq.id); return `<td style="text-align:center;color:${has ? 'var(--good)' : 'var(--bad)'}">${has ? '✓' : '✗'}</td>`; }).join('')}</tr>`).join('')}
  </tbody></table></div>
  <div class="row"><button data-act="draft" data-kind="request_itemization" data-quote="${c.rows[0].quote_id}">Ask lowest for itemization</button></div>`;
}

function negotiate() {
  const p = S.project;
  const quotes = q('compare_quotes', { package: UI.pkgId }).rows.filter((r) => r.status !== 'rejected');
  if (!quotes.length) return '<div class="panel muted">Nothing to negotiate: no live quotes for this package.</div>';
  const party = UI.dealParty && quotes.find((r) => r.party_id === UI.dealParty) ? UI.dealParty : quotes.sort((a, b) => a.rank - b.rank)[0].party_id;
  UI.dealParty = party;
  const row = quotes.find((r) => r.party_id === party);
  const adv = q('advise_counter', { quote: row.quote_id });
  const neg = p.negotiations.find((n) => n.party_id === party && n.package_id === UI.pkgId);
  return `<div class="row" style="margin-bottom:8px">${quotes.map((r) => `<button data-act="deal-party" data-id="${r.party_id}" class="${r.party_id === party ? 'primary' : ''}">${esc(r.party_name)} · ${money(r.total_cents)}</button>`).join('')}</div>
  <div class="row" style="align-items:flex-start;gap:14px">
   <div class="grow" style="min-width:300px"><div class="panel"><h3 style="margin-top:0">Advice</h3>
     <div class="cards" style="margin:0 0 8px"><div class="card"><div class="k">Their price</div><div class="v">${money(adv.their_cents)}</div></div><div class="card"><div class="k">Open at</div><div class="v">${money(adv.anchor_cents)}</div></div><div class="card"><div class="k">Target</div><div class="v">${money(adv.target_cents)}</div></div><div class="card"><div class="k">Walk away above</div><div class="v">${money(adv.walk_away_cents)}</div></div></div>
     <ul class="small">${adv.rationale.map((r) => `<li>${esc(r)}</li>`).join('')}</ul>
     <div class="small muted">Levers:</div><ul class="small">${adv.levers.map((r) => `<li>${esc(r)}</li>`).join('')}</ul></div>
    <div class="panel"><h3 style="margin-top:0">Draft a message</h3>
     <div class="row"><select id="d-strategy"><option value="price">Price counter</option><option value="terms">Payment terms</option><option value="scope">Scope adjustments</option><option value="timing">Timing flexibility</option></select>
     <select id="d-tone"><option value="friendly">Friendly</option><option value="firm">Firm</option></select>
     <input id="d-amount" type="number" placeholder="Amount $ (optional)" style="width:150px">
     <button class="primary" data-act="make-counter" data-q="${row.quote_id}">Draft counteroffer</button></div>
     <div class="row" style="margin-top:6px"><button class="small" data-act="draft" data-kind="followup" data-party="${party}">Follow-up</button><button class="small" data-act="draft" data-kind="request_itemization" data-quote="${row.quote_id}">Request itemization</button><button class="small" data-act="draft" data-kind="clarification" data-party="${party}" data-package="${UI.pkgId}">Scope clarification</button><button class="small" data-act="draft" data-kind="award" data-quote="${row.quote_id}">Award letter</button><button class="small" data-act="draft" data-kind="decline" data-party="${party}" data-package="${UI.pkgId}">Decline politely</button></div></div></div>
   <div style="width:360px;max-width:100%"><div class="panel"><h3 style="margin-top:0">Thread ${neg ? chip(label(neg.status)) : ''}</h3>
    ${neg ? `<div class="small muted">target ${neg.target_cents ? money(neg.target_cents) : '–'} · walk-away ${neg.walk_away_cents ? money(neg.walk_away_cents) : '–'}</div>
      <div class="tl">${neg.rounds.map((r) => `<div class="it"><div class="small muted">${shortDate(r.date)} · ${r.from === 'owner' ? 'You' : 'Them'}${r.amount_cents != null ? ' · ' + money(r.amount_cents) : ''}</div><div class="small">${esc(r.message || r.terms)}</div></div>`).join('') || '<div class="muted small">No rounds yet.</div>'}</div>`
      : `<div class="muted small">No negotiation started.</div><button class="small" data-act="start-neg" data-party="${party}" data-target="${adv.target_cents / 100}" data-walk="${adv.walk_away_cents / 100}">Start thread (target ${money(adv.target_cents)})</button>`}
    ${neg ? `<form data-submit="vendor-round" data-party="${party}" class="grid" style="margin-top:8px"><label class="f">They replied<input name="amount" type="number" step="any" placeholder="new price $"></label><label class="f">Note<input name="message" placeholder="what they said"></label><button class="small">Log reply</button></form>` : ''}</div></div></div>`;
}

register('quote-pkg', (el) => { UI.pkgId = el.value; saveUI(); go('quotes'); });
register('quote-tab', (el) => { UI.quoteTab = el.dataset.t; saveUI(); go('quotes'); });
register('deal-party', (el) => { UI.dealParty = el.dataset.id; go('quotes'); });
register('quote-status', (el) => { call('set_quote_status', { quote: el.dataset.q, status: el.dataset.s }); });
register('accept-quote', (el) => {
  const qq = S.project.quotes.find((x) => x.id === el.dataset.q);
  if (!confirm(`Accept ${S.project.parties.find((x) => x.id === qq.party_id)?.name}'s quote? This rejects the other quotes for this package, creates the payment schedule and assigns the tasks.`)) return;
  const o = call('accept_quote', { quote: el.dataset.q });
  toast(o.ok ? o.value.results[0].summary : o.error, o.ok ? '' : 'err');
});
register('counter', (el) => { const q0 = S.project.quotes.find((x) => x.id === el.dataset.q); UI.quoteTab = 'negotiate'; UI.dealParty = q0.party_id; go('quotes'); });
register('make-counter', (el) => {
  const amt = document.getElementById('d-amount').value;
  openDraft({ kind: 'counteroffer', quote: el.dataset.q, strategy: document.getElementById('d-strategy').value, tone: document.getElementById('d-tone').value, ...(amt ? { amount: +amt } : {}) });
});
register('start-neg', (el) => { const o = call('start_negotiation', { party: el.dataset.party, package: UI.pkgId, target: +el.dataset.target, walk_away: +el.dataset.walk }); if (!o.ok) toast(o.error, 'err'); });
register('vendor-round', (f) => { const d = formData(f); const o = call('log_round', { party: f.dataset.party, package: UI.pkgId, from: 'vendor', amount: d.amount ? +d.amount : undefined, message: d.message }); if (!o.ok) toast(o.error, 'err'); });

register('add-quote', () => {
  const p = S.project; const pk = p.packages.find((k) => k.id === UI.pkgId);
  const cands = p.parties.filter((x) => !x.archived).sort((a, b) => (b.trades.includes(pk.trade) ? 1 : 0) - (a.trades.includes(pk.trade) ? 1 : 0));
  modal(`<h2 style="margin-top:0">Record a quote: ${esc(pk.title)}</h2>
  <form data-submit="create-quote" class="grid">
   <label class="f">From<select name="party">${cands.map((x) => `<option value="${x.id}">${esc(x.name)}${x.trades.includes(pk.trade) ? '' : ' (other trade)'}</option>`).join('')}</select></label>
   <label class="f">Lump sum $ (or fill lines below)<input name="lump" type="number" step="any"></label>
   <label class="f">Works (days)<input name="dur" type="number"></label><label class="f">Can start in (days)<input name="lead" type="number"></label>
   <label class="f">Warranty (months)<input name="warranty" type="number"></label><label class="f">Permit included<select name="permit"><option value="">?</option><option value="true">yes</option><option value="false">no</option></select></label>
   <label class="f" style="grid-column:1/-1">Line items (one per line: <code>description | total $ | R1,R3 | allowance?</code>)<textarea name="lines" style="min-height:90px" placeholder="Underground rough-in | 4200 | R1&#10;Fixtures | 1500 | | allowance"></textarea></label>
   <label class="f" style="grid-column:1/-1">Payment schedule (one per line: <code>label | percent</code>)<textarea name="ms" style="min-height:60px" placeholder="Deposit | 10&#10;Rough-in | 50&#10;Final | 40"></textarea></label>
   <label class="f" style="grid-column:1/-1">Notes / exclusions they mentioned<textarea name="notes" style="min-height:50px;font-family:inherit"></textarea></label>
   <button class="primary">Save quote</button></form>`);
});
register('create-quote', (f) => {
  const d = formData(f); const pk = S.project.packages.find((k) => k.id === UI.pkgId);
  const lines = d.lines.split('\n').map((l) => l.trim()).filter(Boolean).map((l) => {
    const [desc, total, reqs, flag] = l.split('|').map((s) => s.trim());
    const rids = (reqs || '').split(',').map((s) => s.trim()).filter(Boolean).map((r) => { const m = /^R?(\d+)$/i.exec(r); return m ? pk.requirements[+m[1] - 1]?.id : r; }).filter(Boolean);
    return { desc, total: +String(total).replace(/[$,]/g, ''), requirements: rids, allowance: /allow/i.test(flag || '') };
  });
  const milestones = d.ms.split('\n').map((l) => l.trim()).filter(Boolean).map((l) => { const [label, pct] = l.split('|').map((s) => s.trim()); return { label, percent: +pct }; });
  const args = { party: d.party, package: UI.pkgId, lines, milestones, notes: d.notes };
  if (!lines.length) args.lump_sum = +d.lump;
  if (d.dur) args.duration_days = +d.dur; if (d.lead) args.lead_days = +d.lead; if (d.warranty) args.warranty_months = +d.warranty; if (d.permit) args.permit_included = d.permit === 'true';
  const o = call('add_quote', args);
  if (!o.ok) return toast(o.error, 'err'); closeModal(); UI.quoteTab = 'compare'; go('quotes'); toast(o.value.results[0].summary);
});

import { S, call, q } from './core.js';
import { esc, money, chip, label, opt, modal, closeModal, toast, formData, GRASP, GRASP_COLOR } from './ui.js';
import { UI, register, saveUI, go } from './state.js';

export function render(main) {
  const p = S.project;
  if (!UI.pkgId || !p.packages.find((k) => k.id === UI.pkgId)) UI.pkgId = p.packages[0]?.id || null;
  const pk = p.packages.find((k) => k.id === UI.pkgId);
  main.innerHTML = `<div class="row sp"><div><h1>Scope of work</h1><div class="muted">The master scope each contractor is asked to price, and what each one actually understands.</div></div>
   <button class="primary" data-act="add-package">+ Package</button></div>
   <div class="row" style="align-items:flex-start;gap:14px;margin-top:10px">
    <div style="width:290px;max-width:100%" class="panel">${p.packages.map((k) => {
      const live = p.quotes.filter((x) => x.package_id === k.id && !['superseded', 'rejected'].includes(x.status)).length;
      const hired = p.quotes.find((x) => x.package_id === k.id && x.status === 'accepted');
      return `<div class="row sp" style="padding:5px 6px;border-radius:6px;cursor:pointer;${k.id === UI.pkgId ? 'background:var(--chip)' : ''}" data-act="pick-pkg" data-id="${k.id}"><span class="small">${esc(k.title)}</span><span>${hired ? chip('hired', 'good') : live ? chip(live + 'q', 'info') : ''}</span></div>`;
    }).join('')}</div>
    <div class="grow" style="min-width:320px">${pk ? detail(pk) : '<div class="panel muted">No packages yet.</div>'}</div></div>`;
}

function detail(pk) {
  const p = S.project;
  const cov = q('scope_coverage', { package: pk.id });
  const budget = pk.budget ? `${money(pk.budget[0])} – ${money(pk.budget[1])}` : 'none';
  return `<div class="panel"><div class="row sp"><h2 style="margin:0">${esc(pk.title)}</h2><span class="small muted">${esc(pk.id)} · ${esc(pk.trade)} · v${pk.version} · guide ${budget}</span></div>
    <ol style="margin:8px 0">${pk.requirements.map((r) => `<li class="small">${esc(r.text)} <span class="muted mono">${r.id}</span> <a style="cursor:pointer;color:var(--bad)" data-act="rm-req" data-pkg="${pk.id}" data-id="${r.id}" title="Remove">×</a></li>`).join('')}</ol>
    <form data-submit="add-req" data-pkg="${pk.id}" class="row"><input name="text" placeholder="Add a requirement…" class="grow" required><button class="small">Add</button></form>
    ${pk.exclusions.length ? `<div class="small muted" style="margin-top:6px">Not included: ${pk.exclusions.map(esc).join('; ')}</div>` : ''}</div>
   <h2>Who understands what <span class="muted small">(click a cell to cycle; types: grey = not discussed, amber = assumed, green = confirmed, dark green = in writing, red = mismatch, purple = excluded)</span></h2>
   <div class="panel" style="padding:0;overflow:auto"><table><thead><tr><th>Party</th>${cov.requirements.map((r, i) => `<th title="${esc(r.text)}">R${i + 1}</th>`).join('')}<th>Covered</th></tr></thead><tbody>
    ${cov.rows.map((row) => `<tr><td><a style="cursor:pointer;color:var(--accent)" data-act="open-party-from-scope" data-id="${row.party_id}">${esc(row.party_name)}</a>${row.stale ? ' ' + chip('stale', 'warn') : ''}${!row.briefed ? ' ' + chip('not briefed') : ''}</td>
      ${row.cells.map((c) => `<td><button class="cell" style="background:${GRASP_COLOR[c.grasp]}" data-act="cycle-grasp" data-party="${row.party_id}" data-pkg="${pk.id}" data-req="${c.requirement_id}" data-g="${c.grasp}" title="${esc(c.their_version || label(c.grasp))}">${c.grasp === 'mismatch' ? '≠' : c.grasp === 'excluded' ? '✕' : c.grasp === 'not_discussed' ? '·' : c.grasp === 'assumed' ? '?' : '✓'}</button></td>`).join('')}
      <td><b>${row.percent}%</b> <span class="small muted">${row.covered}/${row.total}</span></td></tr>`).join('') || `<tr><td class="muted" colspan="${cov.requirements.length + 2}">No parties for this trade yet. Add one in Directory.</td></tr>`}
   </tbody></table></div>
   <div class="row">${cov.rows.map((row) => `<button class="small" data-act="draft" data-kind="${row.briefed ? 'clarification' : 'scope_brief'}" data-party="${row.party_id}" data-package="${pk.id}">${row.briefed ? 'Clarify with' : 'Brief'} ${esc(row.party_name.split(' ')[0])}</button>`).join('')}</div>`;
}

const NEXT = { not_discussed: 'assumed', assumed: 'confirmed', confirmed: 'in_writing', in_writing: 'mismatch', mismatch: 'excluded', excluded: 'not_discussed' };
register('pick-pkg', (el) => { UI.pkgId = el.dataset.id; saveUI(); go('scope'); });
register('cycle-grasp', (el) => {
  const o = call('record_understanding', { party: el.dataset.party, package: el.dataset.pkg, items: [{ requirement: el.dataset.req, grasp: NEXT[el.dataset.g] }] });
  if (!o.ok) toast(o.error, 'err');
});
register('open-party-from-scope', (el) => { go('directory', { partyId: el.dataset.id }); import('./directory.js').then((m) => m.drawer(el.dataset.id)); });
register('add-req', (f) => { const o = call('add_requirement', { package: f.dataset.pkg, text: formData(f).text }); if (!o.ok) toast(o.error, 'err'); else toast(o.value.results[0].summary); });
register('rm-req', (el) => { if (confirm('Remove this requirement?')) call('remove_requirement', { package: el.dataset.pkg, requirement: el.dataset.id }); });
register('add-package', () => modal(`<h2 style="margin-top:0">New scope package</h2><form data-submit="create-package" class="grid">
  <label class="f">Title<input name="title" required></label><label class="f">Trade<select name="trade">${q('trades').map((t) => `<option value="${t.key}">${esc(t.label)}</option>`).join('')}</select></label>
  <label class="f">Budget low $<input name="lo" type="number"></label><label class="f">Budget high $<input name="hi" type="number"></label>
  <label class="f" style="grid-column:1/-1">Requirements (one per line)<textarea name="reqs" style="min-height:90px;font-family:inherit"></textarea></label><button class="primary">Create</button></form>`));
register('create-package', (f) => {
  const d = formData(f);
  const o = call('add_package', { title: d.title, trade: d.trade, requirements: d.reqs.split('\n').map((s) => s.trim()).filter(Boolean), budget_low: d.lo ? +d.lo : undefined, budget_high: d.hi ? +d.hi : undefined });
  if (!o.ok) return toast(o.error, 'err'); closeModal(); UI.pkgId = o.value.results[0].id; go('scope');
});

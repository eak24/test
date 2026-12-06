import { S, call, q } from './core.js';
import { esc, money, shortDate, chip, label, opt, toast, formData, tradeColor } from './ui.js';
import { UI, register, saveUI, go, openDrawer, closeDrawer } from './state.js';

const DAY = 7; // px per calendar day
const ROW = 24;
const toDay = (s) => Math.floor(Date.parse(s + 'T00:00:00Z') / 86400000);

export function render(main) {
  const p = S.project;
  let sch;
  try { sch = q('schedule'); } catch (e) { main.innerHTML = `<div class="panel"><b>Schedule error:</b> ${esc(e.message)}</div>`; return; }
  const rows = sch.rows.filter((r) => (!UI.schedTrade || r.trade === UI.schedTrade) && (!UI.critOnly || r.critical));
  const t0 = Math.min(toDay(sch.start), toDay(p.today)) - 14;
  const t1 = toDay(sch.end) + 7;
  const W = (t1 - t0) * DAY;
  const H = rows.length * ROW + 34;
  const x = (d) => (toDay(d) - t0) * DAY;
  const todayX = (toDay(p.today) - t0) * DAY;
  const trades = [...new Set(p.tasks.map((t) => t.trade))].sort();
  // month ticks
  let months = '';
  for (let d = t0; d <= t1; d++) { const dt = new Date(d * 86400000); if (dt.getUTCDate() === 1 || d === t0) months += `<line x1="${(d - t0) * DAY}" y1="0" x2="${(d - t0) * DAY}" y2="${H}" stroke="var(--line)"/><text x="${(d - t0) * DAY + 3}" y="12" font-size="11" fill="var(--muted)">${dt.toLocaleDateString('en-US', { month: 'short', year: '2-digit', timeZone: 'UTC' })}</text>`; }
  const idx = new Map(rows.map((r, i) => [r.task_id, i]));
  let deps = '';
  for (const r of rows) {
    const t = p.tasks.find((k) => k.id === r.task_id);
    for (const d of t.deps) {
      const pr = rows[idx.get(d.task_id)]; if (!pr) continue;
      const x1 = x(pr.end) + DAY, y1 = idx.get(d.task_id) * ROW + 34 + ROW / 2, x2 = x(r.start), y2 = idx.get(r.task_id) * ROW + 34 + ROW / 2;
      deps += `<path d="M${x1},${y1} H${Math.max(x1 + 4, x2 - 6)} V${y2} H${x2}" fill="none" stroke="${r.critical && pr.critical ? '#ef4444' : 'var(--muted)'}" stroke-opacity="${r.critical && pr.critical ? .6 : .25}" stroke-width="1"/>`;
    }
  }
  const bars = rows.map((r, i) => {
    const y = i * ROW + 34;
    const w = Math.max(DAY, (toDay(r.end) - toDay(r.start) + 1) * DAY);
    const col = tradeColor(r.trade);
    const lead = r.order_by ? `<rect x="${x(r.order_by)}" y="${y + 9}" width="${Math.max(0, x(r.start) - x(r.order_by))}" height="6" fill="url(#hatch)" opacity=".8"><title>Lead time: order by ${r.order_by}</title></rect>` : '';
    const done = r.status === 'done';
    const fill = r.inspection ? `<path d="M${x(r.start) + DAY / 2},${y + 3} l8,8 l-8,8 l-8,-8z" fill="#14b8a6" stroke="#0f766e"/>` : `<rect x="${x(r.start)}" y="${y + 4}" width="${w}" height="${ROW - 8}" rx="3" fill="${col}" opacity="${done ? .35 : .9}" ${r.critical ? 'stroke="#ef4444" stroke-width="2"' : ''}/>${r.percent && !done ? `<rect x="${x(r.start)}" y="${y + 4}" width="${w * r.percent / 100}" height="${ROW - 8}" rx="3" fill="#000" opacity=".25"/>` : ''}`;
    return `<g data-act="open-task" data-id="${r.task_id}" style="cursor:pointer"><rect x="0" y="${y}" width="${W}" height="${ROW}" fill="${i % 2 ? 'transparent' : 'var(--chip)'}" opacity=".35"/>${lead}${fill}<title>${esc(r.name)}\n${r.start} → ${r.end} (${r.duration_days}d)${r.float_days ? `\nfloat ${r.float_days}d` : ''}</title></g>`;
  }).join('');
  main.innerHTML = `<div class="row sp"><div><h1>Schedule</h1><div class="muted">Critical-path sequencing with procurement lead times and inspection gates. Finish <b>${shortDate(sch.end)}</b> · ${sch.total_workdays} working days.</div></div>
    <div class="row"><select data-change="sched-trade"><option value="">All trades</option>${trades.map((t) => `<option ${UI.schedTrade === t ? 'selected' : ''}>${esc(t)}</option>`).join('')}</select>
    <label class="small"><input type="checkbox" data-change="crit-only" ${UI.critOnly ? 'checked' : ''}> critical only</label><button data-act="add-task">+ Task</button></div></div>
    ${sch.conflicts.concat(sch.warnings).map((c) => `<div class="action p2">${esc(c)}</div>`).join('')}
    <div class="gantt" style="display:flex;max-height:calc(100vh - 220px)">
     <div style="width:250px;flex:none;position:sticky;left:0;background:var(--panel);z-index:1;border-right:1px solid var(--line)"><div style="height:34px"></div>${rows.map((r) => `<div data-act="open-task" data-id="${r.task_id}" style="height:${ROW}px;line-height:${ROW}px;padding:0 8px;font-size:12px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;cursor:pointer;${r.status === 'done' ? 'text-decoration:line-through;color:var(--muted)' : ''}" title="${esc(r.name)}">${r.critical ? '<span style="color:#ef4444">●</span> ' : ''}${esc(r.name)}</div>`).join('')}</div>
     <div style="overflow:auto;flex:1"><svg width="${W}" height="${H}" style="display:block"><defs><pattern id="hatch" width="6" height="6" patternUnits="userSpaceOnUse" patternTransform="rotate(45)"><rect width="3" height="6" fill="#94a3b8"/></pattern></defs>
      ${months}${deps}${bars}<line x1="${todayX}" y1="0" x2="${todayX}" y2="${H}" stroke="#2563eb" stroke-width="2" stroke-dasharray="4 3"/><text x="${todayX + 3}" y="24" font-size="11" fill="#2563eb">today</text></svg></div></div>
    <div class="legend muted small" style="margin-top:8px"><span><i style="background:#ef4444"></i>critical</span><span><i style="background:repeating-linear-gradient(45deg,#94a3b8 0 3px,transparent 3px 6px)"></i>procurement lead</span><span><i style="background:#14b8a6;transform:rotate(45deg)"></i>inspection gate</span><span>bar colour = trade</span></div>`;
  const g = main.querySelector('.gantt > div:last-child');
  if (g && UI.ganttScroll == null) { g.scrollLeft = Math.max(0, todayX - 120); }
}

register('sched-trade', (el) => { UI.schedTrade = el.value; saveUI(); go('schedule'); });
register('crit-only', (el) => { UI.critOnly = el.checked; saveUI(); go('schedule'); });
register('open-task', (el) => { UI.taskId = el.dataset.id; taskDrawer(el.dataset.id); });

export function taskDrawer(id) {
  const p = S.project;
  const t = p.tasks.find((x) => x.id === id);
  if (!t) return closeDrawer();
  UI.taskId = id;
  const sch = q('schedule');
  const r = sch.rows.find((x) => x.task_id === id);
  const parties = p.parties.filter((x) => !x.archived).sort((a, b) => (b.trades.includes(t.trade) ? 1 : 0) - (a.trades.includes(t.trade) ? 1 : 0));
  const driver = r.driver.startsWith('dep:') ? `waiting for ${p.tasks.find((x) => x.id === r.driver.slice(4))?.name || r.driver}` : r.driver === 'lead' ? 'limited by procurement lead time' : r.driver.startsWith('party:') ? `limited by ${p.parties.find((x) => x.id === r.driver.slice(6))?.name}'s availability` : r.driver === 'actual' ? 'actual progress' : r.driver === 'today' ? 'can start now' : r.driver;
  const succ = p.tasks.filter((x) => x.deps.some((d) => d.task_id === id));
  const refs = t.plan_refs || [];
  openDrawer(`<div class="drawer-h"><div><b>${esc(t.name)}</b> <span class="muted small">${t.id}</span></div><button data-act="close-drawer">×</button></div><div class="drawer-b">
   <div class="row">${chip(shortDate(r.start) + ' → ' + shortDate(r.end))}${r.critical ? chip('critical', 'bad') : chip('float ' + r.float_days + 'd')}${r.inspection ? chip('inspection', 'info') : ''}${t.order ? chip('procurement', 'info') : ''}</div>
   <div class="small muted" style="margin:6px 0">Start is ${esc(driver)}.${r.order_by ? ` Order by <b>${shortDate(r.order_by)}</b>${t.lead_item ? ' (' + esc(t.lead_item) + ')' : ''}.` : ''}</div>
   <div class="row"><select data-change="task-status" data-id="${id}">${opt(['not_started', 'in_progress', 'blocked', 'done'], t.status)}</select>
    ${t.status === 'in_progress' ? `<input type="range" min="0" max="100" step="10" value="${t.percent}" data-change="task-pct" data-id="${id}"> ${t.percent}%` : ''}</div>
   <h3>Who</h3><select data-change="task-party" data-id="${id}"><option value="">(unassigned)</option>${parties.map((x) => `<option value="${x.id}" ${t.party_id === x.id ? 'selected' : ''}>${esc(x.name)}${x.trades.includes(t.trade) ? '' : ' ·'}</option>`).join('')}</select>
   <div class="kv" style="margin-top:8px"><div>Trade</div><div>${esc(t.trade)}</div><div>Duration</div><div><input type="number" min="0" value="${t.duration_days}" style="width:70px" data-change="task-dur" data-id="${id}"> working days</div>
    <div>Lead</div><div><input type="number" min="0" value="${t.lead_days}" style="width:70px" data-change="task-lead" data-id="${id}"> working days</div>
    <div>Not before</div><div><input type="date" value="${t.not_before || ''}" data-change="task-nb" data-id="${id}"></div></div>
   <h3>Depends on</h3>
   ${t.deps.map((d) => { const pt = p.tasks.find((x) => x.id === d.task_id); return `<div class="row sp small"><span>${pt?.status === 'done' ? '✓ ' : ''}${esc(pt?.name || d.task_id)}${d.lag_days ? ` (+${d.lag_days}d)` : ''}</span><a style="cursor:pointer;color:var(--bad)" data-act="rm-dep" data-id="${id}" data-after="${d.task_id}">remove</a></div>`; }).join('') || '<div class="muted small">Nothing</div>'}
   <div class="row" style="margin-top:4px"><select id="dep-add" style="max-width:230px">${p.tasks.filter((x) => x.id !== id && !t.deps.some((d) => d.task_id === x.id)).map((x) => `<option value="${x.id}">${esc(x.name)}</option>`).join('')}</select><button class="small" data-act="add-dep" data-id="${id}">Add</button></div>
   <h3>Unlocks</h3><div>${succ.map((x) => chip(x.name)).join('') || '<span class="muted small">Nothing</span>'}</div>
   <h3>Plan elements</h3><div>${refs.slice(0, 40).map((e) => `<a class="chip" style="cursor:pointer" data-act="goto-element" data-id="${e}">${e}</a>`).join('') || '<span class="muted small">None linked</span>'}${refs.length > 40 ? ` +${refs.length - 40}` : ''}</div>
   <h3>What if it slips?</h3><div class="row"><input id="whatif" type="number" value="10" style="width:70px"> days <button class="small" data-act="what-if" data-id="${id}">Simulate</button></div><div id="whatif-out" class="small"></div>
   <h3>Notes</h3><textarea data-change="task-notes" data-id="${id}" style="min-height:60px;font-family:inherit">${esc(t.notes)}</textarea>
   <div class="row" style="margin-top:8px"><button class="small danger" data-act="rm-task" data-id="${id}">Delete task</button></div></div>`);
}

const upd = (id, set) => { const o = call('update', { collection: 'tasks', id, set }); if (!o.ok) toast(o.error, 'err'); };
register('task-status', (el) => { const o = call('set_task_status', { task: el.dataset.id, status: el.value }); if (!o.ok) { toast(o.error, 'err'); taskDrawer(el.dataset.id); } });
register('task-pct', (el) => { call('set_task_status', { task: el.dataset.id, status: 'in_progress', percent: +el.value }); });
register('task-party', (el) => { call('assign_task', { task: el.dataset.id, party: el.value || null }); });
register('task-dur', (el) => upd(el.dataset.id, { duration_days: +el.value }));
register('task-lead', (el) => upd(el.dataset.id, { lead_days: +el.value }));
register('task-nb', (el) => upd(el.dataset.id, { not_before: el.value || null }));
register('task-notes', (el) => upd(el.dataset.id, { notes: el.value }));
register('rm-dep', (el) => { call('remove_dep', { task: el.dataset.id, after: el.dataset.after }); });
register('add-dep', (el) => { const o = call('add_dep', { task: el.dataset.id, after: document.getElementById('dep-add').value }); if (!o.ok) toast(o.error, 'err'); });
register('rm-task', (el) => { if (confirm('Delete this task?')) { call('remove', { collection: 'tasks', id: el.dataset.id }); closeDrawer(); } });
register('what-if', (el) => {
  try {
    const r = q('what_if', { task: el.dataset.id, delay_days: +document.getElementById('whatif').value });
    document.getElementById('whatif-out').innerHTML = `Finish moves ${shortDate(r.finish_before)} → <b>${shortDate(r.finish_after)}</b> (${r.slip_workdays >= 0 ? '+' : ''}${r.slip_workdays} working days). ${r.tasks_moved.length} tasks shift.`;
  } catch (e) { toast(e.message, 'err'); }
});
register('goto-element', (el) => { go('plan', { sel: el.dataset.id }); import('./planview.js').then((m) => m.elementDrawer(el.dataset.id)); });
register('add-task', () => {
  const name = prompt('Task name?'); if (!name) return;
  const trade = prompt('Trade key (e.g. plumbing, electrical, carpentry)?', 'carpentry') || '';
  const dur = +(prompt('Duration (working days)?', '2') || 1);
  const after = (prompt('Waits for (task ids or names, comma separated; blank for none)?') || '').split(',').map((s) => s.trim()).filter(Boolean);
  const o = call('add_task', { name, trade, duration_days: dur, after });
  if (!o.ok) toast(o.error, 'err'); else { UI.taskId = o.value.results[0].id; taskDrawer(UI.taskId); }
});

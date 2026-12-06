// ui.js: tiny helpers shared by the views.
export const esc = (s) => String(s ?? '').replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
export const $ = (sel, root = document) => root.querySelector(sel);
export const $$ = (sel, root = document) => [...root.querySelectorAll(sel)];

export function money(cents) {
  if (cents == null) return '–';
  const neg = cents < 0; const v = Math.abs(cents) / 100;
  const s = v.toLocaleString('en-US', { minimumFractionDigits: v % 1 ? 2 : 0, maximumFractionDigits: 2 });
  return (neg ? '-$' : '$') + s;
}
export const dollars = (cents) => (cents / 100);
export function shortDate(d) {
  if (!d) return '–';
  const [y, m, day] = d.split('-').map(Number);
  return new Date(Date.UTC(y, m - 1, day)).toLocaleDateString('en-US', { month: 'short', day: 'numeric', timeZone: 'UTC' });
}
export const label = (s) => String(s ?? '').replace(/_/g, ' ').replace(/^./, (c) => c.toUpperCase());
export function chip(text, cls = '') { return `<span class="chip ${cls}">${esc(text)}</span>`; }
export function opt(values, sel) { return values.map((v) => `<option value="${esc(v)}" ${v === sel ? 'selected' : ''}>${esc(label(v))}</option>`).join(''); }
export function toast(msg, kind = '') {
  let t = document.getElementById('toast');
  if (!t) { t = document.createElement('div'); t.id = 'toast'; document.body.appendChild(t); }
  t.className = 'show ' + kind; t.textContent = msg;
  clearTimeout(toast._t); toast._t = setTimeout(() => { t.className = ''; }, kind === 'err' ? 6000 : 2500);
}
export function modal(html) {
  const m = document.getElementById('modal');
  m.innerHTML = `<div class="modal-card"><button class="x" data-act="close-modal" aria-label="Close">×</button>${html}</div>`;
  m.classList.add('open');
}
export function closeModal() { document.getElementById('modal').classList.remove('open'); }
export function formData(form) {
  const o = {};
  for (const [k, v] of new FormData(form).entries()) o[k] = v;
  return o;
}
export const GRASP = ['not_discussed', 'assumed', 'confirmed', 'in_writing', 'mismatch', 'excluded'];
export const GRASP_COLOR = { not_discussed: '#94a3b8', assumed: '#f59e0b', confirmed: '#22c55e', in_writing: '#15803d', mismatch: '#ef4444', excluded: '#a855f7' };
export const STATUS_COLOR = { planned: '#9aa5b1', ordered: '#b794f4', in_progress: '#f6ad55', installed: '#4299e1', inspected: '#48bb78', issue: '#f56565' };
export const TRADE_COLOR = { plumbing: '#3182ce', electrical: '#d69e2e', hvac: '#38a169', framing: '#a0764a', carpentry: '#a0764a', drywall: '#a0aec0', waterproofing: '#4a5568', concrete: '#4a5568', windows: '#00a3c4', insulation: '#ed64a6', flooring: '#805ad5', paint: '#e53e3e', gas: '#dd6b20', fireplace: '#dd6b20', owner: '#64748b', design: '#0ea5e9', permit: '#14b8a6', inspector: '#14b8a6' };
export const tradeColor = (t) => TRADE_COLOR[t] || '#718096';

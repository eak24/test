// state.js: UI state, action registry and navigation hooks (no imports from views, so no cycles).
import { $, closeModal } from './ui.js';

export const UI = Object.assign({ view: 'dashboard', partyId: null, pkgId: null, taskId: null, sel: null, dealParty: null, quoteTab: 'compare', dirTrade: '', dirText: '', colorBy: 'status', asBuilt: false }, JSON.parse(localStorage.getItem('bpm:ui') || '{}'));
export const ACT = {};
export const hooks = { render: () => {}, leave: () => {} };
export function register(name, fn) { ACT[name] = fn; }
export function saveUI() { try { localStorage.setItem('bpm:ui', JSON.stringify(UI)); } catch {} }

export function go(view, extra = {}) {
  hooks.leave(view);
  Object.assign(UI, { view }, extra);
  saveUI();
  closeDrawer();
  hooks.render();
  history.replaceState(null, '', '#' + view);
  const m = $('#main'); if (m) m.scrollTop = 0;
}
export function openDrawer(html) { $('#drawer').innerHTML = html; $('#app').classList.add('drawer-open'); }
export function closeDrawer() { $('#app').classList.remove('drawer-open'); $('#drawer').innerHTML = ''; UI.partyId = null; UI.taskId = null; UI.sel = null; }

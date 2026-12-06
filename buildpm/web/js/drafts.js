// drafts.js: draft viewer for contractor messages (never sends; the owner copies/sends, then logs it).
import { S, call, q } from './core.js';
import { esc, modal, toast, closeModal } from './ui.js';
import { register } from './state.js';

let current = null;

export function openDraft(args) {
  let d;
  try { d = q('draft', args); } catch (e) { toast(e.message, 'err'); return; }
  current = { args, d };
  const mail = d.to ? `mailto:${encodeURIComponent(d.to)}?subject=${encodeURIComponent(d.subject)}&body=${encodeURIComponent(d.body)}` : '';
  modal(`<h2 style="margin-top:0">Draft: ${esc(d.kind.replace(/_/g, ' '))}</h2>
    <div class="small muted">To: ${esc(d.to || '(no email on file)')}<br>Subject: ${esc(d.subject)}</div>
    ${d.notes.length ? `<div class="panel small">${d.notes.map((n) => `• ${esc(n)}`).join('<br>')}</div>` : ''}
    <textarea id="draft-body" style="min-height:260px;font-family:system-ui;font-size:13.5px">${esc(d.body)}</textarea>
    <div class="row" style="margin-top:8px">
      <button class="primary" data-act="draft-copy">Copy</button>
      ${mail ? `<a class="btn" href="${mail}">Open in mail app</a>` : ''}
      <button data-act="draft-sent">Mark as sent (log it)</button>
      <span class="grow"></span><span class="small muted">Nothing is sent automatically.</span>
    </div>`);
}

register('draft', (el) => {
  const a = {};
  for (const k of ['kind', 'party', 'package', 'quote', 'strategy', 'tone']) if (el.dataset[k]) a[k] = el.dataset[k];
  openDraft(a);
});
register('draft-copy', async () => {
  const t = document.getElementById('draft-body').value;
  try { await navigator.clipboard.writeText(t); toast('Copied'); } catch { document.getElementById('draft-body').select(); document.execCommand('copy'); toast('Copied'); }
});
register('draft-sent', () => {
  if (!current) return;
  const { args, d } = current;
  const body = document.getElementById('draft-body').value;
  const party = args.party || (args.quote && S.project.quotes.find((x) => x.id === args.quote)?.party_id);
  const pkg = args.package || (args.quote && S.project.quotes.find((x) => x.id === args.quote)?.package_id);
  if (!party) { closeModal(); return; }
  const fu = new Date(S.project.today + 'T00:00:00Z'); fu.setUTCDate(fu.getUTCDate() + 3);
  call('log_interaction', { party, channel: 'email', summary: `Sent: ${d.subject}`, package: pkg || undefined, follow_up_on: fu.toISOString().slice(0, 10), action_items: [] });
  if (args.kind === 'counteroffer' && pkg) {
    const neg = S.project.negotiations.find((n) => n.party_id === party && n.package_id === pkg);
    if (!neg) call('start_negotiation', { party, package: pkg });
    const amt = /\$([\d,]+)\./.exec(body.split('looking to commit at')[1] || '') ;
    call('log_round', { party, package: pkg, from: 'owner', message: body.slice(0, 400), amount: amt ? Number(amt[1].replace(/,/g, '')) : undefined, quote: args.quote });
  }
  if (args.kind === 'scope_brief' && pkg) call('record_understanding', { party, package: pkg, items: [], briefed: true });
  toast('Logged. Follow-up set for 3 days out.');
  closeModal();
});

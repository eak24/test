import { S, call, q, importJson } from './core.js';
import { esc, shortDate, chip, toast } from './ui.js';
import { register, UI, saveUI, go } from './state.js';

let sel = 'brief';
let lastOut = '';

export function render(main) {
  const p = S.project;
  const base = location.origin;
  const tool = S.tools.find((t) => t.name === sel) || S.tools[0];
  const ops = S.tools.filter((t) => t.kind === 'op'), qs = S.tools.filter((t) => t.kind === 'query');
  main.innerHTML = `<h1>Agent console</h1><div class="muted">Everything in this app is a tool call. An agent can do exactly what you can, through the same API; this page is the manual.</div>
  <div class="panel"><h3 style="margin-top:0">Connect an agent</h3>
   <div class="small">${S.mode === 'server' ? `<b>MCP</b> (Streamable HTTP): <code>${base}/mcp?project=${esc(S.projectId)}</code><br><b>REST</b>: <code>POST ${base}/api/projects/${esc(S.projectId)}/tool/&lt;name&gt;</code> with a JSON body (send <code>X-Actor: agent:yourname</code> so the activity log shows who did what)<br><b>CLI</b>: <code>bpm call ${esc(S.projectId)} brief</code><br><b>Tool catalog</b>: <code>${base}/api/tools</code>` : `You're running fully in the browser (no server found). Start <code>bpm serve</code> to expose MCP, REST and the CLI to agents. Data is saved in this browser until then.`}
   <br>Suggested agent loop: call <code>brief</code> → act on <code>next_actions</code> → record what happened with ops (log_interaction, record_understanding, add_quote…) → call <code>draft</code> to write messages for the owner to send.</div></div>
  <div class="row" style="align-items:flex-start;gap:14px">
   <div style="width:260px;max-width:100%" class="panel"><h3 style="margin-top:0">Queries</h3>${qs.map((t) => `<div style="cursor:pointer;padding:2px 4px;border-radius:4px;${t.name === sel ? 'background:var(--chip)' : ''}" data-act="pick-tool" data-n="${t.name}" title="${esc(t.description)}">${t.name}</div>`).join('')}
    <h3>Ops (writes)</h3>${ops.map((t) => `<div style="cursor:pointer;padding:2px 4px;border-radius:4px;${t.name === sel ? 'background:var(--chip)' : ''}" data-act="pick-tool" data-n="${t.name}" title="${esc(t.description)}">${t.name}</div>`).join('')}</div>
   <div class="grow" style="min-width:300px"><div class="panel"><b>${esc(tool.name)}</b> ${chip(tool.kind)}<div class="small muted" style="margin:4px 0 8px">${esc(tool.description)}</div>
     <textarea id="tool-args" style="min-height:130px">${esc(JSON.stringify(tool.example && tool.kind === 'op' ? Object.fromEntries(Object.entries(tool.example).filter(([k]) => k !== 'op')) : tool.example, null, 2))}</textarea>
     <div class="row" style="margin-top:6px"><button class="primary" data-act="run-tool" data-n="${tool.name}">Run as ${esc(S.actor)}</button><button data-act="run-tool-agent" data-n="${tool.name}">Run as agent:console</button></div>
     <pre id="tool-out" class="draft small" style="max-height:340px;overflow:auto;white-space:pre-wrap">${esc(lastOut)}</pre></div>
    <div class="panel"><h3 style="margin-top:0">Activity log</h3>${p.history.slice(-30).reverse().map((h) => `<div class="small">${h.actor.startsWith('agent') ? `<span class="agent-tag">${esc(h.actor)}</span>` : `<span class="muted">${esc(h.actor)}</span>`} <span class="muted">rev ${h.rev}</span> ${esc(h.summary)}</div>`).join('') || '<span class="muted">No changes yet.</span>'}</div>
    <div class="panel"><h3 style="margin-top:0">Data</h3><div class="row"><button data-act="export-json">Export project JSON</button><label class="btn">Import JSON<input type="file" accept="application/json" data-change="import-json" style="display:none"></label><button data-act="set-theme">Toggle dark/light</button></div></div></div></div>`;
}
register('pick-tool', (el) => { sel = el.dataset.n; lastOut = ''; go('agent'); });
function run(name, actor) {
  let args; try { args = JSON.parse(document.getElementById('tool-args').value || '{}'); } catch (e) { toast('Arguments must be valid JSON: ' + e.message, 'err'); return; }
  const prev = S.actor; S.actor = actor;
  try {
    const o = call(name, args);
    lastOut = JSON.stringify(o.ok ? o.value : { error: o.error }, null, 2).slice(0, 60000);
  } finally { S.actor = prev; }
  const out = document.getElementById('tool-out'); if (out) out.textContent = lastOut;
}
register('run-tool', (el) => run(el.dataset.n, S.actor));
register('run-tool-agent', (el) => run(el.dataset.n, 'agent:console'));
register('export-json', () => { const a = document.createElement('a'); a.href = URL.createObjectURL(new Blob([S.engine.project_json()], { type: 'application/json' })); a.download = `${S.projectId}.json`; a.click(); });
register('import-json', async (el) => { const f = el.files[0]; if (!f) return; try { await importJson(await f.text()); toast('Imported'); } catch (e) { toast(e.message, 'err'); } });
register('set-theme', () => { const r = document.documentElement; r.dataset.theme = r.dataset.theme === 'dark' ? 'light' : 'dark'; });

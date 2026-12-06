# Running log

## Built
1. Research docs (7 files) on roles, trades/sequencing, vendors/prices, tool survey, as-built 3D, negotiation.
2. Rust core: model, ops/batch, CPM scheduler, quote leveling, negotiation advisor + drafts, plan/SVG/validation, 3D meshes, queries, tool catalog, storage trait.
3. WASM engine; axum server + CLI + MCP; fs and S3 storage.
4. Browser UI: dashboard, directory, scope, quotes/negotiate, schedule, 2D plan, 3D as-built, tracking, agent console.
5. Scenario simulator (`scenarios/basement_sim.py`).

## Learned (from the simulator)
- `next_actions` said "get a quote accepted" with quotes sitting on the table: now it names the best live quote and the tools to run.
- Unhired tasks with a booking lead slid forward as `today` advanced, so the 21-day hire trigger never fired. Trigger now also uses `order_by`, window 45 days.
- Expiry nags for packages already awarded were noise: suppressed. When every quote has expired the action says to request refreshed quotes.
- Order tasks were prompted while predecessors were open: now suppressed.
- Counter-offer loops are unbounded (each counter yields a new revision and another counter action). Next: cap rounds and suggest accept/walk.
- Result: full basement now projects ~12 months in the sim with a deliberately slow agent; real pace should be driven by the owner.

## Next
- Cap negotiation rounds; surface "accept or walk" at round 3.
- Replace invented layout with real dimensions; PDF/image underlay for the plan.
- Verify S3 against a real bucket; add auth.
- Playwright regression script in repo; mobile layout.

## Review round 1 (independent Claude subagent; Codex had no quota)
Fixed: project-id path traversal (`DELETE /api/projects/%2E` wiped all data), permissive CORS and 0.0.0.0 bind (now 127.0.0.1, `--bind` to expose), blob stored XSS (non-image blobs served as octet-stream, nosniff, CSP), revision regression on undo/redo, browser edits lost during an in-flight save/poll, case-insensitive remove guards, accepting dead quotes, attachment key validation, task duration cap, an unescaped attachment URL.
Not fixed (next): re-award does not unwind the previous winner's payments/tasks; S3 create/412/pagination gaps; blob temp-file name collisions; CLI vs server write race; rebase replay can rebind generated ids; no auth token yet.

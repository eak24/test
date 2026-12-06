# buildpm: an agent-first project manager for renovation and construction

A build-management app (think ACC Build, but for one owner running a renovation) where **an agent can do everything a person can** through one small API, and the browser UI is just another client of the same engine.

Primary test project: a 700 sq ft basement finish (51-task template, 19 scope packages, 28 trades).

## What it covers
- **Directory**: contractors and consultants, trades, status, every interaction (calls, visits, emails) with follow-up dates.
- **Scope understanding**: per party, per scope package, per requirement: `not_discussed / assumed / confirmed / in_writing / mismatch / excluded`. Mismatches become next actions.
- **Quotes**: leveled comparison (gap cost, allowance risk, payment-term flags, ranking, recommendation).
- **Negotiation**: `advise_counter` (anchor, target, walk-away, levers) and drafts (scope brief, clarification, itemization, counteroffer, follow-up, decline, award, RFI). Drafts are never sent.
- **Schedule**: critical path over working days with lead times, procurement `order` tasks, inspection gates, party availability, double-booking detection, actual progress.
- **2D plan** (SVG, inches) with walls, openings, rooms, fixtures, runs, takeoff and code-sanity `validate`.
- **3D as-built model** (three.js): per-element meshes colored by status/trade, layers, clipping, as-built deviations, pins.
- **Tracking**: budget rollup, issues, RFIs, change orders, risks, decisions, payments and lien waivers.

## Architecture
```
crates/core    bpm-core    pure Rust: model, ops, schedule, quotes, negotiate, plan, mesh, query, catalog, storage trait
crates/wasm    bpm-wasm    wasm-bindgen Engine wrapper (the browser runs the whole engine locally)
crates/server  bpm-server  axum HTTP + CLI + MCP, FsStorage, S3Storage (feature `s3`)
web/                       vanilla JS ES modules; web/pkg is the built wasm (committed)
docs/research/             research: roles, trades/sequencing, vendors/prices, tool survey, as-built 3D, negotiation
scenarios/                 basement_sim.py: simulated owner+agent+vendors running the project day by day
```
Single write path: an `Op` enum applied atomically in batches (rollback on error, history with actor). Names or ids work for references. Generic `update` (JSON merge-patch) and `remove` cover every collection. `call_tool(name, args)` is the one dispatcher used by WASM, HTTP, CLI and MCP; `/api/tools` (or `bpm tools`) lists every tool with a description and example.

Storage is a trait (`list/load/save(base_rev)/delete/put_blob/get_blob`) with optimistic concurrency. Implementations: memory, filesystem (atomic writes + per-revision snapshots), S3 (If-Match ETag; compiles, **not yet exercised against real S3**). The browser keeps a local copy, sends `base_rev`, and on conflict reloads and replays pending calls; it polls so agent edits appear live.

## Run
```
export PATH=$PATH:~/.cargo/bin
./build.sh                                   # wasm + bindgen + release server
target/release/bpm serve --port 8787 --data ./data --web web
target/release/bpm new basement "700 sq ft basement" --template basement --data ./data --today 2026-12-07
```
Open http://localhost:8787. Feature `s3`: `cargo build --release -p bpm-server --features s3`, then `--s3 bucket/prefix`.

## Agent interfaces (same tools everywhere)
- CLI: `bpm call basement brief --data ./data`, `bpm call basement add_quote '{...}'`, `bpm report`, `bpm svg`
- HTTP: `POST /api/projects/:id/tool/:name` (JSON args), `POST /api/projects/:id/batch`; headers `X-Actor`, `X-Today`
- MCP: `POST /mcp` (JSON-RPC over HTTP) or `bpm mcp` (stdio)
- Start with the `brief` and `next_actions` tools: they say what needs doing and suggest the tool call.

## Test
`cargo test` (13 tests), then `python3 scenarios/basement_sim.py --base http://localhost:8787 --project sim-basement` against a fresh project. The sim finds dead ends in `next_actions`.

## Caveats
- The sample basement layout is **invented**; replace it with real measurements (`update`/ops on walls, rooms, fixtures).
- Prices in `docs/research/03-vendors-and-prices.md` marked EST are unverified. Vendors in the sim are fictional.
- Not yet done: auth, real S3 test, photo capture workflow polish, mobile layout polish.

See `LOG.md` for what was built, learned and what is next.

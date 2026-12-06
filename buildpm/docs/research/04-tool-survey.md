# 04 - Construction PM Tool Survey and Agent-First Opportunity

Research date: 2026-12-06. Pricing is mostly from third-party aggregators because several vendors hide prices; all prices are indicative (EST) and negotiable. API notes come from vendor developer docs where reachable; where I could not confirm, I say so. Hands-on usability comments (what works, what is clunky) are synthesized from public reviews and general industry experience (EST/qualitative), not from my own testing.

Naming note: by 2026 Autodesk is rebranding Autodesk Construction Cloud (ACC) under the "Forma" name (G2 lists "Autodesk Forma (formerly Autodesk Construction Cloud)"; Autodesk's Build product page now shows "Forma Build"; the RFI API docs say "pushpin RFIs are not supported in Forma"). API paths and docs still use "ACC" and "construction/..." in places. Source: https://www.g2.com/products/autodesk-forma-formerly-autodesk-construction-cloud/pricing and https://aps.autodesk.com/en/docs/acc/v1/overview.

## 1. Summary matrix

| Tool | Target | Price (indicative) | API openness | Fit for homeowner + agent |
|---|---|---|---|---|
| Autodesk Construction Cloud / Forma (Build, Docs, Takeoff, Cost) | Mid-large commercial GC/owners | Build about $165/user/mo or about $1,625/user/yr; Docs about $500/yr; Takeoff about $1,250/yr; BIM Collaborate about $705/yr (third-party: https://www.erpresearch.com/erp-add-ons/construction/autodesk-construction-cloud/pricing, https://www.capterra.com/p/255145/Autodesk-Build/pricing/) | Best-in-class: broad REST APIs via Autodesk Platform Services (APS), webhooks, 2-legged/3-legged OAuth | Overkill UI/pricing for a 700 sf job; excellent as a backend or integration target and for viewer |
| Procore | Mid-large commercial GC | Custom; estimates $10k+/yr, scaled by annual construction volume (https://projul.com/blog/real-cost-construction-software/) | Mature REST + OAuth 2.0 (auth code and client credentials), webhooks, marketplace, sandbox (https://procore.github.io/documentation/introduction) | Enterprise-priced; too heavy |
| Buildertrend (incl. CoConstruct, merged) | Residential builders/remodelers | No published prices; third parties say from about $299-$900+/mo, unlimited users (https://www.itqlick.com/buildertrend/pricing, https://www.capterra.com/p/70092/Buildertrend/pricing/) | Limited public API; integrations (QuickBooks), partner-driven; unverified | Contractor-facing; homeowners get client portal only |
| CoConstruct | Custom home builders/remodelers (now under Buildertrend) | Est. $339-$499/mo before merger (https://projul.com/blog/construction-software-pricing-guide-2026/) | Limited | Legacy |
| Houzz Pro | Design/remodel firms | Starter about $65/mo; Essential about $249/mo for 1 user plus about $60 per extra user; Pro about $399/mo (conflicting sources: Projul https://projul.com/blog/construction-software-pricing-guide-2026/ and Software Advice listings; verify) | Limited; Zapier-type integrations; unverified | Homeowner-facing client dashboards; lead-gen oriented |
| JobTread | Residential remodelers, small GCs | About $199/mo base plus $20/user (customers, vendors and subs free portal) (https://www.jobtread.com/blog/how-much-does-construction-management-software-cost, https://www.capterra.com/p/218503/JobTread/pricing/) | "API first" company; open API for syncing/triggers; docs at app.jobtread.com/docs (https://www.jobtread.com/integrations/open-api); I could not verify the protocol (reportedly a custom query API) | Strong estimating-to-budget-to-billing flow; best candidate to integrate for contractors |
| Fieldwire (Hilti) | Field teams: tasks, plans, punch lists | Free basic; Pro/Business/Business Plus roughly $39-$104/user/mo depending on source (https://www.softwareadvice.com/construction/fieldwire-profile/vs/procore/) | REST API v3.1 with bearer tokens and version header, webhooks (beta) with regional hosts (https://developers.fieldwire.com/reference, https://developers.fieldwire.com/docs/beta-creating-webhook-configurations) | Great for punch lists and plan markups; API access may be plan-gated (Hilti dev signup) |
| PlanGrid (now Autodesk Build) | Plan viewing | Folded into Autodesk Build | See ACC | Legacy |
| Trimble Connect | AEC collaboration/3D | Free tier and paid (about $10-$30/user/mo EST) | Trimble Connect APIs, App Xchange connectors (a Forma connector exists: https://help.trimble.com/en/app-xchange/app-xchange/connectivity/app-connectors/autodesk-forma-connector) | Viewer/model collab |
| Bluebeam Revu | PDF markup and takeoff | About $260-$440/user/yr (EST) | Studio API/limited; mostly desktop | Excellent PDF markup; not PM |
| Contractor Foreman | Small contractors | About $49-$332/mo flat (https://dupple.com/learn/best-construction-project-management-software) | REST API on higher plans (unverified) | Low-cost all-in-one |
| Monday / Asana / Smartsheet | General PM | Roughly $10-$25/user/mo (EST) | Mature REST APIs, webhooks, automations (rate limits vary; not verified here) | Flexible but no construction primitives (RFIs, submittals, COs, lien waivers) |
| Homeowner tools (Houzz, Buildertrend portal, Trello/Notion/Google Sheets, Evernote, Planner 5D, Remodel Planner apps) | DIY owner tracking | Free to $20/mo | Varies | Fragmented, manual |
| Matterport / capture | As-built scanning | See file 05 | Matterport API (SDK, Model data) | Capture layer |

## 2. Tool-by-tool

### Autodesk Construction Cloud / Forma (Build, Docs, Takeoff, Cost)
- Works: Single common data environment; sheets with versioning and publish; Issues with pins on 2D sheets and 3D models; RFIs and Submittals with workflows and review steps; Forms (inspections, checklists); Photos; Assets; Cost Management (budget, contracts, change orders, payments); Takeoff (2D and 3D quantification, quantity export); Model Coordination (clash detection); strong viewer (Autodesk Viewer / APS Viewer).
- Clunky: Heavy setup (hubs, projects, roles, templates, review workflows); per-user, per-module licensing; steep learning curve for small teams; some modules are separately licensed (Cost, Takeoff); pushpin RFIs not supported in the v3 API; permissions follow user token so service-account automation is more limited in some modules.
- API / APS openness (verified from Autodesk docs): The ACC/Forma API surface lists modules: Assets, AutoSpecs, Classifications (beta), Cost Management (budget, contract, change order data with export/import), Data Connector (BI export), Files (Data Management), Forms, Hub Admin, Issues, Locations (LBS), Model Coordination, Photos, Relationships (link entities across domains), Reviews, RFIs, Sheets, Submittals, Takeoff, Transmittals (read-only). Source: https://aps.autodesk.com/en/docs/acc/v1/overview. RFIs: v3 at `/construction/rfis/v3/projects/:projectId`, create/read/update RFIs, responses, comments, attachments, `POST /search:rfis`; assignedTo is an array; v2 deprecated (https://aps.autodesk.com/blog/autodesk-build-rfi-v3-api-released). Submittals: phased release - item creation, then transitions and attachments, item revisions; cannot create custom steps via API (use review templates); May 2026 phase added project settings endpoints requiring Admin (https://aps.autodesk.com/blog/autodesk-construction-cloud-submittals-api-update-manage-item-transitions-attachments, https://aps.autodesk.com/blog/autodesk-forma-submittals-api-update-project-configurations-admin-settings). Webhooks exist (https://aps.autodesk.com/en/docs/webhooks/v1/developers_guide/rate-limits/ documents rate limits).
- Auth: OAuth 2.0; three-legged for user context, two-legged (app) for admin/service use; Secure Service Accounts exist for some APIs (EST; check docs).
- APS pricing: since December 8, 2025, four APIs are metered with monthly free allowances (Automation, Model Derivative, Flow Graph Engine, Reality Capture); other APIs not rated at launch; Model Derivative costs 0.5 Flex tokens per complex job and 0.1 per simple job; Flex tokens expire after 12 months (https://aps.autodesk.com/blog/aps-business-model-evolution, https://aps.autodesk.com/pricing). The Viewer is not among metered APIs (no explicit "free" statement found).
- Agent opportunity: Use ACC/Forma as an optional sync target and viewer backend for pros, not as the homeowner's primary system. Offer two-way sync of Issues/RFIs/Submittals for consultants who live in ACC.

### Procore
- Works: Most complete PM suite (RFIs, submittals, drawings, daily logs, punch, financials, change events/orders, prime contracts, directory); huge marketplace; solid mobile apps.
- Clunky: Priced by construction volume with annual contracts; implementation effort; overkill for residential; owner portal less friendly to individual homeowners.
- API: OAuth 2.0 (authorization code, client credentials for service accounts), hourly and 10-second spike rate limits with `X-Rate-Limit` headers, webhooks, sandbox, marketplace (https://procore.github.io/documentation/introduction, https://procore.github.io/documentation/rate-limiting, https://procore.github.io/documentation/oauth-introduction).
- Agent opportunity: Good integration target for GC-side data; not a base.

### Buildertrend (and CoConstruct)
- Works: Residential workflow: estimates, selections, change orders, scheduling, daily logs, client portal, payments, warranty; large user base among remodelers; CoConstruct's selections/budget feature was strong and is merging into Buildertrend.
- Clunky: Opaque pricing; per-project/plan tiers; limited exports and public API; UI density; complaints about support and migration (reported by third-party review sites; EST).
- API: no clear public developer program found; integrations (QuickBooks, etc.) are curated. Treat as closed (unverified).
- Agent opportunity: Homeowner client-portal data is locked; agent can ingest by email/PDF forwarding and portal exports instead.

### Houzz Pro
- Works: Project dashboards, proposals/estimates, 3D floor plans, client portal and payments, lead generation, mood boards.
- Clunky: Sales/marketing oriented; feature gaps for schedule/RFI/submittals; pricing and plan structure vary (sources conflict).
- API: limited; integrations (QuickBooks, Zapier-class) unverified.

### JobTread
- Works: Estimating (catalog, takeoff integration) tied to budget, purchase orders, bills, invoices, schedule, daily logs, customer/vendor portals included at no cost; QuickBooks sync; AI features advertised; relatively transparent pricing ($199/mo + $20/user).
- Clunky: Younger product; fewer built-in RFI/submittal formalities; mobile polish varies (EST).
- API: advertised as "API first", used for syncing data, BI, and triggers (https://www.jobtread.com/integrations/open-api); docs at app.jobtread.com/docs (not reachable in this research). I did not verify auth or object coverage.
- Agent opportunity: Best contractor-side partner: a contractor that uses JobTread could receive agent-drafted RFIs/COs or bid comparisons via API.

### Fieldwire (Hilti)
- Works: Fast plan viewing, task/punch list pinned on sheets, photos, forms, inspections; simple pricing; field-first UX.
- Clunky: Financials limited; API gating by plan (Hilti dev signup form); webhooks in beta.
- API: REST v3.1 (`Fieldwire-Version` header, token exchange to bearer), webhooks beta with entity/project filters (https://developers.fieldwire.com/reference, https://developers.fieldwire.com/docs/beta-creating-webhook-configurations).
- Agent opportunity: Punch list sync target for contractors.

### PlanGrid
Merged into Autodesk Build (sheet viewing/markups/issues/field reports). Nothing to adopt except UX ideas: offline sheets, hyperlinked callouts.

### Trimble Connect
- Works: Open BIM collaboration (IFC), 3D viewing, issues/ToDos, integrations with Trimble hardware and SketchUp; free tier.
- Clunky: Less PM structure; fragmented product family.
- API: Trimble Connect REST APIs and the Workspace/Embed viewer API (EST; not verified here); App Xchange connectors exist.

### Bluebeam Revu
- Works: Best-in-class PDF markup, measurements, takeoff, Studio sessions for real-time review, stamps and punch via markups list.
- Clunky: Desktop-centric; licensing; limited automation API.
- Agent opportunity: Import/export markup as annotations; read PDF markups with an LLM to convert to issues/RFIs.

### Contractor Foreman
- Works: Low-cost, flat pricing; broad feature set (estimates, schedule, daily logs, RFIs, punch, time).
- Clunky: UI dated; limited polish.
- API: available on some plans (unverified).

### Monday / Asana / Smartsheet
- Works: Flexible boards/Gantt/timelines, automations, forms, good APIs and integrations, cheap.
- Clunky: No built-in construction objects; users build RFI/submittal/CO trackers by hand; no linkage to drawings/models; permissions and external collaborators costly on some plans.
- API: mature REST, webhooks; rate limits vary (not verified here).
- Agent opportunity: Lightweight sync target for consultants who already use them.

### Homeowner tools
Spreadsheets (Google Sheets), Notion/Trello, photo albums, email threads, text messages, Houzz Pro/Buildertrend portal as a client. Problems: scattered artifacts, no scope leveling, bid comparison done in Excel by hand, no schedule dependency logic, no inspection gating, nothing that drafts the follow-ups. This is the gap.

## 3. Where an agent-first tool wins

Observed pain: every incumbent has a UI-first design and API as afterthought; the user (homeowner) must learn contractors' vocabulary, gather documents and write emails. An agent-first system flips this: APIs and typed objects are the primary surface; the UI is one client; agents are first-class actors with scoped permissions.

Concrete advantages:
1. Drafting: RFIs from a photo + location + question; submittal packages (product data, spec cross-check against code, lead-time flags); change-order requests and responses; daily/weekly reports from photos and messages.
2. Bid intake and comparison: parse PDFs/emails into normalized line items; map to a canonical scope/trade taxonomy; flag exclusions, allowances, missing items, unit-price anomalies; generate leveling questions and counteroffers (see 06).
3. Scheduling: derive dependency graph from scope; recompute critical path when a lead time slips; propose catch-up options; confirm sub start dates.
4. Compliance: map project to local code (egress, smoke/CO, ceiling height, ejector venting), build inspection checklist and hold points; block "cover work" status until inspection recorded.
5. Money: reconcile pay applications to progress evidence (photos/inspections), compute retainage, track lien waivers by payment, forecast cost to complete.
6. Memory: every decision, quote and conversation indexed against elements/tasks; answer "why did we choose X".
7. Cross-tool sync: push issues/RFIs to ACC/Fieldwire/JobTread, pull updates, ingest emails/PDFs for contractors who will not log in.

## 4. Recommended product features

Core objects: Project, Party (with role, license, insurance, contact), Scope item (canonical taxonomy), Task (with dependencies, lead time, gate), Quote (line items), Contract, Allowance, Selection/Submittal, RFI, Change Order, Inspection, Punch item, Payment/Pay app, Lien waiver, Document (versioned), Photo (with pose/location), Element (room/wall/opening/fixture), Decision, Risk, Message/Thread, Report.

Features:
- Scope-leveling engine: canonical trade/cost-code taxonomy; per-quote normalization; inclusion/exclusion matrix; gaps and unit-price outliers; "apples-to-apples" total with allowances normalized.
- Quote-comparison workspace with line-item diff, assumptions list, and auto-generated clarifying questions.
- Counteroffer and follow-up drafting with approval gates, tracking responses and due dates.
- Schedule builder from template (table in file 02) with lead-time risk alerts and what-if.
- RFI/submittal/CO workflows with status machines, SLA reminders, and escalation.
- Inspection planner with gates, checklists, request reminders, results logging, hold points.
- Pay-app reviewer: schedule of values, percent complete evidence, retainage, waivers, state deposit-limit warnings.
- Photo-first documentation with automatic pinning to model elements and room/wall labels; before-drywall coverage report.
- 3D/2D as-built viewer (file 05).
- Email/SMS/WhatsApp ingestion and outbound (with human approval) so contractors need no login.
- Import/export: CSV, PDF, IFC, BCF (issues), ICS (schedule), iCal; connectors for ACC/Forma, Fieldwire, JobTread, QuickBooks (via their APIs).
- Weekly digest and "what needs me today".
- Audit log and provenance for every agent action and every number (with source link).

## 5. Agent-API design principles

1. Parity: anything a human can do in the UI is available through the same documented API; no UI-only actions.
2. Typed, versioned, self-describing: OpenAPI/JSON Schema plus an MCP server generated from the same schema; stable IDs; semantic enums (status machines) that the agent can query (`GET /rfis/{id}/transitions`).
3. Idempotent writes with idempotency keys; PATCH with ETags/If-Match to avoid clobbering; dry-run mode (`?dry_run=true`) returning a diff.
4. Draft/commit separation: every outbound or binding action (send email, sign CO, release payment) is created as a Draft object with `requires_approval` and approver role; agents can create and propose, humans or policy approve.
5. Fine-grained, scoped credentials: per-agent tokens with project, object-type and action scopes (read RFIs, draft CO, never approve payment); expiring, revocable, auditable; support delegated user context (OAuth 3-legged) and service accounts (2-legged).
6. Evidence-linked data: every claim stores `source_refs` (doc id + page + bbox, message id, photo id, URL) so agents can cite and humans can verify.
7. Rich query and bulk: filter/sort/search, batch endpoints, cursor pagination, full-text and semantic search over documents; expand parameters to avoid N+1; export of any collection.
8. Events: webhooks and SSE for state changes; event schema versioned; replayable event log so agents can catch up.
9. Deterministic cores, LLM edges: calculations (schedule, budgets, retainage) are deterministic services callable by agents; LLM does extraction, drafting, and judgement; outputs validated against schema.
10. Errors designed for agents: machine-readable codes, `hint` and `retryable` fields, links to docs, validation errors listing all problems at once.
11. Rate limits and cost transparency: documented limits and headers (`Retry-After`); agents can ask for usage budget; avoid hidden quotas (Procore and APS publish headers; mimic).
12. Rich file handling: signed upload URLs, async processing with status, OCR/extraction results exposed as structured JSON, versioning, and hashes.
13. Spatial API: elements addressable by stable ID and by semantic locator ("north wall, 3 ft from NE corner"); photos and issues can be pinned via element id + local coordinates; geometry available as glTF/IFC subset and JSON.
14. Interop: BCF for issues, IFC for models, CSV/ICS, plus outbound adapters to ACC, Procore, Fieldwire, JobTread; inbound email parsing.
15. Testability: sandbox projects with seed data and simulated contractor responders for agent evaluation; record-and-replay of agent sessions.
16. Safety by design: human-in-the-loop gates on money/legal/safety; policy engine (for instance "never agree to deposit above state cap"); rollbacks via event sourcing.

## 6. Build vs integrate recommendation

Build an owner-first, agent-first core (objects, scope leveling, schedule, inspections, comms, viewer); integrate outward to ACC/Forma, Fieldwire, JobTread, QuickBooks as optional sync for professional counterparts; use APS Viewer or open-source three.js/web-ifc for the viewer (file 05) to avoid per-user licensing and APS metering.

## 7. Sources

- https://aps.autodesk.com/en/docs/acc/v1/overview
- https://aps.autodesk.com/blog/autodesk-build-rfi-v3-api-released
- https://aps.autodesk.com/blog/autodesk-construction-cloud-submittals-api-update-manage-item-transitions-attachments
- https://aps.autodesk.com/blog/aps-business-model-evolution
- https://aps.autodesk.com/pricing
- https://procore.github.io/documentation/introduction
- https://developers.fieldwire.com/reference
- https://www.jobtread.com/integrations/open-api
- https://www.capterra.com/p/255145/Autodesk-Build/pricing/
- https://www.erpresearch.com/erp-add-ons/construction/autodesk-construction-cloud/pricing
- https://projul.com/blog/construction-software-pricing-guide-2026/

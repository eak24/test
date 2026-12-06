# 01 - Roles and Process for a Renovation (basement-finish focus)

Research date: 2026-12-06. Items marked (EST) are estimates or practitioner norms, not sourced figures. Verify code and legal items with the local authority having jurisdiction (AHJ) and state regulator.

## 1. Roles

| Role | What they do on a basement finish | Typical deliverables | Needed when |
|---|---|---|---|
| Owner | Funds, decides, signs contract and change orders, grants site access, is the legal permit applicant in owner-builder cases | Decisions log, approvals, payments | Always |
| GC / CM (general contractor / construction manager) | Holds the prime contract, hires and schedules subs, pulls permits (often), orders long-lead items, QA, punch list, warranty | Schedule, subcontract set, pay applications, lien waivers, closeout package | Any job with 3+ trades |
| Architect / designer | Floor plan, egress and code compliance, reflected ceiling plan, finish schedule, details | Drawings for permit, finish schedule, answers to RFIs, submittal review | Permit set needed or layout changes; often a draftsperson suffices for basements |
| Structural engineer | Beam/post changes, new foundation openings (egress cut in a bearing foundation wall, lintel), slab/footing issues | Stamped letter or drawings, site visit report | Egress cut in foundation, removing posts/walls, cracked wall evaluation |
| MEP engineer | Load calcs (Manual J for HVAC extension), electrical panel capacity, plumbing riser | Calcs, stamped drawings where AHJ requires | Usually not for a basement unless commercial scope or AHJ demands; the HVAC contractor typically does Manual J |
| Permit expediter | Prepares and files applications, tracks reviewer comments, schedules inspections | Permit, comment responses | Dense urban jurisdictions (Philadelphia, NYC, Boston); optional elsewhere |
| Inspectors (AHJ) | Verify code compliance at gates: footing/foundation (if cut), rough-in (framing, plumbing, electrical, mechanical), insulation, final | Inspection reports, correction notices, certificate of completion/occupancy | Every permitted job |
| Third-party specialists | Radon tester/mitigator (state-certified), waterproofing contractor, moisture/mold tester, asbestos/lead surveyor (pre-1980 homes) | Test reports, warranties | Early, before design is frozen |
| Subcontractors (trades) | Framing, plumbing, electrical, HVAC, insulation, drywall, flooring, paint, trim, tile, concrete cutting | Work, lien waivers, warranty | See 02 file |
| Suppliers | Lumber yard, plumbing supply (Ferguson), electrical supply, window dealer, tile/flooring showroom, drywall supply | Quotes, delivery tickets, submittal data, lead-time confirmations | Ordering phase |
| Utility / gas | Gas shutoff or meter work for fireplace insert, panel upgrades, service upgrades | Scheduled outage, meter work | Fireplace, service upgrade |

For a homeowner-led job with an agent PM, the agent plays "owner's rep / project coordinator". It should never sign or pay without an explicit human approval gate.

## 2. Project lifecycle and handoffs

1. Define (goals, budget cap, must-haves, constraints). Output: scope brief.
2. Investigate (as-found condition: moisture, radon test, ceiling height, egress feasibility, panel capacity, drain/sewer depth, asbestos in pre-1980 materials). Output: existing-conditions report with photos. Handoff owner -> designer.
3. Design and permit set (plans, finish schedule, egress detail, MEP notes). Handoff designer -> GC/subs for pricing.
4. Bid / procure (scope leveling, see 06). Handoff owner -> chosen GC/subs via contract.
5. Permit (submit, respond to comments, pay fee). Gate: permit posted on site before work.
6. Pre-construction (schedule, long-lead orders, site protection, dumpster, utilities, selections locked).
7. Construction with inspection gates (see 02).
8. Closeout (final inspection, punch list, as-builts, warranties, final lien waivers, final payment, O&M manuals, photos before drywall).

Handoff rule (agent design): every handoff needs (a) a named from/to party, (b) artifacts attached, (c) an acceptance criterion, (d) a due date, (e) a status in the log. A handoff without acceptance is the most common source of rework.

## 3. Tracking artifacts

| Artifact | Purpose | Minimum fields |
|---|---|---|
| Decision log | Record owner decisions and rationale; avoids "who approved that" disputes | id, date, decision, options considered, cost/schedule impact, decided by |
| RFI (request for information) | Formal question to the design team or GC when documents are unclear or conflict | id, question, drawing/spec ref, location/element, raised by, assigned to, due date, response, status, cost/schedule impact flag |
| Submittal | Product/shop-drawing approval before ordering (windows, doors, fixtures, cabinets, sump pump, insert) | id, spec section/item, product data, reviewer, status (submitted/approved/approved-as-noted/revise-resubmit), lead time |
| Change order (CO) | Written, priced, signed modification of scope, price and schedule | id, description, reason (owner request, unforeseen, design error), cost breakdown, days added, approvals, signed date |
| Punch list | End-of-work defects/incomplete items | id, location, description, trade, photo, status, due date, verified-by |
| Daily log | What happened on site | date, weather, crews, work done, deliveries, issues, photos |
| Inspection log | Gate results | gate, requested date, inspector, result, corrections, re-inspection date |
| Budget vs actual | Cost control | cost code, budget, committed, invoiced, paid, forecast to complete |
| Schedule | Dependency network | see 02 table |
| Risk register | See section 5 | |
| Document register | Version control of drawings and contracts | doc id, version, date, issued to |

## 4. Reporting cadence (practical norms, EST)

- Daily (during active work): short log entry or photo set, delivered by GC or the owner's agent. Owner reads only exceptions.
- Weekly: 30-minute site/phone meeting with GC; written weekly report with 3-week lookahead schedule, open RFIs/submittals/COs, budget snapshot, inspection results, risks.
- At each payment application: reconcile percent complete to site photos and inspection status before paying.
- At each gate (permit issued, rough-in passed, insulation passed, final): milestone report to owner.
- Monthly (longer jobs): budget forecast and contingency burn.

Agent-generated weekly report template: Progress (planned vs actual percent by trade), Next 3 weeks, Decisions needed from owner (with due dates and the cost of delay), Open RFIs, Pending submittals with lead-time risk, Change orders pending, Money (contract, approved COs, billed, paid, retainage, forecast), Inspections, Top 5 risks.

## 5. Risk register practice

Fields: id, risk statement ("If X then Y"), category (technical, schedule, cost, regulatory, safety, supplier), probability (1-5), impact (1-5), score = P x I, owner, trigger/early-warning sign, mitigation, contingency, status, date raised/closed. Review weekly; re-score at each gate.

Typical basement risks (starter set):
- Hidden moisture or active seepage found after framing starts (mitigate: moisture test, humidity logging, dye/hydrostatic observation across a wet season before finishing; exterior grading first).
- Radon above 4 pCi/L (EPA action level; see https://www.epa.gov/radon) discovered post-finish (mitigate: test first; install rough-in stub and sub-slab membrane before slab covering).
- Egress cut reveals poor concrete or rebar, or a high water table (mitigate: structural letter, contingency).
- Sewer/ejector: drain below main sewer line, slab breaking for rough-in finds a utility (mitigate: locate lines first).
- Panel capacity insufficient (mitigate: load calc before design freeze).
- Permit comments add 2-4 weeks (mitigate: pre-application meeting).
- Lead-time slip on windows/doors/cabinets (mitigate: order at permit submission when allowed).
- Sub no-show or schedule slippage (mitigate: written start dates, weekly confirmations, backup sub).
- Asbestos in floor tile/mastic or pipe wrap, lead paint in pre-1978 houses (mitigate: test before demo).
- Mold found behind existing finishes.
- Insurance gaps (owner's homeowner policy exclusion for unlicensed work; sub missing workers comp or GL).
- Scope creep via verbal change requests (mitigate: nothing proceeds without a signed CO).

Contingency norm: 10-15% for finishing a basement of unknown condition, 15-20% if foundation cut/waterproofing included (EST, common contractor and lender guidance).

## 6. Contract types

| Type | How priced | Owner risk | Best for |
|---|---|---|---|
| Lump sum / fixed price | Single price for defined scope | Contractor carries overruns; owner pays for changes; incentive to cut corners if scope vague | Well-defined basement finish |
| Unit price | Price per unit (per sq ft drywall, per linear ft drain tile) | Quantity risk on owner | Waterproofing, concrete cutting, unknown quantities |
| Time and materials (T&M) / hourly | Hours at rates plus materials with markup | Owner carries overruns; need not-to-exceed cap | Troubleshooting, small repairs, unclear scope |
| Cost plus (fee) | Actual cost plus fixed fee or percent, often with GMP (guaranteed maximum price) | Needs transparent books; open-book audit rights | Large or evolving scope |
| Design-build | One entity designs and builds | Less owner control; check design independence | Basement remodelers with in-house design |
| Allowance-based lump sum | Fixed price plus allowances for undecided items (fixtures, tile, flooring) | Overages pay through to owner | Selections not yet made |
| Owner-direct subs (owner as GC) | Owner contracts each trade | Owner carries coordination, insurance, permit and lien exposure | Experienced owners; see section 9 |

Standard forms: AIA A105 (small residential projects), AIA A101/A201 (larger), ConsensusDocs 750/751 (homeowner/remodeling), or state-mandated home-improvement contract language. Check state law: for example Massachusetts requires a written contract for home improvement work of $1,000+ and caps deposits at one-third of the price (https://www.mass.gov/news/does-your-contract-pass-the-test); Pennsylvania's HICPA requires written contracts over $500 and limits deposits to one-third plus special-order materials (https://www.phfa.org/forms/renovate_and_repair/r_and_r_forms/hicpa_info_sheet.pdf). Both as found 2026-12; sources partly dated, verify current statutes. Check contractor licensing/registration (MA HIC, NJ HIC registration, PA HIC registration with the Attorney General, Maryland MHIC).

Contract must-haves: parties and license numbers; scope by reference to plans and an attached scope sheet; exclusions list; price and payment schedule; allowances; start and substantial completion dates; permit responsibility; change-order procedure (written, signed before work); insurance (general liability, workers comp) with certificates; lien waiver conditions; cleanup and debris; warranty (1 year typical workmanship, manufacturer warranties pass through); dispute resolution; termination; right-to-cancel notices required by state law; liquidated damages if desired.

## 7. Payment schedules, retainage and lien waivers

Typical residential payment schedule (EST, widely used; deposit limits per state):
- Deposit at signing: 10-33% (many states cap at one-third; 10% is more owner-friendly).
- Progress payments tied to milestones (not dates): permit issued; framing complete and rough-ins passed; insulation passed; drywall hung/finished; flooring/trim/paint substantially complete; final.
- Final payment of 5-10% held until final inspection passed, punch list complete, final lien waiver and closeout documents delivered.

Example for $60k fixed price: 10% $6k at signing; 20% after permit and demo/framing; 25% after rough-in inspections pass; 20% after drywall; 15% after flooring/trim/paint; 10% at final inspection and punch list.

Retainage: percentage withheld from each progress payment until completion (commonly 5-10% on commercial work; on small residential jobs, a back-loaded final payment accomplishes the same). Some states regulate retainage on private work (check local law).

Lien waivers: protect the owner from sub or supplier mechanics' liens if the GC is paid but does not pay downstream. Types: conditional progress (effective on payment clearing), unconditional progress (after payment received), conditional final, unconditional final. Practice: before each payment collect conditional waivers from the GC and from every sub/supplier above a threshold (for example $500); after the payment clears, collect unconditional waivers. Obtain sworn contractor's statement listing subs and amounts (used in several states). Mechanics' lien deadlines and notice-to-owner requirements are state-specific; lookup before the first payment.

Pay-app review checklist for the agent: matches schedule of values; percent complete reconciled to photos and inspections; change orders referenced; retainage computed; waivers attached; insurance current; no payment ahead of work in place (never pay for materials not delivered unless stored and insured).

## 8. Quality, safety and compliance practice

- Hold points: do not cover work until inspected (open walls photographed with tape measure and level visible; photos pinned to location).
- Document at close-in: photograph every wall cavity with plumbing, electrical, blocking location, and measure from fixed reference for as-builts.
- Third-party moisture/radon retest after finish.
- Smoke and CO alarms required in finished basements; egress per IRC R310 (5.7 sq ft net clear opening for below-grade, 24 in min height, 20 in min width, sill max 44 in above floor; wells as required) as summarized by municipal handouts such as https://www.jeffco.us/2081/Emergency-Escape-Rescue-Openings. Verify your adopted code edition.
- Sleeping rooms in basement require egress; habitable rooms need minimum ceiling height (IRC generally 7 ft with allowances for beams/ducts; basement beams down to 6 ft 4 in; verify edition and local amendment).
- Pre-1978 homes: EPA RRP rule applies to paid contractors disturbing lead paint.

## 9. What a homeowner acting as own GC must do

1. Check permit eligibility: many AHJs allow owner-builder permits only for the owner-occupied primary residence, with an affidavit; some require you to do the work yourself or only hire licensed trades for electrical, plumbing, gas. Expect electrical, plumbing and gas permits to require licensed tradespeople in many northeast jurisdictions (verify).
2. Pull the permit and post it; schedule every inspection; be present or give access.
3. Verify each sub: license/registration, general liability and workers comp certificates (get certificates naming you as certificate holder), W-9. Uninsured worker injury can fall on the owner's homeowner policy or personally.
4. Contract in writing with each sub; scope, price, payment tied to milestones, lien waivers, schedule, warranty.
5. Sequence and schedule trades; confirm each start date 3-5 days ahead; manage inspection lead times.
6. Order materials and manage lead times and deliveries; protect stored materials.
7. Pay on milestones only; collect lien waivers every payment; keep 1099 records (issue 1099-NEC to subs paid over the IRS threshold, currently $600 for payments through 2025 and $2,000 starting 2026 under the 2025 tax law; verify).
8. Maintain a jobsite safety plan; no minors on site; fall/electrical hazards; confirm dumpster/street permits.
9. Handle change orders in writing; keep contingency.
10. Closeout: final inspection, certificate, warranties, as-built photos/measurements, final waivers, update homeowner insurance and notify lender if needed.
11. Know the trade-offs: GC markup (commonly 10-25% overhead and profit, EST) is what you save, in exchange for your time (often 5-15 hours per week), schedule risk and liability.

## 10. Notes for agent-first design

- Every artifact above is a typed object with status transitions, owner, due date, and links to elements/locations, files and payments.
- Approval gates: owner-required for signing contracts, approving COs, releasing payments, and sending binding emails; agents may draft anything.
- Auditable: each agent action is logged with inputs and sources.

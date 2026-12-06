# Research index: agent-first renovation PM app (basement finish, 2026)

Prepared 2026-12-06. Figures marked EST are estimates; web cost guides disagree widely and many are lead-gen sites, so verify against local quotes.

## Files

1. [01-roles-and-process.md](01-roles-and-process.md) - roles, handoffs, RFIs/submittals/COs/punch lists, risk register, contract types, payments/retainage/lien waivers, owner-as-GC duties.
2. [02-trades-and-sequencing.md](02-trades-and-sequencing.md) - trades per scope, canonical order, hard/soft dependencies, inspection gates, lead times, machine-readable task table (T01-T51).
3. [03-vendors-and-prices.md](03-vendors-and-prices.md) - 2026 unit prices, quote structures, named vendors, 700 sf budget (low/mid/high).
4. [04-tool-survey.md](04-tool-survey.md) - ACC/Forma, Procore, Buildertrend, JobTread, Fieldwire and others; pricing; API openness; agent-first features and API principles.
5. [05-as-built-3d.md](05-as-built-3d.md) - as-built fidelity levels, formats, minimal three.js viewer design with trade layers, status colors, photo and issue pins.
6. [06-negotiation.md](06-negotiation.md) - scope leveling, red flags, payment norms, allowances, change orders, 8 message templates.

## Executive summary

- A 700 sf permitted basement finish in the northeast plans at about $50k (no wet scope, about $72/sf) to about $81k (bath, egress, HVAC extension, about $116/sf) mid case; low about $35k, high about $180k with fireplace/custom items (EST; see 03). Contingency of 10-15% is standard.
- Published national ranges are $25-$75/sf for contractor-led work (Block Renovation 2026); aggregator low ends ($7-$23/sf) are not realistic for permitted bath-and-egress scope.
- The biggest cost and schedule swing items are waterproofing found late, egress cut, slab-break plumbing/ejector pump, panel upgrade, and long-lead windows, cabinets and fireplace.
- Canonical sequence: test (moisture, radon) -> design/permit -> waterproofing/radon rough-in -> egress -> framing -> MEP rough-ins -> inspections -> insulation -> drywall -> paint -> flooring -> trim -> final; never cover work before inspection gates.
- Plan 4-8 weeks for design and permit and 8-14 weeks of construction; critical path runs through permit, egress window lead time and rough-in inspections.
- The homeowner as own GC takes on permit, insurance verification, scheduling, lien waivers and 1099s; GC markup (about 15-25%) is the saving traded for time and risk.
- Pay on milestones with a back-loaded final payment, collect conditional/unconditional lien waivers, and respect state deposit caps (for example one-third in MA and PA).
- Incumbent tools (ACC/Forma, Procore, Buildertrend) are contractor-first and expensive; Autodesk and Procore have strong APIs, JobTread and Fieldwire have usable ones; none offers an owner-first, agent-first workflow.
- Agent-first differentiators: bid intake and scope leveling, draft-and-approve RFIs/COs/counteroffers, schedule recalculation on lead-time slips, inspection gating, pay-app reconciliation to photo evidence, all through typed, evidence-linked, scoped APIs (and MCP).
- A lightweight JSON parametric room model rendered in three.js (layers per trade, status colors, photo and issue pins, BCF/glTF/IFC import-export) delivers most as-built value without paying for BIM tooling or metered APS translation.

//! Self-describing tool catalog: every write op and every query with a description and a
//! runnable example. Served as `/api/tools`, as MCP `tools/list` and in the UI's op console.
use serde_json::{json, Value};

/// (name, description, example JSON). Examples use names, not ids, where possible.
pub const OPS: &[(&str, &str, &str)] = &[
    ("set_project", "Update project fields: name, address, owner, description, start_date, target_end, today, budget (dollars), contingency_pct.", r#"{"op":"set_project","budget":80000,"target_end":"2027-04-30","owner":"Ethan"}"#),
    ("add_party", "Add a contractor, consultant, supplier, inspector or authority to the directory. trades are keys from the `trades` query.", r#"{"op":"add_party","name":"Keystone Plumbing","kind":"contractor","trades":["plumbing"],"phone":"555-0101","email":"office@keystone.example","source":"neighbor referral"}"#),
    ("log_interaction", "Log a call/email/site visit with a party. Optionally set a follow_up_on date and action items. Moves the party from prospect to contacted/site_visit.", r#"{"op":"log_interaction","party":"Keystone Plumbing","channel":"site_visit","summary":"Walked the basement, will send a quote Friday","package":"Plumbing: bathroom, laundry, ejector","follow_up_on":"2026-12-15","action_items":["Send plan PDF"]}"#),
    ("complete_follow_up", "Mark an interaction's follow-up as done.", r#"{"op":"complete_follow_up","interaction":"I-001"}"#),
    ("add_package", "Add a scope-of-work package (the master scope we ask contractors to price) with requirements and a budget range in dollars.", r#"{"op":"add_package","title":"Custom shelving","trade":"carpentry","requirements":["Built-in shelves in the rec room","Paint-grade finish"],"budget_low":1500,"budget_high":4000}"#),
    ("add_requirement", "Add a requirement to a package. Bumps the package version, which makes parties briefed earlier 'stale'.", r#"{"op":"add_requirement","package":"Electrical: panel, rough-in, trim-out","text":"EV charger circuit in the garage"}"#),
    ("remove_requirement", "Remove a requirement from a package.", r#"{"op":"remove_requirement","package":"Electrical: panel, rough-in, trim-out","requirement":"R-040"}"#),
    ("record_understanding", "Record what a party currently understands about requirements (grasp: not_discussed|assumed|confirmed|in_writing|mismatch|excluded) and what they said. Set briefed:true when you sent them the scope.", r#"{"op":"record_understanding","party":"Keystone Plumbing","package":"Plumbing: bathroom, laundry, ejector","items":[{"requirement":"R-045","grasp":"confirmed","their_version":"Yes, ejector included"},{"requirement":"R-046","grasp":"mismatch","their_version":"Thinks laundry is excluded"}],"briefed":true}"#),
    ("add_quote", "Record a quote. Use lines (dollars) or lump_sum. Link lines to requirements so quotes can be leveled. A new quote from the same party supersedes their older one.", r#"{"op":"add_quote","party":"Keystone Plumbing","package":"Plumbing: bathroom, laundry, ejector","lines":[{"desc":"Underground rough-in","total":4200,"requirements":["R-045"]},{"desc":"Fixtures allowance","total":1500,"allowance":true}],"milestones":[{"label":"Deposit","percent":10},{"label":"Rough-in done","percent":50},{"label":"Final","percent":40}],"duration_days":8,"lead_days":14,"warranty_months":12,"permit_included":true}"#),
    ("set_quote_status", "Set a quote's status (received|shortlisted|countered|accepted|rejected|superseded|expired). 'accepted' runs accept_quote.", r#"{"op":"set_quote_status","quote":"Q-001","status":"shortlisted"}"#),
    ("accept_quote", "Award: accepts the quote, rejects competitors, hires the party, creates the payment schedule, assigns unassigned tasks of that package.", r#"{"op":"accept_quote","quote":"Q-001"}"#),
    ("start_negotiation", "Open a negotiation thread with a party on a package, with optional target and walk-away dollars.", r#"{"op":"start_negotiation","party":"Keystone Plumbing","package":"Plumbing: bathroom, laundry, ejector","target":9500,"walk_away":11500}"#),
    ("log_round", "Log an offer/counter in a negotiation (from: owner|vendor).", r#"{"op":"log_round","party":"Keystone Plumbing","package":"Plumbing: bathroom, laundry, ejector","from":"owner","amount":9800,"message":"Countered at 9,800 with 10% deposit"}"#),
    ("set_negotiation_status", "Set negotiation status (open|waiting_on_vendor|waiting_on_owner|agreed|walked).", r#"{"op":"set_negotiation_status","party":"Keystone Plumbing","package":"Plumbing: bathroom, laundry, ejector","status":"agreed"}"#),
    ("add_task", "Add a schedule task. `after` lists predecessor task ids or names. lead_days = working days to procure before it can start.", r#"{"op":"add_task","name":"Install built-in shelves","trade":"carpentry","duration_days":3,"after":["Wall paint"]}"#),
    ("add_dep", "Add a dependency: task waits for `after` to finish (lag_days may be negative for overlap). Cycles are rejected.", r#"{"op":"add_dep","task":"T-040","after":"T-037","lag_days":0}"#),
    ("remove_dep", "Remove a dependency.", r#"{"op":"remove_dep","task":"T-040","after":"T-037"}"#),
    ("set_task_status", "Set task status (not_started|in_progress|blocked|done) with optional percent/date. Hard predecessors must be done. Syncs linked plan elements (done -> installed, inspection done -> inspected).", r#"{"op":"set_task_status","task":"Demolition and protection","status":"done"}"#),
    ("assign_task", "Assign a task to a party (or null to unassign).", r#"{"op":"assign_task","task":"Framing: walls, soffits, blocking","party":"Keystone Plumbing"}"#),
    ("apply_template", "Fill an empty schedule from a template (see `templates`). with_packages also creates the scope packages with price guidance.", r#"{"op":"apply_template","template":"basement","with_packages":true}"#),
    ("set_plan", "Set plan name, ceiling_height or slab_thickness (inches).", r#"{"op":"set_plan","ceiling_height":96}"#),
    ("add_wall", "Add a wall by centerline endpoints a,b in inches. kind: foundation|partition|furring|plumbing.", r#"{"op":"add_wall","a":[0,144],"b":[150,144],"kind":"partition","name":"Closet wall"}"#),
    ("add_rect_room", "Add a rectangular room (x,y,w,h inches) and optionally its four walls.", r#"{"op":"add_rect_room","name":"Gym","x":0,"y":0,"w":120,"h":120,"walls":true,"habitable":true}"#),
    ("add_room", "Add a room from a polygon of [x,y] points.", r#"{"op":"add_room","name":"Hall","polygon":[[0,0],[100,0],[100,40],[0,40]]}"#),
    ("add_opening", "Add a door/window/egress/cased opening on a wall by id or name; offset (near edge) or center along the wall; inches.", r#"{"op":"add_opening","wall":"W-005","center":40,"width":32,"height":80,"kind":"door"}"#),
    ("add_fixture", "Place a fixture at [x,y]: toilet, sink, vanity, shower, tub, water_heater, furnace, panel, sump, ejector, post, outlet, switch, light, smoke, stairs, sofa, bed, desk, tv, fireplace, washer, dryer, ...", r#"{"op":"add_fixture","kind":"outlet","pos":[100,4]}"#),
    ("add_run", "Add a pipe/wire/duct run as 3D points [x,y,z] inches. kind: wire|supply|drain|vent|duct|gas.", r#"{"op":"add_run","kind":"supply","points":[[10,10,90],[10,100,90]],"diameter":0.75}"#),
    ("add_plan_note", "Add a text note on the 2D plan.", r#"{"op":"add_plan_note","text":"Verify beam depth","pos":[120,60]}"#),
    ("move_element", "Move/rotate a fixture (pos, rot) or reposition a wall (a, b): design intent.", r#"{"op":"move_element","id":"F-005","pos":[66,230]}"#),
    ("set_element_status", "Set plan element status (planned|ordered|in_progress|installed|inspected|issue) for many ids.", r#"{"op":"set_element_status","ids":["W-005","W-006"],"status":"installed"}"#),
    ("record_as_built", "Record what was actually built for an element: measured position/endpoints/size, note, photos. The 2D/3D 'as-built' toggle shows these.", r#"{"op":"record_as_built","id":"F-005","pos":[68.5,231],"note":"Shifted 2.5in east to clear stud","verified_by":"owner"}"#),
    ("add_issue", "Open an issue/punch item, optionally pinned to a plan element (and its 3D position).", r#"{"op":"add_issue","title":"Egress window sill too high","severity":"high","element":"O-001","detail":"Measured 46in","assignee":"Keystone Plumbing"}"#),
    ("resolve_issue", "Resolve an issue.", r#"{"op":"resolve_issue","issue":"ISS-001","note":"Lowered sill"}"#),
    ("add_rfi", "Send a request for information to a party.", r#"{"op":"add_rfi","question":"Can the ejector discharge tie into the existing stack?","to":"Keystone Plumbing","impacts_cost":true}"#),
    ("answer_rfi", "Record an answer to an RFI.", r#"{"op":"answer_rfi","rfi":"RFI-001","answer":"Yes, 3in stack has capacity"}"#),
    ("add_change", "Propose a change order (delta dollars, delta_days).", r#"{"op":"add_change","title":"Add second vanity","party":"Keystone Plumbing","delta":1200,"delta_days":1}"#),
    ("set_change_status", "Approve/reject/complete a change order.", r#"{"op":"set_change_status","change":"CO-001","status":"approved"}"#),
    ("add_risk", "Add a risk (likelihood and impact 1-5).", r#"{"op":"add_risk","title":"Slab break reveals bad drain","likelihood":3,"impact":4,"mitigation":"Camera the line first"}"#),
    ("add_decision", "Record a decision and why.", r#"{"op":"add_decision","title":"Use LVP, not carpet","why":"Moisture tolerance"}"#),
    ("add_payment", "Schedule a payment to a party.", r#"{"op":"add_payment","party":"Keystone Plumbing","label":"Rough-in draw","amount":3000}"#),
    ("mark_paid", "Mark a payment paid; waiver:true if a lien waiver was received.", r#"{"op":"mark_paid","payment":"PAY-001","waiver":true}"#),
    ("add_attachment", "Reference a photo/document stored under a blob key, optionally tied to a plan element or party.", r#"{"op":"add_attachment","name":"rough-in.jpg","key":"photos/rough-in.jpg","element":"F-001"}"#),
    ("update", "Generic merge-patch of any record: collection (parties|packages|quotes|tasks|issues|walls|fixtures|...), id, set {fields}. Null removes a field.", r#"{"op":"update","collection":"parties","id":"P-001","set":{"licensed":true,"insured":true,"rating":4.5}}"#),
    ("remove", "Delete a record by collection and id.", r#"{"op":"remove","collection":"fixtures","id":"F-050"}"#),
];

pub const QUERIES: &[(&str, &str, &str)] = &[
    ("brief", "Start here. One-screen status: schedule, budget, pipeline, risks, and the prioritized next actions an agent should take.", r#"{}"#),
    ("next_actions", "Prioritized list of what needs doing now (follow-ups due, parties to brief, quotes to chase or compare, orders to place, trades to hire, inspections). Each has a suggested op or draft.", r#"{}"#),
    ("parties", "Directory search. Filters: trade, status, kind, q (text).", r#"{"trade":"plumbing"}"#),
    ("party", "Full dossier on one party: contact, interactions, scope understanding per package, quotes, negotiation.", r#"{"party":"Keystone Plumbing"}"#),
    ("packages", "List scope packages with requirement ids, budget and how many parties/quotes each has.", r#"{}"#),
    ("scope_coverage", "Matrix of requirements x parties: what each party understands (confirmed, assumed, mismatch, not discussed).", r#"{"package":"Plumbing: bathroom, laundry, ejector"}"#),
    ("compare_quotes", "Leveled comparison of quotes for a package: totals, gaps, allowances, payment flags, rank and a recommendation.", r#"{"package":"Plumbing: bathroom, laundry, ejector"}"#),
    ("advise_counter", "Negotiation advice for a quote: anchor, target, walk-away, rationale and levers.", r#"{"quote":"Q-001"}"#),
    ("draft", "Draft a message: kind = scope_brief|clarification|request_itemization|counteroffer|followup|decline|award|rfi. strategy (counteroffer) = price|terms|scope|timing; tone = friendly|firm.", r#"{"kind":"counteroffer","quote":"Q-001","strategy":"price","tone":"friendly"}"#),
    ("schedule", "Critical-path schedule with start/end dates, float, order-by dates, who/what each task waits on and conflicts.", r#"{}"#),
    ("what_if", "Simulate delaying a task by N working days (or changing a duration) and see the effect on the finish date and critical path.", r#"{"task":"Framing: walls, soffits, blocking","delay_days":10}"#),
    ("budget", "Budget vs committed vs forecast per package, with change orders and payments.", r#"{}"#),
    ("plan_svg", "Render the 2D plan as SVG. Options: color_by (status|trade|plain), as_built, dims, labels, selected, highlight[].", r#"{"color_by":"status","as_built":false}"#),
    ("scene", "3D mesh per plan element (positions/indices/colors) for the as-built viewer. Options: as_built, color_by.", r#"{"as_built":true,"color_by":"status"}"#),
    ("validate_plan", "Code-sanity findings for the plan (egress, ceiling height, door widths, panel clearance, alarms).", r#"{}"#),
    ("takeoff", "Quantities derived from the plan: floor area, wall lengths, drywall area, doors, windows, fixtures.", r#"{}"#),
    ("element", "Everything about one plan element: status, linked tasks, issues, as-built data, 3D position.", r#"{"id":"F-001"}"#),
    ("report", "Weekly status report as Markdown (progress, next 2 weeks, decisions needed, pipeline, quotes, budget, risks, issues).", r#"{}"#),
    ("search", "Search across parties, packages, tasks, quotes, interactions, issues, RFIs by text.", r#"{"q":"ejector"}"#),
    ("history", "Recent change log with actor (user or agent) per op.", r#"{"limit":20}"#),
    ("trades", "Valid trade keys and labels.", r#"{}"#),
    ("templates", "Available project templates.", r#"{}"#),
    ("get", "Return a whole collection or the whole project (collection: parties|packages|quotes|tasks|issues|rfis|changes|risks|decisions|payments|interactions|negotiations|plan|project).", r#"{"collection":"parties"}"#),
];

pub fn tools_json() -> Value {
    let mut tools = vec![];
    for (name, desc, ex) in OPS {
        let exv: Value = serde_json::from_str(ex).unwrap_or(Value::Null);
        tools.push(json!({"name": name, "kind": "op", "description": desc, "example": exv, "input_schema": schema_from_example(&exv)}));
    }
    for (name, desc, ex) in QUERIES {
        let exv: Value = serde_json::from_str(ex).unwrap_or(Value::Null);
        tools.push(json!({"name": name, "kind": "query", "description": desc, "example": exv, "input_schema": schema_from_example(&exv)}));
    }
    json!({"tools": tools})
}

fn schema_from_example(ex: &Value) -> Value {
    let mut props = serde_json::Map::new();
    if let Value::Object(m) = ex {
        for (k, v) in m {
            if k == "op" { continue; }
            let t = match v { Value::String(_) => "string", Value::Number(_) => "number", Value::Bool(_) => "boolean", Value::Array(_) => "array", Value::Object(_) => "object", Value::Null => "string" };
            props.insert(k.clone(), json!({"type": t}));
        }
    }
    json!({"type": "object", "properties": props, "additionalProperties": true})
}

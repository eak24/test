//! Project templates: trades, scope packages with price guidance, the standard basement-finish
//! task chain (from docs/research/02-trades-and-sequencing.md) and a 700 sq ft sample plan.
use crate::model::*;
use crate::ops::{self, Ctx, Op, OpResult};
use crate::plan::*;
use crate::util::Date;
use serde_json::{json, Value};

pub const TRADES: &[(&str, &str)] = &[
    ("owner", "Owner"),
    ("design", "Architect / designer"),
    ("structural", "Structural engineer"),
    ("permit", "Permit / expediter"),
    ("testing", "Testing (radon, moisture, hazmat)"),
    ("landscaping", "Grading & gutters"),
    ("waterproofing", "Waterproofing & sump"),
    ("radon", "Radon mitigation"),
    ("windows", "Egress window & well"),
    ("concrete", "Concrete & slab"),
    ("demolition", "Demolition"),
    ("framing", "Framing"),
    ("carpentry", "Finish carpentry & trim"),
    ("plumbing", "Plumbing"),
    ("electrical", "Electrical"),
    ("hvac", "HVAC"),
    ("gas", "Gas fitting"),
    ("fireplace", "Fireplace / insert"),
    ("insulation", "Insulation & air sealing"),
    ("drywall", "Drywall"),
    ("paint", "Painting"),
    ("tile", "Tile & bath waterproofing"),
    ("flooring", "Flooring"),
    ("cabinets", "Cabinets & millwork"),
    ("cleaning", "Cleaning"),
    ("inspector", "Inspector / AHJ"),
    ("general", "General contractor"),
    ("supplier", "Material supplier"),
];

pub struct PkgDef {
    pub key: &'static str,
    pub title: &'static str,
    pub trade: &'static str,
    pub low: f64,
    pub high: f64,
    pub reqs: &'static [&'static str],
    pub excl: &'static [&'static str],
}

pub const PACKAGES: &[PkgDef] = &[
    PkgDef { key: "design", title: "Design, drawings and permit set", trade: "design", low: 800.0, high: 4500.0, reqs: &["Measured floor plan and permit-ready drawings", "Egress, ceiling height and stair compliance notes", "Electrical, plumbing and HVAC layout notes", "Finish schedule and selections list", "Respond to permit review comments"], excl: &["Structural engineering", "Permit fees"] },
    PkgDef { key: "structural", title: "Structural letter for egress cut and beam changes", trade: "structural", low: 400.0, high: 1500.0, reqs: &["Site visit and foundation wall assessment", "Stamped lintel / header detail for the egress opening", "Review of any beam or post relocation"], excl: &[] },
    PkgDef { key: "permit", title: "Permits and inspections", trade: "permit", low: 400.0, high: 1800.0, reqs: &["Prepare and submit building permit application", "Electrical, plumbing and mechanical permits as required", "Schedule rough-in, insulation and final inspections", "Track corrections to approval"], excl: &[] },
    PkgDef { key: "moisture", title: "Moisture control: drain tile, sump and exterior water", trade: "waterproofing", low: 0.0, high: 9000.0, reqs: &["Diagnose source of moisture and recommend exterior vs interior fix", "Interior drain tile and sump pit with pump and battery backup (if needed)", "Dedicated outlet and discharge routing for the sump", "Transferable written warranty"], excl: &["Gutter and grading work unless quoted"] },
    PkgDef { key: "radon", title: "Radon test and mitigation rough-in", trade: "radon", low: 300.0, high: 2500.0, reqs: &["Short-term radon test with certified tester", "Sub-slab suction point and vent pipe routed before walls are closed", "Fan installation and post-mitigation test (if level >= 4 pCi/L)"], excl: &[] },
    PkgDef { key: "egress", title: "Egress window, well and structural cut", trade: "windows", low: 3000.0, high: 9000.0, reqs: &["Cut foundation wall and install lintel per engineer's detail", "Supply and install egress window (>= 5.7 sq ft clear opening)", "Window well with drainage to footing and cover/ladder as required", "Permit and structural inspection", "Backfill, grade and restore landscaping"], excl: &["Interior framing and finish around the window"] },
    PkgDef { key: "demo", title: "Demolition, protection and haul-away", trade: "demolition", low: 500.0, high: 2500.0, reqs: &["Remove existing finishes and obstructions as marked", "Protect mechanical equipment and stair", "Dumpster and debris removal", "Slab break and trench for bathroom plumbing"], excl: &["Hazardous material abatement"] },
    PkgDef { key: "framing", title: "Framing: walls, soffits, blocking", trade: "framing", low: 2000.0, high: 5000.0, reqs: &["Frame partition walls per plan on pressure-treated plates", "Frame furring or insulation backing on foundation walls as specified", "Soffits and bulkheads around ducts and pipes", "Door and egress framing, blocking for TV/cabinets/grab bars", "Fire-blocking per code"], excl: &["Doors and trim"] },
    PkgDef { key: "plumbing", title: "Plumbing: bathroom, laundry, ejector", trade: "plumbing", low: 4500.0, high: 20000.0, reqs: &["Underground drain and vent rough-in for bathroom and laundry", "Sewage ejector basin and pump with vent (if below sewer)", "Water supply rough-in (hot and cold) to bath and laundry", "Floor drain and backflow valve as required", "Trim-out: toilet, vanity faucet, shower valve and trim, laundry box", "Pressure/drain test for inspection"], excl: &["Tile and shower waterproofing", "Fixtures supplied by owner (unless stated)"] },
    PkgDef { key: "electrical", title: "Electrical: panel, rough-in, trim-out", trade: "electrical", low: 4000.0, high: 11000.0, reqs: &["Load calculation and panel/subpanel capacity confirmed", "AFCI/GFCI protected branch circuits with outlets per plan", "Recessed lighting and switches per plan", "Interconnected smoke/CO alarms in each sleeping room and on level", "Dedicated circuits: sump, ejector, mini-split/furnace, dehumidifier, laundry", "Low-voltage and TV prewire"], excl: &["Light fixtures supplied by owner unless stated"] },
    PkgDef { key: "hvac", title: "HVAC extension and dehumidification", trade: "hvac", low: 1500.0, high: 8500.0, reqs: &["Manual J load calculation for the new space", "Supply and return air to each room (ducts or mini-split)", "Bathroom exhaust fan vented to outside", "Dehumidifier with condensate drain/pump", "Start-up and air balance"], excl: &[] },
    PkgDef { key: "insulation", title: "Insulation and air sealing", trade: "insulation", low: 2000.0, high: 5500.0, reqs: &["Air seal and insulate rim joists", "Foundation wall insulation (rigid foam or spray foam with thermal barrier)", "Sound insulation in ceiling and bath/bedroom walls as specified"], excl: &[] },
    PkgDef { key: "drywall", title: "Drywall: hang, finish, prime", trade: "drywall", low: 4500.0, high: 8500.0, reqs: &["Hang 1/2\" drywall on walls and ceiling (moisture-resistant at bath)", "Tape, mud and sand to Level 4", "Ceiling access panels for valves and cleanouts", "Prime coat"], excl: &["Final paint"] },
    PkgDef { key: "paint", title: "Painting", trade: "paint", low: 2200.0, high: 6000.0, reqs: &["Ceiling paint", "Two coats on walls, low-VOC", "Trim and door paint", "Touch-up after trim-out"], excl: &[] },
    PkgDef { key: "tile", title: "Bath tile and shower waterproofing", trade: "tile", low: 2000.0, high: 6000.0, reqs: &["Shower pan membrane and 24-hour flood test", "Backer board and tile on shower walls and floor", "Bath floor tile"], excl: &["Plumbing fixtures"] },
    PkgDef { key: "flooring", title: "Subfloor and flooring", trade: "flooring", low: 3500.0, high: 10500.0, reqs: &["Slab moisture test with written result", "Subfloor system (dimpled membrane/OSB or equivalent)", "Flooring install in all rooms except bath tile", "Transitions and floor prep"], excl: &["Base trim"] },
    PkgDef { key: "trim", title: "Doors, trim and hardware", trade: "carpentry", low: 1800.0, high: 7000.0, reqs: &["Prehung interior doors and hardware", "Base, casing and window trim", "Stair and railing work to code"], excl: &["Paint"] },
    PkgDef { key: "cabinets", title: "Vanity, laundry and wet-bar cabinets", trade: "cabinets", low: 0.0, high: 9000.0, reqs: &["Bath vanity and top", "Laundry cabinet/counter", "Wet bar cabinets and top (optional)"], excl: &[] },
    PkgDef { key: "fireplace", title: "Gas fireplace / insert (optional)", trade: "fireplace", low: 0.0, high: 7000.0, reqs: &["Direct-vent gas fireplace or insert supplied and set", "Gas line, vent through wall and permit", "Framing clearances and hearth/trim"], excl: &[] },
    PkgDef { key: "general", title: "General contractor / project manager (optional)", trade: "general", low: 0.0, high: 14000.0, reqs: &["Coordinate all trades and inspections", "Weekly written progress update", "Punch list to completion", "Closeout package: warranties, as-builts, lien waivers"], excl: &[] },
];

/// One row of the standard task chain: (code, name, trade, deps, duration, lead_calendar_days, inspection, package key, plan selector, condition, lead item)
pub type Row = (&'static str, &'static str, &'static str, &'static str, u32, u32, bool, &'static str, &'static str, &'static str, &'static str);

pub const BASEMENT: &[Row] = &[
    ("T01", "Owner scope brief and budget", "owner", "", 2, 0, false, "", "", "", ""),
    ("T02", "Existing-conditions survey and photos", "owner", "T01", 1, 0, false, "", "rooms:all", "", ""),
    ("T03", "Moisture assessment", "waterproofing", "T02", 3, 7, false, "moisture", "walls:foundation", "", ""),
    ("T04", "Radon short-term test", "testing", "T02", 3, 7, false, "radon", "", "", "test kit / tester booking"),
    ("T05", "Asbestos / lead sampling (pre-1980 houses)", "testing", "T02", 1, 7, false, "", "", "", "lab sampling"),
    ("T06", "Utility and sewer line location", "plumbing", "T02", 1, 3, false, "plumbing", "", "bath", ""),
    ("T07", "Design: plan, egress, MEP notes, finish schedule", "design", "T02", 10, 14, false, "design", "rooms:all", "", ""),
    ("T08", "Structural letter for egress cut / beam changes", "structural", "T07", 3, 14, false, "structural", "openings:egress", "egress", "engineer slot"),
    ("T09", "Permit application prepared and submitted", "permit", "T07,T08", 2, 0, false, "permit", "", "", ""),
    ("T10", "Permit review and comments", "inspector", "T09", 10, 14, true, "permit", "", "", "plan review"),
    ("T11", "Order egress window and well", "windows", "T07", 1, 42, false, "egress", "openings:egress", "egress", "egress window + well"),
    ("T12", "Order interior doors and trim package", "supplier", "T07", 1, 14, false, "trim", "openings:door", "", "prehung doors"),
    ("T13", "Order vanity / cabinets", "cabinets", "T07", 1, 35, false, "cabinets", "fixtures:kind=vanity", "bath", "cabinets"),
    ("T14", "Order fireplace / gas insert", "fireplace", "T07", 1, 28, false, "fireplace", "fixtures:kind=fireplace", "fireplace", "gas insert"),
    ("T15", "Order plumbing fixtures and lighting", "supplier", "T07", 1, 14, false, "plumbing", "fixtures:kind=toilet,shower,vanity,sink", "bath", "fixtures"),
    ("T16", "Exterior grading and downspouts", "landscaping", "T03", 2, 7, false, "moisture", "", "", ""),
    ("T17", "Interior drain tile, sump pit and pump", "waterproofing", "T10,T03", 4, 14, false, "moisture", "fixtures:kind=sump", "", "sump pump + backup"),
    ("T18", "Radon sub-slab rough-in and vent pipe", "radon", "T04,T10", 1, 7, false, "radon", "fixtures:kind=radon", "", "radon fan + pipe"),
    ("T19", "Egress cut, lintel, well and window install", "windows", "T10,T11,T08", 3, 0, true, "egress", "openings:egress", "egress", ""),
    ("T20", "Demolition and protection", "demolition", "T10", 2, 0, false, "demo", "", "", "dumpster"),
    ("T21", "Slab break and trench for bath / ejector", "demolition", "T10,T06,T20", 2, 0, false, "demo", "fixtures:kind=ejector,drain", "bath", ""),
    ("T22", "Underground plumbing and ejector basin", "plumbing", "T21", 3, 0, true, "plumbing", "fixtures:kind=ejector,drain", "bath", ""),
    ("T23", "Concrete patch of trenches", "concrete", "T22", 1, 0, false, "demo", "", "bath", ""),
    ("T24", "Framing: walls, soffits, blocking", "framing", "T17,T18,T19,T20", 5, 0, true, "framing", "walls:framed", "", "framing lumber"),
    ("T25", "Electrical rough-in and panel / subpanel", "electrical", "T24", 4, 0, true, "electrical", "fixtures:trade=electrical;runs:trade=electrical", "", ""),
    ("T26", "Plumbing rough-in above slab", "plumbing", "T24,T23", 3, 0, true, "plumbing", "runs:trade=plumbing", "bath", ""),
    ("T27", "HVAC rough-in and bath exhaust", "hvac", "T24", 3, 0, true, "hvac", "runs:trade=hvac;fixtures:kind=furnace", "", ""),
    ("T28", "Gas line and fireplace rough-in", "gas", "T24,T14", 2, 0, true, "fireplace", "fixtures:kind=fireplace", "fireplace", ""),
    ("T29", "Low-voltage and AV prewire", "electrical", "T24", 1, 0, false, "electrical", "", "", ""),
    ("T30", "Fire-blocking and rim-joist air sealing", "insulation", "T25,T26,T27,T28", 2, 0, false, "insulation", "", "", ""),
    ("T31", "Insulation", "insulation", "T30", 2, 0, true, "insulation", "walls:foundation", "", "insulation"),
    ("T32", "Drywall hang", "drywall", "T31", 3, 0, false, "drywall", "walls:framed", "", "drywall sheets"),
    ("T33", "Drywall tape, mud, sand", "drywall", "T32", 6, 0, false, "drywall", "walls:framed", "", ""),
    ("T34", "Prime and ceiling paint", "paint", "T33", 2, 0, false, "paint", "rooms:all", "", ""),
    ("T35", "Subfloor system and moisture test", "flooring", "T34", 1, 7, false, "flooring", "rooms:all", "", "subfloor panels"),
    ("T36", "Tile and bath waterproofing", "tile", "T34", 4, 0, false, "tile", "fixtures:kind=shower", "bath", "tile"),
    ("T37", "Wall paint", "paint", "T34", 2, 0, false, "paint", "walls:framed", "", ""),
    ("T38", "Flooring install", "flooring", "T35,T36,T37", 3, 14, false, "flooring", "rooms:all", "", "flooring"),
    ("T39", "Interior doors, trim and base", "carpentry", "T12,T37", 4, 0, false, "trim", "openings:door", "", ""),
    ("T40", "Vanity / cabinets install", "cabinets", "T13,T37", 2, 0, false, "cabinets", "fixtures:kind=vanity", "bath", ""),
    ("T41", "Stairs / railing work", "carpentry", "T37", 2, 0, false, "trim", "fixtures:kind=stairs", "", ""),
    ("T42", "Electrical trim-out (devices, lights, alarms)", "electrical", "T37,T39", 2, 0, false, "electrical", "fixtures:kind=outlet,switch,light,smoke", "", ""),
    ("T43", "Plumbing trim-out and fixture set", "plumbing", "T36,T40,T15", 2, 0, false, "plumbing", "fixtures:kind=toilet,shower,vanity,sink", "bath", ""),
    ("T44", "HVAC trim-out, balance, dehumidifier", "hvac", "T37", 1, 0, false, "hvac", "fixtures:kind=furnace", "", ""),
    ("T45", "Fireplace set and trim", "fireplace", "T14,T37", 2, 0, false, "fireplace", "fixtures:kind=fireplace", "fireplace", ""),
    ("T46", "Paint touch-up and caulk", "paint", "T39,T40", 1, 0, false, "paint", "", "", ""),
    ("T47", "Radon fan and post-test", "radon", "T18,T46", 1, 7, false, "radon", "fixtures:kind=radon", "", ""),
    ("T48", "Final cleaning", "cleaning", "T46", 1, 0, false, "", "", "", ""),
    ("T49", "Final inspections", "inspector", "T42,T43,T44,T45,T48", 1, 5, true, "permit", "", "", ""),
    ("T50", "Punch list walk and corrections", "general", "T49", 3, 0, false, "general", "", "", ""),
    ("T51", "Closeout: warranties, as-builts, waivers, final payment", "general", "T50", 2, 0, false, "general", "", "", ""),
];

pub fn template_names() -> Vec<(&'static str, &'static str)> {
    vec![("basement", "Basement finish (51 tasks, 20 scope packages, from the research report)"), ("basement-700-plan", "Sample 700 sq ft basement plan only (no tasks)")]
}

fn cond_ok(p: &Project, cond: &str) -> bool {
    match cond {
        "" => true,
        "fireplace" => p.plan.fixtures.iter().any(|f| f.kind == "fireplace"),
        "egress" => p.plan.openings.iter().any(|o| o.kind == OpeningKind::Egress),
        "bath" => p.plan.fixtures.iter().any(|f| matches!(f.kind.as_str(), "toilet" | "shower" | "tub")),
        _ => true,
    }
}

/// Resolve a plan selector like "walls:framed" or "fixtures:kind=toilet,sink;runs:trade=plumbing".
pub fn select(p: &Project, sel: &str) -> Vec<String> {
    let mut out = vec![];
    for part in sel.split(';').filter(|s| !s.is_empty()) {
        let (what, filt) = part.split_once(':').unwrap_or((part, "all"));
        match what {
            "walls" => {
                for w in &p.plan.walls {
                    let ok = match filt {
                        "framed" => w.kind != WallKind::Foundation,
                        "foundation" => w.kind == WallKind::Foundation,
                        _ => true,
                    };
                    if ok { out.push(w.id.clone()); }
                }
            }
            "openings" => {
                for o in &p.plan.openings {
                    let ok = match filt {
                        "egress" => o.kind == OpeningKind::Egress,
                        "door" => o.kind == OpeningKind::Door,
                        "window" => matches!(o.kind, OpeningKind::Window | OpeningKind::Egress),
                        _ => true,
                    };
                    if ok { out.push(o.id.clone()); }
                }
            }
            "rooms" => out.extend(p.plan.rooms.iter().map(|r| r.id.clone())),
            "fixtures" => {
                let (k, v) = filt.split_once('=').unwrap_or(("", ""));
                let vals: Vec<&str> = v.split(',').collect();
                for f in &p.plan.fixtures {
                    let ok = match k { "kind" => vals.contains(&f.kind.as_str()), "trade" => vals.contains(&f.meta.trade.as_str()), _ => true };
                    if ok { out.push(f.id.clone()); }
                }
            }
            "runs" => {
                let (k, v) = filt.split_once('=').unwrap_or(("", ""));
                for r in &p.plan.runs {
                    let ok = match k { "trade" => r.meta.trade == v, _ => true };
                    if ok { out.push(r.id.clone()); }
                }
            }
            _ => {}
        }
    }
    out.sort();
    out.dedup();
    out
}

pub fn apply(p: &mut Project, name: &str, with_packages: bool) -> Result<OpResult, String> {
    if name == "basement-700-plan" {
        let ctx = Ctx::default();
        let n = p.plan.walls.len();
        if n > 0 || !p.plan.rooms.is_empty() { return Err("plan is not empty; this template only fills an empty plan".into()); }
        for op in basement_plan_ops() {
            ops::apply_one(p, &op, &ctx)?;
        }
        return Ok(OpResult { ok: true, summary: format!("Sample basement plan loaded: {:.0} sq ft", p.plan.floor_area_sqft()), id: None, data: json!({}) });
    }
    if name != "basement" {
        return Err(format!("unknown template '{name}'. Available: basement, basement-700-plan"));
    }
    if !p.tasks.is_empty() { return Err("project already has tasks; templates only apply to an empty schedule".into()); }
    // packages
    let mut pkg_ids: std::collections::BTreeMap<&str, String> = Default::default();
    if with_packages || p.packages.is_empty() {
        let ctx = Ctx::default();
        for d in PACKAGES {
            if !cond_ok(p, match d.key { "fireplace" => "fireplace", "egress" | "structural" => "egress", "cabinets" | "tile" => "bath", _ => "" }) && p.plan.walls.len() > 0 { continue; }
            let r = ops::apply_one(p, &Op::AddPackage { title: d.title.into(), trade: d.trade.into(), description: String::new(), requirements: d.reqs.iter().map(|s| s.to_string()).collect(), exclusions: d.excl.iter().map(|s| s.to_string()).collect(), notes: String::new(), budget_low: Some(d.low), budget_high: Some(d.high) }, &ctx)?;
            pkg_ids.insert(d.key, r.id.unwrap());
        }
    }
    // existing packages by title match
    for d in PACKAGES {
        if !pkg_ids.contains_key(d.key) {
            if let Some(x) = p.packages.iter().find(|x| x.title == d.title) { pkg_ids.insert(d.key, x.id.clone()); }
        }
    }
    // resolve dropped tasks' deps
    let kept: Vec<&Row> = BASEMENT.iter().filter(|r| cond_ok(p, r.9)).collect();
    let kept_codes: Vec<&str> = kept.iter().map(|r| r.0).collect();
    fn resolve_deps(code: &str, kept_codes: &[&str]) -> Vec<String> {
        let row = BASEMENT.iter().find(|r| r.0 == code).unwrap();
        let mut out = vec![];
        for d in row.3.split(',').filter(|s| !s.is_empty()) {
            if kept_codes.contains(&d) { out.push(d.to_string()); } else { out.extend(resolve_deps(d, kept_codes)); }
        }
        out
    }
    let mut code_to_id: std::collections::BTreeMap<String, String> = Default::default();
    for r in &kept {
        let id = p.next_id("T");
        code_to_id.insert(r.0.to_string(), id);
    }
    let today_wd = |cal: u32| ((cal as f64) * 5.0 / 7.0).ceil() as u32;
    for r in &kept {
        let mut deps: Vec<Dep> = vec![];
        for d in resolve_deps(r.0, &kept_codes) {
            let did = code_to_id[&d].clone();
            if !deps.iter().any(|x| x.task_id == did) { deps.push(Dep { task_id: did, lag_days: 0, hard: true }); }
        }
        let refs = select(p, r.8);
        p.tasks.push(Task {
            id: code_to_id[r.0].clone(),
            name: r.1.to_string(),
            trade: r.2.to_string(),
            package_id: pkg_ids.get(r.7).cloned(),
            party_id: None,
            duration_days: if r.1.starts_with("Order") { today_wd(r.5).max(1) } else { r.4 },
            lead_days: if r.1.starts_with("Order") { 0 } else { today_wd(r.5) },
            order: r.1.starts_with("Order"),
            lead_item: r.10.to_string(),
            deps,
            status: TaskStatus::NotStarted,
            percent: 0,
            actual_start: None,
            actual_end: None,
            not_before: None,
            inspection: r.6,
            plan_refs: refs,
            notes: String::new(),
        });
    }
    crate::schedule::compute(p)?;
    Ok(OpResult { ok: true, summary: format!("Template '{name}' applied: {} tasks, {} packages", kept.len(), pkg_ids.len()), id: None, data: json!({"tasks": kept.len(), "packages": pkg_ids.len()}) })
}

/// A plausible 700 sq ft basement: bedroom/office with egress, laundry, full bath, rec room,
/// mechanical room with panel/furnace/water heater/sump. Inches; x right, y down.
pub fn basement_plan_ops() -> Vec<Op> {
    let mut v: Vec<Value> = vec![];
    let w = |a: [f64; 2], b: [f64; 2], kind: &str, name: &str| json!({"op":"add_wall","a":a,"b":b,"kind":kind,"name":name});
    v.push(json!({"op":"set_plan","name":"Basement","ceiling_height":96.0,"slab_thickness":4.0}));
    // foundation (existing)
    v.push(w([-5.0, -5.0], [341.0, -5.0], "foundation", "North foundation"));
    v.push(w([341.0, -5.0], [341.0, 305.0], "foundation", "East foundation"));
    v.push(w([341.0, 305.0], [-5.0, 305.0], "foundation", "South foundation"));
    v.push(w([-5.0, 305.0], [-5.0, -5.0], "foundation", "West foundation"));
    // rooms
    v.push(json!({"op":"add_rect_room","name":"Bedroom / Office","x":0.0,"y":0.0,"w":150.0,"h":144.0,"habitable":true,"sleeping":true,"floor":"LVP"}));
    v.push(json!({"op":"add_rect_room","name":"Laundry","x":0.0,"y":144.0,"w":90.0,"h":66.0,"floor":"LVP"}));
    v.push(json!({"op":"add_rect_room","name":"Bath","x":0.0,"y":210.0,"w":90.0,"h":90.0,"floor":"Tile"}));
    v.push(json!({"op":"add_rect_room","name":"Mechanical","x":240.0,"y":180.0,"w":96.0,"h":120.0,"floor":"Sealed concrete"}));
    v.push(json!({"op":"add_room","name":"Rec Room","polygon":[[150.0,0.0],[336.0,0.0],[336.0,180.0],[240.0,180.0],[240.0,300.0],[90.0,300.0],[90.0,144.0],[150.0,144.0]],"habitable":true,"floor":"LVP"}));
    // partitions (W-005 onwards)
    v.push(w([150.0, 0.0], [150.0, 144.0], "partition", "Bedroom east")); // W-005
    v.push(w([0.0, 144.0], [150.0, 144.0], "partition", "Bedroom south")); // W-006
    v.push(w([90.0, 144.0], [90.0, 300.0], "plumbing", "Laundry/bath east wet wall")); // W-007
    v.push(w([0.0, 210.0], [90.0, 210.0], "plumbing", "Laundry/bath divider")); // W-008
    v.push(w([240.0, 180.0], [240.0, 300.0], "partition", "Mechanical west")); // W-009
    v.push(w([240.0, 180.0], [336.0, 180.0], "partition", "Mechanical north")); // W-010
    // openings
    v.push(json!({"op":"add_opening","wall":"W-001","center":75.0,"width":44.0,"height":36.0,"sill":40.0,"kind":"egress","name":"Egress window"}));
    v.push(json!({"op":"add_opening","wall":"W-005","offset":56.0,"width":32.0,"height":80.0,"kind":"door","name":"Bedroom door"}));
    v.push(json!({"op":"add_opening","wall":"W-007","offset":16.0,"width":30.0,"height":80.0,"kind":"door","name":"Laundry door","swing_left":true}));
    v.push(json!({"op":"add_opening","wall":"W-007","offset":86.0,"width":30.0,"height":80.0,"kind":"door","name":"Bath door"}));
    v.push(json!({"op":"add_opening","wall":"W-009","offset":14.0,"width":36.0,"height":80.0,"kind":"door","name":"Mechanical door"}));
    v.push(json!({"op":"add_opening","wall":"W-003","center":170.0,"width":36.0,"height":24.0,"sill":60.0,"kind":"window","name":"South window"}));
    // fixtures: bath
    for (kind, pos, rot, name) in [("toilet", [60.0, 286.0], 180.0, "Toilet"), ("vanity", [11.0, 262.0], 90.0, "Vanity"), ("shower", [70.0, 232.0], 0.0, "Shower"), ("ejector", [30.0, 282.0], 0.0, "Ejector basin")] {
        v.push(json!({"op":"add_fixture","kind":kind,"pos":pos,"rot":rot,"name":name}));
    }
    v.push(json!({"op":"add_fixture","kind":"washer","pos":[22.0,176.0],"name":"Washer","trade":"plumbing"}));
    v.push(json!({"op":"add_fixture","kind":"dryer","pos":[58.0,176.0],"name":"Dryer","trade":"electrical"}));
    // mechanical
    v.push(json!({"op":"add_fixture","kind":"furnace","pos":[270.0,262.0],"name":"Furnace"}));
    v.push(json!({"op":"add_fixture","kind":"water_heater","pos":[318.0,200.0],"name":"Water heater"}));
    v.push(json!({"op":"add_fixture","kind":"panel","pos":[334.0,246.0],"rot":90.0,"name":"Panel"}));
    v.push(json!({"op":"add_fixture","kind":"sump","pos":[312.0,284.0],"name":"Sump"}));
    v.push(json!({"op":"add_fixture","kind":"drain","pos":[296.0,292.0],"name":"Main stack"}));
    v.push(json!({"op":"add_fixture","kind":"radon","pos":[334.0,150.0],"name":"Radon vent"}));
    // living
    v.push(json!({"op":"add_fixture","kind":"stairs","pos":[316.0,60.0],"name":"Stairs"}));
    v.push(json!({"op":"add_fixture","kind":"tv","pos":[200.0,6.0],"name":"TV"}));
    v.push(json!({"op":"add_fixture","kind":"sofa","pos":[200.0,100.0],"rot":180.0,"name":"Sofa"}));
    v.push(json!({"op":"add_fixture","kind":"bed","pos":[40.0,100.0],"rot":180.0,"name":"Bed"}));
    v.push(json!({"op":"add_fixture","kind":"desk","pos":[120.0,18.0],"name":"Desk"}));
    // lights, outlets, alarms
    for (i, pos) in [[200.0, 40.0], [200.0, 100.0], [260.0, 40.0], [260.0, 120.0], [150.0, 220.0], [200.0, 260.0], [50.0, 40.0], [100.0, 90.0], [45.0, 178.0], [45.0, 255.0], [290.0, 230.0]].iter().enumerate() {
        v.push(json!({"op":"add_fixture","kind":"light","pos":pos,"name":format!("L{}", i + 1)}));
    }
    for pos in [[200.0, 4.0], [260.0, 4.0], [334.0, 100.0], [100.0, 140.0], [4.0, 60.0], [4.0, 110.0], [86.0, 176.0], [240.0, 296.0]] {
        v.push(json!({"op":"add_fixture","kind":"outlet","pos":pos}));
    }
    v.push(json!({"op":"add_fixture","kind":"switch","pos":[148.0,98.0]}));
    v.push(json!({"op":"add_fixture","kind":"switch","pos":[92.0,160.0]}));
    for pos in [[75.0, 72.0], [230.0, 90.0], [290.0, 240.0]] {
        v.push(json!({"op":"add_fixture","kind":"smoke","pos":pos}));
    }
    // runs
    v.push(json!({"op":"add_run","kind":"drain","name":"Ejector discharge","points":[[30.0,282.0,0.0],[30.0,282.0,92.0],[120.0,282.0,92.0],[296.0,282.0,92.0],[296.0,292.0,92.0],[296.0,292.0,-3.0]],"diameter":2.0}));
    v.push(json!({"op":"add_run","kind":"supply","name":"Hot water to bath","points":[[318.0,200.0,50.0],[318.0,200.0,90.0],[100.0,200.0,90.0],[80.0,230.0,90.0],[70.0,232.0,60.0]],"diameter":0.75}));
    v.push(json!({"op":"add_run","kind":"vent","name":"Bath vent","points":[[60.0,286.0,30.0],[60.0,286.0,94.0],[60.0,200.0,94.0]],"diameter":2.0}));
    v.push(json!({"op":"add_run","kind":"wire","name":"Rec room lighting circuit","points":[[334.0,246.0,80.0],[330.0,150.0,92.0],[200.0,150.0,92.0],[200.0,40.0,92.0]],"diameter":0.5}));
    v.push(json!({"op":"add_run","kind":"duct","name":"Supply trunk","points":[[270.0,262.0,60.0],[270.0,230.0,86.0],[180.0,230.0,86.0],[120.0,230.0,86.0]],"diameter":8.0}));
    v.push(json!({"op":"add_run","kind":"duct","name":"Bedroom branch","points":[[120.0,230.0,86.0],[120.0,100.0,86.0]],"diameter":6.0}));
    v.into_iter().map(|j| serde_json::from_value(j).expect("template op")).collect()
}

/// Build a fresh project from a template name ("basement" = plan + packages + tasks).
pub fn new_project(id: &str, name: &str, template: &str, today: Date) -> Result<Project, String> {
    let mut p = Project::new(id, name, today);
    let ctx = Ctx { actor: "system".into(), at: String::new(), today: Some(today) };
    match template {
        "" | "empty" => {}
        "basement" | "basement-700" => {
            p.budget_cents = 8_000_000;
            p.start_date = today.next_workday_on_or_after();
            let mut ops: Vec<Op> = vec![Op::SetProject { name: None, address: None, owner: None, description: Some("700 sq ft basement finish: bedroom/office with egress, laundry, full bath, rec room, mechanical.".into()), start_date: None, target_end: None, today: None, budget: Some(80_000.0), contingency_pct: Some(10.0) }];
            ops.extend(basement_plan_ops());
            ops.push(Op::ApplyTemplate { template: "basement".into(), with_packages: true });
            let r = ops::apply_batch(&mut p, &ops, &ctx);
            if !r.ok { return Err(r.error.unwrap_or_default()); }
            link_plan_to_tasks(&mut p);
            p.history.clear();
            p.rev = 0;
        }
        other => return Err(format!("unknown template '{other}'. Available: empty, basement")),
    }
    Ok(p)
}

/// Set each plan element's trade-linked task so status sync works both ways.
pub fn link_plan_to_tasks(p: &mut Project) {
    let tasks = p.tasks.clone();
    // the *install* task (first non-order, non-inspection task that references the element) owns it
    for t in tasks.iter().filter(|t| !t.inspection && !t.name.starts_with("Order") && !t.name.contains("trim-out") && !t.name.contains("Existing") ) {
        for r in &t.plan_refs {
            if let Some(m) = p.plan.meta_mut(r) {
                if m.task_id.is_none() && m.status == ElStatus::Planned { m.task_id = Some(t.id.clone()); }
            }
        }
    }
}

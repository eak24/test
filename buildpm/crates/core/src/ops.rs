//! The single write API. Every user action in the UI, every CLI command and every MCP tool
//! call is an `Op` applied through `apply_batch`. Ops are atomic per batch, validated, take
//! human-friendly references (an id OR a name) and return what changed.
use crate::model::*;
use crate::plan::*;
use crate::templates;
use crate::util::{dollars, money, norm, Date};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct Ctx {
    /// "user", "agent:claude", ...
    pub actor: String,
    /// ISO timestamp, supplied by the caller (no clock in WASM).
    pub at: String,
    /// Override "today".
    pub today: Option<Date>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OpResult {
    pub ok: bool,
    pub summary: String,
    pub id: Option<String>,
    pub data: Value,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BatchResult {
    pub ok: bool,
    pub rev: u64,
    pub results: Vec<OpResult>,
    /// Index of the failing op and the message, if any (the whole batch is rolled back).
    pub error: Option<String>,
    pub failed_index: Option<usize>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct LineIn {
    pub desc: String,
    #[serde(default)]
    pub qty: Option<f64>,
    #[serde(default)]
    pub unit: String,
    /// Dollars.
    #[serde(default)]
    pub unit_price: Option<f64>,
    /// Dollars.
    #[serde(default)]
    pub total: Option<f64>,
    /// Requirement ids this line covers.
    #[serde(default)]
    pub requirements: Vec<String>,
    #[serde(default)]
    pub allowance: bool,
    #[serde(default)]
    pub optional: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct UItem {
    /// Requirement id (R-001 style) or its text.
    pub requirement: String,
    pub grasp: Grasp,
    #[serde(default)]
    pub their_version: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Op {
    SetProject {
        #[serde(default)] name: Option<String>,
        #[serde(default)] address: Option<String>,
        #[serde(default)] owner: Option<String>,
        #[serde(default)] description: Option<String>,
        #[serde(default)] start_date: Option<Date>,
        #[serde(default)] target_end: Option<Date>,
        #[serde(default)] today: Option<Date>,
        /// Dollars.
        #[serde(default)] budget: Option<f64>,
        #[serde(default)] contingency_pct: Option<f64>,
    },
    AddParty {
        name: String,
        #[serde(default)] company: String,
        #[serde(default)] kind: PartyKind,
        #[serde(default)] trades: Vec<String>,
        #[serde(default)] phone: String,
        #[serde(default)] email: String,
        #[serde(default)] website: String,
        #[serde(default)] status: PartyStatus,
        #[serde(default)] licensed: Option<bool>,
        #[serde(default)] insured: Option<bool>,
        #[serde(default)] rating: Option<f32>,
        #[serde(default)] source: String,
        #[serde(default)] notes: String,
        #[serde(default)] available_from: Option<Date>,
    },
    LogInteraction {
        party: String,
        summary: String,
        #[serde(default)] date: Option<Date>,
        #[serde(default)] channel: Channel,
        #[serde(default)] package: Option<String>,
        #[serde(default)] follow_up_on: Option<Date>,
        #[serde(default)] action_items: Vec<String>,
    },
    CompleteFollowUp { interaction: String },
    AddPackage {
        title: String,
        trade: String,
        #[serde(default)] description: String,
        /// Requirement texts, in order.
        #[serde(default)] requirements: Vec<String>,
        #[serde(default)] exclusions: Vec<String>,
        #[serde(default)] notes: String,
        /// Dollars.
        #[serde(default)] budget_low: Option<f64>,
        #[serde(default)] budget_high: Option<f64>,
    },
    AddRequirement {
        package: String,
        text: String,
        #[serde(default)] plan_refs: Vec<String>,
    },
    RemoveRequirement { package: String, requirement: String },
    /// Record what a party understands about (some of) a package's requirements.
    RecordUnderstanding {
        party: String,
        package: String,
        #[serde(default)] items: Vec<UItem>,
        #[serde(default)] extra_assumptions: Vec<String>,
        /// Mark that the party was briefed on the current package version.
        #[serde(default)] briefed: bool,
    },
    AddQuote {
        party: String,
        package: String,
        #[serde(default)] date: Option<Date>,
        #[serde(default)] valid_until: Option<Date>,
        #[serde(default)] kind: QuoteKind,
        #[serde(default)] lines: Vec<LineIn>,
        /// Dollars; used when there are no lines.
        #[serde(default)] lump_sum: Option<f64>,
        #[serde(default)] inclusions: Vec<String>,
        #[serde(default)] exclusions: Vec<String>,
        #[serde(default)] milestones: Vec<Milestone>,
        #[serde(default)] duration_days: Option<u32>,
        #[serde(default)] lead_days: Option<u32>,
        #[serde(default)] warranty_months: Option<u32>,
        #[serde(default)] permit_included: Option<bool>,
        #[serde(default)] revision_of: Option<String>,
        #[serde(default)] notes: String,
    },
    SetQuoteStatus { quote: String, status: QuoteStatus },
    /// Accept a quote: rejects competing quotes, hires the party, creates payments and assigns tasks.
    AcceptQuote { quote: String },
    StartNegotiation {
        party: String,
        package: String,
        /// Dollars.
        #[serde(default)] target: Option<f64>,
        #[serde(default)] walk_away: Option<f64>,
        #[serde(default)] notes: String,
    },
    LogRound {
        party: String,
        package: String,
        from: Side,
        #[serde(default)] amount: Option<f64>,
        #[serde(default)] terms: String,
        #[serde(default)] message: String,
        #[serde(default)] date: Option<Date>,
        #[serde(default)] quote: Option<String>,
    },
    SetNegotiationStatus { party: String, package: String, status: NegStatus },
    AddTask {
        name: String,
        #[serde(default)] trade: String,
        #[serde(default)] package: Option<String>,
        #[serde(default)] party: Option<String>,
        #[serde(default)] duration_days: Option<u32>,
        #[serde(default)] lead_days: u32,
        #[serde(default)] lead_item: String,
        /// Predecessor task ids or names.
        #[serde(default)] after: Vec<String>,
        #[serde(default)] inspection: bool,
        #[serde(default)] plan_refs: Vec<String>,
        #[serde(default)] not_before: Option<Date>,
        #[serde(default)] notes: String,
    },
    AddDep { task: String, after: String, #[serde(default)] lag_days: i32, #[serde(default = "tru")] hard: bool },
    RemoveDep { task: String, after: String },
    SetTaskStatus {
        task: String,
        status: TaskStatus,
        #[serde(default)] percent: Option<u8>,
        #[serde(default)] date: Option<Date>,
    },
    AssignTask { task: String, party: Option<String> },
    /// Add the standard task chain for a project type (see query `templates`).
    ApplyTemplate { template: String, #[serde(default)] with_packages: bool },
    // ---- plan ----
    SetPlan {
        #[serde(default)] name: Option<String>,
        #[serde(default)] ceiling_height: Option<f64>,
        #[serde(default)] slab_thickness: Option<f64>,
    },
    AddWall {
        a: P2, b: P2,
        #[serde(default)] thickness: Option<f64>,
        #[serde(default)] kind: Option<WallKind>,
        #[serde(default)] name: String,
        #[serde(default)] height: f64,
        #[serde(default)] trade: Option<String>,
        #[serde(default)] status: Option<ElStatus>,
    },
    /// Room polygon from a rectangle, optionally with four walls around it.
    AddRectRoom {
        name: String, x: f64, y: f64, w: f64, h: f64,
        #[serde(default)] walls: bool,
        #[serde(default)] wall_kind: Option<WallKind>,
        #[serde(default)] habitable: bool,
        #[serde(default)] sleeping: bool,
        #[serde(default)] floor: String,
    },
    AddRoom {
        name: String, polygon: Vec<P2>,
        #[serde(default)] habitable: bool,
        #[serde(default)] sleeping: bool,
        #[serde(default)] floor: String,
    },
    AddOpening {
        wall: String,
        /// Distance from wall start to the opening's near edge, inches. Or give `center`.
        #[serde(default)] offset: Option<f64>,
        #[serde(default)] center: Option<f64>,
        width: f64,
        height: f64,
        #[serde(default)] sill: Option<f64>,
        #[serde(default)] kind: OpeningKind,
        #[serde(default)] swing_left: bool,
        #[serde(default)] name: String,
        #[serde(default)] trade: Option<String>,
    },
    AddFixture {
        kind: String,
        pos: P2,
        #[serde(default)] name: String,
        #[serde(default)] rot: f64,
        #[serde(default)] z: f64,
        #[serde(default)] size: Option<[f64; 3]>,
        #[serde(default)] trade: Option<String>,
        #[serde(default)] status: Option<ElStatus>,
    },
    AddRun {
        kind: RunKind,
        points: Vec<[f64; 3]>,
        #[serde(default)] name: String,
        #[serde(default)] diameter: f64,
        #[serde(default)] trade: Option<String>,
    },
    AddPlanNote { text: String, pos: P2 },
    /// Move/rotate/resize a fixture, or move a wall's endpoints (design intent, not as-built).
    MoveElement {
        id: String,
        #[serde(default)] pos: Option<P2>,
        #[serde(default)] a: Option<P2>,
        #[serde(default)] b: Option<P2>,
        #[serde(default)] rot: Option<f64>,
    },
    SetElementStatus { ids: Vec<String>, status: ElStatus },
    /// Record what was actually built (survey/measure/photo). Drives the as-built toggle.
    RecordAsBuilt {
        id: String,
        #[serde(default)] pos: Option<P2>,
        #[serde(default)] a: Option<P2>,
        #[serde(default)] b: Option<P2>,
        #[serde(default)] size: Option<[f64; 3]>,
        #[serde(default)] note: String,
        #[serde(default)] photos: Vec<String>,
        #[serde(default)] verified_by: String,
        #[serde(default)] date: Option<Date>,
    },
    // ---- tracking ----
    AddIssue {
        title: String,
        #[serde(default)] detail: String,
        #[serde(default)] severity: Severity,
        #[serde(default)] assignee: Option<String>,
        #[serde(default)] element: Option<String>,
        #[serde(default)] pos: Option<[f64; 3]>,
        #[serde(default)] due: Option<Date>,
    },
    ResolveIssue { issue: String, #[serde(default)] note: String },
    AddRfi {
        question: String,
        to: String,
        #[serde(default)] due: Option<Date>,
        #[serde(default)] package: Option<String>,
        #[serde(default)] impacts_cost: bool,
        #[serde(default)] impacts_schedule: bool,
    },
    AnswerRfi { rfi: String, answer: String },
    AddChange {
        title: String,
        party: String,
        /// Dollars (may be negative).
        delta: f64,
        #[serde(default)] delta_days: i32,
        #[serde(default)] package: Option<String>,
        #[serde(default)] reason: String,
    },
    SetChangeStatus { change: String, status: ChangeStatus },
    AddRisk {
        title: String,
        #[serde(default)] likelihood: u8,
        #[serde(default)] impact: u8,
        #[serde(default)] mitigation: String,
        #[serde(default)] owner: String,
        #[serde(default)] trade: String,
    },
    AddDecision { title: String, #[serde(default)] why: String },
    AddPayment {
        party: String,
        label: String,
        amount: f64,
        #[serde(default)] package: Option<String>,
        #[serde(default)] due: Option<Date>,
    },
    MarkPaid { payment: String, #[serde(default)] date: Option<Date>, #[serde(default)] waiver: bool },
    AddAttachment {
        name: String,
        key: String,
        #[serde(default)] mime: String,
        #[serde(default)] element: Option<String>,
        #[serde(default)] party: Option<String>,
        #[serde(default)] note: String,
    },
    /// Generic JSON merge-patch of one record. `collection` is e.g. "parties", "tasks", "quotes".
    Update { collection: String, id: String, set: Value },
    /// Generic delete of one record.
    Remove { collection: String, id: String },
}

fn tru() -> bool { true }

type R<T> = Result<T, String>;

fn ok(summary: impl Into<String>, id: Option<String>, data: Value) -> R<OpResult> {
    Ok(OpResult { ok: true, summary: summary.into(), id, data })
}

// ---------- reference resolution ----------

fn resolve<'a, T>(items: &'a [T], key: &str, what: &str, id: impl Fn(&T) -> &str, names: impl Fn(&T) -> Vec<String>) -> R<&'a T> {
    let k = key.trim();
    if let Some(x) = items.iter().find(|x| id(x).eq_ignore_ascii_case(k)) {
        return Ok(x);
    }
    let nk = norm(k);
    let exact: Vec<&T> = items.iter().filter(|x| names(x).iter().any(|n| norm(n) == nk)).collect();
    if exact.len() == 1 {
        return Ok(exact[0]);
    }
    let part: Vec<&T> = items.iter().filter(|x| names(x).iter().any(|n| !nk.is_empty() && norm(n).contains(&nk))).collect();
    if part.len() == 1 {
        return Ok(part[0]);
    }
    let cands: Vec<String> = if exact.len() > 1 { exact.iter().map(|x| id(x).to_string()).collect() } else if part.len() > 1 { part.iter().map(|x| id(x).to_string()).collect() } else { vec![] };
    if !cands.is_empty() {
        return Err(format!("{what} '{k}' is ambiguous: matches {}. Use an id.", cands.join(", ")));
    }
    let all: Vec<String> = items.iter().take(12).map(|x| format!("{} ({})", id(x), names(x).first().cloned().unwrap_or_default())).collect();
    Err(format!("no {what} matches '{k}'. Known: {}{}", all.join(", "), if items.len() > 12 { ", ..." } else { "" }))
}

pub fn party_id(p: &Project, key: &str) -> R<String> {
    resolve(&p.parties, key, "party", |x| &x.id, |x| vec![x.name.clone(), x.company.clone()]).map(|x| x.id.clone())
}
pub fn package_id(p: &Project, key: &str) -> R<String> {
    resolve(&p.packages, key, "package", |x| &x.id, |x| vec![x.title.clone()]).map(|x| x.id.clone())
}
pub fn task_id(p: &Project, key: &str) -> R<String> {
    resolve(&p.tasks, key, "task", |x| &x.id, |x| vec![x.name.clone()]).map(|x| x.id.clone())
}
pub fn quote_id(p: &Project, key: &str) -> R<String> {
    p.quotes.iter().find(|q| q.id.eq_ignore_ascii_case(key.trim())).map(|q| q.id.clone()).ok_or_else(|| format!("no quote '{key}'. Known: {}", p.quotes.iter().map(|q| q.id.clone()).collect::<Vec<_>>().join(", ")))
}
fn requirement_id(pkg: &ScopePackage, key: &str) -> R<String> {
    resolve(&pkg.requirements, key, "requirement", |x| &x.id, |x| vec![x.text.clone()]).map(|x| x.id.clone())
}
fn neg_index(p: &Project, party: &str, package: &str) -> R<usize> {
    p.negotiations.iter().position(|n| n.party_id == party && n.package_id == package).ok_or_else(|| "no negotiation for that party and package: use start_negotiation first".to_string())
}

fn cents(d: f64) -> i64 { dollars(d) }

fn check_element(p: &Project, id: &str) -> R<()> {
    if p.plan.find(id).is_some() || p.plan.notes.iter().any(|n| n.id == id) {
        Ok(())
    } else {
        Err(format!("no plan element '{id}'. Walls are W-###, openings O-###, rooms R-###, fixtures F-###, runs U-###."))
    }
}

fn default_trade_for_fixture(kind: &str) -> &'static str {
    match kind {
        "toilet" | "sink" | "vanity" | "shower" | "tub" | "ejector" | "sump" | "drain" | "cleanout" | "water_heater" => "plumbing",
        "outlet" | "switch" | "light" | "smoke" | "panel" => "electrical",
        "furnace" | "boiler" | "vent" => "hvac",
        "post" => "framing",
        "fireplace" => "fireplace",
        "radon" => "radon",
        _ => "",
    }
}

fn merge_patch(target: &mut Value, patch: &Value) {
    match (target, patch) {
        (Value::Object(t), Value::Object(p)) => {
            for (k, v) in p {
                if v.is_null() {
                    t.remove(k);
                } else {
                    merge_patch(t.entry(k.clone()).or_insert(Value::Null), v);
                }
            }
        }
        (t, p) => *t = p.clone(),
    }
}

macro_rules! patch_coll {
    ($vec:expr, $id:expr, $set:expr, $ty:ty, $what:expr) => {{
        let i = $vec.iter().position(|x| x.id.eq_ignore_ascii_case($id)).ok_or_else(|| format!("no {} with id '{}'", $what, $id))?;
        let mut v = serde_json::to_value(&$vec[i]).map_err(|e| e.to_string())?;
        let idv = v["id"].clone();
        merge_patch(&mut v, $set);
        v["id"] = idv;
        let new: $ty = serde_json::from_value(v).map_err(|e| format!("invalid fields for {}: {e}", $what))?;
        $vec[i] = new;
    }};
}

macro_rules! remove_coll {
    ($vec:expr, $id:expr, $what:expr) => {{
        let n = $vec.len();
        $vec.retain(|x| !x.id.eq_ignore_ascii_case($id));
        if $vec.len() == n {
            return Err(format!("no {} with id '{}'", $what, $id));
        }
    }};
}

/// Elements linked to a task, by task.plan_refs or element.meta.task_id.
pub fn task_elements(p: &Project, t: &Task) -> Vec<String> {
    let mut ids: Vec<String> = t.plan_refs.clone();
    for id in p.plan.all_ids() {
        if p.plan.meta(&id).and_then(|m| m.task_id.as_deref()) == Some(t.id.as_str()) && !ids.contains(&id) {
            ids.push(id);
        }
    }
    ids.retain(|i| p.plan.find(i).is_some());
    ids
}

fn sync_elements_for_task(p: &mut Project, task_id: &str) {
    let Some(t) = p.task(task_id).cloned() else { return };
    let ids = task_elements(p, &t);
    for id in ids {
        if let Some(m) = p.plan.meta_mut(&id) {
            let new = match t.status {
                TaskStatus::Done => if t.inspection { Some(ElStatus::Inspected) } else { Some(ElStatus::Installed) },
                TaskStatus::InProgress => Some(ElStatus::InProgress),
                _ => None,
            };
            if let Some(n) = new {
                if n > m.status || (m.status == ElStatus::Issue) || (t.status == TaskStatus::InProgress && m.status < ElStatus::InProgress) {
                    if !(m.status == ElStatus::Issue && n == ElStatus::InProgress) {
                        m.status = n;
                    }
                }
            }
        }
    }
}

pub fn apply_one(p: &mut Project, op: &Op, ctx: &Ctx) -> R<OpResult> {
    let today = ctx.today.unwrap_or(p.today);
    match op {
        Op::SetProject { name, address, owner, description, start_date, target_end, today: t, budget, contingency_pct } => {
            if let Some(v) = name { p.name = v.clone(); }
            if let Some(v) = address { p.address = v.clone(); }
            if let Some(v) = owner { p.owner = v.clone(); }
            if let Some(v) = description { p.description = v.clone(); }
            if let Some(v) = start_date { p.start_date = *v; }
            if let Some(v) = target_end { p.target_end = Some(*v); }
            if let Some(v) = t { p.today = *v; }
            if let Some(v) = budget { p.budget_cents = cents(*v); }
            if let Some(v) = contingency_pct { p.contingency_pct = *v; }
            ok("Project updated", None, json!({}))
        }
        Op::AddParty { name, company, kind, trades, phone, email, website, status, licensed, insured, rating, source, notes, available_from } => {
            if name.trim().is_empty() { return Err("party needs a name".into()); }
            if let Some(ex) = p.parties.iter().find(|x| norm(&x.name) == norm(name) && !x.archived) {
                return Err(format!("party '{}' already exists as {}: use update to change it", ex.name, ex.id));
            }
            let id = p.next_id("P");
            for t in trades {
                if !templates::TRADES.iter().any(|(k, _)| k == t) {
                    return Err(format!("unknown trade '{t}'. Known trades: {}", templates::TRADES.iter().map(|x| x.0).collect::<Vec<_>>().join(", ")));
                }
            }
            p.parties.push(Party { id: id.clone(), name: name.clone(), company: company.clone(), kind: *kind, trades: trades.clone(), phone: phone.clone(), email: email.clone(), website: website.clone(), status: *status, licensed: *licensed, insured: *insured, rating: *rating, source: source.clone(), notes: notes.clone(), available_from: *available_from, archived: false });
            ok(format!("Added {name} ({id})"), Some(id.clone()), json!({"id": id}))
        }
        Op::LogInteraction { party, summary, date, channel, package, follow_up_on, action_items } => {
            let pid = party_id(p, party)?;
            let pkg = match package { Some(k) => Some(package_id(p, k)?), None => None };
            let id = p.next_id("I");
            p.interactions.push(Interaction { id: id.clone(), party_id: pid.clone(), date: date.unwrap_or(today), channel: *channel, summary: summary.clone(), by: String::new(), package_id: pkg, follow_up_on: *follow_up_on, follow_up_done: false, action_items: action_items.clone() });
            let party = p.parties.iter_mut().find(|x| x.id == pid).unwrap();
            if party.status == PartyStatus::Prospect {
                party.status = if *channel == Channel::SiteVisit { PartyStatus::SiteVisit } else { PartyStatus::Contacted };
            } else if *channel == Channel::SiteVisit && party.status == PartyStatus::Contacted {
                party.status = PartyStatus::SiteVisit;
            }
            ok(format!("Logged {:?} with {}", channel, party.name), Some(id), json!({}))
        }
        Op::CompleteFollowUp { interaction } => {
            let i = p.interactions.iter_mut().find(|i| i.id.eq_ignore_ascii_case(interaction)).ok_or_else(|| format!("no interaction '{interaction}'"))?;
            i.follow_up_done = true;
            ok("Follow-up marked done", Some(i.id.clone()), json!({}))
        }
        Op::AddPackage { title, trade, description, requirements, exclusions, notes, budget_low, budget_high } => {
            if !templates::TRADES.iter().any(|(k, _)| k == trade) {
                return Err(format!("unknown trade '{trade}'. Known trades: {}", templates::TRADES.iter().map(|x| x.0).collect::<Vec<_>>().join(", ")));
            }
            let id = p.next_id("S");
            let mut reqs = vec![];
            for t in requirements {
                let rid = p.next_id("R");
                // requirement ids are per-package friendly: R-### global counter keeps them unique across packages
                reqs.push(Requirement { id: rid, text: t.clone(), plan_refs: vec![] });
            }
            let budget = match (budget_low, budget_high) { (Some(l), Some(h)) => Some((cents(*l), cents(*h))), (Some(l), None) => Some((cents(*l), cents(*l))), (None, Some(h)) => Some((cents(*h), cents(*h))), _ => None };
            p.packages.push(ScopePackage { id: id.clone(), title: title.clone(), trade: trade.clone(), description: description.clone(), requirements: reqs, exclusions: exclusions.clone(), notes: notes.clone(), budget, version: 1 });
            ok(format!("Added scope package {title} ({id})"), Some(id.clone()), json!({"id": id}))
        }
        Op::AddRequirement { package, text, plan_refs } => {
            let pid = package_id(p, package)?;
            for r in plan_refs { check_element(p, r)?; }
            let rid = p.next_id("R");
            let pkg = p.packages.iter_mut().find(|x| x.id == pid).unwrap();
            pkg.requirements.push(Requirement { id: rid.clone(), text: text.clone(), plan_refs: plan_refs.clone() });
            pkg.version += 1;
            ok(format!("Added requirement {rid} to {} (now v{}): parties briefed on the old version are stale", pkg.title, pkg.version), Some(rid.clone()), json!({"id": rid}))
        }
        Op::RemoveRequirement { package, requirement } => {
            let pid = package_id(p, package)?;
            let pkg = p.packages.iter_mut().find(|x| x.id == pid).unwrap();
            let rid = requirement_id(pkg, requirement)?;
            pkg.requirements.retain(|r| r.id != rid);
            pkg.version += 1;
            for u in p.understandings.iter_mut().filter(|u| u.package_id == pid) {
                u.items.retain(|i| i.requirement_id != rid);
            }
            ok(format!("Removed {rid}"), Some(rid), json!({}))
        }
        Op::RecordUnderstanding { party, package, items, extra_assumptions, briefed } => {
            let party_k = party_id(p, party)?;
            let pid = package_id(p, package)?;
            let pkg = p.package(&pid).unwrap().clone();
            let mut resolved = vec![];
            for it in items {
                let rid = requirement_id(&pkg, &it.requirement)?;
                resolved.push(UnderstandingItem { requirement_id: rid, grasp: it.grasp, their_version: it.their_version.clone(), as_of: Some(today) });
            }
            let idx = p.understandings.iter().position(|u| u.party_id == party_k && u.package_id == pid);
            let idx = match idx {
                Some(i) => i,
                None => {
                    p.understandings.push(Understanding { party_id: party_k.clone(), package_id: pid.clone(), items: vec![], briefed_version: 0, extra_assumptions: vec![], updated: None });
                    p.understandings.len() - 1
                }
            };
            let u = &mut p.understandings[idx];
            for r in resolved {
                if let Some(e) = u.items.iter_mut().find(|i| i.requirement_id == r.requirement_id) { *e = r; } else { u.items.push(r); }
            }
            for a in extra_assumptions { if !u.extra_assumptions.contains(a) { u.extra_assumptions.push(a.clone()); } }
            if *briefed { u.briefed_version = pkg.version; }
            u.updated = Some(today);
            let cov = crate::scope::coverage(p, &pid).and_then(|c| c.rows.into_iter().find(|r| r.party_id == party_k));
            let summary = match cov { Some(r) => format!("{} now covers {}/{} requirements ({} mismatches)", r.party_name, r.covered, r.total, r.mismatches), None => "Understanding recorded".into() };
            ok(summary, None, json!({}))
        }
        Op::AddQuote { party, package, date, valid_until, kind, lines, lump_sum, inclusions, exclusions, milestones, duration_days, lead_days, warranty_months, permit_included, revision_of, notes } => {
            let pid = party_id(p, party)?;
            let sid = package_id(p, package)?;
            let pkg = p.package(&sid).unwrap().clone();
            let mut li = vec![];
            for l in lines {
                let mut reqs = vec![];
                for r in &l.requirements { reqs.push(requirement_id(&pkg, r)?); }
                let qty = l.qty.unwrap_or(1.0);
                let unit_cents = l.unit_price.map(cents).unwrap_or(0);
                let total_cents = l.total.map(cents).unwrap_or(0);
                if unit_cents == 0 && total_cents == 0 { return Err(format!("line '{}' needs unit_price or total", l.desc)); }
                li.push(LineItem { desc: l.desc.clone(), qty, unit: l.unit.clone(), unit_cents, total_cents, requirement_ids: reqs, allowance: l.allowance, optional: l.optional });
            }
            if li.is_empty() && lump_sum.unwrap_or(0.0) <= 0.0 { return Err("quote needs lines or a lump_sum".into()); }
            if let Some(rev) = revision_of { quote_id(p, rev)?; }
            let id = p.next_id("Q");
            let when = date.unwrap_or(today);
            // new quote from same party supersedes older live quote on this package
            for q in p.quotes.iter_mut().filter(|q| q.party_id == pid && q.package_id == sid && matches!(q.status, QuoteStatus::Received | QuoteStatus::Shortlisted | QuoteStatus::Countered)) {
                q.status = QuoteStatus::Superseded;
            }
            let mut total_pct: f64 = milestones.iter().map(|m| m.percent).sum();
            if milestones.is_empty() { total_pct = 100.0; }
            if (total_pct - 100.0).abs() > 0.5 && !milestones.is_empty() {
                // keep as given but it will be flagged in comparison
            }
            let q = Quote { id: id.clone(), party_id: pid.clone(), package_id: sid.clone(), date: when, valid_until: *valid_until, kind: *kind, lines: li, lump_sum_cents: lump_sum.map(cents).unwrap_or(0), inclusions: inclusions.clone(), exclusions: exclusions.clone(), milestones: milestones.clone(), duration_days: *duration_days, lead_days: *lead_days, warranty_months: *warranty_months, permit_included: *permit_included, status: QuoteStatus::Received, revision_of: revision_of.clone(), notes: notes.clone(), document: None };
            let total = q.total();
            p.quotes.push(q);
            let party = p.parties.iter_mut().find(|x| x.id == pid).unwrap();
            if party.status < PartyStatus::Quoted { party.status = PartyStatus::Quoted; }
            let summary = format!("Quote {id} from {}: {} for {}", party.name, money(total), pkg.title);
            ok(summary, Some(id.clone()), json!({"id": id, "total_cents": total}))
        }
        Op::SetQuoteStatus { quote, status } => {
            let qid = quote_id(p, quote)?;
            if *status == QuoteStatus::Accepted { return apply_one(p, &Op::AcceptQuote { quote: qid }, ctx); }
            p.quotes.iter_mut().find(|q| q.id == qid).unwrap().status = *status;
            ok(format!("{qid} is now {:?}", status), Some(qid), json!({}))
        }
        Op::AcceptQuote { quote } => {
            let qid = quote_id(p, quote)?;
            let q = p.quote(&qid).unwrap().clone();
            if matches!(q.status, QuoteStatus::Superseded | QuoteStatus::Rejected | QuoteStatus::Expired) { return Err(format!("{qid} is {:?}: it cannot be accepted. Ask the party for a current quote", q.status)); }
            let pkg_title = p.package(&q.package_id).map(|x| x.title.clone()).unwrap_or_default();
            let total = q.total();
            for o in p.quotes.iter_mut().filter(|o| o.package_id == q.package_id && o.id != q.id && !matches!(o.status, QuoteStatus::Superseded | QuoteStatus::Rejected)) {
                o.status = QuoteStatus::Rejected;
            }
            p.quotes.iter_mut().find(|x| x.id == qid).unwrap().status = QuoteStatus::Accepted;
            let others: Vec<String> = p.quotes.iter().filter(|o| o.package_id == q.package_id && o.party_id != q.party_id).map(|o| o.party_id.clone()).collect();
            for oid in others {
                let has_other = p.quotes.iter().any(|x| x.party_id == oid && x.package_id != q.package_id && !matches!(x.status, QuoteStatus::Rejected | QuoteStatus::Superseded | QuoteStatus::Expired));
                if let Some(pt) = p.parties.iter_mut().find(|x| x.id == oid) {
                    if !has_other && pt.status < PartyStatus::Hired { pt.status = PartyStatus::Declined; }
                }
            }
            if let Some(pt) = p.parties.iter_mut().find(|x| x.id == q.party_id) { pt.status = PartyStatus::Hired; }
            if let Some(n) = p.negotiations.iter_mut().find(|n| n.party_id == q.party_id && n.package_id == q.package_id) { n.status = NegStatus::Agreed; }
            // payments from milestones
            let ms = if q.milestones.is_empty() { vec![Milestone { label: "Payment in full".into(), percent: 100.0 }] } else { q.milestones.clone() };
            let mut made = 0;
            if !p.payments.iter().any(|x| x.package_id.as_deref() == Some(q.package_id.as_str()) && x.party_id == q.party_id) {
                for m in &ms {
                    let id = p.next_id("PAY");
                    let amt = ((total as f64) * m.percent / 100.0).round() as i64;
                    p.payments.push(Payment { id, party_id: q.party_id.clone(), package_id: Some(q.package_id.clone()), label: m.label.clone(), amount_cents: amt, due: None, paid: None, waiver: false });
                    made += 1;
                }
            }
            let mut assigned = 0;
            for t in p.tasks.iter_mut().filter(|t| t.package_id.as_deref() == Some(q.package_id.as_str()) && t.party_id.is_none()) {
                t.party_id = Some(q.party_id.clone());
                assigned += 1;
            }
            let did = p.next_id("D");
            p.decisions.push(Decision { id: did, date: today, title: format!("Awarded {pkg_title} to {} at {}", p.party_name(&q.party_id), money(total)), why: q.notes.clone(), by: ctx.actor.clone() });
            ok(format!("Accepted {qid}: {} hired for {pkg_title} at {}; {made} payments created, {assigned} tasks assigned", p.party_name(&q.party_id), money(total)), Some(qid), json!({"payments": made, "tasks_assigned": assigned}))
        }
        Op::StartNegotiation { party, package, target, walk_away, notes } => {
            let pid = party_id(p, party)?;
            let sid = package_id(p, package)?;
            if p.negotiations.iter().any(|n| n.party_id == pid && n.package_id == sid) { return Err("negotiation already exists for that party and package".into()); }
            let id = p.next_id("N");
            p.negotiations.push(Negotiation { id: id.clone(), party_id: pid.clone(), package_id: sid, status: NegStatus::Open, target_cents: target.map(cents), walk_away_cents: walk_away.map(cents), rounds: vec![], notes: notes.clone() });
            if let Some(pt) = p.parties.iter_mut().find(|x| x.id == pid) { if pt.status < PartyStatus::Negotiating { pt.status = PartyStatus::Negotiating; } }
            ok(format!("Started negotiation {id}"), Some(id.clone()), json!({"id": id}))
        }
        Op::LogRound { party, package, from, amount, terms, message, date, quote } => {
            let pid = party_id(p, party)?;
            let sid = package_id(p, package)?;
            let i = neg_index(p, &pid, &sid)?;
            let qid = match quote { Some(k) => Some(quote_id(p, k)?), None => None };
            let n = &mut p.negotiations[i];
            n.rounds.push(Round { date: date.unwrap_or(today), from: *from, amount_cents: amount.map(cents), terms: terms.clone(), message: message.clone(), quote_id: qid });
            n.status = match from { Side::Owner => NegStatus::WaitingOnVendor, Side::Vendor => NegStatus::WaitingOnOwner };
            let who = if *from == Side::Owner { "Our" } else { "Their" };
            let id = n.id.clone();
            ok(format!("{who} round logged{}", amount.map(|a| format!(" at {}", money(cents(a)))).unwrap_or_default()), Some(id), json!({"rounds": n.rounds.len()}))
        }
        Op::SetNegotiationStatus { party, package, status } => {
            let pid = party_id(p, party)?;
            let sid = package_id(p, package)?;
            let i = neg_index(p, &pid, &sid)?;
            p.negotiations[i].status = *status;
            ok("Negotiation status updated", Some(p.negotiations[i].id.clone()), json!({}))
        }
        Op::AddTask { name, trade, package, party, duration_days, lead_days, lead_item, after, inspection, plan_refs, not_before, notes } => {
            if name.trim().is_empty() { return Err("task needs a name".into()); }
            if duration_days.map_or(false, |d| d > 3650) || *lead_days > 3650 { return Err("duration_days and lead_days are capped at 3650".into()); }
            let pkg = match package { Some(k) => Some(package_id(p, k)?), None => None };
            let pty = match party { Some(k) => Some(party_id(p, k)?), None => None };
            let mut deps = vec![];
            for a in after { deps.push(Dep { task_id: task_id(p, a)?, lag_days: 0, hard: true }); }
            for r in plan_refs { check_element(p, r)?; }
            let id = p.next_id("T");
            let trade_v = if trade.is_empty() { pkg.as_ref().and_then(|k| p.package(k)).map(|x| x.trade.clone()).unwrap_or_default() } else { trade.clone() };
            p.tasks.push(Task { id: id.clone(), name: name.clone(), trade: trade_v, package_id: pkg, party_id: pty, duration_days: duration_days.unwrap_or(if *inspection { 1 } else { 1 }), lead_days: *lead_days, lead_item: lead_item.clone(), deps, status: TaskStatus::NotStarted, percent: 0, actual_start: None, actual_end: None, not_before: *not_before, inspection: *inspection, order: false, plan_refs: plan_refs.clone(), notes: notes.clone() });
            if let Err(e) = crate::schedule::compute(p) { p.tasks.pop(); return Err(e); }
            ok(format!("Added task {id}: {name}"), Some(id.clone()), json!({"id": id}))
        }
        Op::AddDep { task, after, lag_days, hard } => {
            let t = task_id(p, task)?;
            let a = task_id(p, after)?;
            if t == a { return Err("a task cannot depend on itself".into()); }
            let i = p.tasks.iter().position(|x| x.id == t).unwrap();
            if p.tasks[i].deps.iter().any(|d| d.task_id == a) { return Err(format!("{t} already depends on {a}")); }
            p.tasks[i].deps.push(Dep { task_id: a.clone(), lag_days: *lag_days, hard: *hard });
            if let Err(e) = crate::schedule::compute(p) { p.tasks[i].deps.pop(); return Err(e); }
            ok(format!("{t} now waits for {a}"), Some(t), json!({}))
        }
        Op::RemoveDep { task, after } => {
            let t = task_id(p, task)?;
            let a = task_id(p, after)?;
            let i = p.tasks.iter().position(|x| x.id == t).unwrap();
            let n = p.tasks[i].deps.len();
            p.tasks[i].deps.retain(|d| d.task_id != a);
            if n == p.tasks[i].deps.len() { return Err(format!("{t} does not depend on {a}")); }
            ok(format!("{t} no longer waits for {a}"), Some(t), json!({}))
        }
        Op::SetTaskStatus { task, status, percent, date } => {
            let tid = task_id(p, task)?;
            let when = date.unwrap_or(today);
            let blockers: Vec<String> = {
                let t = p.task(&tid).unwrap();
                t.deps.iter().filter(|d| d.hard && p.task(&d.task_id).map_or(false, |x| x.status != TaskStatus::Done)).map(|d| d.task_id.clone()).collect()
            };
            if matches!(status, TaskStatus::InProgress | TaskStatus::Done) && !blockers.is_empty() {
                return Err(format!("{tid} cannot be {:?}: hard predecessors not done: {}. Finish them first (or remove the dependency).", status, blockers.join(", ")));
            }
            {
                let t = p.tasks.iter_mut().find(|x| x.id == tid).unwrap();
                t.status = *status;
                match status {
                    TaskStatus::InProgress => { if t.actual_start.is_none() { t.actual_start = Some(when); } t.percent = percent.unwrap_or(t.percent.max(10)); }
                    TaskStatus::Done => { if t.actual_start.is_none() { t.actual_start = Some(when); } t.actual_end = Some(when); t.percent = 100; }
                    TaskStatus::NotStarted => { t.actual_start = None; t.actual_end = None; t.percent = 0; }
                    TaskStatus::Blocked => {}
                }
                if let (Some(pc), TaskStatus::InProgress) = (percent, status) { t.percent = (*pc).min(100); }
            }
            sync_elements_for_task(p, &tid);
            let t = p.task(&tid).unwrap();
            ok(format!("{} is now {:?}{}", t.name, t.status, if t.status == TaskStatus::InProgress { format!(" ({}%)", t.percent) } else { String::new() }), Some(tid), json!({}))
        }
        Op::AssignTask { task, party } => {
            let tid = task_id(p, task)?;
            let pid = match party { Some(k) => Some(party_id(p, k)?), None => None };
            p.tasks.iter_mut().find(|x| x.id == tid).unwrap().party_id = pid.clone();
            ok(format!("{tid} assigned to {}", pid.map(|x| p.party_name(&x)).unwrap_or("nobody".into())), Some(tid), json!({}))
        }
        Op::ApplyTemplate { template, with_packages } => templates::apply(p, template, *with_packages),
        Op::SetPlan { name, ceiling_height, slab_thickness } => {
            if let Some(v) = name { p.plan.name = v.clone(); }
            if let Some(v) = ceiling_height { if *v <= 0.0 { return Err("ceiling_height must be positive (inches)".into()); } p.plan.ceiling_height = *v; }
            if let Some(v) = slab_thickness { p.plan.slab_thickness = *v; }
            ok("Plan updated", None, json!({}))
        }
        Op::AddWall { a, b, thickness, kind, name, height, trade, status } => {
            if dist(*a, *b) < 1.0 { return Err("wall endpoints are the same point".into()); }
            let kind = kind.unwrap_or(WallKind::Partition);
            let th = thickness.unwrap_or(match kind { WallKind::Foundation => 10.0, WallKind::Partition => 4.5, WallKind::Plumbing => 6.5, WallKind::Furring => 3.5 });
            let id = p.next_id("W");
            let existing = kind == WallKind::Foundation;
            p.plan.walls.push(Wall { id: id.clone(), name: name.clone(), a: *a, b: *b, thickness: th, height: *height, kind, meta: Meta { status: status.unwrap_or(if existing { ElStatus::Inspected } else { ElStatus::Planned }), trade: trade.clone().unwrap_or(if existing { "".into() } else { "framing".into() }), ..Default::default() } });
            ok(format!("Added {id} ({:.0}\" long)", dist(*a, *b)), Some(id.clone()), json!({"id": id}))
        }
        Op::AddRectRoom { name, x, y, w, h, walls, wall_kind, habitable, sleeping, floor } => {
            if *w <= 0.0 || *h <= 0.0 { return Err("room w and h must be positive (inches)".into()); }
            let rid = p.next_id("R");
            p.plan.rooms.push(Room { id: rid.clone(), name: name.clone(), polygon: vec![[*x, *y], [x + w, *y], [x + w, y + h], [*x, y + h]], floor: floor.clone(), habitable: *habitable, sleeping: *sleeping, meta: Meta::default() });
            let mut ids = vec![rid.clone()];
            if *walls {
                let corners = [[*x, *y], [x + w, *y], [x + w, y + h], [*x, y + h]];
                for i in 0..4 {
                    let r = apply_one(p, &Op::AddWall { a: corners[i], b: corners[(i + 1) % 4], thickness: None, kind: *wall_kind, name: String::new(), height: 0.0, trade: None, status: None }, ctx)?;
                    ids.push(r.id.unwrap());
                }
            }
            ok(format!("Added room {name} ({:.0} sf)", w * h / 144.0), Some(rid), json!({"ids": ids}))
        }
        Op::AddRoom { name, polygon, habitable, sleeping, floor } => {
            if polygon.len() < 3 { return Err("a room polygon needs at least 3 points".into()); }
            let rid = p.next_id("R");
            p.plan.rooms.push(Room { id: rid.clone(), name: name.clone(), polygon: polygon.clone(), floor: floor.clone(), habitable: *habitable, sleeping: *sleeping, meta: Meta::default() });
            ok(format!("Added room {name} ({:.0} sf)", polygon_area_sqin(polygon) / 144.0), Some(rid.clone()), json!({"id": rid}))
        }
        Op::AddOpening { wall, offset, center, width, height, sill, kind, swing_left, name, trade } => {
            let w = resolve(&p.plan.walls, wall, "wall", |x| &x.id, |x| vec![x.name.clone()])?.clone();
            let off = match (offset, center) { (Some(o), _) => *o, (None, Some(c)) => c - width / 2.0, _ => (w.len() - width) / 2.0 };
            if off < 0.0 || off + width > w.len() + 0.01 { return Err(format!("opening ({width}\" wide at {off:.1}\") doesn't fit on {} which is {:.1}\" long", w.id, w.len())); }
            for o in p.plan.openings_on(&w.id) {
                if off < o.offset + o.width && o.offset < off + width { return Err(format!("overlaps {} on {}", o.id, w.id)); }
            }
            let sill_v = sill.unwrap_or(match kind { OpeningKind::Window => 36.0, OpeningKind::Egress => 36.0, _ => 0.0 });
            let default_trade = match kind { OpeningKind::Egress | OpeningKind::Window => "windows", _ => "carpentry" };
            let id = p.next_id("O");
            p.plan.openings.push(Opening { id: id.clone(), name: name.clone(), wall_id: w.id.clone(), offset: off, width: *width, height: *height, sill: sill_v, kind: *kind, swing_left: *swing_left, meta: Meta { trade: trade.clone().unwrap_or(default_trade.into()), ..Default::default() } });
            ok(format!("Added {:?} {id} on {}", kind, w.id), Some(id.clone()), json!({"id": id}))
        }
        Op::AddFixture { kind, pos, name, rot, z, size, trade, status } => {
            let id = p.next_id("F");
            p.plan.fixtures.push(Fixture { id: id.clone(), kind: kind.clone(), name: name.clone(), pos: *pos, z: *z, rot: *rot, size: size.unwrap_or([0.0; 3]), meta: Meta { trade: trade.clone().unwrap_or(default_trade_for_fixture(kind).into()), status: status.unwrap_or_default(), ..Default::default() } });
            ok(format!("Added {kind} {id}"), Some(id.clone()), json!({"id": id}))
        }
        Op::AddRun { kind, points, name, diameter, trade } => {
            if points.len() < 2 { return Err("a run needs at least 2 points [x,y,z]".into()); }
            let id = p.next_id("U");
            let tr = trade.clone().unwrap_or(match kind { RunKind::Wire => "electrical", RunKind::Supply | RunKind::Drain | RunKind::Vent => "plumbing", RunKind::Duct => "hvac", RunKind::Gas => "gas" }.into());
            p.plan.runs.push(Run { id: id.clone(), name: name.clone(), kind: *kind, points: points.clone(), diameter: *diameter, meta: Meta { trade: tr, ..Default::default() } });
            ok(format!("Added {:?} run {id}", kind), Some(id.clone()), json!({"id": id}))
        }
        Op::AddPlanNote { text, pos } => {
            let id = p.next_id("N-");
            let id = id.replace("N--", "N-");
            p.plan.notes.push(PlanNote { id: id.clone(), text: text.clone(), pos: *pos });
            ok("Added plan note", Some(id), json!({}))
        }
        Op::MoveElement { id, pos, a, b, rot } => {
            match kind_of(id) {
                Some(ElKind::Fixture) => {
                    let f = p.plan.fixtures.iter_mut().find(|x| x.id == *id).ok_or_else(|| format!("no fixture {id}"))?;
                    if let Some(v) = pos { f.pos = *v; }
                    if let Some(v) = rot { f.rot = *v; }
                }
                Some(ElKind::Wall) => {
                    let w = p.plan.walls.iter_mut().find(|x| x.id == *id).ok_or_else(|| format!("no wall {id}"))?;
                    if let Some(v) = a { w.a = *v; }
                    if let Some(v) = b { w.b = *v; }
                }
                _ => return Err("move_element works on fixtures (pos, rot) and walls (a, b)".into()),
            }
            ok(format!("Moved {id}"), Some(id.clone()), json!({}))
        }
        Op::SetElementStatus { ids, status } => {
            for id in ids { check_element(p, id)?; }
            for id in ids { if let Some(m) = p.plan.meta_mut(id) { m.status = *status; } }
            ok(format!("{} element(s) set to {:?}", ids.len(), status), None, json!({}))
        }
        Op::RecordAsBuilt { id, pos, a, b, size, note, photos, verified_by, date } => {
            check_element(p, id)?;
            let m = p.plan.meta_mut(id).ok_or_else(|| "that element cannot carry as-built data".to_string())?;
            let mut ab = m.as_built.clone().unwrap_or_default();
            if pos.is_some() { ab.pos = *pos; }
            if a.is_some() { ab.a = *a; }
            if b.is_some() { ab.b = *b; }
            if size.is_some() { ab.size = *size; }
            if !note.is_empty() { ab.note = note.clone(); }
            ab.photos.extend(photos.iter().cloned());
            if !verified_by.is_empty() { ab.verified_by = verified_by.clone(); }
            ab.date = Some(date.unwrap_or(today));
            m.as_built = Some(ab);
            if m.status < ElStatus::Installed { m.status = ElStatus::Installed; }
            ok(format!("As-built recorded for {id}"), Some(id.clone()), json!({}))
        }
        Op::AddIssue { title, detail, severity, assignee, element, pos, due } => {
            if let Some(e) = element { check_element(p, e)?; }
            let asg = match assignee { Some(k) => Some(party_id(p, k)?), None => None };
            let mut position = *pos;
            if position.is_none() {
                if let Some(e) = element {
                    position = element_center(p, e);
                }
            }
            let id = p.next_id("ISS");
            p.issues.push(Issue { id: id.clone(), title: title.clone(), detail: detail.clone(), severity: *severity, status: IssueStatus::Open, assignee: asg, element_id: element.clone(), pos: position, photos: vec![], opened: Some(today), due: *due });
            if let Some(e) = element { if let Some(m) = p.plan.meta_mut(e) { if *severity >= Severity::High { m.status = ElStatus::Issue; } } }
            ok(format!("Issue {id} opened: {title}"), Some(id.clone()), json!({"id": id}))
        }
        Op::ResolveIssue { issue, note } => {
            let i = p.issues.iter().position(|x| x.id.eq_ignore_ascii_case(issue)).ok_or_else(|| format!("no issue '{issue}'"))?;
            p.issues[i].status = IssueStatus::Resolved;
            if !note.is_empty() { p.issues[i].detail = format!("{}\nResolved: {note}", p.issues[i].detail); }
            if let Some(e) = p.issues[i].element_id.clone() {
                let still = p.issues.iter().any(|x| x.element_id.as_deref() == Some(e.as_str()) && x.status == IssueStatus::Open && x.severity >= Severity::High);
                if !still { if let Some(m) = p.plan.meta_mut(&e) { if m.status == ElStatus::Issue { m.status = ElStatus::Installed; } } }
            }
            ok(format!("Issue {} resolved", p.issues[i].id), Some(p.issues[i].id.clone()), json!({}))
        }
        Op::AddRfi { question, to, due, package, impacts_cost, impacts_schedule } => {
            let pid = party_id(p, to)?;
            let pk = match package { Some(k) => Some(package_id(p, k)?), None => None };
            let id = p.next_id("RFI");
            p.rfis.push(Rfi { id: id.clone(), question: question.clone(), to_party: pid, asked: Some(today), due: *due, answer: String::new(), status: RfiStatus::Open, package_id: pk, impacts_cost: *impacts_cost, impacts_schedule: *impacts_schedule });
            ok(format!("RFI {id} created"), Some(id.clone()), json!({"id": id}))
        }
        Op::AnswerRfi { rfi, answer } => {
            let r = p.rfis.iter_mut().find(|x| x.id.eq_ignore_ascii_case(rfi)).ok_or_else(|| format!("no RFI '{rfi}'"))?;
            r.answer = answer.clone();
            r.status = RfiStatus::Answered;
            ok(format!("RFI {} answered", r.id), Some(r.id.clone()), json!({}))
        }
        Op::AddChange { title, party, delta, delta_days, package, reason } => {
            let pid = party_id(p, party)?;
            let pk = match package { Some(k) => Some(package_id(p, k)?), None => None };
            let id = p.next_id("CO");
            p.changes.push(ChangeOrder { id: id.clone(), title: title.clone(), party_id: pid, package_id: pk, delta_cents: cents(*delta), delta_days: *delta_days, reason: reason.clone(), status: ChangeStatus::Proposed, date: Some(today) });
            ok(format!("Change order {id}: {} / {}d", money(cents(*delta)), delta_days), Some(id.clone()), json!({"id": id}))
        }
        Op::SetChangeStatus { change, status } => {
            let c = p.changes.iter_mut().find(|x| x.id.eq_ignore_ascii_case(change)).ok_or_else(|| format!("no change order '{change}'"))?;
            c.status = *status;
            ok(format!("{} is now {:?}", c.id, status), Some(c.id.clone()), json!({}))
        }
        Op::AddRisk { title, likelihood, impact, mitigation, owner, trade } => {
            let id = p.next_id("K");
            p.risks.push(Risk { id: id.clone(), title: title.clone(), likelihood: (*likelihood).clamp(1, 5).max(if *likelihood == 0 { 3 } else { 1 }), impact: (*impact).clamp(1, 5).max(if *impact == 0 { 3 } else { 1 }), mitigation: mitigation.clone(), owner: owner.clone(), trade: trade.clone(), open: true });
            ok(format!("Risk {id} logged"), Some(id.clone()), json!({"id": id}))
        }
        Op::AddDecision { title, why } => {
            let id = p.next_id("D");
            p.decisions.push(Decision { id: id.clone(), date: today, title: title.clone(), why: why.clone(), by: ctx.actor.clone() });
            ok("Decision recorded", Some(id), json!({}))
        }
        Op::AddPayment { party, label, amount, package, due } => {
            let pid = party_id(p, party)?;
            let pk = match package { Some(k) => Some(package_id(p, k)?), None => None };
            let id = p.next_id("PAY");
            p.payments.push(Payment { id: id.clone(), party_id: pid, package_id: pk, label: label.clone(), amount_cents: cents(*amount), due: *due, paid: None, waiver: false });
            ok(format!("Payment {id} scheduled"), Some(id.clone()), json!({"id": id}))
        }
        Op::MarkPaid { payment, date, waiver } => {
            let pay = p.payments.iter_mut().find(|x| x.id.eq_ignore_ascii_case(payment)).ok_or_else(|| format!("no payment '{payment}'"))?;
            pay.paid = Some(date.unwrap_or(today));
            pay.waiver = *waiver;
            let note = if *waiver { "" } else { " (no lien waiver recorded)" };
            ok(format!("{} paid{note}", pay.label), Some(pay.id.clone()), json!({}))
        }
        Op::AddAttachment { name, key, mime, element, party, note } => {
            if !crate::storage::safe_key(key) { return Err("attachment key must be letters, digits, - _ . / (no '..')".into()); }
            if let Some(e) = element { check_element(p, e)?; }
            let pid = match party { Some(k) => Some(party_id(p, k)?), None => None };
            let id = p.next_id("A");
            p.attachments.push(Attachment { id: id.clone(), name: name.clone(), key: key.clone(), mime: mime.clone(), element_id: element.clone(), party_id: pid, date: Some(today), note: note.clone() });
            ok(format!("Attached {name}"), Some(id.clone()), json!({"id": id}))
        }
        Op::Update { collection, id, set } => {
            if !set.is_object() { return Err("`set` must be a JSON object of fields to change".into()); }
            match collection.as_str() {
                "parties" => patch_coll!(p.parties, id, set, Party, "party"),
                "packages" => { patch_coll!(p.packages, id, set, ScopePackage, "package"); }
                "quotes" => patch_coll!(p.quotes, id, set, Quote, "quote"),
                "tasks" => { patch_coll!(p.tasks, id, set, Task, "task"); crate::schedule::compute(p)?; }
                "interactions" => patch_coll!(p.interactions, id, set, Interaction, "interaction"),
                "negotiations" => patch_coll!(p.negotiations, id, set, Negotiation, "negotiation"),
                "issues" => patch_coll!(p.issues, id, set, Issue, "issue"),
                "rfis" => patch_coll!(p.rfis, id, set, Rfi, "rfi"),
                "changes" => patch_coll!(p.changes, id, set, ChangeOrder, "change order"),
                "risks" => patch_coll!(p.risks, id, set, Risk, "risk"),
                "decisions" => patch_coll!(p.decisions, id, set, Decision, "decision"),
                "payments" => patch_coll!(p.payments, id, set, Payment, "payment"),
                "attachments" => patch_coll!(p.attachments, id, set, Attachment, "attachment"),
                "walls" => patch_coll!(p.plan.walls, id, set, Wall, "wall"),
                "openings" => patch_coll!(p.plan.openings, id, set, Opening, "opening"),
                "rooms" => patch_coll!(p.plan.rooms, id, set, Room, "room"),
                "fixtures" => patch_coll!(p.plan.fixtures, id, set, Fixture, "fixture"),
                "runs" => patch_coll!(p.plan.runs, id, set, Run, "run"),
                other => return Err(format!("unknown collection '{other}'. Use one of: parties, packages, quotes, tasks, interactions, negotiations, issues, rfis, changes, risks, decisions, payments, attachments, walls, openings, rooms, fixtures, runs")),
            }
            ok(format!("Updated {collection}/{id}"), Some(id.clone()), json!({}))
        }
        Op::Remove { collection, id } => {
            match collection.as_str() {
                "parties" => {
                    if p.quotes.iter().any(|q| q.party_id.eq_ignore_ascii_case(id)) || p.tasks.iter().any(|t| t.party_id.as_deref().map_or(false, |x| x.eq_ignore_ascii_case(id))) {
                        return Err("party has quotes or assigned tasks: archive it instead (update parties/<id> set {\"archived\": true})".into());
                    }
                    remove_coll!(p.parties, id, "party");
                    p.interactions.retain(|i| !i.party_id.eq_ignore_ascii_case(id));
                    p.understandings.retain(|u| !u.party_id.eq_ignore_ascii_case(id));
                }
                "tasks" => {
                    remove_coll!(p.tasks, id, "task");
                    for t in p.tasks.iter_mut() { t.deps.retain(|d| !d.task_id.eq_ignore_ascii_case(id)); }
                }
                "quotes" => remove_coll!(p.quotes, id, "quote"),
                "issues" => remove_coll!(p.issues, id, "issue"),
                "rfis" => remove_coll!(p.rfis, id, "rfi"),
                "risks" => remove_coll!(p.risks, id, "risk"),
                "interactions" => remove_coll!(p.interactions, id, "interaction"),
                "payments" => remove_coll!(p.payments, id, "payment"),
                "attachments" => remove_coll!(p.attachments, id, "attachment"),
                "changes" => remove_coll!(p.changes, id, "change order"),
                "decisions" => remove_coll!(p.decisions, id, "decision"),
                "negotiations" => remove_coll!(p.negotiations, id, "negotiation"),
                "walls" => {
                    remove_coll!(p.plan.walls, id, "wall");
                    p.plan.openings.retain(|o| !o.wall_id.eq_ignore_ascii_case(id));
                }
                "openings" => remove_coll!(p.plan.openings, id, "opening"),
                "rooms" => remove_coll!(p.plan.rooms, id, "room"),
                "fixtures" => remove_coll!(p.plan.fixtures, id, "fixture"),
                "runs" => remove_coll!(p.plan.runs, id, "run"),
                "packages" => {
                    if p.quotes.iter().any(|q| q.package_id.eq_ignore_ascii_case(id)) { return Err("package has quotes; remove or reassign them first".into()); }
                    remove_coll!(p.packages, id, "package");
                    p.understandings.retain(|u| !u.package_id.eq_ignore_ascii_case(id));
                }
                other => return Err(format!("cannot remove from '{other}'")),
            }
            ok(format!("Removed {collection}/{id}"), Some(id.clone()), json!({}))
        }
    }
}

pub fn element_center(p: &Project, id: &str) -> Option<[f64; 3]> {
    let ch = p.plan.ceiling_height;
    match p.plan.find(id)? {
        ElRef::Wall(w) => { let m = w.point_at(w.len() / 2.0); Some([m[0], m[1], ch / 2.0]) }
        ElRef::Opening(o) => { let w = p.plan.wall(&o.wall_id)?; let m = w.point_at(o.offset + o.width / 2.0); Some([m[0], m[1], o.sill + o.height / 2.0]) }
        ElRef::Fixture(f) => Some([f.pos[0], f.pos[1], f.z + default_size(&f.kind, f.size)[2] / 2.0]),
        ElRef::Room(r) => { let n = r.polygon.len() as f64; let (sx, sy) = r.polygon.iter().fold((0.0, 0.0), |a, p| (a.0 + p[0], a.1 + p[1])); Some([sx / n, sy / n, 0.0]) }
        ElRef::Run(u) => u.points.first().copied(),
    }
}

/// Apply a batch atomically. On any error the project is unchanged.
pub fn apply_batch(p: &mut Project, ops: &[Op], ctx: &Ctx) -> BatchResult {
    let mut work = p.clone();
    if let Some(t) = ctx.today { work.today = t; }
    let mut results = vec![];
    for (i, op) in ops.iter().enumerate() {
        match apply_one(&mut work, op, ctx) {
            Ok(r) => {
                work.rev += 1;
                let rev = work.rev;
                work.history.push(OpRecord { rev, actor: ctx.actor.clone(), at: ctx.at.clone(), op: serde_json::to_value(op).unwrap_or(Value::Null), summary: r.summary.clone() });
                if work.history.len() > 1000 { let n = work.history.len() - 1000; work.history.drain(0..n); }
                results.push(r);
            }
            Err(e) => {
                return BatchResult { ok: false, rev: p.rev, results, error: Some(e), failed_index: Some(i) };
            }
        }
    }
    *p = work;
    BatchResult { ok: true, rev: p.rev, results, error: None, failed_index: None }
}

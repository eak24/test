//! The domain model. Everything is plain serde data so the same JSON flows through
//! WASM, the HTTP API, the CLI, MCP and storage unchanged.
use crate::plan::Plan;
use crate::util::{Cents, Date};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const SCHEMA_VERSION: u32 = 1;

fn d_true() -> bool { true }
fn d_one() -> f64 { 1.0 }

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum PartyKind {
    #[default]
    Contractor,
    Consultant,
    Supplier,
    Inspector,
    Authority,
}

/// Where a party is in our relationship with them.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum PartyStatus {
    #[default]
    Prospect,
    Contacted,
    SiteVisit,
    Quoted,
    Negotiating,
    Hired,
    Complete,
    Declined,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
pub struct Party {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub company: String,
    #[serde(default)]
    pub kind: PartyKind,
    /// Trade keys, e.g. "plumbing", "electrical" (see `templates::TRADES`).
    #[serde(default)]
    pub trades: Vec<String>,
    #[serde(default)]
    pub phone: String,
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub website: String,
    #[serde(default)]
    pub status: PartyStatus,
    #[serde(default)]
    pub licensed: Option<bool>,
    #[serde(default)]
    pub insured: Option<bool>,
    /// 1..5, None if unrated.
    #[serde(default)]
    pub rating: Option<f32>,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub notes: String,
    /// Earliest date this party says they can start.
    #[serde(default)]
    pub available_from: Option<Date>,
    #[serde(default)]
    pub archived: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Channel {
    #[default]
    Call,
    Email,
    Text,
    SiteVisit,
    Meeting,
    Portal,
}

/// A logged conversation with a party.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
pub struct Interaction {
    pub id: String,
    pub party_id: String,
    pub date: Date,
    #[serde(default)]
    pub channel: Channel,
    pub summary: String,
    /// Who spoke for us ("owner", "agent:claude", ...).
    #[serde(default)]
    pub by: String,
    #[serde(default)]
    pub package_id: Option<String>,
    #[serde(default)]
    pub follow_up_on: Option<Date>,
    #[serde(default)]
    pub follow_up_done: bool,
    #[serde(default)]
    pub action_items: Vec<String>,
}

/// One checkable requirement within a scope package ("rough-in 1 toilet, 1 sink, 1 shower").
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
pub struct Requirement {
    pub id: String,
    pub text: String,
    /// Plan element ids this requirement refers to (walls, fixtures, rooms).
    #[serde(default)]
    pub plan_refs: Vec<String>,
}

/// A package of work we want one party to price and do. This is the master scope.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
pub struct ScopePackage {
    pub id: String,
    pub title: String,
    pub trade: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub requirements: Vec<Requirement>,
    /// Things explicitly NOT in this package (done by others or owner).
    #[serde(default)]
    pub exclusions: Vec<String>,
    /// Owner-supplied materials / allowances worth noting.
    #[serde(default)]
    pub notes: String,
    /// Budget guidance in cents (low, high), from the price book if known.
    #[serde(default)]
    pub budget: Option<(Cents, Cents)>,
    #[serde(default)]
    pub version: u32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Grasp {
    /// Never discussed with this party.
    #[default]
    NotDiscussed,
    /// They stated or assumed something, not yet confirmed in writing.
    Assumed,
    /// They confirmed it is included (verbally or by quote).
    Confirmed,
    /// They confirmed it in writing (quote/email).
    InWriting,
    /// They believe something different from the master scope.
    Mismatch,
    /// They said it is excluded or someone else's job.
    Excluded,
}

impl Grasp {
    pub fn is_covered(self) -> bool {
        matches!(self, Grasp::Confirmed | Grasp::InWriting)
    }
}

/// What one party currently understands about one requirement.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
pub struct UnderstandingItem {
    pub requirement_id: String,
    pub grasp: Grasp,
    /// Their words / what they said or assume.
    #[serde(default)]
    pub their_version: String,
    #[serde(default)]
    pub as_of: Option<Date>,
}

/// A party's current understanding of a scope package.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
pub struct Understanding {
    pub party_id: String,
    pub package_id: String,
    #[serde(default)]
    pub items: Vec<UnderstandingItem>,
    /// Which version of the package they were briefed on.
    #[serde(default)]
    pub briefed_version: u32,
    /// Free-form extra assumptions they made that are not in our scope.
    #[serde(default)]
    pub extra_assumptions: Vec<String>,
    #[serde(default)]
    pub updated: Option<Date>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum QuoteKind {
    #[default]
    Fixed,
    TimeAndMaterials,
    Estimate,
    Allowance,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
pub struct LineItem {
    pub desc: String,
    #[serde(default = "d_one")]
    pub qty: f64,
    #[serde(default)]
    pub unit: String,
    /// Unit price in cents. If total_cents is 0 it's computed as qty*unit_cents.
    #[serde(default)]
    pub unit_cents: Cents,
    #[serde(default)]
    pub total_cents: Cents,
    #[serde(default)]
    pub requirement_ids: Vec<String>,
    /// This line is an allowance (final cost may differ).
    #[serde(default)]
    pub allowance: bool,
    /// Optional / alternate, not in the base total.
    #[serde(default)]
    pub optional: bool,
}

impl LineItem {
    pub fn total(&self) -> Cents {
        if self.total_cents != 0 { self.total_cents } else { (self.qty * self.unit_cents as f64).round() as Cents }
    }
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
pub struct Milestone {
    pub label: String,
    pub percent: f64,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum QuoteStatus {
    #[default]
    Received,
    Shortlisted,
    Countered,
    Accepted,
    Rejected,
    Superseded,
    Expired,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
pub struct Quote {
    pub id: String,
    pub party_id: String,
    pub package_id: String,
    pub date: Date,
    #[serde(default)]
    pub valid_until: Option<Date>,
    #[serde(default)]
    pub kind: QuoteKind,
    #[serde(default)]
    pub lines: Vec<LineItem>,
    /// If `lines` is empty, the quoted lump sum.
    #[serde(default)]
    pub lump_sum_cents: Cents,
    #[serde(default)]
    pub inclusions: Vec<String>,
    #[serde(default)]
    pub exclusions: Vec<String>,
    #[serde(default)]
    pub milestones: Vec<Milestone>,
    /// Working days on site.
    #[serde(default)]
    pub duration_days: Option<u32>,
    /// Days until they can start.
    #[serde(default)]
    pub lead_days: Option<u32>,
    #[serde(default)]
    pub warranty_months: Option<u32>,
    #[serde(default)]
    pub permit_included: Option<bool>,
    #[serde(default)]
    pub status: QuoteStatus,
    /// Quote this revises (e.g. a revised bid after a counteroffer).
    #[serde(default)]
    pub revision_of: Option<String>,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub document: Option<String>,
}

impl Quote {
    /// Base total: lines not marked optional, or the lump sum.
    pub fn total(&self) -> Cents {
        if self.lines.is_empty() {
            self.lump_sum_cents
        } else {
            self.lines.iter().filter(|l| !l.optional).map(|l| l.total()).sum()
        }
    }
    pub fn allowance_total(&self) -> Cents {
        self.lines.iter().filter(|l| l.allowance && !l.optional).map(|l| l.total()).sum()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Side {
    Owner,
    Vendor,
}

/// One message in a negotiation round.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Round {
    pub date: Date,
    pub from: Side,
    #[serde(default)]
    pub amount_cents: Option<Cents>,
    #[serde(default)]
    pub terms: String,
    #[serde(default)]
    pub message: String,
    #[serde(default)]
    pub quote_id: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum NegStatus {
    #[default]
    Open,
    WaitingOnVendor,
    WaitingOnOwner,
    Agreed,
    Walked,
}

/// A negotiation thread with one party over one package.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
pub struct Negotiation {
    pub id: String,
    pub party_id: String,
    pub package_id: String,
    #[serde(default)]
    pub status: NegStatus,
    /// Our target price and walk-away price.
    #[serde(default)]
    pub target_cents: Option<Cents>,
    #[serde(default)]
    pub walk_away_cents: Option<Cents>,
    #[serde(default)]
    pub rounds: Vec<Round>,
    #[serde(default)]
    pub notes: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum TaskStatus {
    #[default]
    NotStarted,
    InProgress,
    Blocked,
    Done,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
pub struct Dep {
    pub task_id: String,
    /// Lag in working days after the predecessor finishes (negative = overlap).
    #[serde(default)]
    pub lag_days: i32,
    /// Soft deps can be overlapped if needed; hard deps are physical/code constraints.
    #[serde(default = "d_true")]
    pub hard: bool,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
pub struct Task {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub trade: String,
    #[serde(default)]
    pub package_id: Option<String>,
    #[serde(default)]
    pub party_id: Option<String>,
    /// Working days of on-site work.
    pub duration_days: u32,
    /// Working days to procure materials/permits before the task can start.
    #[serde(default)]
    pub lead_days: u32,
    /// What is being procured during lead time.
    #[serde(default)]
    pub lead_item: String,
    #[serde(default)]
    pub deps: Vec<Dep>,
    #[serde(default)]
    pub status: TaskStatus,
    #[serde(default)]
    pub percent: u8,
    #[serde(default)]
    pub actual_start: Option<Date>,
    #[serde(default)]
    pub actual_end: Option<Date>,
    /// Hard "not before" constraint (e.g. contractor availability).
    #[serde(default)]
    pub not_before: Option<Date>,
    /// This task is an inspection / approval gate (nothing downstream may start until Done).
    #[serde(default)]
    pub inspection: bool,
    /// Procurement: the task's duration is delivery time after the order is placed on its start date.
    #[serde(default)]
    pub order: bool,
    #[serde(default)]
    pub plan_refs: Vec<String>,
    #[serde(default)]
    pub notes: String,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Low,
    #[default]
    Medium,
    High,
    Critical,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum IssueStatus {
    #[default]
    Open,
    InProgress,
    Resolved,
    Closed,
}

/// A defect / punch item / question pinned to an element and/or a point in 3D.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
pub struct Issue {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub detail: String,
    #[serde(default)]
    pub severity: Severity,
    #[serde(default)]
    pub status: IssueStatus,
    #[serde(default)]
    pub assignee: Option<String>,
    #[serde(default)]
    pub element_id: Option<String>,
    /// Position in plan inches (x, y, z up).
    #[serde(default)]
    pub pos: Option<[f64; 3]>,
    #[serde(default)]
    pub photos: Vec<String>,
    #[serde(default)]
    pub opened: Option<Date>,
    #[serde(default)]
    pub due: Option<Date>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum RfiStatus {
    #[default]
    Open,
    Answered,
    Closed,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
pub struct Rfi {
    pub id: String,
    pub question: String,
    pub to_party: String,
    #[serde(default)]
    pub asked: Option<Date>,
    #[serde(default)]
    pub due: Option<Date>,
    #[serde(default)]
    pub answer: String,
    #[serde(default)]
    pub status: RfiStatus,
    #[serde(default)]
    pub package_id: Option<String>,
    #[serde(default)]
    pub impacts_cost: bool,
    #[serde(default)]
    pub impacts_schedule: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ChangeStatus {
    #[default]
    Proposed,
    Approved,
    Rejected,
    Done,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
pub struct ChangeOrder {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub party_id: String,
    #[serde(default)]
    pub package_id: Option<String>,
    #[serde(default)]
    pub delta_cents: Cents,
    #[serde(default)]
    pub delta_days: i32,
    #[serde(default)]
    pub reason: String,
    #[serde(default)]
    pub status: ChangeStatus,
    #[serde(default)]
    pub date: Option<Date>,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
pub struct Risk {
    pub id: String,
    pub title: String,
    /// 1..5
    #[serde(default)]
    pub likelihood: u8,
    #[serde(default)]
    pub impact: u8,
    #[serde(default)]
    pub mitigation: String,
    #[serde(default)]
    pub owner: String,
    #[serde(default)]
    pub trade: String,
    #[serde(default)]
    pub open: bool,
}

impl Risk {
    pub fn score(&self) -> u32 { self.likelihood as u32 * self.impact as u32 }
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
pub struct Decision {
    pub id: String,
    pub date: Date,
    pub title: String,
    #[serde(default)]
    pub why: String,
    #[serde(default)]
    pub by: String,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
pub struct Payment {
    pub id: String,
    pub party_id: String,
    #[serde(default)]
    pub package_id: Option<String>,
    pub label: String,
    pub amount_cents: Cents,
    #[serde(default)]
    pub due: Option<Date>,
    #[serde(default)]
    pub paid: Option<Date>,
    /// Lien waiver received for this payment.
    #[serde(default)]
    pub waiver: bool,
}

/// A photo or document reference. The bytes live in blob storage under `key`.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
pub struct Attachment {
    pub id: String,
    pub name: String,
    pub key: String,
    #[serde(default)]
    pub mime: String,
    #[serde(default)]
    pub element_id: Option<String>,
    #[serde(default)]
    pub party_id: Option<String>,
    #[serde(default)]
    pub date: Option<Date>,
    #[serde(default)]
    pub note: String,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
pub struct OpRecord {
    pub rev: u64,
    pub actor: String,
    pub at: String,
    pub op: serde_json::Value,
    pub summary: String,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Project {
    pub schema: u32,
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub address: String,
    #[serde(default)]
    pub owner: String,
    #[serde(default)]
    pub description: String,
    /// "Today" as last supplied by the caller; schedule math is relative to this.
    pub today: Date,
    pub start_date: Date,
    #[serde(default)]
    pub target_end: Option<Date>,
    /// Overall budget in cents.
    #[serde(default)]
    pub budget_cents: Cents,
    #[serde(default)]
    pub contingency_pct: f64,
    #[serde(default)]
    pub rev: u64,
    #[serde(default)]
    pub counters: BTreeMap<String, u32>,
    #[serde(default)]
    pub parties: Vec<Party>,
    #[serde(default)]
    pub interactions: Vec<Interaction>,
    #[serde(default)]
    pub packages: Vec<ScopePackage>,
    #[serde(default)]
    pub understandings: Vec<Understanding>,
    #[serde(default)]
    pub quotes: Vec<Quote>,
    #[serde(default)]
    pub negotiations: Vec<Negotiation>,
    #[serde(default)]
    pub tasks: Vec<Task>,
    #[serde(default)]
    pub issues: Vec<Issue>,
    #[serde(default)]
    pub rfis: Vec<Rfi>,
    #[serde(default)]
    pub changes: Vec<ChangeOrder>,
    #[serde(default)]
    pub risks: Vec<Risk>,
    #[serde(default)]
    pub decisions: Vec<Decision>,
    #[serde(default)]
    pub payments: Vec<Payment>,
    #[serde(default)]
    pub attachments: Vec<Attachment>,
    #[serde(default)]
    pub plan: Plan,
    #[serde(default)]
    pub history: Vec<OpRecord>,
}

impl Project {
    pub fn new(id: &str, name: &str, today: Date) -> Project {
        Project {
            schema: SCHEMA_VERSION,
            id: id.into(),
            name: name.into(),
            address: String::new(),
            owner: String::new(),
            description: String::new(),
            today,
            start_date: today.add_days(14).next_workday_on_or_after(),
            target_end: None,
            budget_cents: 0,
            contingency_pct: 10.0,
            rev: 0,
            counters: BTreeMap::new(),
            parties: vec![],
            interactions: vec![],
            packages: vec![],
            understandings: vec![],
            quotes: vec![],
            negotiations: vec![],
            tasks: vec![],
            issues: vec![],
            rfis: vec![],
            changes: vec![],
            risks: vec![],
            decisions: vec![],
            payments: vec![],
            attachments: vec![],
            plan: Plan::default(),
            history: vec![],
        }
    }

    /// Next id for a prefix, e.g. next_id("P") -> "P-001".
    pub fn next_id(&mut self, prefix: &str) -> String {
        let n = self.counters.entry(prefix.to_string()).or_insert(0);
        *n += 1;
        format!("{prefix}-{:03}", *n)
    }

    pub fn party(&self, id: &str) -> Option<&Party> { self.parties.iter().find(|p| p.id == id) }
    pub fn package(&self, id: &str) -> Option<&ScopePackage> { self.packages.iter().find(|p| p.id == id) }
    pub fn quote(&self, id: &str) -> Option<&Quote> { self.quotes.iter().find(|p| p.id == id) }
    pub fn task(&self, id: &str) -> Option<&Task> { self.tasks.iter().find(|p| p.id == id) }

    pub fn party_name(&self, id: &str) -> String {
        self.party(id).map(|p| p.name.clone()).unwrap_or_else(|| id.to_string())
    }
    pub fn understanding(&self, party: &str, package: &str) -> Option<&Understanding> {
        self.understandings.iter().find(|u| u.party_id == party && u.package_id == package)
    }
}

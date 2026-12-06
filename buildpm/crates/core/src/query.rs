//! Read API plus the unified tool dispatcher used by WASM, HTTP, MCP and the CLI.
use crate::catalog;
use crate::mesh;
use crate::model::*;
use crate::negotiate;
use crate::ops::{self, BatchResult, Ctx, Op};
use crate::plan::{self, SvgOpts};
use crate::quotes;
use crate::schedule;
use crate::scope;
use crate::templates;
use crate::util::{money, money_round, norm, Date};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Action {
    /// 1 = do today, 2 = this week, 3 = soon.
    pub priority: u8,
    pub kind: String,
    pub text: String,
    pub party: Option<String>,
    pub package: Option<String>,
    /// A ready-to-run tool call that would make progress.
    pub suggest: Option<Value>,
}

fn act(priority: u8, kind: &str, text: String, party: Option<&str>, package: Option<&str>, suggest: Option<Value>) -> Action {
    Action { priority, kind: kind.into(), text, party: party.map(String::from), package: package.map(String::from), suggest }
}

pub fn next_actions(p: &Project) -> Vec<Action> {
    let mut a: Vec<Action> = vec![];
    let sched = schedule::compute(p).ok();
    let today = p.today;
    // follow-ups due
    for i in p.interactions.iter().filter(|i| i.follow_up_on.is_some() && !i.follow_up_done) {
        let due = i.follow_up_on.unwrap();
        if due <= today.add_days(2) {
            let over = today.0 - due.0;
            let name = p.party_name(&i.party_id);
            a.push(act(if over >= 0 { 1 } else { 2 }, "follow_up", format!("Follow up with {name}{}: {}", if over > 0 { format!(" ({over} days overdue)") } else if over == 0 { " (due today)".into() } else { String::new() }, i.summary), Some(&i.party_id), i.package_id.as_deref(), Some(json!({"tool":"draft","args":{"kind":"followup","party":i.party_id}}))));
        }
    }
    // packages: figure out urgency from the schedule
    let start_of = |pkg: &str| -> Option<Date> {
        sched.as_ref().and_then(|s| s.rows.iter().filter(|r| p.task(&r.task_id).and_then(|t| t.package_id.as_deref()) == Some(pkg)).filter(|r| r.status == TaskStatus::NotStarted).map(|r| r.start).min())
    };
    for pkg in &p.packages {
        let accepted = p.quotes.iter().any(|q| q.package_id == pkg.id && q.status == QuoteStatus::Accepted);
        if accepted { continue; }
        let has_tasks = p.tasks.iter().any(|t| t.package_id.as_deref() == Some(pkg.id.as_str()) && t.status != TaskStatus::Done);
        if !has_tasks { continue; }
        let start = start_of(&pkg.id);
        let days_to_start = start.map(|s| s.0 - today.0);
        let live = quotes::live_quotes(p, &pkg.id).into_iter().filter(|q| !matches!(q.status, QuoteStatus::Rejected | QuoteStatus::Expired)).count();
        let candidates: Vec<&Party> = p.parties.iter().filter(|x| !x.archived && x.status != PartyStatus::Declined && x.trades.iter().any(|t| *t == pkg.trade)).collect();
        let urgent = days_to_start.map_or(false, |d| d <= 30);
        let pr = if days_to_start.map_or(false, |d| d <= 14) { 1 } else if urgent { 2 } else { 3 };
        if candidates.is_empty() {
            a.push(act(pr, "find_contractors", format!("Find {} contractors for '{}' (none in directory){}", pkg.trade, pkg.title, start.map(|s| format!("; work starts about {s}")).unwrap_or_default()), None, Some(&pkg.id), Some(json!({"tool":"add_party","args":{"name":"","trades":[pkg.trade]}}))));
            continue;
        }
        // brief candidates who have not been briefed
        for c in &candidates {
            if c.status >= PartyStatus::Contacted && c.status < PartyStatus::Hired {
                let u = p.understanding(&c.id, &pkg.id);
                if u.is_none() {
                    a.push(act(pr + 0, "brief_scope", format!("Send {} the scope for '{}' so their quote is comparable", c.name, pkg.title), Some(&c.id), Some(&pkg.id), Some(json!({"tool":"draft","args":{"kind":"scope_brief","party":c.id,"package":pkg.id}}))));
                } else if u.map_or(false, |u| u.briefed_version < pkg.version) {
                    a.push(act(pr, "rebrief_scope", format!("{}'s scope for '{}' is out of date (scope v{} vs briefed v{})", c.name, pkg.title, pkg.version, u.unwrap().briefed_version), Some(&c.id), Some(&pkg.id), Some(json!({"tool":"draft","args":{"kind":"scope_brief","party":c.id,"package":pkg.id}}))));
                }
            }
            if c.status == PartyStatus::Prospect {
                a.push(act(pr.max(2), "contact", format!("Contact {} about '{}'", c.name, pkg.title), Some(&c.id), Some(&pkg.id), Some(json!({"tool":"draft","args":{"kind":"scope_brief","party":c.id,"package":pkg.id}}))));
            }
        }
        if live < 3 && pkg.budget.map_or(true, |(_, hi)| hi >= 500_000) {
            let need = 3 - live;
            if candidates.len() < 3 {
                a.push(act(pr, "more_candidates", format!("'{}' has {} quote(s) and only {} candidate(s): add more contractors (target 3 quotes)", pkg.title, live, candidates.len()), None, Some(&pkg.id), None));
            } else {
                a.push(act(pr.max(2), "chase_quotes", format!("Need {need} more quote(s) for '{}'", pkg.title), None, Some(&pkg.id), None));
            }
        }
        if live >= 2 {
            if let Some(c) = quotes::compare(p, &pkg.id) {
                let best = c.rows.iter().find(|r| r.rank == 1);
                let in_neg = p.negotiations.iter().any(|n| n.package_id == pkg.id && !matches!(n.status, NegStatus::Walked));
                if let Some(b) = best {
                    if !in_neg && !matches!(b.status, QuoteStatus::Rejected) {
                        a.push(act(pr, "negotiate", format!("Compare and counter on '{}': {} leads at {} leveled", pkg.title, b.party_name, money(b.leveled_cents)), Some(&b.party_id), Some(&pkg.id), Some(json!({"tool":"draft","args":{"kind":"counteroffer","quote":b.quote_id,"strategy":"price"}}))));
                    }
                }
            }
        }
    }
    // clarifications: quotes with uncovered requirements / mismatches
    for pkg in &p.packages {
        if let Some(cov) = scope::coverage(p, &pkg.id) {
            for r in cov.rows.iter().filter(|r| r.mismatches > 0) {
                a.push(act(1, "clarify_mismatch", format!("{} misunderstands {} requirement(s) in '{}': correct it before pricing is trusted", r.party_name, r.mismatches, pkg.title), Some(&r.party_id), Some(&pkg.id), Some(json!({"tool":"draft","args":{"kind":"clarification","party":r.party_id,"package":pkg.id}}))));
            }
        }
        for q in quotes::live_quotes(p, &pkg.id) {
            if matches!(q.status, QuoteStatus::Received | QuoteStatus::Shortlisted) && q.lines.is_empty() && q.lump_sum_cents > 0 {
                a.push(act(2, "itemize", format!("{}'s quote for '{}' is a lump sum: request itemization", p.party_name(&q.party_id), pkg.title), Some(&q.party_id), Some(&pkg.id), Some(json!({"tool":"draft","args":{"kind":"request_itemization","quote":q.id}}))));
            }
            let awarded = p.quotes.iter().any(|x| x.package_id == pkg.id && x.status == QuoteStatus::Accepted);
            if let Some(v) = q.valid_until.filter(|_| !awarded) {
                if matches!(q.status, QuoteStatus::Received | QuoteStatus::Shortlisted | QuoteStatus::Countered) && v <= today.add_days(5) {
                    a.push(act(if v < today { 2 } else { 1 }, "quote_expiry", format!("{}'s quote for '{}' {} {v}", p.party_name(&q.party_id), pkg.title, if v < today { "expired on" } else { "expires" }), Some(&q.party_id), Some(&pkg.id), None));
                }
            }
        }
    }
    // schedule-driven: lead items to order, tasks starting soon without a party
    if let Some(s) = &sched {
        for r in &s.rows {
            if r.status != TaskStatus::NotStarted { continue; }
            let t0 = p.task(&r.task_id).unwrap();
            if t0.order {
                let days = r.start.0 - today.0;
                if days <= 10 && r.waiting_on.is_empty() {
                    a.push(act(if days <= 3 { 1 } else { 2 }, "order", format!("Place order by {}{}: {} ({} working days delivery; needed on site by {})", r.start, if days < 0 { " (OVERDUE: will slip the schedule)" } else { "" }, if r.lead_item.is_empty() { r.name.clone() } else { r.lead_item.clone() }, t0.duration_days, r.end.add_workdays(1)), r.party_id.as_deref(), None, None));
                }
            } else if let Some(ob) = r.order_by {
                let days = ob.0 - today.0;
                if days <= 10 {
                    a.push(act(if days <= 3 { 1 } else { 2 }, "book", format!("Book '{}' by {ob}: needs lead time before its {} start{}", r.name, r.start, if r.lead_item.is_empty() { String::new() } else { format!(" ({})", r.lead_item) }), r.party_id.as_deref(), None, None));
                }
            }
            let days = r.start.0 - today.0;
            let t = p.task(&r.task_id).unwrap();
            let pkg_has_action = t.package_id.as_ref().map_or(false, |k| a.iter().any(|x| x.package.as_deref() == Some(k.as_str()) && !matches!(x.kind.as_str(), "hire" | "quote_expiry")) || a.iter().any(|x| x.kind == "hire" && x.package.as_ref() == Some(k)));
            if t.party_id.is_none() && t.package_id.is_some() && (days <= 45 || r.order_by.map_or(false, |ob| ob.0 - today.0 <= 30)) && !pkg_has_action && !matches!(t.trade.as_str(), "owner" | "inspector" | "supplier") {
                let pk = t.package_id.clone().unwrap();
                let best = quotes::compare(p, &pk).and_then(|c| c.rows.iter().filter(|q| !q.expired && matches!(q.status, QuoteStatus::Received | QuoteStatus::Shortlisted | QuoteStatus::Countered)).min_by_key(|q| q.rank).map(|q| (q.quote_id.clone(), q.party_name.clone(), q.leveled_cents)));
                let pr = if days <= 7 { 1 } else { 2 };
                match best {
                    Some((qid, who, cents)) => a.push(act(pr, "hire", format!("Award '{}' (starts {}, {} days): best live quote is {} from {} ({} leveled). Run compare_quotes, then accept_quote", r.name, r.start, days, qid, who, crate::util::money(cents)), None, Some(&pk), Some(json!({"tool":"compare_quotes","args":{"package":pk}})))),
                    None => a.push(act(pr, "hire", format!("No contractor assigned to '{}' which starts {} ({} days) and no live quote (all expired or none): ask the parties for refreshed quotes", r.name, r.start, days), None, Some(&pk), None)),
                }
            }
            if r.inspection && days <= 7 && days >= 0 && r.waiting_on.is_empty() {
                a.push(act(2, "inspection", format!("Schedule inspection '{}' for {}", r.name, r.start), None, None, None));
            }
        }
        for c in &s.conflicts { a.push(act(2, "conflict", c.clone(), None, None, None)); }
        for w in &s.warnings { a.push(act(2, "schedule_warning", w.clone(), None, None, None)); }
        for r in s.rows.iter().filter(|r| r.late) {
            a.push(act(1, "late", format!("'{}' is running late (planned {}→{})", r.name, r.start, r.end), r.party_id.as_deref(), None, None));
        }
    }
    // rfis, issues, payments
    for r in p.rfis.iter().filter(|r| r.status == RfiStatus::Open) {
        if r.due.map_or(false, |d| d <= today) {
            a.push(act(1, "rfi_overdue", format!("RFI {} to {} is overdue: {}", r.id, p.party_name(&r.to_party), r.question), Some(&r.to_party), None, Some(json!({"tool":"draft","args":{"kind":"rfi","quote":r.id,"party":r.to_party}}))));
        }
    }
    for i in p.issues.iter().filter(|i| matches!(i.status, IssueStatus::Open | IssueStatus::InProgress) && i.severity >= Severity::High) {
        a.push(act(1, "issue", format!("{} issue {}: {}", format!("{:?}", i.severity).to_lowercase(), i.id, i.title), i.assignee.as_deref(), None, None));
    }
    for pay in p.payments.iter().filter(|x| x.paid.is_none() && x.due.map_or(false, |d| d <= today.add_days(3))) {
        a.push(act(2, "payment_due", format!("Payment due {}: {} to {} ({}). Verify milestone and get a lien waiver", pay.due.unwrap(), money(pay.amount_cents), p.party_name(&pay.party_id), pay.label), Some(&pay.party_id), None, Some(json!({"tool":"mark_paid","args":{"payment":pay.id,"waiver":true}}))));
    }
    for pay in p.payments.iter().filter(|x| x.paid.is_some() && !x.waiver) {
        a.push(act(3, "waiver_missing", format!("No lien waiver for paid '{}' to {}", pay.label, p.party_name(&pay.party_id)), Some(&pay.party_id), None, None));
    }
    for f in p.plan.validate().into_iter().filter(|f| f.severity == "error") {
        a.push(act(1, "plan_error", f.message, None, None, None));
    }
    for ch in p.changes.iter().filter(|c| c.status == ChangeStatus::Proposed) {
        a.push(act(2, "change_pending", format!("Decide on change order {}: {} ({})", ch.id, ch.title, money(ch.delta_cents)), Some(&ch.party_id), None, None));
    }
    a.sort_by_key(|x| x.priority);
    a
}

pub fn brief(p: &Project) -> Value {
    let sched = schedule::compute(p);
    let bud = quotes::budget(p);
    let acts = next_actions(p);
    let total = p.tasks.len();
    let done = p.tasks.iter().filter(|t| t.status == TaskStatus::Done).count();
    let inprog: Vec<String> = p.tasks.iter().filter(|t| t.status == TaskStatus::InProgress).map(|t| format!("{} ({}%)", t.name, t.percent)).collect();
    let pipeline: Vec<Value> = [PartyStatus::Prospect, PartyStatus::Contacted, PartyStatus::SiteVisit, PartyStatus::Quoted, PartyStatus::Negotiating, PartyStatus::Hired, PartyStatus::Complete, PartyStatus::Declined]
        .iter().map(|s| json!({"status": serde_json::to_value(s).unwrap_or(Value::Null), "count": p.parties.iter().filter(|x| x.status == *s && !x.archived).count()})).collect();
    let open_risks: Vec<Value> = { let mut r: Vec<&Risk> = p.risks.iter().filter(|r| r.open).collect(); r.sort_by_key(|r| std::cmp::Reverse(r.score())); r.into_iter().take(5).map(|r| json!({"id": r.id, "title": r.title, "score": r.score(), "mitigation": r.mitigation})).collect() };
    let findings = p.plan.validate();
    let (end, cp) = match &sched { Ok(s) => (Some(s.end.to_string()), s.critical_path.clone()), Err(_) => (None, vec![]) };
    json!({
        "project": {"id": p.id, "name": p.name, "address": p.address, "today": p.today, "rev": p.rev, "owner": p.owner},
        "progress": {"tasks_done": done, "tasks_total": total, "percent": if total == 0 { 0 } else { done * 100 / total }, "in_progress": inprog},
        "schedule": {"projected_finish": end, "target_end": p.target_end, "critical_path": cp, "error": sched.as_ref().err().cloned(), "conflicts": sched.as_ref().map(|s| s.conflicts.clone()).unwrap_or_default()},
        "budget": {"budget": money_round(bud.budget_cents), "forecast": money_round(bud.forecast_cents), "committed": money_round(bud.committed_cents), "paid": money_round(bud.paid_cents), "remaining": money_round(bud.remaining_cents), "pending_changes": money_round(bud.pending_changes_cents)},
        "pipeline": pipeline,
        "counts": {"parties": p.parties.len(), "packages": p.packages.len(), "quotes": p.quotes.len(), "open_issues": p.issues.iter().filter(|i| matches!(i.status, IssueStatus::Open | IssueStatus::InProgress)).count(), "open_rfis": p.rfis.iter().filter(|r| r.status == RfiStatus::Open).count()},
        "plan": {"floor_sqft": (p.plan.floor_area_sqft() * 10.0).round() / 10.0, "errors": findings.iter().filter(|f| f.severity == "error").count(), "warnings": findings.iter().filter(|f| f.severity == "warn").count()},
        "top_risks": open_risks,
        "next_actions": acts.iter().take(12).collect::<Vec<_>>(),
        "next_action_count": acts.len(),
    })
}

pub fn report_md(p: &Project) -> String {
    let b = quotes::budget(p);
    let s = schedule::compute(p).ok();
    let mut o = String::new();
    o.push_str(&format!("# {} — status report\n\n*As of {}* · {}\n\n", p.name, p.today, p.address));
    let done = p.tasks.iter().filter(|t| t.status == TaskStatus::Done).count();
    o.push_str(&format!("## Summary\n- Progress: {done}/{} tasks done\n", p.tasks.len()));
    if let Some(s) = &s {
        o.push_str(&format!("- Projected finish: **{}**{}\n", s.end, p.target_end.map(|t| format!(" (target {t})")).unwrap_or_default()));
        if !s.critical_path.is_empty() {
            let names: Vec<String> = s.critical_path.iter().take(8).map(|id| p.task(id).map(|t| t.name.clone()).unwrap_or_default()).collect();
            o.push_str(&format!("- Critical path: {}{}\n", names.join(" → "), if s.critical_path.len() > 8 { " → …" } else { "" }));
        }
    }
    o.push_str(&format!("- Budget {} · forecast {} · committed {} · paid {} · remaining {}\n\n", money(b.budget_cents), money(b.forecast_cents), money(b.committed_cents), money(b.paid_cents), money(b.remaining_cents)));
    if let Some(s) = &s {
        o.push_str("## Next two weeks\n");
        let horizon = p.today.add_days(14);
        let mut any = false;
        for r in s.rows.iter().filter(|r| r.status != TaskStatus::Done && r.start <= horizon) {
            any = true;
            o.push_str(&format!("- {} → {} **{}** ({}){}{}\n", r.start, r.end, r.name, r.party_id.as_deref().map(|x| p.party_name(x)).unwrap_or_else(|| "unassigned".into()), if r.critical { " · critical" } else { "" }, r.order_by.map(|d| format!(" · order by {d}")).unwrap_or_default()));
        }
        if !any { o.push_str("- Nothing scheduled.\n"); }
        o.push('\n');
    }
    o.push_str("## Decisions and actions needed\n");
    let acts = next_actions(p);
    if acts.is_empty() { o.push_str("- None.\n"); }
    for a in acts.iter().take(15) { o.push_str(&format!("- [P{}] {}\n", a.priority, a.text)); }
    o.push_str("\n## Contractor pipeline\n| Party | Trades | Status | Last contact |\n|---|---|---|---|\n");
    for x in p.parties.iter().filter(|x| !x.archived) {
        let last = p.interactions.iter().filter(|i| i.party_id == x.id).map(|i| i.date).max().map(|d| d.to_string()).unwrap_or("-".into());
        o.push_str(&format!("| {} | {} | {:?} | {} |\n", x.name, x.trades.join(", "), x.status, last));
    }
    o.push_str("\n## Quotes\n");
    for pkg in &p.packages {
        if let Some(c) = quotes::compare(p, &pkg.id) {
            if c.rows.is_empty() { continue; }
            o.push_str(&format!("**{}** — {}\n", pkg.title, c.recommendation));
            for r in &c.rows { o.push_str(&format!("- {}: {} (leveled {}, {:?})\n", r.party_name, money(r.total_cents), money(r.leveled_cents), r.status)); }
        }
    }
    o.push_str("\n## Open issues and RFIs\n");
    let mut none = true;
    for i in p.issues.iter().filter(|i| matches!(i.status, IssueStatus::Open | IssueStatus::InProgress)) { none = false; o.push_str(&format!("- {} {:?}: {}\n", i.id, i.severity, i.title)); }
    for r in p.rfis.iter().filter(|r| r.status == RfiStatus::Open) { none = false; o.push_str(&format!("- {} to {}: {}\n", r.id, p.party_name(&r.to_party), r.question)); }
    if none { o.push_str("- None.\n"); }
    o.push_str("\n## Top risks\n");
    let mut risks: Vec<&Risk> = p.risks.iter().filter(|r| r.open).collect();
    risks.sort_by_key(|r| std::cmp::Reverse(r.score()));
    for r in risks.iter().take(5) { o.push_str(&format!("- ({}) {} — {}\n", r.score(), r.title, r.mitigation)); }
    if risks.is_empty() { o.push_str("- None logged.\n"); }
    o
}

fn s<'a>(a: &'a Value, k: &str) -> Option<&'a str> { a.get(k).and_then(|v| v.as_str()) }

fn party_dossier(p: &Project, id: &str) -> Value {
    let party = p.party(id).unwrap();
    let interactions: Vec<&Interaction> = { let mut v: Vec<&Interaction> = p.interactions.iter().filter(|i| i.party_id == id).collect(); v.sort_by_key(|i| std::cmp::Reverse(i.date)); v };
    let understanding: Vec<Value> = p.understandings.iter().filter(|u| u.party_id == id).filter_map(|u| {
        let pkg = p.package(&u.package_id)?;
        let cov = scope::coverage(p, &pkg.id)?;
        let row = cov.rows.iter().find(|r| r.party_id == id)?;
        let items: Vec<Value> = pkg.requirements.iter().zip(row.cells.iter()).map(|(r, c)| json!({"requirement": r.id, "text": r.text, "grasp": c.grasp, "their_version": c.their_version})).collect();
        Some(json!({"package": pkg.id, "title": pkg.title, "covered": row.covered, "total": row.total, "mismatches": row.mismatches, "stale": row.stale, "extra_assumptions": row.extra_assumptions, "items": items}))
    }).collect();
    let q: Vec<&Quote> = p.quotes.iter().filter(|q| q.party_id == id).collect();
    let negs: Vec<&Negotiation> = p.negotiations.iter().filter(|n| n.party_id == id).collect();
    let tasks: Vec<&str> = p.tasks.iter().filter(|t| t.party_id.as_deref() == Some(id)).map(|t| t.id.as_str()).collect();
    json!({"party": party, "interactions": interactions, "understanding": understanding, "quotes": q, "negotiations": negs, "tasks": tasks})
}

fn resolve_party_arg(p: &Project, args: &Value, key: &str) -> Result<String, String> {
    ops::party_id(p, s(args, key).ok_or_else(|| format!("missing '{key}'"))?)
}
fn resolve_pkg_arg(p: &Project, args: &Value, key: &str) -> Result<String, String> {
    ops::package_id(p, s(args, key).ok_or_else(|| format!("missing '{key}'"))?)
}

pub fn run_query(p: &Project, name: &str, args: &Value) -> Result<Value, String> {
    match name {
        "brief" => Ok(brief(p)),
        "next_actions" => Ok(json!(next_actions(p))),
        "parties" => {
            let trade = s(args, "trade");
            let status = s(args, "status");
            let kind = s(args, "kind");
            let q = s(args, "q").map(norm);
            let list: Vec<Value> = p.parties.iter().filter(|x| !x.archived || args.get("archived").and_then(|v| v.as_bool()).unwrap_or(false))
                .filter(|x| trade.map_or(true, |t| x.trades.iter().any(|y| y == t)))
                .filter(|x| status.map_or(true, |t| format!("{:?}", x.status).to_lowercase() == t))
                .filter(|x| kind.map_or(true, |t| format!("{:?}", x.kind).to_lowercase() == t))
                .filter(|x| q.as_ref().map_or(true, |q| norm(&format!("{} {} {} {}", x.name, x.company, x.notes, x.trades.join(" "))).contains(q.as_str())))
                .map(|x| {
                    let last = p.interactions.iter().filter(|i| i.party_id == x.id).map(|i| i.date).max();
                    let quotes_n = p.quotes.iter().filter(|qq| qq.party_id == x.id).count();
                    json!({"party": x, "last_contact": last, "quotes": quotes_n, "interactions": p.interactions.iter().filter(|i| i.party_id == x.id).count()})
                }).collect();
            Ok(json!(list))
        }
        "party" => { let id = resolve_party_arg(p, args, "party")?; Ok(party_dossier(p, &id)) }
        "packages" => {
            let list: Vec<Value> = p.packages.iter().map(|k| json!({"package": k, "quotes": quotes::live_quotes(p, &k.id).len(), "candidates": p.parties.iter().filter(|x| !x.archived && x.trades.iter().any(|t| *t == k.trade)).count(), "accepted": p.quotes.iter().find(|q| q.package_id == k.id && q.status == QuoteStatus::Accepted).map(|q| q.id.clone())})).collect();
            Ok(json!(list))
        }
        "scope_coverage" => { let id = resolve_pkg_arg(p, args, "package")?; Ok(json!(scope::coverage(p, &id))) }
        "compare_quotes" => { let id = resolve_pkg_arg(p, args, "package")?; Ok(json!(quotes::compare(p, &id))) }
        "advise_counter" => { let q = ops::quote_id(p, s(args, "quote").ok_or("missing 'quote'")?)?; negotiate::advise(p, &q).map(|x| json!(x)).ok_or("cannot advise: quote or package missing".into()) }
        "draft" => {
            let kind = s(args, "kind").ok_or("missing 'kind'")?;
            let party = match s(args, "party") { Some(k) => Some(ops::party_id(p, k)?), None => None };
            let pkg = match s(args, "package") { Some(k) => Some(ops::package_id(p, k)?), None => None };
            let quote = match s(args, "quote") { Some(k) if kind == "rfi" => Some(k.to_string()), Some(k) => Some(ops::quote_id(p, k)?), None => None };
            // convenience: derive party/package from quote
            let (party, pkg) = match (&quote, kind) {
                (Some(qid), k) if k != "rfi" => { let q = p.quote(qid).unwrap(); (party.or(Some(q.party_id.clone())), pkg.or(Some(q.package_id.clone()))) }
                _ => (party, pkg),
            };
            let amount = args.get("amount").and_then(|v| v.as_f64()).map(crate::util::dollars);
            negotiate::draft(p, kind, party.as_deref(), pkg.as_deref(), quote.as_deref(), s(args, "strategy").unwrap_or("price"), s(args, "tone").unwrap_or("friendly"), amount).map(|d| json!(d))
        }
        "schedule" => { let sch = schedule::compute(p)?; Ok(json!(sch)) }
        "what_if" => {
            let tid = ops::task_id(p, s(args, "task").ok_or("missing 'task'")?)?;
            let before = schedule::compute(p)?;
            let mut q = p.clone();
            let t = q.tasks.iter_mut().find(|t| t.id == tid).unwrap();
            if let Some(d) = args.get("delay_days").and_then(|v| v.as_i64()) { t.duration_days = (t.duration_days as i64 + d).max(0) as u32; }
            if let Some(d) = args.get("duration_days").and_then(|v| v.as_u64()) { t.duration_days = d as u32; }
            if let Some(d) = args.get("not_before").and_then(|v| v.as_str()).and_then(Date::parse) { t.not_before = Some(d); }
            let after = schedule::compute(&q)?;
            let moved: Vec<Value> = after.rows.iter().zip(before.rows.iter()).filter(|(a, b)| a.start != b.start || a.end != b.end).map(|(a, b)| json!({"task": a.task_id, "name": a.name, "start": {"from": b.start, "to": a.start}, "end": {"from": b.end, "to": a.end}})).collect();
            Ok(json!({"finish_before": before.end, "finish_after": after.end, "slip_workdays": before.end.workdays_until(after.end), "critical_path_after": after.critical_path, "tasks_moved": moved}))
        }
        "budget" => Ok(json!(quotes::budget(p))),
        "plan_svg" => {
            let opts: SvgOpts = serde_json::from_value(if args.is_null() { json!({}) } else { args.clone() }).map_err(|e| e.to_string())?;
            Ok(json!({"svg": plan::render_svg(&p.plan, &opts)}))
        }
        "scene" => {
            let ab = args.get("as_built").and_then(|v| v.as_bool()).unwrap_or(false);
            let cb = s(args, "color_by").unwrap_or("status");
            Ok(json!(mesh::build_scene(&p.plan, ab, cb)))
        }
        "validate_plan" => Ok(json!(p.plan.validate())),
        "takeoff" => Ok(json!(p.plan.takeoff())),
        "element" => {
            let id = s(args, "id").ok_or("missing 'id'")?;
            let el = match p.plan.find(id) { Some(plan::ElRef::Wall(x)) => json!(x), Some(plan::ElRef::Opening(x)) => json!(x), Some(plan::ElRef::Room(x)) => json!(x), Some(plan::ElRef::Fixture(x)) => json!(x), Some(plan::ElRef::Run(x)) => json!(x), None => return Err(format!("no plan element '{id}'")) };
            let tasks: Vec<&Task> = p.tasks.iter().filter(|t| ops::task_elements(p, t).iter().any(|e| e == id)).collect();
            let issues: Vec<&Issue> = p.issues.iter().filter(|i| i.element_id.as_deref() == Some(id)).collect();
            let atts: Vec<&Attachment> = p.attachments.iter().filter(|a| a.element_id.as_deref() == Some(id)).collect();
            Ok(json!({"element": el, "tasks": tasks, "issues": issues, "attachments": atts, "center": ops::element_center(p, id)}))
        }
        "report" => Ok(json!({"markdown": report_md(p)})),
        "search" => {
            let q = norm(s(args, "q").ok_or("missing 'q'")?);
            let mut hits: Vec<Value> = vec![];
            let mut add = |kind: &str, id: &str, text: String| { if norm(&text).contains(&q) { hits.push(json!({"kind": kind, "id": id, "text": text.chars().take(160).collect::<String>()})); } };
            for x in &p.parties { add("party", &x.id, format!("{} {} {} {}", x.name, x.company, x.notes, x.trades.join(" "))); }
            for x in &p.packages { add("package", &x.id, format!("{} {}", x.title, x.requirements.iter().map(|r| r.text.clone()).collect::<Vec<_>>().join(" "))); }
            for x in &p.tasks { add("task", &x.id, format!("{} {}", x.name, x.notes)); }
            for x in &p.quotes { add("quote", &x.id, format!("{} {} {}", p.party_name(&x.party_id), x.notes, x.lines.iter().map(|l| l.desc.clone()).collect::<Vec<_>>().join(" "))); }
            for x in &p.interactions { add("interaction", &x.id, format!("{} {}", p.party_name(&x.party_id), x.summary)); }
            for x in &p.issues { add("issue", &x.id, format!("{} {}", x.title, x.detail)); }
            for x in &p.rfis { add("rfi", &x.id, format!("{} {}", x.question, x.answer)); }
            for x in &p.decisions { add("decision", &x.id, format!("{} {}", x.title, x.why)); }
            Ok(json!(hits))
        }
        "history" => {
            let n = args.get("limit").and_then(|v| v.as_u64()).unwrap_or(20) as usize;
            let h: Vec<&OpRecord> = p.history.iter().rev().take(n).collect();
            Ok(json!(h))
        }
        "trades" => Ok(json!(templates::TRADES.iter().map(|(k, v)| json!({"key": k, "label": v})).collect::<Vec<_>>())),
        "templates" => Ok(json!(templates::template_names().iter().map(|(k, v)| json!({"name": k, "description": v})).collect::<Vec<_>>())),
        "get" => {
            let c = s(args, "collection").unwrap_or("project");
            Ok(match c {
                "parties" => json!(p.parties), "packages" => json!(p.packages), "quotes" => json!(p.quotes), "tasks" => json!(p.tasks), "issues" => json!(p.issues), "rfis" => json!(p.rfis),
                "changes" => json!(p.changes), "risks" => json!(p.risks), "decisions" => json!(p.decisions), "payments" => json!(p.payments), "interactions" => json!(p.interactions),
                "negotiations" => json!(p.negotiations), "understandings" => json!(p.understandings), "plan" => json!(p.plan), "attachments" => json!(p.attachments),
                "project" => json!(p),
                other => return Err(format!("unknown collection '{other}'")),
            })
        }
        _ => Err(format!("unknown query '{name}'. See the tool catalog.")),
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ToolOutput {
    pub ok: bool,
    /// For queries: the answer. For ops: the batch result.
    pub value: Value,
    pub mutated: bool,
    pub error: Option<String>,
}

/// Unified entry: `name` is an op name or a query name; `args` its arguments.
/// A special tool "batch" takes {"ops":[...]} and applies them atomically.
pub fn call_tool(p: &mut Project, name: &str, args: &Value, ctx: &Ctx) -> ToolOutput {
    let fail = |e: String| ToolOutput { ok: false, value: Value::Null, mutated: false, error: Some(e) };
    if name == "batch" {
        let ops_v = match args.get("ops") { Some(v) => v.clone(), None => return fail("batch needs {\"ops\": [...]}".into()) };
        let ops: Vec<Op> = match serde_json::from_value(ops_v) { Ok(o) => o, Err(e) => return fail(format!("invalid op in batch: {e}")) };
        let r: BatchResult = ops::apply_batch(p, &ops, ctx);
        return ToolOutput { ok: r.ok, mutated: r.ok, error: r.error.clone(), value: json!(r) };
    }
    if catalog::OPS.iter().any(|o| o.0 == name) {
        let mut v = if args.is_object() { args.clone() } else { json!({}) };
        v["op"] = json!(name);
        let op: Op = match serde_json::from_value(v) { Ok(o) => o, Err(e) => return fail(format!("bad arguments for op '{name}': {e}. Example: {}", catalog::OPS.iter().find(|o| o.0 == name).map(|o| o.2).unwrap_or(""))) };
        let r = ops::apply_batch(p, &[op], ctx);
        return ToolOutput { ok: r.ok, mutated: r.ok, error: r.error.clone(), value: json!(r) };
    }
    match run_query(p, name, args) {
        Ok(v) => ToolOutput { ok: true, value: v, mutated: false, error: None },
        Err(e) => fail(e),
    }
}

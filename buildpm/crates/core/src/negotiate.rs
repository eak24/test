//! Negotiation support: advice on a counteroffer and deterministic drafts of every
//! message the owner commonly needs to send. Agents can rewrite the drafts; the numbers
//! and facts in them come from project data.
use crate::model::*;
use crate::quotes;
use crate::scope;
use crate::util::{money, Cents, Date};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Draft {
    pub kind: String,
    pub to: String,
    pub subject: String,
    pub body: String,
    pub notes: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct CounterAdvice {
    pub quote_id: String,
    pub their_cents: Cents,
    pub anchor_cents: Cents,
    pub target_cents: Cents,
    pub walk_away_cents: Cents,
    pub rationale: Vec<String>,
    /// A cheaper comparable bid exists (safe to say so to the vendor, without naming it).
    pub cheaper_bid_exists: bool,
    pub levers: Vec<String>,
}

fn round_to(c: Cents, step: Cents) -> Cents {
    ((c as f64 / step as f64).round() as Cents) * step
}

pub fn advise(p: &Project, quote_id: &str) -> Option<CounterAdvice> {
    let q = p.quote(quote_id)?;
    let pkg = p.package(&q.package_id)?;
    let cmp = quotes::compare(p, &q.package_id)?;
    let theirs = q.total();
    let me = cmp.rows.iter().find(|r| r.quote_id == q.id)?;
    let others: Vec<&quotes::QuoteRow> = cmp
        .rows
        .iter()
        .filter(|r| r.party_id != q.party_id && !matches!(r.status, QuoteStatus::Rejected | QuoteStatus::Expired))
        .collect();
    let best_other = others.iter().map(|r| r.leveled_cents).min();
    let mut rationale = vec![];
    let step = if theirs > 500_000 { 5_000 } else { 1_000 };
    let mut target = (theirs as f64 * 0.93) as Cents;
    let mut walk = theirs;
    if let Some(bo) = best_other {
        if bo < me.leveled_cents {
            let gap = me.leveled_cents - bo;
            rationale.push(format!("A comparable bid is {} lower after leveling ({} vs {}).", money(gap), money(bo), money(me.leveled_cents)));
            target = target.min((bo + theirs) / 2).max((theirs as f64 * 0.85) as Cents);
            walk = (bo as f64 * 1.06) as Cents;
        } else {
            rationale.push("This is already the lowest leveled bid: negotiate terms and scope rather than hammering price.".to_string());
            target = (theirs as f64 * 0.96) as Cents;
            walk = theirs;
        }
    }
    if let Some((lo, hi)) = pkg.budget {
        if hi > 0 {
            rationale.push(format!("Typical range for this package is {}–{}.", money(lo), money(hi)));
            if theirs > hi {
                rationale.push("Quote is above the typical range: strong basis to push for a reduction.".to_string());
                target = target.min(hi);
            } else if theirs < lo {
                rationale.push("Quote is below the typical range: check for omissions before negotiating down.".to_string());
                target = theirs;
                walk = theirs;
            }
        }
    }
    if !me.uncovered.is_empty() {
        rationale.push(format!("The quote does not cover {} requirement(s): ask for these to be included at no extra cost.", me.uncovered.len()));
    }
    if me.allowance_cents > 0 {
        rationale.push(format!("{} is allowances: convert to fixed prices to remove overrun risk.", money(me.allowance_cents)));
    }
    let target = round_to(target, step).min(theirs);
    let anchor = round_to((target as f64 * 0.96) as Cents, step).min(target);
    let walk = walk.max(target);
    let mut levers = vec![];
    if me.deposit_percent > 33.0 || q.milestones.is_empty() {
        levers.push("Payment schedule: 10% deposit (or max 1/3), balance on milestones, 10% retainage until punch list closes.".into());
    }
    levers.push("Timing: offer a flexible start window or a committed start date in exchange for a lower price.".into());
    levers.push("Scope: owner supplies finish materials, or remove optional line items you don't need.".into());
    levers.push("Bundling: offer them an adjacent package (e.g. same trade, other rooms) for a combined discount.".into());
    levers.push("Speed: fast written acceptance and prompt payment on milestones are worth a few percent.".into());
    let cheaper = best_other.map_or(false, |bo| bo < me.leveled_cents);
    Some(CounterAdvice { quote_id: q.id.clone(), cheaper_bid_exists: cheaper, their_cents: theirs, anchor_cents: anchor, target_cents: target, walk_away_cents: walk, rationale, levers })
}

fn greeting(party: &Party) -> String {
    let first = party.name.split_whitespace().next().unwrap_or("there");
    format!("Hi {first},")
}

fn signoff(p: &Project) -> String {
    let who = if p.owner.is_empty() { "Owner".to_string() } else { p.owner.clone() };
    format!("Thanks,\n{who}\n{}", p.address)
}

fn firm(tone: &str) -> bool {
    tone == "firm"
}

/// A scope briefing: send before asking for a quote so that bids are comparable.
pub fn scope_brief(p: &Project, party_id: &str, package_id: &str, tone: &str) -> Option<Draft> {
    let party = p.party(party_id)?;
    let pkg = p.package(package_id)?;
    let mut b = format!("{}\n\nThanks for talking with me about {} at {}. To make sure we are quoting the same job, here is the scope as I understand it (version {}). Please reply item by item: included / not included / assumption.\n\n", greeting(party), pkg.title.to_lowercase(), if p.address.is_empty() { "the house" } else { &p.address }, pkg.version.max(1));
    for (i, r) in pkg.requirements.iter().enumerate() {
        b.push_str(&format!("{}. {}\n", i + 1, r.text));
    }
    if !pkg.exclusions.is_empty() {
        b.push_str("\nNot in this scope (handled by others or by me):\n");
        for e in &pkg.exclusions {
            b.push_str(&format!("- {e}\n"));
        }
    }
    if !pkg.notes.is_empty() {
        b.push_str(&format!("\nNotes: {}\n", pkg.notes));
    }
    b.push_str("\nPlease also include in your quote: itemized pricing (labor and materials separated), anything you assume is excluded, permit and inspection responsibility, payment schedule, your earliest start date and duration, license and insurance numbers, and warranty terms.");
    if firm(tone) {
        b.push_str(" I'm collecting quotes this week and will make a decision shortly after.");
    }
    b.push_str(&format!("\n\n{}", signoff(p)));
    Some(Draft { kind: "scope_brief".into(), to: party.email.clone(), subject: format!("Scope confirmation: {} – {}", pkg.title, p.name), body: b, notes: vec!["Log their reply with record_understanding so scope coverage updates.".into()] })
}

/// Chase the specific requirements a party hasn't confirmed or got wrong.
pub fn clarification(p: &Project, party_id: &str, package_id: &str) -> Option<Draft> {
    let party = p.party(party_id)?;
    let cov = scope::coverage(p, package_id)?;
    let row = cov.rows.iter().find(|r| r.party_id == party_id)?;
    let mut lines = vec![];
    for (c, r) in row.cells.iter().zip(cov.requirements.iter()) {
        match c.grasp {
            Grasp::Mismatch => lines.push(format!("- {} — I understood you were assuming: \"{}\". The scope is as written above; can you confirm your price covers it as written?", r.text, c.their_version)),
            Grasp::NotDiscussed => lines.push(format!("- {} — not yet discussed; is this included?", r.text)),
            Grasp::Assumed => lines.push(format!("- {} — please confirm in writing that this is included.", r.text)),
            Grasp::Excluded => lines.push(format!("- {} — you mentioned it's excluded; who would you expect to do it, and roughly what would it cost to add?", r.text)),
            _ => {}
        }
    }
    if lines.is_empty() {
        return Some(Draft { kind: "clarification".into(), to: party.email.clone(), subject: format!("Scope: all confirmed ({})", cov.title), body: "Nothing outstanding: this party has confirmed every requirement.".into(), notes: vec![] });
    }
    let body = format!("{}\n\nBefore I can compare quotes fairly, I need to close a few open points on {}:\n\n{}\n\nA short reply is fine. If any of these change your price, please send a revised quote showing the difference.\n\n{}", greeting(party), cov.title.to_lowercase(), lines.join("\n"), signoff(p));
    Some(Draft { kind: "clarification".into(), to: party.email.clone(), subject: format!("Open scope points: {}", cov.title), body, notes: vec![format!("{} open of {} requirements", lines.len(), row.total)] })
}

pub fn request_itemization(p: &Project, quote_id: &str) -> Option<Draft> {
    let q = p.quote(quote_id)?;
    let party = p.party(&q.party_id)?;
    let pkg = p.package(&q.package_id)?;
    let body = format!("{}\n\nThank you for the quote for {} ({}). To compare it with other bids and keep change orders clean, could you break it down into: labor vs. materials, each major scope item with its own price (see the numbered scope), allowances called out separately with the assumed unit prices, permit and inspection fees, and any optional items priced separately?\n\nI'd also appreciate your payment schedule by milestone and your estimated start and duration.\n\n{}", greeting(party), pkg.title.to_lowercase(), money(q.total()), signoff(p));
    Some(Draft { kind: "request_itemization".into(), to: party.email.clone(), subject: format!("Itemized breakdown: {}", pkg.title), body, notes: vec![] })
}

/// Counteroffer. `strategy`: "price" | "terms" | "scope" | "timing". `tone`: "friendly" | "firm".
pub fn counteroffer(p: &Project, quote_id: &str, strategy: &str, tone: &str, amount_override: Option<Cents>) -> Option<Draft> {
    let q = p.quote(quote_id)?;
    let party = p.party(&q.party_id)?;
    let pkg = p.package(&q.package_id)?;
    let adv = advise(p, quote_id)?;
    let ask = amount_override.unwrap_or(adv.anchor_cents);
    let mut b = format!("{}\n\nThank you for the quote of {} for {}. I'd like to work with you", greeting(party), money(q.total()), pkg.title.to_lowercase());
    b.push_str(if firm(tone) { " and I'm prepared to decide this week, but the number needs to move." } else { ", and I think we're close." });
    b.push_str("\n\n");
    match strategy {
        "terms" => {
            b.push_str("I can accept your price if we adjust the payment terms to: 10% at signing, then equal draws tied to completed milestones (after rough-in inspection, after drywall, at substantial completion), with 10% held until the punch list is closed and a final lien waiver is delivered. Each draw would be paid within 3 business days of the milestone being verified.");
        }
        "scope" => {
            b.push_str("Here is how I'd like to adjust the scope to land closer to my budget:\n- Include anything marked as not covered in your quote at no extra charge (those items were part of the scope I sent).\n- Convert allowances to fixed prices.\n- I will supply the finish materials myself, so please deduct your materials line for them.\n");
            b.push_str(&format!("With those changes, I can commit at {}.", money(ask)));
        }
        "timing" => {
            b.push_str(&format!("I have flexibility on when you start. If you can pick the start date that works best for your crew within a 3-week window, and commit to it in writing, I'd like to settle at {}.", money(ask)));
        }
        _ => {
            b.push_str(&format!("Based on the scope and the other proposals I've received, I'm looking to commit at {}.", money(ask)));
            if adv.cheaper_bid_exists && firm(tone) {
                b.push_str(" For reference, comparable bids for the same leveled scope are meaningfully lower than your number.");
            }
            b.push_str(" If you can do that, I'll sign this week and can give you a firm start date.");
        }
    }
    b.push_str("\n\nIf there's a version of this that works for you, please send a revised written quote. If you can't get there, I understand and appreciate your time.\n\n");
    b.push_str(&signoff(p));
    let mut notes = vec![format!("Their price {}; anchor {}; target {}; walk-away {}", money(adv.their_cents), money(adv.anchor_cents), money(adv.target_cents), money(adv.walk_away_cents))];
    notes.extend(adv.rationale);
    Some(Draft { kind: format!("counteroffer_{strategy}"), to: party.email.clone(), subject: format!("Re: Quote – {} – {}", pkg.title, p.name), body: b, notes })
}

pub fn followup(p: &Project, party_id: &str, tone: &str) -> Option<Draft> {
    let party = p.party(party_id)?;
    let last = p.interactions.iter().filter(|i| i.party_id == party_id).max_by_key(|i| i.date)?;
    let days = last.date.0.abs_diff(p.today.0);
    let pkg = last.package_id.as_ref().and_then(|id| p.package(id)).map(|x| x.title.to_lowercase()).unwrap_or_else(|| "the project".into());
    let mut b = format!("{}\n\nFollowing up on our {} {} days ago about {}. ", greeting(party), format!("{:?}", last.channel).to_lowercase(), days, pkg);
    if let Some(a) = last.action_items.first() {
        b.push_str(&format!("Last time we left it that: {a}. "));
    }
    b.push_str("Where do things stand on your side? ");
    b.push_str(if firm(tone) { "I'm making decisions on this by the end of the week, so I need your answer by then to keep you in the running." } else { "No rush on a perfect answer, a quick status is plenty." });
    b.push_str(&format!("\n\n{}", signoff(p)));
    Some(Draft { kind: "followup".into(), to: party.email.clone(), subject: format!("Following up: {pkg}"), body: b, notes: vec![format!("Last contact {} ({} days ago)", last.date, days)] })
}

pub fn decline(p: &Project, party_id: &str, package_id: &str) -> Option<Draft> {
    let party = p.party(party_id)?;
    let pkg = p.package(package_id)?;
    let body = format!("{}\n\nThank you for taking the time to quote {}. I've decided to go with another contractor for this work. I appreciate your effort and the quality of your proposal, and I'll keep you in mind for future projects.\n\n{}", greeting(party), pkg.title.to_lowercase(), signoff(p));
    Some(Draft { kind: "decline".into(), to: party.email.clone(), subject: format!("Decision: {}", pkg.title), body, notes: vec![] })
}

pub fn award(p: &Project, quote_id: &str) -> Option<Draft> {
    let q = p.quote(quote_id)?;
    let party = p.party(&q.party_id)?;
    let pkg = p.package(&q.package_id)?;
    let mut b = format!("{}\n\nI'd like to award you {} at {}, per your quote dated {}. Before we start, please send:\n\n1. A written contract or signed proposal reflecting the final scope and price\n2. Certificate of insurance (general liability and workers' comp) naming me as certificate holder\n3. License number\n4. The payment schedule as agreed", greeting(party), pkg.title.to_lowercase(), money(q.total()), q.date);
    if q.permit_included != Some(true) {
        b.push_str("\n5. Who pulls the permit and schedules inspections");
    }
    b.push_str("\n\nFor the schedule, I'd like to confirm a start date and the sequence with the other trades. I'll send you the plan and the upcoming schedule.\n\n");
    b.push_str(&signoff(p));
    Some(Draft { kind: "award".into(), to: party.email.clone(), subject: format!("Award: {} – {}", pkg.title, p.name), body: b, notes: vec!["Remember to mark the quote accepted and supersede the others.".into()] })
}

pub fn rfi(p: &Project, rfi_id: &str) -> Option<Draft> {
    let r = p.rfis.iter().find(|r| r.id == rfi_id)?;
    let party = p.party(&r.to_party)?;
    let due = r.due.map(|d| format!(" Could you reply by {d}?")).unwrap_or_default();
    let body = format!("{}\n\nRFI {}: {}{}{}\n\n{}", greeting(party), r.id, r.question, due,
        if r.impacts_cost || r.impacts_schedule { "\nIf the answer changes cost or schedule, please tell me before proceeding." } else { "" }, signoff(p));
    Some(Draft { kind: "rfi".into(), to: party.email.clone(), subject: format!("RFI {}: {}", r.id, r.question.chars().take(50).collect::<String>()), body, notes: vec![] })
}

pub fn draft(p: &Project, kind: &str, party_id: Option<&str>, package_id: Option<&str>, quote_id: Option<&str>, strategy: &str, tone: &str, amount: Option<Cents>) -> Result<Draft, String> {
    let miss = |what: &str| format!("draft '{kind}' needs {what}");
    let res = match kind {
        "scope_brief" => scope_brief(p, party_id.ok_or_else(|| miss("party"))?, package_id.ok_or_else(|| miss("package"))?, tone),
        "clarification" => clarification(p, party_id.ok_or_else(|| miss("party"))?, package_id.ok_or_else(|| miss("package"))?),
        "request_itemization" => request_itemization(p, quote_id.ok_or_else(|| miss("quote"))?),
        "counteroffer" => counteroffer(p, quote_id.ok_or_else(|| miss("quote"))?, strategy, tone, amount),
        "followup" => followup(p, party_id.ok_or_else(|| miss("party"))?, tone),
        "decline" => decline(p, party_id.ok_or_else(|| miss("party"))?, package_id.ok_or_else(|| miss("package"))?),
        "award" => award(p, quote_id.ok_or_else(|| miss("quote"))?),
        "rfi" => rfi(p, quote_id.ok_or_else(|| miss("rfi id in quote_id"))?),
        _ => return Err(format!("unknown draft kind '{kind}'; use scope_brief, clarification, request_itemization, counteroffer, followup, decline, award, rfi")),
    };
    res.ok_or_else(|| "could not build draft: check the ids exist (and the party has an interaction for followup)".to_string())
}

pub fn days_since(p: &Project, d: Date) -> i32 {
    p.today.0 - d.0
}

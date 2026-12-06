//! Quote comparison and "leveling": making bids comparable by pricing what each omitted.
use crate::model::*;
use crate::scope;
use crate::util::{money, Cents};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct QuoteRow {
    pub quote_id: String,
    pub party_id: String,
    pub party_name: String,
    pub status: QuoteStatus,
    pub date: crate::util::Date,
    pub total_cents: Cents,
    pub allowance_cents: Cents,
    /// Requirements the quote (or the party's confirmed understanding) does not cover.
    pub uncovered: Vec<String>,
    /// Estimated cost to fill the gaps (median of other quotes' per-requirement cost, or 0 if unknown).
    pub gap_cost_cents: Cents,
    pub gap_cost_known: bool,
    /// total + gap cost + 10% of allowances as risk.
    pub leveled_cents: Cents,
    pub deposit_percent: f64,
    pub duration_days: Option<u32>,
    pub lead_days: Option<u32>,
    pub warranty_months: Option<u32>,
    pub flags: Vec<String>,
    pub rank: usize,
    pub expired: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Comparison {
    pub package_id: String,
    pub title: String,
    pub rows: Vec<QuoteRow>,
    pub requirements: Vec<Requirement>,
    /// For each quote id, which requirement ids are covered.
    pub matrix: BTreeMap<String, Vec<String>>,
    pub low_cents: Option<Cents>,
    pub median_cents: Option<Cents>,
    pub high_cents: Option<Cents>,
    pub recommendation: String,
}

fn median(v: &mut Vec<Cents>) -> Option<Cents> {
    if v.is_empty() {
        return None;
    }
    v.sort();
    let n = v.len();
    Some(if n % 2 == 1 { v[n / 2] } else { (v[n / 2 - 1] + v[n / 2]) / 2 })
}

/// Latest, non-superseded quote per party for a package (or all live ones).
pub fn live_quotes<'a>(p: &'a Project, package_id: &str) -> Vec<&'a Quote> {
    let mut v: Vec<&Quote> = p
        .quotes
        .iter()
        .filter(|q| q.package_id == package_id && !matches!(q.status, QuoteStatus::Superseded))
        .collect();
    v.sort_by(|a, b| a.date.cmp(&b.date).then(a.id.cmp(&b.id)));
    // keep the newest per party
    let mut out: Vec<&Quote> = vec![];
    for q in v {
        out.retain(|o| o.party_id != q.party_id);
        out.push(q);
    }
    out
}

pub fn compare(p: &Project, package_id: &str) -> Option<Comparison> {
    let pkg = p.package(package_id)?;
    let quotes = live_quotes(p, package_id);
    let cov = scope::coverage(p, package_id)?;
    // which requirements each quote covers: lines mention them, or the party confirmed them
    let mut matrix: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for q in &quotes {
        let mut covered: Vec<String> = q.lines.iter().flat_map(|l| l.requirement_ids.clone()).collect();
        // A lump sum is a price for "the job": assume it covers everything unless the party said otherwise.
        if q.lines.is_empty() {
            covered = pkg.requirements.iter().map(|r| r.id.clone()).collect();
            for r in &pkg.requirements { let _ = r; }
        }
        if let Some(row) = cov.rows.iter().find(|r| r.party_id == q.party_id) {
            for c in &row.cells {
                if c.grasp.is_covered() {
                    covered.push(c.requirement_id.clone());
                }
            }
            // explicit exclusions override
            for c in &row.cells {
                if matches!(c.grasp, Grasp::Excluded | Grasp::Mismatch) && !q.lines.iter().any(|l| l.requirement_ids.contains(&c.requirement_id)) {
                    covered.retain(|x| *x != c.requirement_id);
                }
            }
        }
        covered.sort();
        covered.dedup();
        matrix.insert(q.id.clone(), covered);
    }
    // per-requirement cost samples from line items that cover exactly one requirement
    let mut per_req: BTreeMap<String, Vec<Cents>> = BTreeMap::new();
    for q in &quotes {
        for l in q.lines.iter().filter(|l| !l.optional && l.requirement_ids.len() == 1) {
            per_req.entry(l.requirement_ids[0].clone()).or_default().push(l.total());
        }
    }
    let req_cost: BTreeMap<String, Cents> = per_req.into_iter().filter_map(|(k, mut v)| median(&mut v).map(|m| (k, m))).collect();
    let mut rows: Vec<QuoteRow> = vec![];
    for q in &quotes {
        let covered = &matrix[&q.id];
        let uncovered: Vec<String> = pkg.requirements.iter().filter(|r| !covered.contains(&r.id)).map(|r| r.id.clone()).collect();
        let mut gap = 0;
        let mut known = true;
        let n_reqs = pkg.requirements.len().max(1) as i64;
        let fallback = pkg.budget.map(|(lo, hi)| (lo + hi) / 2 / n_reqs).unwrap_or(0);
        for r in &uncovered {
            match req_cost.get(r) {
                Some(c) => gap += c,
                None => {
                    known = false;
                    gap += fallback;
                }
            }
        }
        // if the quote is a lump sum and covers few requirements, gap cost is unknowable: use other lump sums scaled
        let total = q.total();
        let deposit = q.milestones.first().map(|m| m.percent).unwrap_or(0.0);
        let mut flags = vec![];
        if q.lines.is_empty() && q.lump_sum_cents > 0 {
            flags.push("Lump sum with no line items: coverage assumed, ask for itemization".to_string());
        }

        if deposit > 33.0 {
            flags.push(format!("Front-loaded: first payment {deposit:.0}% (norm 10-33%)"));
        }
        if q.milestones.is_empty() {
            flags.push("No payment schedule stated".into());
        } else {
            let sum: f64 = q.milestones.iter().map(|m| m.percent).sum();
            if (sum - 100.0).abs() > 0.5 {
                flags.push(format!("Payment milestones add to {sum:.0}%, not 100%"));
            }
        }
        if q.allowance_total() > 0 && total > 0 && q.allowance_total() * 4 > total {
            flags.push(format!("{}% of total is allowances", q.allowance_total() * 100 / total));
        }
        if let Some(party) = p.party(&q.party_id) {
            if party.licensed == Some(false) {
                flags.push("Not licensed".into());
            }
            if party.insured == Some(false) {
                flags.push("No insurance".into());
            }
            if party.licensed.is_none() && party.kind == PartyKind::Contractor {
                flags.push("License not verified".into());
            }
        }
        if q.permit_included == Some(false) {
            flags.push("Permit not included".into());
        }
        if !uncovered.is_empty() {
            flags.push(format!("{} of {} requirements not covered", uncovered.len(), pkg.requirements.len()));
        }
        if q.warranty_months.is_none() {
            flags.push("No warranty stated".into());
        }
        let expired = q.valid_until.map_or(false, |v| v < p.today);
        if expired {
            flags.push("Quote expired".into());
        }
        rows.push(QuoteRow {
            quote_id: q.id.clone(),
            party_id: q.party_id.clone(),
            party_name: p.party_name(&q.party_id),
            status: q.status,
            date: q.date,
            total_cents: total,
            allowance_cents: q.allowance_total(),
            uncovered,
            gap_cost_cents: gap,
            gap_cost_known: known,
            leveled_cents: total + gap + q.allowance_total() / 10,
            deposit_percent: deposit,
            duration_days: q.duration_days,
            lead_days: q.lead_days,
            warranty_months: q.warranty_months,
            flags,
            rank: 0,
            expired,
        });
    }
    // rank by leveled cost, penalising unknown gaps, rejected last
    let mut order: Vec<usize> = (0..rows.len()).collect();
    order.sort_by_key(|&i| {
        let r = &rows[i];
        (matches!(r.status, QuoteStatus::Rejected | QuoteStatus::Expired) as u8, r.leveled_cents)
    });
    for (rank, &i) in order.iter().enumerate() {
        rows[i].rank = rank + 1;
    }
    let mut totals: Vec<Cents> = rows.iter().filter(|r| !matches!(r.status, QuoteStatus::Rejected)).map(|r| r.total_cents).collect();
    let low = totals.iter().min().copied();
    let high = totals.iter().max().copied();
    let med = median(&mut totals);
    let recommendation = match order.first().map(|&i| &rows[i]) {
        None => "No quotes yet. Get at least three for jobs over $5,000.".to_string(),
        Some(best) => {
            let mut s = format!("{} is best on leveled cost ({}", best.party_name, money(best.leveled_cents));
            if best.leveled_cents != best.total_cents {
                s.push_str(&format!(", {} quoted + {} for gaps/allowance risk", money(best.total_cents), money(best.leveled_cents - best.total_cents)));
            }
            s.push(')');
            if rows.len() < 3 {
                s.push_str(". Only fewer than 3 quotes: get more before deciding");
            }
            if !best.flags.is_empty() {
                s.push_str(&format!(". Open items: {}", best.flags.join("; ")));
            }
            s.push('.');
            s
        }
    };
    Some(Comparison { package_id: package_id.into(), title: pkg.title.clone(), rows, requirements: pkg.requirements.clone(), matrix, low_cents: low, median_cents: med, high_cents: high, recommendation })
}

/// Budget view: committed (accepted quotes + approved changes) vs. budget vs. paid.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct BudgetLine {
    pub package_id: String,
    pub title: String,
    pub trade: String,
    pub low_cents: Cents,
    pub high_cents: Cents,
    pub committed_cents: Cents,
    pub best_quote_cents: Cents,
    pub paid_cents: Cents,
    pub status: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Budget {
    pub lines: Vec<BudgetLine>,
    pub budget_cents: Cents,
    pub contingency_cents: Cents,
    pub committed_cents: Cents,
    pub forecast_cents: Cents,
    pub paid_cents: Cents,
    pub approved_changes_cents: Cents,
    pub pending_changes_cents: Cents,
    pub remaining_cents: Cents,
}

pub fn budget(p: &Project) -> Budget {
    let mut lines = vec![];
    let mut committed_total = 0;
    let mut forecast = 0;
    for pkg in &p.packages {
        let accepted: Option<&Quote> = p.quotes.iter().find(|q| q.package_id == pkg.id && q.status == QuoteStatus::Accepted);
        let live = live_quotes(p, &pkg.id);
        let best = live.iter().filter(|q| !matches!(q.status, QuoteStatus::Rejected | QuoteStatus::Expired)).map(|q| q.total()).min().unwrap_or(0);
        let (lo, hi) = pkg.budget.unwrap_or((0, 0));
        let committed = accepted.map(|q| q.total()).unwrap_or(0);
        let paid: Cents = p.payments.iter().filter(|x| x.package_id.as_deref() == Some(pkg.id.as_str()) && x.paid.is_some()).map(|x| x.amount_cents).sum();
        committed_total += committed;
        forecast += if committed > 0 { committed } else if best > 0 { best } else if lo > 0 { (lo + hi) / 2 } else { hi / 3 };
        lines.push(BudgetLine {
            package_id: pkg.id.clone(),
            title: pkg.title.clone(),
            trade: pkg.trade.clone(),
            low_cents: lo,
            high_cents: hi,
            committed_cents: committed,
            best_quote_cents: best,
            paid_cents: paid,
            status: if committed > 0 { "committed".into() } else if best > 0 { "quoted".into() } else { "estimate".into() },
        });
    }
    let approved: Cents = p.changes.iter().filter(|c| matches!(c.status, ChangeStatus::Approved | ChangeStatus::Done)).map(|c| c.delta_cents).sum();
    let pending: Cents = p.changes.iter().filter(|c| c.status == ChangeStatus::Proposed).map(|c| c.delta_cents).sum();
    let paid: Cents = p.payments.iter().filter(|x| x.paid.is_some()).map(|x| x.amount_cents).sum();
    let contingency = (p.budget_cents as f64 * p.contingency_pct / 100.0).round() as Cents;
    let forecast = forecast + approved;
    Budget {
        lines,
        budget_cents: p.budget_cents,
        contingency_cents: contingency,
        committed_cents: committed_total + approved,
        forecast_cents: forecast,
        paid_cents: paid,
        approved_changes_cents: approved,
        pending_changes_cents: pending,
        remaining_cents: p.budget_cents - forecast,
    }
}

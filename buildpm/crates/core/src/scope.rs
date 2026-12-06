//! Scope coverage: how well does each party's understanding match the master scope?
use crate::model::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct CoverageCell {
    pub requirement_id: String,
    pub grasp: Grasp,
    pub their_version: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct CoverageRow {
    pub party_id: String,
    pub party_name: String,
    pub briefed: bool,
    pub stale: bool,
    pub covered: usize,
    pub total: usize,
    pub mismatches: usize,
    pub unknown: usize,
    pub percent: u32,
    pub cells: Vec<CoverageCell>,
    pub extra_assumptions: Vec<String>,
    pub last_contact: Option<crate::util::Date>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Coverage {
    pub package_id: String,
    pub title: String,
    pub requirements: Vec<Requirement>,
    pub rows: Vec<CoverageRow>,
}

/// Parties relevant to a package: everyone with an understanding, a quote or an interaction on it,
/// plus un-contacted parties matching the trade.
pub fn coverage(p: &Project, package_id: &str) -> Option<Coverage> {
    let pkg = p.package(package_id)?;
    let mut party_ids: Vec<String> = vec![];
    let mut add = |id: &str| {
        if !party_ids.iter().any(|x| x == id) {
            party_ids.push(id.to_string());
        }
    };
    for u in p.understandings.iter().filter(|u| u.package_id == package_id) {
        add(&u.party_id);
    }
    for q in p.quotes.iter().filter(|q| q.package_id == package_id) {
        add(&q.party_id);
    }
    for i in p.interactions.iter().filter(|i| i.package_id.as_deref() == Some(package_id)) {
        add(&i.party_id);
    }
    for pt in p.parties.iter().filter(|x| !x.archived && x.trades.iter().any(|t| *t == pkg.trade)) {
        add(&pt.id);
    }
    let rows = party_ids
        .iter()
        .filter_map(|pid| p.party(pid))
        .map(|party| {
            let u = p.understanding(&party.id, package_id);
            let cells: Vec<CoverageCell> = pkg
                .requirements
                .iter()
                .map(|r| {
                    let it = u.and_then(|u| u.items.iter().find(|i| i.requirement_id == r.id));
                    CoverageCell {
                        requirement_id: r.id.clone(),
                        grasp: it.map(|i| i.grasp).unwrap_or(Grasp::NotDiscussed),
                        their_version: it.map(|i| i.their_version.clone()).unwrap_or_default(),
                    }
                })
                .collect();
            let covered = cells.iter().filter(|c| c.grasp.is_covered()).count();
            let mismatches = cells.iter().filter(|c| c.grasp == Grasp::Mismatch).count();
            let unknown = cells.iter().filter(|c| matches!(c.grasp, Grasp::NotDiscussed | Grasp::Assumed)).count();
            let total = cells.len();
            let last_contact = p.interactions.iter().filter(|i| i.party_id == party.id).map(|i| i.date).max();
            CoverageRow {
                party_id: party.id.clone(),
                party_name: party.name.clone(),
                briefed: u.is_some(),
                stale: u.map_or(false, |u| u.briefed_version < pkg.version),
                covered,
                total,
                mismatches,
                unknown,
                percent: if total == 0 { 100 } else { (covered * 100 / total) as u32 },
                cells,
                extra_assumptions: u.map(|u| u.extra_assumptions.clone()).unwrap_or_default(),
                last_contact,
            }
        })
        .collect();
    Some(Coverage { package_id: pkg.id.clone(), title: pkg.title.clone(), requirements: pkg.requirements.clone(), rows })
}

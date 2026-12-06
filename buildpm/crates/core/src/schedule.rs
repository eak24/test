//! Critical-path scheduling over working days, with procurement lead times, inspection
//! gates, contractor availability (accepted quotes) and actual progress.
use crate::model::*;
use crate::util::Date;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Working-day index of a date (weekend dates map to the following Monday).
pub fn wd_index(d: Date) -> i32 {
    let m = d.0 + 3;
    let week = m.div_euclid(7);
    let dow = m.rem_euclid(7);
    if dow >= 5 { (week + 1) * 5 } else { week * 5 + dow }
}

pub fn wd_date(i: i32) -> Date {
    let week = i.div_euclid(5);
    let dow = i.rem_euclid(5);
    Date(week * 7 + dow - 3)
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Row {
    pub task_id: String,
    pub name: String,
    pub trade: String,
    pub party_id: Option<String>,
    pub start: Date,
    /// Last working day of the task (== start for a zero-length milestone).
    pub end: Date,
    pub duration_days: u32,
    pub float_days: i32,
    pub critical: bool,
    /// Latest date a material/permit order must be placed to meet the start date.
    pub order_by: Option<Date>,
    pub lead_item: String,
    pub waiting_on: Vec<String>,
    pub late: bool,
    pub status: TaskStatus,
    pub percent: u8,
    pub inspection: bool,
    /// Why the start is where it is: "dep:T-003", "lead", "party:P-001", "start", "today", "actual".
    pub driver: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Schedule {
    pub rows: Vec<Row>,
    pub start: Date,
    pub end: Date,
    pub total_workdays: i32,
    pub critical_path: Vec<String>,
    pub conflicts: Vec<String>,
    pub warnings: Vec<String>,
}

pub fn compute(p: &Project) -> Result<Schedule, String> {
    let n = p.tasks.len();
    let idx_of: BTreeMap<&str, usize> = p.tasks.iter().enumerate().map(|(i, t)| (t.id.as_str(), i)).collect();
    let mut warnings = vec![];
    for t in &p.tasks {
        for d in &t.deps {
            if !idx_of.contains_key(d.task_id.as_str()) {
                warnings.push(format!("{} depends on unknown task {}", t.id, d.task_id));
            }
        }
    }
    // topological order (Kahn)
    let mut indeg = vec![0usize; n];
    let mut succ: Vec<Vec<(usize, i32)>> = vec![vec![]; n];
    for (i, t) in p.tasks.iter().enumerate() {
        for d in &t.deps {
            if let Some(&j) = idx_of.get(d.task_id.as_str()) {
                indeg[i] += 1;
                succ[j].push((i, d.lag_days));
            }
        }
    }
    let mut queue: Vec<usize> = (0..n).filter(|&i| indeg[i] == 0).collect();
    let mut order = vec![];
    while let Some(i) = queue.pop() {
        order.push(i);
        for &(s, _) in &succ[i] {
            indeg[s] -= 1;
            if indeg[s] == 0 {
                queue.push(s);
            }
        }
    }
    if order.len() != n {
        let stuck: Vec<String> = (0..n).filter(|i| !order.contains(i)).map(|i| p.tasks[i].id.clone()).collect();
        return Err(format!("dependency cycle among tasks: {}", stuck.join(", ")));
    }
    let today = wd_index(p.today);
    let proj_start = wd_index(p.start_date).max(if p.tasks.iter().any(|t| t.status != TaskStatus::NotStarted) { i32::MIN } else { today });
    let mut es = vec![0i32; n];
    let mut ef = vec![0i32; n];
    let mut driver = vec![String::new(); n];
    for &i in &order {
        let t = &p.tasks[i];
        let dur = t.duration_days as i32;
        match t.status {
            TaskStatus::Done => {
                let s = t.actual_start.map(wd_index).unwrap_or(today);
                let e = t.actual_end.map(|d| wd_index(d) + 1).unwrap_or(s.max(today));
                es[i] = s;
                ef[i] = e.max(s);
                driver[i] = "actual".into();
                continue;
            }
            TaskStatus::InProgress => {
                let s = t.actual_start.map(wd_index).unwrap_or(today);
                let remaining = (((dur as f64) * (100 - t.percent.min(100)) as f64) / 100.0).ceil() as i32;
                let remaining = remaining.max(1);
                es[i] = s;
                ef[i] = (today + remaining).max(s + 1);
                driver[i] = "actual".into();
                continue;
            }
            _ => {}
        }
        let mut start = proj_start.max(today);
        driver[i] = if start == today { "today".into() } else { "start".into() };
        if wd_index(p.start_date) > start {
            start = wd_index(p.start_date);
            driver[i] = "start".into();
        }
        // procurement lead: orders placed today
        if t.lead_days > 0 && today + t.lead_days as i32 > start {
            start = today + t.lead_days as i32;
            driver[i] = "lead".into();
        }
        if let Some(nb) = t.not_before {
            if wd_index(nb) > start {
                start = wd_index(nb);
                driver[i] = "not_before".into();
            }
        }
        if let Some(pid) = &t.party_id {
            if let Some(af) = p.party(pid).and_then(|x| x.available_from) {
                if wd_index(af) > start {
                    start = wd_index(af);
                    driver[i] = format!("party:{pid}");
                }
            }
            // accepted quote: they can start `lead_days` calendar days after today
            if let Some(q) = p.quotes.iter().find(|q| q.party_id == *pid && Some(&q.package_id) == t.package_id.as_ref() && q.status == QuoteStatus::Accepted) {
                if let Some(ld) = q.lead_days {
                    let s = wd_index(p.today.add_days(ld as i32));
                    if s > start {
                        start = s;
                        driver[i] = format!("party:{pid}");
                    }
                }
            }
        }
        for d in &t.deps {
            if let Some(&j) = idx_of.get(d.task_id.as_str()) {
                let cand = ef[j] + d.lag_days;
                if cand > start {
                    start = cand;
                    driver[i] = format!("dep:{}", d.task_id);
                }
            }
        }
        es[i] = start;
        ef[i] = start + dur;
    }
    let proj_end = (0..n).map(|i| ef[i]).max().unwrap_or(0);
    // backward pass
    let mut lf = vec![proj_end; n];
    for &i in order.iter().rev() {
        for &(s, lag) in &succ[i] {
            let ls_s = lf[s] - p.tasks[s].duration_days as i32;
            lf[i] = lf[i].min(ls_s - lag);
        }
    }
    let mut rows = vec![];
    let mut crit = vec![];
    for (i, t) in p.tasks.iter().enumerate() {
        let float = lf[i] - ef[i];
        let finished = t.status == TaskStatus::Done;
        let critical = !finished && float <= 0;
        let start = wd_date(es[i]);
        let end = if ef[i] > es[i] { wd_date(ef[i] - 1) } else { start };
        let waiting_on: Vec<String> = t
            .deps
            .iter()
            .filter(|d| p.task(&d.task_id).map_or(false, |x| x.status != TaskStatus::Done))
            .map(|d| d.task_id.clone())
            .collect();
        let order_by = if t.lead_days > 0 && t.status == TaskStatus::NotStarted { Some(wd_date(es[i] - t.lead_days as i32)) } else { None };
        let late = t.status == TaskStatus::NotStarted && es[i] > 0 && false;
        let _ = late;
        if critical {
            crit.push((es[i], t.id.clone()));
        }
        rows.push(Row {
            task_id: t.id.clone(),
            name: t.name.clone(),
            trade: t.trade.clone(),
            party_id: t.party_id.clone(),
            start,
            end,
            duration_days: t.duration_days,
            float_days: float,
            critical,
            order_by,
            lead_item: t.lead_item.clone(),
            waiting_on,
            late: t.status == TaskStatus::InProgress && wd_index(p.today) > es[i] + t.duration_days as i32,
            status: t.status,
            percent: t.percent,
            inspection: t.inspection,
            driver: driver[i].clone(),
        });
    }
    crit.sort();
    // party conflicts: same party, overlapping ranges
    let mut conflicts = vec![];
    let mut by_party: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, t) in p.tasks.iter().enumerate() {
        if let Some(pid) = &t.party_id {
            by_party.entry(pid.as_str()).or_default().push(i);
        }
    }
    for (pid, v) in by_party {
        for a in 0..v.len() {
            for b in a + 1..v.len() {
                let (x, y) = (v[a], v[b]);
                if p.tasks[x].duration_days > 0 && p.tasks[y].duration_days > 0 && es[x] < ef[y] && es[y] < ef[x] {
                    conflicts.push(format!("{} is double-booked on {} and {} ({} and {} overlap)", p.party_name(pid), p.tasks[x].id, p.tasks[y].id, wd_date(es[x]), wd_date(es[y])));
                }
            }
        }
    }
    if let Some(te) = p.target_end {
        if wd_date((proj_end - 1).max(0)) > te {
            warnings.push(format!("Projected finish {} is after the target {}", wd_date((proj_end - 1).max(0)), te));
        }
    }
    let uniq: BTreeSet<String> = crit.iter().map(|c| c.1.clone()).collect();
    let _ = uniq;
    let first = if n == 0 { p.today } else { wd_date((0..n).map(|i| es[i]).min().unwrap()) };
    Ok(Schedule {
        rows,
        start: first,
        end: if n == 0 { p.today } else { wd_date((proj_end - 1).max(0)) },
        total_workdays: (proj_end - (0..n).map(|i| es[i]).min().unwrap_or(0)).max(0),
        critical_path: crit.into_iter().map(|c| c.1).collect(),
        conflicts,
        warnings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn t(id: &str, dur: u32, deps: &[&str]) -> Task {
        Task { id: id.into(), name: id.into(), duration_days: dur, deps: deps.iter().map(|d| Dep { task_id: d.to_string(), lag_days: 0, hard: true }).collect(), ..Default::default() }
    }
    #[test]
    fn wd_roundtrip() {
        for d in 20000..20030 {
            let date = Date(d);
            if date.is_workday() {
                assert_eq!(wd_date(wd_index(date)), date);
            }
        }
        // Saturday maps to Monday
        let sat = Date::from_ymd(2026, 12, 5);
        assert_eq!(wd_date(wd_index(sat)).to_string(), "2026-12-07");
    }
    #[test]
    fn critical_path_basic() {
        let mut p = Project::new("x", "x", Date::from_ymd(2026, 12, 7));
        p.start_date = Date::from_ymd(2026, 12, 7);
        p.tasks = vec![t("A", 3, &[]), t("B", 5, &["A"]), t("C", 1, &["A"]), t("D", 2, &["B", "C"])];
        let s = compute(&p).unwrap();
        assert_eq!(s.critical_path, vec!["A", "B", "D"]);
        let c = s.rows.iter().find(|r| r.task_id == "C").unwrap();
        assert_eq!(c.float_days, 4);
        assert_eq!(s.rows[0].start.to_string(), "2026-12-07");
        assert_eq!(s.end.to_string(), "2026-12-18");
    }
    #[test]
    fn cycle_detected() {
        let mut p = Project::new("x", "x", Date::from_ymd(2026, 12, 7));
        p.tasks = vec![t("A", 1, &["B"]), t("B", 1, &["A"])];
        assert!(compute(&p).is_err());
    }
    #[test]
    fn lead_time_pushes_start() {
        let mut p = Project::new("x", "x", Date::from_ymd(2026, 12, 7));
        p.start_date = Date::from_ymd(2026, 12, 7);
        let mut a = t("A", 2, &[]);
        a.lead_days = 20;
        a.lead_item = "windows".into();
        p.tasks = vec![a];
        let s = compute(&p).unwrap();
        assert_eq!(s.rows[0].driver, "lead");
        assert_eq!(s.rows[0].order_by.unwrap(), p.today);
    }
}

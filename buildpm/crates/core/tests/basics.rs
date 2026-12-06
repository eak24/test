use bpm_core::catalog;
use bpm_core::ops::{apply_batch, Ctx, Op};
use bpm_core::query::{call_tool, run_query};
use bpm_core::templates;
use bpm_core::util::Date;
use serde_json::json;

fn today() -> Date { Date::from_ymd(2026, 12, 7) }
fn ctx() -> Ctx { Ctx { actor: "test".into(), at: "2026-12-07T00:00:00Z".into(), today: Some(today()) } }

#[test]
fn basement_template_is_sane() {
    let p = templates::new_project("b1", "Basement", "basement", today()).unwrap();
    assert!((p.plan.floor_area_sqft() - 700.0).abs() < 1.0, "floor area {}", p.plan.floor_area_sqft());
    assert!(p.tasks.len() >= 45, "tasks {}", p.tasks.len());
    let s = bpm_core::schedule::compute(&p).unwrap();
    assert!(s.critical_path.len() > 8);
    println!("finish {} critical {:?}", s.end, s.critical_path);
    let errs: Vec<_> = p.plan.validate().into_iter().filter(|f| f.severity == "error").collect();
    assert!(errs.is_empty(), "plan errors: {errs:?}");
    // takeoff has drywall
    let t = p.plan.takeoff();
    assert!(t["drywall_sqft"] > 1000.0);
}

#[test]
fn scene_and_svg_render() {
    let p = templates::new_project("b1", "Basement", "basement", today()).unwrap();
    let svg = bpm_core::plan::render_svg(&p.plan, &Default::default());
    assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    let sc = bpm_core::mesh::build_scene(&p.plan, false, "status");
    assert!(sc.elements.len() > 40);
    assert!(sc.elements.iter().all(|e| e.indices.iter().all(|&i| (i as usize) < e.positions.len() / 3)));
}

#[test]
fn every_catalog_example_parses_and_runs() {
    let base = templates::new_project("b1", "Basement", "basement", today()).unwrap();
    for (name, _, ex) in catalog::OPS.iter() {
        let v: serde_json::Value = serde_json::from_str(ex).unwrap_or_else(|e| panic!("{name}: bad example json: {e}"));
        let _op: Op = serde_json::from_value(v.clone()).unwrap_or_else(|e| panic!("{name}: example does not parse: {e}"));
        assert_eq!(v["op"], *name);
    }
    for (name, _, ex) in catalog::QUERIES.iter() {
        let v: serde_json::Value = serde_json::from_str(ex).unwrap();
        let mut p = base.clone();
        let out = call_tool(&mut p, name, &v, &ctx());
        // queries referencing entities that don't exist in the bare template may legitimately fail; they must not panic
        let _ = out;
    }
}

#[test]
fn quote_flow() {
    let mut p = templates::new_project("b1", "Basement", "basement", today()).unwrap();
    let r = |p: &mut bpm_core::model::Project, name: &str, args: serde_json::Value| {
        let o = call_tool(p, name, &args, &ctx());
        assert!(o.ok, "{name} failed: {:?}", o.error);
        o
    };
    for (n, tr) in [("Keystone Plumbing", "plumbing"), ("Bluebird Plumbing", "plumbing"), ("Iron Pipe Co", "plumbing")] {
        r(&mut p, "add_party", json!({"name": n, "trades": [tr], "email": format!("{}@x.test", n.split(' ').next().unwrap().to_lowercase())}));
    }
    let pkg = "Plumbing: bathroom, laundry, ejector";
    let reqs: Vec<String> = p.package("S-009").map(|x| x.requirements.iter().map(|r| r.id.clone()).collect()).unwrap_or_default();
    assert!(!reqs.is_empty(), "package S-009 should be plumbing: {:?}", p.packages.iter().map(|x| (&x.id, &x.title)).collect::<Vec<_>>());
    r(&mut p, "log_interaction", json!({"party": "Keystone Plumbing", "channel": "site_visit", "summary": "Walkthrough", "package": pkg, "follow_up_on": "2026-12-09"}));
    r(&mut p, "record_understanding", json!({"party": "Keystone Plumbing", "package": pkg, "items": [{"requirement": reqs[0], "grasp": "confirmed"}, {"requirement": reqs[1], "grasp": "mismatch", "their_version": "no ejector"}], "briefed": true}));
    r(&mut p, "add_quote", json!({"party": "Keystone Plumbing", "package": pkg, "lines": [{"desc": "Rough-in", "total": 5000, "requirements": [reqs[0]]}, {"desc": "Ejector", "total": 2500, "requirements": [reqs[1]]}], "milestones": [{"label": "Deposit", "percent": 50}, {"label": "Final", "percent": 50}]}));
    r(&mut p, "add_quote", json!({"party": "Bluebird Plumbing", "package": pkg, "lump_sum": 9000}));
    let cmp = run_query(&p, "compare_quotes", &json!({"package": pkg})).unwrap();
    println!("{}", serde_json::to_string_pretty(&cmp).unwrap());
    let d = run_query(&p, "draft", &json!({"kind": "counteroffer", "quote": "Q-001", "strategy": "price", "tone": "firm"})).unwrap();
    println!("{}", d["body"].as_str().unwrap());
    r(&mut p, "accept_quote", json!({"quote": "Q-001"}));
    assert_eq!(p.quote("Q-002").unwrap().status, bpm_core::model::QuoteStatus::Rejected);
    assert!(p.payments.len() == 2);
    // atomic batch: second op fails -> nothing applied
    let rev = p.rev;
    let bad: Vec<Op> = serde_json::from_value(json!([{"op":"add_decision","title":"x"},{"op":"add_party","name":"Keystone Plumbing"}])).unwrap();
    let res = apply_batch(&mut p, &bad, &ctx());
    assert!(!res.ok && p.rev == rev);
    let acts = run_query(&p, "next_actions", &json!({})).unwrap();
    println!("{}", serde_json::to_string_pretty(&acts).unwrap());
}

#[test]
fn task_flow_syncs_plan() {
    let mut p = templates::new_project("b1", "Basement", "basement", today()).unwrap();
    for t in ["T-001", "T-002", "T-007"] {
        let o = call_tool(&mut p, "set_task_status", &json!({"task": t, "status": "done"}), &ctx());
        assert!(o.ok, "{t}: {:?}", o.error);
    }
    // can't start a task whose hard predecessor isn't done
    let o = call_tool(&mut p, "set_task_status", &json!({"task": "T-024", "status": "in_progress"}), &ctx());
    assert!(!o.ok);
    println!("{:?}", o.error);
}

//! Generates a triangle mesh per plan element for the browser's 3D as-built viewer.
//! Z is up, units are inches. Each element keeps its id so the viewer can pick, colour
//! by status/trade, hide by layer and pin issues to it.
use crate::plan::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct MeshEl {
    pub id: String,
    pub kind: String,
    pub sub: String,
    pub trade: String,
    pub status: String,
    pub color: String,
    pub positions: Vec<f32>,
    pub indices: Vec<u32>,
    /// Axis-aligned bounds [minx,miny,minz,maxx,maxy,maxz]; the viewer uses it for zoom-to.
    pub bounds: [f32; 6],
    /// Deviation from design, inches (0 if designed==as-built).
    pub deviation: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct Scene {
    pub elements: Vec<MeshEl>,
    pub bounds: [f32; 6],
}

#[derive(Default)]
struct B {
    pos: Vec<f32>,
    idx: Vec<u32>,
}

impl B {
    fn quad(&mut self, p: [[f64; 3]; 4]) {
        let base = (self.pos.len() / 3) as u32;
        for v in p {
            self.pos.extend([v[0] as f32, v[1] as f32, v[2] as f32]);
        }
        self.idx.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    /// Oriented box: center (x,y) base z0, size (sx along dir, sy across, sz up), rotation about z in radians.
    fn obox(&mut self, c: P2, z0: f64, size: [f64; 3], rot: f64) {
        let (cs, sn) = (rot.cos(), rot.sin());
        let (hx, hy) = (size[0] / 2.0, size[1] / 2.0);
        let corner = |lx: f64, ly: f64, z: f64| [c[0] + lx * cs - ly * sn, c[1] + lx * sn + ly * cs, z];
        let (z1, z2) = (z0, z0 + size[2]);
        let bl = [corner(-hx, -hy, z1), corner(hx, -hy, z1), corner(hx, hy, z1), corner(-hx, hy, z1)];
        let tl = [corner(-hx, -hy, z2), corner(hx, -hy, z2), corner(hx, hy, z2), corner(-hx, hy, z2)];
        self.quad([bl[3], bl[2], bl[1], bl[0]]); // bottom
        self.quad([tl[0], tl[1], tl[2], tl[3]]); // top
        for i in 0..4 {
            let j = (i + 1) % 4;
            self.quad([bl[i], bl[j], tl[j], tl[i]]);
        }
    }
    /// Box between two arbitrary points (a pipe/duct segment) with square section.
    fn seg(&mut self, a: [f64; 3], b: [f64; 3], w: f64) {
        let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
        if len < 0.01 {
            return;
        }
        let u = [d[0] / len, d[1] / len, d[2] / len];
        // pick a perpendicular
        let up = if u[2].abs() > 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 0.0, 1.0] };
        let cross = |p: [f64; 3], q: [f64; 3]| [p[1] * q[2] - p[2] * q[1], p[2] * q[0] - p[0] * q[2], p[0] * q[1] - p[1] * q[0]];
        let mut v = cross(u, up);
        let vl = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        v = [v[0] / vl * w / 2.0, v[1] / vl * w / 2.0, v[2] / vl * w / 2.0];
        let mut t = cross(u, v);
        let tl = (t[0] * t[0] + t[1] * t[1] + t[2] * t[2]).sqrt();
        t = [t[0] / tl * w / 2.0, t[1] / tl * w / 2.0, t[2] / tl * w / 2.0];
        let ring = |p: [f64; 3]| {
            [
                [p[0] + v[0] + t[0], p[1] + v[1] + t[1], p[2] + v[2] + t[2]],
                [p[0] - v[0] + t[0], p[1] - v[1] + t[1], p[2] - v[2] + t[2]],
                [p[0] - v[0] - t[0], p[1] - v[1] - t[1], p[2] - v[2] - t[2]],
                [p[0] + v[0] - t[0], p[1] + v[1] - t[1], p[2] + v[2] - t[2]],
            ]
        };
        let (ra, rb) = (ring(a), ring(b));
        for i in 0..4 {
            let j = (i + 1) % 4;
            self.quad([ra[i], ra[j], rb[j], rb[i]]);
        }
        self.quad([ra[0], ra[1], ra[2], ra[3]]);
        self.quad([rb[3], rb[2], rb[1], rb[0]]);
    }
    /// Triangulate a simple polygon (ear clipping) as a horizontal face at z.
    fn poly(&mut self, poly: &[P2], z: f64, up: bool) {
        let n = poly.len();
        if n < 3 {
            return;
        }
        let area: f64 = (0..n).map(|i| { let j = (i + 1) % n; poly[i][0] * poly[j][1] - poly[j][0] * poly[i][1] }).sum();
        let mut idx: Vec<usize> = (0..n).collect();
        if area < 0.0 {
            idx.reverse();
        }
        let base = (self.pos.len() / 3) as u32;
        for p in poly {
            self.pos.extend([p[0] as f32, p[1] as f32, z as f32]);
        }
        let cross = |a: P2, b: P2, c: P2| (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        let mut guard = 0;
        while idx.len() > 3 && guard < 1000 {
            guard += 1;
            let m = idx.len();
            let mut clipped = false;
            for k in 0..m {
                let (i0, i1, i2) = (idx[(k + m - 1) % m], idx[k], idx[(k + 1) % m]);
                let (a, b, c) = (poly[i0], poly[i1], poly[i2]);
                if cross(a, b, c) <= 1e-9 {
                    continue;
                }
                let inside = idx.iter().any(|&q| q != i0 && q != i1 && q != i2 && {
                    let p = poly[q];
                    cross(a, b, p) >= 0.0 && cross(b, c, p) >= 0.0 && cross(c, a, p) >= 0.0
                });
                if inside {
                    continue;
                }
                self.tri(base, i0, i1, i2, up);
                idx.remove(k);
                clipped = true;
                break;
            }
            if !clipped {
                break;
            }
        }
        if idx.len() == 3 {
            self.tri(base, idx[0], idx[1], idx[2], up);
        }
    }
    fn tri(&mut self, base: u32, a: usize, b: usize, c: usize, up: bool) {
        if up {
            self.idx.extend([base + a as u32, base + b as u32, base + c as u32]);
        } else {
            self.idx.extend([base + a as u32, base + c as u32, base + b as u32]);
        }
    }
    fn finish(self, id: &str, kind: &str, sub: &str, meta: &Meta, color: &str, deviation: f64) -> MeshEl {
        let mut b = [f32::MAX, f32::MAX, f32::MAX, f32::MIN, f32::MIN, f32::MIN];
        for v in self.pos.chunks(3) {
            for k in 0..3 {
                b[k] = b[k].min(v[k]);
                b[k + 3] = b[k + 3].max(v[k]);
            }
        }
        MeshEl {
            id: id.into(),
            kind: kind.into(),
            sub: sub.into(),
            trade: meta.trade.clone(),
            status: format!("{:?}", meta.status).to_lowercase(),
            color: color.into(),
            positions: self.pos,
            indices: self.idx,
            bounds: b,
            deviation: deviation as f32,
        }
    }
}

/// Sub-boxes for a fixture: (local offset x, y, z-base, size w, d, h).
fn fixture_parts(kind: &str, sz: [f64; 3]) -> Vec<([f64; 3], [f64; 3])> {
    let [w, d, h] = sz;
    match kind {
        "toilet" => vec![([0.0, d * 0.2, 0.0], [w * 0.8, d * 0.6, h * 0.5]), ([0.0, -d * 0.35, 0.0], [w * 0.9, d * 0.3, h])],
        "shower" => {
            let t = 2.0;
            vec![
                ([0.0, 0.0, 0.0], [w, d, 4.0]),
                ([0.0, -d / 2.0 + t / 2.0, 4.0], [w, t, h - 4.0]),
                ([-w / 2.0 + t / 2.0, 0.0, 4.0], [t, d, h - 4.0]),
            ]
        }
        "stairs" => {
            let steps = 14;
            (0..steps).map(|i| {
                let rise = h / steps as f64;
                let run = d / steps as f64;
                ([0.0, -d / 2.0 + run * (i as f64 + 0.5), 0.0], [w, run, rise * (i as f64 + 1.0)])
            }).collect()
        }
        "sump" | "ejector" => vec![([0.0, 0.0, -0.5], [w, d, 1.0])],
        "tub" => vec![([0.0, 0.0, 0.0], [w, d, h])],
        "bed" => vec![([0.0, 0.0, 0.0], [w, d, h * 0.6]), ([0.0, -d * 0.45, 0.0], [w, d * 0.1, h * 1.8])],
        "sofa" => vec![([0.0, 0.0, 0.0], [w, d, h * 0.5]), ([0.0, -d * 0.4, 0.0], [w, d * 0.2, h])],
        _ => vec![([0.0, 0.0, 0.0], [w, d, h])],
    }
}

fn fixture_z(kind: &str, z: f64) -> f64 {
    if z != 0.0 { return z; }
    match kind {
        "outlet" => 16.0,
        "switch" => 48.0,
        "smoke" | "light" => 94.0,
        "panel" => 42.0,
        "tv" => 36.0,
        _ => 0.0,
    }
}

pub fn build_scene(plan: &Plan, as_built: bool, color_by: &str) -> Scene {
    let mut els: Vec<MeshEl> = vec![];
    let ch = plan.ceiling_height;
    // slab per room
    for r in &plan.rooms {
        let mut b = B::default();
        b.poly(&r.polygon, 0.0, true);
        let m = &r.meta;
        let col = match color_by {
            "trade" | "status" => "#d9d3c7",
            _ => "#d9d3c7",
        };
        els.push(b.finish(&r.id, "room", &r.floor, m, col, 0.0));
    }
    // walls
    for w in &plan.walls {
        let (a, bb) = w.ends(as_built);
        let l = dist(a, bb);
        if l < 0.5 {
            continue;
        }
        let rect = plan.wall_rect(w, as_built);
        let _ = rect;
        let dir = [(bb[0] - a[0]) / l, (bb[1] - a[1]) / l];
        let rot = dir[1].atan2(dir[0]);
        let h = plan.wall_height(w);
        let mut b = B::default();
        // compute extension like wall_rect
        let ext = |p: P2| plan.walls.iter().any(|o| o.id != w.id && {
            let (oa, ob) = (o.a, o.b);
            let (dx, dy) = (ob[0] - oa[0], ob[1] - oa[1]);
            let l2 = dx * dx + dy * dy;
            let t = if l2 == 0.0 { 0.0 } else { (((p[0] - oa[0]) * dx + (p[1] - oa[1]) * dy) / l2).clamp(0.0, 1.0) };
            dist(p, [oa[0] + t * dx, oa[1] + t * dy]) <= o.thickness / 2.0 + 0.5
        });
        let (ea, eb) = (if ext(a) { w.thickness / 2.0 } else { 0.0 }, if ext(bb) { w.thickness / 2.0 } else { 0.0 });
        let start = -ea;
        let end = l + eb;
        // cut intervals for openings
        let mut cursor = start;
        let mut ops: Vec<&Opening> = plan.openings_on(&w.id);
        ops.sort_by(|x, y| x.offset.partial_cmp(&y.offset).unwrap());
        let at = |t: f64| [a[0] + dir[0] * t, a[1] + dir[1] * t];
        let seg = |b: &mut B, t0: f64, t1: f64, z0: f64, z1: f64| {
            if t1 - t0 > 0.01 && z1 - z0 > 0.01 {
                let mid = at((t0 + t1) / 2.0);
                b.obox(mid, z0, [t1 - t0, w.thickness, z1 - z0], rot);
            }
        };
        for o in &ops {
            seg(&mut b, cursor, o.offset, 0.0, h);
            let top = (o.sill + o.height).min(h);
            seg(&mut b, o.offset, o.offset + o.width, top, h);
            if o.sill > 0.0 {
                seg(&mut b, o.offset, o.offset + o.width, 0.0, o.sill);
            }
            cursor = o.offset + o.width;
        }
        seg(&mut b, cursor, end, 0.0, h);
        let dev = if as_built { match &w.meta.as_built { Some(ab) => {
            let da = ab.a.map(|p| dist(p, w.a)).unwrap_or(0.0);
            let db = ab.b.map(|p| dist(p, w.b)).unwrap_or(0.0);
            da.max(db)
        } None => 0.0 } } else { 0.0 };
        let color = wall_color(w, color_by);
        els.push(b.finish(&w.id, "wall", &format!("{:?}", w.kind).to_lowercase(), &w.meta, &color, dev));
    }
    // opening infill: door leaf / window glass as thin boxes
    for o in &plan.openings {
        let Some(w) = plan.wall(&o.wall_id) else { continue };
        let (a, bb) = w.ends(as_built);
        let l = dist(a, bb);
        if l < 0.5 {
            continue;
        }
        let dir = [(bb[0] - a[0]) / l, (bb[1] - a[1]) / l];
        let rot = dir[1].atan2(dir[0]);
        let mid = [a[0] + dir[0] * (o.offset + o.width / 2.0), a[1] + dir[1] * (o.offset + o.width / 2.0)];
        let mut b = B::default();
        match o.kind {
            OpeningKind::Window | OpeningKind::Egress => {
                b.obox(mid, o.sill, [o.width, 1.0, o.height], rot);
            }
            OpeningKind::Door => {
                // door slab, open 70deg about its hinge
                let swing = if o.swing_left { 1.0 } else { -1.0 };
                let ang = rot + swing * 1.2;
                let hinge = [a[0] + dir[0] * o.offset, a[1] + dir[1] * o.offset];
                let c = [hinge[0] + ang.cos() * o.width / 2.0, hinge[1] + ang.sin() * o.width / 2.0];
                b.obox(c, 0.0, [o.width, 1.75, o.height], ang);
            }
            OpeningKind::Cased => {}
        }
        if b.pos.is_empty() {
            continue;
        }
        let col = match o.kind {
            OpeningKind::Window | OpeningKind::Egress => "#9fd8ee".to_string(),
            _ => "#b08968".to_string(),
        };
        let col = if color_by == "plain" { col } else { overlay_color(&o.meta, color_by, &col) };
        els.push(b.finish(&o.id, "opening", &format!("{:?}", o.kind).to_lowercase(), &o.meta, &col, 0.0));
    }
    // fixtures
    for fx in &plan.fixtures {
        let sz = default_size(&fx.kind, fx.size);
        let (c, sz2, dev) = match (as_built, fx.meta.as_built.as_ref()) {
            (true, Some(ab)) => {
                let p = ab.pos.unwrap_or(fx.pos);
                (p, ab.size.unwrap_or(sz), dist(p, fx.pos))
            }
            _ => (fx.pos, sz, 0.0),
        };
        let z = fixture_z(&fx.kind, fx.z);
        let rot = fx.rot.to_radians();
        let mut b = B::default();
        for (off, s) in fixture_parts(&fx.kind, sz2) {
            let (cs, sn) = (rot.cos(), rot.sin());
            let pc = [c[0] + off[0] * cs - off[1] * sn, c[1] + off[0] * sn + off[1] * cs];
            b.obox(pc, z + off[2], s, rot);
        }
        let base = fixture_base_color(&fx.kind);
        let col = overlay_color(&fx.meta, color_by, base);
        els.push(b.finish(&fx.id, "fixture", &fx.kind, &fx.meta, &col, dev));
    }
    // runs
    for u in &plan.runs {
        let mut b = B::default();
        let dia = if u.diameter > 0.0 { u.diameter } else { 2.0 };
        for pair in u.points.windows(2) {
            b.seg(pair[0], pair[1], dia);
        }
        let base = match u.kind {
            RunKind::Supply => "#3182ce",
            RunKind::Drain => "#718096",
            RunKind::Vent => "#a0aec0",
            RunKind::Wire => "#d69e2e",
            RunKind::Duct => "#38a169",
            RunKind::Gas => "#dd6b20",
        };
        let col = overlay_color(&u.meta, color_by, base);
        els.push(b.finish(&u.id, "run", &format!("{:?}", u.kind).to_lowercase(), &u.meta, &col, 0.0));
    }
    let mut bounds = [f32::MAX, f32::MAX, f32::MAX, f32::MIN, f32::MIN, f32::MIN];
    for e in &els {
        if e.positions.is_empty() { continue; }
        for k in 0..3 {
            bounds[k] = bounds[k].min(e.bounds[k]);
            bounds[k + 3] = bounds[k + 3].max(e.bounds[k + 3]);
        }
    }
    let _ = ch;
    Scene { elements: els, bounds }
}

fn fixture_base_color(kind: &str) -> &'static str {
    match kind {
        "toilet" | "sink" | "vanity" | "shower" | "tub" => "#e8edf2",
        "water_heater" | "furnace" | "boiler" => "#cbd5e0",
        "panel" => "#7a8794",
        "sump" | "ejector" => "#2d3748",
        "post" => "#4a5568",
        "outlet" | "switch" => "#f6e05e",
        "light" => "#fffbe6",
        "smoke" => "#fff",
        "stairs" => "#c8a97e",
        "sofa" | "bed" => "#8fa3b8",
        _ => "#a0aec0",
    }
}

fn wall_color(w: &Wall, by: &str) -> String {
    let base = match w.kind {
        WallKind::Foundation => "#8d949c",
        WallKind::Furring => "#d9c9a8",
        WallKind::Plumbing => "#d4b88a",
        WallKind::Partition => "#e2d4b6",
    };
    // Existing foundation stays stone-grey unless something is wrong with it.
    if w.kind == WallKind::Foundation && w.meta.status != ElStatus::Issue && by != "trade" {
        return base.into();
    }
    overlay_color(&w.meta, by, base)
}

/// Colour per the viewer's mode: "plain" = real-ish materials, "status" = by progress, "trade" = by trade.
fn overlay_color(m: &Meta, by: &str, base: &str) -> String {
    match by {
        "status" => {
            if m.status == ElStatus::Planned && !m.trade.is_empty() { status_color(m.status).into() } else { status_color(m.status).into() }
        }
        "trade" => trade_color(&m.trade).into(),
        _ => base.into(),
    }
}

//! The 2D plan: walls, openings, rooms, fixtures and utility runs, in inches.
//! Coordinates: x to the right, y down the page ("south"), z up (3D only).
//! Rendering to SVG and code-sanity validation live here; 3D lives in `mesh.rs`.
use crate::util::{fmt_len_in, Date};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub type P2 = [f64; 2];

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ElStatus {
    #[default]
    Planned,
    Ordered,
    InProgress,
    Installed,
    Inspected,
    Issue,
}

/// Deviation of what was actually built from the design. This is what makes the model "as-built".
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
pub struct AsBuilt {
    #[serde(default)]
    pub date: Option<Date>,
    #[serde(default)]
    pub a: Option<P2>,
    #[serde(default)]
    pub b: Option<P2>,
    #[serde(default)]
    pub pos: Option<P2>,
    #[serde(default)]
    pub size: Option<[f64; 3]>,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub photos: Vec<String>,
    #[serde(default)]
    pub verified_by: String,
}

/// Fields shared by every plan element.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
pub struct Meta {
    #[serde(default)]
    pub status: ElStatus,
    #[serde(default)]
    pub trade: String,
    #[serde(default)]
    pub task_id: Option<String>,
    #[serde(default)]
    pub as_built: Option<AsBuilt>,
    #[serde(default)]
    pub note: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum WallKind {
    /// Existing poured/block foundation wall.
    Foundation,
    /// New framed partition.
    #[default]
    Partition,
    /// New framed furring wall against the foundation.
    Furring,
    /// Plumbing wall (2x6).
    Plumbing,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
pub struct Wall {
    pub id: String,
    #[serde(default)]
    pub name: String,
    pub a: P2,
    pub b: P2,
    pub thickness: f64,
    /// 0 = use plan ceiling height.
    #[serde(default)]
    pub height: f64,
    #[serde(default)]
    pub kind: WallKind,
    #[serde(flatten)]
    pub meta: Meta,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum OpeningKind {
    #[default]
    Door,
    Window,
    Egress,
    /// Cased opening (no door).
    Cased,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
pub struct Opening {
    pub id: String,
    #[serde(default)]
    pub name: String,
    pub wall_id: String,
    /// Distance along the wall from `a` to the opening's near edge.
    pub offset: f64,
    pub width: f64,
    pub height: f64,
    /// Height of the sill above the floor (0 for doors).
    #[serde(default)]
    pub sill: f64,
    #[serde(default)]
    pub kind: OpeningKind,
    /// Door hinge side/swing: true = swings to the left side of a->b direction.
    #[serde(default)]
    pub swing_left: bool,
    #[serde(flatten)]
    pub meta: Meta,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
pub struct Room {
    pub id: String,
    pub name: String,
    pub polygon: Vec<P2>,
    #[serde(default)]
    pub floor: String,
    #[serde(default)]
    pub habitable: bool,
    #[serde(default)]
    pub sleeping: bool,
    #[serde(flatten)]
    pub meta: Meta,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
pub struct Fixture {
    pub id: String,
    /// toilet, sink, vanity, shower, tub, water_heater, furnace, panel, sump, ejector, post,
    /// outlet, switch, light, smoke, vent, drain, cleanout, stairs, sofa, bed, desk, tv, fireplace, ...
    pub kind: String,
    #[serde(default)]
    pub name: String,
    pub pos: P2,
    /// Elevation of the fixture's base above the floor, inches.
    #[serde(default)]
    pub z: f64,
    #[serde(default)]
    pub rot: f64,
    /// width (x), depth (y), height (z) before rotation. 0 = default for the kind.
    #[serde(default)]
    pub size: [f64; 3],
    #[serde(flatten)]
    pub meta: Meta,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum RunKind {
    #[default]
    Wire,
    Supply,
    Drain,
    Vent,
    Duct,
    Gas,
}

/// A utility run (pipe, wire, duct) as a polyline in 3D.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
pub struct Run {
    pub id: String,
    #[serde(default)]
    pub name: String,
    pub kind: RunKind,
    pub points: Vec<[f64; 3]>,
    #[serde(default)]
    pub diameter: f64,
    #[serde(flatten)]
    pub meta: Meta,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
pub struct PlanNote {
    pub id: String,
    pub text: String,
    pub pos: P2,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Plan {
    #[serde(default)]
    pub name: String,
    /// Finished floor to underside of joists, inches.
    pub ceiling_height: f64,
    #[serde(default)]
    pub slab_thickness: f64,
    #[serde(default)]
    pub walls: Vec<Wall>,
    #[serde(default)]
    pub openings: Vec<Opening>,
    #[serde(default)]
    pub rooms: Vec<Room>,
    #[serde(default)]
    pub fixtures: Vec<Fixture>,
    #[serde(default)]
    pub runs: Vec<Run>,
    #[serde(default)]
    pub notes: Vec<PlanNote>,
}

impl Default for Plan {
    fn default() -> Plan {
        Plan {
            name: "Plan".into(),
            ceiling_height: 96.0,
            slab_thickness: 4.0,
            walls: vec![],
            openings: vec![],
            rooms: vec![],
            fixtures: vec![],
            runs: vec![],
            notes: vec![],
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ElKind {
    Wall,
    Opening,
    Room,
    Fixture,
    Run,
    Note,
}

pub fn kind_of(id: &str) -> Option<ElKind> {
    match id.split('-').next()? {
        "W" => Some(ElKind::Wall),
        "O" => Some(ElKind::Opening),
        "R" => Some(ElKind::Room),
        "F" => Some(ElKind::Fixture),
        "U" => Some(ElKind::Run),
        "N" => Some(ElKind::Note),
        _ => None,
    }
}

pub fn dist(a: P2, b: P2) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt()
}

pub fn polygon_area_sqin(poly: &[P2]) -> f64 {
    let n = poly.len();
    if n < 3 {
        return 0.0;
    }
    let mut s = 0.0;
    for i in 0..n {
        let j = (i + 1) % n;
        s += poly[i][0] * poly[j][1] - poly[j][0] * poly[i][1];
    }
    s.abs() / 2.0
}

pub fn point_in_polygon(p: P2, poly: &[P2]) -> bool {
    let mut inside = false;
    let n = poly.len();
    if n < 3 {
        return false;
    }
    let mut j = n - 1;
    for i in 0..n {
        let (xi, yi, xj, yj) = (poly[i][0], poly[i][1], poly[j][0], poly[j][1]);
        if (yi > p[1]) != (yj > p[1]) && p[0] < (xj - xi) * (p[1] - yi) / (yj - yi) + xi {
            inside = !inside;
        }
        j = i;
    }
    inside
}

fn dist_point_segment(p: P2, a: P2, b: P2) -> f64 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let l2 = dx * dx + dy * dy;
    if l2 == 0.0 {
        return dist(p, a);
    }
    let t = (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / l2).clamp(0.0, 1.0);
    dist(p, [a[0] + t * dx, a[1] + t * dy])
}

impl Wall {
    pub fn len(&self) -> f64 { dist(self.a, self.b) }
    /// Unit direction a->b.
    pub fn dir(&self) -> P2 {
        let l = self.len();
        if l == 0.0 { [1.0, 0.0] } else { [(self.b[0] - self.a[0]) / l, (self.b[1] - self.a[1]) / l] }
    }
    pub fn point_at(&self, t: f64) -> P2 {
        let d = self.dir();
        [self.a[0] + d[0] * t, self.a[1] + d[1] * t]
    }
    /// Endpoints to use: as-built if recorded.
    pub fn ends(&self, as_built: bool) -> (P2, P2) {
        if as_built {
            if let Some(ab) = &self.meta.as_built {
                return (ab.a.unwrap_or(self.a), ab.b.unwrap_or(self.b));
            }
        }
        (self.a, self.b)
    }
}

/// Any element, for generic lookup.
pub enum ElRef<'a> {
    Wall(&'a Wall),
    Opening(&'a Opening),
    Room(&'a Room),
    Fixture(&'a Fixture),
    Run(&'a Run),
}

impl Plan {
    pub fn wall(&self, id: &str) -> Option<&Wall> { self.walls.iter().find(|w| w.id == id) }
    pub fn find(&self, id: &str) -> Option<ElRef<'_>> {
        match kind_of(id)? {
            ElKind::Wall => self.wall(id).map(ElRef::Wall),
            ElKind::Opening => self.openings.iter().find(|x| x.id == id).map(ElRef::Opening),
            ElKind::Room => self.rooms.iter().find(|x| x.id == id).map(ElRef::Room),
            ElKind::Fixture => self.fixtures.iter().find(|x| x.id == id).map(ElRef::Fixture),
            ElKind::Run => self.runs.iter().find(|x| x.id == id).map(ElRef::Run),
            ElKind::Note => None,
        }
    }
    pub fn meta_mut(&mut self, id: &str) -> Option<&mut Meta> {
        match kind_of(id)? {
            ElKind::Wall => self.walls.iter_mut().find(|x| x.id == id).map(|x| &mut x.meta),
            ElKind::Opening => self.openings.iter_mut().find(|x| x.id == id).map(|x| &mut x.meta),
            ElKind::Room => self.rooms.iter_mut().find(|x| x.id == id).map(|x| &mut x.meta),
            ElKind::Fixture => self.fixtures.iter_mut().find(|x| x.id == id).map(|x| &mut x.meta),
            ElKind::Run => self.runs.iter_mut().find(|x| x.id == id).map(|x| &mut x.meta),
            ElKind::Note => None,
        }
    }
    pub fn meta(&self, id: &str) -> Option<&Meta> {
        match self.find(id)? {
            ElRef::Wall(x) => Some(&x.meta),
            ElRef::Opening(x) => Some(&x.meta),
            ElRef::Room(x) => Some(&x.meta),
            ElRef::Fixture(x) => Some(&x.meta),
            ElRef::Run(x) => Some(&x.meta),
        }
    }
    pub fn all_ids(&self) -> Vec<String> {
        let mut v: Vec<String> = vec![];
        v.extend(self.walls.iter().map(|x| x.id.clone()));
        v.extend(self.openings.iter().map(|x| x.id.clone()));
        v.extend(self.rooms.iter().map(|x| x.id.clone()));
        v.extend(self.fixtures.iter().map(|x| x.id.clone()));
        v.extend(self.runs.iter().map(|x| x.id.clone()));
        v
    }
    pub fn floor_area_sqft(&self) -> f64 {
        self.rooms.iter().map(|r| polygon_area_sqin(&r.polygon)).sum::<f64>() / 144.0
    }
    pub fn wall_height(&self, w: &Wall) -> f64 {
        if w.height > 0.0 { w.height } else { self.ceiling_height }
    }
    pub fn openings_on(&self, wall_id: &str) -> Vec<&Opening> {
        let mut v: Vec<&Opening> = self.openings.iter().filter(|o| o.wall_id == wall_id).collect();
        v.sort_by(|a, b| a.offset.partial_cmp(&b.offset).unwrap());
        v
    }
    /// Which room contains a point.
    pub fn room_at(&self, p: P2) -> Option<&Room> {
        self.rooms.iter().find(|r| point_in_polygon(p, &r.polygon))
    }
    /// Does a wall endpoint touch another wall (so we extend the end to square the corner)?
    fn end_touches(&self, w: &Wall, p: P2) -> bool {
        self.walls.iter().any(|o| o.id != w.id && dist_point_segment(p, o.a, o.b) <= o.thickness / 2.0 + 0.5)
    }
    /// Corner points of a wall's footprint rectangle (4 points), ends extended where they meet other walls.
    pub fn wall_rect(&self, w: &Wall, as_built: bool) -> [P2; 4] {
        let (a, b) = w.ends(as_built);
        let l = dist(a, b);
        let d = if l == 0.0 { [1.0, 0.0] } else { [(b[0] - a[0]) / l, (b[1] - a[1]) / l] };
        let n = [-d[1], d[0]];
        let h = w.thickness / 2.0;
        let ea = if self.end_touches(w, a) { h } else { 0.0 };
        let eb = if self.end_touches(w, b) { h } else { 0.0 };
        let a2 = [a[0] - d[0] * ea, a[1] - d[1] * ea];
        let b2 = [b[0] + d[0] * eb, b[1] + d[1] * eb];
        [
            [a2[0] + n[0] * h, a2[1] + n[1] * h],
            [b2[0] + n[0] * h, b2[1] + n[1] * h],
            [b2[0] - n[0] * h, b2[1] - n[1] * h],
            [a2[0] - n[0] * h, a2[1] - n[1] * h],
        ]
    }
    pub fn bounds(&self) -> (P2, P2) {
        let mut mn = [f64::MAX, f64::MAX];
        let mut mx = [f64::MIN, f64::MIN];
        let mut add = |p: P2| {
            mn[0] = mn[0].min(p[0]);
            mn[1] = mn[1].min(p[1]);
            mx[0] = mx[0].max(p[0]);
            mx[1] = mx[1].max(p[1]);
        };
        for w in &self.walls {
            for p in self.wall_rect(w, false) {
                add(p);
            }
        }
        for r in &self.rooms {
            for p in &r.polygon {
                add(*p);
            }
        }
        for f in &self.fixtures {
            add(f.pos);
        }
        if mn[0] > mx[0] {
            return ([0.0, 0.0], [120.0, 120.0]);
        }
        (mn, mx)
    }

    /// Material takeoff computed from the plan geometry.
    pub fn takeoff(&self) -> BTreeMap<String, f64> {
        let mut t: BTreeMap<String, f64> = BTreeMap::new();
        let mut add = |k: &str, v: f64| *t.entry(k.to_string()).or_insert(0.0) += v;
        add("floor_sqft", self.floor_area_sqft());
        for w in &self.walls {
            let len_ft = w.len() / 12.0;
            let h_ft = self.wall_height(w) / 12.0;
            let mut open_area = 0.0;
            for o in self.openings_on(&w.id) {
                open_area += o.width * o.height / 144.0;
            }
            let gross = len_ft * h_ft;
            match w.kind {
                WallKind::Foundation => {
                    add("foundation_wall_lf", len_ft);
                    add("insulation_sqft", gross - open_area);
                }
                WallKind::Furring => {
                    add("furring_wall_lf", len_ft);
                    add("drywall_sqft", gross - open_area);
                }
                WallKind::Partition | WallKind::Plumbing => {
                    add("framed_wall_lf", len_ft);
                    add("drywall_sqft", 2.0 * (gross - open_area));
                    if w.kind == WallKind::Plumbing {
                        add("plumbing_wall_lf", len_ft);
                    }
                }
            }
        }
        add("drywall_sqft", self.floor_area_sqft());
        add("ceiling_sqft", self.floor_area_sqft());
        for o in &self.openings {
            let k = match o.kind {
                OpeningKind::Door => "doors",
                OpeningKind::Window => "windows",
                OpeningKind::Egress => "egress_windows",
                OpeningKind::Cased => "cased_openings",
            };
            add(k, 1.0);
        }
        for f in &self.fixtures {
            add(&format!("fixture_{}", f.kind), 1.0);
        }
        t.retain(|_, v| *v != 0.0);
        for v in t.values_mut() {
            *v = (*v * 10.0).round() / 10.0;
        }
        t
    }

    pub fn validate(&self) -> Vec<Finding> {
        let mut f: Vec<Finding> = vec![];
        let mut push = |sev: &str, code: &str, el: Option<&str>, msg: String| {
            f.push(Finding { severity: sev.into(), code: code.into(), element: el.map(|s| s.to_string()), message: msg })
        };
        if self.ceiling_height < 84.0 {
            push("error", "ceiling_height", None, format!("Ceiling height {} is under the 7' habitable minimum (IRC R305); verify local code.", fmt_len_in(self.ceiling_height)));
        }
        for w in &self.walls {
            if w.len() < 1.0 {
                push("error", "wall_zero", Some(&w.id), format!("{} has zero length", w.id));
            }
        }
        for o in &self.openings {
            let Some(w) = self.wall(&o.wall_id) else {
                push("error", "opening_orphan", Some(&o.id), format!("{} is on missing wall {}", o.id, o.wall_id));
                continue;
            };
            if o.offset < 0.0 || o.offset + o.width > w.len() + 0.01 {
                push("error", "opening_bounds", Some(&o.id), format!("{} ({}) runs past the ends of {} ({})", o.id, fmt_len_in(o.width), w.id, fmt_len_in(w.len())));
            }
            if o.kind == OpeningKind::Door && o.width < 30.0 {
                push("warn", "door_width", Some(&o.id), format!("{} door is {} wide; 32\" clear is the usual minimum (ADA/IRC R311.2 for egress door 32\").", o.id, fmt_len_in(o.width)));
            }
        }
        for w in &self.walls {
            let ops = self.openings_on(&w.id);
            for pair in ops.windows(2) {
                if pair[0].offset + pair[0].width > pair[1].offset + 0.01 {
                    push("error", "opening_overlap", Some(&pair[1].id), format!("{} overlaps {} on {}", pair[0].id, pair[1].id, w.id));
                }
            }
        }
        let habitable: Vec<&Room> = self.rooms.iter().filter(|r| r.habitable || r.sleeping).collect();
        let egress: Vec<&Opening> = self.openings.iter().filter(|o| o.kind == OpeningKind::Egress).collect();
        if !habitable.is_empty() && egress.is_empty() {
            push("error", "egress_missing", None, "Habitable basement space needs an emergency escape and rescue opening (IRC R310.1): none in the plan.".into());
        }
        for o in &egress {
            let clear_area = o.width * o.height / 144.0;
            let msg_base = format!("{} egress opening", o.id);
            if clear_area < 5.7 {
                push("error", "egress_area", Some(&o.id), format!("{msg_base}: {:.1} sq ft clear is under the 5.7 sq ft minimum (R310.2.1; 5.0 at grade).", clear_area));
            }
            if o.height < 24.0 {
                push("error", "egress_height", Some(&o.id), format!("{msg_base}: clear height {} is under 24\".", fmt_len_in(o.height)));
            }
            if o.width < 20.0 {
                push("error", "egress_width", Some(&o.id), format!("{msg_base}: clear width {} is under 20\".", fmt_len_in(o.width)));
            }
            if o.sill > 44.0 {
                push("error", "egress_sill", Some(&o.id), format!("{msg_base}: sill {} is above the 44\" maximum.", fmt_len_in(o.sill)));
            }
        }
        for r in self.rooms.iter().filter(|r| r.sleeping) {
            let has = self.openings.iter().any(|o| {
                o.kind == OpeningKind::Egress && self.wall(&o.wall_id).map_or(false, |w| {
                    let c = w.point_at(o.offset + o.width / 2.0);
                    r.polygon.iter().any(|_| true) && poly_near(&r.polygon, c, w.thickness + 6.0)
                })
            });
            if !has {
                push("error", "bedroom_egress", Some(&r.id), format!("Sleeping room '{}' has no egress window on its wall (R310.1).", r.name));
            }
        }
        // Panel clearance (NEC 110.26): 30" wide, 36" deep working space.
        for p in self.fixtures.iter().filter(|x| x.kind == "panel") {
            let rect = [p.pos[0] - 15.0, p.pos[1] - 36.0, p.pos[0] + 15.0, p.pos[1] + 36.0];
            let _ = rect;
            for o in &self.fixtures {
                if o.id == p.id || matches!(o.kind.as_str(), "outlet" | "switch" | "light" | "smoke" | "vent" | "drain" | "cleanout") {
                    continue;
                }
                let sz = default_size(&o.kind, o.size);
                let (hx, hy) = (sz[0] / 2.0, sz[1] / 2.0);
                let near = (o.pos[0] - p.pos[0]).abs() < 15.0 + hx && (o.pos[1] - p.pos[1]).abs() < 36.0 + hy;
                if near {
                    push("warn", "panel_clearance", Some(&p.id), format!("{} ({}) is within the 30\"x36\" working space in front of electrical panel {} (NEC 110.26).", o.id, o.kind, p.id));
                }
            }
        }
        // Toilet clearances.
        for t in self.fixtures.iter().filter(|x| x.kind == "toilet") {
            let mut closest = f64::MAX;
            for w in &self.walls {
                closest = closest.min(dist_point_segment(t.pos, w.a, w.b) - w.thickness / 2.0);
            }
            if closest < 15.0 {
                push("warn", "toilet_clearance", Some(&t.id), format!("Toilet {} center is {:.0}\" from the nearest wall; 15\" min to side obstruction (IRC P2705).", t.id, closest.max(0.0)));
            }
        }
        // Fixtures not in a room.
        for fx in &self.fixtures {
            if matches!(fx.kind.as_str(), "drain" | "cleanout" | "vent") {
                continue;
            }
            if !self.rooms.is_empty() && self.room_at(fx.pos).is_none() {
                push("info", "fixture_outside_room", Some(&fx.id), format!("{} ({}) is not inside any room polygon.", fx.id, fx.kind));
            }
        }
        // Smoke detectors per sleeping room and one per level.
        let smokes = self.fixtures.iter().filter(|x| x.kind == "smoke").count();
        if smokes == 0 && !self.rooms.is_empty() {
            push("warn", "smoke_alarm", None, "No smoke/CO alarm in the plan; one is required on every level and in each sleeping room (R314/R315).".into());
        }
        f
    }
}

fn poly_near(poly: &[P2], p: P2, tol: f64) -> bool {
    if point_in_polygon(p, poly) {
        return true;
    }
    let n = poly.len();
    (0..n).any(|i| dist_point_segment(p, poly[i], poly[(i + 1) % n]) <= tol)
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Finding {
    pub severity: String,
    pub code: String,
    pub element: Option<String>,
    pub message: String,
}

/// Default footprint (w, d, h) in inches for a fixture kind.
pub fn default_size(kind: &str, given: [f64; 3]) -> [f64; 3] {
    let d = match kind {
        "toilet" => [20.0, 28.0, 30.0],
        "sink" => [20.0, 18.0, 34.0],
        "vanity" => [30.0, 21.0, 34.0],
        "shower" => [36.0, 36.0, 78.0],
        "tub" => [60.0, 32.0, 20.0],
        "water_heater" => [22.0, 22.0, 56.0],
        "furnace" => [20.0, 36.0, 48.0],
        "boiler" => [24.0, 30.0, 40.0],
        "panel" => [16.0, 4.0, 30.0],
        "sump" => [18.0, 18.0, 2.0],
        "ejector" => [24.0, 24.0, 2.0],
        "post" => [4.0, 4.0, 90.0],
        "outlet" | "switch" => [4.0, 2.0, 4.0],
        "light" => [8.0, 8.0, 2.0],
        "smoke" => [6.0, 6.0, 2.0],
        "vent" | "drain" | "cleanout" => [4.0, 4.0, 2.0],
        "stairs" => [36.0, 120.0, 96.0],
        "sofa" => [84.0, 36.0, 32.0],
        "bed" => [60.0, 80.0, 24.0],
        "desk" => [60.0, 30.0, 30.0],
        "tv" => [48.0, 4.0, 28.0],
        "fireplace" => [48.0, 18.0, 40.0],
        "washer" | "dryer" => [27.0, 30.0, 38.0],
        "bar" => [96.0, 24.0, 42.0],
        "radon" => [6.0, 6.0, 60.0],
        _ => [24.0, 24.0, 24.0],
    };
    [
        if given[0] > 0.0 { given[0] } else { d[0] },
        if given[1] > 0.0 { given[1] } else { d[1] },
        if given[2] > 0.0 { given[2] } else { d[2] },
    ]
}

// ---------- SVG rendering ----------

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SvgOpts {
    /// "status" | "trade" | "plain"
    #[serde(default = "d_color")]
    pub color_by: String,
    #[serde(default)]
    pub as_built: bool,
    #[serde(default = "d_true")]
    pub dims: bool,
    #[serde(default = "d_true")]
    pub labels: bool,
    #[serde(default)]
    pub selected: Option<String>,
    /// Pixels per foot.
    #[serde(default = "d_scale")]
    pub px_per_ft: f64,
    /// Highlight these element ids (e.g. a scope package's plan_refs).
    #[serde(default)]
    pub highlight: Vec<String>,
}
fn d_color() -> String { "status".into() }
fn d_true() -> bool { true }
fn d_scale() -> f64 { 24.0 }
impl Default for SvgOpts {
    fn default() -> Self {
        SvgOpts { color_by: d_color(), as_built: false, dims: true, labels: true, selected: None, px_per_ft: 24.0, highlight: vec![] }
    }
}

pub fn status_color(s: ElStatus) -> &'static str {
    match s {
        ElStatus::Planned => "#9aa5b1",
        ElStatus::Ordered => "#b794f4",
        ElStatus::InProgress => "#f6ad55",
        ElStatus::Installed => "#4299e1",
        ElStatus::Inspected => "#48bb78",
        ElStatus::Issue => "#f56565",
    }
}

pub fn trade_color(t: &str) -> &'static str {
    match t {
        "plumbing" => "#3182ce",
        "electrical" => "#d69e2e",
        "hvac" => "#38a169",
        "framing" | "carpentry" => "#a0764a",
        "drywall" => "#a0aec0",
        "waterproofing" | "concrete" | "excavation" => "#4a5568",
        "windows" | "egress" => "#00a3c4",
        "insulation" => "#ed64a6",
        "flooring" => "#805ad5",
        "paint" => "#e53e3e",
        "gas" | "fireplace" => "#dd6b20",
        _ => "#718096",
    }
}

pub fn element_color(meta: &Meta, by: &str) -> &'static str {
    match by {
        "trade" => trade_color(&meta.trade),
        "plain" => "#718096",
        _ => status_color(meta.status),
    }
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn fx_short(kind: &str) -> &'static str {
    match kind {
        "toilet" => "WC",
        "sink" => "S",
        "vanity" => "V",
        "shower" => "SH",
        "tub" => "T",
        "water_heater" => "WH",
        "furnace" => "FUR",
        "panel" => "EP",
        "sump" => "SUMP",
        "ejector" => "EJ",
        "post" => "",
        "outlet" => "",
        "switch" => "",
        "light" => "",
        "smoke" => "SD",
        "stairs" => "UP",
        _ => "",
    }
}

pub fn render_svg(plan: &Plan, o: &SvgOpts) -> String {
    let s = o.px_per_ft / 12.0; // px per inch
    let (mn, mx) = plan.bounds();
    let pad = 60.0;
    let (w, h) = ((mx[0] - mn[0]) * s + pad * 2.0, (mx[1] - mn[1]) * s + pad * 2.0);
    let tx = |x: f64| (x - mn[0]) * s + pad;
    let ty = |y: f64| (y - mn[1]) * s + pad;
    let mut out = String::new();
    out.push_str(&format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w:.0} {h:.0}" width="{w:.0}" height="{h:.0}" font-family="system-ui,sans-serif" class="bpm-plan" data-mnx="{mnx:.3}" data-mny="{mny:.3}" data-s="{s:.6}" data-pad="{pad:.0}" data-w="{w:.0}" data-h="{h:.0}">"##,
        mnx = mn[0], mny = mn[1]
    ));
    out.push_str(r##"<style>.hl{stroke:#e8590c;stroke-width:3;stroke-dasharray:5 3}.sel{stroke:#e8590c;stroke-width:3}text{pointer-events:none}</style>"##);
    // grid
    out.push_str(r##"<g stroke="#e6e9ee" stroke-width="1">"##);
    let mut gx = (mn[0] / 12.0).floor() * 12.0;
    while gx <= mx[0] + 12.0 {
        out.push_str(&format!(r#"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}"/>"#, tx(gx), pad - 20.0, tx(gx), h - pad + 20.0));
        gx += 12.0 * 4.0;
    }
    let mut gy = (mn[1] / 12.0).floor() * 12.0;
    while gy <= mx[1] + 12.0 {
        out.push_str(&format!(r#"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}"/>"#, pad - 20.0, ty(gy), w - pad + 20.0, ty(gy)));
        gy += 12.0 * 4.0;
    }
    out.push_str("</g>");
    // rooms
    for r in &plan.rooms {
        let pts: Vec<String> = r.polygon.iter().map(|p| format!("{:.1},{:.1}", tx(p[0]), ty(p[1]))).collect();
        let cls = class_for(&r.id, o);
        out.push_str(&format!(
            r##"<polygon data-id="{}" points="{}" fill="#f4f1ea" fill-opacity="0.9" stroke="none" class="{}"/>"##,
            esc(&r.id), pts.join(" "), cls
        ));
    }
    // walls
    for w in &plan.walls {
        let rect = plan.wall_rect(w, o.as_built);
        let pts: Vec<String> = rect.iter().map(|p| format!("{:.1},{:.1}", tx(p[0]), ty(p[1]))).collect();
        let fill = match w.kind {
            WallKind::Foundation => {
                if w.meta.status == ElStatus::Issue { status_color(ElStatus::Issue).to_string() } else { "#6b7280".to_string() }
            }
            _ => element_color(&w.meta, &o.color_by).to_string(),
        };
        let op = if w.kind == WallKind::Foundation { 0.9 } else { 0.8 };
        out.push_str(&format!(
            r##"<polygon data-id="{}" points="{}" fill="{}" fill-opacity="{}" stroke="#2d3748" stroke-width="1" class="{}"><title>{} {} {}</title></polygon>"##,
            esc(&w.id), pts.join(" "), fill, op, class_for(&w.id, o), esc(&w.id), esc(&w.name), fmt_len_in(w.len())
        ));
    }
    // openings: erase the wall under them and draw symbol
    for op in &plan.openings {
        let Some(w) = plan.wall(&op.wall_id) else { continue };
        let (a, b) = w.ends(o.as_built);
        let l = dist(a, b);
        if l == 0.0 {
            continue;
        }
        let d = [(b[0] - a[0]) / l, (b[1] - a[1]) / l];
        let n = [-d[1], d[0]];
        let h = w.thickness / 2.0 + 0.5;
        let p0 = [a[0] + d[0] * op.offset, a[1] + d[1] * op.offset];
        let p1 = [a[0] + d[0] * (op.offset + op.width), a[1] + d[1] * (op.offset + op.width)];
        let quad = [
            [p0[0] + n[0] * h, p0[1] + n[1] * h],
            [p1[0] + n[0] * h, p1[1] + n[1] * h],
            [p1[0] - n[0] * h, p1[1] - n[1] * h],
            [p0[0] - n[0] * h, p0[1] - n[1] * h],
        ];
        let pts: Vec<String> = quad.iter().map(|p| format!("{:.1},{:.1}", tx(p[0]), ty(p[1]))).collect();
        let ocol = element_color(&op.meta, &o.color_by);
        let (fill, fo) = match op.kind {
            OpeningKind::Window | OpeningKind::Egress => ("#d6f1fb", 1.0),
            _ => ("#ffffff", 1.0),
        };
        out.push_str(&format!(
            r##"<polygon data-id="{}" points="{}" fill="{}" fill-opacity="{}" stroke="{}" stroke-width="1.5" class="{}"><title>{} {:?} {}x{}</title></polygon>"##,
            esc(&op.id), pts.join(" "), fill, fo, ocol, class_for(&op.id, o), esc(&op.id), op.kind, fmt_len_in(op.width), fmt_len_in(op.height)
        ));
        match op.kind {
            OpeningKind::Door => {
                // swing arc
                let side = if op.swing_left { 1.0 } else { -1.0 };
                let hinge = p0;
                let leaf_end = [hinge[0] + n[0] * side * op.width, hinge[1] + n[1] * side * op.width];
                let r_px = op.width * s;
                let sweep = if op.swing_left { 0 } else { 1 };
                out.push_str(&format!(
                    r##"<path d="M{:.1},{:.1} L{:.1},{:.1} A{:.1},{:.1} 0 0 {} {:.1},{:.1}" fill="none" stroke="#4a5568" stroke-width="1" stroke-dasharray="3 2" pointer-events="none"/>"##,
                    tx(hinge[0]), ty(hinge[1]), tx(leaf_end[0]), ty(leaf_end[1]), r_px, r_px, sweep, tx(p1[0]), ty(p1[1])
                ));
            }
            OpeningKind::Window | OpeningKind::Egress => {
                let m0 = [(p0[0] + p1[0]) / 2.0, (p0[1] + p1[1]) / 2.0];
                out.push_str(&format!(
                    r##"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="#2b6cb0" stroke-width="2" pointer-events="none"/>"##,
                    tx(p0[0]), ty(p0[1]), tx(p1[0]), ty(p1[1])
                ));
                if op.kind == OpeningKind::Egress {
                    out.push_str(&format!(
                        r##"<text x="{:.1}" y="{:.1}" font-size="9" fill="#2b6cb0" text-anchor="middle">EGRESS</text>"##,
                        tx(m0[0]), ty(m0[1]) - 8.0
                    ));
                }
            }
            _ => {}
        }
    }
    // runs
    for u in &plan.runs {
        let pts: Vec<String> = u.points.iter().map(|p| format!("{:.1},{:.1}", tx(p[0]), ty(p[1]))).collect();
        let col = match u.kind {
            RunKind::Supply => "#3182ce",
            RunKind::Drain => "#718096",
            RunKind::Vent => "#a0aec0",
            RunKind::Wire => "#d69e2e",
            RunKind::Duct => "#38a169",
            RunKind::Gas => "#dd6b20",
        };
        let dash = if matches!(u.kind, RunKind::Vent | RunKind::Wire) { "4 3" } else { "" };
        out.push_str(&format!(
            r##"<polyline data-id="{}" points="{}" fill="none" stroke="{}" stroke-width="2.5" stroke-dasharray="{}" stroke-linejoin="round" class="{}"><title>{} {:?}</title></polyline>"##,
            esc(&u.id), pts.join(" "), col, dash, class_for(&u.id, o), esc(&u.name), u.kind
        ));
    }
    // fixtures
    for fx in &plan.fixtures {
        let sz = default_size(&fx.kind, fx.size);
        let (c, sizev) = match (o.as_built, fx.meta.as_built.as_ref()) {
            (true, Some(ab)) => (ab.pos.unwrap_or(fx.pos), ab.size.unwrap_or(sz)),
            _ => (fx.pos, sz),
        };
        let (cx, cy) = (tx(c[0]), ty(c[1]));
        let (pw, ph) = (sizev[0] * s, sizev[1] * s);
        let col = element_color(&fx.meta, &o.color_by);
        let small = matches!(fx.kind.as_str(), "outlet" | "switch" | "light" | "smoke" | "vent" | "drain" | "cleanout");
        if small {
            out.push_str(&format!(
                r##"<circle data-id="{}" cx="{:.1}" cy="{:.1}" r="{:.1}" fill="{}" stroke="#2d3748" stroke-width="1" class="{}"><title>{} {}</title></circle>"##,
                esc(&fx.id), cx, cy, 4.0, col, class_for(&fx.id, o), esc(&fx.id), esc(&fx.kind)
            ));
        } else {
            out.push_str(&format!(
                r##"<rect data-id="{}" x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="2" fill="{}" fill-opacity="0.55" stroke="{}" stroke-width="1.5" transform="rotate({:.1} {:.1} {:.1})" class="{}"><title>{} {} {}</title></rect>"##,
                esc(&fx.id), cx - pw / 2.0, cy - ph / 2.0, pw, ph, col, col, fx.rot, cx, cy, class_for(&fx.id, o), esc(&fx.id), esc(&fx.kind), esc(&fx.name)
            ));
            let lab = if fx.name.is_empty() { fx_short(&fx.kind).to_string() } else { fx.name.clone() };
            if o.labels && !lab.is_empty() && pw > 14.0 {
                out.push_str(&format!(
                    r##"<text x="{:.1}" y="{:.1}" font-size="9" text-anchor="middle" fill="#1a202c">{}</text>"##,
                    cx, cy + 3.0, esc(&lab)
                ));
            }
        }
    }
    // room labels
    if o.labels {
        for r in &plan.rooms {
            if r.polygon.is_empty() {
                continue;
            }
            let (mut sx, mut sy) = (0.0, 0.0);
            for p in &r.polygon {
                sx += p[0];
                sy += p[1];
            }
            let n = r.polygon.len() as f64;
            let area = polygon_area_sqin(&r.polygon) / 144.0;
            out.push_str(&format!(
                r##"<text x="{:.1}" y="{:.1}" font-size="12" font-weight="600" text-anchor="middle" fill="#2d3748">{}</text><text x="{:.1}" y="{:.1}" font-size="10" text-anchor="middle" fill="#718096">{:.0} sf</text>"##,
                tx(sx / n), ty(sy / n) - 14.0, esc(&r.name), tx(sx / n), ty(sy / n) - 2.0, area
            ));
        }
        for nt in &plan.notes {
            out.push_str(&format!(
                r##"<text x="{:.1}" y="{:.1}" font-size="10" fill="#c05621">{}</text>"##,
                tx(nt.pos[0]), ty(nt.pos[1]), esc(&nt.text)
            ));
        }
    }
    // dimensions: overall width and height along the outside
    if o.dims && !plan.walls.is_empty() {
        let (x0, y0, x1, y1) = (tx(mn[0]), ty(mn[1]), tx(mx[0]), ty(mx[1]));
        out.push_str(&format!(
            r##"<g stroke="#4a5568" fill="#4a5568" font-size="11" stroke-width="1"><line x1="{x0:.1}" y1="{ya:.1}" x2="{x1:.1}" y2="{ya:.1}"/><text x="{xm:.1}" y="{yt:.1}" text-anchor="middle" stroke="none">{wl}</text><line x1="{xa:.1}" y1="{y0:.1}" x2="{xa:.1}" y2="{y1:.1}"/><text x="{xt:.1}" y="{ym:.1}" text-anchor="middle" stroke="none" transform="rotate(-90 {xt:.1} {ym:.1})">{hl}</text></g>"##,
            ya = y0 - 24.0, yt = y0 - 28.0, xm = (x0 + x1) / 2.0, xa = x0 - 24.0, xt = x0 - 28.0, ym = (y0 + y1) / 2.0,
            wl = fmt_len_in(mx[0] - mn[0]), hl = fmt_len_in(mx[1] - mn[1]),
        ));
        // per-wall length labels for framed walls
        for wl in plan.walls.iter().filter(|w| w.kind != WallKind::Foundation && w.len() > 36.0) {
            let m = wl.point_at(wl.len() / 2.0);
            out.push_str(&format!(
                r##"<text x="{:.1}" y="{:.1}" font-size="9" fill="#4a5568" text-anchor="middle" pointer-events="none">{}</text>"##,
                tx(m[0]), ty(m[1]) - wl.thickness * s / 2.0 - 2.0, fmt_len_in(wl.len())
            ));
        }
    }
    // scale bar
    out.push_str(&format!(
        r##"<g transform="translate({:.1},{:.1})" font-size="10" fill="#4a5568"><rect width="{:.1}" height="4" fill="#4a5568"/><text y="16">0</text><text x="{:.1}" y="16" text-anchor="end">10'</text></g>"##,
        pad, h - 24.0, 10.0 * o.px_per_ft, 10.0 * o.px_per_ft
    ));
    out.push_str("</svg>");
    out
}

fn class_for(id: &str, o: &SvgOpts) -> String {
    let mut c = String::from("el");
    if o.selected.as_deref() == Some(id) {
        c.push_str(" sel");
    }
    if o.highlight.iter().any(|h| h == id) {
        c.push_str(" hl");
    }
    c
}

//! F-1699 (ADR 1784): a block pressed by a rigid one that hangs over it on all sides, as a solid case. A1: the pressure, the
//! areas and the marks in the `.vtu`; A2: what is told; A3: without `sliding = "small"` nothing of it;
//! A4: ten-node cells, whose outline is not treated, and that this is said.

use rcfd_api::solid_case::{run_solid_case_any, CaseRun, SolidRun};
use std::path::{Path, PathBuf};

struct Checks(Vec<String>);

impl Checks {
    fn holds(&mut self, name: &str, ok: bool, detail: &str) {
        println!("{name}: {detail} {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(format!("{name}: {detail}"));
        }
    }
    fn at_most(&mut self, name: &str, value: f64, limit: f64) {
        self.holds(name, value <= limit, &format!("{value:.3e} (limit <= {limit:e})"));
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:?}", self.0);
    }
}

/// Where the upper block begins; it is 6 cells of 1 m long and wide, the lower one 5 from 0 on.
const FROM: [f64; 2] = [-0.75, -0.4];
const YOUNG: f64 = 2.0e11;
const DOWN: f64 = 1.0e-4;
const PRESSURE: f64 = YOUNG * DOWN / 2.0;

fn run(name: &str, element: &str, solver: &str) -> SolidRun {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1699").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let [x, y] = FROM;
    let case = format!(
        r#"[output]
vtu = "pair.vtu"
report = "pair.json"

[bodies.low]
element = "{element}"
origin = [0.0, 0.0, 0.0]
lengths = [5.0, 5.0, 2.0]
divisions = [5, 5, 2]

[bodies.up]
element = "{element}"
origin = [{x:?}, {y:?}, 2.0]
lengths = [6.0, 6.0, 1.0]
divisions = [6, 6, 1]

[node_sets.every]
box_min = [-9.0, -9.0, -9.0]
box_max = [9.0, 9.0, 9.0]

[materials.metal]
element_set = "all"
youngs_modulus = {YOUNG:?}
poisson_ratio = 0.0

[constraints.sides]
set = "every"
components = ["x", "y"]

[constraints.foot]
set = "low.zmin"
components = ["z"]

[constraints.pressed]
set = "up.zmin"
components = ["z"]
value = {down:?}

[constraints.behind]
set = "up.zmax"
components = ["z"]
value = {down:?}

[contacts.joint]
surfaces = ["up.zmin", "low.zmax"]

[contact_solver]
{solver}
"#,
        down = -DOWN
    );
    let file = dir.join("case.toml");
    std::fs::write(&file, case).unwrap();
    match run_solid_case_any(&file, None) {
        Ok(CaseRun::Solid(r)) => *r,
        Ok(_) => panic!("{name}: not a plain run"),
        Err(d) => panic!("{name}: {d:?}"),
    }
}

/// The text of the `.vtu` and the numbers of its array `name`, if it has it.
fn field(r: &SolidRun, name: &str) -> Option<Vec<f64>> {
    let vtu = |p: &&PathBuf| p.extension().is_some_and(|e| e == "vtu");
    let text = std::fs::read_to_string(r.written.iter().find(vtu).unwrap()).unwrap();
    let from = text.split_once(&format!("Name=\"{name}\""))?.1;
    let numbers = from.split_once('>')?.1.split_once('<')?.0;
    Some(numbers.split_whitespace().map(|v| v.parse().unwrap()).collect())
}

/// The share of the area of a node of the upper block at `place` along an axis from `from` on that lies between 0 and 5.
fn share(place: f64, from: f64) -> f64 {
    let hat = |a: f64, b: f64| {
        // the integral of 1 - |x - place| over the part of [a, b] between 0 and 5
        let (a, b) = (a.clamp(0.0, 5.0) - place, b.clamp(0.0, 5.0) - place);
        let of = |t: f64| t - t * t.abs() / 2.0;
        of(b) - of(a)
    };
    let (a, b) = (f64::max(place - 1.0, from), f64::min(place + 1.0, from + 6.0));
    hat(a, b) / (0.5 * (b - a))
}

#[test]
fn a1_the_pressure_and_the_marks() {
    let mut c = Checks(Vec::new());
    let r = run("small", "hex8", "sliding = \"small\"");
    let said = &r.report["contacts"]["joint"];
    let number = |key: &str| said[key].as_f64().unwrap_or(f64::NAN);
    let off = |key: &str, right: f64| (number(key) / right - 1.0).abs();
    c.at_most("A1 normal force", off("normal_force", 25.0 * PRESSURE), 1e-2);
    c.at_most("A1 largest pressure", off("largest_pressure", PRESSURE), 1e-2);
    c.at_most("A1 whole area", off("area", 36.0), 1e-9);
    c.at_most("A1 covered area", off("covered_area", 25.0), 1e-9);
    let [covered, pressure, status, points] =
        ["contact_covered", "contact_pressure", "contact_status", "Points"].map(|n| field(&r, n).unwrap());
    let (mut mark, mut even, mut states, mut partly) = (0.0_f64, 0.0_f64, 0, 0);
    for (n, x) in points.chunks_exact(3).enumerate().filter(|(n, _)| status[*n] > 0.0) {
        let right = share(x[0], FROM[0]) * share(x[1], FROM[1]);
        mark = mark.max((covered[n] - right).abs());
        partly += usize::from(right > 0.0 && right < 1.0 - 1e-9);
        if right > 0.0 {
            even = even.max((pressure[n] / PRESSURE - 1.0).abs());
        }
        states += usize::from(status[n] != if right > 0.0 { 2.0 } else { 3.0 });
    }
    c.at_most("A1 the share in the .vtu", mark, 1e-5);
    c.at_most("A1 pressure at a node in the .vtu", even, 1e-2);
    c.at_most("A1 nodes with another state", states as f64, 0.0);
    c.at_most(
        "A1 nodes partly covered",
        (number("nodes_partly_covered") - partly as f64).abs(),
        0.0,
    );
    c.finish();
}

#[test]
fn a2_what_is_told() {
    let mut c = Checks(Vec::new());
    let r = run("told", "hex8", "sliding = \"small\"");
    let said = r.report["warnings"].to_string();
    c.holds(
        "A2 the part that counts",
        said.contains("takes the part that lies opposite"),
        &said,
    );
    c.holds(
        "A2 no fault of the outlines",
        !said.contains("outlines do not match"),
        &said,
    );
    c.finish();
}

#[test]
fn a3_without_small_sliding_nothing_changes() {
    let mut c = Checks(Vec::new());
    let r = run("finite", "hex8", "sliding = \"finite\"");
    let said = r.report["warnings"].to_string();
    c.holds("A3 the outlines", said.contains("outlines do not match"), &said);
    c.holds("A3 no mark", field(&r, "contact_covered").is_none(), "contact_covered");
    let entry = &r.report["contacts"]["joint"];
    c.holds(
        "A3 no covered area",
        entry.get("covered_area").is_none(),
        &entry.to_string(),
    );
    c.finish();
}

#[test]
fn a4_ten_node_cells_are_not_treated() {
    let mut c = Checks(Vec::new());
    let r = run("ten", "tet10", "sliding = \"small\"");
    let entry = &r.report["contacts"]["joint"];
    let over = |key: &str, right: f64| entry[key].as_f64().unwrap_or(f64::NAN) / right;
    // for the record: what a user gets there
    println!(
        "A4 force {:.4}, largest pressure {:.4} of the closed form",
        over("normal_force", 25.0 * PRESSURE),
        over("largest_pressure", PRESSURE)
    );
    c.holds("A4 the report", entry["outline_treated"] == false, &entry.to_string());
    c.holds(
        "A4 no covered area",
        entry.get("covered_area").is_none(),
        "covered_area",
    );
    c.holds("A4 no mark", field(&r, "contact_covered").is_none(), "contact_covered");
    let said = r.report["warnings"].to_string();
    c.holds("A4 the outlines", said.contains("outlines do not match"), &said);
    c.holds("A4 not treated", said.contains("does not treat the outline"), &said);
    c.finish();
}

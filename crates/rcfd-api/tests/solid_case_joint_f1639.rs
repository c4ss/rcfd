//! F-1639 (ADR 1720): a split joint whose two faces have equal outlines and meshes that do not match, preloaded by a bolt
//! beside it. C1, C2: tightened and under load, on meshes on which a point goes to and fro between two target faces for ever
//! when its face is chosen anew in every iteration; C3: against matching meshes; C4: what a solve without a solution says and
//! leaves; C5: a line for every iteration; C6: one value of `expansion`. Every value is printed.

use rcfd_api::solid_case::{run_solid_case_any, watching, CaseRun, SolidOutcome, SolidRun, SolveLine};
use serde_json::Value;
use std::cell::RefCell;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::rc::Rc;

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

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1639").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

type Outcome = Result<Box<SolidRun>, String>;

/// The run of `text` in `dir`, and the lines it said.
fn run(dir: &Path, text: &str) -> (Outcome, Vec<SolveLine>) {
    let file = dir.join("case.toml");
    std::fs::write(&file, text).unwrap();
    let lines: Rc<RefCell<Vec<SolveLine>>> = Rc::default();
    let kept = lines.clone();
    let r = watching(
        move |l: &SolveLine| kept.borrow_mut().push(l.clone()),
        || run_solid_case_any(&file, None),
    );
    let r = match r {
        Ok(CaseRun::Solid(r)) => Ok(r),
        Ok(_) => panic!("not a plain run"),
        Err(d) => Err(d.into_iter().map(|d| format!("{}: {}; ", d.path, d.message)).collect()),
    };
    (r, lines.take())
}

/// The preload, N.
const PULL: f64 = 5.0e3;
/// The load that lifts the cover, N.
const LIFT: f64 = 2.0e3;
/// The side of the joint along x and y, m.
const SIDE: f64 = 0.02;
/// The cells of the cover and of the base along x, y, z. With the face of a point chosen anew in every iteration the first two
/// go round while the bolt is tightened, the third under load.
const MESHES: [[[usize; 3]; 2]; 3] = [[[3, 4, 2], [2, 3, 2]], [[3, 5, 2], [4, 4, 2]], [[4, 3, 2], [2, 3, 2]]];

/// A base and a cover of 20 x 20 x 15 mm on each other, and beside them nut, bolt and head in one column, tied to them. The
/// plane x = 0 is one of symmetry. `load` lifts the cover, N.
fn joint(cover: [usize; 3], base: [usize; 3], load: f64, more: &str) -> String {
    let mut s = String::from("[output]\nvtu = \"joint.vtu\"\nreport = \"joint.json\"\n\n");
    let bodies = [
        ("base", [0.0, 0.0, -0.015], [SIDE, SIDE, 0.015], base),
        ("cover", [0.0, 0.0, 0.0], [SIDE, SIDE, 0.015], cover),
        ("nut", [SIDE, 0.004, -0.013], [0.008, 0.012, 0.008], [2, 2, 2]),
        ("bolt", [SIDE, 0.004, -0.005], [0.008, 0.012, 0.01], [2, 2, 2]),
        ("head", [SIDE, 0.004, 0.005], [0.008, 0.012, 0.008], [2, 2, 2]),
    ];
    for (name, origin, lengths, divisions) in bodies {
        writeln!(
            s,
            "[bodies.{name}]\nelement = \"tet10\"\norigin = {origin:?}\nlengths = {lengths:?}\ndivisions = {divisions:?}\n"
        )
        .unwrap();
    }
    s += "[materials.steel]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\n\n";
    let held = [
        ("base.zmin", "z"),
        ("base.xmin", "x"),
        ("cover.xmin", "x"),
        ("base.ymin", "y"),
        ("cover.ymin", "y"),
    ];
    for (i, (set, k)) in held.into_iter().enumerate() {
        writeln!(s, "[constraints.c{i}]\nset = \"{set}\"\ncomponents = [\"{k}\"]\n").unwrap();
    }
    let ties = [
        ("nut", "nut.xmin", "base.xmax"),
        ("head", "head.xmin", "cover.xmax"),
        ("low", "bolt.zmin", "nut.zmax"),
        ("high", "bolt.zmax", "head.zmin"),
    ];
    for (name, a, b) in ties {
        writeln!(s, "[ties.{name}]\nsurfaces = [\"{a}\", \"{b}\"]\n").unwrap();
    }
    write!(
        s,
        "[contacts.split]\nsurfaces = [\"cover.zmin\", \"base.zmax\"]\ninterference = 1e-7\n\n\
         [preloads.bolt]\nelement_set = \"bolt.all\"\norigin = [{SIDE:?}, 0.0, 0.0]\nnormal = [0.0, 0.0, 1.0]\nforce = {PULL:?}\n\n{more}"
    )
    .unwrap();
    if load > 0.0 {
        writeln!(
            s,
            "[loads.lift]\nkind = \"traction\"\nset = \"cover.zmax\"\ntraction = [0.0, 0.0, {:?}]\n",
            load / (SIDE * SIDE)
        )
        .unwrap();
    }
    s
}

fn number(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}

/// The mean of `u_z` of the cover less that of the base at the nodes of the joint on x = 0.
fn opening(r: &SolidRun) -> f64 {
    let SolidOutcome::Static { result, .. } = &r.outcome else {
        panic!("not static")
    };
    let mesh = r.setup.model.mesh();
    let mean = |set: &str| {
        let on = |n: &usize| mesh.nodes()[*n][0].abs() < 1e-9;
        let nodes: Vec<usize> = mesh.surface_set_nodes(set).unwrap().into_iter().filter(on).collect();
        nodes.iter().map(|&n| result.displacement(n)[2]).sum::<f64>() / nodes.len() as f64
    };
    mean("cover.zmin") - mean("base.zmax")
}

/// Every residual with which a solve of `lines` ended.
fn ends(lines: &[SolveLine]) -> Vec<f64> {
    let last = |i: &usize| !lines.get(i + 1).is_some_and(|next| next.value["iteration"] != 0);
    let ended = (0..lines.len()).filter(last);
    ended.map(|i| number(&lines[i].value["residual"])).collect()
}

#[test]
fn c1_c2_c3_c5_a_joint_with_equal_outlines_ends_tightened_and_under_load() {
    let mut c = Checks(Vec::new());
    let (r, _) = run(&scratch("matching"), &joint([4, 4, 2], [4, 4, 2], LIFT, ""));
    let same = r.unwrap_or_else(|m| panic!("{m}"));
    let same = (number(&same.report["preloads"]["bolt"]["force"]), opening(&same));
    println!("C3 matching: force of the bolt {} N, opening {:e} m", same.0, same.1);
    for (k, [cover, base]) in MESHES.into_iter().enumerate() {
        for load in [0.0, LIFT] {
            let name = format!("mesh {k}, {load} N");
            let (r, lines) = run(&scratch(&format!("joint{k}")), &joint(cover, base, load, ""));
            for l in &lines {
                println!("{}", l.text);
            }
            let r = match r {
                Ok(r) => r,
                Err(m) => {
                    c.holds(&format!("C1 {name}"), false, &m);
                    continue;
                }
            };
            println!("{name}: {} {}", r.report["preloads"], r.report["contacts"]);
            let worst = ends(&lines).into_iter().fold(0.0, f64::max);
            c.at_most(&format!("C1 {name}, residual"), worst, 1e-10);
            let bolt = &r.report["preloads"]["bolt"];
            c.at_most(
                &format!("C2 {name}, preload"),
                (number(&bolt["preload"]) - PULL).abs() / PULL,
                1e-6,
            );
            let normal = number(&r.report["contacts"]["split"]["force"][2]);
            c.at_most(
                &format!("C2 {name}, force of the joint and the lift against the bolt"),
                (normal + load - number(&bolt["force"])).abs() / PULL,
                1e-6,
            );
            let step = &r.report["contact_steps"][0];
            let want = step["iterations"].as_u64().unwrap() + step["solves"].as_u64().unwrap();
            let said = lines.iter().filter(|l| l.value["stage"] == "under load").count() as u64;
            c.holds(&format!("C5 {name}, lines"), said == want, &format!("{said} of {want}"));
            if k == 0 && load == 0.0 {
                let count = |l: &SolveLine, what: &str| l.value["changed"]["split"][what].as_u64();
                let faces_alone = |l: &SolveLine| {
                    count(l, "other_face") > Some(0) && count(l, "closed") == Some(0) && count(l, "opened") == Some(0)
                };
                let circle = lines.windows(2).any(|w| w.iter().all(faces_alone));
                c.holds("N1 a point changes its face again and again", circle, "seen");
            }
            if load > 0.0 {
                let force = number(&bolt["force"]);
                c.at_most(&format!("C3 {name}, bolt"), (force / same.0 - 1.0).abs(), 2e-2);
                c.at_most(&format!("C3 {name}, opening"), (opening(&r) / same.1 - 1.0).abs(), 1e-1);
            }
        }
    }
    c.finish();
}

#[test]
fn c4_a_solve_without_a_solution_says_where_and_leaves_its_last_state_marked() {
    let mut c = Checks(Vec::new());
    let dir = scratch("few");
    let few = "[contact_solver]\nmax_iterations = 2\n\n";
    let (r, lines) = run(&dir, &joint(MESHES[0][0], MESHES[0][1], 0.0, few));
    let said = r.err().unwrap_or_default();
    println!("{said}");
    let of_last = lines.last().map_or(&Value::Null, |l| &l.value["changed"]["split"]);
    let changed: u64 = ["other_face", "closed", "opened"]
        .iter()
        .filter_map(|k| of_last[k].as_u64())
        .sum();
    c.holds(
        "C4 not converged",
        said.contains("not converged in 2 iterations"),
        "said",
    );
    let points = format!("contact 'split': {changed} contactor points");
    c.holds(
        "C4 the contact and the number of points",
        changed > 0 && said.contains(&points),
        &points,
    );
    let place: Vec<f64> = said
        .split_once("at (")
        .and_then(|(_, rest)| rest.split_once(')'))
        .map_or(Vec::new(), |(x, _)| {
            x.split(", ").filter_map(|v| v.parse().ok()).collect()
        });
    let inside = place.len() == 3 && place[..2].iter().all(|x| (0.0..=SIDE).contains(x)) && place[2] == 0.0;
    c.holds("C4 a place in the joint", inside, &format!("{place:?}"));
    let state = std::fs::read_to_string(dir.join("joint.not-a-solution.vtu")).unwrap_or_default();
    let names: Vec<&str> = state
        .split("Name=\"")
        .skip(1)
        .filter_map(|s| s.split('"').next())
        .collect();
    println!("C4 arrays of the last state: {names:?}");
    let marked = ["not_a_solution_displacement", "not_a_solution_changing"];
    c.holds("C4 the arrays", marked.iter().all(|m| names.contains(m)), "both there");
    let result = ["displacement", "von_mises", "stress", "contact_pressure"];
    c.holds(
        "C4 no array of a result",
        !result.iter().any(|m| names.contains(m)),
        "none",
    );
    c.holds(
        "C4 the file is named",
        said.contains("joint.not-a-solution.vtu"),
        "said",
    );
    let left = ["joint.vtu", "joint.json"].iter().any(|f| dir.join(f).exists());
    c.holds("C4 no result", !left, "neither .vtu nor report");
    c.finish();
}

#[test]
fn c6_one_value_of_expansion_is_that_of_the_material() {
    let mut c = Checks(Vec::new());
    let case = |material: &str, table: &str| {
        format!(
            "[bodies.block]\nlengths = [0.1, 0.02, 0.02]\ndivisions = [4, 2, 2]\n\n\
             [materials.steel]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\n{material}\n\
             [constraints.all]\nset = \"block.xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n\
             [temperature]\nreference = 293.0\nuniform = 393.0\n\n{table}"
        )
    };
    let table = "[temperature.materials.steel]\nexpansion = [1.2e-5]\n";
    let bits = |text: &str| -> Vec<u64> {
        let (r, _) = run(&scratch("heat"), text);
        let r = r.unwrap_or_else(|m| panic!("{m}"));
        let SolidOutcome::Static { result, .. } = &r.outcome else {
            panic!("not static")
        };
        result.displacement_values().iter().map(|v| v.to_bits()).collect()
    };
    let (one, other) = (bits(&case("", table)), bits(&case("expansion = 1.2e-5\n", "")));
    let moves = other.iter().any(|b| f64::from_bits(*b).abs() > 1e-5);
    c.holds("C6 equal bits", one == other && moves, &format!("{} values", one.len()));
    let (r, _) = run(&scratch("heat"), &case("expansion = 1.2e-5\n", table));
    let said = r.err().unwrap_or_default();
    c.holds(
        "C6 both given",
        said.contains("temperature.materials.steel.expansion"),
        &said,
    );
    c.finish();
}

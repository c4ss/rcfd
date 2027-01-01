//! F-1666 (ADR 1748): `[flat_faces.<name>]`, a face that stays flat and moves freely along a direction. Heat and a force by
//! hand (A, B), the free run against the interpolation between two held ones (C), states against static cases (D), a contact
//! (E), a preload (F), ties (G), modes (H), springs (I) and the refusals (J). Every value is printed.

use rcfd_api::solid_case::{run_solid_case_any, CaseRun, Part2Outcome, SolidCase};
use serde_json::Value;
use std::path::{Path, PathBuf};

const E: f64 = 2e11;
const EXPANSION: f64 = 1.2e-5;
const RISE: f64 = 100.0;
const L: f64 = 0.4;
const W: f64 = 0.1;
const AREA: f64 = W * W;
const FORCE: f64 = 1e5;
/// The stress of the heating in a block that can not grow.
const HELD: f64 = E * EXPANSION * RISE;

fn mesh(divisions: [usize; 3]) -> String {
    format!("[mesh]\nelement = \"hex8\"\nlengths = [{L}, {W}, {W}]\ndivisions = {divisions:?}\n\n")
}

fn body(name: &str, origin: [f64; 3], lengths: [f64; 3], divisions: [usize; 3]) -> String {
    format!("[bodies.{name}]\norigin = {origin:?}\nlengths = {lengths:?}\ndivisions = {divisions:?}\n\n")
}

fn material(name: &str, set: &str, e: f64, nu: f64, expansion: f64) -> String {
    format!(
        "[materials.{name}]\nelement_set = \"{set}\"\nyoungs_modulus = {e:?}\npoisson_ratio = {nu:?}\nexpansion = \
         {expansion:?}\ndensity = 7800.0\n\n"
    )
}

fn steel(nu: f64) -> String {
    material("steel", "all", E, nu, EXPANSION)
}

/// Constraints `c0`, `c1`, ... of a set, a component and a value.
fn held(list: &[(&str, &str, f64)]) -> String {
    let one = |(i, (set, c, v)): (usize, &(&str, &str, f64))| {
        format!("[constraints.c{i}]\nset = \"{set}\"\ncomponents = [\"{c}\"]\nvalue = {v:?}\n\n")
    };
    list.iter().enumerate().map(one).collect()
}

const PLANES: [(&str, &str, f64); 3] = [("xmin", "x", 0.0), ("ymin", "y", 0.0), ("zmin", "z", 0.0)];

/// The node sets of the planes of a case with bodies; `long` is its length.
fn sets(long: f64) -> String {
    let one = |name: &str, c: usize, at: f64| {
        let (mut lo, mut hi) = ([-9.0; 3], [9.0; 3]);
        (lo[c], hi[c]) = (at - 1e-4, at + 1e-4);
        format!("[node_sets.{name}]\nbox_min = {lo:?}\nbox_max = {hi:?}\n\n")
    };
    one("xmin", 0, 0.0) + &one("xmax", 0, long) + &one("ymin", 1, 0.0) + &one("zmin", 2, 0.0)
}

fn hot() -> String {
    format!("[temperature]\nreference = 300.0\nuniform = {:?}\n\n", 300.0 + RISE)
}

fn face(direction: [f64; 3], force: f64) -> String {
    format!("[flat_faces.cut]\nset = \"xmax\"\ndirection = {direction:?}\nforce = {force:?}\n\n")
}

const X: [f64; 3] = [2.0, 0.0, 0.0];

fn scratch(tag: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1666").join(tag);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

struct Done {
    run: CaseRun,
    report: Value,
    arrays: Vec<(String, Vec<f64>)>,
    nodes: Vec<[f64; 3]>,
}

fn run(tag: &str, text: &str) -> Done {
    let dir = scratch(tag);
    let (case, out) = (dir.join("case.toml"), dir.join("out"));
    std::fs::create_dir_all(&out).unwrap();
    std::fs::write(&case, format!("{text}[output]\nvtu = \"r.vtu\"\nreport = \"r.json\"\n")).unwrap();
    let run = run_solid_case_any(&case, Some(&out)).unwrap_or_else(|d| panic!("{tag}: {d:?}\n{text}"));
    let (report, nodes) = match &run {
        CaseRun::Solid(r) => (r.report.clone(), r.setup.model.mesh().nodes().to_vec()),
        CaseRun::Part2(r) => (r.report.clone(), r.setup.model.mesh().nodes().to_vec()),
        _ => panic!("{tag}: another run"),
    };
    let vtu = std::fs::read_to_string(out.join("r.vtu")).unwrap();
    let block = &vtu[vtu.find("<PointData>").unwrap()..vtu.find("</PointData>").unwrap()];
    let array = |e: &str| {
        let (head, rest) = e.split_once('>').unwrap();
        let name = head.split("Name=\"").nth(1).unwrap().split('"').next().unwrap();
        let values = rest.split("</DataArray>").next().unwrap().split_whitespace();
        (name.to_string(), values.map(|x| x.parse().unwrap()).collect())
    };
    let arrays = block.split("<DataArray").skip(1).map(array).collect();
    println!("{tag}: {}", report["flat_faces"]);
    Done {
        run,
        report,
        arrays,
        nodes,
    }
}

impl Done {
    fn array(&self, name: &str) -> &[f64] {
        let found = self.arrays.iter().find(|a| a.0 == name);
        &found.unwrap_or_else(|| panic!("no array {name}")).1
    }

    fn face(&self, key: &str) -> f64 {
        number(&self.report["flat_faces"]["cut"][key])
    }

    /// The nodes of the end of the case along x.
    fn end(&self) -> Vec<usize> {
        let far = self.nodes.iter().fold(0.0f64, |a, x| a.max(x[0]));
        (0..self.nodes.len())
            .filter(|&n| self.nodes[n][0] > far - 1e-9)
            .collect()
    }
}

fn number(v: &Value) -> f64 {
    v.as_f64().unwrap_or_else(|| panic!("not a number: {v}"))
}

fn near(name: &str, got: f64, want: f64, limit: f64) {
    let off = ((got - want) / want).abs();
    println!("{name}: {got:e}, by hand {want:e}, {off:e} off (limit {limit:e})");
    assert!(off <= limit, "{name}: {off:e} above {limit:e}");
}

/// The largest difference is at most `limit` of `size`.
fn same(name: &str, got: &[f64], want: &[f64], size: f64, limit: f64) {
    assert_eq!(got.len(), want.len(), "{name}");
    let far = |(a, b): (&f64, &f64)| {
        let d = (a - b).abs();
        if d.is_nan() {
            f64::INFINITY
        } else {
            d
        }
    };
    let worst = got.iter().zip(want).map(far).fold(0.0, f64::max) / size;
    println!("{name}: {worst:e} off (limit {limit:e}), {} values", got.len());
    assert!(worst <= limit, "{name}: {worst:e} above {limit:e}");
}

fn largest(v: &[f64]) -> f64 {
    v.iter().fold(0.0, |a, x| a.max(x.abs()))
}

// ---------------------------------------------------------------------------------------------------- A, B: by hand

#[test]
fn a_a_heated_block_between_a_symmetry_plane_and_the_face() {
    let block = mesh([4, 2, 2]) + &steel(0.3) + &hot();
    let d = run("a", &(block.clone() + &held(&PLANES) + &face(X, 0.0)));
    same("A stress", d.array("stress"), &vec![0.0; 6 * d.nodes.len()], HELD, 1e-9);
    near("A displacement", d.face("displacement"), EXPANSION * RISE * L, 1e-9);
    same("A force", &[d.face("force")], &[0.0], HELD * AREA, 1e-9);
    assert_eq!(d.face("given_force"), 0.0);
    let more = [PLANES[0], PLANES[1], PLANES[2], ("xmax", "x", 0.0)];
    let stiff = run("a2", &(block + &held(&more)));
    let share = largest(stiff.array("stress")) / HELD;
    println!("A2 stress of the held face {share} of E a T");
    assert!(share > 0.5);
    assert!(stiff.report.get("flat_faces").is_none());
}

#[test]
fn b_a_given_force_cold_and_hot() {
    for (tag, heat) in [("b_cold", 0.0), ("b_hot", RISE)] {
        let temperature = if heat > 0.0 { hot() } else { String::new() };
        let text = mesh([4, 2, 2]) + &steel(0.3) + &temperature + &held(&PLANES) + &face(X, FORCE);
        let d = run(tag, &text);
        let s = FORCE / AREA;
        let want: Vec<f64> = d.nodes.iter().flat_map(|_| [s, 0.0, 0.0, 0.0, 0.0, 0.0]).collect();
        same(&format!("{tag} stress"), d.array("stress"), &want, s, 1e-9);
        let grown = FORCE * L / (E * AREA) + EXPANSION * heat * L;
        near(&format!("{tag} displacement"), d.face("displacement"), grown, 1e-9);
        near(&format!("{tag} force"), d.face("force"), FORCE, 1e-9);
    }
}

// ------------------------------------------------------------------------------- C: the interpolation to no force

/// Two layers of different expansion and stiffness, tied, hot: the free end warps and bends.
fn layers() -> String {
    let half = [L, 0.5 * W, W];
    body("low", [0.0; 3], half, [4, 2, 2])
        + &body("up", [0.0, 0.5 * W, 0.0], half, [4, 2, 2])
        + "[ties.t]\nmethod = \"node_to_surface\"\nsurfaces = [\"low.ymax\", \"up.ymin\"]\n\n"
        + &sets(L)
        + &material("one", "low.all", E, 0.3, EXPANSION)
        + &material("two", "up.all", 0.5 * E, 0.3, 2.0 * EXPANSION)
        + &hot()
}

/// The free run against the two held ones with the displacements 0 and `moved`, and their forces.
fn interpolated(name: &str, free: &Done, runs: [&Done; 2], forces: [f64; 2], moved: f64) {
    let share = -forces[0] / (forces[1] - forces[0]);
    println!("{name}: forces {forces:?}, share {share}");
    near(
        &format!("{name} displacement of the face"),
        free.face("displacement"),
        share * moved,
        1e-9,
    );
    same(
        &format!("{name} force"),
        &[free.face("force")],
        &[0.0],
        forces[0].abs(),
        1e-9,
    );
    for key in ["displacement", "stress"] {
        let ends = runs[0].array(key).iter().zip(runs[1].array(key));
        let want: Vec<f64> = ends.map(|(a, b)| a + share * (b - a)).collect();
        let size = largest(&want);
        same(&format!("{name} {key}"), free.array(key), &want, size, 1e-9);
    }
}

#[test]
fn c_the_free_face_is_the_interpolation_to_no_force() {
    let block = layers();
    let free = run("c", &(block.clone() + &held(&PLANES) + &face(X, 0.0)));
    let moved = 1e-3;
    let runs = [0.0, moved].map(|v| {
        let all = [PLANES[0], PLANES[1], PLANES[2], ("xmax", "x", v)];
        run(&format!("c_{v}"), &(block.clone() + &held(&all)))
    });
    let forces = [0, 1].map(|i| number(&runs[i].report["reactions"]["c3"][0]));
    interpolated("C", &free, [&runs[0], &runs[1]], forces, moved);
    let loose = run("c3", &(block + &held(&PLANES)));
    let (a, b) = (loose.array("displacement"), free.array("displacement"));
    let off = a.iter().zip(b).fold(0.0f64, |m, (x, y)| m.max((x - y).abs())) / largest(b);
    println!("C3 a face that may warp differs by {off} of the largest displacement");
    assert!(off > 0.01);
}

#[test]
fn c2_an_oblique_direction_with_sides_held_across() {
    let block = layers() + &held(&PLANES);
    let free = run("c2", &(block.clone() + &face([1.0, 2.0, 0.5], 0.0)));
    let length = (1.0f64 + 4.0 + 0.25).sqrt();
    let d = [1.0 / length, 2.0 / length, 0.5 / length];
    let moved = 1e-3;
    let runs = [0.0, moved].map(|v| {
        let rows = format!("[linear_constraints.k]\nset = \"xmax\"\ndirection = {d:?}\nvalue = {v:?}\n\n");
        run(&format!("c2_{v}"), &(block.clone() + &rows))
    });
    // the constraint forces on a motion of 1 along d that leaves the nodes of the two symmetry planes in them
    let force = |r: &Done| -> f64 {
        let reaction = r.array("reaction");
        let of = |n: usize| {
            let x = r.nodes[n];
            let m = [
                d[0],
                if x[1] < 1e-9 { 0.0 } else { d[1] },
                if x[2] < 1e-9 { 0.0 } else { d[2] },
            ];
            let size: f64 = m.iter().map(|c| c * c).sum();
            (0..3).map(|c| reaction[3 * n + c] * m[c] / size).sum::<f64>()
        };
        r.end().into_iter().map(of).sum()
    };
    let forces = [force(&runs[0]), force(&runs[1])];
    interpolated("C2", &free, [&runs[0], &runs[1]], forces, moved);
    let u = free.array("displacement");
    let along = |n: usize| (0..3).map(|c| u[3 * n + c] * d[c]).sum::<f64>();
    let got: Vec<f64> = free.end().into_iter().map(along).collect();
    let want = vec![free.face("displacement"); got.len()];
    same("C2 the shared motion", &got, &want, want[0].abs(), 1e-9);
}

// ----------------------------------------------------------------------------------------- D: the states of a fatigue run

const FATIGUE: &str = "[fatigue]\nfrequency = 1.0\nfatigue_strength = 9.0e8\nfatigue_exponent = -0.09\n\
                       ultimate_strength = 1.2e9\ndesign_life = 1.0e6\nfields = true\n\n[fatigue.states]\n";

fn push(set: &str) -> String {
    format!("[loads.push]\nkind = \"traction\"\nset = \"{set}\"\ntraction = [3.0e6, 1.0e6, 0.0]\n\n")
}

#[test]
fn d_each_state_is_its_own_static_case() {
    let block = mesh([4, 3, 2]) + &steel(0.3) + &held(&PLANES) + &face([1.0, 0.5, 0.0], -FORCE);
    let names = "both = [\"push\", \"temperature\"]\nhot = [\"temperature\"]\nrest = []\n\n";
    let d = run("d", &(block.clone() + &push("xmax") + &hot() + FATIGUE + names));
    let CaseRun::Part2(r) = &d.run else { panic!() };
    let Part2Outcome::FatigueStates { states, .. } = &r.outcome else {
        panic!()
    };
    let alone = [("both", push("xmax") + &hot()), ("hot", hot()), ("rest", String::new())];
    assert_eq!(states.len(), alone.len());
    for (k, (name, more)) in alone.iter().enumerate() {
        assert_eq!(states[k].name, *name);
        let own = run(&format!("d_{name}"), &(block.clone() + more));
        let told = &d.report["states"][k]["flat_faces"]["cut"];
        println!("D {name}: {told}");
        near(
            &format!("D {name} displacement of the face"),
            number(&told["displacement"]),
            own.face("displacement"),
            1e-9,
        );
        near(&format!("D {name} force"), number(&told["force"]), -FORCE, 1e-9);
        assert_eq!(number(&told["given_force"]), -FORCE);
        let u = own.array("displacement");
        let got = d.array(&format!("displacement_{name}"));
        same(&format!("D {name} displacement"), got, u, largest(u), 1e-9);
        let s = own.array("stress");
        let got: Vec<f64> = states[k].stress.iter().flatten().copied().collect();
        same(&format!("D {name} stress"), &got, s, largest(s), 1e-9);
    }
}

// ------------------------------------------------------------------------------------- E, F, G: contact, preload and ties

#[test]
fn e_two_hot_blocks_pressed_together() {
    let heat: String = ["a", "b"]
        .iter()
        .map(|b| {
            let t = 300.0 + RISE;
            format!("[temperature.boundaries.{b}]\nsurface = \"{b}.ymax\"\ntemperature = {t:?}\n\n")
        })
        .collect();
    let want = 2.0 * L * (EXPANSION * RISE - FORCE / (E * AREA));
    for (tag, stages) in [("e", ""), ("e_stages", "stages = [[\"temperature\"]]\n")] {
        let text = body("a", [0.0; 3], [L, W, W], [4, 2, 2])
            + &body("b", [L, 0.0, 0.0], [L, W, W], [3, 2, 2])
            + &sets(2.0 * L)
            + &steel(0.0)
            + &held(&PLANES)
            + "[temperature]\nreference = 300.0\n\n[temperature.materials.steel]\nconductivity = [40.0]\n\n"
            + &heat
            + "[contacts.c]\nsurfaces = [\"b.xmin\", \"a.xmax\"]\n\n[contact_solver]\ntolerance = 1.0e-12\n"
            + stages
            + "\n"
            + &face(X, -FORCE);
        let d = run(tag, &text);
        near(&format!("{tag} displacement"), d.face("displacement"), want, 1e-5);
        near(&format!("{tag} force"), d.face("force"), -FORCE, 1e-5);
    }
}

#[test]
fn f_a_preload_beside_a_sleeve_on_one_face() {
    let (preload, thin, wide) = (2e5, 0.5 * W * W, W * W);
    let bars = body("bolt", [0.0; 3], [L, 0.5 * W, W], [4, 1, 2])
        + &body("sleeve", [0.0, 0.2, 0.0], [L, W, W], [4, 2, 2])
        + &sets(L)
        + &steel(0.0)
        + &held(&[PLANES[0], ("bolt.ymin", "y", 0.0), ("sleeve.ymin", "y", 0.0), PLANES[2]])
        + &format!(
            "[preloads.p]\nelement_set = \"bolt.all\"\norigin = [{:?}, 0.0, 0.0]\nnormal = [1.0, 0.0, 0.0]\nforce = \
             {preload:?}\n\n",
            0.5 * L
        );
    // the sleeve bears the preload; a further force goes to both by their stiffness
    let grown = |f: f64| -preload * L / (E * wide) + f * L / (E * (thin + wide));
    let bolt = |f: f64| preload + f * thin / (thin + wide);
    for f in [0.0, FORCE] {
        let d = run(&format!("f_{f}"), &(bars.clone() + &face(X, f)));
        near("F displacement", d.face("displacement"), grown(f), 1e-6);
        near(
            "F force in the section",
            number(&d.report["preloads"]["p"]["force"]),
            bolt(f),
            1e-6,
        );
        same("F force", &[d.face("force")], &[f], preload, 1e-6);
    }
    // with a load on the face in one of two states
    let states = "loaded = [\"push\"]\nrest = []\n\n";
    let d = run(
        "f_states",
        &(bars + &push("sleeve.xmax") + &face(X, FORCE) + FATIGUE + states),
    );
    for (k, f) in [(0, FORCE + 3e6 * wide), (1, FORCE)] {
        let s = &d.report["states"][k];
        println!("F {s}");
        let found = number(&s["flat_faces"]["cut"]["displacement"]);
        near("F displacement in a state", found, grown(f), 1e-6);
        let found = number(&s["preloads"]["p"]["force"]);
        near("F force in the section in a state", found, bolt(f), 1e-6);
    }
}

#[test]
fn g_two_tied_blocks_of_different_stiffness() {
    for method in ["mortar", "node_to_surface"] {
        let text = body("a", [0.0; 3], [L, W, W], [4, 2, 2])
            + &body("b", [0.0, W, 0.0], [L, W, W], [3, 2, 2])
            + &format!("[ties.t]\nmethod = \"{method}\"\nsurfaces = [\"a.ymax\", \"b.ymin\"]\n\n")
            + &sets(L)
            + &material("stiff", "a.all", E, 0.0, 0.0)
            + &material("soft", "b.all", 0.25 * E, 0.0, 0.0)
            + &held(&PLANES)
            + &face(X, FORCE);
        let d = run(&format!("g_{method}"), &text);
        let want = FORCE * L / (1.25 * E * AREA);
        near(&format!("G {method}"), d.face("displacement"), want, 1e-9);
        // amendment 1: a node of the face that follows others off it leaves no motion to measure with
        if method == "mortar" {
            assert!(d.report["flat_faces"]["cut"]["force"].is_null());
        } else {
            near("G force", d.face("force"), FORCE, 1e-9);
        }
    }
}

// ------------------------------------------------------------------------------------------------- H, I: modes and springs

#[test]
fn h_modes_with_a_flat_face() {
    let modes = |n: usize| format!("[analysis]\ntype = \"modal\"\nmodes = {n}\n\n");
    let every = "[node_sets.every]\nbox_min = [-9.0, -9.0, -9.0]\nbox_max = [9.0, 9.0, 9.0]\n\n";
    let guided = [PLANES[0], ("every", "y", 0.0), ("every", "z", 0.0)];
    let text = mesh([2, 1, 1]) + &steel(0.0) + every + &held(&guided) + &modes(1) + &face(X, 0.0);
    let d = run("h", &text);
    let omega = 2.0 * std::f64::consts::PI * number(&d.report["frequencies"][0]);
    let root = 2f64.sqrt();
    near(
        "H m of the bar",
        omega * omega * 7800.0 * 0.25 * L * L / (6.0 * E),
        (root - 1.0) / (1.0 + 2.0 * root),
        1e-9,
    );
    let d = run(
        "h_block",
        &(mesh([4, 2, 2]) + &steel(0.3) + &held(&PLANES) + &modes(4) + &face(X, 0.0)),
    );
    assert_eq!(d.report["flat_faces"]["cut"]["nodes"], 9);
    for k in 1..=4 {
        let mode = d.array(&format!("mode_{k}"));
        let got: Vec<f64> = d.end().into_iter().map(|n| mode[3 * n]).collect();
        let want = vec![got[0]; got.len()];
        same(&format!("H mode {k}"), &got, &want, largest(mode), 1e-9);
    }
}

#[test]
fn i_a_face_on_springs() {
    let k = 1e8;
    let springs = format!("[supports.s]\nset = \"xmax\"\ncomponent = \"x\"\nstiffness = {k:?}\n\n");
    let d = run(
        "i",
        &(mesh([4, 2, 2]) + &steel(0.3) + &held(&PLANES) + &springs + &face(X, FORCE)),
    );
    let want = FORCE / (E * AREA / L + 9.0 * k);
    near("I displacement", d.face("displacement"), want, 1e-9);
}

// --------------------------------------------------------------------------------------------------------- J: the refusals

#[test]
fn j_what_is_refused_and_where() {
    let block = mesh([4, 2, 2]) + &steel(0.3) + &held(&PLANES);
    let free = face(X, 0.0);
    let table = |t: &str| format!("[{t}]\n\n");
    let analysis = |kind: &str| format!("[analysis]\ntype = \"{kind}\"\n\n");
    let named = |set: &str, direction: &str| format!("[flat_faces.cut]\nset = \"{set}\"\ndirection = {direction}\n\n");
    let end_x = "[constraints.end]\nset = \"xmax\"\ncomponents = [\"x\"]\n\n";
    let two = "[linear_constraints.k]\nset = \"xmax\"\ndirection = [1.0, 1.0, 0.0]\n\n[linear_constraints.l]\nset = \
               \"xmax\"\ndirection = [1.0, -1.0, 0.0]\n\n";
    let again = "[flat_faces.back]\nset = \"xmax\"\ndirection = [-1.0, 0.0, 0.0]\n\n";
    let mut cases = vec![
        (
            free.clone() + end_x,
            "flat_faces.cut.set",
            "is held along the direction",
        ),
        (free.clone() + two, "flat_faces.cut.set", "is held along the direction"),
        (free.clone() + again, "flat_faces.cut.set", "other flat faces"),
        (named("nix", "[1.0, 0.0, 0.0]"), "flat_faces.cut.set", "does not exist"),
        (named("", "[1.0, 0.0, 0.0]"), "flat_faces.cut.set", "required"),
        (
            named("xmax", "[0.0, 0.0, 0.0]"),
            "flat_faces.cut.direction",
            "not all 0",
        ),
        (
            named("xmax", "[1.0, 0.0]"),
            "flat_faces.cut.direction",
            "3 finite numbers",
        ),
        (free.clone() + "size = 2\n\n", "flat_faces.cut.size", "unknown setting"),
        (table("flat_faces"), "flat_faces", "at least one"),
        (
            face(X, 3.0) + &analysis("modal"),
            "flat_faces.cut.force",
            "free vibration has no load",
        ),
        (
            free.replace("force = 0.0", "force = inf"),
            "flat_faces.cut.force",
            "expected number",
        ),
    ];
    let others = [
        "buckling",
        "prestressed_modal",
        "rotating",
        "cyclic_modal",
        "harmonic",
        "transient",
        "nonlinear",
        "direct_harmonic",
        "time_stepping",
        "fatigue",
        "random_vibration",
        "cyclic",
        "load_only",
        "mode_stress",
        "reduction",
        "shell_sections",
        "superelements",
        "rigid_sets",
    ];
    for t in others {
        cases.push((free.clone() + &table(t), "flat_faces", "does not apply with ["));
    }
    let dir = scratch("j");
    for (more, key, words) in cases {
        let text = block.clone() + &more;
        let errs = SolidCase::parse_toml_in(&text, &dir).and_then(|c| c.build().map(|_| ()));
        let errs = errs.expect_err(&text);
        println!("J {key}: {errs:?}");
        let found = errs.iter().find(|e| e.path == key && e.message.contains(words));
        let found = found.unwrap_or_else(|| panic!("no '{words}' at {key}: {errs:?}\n{text}"));
        assert!(found.line.is_some(), "no line: {found:?}");
    }
}

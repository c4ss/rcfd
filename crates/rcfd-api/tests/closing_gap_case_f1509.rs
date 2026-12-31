//! F-1509, ADR 1673, part B (amendments 5 and 6): a case whose run shuts a narrow gap. Checks G3 (what is refused before the first
//! step, each at its key), G4 (each side of a shut gap is pushed together for itself), G5 (an incompressible fluid with a closed
//! space) and G6 (the height at which the gap shuts goes to zero). Limits as registered before any run.

#[path = "../../rcfd-fv/tests/valve_f1509/mod.rs"]
mod valve_f1509;

use rcfd_api::case::{Case, Diagnostic};
use rcfd_api::sim::Simulation;
use rcfd_mesh::Mesh;
use std::f64::consts::PI;
use std::path::{Path, PathBuf};
use valve_f1509::{Valve, COARSE, DEPTH, OTHER};

const GAMMA: f64 = 1.4;
const HEIGHT: f64 = 3.0;

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let dir = std::env::temp_dir().join(format!("rcfd_f1509b_{name}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Folder(dir)
    }

    fn write(&self, file: &str, mesh: Mesh) {
        let native = rcfd_io::native_mesh::NativeMesh {
            mesh: Some(mesh),
            ..Default::default()
        };
        rcfd_io::native_mesh::write_file(self.0.join(file), &native).unwrap();
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn start(text: &str, dir: &Path) -> Result<Simulation, Vec<Diagnostic>> {
    Simulation::new(&Case::parse_toml_in(text, dir)?)
}

/// Volume of a gap of this height.
fn gap_volume(gap: f64) -> f64 {
    0.5 * gap * DEPTH
}

/// The entry that shuts the gap at the time `t`.
fn closes(t: f64, volume: f64) -> String {
    format!(
        "[dynamic_mesh.meshes.shut]\nfile = \"shut.rcfdmesh\"\ntime = {t}\ncloses = [\"plate\", \"seat\"]\ngap_volume = {volume}\n"
    )
}

fn motion(patch: &str, y: &str) -> String {
    format!("[dynamic_mesh.wall_motions.{patch}]\npatches = [\"{patch}\"]\ndisplacement_expression_y = \"{y}\"\n")
}

fn gas_case(mode: &str, end: f64, motions: &str) -> String {
    let sides = ["inlet", "outlet", "outer"]
        .map(|n| format!("[boundaries.{n}]\nvelocity = \"symmetry\"\n"))
        .concat();
    let walls = ["bottom", "top", "plate", "seat"]
        .map(|n| format!("[boundaries.{n}]\nvelocity = \"fixed\"\n"))
        .concat();
    format!(
        r#"
[mesh]
source = "file"
file = "first.rcfdmesh"
[fluid]
density = "ideal_gas"
gas_constant = 287.0
gamma = {GAMMA}
mode = "{mode}"
reference_pressure = 1e5
inner_iterations = 100
inner_tolerance = 1e-9
[energy]
enabled = true
relax = 1.0
[initial]
temperature = 300.0
pressure = 1e5
{sides}{walls}[solver]
algorithm = "pimple"
time_scheme = "euler"
dt = 1e-3
end_time = {end}
alpha_u = 0.9
alpha_p = 1.0
momentum_rel_tol = 1e-8
momentum_max_iter = 2000
pressure_rel_tol = 1e-8
pressure_max_iter = 20000
[dynamic_mesh]
enabled = true
deformation = "smoothing"
{motions}"#
    )
}

/// Volume of each side, and the integral of `field` over it.
fn sides(sim: &Simulation, field: &str, of: &Valve) -> [[f64; 2]; 2] {
    let m = &sim.geom.mesh;
    let q = sim.field(field).unwrap();
    let mut out = [[0.0; 2]; 2];
    for (c, x) in m.cell_centres().iter().enumerate() {
        let side = &mut out[usize::from(!of.below(*x))];
        side[0] += m.cell_volumes()[c];
        side[1] += q[c] * m.cell_volumes()[c];
    }
    out
}

fn values(sim: &Simulation, monitor: &str) -> Vec<f64> {
    sim.monitors.get(monitor).unwrap().y.to_vec()
}

fn step(sim: &mut Simulation) {
    sim.step();
    assert_eq!(sim.failure(), None);
}

// ---- G3 ---------------------------------------------------------------------------------------------------------------

#[test]
fn g3_what_does_not_fit_is_refused_at_its_key() {
    const T: f64 = 0.02;
    const END: f64 = 0.04;
    const GAP: f64 = 0.04;
    let wide = |gap: f64, shut: bool| Valve::new(gap, shut, if shut { OTHER } else { COARSE });
    let good = closes(T, gap_volume(GAP));
    let swap = |from: &str, to: &str| {
        assert!(good.contains(from), "{from}");
        good.replacen(from, to, 1)
    };
    let gas = |more: &str| gas_case("compressible", END, more);
    let key = |k: &str| format!("dynamic_mesh.meshes.shut.{k}");
    let refused = |what: &str, meshes: [Valve; 2], text: &str, key: &str| {
        let dir = Folder::new("refused");
        dir.write("first.rcfdmesh", meshes[0].mesh());
        dir.write("shut.rcfdmesh", meshes[1].mesh());
        let e = start(text, &dir.0).err().unwrap_or_else(|| panic!("{what}: accepted"));
        let found = e.iter().find(|d| d.path == key);
        println!("G3 {what}: {:?}", found.map(|d| &d.message));
        assert!(found.is_some(), "{what}: nothing at {key} in {e:?}");
    };
    let accepted = |what: &str, meshes: [Valve; 2], text: &str| {
        let dir = Folder::new("accepted");
        dir.write("first.rcfdmesh", meshes[0].mesh());
        dir.write("shut.rcfdmesh", meshes[1].mesh());
        if let Err(e) = start(text, &dir.0) {
            panic!("{what} is refused: {e:?}");
        }
    };
    let pair = [wide(GAP, false), wide(GAP, true)];
    let moving = motion("bottom", "0 [m] * t / 1 [s]");
    accepted(
        "the case that the others are made from",
        pair,
        &gas(&(good.clone() + &moving)),
    );

    let undeclared =
        swap("closes = [\"plate\", \"seat\"]\n", "").replacen(&format!("gap_volume = {}\n", gap_volume(GAP)), "", 1);
    let volume = format!("gap_volume = {}", gap_volume(GAP));
    let texts = [
        ("a gap that is not declared", undeclared, "file"),
        (
            "another volume",
            swap(&volume, &format!("gap_volume = {}", 1.1 * gap_volume(GAP))),
            "gap_volume",
        ),
        ("no volume", swap(&volume, ""), "gap_volume"),
        (
            "a wall that the gap does not touch",
            swap("\"seat\"]", "\"top\"]"),
            "closes",
        ),
        ("no such wall", swap("\"seat\"]", "\"seal\"]"), "closes"),
        ("one wall", swap(", \"seat\"]", "]"), "closes"),
        (
            "closes and opens",
            good.clone() + "opens = [\"plate\", \"seat\"]\n",
            "opens",
        ),
        ("no way round it", good.clone() + "separates = false\n", "separates"),
    ];
    for (what, text, k) in &texts {
        refused(what, pair, &gas(&(text.clone() + &moving)), &key(k));
    }

    // a second way between the chambers
    let leak = pair.map(|v| Valve { leak: true, ..v });
    refused("a second way", leak, &gas(&(good.clone() + &moving)), &key("separates"));
    let round = good.clone() + "separates = false\n" + &moving;
    accepted("a second way that the case names", leak, &gas(&round));

    let bare = [pair[0], Valve { bare: true, ..pair[1] }];
    let rest = motion("top", "0 [m] * t / 1 [s]");
    refused(
        "a wall without faces",
        bare,
        &gas(&(good.clone() + &rest)),
        &key("file"),
    );

    // the plate comes down to the height of the shut mesh and goes on
    let down = motion("plate", &format!("-0.01 [m] * t / {T} [s]"));
    refused(
        "a wall that goes on while the gap is shut",
        [wide(GAP + 0.01, false), pair[1]],
        &gas(&(good.clone() + &down)),
        &key("closes"),
    );
    refused(
        "more than one percent of a side",
        [wide(0.2, false), wide(0.2, true)],
        &gas(&(closes(T, gap_volume(0.2)) + &moving)),
        &key("gap_volume"),
    );

    // an incompressible fluid in a closed space that a wall makes smaller
    let push = motion("top", &format!("-0.05 [m] * t / {T} [s]"));
    let pushed = Valve {
        ends: [0.0, HEIGHT - 0.05],
        ..pair[1]
    };
    let text = liquid_case(T, END, GAP, &push);
    refused(
        "a closed space that changes its volume",
        [pair[0], pushed],
        &text,
        &key("closes"),
    );
}

// ---- G4 ---------------------------------------------------------------------------------------------------------------

fn each_side_for_itself(mode: &str) {
    const T: f64 = 0.05;
    const END: f64 = 0.2;
    const GAP: f64 = 0.04;
    let part = |t: f64| 0.5 * (1.0 - (PI * t / END).cos());
    let first = Valve::new(GAP, false, COARSE);
    let shut = Valve {
        ends: [0.1 * part(T), HEIGHT - 0.3 * part(T)],
        ..Valve::new(GAP, true, OTHER)
    };
    let dir = Folder::new(mode);
    dir.write("first.rcfdmesh", first.mesh());
    dir.write("shut.rcfdmesh", shut.mesh());
    let law = |a: f64| format!("{} [m] * (1 - cos(3.141592653589793 * t / {END} [s]))", 0.5 * a);
    let motions = closes(T, gap_volume(GAP)) + &motion("bottom", &law(0.1)) + &motion("top", &law(-0.3));
    let mut sim = start(&gas_case(mode, END, &motions), &dir.0).unwrap_or_else(|e| panic!("{e:?}"));
    let mut at_first: Option<[[f64; 2]; 2]> = None;
    let mut law = 0.0f64;
    while !sim.is_done() {
        step(&mut sim);
        if values(&sim, "mesh_spaces").last() != Some(&2.0) {
            continue;
        }
        let now = sides(&sim, "p_abs", &shut);
        let then = *at_first.get_or_insert(now);
        for (a, b) in now.iter().zip(&then) {
            let [pa, pb] = [a, b].map(|s| s[1] / s[0]);
            law = law.max((pa / pb * (a[0] / b[0]).powf(GAMMA) - 1.0).abs());
        }
    }
    let then = at_first.expect("the gap was never shut");
    let now = sides(&sim, "p_abs", &shut);
    let left = [0, 1].map(|s| now[s][0] / then[s][0]);
    println!("G4 {mode}: p V^gamma off by {law:.3e} (limit 2e-2); volumes {left:.3?} of those at closing");
    let worst = values(&sim, "space_mass_error").into_iter().fold(0.0, f64::max);
    println!("G4 {mode}: largest space_mass_error {worst:.2e}");
    assert!(left.iter().all(|v| *v < 0.97), "{left:?}");
    assert!(law <= 0.02, "{mode}: {law:e}");
}

#[test]
fn g4_each_side_of_a_shut_gap_is_pushed_together_for_itself_compressible() {
    each_side_for_itself("compressible");
}

#[test]
fn g4_each_side_of_a_shut_gap_is_pushed_together_for_itself_low_mach() {
    each_side_for_itself("low_mach");
}

// ---- G5 ---------------------------------------------------------------------------------------------------------------

fn liquid_case(t: f64, end: f64, gap: f64, motions: &str) -> String {
    let walls = ["bottom", "top", "outer", "plate", "seat"]
        .map(|n| format!("[boundaries.{n}]\nvelocity = \"fixed\"\n"))
        .concat();
    format!(
        r#"
[mesh]
source = "file"
file = "first.rcfdmesh"
[physics]
nu = 0.01
rho = 1.0
[initial]
velocity = [0.0, 0.0, 0.0]
[boundaries.inlet]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]
[boundaries.outlet]
velocity = "zero_gradient"
pressure = "fixed"
pressure_value = 0.0
{walls}[solver]
algorithm = "pimple"
time_scheme = "euler"
dt = {dt}
end_time = {end}
pressure_rel_tol = 1e-12
pressure_max_iter = 20000
[dynamic_mesh]
enabled = true
deformation = "smoothing"
{entry}{motions}"#,
        dt = t / 10.0,
        entry = closes(t, gap_volume(gap)),
    )
}

#[test]
fn g5_an_incompressible_fluid_with_a_closed_space() {
    const T: f64 = 0.1;
    const END: f64 = 0.4;
    const GAP: f64 = 0.04;
    let lift = |t: f64| 0.05 * (1.0 - (PI * t / END).cos());
    let first = Valve {
        block: Some(0.0),
        ..Valve::new(GAP, false, COARSE)
    };
    let shut = Valve {
        block: Some(lift(T)),
        ..Valve::new(GAP, true, OTHER)
    };
    let dir = Folder::new("liquid");
    dir.write("first.rcfdmesh", first.mesh());
    dir.write("shut.rcfdmesh", shut.mesh());
    let up = format!("0.05 [m] * (1 - cos(3.141592653589793 * t / {END} [s]))");
    let text = liquid_case(T, END, GAP, &motion("block", &up)) + "[boundaries.block]\nvelocity = \"fixed\"\n";
    let mut sim = start(&text, &dir.0).unwrap_or_else(|e| panic!("{e:?}"));
    // the level is held in the first cell of the closed space
    let (mut held, mut range, mut worst) = (Vec::new(), 0.0f64, 0.0f64);
    let mut kinds = Vec::new();
    while !sim.is_done() {
        step(&mut sim);
        kinds.extend(
            sim.take_runtime_warnings()
                .iter()
                .map(|w| w["kind"].as_str().unwrap_or("").to_string()),
        );
        if values(&sim, "mesh_spaces").last() != Some(&2.0) {
            continue;
        }
        // over the largest face area and the speed of the inlet, 1 m/s
        worst = worst.max(*values(&sim, "continuity").last().unwrap());
        let p = sim.field("p").unwrap();
        let first = (sim.geom.mesh.cell_centres().iter())
            .position(|&x| !shut.below(x))
            .unwrap();
        held.push(p[first]);
        let (lo, hi) = p.iter().fold((f64::MAX, f64::MIN), |(l, h), v| (l.min(*v), h.max(*v)));
        range = range.max(hi - lo);
    }
    assert!(!held.is_empty(), "the gap was never shut");
    let drift = held.iter().map(|p| (p - held[0]).abs()).fold(0.0, f64::max) / range;
    println!("G5: sum of fluxes {worst:.2e} (limit 1e-10); level {drift:.2e} (limit 1e-8)");
    assert_eq!(
        kinds.iter().filter(|k| *k == "pressure_level_not_known").count(),
        1,
        "{kinds:?}"
    );
    assert!(worst <= 1e-10, "{worst:e}");
    assert!(drift <= 1e-8, "{drift:e}");
}

// ---- G6 ---------------------------------------------------------------------------------------------------------------

/// Mass in the upper chamber when the gap shuts at the height `gap`; the plate comes down at 1 m/s from 0.16 m. An open mesh takes
/// over at each halving of the gap on the way.
fn caught(mode: &str, gap: f64) -> f64 {
    const END: f64 = 0.2;
    let ends = |t: f64| [0.0, HEIGHT - 1.5 * t];
    let t = 0.16 - gap;
    let first = Valve::new(0.16, false, COARSE);
    let shut = Valve {
        ends: ends(t),
        ..Valve::new(gap, true, OTHER)
    };
    let dir = Folder::new(&format!("caught_{mode}_{}", (1000.0 * gap).round()));
    dir.write("first.rcfdmesh", first.mesh());
    dir.write("shut.rcfdmesh", shut.mesh());
    let mut motions = String::new();
    for (name, g) in [("half", 0.08), ("quarter", 0.04)] {
        if g > 1.5 * gap {
            let t = 0.16 - g;
            let open = Valve {
                ends: ends(t),
                ..Valve::new(g, false, COARSE)
            };
            dir.write(&format!("{name}.rcfdmesh"), open.mesh());
            motions += &format!("[dynamic_mesh.meshes.{name}]\nfile = \"{name}.rcfdmesh\"\ntime = {t}\n");
        }
    }
    motions += &closes(t, gap_volume(gap));
    motions += &motion("plate", &format!("-min(1 [m/s] * t, {t} [m])"));
    motions += &motion("top", "-1.5 [m/s] * t");
    let text = gas_case(mode, END, &motions).replacen("[solver]\n", "[solver]\nconvection = \"upwind\"\n", 1);
    let mut sim = start(&text, &dir.0).unwrap_or_else(|e| panic!("{e:?}"));
    while !sim.is_done() {
        step(&mut sim);
    }
    assert!((sim.time() / END - 1.0).abs() <= 1e-12, "ended at {} s", sim.time());
    assert_eq!(values(&sim, "mesh_spaces").last(), Some(&2.0));
    sides(&sim, "rho", &shut)[1][1]
}

fn settles(mode: &str) {
    let m = [0.08, 0.04, 0.02].map(|gap| caught(mode, gap));
    let (a, b) = ((m[0] - m[1]).abs(), (m[1] - m[2]).abs());
    println!(
        "G6 {mode}: {m:.6?} kg; differences {a:.3e} and {b:.3e}, ratio {:.3} (limit 0.7)",
        b / a
    );
    assert!(b < 0.7 * a, "{a:e} {b:e}");
}

#[test]
fn g6_the_mass_caught_settles_as_the_gap_shuts_later_low_mach() {
    settles("low_mach");
}

#[test]
fn g6_the_mass_caught_settles_as_the_gap_shuts_later_compressible() {
    settles("compressible");
}

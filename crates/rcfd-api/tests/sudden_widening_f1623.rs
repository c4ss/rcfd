//! F-1623, ADR 1704: the variable-density solver behind a sudden widening at the viscosity of air, with
//! `fluid.convective_diagonal = "kept"`. Checks W1 to W9, with the limits registered in the ADR before any code, and
//! W10 to W14 of its amendment 2, the outlet term of SIMPLEC. The planted
//! faults are the mutation patches beside this file. The even flow on a moving mesh (M1) is in `rcfd-fv`, `widening_moving_f1623`.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::path::PathBuf;

/// Largest speed allowed behind an inlet of 40 m/s.
const SPEED: f64 = 60.0;
const KEPT: &str = "convective_diagonal = \"kept\"";
const KEY: &str = "fluid.convective_diagonal = \"kept\" may help";

/// A mesh file that goes with its run.
struct MeshFile(PathBuf);

impl Drop for MeshFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// A duct of 2 x 2 cells of 1 cm, 4 long, into one of 6 x 6 cells, 6 long; `narrow` adds an outlet duct of 2 x 2 cells, 4 long,
/// which takes nothing back. Gmsh ASCII 2.2 with the patches `inlet`, `outlet` and `walls`.
fn widening(name: &str, narrow: bool) -> MeshFile {
    let mut cells = BTreeSet::new();
    let length = if narrow { 14 } else { 10 };
    for i in 0..length {
        let across = if (4..10).contains(&i) { 0..6 } else { 2..4 };
        for j in across.clone() {
            cells.extend(across.clone().map(|k| [i, j, k]));
        }
    }
    let mut points: BTreeMap<[i32; 3], usize> = BTreeMap::new();
    let mut lines: Vec<(i32, i32, Vec<usize>)> = Vec::new();
    let mut corner = |c: [i32; 3], o: [i32; 3]| {
        let next = points.len() + 1;
        *points.entry([c[0] + o[0], c[1] + o[1], c[2] + o[2]]).or_insert(next)
    };
    for &c in &cells {
        let hex = [
            [0, 0, 0],
            [1, 0, 0],
            [1, 1, 0],
            [0, 1, 0],
            [0, 0, 1],
            [1, 0, 1],
            [1, 1, 1],
            [0, 1, 1],
        ];
        lines.push((5, 4, hex.iter().map(|&o| corner(c, o)).collect()));
        for axis in 0..3 {
            for side in [0, 1] {
                let mut beside = c;
                beside[axis] += 2 * side - 1;
                if cells.contains(&beside) {
                    continue;
                }
                let tag = match (axis, side) {
                    (0, 0) if c[0] == 0 => 1,
                    (0, 1) if c[0] == length - 1 => 2,
                    _ => 3,
                };
                let quad = [[0, 0], [1, 0], [1, 1], [0, 1]].map(|[a, b]| {
                    let mut o = [side; 3];
                    (o[(axis + 1) % 3], o[(axis + 2) % 3]) = (a, b);
                    corner(c, o)
                });
                lines.push((3, tag, quad.to_vec()));
            }
        }
    }
    let mut text = String::from(
        "$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n4\n2 1 \"inlet\"\n2 2 \"outlet\"\n2 3 \"walls\"\n3 4 \"all\"\n$EndPhysicalNames\n",
    );
    writeln!(text, "$Nodes\n{}", points.len()).unwrap();
    for (p, id) in &points {
        let x = p.map(|v| 0.01 * f64::from(v));
        writeln!(text, "{id} {} {} {}", x[0], x[1], x[2]).unwrap();
    }
    writeln!(text, "$EndNodes\n$Elements\n{}", lines.len()).unwrap();
    for (n, (kind, tag, nodes)) in lines.iter().enumerate() {
        write!(text, "{} {kind} 2 {tag} {tag}", n + 1).unwrap();
        nodes.iter().for_each(|q| write!(text, " {q}").unwrap());
        text.push('\n');
    }
    text.push_str("$EndElements\n");
    let path = std::env::temp_dir().join(format!("rcfd-f1623-{}-{name}.msh", std::process::id()));
    std::fs::write(&path, text).unwrap();
    MeshFile(path)
}

#[derive(Clone, Copy)]
struct Set<'a> {
    low_mach: bool,
    simple: bool,
    scheme: &'a str,
    /// Walls with friction in place of slip.
    friction: bool,
    /// A line of `[fluid]`.
    fluid: &'a str,
}

const GAS: Set = Set {
    low_mach: false,
    simple: false,
    scheme: "upwind",
    friction: false,
    fluid: KEPT,
};

/// The four pairs of gas model and algorithm, each with both schemes.
fn all(friction: bool, fluid: &str) -> Vec<Set<'_>> {
    let mut out = Vec::new();
    for scheme in ["upwind", "linear_upwind"] {
        for (low_mach, simple) in [(false, false), (false, true), (true, false), (true, true)] {
            out.push(Set {
                low_mach,
                simple,
                scheme,
                friction,
                fluid,
            });
        }
    }
    out
}

impl Set<'_> {
    fn name(&self) -> String {
        format!(
            "{} {} {}{}",
            if self.low_mach { "low_mach" } else { "gas" },
            if self.simple { "simple" } else { "simplec" },
            self.scheme,
            if self.friction { " friction" } else { "" }
        )
    }

    fn text(&self, mesh: &MeshFile, iterations: usize) -> String {
        let (mode, start, out) = if self.low_mach {
            ("low_mach", 0.0, 0.0)
        } else {
            ("compressible", 101_700.0, 101_325.0)
        };
        let solver = if self.simple {
            "\"simple\"\nalpha_u = 0.7\nalpha_p = 0.3"
        } else {
            "\"simplec\""
        };
        let wall = if self.friction { "fixed" } else { "symmetry" };
        format!(
            r#"
[mesh]
source = "file"
file = "{}"
[fluid]
density = "ideal_gas"
gas_constant = 287.0
mode = "{mode}"
{}
[energy]
enabled = true
relax = 0.9
[initial]
velocity = [30.0, 0.0, 0.0]
temperature = 300.0
pressure = {start}
[boundaries.inlet]
velocity = "fixed"
velocity_value = [40.0, 0.0, 0.0]
temperature = "fixed"
temperature_value = 300.0
[boundaries.outlet]
velocity = "zero_gradient"
pressure = "fixed"
pressure_value = {out}
temperature = "zero_gradient"
[boundaries.walls]
velocity = "{wall}"
temperature = "zero_gradient"
[solver]
algorithm = {solver}
convection = "{}"
max_iterations = {iterations}
"#,
            mesh.0.display().to_string().replace('\\', "/"),
            self.fluid,
            self.scheme,
        )
    }
}

fn start(text: &str) -> Simulation {
    let case = Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}"))
}

/// Smallest and largest value of a field; not a number if one value is not.
fn range(sim: &Simulation, field: &str) -> [f64; 2] {
    let v = sim.field(field).unwrap();
    if v.iter().any(|x| !x.is_finite()) {
        return [f64::NAN; 2];
    }
    v.iter()
        .fold([f64::INFINITY, f64::NEG_INFINITY], |[a, b], &x| [a.min(x), b.max(x)])
}

/// Largest speed and range of the temperature over the last 50 steps of a run, and whether it diverged.
fn last_steps(sim: &mut Simulation) -> (f64, [f64; 2], bool) {
    let mut steps = Vec::new();
    while !sim.is_done() {
        sim.step();
        steps.push((range(sim, "speed")[1], range(sim, "T")));
    }
    let diverged = sim.stop_reason().unwrap_or_default().contains("diverged");
    let last = &steps[steps.len().saturating_sub(50)..];
    let bad = last.iter().any(|s| s.0.is_nan() || s.1[0].is_nan());
    let peak = last.iter().fold(0.0, |a: f64, s| a.max(s.0));
    let t = last.iter().fold([f64::INFINITY, f64::NEG_INFINITY], |a, s| {
        [a[0].min(s.1[0]), a[1].max(s.1[1])]
    });
    (if bad { f64::NAN } else { peak }, t, diverged)
}

fn bounded(id: &str, mesh: &MeshFile, sets: &[Set]) {
    let mut missed = Vec::new();
    for s in sets {
        let mut sim = start(&s.text(mesh, 300));
        let (peak, t, diverged) = last_steps(&mut sim);
        println!(
            "{id} {}: peak speed {peak:.4} (limit {SPEED}), T {:.3} to {:.3} (W5: 297 to 303), diverged {diverged}",
            s.name(),
            t[0],
            t[1]
        );
        // `<=` is false for a value that is not a number
        let slow = peak <= SPEED;
        let warm = s.low_mach || (t[0] >= 297.0 && t[1] <= 303.0);
        if diverged || !slow || !warm {
            missed.push(s.name());
        }
    }
    assert!(missed.is_empty(), "{id} missed: {missed:?}");
}

#[test]
fn w1_w5_the_flow_that_comes_back_in_stays_bounded() {
    bounded("W1", &widening("w1", false), &all(false, KEPT));
}

#[test]
fn w2_w5_with_friction_at_the_walls() {
    bounded("W2", &widening("w2", false), &all(true, KEPT));
}

#[test]
fn w3_the_start_that_does_not_balance_the_mass() {
    let set = Set {
        scheme: "linear_upwind",
        ..GAS
    };
    bounded("W3", &widening("w3", true), &[set, Set { simple: true, ..set }]);
}

#[test]
fn w4_w9_without_the_key_every_run_diverges_and_says_what_may_help() {
    let mesh = widening("w4", false);
    let mut missed = Vec::new();
    for s in all(false, "") {
        let mut sim = start(&s.text(&mesh, 300));
        let mut n = 0;
        while !sim.is_done() {
            sim.step();
            n += 1;
        }
        let said = sim.stop_reason().unwrap_or_default().to_string();
        println!("W4 {} after {n}: {said}", s.name());
        if !said.contains("diverged") || !said.contains(KEY) {
            missed.push(s.name());
        }
    }
    assert!(missed.is_empty(), "W4, W9 missed: {missed:?}");
}

/// Missed in the first hosted run with 0.0957, limit intact (ADR 1704 addendum 2): the pressure term of the face fluxes, and the
/// SIMPLEC flux at the outlet, which W11 repairs.
#[test]
#[ignore = "known miss, ADR 1704 addendum 2"]
fn w6_a_converged_result_moves_little_known_miss() {
    let mesh = widening("w6", false);
    let run = |line: &str| {
        let fluid = format!("viscosity = 0.018\n{line}");
        let mut sim = start(&Set { fluid: &fluid, ..GAS }.text(&mesh, 600));
        while !sim.is_done() {
            sim.step();
        }
        let p = range(&sim, "p");
        println!("W6 {line:?}: p {:.3} to {:.3}, {:?}", p[0], p[1], sim.stop_reason());
        p
    };
    let (net, kept) = (run(""), run(KEPT));
    let moved = (kept[0] - net[0]).abs().max((kept[1] - net[1]).abs()) / (net[1] - net[0]);
    println!("W6: the extremes move by {moved:.4} of the range (limit 0.05)");
    assert!(moved <= 0.05, "{moved}");
}

#[test]
fn w7_long_steps_in_time() {
    let mesh = widening("w7", false);
    let mut holds = Vec::new();
    for dt in [1e-2, 3e-2, 1e-1] {
        let text = GAS.text(&mesh, 300).replace(
            "algorithm = \"simplec\"",
            &format!("algorithm = \"pimple\"\ndt = {dt}\nend_time = {}", 50.0 * dt),
        );
        let (peak, _, diverged) = last_steps(&mut start(&text));
        println!("W7 step {dt} s: peak speed {peak:.4} (limit {SPEED}), diverged {diverged}");
        if !diverged && peak <= SPEED {
            holds.push(dt);
        }
    }
    println!("W7 holds for {holds:?}");
    assert!(holds.contains(&1e-1), "W7: only {holds:?} hold");
}

#[test]
fn w8_net_is_the_case_without_the_key() {
    let mesh = widening("w8", true);
    let run = |fluid: &str| {
        let mut sim = start(&Set { fluid, ..GAS }.text(&mesh, 40));
        while !sim.is_done() {
            sim.step();
        }
        let bits = |f: &str| sim.field(f).unwrap().iter().map(|x| x.to_bits()).collect::<Vec<_>>();
        ["ux", "uy", "uz", "p", "T", "rho"].map(bits)
    };
    let (none, net, kept) = (run(""), run("convective_diagonal = \"net\""), run(KEPT));
    assert!(none == net, "W8: net changes a bit");
    assert!(none != kept, "W8: kept reaches nothing");
}

#[test]
fn w9_the_key_needs_a_gas() {
    let mesh = widening("w9", false);
    let text = GAS.text(&mesh, 10).replace(
        "density = \"ideal_gas\"\ngas_constant = 287.0\nmode = \"compressible\"",
        "",
    );
    let said = Case::parse_toml(&text).err().unwrap_or_default();
    println!("W9: {said:?}");
    assert!(said.iter().any(|d| d.path == "fluid.convective_diagonal"), "{said:?}");
}

const OUTLET: &str = "simplec_boundary_compensation = true\n";

/// Smallest and largest pressure of the case of W6 once the program calls it converged with targets of 1e-9. `solver` is the
/// algorithm with its lines.
fn settled(id: &str, mesh: &MeshFile, fluid: &str, solver: &str) -> [f64; 2] {
    let fluid = format!("viscosity = 0.018\n{fluid}");
    let text = Set { fluid: &fluid, ..GAS }
        .text(mesh, 4000)
        .replace("algorithm = \"simplec\"", solver);
    let tight = "tolerance_u = 1e-9\ntolerance_p = 1e-9\nmomentum_rel_tol = 1e-8\npressure_rel_tol = 1e-8\n";
    let mut sim = start(&format!("{text}{tight}"));
    while !sim.is_done() {
        sim.step();
    }
    let p = range(&sim, "p");
    println!("{id} {solver:?}: p {:.3} to {:.3}, {:?}", p[0], p[1], sim.stop_reason());
    assert!(sim.is_converged(), "{id} did not converge");
    p
}

/// Largest move of an extreme of `b` against `a`, over the range of `a`.
fn moved(a: [f64; 2], b: [f64; 2]) -> f64 {
    (b[0] - a[0]).abs().max((b[1] - a[1]).abs()) / (a[1] - a[0])
}

#[test]
fn w10_w11_kept_moves_a_converged_result_little() {
    let mesh = widening("w10", false);
    let simplec = format!("algorithm = \"simplec\"\n{OUTLET}");
    for (id, solver) in [
        ("W10", "algorithm = \"simple\"\nalpha_u = 0.7\nalpha_p = 0.3"),
        ("W11", simplec.trim_end()),
    ] {
        let by = moved(settled(id, &mesh, "", solver), settled(id, &mesh, KEPT, solver));
        println!("{id}: the extremes move by {by:.4} of the range (limit 0.05)");
        assert!(by <= 0.05, "{id}: {by}");
    }
}

#[test]
fn w12_the_flow_that_comes_back_in_with_the_outlet_term() {
    let meshes = [widening("w12", false), widening("w12n", true)];
    let mut missed = Vec::new();
    for (friction, narrow) in [(false, false), (true, false), (false, true)] {
        for s in all(friction, KEPT) {
            if s.simple || (narrow && (s.low_mach || s.scheme == "upwind")) {
                continue;
            }
            let text = s.text(&meshes[usize::from(narrow)], 300) + OUTLET;
            let (peak, _, diverged) = last_steps(&mut start(&text));
            println!(
                "W12 {} narrow {narrow}: peak speed {peak:.4} (limit {SPEED}), diverged {diverged}",
                s.name()
            );
            if diverged || peak > SPEED || peak.is_nan() {
                missed.push(s.name());
            }
        }
    }
    assert!(missed.is_empty(), "W12 missed: {missed:?}");
}

#[test]
fn w13_simplec_settles_where_simple_does() {
    let mesh = widening("w13", false);
    let run = |solver: &str| settled("W13", &mesh, "pressure_upwind = \"flux\"", solver);
    let simple = run("algorithm = \"simple\"\nalpha_u = 0.7\nalpha_p = 0.3");
    let simplec = run("algorithm = \"simplec\"\nalpha_u = 0.7\nsimplec_boundary_compensation = true");
    let by = moved(simple, simplec);
    println!("W13: the extremes differ by {by:.2e} of the range (limit 1e-3)");
    assert!(by <= 1e-3, "{by:e}");
}

#[test]
fn w14_false_is_the_case_without_the_key() {
    let mesh = widening("w14", true);
    let run = |line: &str| {
        let mut sim = start(&(GAS.text(&mesh, 40) + line));
        while !sim.is_done() {
            sim.step();
        }
        ["ux", "uy", "uz", "p", "T", "rho"].map(|f| {
            let v = sim.field(f).unwrap();
            v.iter().map(|x| x.to_bits()).collect::<Vec<_>>()
        })
    };
    let (none, off, on) = (run(""), run("simplec_boundary_compensation = false\n"), run(OUTLET));
    assert!(none == off, "W14: false changes a bit");
    assert!(none != on, "W14: true reaches nothing");
    let time = "algorithm = \"pimple\"\ndt = 1e-3\nend_time = 1e-2";
    let text = GAS.text(&mesh, 40).replace("algorithm = \"simplec\"", time) + OUTLET;
    let refused = Simulation::new(&Case::parse_toml(&text).unwrap())
        .err()
        .unwrap_or_default();
    assert!(
        refused.iter().any(|d| d.path == "solver.simplec_boundary_compensation"),
        "W14: accepted in time"
    );
}

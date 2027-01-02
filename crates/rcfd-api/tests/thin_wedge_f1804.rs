//! F-1804, ADR 1860: the warning SV335 for a pipe drawn as a wedge of one cell between two symmetry planes (H1, H2), and the run
//! that it is about, as it is and with the fix applied (H3). Every case text is a `format!` template, so `rules_w19c` E2 does not
//! evaluate it.

use rcfd_api::case::Case;
use rcfd_api::rules::dynamic_setup_diagnostics;
use rcfd_api::runctl::{drive, RunOptions};
use rcfd_api::sim::Simulation;
use rcfd_api::validate_case::{validate, Input};
use serde_json::{json, Value};
use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

const KEY: &str = "solver.component_diagonal";
/// The radii of the runs in the ADR: 20 cells, the core cut out at 0.01.
const RADII: [f64; 21] = [
    0.01,
    0.031906293514,
    0.054111155639,
    0.076618655673,
    0.099432918373,
    0.122558124718,
    0.145998512667,
    0.169758377943,
    0.193842074814,
    0.218254016895,
    0.242998678957,
    0.268080592744,
    0.293504357806,
    0.319274632341,
    0.345396139049,
    0.371873664998,
    0.3987120625,
    0.42591625,
    0.451825,
    0.4765,
    0.5,
];

/// A mesh file that goes with its test.
struct MeshFile(PathBuf);

impl MeshFile {
    /// A wedge of `angle` rad about x, `across` cells between its sides, `along` cells in 40. With `slab` the sides are parallel and
    /// 0.1 apart.
    fn new(name: &str, angle: f64, across: usize, along: usize, slab: bool) -> Self {
        let (nr, nx) = (RADII.len() - 1, along);
        let node = |i: usize, j: usize, k: usize| 1 + i + (nx + 1) * (j + (nr + 1) * k);
        let (mut nodes, mut cells, mut n) = (String::new(), String::new(), 0);
        for k in 0..=across {
            let part = k as f64 / across as f64 - 0.5;
            for (j, r) in RADII.iter().enumerate() {
                let (y, z) = if slab {
                    (*r, 0.1 * part)
                } else {
                    (r * (part * angle).cos(), r * (part * angle).sin())
                };
                for i in 0..=nx {
                    let x = 40.0 * i as f64 / nx as f64;
                    writeln!(nodes, "{} {x:?} {y:?} {z:?}", node(i, j, k)).unwrap();
                }
            }
        }
        let mut add = |kind: u8, group: u8, of: &[usize]| {
            n += 1;
            let of: Vec<String> = of.iter().map(|v| v.to_string()).collect();
            writeln!(cells, "{n} {kind} 2 {group} {group} {}", of.join(" ")).unwrap();
        };
        let ring = |i: usize, j: usize, k: usize| {
            [
                node(i, j, k),
                node(i, j, k + 1),
                node(i, j + 1, k + 1),
                node(i, j + 1, k),
            ]
        };
        let side = |i: usize, j: usize, k: usize| {
            [
                node(i, j, k),
                node(i + 1, j, k),
                node(i + 1, j + 1, k),
                node(i, j + 1, k),
            ]
        };
        let round = |i: usize, j: usize, k: usize| {
            [
                node(i, j, k),
                node(i, j, k + 1),
                node(i + 1, j, k + 1),
                node(i + 1, j, k),
            ]
        };
        for k in 0..across {
            for j in 0..nr {
                add(3, 1, &ring(0, j, k));
                add(3, 2, &ring(nx, j, k));
            }
            for i in 0..nx {
                add(3, 3, &round(i, nr, k));
                add(3, 4, &round(i, 0, k));
                for j in 0..nr {
                    add(5, 7, &[side(i, j, k), side(i, j, k + 1)].concat());
                }
            }
        }
        for i in 0..nx {
            for j in 0..nr {
                add(3, 5, &side(i, j, 0));
                add(3, 6, &side(i, j, across));
            }
        }
        let names: String = ["inlet", "outlet", "wall", "core", "side0", "side1", "fluid"]
            .iter()
            .enumerate()
            .map(|(i, s)| format!("{} {} \"{s}\"\n", if i < 6 { 2 } else { 3 }, i + 1))
            .collect();
        let count = (nx + 1) * (nr + 1) * (across + 1);
        let text = format!(
            "$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n7\n{names}$EndPhysicalNames\n$Nodes\n{count}\n{nodes}$EndNodes\n\
             $Elements\n{n}\n{cells}$EndElements\n"
        );
        let path = std::env::temp_dir().join(format!("rcfd-f1804-{}-{name}.msh", std::process::id()));
        std::fs::write(&path, text).unwrap();
        MeshFile(path)
    }
}

impl Drop for MeshFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// The pipe of the ADR at Reynolds number 50,000; `solver` holds the keys of `[solver]`, `more` whole tables.
fn pipe(mesh: &MeshFile, solver: &str, more: &str) -> String {
    let file = mesh.0.display().to_string().replace('\\', "/");
    format!(
        "[mesh]\nsource = \"file\"\nfile = \"{file}\"\n{more}[physics]\nnu = 2e-5\nrho = 1.0\n[initial]\nvelocity = [1.0, 0.0, 0.0]\n\
         [turbulence]\nmodel = \"k_omega_sst\"\n[boundaries.inlet]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n\
         turbulence_spec = \"intensity_viscosity_ratio\"\nturbulence_intensity = 0.05\nturbulence_viscosity_ratio = 50.0\n\
         [boundaries.outlet]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n[boundaries.wall]\nvelocity = \"fixed\"\n\
         [boundaries.core]\nvelocity = \"symmetry\"\n[solver]\nconvection = \"linear_upwind\"\n{solver}"
    )
}

const SIDES: &str = "[boundaries.side0]\nvelocity = \"symmetry\"\n[boundaries.side1]\nvelocity = \"symmetry\"\n";
const SIMPLEC: &str = "algorithm = \"simplec\"\nalpha_u = 0.8\n";

fn build(text: &str) -> Simulation {
    let case = Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}\n{text}"))
}

/// SV335 at the start of a run; `validate_case` must say the same.
fn warning(text: &str) -> Option<Value> {
    let mut run = dynamic_setup_diagnostics(&build(text));
    run.retain(|d| d.id == "SV335");
    let report = validate(&Input {
        text,
        is_json: false,
        solid: false,
        base_dir: Path::new("."),
        root: Path::new("."),
        confine: &|_, _| Ok(()),
    });
    let mut checked = report.diagnostics;
    checked.retain(|d| d["code"] == "SV335");
    assert!(run.len() <= 1 && checked.len() == run.len(), "{run:?} {checked:?}");
    let found = run.pop()?.to_json();
    for key in ["message", "path", "severity", "fix"] {
        assert_eq!(found[key], checked[0][key], "{key}");
    }
    Some(found)
}

#[test]
fn h1_the_warning_names_the_angle_and_the_key() {
    let simple = "algorithm = \"simple\"\nalpha_u = 0.7\nalpha_p = 0.3\n";
    for (angle, solver, shown) in [
        (0.05, SIMPLEC, "0.050 rad (2.9 degrees)"),
        (0.0873, SIMPLEC, "0.087 rad (5.0 degrees)"),
        (0.0873, simple, "0.087 rad (5.0 degrees)"),
        (0.2, SIMPLEC, "0.200 rad (11.5 degrees)"),
        (0.35, SIMPLEC, "0.350 rad (20.1 degrees)"),
    ] {
        let mesh = MeshFile::new("h1", angle, 1, 4, false);
        let found = warning(&pipe(&mesh, solver, SIDES)).unwrap_or_else(|| panic!("H1 {angle}: silent"));
        println!("H1 {angle}: {}", found["message"]);
        assert!(
            found["message"].as_str().unwrap().contains(shown),
            "H1 {angle}: {found}"
        );
        assert_eq!(found["severity"], "warning");
        assert_eq!(found["path"], KEY);
        assert_eq!(found["fix"], json!({"path": KEY, "value": "per_component"}));
    }
}

#[test]
fn h2_the_warning_is_silent_elsewhere() {
    let thin = MeshFile::new("h2", 0.0873, 1, 4, false);
    let wide = MeshFile::new("h2-wide", 0.5, 1, 4, false);
    let two = MeshFile::new("h2-two", 0.0873, 2, 4, false);
    let slab = MeshFile::new("h2-slab", 0.0, 1, 4, true);
    assert!(warning(&pipe(&thin, SIMPLEC, SIDES)).is_some(), "the control");
    let key = format!("{SIMPLEC}component_diagonal = \"per_component\"\n");
    let piso = "algorithm = \"piso\"\ndt = 0.01\nend_time = 0.02\n";
    let laminar = |text: String| text.replace("k_omega_sst", "laminar");
    let periodic = format!(
        "[mesh.periodic_pairs.sides]\na = \"side0\"\nb = \"side1\"\ntype = \"rotational\"\naxis = [1.0, 0.0, 0.0]\nangle = {:?}\n",
        0.0873f64.to_degrees()
    );
    let heavy_gas = format!("{SIMPLEC}[fluid]\ndensity = \"ideal_gas\"\n[energy]\nenabled = true\n");
    let heavy_gas = laminar(pipe(&thin, &heavy_gas, SIDES)).replace("rho = 1.0\n", "gravity = [0.0, -9.81, 0.0]\n");
    let frozen = format!("{SIMPLEC}frozen_flow = true\n[energy]\nenabled = true\n");
    for (name, text) in [
        ("0.5 rad", pipe(&wide, SIMPLEC, SIDES)),
        ("the key", pipe(&thin, &key, SIDES)),
        ("periodic sides", pipe(&thin, SIMPLEC, &periodic)),
        ("piso", laminar(pipe(&thin, piso, SIDES))),
        ("frozen flow", laminar(pipe(&thin, &frozen, SIDES))),
        ("the key is refused", heavy_gas),
        ("two cells across", pipe(&two, SIMPLEC, SIDES)),
        ("parallel planes", pipe(&slab, SIMPLEC, SIDES)),
    ] {
        assert_eq!(warning(&text), None, "H2 {name}");
    }
}

/// The run of the ADR as it is and with the fix of its own warning. Measured there: stopped at 17 and settled.
#[test]
fn h3_the_wedge_runs_away_and_the_fix_cures_it() {
    let mesh = MeshFile::new("h3", 0.0873, 1, 100, false);
    let text = pipe(&mesh, &format!("{SIMPLEC}max_iterations = 300\n"), SIDES);
    let fix = warning(&text).expect("H3: no warning")["fix"].clone();
    let fixed = text.replace(
        "[solver]\n",
        &format!("[solver]\ncomponent_diagonal = {}\n", fix["value"]),
    );
    let run = |text: &str| {
        let sim = Mutex::new(build(text));
        let out = drive(&sim, &RunOptions::default(), &|| false, &mut |_| {});
        let sim = sim.into_inner().unwrap();
        let speed = sim.velocity().values.iter().fold(0.0f64, |m, u| m.max(u[0].abs()));
        println!(
            "H3 {} at {}, largest axial velocity {speed:.3}",
            out.state, out.iterations
        );
        (out.state, out.iterations, speed)
    };
    let (state, iterations, _) = run(&text);
    assert!(
        state == "diverged" && iterations <= 100,
        "H3 as it is: {state} at {iterations}"
    );
    let (state, iterations, speed) = run(&fixed);
    assert!(
        state == "not_converged" && iterations == 300,
        "H3 with the fix: {state} at {iterations}"
    );
    assert!(speed < 2.0, "H3 with the fix: {speed}");
}

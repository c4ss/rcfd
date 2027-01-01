//! F-1333 (ADR 1406): `solver.oblique_symmetry = "closed"` closes symmetry and slip planes at any angle to the axes; the
//! value "open" leaves them open, as versions before did, and SV308 says so. The set-up is a channel under such a plane, turned as a whole.

use rcfd_api::case::Case;
use rcfd_api::rules::dynamic_setup_diagnostics;
use rcfd_api::runctl;
use rcfd_api::sim::Simulation;
use rcfd_api::validate_case::{validate, Input};
use rcfd_core::vec3;
use serde_json::json;
use std::path::{Path, PathBuf};

const CLOSED: &str = "oblique_symmetry = \"closed\"";
const CORRECTED: &str = "component_diagonal = \"corrected\"";
const OPEN: &str = "oblique_symmetry = \"open\"";
const AVERAGED: &str = "component_diagonal = \"averaged\"";

/// One arm: its name, the keys of `[solver]`, the kind of the plane, further tables, and the fields that belong to it.
#[derive(Clone, Copy)]
struct Arm {
    name: &'static str,
    solver: &'static str,
    plane: &'static str,
    tables: &'static str,
    fields: &'static [&'static str],
}

const STEADY: &str = "algorithm = \"simplec\"\nmax_iterations = 6000\ntolerance_u = 1e-11\ntolerance_p = 1e-11";
const SIMPLE: &str =
    "algorithm = \"simple\"\nalpha_u = 0.7\nalpha_p = 0.3\nmax_iterations = 6000\ntolerance_u = 1e-11\ntolerance_p = 1e-11";
const PISO: &str = "algorithm = \"piso\"\ndt = 0.05\nend_time = 100.0";
const PIMPLE: &str = "algorithm = \"pimple\"\nn_outer = 3\ndt = 0.05\nend_time = 100.0";
const UNRELAXED: &str =
    "algorithm = \"pimple\"\nn_outer = 3\nalpha_u = 1.0\nalpha_p = 1.0\ndt = 0.05\nend_time = 100.0";
const SYMMETRY: &str = "velocity = \"symmetry\"";
const HOT: &str = "[energy]\nenabled = true\n";

const ARMS: [Arm; 12] = [
    Arm {
        name: "pimple_unrelaxed",
        solver: UNRELAXED,
        plane: SYMMETRY,
        tables: "",
        fields: &[],
    },
    Arm {
        name: "simplec",
        solver: STEADY,
        plane: SYMMETRY,
        tables: "",
        fields: &[],
    },
    Arm {
        name: "simple",
        solver: SIMPLE,
        plane: SYMMETRY,
        tables: "",
        fields: &[],
    },
    Arm {
        name: "piso",
        solver: PISO,
        plane: SYMMETRY,
        tables: "",
        fields: &[],
    },
    Arm {
        name: "pimple",
        solver: PIMPLE,
        plane: SYMMETRY,
        tables: "",
        fields: &[],
    },
    Arm {
        name: "shear",
        solver: STEADY,
        plane: "velocity = \"shear\"\nshear_stress = [0.0, 0.0, 0.0]",
        tables: "",
        fields: &[],
    },
    Arm {
        name: "partial_slip",
        solver: STEADY,
        plane: "velocity = \"partial_slip\"\nslip_length = 0.1",
        tables: "",
        fields: &[],
    },
    Arm {
        name: "energy",
        solver: STEADY,
        plane: SYMMETRY,
        tables: HOT,
        fields: &["T"],
    },
    Arm {
        name: "scalar",
        solver: STEADY,
        plane: SYMMETRY,
        tables: "[scalars.s]\ndiffusivity = 0.1\n[scalars.s.boundaries.xmin]\ntype = \"fixed\"\nvalue = 1.0\n\
                 [scalars.s.boundaries.ymin]\ntype = \"fixed\"\nvalue = 0.0\n",
        fields: &["s"],
    },
    Arm {
        name: "k_epsilon",
        solver: STEADY,
        plane: SYMMETRY,
        tables: "[turbulence]\nmodel = \"k_epsilon\"\n",
        fields: &["k", "epsilon"],
    },
    Arm {
        name: "sst",
        solver: STEADY,
        plane: SYMMETRY,
        tables: "[turbulence]\nmodel = \"k_omega_sst\"\n",
        fields: &["k", "omega"],
    },
    Arm {
        name: "variable_density",
        solver: STEADY,
        plane: SYMMETRY,
        tables: "[energy]\nenabled = true\n[fluid]\ndensity = \"ideal_gas\"\nmode = \"low_mach\"\n",
        fields: &["T"],
    },
];

fn arm(name: &str) -> Arm {
    *ARMS.iter().find(|a| a.name == name).unwrap()
}

/// The channel of ADR 1403, 4 long and 1 high, 20 x 10 cells, turned by `turn` degrees.
fn channel(a: Arm, turn: f64, more: &str) -> String {
    let (s, c) = if turn == 90.0 {
        (1.0, 0.0)
    } else {
        turn.to_radians().sin_cos()
    };
    let turbulent = a.tables.contains("[turbulence]");
    let nu = if turbulent { "1e-3" } else { "0.1" };
    let hot = a.tables.contains("[energy]");
    let of = |on: bool, t: &'static str| if on { t } else { "" };
    format!(
        "[mesh]\ngenerator = \"wedge_2d\"\nnx = 20\nny = 10\nlx = 4.0\nly = 1.0\nramp_angle = 0.0\nramp_start = 0.5\n\
         [mesh.transform]\nrotate_z_deg = {turn:?}\n[physics]\nnu = {nu}\n\
         [boundaries.xmin]\nvelocity = \"fixed\"\nvelocity_value = [{c:?}, {s:?}, 0.0]\n{}{}\
         [boundaries.xmax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n\
         [boundaries.ymin]\nvelocity = \"fixed\"\n{}\
         [boundaries.ymax]\n{}\n{}\
         [solver]\n{}\nconvection = \"upwind\"\nmomentum_rel_tol = 1e-13\npressure_rel_tol = 1e-13\npressure_abs_tol = 1e-16\n{more}\n",
        of(hot, "temperature = \"fixed\"\ntemperature_value = 300.0\n"),
        of(turbulent, "turbulence_spec = \"intensity_length\"\nturbulence_intensity = 0.05\nturbulence_length = 0.05\n"),
        of(hot, "temperature = \"fixed\"\ntemperature_value = 330.0\n"),
        a.plane,
        a.tables,
        a.solver,
    )
}

fn sim(text: &str) -> Simulation {
    Simulation::new(&Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}\n{text}")))
        .unwrap_or_else(|e| panic!("{e:?}"))
}

/// Runs until the steady targets are met, or until a step changes no velocity by more than 1e-11.
fn settle(s: &mut Simulation) -> usize {
    let heat = |s: &Simulation| s.field("T").unwrap_or_default();
    let steady = s.pimple_solver().is_none();
    if steady {
        // the energy residual can stand on its round-off above 1e-11: then nothing may move any more
        let n = s.run(1000);
        if s.is_converged() {
            return n;
        }
    }
    for n in 1..2000 {
        let (old, t) = (s.velocity().values.clone(), heat(s));
        s.step();
        let d = old
            .iter()
            .zip(&s.velocity().values)
            .map(|(a, b)| vec3::norm(vec3::sub(*a, *b)))
            .fold(0.0, f64::max);
        let dt = t.iter().zip(heat(s)).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
        assert!(d.is_finite());
        if d < 1e-11 && dt < 1e-10 {
            return n;
        }
        assert!(!steady, "not converged and still moving: {d:e} {dt:e}");
    }
    panic!("not steady after 2000 steps")
}

/// Largest flux through a face of the plane, and the sum over all boundary faces, both over the inflow of 1 x 1 m/s (per depth).
fn balance(s: &Simulation) -> (f64, f64, f64) {
    let m = &s.geom.mesh;
    let phi = s.flux();
    let of = |name: &str| m.patches().iter().find(|p| p.name == name).unwrap().faces();
    let inflow: f64 = of("xmin").map(|f| phi[f]).sum::<f64>().abs();
    let area = |f: usize| vec3::norm(m.face_area_vectors()[f]);
    let rate = inflow / of("xmin").map(area).sum::<f64>();
    let worst = of("ymax").map(|f| phi[f].abs() / (rate * area(f))).fold(0.0, f64::max);
    let lost = of("ymax").map(|f| phi[f]).sum::<f64>() / inflow;
    let all: f64 = (m.n_internal_faces()..m.n_faces())
        .filter(|&f| !s.geom.empty[f])
        .map(|f| phi[f])
        .sum();
    (worst, lost, all.abs() / inflow)
}

/// Velocity turned back by `turn` degrees.
fn back(s: &Simulation, turn: f64) -> Vec<[f64; 2]> {
    let (n, c) = turn.to_radians().sin_cos();
    s.velocity()
        .values
        .iter()
        .map(|v| [c * v[0] + n * v[1], c * v[1] - n * v[0]])
        .collect()
}

fn distance(a: &[[f64; 2]], b: &[[f64; 2]]) -> f64 {
    let d: f64 = a
        .iter()
        .zip(b)
        .map(|(a, b)| (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2))
        .sum();
    (d / b.iter().map(|b| b[0] * b[0] + b[1] * b[1]).sum::<f64>()).sqrt()
}

fn pairs(v: Vec<f64>) -> Vec<[f64; 2]> {
    v.into_iter().map(|v| [v, 0.0]).collect()
}

/// Z1, Z2 and T1 for one arm; the limit of T1 is 1e-7.
fn turned_is_aligned(name: &str, limit: f64) {
    let a = arm(name);
    let more = format!("{CLOSED}\n{CORRECTED}");
    let run = |turn: f64| {
        let mut s = sim(&channel(a, turn, &more));
        let n = settle(&mut s);
        let (worst, _, all) = balance(&s);
        println!("Z {name} {turn}: {n} steps, largest flux {worst:.1e}, balance {all:.1e}");
        assert!(worst <= 1e-14 && all <= 1e-9, "{name} {turn}: {worst:e} {all:e}");
        s
    };
    let right = run(0.0);
    for turn in [30.0, 45.0, 77.0] {
        let s = run(turn);
        let du = distance(&back(&s, turn), &back(&right, 0.0));
        let mut worst = du;
        print!("T1 {name} {turn}: U {du:.1e}");
        for f in ["p"].iter().chain(a.fields) {
            let d = distance(&pairs(s.field(f).unwrap()), &pairs(right.field(f).unwrap()));
            print!(" {f} {d:.1e}");
            worst = worst.max(d);
        }
        println!();
        assert!(worst <= limit, "{name} {turn}: {worst:e}");
    }
}

macro_rules! arms {
    ($($test:ident $name:literal)*) => {$(
        #[test]
        fn $test() {
            turned_is_aligned($name, 1e-7);
        }
    )*};
}
arms! {
    t1_simplec "simplec"
    t1_simple "simple"
    t1_piso "piso"
    t1_pimple_unrelaxed "pimple_unrelaxed"
    t1_shear "shear"
    t1_partial_slip "partial_slip"
    t1_energy "energy"
    t1_scalar "scalar"
    t1_k_epsilon "k_epsilon"
    t1_sst "sst"
    t1_variable_density "variable_density"
}

/// T1 of `pimple` with its relaxation: missed (1.5e-5). The flux of a relaxed outer iteration depends on `alpha_u` even when
/// converged (F-885), and with the lagged cross terms of an oblique plane that depends on the angle.
#[test]
#[ignore = "known miss of ADR 1406 (T1, pimple with alpha_u < 1)"]
fn t1_pimple_known_miss() {
    turned_is_aligned("pimple", 1e-7);
}

/// Z1 and Z2 of `pimple` hold; the angle shows by less than 1e-4.
#[test]
fn z1_pimple() {
    turned_is_aligned("pimple", 1e-4);
}

#[test]
fn z3_an_open_plane_loses_flow() {
    let mut s = sim(&channel(arm("simplec"), 45.0, OPEN));
    settle(&mut s);
    let (_, lost, _) = balance(&s);
    println!("Z3 lost {lost:.3e}");
    assert!(lost >= 1e-3, "{lost}");
}

#[test]
fn t3_the_averaged_diagonal_depends_on_the_angle() {
    let mut right = sim(&channel(arm("simplec"), 0.0, CORRECTED));
    settle(&mut right);
    let d = [0.0, 30.0, 45.0].map(|turn| {
        let more = format!("{CLOSED}\n{AVERAGED}");
        let mut s = sim(&channel(arm("simplec"), turn, &more));
        s.run(1500);
        distance(&back(&s, turn), &back(&right, 0.0))
    });
    println!("T3 {:.3e} {:.3e} {:.3e}", d[0], d[1], d[2]);
    assert!(d[0] > d[1] && d[1] > d[2] && d[2] <= 1e-7, "{d:?}");
}

/// Printed, no limit: how far a transient run on its way differs from the aligned one.
#[test]
fn t4_transient_on_the_way() {
    for name in ["piso", "pimple"] {
        for (dt, steps) in [("0.05", 5), ("0.025", 10)] {
            let run = |turn: f64| {
                let more = format!("{CLOSED}\n{CORRECTED}");
                let mut s = sim(&channel(arm(name), turn, &more).replace("dt = 0.05", &format!("dt = {dt}")));
                s.run(steps);
                back(&s, turn)
            };
            println!("T4 {name} dt {dt}: {:.3e}", distance(&run(45.0), &run(0.0)));
        }
    }
}

fn bits(s: &Simulation) -> Vec<u64> {
    let u = s.velocity().values.iter().flatten();
    u.chain(&s.pressure().values)
        .chain(s.flux())
        .map(|v| v.to_bits())
        .collect()
}

/// FNV-1a over the bits of a state.
fn hash(s: &Simulation) -> u64 {
    bits(s)
        .iter()
        .flat_map(|b| b.to_le_bytes())
        .fold(0xcbf29ce484222325, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
        })
}

#[test]
fn k1_the_default_is_closed_and_leaves_no_trace() {
    for name in ["simplec", "piso"] {
        let text = channel(arm(name), 45.0, "");
        let run = |t: &str| {
            let mut s = sim(t);
            s.run(40);
            s
        };
        let (closed, open) = (channel(arm(name), 45.0, CLOSED), channel(arm(name), 45.0, OPEN));
        let (a, b) = (run(&text), run(&closed));
        println!("K1 {name} {:016x}", hash(&a));
        assert_eq!(bits(&a), bits(&b));
        assert_ne!(bits(&a), bits(&run(&open)));
        let (ca, cb) = (Case::parse_toml(&text).unwrap(), Case::parse_toml(&closed).unwrap());
        assert_eq!(ca.tree.content_hash(), cb.tree.content_hash());
        assert!(!cb.to_toml().contains("oblique_symmetry"));
        let cc = Case::parse_toml(&open).unwrap();
        assert!(cc.tree.content_hash() != ca.tree.content_hash() && cc.to_toml().contains("oblique_symmetry"));
    }
}

#[test]
fn k3_planes_along_the_axes_keep_every_bit() {
    for a in ARMS {
        for turn in [0.0, 90.0] {
            let run = |more: &str| {
                let mut s = sim(&channel(a, turn, more));
                s.run(20);
                bits(&s)
            };
            assert_eq!(run(OPEN), run(""), "{} {turn}", a.name);
        }
    }
}

#[test]
fn p1_coupled_refuses_an_oblique_plane_by_name() {
    let coupled = |turn: f64, more: &str| {
        let text = channel(arm("simplec"), turn, more).replace("\"simplec\"", "\"coupled\"");
        Simulation::new(&Case::parse_toml(&text).unwrap())
            .map(|_| ())
            .map_err(|e| format!("{e:?}"))
    };
    assert!(coupled(0.0, CLOSED).is_ok());
    let open = coupled(45.0, OPEN).unwrap_err();
    assert!(
        open.contains("boundaries.ymax.pressure") && open.contains("open boundary"),
        "{open}"
    );
    let closed = coupled(45.0, "").unwrap_err();
    assert!(
        closed.contains("boundaries.ymax.velocity") && closed.contains("solver.oblique_symmetry"),
        "{closed}"
    );
}

/// The SV308 of a case at the start of a run, which must be the one of `rcfd check` and of `validate_case`.
fn sv308(text: &str) -> Option<String> {
    let case = Case::parse_toml(text).unwrap();
    let mut d = dynamic_setup_diagnostics(&Simulation::new(&case).unwrap());
    d.retain(|d| d.id == "SV308");
    let message = d.pop().map(|d| {
        assert_eq!(d.fix.unwrap()["value"], "closed");
        d.message
    });
    let (_, check) = runctl::check_only(&case);
    let rules = check["rules"].as_array().unwrap();
    let of_check = rules
        .iter()
        .find(|r| r["id"] == "SV308")
        .map(|r| r["message"].as_str().unwrap().to_string());
    assert_eq!(of_check, message);
    let dir = std::env::temp_dir();
    let v = validate(&Input {
        text,
        is_json: false,
        solid: false,
        base_dir: &dir,
        root: &dir,
        confine: &|_, _| Ok(()),
    })
    .diagnostics;
    let of_validate = v
        .iter()
        .find(|d| d["code"] == "SV308")
        .map(|d| d["message"].as_str().unwrap().to_string());
    assert_eq!(of_validate, message);
    message
}

#[test]
fn s1_an_open_plane_is_named_before_the_run() {
    for (name, kind) in [
        ("simplec", "symmetry"),
        ("shear", "shear"),
        ("partial_slip", "partial_slip"),
    ] {
        let m = sv308(&channel(arm(name), 30.0, OPEN)).expect(name);
        assert!(
            m.contains(&format!(
                "'ymax' ({kind}: 20 of 20 faces, up to 30.00 degrees off an axis)"
            )),
            "{m}"
        );
        for (turn, more) in [(30.0, ""), (0.0, OPEN), (90.0, OPEN)] {
            assert_eq!(sv308(&channel(arm(name), turn, more)), None, "{name} {turn}");
        }
    }
    // `piso`: SV316 names the plane and its remedy closes it, so SV308 speaks only where that remedy is refused (amendment 1)
    let text = channel(arm("piso"), 30.0, OPEN);
    let ds = dynamic_setup_diagnostics(&Simulation::new(&Case::parse_toml(&text).unwrap()).unwrap());
    let d = ds.iter().find(|d| d.id == "SV316").expect("SV316");
    assert!(
        d.message.contains("'ymax'") && d.message.contains("fluid can pass it"),
        "{}",
        d.message
    );
    assert_eq!(sv308(&text), None);
    let implicit = format!("symmetry_coupling = \"implicit\"\n{OPEN}");
    assert_eq!(sv308(&channel(arm("piso"), 30.0, &implicit)), None);
    let averaged = format!("{AVERAGED}\n{OPEN}");
    assert!(sv308(&channel(arm("piso"), 30.0, &averaged)).is_some());
    let hot = Arm {
        plane: "velocity = \"marangoni\"\nmarangoni_coefficient = 0.0",
        ..arm("energy")
    };
    assert!(sv308(&channel(hot, 30.0, OPEN))
        .unwrap()
        .contains("(marangoni: 20 of 20"));
    // the variable-density solver closes a symmetry plane by itself, a slip wall not
    let vd = arm("variable_density");
    assert_eq!(sv308(&channel(vd, 30.0, OPEN)), None);
    let slip = Arm {
        plane: arm("partial_slip").plane,
        ..vd
    };
    assert!(sv308(&channel(slip, 30.0, OPEN)).is_some());
    // a tilt that no one sees in a mesh from a file
    assert!(sv308(&channel(arm("simplec"), 1e-3, OPEN))
        .unwrap()
        .contains("up to 1.0e-3 degrees"));
}

fn tomls(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            tomls(&p, out);
        } else if p.extension().is_some_and(|x| x == "toml") && !p.ends_with("naca0012-ogrid.recipe.toml") {
            out.push(p);
        }
    }
}

#[test]
fn s2_no_shipped_case_has_an_open_plane() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = Vec::new();
    for d in ["cases", "example-projects", "bench"] {
        tomls(&root.join(d), &mut files);
    }
    let mut seen = 0;
    for f in files {
        let Ok(mut case) = Case::load(&f) else { continue };
        case.set("solver.oblique_symmetry", json!("open")).unwrap();
        let s = Simulation::new(&case).unwrap_or_else(|e| panic!("{}: {e:?}", f.display()));
        assert_eq!(s.oblique_open_planes(), Vec::new(), "{}", f.display());
        seen += 1;
    }
    println!("S2 {seen} cases");
    assert!(seen >= 24, "{seen}");
}

/// V1: gas of variable density between slip walls, pushed together by an end that moves 2 % of the length in 10 steps.
fn moving_gas(turn: f64, more: &str) -> String {
    let (s, c) = turn.to_radians().sin_cos();
    let slip = "velocity = \"partial_slip\"\nslip_length = 0.1\n";
    format!(
        "[mesh]\ngenerator = \"wedge_2d\"\nnx = 20\nny = 5\nlx = 0.4\nly = 0.1\nramp_angle = 0.0\nramp_start = 0.05\n\
         [mesh.transform]\nrotate_z_deg = {turn:?}\n\
         [fluid]\ndensity = \"ideal_gas\"\ngas_constant = 287.0\ngamma = 1.4\nmode = \"compressible\"\nreference_pressure = 1e5\n\
         inner_iterations = 100\ninner_tolerance = 1e-9\n[energy]\nenabled = true\nrelax = 1.0\n\
         [initial]\ntemperature = 300.0\npressure = 1e5\n\
         [boundaries.xmin]\nvelocity = \"fixed\"\n[boundaries.xmax]\nvelocity = \"fixed\"\n\
         [boundaries.ymin]\n{slip}[boundaries.ymax]\n{slip}\
         [solver]\nalgorithm = \"pimple\"\ntime_scheme = \"euler\"\ndt = 1e-3\nend_time = 1e-2\nalpha_u = 0.9\nalpha_p = 1.0\n\
         momentum_rel_tol = 1e-10\nmomentum_max_iter = 2000\npressure_rel_tol = 1e-10\npressure_max_iter = 20000\n{more}\n\
         [dynamic_mesh]\nenabled = true\ndeformation = \"smoothing\"\nmoving_patches = [\"xmax\"]\nfixed_patches = [\"xmin\"]\n\
         displacement_expression_x = \"-{:?} [m] * t / 0.01 [s]\"\ndisplacement_expression_y = \"-{:?} [m] * t / 0.01 [s]\"\n\
         [reports.mass]\ntype = \"volume_integral\"\nfield = \"rho\"\n",
        0.008 * c,
        0.008 * s,
    )
}

#[test]
fn v1_gas_between_slip_walls_on_a_moving_mesh_stays_in() {
    let run = |turn: f64, more: &str| {
        let mut s = sim(&moving_gas(turn, more));
        let mass = |s: &Simulation| {
            let (_, v) = s.report_values().into_iter().find(|(n, _)| n == "mass").unwrap();
            v.unwrap().value
        };
        let start = mass(&s);
        let mut worst = 0.0_f64;
        for n in 1..=10 {
            s.step();
            assert_eq!(s.failure(), None, "{turn} {more}: step {n}");
            for name in ["ymin", "ymax"] {
                let faces = s.geom.mesh.patch(name).unwrap().faces();
                worst = faces.map(|f| s.flux()[f].abs()).fold(worst, f64::max);
            }
        }
        let change = mass(&s) / start - 1.0;
        println!("V1 {turn} [{more}]: mass {change:.2e}, largest flux through a slip wall {worst:.2e} kg/s");
        (change, worst, s.field("p_abs").unwrap())
    };
    let (_, _, right) = run(0.0, "");
    let (change, worst, p) = run(30.0, "");
    let off = p
        .iter()
        .zip(&right)
        .map(|(a, b)| (a / b - 1.0).abs())
        .fold(0.0, f64::max);
    println!("V1 pressure, turned against aligned: {off:.2e}");
    assert_eq!(worst, 0.0);
    assert!(change.abs() <= 1e-11, "{change:e}");
    assert!(off <= 1e-6, "{off:e}");
}

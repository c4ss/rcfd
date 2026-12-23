//! F-1289 (ADR 1356): `[mesh.sliding] carry_interface_defect` in the case file. K1 (the bits of the library run of
//! `Simulation::set_sliding_carry_interface_defect`, alone and beside `keep_interface_flux`), K2 (they differ from a run without
//! the key), R1, R2, R4 (the refusals at the key, the library's, the registry condition) and B1 (the key at its default). Limits as
//! registered in ADR 1356 before this file existed. The accuracy is in `carry_defect_accuracy_f1289.rs`. The cases are those of
//! `sliding_keep_flux_case_f1257.rs`.

use rcfd_api::case::{Case, Diagnostic};
use rcfd_api::features::{eval, FeatureRegistry};
use rcfd_api::sim::Simulation;
use rcfd_core::settings::SettingsTree;
use rcfd_fv::fsi::Relaxation;
use rcfd_fv::motion_coupling::RotationCoupling;
use std::path::PathBuf;

const CASE: &str = r#"[mesh]
@GEN@
ny = 8
nz = 1
ny_right = 8
nz_right = 1
r_in = 1.0
r_interface = 1.5
r_out = 2.0
lz = 0.1
@TABLE@
[physics]
nu = 1e-3

[initial]
velocity_expression_x = "@UX@"
velocity_expression_y = "@UY@"

[boundaries.inner]
velocity = "fixed"

[boundaries.outer]
velocity = "fixed"

[boundaries.zmin]
velocity = "symmetry"

[boundaries.zmax]
velocity = "symmetry"

[solver]
algorithm = "pimple"
n_outer = 2
time_scheme = "euler"
convection = "central"
non_orthogonal_correctors = 6
momentum_rel_tol = 1e-13
pressure_rel_tol = 1e-13
pressure_abs_tol = 1e-16
momentum_max_iter = 5000
pressure_max_iter = 5000
dt = 0.005
end_time = 1000.0
"#;

const ANNULUS: &str = "generator = \"annulus_3d_cylindrical_interface\"\nnx = 144\nnx_right = 120";
const SECTOR: &str =
    "generator = \"annulus_3d_sector_cylindrical_interface\"\nnx = 24\nnx_right = 20\nsector_angle = 60.0";
const SST: &str =
    "\n[turbulence]\nmodel = \"k_omega_sst\"\nk_initial = 0.01\nomega_initial = 5.0\nwall_omega = \"automatic\"\n";
const KEY: &str = "mesh.sliding.carry_interface_defect";
/// What the cases of K1 hold in place of the key.
const NO_KEY: &str = "rotor_walls = \"rotating\"";

fn speed(omega: f64) -> String {
    format!("angular_velocity = {omega:?}")
}

/// `[mesh.sliding]` with a motion of these keys.
fn motion(kind: &str) -> String {
    format!("motion = \"rotor\"\n\n[motions.rotor]\nregion = \"rotor\"\naxis = [0.0, 0.0, 1.0]\n{kind}")
}

fn solved() -> String {
    motion("kind = \"solved\"\ninertia = 1e-3\ninitial = { angular_velocity = 1.0 }")
}

/// The implicit partner of the seams (ADR 1318).
fn implicit(text: &str) -> String {
    change(text, "[solver]\n", "[solver]\nperiodic_partner = \"implicit\"\n")
}

fn keeping(text: &str) -> String {
    change(text, NO_KEY, &format!("{NO_KEY}\nkeep_interface_flux = true"))
}

/// Three steps turning at 2 rad/s, four at rest, then turning again.
fn stop_and_start() -> String {
    motion("kind = \"prescribed\"\nangle_expression = \"2 * min(t / 1 [s], 0.015) + 2 * max(0, t / 1 [s] - 0.035)\"")
}

/// The case with `[mesh.sliding]` and the keys `turn`, for a rotor turned by `turn`: the plane strain on the annulus, ADR
/// 0646's field on the sector.
fn text(sector: bool, turn: &str, more: &str) -> String {
    let (ux, uy) = if sector {
        let e = |s: &str| {
            s.replace('R', "sqrt((x / 1 [m])^2 + (y / 1 [m])^2)")
                .replace('T', "atan2(y / 1 [m], x / 1 [m])")
        };
        (
            e("0.08333333333333333 [m/s] * (6 * (R^2 - 1) * (4 - R^2) / R * cos(6 * T) * cos(T) + 2 * R * (5 - 2 * R^2) * sin(6 * T) * sin(T))"),
            e("0.08333333333333333 [m/s] * (6 * (R^2 - 1) * (4 - R^2) / R * cos(6 * T) * sin(T) - 2 * R * (5 - 2 * R^2) * sin(6 * T) * cos(T))"),
        )
    } else {
        ("0.5 [1/s] * x".to_string(), "-0.5 [1/s] * y".to_string())
    };
    let table = format!("\n[mesh.sliding]\n{NO_KEY}\n{turn}\n");
    let case = CASE
        .replace("@GEN@", if sector { SECTOR } else { ANNULUS })
        .replace("@TABLE@", &table)
        .replace("@UX@", &ux)
        .replace("@UY@", &uy);
    case + more
}

fn change(text: &str, from: &str, to: &str) -> String {
    assert_eq!(text.matches(from).count(), 1, "{from}");
    text.replace(from, to)
}

fn with_key(text: &str, on: bool) -> String {
    change(text, NO_KEY, &format!("{NO_KEY}\ncarry_interface_defect = {on}"))
}

fn bdf2(text: &str) -> String {
    change(text, "time_scheme = \"euler\"", "time_scheme = \"bdf2\"")
}

fn build(text: &str) -> Result<Simulation, Vec<Diagnostic>> {
    Simulation::new(&Case::parse_toml(text)?)
}

fn step(s: &mut Simulation) {
    s.step();
    assert!(s.failure().is_none(), "{:?}", s.failure());
}

/// The bits of the flow, the turbulence state and the motion, each with its name.
fn bits(s: &Simulation) -> Vec<(&'static str, Vec<u64>)> {
    let f = s.pimple_solver().unwrap();
    let to = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<u64>>();
    let flat = |v: &[[f64; 3]]| v.iter().flatten().map(|x| x.to_bits()).collect::<Vec<u64>>();
    let mut out = vec![
        ("velocity", flat(&f.u.values)),
        ("pressure", to(&f.p.values)),
        ("flux", to(&f.phi)),
        ("points", flat(f.geom.mesh.points())),
        ("face viscosity", to(f.nu_face.as_deref().unwrap_or(&[]))),
    ];
    for q in ["k", "omega", "nut"] {
        out.extend(s.field(q).map(|v| (q, to(&v))));
    }
    for h in s.motion_histories() {
        out.push(("angle", to(&h.angle)));
        out.push(("speed", to(&h.speed)));
    }
    out
}

/// The names of what differs; a quantity that one run lacks differs.
fn differ(a: &Simulation, b: &Simulation) -> Vec<&'static str> {
    let (a, b) = (bits(a), bits(b));
    assert_eq!(a.len(), b.len());
    a.iter().zip(&b).filter(|(x, y)| x != y).map(|(x, _)| x.0).collect()
}

/// A case of K1: its name, its text without the key, whether the solved motion is sub-iterated.
type Accepted = (String, String, bool);

fn accepted() -> Vec<Accepted> {
    let mut out: Vec<Accepted> = Vec::new();
    for sector in [false, true] {
        let pair = if sector { "sector" } else { "annulus" };
        for (model, more) in [("laminar", ""), ("SST", SST)] {
            let turning = text(sector, &speed(1.0), more);
            let mut kinds = vec![
                ("turning, BDF2", bdf2(&turning)),
                ("stops and starts, Euler", text(sector, &stop_and_start(), more)),
            ];
            if sector {
                kinds.push(("turning, the implicit partner, BDF2", implicit(&bdf2(&turning))));
                kinds.push(("turning, the implicit partner, Euler", implicit(&turning)));
            }
            kinds.push(("turning, Euler", turning));
            for (kind, t) in kinds {
                out.push((format!("{pair}, {model}, {kind}, keep"), keeping(&t), false));
                out.push((format!("{pair}, {model}, {kind}"), t, false));
            }
        }
        let t = text(sector, &solved(), SST);
        out.push((format!("{pair}, SST, a solved motion"), t.clone(), false));
        out.push((format!("{pair}, SST, a sub-iterated motion"), t, true));
    }
    out
}

#[test]
fn k1_k2_the_key_is_the_library_run() {
    let mut ok = true;
    for (name, plain, coupled) in accepted() {
        let mut key = build(&with_key(&plain, true)).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        let mut library = build(&plain).unwrap();
        library.set_sliding_carry_interface_defect(true).unwrap();
        let mut without = build(&plain).unwrap();
        for s in [&mut key, &mut library, &mut without] {
            if coupled {
                s.set_rotation_coupling(Some(RotationCoupling {
                    relaxation: Relaxation::Aitken { initial: 0.5, max: 2.0 },
                    tolerance: 1e-10,
                    torque_scale: 1e-3,
                    max_iterations: 20,
                }))
                .unwrap();
            }
        }
        let mut first = None;
        for n in 1..=12 {
            [&mut key, &mut library, &mut without].into_iter().for_each(step);
            let d = differ(&key, &library);
            if !d.is_empty() {
                first = first.or(Some((n, d)));
            }
        }
        let d = differ(&key, &without);
        let hit = first.is_none() && ["velocity", "pressure", "flux"].iter().all(|x| d.contains(x));
        println!(
            "K1 {name}: 12 steps, {} quantities, first difference {first:?}; K2: {d:?} differ from the run without the key -> {}",
            bits(&key).len(),
            if hit { "met" } else { "MISSED" }
        );
        ok &= hit;
    }
    assert!(ok);
}

/// The planar slider of ADR 1035.
const PLANAR: &str = r#"[mesh]
generator = "box_2d"
nx = 20
ny = 16
lx = 1.0
ly = 1.0
periodic_x = true

[mesh.sliding]
rotor_walls = "rotating"

[mesh.sliding.planar]
slide_velocity = 1.0
stator_nx = 16

[physics]
nu = 0.1

[boundaries.ymin]
velocity = "fixed"

[boundaries.ymax]
velocity = "fixed"

[solver]
algorithm = "piso"
time_scheme = "euler"
dt = 0.00493
end_time = 10.0
"#;

/// Rotor walls that deform (ADR 1294).
const DEFORMING: &str = r#"
[dynamic_mesh]
enabled = true
deformation = "smoothing"
moving_patches = ["inner"]

[dynamic_mesh.wall_displacement]
x = "0.01 [m] * sin(2 * t / 1 [s])"
y = "0 [m]"
z = "0 [m]"
"#;

/// What ADR 1340 refuses and a case can say: the text without the key, and what the refusal names.
fn refused() -> Vec<(&'static str, String, &'static str)> {
    let base = text(true, &speed(1.0), "");
    let fractional = change(
        &change(&base, "\"pimple\"\nn_outer = 2", "\"piso\""),
        "[solver]\n",
        "[solver]\ntime_advance = \"fractional_step\"\n",
    );
    vec![
        ("the planar slider", PLANAR.to_string(), "planar slider"),
        (
            "deforming rotor walls",
            text(false, &speed(1.0), "") + DEFORMING,
            "deforming rotor walls",
        ),
        (
            "the step-consistent form",
            base + "\n[solver.rhie_chow]\nstep_consistent = true\n",
            "solver.rhie_chow.step_consistent",
        ),
        ("the fractional step", fractional, "solver.time_advance"),
    ]
}

/// The case as settings, also when its checks refuse it.
fn settings(text: &str) -> Case {
    let v: serde_json::Value = toml::from_str(text).unwrap();
    Case {
        tree: SettingsTree::from_json(rcfd_api::schema::case_schema(), &v).unwrap(),
        base_dir: PathBuf::from("."),
        sandbox: None,
    }
}

/// The static check at the key.
fn at_key(text: &str) -> Vec<String> {
    let d = rcfd_api::dynmesh::check(&settings(text));
    d.into_iter().filter(|d| d.path == KEY).map(|d| d.message).collect()
}

#[test]
fn r1_r2_what_adr_1340_refuses_is_refused_at_the_key() {
    let mut ok = true;
    for (name, plain, says) in refused() {
        let t = with_key(&plain, true);
        let run = build(&t).err().unwrap_or_default();
        let hit = run.iter().any(|d| d.path == KEY && d.message.contains(says))
            && at_key(&t).iter().filter(|m| m.contains(says)).count() == 1;
        let control =
            at_key(&plain).is_empty() && !build(&plain).err().unwrap_or_default().iter().any(|d| d.path == KEY);
        println!("R1 {name}: {:?}; without the key none: {control}", at_key(&t));
        // the fractional step does not build with the table, with or without the key
        let library = match build(&plain) {
            Ok(mut s) => s.set_sliding_carry_interface_defect(true).unwrap_err(),
            Err(d) => format!("{d:?}"),
        };
        println!("R2 {name}: {library}");
        ok &= hit && control;
    }
    assert!(ok);
}

#[test]
fn r4_the_registry_fires_where_the_check_refuses() {
    let reg = FeatureRegistry::builtin();
    let f = reg.feature("sliding").unwrap();
    let id = Some("sl_carry_interface_defect");
    let c = f.conflicts.iter().find(|c| c.id.as_deref() == id).unwrap();
    let mut texts: Vec<(String, String, bool)> = Vec::new();
    for (n, t, _) in accepted() {
        texts.push((format!("{n}, with the key"), with_key(&t, true), false));
    }
    for (n, t, _) in refused() {
        texts.push((format!("{n}, with the key"), with_key(&t, true), true));
        texts.push((format!("{n}, the key false"), with_key(&t, false), false));
        texts.push((format!("{n}, without the key"), t, false));
    }
    let mut ok = true;
    for (name, t, expected) in &texts {
        let s = settings(t).tree.to_json();
        let fires = FeatureRegistry::is_on(f, &s) && eval(&c.when, &s, None) == Some(true);
        let says = !at_key(t).is_empty();
        let hit = fires == says && says == *expected;
        println!(
            "R4 {name}: registry {fires}, check {says} -> {}",
            if hit { "met" } else { "MISSED" }
        );
        ok &= hit;
    }
    assert!(ok);
}

#[test]
fn b1_the_key_at_its_default_is_the_case_without_it() {
    for sector in [false, true] {
        let plain = text(sector, &speed(1.0), "");
        let (off, on) = (with_key(&plain, false), with_key(&plain, true));
        let hash = |t: &str| settings(t).tree.content_hash();
        assert_eq!(hash(&plain), hash(&off));
        assert_ne!(hash(&plain), hash(&on));
        let written = |t: &str| {
            let c = settings(t);
            (c.to_toml(), c.tree.to_json().to_string())
        };
        let (a, b, c) = (written(&plain), written(&off), written(&on));
        assert_eq!(a, b);
        assert!(!a.0.contains("carry_interface_defect") && !a.1.contains("carry_interface_defect"));
        assert!(c.0.contains("carry_interface_defect = true") && c.1.contains("\"carry_interface_defect\":true"));
        assert_eq!(written(&c.0), c);
        let (mut a, mut b) = (build(&plain).unwrap(), build(&off).unwrap());
        for _ in 0..3 {
            step(&mut a);
            step(&mut b);
        }
        assert!(differ(&a, &b).is_empty());
    }
}

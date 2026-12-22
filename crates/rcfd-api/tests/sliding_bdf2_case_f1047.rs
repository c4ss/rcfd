//! F-1047 (ADR 1308): `solver.time_scheme = "bdf2"` with `[mesh.sliding]` in the case file. K1 (the bits of the library run
//! of `Simulation::set_sliding_time_scheme`), K2 (which are not Euler's), K3 and K4 (what stays refused, at its key), K5 (the
//! registry condition fires where the check refuses). Limits as registered in ADR 1308 before this code ran.

use rcfd_api::case::{Case, Diagnostic};
use rcfd_api::features::{eval, FeatureRegistry};
use rcfd_api::sim::Simulation;
use rcfd_core::settings::SettingsTree;
use rcfd_fv::ddt::TimeScheme;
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

[mesh.sliding]
@TURN@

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
const SPEED: &str = "angular_velocity = 1.0";
const SST: &str =
    "\n[turbulence]\nmodel = \"k_omega_sst\"\nk_initial = 0.01\nomega_initial = 5.0\nwall_omega = \"automatic\"\n";
const EULER: &str = "time_scheme = \"euler\"";

/// `[mesh.sliding]` with a motion of these keys.
fn motion(kind: &str) -> String {
    format!("motion = \"rotor\"\n\n[motions.rotor]\nregion = \"rotor\"\naxis = [0.0, 0.0, 1.0]\n{kind}")
}

fn solved() -> String {
    motion("kind = \"solved\"\ninertia = 1e-3\ninitial = { angular_velocity = 1.0 }")
}

/// The Euler case: the plane strain on the annulus, ADR 0646's field on the sector.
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
    let case = CASE
        .replace("@GEN@", if sector { SECTOR } else { ANNULUS })
        .replace("@TURN@", turn)
        .replace("@UX@", &ux)
        .replace("@UY@", &uy);
    case + more
}

fn change(text: &str, from: &str, to: &str) -> String {
    assert_eq!(text.matches(from).count(), 1, "{from}");
    text.replace(from, to)
}

fn scheme(text: &str, name: &str) -> String {
    change(text, EULER, &format!("time_scheme = \"{name}\""))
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

/// The accepted cases of K1: name, Euler text, whether the solved motion is sub-iterated.
fn accepted() -> Vec<(&'static str, String, bool)> {
    let turning = motion("kind = \"prescribed\"\nangular_velocity = 1.0");
    let piso = change(
        &text(false, SPEED, ""),
        "algorithm = \"pimple\"\nn_outer = 2",
        "algorithm = \"piso\"",
    );
    vec![
        ("annulus, laminar, piso", piso, false),
        ("annulus, laminar, pimple", text(false, SPEED, ""), false),
        ("annulus, SST, a prescribed motion", text(false, &turning, SST), false),
        ("annulus, SST, a solved motion", text(false, &solved(), SST), false),
        ("annulus, SST, a sub-iterated motion", text(false, &solved(), SST), true),
        ("sector, laminar, pimple", text(true, SPEED, ""), false),
        ("sector, SST, pimple", text(true, SPEED, SST), false),
    ]
}

#[test]
fn k1_k2_the_key_is_the_library_run() {
    for (name, euler, coupled) in accepted() {
        let mut key = build(&scheme(&euler, "bdf2")).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        let mut library = build(&euler).unwrap();
        library.set_sliding_time_scheme(TimeScheme::Bdf2).unwrap();
        let mut plain = build(&euler).unwrap();
        for s in [&mut key, &mut library, &mut plain] {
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
        for n in 0..10 {
            [&mut key, &mut library, &mut plain].into_iter().for_each(step);
            let d = differ(&key, &library);
            assert!(d.is_empty(), "K1 {name}, step {n}: {d:?} differ");
        }
        let d = differ(&key, &plain);
        println!(
            "K1 {name}: 10 steps, {} quantities, equal bits; K2: {d:?} differ from Euler's",
            bits(&key).len()
        );
        assert!(
            ["velocity", "pressure", "flux"].iter().all(|x| d.contains(x)),
            "K2 {name}"
        );
    }
}

/// What is refused with BDF2 and runs, as far as the scheme goes, with Euler.
fn refused() -> Vec<(&'static str, String)> {
    let base = text(false, SPEED, "");
    let turning = |turn: &str, more: &str| {
        let t = text(
            false,
            &format!("{turn}\n\n[mesh.sliding.pressure]\nturning_walls = [\"outer\"]\n"),
            more,
        );
        change(
            &t,
            "[boundaries.outer]\nvelocity = \"fixed\"",
            &format!(
                "[boundaries.outer]\nvelocity = \"moving_wall\"\nwall_velocity_projection = \"tangential\"\n{}",
                if more.is_empty() {
                    "wall_rotation_rate = 0.5"
                } else {
                    ""
                }
            ),
        )
    };
    let shaft = "[motions.rotor]\nregion = \"rotor\"\naxis = [0.0, 0.0, 1.0]\nkind = \"solved\"\ninertia = 1e-3\nforce_patches = [\"outer\"]\n";
    let deforming = "\n[dynamic_mesh]\nenabled = true\nmoving_patches = [\"inner\"]\ndeformation = \"smoothing\"\n\n[dynamic_mesh.wall_displacement]\nx = \"0.01 [m/s] * t\"\n";
    let planar = r#"[mesh]
generator = "box_2d"
nx = 20
ny = 16
lx = 1.0
ly = 1.0
periodic_x = true

[mesh.sliding]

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
    vec![
        ("the planar slider", planar.to_string()),
        ("deforming walls", format!("{base}{deforming}")),
        ("a turning wall", turning(SPEED, "")),
        ("a shaft wall", turning("motion = \"rotor\"", shaft)),
        (
            "a radial inlet",
            text(
                false,
                &format!("{SPEED}\n\n[mesh.sliding.radial_inlet]\nvelocity = 0.1\n"),
                "",
            ),
        ),
        (
            "the consistent correctors",
            change(&base, "non_orthogonal_correctors = 6", "non_orthogonal_correctors = 0")
                + "\n[solver.consistent_correctors]\nenabled = true\n",
        ),
        (
            "an angle expression",
            text(
                false,
                &motion("kind = \"prescribed\"\nangle_expression = \"0.5 * sin(t / 1 [s])\""),
                "",
            ),
        ),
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

const KEY: &str = "solver.time_scheme";

/// The static check at the key.
fn at_key(text: &str) -> Vec<String> {
    let d = rcfd_api::dynmesh::check(&settings(text));
    d.into_iter().filter(|d| d.path == KEY).map(|d| d.message).collect()
}

#[test]
fn k3_k4_what_is_not_checked_with_bdf2_is_refused() {
    let mut ok = true;
    let mut see = |id: &str, name: &str, hit: bool, said: String| {
        println!(
            "{id} {name}: {} -> {}",
            said.chars().take(260).collect::<String>(),
            if hit { "met" } else { "MISSED" }
        );
        ok &= hit;
    };
    let bounded = scheme(&text(false, SPEED, ""), "bdf2_bounded");
    let mut cases = vec![("the bounded scheme", text(false, SPEED, ""), bounded)];
    cases.extend(refused().into_iter().map(|(n, t)| (n, t.clone(), scheme(&t, "bdf2"))));
    for (name, euler, t) in cases {
        let run = build(&t).err().unwrap_or_default();
        let hit = run.iter().any(|d| d.path == KEY) && at_key(&t).len() == 1;
        let control = build(&euler).err().unwrap_or_default();
        let clean = at_key(&euler).is_empty() && !control.iter().any(|d| d.path == KEY);
        see("K3", name, hit && clean, format!("{run:?}; with Euler {control:?}"));
    }
    let base = scheme(&text(false, SPEED, ""), "bdf2");
    let solver = |k: &str| change(&base, "[solver]\n", &format!("[solver]\n{k}\n"));
    let fractional = change(
        &solver("time_advance = \"fractional_step\""),
        "\"pimple\"\nn_outer = 2",
        "\"piso\"",
    );
    for (name, t, path) in [
        (
            "step doubling",
            solver("error_tolerance = 1e-3"),
            "solver.error_tolerance",
        ),
        (
            "the adaptive corrector count",
            solver("corrector_control = \"adaptive\""),
            "solver.corrector_control",
        ),
        ("the fractional step", fractional, "solver.time_advance"),
    ] {
        let d = build(&t).err().unwrap_or_default();
        see("K4", name, d.iter().any(|d| d.path == path), format!("{d:?}"));
    }
    assert!(ok);
}

#[test]
fn k5_the_registry_fires_where_the_check_refuses() {
    let reg = FeatureRegistry::builtin();
    let f = reg.feature("sliding").unwrap();
    let c = f
        .conflicts
        .iter()
        .find(|c| c.id.as_deref() == Some("sl_time_scheme"))
        .unwrap();
    let mut texts: Vec<(&str, String)> = accepted()
        .into_iter()
        .map(|(n, t, _)| (n, scheme(&t, "bdf2")))
        .collect();
    let n = texts.len();
    texts.push(("the bounded scheme", scheme(&text(false, SPEED, ""), "bdf2_bounded")));
    texts.extend(refused().into_iter().map(|(n, t)| (n, scheme(&t, "bdf2"))));
    let mut ok = true;
    for (i, (name, t)) in texts.iter().enumerate() {
        let s = settings(t).tree.to_json();
        let fires = FeatureRegistry::is_on(f, &s) && eval(&c.when, &s, None) == Some(true);
        let says = !at_key(t).is_empty();
        let hit = fires == says && says == (i >= n);
        println!(
            "K5 {name}: registry {fires}, check {says} -> {}",
            if hit { "met" } else { "MISSED" }
        );
        ok &= hit;
    }
    assert!(ok);
}

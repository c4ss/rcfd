//! F-1293 (ADR 1357): `[mesh.sliding] sector_as_annulus` in the case file. K1 (the bits of the run with the two settings of ADR 1350
//! set on the solver) and K2 (its control), R1 to R3 (the refusals at the key, those of the two setters, the registry condition), B1
//! (the key at its default). The comparison with the full annulus is in `sector_as_annulus_flow_f1293.rs`. Limits as registered in ADR
//! 1357 before this file existed.

use rcfd_api::case::{Case, Diagnostic};
use rcfd_api::features::{eval, FeatureRegistry};
use rcfd_api::sim::Simulation;
use rcfd_core::settings::SettingsTree;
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
rotor_walls = "rotating"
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
periodic_partner = "implicit"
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
const TURNING: &str = "angular_velocity = 1.0";
const SOLVED: &str = "motion = \"rotor\"\n\n[motions.rotor]\nregion = \"rotor\"\naxis = [0.0, 0.0, 1.0]\nkind = \"solved\"\ninertia = 1e-3\ninitial = { angular_velocity = 1.0 }";
const KEY: &str = "mesh.sliding.sector_as_annulus";
/// What every case holds, and the key goes behind it.
const NO_KEY: &str = "rotor_walls = \"rotating\"";

/// The case without the key: ADR 0646's field, six waves around.
fn text(pair: &str, turn: &str, more: &str) -> String {
    let e = |s: &str| {
        s.replace('R', "sqrt((x / 1 [m])^2 + (y / 1 [m])^2)")
            .replace('T', "atan2(y / 1 [m], x / 1 [m])")
    };
    let case = CASE
        .replace("@GEN@", pair)
        .replace("@TURN@", turn)
        .replace("@UX@", &e("0.08333333333333333 [m/s] * (6 * (R^2 - 1) * (4 - R^2) / R * cos(6 * T) * cos(T) + 2 * R * (5 - 2 * R^2) * sin(6 * T) * sin(T))"))
        .replace("@UY@", &e("0.08333333333333333 [m/s] * (6 * (R^2 - 1) * (4 - R^2) / R * cos(6 * T) * sin(T) - 2 * R * (5 - 2 * R^2) * sin(6 * T) * cos(T))"));
    case + more
}

fn change(text: &str, from: &str, to: &str) -> String {
    assert_eq!(text.matches(from).count(), 1, "{from}");
    text.replace(from, to)
}

fn with_key(text: &str, on: bool) -> String {
    change(text, NO_KEY, &format!("{NO_KEY}\nsector_as_annulus = {on}"))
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

/// The cases of K1, without the key.
fn accepted() -> Vec<(&'static str, String)> {
    let laminar = text(SECTOR, TURNING, "");
    let sst = text(SECTOR, TURNING, SST);
    vec![
        ("laminar, BDF2", bdf2(&laminar)),
        ("SST, BDF2", bdf2(&sst)),
        ("laminar, piso", change(&laminar, "\"pimple\"\nn_outer = 2", "\"piso\"")),
        ("SST, a solved motion", text(SECTOR, SOLVED, SST)),
        ("laminar, Euler", laminar),
        ("SST, Euler", sst),
    ]
}

#[test]
fn k1_k2_the_key_is_the_two_settings() {
    let mut ok = true;
    for (name, plain) in accepted() {
        let mut key = build(&with_key(&plain, true)).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        let mut library = build(&plain).unwrap();
        let st = &mut library.pimple_solver_mut().unwrap().settings;
        st.coupled_non_orth = true;
        st.sliding_seam_ddt = true;
        let mut without = build(&plain).unwrap();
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
periodic_partner = "implicit"
dt = 0.00493
end_time = 10.0
"#;

/// ADR 1357 D2: the text without the key, and what the refusal names.
fn refused() -> Vec<(&'static str, String, &'static str)> {
    let base = text(SECTOR, TURNING, "");
    let gradient = |equation: &str| {
        change(&base, "[solver]\n", "[solver]\ngradient_face_correction = true\n")
            + &format!("\n[solver.gradient_equations]\n{equation} = true\n")
    };
    vec![
        ("the full annulus", text(ANNULUS, TURNING, ""), "not a sector"),
        ("the planar slider", PLANAR.to_string(), "not a sector"),
        (
            "the partner by default",
            change(&base, "periodic_partner = \"implicit\"\n", ""),
            "solver.periodic_partner",
        ),
        (
            "the lagged partner",
            change(&base, "partner = \"implicit\"", "partner = \"lagged\""),
            "solver.periodic_partner",
        ),
        (
            "the gradient options of the momentum",
            gradient("momentum"),
            "gradient_equations.momentum",
        ),
        (
            "the gradient options of the pressure",
            gradient("pressure"),
            "gradient_equations.pressure",
        ),
        (
            "the consistent correctors with non-orthogonal ones",
            base.clone() + "\n[solver.consistent_correctors]\nenabled = true\n",
            "solver.consistent_correctors",
        ),
        (
            "the fractional step",
            change(
                &change(&base, "\"pimple\"\nn_outer = 2", "\"piso\""),
                "[solver]\n",
                "[solver]\ntime_advance = \"fractional_step\"\n",
            ),
            "solver.time_advance",
        ),
        (
            "the kept interface flux",
            change(&base, NO_KEY, &format!("{NO_KEY}\nkeep_interface_flux = true")),
            "keep_interface_flux",
        ),
        (
            "the carried interface defect",
            change(&base, NO_KEY, &format!("{NO_KEY}\ncarry_interface_defect = true")),
            "carry_interface_defect",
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

/// The static check at the key.
fn at_key(text: &str) -> Vec<String> {
    let d = rcfd_api::dynmesh::check(&settings(text));
    d.into_iter().filter(|d| d.path == KEY).map(|d| d.message).collect()
}

#[test]
fn r1_what_the_key_cannot_hold_with_is_refused_at_the_key() {
    let mut ok = true;
    for (name, plain, says) in refused() {
        let t = with_key(&plain, true);
        let found = at_key(&t);
        let fails = build(&t).err().unwrap_or_default();
        let hit = found.len() == 1 && found[0].contains(says) && !fails.is_empty();
        let control =
            at_key(&plain).is_empty() && !build(&plain).err().unwrap_or_default().iter().any(|d| d.path == KEY);
        println!("R1 {name}: {found:?}; without the key none: {control}");
        ok &= hit && control;
    }
    assert!(ok);
}

#[test]
fn r2_the_two_setters_refuse_a_run_with_the_key() {
    type Setter = fn(&mut Simulation, bool) -> Result<(), String>;
    let setters: [(&str, Setter); 2] = [
        ("carry", Simulation::set_sliding_carry_interface_defect),
        ("keep", Simulation::set_sliding_keep_interface_flux),
    ];
    let plain = text(SECTOR, TURNING, "");
    for (name, set) in setters {
        let mut asked = build(&with_key(&plain, true)).unwrap();
        let e = set(&mut asked, true).unwrap_err();
        println!("R2 {name}: {e}");
        assert!(e.contains("sector_as_annulus"), "R2 {name}");
        set(&mut asked, false).unwrap();
        let mut other = build(&with_key(&plain, true)).unwrap();
        for _ in 0..3 {
            step(&mut asked);
            step(&mut other);
        }
        assert!(differ(&asked, &other).is_empty(), "R2 {name}: the run changed");
        set(&mut build(&plain).unwrap(), true).unwrap();
    }
}

#[test]
fn r3_the_registry_fires_where_the_check_refuses() {
    let reg = FeatureRegistry::builtin();
    let f = reg.feature("sliding").unwrap();
    let id = Some("sl_sector_as_annulus");
    let c = f.conflicts.iter().find(|c| c.id.as_deref() == id).unwrap();
    let mut texts: Vec<(String, String, bool)> = Vec::new();
    for (n, t) in accepted() {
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
            "R3 {name}: registry {fires}, check {says} -> {}",
            if hit { "met" } else { "MISSED" }
        );
        ok &= hit;
    }
    assert!(ok);
}

#[test]
fn b1_the_key_at_its_default_is_the_case_without_it() {
    let plain = text(SECTOR, TURNING, "");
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
    assert!(!a.0.contains("sector_as_annulus") && !a.1.contains("sector_as_annulus"));
    assert!(c.0.contains("sector_as_annulus = true") && c.1.contains("\"sector_as_annulus\":true"));
    assert_eq!(written(&c.0), c);
    let (mut x, mut y) = (build(&plain).unwrap(), build(&off).unwrap());
    for _ in 0..3 {
        step(&mut x);
        step(&mut y);
    }
    assert!(differ(&x, &y).is_empty());
}

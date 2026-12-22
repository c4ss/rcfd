//! F-1259 (ADR 1309): `[dynamic_mesh]` with `turbulence.model = "k_omega_sst"` in the case file. P1 (the bits of the library run
//! of `Simulation::set_dynamic_mesh_of`), P2 (which are not those of the mesh at rest), P3 and P4 (what stays refused, at its key),
//! P5 (the registry conditions fire where the check refuses), P7 (a channel that translates is the channel at rest). Limits as
//! registered in ADR 1309 before this code ran. The channel is that of `sst_dynamic_mesh_f1048.rs` (ADR 1295 A).

use rcfd_api::case::{Case, Diagnostic};
use rcfd_api::features::{eval, FeatureRegistry};
use rcfd_api::sim::Simulation;
use rcfd_core::settings::SettingsTree;
use std::path::PathBuf;

const BASE: &str = r#"[mesh]
generator = "box_2d"
nx = 40
ny = 16
lx = 4.0
ly = 1.0
[physics]
nu = 1e-4
rho = 1.0
[initial]
velocity = [@IN@, 0.0, 0.0]
[boundaries.xmin]
velocity = "fixed"
velocity_value = [@IN@, 0.0, 0.0]
turbulence = "inlet"
turbulence_spec = "values"
k_value = 0.005
omega_value = 5.0
[boundaries.xmax]
velocity = "zero_gradient"
pressure = "fixed"
pressure_value = 0.0
[boundaries.ymin]
velocity = "fixed"
velocity_value = [@WALL@, 0.0, 0.0]
turbulence = "wall"
[boundaries.ymax]
velocity = "fixed"
velocity_value = [@WALL@, 0.0, 0.0]
turbulence = "wall"
[solver]
@ALG@
convection = "linear_upwind"
non_orthogonal_correctors = 3
momentum_rel_tol = 1e-13
pressure_rel_tol = 1e-13
pressure_abs_tol = 1e-16
momentum_max_iter = 5000
pressure_max_iter = 5000
dt = 0.02
end_time = 1000.0
"#;

const PISO: &str = "algorithm = \"piso\"";
const PIMPLE_1: &str = "algorithm = \"pimple\"\nn_outer = 1";
const PIMPLE_2: &str = "algorithm = \"pimple\"\nn_outer = 2";
const V: f64 = -0.6;

/// The channel whose walls move at `v` along x, the inlet flow at `1 + v`.
fn channel(v: f64, alg: &str) -> String {
    BASE.replace("@IN@", &format!("{:?}", 1.0 + v))
        .replace("@WALL@", &format!("{v:?}"))
        .replace("@ALG@", alg)
}

fn sst(text: &str, wall: &str) -> String {
    format!("{text}[turbulence]\nmodel = \"k_omega_sst\"\nk_initial = 0.005\nomega_initial = 5.0\nwall_omega = \"{wall}\"\n")
}

/// The case without the turbulence settings of its patches, which a laminar case may not have (ADR 1295 amendment 1).
fn laminar(text: &str) -> String {
    let turbulent = |l: &&str| l.starts_with("turbulence") || l.starts_with("k_value") || l.starts_with("omega_value");
    text.lines()
        .filter(|l| !turbulent(l))
        .map(|l| format!("{l}\n"))
        .collect()
}

/// The whole mesh translates with the walls.
fn translating() -> String {
    format!(
        "[dynamic_mesh]\nenabled = true\nmoving_patches = [\"ymin\", \"ymax\"]\ndeformation = \"rigid\"\ndisplacement_expression_x = \"{V:?} [m/s] * t\"\n"
    )
}

/// The lower wall moves up by `0.15 (1 - cos(pi t))`.
fn squeezed() -> String {
    String::from(
        "[dynamic_mesh]\nenabled = true\nmoving_patches = [\"ymin\"]\nfixed_patches = [\"ymax\"]\ndeformation = \"smoothing\"\ndisplacement_expression_y = \"0.15 [m] * (1 - cos(3.141592653589793 [1/s] * t))\"\n"
    )
}

fn case(t: &str) -> Case {
    Case::parse_toml(t).unwrap_or_else(|e| panic!("{e:?}\n{t}"))
}

fn sim(t: &str) -> Simulation {
    let mut s = Simulation::new(&case(t)).unwrap_or_else(|e| panic!("{e:?}\n{t}"));
    let sst = t.contains("k_omega_sst");
    if let Some(m) = s.turbulence_model_mut().filter(|_| sst) {
        m.set_option("linear_tolerance", "1e-14").unwrap();
    }
    s
}

fn step(s: &mut Simulation) {
    s.step();
    assert!(s.failure().is_none(), "{:?}", s.failure());
}

/// The lower wall turns about its middle by a named motion at a small constant speed.
const TILTED: &str = "[dynamic_mesh]\nenabled = true\nmoving_patches = [\"ymin\"]\nfixed_patches = [\"ymax\"]\ndeformation = \"smoothing\"\nregion_motion = \"tilt\"\n";
const TILT: &str =
    "[motions.tilt]\nkind = \"prescribed\"\naxis = [0.0, 0.0, 1.0]\norigin = [2.0, 0.0, 0.0]\nangular_velocity = 0.2\n";

fn bits(s: &mut Simulation) -> Vec<(&'static str, Vec<u64>)> {
    let to = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<u64>>();
    let flat = |v: &[[f64; 3]]| v.iter().flatten().map(|x| x.to_bits()).collect::<Vec<u64>>();
    let mut out: Vec<(&'static str, Vec<u64>)> = ["k", "omega", "nut"]
        .iter()
        .map(|q| (*q, to(&s.field(q).unwrap())))
        .collect();
    out.push(("wall distance", to(s.turbulence_model_mut().unwrap().wall_distance())));
    let f = s.pimple_solver().unwrap();
    out.push(("velocity", flat(&f.u.values)));
    out.push(("pressure", to(&f.p.values)));
    out.push(("flux", to(&f.phi)));
    out.push(("points", flat(f.geom.mesh.points())));
    out.push(("face viscosity", to(f.nu_face.as_deref().unwrap())));
    out
}

fn differ(a: &mut Simulation, b: &mut Simulation) -> Vec<&'static str> {
    let (a, b) = (bits(a), bits(b));
    a.iter().zip(&b).filter(|(x, y)| x != y).map(|(x, _)| x.0).collect()
}

/// The accepted cases: name, inlet offset, algorithm of the case, the same as pimple, the motion's own table, the mesh table.
fn accepted() -> [(&'static str, f64, &'static str, &'static str, &'static str, String); 5] {
    [
        ("rigid, piso", V, PISO, PIMPLE_1, "", translating()),
        ("rigid, pimple", V, PIMPLE_2, PIMPLE_2, "", translating()),
        ("smoothing, piso", 0.0, PISO, PIMPLE_1, "", squeezed()),
        ("smoothing, pimple", 0.0, PIMPLE_2, PIMPLE_2, "", squeezed()),
        (
            "a prescribed region motion, pimple",
            0.0,
            PIMPLE_2,
            PIMPLE_2,
            TILT,
            TILTED.to_string(),
        ),
    ]
}

#[test]
fn p1_p2_the_case_file_is_the_library_run() {
    for (name, v, alg, own, motion, table) in accepted() {
        let mut key = sim(&format!("{}{motion}{table}", sst(&channel(v, alg), "automatic")));
        let still = format!("{}{motion}", sst(&channel(v, own), "automatic"));
        let mut library = sim(&still);
        let moving = format!("{}{motion}{table}", laminar(&channel(v, alg)));
        library.set_dynamic_mesh_of(&case(&moving)).unwrap();
        let mut rest = sim(&still);
        for n in 0..10 {
            [&mut key, &mut library, &mut rest].into_iter().for_each(step);
            let d = differ(&mut key, &mut library);
            assert!(d.is_empty(), "P1 {name}, step {n}: {d:?} differ");
        }
        let d = differ(&mut key, &mut rest);
        println!("P1 {name}: 10 steps, equal bits; P2: {d:?} differ from the mesh at rest");
        assert!(["velocity", "omega"].iter().all(|x| d.contains(x)), "P2 {name}");
    }
}

/// NaN counts as infinite.
fn largest(a: impl Iterator<Item = f64>) -> f64 {
    a.fold(0.0, |m, x| if x.is_nan() { f64::INFINITY } else { m.max(x.abs()) })
}

#[test]
fn p7_a_channel_that_translates_is_the_channel_at_rest() {
    let mut ok = true;
    for (alg, own) in [(PISO, PIMPLE_1), (PIMPLE_2, PIMPLE_2)] {
        let mut s = sim(&format!("{}{}", sst(&channel(V, alg), "automatic"), translating()));
        let mut rest = sim(&sst(&channel(0.0, own), "automatic"));
        for _ in 0..20 {
            step(&mut s);
            step(&mut rest);
        }
        let (a, b) = (s.pimple_solver().unwrap(), rest.pimple_solver().unwrap());
        let moved = a.geom.mesh.points()[0][0] - b.geom.mesh.points()[0][0];
        assert!((moved - V * 0.4).abs() < 1e-12, "the mesh moved by {moved}");
        let speed = largest(b.u.values.iter().flatten().copied());
        let pairs = a.u.values.iter().zip(&b.u.values);
        let u = largest(pairs.flat_map(|(x, y)| [x[0] - V - y[0], x[1] - y[1], x[2] - y[2]])) / speed;
        let mut all = vec![("velocity", u)];
        let mut of = |name, x: &[f64], y: &[f64]| {
            let e = largest(x.iter().zip(y).map(|(x, y)| x - y)) / largest(y.iter().copied());
            all.push((name, e));
        };
        of("pressure", &a.p.values, &b.p.values);
        for q in ["k", "omega", "nut"] {
            of(q, &s.field(q).unwrap(), &rest.field(q).unwrap());
        }
        let hit = largest(all.iter().map(|x| x.1)) <= 1e-9;
        let text: Vec<String> = all.iter().map(|(n, e)| format!("{n} {e:.1e}")).collect();
        println!(
            "P7 {alg:?}: {} (1e-9) -> {}",
            text.join(", "),
            if hit { "met" } else { "MISSED" }
        );
        ok &= hit;
    }
    assert!(ok);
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

const ENABLED: &str = "dynamic_mesh.enabled";
const MODEL: &str = "turbulence.model";

/// The refused cases: check, name, text, path and words of the refusal.
fn refused() -> Vec<(&'static str, &'static str, String, &'static str, &'static str)> {
    let words = "together with a turbulence model";
    let plain = channel(0.0, PIMPLE_2);
    let run = sst(&plain, "automatic");
    let table = |more: &str| format!("{run}[dynamic_mesh]\nenabled = true\nmoving_patches = [\"ymin\"]\n{more}");
    let six = table("motion = \"six_dof\"\n[dynamic_mesh.six_dof]\nmass = 1.0\ninertia = [1.0, 1.0, 1.0]\n");
    let solved = table("region_motion = \"flap\"\n[motions.flap]\nkind = \"solved\"\naxis = [0.0, 0.0, 1.0]\norigin = [0.5, 0.1, 0.0]\ninertia = 0.5\n");
    let mut out = vec![
        ("P3", "a six-DOF body", six, ENABLED, words),
        ("P3", "a solved region motion", solved, ENABLED, words),
        ("P3", "layering", table("deformation = \"layering\"\n"), ENABLED, words),
    ];
    for (name, model) in [
        ("k-epsilon", "k_epsilon"),
        ("Spalart-Allmaras", "spalart_allmaras"),
        ("WALE", "wale"),
        ("mixing length", "mixing_length"),
    ] {
        let t = format!("{plain}[turbulence]\nmodel = \"{model}\"\n{}", squeezed());
        out.push(("P3", name, t, ENABLED, words));
    }
    let bdf2 = run.replace("dt = 0.02", "dt = 0.02\ntime_scheme = \"bdf2\"") + &squeezed();
    out.push(("P4", "bdf2", bdf2, ENABLED, "solver.time_scheme other than euler"));
    let piso = sst(&channel(0.0, PISO), "automatic");
    out.push((
        "P4",
        "piso without a dynamic mesh",
        piso,
        MODEL,
        "not with solver.algorithm = \"piso\"",
    ));
    out
}

#[test]
fn p3_p4_everything_else_stays_refused() {
    let mut ok = true;
    for (id, name, t, path, words) in refused() {
        let d: Vec<Diagnostic> = Case::parse_toml(&t).err().unwrap_or_default();
        let hit = d.iter().any(|d| d.path == path && d.message.contains(words));
        println!("{id} {name}: {d:?} -> {}", if hit { "met" } else { "MISSED" });
        ok &= hit;
    }
    assert!(ok);
}

#[test]
fn p5_the_registry_fires_where_the_check_refuses() {
    let reg = FeatureRegistry::builtin();
    let mut texts: Vec<(&str, String)> = accepted()
        .into_iter()
        .map(|(n, v, alg, _, motion, table)| (n, format!("{}{motion}{table}", sst(&channel(v, alg), "automatic"))))
        .collect();
    texts.extend(refused().into_iter().map(|(_, n, t, _, _)| (n, t)));
    let mut ok = true;
    for (i, (name, t)) in texts.iter().enumerate() {
        let c = settings(t);
        let s = c.tree.to_json();
        let fires = |feature: &str, id: &str| {
            let f = reg.feature(feature).unwrap();
            let find = |l: &[rcfd_api::features::Condition], on: bool| {
                l.iter()
                    .find(|c| c.id.as_deref() == Some(id))
                    .is_some_and(|c| eval(&c.when, &s, None) == Some(on))
            };
            FeatureRegistry::is_on(f, &s) && (find(&f.requires, false) || find(&f.conflicts, true))
        };
        let says =
            |d: Vec<Diagnostic>, path: &str, words: &str| d.iter().any(|d| d.path == path && d.message.contains(words));
        let mesh = says(
            rcfd_api::dynmesh::check(&c),
            ENABLED,
            "together with a turbulence model",
        );
        let model = says(rcfd_api::turb::check(&c), MODEL, "ADR 0199");
        let (a, b) = (fires("dynamic_mesh", "dm_turbulence"), fires("turbulence", "tu_sst"));
        let hit = a == mesh && b == model && (i >= 5 || !(mesh || model));
        println!(
            "P5 {name}: dm_turbulence registry {a}, check {mesh}; tu_sst registry {b}, check {model} -> {}",
            if hit { "met" } else { "MISSED" }
        );
        ok &= hit;
    }
    assert!(ok);
}

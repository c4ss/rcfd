//! F-1291 (ADR 1354): k-omega SST with a six-DOF body or a solved motion from the case file. S1 (the bits of the library run of
//! `Simulation::set_dynamic_mesh_of`), S2 (which are not those of the mesh at rest), S3 and SN (the load that moves the wall is
//! the moment report, not the molecular one), S4 (what stays refused, at its key), S5 (the registry conditions fire where the
//! check refuses). Limits as registered in ADR 1354 before this code; the ring and the channel are those of ADR 1351.

use rcfd_api::case::{Case, Diagnostic};
use rcfd_api::features::{eval, Condition, FeatureRegistry};
use rcfd_api::sim::Simulation;
use rcfd_core::settings::SettingsTree;
use std::path::PathBuf;

const STEPS: usize = 6;

/// The inner wall of the ring `1 <= r <= 2` moves.
const RING: &str = r#"[mesh]
generator = "cylinder_ogrid"
nx = 48
ny = 12
r_in = 1.0
r_out = 2.0
depth = 0.1
[physics]
nu = 1e-4
rho = 1.0
[boundaries.cylinder]
velocity = "fixed"
turbulence = "wall"
[boundaries.farfield]
velocity = "fixed"
turbulence = "wall"
[reports.torque]
type = "moment"
patch = "cylinder"
direction = [0.0, 0.0, 1.0]
[reports.torque_molecular]
type = "moment"
patch = "cylinder"
direction = [0.0, 0.0, 1.0]
component = "total_molecular"
"#;

/// The channel of ADR 1295 A.
const CHANNEL: &str = r#"[mesh]
generator = "box_2d"
nx = 40
ny = 16
lx = 4.0
ly = 1.0
[physics]
nu = 1e-4
rho = 1.0
[initial]
velocity = [1.0, 0.0, 0.0]
[boundaries.xmin]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]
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
turbulence = "wall"
[boundaries.ymax]
velocity = "fixed"
turbulence = "wall"
"#;

const SOLVER: &str = r#"convection = "linear_upwind"
non_orthogonal_correctors = 3
momentum_rel_tol = 1e-13
pressure_rel_tol = 1e-13
pressure_abs_tol = 1e-16
momentum_max_iter = 5000
pressure_max_iter = 5000
end_time = 1000.0
"#;

const SST: &str =
    "[turbulence]\nmodel = \"k_omega_sst\"\nk_initial = 0.005\nomega_initial = 5.0\nwall_omega = \"automatic\"\n";

const PISO: &str = "algorithm = \"piso\"\n";
const PIMPLE_1: &str = "algorithm = \"pimple\"\nn_outer = 1\n";
const PIMPLE_2: &str = "algorithm = \"pimple\"\nn_outer = 2\n";

const RING_DT: f64 = 0.005;
const INERTIA: f64 = 0.01;

/// The flow on `mesh`; `more` are lines of `[solver]`.
fn flow(mesh: &str, alg: &str, dt: f64, more: &str) -> String {
    format!("{mesh}[solver]\n{alg}{SOLVER}dt = {dt:?}\n{more}")
}

/// The case without the turbulence settings of its patches, which a laminar case may not have.
fn laminar(text: &str) -> String {
    let turbulent = |l: &&str| l.starts_with("turbulence") || l.starts_with("k_value") || l.starts_with("omega_value");
    let lines = text.lines().filter(|l| !turbulent(l));
    lines.map(|l| format!("{l}\n")).collect()
}

fn case(text: &str) -> Case {
    Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}\n{text}"))
}

fn sim(text: &str) -> Simulation {
    let mut s = Simulation::new(&case(text)).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    let model = s.turbulence_model_mut().unwrap();
    model.set_option("linear_tolerance", "1e-14").unwrap();
    s
}

fn step(s: &mut Simulation) {
    s.step();
    assert!(s.failure().is_none(), "{:?}", s.failure());
}

fn met(id: &str, ok: bool, what: String) -> bool {
    println!("{id}: {what} -> {}", if ok { "met" } else { "MISSED" });
    ok
}

/// One accepted case.
struct Accepted {
    name: &'static str,
    mesh: &'static str,
    /// The algorithm of the case, and the same as `pimple`.
    alg: &'static str,
    own: &'static str,
    dt: f64,
    /// More lines of `[solver]`.
    solver: &'static str,
    /// The tables `[motions]`, and `[dynamic_mesh]`.
    motion: String,
    table: String,
}

impl Accepted {
    /// The case file with the turbulence model and the moving mesh.
    fn text(&self) -> String {
        format!("{}{}", self.still(self.alg), self.table)
    }

    /// The case of the mesh at rest.
    fn still(&self, alg: &str) -> String {
        format!("{}{SST}{}", flow(self.mesh, alg, self.dt, self.solver), self.motion)
    }

    /// The run of the library call.
    fn library(&self) -> Simulation {
        let mut s = sim(&self.still(self.own));
        let own = laminar(&flow(self.mesh, self.alg, self.dt, self.solver));
        let moving = format!("{own}{}{}", self.motion, self.table);
        s.set_dynamic_mesh_of(&case(&moving))
            .unwrap_or_else(|e| panic!("{e:?}\n{moving}"));
        s
    }
}

/// The coupling table `name` with the strong coupling.
fn strong(name: &str, more: &str) -> String {
    format!("[dynamic_mesh.{name}]\nscheme = \"strong\"\ntolerance = 1e-10\nmax_iterations = 40\n{more}")
}

const RING_MESH: &str = "[dynamic_mesh]\nenabled = true\nmoving_patches = [\"cylinder\"]\nfixed_patches = [\"farfield\"]\ndeformation = \"smoothing\"\n";

fn ring_body(coupling: &str) -> String {
    format!("{RING_MESH}motion = \"six_dof\"\n[dynamic_mesh.six_dof]\nmass = 1.0\ninertia = [{INERTIA:?}, {INERTIA:?}, {INERTIA:?}]\ntranslation_locked = [true, true, true]\nrotation = \"free\"\nangular_velocity = [0.0, 0.0, 1.0]\n{coupling}")
}

fn ring_rotor(coupling: &str) -> String {
    format!("{RING_MESH}region_motion = \"rotor\"\n{coupling}")
}

fn rotor() -> String {
    format!("[motions.rotor]\nkind = \"solved\"\naxis = [0.0, 0.0, 1.0]\ninertia = {INERTIA:?}\n[motions.rotor.initial]\nangular_velocity = 1.0\n")
}

fn ring(name: &'static str, solver: &'static str, motion: String, table: String) -> Accepted {
    Accepted {
        name,
        mesh: RING,
        alg: PIMPLE_2,
        own: PIMPLE_2,
        dt: RING_DT,
        solver,
        motion,
        table,
    }
}

fn accepted() -> Vec<Accepted> {
    let scale = "force_scale = 1.0\n";
    let carried = "[dynamic_mesh]\nenabled = true\nmoving_patches = [\"ymin\", \"ymax\"]\ndeformation = \"rigid\"\nmotion = \"six_dof\"\n[dynamic_mesh.six_dof]\nmass = 0.01\ninertia = [1.0, 1.0, 1.0]\ntranslation_locked = [false, true, true]\n";
    let wall = "[motions.wall]\nkind = \"solved\"\ndofs = [\"translation\"]\naxis = [0.6, 0.8, 0.0]\ninertia = 20.0\n[motions.wall.initial]\nvelocity = 0.1\n";
    let pushed = "[dynamic_mesh]\nenabled = true\nmoving_patches = [\"ymin\"]\nfixed_patches = [\"ymax\"]\ndeformation = \"smoothing\"\nregion_motion = \"wall\"\n";
    vec![
        ring("a body that turns, explicit", "", String::new(), ring_body("")),
        ring(
            "a body that turns, strong",
            "",
            String::new(),
            ring_body(&strong("six_dof.coupling", scale)),
        ),
        ring(
            "a body that turns, wall_velocity",
            "wall_loads.stress = \"wall_velocity\"\n",
            String::new(),
            ring_body(""),
        ),
        ring("a solved rotation, explicit", "", rotor(), ring_rotor("")),
        ring(
            "a solved rotation, strong",
            "",
            rotor(),
            ring_rotor(&strong("region_coupling", scale)),
        ),
        Accepted {
            name: "a body that carries the channel, rigid, piso",
            mesh: CHANNEL,
            alg: PISO,
            own: PIMPLE_1,
            dt: 0.02,
            solver: "",
            motion: String::new(),
            table: carried.into(),
        },
        Accepted {
            name: "a solved translation of a wall, strong",
            mesh: CHANNEL,
            alg: PIMPLE_2,
            own: PIMPLE_2,
            dt: 0.02,
            solver: "",
            motion: wall.into(),
            table: format!("{pushed}{}", strong("region_coupling", "added_mass = 1.4\n")),
        },
    ]
}

fn bits(s: &mut Simulation) -> Vec<(&'static str, Vec<u64>)> {
    let to = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<u64>>();
    let flat = |v: &[[f64; 3]]| v.iter().flatten().map(|x| x.to_bits()).collect::<Vec<u64>>();
    let mut out: Vec<(&'static str, Vec<u64>)> = ["k", "omega", "nut"]
        .iter()
        .map(|q| (*q, to(&s.field(q).unwrap())))
        .collect();
    out.push(("wall distance", to(s.turbulence_model_mut().unwrap().wall_distance())));
    let body = s.dynamic_body().map(|b| {
        let b = &b.state;
        [&b.x[..], &b.v[..], &b.w[..], &[b.theta, b.theta_dot]].concat()
    });
    out.push(("body", to(&body.unwrap_or_default())));
    let motion = s
        .dynamic_motion()
        .map(|m| vec![m.position, m.rate, m.acceleration, m.fluid_load]);
    out.push(("motion", to(&motion.unwrap_or_default())));
    let iterations = s.coupling_records().iter().map(|r| r.iterations as u64);
    out.push(("iterations", iterations.collect()));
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

#[test]
fn s1_s2_the_case_file_is_the_library_run() {
    let mut ok = true;
    for c in accepted() {
        let mut key = sim(&c.text());
        let mut library = c.library();
        let mut rest = sim(&c.still(c.own));
        assert!(
            key.dynamic_body().is_some() || key.dynamic_motion().is_some(),
            "{}: nothing is solved",
            c.name
        );
        let mut all: Vec<&'static str> = Vec::new();
        for _ in 0..STEPS {
            [&mut key, &mut library, &mut rest].into_iter().for_each(step);
            all.extend(differ(&mut key, &mut library));
        }
        ok &= met("S1", all.is_empty(), format!("{}: {all:?} differ", c.name));
        let d = differ(&mut key, &mut rest);
        let moved = ["velocity", "k"].iter().all(|x| d.contains(x));
        ok &= met("S2", moved, format!("{}: {d:?} differ from the mesh at rest", c.name));
    }
    assert!(ok);
}

fn report(s: &Simulation, name: &str) -> f64 {
    let (_, value) = s.report_values().into_iter().find(|(n, _)| n == name).unwrap();
    value.unwrap_or_else(|e| panic!("{e}")).value
}

#[test]
fn s3_the_load_that_moves_the_wall_is_the_report() {
    let mut ok = true;
    let explicit = ring("a body, explicit", "", String::new(), ring_body(""));
    let coupled = ring(
        "a solved rotation, strong",
        "",
        rotor(),
        ring_rotor(&strong("region_coupling", "force_scale = 1.0\n")),
    );
    for (c, body) in [(explicit, true), (coupled, false)] {
        let mut s = sim(&c.text());
        let reports = |s: &Simulation| (report(s, "torque"), report(s, "torque_molecular"));
        let speed = |s: &Simulation| s.dynamic_body().map_or(0.0, |b| b.state.w[2]);
        let (mut last, mut before) = (speed(&s), None);
        let (mut worst, mut nearest) = (0.0f64, f64::INFINITY);
        for n in 1..=STEPS {
            step(&mut s);
            let after = Some(reports(&s));
            // the body's load from the change of its speed; explicit: the load of the end of the step before
            let (load, of) = if body {
                (INERTIA * (speed(&s) - last) / RING_DT, before)
            } else {
                (s.dynamic_motion().unwrap().fluid_load, after)
            };
            last = speed(&s);
            before = after;
            let Some((all, molecular)) = of else { continue };
            println!(
                "S3 {} {n}: held {load:e}, report {all:e}, molecular {molecular:e}",
                c.name
            );
            let e = (load / all - 1.0).abs();
            worst = if e.is_nan() { f64::INFINITY } else { worst.max(e) };
            nearest = nearest.min((load / molecular - 1.0).abs());
        }
        ok &= met("S3", worst <= 1e-8, format!("{}: {worst:.3e} (1e-8)", c.name));
        let what = format!("{}: at least {nearest:.3e} (1e-2)", c.name);
        ok &= met("SN", nearest >= 1e-2, what);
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
const TURBULENCE: &str =
    "together with a turbulence model, except k_omega_sst with deformation = \"rigid\" or \"smoothing\"";

/// The refused cases: name, text, path and words of the refusal.
fn refused() -> Vec<(String, String, &'static str, &'static str)> {
    let body = "motion = \"six_dof\"\n[dynamic_mesh.six_dof]\nmass = 1.0\ninertia = [1.0, 1.0, 1.0]\n";
    let flap = "region_motion = \"flap\"\n[motions.flap]\nkind = \"solved\"\naxis = [0.0, 0.0, 1.0]\norigin = [0.5, 0.1, 0.0]\ninertia = 0.5\n";
    let table = |on: bool, deformation: &str, more: &str| {
        format!("[dynamic_mesh]\nenabled = {on}\nmoving_patches = [\"ymin\"]\ndeformation = \"{deformation}\"\n{more}")
    };
    let plain = |alg: &str, more: &str| flow(CHANNEL, alg, 0.02, more);
    let mut out = Vec::new();
    for (what, motion) in [("a body", body), ("a solved motion", flap)] {
        let mut row = |name: &str, text: String, path: &'static str, words: &'static str| {
            out.push((format!("{what}, {name}"), text, path, words));
        };
        let rigid = table(true, "rigid", motion);
        for deformation in ["layering", "remeshing"] {
            let t = format!("{}{SST}{}", plain(PIMPLE_2, ""), table(true, deformation, motion));
            row(deformation, t, ENABLED, TURBULENCE);
        }
        for model in ["k_epsilon", "spalart_allmaras", "wale", "mixing_length"] {
            let t = format!("{}[turbulence]\nmodel = \"{model}\"\n{rigid}", plain(PIMPLE_2, ""));
            row(model, t, ENABLED, TURBULENCE);
        }
        let bdf2 = plain(PIMPLE_2, "time_scheme = \"bdf2\"\n");
        row(
            "bdf2",
            format!("{bdf2}{SST}{rigid}"),
            ENABLED,
            "solver.time_scheme other than euler",
        );
        let simple = plain("algorithm = \"simple\"\n", "");
        row(
            "simple",
            format!("{simple}{SST}{rigid}"),
            ENABLED,
            "solver.algorithm other than piso / pimple",
        );
        let off = table(false, "rigid", motion);
        row(
            "piso, switched off",
            format!("{}{SST}{off}", plain(PISO, "")),
            MODEL,
            "not with solver.algorithm = \"piso\"",
        );
    }
    out
}

#[test]
fn s4_everything_else_stays_refused_at_its_key() {
    let mut ok = true;
    for (name, t, path, words) in refused() {
        let d: Vec<Diagnostic> = Case::parse_toml(&t).err().unwrap_or_default();
        let hit = d.iter().any(|d| d.path == path && d.message.contains(words));
        ok &= met("S4", hit, format!("{name}: {d:?}"));
    }
    assert!(ok);
}

#[test]
fn s5_the_registry_fires_where_the_check_refuses() {
    let reg = FeatureRegistry::builtin();
    let mut texts: Vec<(String, String, bool)> = accepted()
        .into_iter()
        .map(|c| (c.name.to_string(), c.text(), true))
        .collect();
    // ADR 1354 D3: refused until now, because the condition cannot follow the name of the motion
    let tilt = "[motions.tilt]\nkind = \"prescribed\"\naxis = [0.0, 0.0, 1.0]\norigin = [2.0, 0.0, 0.0]\nangular_velocity = 0.2\n";
    let mesh = "[dynamic_mesh]\nenabled = true\nmoving_patches = [\"ymin\"]\nfixed_patches = [\"ymax\"]\ndeformation = \"smoothing\"\nregion_motion = \"tilt\"\n";
    let beside = format!("{}{SST}{tilt}{}{mesh}", flow(CHANNEL, PIMPLE_2, 0.02, ""), rotor());
    texts.push(("a prescribed motion beside an unused solved one".into(), beside, true));
    texts.extend(refused().into_iter().map(|(n, t, _, _)| (n, t, false)));
    let mut ok = true;
    for (name, t, runs) in &texts {
        let c = settings(t);
        let s = c.tree.to_json();
        let fires = |feature: &str, id: &str| {
            let f = reg.feature(feature).unwrap();
            let find = |l: &[Condition], on: bool| {
                l.iter()
                    .find(|c| c.id.as_deref() == Some(id))
                    .is_some_and(|c| eval(&c.when, &s, None) == Some(on))
            };
            FeatureRegistry::is_on(f, &s) && (find(&f.requires, false) || find(&f.conflicts, true))
        };
        let says =
            |d: Vec<Diagnostic>, path: &str, words: &str| d.iter().any(|d| d.path == path && d.message.contains(words));
        let mesh = says(rcfd_api::dynmesh::check(&c), ENABLED, TURBULENCE);
        let model = says(rcfd_api::turb::check(&c), MODEL, "ADR 0199");
        let (a, b) = (fires("dynamic_mesh", "dm_turbulence"), fires("turbulence", "tu_sst"));
        let hit = a == mesh && b == model && !(*runs && (mesh || model || Case::parse_toml(t).is_err()));
        ok &= met(
            "S5",
            hit,
            format!("{name}: dm_turbulence registry {a}, check {mesh}; tu_sst registry {b}, check {model}"),
        );
    }
    assert!(ok);
}

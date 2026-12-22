//! F-1048 (ADR 1295): a k-omega SST run whose mesh moves as that of a laminar case (`Simulation::set_dynamic_mesh_of`). Checks
//! AG (a channel that translates with its mesh against the channel at rest), AS (a wall that moves with smoothing), E (the
//! refusals of the call). Limits as registered in ADR 1295 before this code ran; each test prints its numbers and `met` or
//! `MISSED` before its assertion.

use rcfd_api::case::{Case, Diagnostic};
use rcfd_api::sim::Simulation;
use rcfd_turb::wall_distance;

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
fn translating(text: &str) -> String {
    let text = laminar(text);
    format!(
        "{text}[dynamic_mesh]\nenabled = true\nmoving_patches = [\"ymin\", \"ymax\"]\ndeformation = \"rigid\"\ndisplacement_expression_x = \"{V:?} [m/s] * t\"\n"
    )
}

/// The lower wall moves up by `0.15 (1 - cos(pi t))`.
fn squeezed(text: &str) -> String {
    let text = laminar(text);
    format!(
        "{text}[dynamic_mesh]\nenabled = true\nmoving_patches = [\"ymin\"]\nfixed_patches = [\"ymax\"]\ndeformation = \"smoothing\"\ndisplacement_expression_y = \"0.15 [m] * (1 - cos(3.141592653589793 [1/s] * t))\"\n"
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

/// NaN counts as infinite.
fn largest(a: impl Iterator<Item = f64>) -> f64 {
    a.fold(0.0, |m, x| if x.is_nan() { f64::INFINITY } else { m.max(x.abs()) })
}

fn met(id: &str, ok: bool, what: String) -> bool {
    println!("{id}: {what} -> {}", if ok { "met" } else { "MISSED" });
    ok
}

#[test]
fn ag_a_channel_that_translates_is_the_channel_at_rest() {
    let mut ok = true;
    for (alg, own) in [(PISO, PIMPLE_1), (PIMPLE_2, PIMPLE_2)] {
        for wall in ["automatic", "low_re"] {
            let mut s = sim(&sst(&channel(V, own), wall));
            s.set_dynamic_mesh_of(&case(&translating(&channel(V, alg)))).unwrap();
            let mut rest = sim(&sst(&channel(0.0, own), wall));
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
            let e = largest(all.iter().map(|x| x.1));
            let text: Vec<String> = all.iter().map(|(n, e)| format!("{n} {e:.1e}")).collect();
            let alg = alg.replace('\n', " ");
            ok &= met("AG", e <= 1e-9, format!("{alg}, {wall}: {} (1e-9)", text.join(", ")));
        }
    }
    assert!(ok);
}

#[test]
fn as_a_wall_that_moves_with_smoothing() {
    let mut s = sim(&sst(&channel(0.0, PIMPLE_2), "automatic"));
    let first = s.turbulence_model_mut().unwrap().wall_distance().to_vec();
    s.set_dynamic_mesh_of(&case(&squeezed(&channel(0.0, PIMPLE_2))))
        .unwrap();
    let mut sound = true;
    for _ in 0..50 {
        step(&mut s);
        for q in ["k", "omega"] {
            sound &= s.field(q).unwrap().iter().all(|x| *x > 0.0 && x.is_finite());
        }
    }
    let now = s.turbulence_model_mut().unwrap().wall_distance().to_vec();
    let fresh = wall_distance(&s.geom.mesh, &["ymin", "ymax"]).unwrap();
    let stale = largest(now.iter().zip(&fresh).map(|(a, b)| a - b));
    let change = largest(now.iter().zip(&first).map(|(a, b)| a - b));
    let r = s.pimple_solver().unwrap();
    let (g, nu) = (&r.geom, r.nu_face.as_ref().unwrap());
    let faces = g.mesh.patch("ymin").unwrap().faces();
    let shear = |f: usize| nu[f] * r.u.values[g.mesh.owner()[f]][0] / g.dn[f - g.n_internal] * g.mesh.face_area(f);
    let depth = g.mesh.cell_volumes().iter().sum::<f64>() / (4.0 * 0.7);
    println!(
        "FZ: wall force of the moving wall {:.6e} N/m, largest nu_t {:.6e} m2/s (recorded)",
        faces.map(shear).sum::<f64>() / depth,
        largest(s.field("nut").unwrap().iter().copied())
    );
    let mut ok = met("AS", sound, "k and omega positive and finite in 50 steps".into());
    ok &= met(
        "AS",
        stale <= 1e-12 && change >= 0.1,
        format!("wall distance {stale:.2e} m (1e-12), changed by {change:.3} m (at least 0.1)"),
    );
    assert!(ok);
}

#[test]
fn e_refusals_of_the_call() {
    let plain = channel(0.0, PIMPLE_2);
    let moving = squeezed(&plain);
    let run = || sim(&sst(&plain, "automatic"));
    let mut ok = true;
    let mut refused = |what: &str, r: Result<(), Vec<Diagnostic>>, path: &str, part: &str| {
        let d = r.err().unwrap_or_default();
        let hit = d.iter().any(|x| x.path == path && x.message.contains(part));
        ok &= met("E", hit, format!("{what}: {d:?}"));
    };
    let body = "motion = \"six_dof\"\n[dynamic_mesh.six_dof]\nmass = 1.0\ninertia = [1.0, 1.0, 1.0]\n";
    let still = laminar(&plain);
    let rigid = |more: &str| format!("{still}[dynamic_mesh]\nenabled = true\nmoving_patches = [\"ymin\"]\n{more}");
    let six = case(&rigid(body));
    refused(
        "six-DOF",
        run().set_dynamic_mesh_of(&six),
        "dynamic_mesh.enabled",
        "six-degree",
    );
    let solved = "region_motion = \"flap\"\n[motions.flap]\nkind = \"solved\"\naxis = [0.0, 0.0, 1.0]\norigin = [0.5, 0.1, 0.0]\ninertia = 0.5\n";
    let flap = case(&rigid(solved));
    // the settings outside the dynamic mesh must be equal, so both cases name the motion
    let named = format!(
        "{}{}",
        sst(&plain, "automatic"),
        &solved[solved.find("[motions").unwrap()..]
    );
    let mut with_motion = match Case::parse_toml(&named).map(|c| Simulation::new(&c)) {
        Ok(Ok(s)) => s,
        other => panic!("the SST case with a motion: {:?}", other.err()),
    };
    refused(
        "a solved motion",
        with_motion.set_dynamic_mesh_of(&flap),
        "dynamic_mesh.enabled",
        "solved motion",
    );
    // layering needs the extruded box_3d stack
    let stack = |t: &str| {
        t.replace(
            "generator = \"box_2d\"\nnx = 40\nny = 16\nlx = 4.0\nly = 1.0\n",
            "generator = \"box_3d\"\nnx = 6\nny = 3\nnz = 3\nlx = 1.0\nly = 1.0\nlz = 1.0\n[mesh.box_3d]\nsection = \"rectangles\"\n",
        )
        .replace(
            "[boundaries.xmax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\npressure_value = 0.0\n",
            "[boundaries.xmax]\nvelocity = \"fixed\"\n[boundaries.zmin]\nvelocity = \"symmetry\"\n[boundaries.zmax]\nvelocity = \"symmetry\"\n",
        )
        .replace("[1.0, 0.0, 0.0]", "[0.0, 0.0, 0.0]")
        .replace(
            "[boundaries.xmin]\nvelocity = \"fixed\"\nvelocity_value = [0.0, 0.0, 0.0]\n",
            "[boundaries.xmin]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\npressure_value = 0.0\n",
        )
        .replace("turbulence = \"inlet\"", "turbulence = \"zero_gradient\"")
    };
    let layers = format!(
        "{}[dynamic_mesh]\nenabled = true\nmoving_patches = [\"xmax\"]\ndeformation = \"layering\"\ndisplacement_expression_x = \"0.1 [m/s^2] * t^2\"\n",
        laminar(&stack(&plain))
    );
    let mut stacked = sim(&sst(&stack(&plain), "automatic"));
    refused(
        "layering",
        stacked.set_dynamic_mesh_of(&case(&layers)),
        "dynamic_mesh.enabled",
        "layering",
    );
    let keps = format!("{plain}[turbulence]\nmodel = \"k_epsilon\"\nk_initial = 0.005\nepsilon_initial = 0.002\n");
    let keps = keps.replace("omega_value = 5.0", "epsilon_value = 0.002");
    refused(
        "k-epsilon",
        sim(&keps).set_dynamic_mesh_of(&case(&moving)),
        "turbulence.model",
        "k_omega_sst",
    );
    refused(
        "a laminar run",
        sim(&still).set_dynamic_mesh_of(&case(&moving)),
        "turbulence.model",
        "k_omega_sst",
    );
    let nu = case(&moving.replace("nu = 1e-4", "nu = 2e-4"));
    refused(
        "another viscosity",
        run().set_dynamic_mesh_of(&nu),
        "physics.nu",
        "differ",
    );
    let piso = case(&squeezed(&channel(0.0, PISO)));
    refused(
        "piso against two outer iterations",
        run().set_dynamic_mesh_of(&piso),
        "solver.n_outer",
        "n_outer = 1",
    );
    refused(
        "no dynamic mesh",
        run().set_dynamic_mesh_of(&case(&still)),
        "dynamic_mesh.enabled",
        "no dynamic mesh",
    );
    let mut started = run();
    step(&mut started);
    refused(
        "a run that has started",
        started.set_dynamic_mesh_of(&case(&moving)),
        "dynamic_mesh.enabled",
        "started",
    );
    // the case file still refuses the combination
    let table = &moving[moving.find("[dynamic_mesh]").unwrap()..];
    let both = Case::parse_toml(&format!("{}{table}", sst(&plain, "automatic"))).map(|_| ());
    refused("the case file", both, "dynamic_mesh.enabled", "a turbulence model");
    // a refused call leaves the run as it was
    let (mut a, mut b) = (run(), run());
    a.set_dynamic_mesh_of(&nu).unwrap_err();
    (0..3).for_each(|_| {
        step(&mut a);
        step(&mut b);
    });
    let bits = |s: &Simulation| -> Vec<u64> {
        let p = s.pimple_solver().unwrap();
        p.u.values
            .iter()
            .flatten()
            .chain(&p.p.values)
            .map(|x| x.to_bits())
            .collect()
    };
    ok &= met("E", bits(&a) == bits(&b), "the run after a refusal".into());
    assert!(ok);
}

//! F-1206 (ADR 1483): the mixing plane between two rows on the steady compressible solver (`compressible.mixing_plane`).
//! Checks U, N, R and K1 of the registration, with its limits. A limit that is missed stays in an ignored `*_known_miss`.

use rcfd_api::case::Case;
use rcfd_api::features::FeatureRegistry;
use rcfd_api::sim::Simulation;
use rcfd_core::settings::SettingsTree;
use rcfd_core::vec3;
use serde_json::json;

const GAMMA: f64 = 1.4;
/// The uniform stream: density, axial velocity, pressure.
const S: [f64; 3] = [1.2, 120.0, 1e5];

struct Opt {
    /// Velocity across at `zmin`.
    cross: f64,
    /// Density, axial velocity and pressure at the start.
    start: [f64; 3],
    bands: usize,
    nx_right: usize,
    scheme: &'static str,
}

const U: Opt = Opt {
    cross: 0.0,
    start: S,
    bands: 4,
    nx_right: 24,
    scheme: "first_order",
};

fn text(o: &Opt) -> String {
    let [rho, w, p] = S;
    let ([r0, w0, p0], cross) = (o.start, o.cross);
    let (bands, nx_right, scheme) = (o.bands, o.nx_right, o.scheme);
    format!(
        r#"
[mesh]
generator = "annulus_3d_stage"
nx = 24
ny = 4
nz = 4
nx_right = {nx_right}
nz_right = 4
r_in = 0.5
r_out = 1.0
lz = 0.4
[solver]
algorithm = "compressible"
max_iterations = 20000
[compressible]
mode = "steady"
gamma = 1.4
gas_constant = 287.0
flux = "hllc"
rk_order = 2
cfl = 0.8
reconstruction = "{scheme}"
steady_tolerance = 1e-12
mixing_plane = true
[compressible.initial.left]
density = {r0:?}
velocity = [0.0, 0.0, {w0:?}]
pressure = {p0:?}
[boundaries.inner]
compressible_bc = "slip"
[boundaries.outer]
compressible_bc = "slip"
[boundaries.zmin]
compressible_bc = "fixed"
density_value = {rho:?}
velocity_value = [{cross:?}, 0.0, {w:?}]
pressure_value = {p:?}
[boundaries.zmax]
compressible_bc = "pressure_outlet"
pressure_value = {p:?}
[boundaries.plane_out]
[boundaries.plane_in]
[mixing_plane]
enabled = true
upstream_patch = "plane_out"
downstream_patch = "plane_in"
bands = {bands}
relax = 0.5
tolerance = 1e-10
"#
    )
}

fn parse(t: &str) -> Case {
    Case::parse_toml(t).unwrap_or_else(|e| panic!("{e:?}\n{t}"))
}

fn start(o: &Opt) -> Simulation {
    Simulation::new(&parse(&text(o))).unwrap_or_else(|e| panic!("{e:?}"))
}

fn run(o: &Opt) -> Simulation {
    let mut sim = start(o);
    let n = sim.run(20000);
    println!(
        "  {n} steps, converged {}, stop {:?}, res_mixing {:?}",
        sim.is_converged(),
        sim.stop_reason(),
        sim.monitors.last("res_mixing")
    );
    sim
}

/// Largest relative difference of any cell to the uniform stream.
fn off_uniform(sim: &Simulation) -> f64 {
    let mut e = 0.0f64;
    for q in sim.compressible_solver().unwrap().primitives() {
        let du = vec3::norm(vec3::sub(q.u, [0.0, 0.0, S[1]])) / S[1];
        e = e.max((q.rho / S[0] - 1.0).abs()).max((q.p / S[2] - 1.0).abs()).max(du);
    }
    e
}

/// The fluxes of every band through one side: mass, total enthalpy, normal momentum with pressure, angular momentum, radial
/// momentum; and the smallest and largest normal velocity.
fn side(sim: &Simulation, up: bool) -> Vec<([f64; 5], [f64; 2])> {
    let solver = sim.compressible_solver().unwrap();
    let states = solver.plane_face_states().unwrap();
    let (mx, g) = (sim.mixing().unwrap(), &solver.geom);
    let mut out = vec![([0.0; 5], [f64::MAX, f64::MIN]); mx.plane().n_bands()];
    let (faces, sign) = if up {
        (mx.up_faces(), 1.0)
    } else {
        (mx.dn_faces(), -1.0)
    };
    for &f in faces {
        let (s, x) = (
            vec3::scale(g.mesh.face_area_vectors()[f], sign),
            g.mesh.face_centres()[f],
        );
        let q = states[f - g.n_internal].unwrap();
        let m = q.rho * vec3::dot(q.u, s);
        let r = x[0].hypot(x[1]);
        let (flux, un) = &mut out[mx.plane().band_of(x).unwrap()];
        flux[0] += m;
        flux[1] += m * (GAMMA / (GAMMA - 1.0) * q.p / q.rho + 0.5 * vec3::dot(q.u, q.u));
        flux[2] += m * q.u[2] + q.p * s[2];
        flux[3] += m * (x[0] * q.u[1] - x[1] * q.u[0]);
        flux[4] += m * (x[0] * q.u[0] + x[1] * q.u[1]) / r;
        *un = [un[0].min(q.u[2]), un[1].max(q.u[2])];
    }
    out
}

/// The largest difference of the band fluxes of the two sides: mass and total enthalpy (over themselves), and the momenta
/// (the normal one over itself, the others over mass flux times 120, times the outer radius for the angular one).
fn mismatch(sim: &Simulation) -> (f64, f64, [f64; 3]) {
    let (mut mass, mut h0, mut mom) = (0.0f64, 0.0f64, [0.0f64; 3]);
    for ((a, _), (b, _)) in side(sim, true).iter().zip(side(sim, false)) {
        mass = mass.max((a[0] - b[0]).abs() / a[0]);
        h0 = h0.max((a[1] - b[1]).abs() / a[1]);
        for (k, scale) in [a[2], a[0] * S[1], a[0] * S[1]].into_iter().enumerate() {
            mom[k] = mom[k].max((a[k + 2] - b[k + 2]).abs() / scale);
        }
    }
    (mass, h0, mom)
}

#[test]
fn u1_a_uniform_stream_passes_unchanged() {
    for scheme in ["first_order", "tvd_van_leer"] {
        let mut sim = start(&Opt { scheme, ..U });
        for _ in 0..200 {
            sim.step();
        }
        let e = off_uniform(&sim);
        let n = sim.compressible_solver().unwrap().steps;
        println!("U1 {scheme}: {n} steps, largest relative change {e:.3e} (limit 1e-12)");
        assert!(n == 200 && e <= 1e-12, "U1 {scheme}");
    }
}

#[test]
fn u2_u3_the_uniform_stream_is_reached_from_another_start() {
    let sim = run(&Opt {
        start: [1.25, 100.0, 1.02e5],
        ..U
    });
    let e = off_uniform(&sim);
    let (mass, h0, _) = mismatch(&sim);
    println!("U2 off the uniform stream {e:.3e} (limit 1e-8)");
    println!("U3 band fluxes: mass {mass:.3e}, total enthalpy {h0:.3e} (limit 1e-8)");
    assert!(sim.is_converged() && e <= 1e-8, "U2");
    assert!(mass <= 1e-8 && h0 <= 1e-8, "U3");
}

const N: Opt = Opt {
    cross: 30.0,
    bands: 2,
    ..U
};

#[test]
fn n1_n3_n4_a_stream_that_varies_is_conserved_per_band() {
    let sim = run(&N);
    let (mass, h0, mom) = mismatch(&sim);
    let spread = side(&sim, true)
        .iter()
        .map(|(_, u)| (u[1] - u[0]) / S[1])
        .fold(f64::MAX, f64::min);
    println!("N1 band fluxes: mass {mass:.3e}, total enthalpy {h0:.3e} (limit 1e-8)");
    println!("N3 normal, angular, radial momentum {mom:?} (limit 1e-8)");
    println!("N4 spread of the normal velocity upstream {spread:.3e} (limit at least 1e-2)");
    assert!(sim.is_converged() && mass <= 1e-8 && h0 <= 1e-8, "N1");
    assert!(mom.iter().all(|m| *m <= 1e-8), "N3");
    assert!(spread >= 1e-2, "N4");
}

#[test]
fn n2_the_same_with_other_cells_around() {
    let sim = run(&Opt { nx_right: 20, ..N });
    let (mass, h0, _) = mismatch(&sim);
    println!("N2 band fluxes: mass {mass:.3e}, total enthalpy {h0:.3e} (limit 1e-8)");
    assert!(sim.is_converged() && mass <= 1e-8 && h0 <= 1e-8, "N2");
}

#[test]
fn r1_refusals() {
    let base = text(&U);
    let refused = |what: &str, t: String, path: &str| {
        assert_ne!(t, base, "{what}: nothing was replaced");
        let errs = match Case::parse_toml(&t).and_then(|c| Simulation::new(&c)) {
            Ok(_) => Vec::new(),
            Err(e) => e,
        };
        let hit = errs.iter().find(|d| d.path == path);
        println!("R1 {what}: {:?}", hit.map(|d| &d.message));
        assert!(hit.is_some(), "R1 {what}: {errs:?}");
    };
    refused(
        "no key",
        base.replace("\nmixing_plane = true", ""),
        "mixing_plane.enabled",
    );
    refused(
        "transient",
        base.replace("mode = \"steady\"", "mode = \"transient\"")
            .replace("[compressible]", "end_time = 1e-3\n[compressible]"),
        "compressible.mixing_plane",
    );
    for p in ["plane_out", "plane_in"] {
        let at = |line: &str| base.replace(&format!("[boundaries.{p}]\n"), &format!("[boundaries.{p}]\n{line}\n"));
        refused(
            "a condition of its own",
            at("compressible_bc = \"slip\""),
            &format!("boundaries.{p}.compressible_bc"),
        );
        refused(
            "a sponge",
            at("sponge_form = \"plain\""),
            &format!("boundaries.{p}.sponge_form"),
        );
    }
    // 6 sides against 24: the area is 16 % smaller
    refused(
        "areas",
        base.replace("nx_right = 24", "nx_right = 6"),
        "mixing_plane.bands",
    );
    let fast = base.replace("120.0", "400.0");
    let mut sim = Simulation::new(&parse(&fast)).unwrap_or_else(|e| panic!("{e:?}"));
    sim.run(5);
    println!("R1 supersonic: {:?}", sim.stop_reason());
    assert!(!sim.is_converged());
    assert!(
        sim.stop_reason()
            .is_some_and(|r| r.contains("mixing_plane:") && r.contains("subsonic")),
        "R1 supersonic"
    );
}

#[test]
fn r2_the_registry_fires_where_the_check_refuses() {
    let builtin = FeatureRegistry::builtin();
    let mut f = builtin.feature("mixing_plane").expect("mixing_plane").clone();
    f.requires.retain(|c| c.id.is_none());
    f.conflicts.retain(|c| c.id.is_none());
    let reg = FeatureRegistry {
        features: vec![f],
        not_features: Vec::new(),
    };
    let (mut agree, mut fired) = (0, 0);
    for key in [None, Some(false), Some(true)] {
        for algorithm in ["simple", "simplec", "coupled", "piso", "pimple", "compressible"] {
            for mode in ["steady", "transient"] {
                let mut gas = json!({"mode": mode});
                if let Some(k) = key {
                    gas["mixing_plane"] = json!(k);
                }
                let seed =
                    json!({"solver": {"algorithm": algorithm}, "compressible": gas, "mixing_plane": {"enabled": true}});
                let case = Case {
                    tree: SettingsTree::from_json(rcfd_api::schema::case_schema(), &seed).unwrap(),
                    base_dir: ".".into(),
                    sandbox: None,
                };
                let fires = !reg.violations(&case.tree.to_json(), None).is_empty();
                let refuses = rcfd_api::mixing_run::check(&case)
                    .iter()
                    .any(|d| d.path == "mixing_plane.enabled" || d.path == "compressible.mixing_plane");
                agree += usize::from(fires == refuses);
                fired += usize::from(fires);
                if fires != refuses {
                    println!("R2 {algorithm} {mode} {key:?}: registry {fires}, check {refuses}");
                }
            }
        }
    }
    println!("R2: {agree} of 36 agree, the registry fires in {fired}");
    assert_eq!(agree, 36, "R2");
}

#[test]
fn k1_the_key_changes_nothing_elsewhere() {
    let steady = |extra: &str| {
        let plane = "[mixing_plane]\nenabled = true\nupstream_patch = \"plane_out\"\ndownstream_patch = \"plane_in\"\nbands = 4\n";
        let t = format!(
            "[mesh]\ngenerator = \"annulus_3d_stage\"\nnx = 12\nny = 4\nnz = 3\nnz_right = 3\nr_in = 0.5\nr_out = 1.0\nlz = 0.4\n[physics]\nnu = 0.1\n[initial]\nvelocity = [0.0, 0.0, 1.0]\n[boundaries.inner]\nvelocity = \"fixed\"\nvelocity_value = [0.0, 0.0, 1.0]\n[boundaries.outer]\nvelocity = \"fixed\"\nvelocity_value = [0.0, 0.0, 1.0]\n[boundaries.zmin]\nvelocity = \"fixed\"\nvelocity_value = [0.1, 0.0, 1.0]\n[boundaries.zmax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n[boundaries.plane_out]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n[boundaries.plane_in]\nvelocity = \"fixed\"\nvelocity_value = [0.0, 0.0, 1.0]\n[solver]\nalgorithm = \"simplec\"\nmax_iterations = 30\n{plane}{extra}"
        );
        parse(&t)
    };
    let (none, off, on) = (
        steady(""),
        steady("[compressible]\nmixing_plane = false\n"),
        steady("[compressible]\nmixing_plane = true\n"),
    );
    assert_eq!(none.tree.content_hash(), off.tree.content_hash(), "K1 hash");
    assert_eq!(none.to_toml(), off.to_toml(), "K1 text");
    assert_ne!(none.tree.content_hash(), on.tree.content_hash(), "K1 hash with the key");
    let bits = |case: &Case| -> Vec<u64> {
        let mut sim = Simulation::new(case).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(sim.run(30), 30);
        let s = sim.simple_solver().unwrap();
        s.u.values
            .iter()
            .flatten()
            .chain(&s.p.values)
            .map(|x| x.to_bits())
            .collect()
    };
    let (a, b) = (bits(&none), bits(&on));
    println!("K1: {} values after 30 SIMPLEC iterations, equal: {}", a.len(), a == b);
    assert!(a == b, "K1 bits");
}

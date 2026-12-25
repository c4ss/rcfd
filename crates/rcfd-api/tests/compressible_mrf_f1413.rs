//! F-1413 (ADR 1531): an `mrf` zone on the steady compressible solver (`compressible.mrf`). Checks A, P, R, K1 and K2 of the
//! registration, with its limits. A limit that is missed stays in an ignored `*_known_miss`.

use rcfd_api::case::Case;
use rcfd_api::features::FeatureRegistry;
use rcfd_api::sim::Simulation;
use rcfd_core::settings::SettingsTree;
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::compressible::{Prim, RiemannSolver};
use rcfd_fv::compressible_bc::{total_inlet, TotalInlet};
use rcfd_fv::mixing_plane::{GasFace, ReceiverFace};
use rcfd_mesh::{BoundarySpec, Mesh, PatchKind};
use serde_json::json;
use std::collections::BTreeMap;
use std::f64::consts::TAU;

const GAMMA: f64 = 1.4;
/// The uniform stream of set-up A: density, axial velocity, pressure.
const S: [f64; 3] = [1.2, 120.0, 1e5];
/// The total enthalpy that the inlet of set-up P holds.
const H: f64 = 3.5 * 287.0 * 300.0;

const WHOLE: &str = "zone = \"box\"\nbox_min = [-2.0, -2.0, -0.01]\nbox_max = [2.0, 2.0, 0.2]";
const LAYERS: &str = "zone = \"box\"\nbox_min = [-2.0, -2.0, 0.05]\nbox_max = [2.0, 2.0, 0.15]";

/// Set-up A without a zone: the ring and stream U of ADR 1483.
fn plain(scheme: &str) -> String {
    let [rho, w, p] = S;
    format!(
        r#"
[mesh]
generator = "annulus_3d_stage"
nx = 24
ny = 4
nz = 4
nx_right = 24
nz_right = 4
r_in = 0.5
r_out = 1.0
lz = 0.4
[solver]
algorithm = "compressible"
max_iterations = 20000
[boundaries.inner]
compressible_bc = "slip"
[boundaries.outer]
compressible_bc = "slip"
[boundaries.zmin]
compressible_bc = "fixed"
density_value = {rho:?}
velocity_value = [0.0, 0.0, {w:?}]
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
bands = 4
relax = 0.5
tolerance = 1e-10
[compressible.initial.left]
density = {rho:?}
velocity = [0.0, 0.0, {w:?}]
pressure = {p:?}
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
"#
    )
}

/// Set-up A with the zone `cells` at `omega` rad/s.
fn turning(scheme: &str, cells: &str, omega: f64) -> String {
    format!(
        "{}mrf = true\n[sources.rotor]\ntype = \"mrf\"\nangular_velocity = {omega:?}\n{cells}\n",
        plain(scheme)
    )
}

fn parse(t: &str) -> Case {
    Case::parse_toml(t).unwrap_or_else(|e| panic!("{e:?}\n{t}"))
}

fn start(t: &str) -> Simulation {
    Simulation::new(&parse(t)).unwrap_or_else(|e| panic!("{e:?}"))
}

#[test]
fn a1_a_uniform_stream_passes_a_turning_zone_unchanged() {
    for scheme in ["first_order", "tvd_van_leer"] {
        for (name, cells) in [("whole block", WHOLE), ("two layers", LAYERS)] {
            let mut sim = start(&turning(scheme, cells, 300.0));
            for _ in 0..200 {
                sim.step();
            }
            let solver = sim.compressible_solver().unwrap();
            let e = solver.primitives().iter().fold(0.0f64, |e, q| {
                e.max((q.rho / S[0] - 1.0).abs())
                    .max((q.p / S[2] - 1.0).abs())
                    .max(vec3::norm(vec3::sub(q.u, [0.0, 0.0, S[1]])) / S[1])
            });
            println!(
                "A1 {scheme}, {name}: {} steps, largest relative change {e:.3e} (limit 1e-12)",
                solver.steps
            );
            assert!(solver.steps == 200 && e <= 1e-12, "A1 {scheme}, {name}");
        }
    }
}

const OMEGA: f64 = 140.0;
/// Axial cells of the blade row block, its cell length, and the axial points between which a blade stands.
const NZ: usize = 16;
const DZ: f64 = 0.025;
const BLADE: [usize; 2] = [4, 14];

/// The two blocks of set-up P. A blade has two sides: the points strictly between its ends in z exist twice, one for the
/// cells on each side.
fn blade_row() -> Mesh {
    let mut points: Vec<Vec3> = Vec::new();
    let mut cells: Vec<Vec<Vec<usize>>> = Vec::new();
    let mut patches: BTreeMap<&str, Vec<Vec<usize>>> = BTreeMap::new();
    let mut block = |n: [usize; 3], z0: f64, dz: f64, bladed: bool, ends: [&'static str; 2]| {
        let mut ids: BTreeMap<[usize; 4], usize> = BTreeMap::new();
        let on_blade = |i: usize, k: usize| bladed && i % 4 == 0 && k > BLADE[0] && k < BLADE[1];
        for k in 0..n[2] {
            for j in 0..n[1] {
                for i in 0..n[0] {
                    let mut p = |a: usize, b: usize, c: usize| {
                        let (gi, gj, gk) = ((i + a) % n[0], j + b, k + c);
                        // the cell after the plane `gi` takes the second copy
                        let copy = usize::from(on_blade(gi, gk) && a == 0);
                        *ids.entry([gi, gj, gk, copy]).or_insert_with(|| {
                            let (r, t) = (0.5 + 0.5 * gj as f64 / n[1] as f64, TAU * gi as f64 / n[0] as f64);
                            points.push([r * t.cos(), r * t.sin(), z0 + dz * gk as f64]);
                            points.len() - 1
                        })
                    };
                    let faces = vec![
                        vec![p(0, 0, 0), p(0, 1, 0), p(0, 1, 1), p(0, 0, 1)],
                        vec![p(1, 0, 0), p(1, 1, 0), p(1, 1, 1), p(1, 0, 1)],
                        vec![p(0, 0, 0), p(1, 0, 0), p(1, 0, 1), p(0, 0, 1)],
                        vec![p(0, 1, 0), p(1, 1, 0), p(1, 1, 1), p(0, 1, 1)],
                        vec![p(0, 0, 0), p(1, 0, 0), p(1, 1, 0), p(0, 1, 0)],
                        vec![p(0, 0, 1), p(1, 0, 1), p(1, 1, 1), p(0, 1, 1)],
                    ];
                    let wall = |i: usize| bladed && i % 4 == 0 && (BLADE[0]..BLADE[1]).contains(&k);
                    let edge = [
                        (wall(i), "blades"),
                        (wall(i + 1), "blades"),
                        (j == 0, "hub"),
                        (j + 1 == n[1], "casing"),
                        (k == 0, ends[0]),
                        (k + 1 == n[2], ends[1]),
                    ];
                    for (face, (_, name)) in faces.iter().zip(edge).filter(|(_, (on, _))| *on) {
                        patches.entry(name).or_default().push(face.clone());
                    }
                    cells.push(faces);
                }
            }
        }
    };
    block([72, 6, NZ], 0.0, DZ, true, ["zmin", "plane_out"]);
    block([60, 6, 6], 0.4, 0.2 / 6.0, false, ["plane_in", "zmax"]);
    let spec: Vec<BoundarySpec> = patches
        .into_iter()
        .map(|(name, faces)| BoundarySpec {
            name: name.into(),
            kind: PatchKind::Generic,
            faces,
        })
        .collect();
    let mut mesh = Mesh::from_cell_faces(points, &cells, &spec).unwrap();
    mesh.add_cell_zone("rotor", (0..72 * 6 * NZ).collect()).unwrap();
    mesh
}

fn stage(tag: &str) -> String {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("f1413_{tag}_{}", std::process::id()));
    rcfd_io::openfoam::write_dir(&blade_row(), &dir).unwrap();
    let dir = dir.display().to_string().replace('\\', "/");
    format!(
        r#"
[mesh]
source = "file"
file = "{dir}"
[solver]
algorithm = "compressible"
max_iterations = 20000
[boundaries.hub]
compressible_bc = "slip"
[boundaries.casing]
compressible_bc = "slip"
[boundaries.blades]
compressible_bc = "slip"
[boundaries.zmin]
compressible_bc = "total_inlet"
total_pressure_value = 116410.0
temperature_value = 300.0
flow_direction = [0.0, 0.0, 1.0]
[boundaries.zmax]
compressible_bc = "pressure_outlet"
pressure_value = 1e5
[boundaries.plane_out]
[boundaries.plane_in]
[mixing_plane]
enabled = true
upstream_patch = "plane_out"
downstream_patch = "plane_in"
bands = 2
relax = 0.5
tolerance = 1e-10
[compressible.initial.left]
density = 1.2128
velocity = [0.0, 0.0, 160.0]
pressure = 1e5
[compressible]
mode = "steady"
gamma = 1.4
gas_constant = 287.0
flux = "hllc"
rk_order = 2
cfl = 0.8
reconstruction = "first_order"
steady_tolerance = 1e-12
mixing_plane = true
mrf = true
[sources.rotor]
type = "mrf"
zone = "cell_zone"
cell_zone = "rotor"
angular_velocity = {OMEGA:?}
"#
    )
}

/// The fluxes of every band through one side of the plane: mass, total enthalpy, normal momentum with pressure, angular and
/// radial momentum.
fn side(sim: &Simulation, up: bool) -> Vec<[f64; 5]> {
    let mx = sim.mixing().unwrap();
    let mut out = vec![[0.0; 5]; mx.plane().n_bands()];
    for (x, s, q) in plane_faces(sim, up) {
        let m = q.rho * vec3::dot(q.u, s);
        let r = x[0].hypot(x[1]);
        let flux = &mut out[mx.plane().band_of(x).unwrap()];
        flux[0] += m;
        flux[1] += m * (GAMMA / (GAMMA - 1.0) * q.p / q.rho + 0.5 * vec3::dot(q.u, q.u));
        flux[2] += m * q.u[2] + q.p * s[2];
        flux[3] += m * (x[0] * q.u[1] - x[1] * q.u[0]);
        flux[4] += m * (x[0] * q.u[0] + x[1] * q.u[1]) / r;
    }
    out
}

/// Centre, area vector along the flow and state of the faces of one side of the plane.
fn plane_faces(sim: &Simulation, up: bool) -> Vec<(Vec3, Vec3, Prim)> {
    let solver = sim.compressible_solver().unwrap();
    let states = solver.plane_face_states().unwrap();
    let (mx, g) = (sim.mixing().unwrap(), &solver.geom);
    let (faces, sign) = if up {
        (mx.up_faces(), 1.0)
    } else {
        (mx.dn_faces(), -1.0)
    };
    faces
        .iter()
        .map(|&f| {
            let s = vec3::scale(g.mesh.face_area_vectors()[f], sign);
            (g.mesh.face_centres()[f], s, states[f - g.n_internal].unwrap())
        })
        .collect()
}

/// The rothalpy at every axial station of the blade row's block from the inlet to the last one before the plane: the solver's
/// own fluxes of energy less `omega` times that of angular momentum, over that of mass.
fn stations(sim: &Simulation) -> Vec<f64> {
    let solver = sim.compressible_solver().unwrap();
    let (m, gas) = (&solver.geom.mesh, solver.gas);
    let q = solver.primitives();
    let mut sum = [[0.0f64; 3]; NZ];
    let inlet = TotalInlet {
        p0: 116410.0,
        t0: 300.0,
        r_gas: 287.0,
        dir: [0.0, 0.0, 1.0],
    };
    let zmin = m.patch("zmin").unwrap().faces();
    for f in (0..m.n_internal_faces()).chain(zmin) {
        let (s, x) = (m.face_area_vectors()[f], m.face_centres()[f]);
        let a = vec3::norm(s);
        if s[2].abs() < 0.999 * a || x[2] > 0.4 {
            continue;
        }
        let (n, l) = (vec3::scale(s, 1.0 / a), &q[m.owner()[f]]);
        let flux = if f < m.n_internal_faces() {
            RiemannSolver::Hllc.flux(gas, l, &q[m.neighbour()[f]], n)
        } else {
            let b = total_inlet(gas, &inlet, l, n);
            RiemannSolver::Hllc.flux(gas, &b, &b, n)
        };
        let to = &mut sum[(x[2] / DZ).round() as usize];
        let a = a * n[2].signum();
        to[0] += a * flux[0];
        to[1] += a * flux[4];
        to[2] += a * (x[0] * flux[2] - x[1] * flux[1]);
    }
    sum.iter().map(|s| (s[1] - OMEGA * s[2]) / s[0]).collect()
}

/// The mixed-out pressure of every band on the upstream side's own area, times the area that the downstream side has more: the
/// force of the step between the two polygons (ADR 1483 DR4).
fn step(sim: &Simulation) -> Vec<f64> {
    let plane = sim.mixing().unwrap().plane();
    let faces = plane_faces(sim, true);
    let own: Vec<ReceiverFace> = faces.iter().map(|&(x, s, _)| ReceiverFace { s, x }).collect();
    let bands = plane.average_gas(&donors(sim), GAMMA).unwrap();
    let mut out = vec![0.0; bands.len()];
    let mut pressure = vec![0.0; bands.len()];
    for q in plane.pass_gas(&bands, &own, GAMMA).unwrap() {
        pressure[q.band] = q.p;
    }
    for (up, sign) in [(true, -1.0), (false, 1.0)] {
        for (x, s, _) in plane_faces(sim, up) {
            let b = plane.band_of(x).unwrap();
            out[b] += sign * s[2] * pressure[b];
        }
    }
    out
}

/// The faces of the upstream side of the plane as donors.
fn donors(sim: &Simulation) -> Vec<GasFace> {
    let faces = plane_faces(sim, true).into_iter();
    faces
        .map(|(x, s, q)| GasFace {
            s,
            x,
            u: q.u,
            rho: q.rho,
            p: q.p,
        })
        .collect()
}

/// P4 as registered: it leaves out the force of the step between the 72 sides upstream and the 60 downstream (ADR 1531,
/// amendment 1). 4.36e-4 against the limit 1e-8; with that force it is P5.
#[test]
#[ignore = "known miss: P4 of ADR 1531 leaves out the wall between two polygons of unequal area (amendment 1)"]
fn p4_normal_momentum_without_the_step_known_miss() {
    let mut sim = start(&stage("p4"));
    sim.run(20000);
    for (a, b) in side(&sim, true).iter().zip(side(&sim, false)) {
        let e = (a[2] - b[2]).abs() / a[2];
        println!("P4 normal momentum {e:.3e} (limit 1e-8)");
        assert!(e <= 1e-8, "P4");
    }
}

#[test]
fn p_a_blade_row_before_the_plane() {
    let mut sim = start(&stage("p"));
    let n = sim.run(20000);
    println!(
        "P: {n} steps, converged {}, stop {:?}, res_mixing {:?}",
        sim.is_converged(),
        sim.stop_reason(),
        sim.monitors.last("res_mixing")
    );
    let (up, dn) = (side(&sim, true), side(&sim, false));
    let (mut p1, mut p4, mut p3, mut p5) = ([0.0f64; 2], [0.0f64; 3], f64::MAX, 0.0f64);
    for ((a, b), force) in up.iter().zip(&dn).zip(step(&sim)) {
        for k in 0..2 {
            p1[k] = p1[k].max((a[k] - b[k]).abs() / a[k]);
        }
        for (k, scale) in [a[2], a[0] * S[1], a[0] * S[1]].into_iter().enumerate() {
            p4[k] = p4[k].max((a[k + 2] - b[k + 2]).abs() / scale);
        }
        p5 = p5.max((a[2] + force - b[2]).abs() / (a[2] + force));
        p3 = p3.min(a[1] / a[0] / H - 1.0);
        println!(
            "  band: mass {:.6e} kg/s, r u_theta {:.4} m2/s, total enthalpy {:.6e} J/kg",
            a[0],
            a[3] / a[0],
            a[1] / a[0]
        );
    }
    let at: Vec<f64> = stations(&sim).iter().map(|i| i / H - 1.0).collect();
    let bands = sim.mixing().unwrap().plane().average_gas(&donors(&sim), GAMMA).unwrap();
    let band: Vec<f64> = bands.iter().map(|b| b.rothalpy(OMEGA) / H - 1.0).collect();
    let p2 = at.iter().chain(&band).fold(0.0f64, |e, x| e.max(x.abs()));
    println!("P1 mass {:.3e}, total enthalpy {:.3e} (limit 1e-8)", p1[0], p1[1]);
    println!("P2 rothalpy off the inlet's {p2:.3e} (limit 1e-3)");
    println!("  stations {at:?}");
    println!("  bands at the plane {band:?}");
    println!("P3 rise of the total enthalpy {p3:.3e} (limit at least 1e-2)");
    println!("P4 normal, angular, radial momentum {p4:?} (limit 1e-8)");
    assert!(sim.is_converged() && p1.iter().all(|e| *e <= 1e-8), "P1");
    assert!(p2 <= 1e-3, "P2");
    assert!(p3 >= 1e-2, "P3");
    println!("P5 normal momentum with the force of the step {p5:.3e} (limit 1e-8)");
    // the normal part of P4 is the ignored record above
    assert!(p4[1..].iter().all(|e| *e <= 1e-8), "P4");
    assert!(p5 <= 1e-8, "P5");
}

#[test]
fn r1_refusals() {
    let base = turning("first_order", WHOLE, 300.0);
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
    let (typ, zone) = ("sources.rotor.type", "sources.rotor.zone");
    refused("no key", base.replace("\nmrf = true", ""), typ);
    refused("the key false", base.replace("\nmrf = true", "\nmrf = false"), typ);
    refused("a rotating frame", base.replace("\"mrf\"", "\"rotating_frame\""), typ);
    refused(
        "transient",
        base.replace("mode = \"steady\"", "mode = \"transient\"")
            .replace("[solver]", "[solver]\nend_time = 1e-3"),
        "compressible.mrf",
    );
    refused(
        "seams",
        format!("{base}cyclic_seams = true\n"),
        "sources.rotor.cyclic_seams",
    );
    let zmin = |line: &str| base.replace("[boundaries.zmin]\n", &format!("[boundaries.zmin]\n{line}\n"));
    refused(
        "a sponge",
        zmin("sponge_form = \"plain\"\nsponge_thickness = 0.1"),
        "boundaries.zmin.sponge_form",
    );
    let inner = "[boundaries.inner]\ncompressible_bc = \"slip\"";
    refused(
        "a wall on a spring",
        base.replace(
            inner,
            "[boundaries.inner]\ncompressible_bc = \"mass_spring_damper\"\npressure_value = 1e5\nwall_mass = 1.0\nwall_stiffness = 1.0",
        ),
        "boundaries.inner.compressible_bc",
    );
    refused(
        "an interface not of revolution",
        base.replace("box_min = [-2.0,", "box_min = [0.0,"),
        zone,
    );
    refused(
        "open patches not of revolution",
        format!("{base}rotation_axis = [1.0, 0.0, 0.0]\n"),
        zone,
    );
    refused("no cells", base.replace("[2.0, 2.0, 0.2]", "[2.0, 2.0, 0.001]"), zone);
    refused(
        "overlap",
        format!("{base}[sources.second]\ntype = \"mrf\"\nangular_velocity = 1.0\n{LAYERS}\n"),
        "sources.second.zone",
    );
    refused(
        "a register of initial fields",
        base.replace(WHOLE, "zone = \"register\"\nregister = \"fast\"")
            + "[registers.fast]\ntype = \"field\"\nfield = \"uz\"\nabove = 1.0\n",
        "registers.fast.type",
    );
}

#[test]
fn r2_the_registry_fires_where_the_check_refuses() {
    let builtin = FeatureRegistry::builtin();
    let mut f = builtin.feature("mrf").expect("mrf").clone();
    // the condition on the mesh needs one
    f.requires.retain(|c| c.id.as_deref() != Some("mr_revolution"));
    let reg = FeatureRegistry {
        features: vec![f],
        not_features: Vec::new(),
    };
    let sets = [
        (json!({}), json!({})),
        (json!({"transient_coupled": true}), json!({})),
        (json!({"cyclic_seams": true}), json!({})),
        (json!({}), json!({"sponge_form": "plain", "sponge_thickness": 0.1})),
        (json!({}), json!({"compressible_bc": "mass_spring_damper"})),
    ];
    let (mut agree, mut fired) = (0, 0);
    for key in [None, Some(false), Some(true)] {
        for algorithm in ["simple", "simplec", "coupled", "piso", "pimple", "compressible"] {
            for mode in ["steady", "transient"] {
                for (source, patch) in &sets {
                    let mut gas = json!({"mode": mode});
                    if let Some(k) = key {
                        gas["mrf"] = json!(k);
                    }
                    let mut rotor = source.clone();
                    rotor["type"] = json!("mrf");
                    rotor["angular_velocity"] = json!(10.0);
                    let seed = json!({"solver": {"algorithm": algorithm}, "compressible": gas,
                                      "sources": {"rotor": rotor}, "boundaries": {"zmin": patch}});
                    let case = Case {
                        tree: SettingsTree::from_json(rcfd_api::schema::case_schema(), &seed).unwrap(),
                        base_dir: ".".into(),
                        sandbox: None,
                    };
                    let fires = !reg.violations(&case.tree.to_json(), None).is_empty();
                    let refuses = !rcfd_api::sources::check(&case).is_empty();
                    agree += usize::from(fires == refuses);
                    fired += usize::from(fires);
                    if fires != refuses {
                        println!("R2 {algorithm} {mode} {key:?} {source} {patch}: registry {fires}, check {refuses}");
                    }
                }
            }
        }
    }
    println!("R2: {agree} of 180 agree, the registry fires in {fired}");
    assert_eq!(agree, 180, "R2");
}

#[test]
fn k1_the_key_changes_nothing_elsewhere() {
    let steady = |extra: &str| {
        let wall = "velocity = \"fixed\"\nvelocity_value = [0.0, 0.0, 1.0]";
        parse(&format!(
            "[mesh]\ngenerator = \"annulus_3d\"\nnx = 12\nny = 4\nnz = 4\nr_in = 0.5\nr_out = 1.0\nlz = 0.4\n[physics]\nnu = 0.1\n[initial]\nvelocity = [0.0, 0.0, 1.0]\n[boundaries.inner]\n{wall}\n[boundaries.outer]\n{wall}\n[boundaries.zmin]\nvelocity = \"fixed\"\nvelocity_value = [0.1, 0.0, 1.0]\n[boundaries.zmax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n[solver]\nalgorithm = \"simplec\"\nmax_iterations = 30\n[sources.rotor]\ntype = \"mrf\"\nangular_velocity = 2.0\n{extra}"
        ))
    };
    let (none, off, on) = (
        steady(""),
        steady("[compressible]\nmrf = false\n"),
        steady("[compressible]\nmrf = true\n"),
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

#[test]
fn k2_a_zone_at_rest_changes_nothing() {
    // from a start that is not the stream, so that the values move
    let state = |t: String| {
        let mut sim = start(&t.replace("density = 1.2\n", "density = 1.25\n"));
        for _ in 0..50 {
            sim.step();
        }
        sim.compressible_solver().unwrap().u.clone()
    };
    let (none, rest) = (state(plain("tvd_van_leer")), state(turning("tvd_van_leer", WHOLE, 0.0)));
    println!("K2: {} cells after 50 steps, equal: {}", none.len(), none == rest);
    assert!(none.iter().any(|c| c[0] != 1.25) && none == rest, "K2");
}

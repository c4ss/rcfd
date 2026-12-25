//! F-1413 (ADR 1531): the rotating zone of the compressible solver in the library. Checks W, B and X1 of the registration,
//! with its limits. A limit that is missed stays in an ignored `*_known_miss`.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::compressible::{CompBc, CompSettings, CompressibleSolver, Gas, Prim, RiemannSolver, RkScheme};
use rcfd_fv::compressible_bc::MsdWall;
use rcfd_fv::convection::TvdLimiter;
use rcfd_fv::mixing_plane::rothalpy;
use rcfd_fv::rotating_zone::RotatingZone;
use rcfd_fv::sources::MrfZone;
use rcfd_fv::sponge::{Sponge, SpongeForm};
use rcfd_fv::FvGeometry;
use rcfd_mesh::{BoundarySpec, Mesh, PatchKind};
use std::collections::BTreeMap;
use std::sync::Arc;

const GAMMA: f64 = 1.4;
const R: f64 = 287.0;
const CP: f64 = GAMMA * R / (GAMMA - 1.0);
/// The total enthalpy at the axis without swirl that the checks divide by.
const H: f64 = CP * 300.0;

/// Cells `(i, j, k)` around, radial and axial on the points `at(i, j, k)`; closed around if `ring`. `name` gives the patch of
/// a boundary face by its side (0, 1 around; 2, 3 radial; 4, 5 axial) and its cell.
fn grid(
    n: [usize; 3],
    ring: bool,
    at: impl Fn(usize, usize, usize) -> Vec3,
    name: impl Fn(usize, [usize; 3]) -> String,
) -> FvGeometry {
    let ni = if ring { n[0] } else { n[0] + 1 };
    let id = |i: usize, j: usize, k: usize| i % ni + ni * (j + (n[1] + 1) * k);
    let mut points = Vec::new();
    for k in 0..=n[2] {
        for j in 0..=n[1] {
            points.extend((0..ni).map(|i| at(i, j, k)));
        }
    }
    let mut cells = Vec::new();
    let mut patches: BTreeMap<String, Vec<Vec<usize>>> = BTreeMap::new();
    for k in 0..n[2] {
        for j in 0..n[1] {
            for i in 0..n[0] {
                let p = |a: usize, b: usize, c: usize| id(i + a, j + b, k + c);
                let faces = vec![
                    vec![p(0, 0, 0), p(0, 1, 0), p(0, 1, 1), p(0, 0, 1)],
                    vec![p(1, 0, 0), p(1, 1, 0), p(1, 1, 1), p(1, 0, 1)],
                    vec![p(0, 0, 0), p(1, 0, 0), p(1, 0, 1), p(0, 0, 1)],
                    vec![p(0, 1, 0), p(1, 1, 0), p(1, 1, 1), p(0, 1, 1)],
                    vec![p(0, 0, 0), p(1, 0, 0), p(1, 1, 0), p(0, 1, 0)],
                    vec![p(0, 0, 1), p(1, 0, 1), p(1, 1, 1), p(0, 1, 1)],
                ];
                let edge = [
                    !ring && i == 0,
                    !ring && i + 1 == n[0],
                    j == 0,
                    j + 1 == n[1],
                    k == 0,
                    k + 1 == n[2],
                ];
                for side in (0..6).filter(|&s| edge[s]) {
                    patches
                        .entry(name(side, [i, j, k]))
                        .or_default()
                        .push(faces[side].clone());
                }
                cells.push(faces);
            }
        }
    }
    let spec: Vec<BoundarySpec> = patches
        .into_iter()
        .map(|(name, faces)| BoundarySpec {
            name,
            kind: PatchKind::Generic,
            faces,
        })
        .collect();
    FvGeometry::new(Arc::new(Mesh::from_cell_faces(points, &cells, &spec).unwrap())).unwrap()
}

fn polar(r: f64, t: f64, z: f64) -> Vec3 {
    [r * t.cos(), r * t.sin(), z]
}

fn settings(limiter: Option<TvdLimiter>) -> CompSettings {
    CompSettings {
        solver: RiemannSolver::Hllc,
        limiter,
        rk: RkScheme::Rk2,
        cfl: 0.8,
    }
}

/// The whole mesh as one zone about z.
fn zone(geom: &FvGeometry, omega: f64) -> RotatingZone {
    RotatingZone {
        frame: MrfZone {
            origin: [0.0; 3],
            axis: [0.0, 0.0, 1.0],
            omega,
            cyclic_seams: false,
        },
        cells: vec![true; geom.n_cells()],
    }
}

/// Per patch, whether it is one of the walls.
fn walls(geom: &FvGeometry) -> Vec<bool> {
    geom.mesh.patches().iter().map(|p| p.name == "walls").collect()
}

const STREAM: Prim = Prim {
    rho: 1.2,
    u: [0.0, 0.0, 120.0],
    p: 1e5,
};

/// Set-up W: a closed ring whose inner points are moved, so that its inner faces are warped.
fn warped_ring() -> FvGeometry {
    let at = |i: usize, j: usize, k: usize| {
        let inner = (1..4).contains(&j) && (1..4).contains(&k);
        let e = |a: f64| {
            if inner {
                0.1 * (a * (1 + i + 5 * j + 7 * k) as f64).sin()
            } else {
                0.0
            }
        };
        let (dr, dt, dz) = (0.125, std::f64::consts::TAU / 12.0, 0.1);
        polar(
            0.5 + dr * (j as f64 + e(1.3)),
            dt * (i as f64 + e(2.1)),
            dz * (k as f64 + e(3.7)),
        )
    };
    grid([12, 4, 4], true, at, |side, _| {
        ["", "", "walls", "walls", "inlet", "outlet"][side].into()
    })
}

fn ring_solver(geom: &FvGeometry, limiter: Option<TvdLimiter>) -> CompressibleSolver {
    let mut s = CompressibleSolver::new(geom.clone(), Gas { gamma: GAMMA }, settings(limiter), |_| STREAM).unwrap();
    s.set_bc("inlet", CompBc::Fixed(STREAM)).unwrap();
    s.set_bc("outlet", CompBc::PressureOutlet { p: STREAM.p }).unwrap();
    s
}

#[test]
fn w1_w2_a_uniform_stream_stays_on_warped_faces() {
    let geom = warped_ring();
    let z = zone(&geom, 300.0);
    for limiter in [None, Some(TvdLimiter::VanLeer)] {
        let mut s = ring_solver(&geom, limiter);
        s.set_rotating_zones(std::slice::from_ref(&z), &walls(&geom)).unwrap();
        for _ in 0..200 {
            s.step(s.max_dt()).unwrap();
        }
        let e = s.primitives().iter().fold(0.0f64, |e, q| {
            e.max((q.rho / STREAM.rho - 1.0).abs())
                .max((q.p / STREAM.p - 1.0).abs())
                .max(vec3::norm(vec3::sub(q.u, STREAM.u)) / STREAM.u[2])
        });
        println!("W1 {limiter:?}: largest relative change {e:.3e} (limit 1e-12)");
        assert!(e <= 1e-12, "W1 {limiter:?}");
    }
    // W2: the frame flux from the face centres does not close
    let m = &geom.mesh;
    let mut sum = vec![[0.0f64; 2]; m.n_cells()];
    for f in 0..m.n_faces() {
        let (w, s) = (z.frame.frame_velocity(m.face_centres()[f]), m.face_area_vectors()[f]);
        let (q, a) = (vec3::dot(w, s), vec3::norm(w) * vec3::norm(s));
        sum[m.owner()[f]][0] += q;
        sum[m.owner()[f]][1] += a;
        if f < m.n_internal_faces() {
            sum[m.neighbour()[f]][0] -= q;
            sum[m.neighbour()[f]][1] += a;
        }
    }
    let worst = sum.iter().map(|s| s[0].abs() / s[1]).fold(0.0, f64::max);
    println!("W2 frame flux from the face centres: {worst:.3e} of a cell's (limit at least 1e-6)");
    assert!(worst >= 1e-6, "W2");
}

const OMEGA: f64 = 100.0;
const W: f64 = 100.0;

/// The exact flow of set-up B: at rest in the zone but for the axial velocity.
fn exact(x: Vec3) -> Prim {
    let t = 300.0 + OMEGA * OMEGA * (x[0] * x[0] + x[1] * x[1] - 0.25) / (2.0 * CP);
    let p = 1e5 * (t / 300.0).powf(GAMMA / (GAMMA - 1.0));
    Prim {
        rho: p / (R * t),
        u: [-OMEGA * x[1], OMEGA * x[0], W],
        p,
    }
}

/// Set-up B with `n` radial cells: the largest error of the rothalpy over `H`, the mean relative error of the pressure and
/// the spread of the total enthalpy over `H`.
fn turning_duct(n: usize) -> [f64; 3] {
    let at = |i: usize, j: usize, k: usize| {
        polar(
            0.5 + 0.5 * j as f64 / n as f64,
            (30.0 * i as f64 / n as f64 - 15.0).to_radians(),
            0.25 * k as f64 / (n / 2) as f64,
        )
    };
    // a patch per inlet face, as the exact velocity turns with the angle; the exact pressure depends on the layer only
    let geom = grid([n, n, n / 2], false, at, |side, [i, j, _]| match side {
        4 => format!("inlet_{i}_{j}"),
        5 => format!("outlet_{j}"),
        _ => "walls".into(),
    });
    let gas = Gas { gamma: GAMMA };
    let mut s = CompressibleSolver::new(geom.clone(), gas, settings(Some(TvdLimiter::VanLeer)), exact).unwrap();
    for p in geom.mesh.patches().iter().filter(|p| p.name != "walls") {
        let q = exact(geom.mesh.face_centres()[p.faces().start]);
        let bc = if p.name.starts_with("inlet") {
            CompBc::Fixed(q)
        } else {
            CompBc::PressureOutlet { p: q.p }
        };
        s.set_bc(&p.name, bc).unwrap();
    }
    let z = zone(&geom, OMEGA);
    s.set_rotating_zones(std::slice::from_ref(&z), &walls(&geom)).unwrap();
    let (steps, change) = s.run_steady(1e-12, 4000).unwrap();
    let i_exact = H - OMEGA * OMEGA / 8.0 + 0.5 * W * W;
    let (mut e_i, mut e_p, mut vol, mut h) = (0.0f64, 0.0, 0.0, [f64::MAX, f64::MIN]);
    for ((q, &x), &v) in s
        .primitives()
        .iter()
        .zip(geom.mesh.cell_centres())
        .zip(geom.mesh.cell_volumes())
    {
        let i = rothalpy(GAMMA, q.rho, q.p, q.u, z.frame.frame_velocity(x));
        e_i = e_i.max((i - i_exact).abs() / H);
        e_p += v * (q.p / exact(x).p - 1.0).abs();
        vol += v;
        let h0 = rothalpy(GAMMA, q.rho, q.p, q.u, [0.0; 3]);
        h = [h[0].min(h0), h[1].max(h0)];
    }
    let out = [e_i, e_p / vol, (h[1] - h[0]) / H];
    println!(
        "B n = {n}: {steps} steps, last change {change:.1e}; rothalpy {:.3e}, pressure {:.3e}, spread of H {:.3e}",
        out[0], out[1], out[2]
    );
    out
}

#[test]
fn b_rothalpy_is_constant_in_a_turning_duct() {
    let [_, e8, e16] = [4, 8, 16].map(turning_duct);
    let order = (e8[1] / e16[1]).log2();
    println!("B1 {:.3e} (limit 1e-3), B2 {:.3e} (limit 1e-3)", e16[0], e16[1]);
    println!(
        "B3 order {order:.3} (limit at least 0.9), B4 {:.3e} (limit at least 1e-2)",
        e16[2]
    );
    assert!(e16[0] <= 1e-3, "B1");
    assert!(e16[1] <= 1e-3, "B2");
    assert!(order >= 0.9, "B3");
    assert!(e16[2] >= 1e-2, "B4");
}

#[test]
fn x1_what_the_library_refuses() {
    let geom = warped_ring();
    let (z, turn) = (vec![zone(&geom, 300.0)], walls(&geom));
    let sponge = Sponge {
        reference: STREAM,
        rate: vec![1.0; geom.n_cells()],
        form: SpongeForm::Plain,
    };
    let wall = MsdWall {
        p: STREAM.p,
        r: 1.0,
        m: 1.0,
        k: 1.0,
    };
    let refused = |what: &str, r: rcfd_core::Result<()>| {
        println!("X1 {what}: {r:?}");
        assert!(r.is_err(), "X1 {what}");
    };
    // the zone first
    let mut s = ring_solver(&geom, None);
    s.set_rotating_zones(&z, &turn).unwrap();
    refused("then a sponge", s.set_sponge(Some(sponge.clone())));
    refused("then a wall on a spring", s.set_msd_wall("walls", Some(wall)));
    refused(
        "then another condition of a turning wall",
        s.set_bc("walls", CompBc::Extrapolate),
    );
    let u = s.u.clone();
    refused("then step_ale", s.step_ale(geom.clone(), 1e-6));
    refused("then replace_mesh", s.replace_mesh(geom.clone(), u));
    s.set_rotating_zones(&[], &[]).unwrap();
    s.set_sponge(Some(sponge)).unwrap();
    // the zone last
    refused("after a sponge", s.set_rotating_zones(&z, &turn));
    let mut s = ring_solver(&geom, None);
    s.set_msd_wall("walls", Some(wall)).unwrap();
    refused("after a wall on a spring", s.set_rotating_zones(&z, &turn));
    let mut s = ring_solver(&geom, None);
    refused("overlap", s.set_rotating_zones(&[z[0].clone(), z[0].clone()], &turn));
    let half = RotatingZone {
        cells: geom.mesh.cell_centres().iter().map(|c| c[0] > 0.0).collect(),
        ..z[0].clone()
    };
    refused("an interface not of revolution", s.set_rotating_zones(&[half], &turn));
    let mut tilted = z[0].clone();
    tilted.frame.axis = [1.0, 0.0, 0.0];
    refused("open patches not of revolution", s.set_rotating_zones(&[tilted], &turn));
    s.set_rotating_zones(&z, &turn).unwrap();
}

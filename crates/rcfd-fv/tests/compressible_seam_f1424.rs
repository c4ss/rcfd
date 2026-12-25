//! F-1424 (ADR 1540): rotationally periodic patches of the compressible solver in the library. Checks U, S, C and X1 of the
//! registration, with its limits. A limit that is missed stays in an ignored `*_known_miss`.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::compressible::{CompBc, CompSettings, CompressibleSolver, Gas, PlaneFace, Prim, RiemannSolver, RkScheme};
use rcfd_fv::compressible_bc::MsdWall;
use rcfd_fv::convection::TvdLimiter;
use rcfd_fv::mixing_plane::MixingPlane;
use rcfd_fv::rotating_zone::RotatingZone;
use rcfd_fv::sources::MrfZone;
use rcfd_fv::sponge::{Sponge, SpongeForm};
use rcfd_fv::FvGeometry;
use rcfd_mesh::{BoundarySpec, Mesh, PatchKind};
use std::collections::BTreeMap;
use std::f64::consts::TAU;
use std::sync::Arc;

const GAMMA: f64 = 1.4;
const CP: f64 = GAMMA * 287.0 / (GAMMA - 1.0);
const Z: Vec3 = [0.0, 0.0, 1.0];
const VAN_LEER: Option<TvdLimiter> = Some(TvdLimiter::VanLeer);

const STREAM: Prim = Prim {
    rho: 1.2,
    u: [0.0, 0.0, 120.0],
    p: 1e5,
};

fn turn_z(t: f64, v: Vec3) -> Vec3 {
    let (s, c) = t.sin_cos();
    [c * v[0] - s * v[1], s * v[0] + c * v[1], v[2]]
}

/// A passage of `n` cells around, radial and axial, `angle` wide.
#[derive(Clone, Copy)]
struct Passage {
    n: [usize; 3],
    angle: f64,
    /// Size of the shift of the inner points, in cells.
    shift: f64,
}

impl Passage {
    /// The points: radii 0.5 to 1, length 0.4. The shift is the same on both seams.
    fn at(&self, i: usize, j: usize, k: usize) -> Vec3 {
        let n = self.n;
        let inner = (1..n[1]).contains(&j) && (1..n[2]).contains(&k);
        let e = |a: f64| {
            if inner {
                self.shift * (a * (1 + i % n[0] + 5 * j + 7 * k) as f64).sin()
            } else {
                0.0
            }
        };
        let r = 0.5 + 0.5 / n[1] as f64 * (j as f64 + e(1.3));
        let t = self.angle / n[0] as f64 * (i as f64 + e(2.1));
        [r * t.cos(), r * t.sin(), 0.4 / n[2] as f64 * (k as f64 + e(3.7))]
    }

    fn cells(&self) -> usize {
        self.n.iter().product()
    }

    /// The passage alone (`copies` = 0), between the rotationally periodic patches `seam_a` and `seam_b`, or the full circle
    /// of `copies` turned copies of it, joined. Cell `c` of copy `m` has the number `m * cells() + c`.
    fn mesh(&self, copies: usize) -> Mesh {
        let n = self.n;
        let alone = copies == 0;
        let ni = if alone { n[0] + 1 } else { n[0] };
        let mut points = Vec::new();
        for m in 0..copies.max(1) {
            for k in 0..=n[2] {
                for j in 0..=n[1] {
                    points.extend((0..ni).map(|i| turn_z(m as f64 * self.angle, self.at(i, j, k))));
                }
            }
        }
        let id = |m: usize, i: usize, j: usize, k: usize| {
            let (m, i) = if !alone && i == n[0] {
                ((m + 1) % copies, 0)
            } else {
                (m, i)
            };
            i + ni * (j + (n[1] + 1) * (k + (n[2] + 1) * m))
        };
        let mut cells = Vec::new();
        let mut patches: BTreeMap<&str, Vec<Vec<usize>>> = BTreeMap::new();
        for m in 0..copies.max(1) {
            for k in 0..n[2] {
                for j in 0..n[1] {
                    for i in 0..n[0] {
                        let p = |a: usize, b: usize, c: usize| id(m, i + a, j + b, k + c);
                        let faces = vec![
                            vec![p(0, 0, 0), p(0, 1, 0), p(0, 1, 1), p(0, 0, 1)],
                            vec![p(1, 0, 0), p(1, 1, 0), p(1, 1, 1), p(1, 0, 1)],
                            vec![p(0, 0, 0), p(1, 0, 0), p(1, 0, 1), p(0, 0, 1)],
                            vec![p(0, 1, 0), p(1, 1, 0), p(1, 1, 1), p(0, 1, 1)],
                            vec![p(0, 0, 0), p(1, 0, 0), p(1, 1, 0), p(0, 1, 0)],
                            vec![p(0, 0, 1), p(1, 0, 1), p(1, 1, 1), p(0, 1, 1)],
                        ];
                        let edge = [
                            (alone && i == 0, "seam_a"),
                            (alone && i + 1 == n[0], "seam_b"),
                            (j == 0, "inner"),
                            (j + 1 == n[1], "outer"),
                            (k == 0, "inlet"),
                            (k + 1 == n[2], "outlet"),
                        ];
                        for (face, (_, name)) in faces.iter().zip(edge).filter(|(_, (on, _))| *on) {
                            patches.entry(name).or_default().push(face.clone());
                        }
                        cells.push(faces);
                    }
                }
            }
        }
        let spec: Vec<BoundarySpec> = patches
            .into_iter()
            .map(|(name, faces)| BoundarySpec {
                name: name.into(),
                kind: PatchKind::Generic,
                faces,
            })
            .collect();
        let mut mesh = Mesh::from_cell_faces(points, &cells, &spec).unwrap();
        if alone {
            mesh.set_periodic_rotation("seam_a", "seam_b", [0.0; 3], Z, self.angle)
                .unwrap();
        }
        mesh
    }

    fn geom(&self, copies: usize) -> FvGeometry {
        FvGeometry::new(Arc::new(self.mesh(copies))).unwrap()
    }
}

fn settings(solver: RiemannSolver, limiter: Option<TvdLimiter>, rk: RkScheme) -> CompSettings {
    CompSettings {
        solver,
        limiter,
        rk,
        cfl: 0.8,
    }
}

const HLLC: RiemannSolver = RiemannSolver::Hllc;

/// The whole mesh as one zone about z.
fn zone(geom: &FvGeometry, omega: f64) -> RotatingZone {
    RotatingZone {
        frame: MrfZone {
            origin: [0.0; 3],
            axis: Z,
            omega,
            cyclic_seams: true,
        },
        cells: vec![true; geom.n_cells()],
    }
}

/// Per patch, whether it is one of `names`.
fn patches(geom: &FvGeometry, names: &[&str]) -> Vec<bool> {
    let all = geom.mesh.patches().iter();
    all.map(|p| names.contains(&p.name.as_str())).collect()
}

/// A solver on `geom` from `start`, coupled if the mesh is a passage, turning as a whole at `omega` rad/s if that is not 0.
/// `open`: the stream enters and leaves; otherwise both ends are slip walls.
fn solver(
    geom: FvGeometry,
    set: CompSettings,
    open: bool,
    omega: f64,
    start: impl Fn(Vec3) -> Prim,
) -> CompressibleSolver {
    let mut s = CompressibleSolver::new(geom, Gas { gamma: GAMMA }, set, start).unwrap();
    if s.geom.coupled_face.contains(&true) {
        s.couple_rotational_pairs().unwrap();
    }
    let mut walls = vec!["inner", "outer"];
    if open {
        s.set_bc("inlet", CompBc::Fixed(STREAM)).unwrap();
        s.set_bc("outlet", CompBc::PressureOutlet { p: STREAM.p }).unwrap();
    } else {
        walls.extend(["inlet", "outlet"]);
    }
    if omega != 0.0 {
        let turning = patches(&s.geom, &walls);
        s.set_rotating_zones(&[zone(&s.geom, omega)], &turning).unwrap();
    }
    s
}

fn steps(s: &mut CompressibleSolver, n: usize) {
    for _ in 0..n {
        s.step(s.max_dt()).unwrap();
    }
}

/// Largest difference of two states: density and pressure over those of the stream, velocity over `u`.
fn apart(a: &Prim, b: &Prim, u: f64) -> f64 {
    ((a.rho - b.rho).abs() / STREAM.rho)
        .max((a.p - b.p).abs() / STREAM.p)
        .max(vec3::norm(vec3::sub(a.u, b.u)) / u)
}

/// The start of set-ups C and S2: the stream with waves that repeat with the passage.
fn waves(angle: f64) -> impl Fn(Vec3) -> Prim {
    move |x| {
        let (r, t) = (x[0].hypot(x[1]), x[1].atan2(x[0]));
        let a = TAU * t / angle;
        let s = (a + 9.0 * r + 11.0 * x[2]).sin();
        let s1 = (a - 7.0 * r + 5.0 * x[2] + 1.0).sin();
        Prim {
            rho: STREAM.rho * (1.0 + 0.1 * s),
            u: vec3::add(STREAM.u, turn_z(t, [30.0 * s, 40.0 * s1, 0.0])),
            p: STREAM.p * (1.0 + 0.1 * s),
        }
    }
}

const U: Passage = Passage {
    n: [4, 4, 4],
    angle: TAU / 12.0,
    shift: 0.1,
};

#[test]
fn u1_a_uniform_stream_stays_across_the_seam() {
    for limiter in [None, VAN_LEER] {
        for omega in [0.0, 300.0] {
            let mut s = solver(U.geom(0), settings(HLLC, limiter, RkScheme::Rk2), true, omega, |_| {
                STREAM
            });
            steps(&mut s, 200);
            let e = s
                .primitives()
                .iter()
                .fold(0.0f64, |e, q| e.max(apart(q, &STREAM, STREAM.u[2])));
            println!("U1 {limiter:?}, {omega} rad/s: largest relative change {e:.3e} (limit 1e-12)");
            assert!(e <= 1e-12, "U1 {limiter:?}, {omega} rad/s");
        }
    }
}

const S: Passage = Passage {
    n: [6, 4, 4],
    angle: TAU / 12.0,
    shift: 0.0,
};
const OMEGA: f64 = 100.0;

#[test]
fn s1_a_solid_body_does_not_see_the_seam() {
    let body = |x: Vec3| {
        let t = 300.0 + OMEGA * OMEGA * (x[0] * x[0] + x[1] * x[1] - 0.25) / (2.0 * CP);
        let p = 1e5 * (t / 300.0).powf(GAMMA / (GAMMA - 1.0));
        Prim {
            rho: p / (287.0 * t),
            u: [-OMEGA * x[1], OMEGA * x[0], 0.0],
            p,
        }
    };
    let mut s = solver(S.geom(0), settings(HLLC, None, RkScheme::Rk2), false, OMEGA, body);
    steps(&mut s, 200);
    // every state turned to the angle of the first cell of its ring
    let q: Vec<Prim> = s
        .primitives()
        .iter()
        .zip(s.geom.mesh.cell_centres())
        .map(|(q, x)| Prim {
            u: turn_z(-x[1].atan2(x[0]), q.u),
            ..*q
        })
        .collect();
    let e = q
        .chunks(S.n[0])
        .flat_map(|ring| ring.iter().map(|c| apart(c, &ring[0], 100.0)))
        .fold(0.0, f64::max);
    println!("S1: largest difference within a ring {e:.3e} (limit 1e-12)");
    assert!(e <= 1e-12, "S1");
}

#[test]
fn s2_mass_and_energy_are_conserved_across_the_seam() {
    let set = settings(HLLC, None, RkScheme::Rk2);
    let mut s = solver(S.geom(0), set, false, OMEGA, waves(S.angle));
    let before = s.totals();
    let start = s.u.clone();
    steps(&mut s, 200);
    let after = s.totals();
    let e = [0, 4].map(|k| (after[k] / before[k] - 1.0).abs());
    println!("S2: change of mass {:.3e}, of energy {:.3e} (limit 1e-12)", e[0], e[1]);
    assert!(s.u != start && e[0] <= 1e-12 && e[1] <= 1e-12, "S2");
}

/// Set-up C with `copies` passages in the circle: the passage and the circle after 200 steps, every cell of the circle turned
/// back, by copies.
fn both(copies: usize, set: CompSettings, omega: f64) -> (Vec<Prim>, Vec<Vec<Prim>>) {
    let c = Passage {
        angle: TAU / copies as f64,
        ..U
    };
    let run = |copies: usize| {
        let mut s = solver(c.geom(copies), set, true, omega, waves(c.angle));
        steps(&mut s, 200);
        s.primitives()
    };
    let circle = run(copies);
    let back = |(m, part): (usize, &[Prim])| -> Vec<Prim> {
        let turn = |q: &Prim| Prim {
            u: turn_z(-(m as f64) * c.angle, q.u),
            ..*q
        };
        part.iter().map(turn).collect()
    };
    (run(0), circle.chunks(c.cells()).enumerate().map(back).collect())
}

fn largest(a: &[Prim], b: &[Prim]) -> f64 {
    assert_eq!(a.len(), b.len());
    a.iter().zip(b).fold(0.0, |e, (a, b)| e.max(apart(a, b, STREAM.u[2])))
}

fn same(what: &str, copies: usize, set: CompSettings, omega: f64) {
    let (one, circle) = both(copies, set, omega);
    assert_eq!(circle.len(), copies);
    let moved = one.iter().fold(0.0f64, |e, q| e.max(apart(q, &STREAM, STREAM.u[2])));
    let e = circle.iter().fold(0.0f64, |e, part| e.max(largest(part, &one)));
    println!("{what}: passage against circle {e:.3e} (limit 1e-12); the state is {moved:.2e} off the stream");
    assert!(e <= 1e-12, "{what}");
}

#[test]
fn c1_one_passage_is_the_full_circle() {
    use RiemannSolver::{AusmPlus, Roe, Rusanov};
    for flux in [HLLC, Roe, Rusanov, AusmPlus] {
        same(&format!("C1 {flux:?}"), 18, settings(flux, None, RkScheme::Rk2), 300.0);
    }
}

#[test]
fn c2_a_quarter_is_the_full_circle_with_a_limiter() {
    same("C2 zone, rk 2", 4, settings(HLLC, VAN_LEER, RkScheme::Rk2), 300.0);
    same("C2 no zone, rk 3", 4, settings(HLLC, VAN_LEER, RkScheme::Rk3), 0.0);
}

/// Amendment 1: after 200 steps the waves of C1 and C2 have left; here every one of the first 40 steps is compared.
#[test]
fn c4_c5_the_passage_is_the_circle_while_the_waves_are_there() {
    use RiemannSolver::{AusmPlus, Roe, Rusanov};
    let first = [HLLC, Roe, Rusanov, AusmPlus].map(|f| (18, settings(f, None, RkScheme::Rk2), 300.0));
    let limited = [(RkScheme::Rk2, 300.0), (RkScheme::Rk3, 0.0)].map(|(rk, w)| (4, settings(HLLC, VAN_LEER, rk), w));
    for (copies, set, omega) in first.into_iter().chain(limited) {
        let c = Passage {
            angle: TAU / copies as f64,
            ..U
        };
        let [mut one, mut circle] = [0, copies].map(|m| solver(c.geom(m), set, true, omega, waves(c.angle)));
        let (mut e, mut off) = (0.0f64, f64::MAX);
        for n in 1..=40 {
            steps(&mut one, 1);
            steps(&mut circle, 1);
            let q = one.primitives();
            for (i, s) in circle.primitives().iter().enumerate() {
                let (m, cell) = (i / c.cells(), i % c.cells());
                let back = Prim {
                    u: turn_z(-(m as f64) * c.angle, s.u),
                    ..*s
                };
                e = e.max(apart(&back, &q[cell], STREAM.u[2]));
            }
            if n <= 10 {
                off = off.min(q.iter().fold(0.0, |e, q| e.max(apart(q, &STREAM, STREAM.u[2]))));
            }
        }
        let what = format!(
            "{:?} {:?} {:?}, {omega} rad/s, {copies} passages",
            set.solver, set.limiter, set.rk
        );
        println!("C4 {what}: largest difference in 40 steps {e:.3e} (limit 1e-12)");
        println!("C5 {what}: off the stream by {off:.3e} in the first 10 steps (limit at least 1e-2)");
        assert!(e <= 1e-12, "C4 {what}");
        assert!(off >= 1e-2, "C5 {what}");
    }
}

#[test]
fn c3_with_a_limiter_the_circle_does_not_repeat_itself() {
    let (one, circle) = both(18, settings(HLLC, VAN_LEER, RkScheme::Rk2), 300.0);
    let among = circle.iter().fold(0.0f64, |e, part| e.max(largest(part, &circle[0])));
    let e = circle.iter().fold(0.0f64, |e, part| e.max(largest(part, &one)));
    println!("C3: copies of the circle among themselves {among:.3e} (limit at least 1e-10); passage against circle {e:.3e} (no limit)");
    assert!(among >= 1e-10, "C3");
}

#[test]
fn x1_what_the_library_refuses() {
    let geom = U.geom(0);
    let set = settings(HLLC, None, RkScheme::Rk2);
    let new = |geom: FvGeometry| CompressibleSolver::new(geom, Gas { gamma: GAMMA }, set, |_| STREAM).unwrap();
    let coupled = || {
        let mut s = new(geom.clone());
        s.couple_rotational_pairs().unwrap();
        s
    };
    let refused = |what: &str, r: rcfd_core::Result<()>| {
        println!("X1 {what}: {r:?}");
        assert!(r.is_err(), "X1 {what}");
    };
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
    let walls = patches(&geom, &["inner", "outer"]);
    let plane = MixingPlane::uniform([0.0; 3], Z, 0.5, 1.0, 2).unwrap();
    let n = geom.mesh.n_faces() - geom.n_internal;
    let on = |patch: &str| -> Vec<Option<PlaneFace>> {
        let f = geom.mesh.patch(patch).unwrap().faces().start - geom.n_internal;
        (0..n).map(|b| (b == f).then_some(PlaneFace::Pressure(1e5))).collect()
    };
    // the mesh
    refused("no pair", new(U.geom(12)).couple_rotational_pairs());
    let shifted = {
        let mut m = rcfd_mesh::gen::box_mesh([2, 2, 2], [1.0; 3], [rcfd_mesh::gen::Grading::Uniform; 3]).unwrap();
        m.set_periodic("xmin", "xmax").unwrap();
        m.set_periodic("xmax", "xmin").unwrap();
        FvGeometry::new(Arc::new(m)).unwrap()
    };
    refused("a translation", new(shifted).couple_rotational_pairs());
    // coupled first
    refused("then a sponge", coupled().set_sponge(Some(sponge.clone())));
    refused("then a wall on a spring", coupled().set_msd_wall("inner", Some(wall)));
    refused(
        "then a condition on a seam",
        coupled().set_bc("seam_a", CompBc::Extrapolate),
    );
    refused(
        "then a plane on a seam",
        coupled().set_plane_faces(&plane, on("seam_b")),
    );
    refused("then step_ale", coupled().step_ale(geom.clone(), 1e-6));
    refused(
        "then replace_mesh",
        coupled().replace_mesh(geom.clone(), new(geom.clone()).u),
    );
    refused(
        "then a seam as a turning wall",
        coupled().set_rotating_zones(&[zone(&geom, 300.0)], &patches(&geom, &["inner", "outer", "seam_a"])),
    );
    // coupled last
    let mut s = new(geom.clone());
    s.set_sponge(Some(sponge)).unwrap();
    refused("after a sponge", s.couple_rotational_pairs());
    let mut s = new(geom.clone());
    s.set_msd_wall("inner", Some(wall)).unwrap();
    refused("after a wall on a spring", s.couple_rotational_pairs());
    let mut s = new(geom.clone());
    s.set_plane_faces(&plane, on("outlet")).unwrap();
    refused("after a mixing plane", s.couple_rotational_pairs());
    refused(
        "a zone with seams that are not coupled",
        new(geom.clone()).set_rotating_zones(&[zone(&geom, 300.0)], &walls),
    );
    // the zone
    let with = |change: &dyn Fn(&mut RotatingZone)| {
        let mut z = zone(&geom, 300.0);
        change(&mut z);
        coupled().set_rotating_zones(&[z], &walls)
    };
    refused("a zone without its seams", with(&|z| z.frame.cyclic_seams = false));
    refused(
        "a zone about another axis",
        with(&|z| z.frame.origin = [0.01, 0.0, 0.0]),
    );
    let half = (0..geom.n_cells()).map(|c| c % 4 < 2).collect::<Vec<_>>();
    refused("one side of the seam only", with(&|z| z.cells = half.clone()));
    let mut s = coupled();
    s.set_rotating_zones(&[zone(&geom, 300.0)], &walls).unwrap();
    refused("after a zone", s.couple_rotational_pairs());
}

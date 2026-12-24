//! F-1225 (ADR 1462), rows K1 and T1 to T4: the pressure matrix with periodic faces, and with it the AMG hierarchy, is used
//! again only for the same bits. K1 solves with one changed input at a time; T1 to T4 whole runs whose matrix changes: the
//! time step, a moving mesh, relaxation, an interface that turns. The reference has an empty store: a new thread for each
//! solve or step. The digests are printed, so that the same file can be run on another commit (row B2).

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::ale::move_mesh;
use rcfd_fv::bc::FixedValue;
use rcfd_fv::convection::{face_flux, ConvScheme};
use rcfd_fv::pimple::{PimpleSettings, PimpleSolver};
use rcfd_fv::pressure::{pressure_bc, solve_pressure, PressureBc, PressureControls};
use rcfd_fv::sliding_periodic::periodic_sliding_step;
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_linalg::{LinearOptions, SolveControl};
use rcfd_mesh::gen::{annulus_3d_sector, box_mesh, Grading};
use rcfd_mesh::sliding_periodic::{PeriodicSlidingInterface, PeriodicSlidingMesh};
use rcfd_mesh::{Mesh, PatchKind};
use std::f64::consts::{FRAC_PI_3, PI};
use std::sync::Arc;

const TIGHT: SolveControl = SolveControl {
    tol_abs: 1e-14,
    tol_rel: 1e-10,
    max_iter: 2000,
};

fn geometry(m: Mesh) -> Arc<FvGeometry> {
    Arc::new(FvGeometry::new(Arc::new(m)).unwrap())
}

/// A box with periodic `zmin`/`zmax`, `lx` long.
fn periodic_box(lx: f64) -> Mesh {
    let mut m = box_mesh([8, 6, 6], [lx, 1.0, 0.7], [Grading::Uniform; 3]).unwrap();
    m.set_periodic("zmin", "zmax").unwrap();
    m.set_periodic("zmax", "zmin").unwrap();
    m
}

/// `f` in a new thread, whose stores are empty.
fn alone<R: Send>(f: impl FnOnce() -> R + Send) -> R {
    std::thread::scope(|s| s.spawn(f).join().unwrap())
}

#[derive(Clone)]
struct System {
    geom: Arc<FvGeometry>,
    pbc: PressureBc,
    gamma: Vec<f64>,
    p_ref: (usize, f64),
}

impl System {
    /// A closed box, or with the pressure fixed at `xmax`.
    fn new(lx: f64, outlet: bool) -> Self {
        let geom = geometry(periodic_box(lx));
        let mut u = VectorField::uniform("U", &geom, [0.0; 3]);
        for w in ["xmin", "ymin", "ymax"] {
            u.set_bc(&geom, w, Box::new(FixedValue::vector([0.0; 3]))).unwrap();
        }
        let mut p = ScalarField::uniform("p", &geom, 0.0);
        if outlet {
            p.set_bc(&geom, "xmax", Box::new(FixedValue::scalar(0.0))).unwrap();
        } else {
            u.set_bc(&geom, "xmax", Box::new(FixedValue::vector([0.0; 3]))).unwrap();
        }
        let pbc = pressure_bc(&geom, &u, &p);
        let gamma = (0..geom.mesh.n_faces())
            .map(|f| 1.0 + 0.3 * (0.7 * f as f64).sin())
            .collect();
        System {
            geom,
            pbc,
            gamma,
            p_ref: (0, 0.0),
        }
    }

    /// One pressure solve from zero: the bits of the solution, of the residual and the iterations.
    fn solve(&self) -> Vec<u64> {
        let g = &self.geom;
        let cells: Vec<Vec3> = g
            .mesh
            .cell_centres()
            .iter()
            .map(|x| [(3.0 * x[1]).sin(), (2.0 * x[2]).cos() * x[0], x[0] * x[1]])
            .collect();
        let phi = face_flux(g, &cells, &vec![[0.0; 3]; g.mesh.n_faces() - g.n_internal]);
        let ctl = PressureControls {
            p_ref: self.p_ref,
            non_orth_correctors: 0,
            solver: TIGHT,
            amg: false,
            linear: LinearOptions::default(),
        };
        let mut p = vec![0.0; g.n_cells()];
        let (r, it) = solve_pressure(g, &self.gamma, &self.pbc, &phi, &mut p, &ctl);
        let mut out: Vec<u64> = p.iter().map(|v| v.to_bits()).collect();
        out.extend([r.to_bits(), it as u64]);
        out
    }
}

#[test]
fn k1_a_changed_input_is_never_solved_with_the_old_matrix() {
    let (closed, open) = (System::new(1.5, false), System::new(1.5, true));
    let changed = |s: &System, f: &dyn Fn(&mut System)| {
        let mut b = s.clone();
        f(&mut b);
        b
    };
    let seam = closed.geom.mesh.patch("zmin").unwrap().faces().next().unwrap() + 7;
    let outlet = open.geom.mesh.patch("xmax").unwrap().faces().next().unwrap() + 3;
    assert!(closed.pbc.coupled[seam - closed.geom.n_internal].is_some());
    let pairs: [(&str, System, System); 5] = [
        (
            "a face inside",
            closed.clone(),
            changed(&closed, &|b| b.gamma[40] *= 1.5),
        ),
        (
            "a periodic face",
            closed.clone(),
            changed(&closed, &|b| b.gamma[seam] *= 1.5),
        ),
        (
            "a face with fixed pressure",
            open.clone(),
            changed(&open, &|b| b.gamma[outlet] *= 1.5),
        ),
        (
            "the reference cell",
            closed.clone(),
            changed(&closed, &|b| b.p_ref.0 = 100),
        ),
        ("the mesh", closed.clone(), System::new(1.6, false)),
    ];
    for (what, a, b) in &pairs {
        let (ra, rb) = (alone(|| a.solve()), alone(|| b.solve()));
        let n = ra.iter().zip(&rb).filter(|(x, y)| x != y).count();
        println!("K1 {what}: A and B differ in {n} of {}", ra.len());
        assert!(n > 0, "{what}: the change is not seen");
        for (k, (s, want)) in [(a, &ra), (a, &ra), (b, &rb), (a, &ra)].into_iter().enumerate() {
            assert!(&s.solve() == want, "K1 {what}: solve {k} differs from the one alone");
        }
    }
}

/// Takes step `n` (from 1) of a run.
type Advance = Box<dyn FnMut(&mut PimpleSolver, usize) + Send>;

/// A run that takes one step at a time.
struct Run {
    name: &'static str,
    s: PimpleSolver,
    advance: Advance,
    steps: usize,
}

impl Run {
    fn step(&mut self, n: usize) {
        (self.advance)(&mut self.s, n);
        assert!(self.s.diverged.is_none(), "{} step {n}", self.name);
    }

    /// FNV-1a over the bits of u, p and the flux.
    fn digest(&self) -> u64 {
        let u = self.s.u.values.iter().flatten();
        u.chain(&self.s.p.values)
            .chain(&self.s.phi)
            .fold(0xcbf2_9ce4_8422_2325, |h, v| {
                assert!(v.is_finite(), "{}", self.name);
                v.to_bits()
                    .to_le_bytes()
                    .iter()
                    .fold(h, |h, &b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3))
            })
    }
}

fn settings() -> PimpleSettings {
    let mut s = PimpleSettings::piso(0.01);
    s.convection = ConvScheme::Central;
    s.momentum_solver = TIGHT;
    s.pressure_solver = TIGHT;
    s
}

/// A lid-driven box with periodic sides and a flow across the seam.
fn driven_box(st: PimpleSettings) -> PimpleSolver {
    let g = geometry(periodic_box(1.5));
    let mut u = VectorField::uniform("U", &g, [0.0, 0.0, 0.3]);
    for w in ["xmin", "xmax", "ymin"] {
        u.set_bc(&g, w, Box::new(FixedValue::vector([0.0; 3]))).unwrap();
    }
    u.set_bc(&g, "ymax", Box::new(FixedValue::vector([1.0, 0.0, 0.2])))
        .unwrap();
    let p = ScalarField::uniform("p", &g, 0.0);
    PimpleSolver::new(g, u, p, st)
}

fn t1_changed_time_step() -> Run {
    Run {
        name: "T1",
        s: driven_box(settings()),
        advance: Box::new(|s, n| {
            s.step([0.02, 0.03, 0.01][(n - 1) / 3]);
        }),
        steps: 9,
    }
}

fn t2_moving_mesh() -> Run {
    let s = driven_box(settings());
    let start: Vec<Vec3> = s.geom.mesh.points().to_vec();
    Run {
        name: "T2",
        s,
        advance: Box::new(move |s, n| {
            let dt = 0.02;
            // zero at the walls and the same on both periodic sides
            let a = 0.05 * (10.0 * n as f64 * dt).sin();
            let points = start
                .iter()
                .map(|q| {
                    let w = a * (PI * q[0] / 1.5).sin() * (PI * q[1]).sin();
                    vec3::add(*q, [w, 0.6 * w, 0.0])
                })
                .collect();
            let st = move_mesh(&s.geom, points, dt).unwrap();
            s.step_ale(dt, st.geom, st.mesh_flux).unwrap();
        }),
        steps: 6,
    }
}

fn t3_relaxation() -> Run {
    let mut st = settings();
    st.n_outer = 3;
    st.alpha_u = 0.7;
    Run {
        name: "T3",
        s: driven_box(st),
        advance: Box::new(|s, n| {
            if n == 4 {
                s.settings.alpha_u = 0.5;
            }
            s.step(0.05);
        }),
        steps: 6,
    }
}

fn t4_turning_interface() -> Run {
    let a = annulus_3d_sector(12, 4, 2, 1.0, 1.5, 0.4, FRAC_PI_3, Grading::Uniform).unwrap();
    let b = annulus_3d_sector(10, 4, 3, 1.5, 2.0, 0.4, FRAC_PI_3, Grading::Uniform).unwrap();
    let axis = [0.0, 0.0, 1.0];
    let pair = PeriodicSlidingInterface::sector(a, "outer", b, "inner", vec3::ZERO, axis, FRAC_PI_3, 1e-8).unwrap();
    let mut cur: PeriodicSlidingMesh = pair.mesh_turned(0.0).unwrap();
    let g = geometry(cur.mesh.clone());
    let mut u = VectorField::uniform("U", &g, axis);
    for p in g.mesh.patches() {
        if p.kind != PatchKind::Empty && p.kind != PatchKind::Cyclic {
            // the outer wall is at rest, so the flow is not uniform
            let v = if p.name == "outer" { [0.0; 3] } else { axis };
            u.set_bc(&g, &p.name, Box::new(FixedValue::vector(v))).unwrap();
        }
    }
    let p = ScalarField::uniform("p", &g, 0.0);
    let mut st = settings();
    st.nu = 0.1;
    st.non_orth_correctors = 2;
    Run {
        name: "T4",
        s: PimpleSolver::new(g, u, p, st),
        advance: Box::new(move |s, n| {
            let dt = PI / 300.0;
            let new = pair.mesh_turned(n as f64 * dt).unwrap();
            let st = periodic_sliding_step(&s.geom, &cur, &new, &s.phi, &s.u.values, dt).unwrap();
            s.step_sliding_periodic(dt, st, Vec::new()).unwrap();
            cur = new;
        }),
        steps: 8,
    }
}

fn runs() -> [Run; 4] {
    [
        t1_changed_time_step(),
        t2_moving_mesh(),
        t3_relaxation(),
        t4_turning_interface(),
    ]
}

#[test]
fn t1_to_t4_runs_whose_matrix_changes_have_the_bits_of_empty_stores() {
    let (mut kept, mut fresh) = (runs(), runs());
    for n in 1..=9 {
        // the four runs take their steps in turn on this thread
        for (k, f) in kept.iter_mut().zip(fresh.iter_mut()) {
            if n > k.steps {
                continue;
            }
            let before = k.digest();
            k.step(n);
            alone(|| f.step(n));
            println!("{} step {n} {:016x}", k.name, k.digest());
            assert!(k.digest() != before, "{} step {n} changes nothing", k.name);
            assert_eq!(k.digest(), f.digest(), "{} step {n}", k.name);
        }
    }
}

/// K2 (ADR 1462 amendment 1): the seam turned by one cell has the same diagonal and faces, only the partners differ.
#[test]
fn k2_a_seam_turned_by_one_cell_is_not_solved_with_the_old_partners() {
    let mut a = System::new(1.5, false);
    a.gamma.fill(1.0);
    let mut b = a.clone();
    let mesh = &a.geom.mesh;
    let faces = |n: &str| -> Vec<usize> { mesh.patch(n).unwrap().faces().collect() };
    let (lo, hi) = (faces("zmin"), faces("zmax"));
    let (fc, n_int) = (mesh.face_centres(), a.geom.n_internal);
    let dx = 1.5 / 8.0;
    for &f in &lo {
        let x = (fc[f][0] + dx) % 1.5;
        let near = |g: usize| (fc[g][0] - x).abs() < 1e-9 && (fc[g][1] - fc[f][1]).abs() < 1e-9;
        let g = hi.iter().copied().find(|&g| near(g)).unwrap();
        b.pbc.coupled[f - n_int] = Some(g);
        b.pbc.coupled[g - n_int] = Some(f);
    }
    let changed = a.pbc.coupled.iter().zip(&b.pbc.coupled).filter(|(x, y)| x != y).count();
    assert_eq!(changed, lo.len() + hi.len());
    let (ra, rb) = (alone(|| a.solve()), alone(|| b.solve()));
    let n = ra.iter().zip(&rb).filter(|(x, y)| x != y).count();
    println!("K2 {changed} partners changed; A and B differ in {n} of {}", ra.len());
    assert!(n > 0);
    for (k, (s, want)) in [(&a, &ra), (&a, &ra), (&b, &rb), (&a, &ra)].into_iter().enumerate() {
        assert!(&s.solve() == want, "K2: solve {k} differs from the one alone");
    }
}

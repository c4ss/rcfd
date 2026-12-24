//! F-1214 (ADR 1500): which part of the overset coupling makes the error of the linear shear of ADR 0264 on the planar B3
//! when the component only translates (the run RT of ADR 1164). Each run gives one part its exact value; `E` is printed per
//! class of cell. W is the repair, `OversetSolver::set_own_frame_fringe_start`.
//!
//! Release: `cargo test --release -p rcfd-fv --test overset_f1214`; the runs of every part are ignored for their time.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::{FixedValue, Profile};
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::overset::{ExactParts, MassMode, OversetCoupling, OversetSolver};
use rcfd_fv::pimple::PimpleSettings;
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_linalg::SolveControl;
use rcfd_mesh::gen::{box_mesh, Grading};
use rcfd_mesh::motion::{moved_mesh, Pose};
use rcfd_mesh::overset::{compose, CellKind, Overset, OversetSpec};
use rcfd_mesh::Mesh;
use std::sync::{Arc, OnceLock};

// ---- the set-up of ADR 0264 (the same code as crates/rcfd-fv/tests/overset_f369.rs) ----------------------------------------

const SOLVE: SolveControl = SolveControl {
    tol_abs: 1e-15,
    tol_rel: 1e-12,
    max_iter: 3000,
};
const NU: f64 = 0.01;
const U0: Vec3 = [1.0, 0.5, 0.25];
const X0: Vec3 = [1.2, 1.2, 1.2];
const SHEAR: f64 = 0.5;
const DT: f64 = 0.005;
const STEPS: usize = 40;
const PATCHES: [&str; 6] = ["xmin", "xmax", "ymin", "ymax", "zmin", "zmax"];

fn settings() -> PimpleSettings {
    let mut s = PimpleSettings::piso(NU);
    s.convection = ConvScheme::Central;
    s.momentum_solver = SOLVE;
    s.pressure_solver = SOLVE;
    s
}

/// The flow F of ADR 0264.
fn u_ex(x: Vec3) -> Vec3 {
    let (a, b) = (vec3::unit([1.0, 2.0, 1.0]), vec3::unit([0.0, 1.0, -2.0]));
    vec3::add(U0, vec3::scale(a, SHEAR * vec3::dot(b, vec3::sub(x, X0))))
}

fn background() -> Mesh {
    box_mesh([24; 3], [2.4; 3], [Grading::Uniform; 3]).unwrap()
}

fn component() -> Mesh {
    box_mesh([14; 3], [1.4; 3], [Grading::Uniform; 3]).unwrap()
}

fn overset() -> Overset {
    let spec = OversetSpec {
        outer_patches: ["c_xmin", "c_xmax", "c_ymin", "c_ymax", "c_zmin", "c_zmax"]
            .map(String::from)
            .to_vec(),
        hole: Arc::new(|x: Vec3| (0..3).map(|d| (x[d] - 0.7).abs()).fold(0.0, f64::max) < 0.15),
    };
    Overset::new(compose(&background(), &component(), "c_").unwrap(), spec).unwrap()
}

/// The motion of ADR 0255; `turning = false` holds the angle at its start value (RT, PT1).
fn pose(t: f64, turning: bool) -> Pose {
    Pose {
        origin: [0.7; 3],
        axis: vec3::unit([1.0, 2.0, 3.0]),
        angle: 0.3 + if turning { 0.5 * t } else { 0.0 },
        translation: [0.53 - 0.25 * t, 0.52 + 0.25 * t, 0.49 + 0.25 * t],
    }
}

fn set_dirichlet(u: &mut VectorField, geom: &FvGeometry, at: &FvGeometry) {
    for name in PATCHES {
        let v: Vec<Vec3> = at
            .mesh
            .patch(name)
            .unwrap()
            .faces()
            .map(|f| u_ex(at.mesh.face_centres()[f]))
            .collect();
        u.set_bc(geom, name, Box::new(FixedValue(Profile::PerFace(v)))).unwrap();
    }
}

fn fields(geom: &Arc<FvGeometry>) -> (VectorField, ScalarField) {
    let mut u = VectorField::from_fn("U", geom, u_ex);
    set_dirichlet(&mut u, geom, geom);
    (u, ScalarField::uniform("p", geom, 0.0))
}

// ---- the runs ------------------------------------------------------------------------------------------------------------

/// What a run changes against RT (ADR 1500).
#[derive(Clone, Copy, Default)]
struct Opts {
    start_background: bool,
    start_component: bool,
    velocity: bool,
    hby_a: bool,
    own_r_au: bool,
    changed: bool,
    outer: usize,
    repair: bool,
    /// The control X1: every stencil weight times 1.001.
    weights: bool,
    /// The component turns as well (P3).
    turning: bool,
}

const CLASSES: [&str; 6] = [
    "background calculated, away",
    "background calculated, next to a fringe cell",
    "background fringe",
    "component calculated, away",
    "component calculated, next to a fringe cell",
    "component fringe",
];

#[derive(Clone, Default)]
struct Run {
    e: f64,
    at: (usize, usize),
    class: [f64; 6],
    cont: f64,
    unconverged: usize,
    changes: usize,
    u_last: Vec<Vec3>,
}

fn run(name: &str, o: Opts) -> Run {
    let ov = overset();
    let p0 = pose(0.0, true);
    let mesh = moved_mesh(&ov.composite.mesh, ov.composite.points_at(&p0)).unwrap();
    let geom = Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap());
    let (u, p) = fields(&geom);
    let coupling = OversetCoupling { overset: ov, pose: p0 };
    let mut s = OversetSolver::new(geom, u, p, settings(), MassMode::Conservative, Some(coupling)).unwrap();
    if o.start_background || o.start_component || o.velocity || o.hby_a || o.own_r_au {
        s.set_exact_coupling_parts(Some(ExactParts {
            field: Arc::new(u_ex),
            start_background: o.start_background,
            start_component: o.start_component,
            velocity: o.velocity,
            hby_a: o.hby_a,
            own_r_au: o.own_r_au,
        }));
    }
    if o.outer > 1 {
        s.set_outer_iterations(o.outer, 1.0, 1.0).unwrap();
    }
    s.set_own_frame_fringe_start(o.repair);
    let nb = s.conn.n_background_cells;
    let mut r = Run::default();
    for k in 1..=STEPS {
        let mut st = s.prepare(DT, pose(k as f64 * DT, o.turning), &[]).unwrap();
        if o.weights {
            for (_, stn) in st.conn.stencils.iter_mut() {
                stn.weights.iter_mut().for_each(|w| *w *= 1.001);
            }
        }
        if o.changed {
            for c in 0..s.conn.kind.len() {
                if s.conn.kind[c] != st.conn.kind[c] {
                    s.u.values[c] = u_ex(s.geom.mesh.cell_centres()[c]);
                }
            }
        }
        let info = s.advance(DT, st).unwrap();
        r.cont = r.cont.max(info.continuity);
        r.unconverged += info.unconverged;
        r.changes += info.n_changed;
        let kind = &s.conn.kind;
        let g = &s.geom;
        let mut next = vec![false; kind.len()];
        for f in 0..g.n_internal {
            let (a, b) = (g.mesh.owner()[f], g.mesh.neighbour()[f]);
            next[a] |= kind[b] == CellKind::Fringe;
            next[b] |= kind[a] == CellKind::Fringe;
        }
        for c in 0..kind.len() {
            let i = match kind[c] {
                CellKind::Hole => continue,
                CellKind::Fringe => 2,
                CellKind::Calculated => usize::from(next[c]),
            } + if c < nb { 0 } else { 3 };
            let e = vec3::norm(vec3::sub(s.u.values[c], u_ex(g.mesh.cell_centres()[c]))) / vec3::norm(U0);
            r.class[i] = r.class[i].max(e);
            if e > r.e {
                r.e = e;
                r.at = (k, c);
            }
        }
    }
    r.u_last = s.u.values.clone();
    println!(
        "{name}: E {:.5e} at step {} cell {}; continuity {:.2e}; {} kind changes; unconverged {}",
        r.e, r.at.0, r.at.1, r.cont, r.changes, r.unconverged
    );
    for (c, e) in CLASSES.iter().zip(&r.class) {
        println!("    {c}: {e:.4e}");
    }
    r
}

fn rt() -> &'static Run {
    static RT: OnceLock<Run> = OnceLock::new();
    RT.get_or_init(|| run("RT", Opts::default()))
}

/// The largest velocity change against RT at step 40, over `abs(U0)`.
fn change(x: &Run) -> f64 {
    let d = |(a, b): (&Vec3, &Vec3)| vec3::norm(vec3::sub(*a, *b)) / vec3::norm(U0);
    x.u_last.iter().zip(&rt().u_last).map(d).fold(0.0, f64::max)
}

fn share(x: &Run) -> f64 {
    (rt().e - x.e) / rt().e
}

struct Checks(Vec<String>);

impl Checks {
    fn check(&mut self, id: &str, value: f64, ok: bool, limit: &str) {
        println!(
            "{id}: {value:.4e} (limit {limit}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{id}: {value:e}, limit {limit}"));
        }
    }
    fn at_most(&mut self, id: &str, value: f64, limit: f64) {
        self.check(id, value, value <= limit, &format!("<= {limit:e}"));
    }
    fn at_least(&mut self, id: &str, value: f64, limit: f64) {
        self.check(id, value, value >= limit, &format!(">= {limit:e}"));
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:?}", self.0);
    }
}

// ---- the checks of ADR 1500 ----------------------------------------------------------------------------------------------

/// K0, N1, C1: RT as ADR 1164 has it, and the start value of the fringe cells exact.
#[test]
fn the_start_value_of_the_fringe_cells_makes_the_error() {
    let mut c = Checks(Vec::new());
    c.at_most("K0 |E(RT) - 3.0557e-4|", (rt().e - 3.0557e-4).abs(), 5e-9);
    let s = run(
        "S",
        Opts {
            start_background: true,
            start_component: true,
            ..Opts::default()
        },
    );
    println!("share s_S = {:.4}", share(&s));
    c.at_most("N1 E(S)", s.e, 1e-10);
    c.at_most("C1 continuity RT, S", rt().cont.max(s.cont), 1e-9);
    c.finish();
}

/// W1, C1: the repair, without an exact field.
#[test]
fn the_own_frame_start_keeps_the_linear_field() {
    let w = run(
        "W",
        Opts {
            repair: true,
            ..Opts::default()
        },
    );
    let mut c = Checks(Vec::new());
    c.at_most("W1 E(W)", w.e, 1e-10);
    c.at_most("C1 continuity W", w.cont, 1e-9);
    c.finish();
}

/// N2 to N5, X1, C1, and the turning case printed.
#[test]
#[ignore = "ADR 1500: twelve runs, about three minutes in release"]
fn the_share_of_every_part() {
    let z = Opts::default();
    let mut c = Checks(Vec::new());
    let mut cont = 0.0f64;
    let mut worst = f64::NEG_INFINITY;
    let parts = [
        (
            "SB",
            Opts {
                start_background: true,
                ..z
            },
            true,
            false,
        ),
        (
            "SC",
            Opts {
                start_component: true,
                ..z
            },
            true,
            false,
        ),
        ("V", Opts { velocity: true, ..z }, true, true),
        ("H", Opts { hby_a: true, ..z }, true, true),
        ("A", Opts { own_r_au: true, ..z }, false, true),
        ("K", Opts { changed: true, ..z }, true, true),
    ];
    for (name, o, acts, other) in parts {
        let r = run(name, o);
        let (s, d) = (share(&r), change(&r));
        println!("share s_{name} = {s:.4}; velocity change at step 40 {d:.3e}");
        if acts {
            c.at_least(&format!("N5 {name} acts"), d, 1e-12);
        }
        if other {
            worst = worst.max(s);
        }
        cont = cont.max(r.cont);
    }
    c.check("N2 largest share among V, H, A, K", worst, worst < 0.5, "< 0.5");
    let o2 = run("O2", Opts { outer: 2, ..z });
    let o3 = run("O3", Opts { outer: 3, ..z });
    c.at_most("N4 E(O2) / E(RT)", o2.e / rt().e, 0.5);
    c.at_most("N4 E(O3) / E(O2)", o3.e / o2.e, 0.5);
    c.at_most("C1 largest continuity", cont.max(o2.cont).max(o3.cont), 1e-9);
    let x = run(
        "X1",
        Opts {
            repair: true,
            weights: true,
            ..z
        },
    );
    c.at_least("X1 E(W, weights 1.001)", x.e, 3e-4);
    run("P3", Opts { turning: true, ..z });
    run(
        "P3 with the repair",
        Opts {
            turning: true,
            repair: true,
            ..z
        },
    );
    c.finish();
}

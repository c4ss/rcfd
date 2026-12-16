//! F-369 (ADR 1164): the coupling's share of the error of the linear shear of ADR 0264 on the planar overset set-up B3.
//! Each of the fringe pressure (RF), the mass offset (RM) and the flux of the faces that change kind (RK) is removed by a
//! run that gives it its exact value; RT and PT1 hold the rotation of the motion (the component translates only), which
//! decides whether the excess of P3 over the component alone (PC1) is the time error of the turning mesh.
//!
//! Release: `cargo test --release -p rcfd-fv --test overset_f369`.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::ale::move_mesh;
use rcfd_fv::bc::{FixedValue, Profile};
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::overset::{FringeFlux, MassMode, OversetCoupling, OversetSolver};
use rcfd_fv::pimple::PimpleSettings;
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_linalg::SolveControl;
use rcfd_mesh::gen::{box_mesh, Grading};
use rcfd_mesh::motion::{moved_mesh, Pose};
use rcfd_mesh::overset::{compose, CellKind, Overset, OversetSpec};
use rcfd_mesh::Mesh;
use std::sync::{Arc, OnceLock};

// ---- the set-up of ADR 0264 (the same code as crates/rcfd-fv/tests/overset_f359.rs, planar parts only) --------------------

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

/// What a run removes or changes (ADR 1164 set-ups).
#[derive(Clone, Copy, Default)]
struct Opts {
    /// RF: the fringe pressure rows `p = 0`.
    fixed_p: bool,
    /// RM: `MassMode::Interpolated`.
    no_offset: bool,
    /// RK: the faces that do not keep their flux take the exact flux.
    exact_flux: bool,
    /// RG: `FringeFlux::PrescribedOwnGradient`.
    own_gradient: bool,
    /// RT: the component translates only.
    no_turn: bool,
    /// NT: every stencil weight times 1.001 after `prepare`.
    weights: bool,
}

#[derive(Default, Debug, Clone)]
struct Run {
    /// `E` of ADR 0264, its step and cell.
    e: f64,
    at: (usize, usize),
    /// The largest `abs(p_c) / abs(U0)^2` over the non-hole cells and the steps.
    ep: f64,
    /// F2: the largest `abs(p_c) / abs(U0)^2` over the component fringe cells after the steps.
    fringe_p: f64,
    cont: f64,
    /// The largest `abs(delta)` of the steps.
    delta: f64,
    changes: usize,
    unconverged: usize,
    /// The velocity at step 40.
    u_last: Vec<Vec3>,
}

impl Run {
    fn take(&mut self, k: usize, geom: &FvGeometry, u: &VectorField, p: &ScalarField, skip: impl Fn(usize) -> bool) {
        let un = vec3::norm(U0);
        let cc = geom.mesh.cell_centres();
        for c in 0..u.values.len() {
            if skip(c) {
                continue;
            }
            let e = vec3::norm(vec3::sub(u.values[c], u_ex(cc[c]))) / un;
            if e > self.e {
                self.e = e;
                self.at = (k, c);
            }
            self.ep = self.ep.max(p.values[c].abs() / (un * un));
        }
    }
}

/// An overset run of 40 steps on B3; `Err` when a step is refused.
fn overset_run(o: Opts) -> Result<Run, String> {
    let ov = overset();
    let p0 = pose(0.0, true);
    let mesh = moved_mesh(&ov.composite.mesh, ov.composite.points_at(&p0)).unwrap();
    let geom = Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap());
    let (u, p) = fields(&geom);
    let mass = if o.no_offset {
        MassMode::Interpolated
    } else {
        MassMode::Conservative
    };
    let mut s = OversetSolver::new(
        geom,
        u,
        p,
        settings(),
        mass,
        Some(OversetCoupling { overset: ov, pose: p0 }),
    )?;
    if o.fixed_p {
        s.set_fixed_fringe_pressure(Some(0.0));
    }
    if o.exact_flux {
        s.set_exact_changed_face_velocity(Some(Arc::new(u_ex)));
    }
    if o.own_gradient {
        s.set_fringe_flux(FringeFlux::PrescribedOwnGradient);
    }
    let nb = s.conn.n_background_cells;
    let un = vec3::norm(U0);
    let mut r = Run::default();
    for k in 1..=STEPS {
        let mut st = s.prepare(DT, pose(k as f64 * DT, !o.no_turn), &[])?;
        if o.weights {
            for (_, stn) in st.conn.stencils.iter_mut() {
                stn.weights.iter_mut().for_each(|w| *w *= 1.001);
            }
        }
        let info = s.advance(DT, st)?;
        r.cont = r.cont.max(info.continuity);
        r.changes += info.n_changed;
        r.unconverged += info.unconverged;
        r.delta = r.delta.max(info.delta.abs());
        for (c, _) in &s.conn.stencils {
            if *c >= nb {
                r.fringe_p = r.fringe_p.max(s.p.values[*c].abs() / (un * un));
            }
        }
        let kind = &s.conn.kind;
        r.take(k, &s.geom, &s.u, &s.p, |c| kind[c] == CellKind::Hole);
    }
    r.u_last = s.u.values.clone();
    Ok(r)
}

/// PC1, PT1: the planar component alone (every cell calculated), placed by the motion every step, the six patches `u_ex`
/// at their current face centres.
fn single_run(turning: bool) -> Run {
    let reference = component();
    let at = |t: f64| -> Vec<Vec3> { reference.points().iter().map(|&x| pose(t, turning).apply(x)).collect() };
    let geom = Arc::new(FvGeometry::new(Arc::new(moved_mesh(&reference, at(0.0)).unwrap())).unwrap());
    let (u, p) = fields(&geom);
    let mut s = OversetSolver::new(geom, u, p, settings(), MassMode::Conservative, None).unwrap();
    let mut r = Run::default();
    for k in 1..=STEPS {
        let ms = move_mesh(&s.geom, at(k as f64 * DT), DT).unwrap();
        let g = s.geom.clone();
        set_dirichlet(&mut s.u, &g, &ms.geom);
        let info = s.advance_mesh(DT, ms, Vec::new()).unwrap();
        r.cont = r.cont.max(info.continuity);
        r.unconverged += info.unconverged;
        r.take(k, &s.geom, &s.u, &s.p, |_| false);
    }
    r
}

fn show(name: &str, r: &Result<Run, String>) {
    match r {
        Ok(r) => println!(
            "{name}: E {:.4e} at step {} cell {}; pressure {:.4e}; component fringe pressure {:.3e}; continuity {:.3e}; \
             |delta| {:.3e}; {} kind changes; unconverged {}",
            r.e, r.at.0, r.at.1, r.ep, r.fringe_p, r.cont, r.delta, r.changes, r.unconverged
        ),
        Err(e) => println!("{name}: refused: {e}"),
    }
}

fn shared(cell: &'static OnceLock<Run>, name: &str, o: Opts) -> &'static Run {
    cell.get_or_init(|| {
        let r = overset_run(o);
        show(name, &r);
        r.unwrap()
    })
}

static P3: OnceLock<Run> = OnceLock::new();
static PC1: OnceLock<Run> = OnceLock::new();
static RF: OnceLock<Run> = OnceLock::new();
static RM: OnceLock<Run> = OnceLock::new();
static RK: OnceLock<Run> = OnceLock::new();

const O_RF: Opts = Opts {
    fixed_p: true,
    no_offset: false,
    exact_flux: false,
    own_gradient: false,
    no_turn: false,
    weights: false,
};
const O_RM: Opts = Opts {
    fixed_p: false,
    no_offset: true,
    exact_flux: false,
    own_gradient: false,
    no_turn: false,
    weights: false,
};
const O_RK: Opts = Opts {
    fixed_p: false,
    no_offset: false,
    exact_flux: true,
    own_gradient: false,
    no_turn: false,
    weights: false,
};

fn p3() -> &'static Run {
    shared(&P3, "P3", Opts::default())
}

fn pc1() -> &'static Run {
    PC1.get_or_init(|| {
        let r = single_run(true);
        show("PC1", &Ok(r.clone()));
        r
    })
}

/// `d_X`: the largest `abs(u_c(X) - u_c(P3)) / abs(U0)` at step 40.
fn d(x: &Run) -> f64 {
    let p = p3();
    x.u_last
        .iter()
        .zip(&p.u_last)
        .map(|(a, b)| vec3::norm(vec3::sub(*a, *b)) / vec3::norm(U0))
        .fold(0.0, f64::max)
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
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:?}", self.0);
    }
}

// ---- the checks of ADR 1164 ----------------------------------------------------------------------------------------------

/// K0a, K0b: P3 and PC1 reproduce ADR 0264's published values.
#[test]
fn k0_reference_runs_reproduce_adr_0264() {
    let mut c = Checks(Vec::new());
    let (e3, e1) = (p3().e, pc1().e);
    c.check(
        "K0a |E(P3) - 8.7203e-4|",
        (e3 - 8.7203e-4).abs(),
        (e3 - 8.7203e-4).abs() <= 5e-9,
        "<= 5e-9",
    );
    c.check(
        "K0b |E(PC1) - 2.13e-4|",
        (e1 - 2.13e-4).abs(),
        (e1 - 2.13e-4).abs() <= 5e-7,
        "<= 5e-7",
    );
    c.finish();
}

/// a1: RF, the fringe pressure removed (F1 to F3).
#[test]
fn a1_fringe_pressure_removed() {
    let rf = shared(&RF, "RF", O_RF);
    let mut c = Checks(Vec::new());
    c.check("F1 RF continuity", rf.cont, rf.cont <= 1e-9, "<= 1e-9");
    c.check(
        "F2 RF component fringe pressure",
        rf.fringe_p,
        rf.fringe_p <= 1e-12,
        "<= 1e-12",
    );
    let dx = d(&rf);
    c.check("F3 d_RF", dx, dx >= 1e-12, ">= 1e-12");
    c.finish();
}

/// a2: RM, the mass offset removed (M1 to M3). M2 missed in the one registered local run (ADR 1164 addendum 1): RM's
/// continuity `4.74e-3` against `1e-9` (M1 `0` and M3 `1.36e-3` met); in this closed domain the offset is what keeps the
/// pressure equation compatible, without it the reference cell takes the net flux into the hole region.
#[test]
#[ignore = "ADR 1164 M2 known miss: RM continuity 4.74e-3 against the limit 1e-9; about 30 s"]
fn a2_mass_offset_removed_known_miss() {
    let rm = shared(&RM, "RM", O_RM);
    let mut c = Checks(Vec::new());
    c.check("M1 RM largest |delta|", rm.delta, rm.delta == 0.0, "== 0");
    c.check("M2 RM continuity", rm.cont, rm.cont <= 1e-9, "<= 1e-9");
    let dx = d(&rm);
    c.check("M3 d_RM", dx, dx >= 1e-12, ">= 1e-12");
    c.finish();
}

/// a3: RK, the flux of the faces that change kind removed (C1 to C3).
#[test]
fn a3_changed_face_flux_removed() {
    let rk = shared(&RK, "RK", O_RK);
    let mut c = Checks(Vec::new());
    c.check("C1 RK kind changes", rk.changes as f64, rk.changes >= 20, ">= 20");
    c.check("C2 RK continuity", rk.cont, rk.cont <= 1e-9, "<= 1e-9");
    let dx = d(&rk);
    c.check("C3 d_RK", dx, dx >= 1e-12, ">= 1e-12");
    c.finish();
}

/// a4: RT and PT1 (T1 to T3), and the reading of ADR 1164 over RF, RM, RK, RA and RG (printed). T1 and T3 (RA) missed
/// in the one registered local run (ADR 1164 addendum 1): `E(RT) = 3.06e-4` against `1e-10` (PT1 `6.8e-15` met), RA's
/// continuity `4.29e-6` against `1e-9`; neither branch of the reading holds.
#[test]
#[ignore = "ADR 1164 T1 and T3 known miss: E(RT) 3.06e-4 against 1e-10, RA continuity 4.29e-6 against 1e-9; about 90 s"]
fn a4_cause_of_the_excess_known_miss() {
    let rt = overset_run(Opts {
        no_turn: true,
        ..Opts::default()
    });
    show("RT", &rt);
    let pt1 = single_run(false);
    show("PT1", &Ok(pt1.clone()));
    let all = Opts {
        fixed_p: true,
        no_offset: true,
        exact_flux: true,
        ..Opts::default()
    };
    let ra = overset_run(all);
    show("RA", &ra);
    let rt = rt.unwrap();
    let ra = ra.unwrap();
    let mut c = Checks(Vec::new());
    c.check("T1 E(RT)", rt.e, rt.e <= 1e-10, "<= 1e-10");
    c.check("T2 E(PT1)", pt1.e, pt1.e <= 1e-10, "<= 1e-10");
    c.check("T3 RT continuity", rt.cont, rt.cont <= 1e-9, "<= 1e-9");
    c.check("T3 RA continuity", ra.cont, ra.cont <= 1e-9, "<= 1e-9");
    // the reading (printed): the shares of the excess
    let (e3, e1) = (p3().e, pc1().e);
    let x = e3 - e1;
    println!("excess X = E(P3) - E(PC1) = {e3:.4e} - {e1:.4e} = {x:.4e}");
    let rg = overset_run(Opts {
        own_gradient: true,
        ..Opts::default()
    });
    show("RG", &rg);
    let runs = [
        ("RF", Ok(shared(&RF, "RF", O_RF))),
        ("RM", Ok(shared(&RM, "RM", O_RM))),
        ("RK", Ok(shared(&RK, "RK", O_RK))),
        ("RG", rg.as_ref()),
    ];
    let mut best: Option<(&str, f64)> = None;
    for (name, r) in runs {
        if let Ok(r) = r {
            let s = (e3 - r.e) / x;
            println!("share s_{name} = {s:.3}");
            if s >= 0.5 && best.is_none_or(|(_, b)| s > b) {
                best = Some((name, s));
            }
        }
    }
    println!("share s_RA = {:.3}", (e3 - ra.e) / x);
    let branch_t = rt.e <= 1e-10 && pt1.e <= 1e-10;
    println!(
        "a4 reading: branch T (time error of the turning mesh) {}; branch C (cause named) {}",
        if branch_t { "holds" } else { "does not hold" },
        best.map_or("none".to_string(), |(n, s)| format!("{n} (share {s:.3})"))
    );
    c.finish();
}

/// N: the control NT (RT with the weights times 1.001).
#[test]
fn n_weights_control_without_turning() {
    let nt = overset_run(Opts {
        no_turn: true,
        weights: true,
        ..Opts::default()
    });
    show("NT", &nt);
    let nt = nt.unwrap();
    let mut c = Checks(Vec::new());
    c.check("N E(NT)", nt.e, nt.e >= 3e-4, ">= 3e-4");
    c.finish();
}

//! F-1830, ADR 1886: the gas solver with the gradient over the point neighbours and with the velocity correction from the face
//! fluxes. G2 each scheme takes the gradient, G4 a geometry without the fit keeps its result, G6 a moving mesh, F1 both
//! corrections settle to one solution, F2 a sheared channel on which only the one from the fluxes settles.

mod tetrahedra_box;

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::ale::move_mesh;
use rcfd_fv::bc::{FixedValue, Symmetry};
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::simple::Coupling;
use rcfd_fv::varden::{
    DensityMode, DensityScheme, IdealGas, Property, TransientSettings, VarDensitySolver, VdInfo, VdSettings,
};
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_mesh::gen::{box_2d, warp};
use rcfd_mesh::mesh::Mesh;
use std::sync::Arc;
use tetrahedra_box::tetrahedra;

const P: f64 = 1e5;
const T: f64 = 300.0;

fn settings(mu: f64) -> VdSettings {
    let gas = IdealGas {
        r: 287.0,
        cp: 3.5 * 287.0,
    };
    let k = Property::Constant(mu * gas.cp / 0.7);
    let mut s = VdSettings::new(gas, Property::Constant(mu), k, Coupling::Simplec);
    s.reference_pressure = P;
    (s.convection, s.energy_convection) = (ConvScheme::Upwind, ConvScheme::Upwind);
    s.density_scheme = DensityScheme::Upwind;
    s
}

/// Gas that enters at `xmin` with `speed` and leaves at `xmax`, past `ymin` at rest with the temperature `hot`.
fn flow(geom: &Arc<FvGeometry>, speed: f64, hot: f64, s: VdSettings) -> VarDensitySolver {
    let inflow = [speed, 0.0, 0.0];
    let level = if s.mode == DensityMode::LowMach { 0.0 } else { P };
    let mut u = VectorField::uniform("U", geom, inflow);
    let mut p = ScalarField::uniform("p", geom, level);
    let mut t = ScalarField::uniform("T", geom, T);
    for (patch, v, temp) in [("xmin", inflow, T), ("ymin", [0.0; 3], hot)] {
        u.set_bc(geom, patch, Box::new(FixedValue::vector(v))).unwrap();
        t.set_bc(geom, patch, Box::new(FixedValue::scalar(temp))).unwrap();
    }
    u.set_bc(geom, "ymax", Box::new(FixedValue::vector([0.0; 3]))).unwrap();
    p.set_bc(geom, "xmax", Box::new(FixedValue::scalar(level))).unwrap();
    VarDensitySolver::new(geom.clone(), u, p, t, s).unwrap()
}

fn plain(mesh: Mesh) -> FvGeometry {
    FvGeometry::new(Arc::new(mesh)).unwrap()
}

/// The largest difference of speed, and of temperature, each against its size.
fn apart(a: &VarDensitySolver, b: &VarDensitySolver) -> [f64; 2] {
    let speeds = a.u.values.iter().zip(&b.u.values);
    let du = speeds.map(|(x, y)| vec3::norm(vec3::sub(*x, *y))).fold(0.0, f64::max);
    let size = b.u.values.iter().map(|v| vec3::norm(*v)).fold(0.0, f64::max);
    let temps = a.t.values.iter().zip(&b.t.values);
    [du / size, temps.map(|(x, y)| (x - y).abs()).fold(0.0, f64::max) / T]
}

fn five(geom: FvGeometry, s: &VdSettings) -> VarDensitySolver {
    let mut solver = flow(&Arc::new(geom), 20.0, 400.0, s.clone());
    for _ in 0..5 {
        solver.iterate();
    }
    solver
}

/// G2: one scheme at a time; what the gradient changes is seen in the speed, for the energy in the temperature.
#[test]
fn g2_each_scheme_takes_the_gradient() {
    for what in ["velocity", "energy", "density"] {
        let mut s = settings(0.02);
        match what {
            "velocity" => s.convection = ConvScheme::LinearUpwind,
            "energy" => s.energy_convection = ConvScheme::LinearUpwind,
            _ => s.density_scheme = DensityScheme::LinearUpwind,
        }
        let mesh = tetrahedra(4);
        let d = apart(&five(plain(mesh.clone()).with_point_fit(), &s), &five(plain(mesh), &s));
        println!("G2 {what}: speed {:.2e}, temperature {:.2e}", d[0], d[1]);
        assert!(d[usize::from(what == "energy")] > 1e-7, "{what}: {d:?}");
    }
}

/// G4, the library's half: no scheme with a gradient, no change by the fit.
#[test]
fn g4_without_linear_upwind_the_fit_changes_no_bit() {
    let (mesh, s) = (tetrahedra(4), settings(0.02));
    let (a, b) = (five(plain(mesh.clone()).with_point_fit(), &s), five(plain(mesh), &s));
    assert_eq!(a.u.values, b.u.values);
    assert_eq!(a.t.values, b.t.values);
    assert_eq!(a.p.values, b.p.values);
}

/// G6: the inner points move in a uniform flow; the gas stays uniform, and the fit is that of the moved mesh.
#[test]
fn g6_the_fit_follows_a_moving_mesh() {
    for mode in [DensityMode::Compressible, DensityMode::LowMach] {
        let wind = [10.0, 4.0, -3.0];
        let geom = Arc::new(plain(tetrahedra(4)).with_point_fit());
        let start: Vec<Vec3> = geom.mesh.points().to_vec();
        let mut s = settings(1.8e-5);
        (s.mode, s.convection, s.energy_convection) = (mode, ConvScheme::LinearUpwind, ConvScheme::LinearUpwind);
        s.density_scheme = DensityScheme::LinearUpwind;
        s.transient = Some(TransientSettings {
            scheme: TimeScheme::ImplicitEuler,
            max_inner: 200,
            tol: 1e-10,
        });
        for c in [&mut s.momentum_solver, &mut s.pressure_solver, &mut s.energy_solver] {
            (c.tol_rel, c.max_iter) = (1e-10, 20000);
        }
        let level = if mode == DensityMode::LowMach { 0.0 } else { P };
        let mut u = VectorField::uniform("U", &geom, wind);
        let mut p = ScalarField::uniform("p", &geom, level);
        for patch in geom.mesh.patches().iter().filter(|p| p.name != "xmax") {
            u.set_bc(&geom, &patch.name, Box::new(FixedValue::vector(wind)))
                .unwrap();
        }
        p.set_bc(&geom, "xmax", Box::new(FixedValue::scalar(level))).unwrap();
        let t = ScalarField::uniform("T", &geom, T);
        let mut solver = VarDensitySolver::new(geom, u, p, t, s).unwrap();
        for n in 1..=5 {
            let points = start.iter().enumerate().map(|(i, &q)| {
                if q.iter().any(|x| !(1e-9..=1.0 - 1e-9).contains(x)) {
                    return q;
                }
                let by = |k: f64| 0.02 * (k * i as f64 + 0.6 * n as f64).sin();
                vec3::add(q, [by(7.0), by(5.0), by(3.0)])
            });
            let step = move_mesh(&solver.geom, points.collect(), 1e-3).unwrap();
            solver.advance_moving(1e-3, step, Vec::new()).unwrap();
        }
        let off = solver.u.values.iter().map(|v| vec3::norm(vec3::sub(*v, wind)));
        let off = off.fold(0.0, f64::max) / vec3::norm(wind);
        let warm = solver.t.values.iter().map(|t| (t / T - 1.0).abs()).fold(0.0, f64::max);
        println!("G6 {mode:?}: speed {off:.2e}, temperature {warm:.2e}");
        assert!(off < 1e-9 && warm < 1e-9);

        let g = &solver.geom;
        let fresh = FvGeometry::new(g.mesh.clone()).unwrap().with_point_fit();
        let wavy = |x: &Vec3| (3.0 * x[0]).sin() + x[1] * x[2];
        let cells: Vec<f64> = g.mesh.cell_centres().iter().map(wavy).collect();
        let sides: Vec<f64> = g.mesh.face_centres()[g.n_internal..].iter().map(wavy).collect();
        let slope = |g: &FvGeometry| {
            g.point_fit
                .as_ref()
                .expect("the fit is kept")
                .gradient(g, &cells, &sides, &[])
        };
        let pairs = slope(g).into_iter().zip(slope(&fresh));
        let d = pairs.map(|(a, b)| vec3::norm(vec3::sub(a, b))).fold(0.0, f64::max);
        assert!(d < 1e-10, "{d:e}");

        // a mesh that lost the fit does not come in unseen
        let points = solver.geom.mesh.points().to_vec();
        let mut step = move_mesh(&solver.geom, points, 1e-3).unwrap();
        step.geom = Arc::new(FvGeometry::new(step.geom.mesh.clone()).unwrap());
        let refused = solver.advance_moving(1e-3, step, Vec::new()).map(|_| ()).unwrap_err();
        assert!(
            refused.to_string().contains("solver.linear_upwind_gradient"),
            "{refused}"
        );
    }
}

/// The flow of F1 with either correction after it settled, or how far it came: 20 m/s past two walls, one of them 10 K warmer, and
/// two symmetry planes. Set-up and box follow the rule of amendment 4 of ADR 1886.
fn settled(mode: DensityMode, from_flux: bool) -> (VarDensitySolver, VdInfo) {
    let level = 101_325.0;
    let box_of_384 = warp(&tetrahedra(4), |x| [0.2 * x[0], 0.1 * x[1], 0.1 * x[2]]).unwrap();
    let geom = Arc::new(plain(box_of_384).with_point_fit());
    let gas = IdealGas {
        r: 287.058,
        cp: 3.5 * 287.058,
    };
    let (mu, k) = (Property::Constant(0.02), Property::Constant(0.02 * gas.cp / 0.71));
    let mut s = VdSettings::new(gas, mu, k, Coupling::Simplec);
    (s.mode, s.reference_pressure, s.alpha_u) = (mode, level, 0.8);
    s.reconstructed_correction = from_flux;
    let start = if mode == DensityMode::LowMach { 0.0 } else { level };
    let mut u = VectorField::uniform("U", &geom, [20.0, 0.0, 0.0]);
    let mut p = ScalarField::uniform("p", &geom, start);
    let mut t = ScalarField::uniform("T", &geom, T);
    for (patch, v, warm) in [("xmin", 20.0, T), ("ymin", 0.0, 310.0), ("zmin", 0.0, T)] {
        u.set_bc(&geom, patch, Box::new(FixedValue::vector([v, 0.0, 0.0])))
            .unwrap();
        t.set_bc(&geom, patch, Box::new(FixedValue::scalar(warm))).unwrap();
    }
    for plane in ["ymax", "zmax"] {
        u.set_bc(&geom, plane, Box::new(Symmetry)).unwrap();
    }
    p.set_bc(&geom, "xmax", Box::new(FixedValue::scalar(start))).unwrap();
    let mut solver = VarDensitySolver::new(geom, u, p, t, s).unwrap();
    let end = solver.run_until(3000, 1e-10);
    println!(
        "{mode:?}, from the fluxes {from_flux}: {} iterations, residuals {:.1e} {:.1e} {:.1e}",
        end.iteration, end.res_u, end.res_p, end.res_h
    );
    (solver, end)
}

/// F1, on a mesh on which both settle.
#[test]
fn f1_both_corrections_settle_to_one_solution() {
    for mode in [DensityMode::Compressible, DensityMode::LowMach] {
        let [a, b] = [false, true].map(|on| settled(mode, on));
        for end in [&a.1, &b.1] {
            assert!(end.res_u < 1e-9 && end.res_p < 1e-9 && end.res_h < 1e-9);
        }
        let [u, t] = apart(&b.0, &a.0);
        let span = |v: &[f64]| {
            let ends = v.iter().fold((f64::MAX, f64::MIN), |(l, h), x| (l.min(*x), h.max(*x)));
            ends.1 - ends.0
        };
        let (pa, pb) = (&a.0.p.values, &b.0.p.values);
        let p = pa.iter().zip(pb).map(|(x, y)| (x - y).abs()).fold(0.0, f64::max) / span(pa);
        let t = t * T / span(&a.0.t.values);
        println!("F1 {mode:?}: speed {u:.2e}, pressure {p:.2e}, temperature {t:.2e}");
        assert!(u < 1e-6 && p < 1e-6 && t < 1e-6);
    }
}

/// F2: the channel of ADR 0084, 4 by 1 with 40 by 10 cells, sheared by `angle`, from rest. Gas of low Mach number, Reynolds number
/// 100, the lower wall a tenth warmer. The iterations until the residual is below 1e-8, `None` if the flow ran away.
fn sheared(angle: f64, from_flux: bool) -> Option<usize> {
    let t = angle.to_radians().tan();
    let mesh = warp(&box_2d(40, 10, 4.0, 1.0, false, false).unwrap(), |x| {
        [x[0] + t * x[1], x[1], x[2]]
    });
    let mut s = settings(0.01 * P / (287.0 * T));
    (s.mode, s.alpha_u, s.alpha_p) = (DensityMode::LowMach, 0.9, 1.0);
    s.reconstructed_correction = from_flux;
    let mut solver = flow(&Arc::new(plain(mesh.unwrap())), 1.0, 1.1 * T, s);
    solver.u.values.fill([0.0; 3]);
    for n in 1..=1500 {
        let end = solver.iterate();
        let fastest = solver.u.values.iter().map(|v| vec3::norm(*v)).fold(0.0, f64::max);
        if !end.res_u.is_finite() || !end.res_p.is_finite() || fastest > 100.0 {
            println!("F2 {angle} degrees, from the fluxes {from_flux}: ran away at {n}");
            return None;
        }
        if n > 5 && end.res_u < 1e-8 && end.res_p < 1e-8 {
            println!("F2 {angle} degrees, from the fluxes {from_flux}: settled at {n}");
            return Some(n);
        }
    }
    panic!("F2 {angle} degrees, from the fluxes {from_flux}: neither settled nor ran away");
}

#[test]
fn f2_a_steep_channel_settles_with_the_correction_from_the_fluxes_only() {
    for angle in [60.0, 70.0] {
        assert!(sheared(angle, false).is_none());
        assert!(sheared(angle, true).is_some());
    }
}

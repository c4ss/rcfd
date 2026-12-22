//! F-323 (ADR 1338): the momentum of a droplet breakup returned to the gas (`Tracker::return_breakup_momentum`).
//! The limits are those registered in ADR 1338 before this file was written. The spray is scenario SP of ADR 0224 as
//! `droplet_exchange_f323.rs` runs it (DX6); the balances are summed by this file's own code. Run in release.

use rcfd_mesh::gen::{box_mesh, Grading};
use rcfd_particles::*;
use std::f64::consts::PI;
use std::sync::Arc;

type V3 = [f64; 3];

fn vnorm(a: V3) -> f64 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}

fn vsum(v: &[V3]) -> V3 {
    let mut s = [0.0; 3];
    for a in v {
        for k in 0..3 {
            s[k] += a[k];
        }
    }
    s
}

fn total(v: &[f64]) -> f64 {
    v.iter().sum()
}

/// Data E of ADR 0224.
const RHO_L: f64 = 700.0;
const C_L: f64 = 2200.0;
const LV: f64 = 3.2e5;
const TB: f64 = 371.5;
const PB: f64 = 101_325.0;
const P: f64 = 101_325.0;
const WF: f64 = 0.1;
const WB: f64 = 0.029;
const RHO: f64 = 0.5;
const MU: f64 = 3e-5;
const LAM: f64 = 0.05;
const CPM: f64 = 1100.0;
const CPV: f64 = 2500.0;
const DIFF: f64 = 3e-5;
const DMIN: f64 = 1e-7;

fn spec_e() -> EvaporationSpec {
    EvaporationSpec {
        latent_heat: LV,
        boiling_temperature: TB,
        boiling_pressure: PB,
        pressure: P,
        vapour_molar_mass: WF,
        gas_molar_mass: WB,
        diffusivity: DIFF,
        vapour_cp: CPV,
        min_diameter: DMIN,
        max_step_fraction: 0.1,
    }
}

fn liquid(tr: &Tracker) -> f64 {
    tr.particles
        .iter()
        .map(|p| p.parcel * (PI * p.rho / 6.0) * p.d * p.d * p.d)
        .sum()
}

fn sp_injectors() -> [InjectorSpec; 2] {
    [
        InjectorSpec {
            name: "a".into(),
            kind: InjKind::Point([0.005, 0.012, 0.012]),
            rate: 2e4,
            t_start: 0.0,
            t_end: 0.004,
            velocity: VelMode::Given([0.0; 3]),
            dist: SizeDist::Constant(4e-4),
            density: RHO_L,
            parcel_count: 20.0,
            seed: 21,
        },
        InjectorSpec {
            name: "b".into(),
            kind: InjKind::Point([0.005, 0.008, 0.008]),
            rate: 2e4,
            t_start: 0.001,
            t_end: 0.005,
            velocity: VelMode::Given([0.0; 3]),
            dist: SizeDist::Constant(3e-5),
            density: RHO_L,
            parcel_count: 1000.0,
            seed: 22,
        },
    ]
}

/// The tracker of scenario SP with evaporation, TAB breakup and the droplet record; `back` returns the momentum of the breakups.
fn sp_tracker(back: bool) -> (Tracker, Vec<V3>) {
    let mesh = Arc::new(box_mesh([8, 2, 2], [0.08, 0.02, 0.02], [Grading::Uniform; 3]).unwrap());
    let opts = Options {
        drag: DragLaw::SchillerNaumann,
        scheme: Scheme::Analytic,
        interp: Interp::CellCentre,
        gravity: [0.0, 0.0, -9.81],
        default_wall: WallAction::Reflect(0.8),
        ..Options::default()
    };
    let overrides = [
        ("xmax".to_string(), WallAction::Escape),
        ("zmin".to_string(), WallAction::Stick),
    ];
    let mut tr = Tracker::new(mesh.clone(), opts, &overrides).unwrap();
    for (spec, t) in sp_injectors().iter().zip([300.0, 320.0]) {
        tr.add_injector(spec.clone()).unwrap();
        tr.set_injector_ext(
            &spec.name,
            InjectorExt {
                cone: None,
                mass_flow: None,
                temperature: Some(t),
            },
        )
        .unwrap();
    }
    let xc: Vec<f64> = mesh.cell_centres().iter().map(|c| c[0]).collect();
    tr.set_thermal(Thermal {
        cp_p: C_L,
        k_f: LAM,
        cp_f: CPM,
        t_fluid: xc.iter().map(|x| 700.0 + 1250.0 * x).collect(),
    })
    .unwrap();
    tr.set_evaporation(spec_e(), xc.iter().map(|x| 0.05 * x / 0.08).collect())
        .unwrap();
    tr.set_breakup(BreakupSpec::tab(0.01, 4e-4, 31)).unwrap();
    tr.enable_droplet_exchange();
    if back {
        tr.return_breakup_momentum(true);
    }
    let u = vec![[30.0, 0.0, -2.0]; mesh.n_cells()];
    (tr, u)
}

fn sp_flow(u: &[V3]) -> Flow<'_> {
    Flow {
        u,
        grad: None,
        rho: RHO,
        mu: MU,
    }
}

/// Residuals of mass, momentum (without any breakup term) and energy, each over the largest term of its sum. `m` and `e` were
/// injected, at rest.
fn residuals(tr: &Tracker, m: f64, e: f64) -> [f64; 3] {
    let cpl = tr.coupling().unwrap();
    let (liq, vap) = (liquid(tr), total(&cpl.vapour_mass));
    let rm = (liq + vap - m).abs() / m;
    let (mut pp, mut ep) = ([0.0; 3], 0.0);
    for (i, p) in tr.particles.iter().enumerate() {
        let mp = p.parcel * (PI * p.rho / 6.0) * p.d * p.d * p.d;
        for k in 0..3 {
            pp[k] += mp * p.v[k];
        }
        ep += 0.5 * mp * vnorm(p.v) * vnorm(p.v) + mp * C_L * tr.temperature(i);
    }
    let (sd, sv) = (vsum(&cpl.impulse), vsum(&cpl.vapour_impulse));
    let (g, w) = (cpl.gravity_impulse, cpl.wall_impulse);
    let res = [0, 1, 2].map(|k| pp[k] + sd[k] + sv[k] - g[k] - w[k]);
    let scale = [pp, sd, sv, g, w].iter().map(|x| vnorm(*x)).fold(0.0, f64::max);
    let terms = [
        ep,
        total(&cpl.energy_mech),
        total(&cpl.energy_heat),
        total(&cpl.vapour_kinetic),
        total(&cpl.vapour_enthalpy),
        -cpl.gravity_work,
        -cpl.wall_energy,
        -cpl.breakup_energy,
        -e,
    ];
    let e_scale = terms.iter().map(|x| x.abs()).fold(0.0, f64::max);
    [rm, vnorm(res) / scale, total(&terms).abs() / e_scale]
}

/// R1, R2, R3, R6, R7 and N1.
#[test]
fn spray_momentum_is_conserved_without_a_breakup_residual() {
    let (mut on, u) = sp_tracker(true);
    let (mut off, _) = sp_tracker(false);
    let inj = sp_injectors();
    let m_a = 20.0 * (PI * RHO_L / 6.0) * 4e-4f64.powi(3);
    let m_b = 1000.0 * (PI * RHO_L / 6.0) * 3e-5f64.powi(3);
    let mut worst = [0.0f64; 3];
    for step in 1..=300 {
        on.advance(&sp_flow(&u), 1e-4).unwrap();
        off.advance(&sp_flow(&u), 1e-4).unwrap();
        let t = step as f64 * 1e-4;
        let (na, nb) = (inj[0].emitted_by(t) as f64, inj[1].emitted_by(t) as f64);
        let (m, e) = (na * m_a + nb * m_b, na * m_a * C_L * 300.0 + nb * m_b * C_L * 320.0);
        let r = residuals(&on, m, e);
        for k in 0..3 {
            worst[k] = worst[k].max(r[k]);
        }
    }
    let control = residuals(
        &off,
        inj[0].emitted_by(0.03) as f64 * m_a + inj[1].emitted_by(0.03) as f64 * m_b,
        1.0,
    )[1];
    let events = on.breakup().unwrap().events();
    let (c_on, c_off) = (on.coupling().unwrap(), off.coupling().unwrap());
    let (s_on, s_off) = (vsum(&c_on.impulse), vsum(&c_off.impulse));
    let r7 = vnorm([0, 1, 2].map(|k| s_on[k] - s_off[k] + c_off.breakup_impulse[k])) / vnorm(s_off);
    let same = on.fingerprint() == off.fingerprint();
    println!(
        "R1 momentum {:.2e}; R2 mass {:.2e}, energy {:.2e}; R3 {events} breakups, residual {:?}; R6 parcels equal: {same}; R7 {r7:.2e}; N1 without the setting {control:.3e}",
        worst[1], worst[0], worst[2], c_on.breakup_impulse
    );
    assert!(worst[1] <= 1e-10, "R1 momentum: {:e}", worst[1]);
    assert!(worst[0] <= 1e-10 && worst[2] <= 1e-10, "R2: {worst:?}");
    assert!(events >= 80, "R3 breakups: {events}");
    assert!(c_on.breakup_impulse.iter().all(|x| x.to_bits() == 0), "R3 residual");
    assert!(same, "R6 the setting changes the parcels");
    assert!(r7 <= 1e-10, "R7: {r7:e}");
    assert!(control >= 1e-5, "N1 the control must miss: {control:e}");
}

/// One drop that breaks up once without drag (BX1 of ADR 0230) in a unit cube of `n^3` cells; returns the tracker, the cell of the
/// parcel before the step of the breakup and the cell volumes.
fn one_breakup(n: usize, back: bool) -> (Tracker, usize, Vec<f64>) {
    let (sigma, rho_g, d0, we) = (0.02, 1.0, 2e-4, 1000.0f64);
    let mesh = Arc::new(box_mesh([n; 3], [1.0; 3], [Grading::Uniform; 3]).unwrap());
    let opts = Options {
        drag: DragLaw::None,
        scheme: Scheme::Analytic,
        interp: Interp::CellCentre,
        gravity: [0.0; 3],
        ..Options::default()
    };
    let mut tr = Tracker::new(mesh.clone(), opts, &[]).unwrap();
    tr.add_injector(InjectorSpec {
        name: "d".into(),
        kind: InjKind::Point([0.7, 0.3, 0.6]),
        rate: 1e5,
        t_start: 0.0,
        t_end: 1e-5,
        velocity: VelMode::Given([0.0; 3]),
        dist: SizeDist::Constant(d0),
        density: RHO_L,
        parcel_count: 100.0,
        seed: 3,
    })
    .unwrap();
    tr.set_breakup(BreakupSpec::tab(sigma, 0.0, 7)).unwrap();
    tr.enable_droplet_exchange();
    tr.return_breakup_momentum(back);
    let u = vec![[(we * sigma / (rho_g * 0.5 * d0)).sqrt(), 0.0, 0.0]; mesh.n_cells()];
    let flow = Flow {
        u: &u,
        grad: None,
        rho: rho_g,
        mu: 1.8e-5,
    };
    let mut cell = usize::MAX;
    for _ in 0..60 {
        let before = tr.particles.first().map(|p| p.cell);
        let had = tr.breakups(0).0;
        tr.advance(&flow, 1e-5).unwrap();
        if had == 0 && tr.breakups(0).0 == 1 {
            cell = before.unwrap_or(tr.particles[0].cell);
        }
    }
    assert_eq!(tr.breakups(0).0, 1, "one breakup");
    (tr, cell, mesh.cell_volumes().to_vec())
}

/// R4 and R5.
#[test]
fn one_breakup_charges_the_cell_it_happens_in() {
    let (tr, _, vol) = one_breakup(1, true);
    let p = &tr.particles[0];
    let m = p.parcel * (PI * p.rho / 6.0) * p.d * p.d * p.d;
    let cpl = tr.coupling().unwrap();
    let dt = 6e-4;
    let src = cpl.droplet_sources(&vol, dt).momentum[0];
    let e_imp = vnorm([0, 1, 2].map(|k| cpl.impulse[0][k] + m * p.v[k])) / (m * vnorm(p.v));
    let e_src = vnorm([0, 1, 2].map(|k| src[k] * vol[0] * dt + m * p.v[k])) / (m * vnorm(p.v));

    let (on, cell, _) = one_breakup(2, true);
    let (off, _, _) = one_breakup(2, false);
    let b = off.coupling().unwrap().breakup_impulse;
    let imp = &on.coupling().unwrap().impulse;
    let right = (0..3).all(|k| imp[cell][k].to_bits() == (0.0 - b[k]).to_bits()) && vnorm(b) > 0.0;
    let others = imp
        .iter()
        .enumerate()
        .all(|(c, v)| c == cell || v.iter().all(|x| x.to_bits() == 0));
    println!("R4 impulse {e_imp:.2e}, source {e_src:.2e}; R5 cell {cell}: charged {right}, the other 7 zero {others}");
    assert!(e_imp <= 1e-12 && e_src <= 1e-12, "R4: {e_imp:e} {e_src:e}");
    assert!(right && others, "R5: {imp:?}");
}

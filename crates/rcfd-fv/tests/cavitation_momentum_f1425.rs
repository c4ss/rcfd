//! ADR 1542 (F-1425): the mass imbalance that the momentum equation of a cavitating cell carries, `rhobar div phi` with `rhobar` the
//! mean density at the starts of the sub-steps of the phase fraction. The limits are those registered in ADR 1542 before any code.

use rcfd_fv::cavitation::Cavitation;
use rcfd_fv::vof::{AlphaTransport, VofSolver};

/// The venturi of ADR 0056 (its check N5), as in `cavitating_venturi.rs`.
mod plane {
    use rcfd_fv::cavitation::Cavitation;
    use rcfd_fv::vof::{VofSettings, VofSolver};
    use rcfd_fv::{FixedValue, FvGeometry, ScalarField, VectorField, ZeroGradient};
    use rcfd_mesh::gen::{box_2d, warp};
    use std::sync::Arc;

    const NX: usize = 80;
    const NY: usize = 20;
    const L: f64 = 0.2;
    const H: f64 = 0.02;
    pub const RHO_L: f64 = 1000.0;
    pub const RHO_V: f64 = 0.02;
    pub const P_SAT: f64 = 2339.0;
    const P_OUT: f64 = 9000.0;
    const U_IN: f64 = 2.5;

    fn height(x: f64) -> f64 {
        let blend = |a: f64, b: f64| 0.5 * (1.0 - (std::f64::consts::PI * ((x - a) / (b - a)).clamp(0.0, 1.0)).cos());
        // 0.02 at the inlet, 0.01 in the throat, 0.02 at the outlet
        H - 0.01 * blend(0.05, 0.09) + 0.01 * blend(0.11, 0.19)
    }

    pub fn solver(cav: Option<Cavitation>, inlet_factor: f64, set: impl Fn(&mut VofSettings)) -> VofSolver {
        let mesh = box_2d(NX, NY, L, H, false, false).unwrap();
        let mesh = Arc::new(warp(&mesh, |p| [p[0], p[1] * height(p[0]) / H, p[2]]).unwrap());
        let geom = Arc::new(FvGeometry::new(mesh).unwrap());
        let mut u = VectorField::uniform("U", &geom, [U_IN * inlet_factor, 0.0, 0.0]);
        u.set_bc(
            &geom,
            "xmin",
            Box::new(FixedValue::vector([U_IN * inlet_factor, 0.0, 0.0])),
        )
        .unwrap();
        for p in ["ymin", "ymax"] {
            u.set_bc(&geom, p, Box::new(FixedValue::vector([0.0; 3]))).unwrap();
        }
        u.set_bc(&geom, "xmax", Box::new(ZeroGradient)).unwrap();
        let mut p_rgh = ScalarField::uniform("p_rgh", &geom, P_OUT);
        p_rgh
            .set_bc(&geom, "xmax", Box::new(FixedValue::scalar(P_OUT)))
            .unwrap();
        let alpha = ScalarField::uniform("alpha", &geom, 1.0);
        let mut s = VofSettings::new([RHO_L, RHO_V], [1e-3, 1e-5]);
        s.n_correctors = 3;
        s.cavitation = cav;
        set(&mut s);
        VofSolver::new(geom, u, p_rgh, alpha, s).unwrap()
    }
}

fn cavitation() -> Cavitation {
    Cavitation {
        liquid_phase: 1,
        p_sat: plane::P_SAT,
        n0: 1e11,
        r_nucleus: 1e-5,
        f_vap: 1.0,
        f_cond: 1.0,
    }
}

/// The four runs of ADR 1525 that were lost: name, chord, relative change of the inlet speed, last step before the change.
const STARTS: [(&str, bool, f64, usize); 4] = [
    ("R1", true, 0.0, 1480),
    ("R2", false, 1e-9, 1485),
    ("R3", true, 1e-9, 1480),
    ("R4", true, 1e-5, 1470),
];

fn start(chord: bool, change: f64, steps: usize) -> VofSolver {
    let mut s = plane::solver(Some(cavitation()), 1.0 + change, |s| {
        s.cavitation_band_law = true;
        s.cavitation_collapse_chord = chord;
    });
    for _ in 0..steps {
        s.step(5e-5).unwrap();
    }
    s
}

/// The net flux of `flux` out of each cell.
fn net(s: &VofSolver, flux: &[f64]) -> Vec<f64> {
    let (g, mut out) = (&s.geom, vec![0.0; s.geom.n_cells()]);
    for f in (0..g.mesh.n_faces()).filter(|&f| !g.empty[f]) {
        out[g.mesh.owner()[f]] += flux[f];
        if f < g.n_internal {
            out[g.mesh.neighbour()[f]] -= flux[f];
        }
    }
    out
}

/// The transport of the next step of `s`, repeated from outside: the number of sub-steps, and of each cell the imbalance from its
/// parts, `rho_0 D` and `rhobar D`, kg/s.
fn imbalance(s: &VofSolver, dt: f64) -> (usize, Vec<[f64; 3]>) {
    let new = || {
        let tr = &s.transport;
        let mut t = AlphaTransport::new(s.geom.clone(), tr.alpha.clone(), tr.c_alpha, tr.courant_max);
        t.advective = true;
        t
    };
    let (mut whole, mut parts) = (new(), new());
    let info = whole.advance(&s.phi, dt).unwrap();
    let mut mean = vec![0.0; s.geom.n_cells()];
    // one call per sub-step; the large Courant limit keeps each call at one
    parts.courant_max = 1e9;
    for _ in 0..info.n_sub {
        for (m, a) in mean.iter_mut().zip(&parts.alpha.values) {
            *m += a / info.n_sub as f64;
        }
        assert_eq!(parts.advance(&s.phi, dt / info.n_sub as f64).unwrap().n_sub, 1);
    }
    let [r1, r2] = s.settings.rho;
    let rho = |a: f64| r2 + (r1 - r2) * a;
    let rho_phi: Vec<f64> = (s.phi.iter().zip(&info.alpha_phi))
        .map(|(p, a)| r2 * p + (r1 - r2) * a)
        .collect();
    let (mass, volume) = (net(s, &rho_phi), net(s, &s.phi));
    let vol = s.geom.mesh.cell_volumes();
    let rows = (0..mean.len()).map(|c| {
        let (a0, a1) = (s.transport.alpha.values[c], whole.alpha.values[c]);
        [
            (rho(a1) - rho(a0)) * vol[c] / dt + mass[c],
            rho(a0) * volume[c],
            rho(mean[c]) * volume[c],
        ]
    });
    (info.n_sub, rows.collect())
}

/// The largest difference of column 0 and column `k` over the largest value of column `k`.
fn off(rows: &[[f64; 3]], k: usize) -> f64 {
    let top = rows.iter().fold(0.0f64, |m, r| m.max(r[k].abs()));
    rows.iter().fold(0.0f64, |m, r| m.max((r[0] - r[k]).abs())) / top
}

#[test]
#[ignore = "E1 and E2 of ADR 1542: four starting states of ADR 1525, minutes"]
fn e1_e2_the_imbalance_is_the_mean_density_times_the_divergence() {
    let mut missed = Vec::new();
    for ((run, chord, change, steps), d2b) in STARTS.into_iter().zip([1.567e-2, 6.086e-2, 1.765e-2, 1.756e-2]) {
        let s = start(chord, change, steps - 1);
        let (n_sub, rows) = imbalance(&s, 5e-5);
        let (first, mean) = (off(&rows, 1), off(&rows, 2));
        println!("{run}: {n_sub} sub-steps; E1 with the mean density {mean:.3e}; E2 with the first density {first:.4e}, ADR 1525 had {d2b:.3e}");
        if mean > 1e-9 {
            missed.push(format!("E1 {run}"));
        }
        if n_sub != 2 || (first / d2b - 1.0).abs() > 1e-2 {
            missed.push(format!("E2 {run}"));
        }
    }
    assert!(missed.is_empty(), "{missed:?}");
}

/// K1: a duct of 20 cells whose one cavity cell the outlet pressure closes, with a uniform cross flow of 1 m/s in z on which nothing
/// acts (ADR 1542, amendment 2). Returns the largest change of that part and the share of vapour left after 20 steps.
fn uniform_across_a_closing_cavity(balance: bool, sub_steps: bool) -> (f64, f64) {
    use rcfd_fv::{FixedValue, FvGeometry, ScalarField, Symmetry, VectorField, ZeroGradient};
    use rcfd_mesh::gen::{box_mesh, Grading};
    let mesh = box_mesh([20, 1, 1], [1.0, 0.05, 0.05], [Grading::Uniform; 3]).unwrap();
    let geom = std::sync::Arc::new(FvGeometry::new(std::sync::Arc::new(mesh)).unwrap());
    let mut u = VectorField::uniform("U", &geom, [1.0, 0.0, 1.0]);
    for patch in ["xmin", "zmin", "zmax"] {
        u.set_bc(&geom, patch, Box::new(FixedValue::vector([1.0, 0.0, 1.0])))
            .unwrap();
    }
    u.set_bc(&geom, "xmax", Box::new(ZeroGradient)).unwrap();
    for patch in ["ymin", "ymax"] {
        u.set_bc(&geom, patch, Box::new(Symmetry)).unwrap();
    }
    let mut p = ScalarField::uniform("p_rgh", &geom, plane::P_SAT + 1e4);
    p.set_bc(&geom, "xmax", Box::new(FixedValue::scalar(plane::P_SAT + 2e4)))
        .unwrap();
    let mut alpha = ScalarField::uniform("alpha", &geom, 1.0);
    p.values[18] = plane::P_SAT;
    alpha.values[18] = 0.9;
    let mut set = rcfd_fv::vof::VofSettings::new([1000.0, 0.02], [1e-3, 1e-5]);
    set.cavitation = Some(cavitation());
    set.cavitation_band_law = true;
    set.cavitation_collapse_chord = true;
    set.cavitation_flux_law = true;
    set.open_inflow_alpha = Some(1.0);
    set.cavitation_momentum_balance = balance;
    let mut s = VofSolver::new(geom, u, p, alpha, set).unwrap();
    if sub_steps {
        s.transport.courant_max = 0.005;
    }
    let vapour = |s: &VofSolver| s.geom.mesh.total_volume() - s.transport.phase_volume();
    let (before, mut change) = (vapour(&s), 0.0f64);
    for _ in 0..20 {
        let n_sub = s.step(1e-3).unwrap().n_sub;
        assert_eq!(n_sub > 1, sub_steps, "{n_sub} sub-steps");
        change = s.u.values.iter().fold(change, |m, v| m.max((v[2] - 1.0).abs()));
    }
    (change, vapour(&s) / before)
}

#[test]
fn k1_a_phase_change_without_a_force_keeps_the_velocity() {
    for sub_steps in [false, true] {
        let (without, left) = uniform_across_a_closing_cavity(false, sub_steps);
        let (with, left_with) = uniform_across_a_closing_cavity(true, sub_steps);
        println!("K1, sub-steps {sub_steps}: change of u_z without {without:.3e}, with {with:.3e}; vapour left {left:.3} and {left_with:.3}");
        assert!(
            left <= 0.5 && left_with <= 0.5,
            "the cavity does not close: {left}, {left_with}"
        );
        assert!(without >= 1e-3, "{without:e}");
        assert!(with <= 1e-9, "sub-steps {sub_steps}: {with:e}");
    }
}

/// The largest speed, m/s; infinite if one is not a number.
fn fastest(s: &VofSolver) -> f64 {
    let speeds = s.u.values.iter().map(|v| v[0].hypot(v[1]));
    speeds.fold(0.0f64, |m, v| if v.is_nan() { f64::INFINITY } else { m.max(v) })
}

/// What a run of G1 or G2 gave.
struct Run {
    lost: Option<usize>,
    fastest: (f64, usize),
    worst: (f64, usize),
    above: usize,
    signs: usize,
}

/// ADR 0056's venturi, 6000 steps of 5e-5 s, as its check N5; `all` with the four switches of ADRs 1493, 1498, 1526 and 1525.
fn n5(all: bool, change: f64, balance: bool) -> Run {
    let mut s = plane::solver(Some(cavitation()), 1.0 + change, |s| {
        s.cavitation_band_law = all;
        s.cavitation_collapse_chord = all;
        s.cavitation_flux_law = all;
        s.open_inflow_alpha = all.then_some(1.0);
        s.cavitation_momentum_balance = balance;
    });
    let g = s.geom.clone();
    let mut r = Run {
        lost: None,
        fastest: (0.0, 0),
        worst: (0.0, 0),
        above: 0,
        signs: 0,
    };
    let (mut vapour, mut solves) = ((0.0f64, 0), 0);
    let t = std::time::Instant::now();
    for k in 1..=6000 {
        let Ok(info) = s.step(5e-5) else {
            r.lost = Some(k);
            break;
        };
        let speed = fastest(&s);
        if speed > r.fastest.0 {
            r.fastest = (speed, k);
        }
        r.above += usize::from(s.cav_disc > 1e-9);
        solves += s.cav_iters;
        let v = g.mesh.total_volume() - s.transport.phase_volume();
        if v > vapour.0 {
            vapour = (v, k);
        }
        let wrong = |(&m, &p): &(&f64, &f64)| (m > 0.0 && p >= plane::P_SAT) || (m < 0.0 && p <= plane::P_SAT);
        r.signs += s.mdot.iter().zip(&s.p).filter(wrong).count();
        let faces = (g.n_internal..g.mesh.n_faces()).filter(|&f| !g.empty[f]);
        let out: f64 = faces.map(|f| s.phi[f]).sum();
        let inlet = g.mesh.patch("xmin").unwrap().faces();
        let b = (out - info.volume_source).abs() / inlet.map(|f| s.phi[f]).sum::<f64>().abs();
        if k > 10 && b > r.worst.0 {
            r.worst = (b, k);
        }
    }
    println!(
        "G switches {all}, inlet {change:+.0e}, D1 {balance}: lost {:?}; fastest {:.2} m/s at {}; worst balance {:.3e} at {}; {} steps above 1e-9; {} wrong signs; most vapour {:.4e} m^3 at {}; {solves} re-linearisations, {:.0} s",
        r.lost, r.fastest.0, r.fastest.1, r.worst.0, r.worst.1, r.above, r.signs, vapour.0, vapour.1, t.elapsed().as_secs_f64()
    );
    r
}

/// What makes the run with D1 worse than the one without, by the rule of ADR 1542.
fn worse(what: &str, a: &Run, b: &Run) {
    let mut why = Vec::new();
    if a.lost.is_none() && b.lost.is_some() {
        why.push("lost");
    }
    if a.worst.0 <= 1e-6 && b.worst.0 > 1e-6 {
        why.push("balance");
    }
    if a.signs == 0 && b.signs > 0 {
        why.push("signs");
    }
    if b.fastest.0 > 1.1 * a.fastest.0 {
        why.push("speed");
    }
    if b.above > 24 && b.above > 2 * a.above {
        why.push("steps above 1e-9");
    }
    println!("VERDICT {what}: D1 worse by {why:?}");
}

#[test]
#[ignore = "K3 and G1 of ADR 1542: eight runs of the venturi of ADR 0056, many minutes"]
fn k3_g1_n5_with_the_other_switches() {
    let mut k3 = None;
    for change in [0.0, 1e-9, 1e-7, 1e-5] {
        let (a, b) = (n5(true, change, false), n5(true, change, true));
        worse(&format!("G1 {change:+.0e}"), &a, &b);
        k3.get_or_insert(b);
    }
    let b = k3.unwrap();
    assert!(b.lost.is_none() && b.worst.0 <= 1e-6, "K3 {:?} {:e}", b.lost, b.worst.0);
}

#[test]
#[ignore = "record G2 of ADR 1542: N5 with the other switches off, minutes"]
fn g2_n5_without_the_other_switches() {
    worse("G2", &n5(false, 0.0, false), &n5(false, 0.0, true));
}

#[test]
#[ignore = "record G3 of ADR 1542: the four starting states of ADR 1525, many minutes"]
fn g3_the_starting_states() {
    for (run, chord, change, steps) in STARTS {
        for liquid in [false, true] {
            let mut most = [0.0f64; 2];
            for balance in [false, true] {
                let mut s = start(chord, change, steps);
                s.settings.open_inflow_alpha = liquid.then_some(1.0);
                s.settings.cavitation_momentum_balance = balance;
                let (mut top, mut at) = (0.0f64, 0);
                for k in 1..=80 {
                    let ok = s.step(5e-5).is_ok();
                    let v = if ok { fastest(&s) } else { f64::INFINITY };
                    if v > top {
                        (top, at) = (v, k);
                    }
                    if v > 1e4 {
                        break;
                    }
                }
                println!(
                    "G3 {run}, liquid at the outlet {liquid}, D1 {balance}: largest speed {top:.3e} m/s at {at} of 80"
                );
                most[usize::from(balance)] = top;
            }
            let bad = (most[0] <= 35.0 && most[1] > 35.0) || most[1] > 1.1 * most[0];
            println!("VERDICT G3 {run}, liquid {liquid}: D1 worse {bad}");
        }
    }
}

//! ADR 1126 (F-043): the low-Re toggle, the Wilcox (2006) k-omega model with the low-Reynolds-number damping of the NASA TMR
//! page (Wilcox2006-LRN). Checks C1 and C3 to C7 of the registration.

mod common;

use common::sgs::{ctx, set_exact_bc};
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::{FvGeometry, VectorField};
use rcfd_linalg::SolveControl;
use rcfd_mesh::gen::box_2d;
use rcfd_turb::komega_wilcox::WilcoxModel;
use rcfd_turb::komega_wilcox::{
    lrn_alpha_star, lrn_beta_star, lrn_gamma, KOmegaWilcox, ALPHA_0, ALPHA_STAR_0, BETA_0, BETA_STAR_0, C_LIM,
};
use rcfd_turb::{create_model, is_registered, model_keys, register_model, supports_transient, TurbulenceModel};
use std::sync::Arc;

fn rel(a: f64, b: f64) -> f64 {
    (a - b).abs() / b.abs()
}

fn geom(periodic_x: bool) -> Arc<FvGeometry> {
    Arc::new(FvGeometry::new(Arc::new(box_2d(4, 4, 1.0, 1.0, periodic_x, false).unwrap())).unwrap())
}

/// `Re_inf = R_beta ((2 beta_0/3)/(beta*_0 - beta_0))^(1/4)`: where `lrn_beta_star = beta_0`.
fn re_inf() -> f64 {
    8.0 * ((2.0 * BETA_0 / 3.0) / (BETA_STAR_0 - BETA_0)).powf(0.25)
}

/// Decaying turbulence (`u = 0`, no walls): `steps` implicit Euler steps, each of size `c/omega` (cell 0's omega at the
/// step's start) or, with `c = None`, of size `dt`. Returns the model.
fn decay(low_re: bool, nu: f64, k0: f64, w0: f64, steps: usize, c: Option<f64>, dt: f64) -> KOmegaWilcox {
    let g = geom(false);
    let mut m = KOmegaWilcox::new(g.clone(), nu, &[], k0, w0).unwrap();
    m.low_re = low_re;
    m.solver = SolveControl {
        tol_abs: 1e-300,
        tol_rel: 1e-14,
        max_iter: 500,
    };
    let u = VectorField::uniform("U", &g, [0.0; 3]);
    let phi = vec![0.0; g.mesh.n_faces()];
    for _ in 0..steps {
        let h = c.map_or(dt, |c| c / m.omega.values[0]);
        m.begin_step(h, TimeScheme::ImplicitEuler);
        m.update(&u, &phi);
    }
    m
}

#[test]
fn c1_damping_functions_limits_and_fixed_point() {
    let checks = [
        ("alpha*(0)", lrn_alpha_star(0.0), BETA_0 / 3.0),
        ("beta*(0)", lrn_beta_star(0.0), 0.09 * 100.0 * BETA_0 / 27.0),
        ("gamma(0)", lrn_gamma(0.0), 13.0 / 25.0 * ALPHA_0 / ALPHA_STAR_0),
        ("gamma(0) value", lrn_gamma(0.0), 2.448210922787194),
        ("alpha*(1e15)", lrn_alpha_star(1e15), 1.0),
        ("beta*(1e15)", lrn_beta_star(1e15), 0.09),
        ("gamma(1e15)", lrn_gamma(1e15), 13.0 / 25.0),
        ("Re_inf", re_inf(), 10.017288448071971),
        ("beta*(Re_inf)", lrn_beta_star(re_inf()), BETA_0),
    ];
    for (name, got, want) in checks {
        let e = rel(got, want);
        println!("C1 {name}: {got:.17e} want {want:.17e} rel {e:.3e}");
        assert!(e <= 1e-12, "C1 {name}: rel {e:.3e} > 1e-12");
    }
}

#[test]
fn c3_low_re_decay_reaches_the_damping_fixed_point() {
    let (nu, w0) = (1e-3, 1e6);
    for re0 in [100.0, 1.0] {
        let m = decay(true, nu, re0 * nu * w0, w0, 400, Some(1.0), 0.0);
        let mut worst: f64 = 0.0;
        for c in 0..m.k.values.len() {
            worst = worst.max(rel(m.k.values[c] / (nu * m.omega.values[c]), re_inf()));
        }
        println!(
            "C3 from Re_T {re0}: worst relative error of Re_T against {} = {worst:.3e}",
            re_inf()
        );
        assert!(worst <= 1e-6, "C3 from Re_T {re0}: {worst:.3e} > 1e-6");
    }
    // C3n: the same run with the toggle off does not reach Re_inf
    let m = decay(false, nu, 100.0 * nu * w0, w0, 400, Some(1.0), 0.0);
    let d = rel(m.k.values[0] / (nu * m.omega.values[0]), re_inf());
    println!("C3n low_re off: relative distance of Re_T from Re_inf = {d:.3e}");
    assert!(d >= 0.5, "C3n: {d:.3e} < 0.5");
}

#[test]
fn c4_standard_decay_equals_the_discrete_closed_form() {
    let (k0, w0, n) = (1.0, 10.0, 50);
    let m = decay(false, 1e-5, k0, w0, n, Some(0.5), 0.0);
    let kx = k0 * (1.0 + 0.09 * 0.5f64).powi(-(n as i32));
    let wx = w0 * (1.0 + 0.5 * BETA_0).powi(-(n as i32));
    let mut worst: f64 = 0.0;
    for c in 0..m.k.values.len() {
        worst = worst.max(rel(m.k.values[c], kx)).max(rel(m.omega.values[c], wx));
    }
    println!(
        "C4: k {:.15e} (closed form {kx:.15e}), omega {:.15e} ({wx:.15e}), worst rel {worst:.3e}",
        m.k.values[0], m.omega.values[0]
    );
    assert!(worst <= 1e-9, "C4: {worst:.3e} > 1e-9");
}

#[test]
fn c5_standard_decay_converges_first_order_to_the_continuum() {
    let (k0, w0, t) = (1.0, 10.0, 10.0);
    let wx = w0 / (1.0 + BETA_0 * w0 * t);
    let kx = k0 * (1.0 + BETA_0 * w0 * t).powf(-BETA_STAR_0 / BETA_0);
    let mut ek = Vec::new();
    for dt in [0.01, 0.005, 0.0025] {
        let m = decay(false, 1e-5, k0, w0, (t / dt).round() as usize, None, dt);
        let (e_k, e_w) = (rel(m.k.values[0], kx), rel(m.omega.values[0], wx));
        println!("C5 dt {dt}: k error {e_k:.4e}, omega error {e_w:.3e}");
        assert!(e_w <= 1e-9, "C5c dt {dt}: omega error {e_w:.3e} > 1e-9");
        ek.push(e_k);
    }
    for i in 0..2 {
        let p = (ek[i] / ek[i + 1]).log2();
        println!("C5a observed order of k: {p:.4}");
        assert!((p - 1.0).abs() <= 0.5, "C5a: order {p:.4}");
    }
    assert!(ek[2] <= 1e-3, "C5b: k error {:.3e} > 1e-3", ek[2]);
}

#[test]
fn c6_eddy_viscosity_and_limiter_both_branches() {
    let nu = 1e-5;
    for low_re in [false, true] {
        for (gs, limiter) in [(0.1, false), (100.0, true)] {
            let g = geom(true);
            let mut u = VectorField::from_fn("U", &g, |x| [gs * x[1], 0.0, 0.0]);
            set_exact_bc(&mut u, &g, &["ymin", "ymax"], &|x| [gs * x[1], 0.0, 0.0]);
            let mut m = KOmegaWilcox::new(g.clone(), nu, &[], 1.0, 10.0).unwrap();
            m.low_re = low_re;
            m.update(&u, &vec![0.0; g.mesh.n_faces()]);
            let mut worst: f64 = 0.0;
            for c in 0..m.nut.len() {
                let (k, w) = (m.k.values[c], m.omega.values[c]);
                let a = if low_re { lrn_alpha_star(k / (nu * w)) } else { 1.0 };
                let lim = if low_re {
                    C_LIM * (gs * gs / (BETA_STAR_0 / a)).sqrt()
                } else {
                    C_LIM * (gs * gs / 0.09).sqrt()
                };
                assert_eq!(
                    lim > w,
                    limiter,
                    "C6 low_re {low_re} G {gs} cell {c}: omega {w}, limiter {lim}"
                );
                worst = worst.max(rel(m.nut[c], a * k / w.max(lim)));
            }
            println!(
                "C6 low_re {low_re} G {gs}: omega {:.4}, limiter branch {limiter}, worst rel {worst:.3e}",
                m.omega.values[0]
            );
            assert!(worst <= 1e-12, "C6 low_re {low_re} G {gs}: {worst:.3e} > 1e-12");
        }
    }
}

#[test]
#[ignore = "record: superseded by ADR 1126 registration 2 (R1), the key left the built-in registry"]
fn c7_registry_entry_and_options() {
    let g = geom(false);
    let mut c = ctx(&g, 1e-5, &[]);
    c.omega0 = 10.0;
    let mut m = create_model("k_omega_wilcox", &c).unwrap();
    assert_eq!(m.key(), "k_omega_wilcox");
    assert!(m.set_option("low_re", "on").is_ok());
    assert!(m.set_option("low_re", "off").is_ok());
    assert!(m.set_option("low_re", "yes").is_err());
    assert!(m.set_option("des", "on").is_err());
    c.omega0 = 0.0;
    let e = create_model("k_omega_wilcox", &c).err().expect("omega0 = 0 is refused");
    println!("C7 omega0 = 0: {e}");
    // the registry at the brief's commit cc9044dcd, then the new key last
    let before = [
        ("k_epsilon", "k-epsilon family (standard, RNG, realizable) with wall functions"),
        ("k_omega_sst", "k-omega SST (Menter 2003) with automatic wall treatment"),
        ("spalart_allmaras", "Spalart-Allmaras one-equation model (SA-noft2, SA-neg)"),
        ("smagorinsky", "Smagorinsky subgrid-scale model for large-eddy simulation (transient algorithms)"),
        ("wale", "WALE subgrid-scale model for large-eddy simulation (transient algorithms)"),
        ("rsm", "Reynolds stress transport model (SSG or LRR-IP pressure-strain, epsilon equation; transient algorithms, no walls)"),
        ("mixing_length", "Prandtl mixing-length zero-equation closure (linear or Nikuradse profile, optional van Driest damping)"),
    ];
    let keys = model_keys();
    for (i, (k, d)) in before.iter().enumerate() {
        assert_eq!((keys[i].0.as_str(), keys[i].1.as_str()), (*k, *d), "C7 entry {i}");
    }
    assert_eq!(keys[7].0, "k_omega_wilcox");
    assert!(!supports_transient("k_omega_wilcox"));
    println!(
        "C7: registry {:?}",
        keys.iter().map(|k| k.0.as_str()).collect::<Vec<_>>()
    );
}

/// ADR 1126 registration 2, C7b: the built-in registry is that of cc9044dcd; the model is reachable by `register_model`.
#[test]
fn c7b_registry_holds_the_base_entries_only() {
    let base = [
        ("k_epsilon", "k-epsilon family (standard, RNG, realizable) with wall functions"),
        ("k_omega_sst", "k-omega SST (Menter 2003) with automatic wall treatment"),
        ("spalart_allmaras", "Spalart-Allmaras one-equation model (SA-noft2, SA-neg)"),
        ("smagorinsky", "Smagorinsky subgrid-scale model for large-eddy simulation (transient algorithms)"),
        ("wale", "WALE subgrid-scale model for large-eddy simulation (transient algorithms)"),
        ("rsm", "Reynolds stress transport model (SSG or LRR-IP pressure-strain, epsilon equation; transient algorithms, no walls)"),
        ("mixing_length", "Prandtl mixing-length zero-equation closure (linear or Nikuradse profile, optional van Driest damping)"),
    ];
    let keys = model_keys();
    let got: Vec<(&str, &str)> = keys.iter().map(|k| (k.0.as_str(), k.1.as_str())).collect();
    assert_eq!(got, base.to_vec(), "C7b: the built-in registry");
    assert!(!is_registered("k_omega_wilcox"));
    let g = geom(false);
    let mut c = ctx(&g, 1e-5, &[]);
    c.omega0 = 10.0;
    assert!(create_model("k_omega_wilcox", &c).is_err(), "C7b: not built in");
    // a caller registers the library type itself
    register_model(
        "k_omega_wilcox",
        "Wilcox (2006) k-omega (test registration)",
        Arc::new(|c| Ok(Box::new(WilcoxModel::new(c)?) as Box<dyn TurbulenceModel>)),
    );
    let mut m = create_model("k_omega_wilcox", &c).unwrap();
    assert_eq!(m.key(), "k_omega_wilcox");
    assert!(m.set_option("low_re", "on").is_ok());
    assert!(m.set_option("low_re", "off").is_ok());
    assert!(m.set_option("low_re", "yes").is_err());
    assert!(m.set_option("des", "on").is_err());
    c.omega0 = 0.0;
    assert!(create_model("k_omega_wilcox", &c).is_err(), "C7b: omega0 = 0 refused");
    println!(
        "C7b: built-in registry {:?}; k_omega_wilcox by register_model",
        base.iter().map(|b| b.0).collect::<Vec<_>>()
    );
}

/// ADR 1126 registration 2, C10: the constants of the NASA TMR Wilcox page as literals (eqns/img17 to img23, lrn/img18 to
/// img24).
#[test]
fn c10_published_constants_as_literals() {
    use rcfd_turb::komega_wilcox::{GAMMA, R_BETA, R_K, R_W, SIGMA_K, SIGMA_W};
    let consts = [
        ("sigma_k", SIGMA_K, 0.6),
        ("sigma_w", SIGMA_W, 0.5),
        ("beta*_0", BETA_STAR_0, 0.09),
        ("gamma", GAMMA, 13.0 / 25.0),
        ("C_lim", C_LIM, 7.0 / 8.0),
        ("beta_0", BETA_0, 0.0708),
        ("R_beta", R_BETA, 8.0),
        ("R_k", R_K, 6.0),
        ("R_w", R_W, 2.61),
        ("alpha_0", ALPHA_0, 1.0 / 9.0),
        ("alpha*_0", ALPHA_STAR_0, 0.0708 / 3.0),
    ];
    for (name, got, want) in consts {
        println!("C10 {name}: {got} (published {want})");
        assert_eq!(got, want, "C10 {name}");
    }
    let e = rel(lrn_beta_star(0.0), 0.0236);
    println!("C10 beta*(0): rel {e:.3e}");
    assert!(e <= 1e-12, "C10 beta*(0): {e:.3e}");
}

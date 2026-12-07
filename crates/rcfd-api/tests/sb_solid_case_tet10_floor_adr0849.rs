//! F-386 (ADR 0849): the residual floor of the Tet10 file cantilever (ADR 0438 A14) measured. The arms F1 to F6, the
//! checks K1 to K5 and C1, the negative control N1 and NC2 in `tet10_floor_arms_and_checks`; the control model NC1 in
//! `nc1_f381_hex8_control`. The decision of the hypotheses H1 and H2 (D3 of the registration) is printed, not asserted.

use rcfd_api::solid_case::{run_solid_case_file, SolidCase, SolidOutcome, SolidRun};
use rcfd_fem::assemble::stiffness;
use rcfd_fem::constraint::{prescribed_equations, reduce, ReducedSystem};
use rcfd_fem::loads::nodal_load_vector;
use rcfd_fem::refine::{refine_step, residual_compensated};
use rcfd_fem::solve::{solve_static_report, StaticOptions, StaticSolver};
use rcfd_fem::SolidResult;
use rcfd_linalg::skyline::SkylineLdlt;
use rcfd_linalg::CsrMatrix;
use std::path::{Path, PathBuf};

const KEYS: [&str; 6] = [
    "block_jacobi",
    "ic0",
    "ic_fill",
    "amg",
    "amg_quadratic",
    "amg_quadratic_smoothed",
];
/// A14's limit (ADR 0438), the threshold of D3.
const A14: f64 = 1e-10;
const SEED: u64 = 0xF386_0849;

/// Measured values against their limits; every value is printed, the test fails at the end if any missed.
struct Checks(Vec<String>);

impl Checks {
    fn new() -> Checks {
        Checks(Vec::new())
    }
    fn at_most(&mut self, name: &str, value: f64, limit: f64) -> bool {
        let ok = value <= limit;
        println!(
            "{name}: {value:.4e} (limit <= {limit:e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{name} = {value:e} > {limit:e}"));
        }
        ok
    }
    fn at_least(&mut self, name: &str, value: f64, limit: f64) -> bool {
        let ok = value >= limit;
        println!(
            "{name}: {value:.4e} (limit >= {limit:e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{name} = {value:e} < {limit:e}"));
        }
        ok
    }
    fn holds(&mut self, name: &str, ok: bool, detail: &str) -> bool {
        println!("{name}: {detail} {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(format!("{name}: {detail}"));
        }
        ok
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:#?}", self.0);
    }
}

/// SplitMix64, a deterministic source of signs only.
struct Rng(u64);

impl Rng {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn sign(&mut self) -> i64 {
        if self.next_u64() & 1 == 0 {
            1
        } else {
            -1
        }
    }
}

fn cases() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join("solid_cases")
}

fn out_dir(tag: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("sb_solid_case_tet10_floor_adr0849")
        .join(tag);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn text_of(name: &str) -> String {
    std::fs::read_to_string(cases().join(name)).unwrap()
}

fn run_text(text: &str) -> Result<SolidRun, String> {
    let case = SolidCase::parse_toml_in(text, &cases()).map_err(|e| format!("{e:?}"))?;
    let setup = case.build().map_err(|e| format!("{e:?}"))?;
    rcfd_api::solid_case::run(setup).map_err(|e| e.iter().map(ToString::to_string).collect::<Vec<_>>().join("; "))
}

fn run_file(name: &str) -> SolidRun {
    run_solid_case_file(cases().join(name), Some(&out_dir(name))).unwrap_or_else(|e| panic!("{name}: {e:#?}"))
}

fn static_of(r: &SolidRun) -> &SolidResult {
    match &r.outcome {
        SolidOutcome::Static { result, .. } => result,
        SolidOutcome::Modal(_) => panic!("static expected"),
    }
}

fn residual_of(r: &SolidRun) -> f64 {
    r.report["solver"]["relative_residual"].as_f64().unwrap()
}

fn cg_text(base: &str, key: &str, tolerance: &str) -> String {
    assert_eq!(base.matches("method = \"direct\"").count(), 1);
    base.replace(
        "method = \"direct\"",
        &format!("method = \"cg\"\npreconditioner = \"{key}\"\ntolerance = {tolerance}"),
    )
}

/// The reduced system of the plain static path (the calls of `solve_static_report`, D1).
fn reduced(r: &SolidRun) -> ReducedSystem {
    let model = &r.setup.model;
    let f = nodal_load_vector(model, &[]).unwrap();
    let fixed = prescribed_equations(model, &[]).unwrap();
    let k = stiffness(model, None).unwrap();
    reduce(&k, &f, &fixed).unwrap()
}

fn free_part(sys: &ReducedSystem, u: &[f64]) -> Vec<f64> {
    sys.free().iter().map(|&e| u[e]).collect()
}

fn norm2(v: &[f64]) -> f64 {
    v.iter().map(|x| x * x).sum::<f64>().sqrt()
}

fn print_stats(name: &str, s: &ResidualStatistics) {
    println!(
        "{name}: rho_w {:.4e}, rho_x {:.4e}, phi_w {:.4e}, phi_rep {:.4e}, omega {:.3e}",
        s.rho_w, s.rho_x, s.phi_w, s.phi_rep, s.omega
    );
}

/// One step of refinement with the residual in f64 and the correction by the direct factor (F6).
fn f64_step(a: &CsrMatrix, b: &[f64], factor: &SkylineLdlt, x: &[f64]) -> Vec<f64> {
    let mut r = vec![0.0; b.len()];
    a.residual(b, x, &mut r);
    let d = factor.solve(&r);
    x.iter().zip(&d).map(|(xi, di)| xi + di).collect()
}

/// One step of refinement with the compensated residual and the correction by the direct factor (F6).
fn compensated_step(a: &CsrMatrix, b: &[f64], factor: &SkylineLdlt, x: &[f64]) -> Vec<f64> {
    let mut y = x.to_vec();
    refine_step(a, b, factor, &mut y);
    y
}

/// `(s, e)` with `s = fl(a + b)`, `a + b = s + e` exactly (the test's own TwoSum, K2).
fn ts(a: f64, b: f64) -> (f64, f64) {
    let s = a + b;
    let bb = s - a;
    (s, (a - (s - bb)) + (b - bb))
}

/// `b - A x` by the test's own error-free method (K2): per row the terms `b_i`, `-p`, `-e` with `a_ij x_j = p + e`
/// exactly, three TwoSum sweeps over them, then the floating sum.
fn residual_three_sweeps(a: &CsrMatrix, b: &[f64], x: &[f64]) -> Vec<f64> {
    (0..a.n)
        .map(|i| {
            let mut t = vec![b[i]];
            for k in a.row_ptr[i]..a.row_ptr[i + 1] {
                let (v, y) = (a.val[k], x[a.col[k]]);
                let p = v * y;
                let e = v.mul_add(y, -p);
                t.push(-p);
                t.push(-e);
            }
            for _ in 0..3 {
                for j in 1..t.len() {
                    let (s, e) = ts(t[j], t[j - 1]);
                    t[j] = s;
                    t[j - 1] = e;
                }
            }
            t.iter().sum::<f64>()
        })
        .collect()
}

/// `x` moved by `k` units in the last place toward plus infinity (`k < 0`: toward minus infinity), not across zero.
fn ulps(x: f64, k: i64) -> f64 {
    if x == 0.0 {
        return k as f64 * f64::from_bits(1);
    }
    let m = x.abs().to_bits() as i64;
    let moved = if x > 0.0 { m + k } else { m - k };
    assert!(moved > 0, "a move of {k} ulps crosses zero at {x:e}");
    f64::from_bits(moved as u64).copysign(x)
}

/// The distance of `a` from `b` in units in the last place (same sign assumed; a sign change gives `i64::MAX`).
fn ulp_distance(a: f64, b: f64) -> i64 {
    if a.to_bits() == b.to_bits() {
        return 0;
    }
    if a.is_sign_negative() != b.is_sign_negative() {
        return i64::MAX;
    }
    (a.abs().to_bits() as i64 - b.abs().to_bits() as i64).abs()
}

/// `||r_w - r_x|| / ||b||` (F5).
fn evaluation_error(a: &CsrMatrix, b: &[f64], x: &[f64]) -> f64 {
    let mut rw = vec![0.0; b.len()];
    a.residual(b, x, &mut rw);
    let rx = residual_compensated(a, b, x);
    let d: Vec<f64> = rw.iter().zip(&rx).map(|(p, q)| p - q).collect();
    norm2(&d) / norm2(b)
}

/// `||r_lib - r_test|| / ||b||` (K2).
fn compensated_difference(a: &CsrMatrix, b: &[f64], x: &[f64]) -> f64 {
    let lib = residual_compensated(a, b, x);
    let own = residual_three_sweeps(a, b, x);
    let d: Vec<f64> = lib.iter().zip(&own).map(|(p, q)| p - q).collect();
    norm2(&d) / norm2(b)
}

/// The true residual a "not converged" diagnostic states.
fn stated_true_residual(e: &str) -> Option<f64> {
    let at = e.find("true residual ")? + "true residual ".len();
    let rest = &e[at..];
    let end = rest.find([',', ')', ' ']).unwrap_or(rest.len());
    rest[..end].parse().ok()
}

#[test]
fn tet10_floor_arms_and_checks() {
    let mut ch = Checks::new();
    let base = text_of("cantilever_tet10.toml");
    let direct = run_file("cantilever_tet10.toml");
    let sys = reduced(&direct);
    let (a, b) = (&sys.matrix, sys.rhs.as_slice());
    let bn = norm2(b);
    println!("model: {} free unknowns, ||b||_2 = {bn:.6e}", b.len());
    let ud = free_part(&sys, static_of(&direct).displacement_values());
    // counted rho_w of D3: (arm, value, is an F6 refined arm)
    let mut counted: Vec<(String, f64, bool)> = Vec::new();

    // K1
    let s_d = residual_statistics(a, b, &ud);
    let rep = residual_of(&direct);
    ch.holds(
        "K1 report relative_residual equals rho_w(u_d), bits",
        rep.to_bits() == s_d.rho_w.to_bits(),
        &format!("{rep:e} against {:e}", s_d.rho_w),
    );
    let unknowns = direct.report["unknowns"].as_u64();
    ch.holds(
        "K1 report unknowns equal the length of b",
        unknowns == Some(b.len() as u64),
        &format!("{unknowns:?} against {}", b.len()),
    );

    // F1, C1
    print_stats("F1 u_d (direct)", &s_d);
    counted.push(("F1 u_d".into(), s_d.rho_w, false));
    let c1 = ch.at_most("C1 rho_w(u_d) / phi_w", s_d.rho_w / s_d.phi_w, 2.0);

    // F2, K3, K4
    let model = &direct.setup.model;
    let opts1 = StaticOptions::with_solver(StaticSolver::Direct).refinement(1);
    let (res1, rep1) = solve_static_report(model, &[], &[], &opts1).unwrap();
    println!("F2 solver {}", rep1.solver);
    let ur = free_part(&sys, res1.displacement_values());
    let s_r = residual_statistics(a, b, &ur);
    print_stats("F2 u_r (one compensated step)", &s_r);
    counted.push(("F2 u_r".into(), s_r.rho_w, false));
    ch.at_most("K3 rho_x(u_r) / phi_rep", s_r.rho_x / s_r.phi_rep, 2.0);
    let factor = SkylineLdlt::factor(a).unwrap();
    let rx_d = residual_compensated(a, b, &ud);
    let corr = factor.solve(&rx_d);
    let mine: Vec<f64> = ud.iter().zip(&corr).map(|(x, d)| x + d).collect();
    let same = mine.len() == ur.len() && mine.iter().zip(&ur).all(|(p, q)| p.to_bits() == q.to_bits());
    let differing = mine.iter().zip(&ur).filter(|(p, q)| p.to_bits() != q.to_bits()).count();
    ch.holds(
        "K4 refinement(1) equals the test's step from u_d, bits",
        same,
        &format!("{differing} of {} values differ", ur.len()),
    );
    println!("F2 correction ||d|| / ||u_d|| = {:.3e}", norm2(&corr) / norm2(&ud));

    // F3
    let opts2 = StaticOptions::with_solver(StaticSolver::Direct).refinement(2);
    let (res2, _) = solve_static_report(model, &[], &[], &opts2).unwrap();
    let ur2 = free_part(&sys, res2.displacement_values());
    let s_r2 = residual_statistics(a, b, &ur2);
    print_stats("F3 u_r2 (two compensated steps)", &s_r2);
    counted.push(("F3 u_r2".into(), s_r2.rho_w, false));
    let changed = ur2.iter().zip(&ur).filter(|(p, q)| p.to_bits() != q.to_bits()).count();
    let max_ulps = ur2
        .iter()
        .zip(&ur)
        .map(|(p, q)| ulp_distance(*p, *q))
        .max()
        .unwrap_or(0);
    println!(
        "F3 components changed from u_r: {changed} of {}; largest change {max_ulps} ulp",
        ur.len()
    );

    // F4
    let mut rng = Rng(SEED);
    let random: Vec<f64> = ur.iter().map(|&x| ulps(x, rng.sign())).collect();
    let up: Vec<f64> = ur.iter().map(|&x| ulps(x, 1)).collect();
    let down: Vec<f64> = ur.iter().map(|&x| ulps(x, -1)).collect();
    for (name, v) in [("random", &random), ("all up", &up), ("all down", &down)] {
        let s = residual_statistics(a, b, v);
        print_stats(&format!("F4 u_r one ulp, {name}"), &s);
        println!(
            "F4 u_r one ulp, {name}: rho_x / rho_x(u_r) = {:.3}",
            s.rho_x / s_r.rho_x
        );
        counted.push((format!("F4 {name}"), s.rho_w, false));
    }

    // F5
    println!(
        "F5 evaluation error e_w: u_d {:.4e}, u_r {:.4e}",
        evaluation_error(a, b, &ud),
        evaluation_error(a, b, &ur)
    );

    // K2
    ch.at_most(
        "K2 compensated residual against the three-sweep evaluation, u_d",
        compensated_difference(a, b, &ud),
        1e-20,
    );
    ch.at_most(
        "K2 compensated residual against the three-sweep evaluation, u_r",
        compensated_difference(a, b, &ur),
        1e-20,
    );

    // NC2
    let mut rng = Rng(SEED);
    let far: Vec<f64> = ur.iter().map(|&x| ulps(x, rng.sign() << 20)).collect();
    let s_far = residual_statistics(a, b, &far);
    print_stats("NC2 u_r moved by 2^20 ulps", &s_far);
    ch.at_least("NC2 rho_x(2^20 ulps) / rho_x(u_r)", s_far.rho_x / s_r.rho_x, 1e5);

    // F6, K5
    for key in KEYS {
        let t0 = std::time::Instant::now();
        match run_text(&cg_text(&base, key, "1e-9")) {
            Err(e) => {
                ch.holds(&format!("K5 {key} at 1e-9 returns a result"), false, &e);
            }
            Ok(r) => {
                println!(
                    "F6 {key}: solver {}, iterations {}, restarts {}, {:.1} s",
                    r.report["solver"]["name"],
                    r.report["solver"]["iterations"],
                    r.report["solver"]["restarts"],
                    t0.elapsed().as_secs_f64()
                );
                ch.at_most(&format!("K5 {key} relative residual at 1e-9"), residual_of(&r), 1e-9);
                let uc = free_part(&sys, static_of(&r).displacement_values());
                let s_c = residual_statistics(a, b, &uc);
                print_stats(&format!("F6 {key} u_c"), &s_c);
                counted.push((format!("F6 {key} u_c"), s_c.rho_w, false));
                let s_f = residual_statistics(a, b, &f64_step(a, b, &factor, &uc));
                print_stats(&format!("F6 {key} u_c + f64 step"), &s_f);
                counted.push((format!("F6 {key} f64 step"), s_f.rho_w, true));
                let s_k = residual_statistics(a, b, &compensated_step(a, b, &factor, &uc));
                print_stats(&format!("F6 {key} u_c + compensated step"), &s_k);
                counted.push((format!("F6 {key} compensated step"), s_k.rho_w, true));
            }
        }
    }

    // N1
    for key in KEYS {
        let t0 = std::time::Instant::now();
        match run_text(&cg_text(&base, key, "1e-10")) {
            Err(e) => {
                let stated = stated_true_residual(&e);
                ch.holds(
                    &format!("N1 {key} at 1e-10 not converged"),
                    e.contains("not converged"),
                    &format!(
                        "true residual / ||b|| = {:.4e}, {:.1} s ({e})",
                        stated.map_or(f64::NAN, |v| v / bn),
                        t0.elapsed().as_secs_f64()
                    ),
                );
            }
            Ok(r) => {
                ch.holds(
                    &format!("N1 {key} at 1e-10 not converged"),
                    false,
                    &format!("converged, relative residual {:e}", residual_of(&r)),
                );
            }
        }
    }

    // D3: the decision of the hypotheses (printed).
    let min = counted.iter().map(|c| c.1).fold(f64::INFINITY, f64::min);
    let at_or_below: Vec<&(String, f64, bool)> = counted.iter().filter(|c| c.1 <= A14).collect();
    println!("D3 counted rho_w: {} arms, smallest {min:.4e}", counted.len());
    for c in &at_or_below {
        println!("D3 arm at or below 1e-10: {} {:.4e}", c.0, c.1);
    }
    let h2 = at_or_below.iter().any(|c| c.2);
    let h1 = at_or_below.is_empty() && c1;
    println!(
        "D3 decision: {}",
        if h1 {
            "H1 holds"
        } else if h2 {
            "H2 holds"
        } else {
            "not decided"
        }
    );
    ch.finish();
}

#[test]
fn nc1_f381_hex8_control() {
    let mut ch = Checks::new();
    let direct = run_file("cantilever_f381_hex8.toml");
    let sys = reduced(&direct);
    let ud = free_part(&sys, static_of(&direct).displacement_values());
    let s = residual_statistics(&sys.matrix, &sys.rhs, &ud);
    print_stats("NC1 F-381 Hex8 u_d", &s);
    ch.at_most("NC1 rho_w(u_d) of the F-381 Hex8 file cantilever", s.rho_w, A14);
    ch.finish();
}

/// Residual statistics of a solution `x` of `A x = b`. Norms are 2-norms.
#[derive(Debug, Clone, Copy, PartialEq)]
struct ResidualStatistics {
    /// `|b - A x| / |b|` with the residual in working precision (`CsrMatrix::residual`).
    rho_w: f64,
    /// `|r_x| / |b|`, `r_x` the compensated residual: the true relative residual.
    rho_x: f64,
    /// `eps || |A| |x| || / |b|`: the evaluation floor of `rho_w`.
    phi_w: f64,
    /// `(u / sqrt 3) || (sum_j a_ij^2 x_j^2)^(1/2) || / |b|`, `u = eps / 2`: the representability floor of `rho_x`.
    phi_rep: f64,
    /// `|r_x| / (|| |A| |x| || + |b|)`: a normwise backward-error statistic.
    omega: f64,
}

/// The [`ResidualStatistics`] of `x`. A zero right-hand side gives zeros (and `omega` from the residual alone).
fn residual_statistics(a: &CsrMatrix, b: &[f64], x: &[f64]) -> ResidualStatistics {
    let bn = norm2(b);
    let mut rw = vec![0.0; a.n];
    a.residual(b, x, &mut rw);
    let rx = rcfd_fem::refine::residual_compensated(a, b, x);
    let mut abs_sum = vec![0.0; a.n];
    let mut rss = vec![0.0; a.n];
    for i in 0..a.n {
        let (mut t, mut q) = (0.0, 0.0);
        for k in a.row_ptr[i]..a.row_ptr[i + 1] {
            let v = a.val[k] * x[a.col[k]];
            t += v.abs();
            q += v * v;
        }
        abs_sum[i] = t;
        rss[i] = q.sqrt();
    }
    let (rwn, rxn, an, sn) = (norm2(&rw), norm2(&rx), norm2(&abs_sum), norm2(&rss));
    let rel = |v: f64| if bn > 0.0 { v / bn } else { 0.0 };
    let u = f64::EPSILON / 2.0;
    let den = an + bn;
    ResidualStatistics {
        rho_w: rel(rwn),
        rho_x: rel(rxn),
        phi_w: rel(f64::EPSILON * an),
        phi_rep: rel(u / 3f64.sqrt() * sn),
        omega: if den > 0.0 { rxn / den } else { 0.0 },
    }
}


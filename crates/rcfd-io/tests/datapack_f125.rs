// ADR 1110: the registration of this file; item F-125.
//! Open data of ADR 1110 (F-125): the manifest `validation-data/manifest-f125.json`, Nikuradse's rough-pipe rows
//! (NACA TM 1292) and McCroskey's NACA 0012 correlations (NASA TM 100019, AGARD CP-429) against the in-repo Ladson
//! subset. Offline only: no network, no downloaded file, no solver.

use rcfd_io::datapack::{FileState, Manifest};
use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

/// Rows of a CSV below its header, as raw fields.
fn rows(name: &str) -> Vec<Vec<String>> {
    let p = root().join("validation-data").join("reference").join(name);
    let text = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    text.lines()
        .skip(1)
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.split(',').map(|v| v.trim().to_string()).collect())
        .collect()
}

fn num(s: &str) -> f64 {
    s.parse().unwrap_or_else(|_| panic!("not a number: {s}"))
}

/// Half a unit of the last printed digit.
fn half_unit(s: &str) -> f64 {
    let decimals = s.split_once('.').map_or(0, |(_, f)| f.len());
    0.5 * 10f64.powi(-(decimals as i32))
}

/// Coefficients (a, b, c) of McCroskey's equation `quantity`.
fn mccroskey(quantity: &str) -> (f64, f64, f64) {
    let r = rows("f125_mccroskey1987_naca0012_correlations.csv")
        .into_iter()
        .find(|r| r[0] == quantity)
        .unwrap_or_else(|| panic!("no row {quantity}"));
    (num(&r[2]), num(&r[3]), num(&r[4]))
}

const RE_LADSON: f64 = 6.0e6;
const M_LADSON: f64 = 0.15;

/// Eq. (1): beta Cl_alpha per degree.
fn eq1(re: f64) -> f64 {
    let (a, b, _) = mccroskey("beta_cl_alpha_per_deg");
    a + b * (re / 1.0e6).log10()
}

/// Ladson 80 grit: beta times the least-squares lift slope over abs(alpha) <= 4.04 deg, and Cd at alpha = -0.05.
fn ladson() -> (f64, f64) {
    let r: Vec<Vec<f64>> = rows("w31c_naca0012_ladson1988_80grit_cl_cd.csv")
        .iter()
        .map(|r| r.iter().map(|v| num(v)).collect())
        .collect();
    let lin: Vec<&Vec<f64>> = r.iter().filter(|r| r[0].abs() <= 4.04 + 1e-9).collect();
    assert_eq!(lin.len(), 5, "rows with abs(alpha) <= 4.04");
    let n = lin.len() as f64;
    let (ma, mc) = (
        lin.iter().map(|r| r[0]).sum::<f64>() / n,
        lin.iter().map(|r| r[1]).sum::<f64>() / n,
    );
    let sxy: f64 = lin.iter().map(|r| (r[0] - ma) * (r[1] - mc)).sum();
    let sxx: f64 = lin.iter().map(|r| (r[0] - ma).powi(2)).sum();
    let beta = (1.0 - M_LADSON * M_LADSON).sqrt();
    let cd = r.iter().find(|r| (r[0] + 0.05).abs() < 1e-9).expect("row alpha -0.05")[2];
    (beta * sxy / sxx, cd)
}

#[test]
fn c1_manifest_f125_is_valid_with_checksums_and_licences() {
    let m = Manifest::load(&root().join("validation-data").join("manifest-f125.json")).unwrap();
    let problems = m.validate(&root());
    assert!(problems.is_empty(), "{problems:#?}");
    let status = |id: &str| m.datasets.iter().find(|d| d.id == id).map(|d| d.status.as_str());
    for id in ["f125-mccroskey1987-naca0012-agard", "f125-nikuradse1933-rough-pipe"] {
        assert_eq!(status(id), Some("available"), "{id}");
    }
    for id in [
        "f125-agard-ar138-naca0012",
        "f125-armaly1983-step-reattachment",
        "f125-tube-local-nusselt",
    ] {
        assert_eq!(status(id), Some("unresolved"), "{id}");
    }
    assert_eq!(m.datasets.len(), 5);
    // the source PDFs as fetched and read for ADR 1110
    let pinned = [
        (
            "19880002254",
            "9d392eb460a927dff295dda3d11f2a3042eba3b5a85e6b518be6e231fd5f99ef",
            1063446,
        ),
        (
            "19930093938",
            "34d0c37180c5feeaae052f7bf5ee8763ea6280d749857d818f8d0d7938c026bc",
            35645027,
        ),
    ];
    for d in m.datasets.iter().filter(|d| d.status == "available") {
        assert!(!d.licence.url.is_empty() && !d.licence.spdx.is_empty(), "{}", d.id);
        let urls: Vec<_> = d.files.iter().filter(|f| f.url.is_some()).collect();
        assert_eq!(urls.len(), 1, "{}", d.id);
        let (f, url) = (urls[0], urls[0].url.as_deref().unwrap());
        assert_eq!(url.split('/').nth(2), Some("ntrs.nasa.gov"), "{url}");
        let (_, sha, bytes) = pinned.iter().find(|(n, _, _)| url.contains(n)).expect("pinned source");
        assert_eq!((f.sha256.as_str(), f.bytes), (*sha, *bytes as u64), "{url}");
        assert_eq!(d.files.iter().filter(|f| f.local.is_some()).count(), 1, "{}", d.id);
    }
    let state = m.verify(&root(), &root().join("validation-data").join("data-does-not-exist"));
    let local: Vec<_> = state
        .iter()
        .filter(|(_, n, _)| n.starts_with("validation-data/"))
        .collect();
    assert_eq!(local.len(), 2);
    for (id, name, s) in local {
        assert_eq!(*s, FileState::Ok, "{id}/{name}");
    }
    for d in m.datasets.iter().filter(|d| d.status == "unresolved") {
        assert!(d.unresolved_reason.len() > 20 && d.files.is_empty(), "{}", d.id);
    }
}

#[test]
fn c2_nikuradse_log_re_identity_fails_exactly_on_the_three_misprints() {
    let r = rows("f125_nikuradse1933_rough_pipe_tm1292.csv");
    assert_eq!(r.len(), 24);
    let ln10 = std::f64::consts::LN_10;
    let mut broken = Vec::new();
    for x in &r {
        let (d, u, nu, log_re) = (&x[4], &x[5], &x[6], &x[8]);
        let computed = (num(u) * num(d) / num(nu)).log10();
        let bound =
            (half_unit(u) / num(u) + half_unit(nu) / num(nu) + half_unit(d) / num(d)) / ln10 + half_unit(log_re);
        let diff = (computed - num(log_re)).abs();
        println!("table {} u {u}: |diff| {diff:.4} bound {bound:.4}", x[0]);
        if diff > bound {
            broken.push((x[0].clone(), u.clone()));
        }
    }
    let want: Vec<(String, String)> = [("2", "835"), ("4", "301"), ("4", "326")]
        .iter()
        .map(|(t, u)| (t.to_string(), u.to_string()))
        .collect();
    assert_eq!(broken, want, "rows whose printed log Re breaks Re = u d / nu");
}

#[test]
fn c3_ladson_lift_slope_within_two_percent_of_mccroskey_eq1() {
    let (slope, _) = ladson();
    let rel = (slope - eq1(RE_LADSON)).abs() / eq1(RE_LADSON);
    println!(
        "C3: beta Cl_alpha {slope:.6} per deg, Eq. (1) {:.6}, relative {rel:.4} (limit 0.02)",
        eq1(RE_LADSON)
    );
    assert!(rel <= 0.02);
}

#[test]
fn c4_ladson_cd0_within_group2_band_of_mccroskey_eq3() {
    let (_, cd) = ladson();
    let (a, b, c) = mccroskey("cd0_tripped");
    let eq3 = a + b / RE_LADSON.log10().powf(c);
    println!(
        "C4: Ladson Cd {cd}, Eq. (3) {eq3:.6}, |diff| {:.6} (limit 0.0010)",
        (cd - eq3).abs()
    );
    assert!((cd - eq3).abs() <= 0.0010);
}

#[test]
fn n1_untripped_eq2_misses_ladson_cd0() {
    let (_, cd) = ladson();
    let (a, b, c) = mccroskey("cd0_untripped");
    let eq2 = a + b * RE_LADSON.powf(c);
    println!(
        "N1: Ladson Cd {cd}, Eq. (2) {eq2:.6}, |diff| {:.6} (must be >= 0.0010)",
        (cd - eq2).abs()
    );
    assert!((cd - eq2).abs() >= 0.0010);
}

#[test]
fn n2_thin_airfoil_slope_misses_eq1() {
    let thin = 2.0 * std::f64::consts::PI * std::f64::consts::PI / 180.0;
    let rel = (thin - eq1(RE_LADSON)).abs() / eq1(RE_LADSON);
    println!("N2: 2 pi per rad {thin:.6} per deg against Eq. (1), relative {rel:.4} (must be >= 0.02)");
    assert!(rel >= 0.02);
}

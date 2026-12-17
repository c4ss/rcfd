//! ADR 1106, F-126: the public compressor case of the acceptance, the NASA Low-Speed Centrifugal Compressor of NASA TP-3527
//! (Hathaway, Chriss, Strazisar, Wood, 1995, NTRS 19950025564), as the validation pack records it: the manifest
//! `validation-data/f126-lscc-manifest.json` and four tables under `validation-data/reference`. The checks C1 to C5 of the
//! registration, offline: no network, no downloaded file. `compare` is the rule of the rows V1 to V3 with their limits, fixed
//! before any run of the case; no run of the case is made here.

use rcfd_io::datapack::Manifest;
use std::path::PathBuf;

/// V1: the pressure ratio within the stated uncertainty of the report (Table XIV, propagated in ADR 1106).
const PR_LIMIT: f64 = 0.0016;
/// V2: the torque-based efficiency within the uncertainty bar of the report's figure 17.
const ETA_LIMIT: f64 = 0.0055;
/// V3: the mass imbalance over the interface, relative (ADR 0055).
const MASS_LIMIT: f64 = 1e-9;
/// Air; the report names the ratio of specific heats and prints no value.
const GAMMA: f64 = 1.4;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

/// The data rows of one table: comment lines and the header line left out.
fn table(name: &str) -> Vec<Vec<String>> {
    let path = root().join("validation-data").join("reference").join(name);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    text.lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .map(|l| l.split(',').map(str::to_string).collect())
        .collect()
}

fn num(s: &str) -> f64 {
    s.parse().unwrap_or_else(|e| panic!("'{s}': {e}"))
}

/// One number of `f126_lscc_overall.csv`.
fn overall(quantity: &str, condition: &str) -> f64 {
    let rows = table("f126_lscc_overall.csv");
    let hit: Vec<&Vec<String>> = rows.iter().filter(|r| r[0] == quantity && r[1] == condition).collect();
    assert_eq!(hit.len(), 1, "{quantity}, {condition}");
    num(&hit[0][2])
}

/// Table I: `[section][point] = (z, r, theta_1, theta_2)`, cm and radians.
fn blade() -> Vec<Vec<[f64; 4]>> {
    let mut out = vec![Vec::new(); 6];
    for r in table("f126_lscc_blade_table1.csv") {
        let s: usize = r[0].parse().unwrap();
        let j: usize = r[1].parse().unwrap();
        assert_eq!(j, out[s - 1].len() + 1, "section {s}: the points are in order");
        out[s - 1].push([num(&r[2]), num(&r[3]), num(&r[4]), num(&r[5])]);
    }
    out
}

/// Table II: `(z_hub, r_hub, z_casing, r_casing, location)`, cm.
fn flow_path() -> Vec<([f64; 4], String)> {
    table("f126_lscc_flowpath_table2.csv")
        .iter()
        .map(|r| ([num(&r[1]), num(&r[2]), num(&r[3]), num(&r[4])], r[5].clone()))
        .collect()
}

fn at<'a>(path: &'a [([f64; 4], String)], location: &str) -> &'a [f64; 4] {
    &path
        .iter()
        .find(|p| p.1 == location)
        .unwrap_or_else(|| panic!("no row '{location}'"))
        .0
}

/// The registered comparison of a run of the case at the design point with the report: `[V1, V2, V3]`, true = met.
/// `pr`: energy-averaged total pressure at station 2 over the inlet total pressure; `eta`: torque-based efficiency;
/// `mass_imbalance`: `(m_up - m_down) / m` over the interface. A NaN is a miss.
fn compare(pr: f64, eta: f64, mass_imbalance: f64) -> [bool; 3] {
    [
        (pr - overall("pressure_ratio_energy_averaged", "design")).abs() <= PR_LIMIT,
        (eta - overall("efficiency_torque_based", "design")).abs() <= ETA_LIMIT,
        mass_imbalance.abs() <= MASS_LIMIT,
    ]
}

#[test]
fn c1_manifest_validates() {
    let m = Manifest::load(&root().join("validation-data").join("f126-lscc-manifest.json")).unwrap();
    let problems = m.validate(&root());
    assert!(problems.is_empty(), "{problems:#?}");
    assert_eq!(m.datasets.len(), 1);
    let d = &m.datasets[0];
    assert_eq!(d.id, "f126-nasa-lscc-tp3527");
    assert_eq!(d.status, "available");
    assert_eq!(d.licence.spdx, "LicenseRef-NASA-public");
    assert!(d.citation.contains("NASA Technical Paper 3527"));
    let urls: Vec<&str> = d.files.iter().filter_map(|f| f.url.as_deref()).collect();
    assert_eq!(urls.len(), 1);
    assert_eq!(urls[0].split('/').nth(2), Some("ntrs.nasa.gov"));
    assert_eq!(d.files.iter().filter(|f| f.local.is_some()).count(), 4);
}

#[test]
fn c2_tables_are_complete_and_ordered() {
    let b = blade();
    for (s, sec) in b.iter().enumerate() {
        assert_eq!(sec.len(), 75, "section {}", s + 1);
        for (j, p) in sec.iter().enumerate() {
            assert!(p[3] <= p[2], "section {} point {}: theta_2 <= theta_1", s + 1, j + 1);
            if j > 0 {
                assert!(p[0] > sec[j - 1][0], "section {} point {}: z increases", s + 1, j + 1);
                assert!(
                    p[1] >= sec[j - 1][1],
                    "section {} point {}: r does not decrease",
                    s + 1,
                    j + 1
                );
            }
        }
    }
    let f = flow_path();
    assert_eq!(f.len(), 75);
    for j in 1..f.len() {
        for (c, name) in [(1, "r_hub"), (2, "z_casing"), (3, "r_casing")] {
            assert!(
                f[j].0[c] >= f[j - 1].0[c],
                "flow path row {}: {name} does not decrease",
                j + 1
            );
        }
    }
    let s = table("f126_lscc_station2_tables7_8.csv");
    for cond in ["design", "off_design"] {
        assert_eq!(s.iter().filter(|r| r[0] == cond).count(), 22, "{cond}");
    }
    assert_eq!(s.len(), 44);
}

#[test]
fn c3_tables_give_the_published_dimensions() {
    let b = blade();
    let f = flow_path();
    let dim = |q: &str| overall(q, "all");
    let (hub, tip) = (&b[0], &b[5]);
    // lengths of the text in metres, to half a unit of their last digit
    let m = 0.0005;
    let casing_le = at(&f, "casing leading edge");
    assert!((2.0 * casing_le[3] / 100.0 - dim("inlet_diameter")).abs() <= m);
    assert!(((tip[0][1] - hub[0][1]) / 100.0 - dim("inlet_blade_height")).abs() <= m);
    for (s, sec) in b.iter().enumerate() {
        assert!(
            (2.0 * sec[74][1] / 100.0 - dim("exit_diameter")).abs() <= m,
            "section {}",
            s + 1
        );
    }
    assert!(((hub[74][0] - tip[74][0]) / 100.0 - dim("exit_blade_height")).abs() <= m);
    // the clearance in cm
    let c = 0.0005;
    assert!((casing_le[3] - tip[0][1] - dim("tip_clearance")).abs() <= c);
    let casing_te = at(&f, "casing trailing edge");
    assert!((tip[74][0] - casing_te[2] - dim("tip_clearance")).abs() <= c);
    // the hub of the flow path at its leading edge is point 1 of the hub section
    let hub_le = at(&f, "hub leading edge");
    assert_eq!([hub_le[0], hub_le[1]], [hub[0][0], hub[0][1]]);
    assert_eq!(dim("blades"), 20.0);
}

#[test]
fn c4_overall_numbers_are_consistent() {
    // equation (1) of the report: the adiabatic efficiency from the two ratios
    let eta = |pr: f64, tr: f64| (pr.powf((GAMMA - 1.0) / GAMMA) - 1.0) / (tr - 1.0);
    let half = 0.0005; // the ratios are printed to three decimals
    let s = table("f126_lscc_station2_tables7_8.csv");
    for cond in ["design", "off_design"] {
        let pr = overall("pressure_ratio_energy_averaged", cond);
        let tr = overall("temperature_ratio_mass_averaged", cond);
        let published = overall("efficiency_temperature_based", cond);
        let (low, high) = (eta(pr - half, tr + half), eta(pr + half, tr - half));
        assert!(
            low <= published && published <= high,
            "{cond}: {published} not in {low} to {high}"
        );
        // an average lies between the least and the greatest value of its survey
        for (col, mean) in [(2, pr), (3, tr)] {
            let v: Vec<f64> = s.iter().filter(|r| r[0] == cond).map(|r| num(&r[col])).collect();
            let (min, max) = v
                .iter()
                .fold((f64::INFINITY, f64::NEG_INFINITY), |a, &x| (a.0.min(x), a.1.max(x)));
            assert!(
                min <= mean && mean <= max,
                "{cond}, column {col}: {mean} not in {min} to {max}"
            );
        }
    }
}

#[test]
fn c5_comparison_rule_and_negative_controls() {
    let pr = overall("pressure_ratio_energy_averaged", "design");
    let eta = overall("efficiency_torque_based", "design");
    assert_eq!((pr, eta), (1.141, 0.922));
    assert_eq!(compare(pr, eta, 0.0), [true, true, true]);
    for sign in [-1.0, 1.0] {
        // inside each limit
        assert_eq!(
            compare(
                pr + sign * 0.99 * PR_LIMIT,
                eta + sign * 0.99 * ETA_LIMIT,
                sign * 0.99 * MASS_LIMIT
            ),
            [true, true, true]
        );
        // negative controls: outside one limit at a time
        assert_eq!(compare(pr + sign * 1.01 * PR_LIMIT, eta, 0.0), [false, true, true]);
        assert_eq!(compare(pr, eta + sign * 1.01 * ETA_LIMIT, 0.0), [true, false, true]);
        assert_eq!(compare(pr, eta, sign * 1.01 * MASS_LIMIT), [true, true, false]);
    }
    assert_eq!(compare(f64::NAN, f64::NAN, f64::NAN), [false, false, false]);
}

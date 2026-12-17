//! ADR 1230, F-133: the public blade of the acceptance, NASA Rotor 37 (NASA TP-1337, Reid and Moore, 1978, Appendix C and
//! Figure 1(a); the clearance from NASA TM-106711), as the validation pack records it: the manifest
//! `validation-data/f133-rotor37-manifest.json` and three tables under `validation-data/reference`. Checks R1 and R2 of the
//! registration, offline.

use rcfd_io::datapack::Manifest;
use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

/// The data rows of one table as numbers: comment lines and the header line left out.
fn table(name: &str) -> Vec<Vec<f64>> {
    let path = root().join("validation-data").join("reference").join(name);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    text.lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .map(|l| {
            l.split(',')
                .map(|s| s.parse().unwrap_or_else(|e| panic!("'{s}': {e}")))
                .collect()
        })
        .collect()
}

#[test]
fn r1_manifest_validates() {
    let m = Manifest::load(&root().join("validation-data").join("f133-rotor37-manifest.json")).unwrap();
    let problems = m.validate(&root());
    assert!(problems.is_empty(), "{problems:#?}");
    assert_eq!(m.datasets.len(), 1);
    let d = &m.datasets[0];
    assert_eq!(d.id, "f133-nasa-rotor37-tp1337");
    assert_eq!(d.licence.spdx, "LicenseRef-NASA-public");
    let urls: Vec<&str> = d.files.iter().filter_map(|f| f.url.as_deref()).collect();
    assert_eq!(urls.len(), 2);
    assert!(urls.iter().all(|u| u.split('/').nth(2) == Some("ntrs.nasa.gov")));
    assert_eq!(d.files.iter().filter(|f| f.local.is_some()).count(), 3);
}

#[test]
fn r2_tables_keep_the_report_structure() {
    const RAD: [f64; 12] = [7.0, 7.2, 7.48, 7.75, 8.0, 8.25, 8.5, 8.75, 9.0, 9.25, 9.61, 9.933];
    let params = table("f133_rotor37_section_params.csv");
    let rows = table("f133_rotor37_sections_appc.csv");
    assert_eq!(params.len(), 12);
    let mut gamma_prev = 0.0;
    for (p, rad) in params.iter().zip(RAD) {
        assert_eq!(p[0], rad);
        let gamma = p[5] + p[6] / 60.0;
        assert!(gamma > gamma_prev, "RAD {rad}: GAMMA increases");
        gamma_prev = gamma;
        let sec: Vec<&Vec<f64>> = rows.iter().filter(|r| r[0] == rad).collect();
        let n = sec.len();
        assert!(n >= 20, "RAD {rad}: {n} rows");
        for (i, r) in sec.iter().enumerate().take(n - 1) {
            assert!((r[1] - 0.1 * i as f64).abs() < 1e-12, "RAD {rad}: L of row {i}");
        }
        assert!(sec[n - 1][1] > sec[n - 2][1], "RAD {rad}: the last L");
        assert!(
            sec[0][2] == p[1] && sec[0][3] == p[1],
            "RAD {rad}: HP = HS = R1 at L = 0"
        );
        assert!(
            sec[n - 1][2] == p[2] && sec[n - 1][3] == p[2],
            "RAD {rad}: HP = HS = R2 at the end"
        );
        for r in &sec[1..n - 1] {
            assert!(r[3] > r[2], "RAD {rad}, L {}: HS > HP", r[1]);
        }
    }
    let flow = table("f133_rotor37_flowpath_fig1.csv");
    for (surface, count) in [(0.0, 13), (1.0, 17)] {
        let z: Vec<f64> = flow.iter().filter(|r| r[0] == surface).map(|r| r[1]).collect();
        assert_eq!(z.len(), count, "surface {surface}");
        assert!(z.windows(2).all(|w| w[1] > w[0]), "surface {surface}: z increases");
    }
}

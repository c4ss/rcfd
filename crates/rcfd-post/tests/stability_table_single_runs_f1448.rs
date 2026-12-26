//! F-1448 (ADR 1584, check B1): the stability table of single runs keeps every byte. The expected texts were true before the
//! change; this file compiles on the commit before it too.

use rcfd_post::aerodamp_points::{BaseState, ModeResult, OperatingPoint, PointResult};
use rcfd_post::solid_aerodamp::Harmonic;
use rcfd_post::stability_table::{stability_table, TrackedMode};
use std::f64::consts::PI;

const ROWS: &str = r#"mode,track,harmonic,point,rotation_speed_rad_s,rotation_speed_rpm,inflow_speed_m_s,frequency_hz,mac,whirl,zeta_s,zeta_s_stated,zeta_a,zeta,zeta_step_estimate,zeta_without_step,w_per_cycle,k_a,w_eff_rad_s,marks
m,0,,a,0,0,1,2,,,0,no,0.5,0.5,0.75,-0.25,-3,4,12.5,SIGN_FROM_TIME_STEP
m,0,,b,0,0,3,2,,,0,no,-0.5,-0.5,0,-0.5,-3,4,12.5,
m,0,,c,0,0,4,2,,,0,no,,,,,,,,NO_RESULT: x
"n, broken",0,,a,0,0,1,,,,0,no,,,,,,,,"REFUSED: the tracking breaks at 0 rad/s: modal assurance 0.5, needed above 0.9"
"n, broken",0,,b,0,0,3,,,,0,no,,,,,,,,"REFUSED: the tracking breaks at 0 rad/s: modal assurance 0.5, needed above 0.9"
"n, broken",0,,c,0,0,4,,,,0,no,,,,,,,,"REFUSED: the tracking breaks at 0 rad/s: modal assurance 0.5, needed above 0.9"
"#;

const ONSETS: &str = r#"mode,harmonic,along,held_speed,damping,event,at,frequency_hz,smallest_zeta,smallest_zeta_point
m,,inflow_speed_m_s,0,zeta,positive to negative,2,2,-0.5,b
m,,inflow_speed_m_s,0,zeta_without_step,no crossing in range,,,-0.5,b
"n, broken",,,,,"REFUSED: the tracking breaks at 0 rad/s: modal assurance 0.5, needed above 0.9",,,,
"#;

const JSON: &str = r#"{
  "modes": [
    {
      "harmonic": null,
      "lines": [
        {
          "along": "inflow_speed_m_s",
          "crossings": [
            {
              "at": 2.0,
              "direction": "positive to negative",
              "flow_changes_frequency": false,
              "frequency_hz": 2.0
            }
          ],
          "crossings_without_step": [],
          "held_speed": 0.0,
          "no_crossing_in_range": false,
          "not_located": [],
          "smallest_zeta": -0.5,
          "smallest_zeta_point": "b"
        }
      ],
      "mode": "m",
      "rows": [
        {
          "frequency_hz": 2.0,
          "inflow_speed_m_s": 1.0,
          "k_a": 4.0,
          "mac": null,
          "marks": [
            "SIGN_FROM_TIME_STEP"
          ],
          "point": "a",
          "rotation_speed_rad_s": 0.0,
          "w_eff_rad_s": 12.5,
          "w_per_cycle": -3.0,
          "whirl": null,
          "zeta": 0.5,
          "zeta_a": 0.5,
          "zeta_step_estimate": 0.75,
          "zeta_without_step": -0.25
        },
        {
          "frequency_hz": 2.0,
          "inflow_speed_m_s": 3.0,
          "k_a": 4.0,
          "mac": null,
          "marks": [],
          "point": "b",
          "rotation_speed_rad_s": 0.0,
          "w_eff_rad_s": 12.5,
          "w_per_cycle": -3.0,
          "whirl": null,
          "zeta": -0.5,
          "zeta_a": -0.5,
          "zeta_step_estimate": 0.0,
          "zeta_without_step": -0.5
        },
        {
          "frequency_hz": 2.0,
          "inflow_speed_m_s": 4.0,
          "mac": null,
          "no_result": "x",
          "point": "c",
          "rotation_speed_rad_s": 0.0,
          "whirl": null
        }
      ],
      "track": 0,
      "zeta_s": 0.0,
      "zeta_s_stated": false
    },
    {
      "harmonic": null,
      "mode": "n, broken",
      "refused": "the tracking breaks at 0 rad/s: modal assurance 0.5, needed above 0.9",
      "track": 0,
      "zeta_s": 0.0,
      "zeta_s_stated": false
    }
  ]
}
"#;

fn result(zeta: f64, share: f64) -> ModeResult {
    ModeResult {
        omega: 4.0 * PI,
        amplitude: 1.0,
        modal_mass: 1.0,
        harmonic: Harmonic {
            mean: 0.0,
            in_phase: 0.0,
            quadrature: 0.0,
        },
        added_mass: 0.0,
        stiffness: 4.0,
        damping: 0.0,
        work_per_cycle: -3.0,
        work_by_faces: 0.0,
        damping_ratio: zeta,
        step_damping_estimate: share,
        step_share_estimate: share / zeta,
        omega_effective: 12.5,
        frequency_change: 0.0,
        flagged: false,
        cycle_change: 0.0,
    }
}

#[test]
fn b1_a_table_of_single_runs_keeps_its_bytes() {
    let points = [("a", 1.0), ("b", 3.0), ("c", 4.0)].map(|(name, inflow_speed)| OperatingPoint {
        name: name.into(),
        inflow_speed,
        rotation_speed: 0.0,
    });
    let found = [Ok(result(0.5, 0.75)), Ok(result(-0.5, 0.0)), Err("x".to_string())];
    let results: Vec<_> = points
        .iter()
        .zip(found)
        .map(|(p, m)| {
            Ok(PointResult {
                point: p.clone(),
                base: BaseState {
                    steps: 1,
                    change: 0.0,
                    digest: 0,
                },
                modes: vec![("m".into(), m)],
            })
        })
        .collect();
    let mode = |name: &str, mac: &'static [Option<f64>]| TrackedMode {
        name: name.into(),
        track: 0,
        harmonic: None,
        speeds: &[0.0],
        frequencies: &[Some(2.0)],
        mac,
        directions: &[],
        structural_damping: None,
    };
    let modes = [mode("m", &[None]), mode("n, broken", &[Some(0.5)])];
    let table = stability_table(&modes, &points, &results).unwrap();
    assert_eq!(table.to_csv(), ROWS);
    assert_eq!(table.onset_csv(), ONSETS);
    assert_eq!(table.to_json(), JSON);

    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1448_single");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("part.csv"), "speeds").unwrap();
    let files = table.write_beside(&dir.join("part.csv")).unwrap();
    for (name, text) in [
        ("part_stability.csv", ROWS),
        ("part_onset.csv", ONSETS),
        ("part_stability.json", JSON),
    ] {
        assert!(files.contains(&dir.join(name)), "{name}");
        assert_eq!(std::fs::read_to_string(dir.join(name)).unwrap(), text);
    }
}

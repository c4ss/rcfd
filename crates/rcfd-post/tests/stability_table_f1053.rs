//! F-1053 (ADR 1577): the aeroelastic stability table `rcfd_post::stability_table`: crossings (S), tracking (K), the share of
//! the time step (V), real Campbell tables (R) and Theodorsen's pitching section through the driver of F-1052 (T, N).

#[path = "common/theodorsen.rs"]
mod theodorsen;

use rcfd_core::vec3::{self, Vec3};
use rcfd_fem::builders::hex_box;
use rcfd_fem::hex20::{upgrade_to_hex20, upgrade_to_hex20_mapped};
use rcfd_fem::modal::ModalOptions;
use rcfd_fem::rotating::{RotatingOptions, RotatingPart, RotatingSector, Whirl};
use rcfd_fem::{Constraint, Material, SolidModel};
use rcfd_fv::cosim::{Fluid, Participant};
use rcfd_post::aerodamp_points::{
    force_digest, run_points, BaseSettings, BaseState, DrivenMode, DriverSettings, ModeResult, OperatingPoint,
    PointResult,
};
use rcfd_post::solid_aerodamp::Harmonic;
use rcfd_post::stability_table::{
    stability_table, Crossing, Line, Row, StabilityTable, TrackedMode, FLOW_CHANGES_FREQUENCY, SIGN_FROM_TIME_STEP,
};
use std::f64::consts::PI;

/// Measured values against their limits; every value is printed, the test fails at the end if any missed.
#[derive(Default)]
struct Checks(Vec<String>);

impl Checks {
    fn row(&mut self, id: &str, ok: bool, text: String) {
        println!("{id}: {text} {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(format!("{id}: {text}"));
        }
    }
    /// `value` against `exact`, relative.
    fn near(&mut self, id: &str, value: f64, exact: f64, limit: f64) {
        let e = (value - exact).abs() / exact.abs();
        self.row(
            id,
            e <= limit,
            format!("{value} for {exact}: {e:.2e} (limit {limit:.0e})"),
        );
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:#?}", self.0);
    }
}

// ---- results set by the test ----------------------------------------------------------------------------------------------

fn point(inflow_speed: f64, rotation_speed: f64) -> OperatingPoint {
    OperatingPoint {
        name: format!("U{inflow_speed} O{rotation_speed}"),
        inflow_speed,
        rotation_speed,
    }
}

/// A result with the damping ratio `zeta_a`, of which `share` is the time step's, at `frequency` Hz.
fn result(zeta_a: f64, share: f64, frequency: f64) -> ModeResult {
    let omega = 2.0 * PI * frequency;
    ModeResult {
        omega,
        amplitude: 1e-3,
        modal_mass: 1.0,
        harmonic: Harmonic {
            mean: 0.0,
            in_phase: 0.0,
            quadrature: 0.0,
        },
        added_mass: 0.0,
        stiffness: 0.3 * zeta_a + 0.1,
        damping: 0.0,
        work_per_cycle: -2.0 * PI * omega * omega * 1e-6 * zeta_a,
        work_by_faces: 0.0,
        damping_ratio: zeta_a,
        step_damping_estimate: share,
        step_share_estimate: share / zeta_a,
        omega_effective: omega * 1.001,
        frequency_change: 1e-3,
        flagged: false,
        cycle_change: 0.0,
    }
}

fn at_point(p: &OperatingPoint, modes: Vec<(String, Result<ModeResult, String>)>) -> Result<PointResult, String> {
    Ok(PointResult {
        point: p.clone(),
        base: BaseState {
            steps: 1,
            change: 0.0,
            digest: 0,
        },
        modes,
    })
}

const FREQUENCY: f64 = 12.5;

/// The line of one mode of constant frequency along inflow speeds with the given `(zeta_a, share)`; `None` is a mode without a
/// result.
fn along_inflow(zeta: &[(f64, Option<(f64, f64)>)]) -> (Vec<Row>, Line, StabilityTable) {
    let points: Vec<OperatingPoint> = zeta.iter().map(|(u, _)| point(*u, 0.0)).collect();
    let results: Vec<_> = zeta
        .iter()
        .zip(&points)
        .map(|((_, z), p)| {
            let r = z
                .map(|(z, s)| result(z, s, FREQUENCY))
                .ok_or("not periodic".to_string());
            at_point(p, vec![("m".into(), r)])
        })
        .collect();
    let mode = mode("m", &[0.0], &[Some(FREQUENCY)], &[None]);
    let table = stability_table(&[mode], &points, &results).unwrap();
    let (rows, lines) = table.modes[0].result.clone().unwrap();
    assert_eq!(lines.len(), 1, "one line along the inflow speed");
    (rows, lines[0].clone(), table)
}

fn plain(zeta: &[(f64, f64)]) -> Line {
    let with: Vec<_> = zeta.iter().map(|&(u, z)| (u, Some((z, 0.0)))).collect();
    along_inflow(&with).1
}

fn mode<'a>(name: &str, speeds: &'a [f64], frequencies: &'a [Option<f64>], mac: &'a [Option<f64>]) -> TrackedMode<'a> {
    TrackedMode {
        name: name.into(),
        track: 0,
        harmonic: None,
        speeds,
        frequencies,
        mac,
        directions: &[],
        structural_damping: None,
    }
}

/// (place, to unstable) of every crossing.
fn events(list: &[Crossing]) -> Vec<(f64, bool)> {
    list.iter().map(|c| (c.at, c.to_unstable)).collect()
}

#[test]
fn s1_the_onset_of_a_linear_family() {
    let mut ch = Checks::default();
    let places = [1.0, 2.5, 3.0, 7.0, 11.0, 11.5, 20.0];
    for (a, b) in [(0.02, 0.003), (0.7, 0.05), (3e-4, 9e-5)] {
        let id = format!("S1 a={a} b={b}");
        let line = plain(&places.map(|p| (p, a - b * p)));
        ch.row(
            &format!("{id} direction"),
            line.crossings.len() == 1 && line.onsets().count() == 1,
            format!("{:?}", line.crossings),
        );
        ch.near(&format!("{id} inflow"), line.crossings[0].at, a / b, 1e-12);

        // along the rotation speed, with a structural part taken from a, on a track of linear frequency
        let zeta_s = 0.25 * a;
        let frequencies = places.map(|p| Some(10.0 + 0.7 * p));
        let mut mac = [Some(0.99); 7];
        mac[0] = None;
        let points: Vec<_> = places.iter().map(|&p| point(8.0, p)).collect();
        let results: Vec<_> = points
            .iter()
            .map(|p| {
                let w = p.rotation_speed;
                at_point(
                    p,
                    vec![("m".into(), Ok(result(a - b * w - zeta_s, 0.0, 10.0 + 0.7 * w)))],
                )
            })
            .collect();
        let m = mode("m", &places, &frequencies, &mac).with_structural_damping(zeta_s);
        let table = stability_table(&[m], &points, &results).unwrap();
        let (_, lines) = table.modes[0].result.as_ref().unwrap();
        let onsets: Vec<&Crossing> = lines[0].onsets().collect();
        ch.row(
            &format!("{id} rotation"),
            lines.len() == 1 && onsets.len() == 1 && lines[0].held == 8.0,
            format!("{} line, {} onset", lines.len(), onsets.len()),
        );
        ch.near(&format!("{id} rotation"), onsets[0].at, a / b, 1e-12);
        ch.near(
            &format!("{id} frequency"),
            onsets[0].frequency,
            10.0 + 0.7 * a / b,
            1e-12,
        );
    }
    ch.finish();
}

#[test]
fn s2_s3_kinds_of_crossings() {
    let mut ch = Checks::default();
    let mut same = |id: &str, line: &Line, want: &[(f64, bool)]| {
        let got = events(&line.crossings);
        let ok = got.len() == want.len()
            && got
                .iter()
                .zip(want)
                .all(|(g, w)| g.1 == w.1 && (g.0 - w.0).abs() <= 1e-12 * w.0.abs());
        ch.row(id, ok && line.not_located.is_empty(), format!("{got:?} for {want:?}"));
    };
    let back = plain(&[(1.0, -2.0), (2.0, -1.0), (4.0, 3.0)]);
    same("S2 return", &back, &[(2.5, false)]);
    assert_eq!(back.onsets().count(), 0, "a return is no onset");
    // given out of order on purpose: the line sorts its points
    let two = plain(&[(4.0, -1.0), (1.0, 3.0), (5.0, 1.0), (2.0, 1.0), (3.0, -1.0)]);
    same("S2 two crossings", &two, &[(2.5, true), (4.5, false)]);
    let on = plain(&[(1.0, 0.3), (2.7, 0.0), (3.0, -0.1)]);
    same("S2 on a point", &on, &[(2.7, true)]);
    assert_eq!(on.crossings[0].at.to_bits(), 2.7f64.to_bits(), "the bits of the point");
    let on = plain(&[(1.0, -0.3), (2.7, 0.0), (3.0, 0.1)]);
    same("S2 on a point, return", &on, &[(2.7, false)]);
    let zeros = |s: f64| plain(&[(1.0, s), (2.0, 0.0), (3.0, 0.0), (4.0, 0.0), (5.0, -s)]);
    same("S2 zeros, onset", &zeros(1.0), &[(2.0, true)]);
    same("S2 zeros, return", &zeros(-1.0), &[(4.0, false)]);
    same("S2 touched", &plain(&[(1.0, 0.2), (2.0, 0.0), (3.0, 0.1)]), &[]);
    same("S2 at the end", &plain(&[(1.0, 0.2), (2.0, 0.1), (3.0, 0.0)]), &[]);
    same("S2 at the start", &plain(&[(1.0, 0.0), (2.0, -0.1)]), &[]);
    for (id, sign, smallest) in [("positive", 1.0, (0.1, "U2 O0")), ("negative", -1.0, (-0.4, "U3 O0"))] {
        let zeta = [(1.0, 0.2), (2.0, 0.1), (3.0, 0.4)].map(|(p, z)| (p, Some((sign * z, 0.0))));
        let (_, line, table) = along_inflow(&zeta);
        same(&format!("S2 all {id}"), &line, &[]);
        assert_eq!(line.smallest, Some((smallest.0, smallest.1.to_string())));
        let csv = table.onset_csv();
        let row = csv.lines().nth(1).unwrap();
        assert_eq!(
            row,
            format!(
                "m,,inflow_speed_m_s,0,zeta,no crossing in range,,,{},{}",
                smallest.0, smallest.1
            )
        );
        assert!(table.to_json().contains("\"no_crossing_in_range\": true"));
    }
    // S3: a/b = 20/3 lies beyond the last point
    let short = plain(&[1.0, 2.5, 3.0, 6.6].map(|p| (p, 0.02 - 0.003 * p)));
    same("S3 no extrapolation", &short, &[]);
    ch.finish();
}

#[test]
fn s4_nothing_is_interpolated_across_a_missing_point() {
    let zeta = [
        (1.0, Some((0.3, 0.0))),
        (2.0, None),
        (3.0, Some((-0.1, 0.0))),
        (4.0, Some((0.1, 0.0))),
    ];
    let (rows, line, table) = along_inflow(&zeta);
    assert_eq!(events(&line.crossings), [(3.5, false)]);
    assert_eq!(line.not_located.len(), 1);
    assert!(line.not_located[0].contains("'U1 O0'") && line.not_located[0].contains("'U3 O0'"));
    assert_eq!(rows.len(), 4);
    assert_eq!(rows[1].damping, Err("not periodic".to_string()));
    assert!(table
        .to_csv()
        .lines()
        .nth(2)
        .unwrap()
        .ends_with("NO_RESULT: not periodic"));
    assert!(table
        .onset_csv()
        .contains("not located: the damping changes sign between 'U1 O0' and 'U3 O0'"));
    // a point that failed as a whole
    let points = [point(1.0, 0.0), point(2.0, 0.0)];
    let ok = at_point(&points[0], vec![("m".into(), Ok(result(0.1, 0.0, FREQUENCY)))]);
    let results = [ok, Err("base state, \"not\" reached".into())];
    let m = mode("m", &[0.0], &[Some(FREQUENCY)], &[None]);
    let csv = stability_table(&[m], &points, &results).unwrap().to_csv();
    assert!(
        csv.ends_with(",\"NO_RESULT: base state, \"\"not\"\" reached\"\n"),
        "{csv}"
    );
}

type Found = Result<(Vec<Row>, Vec<Line>), String>;

/// Two modes, `a` with the given lists and `b` sound, at the rotation speeds `used`.
fn tracked(
    speeds: &[f64],
    frequencies: &[Option<f64>],
    mac: &[Option<f64>],
    used: &[f64],
    drive: f64,
) -> (Found, usize) {
    let sound: Vec<Option<f64>> = speeds.iter().map(|_| Some(3.0)).collect();
    let one: Vec<Option<f64>> = speeds.iter().map(|_| Some(1.0)).collect();
    let points: Vec<_> = used.iter().map(|&w| point(5.0, w)).collect();
    let results: Vec<_> = points
        .iter()
        .map(|p| {
            at_point(
                p,
                vec![
                    ("a".into(), Ok(result(0.1, 0.0, drive))),
                    ("b".into(), Ok(result(0.2, 0.0, 3.0))),
                ],
            )
        })
        .collect();
    let modes = [mode("a", speeds, frequencies, mac), mode("b", speeds, &sound, &one)];
    let t = stability_table(&modes, &points, &results).unwrap();
    let kept = t.modes[1].result.as_ref().unwrap().0.len();
    (t.modes[0].result.clone(), kept)
}

#[test]
fn k_a_track_that_breaks_is_refused_with_its_speed() {
    let speeds = [0.0, 10.0, 20.0, 30.0];
    let f = [Some(7.0); 4];
    let used = [0.0, 10.0, 20.0];
    let with = |m: f64| [None, Some(0.99), Some(m), Some(0.99)];
    let refused = |r: &Found, needs: &[&str]| {
        let e = r.as_ref().expect_err("refused");
        println!("{e}");
        assert!(needs.iter().all(|n| e.contains(n)), "{e}");
    };
    // K1
    for (m, shown) in [(0.9, "0.9"), (0.5, "0.5"), (f64::NAN, "NaN")] {
        let (a, b) = tracked(&speeds, &f, &with(m), &used, 7.0);
        refused(&a, &["breaks at 20 rad/s", shown]);
        assert_eq!(b, 3, "the other mode keeps its rows");
    }
    let (a, _) = tracked(&speeds, &f, &with(0.900_000_1), &used, 7.0);
    assert_eq!(a.unwrap().0.len(), 3);
    // a break at a speed of the table between the used ones counts, one above them does not
    let (a, _) = tracked(&speeds, &f, &with(0.5), &[0.0, 30.0], 7.0);
    refused(&a, &["breaks at 20 rad/s"]);
    let (a, _) = tracked(&speeds, &f, &with(0.5), &[0.0, 10.0], 7.0);
    assert!(a.is_ok());
    // K2
    let lost = [Some(7.0), Some(7.0), None, Some(7.0)];
    let (a, b) = tracked(&speeds, &lost, &[None, Some(0.99), None, Some(0.99)], &used, 7.0);
    refused(&a, &["no frequency at 20 rad/s"]);
    assert_eq!(b, 3);
    let (a, _) = tracked(&speeds, &f, &with(0.99), &used, 7.0 * (1.0 + 1e-6));
    refused(&a, &["at 0 rad/s", "not the same mode"]);
    let points = [point(5.0, 0.0), point(5.0, 12.0)];
    let results = points
        .clone()
        .map(|p| at_point(&p, vec![("a".into(), Ok(result(0.1, 0.0, 7.0)))]));
    let m = mode("a", &speeds, &f, &[None; 4]);
    let t = stability_table(std::slice::from_ref(&m), &points, &results).unwrap();
    refused(&t.modes[0].result, &["no speed 12 rad/s"]);
    assert!(t.to_csv().contains("REFUSED: the Campbell table has no speed 12 rad/s"));
    assert!(t.onset_csv().contains("REFUSED"));
    assert!(t.to_json().contains("\"refused\""));
    // errors of the whole table
    let twice = [points[0].clone(), points[0].clone()];
    let results_twice = [results[0].clone(), results[0].clone()];
    assert!(stability_table(std::slice::from_ref(&m), &twice, &results_twice).is_err());
    assert!(stability_table(&[m.clone(), m.clone()], &points, &results).is_err());
    assert!(stability_table(std::slice::from_ref(&m), &points, &results[..1]).is_err());
    assert!(stability_table(&[mode("a", &speeds, &f[..2], &[None; 4])], &points, &results).is_err());
    let negative = m.with_structural_damping(-0.1);
    let t = stability_table(&[negative], &points[..1], &results[..1]).unwrap();
    assert!(t.modes[0].result.is_err());
}

#[test]
fn v_the_share_of_the_time_step_is_shown_and_marked() {
    let mut ch = Checks::default();
    let cases = [
        (3e-3, 5e-3, true),
        (3e-3, 3e-3, true),
        (3e-3, 2e-3, false),
        (-1e-3, -2e-3, true),
        (0.0, 1e-3, true),
        (3e-3, 0.0, false),
    ];
    let zeta: Vec<_> = (1u8..)
        .zip(&cases)
        .map(|(u, &(z, s, _))| (f64::from(u), Some((z, s))))
        .collect();
    let (rows, _, table) = along_inflow(&zeta);
    let (csv, json) = (table.to_csv(), table.to_json());
    let header: Vec<&str> = csv.lines().next().unwrap().split(',').collect();
    let column = |name: &str| header.iter().position(|h| *h == name).unwrap();
    let marks: Vec<&str> = json.split("\"marks\": ").skip(1).collect();
    for (i, (z, s, marked)) in cases.into_iter().enumerate() {
        let cells: Vec<&str> = csv.lines().nth(i + 1).unwrap().split(',').collect();
        let in_csv = cells[column("marks")] == SIGN_FROM_TIME_STEP;
        let in_json = marks[i].split(']').next().unwrap().contains(SIGN_FROM_TIME_STEP);
        let share: f64 = cells[column("zeta_step_estimate")].parse().unwrap();
        let ok = in_csv == marked && in_json == marked && rows[i].damping.as_ref().unwrap().sign_from_step() == marked;
        ch.row(
            "V1",
            ok && share == s,
            format!("zeta {z}, share {s}: marked {in_csv}, {in_json}"),
        );
    }
    // V2: zeta = 1 - 0.1 p, of which 0.35 is the time step's: 10 and 6.5
    let line = along_inflow(&[2.0, 5.0, 8.0, 12.0].map(|p| (p, Some((1.0 - 0.1 * p, 0.35))))).1;
    ch.near("V2 with the share", line.crossings[0].at, 10.0, 1e-12);
    ch.near("V2 without it", line.without_step[0].at, 6.5, 1e-12);
    ch.row(
        "V2 directions",
        line.crossings.len() == 1
            && line.without_step.len() == 1
            && line.crossings[0].to_unstable
            && line.without_step[0].to_unstable,
        String::new(),
    );
    // a flagged row marks itself and the crossing beside it
    let points = [point(1.0, 0.0), point(2.0, 0.0)];
    let results = [(0.1, true), (-0.1, false)].map(|(z, flagged)| ModeResult {
        flagged,
        ..result(z, 0.0, FREQUENCY)
    });
    let results: Vec<_> = points
        .iter()
        .zip(results)
        .map(|(p, r)| at_point(p, vec![("m".into(), Ok(r))]))
        .collect();
    let m = mode("m", &[0.0], &[Some(FREQUENCY)], &[None]);
    let t = stability_table(&[m], &points, &results).unwrap();
    let flagged = |s: &str| s.matches(FLOW_CHANGES_FREQUENCY).count();
    ch.row(
        "V flag",
        flagged(&t.to_csv()) == 1 && flagged(&t.onset_csv()) == 2,
        t.onset_csv(),
    );
    ch.finish();
}

// ---- real Campbell tables ------------------------------------------------------------------------------------------------

const AXIS: Vec3 = [0.0, 0.0, 1.0];
const ORIGIN: Vec3 = [0.0; 3];
const SECTORS: usize = 6;

fn steel(mut m: SolidModel) -> SolidModel {
    m.add_material("all", Material::isotropic_elastic(2.0e11, 0.3, 7850.0, 0.0).unwrap())
        .unwrap();
    for c in 0..3 {
        m.add_constraint(Constraint::displacement("xmin", c, 0.0)).unwrap();
    }
    m
}

/// The radial beam of ADR 0403, coarser.
fn beam() -> SolidModel {
    let base = hex_box([0.0, -0.03, -0.025], [1.0, 0.06, 0.05], [4, 1, 1]).unwrap();
    steel(SolidModel::new(upgrade_to_hex20(&base).unwrap().0))
}

/// The disc sector of ADR 0411.
fn sector() -> SolidModel {
    let base = hex_box([0.25, 0.0, -0.1], [0.75, 2.0 * PI / SECTORS as f64, 0.2], [2, 1, 1]).unwrap();
    let mesh = upgrade_to_hex20_mapped(&base, |p| [p[0] * p[1].cos(), p[0] * p[1].sin(), p[2]]);
    let mut m = steel(SolidModel::new(mesh.unwrap().0));
    m.add_constraint(Constraint::cyclic("ymin", "ymax", AXIS, ORIGIN, SECTORS))
        .unwrap();
    m
}

/// The numbers of a JSON text after `"key": `, in order, as Rust reads them.
fn json_numbers(json: &str, key: &str) -> Vec<f64> {
    json.lines()
        .filter_map(|l| l.trim().strip_prefix(&format!("\"{key}\": ")))
        .map(|v| v.trim_end_matches(',').parse().unwrap())
        .collect()
}

/// Checks R1 to R3 for modes of real tables; `campbell` is the text of their Campbell file.
fn real_table(id: &str, modes: &[TrackedMode], campbell: &str) {
    let speeds = modes[0].speeds;
    let points: Vec<_> = speeds.iter().flat_map(|&w| [6.0, 9.0].map(|u| point(u, w))).collect();
    let results: Vec<_> = points
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let j = speeds.iter().position(|w| *w == p.rotation_speed).unwrap();
            let of = |(n, m): (usize, &TrackedMode)| {
                let zeta = 0.01 / (1.0 + n as f64) - 0.003 * i as f64;
                (m.name.clone(), Ok(result(zeta, 1e-3 / 3.0, m.frequencies[j].unwrap())))
            };
            at_point(p, modes.iter().enumerate().map(of).collect())
        })
        .collect();
    let table = stability_table(modes, &points, &results).unwrap();

    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("f1053_{id}"));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("campbell.csv");
    std::fs::write(&file, campbell).unwrap();
    let written = table.write_beside(&file).unwrap();
    assert_eq!(std::fs::read(&file).unwrap(), campbell.as_bytes(), "R2 {id}");
    let names: Vec<_> = written
        .iter()
        .map(|p| p.file_name().unwrap().to_str().unwrap())
        .collect();
    assert_eq!(
        names,
        [
            "campbell_stability.csv",
            "campbell_onset.csv",
            "campbell_stability.json"
        ]
    );
    let read = |k: usize| std::fs::read_to_string(&written[k]).unwrap();
    let (csv, json) = (read(0), read(2));
    assert!(table.write_beside(&dir.join("absent.csv")).is_err());

    let header: Vec<&str> = csv.lines().next().unwrap().split(',').collect();
    assert_eq!(
        csv.lines().count(),
        1 + modes.len() * points.len(),
        "one row per mode and point"
    );
    let mut row = 0;
    for (m, s) in modes.iter().zip(&table.modes) {
        let rows = &s.result.as_ref().unwrap().0;
        assert_eq!(rows.len(), points.len());
        for (r, p) in rows.iter().zip(&points) {
            let j = speeds.iter().position(|w| *w == p.rotation_speed).unwrap();
            let f = m.frequencies[j].unwrap();
            assert_eq!(r.frequency.to_bits(), f.to_bits(), "R1 {id}");
            let direction = m.directions.get(j).copied().flatten();
            assert_eq!(r.direction, direction);
            let cells: Vec<&str> = csv.lines().nth(row + 1).unwrap().split(',').collect();
            let cell = |name: &str| cells[header.iter().position(|h| *h == name).unwrap()];
            assert_eq!(cell("mode"), m.name);
            assert_eq!(cell("point"), p.name);
            assert_eq!(cell("whirl"), direction.map_or("", Whirl::name));
            assert_eq!(cell("harmonic"), m.harmonic.map_or(String::new(), |k| k.to_string()));
            let d = r.damping.as_ref().unwrap();
            for (name, value) in [
                ("rotation_speed_rad_s", p.rotation_speed),
                ("inflow_speed_m_s", p.inflow_speed),
                ("frequency_hz", f),
                ("zeta_a", d.aerodynamic),
                ("zeta", d.total),
                ("zeta_step_estimate", d.step_share),
                ("zeta_without_step", d.without_step()),
                ("w_per_cycle", d.work_per_cycle),
                ("k_a", d.stiffness),
                ("w_eff_rad_s", d.omega_effective),
            ] {
                let from_csv: f64 = cell(name).parse().unwrap();
                assert_eq!(from_csv.to_bits(), value.to_bits(), "R3 {id} {name} in the CSV");
                // the crossings have frequencies too: only the rows' are counted there
                if name != "frequency_hz" {
                    let from_json = json_numbers(&json, name)[row];
                    assert_eq!(from_json.to_bits(), value.to_bits(), "R3 {id} {name} in the JSON");
                }
            }
            assert!(json.contains(&format!("\"frequency_hz\": {}", serde_json::json!(f))));
            row += 1;
        }
    }
    println!("R {id}: {row} rows, every number with its bits, met");
}

fn options(modes: usize) -> RotatingOptions {
    let mut o = ModalOptions::new(modes).tolerance(1e-9);
    o.max_iterations = 400;
    RotatingOptions::new(modes).modal(o)
}

#[test]
fn r_the_rows_of_real_campbell_tables() {
    let (model, speeds) = (beam(), [0.0, 50.0, 100.0]);
    let part = RotatingPart::new(&model, AXIS, ORIGIN, &options(2)).unwrap();
    let plain = part.campbell(&speeds).unwrap();
    let modes = [0, 1].map(|t| TrackedMode::of(&format!("track {t}"), &plain, t).unwrap());
    assert!(TrackedMode::of("none", &plain, 2).is_err());
    real_table("beam", &modes, &plain.to_csv());

    let whirl = part.whirl_campbell(&speeds).unwrap();
    let modes = [0, 1].map(|t| TrackedMode::of_whirl(&format!("whirl {t}"), &whirl, t).unwrap());
    assert!(modes
        .iter()
        .all(|m| m.directions[0].is_none() && m.directions[1].is_some()));
    real_table("whirl", &modes, &whirl.to_csv());

    let model = sector();
    let rotor = RotatingSector::new(&model, &options(2)).unwrap();
    let cyclic = rotor.campbell(&[1], &speeds).unwrap();
    let family = &cyclic.families[0].table;
    // the waves of both ways use the track of index 1
    let modes = [1, SECTORS - 1].map(|k| {
        let m = TrackedMode::of(&format!("index {k}"), family, 0).unwrap();
        m.with_harmonic(k)
    });
    real_table("sector", &modes, &cyclic.to_csv());
}

// ---- Theodorsen's section ------------------------------------------------------------------------------------------------

const RHO: f64 = 1.2;
const B: f64 = 1.0;
const OMEGA: f64 = 10.0;
const INERTIA: f64 = 1e6;
const STEPS: usize = 48;
const FACES: usize = 8;

/// The moment about the leading edge per radian of pitch over `rho U^2 b^2`; `wake` off sets C = 1 (N1).
fn moment(k: f64, wake: bool) -> theodorsen::C {
    if wake {
        return theodorsen::closed_form((0.0, k), (0.0, 0.0), -1.0).1;
    }
    // equation (XX) with a = -1 and C = 1
    (PI * 1.125 * k * k - PI, -1.5 * PI * k - 1.5 * PI * k)
}

#[derive(Clone)]
struct State {
    time: f64,
    angle: f64,
    forces: Vec<Vec3>,
}

/// ADR 1577, "Mock": a plate from the leading edge `x = 0` to `x = 2 b`.
struct Section {
    gain: theodorsen::C,
    state: State,
    kept: Option<State>,
}

impl Section {
    fn new(speed: f64, wake: bool) -> Self {
        let m = moment(OMEGA * B / speed, wake);
        let gain = theodorsen::scale(m, RHO * speed * speed * B * B);
        let state = State {
            time: 0.0,
            angle: 0.0,
            forces: vec![vec3::ZERO; FACES],
        };
        Section {
            gain,
            state,
            kept: None,
        }
    }
}

impl Participant for Section {
    fn name(&self) -> &str {
        "Theodorsen's section"
    }
    fn time(&self) -> f64 {
        self.state.time
    }
    fn checkpoint(&mut self) -> Result<(), String> {
        self.kept = Some(self.state.clone());
        Ok(())
    }
    fn restore(&mut self) -> Result<(), String> {
        self.state = self.kept.clone().ok_or("no checkpoint")?;
        Ok(())
    }
}

impl Fluid for Section {
    fn point_coordinates(&self) -> Vec<Vec3> {
        (0..2 * (FACES + 1))
            .map(|p| [2.0 * B * (p / 2) as f64 / FACES as f64, 0.0, (p % 2) as f64])
            .collect()
    }
    fn face_points(&self) -> Vec<Vec<usize>> {
        (0..FACES).map(|f| [0, 2, 3, 1].map(|q| 2 * f + q).to_vec()).collect()
    }
    fn forces(&self) -> Result<Vec<Vec3>, String> {
        Ok(self.state.forces.clone())
    }
    fn advance(&mut self, dt: f64, d: &[Vec3]) -> Result<Vec<Vec3>, String> {
        // nose up: the trailing edge goes down
        let angle = -d[2 * FACES][1] / (2.0 * B);
        let (sin, cos) = (2.0 * PI / STEPS as f64).sin_cos();
        let rate = (angle * cos - self.state.angle) / sin;
        let moment = self.gain.0 * angle + self.gain.1 * rate;
        // equal forces along y: the arms of the face centres sum to b FACES
        let force = -moment / (B * FACES as f64);
        self.state = State {
            time: self.state.time + dt,
            angle,
            forces: vec![[0.0, force, 0.0]; FACES],
        };
        self.forces()
    }
}

/// The line of the pitch mode at the registered inflow speeds, by the driver of F-1052.
fn section_line(structural_damping: f64, wake: bool) -> Line {
    let mut speeds: Vec<f64> = (1..=11).map(|i| 50.0 * f64::from(i)).collect();
    speeds.extend([247.5, 247.75, 248.0, 248.25, 289.5, 289.75, 290.0]);
    let points: Vec<_> = speeds.iter().map(|&u| point(u, 0.0)).collect();
    let mut settings = DriverSettings::new(BaseSettings {
        dt: 0.01,
        max_steps: 10,
        settled_steps: 2,
        tolerance: 1e-12,
    });
    (settings.steps_per_cycle, settings.cycles) = (STEPS, 3);
    let results = run_points(
        &points,
        &settings,
        |p| Ok(Section::new(p.inflow_speed, wake)),
        |_, fluid| {
            Ok(vec![DrivenMode {
                name: "pitch".into(),
                shape: fluid.point_coordinates().iter().map(|x| [0.0, -x[0], 0.0]).collect(),
                shape_imag: None,
                omega: OMEGA,
                modal_mass: INERTIA,
                amplitude: 1e-3,
            }])
        },
        force_digest,
    );
    let f = [Some(OMEGA / (2.0 * PI))];
    let pitch = mode("pitch", &[0.0], &f, &[None]).with_structural_damping(structural_damping);
    let table = stability_table(&[pitch], &points, &results).unwrap();
    print!("{}{}", table.to_csv(), table.onset_csv());
    table.modes[0].result.as_ref().unwrap().1[0].clone()
}

#[test]
fn t1_n1_the_onset_of_theodorsens_section() {
    let mut ch = Checks::default();
    // computed in the registration from equation (XX) of NACA Report 496
    for (zeta_s, onset) in [(0.0, 247.877_499_901), (1e-5, 289.728_060_649)] {
        let line = section_line(zeta_s, true);
        ch.row(
            &format!("T1 zeta_s={zeta_s} one onset"),
            line.crossings.len() == 1 && line.onsets().count() == 1 && line.not_located.is_empty(),
            format!("{:?}", line.crossings),
        );
        ch.near(&format!("T1 zeta_s={zeta_s}"), line.crossings[0].at, onset, 1e-6);
    }
    let line = section_line(0.0, false);
    ch.row(
        "N1 no wake, no crossing",
        line.crossings.is_empty() && line.not_located.is_empty(),
        format!("smallest zeta {:?}", line.smallest),
    );
    ch.finish();
}

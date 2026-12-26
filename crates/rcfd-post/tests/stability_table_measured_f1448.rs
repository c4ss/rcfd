//! F-1448 (ADR 1584): the stability table with the damping extrapolated over the time step and the measured share of the step
//! (E, T, K), and the onset along a schedule on which both speeds change (L).

#[path = "common/theodorsen.rs"]
mod theodorsen;

use rcfd_core::vec3::Vec3;
use rcfd_fv::cosim::{Fluid, Participant};
use rcfd_post::aerodamp_extrapolation::{run_point_extrapolated, ExtrapolatedPoint};
use rcfd_post::aerodamp_points::{
    force_digest, run_points, BaseSettings, DrivenMode, DriverSettings, OperatingPoint, PointResult,
};
use rcfd_post::stability_table::{
    stability_table, stability_table_extrapolated, Damping, Line, Row, Schedule, ScheduleLine, StabilityTable,
    TrackedMode, SIGN_FROM_TIME_STEP, SINGLE_RUN_HAS_OTHER_SIGN,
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
        let e = ((value - exact) / exact).abs();
        self.row(
            id,
            e <= limit,
            format!("{value:e} for {exact:e}: {e:.2e} (limit {limit:.0e})"),
        );
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:#?}", self.0);
    }
}

fn point(inflow_speed: f64, rotation_speed: f64) -> OperatingPoint {
    OperatingPoint {
        name: format!("U{inflow_speed} O{rotation_speed}"),
        inflow_speed,
        rotation_speed,
    }
}

// ---- one fluid for all: a force on one coordinate ------------------------------------------------------------------------

/// One face on four points. The coordinate `a` is minus the displacement of the points 1 and 2 along y, the force on `a` is
/// `on_place a + (on_rate + per_theta w dt) a'/w`, with `a'/w` exact for a harmonic motion at any step.
#[derive(Clone)]
struct Plate {
    omega: f64,
    on_place: f64,
    on_rate: f64,
    per_theta: f64,
    /// time, coordinate, force
    now: [f64; 3],
    kept: [f64; 3],
}

/// The shape of the coordinate: a turn about the points 0 and 3. The face moves by half of it, so that a force `-2 f` on the
/// face does the work of `f` on the coordinate.
const SHAPE: [Vec3; 4] = [[0.0; 3], [0.0, -1.0, 0.0], [0.0, -1.0, 0.0], [0.0; 3]];

impl Participant for Plate {
    fn name(&self) -> &str {
        "plate"
    }
    fn time(&self) -> f64 {
        self.now[0]
    }
    fn checkpoint(&mut self) -> Result<(), String> {
        self.kept = self.now;
        Ok(())
    }
    fn restore(&mut self) -> Result<(), String> {
        self.now = self.kept;
        Ok(())
    }
}

impl Fluid for Plate {
    fn point_coordinates(&self) -> Vec<Vec3> {
        vec![[0.0; 3], [1.0, 0.0, 0.0], [1.0, 0.0, 1.0], [0.0, 0.0, 1.0]]
    }
    fn face_points(&self) -> Vec<Vec<usize>> {
        vec![vec![0, 1, 2, 3]]
    }
    fn forces(&self) -> Result<Vec<Vec3>, String> {
        Ok(vec![[0.0, -2.0 * self.now[2], 0.0]])
    }
    fn advance(&mut self, dt: f64, d: &[Vec3]) -> Result<Vec<Vec3>, String> {
        let theta = self.omega * dt;
        let place = -d[1][1];
        let rate = (place * theta.cos() - self.now[1]) / theta.sin();
        let force = self.on_place * place + (self.on_rate + self.per_theta * theta) * rate;
        self.now = [self.now[0] + dt, place, force];
        self.forces()
    }
}

/// A mode of the plate with the frequency `omega` at every speed of `speeds`.
struct Setup {
    omega: f64,
    mass: f64,
    steps: usize,
    speeds: Vec<f64>,
    frequencies: Vec<Option<f64>>,
    mac: Vec<Option<f64>>,
}

impl Setup {
    fn new(omega: f64, mass: f64, steps: usize, speeds: &[f64]) -> Self {
        Setup {
            omega,
            mass,
            steps,
            speeds: speeds.to_vec(),
            frequencies: vec![Some(omega / (2.0 * PI)); speeds.len()],
            mac: (0..speeds.len()).map(|j| (j > 0).then_some(0.99)).collect(),
        }
    }

    fn mode(&self) -> TrackedMode<'_> {
        TrackedMode {
            name: "m".into(),
            track: 0,
            harmonic: None,
            speeds: &self.speeds,
            frequencies: &self.frequencies,
            mac: &self.mac,
            directions: &[],
            structural_damping: None,
        }
    }

    fn driven(&self) -> Vec<DrivenMode> {
        vec![DrivenMode {
            name: "m".into(),
            shape: SHAPE.to_vec(),
            shape_imag: None,
            omega: self.omega,
            modal_mass: self.mass,
            amplitude: 1e-3,
        }]
    }

    fn settings(&self) -> DriverSettings {
        let mut s = DriverSettings::new(BaseSettings {
            dt: 0.01,
            max_steps: 10,
            settled_steps: 2,
            tolerance: 1e-12,
        });
        (s.steps_per_cycle, s.cycles) = (self.steps, 3);
        s
    }

    /// The plate with the damping ratio `zeta` and `share` more of it at `steps` steps per cycle.
    fn plate(&self, zeta: f64, share: f64) -> Plate {
        let unit = 2.0 * self.omega * self.omega * self.mass;
        Plate {
            omega: self.omega,
            on_place: 0.0,
            on_rate: -zeta * unit,
            per_theta: -share * unit * self.steps as f64 / (2.0 * PI),
            now: [0.0; 3],
            kept: [0.0; 3],
        }
    }

    fn both(
        &self,
        points: &[OperatingPoint],
        fluid: impl Fn(&OperatingPoint) -> Plate,
    ) -> Vec<Result<ExtrapolatedPoint, String>> {
        let one = |p| run_point_extrapolated(&mut fluid(p), p, &self.driven(), &self.settings(), force_digest);
        points.iter().map(one).collect()
    }

    fn single(
        &self,
        points: &[OperatingPoint],
        fluid: impl Fn(&OperatingPoint) -> Plate,
    ) -> Vec<Result<PointResult, String>> {
        run_points(
            points,
            &self.settings(),
            |p| Ok(fluid(p)),
            |_, _| Ok(self.driven()),
            force_digest,
        )
    }
}

fn rows(table: &StabilityTable) -> Vec<(&Row, &Damping)> {
    let rows = &table.modes[0].result.as_ref().unwrap().0;
    rows.iter().map(|r| (r, r.damping.as_ref().unwrap())).collect()
}

fn line(table: &StabilityTable) -> &Line {
    &table.modes[0].result.as_ref().unwrap().1[0]
}

fn column<'t>(csv: &'t str, name: &str) -> Vec<&'t str> {
    let k = csv.lines().next().unwrap().split(',').position(|h| h == name);
    let k = k.unwrap_or_else(|| panic!("no column {name}"));
    csv.lines().skip(1).map(|l| l.split(',').nth(k).unwrap()).collect()
}

/// (zeta, share, marked) of the registration.
const STEP_ERRORS: [(f64, f64, bool); 5] = [
    (3e-3, 5e-3, false),
    (3e-3, -2e-3, false),
    (3e-3, -5e-3, true),
    (-1e-3, 4e-3, true),
    (-1e-3, -4e-3, false),
];

#[test]
fn e_k_a_set_error_of_the_step_is_measured_and_marked() {
    let mut ch = Checks::default();
    let setup = Setup::new(9.0, 2.0, 40, &[0.0]);
    let points: Vec<_> = (1u8..=5).map(|u| point(f64::from(u), 0.0)).collect();
    let of = |p: &OperatingPoint| STEP_ERRORS[p.inflow_speed as usize - 1];
    let fluid = |p: &OperatingPoint| setup.plate(of(p).0, of(p).1);
    let measured = stability_table_extrapolated(&[setup.mode()], &points, &setup.both(&points, fluid)).unwrap();
    let single = stability_table(&[setup.mode()], &points, &setup.single(&points, fluid)).unwrap();

    let (csv, json) = (measured.to_csv(), measured.to_json());
    print!("{csv}{}", measured.onset_csv());
    let marks = column(&csv, "marks");
    let in_json: Vec<&str> = json.split("\"marks\": ").skip(1).collect();
    for (i, (((_, d), (_, s)), (zeta, share, marked))) in rows(&measured)
        .into_iter()
        .zip(rows(&single))
        .zip(STEP_ERRORS)
        .enumerate()
    {
        ch.near(&format!("E1 {i} zeta"), d.aerodynamic, zeta, 1e-10);
        ch.near(&format!("E1 {i} share"), d.step_share, share, 1e-10);
        ch.near(
            &format!("E1 {i} share, CSV"),
            column(&csv, "zeta_step_measured")[i].parse().unwrap(),
            share,
            1e-10,
        );
        ch.near(&format!("E3 {i} single run"), s.aerodynamic, zeta + share, 1e-10);
        let seen = [
            d.sign_from_step(),
            marks[i] == SINGLE_RUN_HAS_OTHER_SIGN,
            in_json[i]
                .split(']')
                .next()
                .unwrap()
                .contains(SINGLE_RUN_HAS_OTHER_SIGN),
        ];
        ch.row(
            &format!("E2 {i}"),
            seen == [marked; 3],
            format!("marked {seen:?} for {marked}"),
        );
        ch.row(
            &format!("K1 {i}"),
            d.measured && !s.measured,
            "the row says which share it has".into(),
        );
    }

    // K1: no word of one kind in the outputs of the other
    let of_measured = [
        "zeta_step_measured",
        "zeta_step_from",
        "zeta_single_run",
        SINGLE_RUN_HAS_OTHER_SIGN,
    ];
    let of_single = ["zeta_step_estimate", "zeta_without_step", SIGN_FROM_TIME_STEP];
    let rows_of = |t: &StabilityTable| [t.to_csv(), t.to_json()];
    for text in rows_of(&measured) {
        ch.row(
            "K1 measured",
            of_measured.iter().all(|w| text.contains(w)),
            "has its words".into(),
        );
        ch.row(
            "K1 measured",
            !of_single.iter().any(|w| text.contains(w)),
            "has none of the single runs".into(),
        );
    }
    for text in rows_of(&single) {
        ch.row(
            "K1 single",
            !of_measured.iter().any(|w| text.contains(w)),
            "has none of the measured".into(),
        );
    }
    let onsets = [measured.onset_csv(), single.onset_csv()];
    ch.row(
        "K1 onsets",
        onsets[0].contains("zeta_single_run") && !onsets[0].contains("zeta_without_step"),
        "of the measured kind".into(),
    );
    ch.row(
        "K1 onsets",
        !onsets[1].contains("zeta_single_run"),
        "of single runs".into(),
    );
    ch.row(
        "K1 column",
        column(&csv, "zeta_step_from") == ["measured"; 5],
        "says measured in every row".into(),
    );
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1448_kinds");
    std::fs::create_dir_all(&dir).unwrap();
    let campbell = dir.join("part.csv");
    std::fs::write(&campbell, "speeds").unwrap();
    let mut files = measured.write_beside(&campbell).unwrap();
    let ends = files
        .iter()
        .all(|f| f.file_stem().unwrap().to_str().unwrap().ends_with("_extrapolated"));
    files.extend(single.write_beside(&campbell).unwrap());
    files.sort();
    files.dedup();
    ch.row("K1 files", ends && files.len() == 6, format!("{files:?}"));

    // a point that failed keeps its row and its kind
    let failed = [Err("no base state".to_string())];
    let table = stability_table_extrapolated(&[setup.mode()], &points[..1], &failed).unwrap();
    let csv = table.to_csv();
    ch.row(
        "K1 failed point",
        column(&csv, "zeta_step_from") == ["measured"] && column(&csv, "marks") == ["NO_RESULT: no base state"],
        csv.clone(),
    );
    ch.finish();
}

#[test]
fn t_theodorsens_section_is_not_marked() {
    let mut ch = Checks::default();
    let (rho, omega) = (1.2, 10.0);
    let setup = Setup::new(omega, 1e6, 48, &[0.0]);
    let mut speeds: Vec<f64> = (1..=11).map(|i| 50.0 * f64::from(i)).collect();
    speeds.extend([247.5, 247.75, 248.0, 248.25, 289.5, 289.75, 290.0]);
    let points: Vec<_> = speeds.iter().map(|&u| point(u, 0.0)).collect();
    let fluid = |p: &OperatingPoint| {
        let u = p.inflow_speed;
        let m = theodorsen::closed_form((0.0, omega / u), (0.0, 0.0), -1.0).1;
        Plate {
            on_place: rho * u * u * m.0,
            on_rate: rho * u * u * m.1,
            ..setup.plate(0.0, 0.0)
        }
    };
    let both = setup.both(&points, fluid);
    for (zeta_s, onset) in [(0.0, 247.877_499_901), (1e-5, 289.728_060_649)] {
        let mode = setup.mode().with_structural_damping(zeta_s);
        let table = stability_table_extrapolated(&[mode], &points, &both).unwrap();
        let found = &line(&table).crossings;
        ch.row(
            &format!("T1 zeta_s={zeta_s}"),
            found.len() == 1 && found[0].to_unstable,
            format!("{found:?}"),
        );
        ch.near(&format!("T1 zeta_s={zeta_s}"), found[0].at, onset, 1e-6);
        let marked = rows(&table).iter().filter(|(_, d)| d.sign_from_step()).count();
        let words = table.to_csv().matches(SINGLE_RUN_HAS_OTHER_SIGN).count();
        ch.row(
            &format!("T2 zeta_s={zeta_s}"),
            marked + words == 0,
            format!("{marked} rows marked"),
        );
        let share = |(r, d): &(&Row, &Damping)| ((d.step_share / d.aerodynamic).abs(), r.point.name.clone());
        let largest = rows(&table)
            .iter()
            .map(share)
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .unwrap();
        ch.row(
            &format!("T3 zeta_s={zeta_s}"),
            largest.0 <= 1e-10,
            format!("largest share {:.2e} at {} (limit 1e-10)", largest.0, largest.1),
        );
    }
    let table = stability_table(&[setup.mode()], &points, &setup.single(&points, fluid)).unwrap();
    let unstable: Vec<bool> = rows(&table)
        .iter()
        .filter(|(_, d)| d.total < 0.0)
        .map(|(_, d)| d.sign_from_step())
        .collect();
    ch.row(
        "T4 single runs",
        unstable.len() == 12 && unstable.iter().all(|m| *m),
        format!("{} unstable rows, marked {unstable:?}", unstable.len()),
    );
    ch.finish();
}

const LINE: [(f64, f64); 5] = [(4.0, 4.0), (7.0, 7.0), (10.0, 10.0), (13.0, 10.0), (17.0, 10.0)];

/// The table on the points of [`LINE`] with `zeta = 0.02 - u U - 5e-4 O` and a share of 3e-3; `lost` has no result.
fn turbine(u: f64, lost: Option<usize>) -> StabilityTable {
    let setup = Setup::new(9.0, 2.0, 40, &[4.0, 7.0, 10.0]);
    let points = LINE.map(|(u, o)| point(u, o));
    let mut results = setup.both(&points, |p| {
        setup.plate(0.02 - u * p.inflow_speed - 5e-4 * p.rotation_speed, 3e-3)
    });
    if let Some(i) = lost {
        results[i] = Err("lost".into());
    }
    stability_table_extrapolated(&[setup.mode()], &points, &results).unwrap()
}

fn schedule(places: &[f64], points: &[(f64, f64)]) -> Schedule {
    Schedule {
        name: "operating line".into(),
        parameter: "s".into(),
        points: places
            .iter()
            .zip(points)
            .map(|(s, (u, o))| (*s, point(*u, *o).name))
            .collect(),
    }
}

fn along(table: &StabilityTable, s: &Schedule) -> ScheduleLine {
    let t = table.along(s).unwrap();
    print!("{}", t.to_csv());
    t.modes[0].2.clone().unwrap()
}

#[test]
fn l_the_onset_along_a_schedule() {
    let mut ch = Checks::default();
    let wind = LINE.map(|p| p.0);
    let mut onset = |id: &str, l: &ScheduleLine, want: [f64; 3], limit: f64| {
        let one = l.crossings.len() == 1 && l.crossings[0].crossing.to_unstable && l.not_located.is_empty();
        ch.row(id, one, format!("{:?}", l.crossings));
        let c = &l.crossings[0];
        for (name, got, want) in [
            ("parameter", c.crossing.at, want[0]),
            ("inflow", c.inflow_speed, want[1]),
            ("rotation", c.rotation_speed, want[2]),
        ] {
            ch.near(&format!("{id} {name}"), got, want, limit);
        }
    };
    let table = turbine(1.2e-3, None);
    let constant = along(&table, &schedule(&wind, &LINE));
    onset("L1 constant rotation", &constant, [12.5, 12.5, 10.0], 1e-10);
    let rising = along(&turbine(2e-3, None), &schedule(&wind, &LINE));
    onset("L1 rising rotation", &rising, [8.0; 3], 1e-10);
    // another parameter: another number at the same place
    let other = along(&table, &schedule(&[100.0, 130.0, 200.0, 210.0, 300.0], &LINE));
    let at = &constant.crossings[0];
    let want = [200.0 + 10.0 * 2.5 / 3.0, at.inflow_speed, at.rotation_speed];
    onset("L2", &other, want, 1e-12);

    // L3
    let short = along(&table, &schedule(&wind[..3], &LINE[..3]));
    assert!(short.crossings.is_empty() && short.not_located.is_empty());
    assert_eq!(short.smallest.as_ref().unwrap().1, "U10 O10");
    let mut reversed = LINE;
    reversed.reverse();
    let back = along(&table, &schedule(&wind, &reversed));
    assert_eq!(back.crossings.len(), 1);
    assert!(!back.crossings[0].crossing.to_unstable, "a return, no onset");
    let gap = along(&turbine(1.2e-3, Some(3)), &schedule(&wind, &LINE));
    assert!(gap.crossings.is_empty() && gap.not_located.len() == 1);
    assert!(gap.not_located[0].contains("'U10 O10' and 'U17 O10'"));
    let refused = |s: Schedule, word: &str| {
        let e = table.along(&s).unwrap_err();
        println!("{e}");
        assert!(e.contains(word), "{e}");
    };
    refused(schedule(&wind[..1], &LINE[..1]), "two points");
    refused(schedule(&[1.0, 2.0], &[LINE[0], (5.0, 5.0)]), "no point 'U5 O5'");
    refused(schedule(&[1.0, 2.0, 3.0], &[LINE[0], LINE[1], LINE[0]]), "named twice");
    refused(schedule(&[1.0, 1.0], &LINE[..2]), "must rise");
    refused(schedule(&[1.0, f64::NAN], &LINE[..2]), "must rise");
    ch.finish();
}

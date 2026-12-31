//! F-1658 (ADR 1740), check D: a strength line whose height and slope change with temperature. The lines at the rows of the
//! table and at both ends of the way give the shortest life of all temperatures on it. Loads multiplied by a factor.

use rcfd_fem::fatigue::{
    evaluate_lines, Equivalent, FatigueSpec, MeanStress, MeanStressCorrection, SnCurve, StrengthLine, StrengthTable,
};
use rcfd_fem::Load;

const T: [f64; 4] = [300.0, 400.0, 520.0, 700.0];
const S: [f64; 4] = [1.6e8, 1.1e8, 1.3e8, 0.5e8];
const B: [f64; 4] = [-0.08, -0.12, -0.07, -0.16];
const U: [f64; 4] = [6e8, 4.2e8, 5e8, 3e8];
const CYCLES: f64 = 1e7;
const SAMPLES: usize = 2000;

fn linear(column: &[f64; 4], t: f64) -> f64 {
    let i = (0..2).find(|&i| t <= T[i + 1]).unwrap_or(2);
    column[i] + (t - T[i]) / (T[i + 1] - T[i]) * (column[i + 1] - column[i])
}

/// The life by hand of an amplitude and a mean at a temperature.
fn life(a: f64, m: f64, t: f64, gerber: bool) -> f64 {
    let r = m.max(0.0) / linear(&U, t);
    let equivalent = a / (1.0 - if gerber { r * r } else { r });
    CYCLES * (equivalent / linear(&S, t)).powf(1.0 / linear(&B, t))
}

fn table() -> StrengthTable {
    StrengthTable {
        temperatures: T.to_vec(),
        strength: S.to_vec(),
        cycles: Some(CYCLES),
        exponent: B.to_vec(),
        endurance: Vec::new(),
        mean_strength: U.to_vec(),
    }
}

fn base(gerber: bool) -> FatigueSpec {
    let kind = if gerber {
        MeanStress::Gerber { ultimate: 1e9 }
    } else {
        MeanStress::Goodman { ultimate: 1e9 }
    };
    let curve = SnCurve::basquin(1e9, -0.1).unwrap();
    FatigueSpec::new(curve, MeanStressCorrection::new(kind), Equivalent::VonMises)
}

/// Numbers in 0..1 by a linear congruence.
struct Random(u64);

impl Random {
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

#[test]
fn d_the_worst_line_on_the_way_is_that_of_a_row_or_an_end() {
    let (mut above, mut off, mut inside, mut cold) = (0.0_f64, 0.0_f64, 0, 0);
    for gerber in [false, true] {
        let mut random = Random(1658);
        for _ in 0..200 {
            let (a, m) = (2e7 + 1.8e8 * random.next(), 2.6e8 * random.next() - 4e7);
            let (t1, t2) = (300.0 + 400.0 * random.next(), 300.0 + 400.0 * random.next());
            let lines: Vec<StrengthLine> = table().lines(&base(gerber), t1, t2).unwrap();
            let tensor = |s: f64| [s, 0.0, 0.0, 0.0, 0.0, 0.0];
            let r = evaluate_lines(&lines, &tensor(m + a), &tensor(m - a)).unwrap();
            let at = |k: usize| t1 + (t2 - t1) * k as f64 / SAMPLES as f64;
            let least = (0..=SAMPLES)
                .map(|k| life(a, m, at(k), gerber))
                .fold(f64::INFINITY, f64::min);
            above = above.max(r.point.life / least - 1.0);
            let ends = [t1, t2]
                .into_iter()
                .chain(T.into_iter().filter(|t| (*t - t1) * (*t - t2) < 0.0));
            let of_rows: Vec<(f64, f64)> = ends.map(|t| (life(a, m, t, gerber), t)).collect();
            let want = of_rows.iter().map(|x| x.0).fold(f64::INFINITY, f64::min);
            off = off.max((r.point.life / want - 1.0).abs());
            let t = lines[r.line].temperature;
            inside += usize::from(T.contains(&t));
            cold += usize::from(t == t1.min(t2));
        }
    }
    println!("D above the samples {above:e}, off the best row {off:e}; {inside} at a row, {cold} at the colder end");
    assert!(above <= 1e-12, "{above:e}");
    assert!(off <= 1e-12, "{off:e}");
    // else the check would say nothing about them
    assert!(inside > 20 && cold > 20);
}

#[test]
fn d_constant_columns_and_a_missing_one() {
    let mut t = table();
    (t.exponent, t.mean_strength) = (vec![-0.1], Vec::new());
    let lines = t.lines(&base(false), 300.0, 300.0).unwrap();
    assert_eq!(lines.len(), 1);
    let (sigma_f, b) = lines[0].spec.curve.basquin_numbers().unwrap();
    assert_eq!((sigma_f, b), (S[0] / (2.0 * CYCLES).powf(-0.1), -0.1));
    assert_eq!(lines[0].spec.mean, base(false).mean);
    t.exponent.clear();
    assert!(t.lines(&base(false), 300.0, 400.0).is_err());
    assert!(table().lines(&base(false), 299.0, 400.0).is_err());
}

#[test]
fn a_load_times_a_factor() {
    let spun = |w: f64| Load::centrifugal([0.0, 0.0, 1.0], [0.0; 3], w);
    let twice = spun(3.0).scaled(4.0).unwrap();
    assert_eq!(twice, spun(6.0));
    assert!(spun(3.0).scaled(-1.0).is_err());
    let pull = |f: f64| Load::nodal_force("end", [f, 0.0, 2.0 * f]);
    assert_eq!(pull(3.0).scaled(-2.0).unwrap(), pull(-6.0));
    assert!(pull(1.0).scaled(f64::NAN).is_err());
    assert!(Load::temperature(vec![300.0], 300.0).scaled(2.0).is_err());
}

//! Table of flat flames over pressure, unburnt temperature, equivalence ratio and share of burnt gas in the fresh mixture
//! (roadmap F-1556, ADR 1668), its lookup and its text file.

use crate::equil::{equilibrium, Constraint};
use crate::flame::{solve, FlameError, FlameOptions, Fresh, Model};
use crate::mech::Mechanism;
use crate::mixfrac::{mix_streams, stoichiometric_z, Stream};

/// Names of the four axes, in order.
pub const AXES: [&str; 4] = ["pressure", "temperature", "equivalence_ratio", "burnt_share"];
const HEAD: &str = "rcfd-flame-table 1";

/// State of one flame of the table, or between its nodes.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    /// Speed relative to the fresh gas, m/s.
    pub speed: f64,
    /// Thickness by the largest temperature gradient, m.
    pub thickness: f64,
    /// Temperature of the burnt gas, K.
    pub t_burnt: f64,
    /// Mass fractions of the burnt gas.
    pub y_burnt: Vec<f64>,
}

/// The table. The last axis runs fastest in `entries`.
#[derive(Debug, Clone, PartialEq)]
pub struct FlameTable {
    /// Species of the burnt states.
    pub species: Vec<String>,
    /// Nodes of the four axes ([`AXES`]): Pa, K, -, mass share; strictly increasing.
    pub axes: [Vec<f64>; 4],
    /// One entry for each combination of nodes.
    pub entries: Vec<Entry>,
}

fn err<T>(s: String) -> Result<T, FlameError> {
    Err(FlameError(s))
}

/// Fresh mixture of `fuel` and `oxidiser` (species and moles) at equivalence ratio `phi`, of which the mass share `burnt` is
/// replaced by the same mixture burnt to equilibrium at constant pressure and cooled to `t`.
pub fn fresh_mixture(
    mech: &Mechanism,
    fuel: &[(&str, f64)],
    oxidiser: &[(&str, f64)],
    p: f64,
    t: f64,
    phi: f64,
    burnt: f64,
) -> Result<Fresh, FlameError> {
    if !(p > 0.0 && phi > 0.0 && (0.0..1.0).contains(&burnt)) {
        return err(format!(
            "flame mixture: pressure {p} and equivalence ratio {phi} must be positive, the burnt share {burnt} from 0 to below 1"
        ));
    }
    let e = |e: crate::mixfrac::MixError| FlameError(format!("flame mixture: {e}"));
    let f = Stream::from_moles(mech, fuel, t).map_err(e)?;
    let o = Stream::from_moles(mech, oxidiser, t).map_err(e)?;
    let zs = stoichiometric_z(mech, &f, &o).map_err(e)?;
    let r = phi * zs / (1.0 - zs);
    let mut y = mix_streams(mech, &f, &o, r / (1.0 + r)).0;
    if burnt > 0.0 {
        let eq = equilibrium(mech, &mech.y_to_x(&y), t, p, Constraint::HP)
            .map_err(|e| FlameError(format!("flame mixture: burnt gas: {e}")))?;
        for (y, b) in y.iter_mut().zip(&eq.y) {
            *y += burnt * (b - *y);
        }
    }
    Ok(Fresh { p, t, y })
}

/// Nodes and weights of the interpolation at `x`: a polynomial through the four nearest nodes (fewer on a short axis).
fn weights(axis: &[f64], x: f64, log: bool, name: &str) -> Result<Vec<(usize, f64)>, FlameError> {
    let n = axis.len();
    if !(x >= axis[0] && x <= axis[n - 1]) {
        return err(format!(
            "flame table: {name} = {x} is outside the table ({} to {})",
            axis[0],
            axis[n - 1]
        ));
    }
    let c = |v: f64| if log { v.ln() } else { v };
    let i = axis.partition_point(|a| *a <= x).clamp(1, n.max(2) - 1);
    let k = n.min(4);
    let first = i.saturating_sub(2).min(n - k);
    let at = first..first + k;
    Ok(at
        .clone()
        .map(|a| {
            let w = at
                .clone()
                .filter(|b| *b != a)
                .map(|b| (c(x) - c(axis[b])) / (c(axis[a]) - c(axis[b])))
                .product();
            (a, w)
        })
        .collect())
}

impl FlameTable {
    /// Solve a flame at every combination of the nodes `axes`.
    pub fn build(
        mech: &Mechanism,
        model: &Model,
        fuel: &[(&str, f64)],
        oxidiser: &[(&str, f64)],
        axes: [Vec<f64>; 4],
        opts: &FlameOptions,
    ) -> Result<FlameTable, FlameError> {
        check_axes(&axes)?;
        let mut entries: Vec<Entry> = Vec::new();
        for &p in &axes[0] {
            for &t in &axes[1] {
                for &phi in &axes[2] {
                    for &b in &axes[3] {
                        let mut o = *opts;
                        if let Some(e) = entries.last() {
                            o.speed_guess = e.speed;
                        }
                        let at = |e: FlameError| {
                            FlameError(format!(
                                "flame table at {p} Pa, {t} K, equivalence ratio {phi}, burnt share {b}: {e}"
                            ))
                        };
                        let fresh = fresh_mixture(mech, fuel, oxidiser, p, t, phi, b).map_err(at)?;
                        let f = solve(mech, model, &fresh, &o).map_err(at)?;
                        entries.push(Entry {
                            speed: f.speed(),
                            thickness: f.thickness(),
                            t_burnt: f.t_burnt(),
                            y_burnt: f.y[f.y.len() - 1].clone(),
                        });
                    }
                }
            }
        }
        Ok(FlameTable {
            species: mech.species.iter().map(|s| s.name.clone()).collect(),
            axes,
            entries,
        })
    }

    /// State at `[pressure, temperature, equivalence ratio, burnt share]`. Speed and thickness are interpolated in their
    /// logarithm, pressure and temperature enter by theirs. A point outside the table is an error that names the axis.
    pub fn lookup(&self, at: [f64; 4]) -> Result<Entry, FlameError> {
        let mut w = vec![(0usize, 1.0)];
        for q in 0..4 {
            let n = self.axes[q].len();
            let a = weights(&self.axes[q], at[q], q < 2, AXES[q])?;
            w = w
                .iter()
                .flat_map(|&(i, v)| a.iter().map(move |&(j, u)| (i * n + j, v * u)))
                .collect();
        }
        let sum = |f: &dyn Fn(&Entry) -> f64| w.iter().map(|&(i, v)| v * f(&self.entries[i])).sum::<f64>();
        Ok(Entry {
            speed: sum(&|e| e.speed.ln()).exp(),
            thickness: sum(&|e| e.thickness.ln()).exp(),
            t_burnt: sum(&|e| e.t_burnt),
            y_burnt: (0..self.species.len()).map(|k| sum(&|e| e.y_burnt[k])).collect(),
        })
    }

    /// The text of the table file; every number reads back to the same bits.
    pub fn write(&self) -> String {
        let row = |v: &[f64]| v.iter().map(|x| format!(" {x:e}")).collect::<String>();
        let mut s = format!("{HEAD}\nspecies {}\n", self.species.join(" "));
        for (name, a) in AXES.iter().zip(&self.axes) {
            s.push_str(&format!("{name}{}\n", row(a)));
        }
        for e in &self.entries {
            s.push_str(&format!(
                "flame{}{}\n",
                row(&[e.speed, e.thickness, e.t_burnt]),
                row(&e.y_burnt)
            ));
        }
        s
    }

    /// Read the text of a table file. An error names the line.
    pub fn read(text: &str) -> Result<FlameTable, FlameError> {
        let mut lines = text.lines().enumerate().map(|(i, l)| (i + 1, l));
        let mut next = |key: &str| -> Result<(usize, Vec<&str>), FlameError> {
            match lines.next() {
                Some((i, l)) if l.split_whitespace().next() == Some(key) => {
                    Ok((i, l.split_whitespace().skip(1).collect()))
                }
                Some((i, _)) => err(format!("flame table file, line {i}: expected '{key}'")),
                None => err(format!("flame table file: it ends where '{key}' is expected")),
            }
        };
        let nums = |i: usize, w: &[&str]| -> Result<Vec<f64>, FlameError> {
            w.iter()
                .map(|w| match w.parse::<f64>() {
                    Ok(v) if v.is_finite() => Ok(v),
                    _ => err(format!("flame table file, line {i}: '{w}' is not a number")),
                })
                .collect()
        };
        let (name, version) = HEAD.split_once(' ').unwrap_or((HEAD, ""));
        let (i, v) = next(name)?;
        if v != [version] {
            return err(format!(
                "flame table file, line {i}: version {} is not {version}",
                v.join(" ")
            ));
        }
        let species: Vec<String> = next("species")?.1.iter().map(|s| s.to_string()).collect();
        let mut axes: [Vec<f64>; 4] = Default::default();
        for (name, a) in AXES.iter().zip(axes.iter_mut()) {
            let (i, w) = next(name)?;
            *a = nums(i, &w)?;
        }
        check_axes(&axes)?;
        let mut entries = Vec::new();
        for _ in 0..axes.iter().map(Vec::len).product() {
            let (i, w) = next("flame")?;
            let v = nums(i, &w)?;
            if v.len() != 3 + species.len() || !v[..3].iter().all(|x| *x > 0.0) {
                return err(format!(
                    "flame table file, line {i}: needs speed, thickness and temperature, all positive, and {} mass fractions",
                    species.len()
                ));
            }
            entries.push(Entry {
                speed: v[0],
                thickness: v[1],
                t_burnt: v[2],
                y_burnt: v[3..].to_vec(),
            });
        }
        if let Some((i, _)) = lines.find(|(_, l)| !l.trim().is_empty()) {
            return err(format!(
                "flame table file, line {i}: more flames than the axes have nodes"
            ));
        }
        Ok(FlameTable { species, axes, entries })
    }
}

fn check_axes(axes: &[Vec<f64>; 4]) -> Result<(), FlameError> {
    for (name, a) in AXES.iter().zip(axes) {
        if a.is_empty() || a.windows(2).any(|w| !(w[1] > w[0])) || !(a[0] >= 0.0) {
            return err(format!(
                "flame table: axis {name} must be a strictly increasing list without negative values"
            ));
        }
    }
    if !(axes[0][0] > 0.0 && axes[1][0] > 0.0) {
        return err("flame table: pressures and temperatures must be positive".into());
    }
    Ok(())
}

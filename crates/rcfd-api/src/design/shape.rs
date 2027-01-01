//! Limits on the shape of a candidate (F-1572, ADR 1758 D7 and D8): a constraint of a study whose metric begins with
//! [`PREFIX`] is measured on the boundary of the candidate's mesh before any run. A candidate that breaks one gets no run;
//! its record holds the measured values.

use super::store::CondResult;
use super::study::{Cmp, ConstraintDef, StudyDef};
use crate::case::Case;
use rcfd_core::vec3::{add, cross, dot, norm, sub, Vec3};
use rcfd_io::common::SurfaceImport;
use rcfd_io::named_surface;
use rcfd_mesh::shape_report::{check_closed, shape_report, ShapeEntry, ShapeOptions, ShapeReport};
use std::collections::BTreeMap;

/// What the metric of a limit on the shape begins with.
pub const PREFIX: &str = "shape:";
/// The status of a condition whose candidate broke a limit on its shape.
pub const STATUS: &str = "shape_limit";

const VALUES: [&str; 7] = [
    "size_x",
    "size_y",
    "size_z",
    "area",
    "volume",
    "least_thickness",
    "greatest_thickness",
];

/// What a metric asks for.
#[derive(Debug, PartialEq)]
enum Wanted<'a> {
    /// One of [`VALUES`], of the whole surface or of a region.
    Value(Option<&'a str>, &'static str),
    /// The least distance of two regions.
    Distance(&'a str, &'a str),
}

/// Whether `metric` is one of the shape.
pub fn is_shape(metric: &str) -> bool {
    metric.starts_with(PREFIX)
}

/// The constraints of `def` on the shape.
pub fn limits(def: &StudyDef) -> impl Iterator<Item = &ConstraintDef> {
    def.constraints.iter().filter(|c| is_shape(&c.metric))
}

fn wanted(metric: &str) -> Result<Wanted<'_>, String> {
    let rest = metric.strip_prefix(PREFIX).unwrap_or(metric);
    if let Some((a, b)) = rest.strip_prefix("distance:").and_then(|r| r.split_once(':')) {
        if a.is_empty() || b.is_empty() || a == b {
            return Err(format!("{metric}: a distance is between two regions"));
        }
        return Ok(Wanted::Distance(a, b));
    }
    let (region, name) = match rest.rsplit_once(':') {
        Some((r, n)) => (Some(r), n),
        None => (None, rest),
    };
    match VALUES.iter().find(|v| **v == name) {
        Some(&"volume") if region.is_some() => Err(format!("{metric}: a region has no volume")),
        Some(v) if region != Some("") => Ok(Wanted::Value(region, v)),
        _ => Err(format!(
            "{metric}: not a value of the shape; valid: {PREFIX}<value> or {PREFIX}<region>:<value> with {}, and \
             {PREFIX}distance:<region>:<region>",
            VALUES.join(", ")
        )),
    }
}

/// Why the shape metrics of `def` cannot be used, by their names alone.
pub fn check_names(def: &StudyDef) -> Result<(), String> {
    if let Some(o) = def.objectives.iter().find(|o| is_shape(&o.metric)) {
        return Err(format!(
            "objective '{}': a value of the shape is a constraint, not an objective",
            o.metric
        ));
    }
    limits(def).try_for_each(|c| wanted(&c.metric).map(drop).map_err(|e| format!("constraint {e}")))
}

/// [`check_names`], and whether every region is there and every value can be measured on `base`'s mesh.
pub fn check(base: &Case, def: &StudyDef) -> Result<(), String> {
    check_names(def)?;
    match limits(def).next() {
        Some(_) => measured(def, base).map(drop).map_err(|e| format!("constraint {e}")),
        None => Ok(()),
    }
}

/// How far `v` breaks `c`, in its scale; 0 within the limit.
pub fn excess(c: &ConstraintDef, v: f64) -> f64 {
    let over = match c.cmp {
        Cmp::Le => v - c.limit,
        Cmp::Ge => c.limit - v,
    };
    (over / c.scale).max(0.0)
}

/// The values that the limits of `def` name, on the boundary of `case`'s mesh; lengths in m.
fn measured(def: &StudyDef, case: &Case) -> Result<BTreeMap<String, f64>, String> {
    let mesh = crate::sim::build_mesh(case).map_err(|d| {
        let list: Vec<String> = d.iter().map(ToString::to_string).collect();
        format!(
            "the shape is not measured, the mesh does not build: {}",
            list.join("; ")
        )
    })?;
    let s = named_surface::of_mesh(&mesh).map_err(|e| format!("the shape is not measured: {e}"))?;
    check_closed(&s.surface, &s.patches).map_err(|e| format!("the shape is not measured: {e}"))?;
    let metrics: Vec<&str> = limits(def).map(|c| c.metric.as_str()).collect();
    values(&s, &metrics)
}

/// The values of `metrics` on `s`.
fn values(s: &SurfaceImport, metrics: &[&str]) -> Result<BTreeMap<String, f64>, String> {
    let tag = |metric: &str, region: &str| {
        s.patches
            .iter()
            .position(|p| p == region)
            .map(|i| i as u32)
            .ok_or_else(|| {
                format!(
                    "{metric}: the mesh has no region '{region}'; it has {}",
                    s.patches.join(", ")
                )
            })
    };
    let list: Vec<(&str, Wanted)> = metrics
        .iter()
        .map(|&m| Ok((m, wanted(m)?)))
        .collect::<Result<_, String>>()?;
    let mut opt = ShapeOptions::default();
    let mut thick = false;
    for (m, w) in &list {
        match w {
            Wanted::Distance(a, b) => opt.between.push((tag(m, a)?, tag(m, b)?)),
            Wanted::Value(r, v) => {
                r.map(|r| tag(m, r)).transpose()?;
                thick |= v.ends_with("thickness");
            }
        }
    }
    // the report samples the whole surface, which extents, areas and the volume do not need
    let report = match thick || !opt.between.is_empty() {
        true => {
            Some(shape_report(&s.surface, &s.patches, &opt).map_err(|e| format!("the shape is not measured: {e}"))?)
        }
        false => None,
    };
    let mut out = BTreeMap::new();
    for (m, w) in &list {
        let v = match w {
            Wanted::Distance(a, b) => report.as_ref().and_then(|r| distance(r, a, b)),
            Wanted::Value(region, v) if v.ends_with("thickness") => {
                report.as_ref().and_then(|r| entry(r, *region)).and_then(|e| match *v {
                    "least_thickness" => e.least_thickness.map(|w| w.value),
                    _ => e.greatest_thickness.map(|b| b.value),
                })
            }
            Wanted::Value(region, v) => {
                let t = region.map(|r| tag(m, r)).transpose()?;
                Some(plain(s, t, v))
            }
        };
        let v = v.filter(|v| v.is_finite());
        out.insert(
            m.to_string(),
            v.ok_or_else(|| format!("{m}: this shape has no such value"))?,
        );
    }
    Ok(out)
}

fn entry<'a>(r: &'a ShapeReport, region: Option<&str>) -> Option<&'a ShapeEntry> {
    match region {
        None => Some(&r.total),
        Some(n) => r.regions.iter().find(|e| e.name.as_deref() == Some(n)),
    }
}

fn distance(r: &ShapeReport, a: &str, b: &str) -> Option<f64> {
    r.between
        .iter()
        .find(|d| (d.a == a && d.b == b) || (d.a == b && d.b == a))
        .map(|d| d.distance)
}

/// An extent, the area or the volume of the triangles with `tag`, or of all.
fn plain(s: &SurfaceImport, tag: Option<u32>, value: &str) -> f64 {
    let f = &s.surface;
    let tris = || {
        f.tris
            .iter()
            .zip(&f.tags)
            .filter(move |(_, t)| tag.is_none_or(|g| g == **t))
            .map(|(t, _)| t.map(|i| f.points[i]))
    };
    let normal = |[a, b, c]: [Vec3; 3]| cross(sub(b, a), sub(c, a));
    let extent = |k: usize| {
        let (lo, hi) = tris()
            .flatten()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| {
                (lo.min(p[k]), hi.max(p[k]))
            });
        hi - lo
    };
    match value {
        "size_x" => extent(0),
        "size_y" => extent(1),
        "size_z" => extent(2),
        "area" => tris().map(|t| 0.5 * norm(normal(t))).sum(),
        _ => {
            // about a point of the surface, so that a part far from the origin loses no digits
            let o = f.points.first().copied().unwrap_or_default();
            let at = |[a, b, c]: [Vec3; 3]| sub(add(add(a, b), c), [3.0 * o[0], 3.0 * o[1], 3.0 * o[2]]);
            tris().map(|t| dot(normal(t), at(t)) / 18.0).sum()
        }
    }
}

/// The shape of a candidate at each condition.
#[derive(Debug, Clone, Default)]
pub struct Shape {
    /// The values of each condition; empty without a limit on the shape.
    values: Vec<BTreeMap<String, f64>>,
    /// What each condition breaks.
    broken: Vec<Vec<String>>,
}

impl Shape {
    /// The shape of the candidate whose case at condition `i` is `case(i)`, or why it cannot be measured. Without a limit
    /// on the shape no case is asked for.
    pub fn of(def: &StudyDef, case: impl Fn(usize) -> Result<Case, String>) -> Result<Shape, String> {
        let mut out = Shape::default();
        if limits(def).next().is_none() {
            return Ok(out);
        }
        let mut last = None;
        for (i, cond) in def.conditions.iter().enumerate() {
            let c = case(i)?;
            // conditions seldom change the mesh
            let mesh = c.tree.to_json()["mesh"].clone();
            let v = match (&last, out.values.last()) {
                (Some(m), Some(v)) if *m == mesh => v.clone(),
                _ => measured(def, &c).map_err(|e| format!("condition '{}': {e}", cond.label))?,
            };
            last = Some(mesh);
            let broken = limits(def)
                .filter(|c| excess(c, v[&c.metric]) > 0.0)
                .map(|c| {
                    let side = match c.cmp {
                        Cmp::Le => "above",
                        Cmp::Ge => "below",
                    };
                    format!("{} = {} is {side} the limit {}", c.metric, v[&c.metric], c.limit)
                })
                .collect();
            out.values.push(v);
            out.broken.push(broken);
        }
        Ok(out)
    }

    /// The results of a candidate that breaks a limit, which gets no run; `None` within all of them.
    pub fn stopped(&self, def: &StudyDef) -> Option<Vec<CondResult>> {
        let mut all: Vec<&str> = Vec::new();
        for b in self.broken.iter().flatten() {
            if !all.contains(&b.as_str()) {
                all.push(b);
            }
        }
        if all.is_empty() {
            return None;
        }
        let message = format!("{}; no run was made", all.join("; "));
        let one = |(c, v): (&super::study::Condition, &BTreeMap<String, f64>)| CondResult {
            metrics: v.clone(),
            ..CondResult::failure(&c.label, STATUS, message.clone())
        };
        Some(def.conditions.iter().zip(&self.values).map(one).collect())
    }

    /// Put the values beside the reports of the runs.
    pub fn add_to(&self, out: &mut [CondResult]) {
        for (r, v) in out.iter_mut().zip(&self.values).filter(|(r, _)| r.ok) {
            r.metrics.extend(v.iter().map(|(k, x)| (k.clone(), *x)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn l3_the_names_of_the_values() {
        assert_eq!(wanted("shape:size_y"), Ok(Wanted::Value(None, "size_y")));
        assert_eq!(wanted("shape:wall:area"), Ok(Wanted::Value(Some("wall"), "area")));
        assert_eq!(wanted("shape:distance:a:b"), Ok(Wanted::Distance("a", "b")));
        for bad in [
            "",
            "size",
            ":area",
            "wall:volume",
            "distance:a",
            "distance:a:a",
            "wall:",
            "area:",
        ] {
            assert!(wanted(&format!("{PREFIX}{bad}")).is_err(), "{bad}");
        }
    }
}

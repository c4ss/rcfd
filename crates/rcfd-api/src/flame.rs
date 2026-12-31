//! A flame started by a spark in a gas of changing density (F-1682, ADR 1766): `flame.model = "progress_variable"` burns the gas
//! that `species.<name>` make up (F-1555). The fresh gas is `species.<name>.initial`, the burnt gas the equilibrium that
//! `rcfd-reactor` gives for the same elements, or a given one; `rcfd_fv::varden` carries the mass share of burnt gas.

use crate::case::{Case, Diagnostic};
use crate::scalars::section_names;
use crate::sim::{get_f, get_s, get_v};
use rcfd_core::settings::Schema;
use rcfd_core::Dimension;
use rcfd_fv::varden::{FlameSettings, GasMixture, GasSpecies, Spark, SpeciesDiffusion, ThermoRange};
use rcfd_reactor::equil::{equilibrium, Constraint};
use rcfd_reactor::mech::Mechanism;

/// Name of the field of the mass share of burnt gas.
pub const FIELD: &str = "burnt";
/// Fewest cells across the front for the speed to hold (ADR 1766, check P3).
const FEW: f64 = 3.0;

fn diag(path: impl Into<String>, message: impl Into<String>) -> Diagnostic {
    Diagnostic {
        path: path.into(),
        line: None,
        message: message.into(),
    }
}

/// Does the gas of the case burn?
pub fn enabled(case: &Case) -> bool {
    get_s(case, "flame.model") == "progress_variable"
}

/// Schema of the `flame` section.
pub fn schema() -> Schema {
    let from = |default: f64, doc: &str| Schema::float(default).at_least(0.0).doc(doc);
    let spark = Schema::object()
        .doc("A ball of burnt gas that starts the flame")
        .field("position", Schema::list(Schema::float(0.0)).doc("Middle [x, y, z] (m)"))
        .field(
            "radius",
            from(0.0, "Radius of the burnt gas (m)").dim(Dimension::LENGTH),
        )
        .field(
            "time",
            Schema::float(0.0)
                .dim(Dimension::TIME)
                .doc("Time at which it starts (s)"),
        )
        .field(
            "duration",
            from(
                0.0,
                "Time over which it is formed (s); 0 = the time the flame needs for the radius",
            )
            .dim(Dimension::TIME),
        );
    Schema::object()
        .doc("A premixed flame started by a spark (F-1682, ADR 1766): needs fluid.density = ideal_gas and the gas as species.<name>")
        .field(
            "model",
            Schema::enumeration("off", &["off", "progress_variable"])
                .doc("off, or progress_variable: fresh gas turns into burnt gas in a front that travels with speed"),
        )
        .field(
            "speed",
            from(0.0, "Speed of the flame relative to the fresh gas (m/s) at the reference state").dim(Dimension::VELOCITY),
        )
        .field(
            "pressure_exponent",
            Schema::float(0.0).doc("Exponent a in speed (p/p_ref)^a (T_fresh/T_ref)^b"),
        )
        .field(
            "temperature_exponent",
            Schema::float(0.0).doc("Exponent b in speed (p/p_ref)^a (T_fresh/T_ref)^b"),
        )
        .field(
            "reference_pressure",
            from(0.0, "Pressure at which speed holds (Pa); 0 = the start").dim(Dimension::PRESSURE),
        )
        .field(
            "reference_temperature",
            from(0.0, "Temperature of the fresh gas at which speed holds (K); 0 = the start").dim(Dimension::TEMPERATURE),
        )
        .field(
            "burnt",
            Schema::enumeration("equilibrium_volume", &["equilibrium_volume", "equilibrium_pressure", "given"])
                .doc("Composition of the burnt gas: the equilibrium of the start state at constant volume or at constant pressure, among the species of the case, or species.<name>.burnt"),
        )
        .field(
            "cells",
            Schema::float(5.0)
                .range(1.0, 100.0)
                .doc("Cells across the front, which is as thick as the mesh needs; below 3 the speed is not held"),
        )
        .field(
            "thickness",
            from(0.0, "Thickness of the front (m) in place of cells; 0 = from the mesh").dim(Dimension::LENGTH),
        )
        .field("sparks", Schema::named(spark).doc("Sparks by name"))
}

/// Settings checks.
pub(crate) fn check(case: &Case) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    let names = section_names(case, "species");
    let on = enabled(case);
    let given = on && get_s(case, "flame.burnt") == "given";
    for n in &names {
        let key = format!("species.{n}.burnt");
        let v = get_f(case, &key);
        if v != 0.0 && !given {
            out.push(diag(
                &key,
                "a share in the burnt gas needs flame.model = \"progress_variable\" and flame.burnt = \"given\"",
            ));
        } else if !(0.0..=1.0).contains(&v) {
            out.push(diag(&key, "a mass share lies between 0 and 1"));
        }
    }
    if !on {
        return out;
    }
    if !crate::gas_species::enabled(case) {
        out.push(diag(
            "flame.model",
            "a flame needs a gas made of species: fluid.density = \"ideal_gas\", fluid.thermo and species.<name>",
        ));
        return out;
    }
    if get_f(case, "flame.speed") <= 0.0 {
        out.push(diag(
            "flame.speed",
            "a flame needs a speed relative to the fresh gas above 0 (m/s)",
        ));
    }
    if !get_s(case, "initial.temperature_expression").trim().is_empty() {
        out.push(diag(
            "initial.temperature_expression",
            "a flame starts in fresh gas of one temperature for now: give initial.temperature",
        ));
    }
    for n in &names {
        let p = |f: &str| format!("species.{n}.{f}");
        if !get_s(case, &p("initial_expression")).trim().is_empty() {
            out.push(diag(
                p("initial_expression"),
                "a flame starts in fresh gas of one composition for now: give initial",
            ));
        }
        for f in ["diffusivity", "schmidt"] {
            if get_f(case, &p(f)) != 0.0 {
                out.push(diag(
                    p(f),
                    "beside a flame the species do not diffuse one by one: fresh and burnt gas have a fixed composition; remove it",
                ));
            }
        }
    }
    if given {
        let sum: f64 = names.iter().map(|n| get_f(case, &format!("species.{n}.burnt"))).sum();
        if (sum - 1.0).abs() > 1e-9 {
            out.push(diag(
                "flame.burnt",
                format!("the shares species.<name>.burnt sum to {sum}, not 1"),
            ));
        }
    }
    let sparks = case.tree.names("flame.sparks").unwrap_or_default();
    if sparks.is_empty() {
        out.push(diag(
            "flame.sparks",
            "without a spark nothing burns: add flame.sparks.<name> with position, radius and time",
        ));
    }
    for s in sparks {
        let p = |f: &str| format!("flame.sparks.{s}.{f}");
        if get_f(case, &p("radius")) <= 0.0 {
            out.push(diag(p("radius"), "a spark needs a radius above 0 (m)"));
        }
        if case.get(&p("position")).ok().and_then(|v| v.as_array().map(Vec::len)) != Some(3) {
            out.push(diag(p("position"), "a spark needs its position [x, y, z] (m)"));
        }
    }
    out
}

/// The gas `y` of `species` as one species of the name `name`: the polynomials are the sums over its parts.
fn lump(name: &str, species: &[GasSpecies], y: &[f64]) -> GasSpecies {
    let parts: Vec<(&GasSpecies, f64)> = species
        .iter()
        .zip(y)
        .filter(|(_, y)| **y != 0.0)
        .map(|(s, y)| (s, y / s.w))
        .collect();
    let moles: f64 = parts.iter().map(|(_, n)| n).sum();
    let end = |s: &GasSpecies| s.ranges.last().map_or(0.0, |r| r.t_high);
    let low = parts.iter().map(|(s, _)| s.ranges[0].t_low).fold(0.0, f64::max);
    let high = parts.iter().map(|(s, _)| end(s)).fold(f64::INFINITY, f64::min);
    let mut cuts: Vec<f64> = parts
        .iter()
        .flat_map(|(s, _)| s.ranges.iter().map(|r| r.t_low))
        .collect();
    cuts.retain(|t| *t > low && *t < high);
    cuts.extend([low, high]);
    cuts.sort_by(f64::total_cmp);
    cuts.dedup();
    let ranges = cuts
        .windows(2)
        .map(|w| {
            let mut out = ThermoRange {
                t_low: w[0],
                t_high: w[1],
                a: [0.0; 7],
                b: 0.0,
            };
            for (s, n) in &parts {
                let x = n / moles;
                let of = s.ranges.iter().find(|r| w[0] < r.t_high);
                if let Some(r) = of {
                    out.a.iter_mut().zip(&r.a).for_each(|(o, a)| *o += x * a);
                    out.b += x * r.b;
                }
            }
            out
        })
        .collect();
    let mass: f64 = parts.iter().map(|(s, n)| n * s.w).sum();
    GasSpecies {
        name: name.into(),
        w: mass / moles,
        ranges,
        diffusion: SpeciesDiffusion::Diffusivity(0.0),
        relax: 1.0,
    }
}

/// The two gases of a flame, as mass shares of the species of the case.
#[derive(Debug, Clone)]
pub(crate) struct Composition {
    /// Names of the species.
    pub names: Vec<String>,
    /// Fresh gas.
    pub fresh: Vec<f64>,
    /// Burnt gas.
    pub burnt: Vec<f64>,
}

/// The gas of a flame, its settings and the composition of its two parts.
pub(crate) fn build(
    case: &Case,
    names: Vec<String>,
    species: &[GasSpecies],
    mech: &Mechanism,
) -> Result<(GasMixture, FlameSettings, Composition), Vec<Diagnostic>> {
    let t0 = get_f(case, "initial.temperature");
    let p0 = match get_f(case, "initial.pressure") {
        p if p > 0.0 => p,
        _ => get_f(case, "fluid.reference_pressure"),
    };
    let of = |f: &str| -> Vec<f64> { names.iter().map(|n| get_f(case, &format!("species.{n}.{f}"))).collect() };
    // shares that sum to 1 to the last digit
    let whole = |y: Vec<f64>| {
        let sum: f64 = y.iter().sum();
        y.iter().map(|v| v / sum).collect::<Vec<_>>()
    };
    let fresh = whole(of("initial"));
    let kind = get_s(case, "flame.burnt");
    let burnt = if kind == "given" {
        whole(of("burnt"))
    } else {
        let at = if kind == "equilibrium_pressure" {
            Constraint::HP
        } else {
            Constraint::UV
        };
        let eq = equilibrium(mech, &mech.y_to_x(&fresh), t0, p0, at)
            .map_err(|e| vec![diag("flame.burnt", format!("no equilibrium of the burnt gas: {e}"))])?;
        whole(eq.y)
    };
    let (a, b) = (mech.element_mass_fractions(&fresh), mech.element_mass_fractions(&burnt));
    let most = a.iter().fold(0.0_f64, |m, v| m.max(*v));
    if let Some(e) = (0..a.len()).find(|&e| (a[e] - b[e]).abs() > 1e-6 * most) {
        return Err(vec![diag(
            "flame.burnt",
            format!(
                "the burnt gas does not have the {} of the fresh gas: {:.6e} and {:.6e} mol of atoms per kg",
                mech.elements[e], b[e], a[e]
            ),
        )]);
    }
    let mix = GasMixture::new(vec![lump(FIELD, species, &burnt), lump("fresh", species, &fresh)]);
    let or = |v: f64, d: f64| if v > 0.0 { v } else { d };
    let sparks = case.tree.names("flame.sparks").unwrap_or_default();
    let settings = FlameSettings {
        speed: get_f(case, "flame.speed"),
        pressure_exponent: get_f(case, "flame.pressure_exponent"),
        temperature_exponent: get_f(case, "flame.temperature_exponent"),
        p_ref: or(get_f(case, "flame.reference_pressure"), p0),
        t_ref: or(get_f(case, "flame.reference_temperature"), t0),
        cells: get_f(case, "flame.cells"),
        thickness: Some(get_f(case, "flame.thickness")).filter(|t| *t > 0.0),
        sparks: sparks
            .iter()
            .map(|s| Spark {
                position: get_v(case, &format!("flame.sparks.{s}.position"), [0.0; 3]),
                radius: get_f(case, &format!("flame.sparks.{s}.radius")),
                time: get_f(case, &format!("flame.sparks.{s}.time")),
                duration: get_f(case, &format!("flame.sparks.{s}.duration")),
            })
            .collect(),
        start: [p0, t0],
    };
    Ok((mix, settings, Composition { names, fresh, burnt }))
}

/// A spark that lies outside the mesh, at its key.
pub(crate) fn outside(case: &Case, flame: &rcfd_fv::varden::Flame) -> Vec<Diagnostic> {
    let sparks = case.tree.names("flame.sparks").unwrap_or_default();
    let fit = flame.spark_fit();
    let none = sparks.iter().zip(&fit).filter(|(_, f)| f.1 == 0);
    none.map(|(s, _)| {
        diag(
            format!("flame.sparks.{s}"),
            "the ball holds no cell of the mesh: check its position, and make the radius larger than a cell",
        )
    })
    .collect()
}

/// The warnings of a flame at the start of a run.
pub(crate) fn warnings(case: &Case, flame: &rcfd_fv::varden::Flame) -> Vec<serde_json::Value> {
    let mut out = Vec::new();
    let (least, share) = flame.resolution(FEW - 1e-9);
    if share > 0.0 {
        out.push(serde_json::json!({
            "kind": "flame_too_thin",
            "message": format!(
                "the front of the flame is only {least:.1} cells thick in places ({:.1} % of the cells have fewer than {FEW} across it): the \
                 flame does not hold its speed there; use smaller cells, a larger flame.thickness, or flame.cells of 5",
                100.0 * share
            ),
            "cells": least, "share": share,
        }));
    }
    let sparks = case.tree.names("flame.sparks").unwrap_or_default();
    for ((name, spark), (length, _)) in sparks.iter().zip(&flame.settings.sparks).zip(flame.spark_fit()) {
        if spark.radius < 2.0 * length {
            out.push(serde_json::json!({
                "kind": "spark_too_small",
                "message": format!(
                    "the spark '{name}' has a radius of {:.3e} m, less than half the thickness {:.3e} m of the front on this mesh: the \
                     first growth of the flame is not resolved; use smaller cells there or a larger radius",
                    spark.radius, 4.0 * length
                ),
                "spark": name, "radius": spark.radius, "thickness": 4.0 * length,
            }));
        }
    }
    out
}

/// The warning that the front passes more than a cell in a step.
pub(crate) fn step_warning(courant: f64, time: f64) -> serde_json::Value {
    serde_json::json!({
        "kind": "flame_step",
        "message": format!(
            "the front of the flame passes {courant:.1} cells in a step at time {time:.4e} s: use a smaller solver.dt, {:.1} times \
             smaller or less (said once in a run)",
            courant.ceil()
        ),
        "cells": courant, "time": time,
    })
}

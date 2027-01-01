//! The level of a steady scalar or temperature that no value fixes (F-1330, ADR 1401): which equations have none, the mean they
//! keep, the set-ups without a steady solution, and when a uniform field counts as converged.

use crate::case::{Case, Diagnostic};
use crate::rules::{RuleDiagnostic, Severity};
use crate::scalars::{balance_of, level_of, section_names, Level, SECTIONS};
use rcfd_fv::field::ScalarField;
use rcfd_fv::geometry::FvGeometry;
use serde_json::json;

/// The key that holds the mean of the start also where the relaxation keeps another one (ADR 1401 amendment 2).
pub(crate) const KEY: &str = "solver.level_without_value";
/// Relaxation of an equation whose own factor of 1 leaves its matrix singular.
const RELAX: f64 = 0.9;
/// Relative deviation of the mean from which it is shifted back.
const DRIFT: f64 = 1e-12;
/// Relative range from which a field without sources is uniform.
const UNIFORM: f64 = 1e-9;
/// Net source, relative to the sum of the magnitudes, up to which it is rounding.
const BALANCE: f64 = 1e-8;

fn gs(case: &Case, path: &str) -> String {
    let v = case.tree.get(path).ok();
    v.and_then(|v| v.as_str().map(str::to_string)).unwrap_or_default()
}

fn gf(case: &Case, path: &str) -> f64 {
    case.tree.get(path).ok().and_then(|v| v.as_f64()).unwrap_or(0.0)
}

fn gb(case: &Case, path: &str) -> bool {
    case.tree.get(path).ok().and_then(|v| v.as_bool()).unwrap_or(false)
}

/// Does a zone source hold `target` at a value or pull it to one?
pub(crate) fn held_in_zone(case: &Case, target: &str) -> bool {
    crate::zone_sources::names(case).iter().any(|z| {
        gs(case, &format!("zone_sources.{z}.target")) == target
            && (gs(case, &format!("zone_sources.{z}.kind")) == "fixed_value"
                || gf(case, &format!("zone_sources.{z}.linear_coefficient")) > 0.0)
    })
}

/// What sets the level of the steady temperature.
pub(crate) fn temperature_level(case: &Case) -> Level {
    let patches = case.tree.names("boundaries").unwrap_or_default();
    let kind = |b: &String| gs(case, &format!("boundaries.{b}.temperature"));
    if patches
        .iter()
        .any(|b| matches!(kind(b).as_str(), "fixed" | "convection"))
        || held_in_zone(case, "temperature")
    {
        return Level::Set;
    }
    // with P1 an adiabatic wall still exchanges radiation
    let wall_emits = gs(case, "radiation.model") == "p1"
        && patches
            .iter()
            .any(|b| gs(case, &format!("boundaries.{b}.velocity")) != "symmetry");
    let exchanger = crate::lumped::names(case)
        .iter()
        .any(|c| gs(case, &format!("components.{c}.type")) == "heat_exchanger");
    let user = case.tree.names("udf").unwrap_or_default();
    let user = user.iter().any(|u| gb(case, &format!("udf.{u}.energy_source")));
    if wall_emits || exchanger || user || crate::chemistry::enabled(case) || crate::particles::enabled(case) {
        Level::Open
    } else {
        Level::Start
    }
}

/// Is `case` a steady run whose scalars and temperature are swept by the incompressible solver?
fn applies(case: &Case) -> bool {
    matches!(gs(case, "solver.algorithm").as_str(), "simple" | "simplec" | "coupled")
        && !crate::vd::enabled(case)
        && !crate::comp::enabled(case)
}

/// Is `name` a scalar that a transient run solves in every step without a time derivative (F-1352)?
pub(crate) fn transient_poisson(case: &Case, section: &str, name: &str) -> bool {
    section == "scalars"
        && matches!(gs(case, "solver.algorithm").as_str(), "piso" | "pimple")
        && gs(case, &format!("scalars.{name}.equation")) == "poisson"
}

/// The key of the sources of a transient Poisson scalar that only its start gives a level: they must cancel in every step.
pub(crate) fn balance_key(case: &Case, section: &str, name: &str) -> Option<String> {
    let start = transient_poisson(case, section, name) && level_of(case, section, name) == Level::Start;
    start.then(|| source_key(case, section, name))
}

/// Is the mean held of an equation with the relaxation factor `relax` whose level only the start sets? With a factor below 1 the
/// matrix is regular and the run ends at a mean of its own, which stays the default.
fn is_held(case: &Case, relax: f64, regular: bool) -> bool {
    (relax == 1.0 && !regular) || gs(case, KEY) == "start_mean"
}

/// The mean of the start of a field that no value fixes.
pub(crate) struct Hold {
    mean: Option<f64>,
    /// Heat capacity per cell; `None` for the volume mean.
    weight: Option<Vec<f64>>,
    /// One cell keeps its value in the solve, which makes the matrix regular without a lower relaxation (F-1352).
    pub(crate) pin: bool,
}

impl Hold {
    /// The hold of the scalar or species `path` (`section.name`), and its relaxation factor.
    pub(crate) fn scalar(case: &Case, section: &str, name: &str, relax: &mut f64) -> Option<Hold> {
        let transient = transient_poisson(case, section, name);
        let start = (applies(case) || transient) && level_of(case, section, name) == Level::Start;
        if !start || !is_held(case, *relax, false) {
            return None;
        }
        if transient {
            // one sweep is the solution of its step, so it is not relaxed
            return Some(Hold {
                mean: None,
                weight: None,
                pin: *relax == 1.0,
            });
        }
        Some(Hold::new(relax, None))
    }

    /// The hold of the temperature with the capacity `weight`.
    pub(crate) fn temperature(case: &Case, relax: &mut f64, weight: Option<Vec<f64>>) -> Option<Hold> {
        let start = applies(case) && temperature_level(case) == Level::Start;
        let p1 = gs(case, "radiation.model") == "p1";
        (start && is_held(case, *relax, p1)).then(|| Hold::new(relax, weight))
    }

    fn new(relax: &mut f64, weight: Option<Vec<f64>>) -> Hold {
        if *relax == 1.0 {
            *relax = RELAX;
        }
        Hold {
            mean: None,
            weight,
            pin: false,
        }
    }

    fn mean_of(&self, geom: &FvGeometry, v: &[f64]) -> f64 {
        let (mut sum, mut total) = (0.0, 0.0);
        for (c, vol) in geom.mesh.cell_volumes().iter().enumerate() {
            let w = self.weight.as_ref().map_or(*vol, |w| vol * w[c]);
            sum += w * v[c];
            total += w;
        }
        sum / total
    }

    /// The mean once a sweep has taken it, for a restart file (ADR 1854 D3).
    pub(crate) fn mean(&self) -> Option<f64> {
        self.mean
    }

    pub(crate) fn set_mean(&mut self, mean: f64) {
        self.mean = Some(mean);
    }

    /// Before a sweep: take the mean of the start once, and take the rounding of the sources out.
    pub(crate) fn before(
        &mut self,
        geom: &FvGeometry,
        field: &ScalarField,
        gamma: &dyn Fn(usize) -> f64,
        source: &mut Option<Vec<f64>>,
    ) {
        if self.mean.is_none() {
            self.mean = Some(self.mean_of(geom, &field.values));
        }
        let (net, gross) = balance(geom, field, gamma, source.as_deref());
        if net != 0.0 && gross > 0.0 {
            let vol = geom.mesh.cell_volumes();
            let per_volume = net / vol.iter().sum::<f64>();
            let s = source.get_or_insert_with(|| vec![0.0; vol.len()]);
            s.iter_mut().for_each(|x| *x -= per_volume);
        }
    }

    /// After a sweep: shift the field back to the mean of the start.
    pub(crate) fn after(&self, geom: &FvGeometry, v: &mut [f64]) {
        let Some(mean) = self.mean else { return };
        let off = mean - self.mean_of(geom, v);
        let size = v.iter().fold(0.0f64, |m, x| m.max(x.abs()));
        if off.abs() > DRIFT * size {
            v.iter_mut().for_each(|x| *x += off);
        }
    }
}

/// Why a step of a transient Poisson scalar has no solution: its sources, with the key `key`, do not cancel at `time`.
pub(crate) fn unbalanced(
    geom: &FvGeometry,
    field: &ScalarField,
    gamma: &dyn Fn(usize) -> f64,
    source: Option<&[f64]>,
    key: &str,
    time: f64,
) -> Option<String> {
    let (net, gross) = balance(geom, field, gamma, source);
    (net.abs() > BALANCE * gross).then(|| {
        format!(
            "{key}: the sources and fluxes of a scalar with equation = \"poisson\" and no value anywhere do not cancel at t = {time:e} \
             (net {net:.3e} of {gross:.3e}), so the step has no solution; fix a value somewhere or balance them (F-1352)"
        )
    })
}

/// Net source of the volume and of the prescribed gradients, and the sum of the magnitudes.
fn balance(geom: &FvGeometry, field: &ScalarField, gamma: &dyn Fn(usize) -> f64, source: Option<&[f64]>) -> (f64, f64) {
    let (mut net, mut gross) = (0.0, 0.0);
    let mut add = |x: f64| {
        net += x;
        gross += x.abs();
    };
    if let Some(s) = source {
        for (s, v) in s.iter().zip(geom.mesh.cell_volumes()) {
            add(s * v);
        }
    }
    let bc = field.boundary_coeffs(geom);
    let sf = geom.mesh.face_area_vectors();
    for (pi, patch) in geom.mesh.patches().iter().enumerate() {
        if field.bc(pi).is_coupled() {
            continue;
        }
        for f in patch.faces().filter(|&f| !geom.empty[f]) {
            add(gamma(f) * bc[f - geom.n_internal].d * rcfd_core::vec3::norm(sf[f]));
        }
    }
    (net, gross)
}

/// Has a field reached its uniform answer: no source, sink or prescribed gradient, and one value in the cells and on the
/// boundaries? Its normalised residual is noise there, since it divides by the variation of the field.
pub(crate) fn settled(geom: &FvGeometry, field: &ScalarField, source: Option<&[f64]>, sink: Option<&[f64]>) -> bool {
    let range = |lo: f64, hi: f64| hi - lo <= UNIFORM * lo.abs().max(hi.abs());
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for &v in &field.values {
        if !v.is_finite() {
            return false;
        }
        lo = lo.min(v);
        hi = hi.max(v);
    }
    if !range(lo, hi) || [source, sink].iter().flatten().any(|s| s.iter().any(|x| *x != 0.0)) {
        return false;
    }
    let bc = field.boundary_coeffs(geom);
    for (pi, patch) in geom.mesh.patches().iter().enumerate() {
        if field.bc(pi).is_coupled() {
            continue;
        }
        for f in patch.faces().filter(|&f| !geom.empty[f]) {
            let c = &bc[f - geom.n_internal];
            if c.a == 0.0 {
                lo = lo.min(c.b);
                hi = hi.max(c.b);
            } else if c.a != 1.0 || c.b != 0.0 || c.c != 0.0 || c.d != 0.0 {
                return false;
            }
        }
    }
    range(lo, hi)
}

/// The refusal of a field without a level whose sources have no steady solution. `open`: fluid enters or leaves the domain.
pub(crate) fn refusal(
    case: &Case,
    geom: &FvGeometry,
    field: &ScalarField,
    gamma: &dyn Fn(usize) -> f64,
    source: Option<&[f64]>,
    (section, name): (&str, &str),
    open: bool,
) -> Option<Diagnostic> {
    let start = match section {
        "energy" => temperature_level(case) == Level::Start,
        _ => level_of(case, section, name) == Level::Start,
    };
    let (net, gross) = balance(geom, field, gamma, source);
    let transient = transient_poisson(case, section, name);
    if !(applies(case) || transient) || !start || gross == 0.0 || (!open && net.abs() <= BALANCE * gross) {
        return None;
    }
    let message = if transient {
        format!(
            "{name} has equation = \"poisson\" and no value or linear sink that could take up its sources and fluxes, and they do not \
             cancel (net {net:.3e} of {gross:.3e}): no step has a solution; fix a value somewhere, balance the sources, or give the \
             scalar a time derivative (equation = \"diffusive\") (F-1352)"
        )
    } else if open {
        format!(
            "{name} has a source or a prescribed flux, but no value anywhere: fluid flows through the domain and the inlet says \
             nothing about {name}, so a steady run has no answer; give the inlet a value (F-1330)"
        )
    } else {
        format!(
            "{name} has no value, linear sink or open boundary that could take up its sources and fluxes, and they do not cancel \
             (net {net:.3e} of {gross:.3e}): a steady run grows without end; fix a value somewhere, balance the sources, or \
             run it in time (F-1330)"
        )
    };
    Some(Diagnostic {
        path: source_key(case, section, name),
        line: None,
        message,
    })
}

/// The key of the first source or prescribed flux of an equation.
fn source_key(case: &Case, section: &str, name: &str) -> String {
    let target = if section == "energy" { "temperature" } else { name };
    let zones = crate::zone_sources::names(case).into_iter();
    let zones = zones
        .filter(|z| gs(case, &format!("zone_sources.{z}.target")) == target)
        .map(|z| format!("zone_sources.{z}"));
    let mut keys: Vec<String> = Vec::new();
    if section == "energy" {
        let b = case.tree.names("boundaries").unwrap_or_default();
        keys.extend(
            b.iter()
                .filter(|b| gs(case, &format!("boundaries.{b}.temperature")) == "heat_flux")
                .map(|b| format!("boundaries.{b}.temperature")),
        );
        if gb(case, "electric.joule_heating") && gb(case, "electric.enabled") {
            keys.push("electric.joule_heating".into());
        }
        return zones.chain(keys).next().unwrap_or_else(|| "energy".into());
    }
    let p = |k: &str| format!("{section}.{name}.{k}");
    if gf(case, &p("source")) != 0.0 {
        keys.push(p("source"));
    }
    if !gs(case, &p("source_expression")).trim().is_empty() {
        keys.push(p("source_expression"));
    }
    keys.extend(zones);
    let b = case.tree.names(&p("boundaries")).unwrap_or_default();
    keys.extend(
        b.iter()
            .filter(|b| gs(case, &p(&format!("boundaries.{b}.type"))) == "gradient")
            .map(|b| p(&format!("boundaries.{b}"))),
    );
    keys.into_iter().next().unwrap_or_else(|| format!("{section}.{name}"))
}

/// SV310 (the mean of the start is held) and SV311 (the relaxation keeps another mean), one per equation without a level.
pub(crate) fn diagnostics(case: &Case) -> Vec<RuleDiagnostic> {
    let steady = applies(case);
    let mut out = Vec::new();
    let mut add = |path: String, what: &str, relax: f64, regular: bool, heat: bool| {
        let held = is_held(case, relax, regular);
        let mean = if heat { "heat content" } else { "volume mean" };
        let message = if !steady {
            let kept = if held {
                "every step keeps the volume mean of its start".to_string()
            } else {
                format!(
                    "the relaxation does not keep the volume mean of a start that varies in space, it keeps a mean weighted with the \
                     matrix; set {KEY} = \"start_mean\" to keep the volume mean"
                )
            };
            format!(
                "nothing in the case fixes the level of {what}, which has no time derivative (equation = \"poisson\"): no boundary value \
                 and no zone value or linear sink; {kept} (F-1352)"
            )
        } else if held {
            format!(
                "nothing in the case fixes the level of {what}: no boundary value and no zone value or linear sink; the steady run \
                 keeps the {mean} of its start (F-1330)"
            )
        } else {
            format!(
                "nothing in the case fixes the level of {what}: no boundary value and no zone value or linear sink; the relaxation \
                 of the steady run does not keep the {mean} of a start that varies in space, it keeps a mean weighted with the \
                 matrix; set {KEY} = \"start_mean\" to keep the {mean} (F-1330)"
            )
        };
        out.push(RuleDiagnostic {
            id: if held { "SV310" } else { "SV311" }.into(),
            severity: Severity::Warning,
            category: "solver".into(),
            path,
            message,
            fix: (!held).then(|| json!({"path": KEY, "value": "start_mean"})),
        });
    };
    if steady && gb(case, "energy.enabled") && temperature_level(case) == Level::Start {
        let p1 = gs(case, "radiation.model") == "p1";
        add("energy".into(), "the temperature", gf(case, "energy.relax"), p1, true);
    }
    let balance = balance_of(case);
    for section in SECTIONS {
        for n in section_names(case, section) {
            let algebraic = section == "scalars" && gs(case, &format!("scalars.{n}.equation")) == "algebraic";
            if !steady && !transient_poisson(case, section, &n) {
                continue;
            }
            if algebraic || (section == "species" && n == balance) || level_of(case, section, &n) != Level::Start {
                continue;
            }
            let relax = gf(case, &format!("{section}.{n}.relax"));
            add(format!("{section}.{n}"), &format!("'{n}'"), relax, false, false);
        }
    }
    out
}

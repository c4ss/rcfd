//! Functional mock-up (FMI) functions without native code (F-242, ADR 1160).
//!
//! An FMU's model description (FMI 2.0 or 3.0 `modelDescription.xml`) is read, and the model-exchange equations of a
//! known FMU are evaluated in Rust, transcribed from its public sources, under the fixed-step co-simulation algorithm of
//! the Modelica Association's Reference FMUs (v0.0.42, BSD 2-clause: `src/cosimulation.c` `doFixedStep`,
//! `src/fmi3Functions.c` `fmi3DoStep` without event mode). No binary is loaded (ADR 1160 D1). The output of such a
//! function drives a boundary through an inline table and the patch's velocity expression ([`set_inlet_function`]).
//! Nothing here runs unless called.

use crate::case::Case;
use serde_json::Value;

/// One model variable of a description.
#[derive(Debug, Clone, PartialEq)]
pub struct Variable {
    /// `name`.
    pub name: String,
    /// `valueReference`.
    pub value_reference: u32,
    /// `causality` (`local` when absent).
    pub causality: String,
    /// `variability` (`continuous` when absent).
    pub variability: String,
    /// `start`, if given.
    pub start: Option<f64>,
    /// The state this variable is the derivative of (resolved from the `derivative` attribute).
    pub derivative_of: Option<String>,
}

/// The parts of an FMI 2.0 or 3.0 model description that a fixed-step co-simulation needs.
#[derive(Debug, Clone, PartialEq)]
pub struct ModelDescription {
    /// `fmiVersion`.
    pub fmi_version: String,
    /// `modelName`.
    pub model_name: String,
    /// `guid` (2.0) or `instantiationToken` (3.0).
    pub token: String,
    /// `DefaultExperiment@startTime`.
    pub start_time: Option<f64>,
    /// `DefaultExperiment@stopTime`.
    pub stop_time: Option<f64>,
    /// `DefaultExperiment@stepSize`.
    pub step_size: Option<f64>,
    /// `CoSimulation@fixedInternalStepSize` (3.0 only).
    pub fixed_internal_step: Option<f64>,
    /// `ModelVariables`, in order.
    pub variables: Vec<Variable>,
}

/// Start tags of an XML text: (name, attributes), comments, declarations and end tags left out.
/// A start tag: its name and its attributes in order.
type Tag = (String, Vec<(String, String)>);

fn start_tags(xml: &str) -> Result<Vec<Tag>, String> {
    let mut out = Vec::new();
    let mut rest = xml;
    while let Some(i) = rest.find('<') {
        rest = &rest[i + 1..];
        if let Some(r) = rest.strip_prefix("!--") {
            let j = r.find("-->").ok_or("unterminated XML comment")?;
            rest = &r[j + 3..];
            continue;
        }
        let j = rest.find('>').ok_or("unterminated XML tag")?;
        let tag = &rest[..j];
        rest = &rest[j + 1..];
        if tag.starts_with('?') || tag.starts_with('!') || tag.starts_with('/') {
            continue;
        }
        let tag = tag.trim_end_matches('/');
        let name_end = tag.find(|c: char| c.is_whitespace()).unwrap_or(tag.len());
        let mut attrs = Vec::new();
        let mut a = &tag[name_end..];
        while let Some(eq) = a.find('=') {
            let key = a[..eq].trim().to_string();
            let v = a[eq + 1..].trim_start();
            let q = v.chars().next().ok_or("XML attribute without a value")?;
            if q != '"' && q != '\'' {
                return Err(format!("XML attribute '{key}' is not quoted"));
            }
            let close = v[1..].find(q).ok_or("unterminated XML attribute")?;
            let val = v[1..1 + close]
                .replace("&lt;", "<")
                .replace("&gt;", ">")
                .replace("&quot;", "\"")
                .replace("&apos;", "'")
                .replace("&amp;", "&");
            attrs.push((key, val));
            a = &v[close + 2..];
        }
        out.push((tag[..name_end].to_string(), attrs));
    }
    Ok(out)
}

fn attr<'a>(attrs: &'a [(String, String)], key: &str) -> Option<&'a str> {
    attrs.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
}

fn num(attrs: &[(String, String)], key: &str) -> Result<Option<f64>, String> {
    attr(attrs, key)
        .map(|s| {
            s.trim()
                .parse::<f64>()
                .map_err(|_| format!("attribute {key}=\"{s}\" is not a number"))
        })
        .transpose()
}

impl ModelDescription {
    /// Read a model description of FMI 2.0 or 3.0.
    pub fn parse(xml: &str) -> Result<ModelDescription, String> {
        let tags = start_tags(xml)?;
        let root = tags
            .iter()
            .find(|(n, _)| n == "fmiModelDescription")
            .ok_or("not an FMI model description: no fmiModelDescription element")?;
        let version = attr(&root.1, "fmiVersion").unwrap_or("").to_string();
        let v3 = version.starts_with("3.");
        if !(v3 || version == "2.0") {
            return Err(format!("FMI version '{version}' is not supported (2.0 and 3.x are)"));
        }
        let token = attr(&root.1, if v3 { "instantiationToken" } else { "guid" })
            .unwrap_or("")
            .to_string();
        let mut md = ModelDescription {
            fmi_version: version,
            model_name: attr(&root.1, "modelName").unwrap_or("").to_string(),
            token,
            start_time: None,
            stop_time: None,
            step_size: None,
            fixed_internal_step: None,
            variables: Vec::new(),
        };
        // raw derivative attribute per variable: a value reference (3.0) or a 1-based variable index (2.0)
        let mut deriv: Vec<Option<u32>> = Vec::new();
        let mut in_vars = false;
        // 2.0: the type element (`Real`) directly follows its `ScalarVariable` and holds start and derivative
        let mut after_scalar = false;
        for (name, a) in &tags {
            let prev = std::mem::replace(&mut after_scalar, false);
            match name.as_str() {
                "DefaultExperiment" => {
                    md.start_time = num(a, "startTime")?;
                    md.stop_time = num(a, "stopTime")?;
                    md.step_size = num(a, "stepSize")?;
                }
                "CoSimulation" => md.fixed_internal_step = num(a, "fixedInternalStepSize")?,
                "ModelVariables" => in_vars = true,
                "ModelStructure" => in_vars = false,
                "ScalarVariable" if in_vars && !v3 => {
                    md.variables.push(variable(a)?);
                    deriv.push(None);
                    after_scalar = true;
                }
                "Real" if prev => {
                    if let (Some(v), Some(d)) = (md.variables.last_mut(), deriv.last_mut()) {
                        v.start = num(a, "start")?;
                        *d = num(a, "derivative")?.map(|d| d as u32);
                    }
                }
                "Float64" | "Float32" if in_vars && v3 => {
                    let mut v = variable(a)?;
                    v.start = num(a, "start")?;
                    md.variables.push(v);
                    deriv.push(num(a, "derivative")?.map(|d| d as u32));
                }
                _ => {}
            }
        }
        for (i, d) in deriv.iter().enumerate() {
            let Some(d) = *d else { continue };
            let of = if v3 {
                md.variables.iter().find(|v| v.value_reference == d)
            } else {
                (d as usize).checked_sub(1).and_then(|k| md.variables.get(k))
            };
            let of = of.ok_or_else(|| {
                format!(
                    "variable '{}' is the derivative of an unknown variable {d}",
                    md.variables[i].name
                )
            })?;
            md.variables[i].derivative_of = Some(of.name.clone());
        }
        Ok(md)
    }

    /// The variable of this name.
    pub fn variable(&self, name: &str) -> Option<&Variable> {
        self.variables.iter().find(|v| v.name == name)
    }

    /// The start value of a variable, or an error naming it.
    pub fn start(&self, name: &str) -> Result<f64, String> {
        self.variable(name).and_then(|v| v.start).ok_or_else(|| {
            format!(
                "model '{}' has no variable '{name}' with a start value",
                self.model_name
            )
        })
    }
}

fn variable(a: &[(String, String)]) -> Result<Variable, String> {
    let name = attr(a, "name").ok_or("a model variable has no name")?.to_string();
    let vr = num(a, "valueReference")?.ok_or_else(|| format!("variable '{name}' has no valueReference"))?;
    Ok(Variable {
        name,
        value_reference: vr as u32,
        causality: attr(a, "causality").unwrap_or("local").to_string(),
        variability: attr(a, "variability").unwrap_or("continuous").to_string(),
        start: None,
        derivative_of: None,
    })
}

/// Model-exchange equations: continuous states, their derivatives, event indicators and the event update.
pub trait Equations {
    /// The continuous states.
    fn states(&self) -> Vec<f64>;
    /// Set the continuous states.
    fn set_states(&mut self, x: &[f64]);
    /// The derivatives of the states.
    fn derivatives(&self) -> Vec<f64>;
    /// The event indicators; a sign change is a state event.
    fn event_indicators(&self) -> Vec<f64>;
    /// Discrete update at a state event.
    fn event_update(&mut self);
    /// A named value (output, state or parameter).
    fn get(&self, name: &str) -> Option<f64>;
}

/// `isClose` of the Reference FMUs (`src/common.c`, EPSILON 1e-5, absolute or relative).
fn is_close(a: f64, b: f64) -> bool {
    const EPS: f64 = 1e-5;
    (a - b).abs() <= EPS || (a - b).abs() <= EPS * a.abs().max(b.abs())
}

/// Fixed-step co-simulation of a set of [`Equations`], by the algorithm of the Reference FMUs' `fmi3DoStep` without
/// event mode: forward Euler at the internal step, zero crossings against the pre-values, the event updated at once.
pub struct CoSimulation<M: Equations> {
    /// The equations and their current values.
    pub model: M,
    start: f64,
    step: f64,
    n_steps: u64,
    time: f64,
    next_comm: f64,
    prez: Vec<f64>,
}

impl<M: Equations> CoSimulation<M> {
    /// Start at `start` with the internal step `step` (the description's `fixedInternalStepSize`).
    pub fn new(model: M, start: f64, step: f64) -> CoSimulation<M> {
        let prez = model.event_indicators();
        CoSimulation {
            model,
            start,
            step,
            n_steps: 0,
            time: start,
            next_comm: start,
            prez,
        }
    }

    /// Time of the last internal step.
    pub fn time(&self) -> f64 {
        self.time
    }

    /// Advance from the communication point `current` by `h`.
    pub fn do_step(&mut self, current: f64, h: f64) -> Result<(), String> {
        if !is_close(current, self.next_comm) {
            return Err(format!(
                "communication step starts at {current} but the last communication point is {}",
                self.next_comm
            ));
        }
        if h.is_nan() || h <= 0.0 {
            return Err(format!("communication step size must be > 0 but was {h}"));
        }
        let next = current + h;
        loop {
            let ns = self.time + self.step;
            if ns > next && !is_close(ns, next) {
                break;
            }
            let mut x = self.model.states();
            let dx = self.model.derivatives();
            for (xi, di) in x.iter_mut().zip(&dx) {
                *xi += self.step * di;
            }
            self.model.set_states(&x);
            self.n_steps += 1;
            self.time = self.start + self.n_steps as f64 * self.step;
            let z = self.model.event_indicators();
            let event = z
                .iter()
                .zip(&self.prez)
                .any(|(&z, &p)| (p <= 0.0 && z > 0.0) || (p > 0.0 && z <= 0.0));
            self.prez = z;
            if event {
                self.model.event_update();
                self.prez = self.model.event_indicators();
            }
        }
        self.next_comm = next;
        Ok(())
    }
}

/// The Reference FMUs' `BouncingBall` (`BouncingBall/model.c`, v0.0.42), transcribed.
#[derive(Debug, Clone, PartialEq)]
pub struct BouncingBall {
    /// Height (m).
    pub h: f64,
    /// Velocity (m/s).
    pub v: f64,
    /// Gravity (m/s^2, negative).
    pub g: f64,
    /// Coefficient of restitution.
    pub e: f64,
    /// Velocity below which the ball stops bouncing (m/s).
    pub v_min: f64,
}

/// Instantiation token of the Reference FMUs' bouncing ball (`BouncingBall/config.h`).
pub const BOUNCING_BALL_TOKEN: &str = "{1AE5E10D-9521-4DE3-80B9-D0EAAA7D5AF1}";
const EVENT_EPSILON: f64 = 1e-10;

impl BouncingBall {
    /// The model with the start values and parameters of `md`, which must describe the Reference FMUs' bouncing ball.
    pub fn from_description(md: &ModelDescription) -> Result<BouncingBall, String> {
        if md.token != BOUNCING_BALL_TOKEN {
            return Err(format!(
                "instantiation token '{}' of model '{}' is not the bouncing ball's {BOUNCING_BALL_TOKEN}",
                md.token, md.model_name
            ));
        }
        Ok(BouncingBall {
            h: md.start("h")?,
            v: md.start("v")?,
            g: md.start("g")?,
            e: md.start("e")?,
            v_min: md.start("v_min")?,
        })
    }
}

impl Equations for BouncingBall {
    fn states(&self) -> Vec<f64> {
        vec![self.h, self.v]
    }
    fn set_states(&mut self, x: &[f64]) {
        self.h = x[0];
        self.v = x[1];
    }
    fn derivatives(&self) -> Vec<f64> {
        vec![self.v, self.g]
    }
    fn event_indicators(&self) -> Vec<f64> {
        // hysteresis of model.c
        if self.h > -EVENT_EPSILON && self.h <= 0.0 && self.v > 0.0 {
            vec![-EVENT_EPSILON]
        } else {
            vec![self.h]
        }
    }
    fn event_update(&mut self) {
        if self.h <= 0.0 && self.v < 0.0 {
            self.h = f64::MIN_POSITIVE;
            self.v = -self.v * self.e;
            if self.v < self.v_min {
                self.v = 0.0;
                self.g = 0.0;
            }
        }
    }
    fn get(&self, name: &str) -> Option<f64> {
        match name {
            "h" => Some(self.h),
            "v" => Some(self.v),
            "g" => Some(self.g),
            "e" => Some(self.e),
            "v_min" => Some(self.v_min),
            _ => None,
        }
    }
}

/// Step `cs` from `start` to `stop` in communication steps `h` and return (time, value of `output`) at every
/// communication point, the start included.
pub fn sample<M: Equations>(
    cs: &mut CoSimulation<M>,
    output: &str,
    start: f64,
    h: f64,
    stop: f64,
) -> Result<Vec<(f64, f64)>, String> {
    let get = |cs: &CoSimulation<M>| {
        cs.model
            .get(output)
            .ok_or_else(|| format!("the model has no output '{output}'"))
    };
    let mut out = vec![(start, get(cs)?)];
    let mut t = start;
    while t + 0.5 * h < stop {
        cs.do_step(t, h)?;
        t += h;
        out.push((t, get(cs)?));
    }
    Ok(out)
}

/// Make `samples` (time in s, value in `unit`) the velocity component `comp` (0, 1, 2) of the fixed-velocity patch
/// `patch`: an inline table `tables.<table>` with input `t`, called by `boundaries.<patch>.velocity_expression_<x|y|z>`.
pub fn set_inlet_function(
    case: &mut Case,
    patch: &str,
    comp: usize,
    table: &str,
    samples: &[(f64, f64)],
    unit: &str,
) -> Result<(), String> {
    let axis = ["x", "y", "z"]
        .get(comp)
        .ok_or_else(|| format!("velocity component {comp} is not 0, 1 or 2"))?;
    let mut data = format!("t [s], u [{unit}]\n");
    for (t, v) in samples {
        data.push_str(&format!("{t:?},{v:?}\n"));
    }
    case.tree.add_named("tables", table).map_err(|e| e.to_string())?;
    case.tree
        .set(&format!("tables.{table}.data"), Value::from(data))
        .map_err(|e| e.to_string())?;
    case.tree
        .set(&format!("tables.{table}.inputs"), Value::from(vec!["t"]))
        .map_err(|e| e.to_string())?;
    case.tree
        .set(&format!("tables.{table}.extrapolation"), Value::from("clamp"))
        .map_err(|e| e.to_string())?;
    case.tree
        .set(
            &format!("boundaries.{patch}.velocity_expression_{axis}"),
            Value::from(format!("{table}(t)")),
        )
        .map_err(|e| e.to_string())
}

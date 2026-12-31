//! Boundary values over time in the compressible and the variable-density solver (F-1588, ADR 1671).
//!
//! Pressure, total pressure, temperature, velocity and mass flow of a boundary as an expression of `x, y, z, t`, in which the
//! tables of the case can be called. The compressible step takes the values at its middle, the variable-density step at its
//! end, steady runs at `t = 0`; a value that cannot be used ends the run before the step.

use crate::case::{Case, Diagnostic};
use crate::exprs::{bc_source, compile_bc, constants_context, spatial_context};
use crate::sim::{get_f, get_s, get_v};
use rcfd_core::expr::{Compiled, Context};
use rcfd_core::units::Dimension;
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::{FixedValue, Profile, ZeroGradient};
use rcfd_fv::compressible::{CompBc, CompressibleSolver};
use rcfd_fv::compressible_bc::{MassFlowInlet, TotalInlet};
use rcfd_fv::riemann::Prim;
use rcfd_fv::varden::{InletValues, VarDensitySolver};
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_mesh::Patch;

const PRESSURE: &str = "pressure_expression";
const TOTAL_PRESSURE: &str = "total_pressure_expression";
const MASS_FLOW: &str = "mass_flow_expression";
const TEMPERATURE: &str = "temperature_expression";

/// What a value may be, besides finite.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Sign {
    Any,
    Positive,
    NotNegative,
}

/// One expression of a boundary.
#[derive(Debug, Clone)]
struct Value {
    key: String,
    expr: Compiled,
    sign: Sign,
}

impl Value {
    /// The value at `x` and `t`; the reason why it cannot be used otherwise.
    fn at(&self, x: Vec3, t: f64) -> Result<f64, String> {
        let v = self.expr.eval(&[x[0], x[1], x[2], t]);
        let what = match self.sign {
            _ if !v.is_finite() => "is not finite",
            Sign::Positive if v <= 0.0 => "is not positive",
            Sign::NotNegative if v < 0.0 => "is negative (only an inflow is supported)",
            _ => return Ok(v),
        };
        let mut msg = format!("{} {what} ({v}) at t = {t} s, face centre {x:?}", self.key);
        if !v.is_finite() {
            for table in self.expr.tables() {
                let ranges: Vec<String> = table
                    .inputs
                    .iter()
                    .zip(table.range())
                    .map(|(c, (lo, hi))| format!("{} = {lo} to {hi}", c.name))
                    .collect();
                msg += &format!("; table '{}' covers {}", table.name, ranges.join(", "));
            }
        }
        Err(msg)
    }
}

/// The expressions of one boundary that its condition takes.
struct Values {
    patch: String,
    pressure: Option<Value>,
    total_pressure: Option<Value>,
    temperature: Option<Value>,
    velocity: [Option<Value>; 3],
    mass_flow: Option<Value>,
}

impl Values {
    fn new(case: &Case, patch: &str, ctx: &Context) -> Result<Self, Vec<Diagnostic>> {
        let mut errs = Vec::new();
        let mut get = |key: &str, dim, sign| {
            if !takes(case, patch, key) {
                return None;
            }
            let key = format!("boundaries.{patch}.{key}");
            let expr = compile_bc(case, &key, dim, ctx).unwrap_or_else(|e| {
                errs.extend(e);
                None
            })?;
            Some(Value { key, expr, sign })
        };
        // the low-Mach pressure is the dynamic one
        let sign = if get_s(case, "fluid.mode") == "low_mach" && crate::vd::enabled(case) {
            Sign::Any
        } else {
            Sign::Positive
        };
        let out = Values {
            patch: patch.into(),
            pressure: get(PRESSURE, Dimension::PRESSURE, sign),
            total_pressure: get(TOTAL_PRESSURE, Dimension::PRESSURE, Sign::Positive),
            temperature: get(TEMPERATURE, Dimension::TEMPERATURE, Sign::Positive),
            velocity: ["x", "y", "z"].map(|c| get(&format!("velocity_expression_{c}"), Dimension::VELOCITY, Sign::Any)),
            mass_flow: get(MASS_FLOW, Dimension::MASS / Dimension::TIME, Sign::NotNegative),
        };
        if errs.is_empty() {
            Ok(out)
        } else {
            Err(errs)
        }
    }

    fn is_empty(&self) -> bool {
        self.velocity.iter().all(Option::is_none)
            && [&self.pressure, &self.total_pressure, &self.temperature, &self.mass_flow]
                .iter()
                .all(|v| v.is_none())
    }

    /// The mass flux into the domain, `value` without an expression.
    fn mass_flux(&self, geom: &FvGeometry, patch: &Patch, value: f64, t: f64) -> Result<f64, String> {
        let area: f64 = patch
            .faces()
            .map(|f| vec3::norm(geom.mesh.face_area_vectors()[f]))
            .sum();
        Ok(at(&self.mass_flow, value, [0.0; 3], t)? / area)
    }
}

/// `value` where there is no expression.
fn at(v: &Option<Value>, value: f64, x: Vec3, t: f64) -> Result<f64, String> {
    v.as_ref().map_or(Ok(value), |v| v.at(x, t))
}

/// Whether the condition of a boundary takes the expression `key`.
pub(crate) fn takes(case: &Case, patch: &str, key: &str) -> bool {
    let get = |k: &str| get_s(case, &format!("boundaries.{patch}.{k}"));
    if crate::comp::enabled(case) {
        let bc = get("compressible_bc");
        let kinds: &[&str] = match key {
            PRESSURE => &["fixed", "pressure_outlet", "nonreflecting", "farfield"],
            TOTAL_PRESSURE => &["total_inlet"],
            TEMPERATURE => &["fixed", "farfield", "total_inlet", "mass_flow"],
            MASS_FLOW => &["mass_flow"],
            _ => &["fixed"],
        };
        return kinds.contains(&bc.as_str());
    }
    if !crate::vd::enabled(case) {
        return false;
    }
    let inlet = get("inlet");
    match key {
        PRESSURE => inlet == "none" && get("pressure") == "fixed",
        TOTAL_PRESSURE => inlet == "stagnation",
        TEMPERATURE => inlet == "stagnation" || get("temperature") == "fixed",
        MASS_FLOW => inlet == "mass_flow",
        _ => inlet == "none" && get("velocity") == "fixed",
    }
}

/// Whether the constant beside the expression `key` is not used.
pub(crate) fn replaces(case: &Case, patch: &str, key: &str) -> bool {
    takes(case, patch, key) && !get_s(case, &format!("boundaries.{patch}.{key}")).trim().is_empty()
}

/// Checks of the expressions that need no mesh (ADR 1671 D1, D3).
pub(crate) fn check(case: &Case) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    let mut err = |path: String, message: String| {
        out.push(Diagnostic {
            path,
            line: None,
            message,
        })
    };
    let compressible = crate::comp::enabled(case);
    let ctx = spatial_context(case);
    let mut compile_errors = Vec::new();
    for n in case.tree.names("boundaries").unwrap_or_default() {
        let p = |k: &str| format!("boundaries.{n}.{k}");
        for (key, dim, needs) in [
            (
                PRESSURE,
                Dimension::PRESSURE,
                "compressible_bc = \"fixed\", \"pressure_outlet\", \"nonreflecting\" or \"farfield\" (compressible solver), or pressure = \"fixed\" (variable density)",
            ),
            (
                TOTAL_PRESSURE,
                Dimension::PRESSURE,
                "compressible_bc = \"total_inlet\" (compressible solver), or inlet = \"stagnation\" (variable density)",
            ),
            (
                MASS_FLOW,
                Dimension::MASS / Dimension::TIME,
                "compressible_bc = \"mass_flow\" (compressible solver), or inlet = \"mass_flow\" (variable density)",
            ),
        ] {
            if get_s(case, &p(key)).trim().is_empty() {
                continue;
            }
            if !takes(case, &n, key) {
                err(p(key), format!("{key} needs {needs}"));
            } else if let Err(e) = compile_bc(case, &p(key), dim, &ctx) {
                compile_errors.extend(e);
            } else if key == MASS_FLOW {
                let mut time = constants_context(case);
                time.add_var("t", Dimension::TIME);
                if compile_bc(case, &p(key), dim, &time).is_err() {
                    err(p(key), "the mass flow of a patch can depend on the time t only, not on x, y or z".into());
                }
            }
        }
        if compressible {
            let own = !get_s(case, &p(TEMPERATURE)).trim().is_empty();
            if own && !takes(case, &n, TEMPERATURE) {
                err(
                    p(TEMPERATURE),
                    "with the compressible solver temperature_expression needs compressible_bc = \"fixed\", \"farfield\", \"total_inlet\" or \"mass_flow\"".into(),
                );
            } else if get_s(case, &p("compressible_bc")) == "fixed"
                && get_f(case, &p("density_value")) > 0.0
                && !bc_source(case, &p(TEMPERATURE), &ctx).trim().is_empty()
            {
                err(
                    p(TEMPERATURE),
                    "density_value sets the state already: give density_value or a temperature expression, not both"
                        .into(),
                );
            }
        }
        let inlet = if compressible { "compressible_bc" } else { "inlet" };
        if get_s(case, &p(inlet)) == "mass_flow" && (compressible || crate::vd::enabled(case)) {
            let m = get_f(case, &p("mass_flow_value"));
            if !(m.is_finite() && m >= 0.0) {
                err(
                    p("mass_flow_value"),
                    format!("a mass flow inlet needs a mass flow >= 0 into the domain, got {m}"),
                );
            }
            if get_v(case, &p("flow_direction"), [0.0; 3]) != [0.0; 3] {
                err(
                    p("flow_direction"),
                    "a mass flow inlet enters along the patch normal".into(),
                );
            }
            if !compressible && get_s(case, &p("temperature")) != "fixed" {
                err(
                    p("temperature"),
                    "inlet = \"mass_flow\" needs the static temperature: set temperature = \"fixed\"".into(),
                );
            }
        }
    }
    out.extend(compile_errors);
    out
}

/// The boundary values of a compressible run.
pub(crate) struct CompValues {
    patches: Vec<CompPatch>,
}

struct CompPatch {
    values: Values,
    /// The condition from the constants of the case.
    base: CompBc,
    gas_constant: f64,
    gamma: f64,
    /// `density_value`, `temperature_value`, `mass_flow_value`, `mach_value` and the flow angle [rad].
    density: f64,
    temperature: f64,
    mass_flow: f64,
    mach: f64,
    angle: f64,
}

impl CompPatch {
    /// The condition of every face at `t`.
    fn faces(&self, geom: &FvGeometry, patch: &Patch, t: f64) -> Result<Vec<CompBc>, String> {
        let v = &self.values;
        let r = self.gas_constant;
        let flux = match self.base {
            CompBc::MassFlow(_) => v.mass_flux(geom, patch, self.mass_flow, t)?,
            _ => 0.0,
        };
        patch
            .faces()
            .map(|f| {
                let x = geom.mesh.face_centres()[f];
                Ok(match self.base {
                    CompBc::Fixed(s) => {
                        let p = at(&v.pressure, s.p, x, t)?;
                        let mut u = s.u;
                        for (u, e) in u.iter_mut().zip(&v.velocity) {
                            *u = at(e, *u, x, t)?;
                        }
                        let rho = if self.density > 0.0 {
                            self.density
                        } else {
                            p / (r * at(&v.temperature, self.temperature, x, t)?)
                        };
                        CompBc::Fixed(Prim { rho, u, p })
                    }
                    CompBc::TotalInlet(i) => CompBc::TotalInlet(TotalInlet {
                        p0: at(&v.total_pressure, i.p0, x, t)?,
                        t0: at(&v.temperature, i.t0, x, t)?,
                        ..i
                    }),
                    CompBc::PressureOutlet { p } => CompBc::PressureOutlet {
                        p: at(&v.pressure, p, x, t)?,
                    },
                    CompBc::NonReflecting { p, sigma } => CompBc::NonReflecting {
                        p: at(&v.pressure, p, x, t)?,
                        sigma,
                    },
                    CompBc::FarField(s) => CompBc::FarField(crate::comp::free_stream(
                        self.gamma,
                        r,
                        at(&v.pressure, s.p, x, t)?,
                        at(&v.temperature, self.temperature, x, t)?,
                        self.mach,
                        self.angle,
                    )),
                    CompBc::MassFlow(i) => CompBc::MassFlow(MassFlowInlet {
                        flux,
                        t0: at(&v.temperature, i.t0, x, t)?,
                        ..i
                    }),
                    bc => bc,
                })
            })
            .collect()
    }
}

impl CompValues {
    /// The patches of `geom` with a value over time, and every mass flow inlet (its flux follows the area of the patch).
    /// `base` gives the condition from the constants.
    pub fn new(case: &Case, geom: &FvGeometry, base: impl Fn(&str) -> Option<CompBc>) -> Result<Self, Vec<Diagnostic>> {
        let ctx = spatial_context(case);
        let mut patches = Vec::new();
        for n in case.tree.names("boundaries").unwrap_or_default() {
            let (Some(_), Some(base)) = (geom.mesh.patch(&n), base(&n)) else {
                continue;
            };
            let values = Values::new(case, &n, &ctx)?;
            if values.is_empty() && !matches!(base, CompBc::MassFlow(_)) {
                continue;
            }
            let f = |k: &str| get_f(case, &format!("boundaries.{n}.{k}"));
            patches.push(CompPatch {
                base,
                gas_constant: get_f(case, "compressible.gas_constant"),
                gamma: get_f(case, "compressible.gamma"),
                density: f("density_value"),
                temperature: f("temperature_value"),
                mass_flow: f("mass_flow_value"),
                mach: f("mach_value"),
                angle: f("flow_angle").to_radians(),
                values,
            });
        }
        Ok(Self { patches })
    }

    /// Set the values of time `t` on the mesh of the solver.
    pub fn set(&self, solver: &mut CompressibleSolver, t: f64) -> Result<(), String> {
        for p in &self.patches {
            let name = &p.values.patch;
            let Some(patch) = solver.geom.mesh.patch(name) else {
                continue;
            };
            let bcs = p.faces(&solver.geom, patch, t)?;
            solver.set_face_bcs(name, &bcs).map_err(|e| e.to_string())?;
        }
        Ok(())
    }
}

/// The boundary values of a variable-density run.
pub(crate) struct VdValues {
    patches: Vec<VdPatch>,
}

struct VdPatch {
    values: Values,
    /// `inlet`.
    inlet: String,
    /// `total_pressure_value`, `temperature_value`, `mass_flow_value`.
    total_pressure: f64,
    temperature: f64,
    mass_flow: f64,
}

/// The values of every face of a patch.
fn by_face<T>(
    geom: &FvGeometry,
    patch: &Patch,
    mut f: impl FnMut(usize, Vec3) -> Result<T, String>,
) -> Result<Vec<T>, String> {
    patch.faces().map(|i| f(i, geom.mesh.face_centres()[i])).collect()
}

/// A fixed condition with the values of `v` by face.
fn fixed(geom: &FvGeometry, patch: &Patch, v: &Value, t: f64) -> Result<Box<FixedValue>, String> {
    let values = by_face(geom, patch, |_, x| Ok([v.at(x, t)?, 0.0, 0.0]))?;
    Ok(Box::new(FixedValue(Profile::PerFace(values))))
}

impl VdValues {
    pub fn new(case: &Case, geom: &FvGeometry) -> Result<Self, Vec<Diagnostic>> {
        let ctx = spatial_context(case);
        let mut patches = Vec::new();
        for n in case.tree.names("boundaries").unwrap_or_default() {
            if geom.mesh.patch(&n).is_none() {
                continue;
            }
            let values = Values::new(case, &n, &ctx)?;
            let inlet = get_s(case, &format!("boundaries.{n}.inlet"));
            if values.is_empty() && inlet != "mass_flow" {
                continue;
            }
            let f = |k: &str| get_f(case, &format!("boundaries.{n}.{k}"));
            patches.push(VdPatch {
                inlet,
                total_pressure: f("total_pressure_value"),
                temperature: f("temperature_value"),
                mass_flow: f("mass_flow_value"),
                values,
            });
        }
        Ok(Self { patches })
    }

    /// Set the fixed values of time `t` on the fields. With `start` also those that the solver forms from the flow later on: the
    /// total values of a stagnation inlet, and a mass flow inlet at rest.
    pub fn set_fields(
        &self,
        geom: &FvGeometry,
        (u, p, temp): (&mut VectorField, &mut ScalarField, &mut ScalarField),
        t: f64,
        start: bool,
    ) -> Result<(), String> {
        for q in &self.patches {
            let (v, name) = (&q.values, &q.values.patch);
            let Some(patch) = geom.mesh.patch(name) else { continue };
            if q.inlet == "stagnation" {
                for (field, e) in [(&mut *p, &v.total_pressure), (&mut *temp, &v.temperature)] {
                    if let (true, Some(e)) = (start, e) {
                        let _ = field.set_bc(geom, name, fixed(geom, patch, e, t)?);
                    }
                }
                continue;
            }
            if let Some(e) = &v.temperature {
                let _ = temp.set_bc(geom, name, fixed(geom, patch, e, t)?);
            }
            if q.inlet == "mass_flow" {
                if start {
                    let _ = u.set_bc(geom, name, Box::new(FixedValue::vector([0.0; 3])));
                    let _ = p.set_bc(geom, name, Box::new(ZeroGradient));
                }
                continue;
            }
            if let Some(e) = &v.pressure {
                let _ = p.set_bc(geom, name, fixed(geom, patch, e, t)?);
            }
            if v.velocity.iter().any(Option::is_some) {
                // a component without an expression keeps its value, also that of a user function
                let old = u.boundary_values(geom);
                let values = by_face(geom, patch, |f, x| {
                    let mut w = old[f - geom.n_internal];
                    for (w, e) in w.iter_mut().zip(&v.velocity) {
                        *w = at(e, *w, x, t)?;
                    }
                    Ok(w)
                })?;
                let _ = u.set_bc(geom, name, Box::new(FixedValue(Profile::PerFace(values))));
            }
        }
        Ok(())
    }

    /// Set the values of the stagnation and mass flow inlets of time `t`.
    pub fn set_inlets(&self, solver: &mut VarDensitySolver, t: f64) -> Result<(), String> {
        let geom = solver.geom.clone();
        for q in &self.patches {
            let (v, name) = (&q.values, &q.values.patch);
            let Some(patch) = geom.mesh.patch(name) else { continue };
            let values = match q.inlet.as_str() {
                "stagnation" => InletValues::Stagnation(by_face(&geom, patch, |_, x| {
                    Ok([
                        at(&v.total_pressure, q.total_pressure, x, t)?,
                        at(&v.temperature, q.temperature, x, t)?,
                    ])
                })?),
                "mass_flow" => InletValues::MassFlow(v.mass_flux(&geom, patch, q.mass_flow, t)?),
                _ => continue,
            };
            solver.set_inlet_values(name, values).map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    /// Set the values of time `t` on the solver.
    pub fn set(&self, solver: &mut VarDensitySolver, t: f64) -> Result<(), String> {
        let geom = solver.geom.clone();
        self.set_fields(&geom, (&mut solver.u, &mut solver.p, &mut solver.t), t, false)?;
        solver.switch_inflow();
        self.set_inlets(solver, t)
    }
}

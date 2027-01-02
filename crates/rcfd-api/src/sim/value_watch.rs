//! F-1652 (ADR 1733): what [`crate::value_range`] needs from the three solvers that have no divergence guard of their own.

use super::{get_s, Engine, Simulation, StepSummary};
use crate::value_range::{largest, widen, Given, Largest, OutOfRange};
use rcfd_core::vec3;
use rcfd_fv::compressible::CompBc;
use rcfd_fv::riemann::Prim;
use rcfd_fv::varden::DensityMode;
use rcfd_fv::FvGeometry;
use serde_json::json;

/// Diagonal of the mesh.
fn diagonal(geom: &FvGeometry) -> f64 {
    let mut box_ = [[f64::INFINITY, f64::NEG_INFINITY]; 3];
    for x in geom.mesh.points() {
        for (side, x) in box_.iter_mut().zip(x) {
            widen(side, [*x]);
        }
    }
    vec3::norm(box_.map(|[lo, hi]| hi - lo))
}

/// Size of the smallest cell: its volume over its largest face.
fn smallest(geom: &FvGeometry) -> f64 {
    let mesh = &geom.mesh;
    let mut area = vec![0.0f64; mesh.n_cells()];
    for (f, s) in mesh.face_area_vectors().iter().enumerate() {
        let s = vec3::norm(*s);
        let cells = [mesh.owner().get(f), mesh.neighbour().get(f)];
        cells.into_iter().flatten().for_each(|&c| area[c] = area[c].max(s));
    }
    let sizes = mesh.cell_volumes().iter().zip(&area).map(|(v, a)| v / a);
    sizes.fold(f64::INFINITY, f64::min)
}

/// Adds the gas state `s` to what is given.
fn add_state(g: &mut Given, s: &Prim, r_gas: f64) {
    g.speed = g.speed.max(vec3::norm(s.u));
    widen(&mut g.pressure, [s.p]);
    widen(&mut g.density, [s.rho]);
    widen(&mut g.temperature, [s.p / (s.rho * r_gas)]);
}

impl Simulation {
    /// Whether the watch looks at this run.
    fn values_watched(&self) -> bool {
        matches!(
            self.engine,
            Engine::VarDensity(_) | Engine::Vof(_) | Engine::Compressible(_)
        ) && get_s(&self.case, "solver.value_range_guard") != "off"
    }

    /// Call before a step: takes the start of the run, before its first step only.
    pub(super) fn start_values(&mut self) {
        self.values.ended = false;
        if self.last.is_some() || !self.values_watched() {
            return;
        }
        let geom = self.geom.clone();
        let mut g = Given::default();
        if !matches!(self.engine, Engine::Compressible(_)) {
            g.size = diagonal(&geom);
            let (u, p) = (self.velocity(), self.pressure());
            let speeds = u.values.iter().copied().chain(u.boundary_values(&geom));
            g.speed = speeds.map(vec3::norm).filter(|x| x.is_finite()).fold(0.0, f64::max);
            widen(&mut g.pressure, p.values.iter().copied());
        }
        match &self.engine {
            Engine::VarDensity(v) => {
                let (s, set) = (&v.solver, &v.solver.settings);
                g.gas = Some([set.gas.r, set.gas.cp]);
                g.density_solved = true;
                g.at_rest = set.transient.is_none() && s.u.values.iter().all(|u| *u == [0.0; 3]);
                g.gravity = vec3::norm(set.gravity);
                widen(&mut g.temperature, s.t.values.iter().copied());
                widen(&mut g.density, s.rho.iter().copied());
                for i in &set.inlets {
                    widen(&mut g.pressure, [i.p0]);
                    widen(&mut g.temperature, [i.t0]);
                }
            }
            Engine::Vof(v) => {
                let set = &v.solver.settings;
                widen(&mut g.density, set.rho);
                g.gravity = vec3::norm(set.gravity);
                if set.sigma > 0.0 {
                    g.capillary = set.sigma / smallest(&geom);
                }
            }
            Engine::Compressible(c) => {
                let (r, gamma) = (c.r_gas, c.solver.gas.gamma);
                g.gas = Some([r, gamma * r / (gamma - 1.0)]);
                g.density_solved = true;
                for s in c.solver.primitives() {
                    add_state(&mut g, &s, r);
                }
                for bc in &c.solver.bcs {
                    match bc {
                        CompBc::Fixed(s) | CompBc::FarField(s) => add_state(&mut g, s, r),
                        CompBc::TotalInlet(t) => {
                            widen(&mut g.pressure, [t.p0]);
                            widen(&mut g.temperature, [t.t0]);
                        }
                        CompBc::MassFlow(m) => widen(&mut g.temperature, [m.t0]),
                        CompBc::PressureOutlet { p }
                        | CompBc::NonReflecting { p, .. }
                        | CompBc::Impedance { p, .. } => widen(&mut g.pressure, [*p]),
                        CompBc::Slip | CompBc::Extrapolate => {}
                    }
                }
            }
            _ => return,
        }
        self.values.given = Some(g);
        self.prescribed_values();
    }

    /// Adds the values that the boundaries prescribe now, and the density that they explain.
    fn prescribed_values(&mut self) {
        let Some(mut g) = self.values.given.take() else { return };
        let geom = &self.geom;
        let fixed = |key: &str, kinds: &[&str]| {
            let of = |n: &str| get_s(&self.case, &format!("boundaries.{n}.{key}"));
            let patches = geom.mesh.patches().iter();
            let faces = patches.filter(|p| kinds.contains(&of(&p.name).as_str()));
            let faces: Vec<_> = faces.flat_map(|p| p.faces()).map(|f| f - geom.n_internal).collect();
            faces
        };
        if !matches!(self.engine, Engine::Compressible(_)) {
            let u = self.velocity().boundary_values(geom);
            let speeds = fixed("velocity", &["fixed", "moving_wall"]).into_iter();
            g.speed = speeds
                .map(|f| vec3::norm(u[f]))
                .filter(|x| x.is_finite())
                .fold(g.speed, f64::max);
            let p = self.pressure().boundary_values(geom);
            widen(&mut g.pressure, fixed("pressure", &["fixed"]).into_iter().map(|f| p[f]));
        }
        if let Engine::VarDensity(v) = &self.engine {
            let t = v.solver.t.boundary_values(geom);
            widen(
                &mut g.temperature,
                fixed("temperature", &["fixed"]).into_iter().map(|f| t[f]),
            );
        }
        let absolute = match &self.engine {
            Engine::VarDensity(v) if v.solver.settings.mode == DensityMode::LowMach => {
                v.solver.settings.reference_pressure
            }
            _ => g.pressure[1],
        };
        if let Some([r, _]) = g.gas.filter(|_| g.temperature[0] > 0.0) {
            widen(&mut g.density, [absolute / (r * g.temperature[0])]);
        }
        self.values.given = Some(g);
    }

    /// Call after a step that has its summary: one warning at the first value outside its range, or the end of the run with
    /// `solver.value_range_guard = "stop"`. A step that ends with a message of its own keeps it. Reads only.
    pub(super) fn watch_values(&mut self, step: &mut StepSummary) {
        if self.failure.is_some() || self.values.given.is_none() || !self.values_watched() {
            return;
        }
        self.prescribed_values();
        let speeds = |u: &[vec3::Vec3]| largest(u.iter().map(|u| vec3::norm(*u)));
        let mut v = Largest {
            speed: speeds(&self.velocity().values),
            ..Largest::default()
        };
        match &self.engine {
            Engine::VarDensity(s) => {
                v.temperature = Some(largest(s.solver.t.values.iter().copied()));
                v.density = Some(largest(s.solver.rho.iter().copied()));
                v.mass_error = Some(step.continuity);
            }
            Engine::Vof(_) => v.mass_error = Some(step.continuity),
            Engine::Compressible(c) => {
                let s = c.solver.primitives();
                v.temperature = Some(largest(s.iter().map(|s| s.p / (s.rho * c.r_gas))));
                v.density = Some(largest(s.iter().map(|s| s.rho)));
            }
            _ => return,
        }
        let geom = self.geom.clone();
        if !self.values.observe(&v, step.index, |c| geom.mesh.cell_centres()[c]) {
            return;
        }
        let Some(out) = self.values.now().cloned() else { return };
        if get_s(&self.case, "solver.value_range_guard") == "stop" {
            let (quantity, cell) = (out.quantity.to_string(), out.cell.map(|c| c.0));
            self.break_down(step, out.message(), Some(quantity), cell);
            self.values.ended = true;
        } else {
            let mut w = out.to_json();
            w["kind"] = json!("value_range");
            self.landing_warnings.push(w);
        }
    }

    /// The value that is outside every sensible range after the last step, if one is (F-1652, ADR 1733).
    pub fn value_out_of_range(&self) -> Option<&OutOfRange> {
        self.values.now()
    }

    /// Hands out once the message of the value that left its range, for a caller that does not take the warnings of a step.
    pub(crate) fn take_value_warning(&mut self) -> Option<String> {
        let said = |w: &serde_json::Value| w["kind"] == "value_range";
        let i = self.landing_warnings.iter().position(said)?;
        self.landing_warnings.remove(i)["message"].as_str().map(String::from)
    }

    /// The watch of the values, for its margins.
    pub fn value_watch(&self) -> &crate::value_range::ValueWatch {
        &self.values
    }
}

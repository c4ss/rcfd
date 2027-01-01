//! A run whose turbulence quantities run away says so (F-1340, ADR 1415): a read-only watch of k, omega, epsilon and nuTilda.
//!
//! Every quantity has a reference that its start, its boundary values and the speed of the flow explain, the largest seen so far
//! in the run. A value above [`FACTOR`] times it, or one that is not finite, is a runaway. The run goes on: a message that it ends
//! with today must not be replaced by this one.

use crate::case::Case;
use crate::sim::get_s;
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use serde_json::{json, Value};

/// A quantity may be this many times its reference (ADR 1415 D2).
pub const FACTOR: f64 = 1e3;

/// The schemes of `turbulence.convection` that have no limiter: a face value can be outside the values of the cells beside it.
pub const UNLIMITED: [&str; 4] = ["central", "blended", "linear_upwind", "quick"];

/// Whether `case` solves transport equations of a turbulence model with a scheme without a limiter.
pub fn unlimited_scheme(case: &Case) -> Option<String> {
    let scheme = get_s(case, "turbulence.convection");
    (crate::turb::enabled(case) && !crate::turb::is_algebraic(case) && UNLIMITED.contains(&scheme.as_str()))
        .then_some(scheme)
}

/// The six stresses of the Reynolds stress model, the normal ones first.
const STRESSES: [&str; 6] = ["Rxx", "Ryy", "Rzz", "Rxy", "Rxz", "Ryz"];

/// Whether a `message` of a table is that of a run that ran away ([`Runaway::message`]).
pub fn said(message: &str) -> bool {
    message.contains(RAN_AWAY)
}

const RAN_AWAY: &str = " has run away: ";

/// The first value outside the range.
#[derive(Debug, Clone, PartialEq)]
pub struct Runaway {
    /// `k`, `omega`, `epsilon`, `nuTilda` or another name of the model.
    pub quantity: String,
    /// The value.
    pub value: f64,
    /// The upper limit it is above; infinite for a quantity without a reference.
    pub limit: f64,
    /// The cell and its centre.
    pub cell: usize,
    /// Centre of the cell.
    pub position: Vec3,
    /// Iteration or step.
    pub step: usize,
    /// The scheme without a limiter that the case uses for the turbulence equations.
    pub scheme: Option<String>,
    /// Omega of a transient k_omega_sst run with `wall_omega = "automatic"` (F-1486, ADR 1614).
    pub wall_omega: bool,
    /// The mesh has tetrahedra and the scheme of the turbulence equations is not `upwind` (F-1764, ADR 1820).
    pub tetrahedra: bool,
}

impl Runaway {
    /// The sentence for the user.
    pub fn message(&self) -> String {
        let x = self.position;
        let above = if self.value.is_finite() {
            format!(
                ", {FACTOR} times the largest value that its start, its boundary values and the speed of the flow explain ({:.3e})",
                self.limit / FACTOR
            )
        } else {
            String::new()
        };
        let advice = match &self.scheme {
            Some(s) => format!(
                "; turbulence.convection = \"{s}\" has no limiter: use \"tvd_van_leer\", or \"upwind\", the default (ADR 1415); \
                 ADR 1614: \"upwind\" is no guarantee, omega of k_omega_sst ran away with it too"
            ),
            None if self.wall_omega => "; ADR 1614: k_omega_sst with turbulence.wall_omega = \"automatic\" can do this with \
                 any turbulence.convection, from the cells at the wall; in a sliding ring with 4 cells across each side a quarter \
                 of the time step, or wall_omega = \"low_re\", kept omega in its range"
                .to_string(),
            None => String::new(),
        };
        let advice = if self.tetrahedra {
            format!(
                "; on a mesh with tetrahedra take turbulence.convection = \"upwind\": every other scheme tried there ran away \
                 (ADR 1820){advice}"
            )
        } else {
            advice
        };
        format!(
            "{}{RAN_AWAY}{:.3e} at step {}, in cell {} at ({:.4e}, {:.4e}, {:.4e}){above}; the numbers of this run from \
             there on are not a solution{advice}",
            self.quantity, self.value, self.step, self.cell, x[0], x[1], x[2]
        )
    }

    /// The record of the `warning` and `finish` events and of the status.
    pub fn to_json(&self) -> Value {
        let num = |x: f64| serde_json::Number::from_f64(x).map_or(Value::Null, Value::Number);
        json!({
            "quantity": self.quantity, "value": num(self.value), "limit": num(self.limit), "cell": self.cell,
            "position": self.position.map(num), "step": self.step, "message": self.message(),
        })
    }
}

/// The watch of a run.
#[derive(Debug, Clone, Default)]
pub struct RangeWatch {
    /// Of every quantity its name and the largest value of its start and of its prescribed boundary values so far.
    start: Vec<(&'static str, f64)>,
    /// Largest speed so far.
    speed: f64,
    /// `speed` before the step just taken, for the stresses: they drive the flow, so one that runs away raises the speed in the
    /// same step and would raise its own limit (ADR 1534, amendment 2). `None` before the first step.
    before: Option<f64>,
    /// Smallest distance of a wall cell from its wall; of the mesh the smallest cell size where there is no wall.
    wall: f64,
    /// Diagonal of the mesh.
    size: f64,
    found: Option<Runaway>,
}

fn largest(v: impl IntoIterator<Item = f64>) -> f64 {
    v.into_iter().filter(|x| x.is_finite()).fold(0.0, f64::max)
}

impl RangeWatch {
    /// The first value outside the range, if any.
    pub fn found(&self) -> Option<&Runaway> {
        self.found.as_ref()
    }

    /// Call before every iteration or step: takes the start values of a run, or of another model, and the wall distance.
    pub fn start(&mut self, geom: &FvGeometry, wall_faces: &[usize], fields: &[(&'static str, &ScalarField)]) {
        let new = !self.start.iter().map(|s| s.0).eq(fields.iter().map(|f| f.0));
        if new {
            self.wall = f64::INFINITY;
        }
        // of every step: a moving or refined mesh can have a smaller one later
        let wall = wall_faces
            .iter()
            .filter_map(|&f| geom.dn.get(f.checked_sub(geom.n_internal)?));
        self.wall = wall.copied().fold(self.wall, f64::min);
        if !new {
            return;
        }
        if !self.wall.is_finite() {
            self.wall = geom
                .mesh
                .cell_volumes()
                .iter()
                .copied()
                .fold(f64::INFINITY, f64::min)
                .cbrt();
        }
        let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for x in geom.mesh.points() {
            for i in 0..3 {
                lo[i] = lo[i].min(x[i]);
                hi[i] = hi[i].max(x[i]);
            }
        }
        self.size = vec3::norm(vec3::sub(hi, lo));
        self.speed = 0.0;
        self.before = None;
        self.start = fields
            .iter()
            .map(|(n, f)| (*n, largest(f.values.iter().copied())))
            .collect();
        self.found = None;
    }

    /// The upper limit of a quantity.
    fn limit(&self, name: &str, start: f64, before: f64) -> f64 {
        let u = self.speed;
        let flow = match name {
            "k" => u * u,
            "omega" => u / self.wall,
            "epsilon" => u * u * u / self.wall,
            "nuTilda" => u * self.size,
            // a covariance: |R_ij| <= 2 k (ADR 1534 D3), with the k of the start of all three normal stresses
            n if STRESSES.contains(&n) => {
                let normal = self.start.iter().filter(|s| STRESSES[..3].contains(&s.0));
                return FACTOR * 2.0 * (0.5 * normal.map(|s| s.1).sum::<f64>()).max(before * before);
            }
            _ => return f64::INFINITY,
        };
        FACTOR * start.max(flow)
    }

    /// Call after every iteration or step; `true` when a quantity is outside its range for the first time.
    pub fn observe(
        &mut self,
        geom: &FvGeometry,
        u: &VectorField,
        fields: &[(&'static str, &ScalarField)],
        step: usize,
    ) -> bool {
        if self.found.is_some() {
            return false;
        }
        let walls = u.boundary_values(geom);
        self.speed = self
            .speed
            .max(largest(u.values.iter().chain(&walls).map(|v| vec3::norm(*v))));
        let before = self.before.replace(self.speed).unwrap_or(self.speed);
        for (start, (_, field)) in self.start.iter_mut().zip(fields) {
            // the prescribed values only: a zero-gradient or a periodic face repeats what the cells have
            let fixed = field.boundary_coeffs(geom).into_iter().filter(|c| c.a == 0.0);
            start.1 = start.1.max(largest(fixed.map(|c| c.b)));
        }
        for (&(_, start), &(name, field)) in self.start.iter().zip(fields) {
            let limit = self.limit(name, start, before);
            // a stress can run away to either side
            let size = |x: f64| if STRESSES.contains(&name) { x.abs() } else { x };
            // the first one that is not finite, else the largest
            let mut worst = (0, 0.0f64);
            for (c, x) in field.values.iter().enumerate() {
                if !x.is_finite() {
                    worst = (c, *x);
                    break;
                }
                if size(*x) > size(worst.1) {
                    worst = (c, *x);
                }
            }
            if size(worst.1) <= limit && worst.1.is_finite() {
                continue;
            }
            self.found = Some(Runaway {
                quantity: name.to_string(),
                value: worst.1,
                limit,
                cell: worst.0,
                position: geom.mesh.cell_centres()[worst.0],
                step,
                scheme: None,
                wall_omega: false,
                tetrahedra: (0..geom.n_cells()).any(|c| geom.mesh.cell_faces(c).len() == 4),
            });
            return true;
        }
        false
    }

    /// Adds what the advice needs from the case to the runaway just found: the scheme without a limiter, and whether omega can
    /// come from the wall cells of k_omega_sst.
    pub fn advise(&mut self, case: &Case) {
        if let Some(r) = &mut self.found {
            r.scheme = unlimited_scheme(case);
            r.tetrahedra &=
                get_s(case, "turbulence.convection") != "upwind" && !crate::limited_upstream_opt::bounded(case);
            r.wall_omega = r.quantity == "omega"
                && get_s(case, "turbulence.model") == "k_omega_sst"
                && get_s(case, "turbulence.wall_omega") == "automatic"
                && matches!(get_s(case, "solver.algorithm").as_str(), "piso" | "pimple");
        }
    }
}

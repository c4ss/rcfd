//! A run whose values leave every sensible range (F-1652, ADR 1733): a read-only watch of the largest speed, temperature, density
//! and mass error of the variable-density, free-surface and compressible solvers. Each is held against [`FACTOR`] times what the
//! start, the boundary values and the physics of the case explain. Nothing that the solver computes enters that reference.

use serde_json::{json, Value};

/// A value may be this many times its reference (the factor of the watch of the turbulence quantities, ADR 1415).
pub const FACTOR: f64 = 1e3;

/// What a case gives: the extremes so far of the start and of the prescribed values, and its physics.
#[derive(Debug, Clone, PartialEq)]
pub struct Given {
    /// Largest speed.
    pub speed: f64,
    /// Lowest and highest pressure.
    pub pressure: [f64; 2],
    /// Lowest and highest temperature.
    pub temperature: [f64; 2],
    /// Lowest and highest density.
    pub density: [f64; 2],
    /// Gas constant and specific heat at constant pressure; `None` for two liquids.
    pub gas: Option<[f64; 2]>,
    /// Whether a value of the density comes from the solver, so that it can run away.
    pub density_solved: bool,
    /// Size of gravity.
    pub gravity: f64,
    /// Diagonal of the mesh.
    pub size: f64,
    /// Surface tension over the size of the smallest cell.
    pub capillary: f64,
    /// Whether the steady solver of a gas starts with every cell at rest (F-1839, ADR 1895 D3).
    pub at_rest: bool,
}

impl Default for Given {
    fn default() -> Self {
        const NONE: [f64; 2] = [f64::INFINITY, f64::NEG_INFINITY];
        Given {
            speed: 0.0,
            pressure: NONE,
            temperature: NONE,
            density: NONE,
            gas: None,
            density_solved: false,
            gravity: 0.0,
            size: 0.0,
            capillary: 0.0,
            at_rest: false,
        }
    }
}

/// Widens the extremes `range` by the finite values of `v`.
pub fn widen(range: &mut [f64; 2], v: impl IntoIterator<Item = f64>) {
    for x in v.into_iter().filter(|x| x.is_finite()) {
        *range = [range[0].min(x), range[1].max(x)];
    }
}

/// `x`, or zero where it is not a positive number.
fn positive(x: f64) -> f64 {
    if x.is_finite() && x > 0.0 {
        x
    } else {
        0.0
    }
}

impl Given {
    /// The references of speed, temperature and density; zero where nothing is given.
    pub fn references(&self) -> [f64; 3] {
        let light = positive(self.density[0]);
        let per_mass = |p: f64| if light > 0.0 { positive(p) / light } else { 0.0 };
        let hot = positive(self.temperature[1]);
        let sound = self.gas.map_or(0.0, |[r, cp]| positive(cp / (cp - r) * r * hot));
        let speed = self
            .speed
            .max(sound.sqrt())
            .max((2.0 * per_mass(self.pressure[1] - self.pressure[0])).sqrt())
            .max((2.0 * self.size * self.gravity * per_mass(self.density[1])).sqrt())
            .max(per_mass(self.capillary).sqrt());
        let Some([_, cp]) = self.gas else {
            return [speed, 0.0, 0.0];
        };
        let density = if self.density_solved {
            positive(self.density[1])
        } else {
            0.0
        };
        [
            speed,
            if hot > 0.0 {
                hot.max(speed * speed / (2.0 * cp))
            } else {
                0.0
            },
            density,
        ]
    }
}

/// The largest values of a state, each with its cell.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Largest {
    /// Speed [m/s].
    pub speed: (f64, usize),
    /// Temperature [K].
    pub temperature: Option<(f64, usize)>,
    /// Density [kg/m^3].
    pub density: Option<(f64, usize)>,
    /// Mass error of the worst cell as a speed.
    pub mass_error: Option<f64>,
}

/// The largest value of `v` and its cell.
pub fn largest(v: impl IntoIterator<Item = f64>) -> (f64, usize) {
    let mut worst = (0.0, 0);
    for (c, x) in v.into_iter().enumerate() {
        if x > worst.0 {
            worst = (x, c);
        }
    }
    worst
}

/// A value outside its range.
#[derive(Debug, Clone, PartialEq)]
pub struct OutOfRange {
    /// `speed`, `temperature`, `density` or `mass error`.
    pub quantity: &'static str,
    /// The value.
    pub value: f64,
    /// The limit it is above.
    pub limit: f64,
    /// Its cell and the centre of it, unless it is a mass error.
    pub cell: Option<(usize, [f64; 3])>,
    /// Iteration or step.
    pub step: usize,
    /// The lowest and highest pressure of the start and the boundaries, where a speed is out of range at the first iteration from
    /// rest (F-1839, ADR 1895 D3).
    pub from_rest: Option<[f64; 2]>,
}

impl OutOfRange {
    /// The sentence for the user.
    pub fn message(&self) -> String {
        let place = self
            .cell
            .map(|(c, x)| format!(", in cell {c} at ({:.4e}, {:.4e}, {:.4e})", x[0], x[1], x[2]))
            .unwrap_or_default();
        let rest = self
            .from_rest
            .map(|[lo, hi]| {
                format!(
                    "; the run started at rest between pressures of {lo:.4e} and {hi:.4e} Pa, and without flow nothing in this \
                     solver holds the speed: give initial.velocity about the speed expected along the flow, and lower \
                     solver.alpha_u, solver.alpha_p and energy.relax if that is not enough"
                )
            })
            .unwrap_or_default();
        format!(
            "{} is out of range: {:.3e} at step {}{place}; the limit {:.3e} is {FACTOR} times what the start, the boundary values \
             and the physics of the case explain; the numbers of this run are then not a solution{rest}",
            self.quantity, self.value, self.step, self.limit
        )
    }

    /// The record of the `warning` and `finish` events.
    pub fn to_json(&self) -> Value {
        json!({
            "quantity": self.quantity, "value": self.value, "limit": self.limit, "cell": self.cell.map(|c| c.0),
            "position": self.cell.map(|c| c.1), "step": self.step, "message": self.message(),
        })
    }
}

/// The watch of a run.
#[derive(Debug, Clone, Default)]
pub struct ValueWatch {
    /// What the case gives; `None` before the first step.
    pub given: Option<Given>,
    /// The largest ratio so far of speed, temperature, density and mass error to its reference.
    pub peak: [f64; 4],
    /// Whether this watch ended the run at the last step (`solver.value_range_guard = "stop"`).
    pub ended: bool,
    said: bool,
    now: Option<OutOfRange>,
}

impl ValueWatch {
    /// The value that is outside its range after the last step, if one is.
    pub fn now(&self) -> Option<&OutOfRange> {
        self.now.as_ref()
    }

    /// Call after every step with the largest values of the state; `true` when a value is outside for the first time.
    pub fn observe(&mut self, v: &Largest, step: usize, place: impl Fn(usize) -> [f64; 3]) -> bool {
        self.now = None;
        let Some(given) = &self.given else { return false };
        let [speed, temperature, density] = given.references();
        let at = |(x, c): (f64, usize)| (x, Some(c));
        for (i, (quantity, value, reference)) in [
            ("speed", Some(at(v.speed)), speed),
            ("temperature", v.temperature.map(at), temperature),
            ("density", v.density.map(at), density),
            ("mass error", v.mass_error.map(|x| (x, None)), speed),
        ]
        .into_iter()
        .enumerate()
        {
            let Some((value, cell)) = value.filter(|_| reference > 0.0) else {
                continue;
            };
            self.peak[i] = self.peak[i].max(value / reference);
            let limit = FACTOR * reference;
            if value > limit && self.now.is_none() {
                let pushed = given.at_rest && step == 1 && i == 0 && given.pressure[1] > given.pressure[0];
                self.now = Some(OutOfRange {
                    quantity,
                    value,
                    limit,
                    cell: cell.map(|c| (c, place(c))),
                    step,
                    from_rest: pushed.then_some(given.pressure),
                });
            }
        }
        let first = self.now.is_some() && !self.said;
        self.said |= first;
        first
    }
}

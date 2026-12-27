//! Unsteady flow of a perfect gas in one pipe, one dimension along its axis (F-1512, ADR 1629,
//! part 1): area change, wall friction, wall heat and carried species, with an end that attaches to a volume through an
//! opening. The open end, the closed end, a throttle and the valve of a cylinder are all that one end.
//! [`crate::pipe_network`] joins pipes.
//!
//! The gas has one gamma and one R, for fresh air and burnt gas alike: exhaust waves run about 3 to 4 percent too fast
//! (ADR 1629, D9; F-1536).
//!
//! Finite volumes with van Leer limited linear reconstruction, the HLLC flux of [`crate::riemann`] and the two-stage
//! strong-stability-preserving Runge-Kutta scheme. ADR 1629 derives the equations of the pipe (D1 to D4) and of the end (D5)
//! and names the published relations they rest on. SI units throughout. One thread; the same input gives the same bits.

use crate::convection::TvdLimiter;
use crate::riemann::{to_prim, Gas, Prim, RiemannSolver};
use rcfd_core::error::{Error, Result};
use std::f64::consts::PI;

/// End correction of an open end without a flange, in radii of the pipe: Rienstra and Hirschberg, "An Introduction to
/// Acoustics", footnote to Eq. (6.95). The often printed 0.6133 is 0.1 % too large (arXiv:2612.01816).
pub const UNFLANGED_END_CORRECTION: f64 = 0.612701;
/// End correction of an open end in a wide flange, in radii of the pipe (arXiv:2612.01816, the text after Eq. (8)).
pub const FLANGED_END_CORRECTION: f64 = 0.8216;

pub(crate) fn invalid(path: &str, reason: impl Into<String>) -> Error {
    Error::InvalidValue {
        path: path.into(),
        reason: reason.into(),
    }
}

pub(crate) fn positive(path: &str, v: f64) -> Result<()> {
    if v.is_finite() && v > 0.0 {
        Ok(())
    } else {
        Err(invalid(path, format!("must be a positive number, got {v}")))
    }
}

/// A perfect gas with constant properties, the same for every carried species (ADR 1629, D9).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PipeGas {
    /// Ratio of specific heats.
    pub gamma: f64,
    /// Specific gas constant, J/(kg K).
    pub r: f64,
}

impl PipeGas {
    /// Air at moderate temperature.
    pub const AIR: PipeGas = PipeGas { gamma: 1.4, r: 287.05 };

    /// Heat capacity at constant pressure, J/(kg K).
    pub fn cp(&self) -> f64 {
        self.gamma * self.r / (self.gamma - 1.0)
    }

    /// Speed of sound at temperature `t`.
    pub fn sound_speed(&self, t: f64) -> f64 {
        (self.gamma * self.r * t).sqrt()
    }

    fn euler(&self) -> Gas {
        Gas { gamma: self.gamma }
    }

    /// Mass flow per open area out of a volume at rest (`p0`, `t0`) against the pressure `back`, without loss and choked where
    /// the pressure ratio asks for it.
    pub fn nozzle_flux(&self, p0: f64, t0: f64, back: f64) -> f64 {
        let g = self.gamma;
        let ratio = (back / p0).clamp((2.0 / (g + 1.0)).powf(g / (g - 1.0)), 1.0);
        let e = ratio.powf((g - 1.0) / g);
        // rho v with v^2 = 2 cp T0 (1 - e) and rho = p0/(R T0) ratio/e
        p0 / (self.r * t0) * ratio / e * (2.0 * self.cp() * t0 * (1.0 - e)).sqrt()
    }
}

/// Inner diameter along the pipe: points of position and diameter, linear in between.
#[derive(Debug, Clone, PartialEq)]
pub struct Profile {
    points: Vec<[f64; 2]>,
}

impl Profile {
    /// From points `[position, diameter]` with increasing positions; the first position is the start of the pipe.
    pub fn new(points: Vec<[f64; 2]>) -> Result<Self> {
        if points.len() < 2 {
            return Err(invalid(
                "pipe.diameter",
                "needs at least two points [position, diameter]",
            ));
        }
        for p in &points {
            positive("pipe.diameter", p[1])?;
        }
        if points.iter().any(|p| !p[0].is_finite()) || points.windows(2).any(|w| w[1][0] <= w[0][0]) {
            return Err(invalid("pipe.diameter", "the positions must be numbers that increase"));
        }
        let start = points[0][0];
        Ok(Self {
            points: points.iter().map(|p| [p[0] - start, p[1]]).collect(),
        })
    }

    /// A pipe of one diameter.
    pub fn uniform(length: f64, diameter: f64) -> Result<Self> {
        positive("pipe.length", length)?;
        Self::new(vec![[0.0, diameter], [length, diameter]])
    }

    /// The pipe with its start and its end lengthened by these multiples of the radius there, for the end correction of an open
    /// end ([`UNFLANGED_END_CORRECTION`]); 0 leaves an end as it is.
    pub fn lengthened(&self, start: f64, end: f64) -> Result<Self> {
        let ok = |v: f64| v.is_finite() && v >= 0.0;
        if !ok(start) || !ok(end) {
            return Err(invalid(
                "pipe.end_correction",
                "must be zero or a positive number of radii",
            ));
        }
        let (first, last) = (self.points[0], self.points[self.points.len() - 1]);
        let mut points = self.points.clone();
        if start > 0.0 {
            points.insert(0, [first[0] - 0.5 * start * first[1], first[1]]);
        }
        if end > 0.0 {
            points.push([last[0] + 0.5 * end * last[1], last[1]]);
        }
        Self::new(points)
    }

    /// Length of the pipe.
    pub fn length(&self) -> f64 {
        self.points[self.points.len() - 1][0]
    }

    /// Diameter at the position `x`, that of the nearer end outside the pipe.
    pub fn diameter(&self, x: f64) -> f64 {
        let k = self.points.partition_point(|p| p[0] <= x);
        if k == 0 {
            return self.points[0][1];
        }
        if k == self.points.len() {
            return self.points[k - 1][1];
        }
        let (a, b) = (self.points[k - 1], self.points[k]);
        a[1] + (b[1] - a[1]) * (x - a[0]) / (b[0] - a[0])
    }

    /// Cross-section at the position `x`.
    pub fn area(&self, x: f64) -> f64 {
        0.25 * PI * self.diameter(x).powi(2)
    }

    /// Volume between two positions, exact for the linear pieces.
    pub fn volume(&self, x0: f64, x1: f64) -> f64 {
        let cone = |a: f64, b: f64| {
            let (da, db) = (self.diameter(a), self.diameter(b));
            PI / 12.0 * (b - a) * (da * da + da * db + db * db)
        };
        let mut at = x0;
        let mut sum = 0.0;
        for p in self.points.iter().filter(|p| p[0] > x0 && p[0] < x1) {
            sum += cone(at, p[0]);
            at = p[0];
        }
        sum + cone(at, x1)
    }
}

/// The state of the gas at one place. `y` holds the mass fractions of the carried species; the rest of the gas is the carrier.
#[derive(Debug, Clone, PartialEq)]
pub struct GasState {
    /// Static pressure, Pa.
    pub p: f64,
    /// Static temperature, K.
    pub t: f64,
    /// Velocity along the pipe from its start to its end, m/s.
    pub u: f64,
    /// Mass fractions of the carried species.
    pub y: Vec<f64>,
}

/// A volume of gas at rest outside an end: the surroundings, a plenum, a cylinder.
#[derive(Debug, Clone, PartialEq)]
pub struct Volume {
    /// Pressure, Pa.
    pub p: f64,
    /// Temperature, K.
    pub t: f64,
    /// Mass fractions of the carried species.
    pub y: Vec<f64>,
}

/// What an end of the pipe is during a step.
#[derive(Debug, Clone, PartialEq)]
pub enum End {
    /// A wall.
    Closed,
    /// An opening to a volume.
    Opening {
        /// Effective open area, m2: geometric area times discharge coefficient. Zero is a wall; the area of the pipe or more is
        /// an opening without restriction.
        area: f64,
        /// The gas outside.
        outside: Volume,
    },
    /// A flow that the caller has worked out, positive **into the pipe**. The pipe gains exactly this.
    Flow {
        /// Mass flow, kg/s.
        mass: f64,
        /// Flow of total enthalpy, W: the mass flow times `cp T0` of the gas of the pipe.
        enthalpy: f64,
        /// Mass flow of each carried species, kg/s.
        species: Vec<f64>,
    },
}

impl End {
    /// An end open over the whole section.
    pub fn open(outside: Volume) -> Self {
        End::Opening {
            area: f64::INFINITY,
            outside,
        }
    }

    /// Refuse what has no meaning, for a pipe with this number of carried species.
    pub(crate) fn check(&self, count: usize) -> Result<()> {
        match self {
            End::Closed => Ok(()),
            End::Opening { area, outside } => {
                if area.is_nan() || *area < 0.0 {
                    return Err(invalid("end.area", format!("must be zero or positive, got {area}")));
                }
                positive("end.outside.p", outside.p)?;
                positive("end.outside.t", outside.t)?;
                fractions("end.outside.y", &outside.y, count)
            }
            End::Flow {
                mass,
                enthalpy,
                species,
            } => {
                if !mass.is_finite() || !enthalpy.is_finite() {
                    return Err(invalid("end.flow", "mass and enthalpy flow must be numbers"));
                }
                if *mass == 0.0 {
                    if *enthalpy != 0.0 || species.len() != count || species.iter().any(|s| *s != 0.0) {
                        return Err(invalid("end.flow", "without mass nothing else can flow"));
                    }
                    return Ok(());
                }
                positive("end.flow.enthalpy per mass", enthalpy / mass)?;
                let y: Vec<f64> = species.iter().map(|s| s / mass).collect();
                fractions("end.flow.species per mass", &y, count)
            }
        }
    }
}

/// What passes an end, positive **into the pipe**. A volume that feeds the pipe loses exactly these amounts.
#[derive(Debug, Clone, PartialEq)]
pub struct EndFlow {
    /// Mass flow, kg/s.
    pub mass: f64,
    /// Flow of total enthalpy, W.
    pub enthalpy: f64,
    /// Mass flow of each carried species, kg/s.
    pub species: Vec<f64>,
    /// Pressure and momentum flow of the gas on the end section of the pipe, N; never negative.
    pub force: f64,
    /// Static pressure at the end of the pipe, Pa.
    pub pressure: f64,
}

/// The wave that runs from the end into the pipe, and the state it leaves behind. Velocities are positive **out of the pipe**.
pub(crate) struct Wave {
    g: f64,
    rho: f64,
    pub(crate) u: f64,
    p: f64,
    c: f64,
}

impl Wave {
    pub(crate) fn new(gas: PipeGas, inside: &GasState) -> Self {
        Self {
            g: gas.gamma,
            rho: inside.p / (gas.r * inside.t),
            u: inside.u,
            p: inside.p,
            c: gas.sound_speed(inside.t),
        }
    }

    /// The fastest outflow against the pressure `back`: that pressure is reached, or the gas is sonic. Gas that comes
    /// supersonic can only be slowed by a shock.
    pub(crate) fn fastest(&self, back: f64) -> f64 {
        if self.u >= self.c {
            self.u - self.change(back.max(self.p))
        } else {
            (self.u - self.change(back)).min(((self.g - 1.0) * self.u + 2.0 * self.c) / (self.g + 1.0))
        }
    }

    /// The outflow through the whole section against the pressure `back`: the fastest one, unless the gas comes supersonic
    /// and no wave can run into the pipe.
    pub(crate) fn unrestricted(&self, back: f64) -> f64 {
        let fastest = self.fastest(back);
        let (p1, rho1) = self.behind(fastest);
        if self.u >= self.c && fastest * fastest >= self.g * p1 / rho1 {
            self.u
        } else {
            fastest
        }
    }

    /// Velocity change over the wave to the pressure `p1` (the pressure function of the exact Riemann solution).
    pub(crate) fn change(&self, p1: f64) -> f64 {
        let g = self.g;
        if p1 > self.p {
            let a = 2.0 / ((g + 1.0) * self.rho);
            let b = (g - 1.0) / (g + 1.0) * self.p;
            (p1 - self.p) * (a / (p1 + b)).sqrt()
        } else {
            2.0 * self.c / (g - 1.0) * ((p1 / self.p).powf((g - 1.0) / (2.0 * g)) - 1.0)
        }
    }

    /// Pressure and density behind the wave where the velocity out of the pipe is `u1`; the inverse of [`Self::change`].
    pub(crate) fn behind(&self, u1: f64) -> (f64, f64) {
        let g = self.g;
        let v = self.u - u1;
        if v > 0.0 {
            // (p1 - p)^2 a = v^2 (p1 + b)
            let a = 2.0 / ((g + 1.0) * self.rho);
            let b = (g - 1.0) / (g + 1.0) * self.p;
            let v2 = v * v;
            let p1 = self.p + (v2 + (v2 * v2 + 4.0 * a * v2 * (self.p + b)).sqrt()) / (2.0 * a);
            let (k, r) = ((g - 1.0) / (g + 1.0), p1 / self.p);
            (p1, self.rho * (r + k) / (k * r + 1.0))
        } else {
            // The floor keeps a state where the gas would leave the wall altogether.
            let s = (1.0 + 0.5 * (g - 1.0) * v / self.c).max(1e-3);
            let s2 = s.powf(2.0 / (g - 1.0));
            (self.p * s2 * s * s, self.rho * s2)
        }
    }
}

/// The zero of `f` between `lo` and `hi`, where `f(lo) < 0 < f(hi)`: false position with the Illinois weight, which keeps the
/// bracket, to 1e-15 of the bracket.
fn bracketed(f: impl Fn(f64) -> f64, lo: f64, flo: f64, hi: f64, fhi: f64) -> f64 {
    bracketed_to(1e-15 * (hi - lo), f, lo, flo, hi, fhi)
}

/// [`bracketed`] to a tolerance of the unknown.
pub(crate) fn bracketed_to(
    tol: f64,
    f: impl Fn(f64) -> f64,
    mut lo: f64,
    mut flo: f64,
    mut hi: f64,
    mut fhi: f64,
) -> f64 {
    let mut x = lo;
    let mut side = 0;
    for _ in 0..200 {
        let old = x;
        x = (lo * fhi - hi * flo) / (fhi - flo);
        if !(x > lo && x < hi) {
            x = 0.5 * (lo + hi);
        }
        let fx = f(x);
        if fx == 0.0 || (x - old).abs() <= tol || hi - lo <= tol {
            break;
        }
        if fx < 0.0 {
            lo = x;
            flo = fx;
            if side == -1 {
                fhi *= 0.5;
            }
            side = -1;
        } else {
            hi = x;
            fhi = fx;
            if side == 1 {
                flo *= 0.5;
            }
            side = 1;
        }
    }
    x
}

/// The flow through an end of a pipe (ADR 1629, D5). `inside` is the gas at the end of the pipe with its velocity counted
/// positive **out of the pipe**, `area` the section of the pipe there. A cylinder calls it with its pressure, temperature and
/// composition and the effective open area of its valve, and loses what the result says. An error only for a given flow that
/// cannot leave the pipe.
pub fn end_flow(gas: PipeGas, inside: &GasState, area: f64, end: &End) -> Result<EndFlow> {
    let g = gas.gamma;
    let cp = gas.cp();
    let wave = Wave::new(gas, inside);
    let (p_closed, _) = wave.behind(0.0);
    let wall = || EndFlow {
        mass: 0.0,
        enthalpy: 0.0,
        species: vec![0.0; inside.y.len()],
        force: p_closed * area,
        pressure: p_closed,
    };
    let (open, outside) = match end {
        End::Closed => return Ok(wall()),
        End::Flow { mass, .. } if *mass == 0.0 => return Ok(wall()),
        End::Flow {
            mass,
            enthalpy,
            species,
        } => {
            let (p1, rho1, u1) = given_flow(gas, &wave, mass / area, enthalpy / mass)?;
            return Ok(EndFlow {
                mass: *mass,
                enthalpy: *enthalpy,
                species: species.clone(),
                force: (p1 + rho1 * u1 * u1) * area,
                pressure: p1,
            });
        }
        End::Opening { area: open, outside } => (open.min(area), outside),
    };
    if open <= 0.0 || p_closed == outside.p {
        return Ok(wall());
    }
    // the state (p1, rho1) and velocity of the gas at the end, the total enthalpy and composition it carries
    let result = |p1: f64, rho1: f64, u1: f64, h: f64, y: &[f64]| {
        let mass = -rho1 * u1 * area;
        EndFlow {
            mass,
            enthalpy: mass * h,
            species: y.iter().map(|y| mass * y).collect(),
            force: (p1 + rho1 * u1 * u1) * area,
            pressure: p1,
        }
    };
    if p_closed > outside.p {
        // Out of the pipe. The balance rho1 u1 A = open * nozzle flux is solved in squares, which are smooth at rest.
        let balance = |u1: f64| {
            let (p1, rho1) = wave.behind(u1);
            let t1 = p1 / (gas.r * rho1);
            let t0 = t1 + 0.5 * u1 * u1 / cp;
            let p0 = p1 * (t0 / t1).powf(g / (g - 1.0));
            (rho1 * u1 * area).powi(2) - (open * gas.nozzle_flux(p0, t0, outside.p)).powi(2)
        };
        let out = |u1: f64| {
            let (p1, rho1) = wave.behind(u1);
            result(p1, rho1, u1, g / (g - 1.0) * p1 / rho1 + 0.5 * u1 * u1, &inside.y)
        };
        if open >= area {
            return Ok(out(wave.unrestricted(outside.p)));
        }
        let supersonic = wave.u >= wave.c;
        let fastest = wave.fastest(outside.p);
        let at_fastest = balance(fastest);
        if at_fastest <= 0.0 {
            return Ok(out(if supersonic { wave.u } else { fastest }));
        }
        Ok(out(bracketed(balance, 0.0, balance(0.0), fastest, at_fastest)))
    } else {
        // Into the pipe, with the speed w.
        let h = cp * outside.t;
        let inflow = |w: f64| {
            let (p1, _) = wave.behind(-w);
            (p1, p1 / (gas.r * (outside.t - 0.5 * w * w / cp)))
        };
        let balance = |w: f64| {
            let (p1, rho1) = inflow(w);
            (rho1 * w * area).powi(2) - (open * gas.nozzle_flux(outside.p, outside.t, p1)).powi(2)
        };
        let sonic = (2.0 * g / (g + 1.0) * gas.r * outside.t).sqrt();
        let fastest = (wave.change(outside.p) - wave.u).min(sonic);
        let at_fastest = balance(fastest);
        if at_fastest <= 0.0 {
            if fastest < sonic {
                let (p1, rho1) = inflow(fastest);
                return Ok(result(p1, rho1, -fastest, h, &outside.y));
            }
            // Sonic at the end: the volume and the opening alone set the state.
            let rho1 = open * gas.nozzle_flux(outside.p, outside.t, 0.0) / (sonic * area);
            let p1 = rho1 * sonic * sonic / g;
            return Ok(result(p1, rho1, -sonic, h, &outside.y));
        }
        let w = bracketed(balance, 0.0, balance(0.0), fastest, at_fastest);
        let (p1, rho1) = inflow(w);
        Ok(result(p1, rho1, -w, h, &outside.y))
    }
}

/// Pressure, density and velocity out of the pipe at an end that passes the mass flux `flux` (into the pipe) with the total
/// enthalpy `h` (ADR 1629, D10).
pub(crate) fn given_flow(gas: PipeGas, wave: &Wave, flux: f64, h: f64) -> Result<(f64, f64, f64)> {
    let g = gas.gamma;
    if flux > 0.0 {
        let inflow = |w: f64| {
            let (p1, _) = wave.behind(-w);
            (p1, p1 / (gas.r * (h - 0.5 * w * w) / gas.cp()))
        };
        let sonic = (2.0 * (g - 1.0) / (g + 1.0) * h).sqrt();
        let balance = |w: f64| inflow(w).1 * w - flux;
        let at_sonic = balance(sonic);
        if at_sonic <= 0.0 {
            let rho1 = flux / sonic;
            return Ok((rho1 * sonic * sonic / g, rho1, -sonic));
        }
        let w = bracketed(balance, 0.0, -flux, sonic, at_sonic);
        let (p1, rho1) = inflow(w);
        return Ok((p1, rho1, -w));
    }
    // The fastest outflow: sonic behind the wave, or the gas as it comes where it is supersonic.
    let fastest = if wave.u >= wave.c {
        wave.u
    } else {
        ((g - 1.0) * wave.u + 2.0 * wave.c) / (g + 1.0)
    };
    let balance = |u1: f64| wave.behind(u1).1 * u1 + flux;
    let at_fastest = balance(fastest);
    let u1 = if at_fastest > 0.0 {
        bracketed(balance, 0.0, flux, fastest, at_fastest)
    } else if at_fastest >= 1e-9 * flux {
        // the sonic flow itself, off by rounding
        fastest
    } else {
        return Err(Error::Numerical(format!(
            "pipe: a flow of {} kg/(s m2) out of an end is asked for, and at most {} can leave",
            -flux,
            at_fastest - flux
        )));
    };
    let (p1, rho1) = wave.behind(u1);
    Ok((p1, rho1, u1))
}

/// A wall that gives heat to the gas by the analogy between friction and heat transfer; it needs a friction factor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WarmWall {
    /// Wall temperature, K.
    pub t: f64,
    /// Prandtl number of the gas.
    pub prandtl: f64,
}

/// What the pipe holds.
#[derive(Debug, Clone, PartialEq)]
pub struct Totals {
    /// Mass, kg.
    pub mass: f64,
    /// Total energy, J.
    pub energy: f64,
    /// Mass of each carried species, kg.
    pub species: Vec<f64>,
}

/// The unknowns of a pipe: mass, momentum and energy of each cell, and the species masses cell by cell.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Content {
    q: Vec<[f64; 3]>,
    s: Vec<f64>,
}

/// One pipe.
#[derive(Debug, Clone)]
pub struct Pipe {
    gas: PipeGas,
    profile: Profile,
    dx: f64,
    /// Sections at the faces, one more than cells.
    area: Vec<f64>,
    volume: Vec<f64>,
    /// Diameter of the cylinder of the same length and volume.
    diameter: Vec<f64>,
    species: usize,
    friction: f64,
    wall: Option<WarmWall>,
    recovery: f64,
    now: Content,
    // work arrays: state and slopes of each cell, fractions and their slopes
    prim: Vec<Prim>,
    slope: Vec<[f64; 3]>,
    y: Vec<f64>,
    y_slope: Vec<f64>,
}

/// The limited slope between two one-sided differences.
fn limited(limiter: TvdLimiter, a: f64, b: f64) -> f64 {
    if a * b <= 0.0 {
        0.0
    } else if a.abs() < b.abs() {
        // every limiter used here is symmetric, psi(r)/r = psi(1/r); the ratio stays below 1 and cannot overflow
        limiter.psi(a / b) * b
    } else {
        limiter.psi(b / a) * a
    }
}

impl Pipe {
    /// A pipe of `cells` equal cells with `species` carried species, filled from the state `init` at each cell centre.
    pub fn new(
        gas: PipeGas,
        profile: Profile,
        cells: usize,
        species: usize,
        init: impl Fn(f64) -> GasState,
    ) -> Result<Self> {
        positive("gas.r", gas.r)?;
        if !(gas.gamma.is_finite() && gas.gamma > 1.0) {
            return Err(invalid("gas.gamma", format!("must be above 1, got {}", gas.gamma)));
        }
        if cells < 4 {
            return Err(invalid("pipe.cells", "needs at least 4"));
        }
        let dx = profile.length() / cells as f64;
        let volume: Vec<f64> = (0..cells)
            .map(|i| profile.volume(i as f64 * dx, (i + 1) as f64 * dx))
            .collect();
        let mut now = Content {
            q: Vec::with_capacity(cells),
            s: Vec::with_capacity(cells * species),
        };
        for (i, v) in volume.iter().enumerate() {
            let a = init((i as f64 + 0.5) * dx);
            positive("pipe.initial.p", a.p)?;
            positive("pipe.initial.t", a.t)?;
            fractions("pipe.initial.y", &a.y, species)?;
            if !a.u.is_finite() {
                return Err(invalid("pipe.initial.u", "must be a number"));
            }
            let m = a.p / (gas.r * a.t) * v;
            now.q
                .push([m, m * a.u, a.p / (gas.gamma - 1.0) * v + 0.5 * m * a.u * a.u]);
            now.s.extend(a.y.iter().map(|y| m * y));
        }
        let mut pipe = Self {
            area: (0..=cells).map(|i| profile.area(i as f64 * dx)).collect(),
            diameter: volume.iter().map(|v| (4.0 * v / (PI * dx)).sqrt()).collect(),
            volume,
            gas,
            profile,
            dx,
            species,
            friction: 0.0,
            wall: None,
            recovery: 1.0,
            now,
            prim: vec![
                Prim {
                    rho: 0.0,
                    u: [0.0; 3],
                    p: 0.0
                };
                cells
            ],
            slope: vec![[0.0; 3]; cells],
            y: vec![0.0; cells * species],
            y_slope: vec![0.0; cells * species],
        };
        let first = pipe.now.clone();
        pipe.read(&first)?;
        Ok(pipe)
    }

    /// Set the Darcy friction factor (four times the Fanning factor); 0 is a smooth, loss-free wall.
    pub fn set_friction(&mut self, darcy: f64) -> Result<()> {
        if !(darcy.is_finite() && darcy >= 0.0) {
            return Err(invalid(
                "pipe.friction",
                format!("must be zero or positive, got {darcy}"),
            ));
        }
        self.friction = darcy;
        Ok(())
    }

    /// Give the wall a temperature, or take it away (an adiabatic wall).
    pub fn set_wall(&mut self, wall: Option<WarmWall>) -> Result<()> {
        if let Some(w) = wall {
            positive("pipe.wall.t", w.t)?;
            positive("pipe.wall.prandtl", w.prandtl)?;
        }
        self.wall = wall;
        Ok(())
    }

    /// Set the recovery factor `r` of the wall: heat flows with `Tw - (T + r u^2/(2 cp))`. The default is 1, the total
    /// temperature; turbulent air has about 0.9 (ADR 1629, D12).
    pub fn set_recovery(&mut self, r: f64) -> Result<()> {
        if !(0.0..=1.0).contains(&r) {
            return Err(invalid(
                "pipe.wall.recovery",
                format!("must lie between 0 and 1, got {r}"),
            ));
        }
        self.recovery = r;
        Ok(())
    }

    /// The gas the pipe was made for.
    pub fn gas(&self) -> PipeGas {
        self.gas
    }

    /// Number of carried species.
    pub fn species(&self) -> usize {
        self.species
    }

    /// Number of cells.
    pub fn cells(&self) -> usize {
        self.volume.len()
    }

    /// The diameter along the pipe.
    pub fn profile(&self) -> &Profile {
        &self.profile
    }

    /// Position of the centre of a cell.
    pub fn position(&self, cell: usize) -> f64 {
        (cell as f64 + 0.5) * self.dx
    }

    /// Volume of a cell.
    pub fn cell_volume(&self, cell: usize) -> f64 {
        self.volume[cell]
    }

    /// The gas in a cell.
    pub fn state(&self, cell: usize) -> GasState {
        let q = self.prim[cell];
        GasState {
            p: q.p,
            t: q.p / (self.gas.r * q.rho),
            u: q.u[0],
            y: self.y[cell * self.species..(cell + 1) * self.species].to_vec(),
        }
    }

    /// Mass, energy and species in the pipe.
    pub fn totals(&self) -> Totals {
        let mut t = Totals {
            mass: 0.0,
            energy: 0.0,
            species: vec![0.0; self.species],
        };
        for (i, q) in self.now.q.iter().enumerate() {
            t.mass += q[0];
            t.energy += q[2];
            for k in 0..self.species {
                t.species[k] += self.now.s[i * self.species + k];
            }
        }
        t
    }

    /// The largest time step at the Courant number `cfl` (at most 1; 0.8 is a good choice) with these ends. For an
    /// [`End::Flow`] only the gas in the pipe counts: give the volume behind it as an [`End::Opening`] if it is much hotter.
    pub fn max_dt(&self, cfl: f64, ends: &[End; 2]) -> f64 {
        let beside = [&ends[0], &ends[1]].map(|end| match end {
            End::Opening { area, outside } if *area > 0.0 => self.gas.sound_speed(outside.t),
            _ => 0.0,
        });
        self.max_dt_beside(cfl, beside)
    }

    /// The largest time step where gas with these speeds of sound may enter at the two ends.
    pub(crate) fn max_dt_beside(&self, cfl: f64, beside: [f64; 2]) -> f64 {
        let last = self.cells() - 1;
        let mut dt = f64::INFINITY;
        for (i, q) in self.prim.iter().enumerate() {
            let mut c = q.sound_speed(self.gas.euler());
            if i == 0 {
                c = c.max(beside[0]);
            }
            if i == last {
                c = c.max(beside[1]);
            }
            dt = dt.min(self.volume[i] / (self.area[i].max(self.area[i + 1]) * (q.u[0].abs() + c)));
        }
        cfl * dt
    }

    /// Advance by `dt` with the start and the end of the pipe as given, and return what passed them, averaged over the step:
    /// the pipe gains `dt` times these flows. After an error the pipe keeps the state it had.
    pub fn step(&mut self, dt: f64, ends: &[End; 2]) -> Result<[EndFlow; 2]> {
        self.step_with(dt, |_, _| ends.clone())
    }

    /// As [`Self::step`], with the ends asked for at each of the two stages. `ends` gets the number of the stage, 0 or 1, and
    /// the gas at the start and at the end of the pipe, with its velocity counted positive **out of the pipe** as [`end_flow`]
    /// takes it. The first stage stands at the beginning of the step, the second at its end; a caller that integrates its own
    /// volume takes the mean of the two, as the pipe does.
    pub fn step_with(
        &mut self,
        dt: f64,
        mut ends: impl FnMut(usize, &[GasState; 2]) -> [End; 2],
    ) -> Result<[EndFlow; 2]> {
        positive("dt", dt)?;
        let old = self.now.clone();
        let result = self.two_stages(dt, &mut ends, &old);
        if result.is_err() {
            self.restore(old)?;
        }
        result
    }

    /// The section of the pipe at its start and at its end.
    pub fn end_areas(&self) -> [f64; 2] {
        [self.area[0], self.area[self.cells()]]
    }

    fn two_stages(
        &mut self,
        dt: f64,
        ends: &mut impl FnMut(usize, &[GasState; 2]) -> [End; 2],
        old: &Content,
    ) -> Result<[EndFlow; 2]> {
        let mut next = old.clone();
        let [a0, a1] = self.stage(dt, |inside| ends(0, inside), &mut next)?;
        self.read(&next)?;
        let [b0, b1] = self.stage(dt, |inside| ends(1, inside), &mut next)?;
        self.finish(next, old)?;
        Ok([mean(a0, b0), mean(a1, b1)])
    }

    fn stage(
        &self,
        dt: f64,
        ends: impl FnOnce(&[GasState; 2]) -> [End; 2],
        next: &mut Content,
    ) -> Result<[EndFlow; 2]> {
        let inside = self.inside();
        let ends = ends(&inside);
        let areas = self.end_areas();
        let flow = |k: usize| {
            ends[k].check(self.species)?;
            end_flow(self.gas, &inside[k], areas[k], &ends[k])
        };
        let flows = [flow(0)?, flow(1)?];
        self.add_rate(dt, &flows, next);
        Ok(flows)
    }

    /// The gas at the start and at the end of the pipe, with its velocity positive **out of the pipe**.
    pub(crate) fn inside(&self) -> [GasState; 2] {
        let ns = self.species;
        [(0, -1.0), (self.cells() - 1, 1.0)].map(|(cell, out)| {
            let w = self.at_face(cell, out);
            GasState {
                p: w.p,
                t: w.p / (self.gas.r * w.rho),
                u: out * w.u[0],
                y: self.y[cell * ns..(cell + 1) * ns].to_vec(),
            }
        })
    }

    /// What the pipe holds, for a network that steps several pipes together.
    pub(crate) fn content(&self) -> &Content {
        &self.now
    }

    /// Go back to a content held before.
    pub(crate) fn restore(&mut self, old: Content) -> Result<()> {
        self.read(&old)?;
        self.now = old;
        Ok(())
    }

    /// End a step: the mean of the content before it and after its two stages.
    pub(crate) fn finish(&mut self, mut next: Content, old: &Content) -> Result<()> {
        for (a, b) in next.q.iter_mut().zip(&old.q) {
            for (a, b) in a.iter_mut().zip(b) {
                *a = 0.5 * (*a + b);
            }
        }
        for (a, b) in next.s.iter_mut().zip(&old.s) {
            *a = 0.5 * (*a + b);
        }
        self.read(&next)?;
        self.now = next;
        Ok(())
    }

    /// Work out states and limited slopes from a content.
    pub(crate) fn read(&mut self, c: &Content) -> Result<()> {
        let (n, ns) = (self.cells(), self.species);
        for i in 0..n {
            let v = self.volume[i];
            let [m, mu, e] = c.q[i];
            let w = to_prim(self.gas.euler(), &[m / v, mu / v, 0.0, 0.0, e / v]);
            if !(w.rho.is_finite() && w.p.is_finite() && w.rho > 0.0 && w.p > 0.0) {
                return Err(Error::Numerical(format!(
                    "pipe: density {} and pressure {} at {} m; the time step may be too large",
                    w.rho,
                    w.p,
                    self.position(i)
                )));
            }
            self.prim[i] = w;
            for k in 0..ns {
                self.y[i * ns + k] = c.s[i * ns + k] / m;
            }
        }
        let var = |w: &Prim| [w.rho, w.u[0], w.p];
        let diff = |a: &Prim, b: &Prim| {
            let (a, b) = (var(a), var(b));
            [b[0] - a[0], b[1] - a[1], b[2] - a[2]]
        };
        let mut left = diff(&self.prim[0], &self.prim[1]);
        for i in 1..n - 1 {
            let right = diff(&self.prim[i], &self.prim[i + 1]);
            self.slope[i] = std::array::from_fn(|k| limited(TvdLimiter::VanLeer, left[k], right[k]));
            left = right;
            for k in 0..ns {
                let at = i * ns + k;
                let y = self.y[at];
                self.y_slope[at] = limited(TvdLimiter::VanLeer, y - self.y[at - ns], self.y[at + ns] - y);
            }
        }
        // An end cell has one neighbour: the smaller of the two next differences, none where it would halve the state.
        for (i, a, b, c) in [(0, 0, 1, 2), (n - 1, n - 3, n - 2, n - 1)] {
            let (d0, d1) = (diff(&self.prim[a], &self.prim[b]), diff(&self.prim[b], &self.prim[c]));
            let s: [f64; 3] = std::array::from_fn(|k| limited(TvdLimiter::Minmod, d0[k], d1[k]));
            let w = &self.prim[i];
            self.slope[i] = if s[0].abs() < w.rho && s[2].abs() < w.p {
                s
            } else {
                [0.0; 3]
            };
        }
        Ok(())
    }

    /// The state of a cell carried to its start (`side` -1) or its end (`side` 1).
    fn at_face(&self, i: usize, side: f64) -> Prim {
        let (w, s) = (&self.prim[i], &self.slope[i]);
        let h = 0.5 * side;
        Prim {
            rho: w.rho + h * s[0],
            u: [w.u[0] + h * s[1], 0.0, 0.0],
            p: w.p + h * s[2],
        }
    }

    /// Add `dt` times the rate of change of the state last read, with these flows at the ends, to `next`.
    pub(crate) fn add_rate(&self, dt: f64, flows: &[EndFlow; 2], next: &mut Content) {
        let (n, ns) = (self.cells(), self.species);
        let gas = self.gas.euler();
        for face in 1..n {
            let (l, r) = (self.at_face(face - 1, 1.0), self.at_face(face, -1.0));
            let f = RiemannSolver::Hllc.flux(gas, &l, &r, [1.0, 0.0, 0.0]);
            let k = dt * self.area[face];
            for (j, f) in [f[0], f[1], f[4]].into_iter().enumerate() {
                next.q[face - 1][j] -= k * f;
                next.q[face][j] += k * f;
            }
            let (from, h) = if f[0] >= 0.0 { (face - 1, 0.5) } else { (face, -0.5) };
            for s in 0..ns {
                let m = k * f[0] * (self.y[from * ns + s] + h * self.y_slope[from * ns + s]);
                next.s[(face - 1) * ns + s] -= m;
                next.s[face * ns + s] += m;
            }
        }
        let cp = self.gas.cp();
        // the heat of the wall per mass flux, area and temperature difference (ADR 1629, D3)
        let warm = self
            .wall
            .map(|w| (w.t, self.friction / 8.0 * w.prandtl.powf(-2.0 / 3.0) * cp));
        for i in 0..n {
            let (w, v, d) = (&self.prim[i], self.volume[i], self.diameter[i]);
            let u = w.u[0];
            next.q[i][1] += dt * w.p * (self.area[i + 1] - self.area[i]);
            if self.friction > 0.0 {
                next.q[i][1] -= dt * self.friction / d * 0.5 * w.rho * u * u.abs() * v;
                if let Some((wall, coefficient)) = warm {
                    let total = w.p / (self.gas.r * w.rho) + self.recovery * 0.5 * u * u / cp;
                    next.q[i][2] += dt * coefficient * w.rho * u.abs() * (wall - total) * 4.0 * v / d;
                }
            }
        }
        for ((cell, out), flow) in [(0, -1.0), (n - 1, 1.0)].into_iter().zip(flows) {
            next.q[cell][0] += dt * flow.mass;
            next.q[cell][1] -= dt * out * flow.force;
            next.q[cell][2] += dt * flow.enthalpy;
            for s in 0..ns {
                next.s[cell * ns + s] += dt * flow.species[s];
            }
        }
    }
}

/// Refuse a list of mass fractions of the wrong length, outside 0 to 1 or with a sum above 1.
pub(crate) fn fractions(path: &str, y: &[f64], species: usize) -> Result<()> {
    if y.len() != species {
        return Err(invalid(
            path,
            format!("needs {species} mass fractions, got {}", y.len()),
        ));
    }
    // a composition that a balance worked out is off by rounding
    const ROUNDING: f64 = 1e-12;
    if y.iter().any(|v| !(-ROUNDING..=1.0 + ROUNDING).contains(v)) || y.iter().sum::<f64>() > 1.0 + ROUNDING {
        return Err(invalid(path, "mass fractions lie between 0 and 1 and sum to at most 1"));
    }
    Ok(())
}

/// The mean of the flows of the two stages.
pub(crate) fn mean(a: EndFlow, b: EndFlow) -> EndFlow {
    let m = |a: f64, b: f64| 0.5 * (a + b);
    EndFlow {
        mass: m(a.mass, b.mass),
        enthalpy: m(a.enthalpy, b.enthalpy),
        species: a.species.iter().zip(&b.species).map(|(a, b)| m(*a, *b)).collect(),
        force: m(a.force, b.force),
        pressure: m(a.pressure, b.pressure),
    }
}

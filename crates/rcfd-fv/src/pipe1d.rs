//! Unsteady flow of gas in one pipe, one dimension along its axis (F-1512, ADR 1629, part 1; F-1536, ADR 1641): area change, wall friction, wall heat and carried species, with an end that attaches to a volume through an
//! opening. The open end, the closed end, a throttle and the valve of a cylinder are all that one end.
//! [`crate::pipe_network`] joins pipes.
//!
//! The gas is a [`Mixture`]: its gas constant and heat capacity follow from composition and temperature. So that a contact
//! between fresh and burnt gas makes no false pressure wave, each cell works with its own frozen properties during a step
//! (double flux, ADR 1641, D2). Mass, momentum and species are conserved; energy is not quite, and [`Pipe::energy_made`]
//! says by how much. The constant [`PipeGas`] has one gamma for fresh air and burnt gas alike: with it energy is conserved, and
//! exhaust waves run about 3 to 4 percent too fast.
//!
//! Finite volumes with van Leer limited linear reconstruction, the HLLC flux as in [`crate::riemann`] and the two-stage
//! strong-stability-preserving Runge-Kutta scheme. ADR 1629 derives the equations of the pipe (D1 to D4) and of the end (D5)
//! and names the published relations they rest on. SI units throughout. One thread; the same input gives the same bits.

use crate::convection::TvdLimiter;
use crate::riemann::Prim;
use rcfd_core::error::{Error, Result};
use rcfd_core::gas::{Gas, Mixture};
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

/// What a pipe takes as its gas: a [`Mixture`] or the constant [`PipeGas`].
pub trait IntoMixture {
    /// The mixture, or an error where the properties have no meaning.
    fn into_mixture(self) -> Result<Mixture>;
}

impl IntoMixture for Mixture {
    fn into_mixture(self) -> Result<Mixture> {
        Ok(self)
    }
}

impl IntoMixture for &Mixture {
    fn into_mixture(self) -> Result<Mixture> {
        Ok(self.clone())
    }
}

impl IntoMixture for PipeGas {
    /// One gas for all species, with its enthalpy `cp T` counted from 0 K.
    fn into_mixture(self) -> Result<Mixture> {
        positive("gas.r", self.r)?;
        if !(self.gamma.is_finite() && self.gamma > 1.0) {
            return Err(invalid("gas.gamma", format!("must be above 1, got {}", self.gamma)));
        }
        let gas = Gas::constant(self.gamma, self.r).map_err(|e| invalid("gas", e))?;
        Ok(gas.counted_from(0.0).into())
    }
}

/// The gas with the constant properties it has at the temperature `t`.
fn local(gas: &Gas, t: f64) -> PipeGas {
    let cp = gas.cp(t);
    PipeGas {
        gamma: cp / (cp - gas.r()),
        r: gas.r(),
    }
}

/// The constant properties for the expansion of `gas` from the total temperature `t0` through a nozzle: those at the mean of
/// this and the critical temperature (ADR 1641, D3).
pub(crate) fn nozzle_gas(gas: &Gas, t0: f64) -> PipeGas {
    local(gas, 0.5 * t0 * (1.0 + 2.0 / (local(gas, t0).gamma + 1.0)))
}

/// Gas about to flow into a pipe, by its total enthalpy.
pub(crate) struct Supply {
    pub(crate) gas: Gas,
    pub(crate) h: f64,
    t0: f64,
    /// Heat capacity at `t0` and its slope.
    cp: f64,
    slope: f64,
    pub(crate) nozzle: PipeGas,
    /// Velocity at which this gas is sonic.
    pub(crate) sonic: f64,
}

impl Supply {
    /// `t0` is the total temperature, at which `gas` has the enthalpy `h`.
    pub(crate) fn new(gas: Gas, h: f64, t0: f64) -> Self {
        let nozzle = nozzle_gas(&gas, t0);
        let at = gas.tangent(t0);
        let g = nozzle.gamma;
        Self {
            gas,
            h,
            t0,
            cp: at.cp,
            slope: at.slope,
            nozzle,
            sonic: (2.0 * g / (g + 1.0) * nozzle.r * t0).sqrt(),
        }
    }

    /// Static temperature at the velocity `w`, with cp linear in the temperature.
    pub(crate) fn below(&self, w: f64) -> f64 {
        let root = (self.cp * self.cp - self.slope * w * w).max(0.0).sqrt();
        self.t0 - w * w / (self.cp + root)
    }

    /// Static temperature at the velocity `w`, exactly.
    pub(crate) fn temperature(&self, w: f64) -> f64 {
        self.gas.temperature(self.h - 0.5 * w * w)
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
        /// Flow of total enthalpy, W: the mass flow times [`Gas::enthalpy`] at the total temperature, as the gas of the pipe
        /// counts it.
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
    pub(crate) fn check(&self, gas: &Mixture, count: usize) -> Result<()> {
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
                let y: Vec<f64> = species.iter().map(|s| s / mass).collect();
                fractions("end.flow.species per mass", &y, count)?;
                positive(
                    "end.flow: temperature of its enthalpy",
                    gas.at(&y).temperature(enthalpy / mass),
                )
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
    /// Static temperature at the end of the pipe, K.
    pub temperature: f64,
}

/// The wave that runs from the end into the pipe, and the state it leaves behind. Velocities are positive **out of the pipe**.
pub(crate) struct Wave {
    g: f64,
    r: f64,
    rho: f64,
    pub(crate) u: f64,
    p: f64,
    c: f64,
}

impl Wave {
    /// `gas` is the gas at the end; its gamma is held at that of the temperature there.
    pub(crate) fn new(gas: &Gas, inside: &GasState) -> Self {
        let gas = local(gas, inside.t);
        Self {
            g: gas.gamma,
            r: gas.r,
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

    fn cp(&self) -> f64 {
        self.g * self.r / (self.g - 1.0)
    }

    /// Total pressure and temperature of gas with this pressure, density and velocity.
    pub(crate) fn total(&self, p1: f64, rho1: f64, u1: f64) -> (f64, f64) {
        let t1 = self.temperature(p1, rho1);
        let t0 = t1 + 0.5 * u1 * u1 / self.cp();
        (p1 * (t0 / t1).powf(self.g / (self.g - 1.0)), t0)
    }

    /// Static temperature of gas with this pressure and density.
    pub(crate) fn temperature(&self, p1: f64, rho1: f64) -> f64 {
        p1 / (self.r * rho1)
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
pub fn end_flow(gas: impl IntoMixture, inside: &GasState, area: f64, end: &End) -> Result<EndFlow> {
    end_flow_of(&gas.into_mixture()?, inside, area, end)
}

pub(crate) fn end_flow_of(mixture: &Mixture, inside: &GasState, area: f64, end: &End) -> Result<EndFlow> {
    let own = mixture.at(&inside.y);
    let wave = Wave::new(&own, inside);
    let (p_closed, rho_closed) = wave.behind(0.0);
    let wall = || EndFlow {
        mass: 0.0,
        enthalpy: 0.0,
        species: vec![0.0; inside.y.len()],
        force: p_closed * area,
        pressure: p_closed,
        temperature: wave.temperature(p_closed, rho_closed),
    };
    let (open, outside) = match end {
        End::Closed => return Ok(wall()),
        End::Flow { mass, .. } if *mass == 0.0 => return Ok(wall()),
        End::Flow {
            mass,
            enthalpy,
            species,
        } => {
            let (p1, rho1, u1, t1) = if *mass > 0.0 {
                let y: Vec<f64> = species.iter().map(|s| s / mass).collect();
                let (own, h) = (mixture.at(&y), enthalpy / mass);
                let supply = Supply::new(own, h, own.temperature(h));
                let (p1, rho1, u1) = given_inflow(&supply, &wave, mass / area);
                (p1, rho1, u1, supply.temperature(u1))
            } else {
                let (p1, rho1, u1) = given_outflow(&wave, mass / area)?;
                (p1, rho1, u1, wave.temperature(p1, rho1))
            };
            return Ok(EndFlow {
                mass: *mass,
                enthalpy: *enthalpy,
                species: species.clone(),
                force: (p1 + rho1 * u1 * u1) * area,
                pressure: p1,
                temperature: t1,
            });
        }
        End::Opening { area: open, outside } => (open.min(area), outside),
    };
    if open <= 0.0 || p_closed == outside.p {
        return Ok(wall());
    }
    // the state (p1, rho1, t1) and velocity of the gas at the end, the total enthalpy and composition it carries
    let result = |p1: f64, rho1: f64, t1: f64, u1: f64, h: f64, y: &[f64]| {
        let mass = -rho1 * u1 * area;
        EndFlow {
            mass,
            enthalpy: mass * h,
            species: y.iter().map(|y| mass * y).collect(),
            force: (p1 + rho1 * u1 * u1) * area,
            pressure: p1,
            temperature: t1,
        }
    };
    if p_closed > outside.p {
        // Out of the pipe. The balance rho1 u1 A = open * nozzle flux is solved in squares, which are smooth at rest.
        let gas = nozzle_gas(&own, inside.t);
        let (g, cp) = (wave.g, wave.cp());
        let balance = |u1: f64| {
            let (p1, rho1) = wave.behind(u1);
            let t1 = p1 / (gas.r * rho1);
            let t0 = t1 + 0.5 * u1 * u1 / cp;
            let p0 = p1 * (t0 / t1).powf(g / (g - 1.0));
            (rho1 * u1 * area).powi(2) - (open * gas.nozzle_flux(p0, t0, outside.p)).powi(2)
        };
        let out = |u1: f64| {
            let (p1, rho1) = wave.behind(u1);
            let t1 = wave.temperature(p1, rho1);
            result(p1, rho1, t1, u1, own.enthalpy(t1) + 0.5 * u1 * u1, &inside.y)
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
        let other = mixture.at(&outside.y);
        let supply = Supply::new(other, other.enthalpy(outside.t), outside.t);
        let (nozzle, sonic) = (supply.nozzle, supply.sonic);
        let inflow = |w: f64| {
            let (p1, _) = wave.behind(-w);
            (p1, p1 / (nozzle.r * supply.below(w)))
        };
        let into = |p1: f64, rho1: f64, w: f64| result(p1, rho1, supply.temperature(w), -w, supply.h, &outside.y);
        let balance = |w: f64| {
            let (p1, rho1) = inflow(w);
            (rho1 * w * area).powi(2) - (open * nozzle.nozzle_flux(outside.p, outside.t, p1)).powi(2)
        };
        let fastest = (wave.change(outside.p) - wave.u).min(sonic);
        let at_fastest = balance(fastest);
        if at_fastest <= 0.0 {
            if fastest < sonic {
                let (p1, rho1) = inflow(fastest);
                return Ok(into(p1, rho1, fastest));
            }
            // Sonic at the end: the volume and the opening alone set the state.
            let rho1 = open * nozzle.nozzle_flux(outside.p, outside.t, 0.0) / (sonic * area);
            return Ok(into(rho1 * sonic * sonic / nozzle.gamma, rho1, sonic));
        }
        let w = bracketed(balance, 0.0, balance(0.0), fastest, at_fastest);
        let (p1, rho1) = inflow(w);
        Ok(into(p1, rho1, w))
    }
}

/// Pressure, density and velocity out of the pipe at an end that takes the mass flux `flux`, above zero, of `supply`
/// (ADR 1629, D10).
pub(crate) fn given_inflow(supply: &Supply, wave: &Wave, flux: f64) -> (f64, f64, f64) {
    let (nozzle, sonic) = (supply.nozzle, supply.sonic);
    let inflow = |w: f64| {
        let (p1, _) = wave.behind(-w);
        (p1, p1 / (nozzle.r * supply.below(w)))
    };
    let balance = |w: f64| inflow(w).1 * w - flux;
    let at_sonic = balance(sonic);
    if at_sonic <= 0.0 {
        let rho1 = flux / sonic;
        return (rho1 * sonic * sonic / nozzle.gamma, rho1, -sonic);
    }
    let w = bracketed(balance, 0.0, -flux, sonic, at_sonic);
    let (p1, rho1) = inflow(w);
    (p1, rho1, -w)
}

/// As [`given_inflow`] for the mass flux `flux`, below zero, out of the pipe.
fn given_outflow(wave: &Wave, flux: f64) -> Result<(f64, f64, f64)> {
    let g = wave.g;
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
    /// Total energy, J, with the zero of the gas: 298.15 K for a [`Mixture`] of [`Gas`], 0 K for the constant [`PipeGas`].
    pub energy: f64,
    /// Mass of each carried species, kg.
    pub species: Vec<f64>,
}

/// The relation `e = g p/rho + s` that a cell keeps during a step (ADR 1641, D2).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Frozen {
    /// `1/(gamma - 1)`.
    g: f64,
    s: f64,
}

impl Frozen {
    fn at(gas: &Gas, t: f64) -> Self {
        let near = gas.tangent(t);
        Self {
            g: (near.cp - gas.r()) / gas.r(),
            s: near.shift,
        }
    }

    /// The energy per mass of this relation above that of `other`, for the pressure over density `a`; the same number holds
    /// for the enthalpy. Exactly zero for equal relations.
    fn above(&self, other: &Frozen, a: f64) -> f64 {
        (self.g - other.g) * a + (self.s - other.s)
    }

    fn sound_speed(&self, w: &Prim) -> f64 {
        ((1.0 + 1.0 / self.g) * w.p / w.rho).sqrt()
    }
}

/// The HLLC flux per area of mass, momentum and energy between two gases, with the wave speeds of [`crate::riemann`]. The two
/// energy fluxes are those for the cell on the left and for the cell on the right, each in its own frozen relation.
fn face_flux(l: &Prim, r: &Prim, gl: &Frozen, gr: &Frozen) -> [f64; 4] {
    let (ul, ur) = (l.u[0], r.u[0]);
    // total enthalpy without the constant s
    let h = |w: &Prim, g: &Frozen| (g.g + 1.0) * w.p / w.rho + 0.5 * w.u[0] * w.u[0];
    let (hl, hr) = (h(l, gl), h(r, gr));
    let (wl, wr) = (l.rho.sqrt(), r.rho.sqrt());
    let mean = |a: f64, b: f64| (wl * a + wr * b) / (wl + wr);
    let u = mean(ul, ur);
    let c = ((mean(hl, hr) - 0.5 * u * u) / mean(gl.g, gr.g)).max(1e-30).sqrt();
    let s_l = (ul - gl.sound_speed(l)).min(u - c);
    let s_r = (ur + gr.sound_speed(r)).max(u + c);
    let (ml, mr) = (l.rho * (s_l - ul), r.rho * (s_r - ur));
    let star = (r.p - l.p + ml * ul - mr * ur) / (ml - mr);
    let (w, g, h, s) = if s_l >= 0.0 || (s_r > 0.0 && star >= 0.0) {
        (l, gl, hl, s_l)
    } else {
        (r, gr, hr, s_r)
    };
    let v = w.u[0];
    let mut f = [w.rho * v, w.rho * v * v + w.p, w.rho * v * h];
    if s_l < 0.0 && s_r > 0.0 {
        let rho = w.rho * (s - v) / (s - star);
        let e = g.g * w.p / w.rho + 0.5 * v * v;
        let e_star = e + (star - v) * (star + w.p / (w.rho * (s - v)));
        f[0] += s * (rho - w.rho);
        f[1] += s * (rho * star - w.rho * v);
        f[2] += s * (rho * e_star - w.rho * e);
    }
    // the energy flux is linear in the energy per mass of the upstream side
    let energy = |own: &Frozen| f[2] + f[0] * ((own.g - g.g) * w.p / w.rho + own.s);
    let (left, right) = (energy(gl), energy(gr));
    [f[0], f[1], left, right]
}

/// The unknowns of a pipe: mass, momentum and energy of each cell, and the species masses cell by cell; the frozen relation of
/// each cell and the energy made by the scheme so far.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Content {
    q: Vec<[f64; 3]>,
    s: Vec<f64>,
    frozen: Vec<Frozen>,
    made: f64,
}

/// One pipe.
#[derive(Debug, Clone)]
pub struct Pipe {
    gas: Mixture,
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
    // work arrays: state, gas constant and slopes of each cell, fractions and their slopes
    prim: Vec<Prim>,
    r: Vec<f64>,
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
    /// A pipe of `cells` equal cells, filled with `gas` (a [`Mixture`] or a [`PipeGas`]), with `species` carried species, filled from the state `init` at each cell centre.
    pub fn new(
        gas: impl IntoMixture,
        profile: Profile,
        cells: usize,
        species: usize,
        init: impl Fn(f64) -> GasState,
    ) -> Result<Self> {
        let gas = gas.into_mixture()?;
        if !gas.fits(species) {
            return Err(invalid(
                "pipe.gas",
                format!(
                    "a mixture of {} gases needs that many species less one, got {species}",
                    gas.parts().len()
                ),
            ));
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
            frozen: Vec::with_capacity(cells),
            made: 0.0,
        };
        for (i, v) in volume.iter().enumerate() {
            let a = init((i as f64 + 0.5) * dx);
            positive("pipe.initial.p", a.p)?;
            positive("pipe.initial.t", a.t)?;
            fractions("pipe.initial.y", &a.y, species)?;
            if !a.u.is_finite() {
                return Err(invalid("pipe.initial.u", "must be a number"));
            }
            let own = gas.at(&a.y);
            let near = Frozen::at(&own, a.t);
            let m = a.p / (own.r() * a.t) * v;
            now.q
                .push([m, m * a.u, near.g * a.p * v + m * near.s + 0.5 * m * a.u * a.u]);
            now.frozen.push(near);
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
            r: vec![0.0; cells],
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
    pub fn gas(&self) -> &Mixture {
        &self.gas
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
            t: q.p / (self.r[cell] * q.rho),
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

    /// Energy that the scheme itself has put into the pipe since its beginning, J; negative if it was lost. [`Self::totals`]
    /// change by the flows at the ends, the heat of the wall and this. It is zero for a gas of constant properties.
    pub fn energy_made(&self) -> f64 {
        self.now.made
    }

    /// The largest time step at the Courant number `cfl` (at most 1; 0.8 is a good choice) with these ends. For an
    /// [`End::Flow`] only the gas in the pipe counts: give the volume behind it as an [`End::Opening`] if it is much hotter.
    pub fn max_dt(&self, cfl: f64, ends: &[End; 2]) -> f64 {
        let beside = [&ends[0], &ends[1]].map(|end| match end {
            End::Opening { area, outside } if *area > 0.0 => self.gas.at(&outside.y).sound_speed(outside.t),
            _ => 0.0,
        });
        self.max_dt_beside(cfl, beside)
    }

    /// The largest time step where gas with these speeds of sound may enter at the two ends.
    pub(crate) fn max_dt_beside(&self, cfl: f64, beside: [f64; 2]) -> f64 {
        let last = self.cells() - 1;
        let mut dt = f64::INFINITY;
        for (i, q) in self.prim.iter().enumerate() {
            let mut c = self.now.frozen[i].sound_speed(q);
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

    /// Speed of sound in the first (`side` 0) or the last cell.
    pub(crate) fn end_sound_speed(&self, side: usize) -> f64 {
        let cell = if side == 0 { 0 } else { self.cells() - 1 };
        self.now.frozen[cell].sound_speed(&self.prim[cell])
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
            ends[k].check(&self.gas, self.species)?;
            end_flow_of(&self.gas, &inside[k], areas[k], &ends[k])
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
                t: w.p / (self.r[cell] * w.rho),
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

    /// End a step: the mean of the content before it and after its two stages. Then every cell takes the relation of its new
    /// state, at the same pressure; what this changes in the energy is counted.
    pub(crate) fn finish(&mut self, mut next: Content, old: &Content) -> Result<()> {
        for (a, b) in next.q.iter_mut().zip(&old.q) {
            for (a, b) in a.iter_mut().zip(b) {
                *a = 0.5 * (*a + b);
            }
        }
        for (a, b) in next.s.iter_mut().zip(&old.s) {
            *a = 0.5 * (*a + b);
        }
        next.made = 0.5 * (next.made + old.made);
        self.read(&next)?;
        let ns = self.species;
        for (i, w) in self.prim.iter().enumerate() {
            let a = w.p / w.rho;
            let gas = self.gas.at(&self.y[i * ns..(i + 1) * ns]);
            let near = Frozen::at(&gas, a / self.r[i]);
            let made = next.q[i][0] * near.above(&next.frozen[i], a);
            next.q[i][2] += made;
            next.made += made;
            next.frozen[i] = near;
        }
        self.now = next;
        Ok(())
    }

    /// Work out states and limited slopes from a content.
    pub(crate) fn read(&mut self, c: &Content) -> Result<()> {
        let (n, ns) = (self.cells(), self.species);
        for i in 0..n {
            let v = self.volume[i];
            let [m, mu, e] = c.q[i];
            let (rho, u) = (m / v, mu / m);
            let near = &c.frozen[i];
            let w = Prim {
                rho,
                u: [u, 0.0, 0.0],
                p: (e / v - 0.5 * rho * u * u - rho * near.s) / near.g,
            };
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
            self.r[i] = self.gas.r(&self.y[i * ns..(i + 1) * ns]);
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
        let frozen = &self.now.frozen;
        for face in 1..n {
            let (l, r) = (self.at_face(face - 1, 1.0), self.at_face(face, -1.0));
            let f = face_flux(&l, &r, &frozen[face - 1], &frozen[face]);
            let k = dt * self.area[face];
            for (j, f) in [f[0], f[1], f[2]].into_iter().enumerate() {
                next.q[face - 1][j] -= k * f;
            }
            for (j, f) in [f[0], f[1], f[3]].into_iter().enumerate() {
                next.q[face][j] += k * f;
            }
            next.made += k * (f[3] - f[2]);
            let (from, h) = if f[0] >= 0.0 { (face - 1, 0.5) } else { (face, -0.5) };
            for s in 0..ns {
                let m = k * f[0] * (self.y[from * ns + s] + h * self.y_slope[from * ns + s]);
                next.s[(face - 1) * ns + s] -= m;
                next.s[face * ns + s] += m;
            }
        }
        // the heat of the wall per mass flux, area, temperature difference and heat capacity (ADR 1629, D3)
        let warm = self
            .wall
            .map(|w| (w.t, self.friction / 8.0 * w.prandtl.powf(-2.0 / 3.0)));
        for i in 0..n {
            let (w, v, d) = (&self.prim[i], self.volume[i], self.diameter[i]);
            let u = w.u[0];
            next.q[i][1] += dt * w.p * (self.area[i + 1] - self.area[i]);
            if self.friction > 0.0 {
                next.q[i][1] -= dt * self.friction / d * 0.5 * w.rho * u * u.abs() * v;
                if let Some((wall, coefficient)) = warm {
                    let cp = (frozen[i].g + 1.0) * self.r[i];
                    let total = w.p / (self.r[i] * w.rho) + self.recovery * 0.5 * u * u / cp;
                    next.q[i][2] += dt * coefficient * cp * w.rho * u.abs() * (wall - total) * 4.0 * v / d;
                }
            }
        }
        for ((cell, out), flow) in [(0, -1.0), (n - 1, 1.0)].into_iter().zip(flows) {
            next.q[cell][0] += dt * flow.mass;
            next.q[cell][1] -= dt * out * flow.force;
            next.q[cell][2] += dt * flow.enthalpy;
            if flow.mass != 0.0 {
                // the energy of this gas in the relation of the cell, in place of its own
                let y: Vec<f64> = flow.species.iter().map(|s| s / flow.mass).collect();
                let gas = self.gas.at(&y);
                let near = Frozen::at(&gas, flow.temperature);
                let made = -dt * flow.mass * near.above(&frozen[cell], gas.r() * flow.temperature);
                next.q[cell][2] += made;
                next.made += made;
            }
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
        temperature: m(a.temperature, b.temperature),
    }
}

//! A car on a speed trace with a given engine map: fuel and emissions per kilometre (F-1529, ADR 1634).
//!
//! Calculated, with a warm engine: **the cold start is not covered**, and it decides the emissions of a real test. The gears
//! follow a plain rule and not the procedure of the law. No result is a test or an approval.

use std::f64::consts::PI;
use std::fmt;

const GRAVITY: f64 = 9.80665;
/// rad/s per rpm.
const RPM: f64 = PI / 30.0;
const WLTC: &str = include_str!("../data/wltc_class_3b.csv");

/// Speeds at equal steps, joined by straight lines.
#[derive(Debug, Clone, PartialEq)]
pub struct Trace {
    step: f64,
    speeds: Vec<f64>,
}

impl Trace {
    /// `step` in s, `speeds` in m/s.
    pub fn new(step: f64, speeds: Vec<f64>) -> Result<Self, String> {
        if !(step > 0.0 && step.is_finite()) {
            return Err(format!("time step {step} must be larger than 0"));
        }
        if speeds.len() < 2 {
            return Err("a speed trace needs at least two speeds".into());
        }
        if let Some(v) = speeds.iter().find(|v| !(**v >= 0.0 && v.is_finite())) {
            return Err(format!("speed {v} must not be negative"));
        }
        Ok(Trace { step, speeds })
    }

    /// The WLTC for a class 3b vehicle, 1800 s: Regulation (EU) 2017/1151, Annex XXI, Sub-Annex 1, Tables A1/7, A1/9, A1/11
    /// and A1/12.
    pub fn wltc_class_3b() -> Self {
        let speeds = WLTC
            .lines()
            .filter(|l| !l.starts_with('#'))
            .skip(1)
            .filter_map(|l| l.split_once(',')?.1.parse::<f64>().ok())
            .map(|v| v / 3.6)
            .collect();
        Trace { step: 1.0, speeds }
    }

    /// The speeds, m/s.
    pub fn speeds(&self) -> &[f64] {
        &self.speeds
    }

    /// Duration, s.
    pub fn duration(&self) -> f64 {
        self.step * (self.speeds.len() - 1) as f64
    }

    /// Distance, m.
    pub fn distance(&self) -> f64 {
        self.speeds.windows(2).map(|w| 0.5 * (w[0] + w[1]) * self.step).sum()
    }
}

/// The car. [`Default`] is a small hatchback; its values are assumptions unless a source is named.
#[derive(Debug, Clone, PartialEq)]
pub struct Car {
    /// Mass with driver and load, kg. Default 1250.
    pub mass: f64,
    /// Mass equivalent of the turning parts over `mass`. Default 0.03 (Regulation (EU) 2017/1151, Annex XXI, Sub-Annex 4, 2.5.1).
    pub rotating_share: f64,
    /// Drag coefficient times frontal area, m^2. Default 0.62.
    pub drag_area: f64,
    /// Rolling resistance over weight. Default 0.009.
    pub rolling_resistance: f64,
    /// Air density, kg/m^3. Default 1.189 (the same Annex, 3.2.10).
    pub air_density: f64,
    /// Rolling radius of the driven wheels, m. Default 0.30.
    pub wheel_radius: f64,
    /// Engine turns per wheel turn, from first gear up. Default 13.5, 7.6, 4.9, 3.6, 2.85, 2.35.
    pub ratios: Vec<f64>,
    /// Efficiency from crank to wheels. Default 0.92.
    pub driveline_efficiency: f64,
    /// Lowest engine speed to which the gearbox shifts up, rad/s. Default 1250 rpm.
    pub shift_speed: f64,
    /// Idle speed, rad/s. Default 850 rpm.
    pub idle_speed: f64,
    /// No fuel while the car drives the engine. Default true.
    pub fuel_cut: bool,
    /// The engine is off at rest. Default false.
    pub stop_start: bool,
    /// Density of the fuel, kg/m^3. Default 750 (petrol E10 of Regulation (EU) 2017/1151, Annex IX: 743 to 756).
    pub fuel_density: f64,
}

impl Default for Car {
    fn default() -> Self {
        Car {
            mass: 1250.0,
            rotating_share: 0.03,
            drag_area: 0.62,
            rolling_resistance: 0.009,
            air_density: 1.189,
            wheel_radius: 0.30,
            ratios: vec![13.5, 7.6, 4.9, 3.6, 2.85, 2.35],
            driveline_efficiency: 0.92,
            shift_speed: 1250.0 * RPM,
            idle_speed: 850.0 * RPM,
            fuel_cut: true,
            stop_start: false,
            fuel_density: 750.0,
        }
    }
}

impl Car {
    fn check(&self) -> Result<(), String> {
        let positive = [
            ("mass", self.mass),
            ("air density", self.air_density),
            ("wheel radius", self.wheel_radius),
            ("driveline efficiency", self.driveline_efficiency),
            ("idle speed", self.idle_speed),
            ("fuel density", self.fuel_density),
        ];
        for (what, v) in positive {
            if !(v > 0.0 && v.is_finite()) {
                return Err(format!("car: {what} {v} must be larger than 0"));
            }
        }
        let not_negative = [
            ("rotating share", self.rotating_share),
            ("drag area", self.drag_area),
            ("rolling resistance", self.rolling_resistance),
        ];
        for (what, v) in not_negative {
            if !(v >= 0.0 && v.is_finite()) {
                return Err(format!("car: {what} {v} must not be negative"));
            }
        }
        if self.driveline_efficiency > 1.0 {
            return Err(format!(
                "car: driveline efficiency {} is above 1",
                self.driveline_efficiency
            ));
        }
        if !(self.shift_speed >= self.idle_speed && self.shift_speed.is_finite()) {
            return Err(format!(
                "car: shift speed {} is below the idle speed {}",
                self.shift_speed, self.idle_speed
            ));
        }
        let falling = self.ratios.windows(2).all(|w| w[1] < w[0]);
        if self.ratios.is_empty() || !falling || !self.ratios.iter().all(|r| *r > 0.0 && r.is_finite()) {
            return Err(format!(
                "car: gear ratios {:?} must be positive and fall from gear to gear",
                self.ratios
            ));
        }
        Ok(())
    }

    /// Rolling resistance and drag at the speed `v`, m/s, in N.
    pub fn road_load(&self, v: f64) -> f64 {
        let rolling = if v > 0.0 {
            self.rolling_resistance * self.mass * GRAVITY
        } else {
            0.0
        };
        rolling + 0.5 * self.air_density * self.drag_area * v * v
    }
}

/// A substance in the exhaust.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Emission {
    /// Carbon monoxide, kg.
    CarbonMonoxide,
    /// All hydrocarbons, kg.
    Hydrocarbons,
    /// Hydrocarbons without methane, kg.
    NonMethaneHydrocarbons,
    /// Nitrogen oxides, kg.
    NitrogenOxides,
    /// Particle mass, kg.
    ParticleMass,
    /// Number of particles.
    ParticleNumber,
}

impl Emission {
    /// All substances with a Euro 6 limit for petrol cars.
    pub const ALL: [Emission; 6] = [
        Emission::CarbonMonoxide,
        Emission::Hydrocarbons,
        Emission::NonMethaneHydrocarbons,
        Emission::NitrogenOxides,
        Emission::ParticleMass,
        Emission::ParticleNumber,
    ];

    /// Name in words.
    pub fn name(self) -> &'static str {
        match self {
            Emission::CarbonMonoxide => "carbon monoxide",
            Emission::Hydrocarbons => "hydrocarbons",
            Emission::NonMethaneHydrocarbons => "hydrocarbons without methane",
            Emission::NitrogenOxides => "nitrogen oxides",
            Emission::ParticleMass => "particle mass",
            Emission::ParticleNumber => "particle number",
        }
    }

    /// Limit for a petrol passenger car, mg/km (particles per km for the number): Regulation (EC) No 715/2007, Annex I, Table 2
    /// (Euro 6), category M, positive ignition. The two particle limits hold for direct injection only (its footnote 2).
    pub fn euro6_limit(self) -> f64 {
        match self {
            Emission::CarbonMonoxide => 1000.0,
            Emission::Hydrocarbons => 100.0,
            Emission::NonMethaneHydrocarbons => 68.0,
            Emission::NitrogenOxides => 60.0,
            Emission::ParticleMass => 4.5,
            Emission::ParticleNumber => 6.0e11,
        }
    }

    fn is_number(self) -> bool {
        self == Emission::ParticleNumber
    }

    fn direct_injection_only(self) -> bool {
        matches!(self, Emission::ParticleMass | Emission::ParticleNumber)
    }
}

/// Where the emissions of a map hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    /// Out of the engine. Not comparable with a limit.
    BeforeCatalyst,
    /// Out of the car.
    Tailpipe,
}

/// Fuel and emissions of an engine over its speed and torque. Tables are `[speed][torque]`, straight lines between the nodes.
#[derive(Debug, Clone, PartialEq)]
pub struct EngineMap {
    /// Engine speeds, rad/s, rising.
    pub speeds: Vec<f64>,
    /// Torques at the crank, N m, rising from 0.
    pub torques: Vec<f64>,
    /// Largest torque at each speed, N m, within `torques`.
    pub full_load: Vec<f64>,
    /// Fuel flow, kg/s.
    pub fuel: Vec<Vec<f64>>,
    /// Emissions, kg/s, or particles per s.
    pub emissions: Vec<(Emission, Vec<Vec<f64>>)>,
    /// Where `emissions` hold.
    pub place: Place,
}

/// Place of `x` between the nodes: lower node and share of the next one. `None` outside.
fn between(nodes: &[f64], x: f64) -> Option<(usize, f64)> {
    let last = nodes.len() - 1;
    if !(x >= nodes[0] && x <= nodes[last]) {
        return None;
    }
    let i = nodes.partition_point(|n| *n <= x).clamp(1, last) - 1;
    Some((i, (x - nodes[i]) / (nodes[i + 1] - nodes[i])))
}

impl EngineMap {
    fn check(&self) -> Result<(), String> {
        let rising = |v: &[f64]| v.len() >= 2 && v.windows(2).all(|w| w[1] > w[0]) && v.iter().all(|x| x.is_finite());
        if !rising(&self.speeds) || self.speeds[0] < 0.0 {
            return Err("map: the speeds must rise and have at least two nodes".into());
        }
        if !rising(&self.torques) || self.torques[0] != 0.0 {
            return Err("map: the torques must rise from 0 and have at least two nodes".into());
        }
        let top = self.torques[self.torques.len() - 1];
        if self.full_load.len() != self.speeds.len() || !self.full_load.iter().all(|t| *t > 0.0 && *t <= top) {
            return Err(format!("map: the full load needs a torque up to {top} at each speed"));
        }
        let tables = self.emissions.iter().map(|(e, t)| (e.name(), t));
        for (name, table) in std::iter::once(("fuel", &self.fuel)).chain(tables) {
            let shape = table.len() == self.speeds.len() && table.iter().all(|r| r.len() == self.torques.len());
            if !shape || !table.iter().flatten().all(|v| *v >= 0.0 && v.is_finite()) {
                return Err(format!("map: {name} needs a value of at least 0 at each node"));
            }
        }
        for (i, (e, _)) in self.emissions.iter().enumerate() {
            if self.emissions[..i].iter().any(|(o, _)| o == e) {
                return Err(format!("map: {} appears twice", e.name()));
            }
        }
        Ok(())
    }

    /// Value of one of the map's tables at `speed`, rad/s, and `torque`, N m; `None` outside the nodes.
    pub fn value(&self, table: &[Vec<f64>], speed: f64, torque: f64) -> Option<f64> {
        let (i, x) = between(&self.speeds, speed)?;
        let (j, y) = between(&self.torques, torque)?;
        let line = |r: &[f64]| r[j] * (1.0 - y) + r[j + 1] * y;
        Some(line(&table[i]) * (1.0 - x) + line(&table[i + 1]) * x)
    }

    fn full_load_at(&self, speed: f64) -> Option<f64> {
        let (i, x) = between(&self.speeds, speed)?;
        Some(self.full_load[i] * (1.0 - x) + self.full_load[i + 1] * x)
    }
}

/// How the engine runs during one step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Running {
    /// Drives the car in `gear`, counted from 1.
    Driving {
        /// Gear, from 1.
        gear: usize,
        /// Engine speed, rad/s.
        speed: f64,
        /// Torque at the crank, N m.
        torque: f64,
        /// Torque that was missing at full load, N m.
        missing: f64,
    },
    /// Turned by the car at `speed`, rad/s, without torque.
    Overrun {
        /// Engine speed, rad/s.
        speed: f64,
    },
    /// At idle speed, the clutch open.
    Idle,
}

/// How `car` runs an engine with `map` at the mean speed `v`, m/s, with the force `force` at the wheels, N.
pub fn running(car: &Car, map: &EngineMap, v: f64, force: f64) -> Result<Running, String> {
    if !(v > 0.0) {
        return Ok(Running::Idle);
    }
    let engine_speed = |gear: usize| v / car.wheel_radius * car.ratios[gear - 1];
    let top = map.speeds[map.speeds.len() - 1];
    let no_gear = || format!("at {:.1} km/h no gear keeps the engine within the map", v * 3.6);
    // from the highest gear down, those that turn the engine fast enough and not too fast
    let gears = (1..=car.ratios.len())
        .rev()
        .filter(|&g| (car.shift_speed..=top).contains(&engine_speed(g)));
    if force <= 0.0 {
        return match gears.map(engine_speed).next() {
            Some(speed) => Ok(Running::Overrun { speed }),
            None if engine_speed(1) < car.shift_speed => Ok(Running::Idle),
            None => Err(no_gear()),
        };
    }
    let mut best: Option<(f64, Running)> = None;
    let first = (engine_speed(1) < car.shift_speed).then_some(1);
    for gear in gears.chain(first) {
        let speed = engine_speed(gear).max(car.idle_speed);
        let wanted = force * car.wheel_radius / (car.ratios[gear - 1] * car.driveline_efficiency);
        let full = map
            .full_load_at(speed)
            .ok_or_else(|| format!("engine speed {:.0} rpm is outside the map", speed / RPM))?;
        let torque = wanted.min(full);
        let missing = wanted - torque;
        let run = Running::Driving {
            gear,
            speed,
            torque,
            missing,
        };
        if missing <= 0.0 {
            return Ok(run);
        }
        // the gear that gives the largest share of the wanted force
        let share = torque / wanted;
        if best.map_or(true, |(s, _)| share > s) {
            best = Some((share, run));
        }
    }
    best.map(|(_, run)| run).ok_or_else(no_gear)
}

/// What a drive over a trace takes. Its text form says what it is and is not.
#[derive(Debug, Clone, PartialEq)]
pub struct Drive {
    /// Distance, m.
    pub distance: f64,
    /// Duration, s.
    pub duration: f64,
    /// Work at the crank, J, with the loss of the slipping clutch.
    pub crank_work: f64,
    /// Work at the wheels while the engine drives, J, as the trace asks for it.
    pub wheel_work: f64,
    /// Work taken up by brakes and overrun, J.
    pub braking_work: f64,
    /// Fuel, kg.
    pub fuel: f64,
    /// Fuel, l/100 km.
    pub litres_per_100_km: f64,
    /// Emissions of the substances in the map, kg, or number of particles.
    pub emissions: Vec<(Emission, f64)>,
    /// Where the emissions hold.
    pub place: Place,
    /// Time at idle or at rest, s.
    pub idle_time: f64,
    /// Time without fuel while the car turns the engine, s.
    pub cut_time: f64,
    /// Time in which the engine lacked torque, s. If not zero, the car did not follow the trace and the result is too low.
    pub short_time: f64,
    /// Largest missing torque, N m.
    pub missing_torque: f64,
}

/// Drive `car` with the engine of `map` over `trace`.
pub fn drive(car: &Car, map: &EngineMap, trace: &Trace) -> Result<Drive, String> {
    car.check()?;
    map.check()?;
    if map.full_load_at(car.idle_speed).is_none() {
        return Err(format!(
            "car: idle speed {:.0} rpm is outside the map",
            car.idle_speed / RPM
        ));
    }
    let distance = trace.distance();
    if !(distance > 0.0) {
        return Err("the trace covers no distance".into());
    }
    let mut out = Drive {
        distance,
        duration: trace.duration(),
        crank_work: 0.0,
        wheel_work: 0.0,
        braking_work: 0.0,
        fuel: 0.0,
        litres_per_100_km: 0.0,
        emissions: map.emissions.iter().map(|(e, _)| (*e, 0.0)).collect(),
        place: map.place,
        idle_time: 0.0,
        cut_time: 0.0,
        short_time: 0.0,
        missing_torque: 0.0,
    };
    let dt = trace.step;
    for w in trace.speeds.windows(2) {
        let v = 0.5 * (w[0] + w[1]);
        let force = car.road_load(v) + car.mass * (1.0 + car.rotating_share) * (w[1] - w[0]) / dt;
        let work = force * v * dt;
        if work > 0.0 {
            out.wheel_work += work;
        } else {
            out.braking_work -= work;
        }
        let (speed, torque, on) = match running(car, map, v, force)? {
            Running::Driving {
                speed, torque, missing, ..
            } => {
                out.crank_work += torque * speed * dt;
                if missing > 0.0 {
                    out.short_time += dt;
                    out.missing_torque = out.missing_torque.max(missing);
                }
                (speed, torque, true)
            }
            Running::Overrun { speed } => {
                if car.fuel_cut {
                    out.cut_time += dt;
                }
                (speed, 0.0, !car.fuel_cut)
            }
            Running::Idle => {
                out.idle_time += dt;
                (car.idle_speed, 0.0, v > 0.0 || !car.stop_start)
            }
        };
        if !on {
            continue;
        }
        let value = |table: &[Vec<f64>]| {
            map.value(table, speed, torque)
                .ok_or_else(|| format!("engine speed {:.0} rpm is outside the map", speed / RPM))
        };
        out.fuel += value(&map.fuel)? * dt;
        for ((_, sum), (_, table)) in out.emissions.iter_mut().zip(&map.emissions) {
            *sum += value(table)? * dt;
        }
    }
    // m^3 per m to litres per 100 km
    out.litres_per_100_km = out.fuel / car.fuel_density / distance * 1e8;
    Ok(out)
}

impl Drive {
    /// Fuel, g/km.
    pub fn fuel_g_per_km(&self) -> f64 {
        self.fuel / self.distance * 1e6
    }

    /// An emission in g/km, or particles per km; `None` if the map has none.
    pub fn emission_per_km(&self, emission: Emission) -> Option<f64> {
        let (_, sum) = self.emissions.iter().find(|(e, _)| *e == emission)?;
        let per_km = sum / self.distance * 1e3;
        Some(if emission.is_number() { per_km } else { per_km * 1e3 })
    }

    /// Share of the Euro 6 limit that is left, negative above it. `None` without a value or for a map before the catalyst.
    pub fn euro6_margin(&self, emission: Emission) -> Option<f64> {
        if self.place == Place::BeforeCatalyst {
            return None;
        }
        Some(1.0 - self.in_limit_unit(emission)? / emission.euro6_limit())
    }

    /// mg/km, or particles per km.
    fn in_limit_unit(&self, emission: Emission) -> Option<f64> {
        let v = self.emission_per_km(emission)?;
        Some(if emission.is_number() { v } else { v * 1e3 })
    }
}

impl fmt::Display for Drive {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(
            f,
            "Calculated for an assumed car on a speed trace of {:.2} km in {:.0} s; not a test and not an approval.",
            self.distance / 1e3,
            self.duration
        )?;
        writeln!(f, "Warm engine: the cold start is not covered.")?;
        if self.short_time > 0.0 {
            writeln!(
                f,
                "The engine lacked up to {:.0} Nm during {:.0} s: the car did not follow the trace, and the values are too low.",
                self.missing_torque, self.short_time
            )?;
        }
        writeln!(
            f,
            "fuel: {:.1} g/km, {:.2} l/100 km; work at the crank {:.2} kWh",
            self.fuel_g_per_km(),
            self.litres_per_100_km,
            self.crank_work / 3.6e6
        )?;
        for e in Emission::ALL {
            let Some(v) = self.in_limit_unit(e) else {
                writeln!(f, "{}: not calculated", e.name())?;
                continue;
            };
            let number = |v: f64| {
                if e.is_number() {
                    format!("{v:.1e}")
                } else {
                    format!("{v:.1}")
                }
            };
            let unit = if e.is_number() { "per km" } else { "mg/km" };
            let Some(margin) = self.euro6_margin(e) else {
                writeln!(
                    f,
                    "{}: {} {unit} before the catalyst, not comparable with a limit",
                    e.name(),
                    number(v)
                )?;
                continue;
            };
            let side = if margin >= 0.0 { "below" } else { "above" };
            let only = if e.direct_injection_only() {
                "; the limit holds for direct injection only"
            } else {
                ""
            };
            writeln!(
                f,
                "{}: {} of {} {unit}, calculated {side} the Euro 6 limit (margin {:.0} %{only})",
                e.name(),
                number(v),
                number(e.euro6_limit()),
                margin * 100.0
            )?;
        }
        Ok(())
    }
}

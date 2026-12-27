//! Pipes joined at nodes (F-1512, ADR 1629, part 2): surroundings, walls, plenums, junctions without volume, a throttle between
//! two pipes, and ends that the caller works out, for the valves of a cylinder.
//!
//! All pipes and plenums go through the same two stages, and what leaves one part enters another to rounding. ADR 1629
//! derives the nodes (D5, D7 and amendment 2). A junction has one static pressure (Rienstra and Hirschberg, "An Introduction to
//! Acoustics", Eqs. 4.55 and 4.56) and no loss of its own.
//!
//! Every node mixes and passes on the exact enthalpy and composition of the gases (ADR 1641, D3). With the constant
//! [`crate::pipe1d::PipeGas`] fresh air and burnt gas have one gamma, and exhaust waves run about 3 to 4 percent too fast.

use crate::pipe1d::{
    bracketed_to, end_flow_of, fractions, given_inflow, invalid, mean, nozzle_gas, positive, Content, End, EndFlow,
    GasState, IntoMixture, Pipe, Supply, Totals, Volume, Wave,
};
use rcfd_core::error::{Error, Result};
use rcfd_core::gas::{Gas, Mixture};

/// What pipes meet at.
#[derive(Debug, Clone, PartialEq)]
pub enum Node {
    /// A wall at every end that comes here.
    Closed,
    /// Gas at rest that nothing changes.
    Surroundings(Volume),
    /// A volume that fills and empties, well mixed and without heat loss.
    Plenum {
        /// Its volume, m3.
        volume: f64,
        /// The gas it starts with.
        start: Volume,
    },
    /// A joint of two or more pipes without a volume.
    Junction,
    /// An opening between two pipes of this effective area, m2; at most the smaller of the two sections.
    Throttle {
        /// Geometric area times discharge coefficient.
        area: f64,
    },
    /// One end of a pipe that the caller works out at each stage.
    Caller,
}

/// One end of a pipe at a node.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Link {
    /// Index of the node.
    pub node: usize,
    /// Effective open area, m2, to surroundings or a plenum; the section of the pipe or more is no restriction.
    pub opening: f64,
}

impl Link {
    /// The whole section.
    pub fn open(node: usize) -> Self {
        Self {
            node,
            opening: f64::INFINITY,
        }
    }
}

/// An end the caller works out: where it is and the gas there.
#[derive(Debug, Clone, PartialEq)]
pub struct CallerEnd {
    /// Index of the node.
    pub node: usize,
    /// Section of the pipe at the end, m2.
    pub area: f64,
    /// The gas at the end, with its velocity positive **out of the pipe**, as [`crate::pipe1d::end_flow`] takes it.
    pub inside: GasState,
}

/// The content of a plenum: mass, energy, species masses.
#[derive(Debug, Clone, PartialEq)]
struct Store {
    mass: f64,
    energy: f64,
    species: Vec<f64>,
}

/// Pipes and the nodes that join them.
#[derive(Debug, Clone)]
pub struct Network {
    gas: Mixture,
    species: usize,
    nodes: Vec<Node>,
    pipes: Vec<Pipe>,
    links: Vec<[Link; 2]>,
    /// For each node the ends that come to it, as (pipe, 0 for its start or 1 for its end).
    ends: Vec<Vec<(usize, usize)>>,
    /// For each node its content, empty where it is no plenum.
    stores: Vec<Option<Store>>,
}

impl Network {
    /// Join `pipes`, each with the links of its start and its end, at `nodes`.
    pub fn new(nodes: Vec<Node>, pipes: Vec<(Pipe, [Link; 2])>) -> Result<Self> {
        let Some((first, _)) = pipes.first() else {
            return Err(invalid("network.pipes", "needs at least one pipe"));
        };
        let (gas, species) = (first.gas().clone(), first.species());
        let mut ends = vec![vec![]; nodes.len()];
        for (i, (pipe, links)) in pipes.iter().enumerate() {
            if *pipe.gas() != gas || pipe.species() != species {
                return Err(invalid(
                    &format!("network.pipes[{i}]"),
                    "all pipes need the same gas and the same number of species",
                ));
            }
            for (side, link) in links.iter().enumerate() {
                let path = format!("network.pipes[{i}].{}", ["start", "end"][side]);
                let Some(node) = nodes.get(link.node) else {
                    return Err(invalid(&path, format!("there is no node {}", link.node)));
                };
                check_opening(&path, link.opening)?;
                if link.opening.is_finite() && !matches!(node, Node::Surroundings(_) | Node::Plenum { .. }) {
                    return Err(invalid(&path, "only surroundings and a plenum take an opening"));
                }
                ends[link.node].push((i, side));
            }
        }
        let mut stores = vec![None; nodes.len()];
        for (i, node) in nodes.iter().enumerate() {
            let path = format!("network.nodes[{i}]");
            let count = ends[i].len();
            let (fits, needs) = match node {
                Node::Closed | Node::Surroundings(_) | Node::Plenum { .. } => (count >= 1, "at least one pipe end"),
                Node::Junction => (count >= 2, "at least two pipe ends"),
                Node::Throttle { .. } => (count == 2, "two pipe ends"),
                Node::Caller => (count == 1, "one pipe end"),
            };
            if !fits {
                return Err(invalid(&path, format!("needs {needs}, got {count}")));
            }
            match node {
                Node::Surroundings(v) => check_volume(&path, v, species)?,
                Node::Throttle { area } => check_opening(&path, *area)?,
                Node::Plenum { volume, start } => {
                    positive(&format!("{path}.volume"), *volume)?;
                    check_volume(&path, start, species)?;
                    let own = gas.at(&start.y);
                    let mass = start.p * volume / (own.r() * start.t);
                    stores[i] = Some(Store {
                        mass,
                        energy: mass * own.energy(start.t),
                        species: start.y.iter().map(|y| mass * y).collect(),
                    });
                }
                Node::Closed | Node::Junction | Node::Caller => {}
            }
        }
        let (pipes, links) = pipes.into_iter().unzip();
        Ok(Self {
            gas,
            species,
            nodes,
            pipes,
            links,
            ends,
            stores,
        })
    }

    /// The pipes, in the order given.
    pub fn pipes(&self) -> &[Pipe] {
        &self.pipes
    }

    /// The gas in a plenum; none for another node.
    pub fn plenum(&self, node: usize) -> Option<Volume> {
        let (Some(Node::Plenum { volume, .. }), Some(Some(s))) = (self.nodes.get(node), self.stores.get(node)) else {
            return None;
        };
        let y: Vec<f64> = s.species.iter().map(|m| m / s.mass).collect();
        let gas = self.gas.at(&y);
        let t = gas.temperature_of_energy(s.energy / s.mass);
        Some(Volume {
            p: s.mass * gas.r() * t / volume,
            t,
            y,
        })
    }

    /// Open or close a throttle, from the next step on.
    pub fn set_throttle(&mut self, node: usize, open: f64) -> Result<()> {
        check_opening("network.throttle", open)?;
        match self.nodes.get_mut(node) {
            Some(Node::Throttle { area }) => {
                *area = open;
                Ok(())
            }
            _ => Err(invalid("network.throttle", format!("node {node} is no throttle"))),
        }
    }

    /// Change the opening of a pipe end (`side` 0 is its start, 1 its end) to surroundings or a plenum.
    pub fn set_opening(&mut self, pipe: usize, side: usize, open: f64) -> Result<()> {
        check_opening("network.opening", open)?;
        let link = self.links.get_mut(pipe).and_then(|l| l.get_mut(side));
        match link {
            Some(l) if matches!(self.nodes[l.node], Node::Surroundings(_) | Node::Plenum { .. }) => {
                l.opening = open;
                Ok(())
            }
            _ => Err(invalid(
                "network.opening",
                format!("side {side} of pipe {pipe} has no opening"),
            )),
        }
    }

    /// Mass, energy and species in all pipes and plenums.
    pub fn totals(&self) -> Totals {
        let mut sum = Totals {
            mass: 0.0,
            energy: 0.0,
            species: vec![0.0; self.species],
        };
        let mut add = |mass: f64, energy: f64, species: &[f64]| {
            sum.mass += mass;
            sum.energy += energy;
            for (a, b) in sum.species.iter_mut().zip(species) {
                *a += b;
            }
        };
        for pipe in &self.pipes {
            let t = pipe.totals();
            add(t.mass, t.energy, &t.species);
        }
        for s in self.stores.iter().flatten() {
            add(s.mass, s.energy, &s.species);
        }
        sum
    }

    /// Energy that the scheme has put into all pipes since their beginning, J ([`Pipe::energy_made`]). Plenums make none.
    pub fn energy_made(&self) -> f64 {
        self.pipes.iter().map(Pipe::energy_made).sum()
    }

    /// The largest time step at the Courant number `cfl` (at most 1). `hottest` is the highest temperature behind the ends of
    /// the caller, 0 without such ends.
    pub fn max_dt(&self, cfl: f64, hottest: f64) -> f64 {
        let sound = |v: &Volume| self.gas.at(&v.y).sound_speed(v.t);
        // the caller names no composition: the fastest of the gases
        let caller = self.gas.parts().iter().map(|g| g.sound_speed(hottest));
        let caller = caller.fold(0.0, f64::max);
        let edge = |(pipe, side): (usize, usize)| self.pipes[pipe].end_sound_speed(side);
        let mut dt = f64::INFINITY;
        let mut beside = vec![0.0f64; self.nodes.len()];
        for (i, node) in self.nodes.iter().enumerate() {
            beside[i] = match node {
                Node::Closed => 0.0,
                Node::Surroundings(v) => sound(v),
                Node::Caller => caller,
                Node::Junction | Node::Throttle { .. } => self.ends[i].iter().map(|e| edge(*e)).fold(0.0, f64::max),
                Node::Plenum { volume, .. } => {
                    let c = self.plenum(i).map_or(0.0, |v| sound(&v));
                    // a small plenum changes as fast as a cell of the pipes at it
                    let open: f64 = self.ends[i]
                        .iter()
                        .map(|&(pipe, side)| {
                            self.links[pipe][side].opening.min(self.pipes[pipe].end_areas()[side])
                                * c.max(edge((pipe, side)))
                        })
                        .sum();
                    if open > 0.0 {
                        dt = dt.min(cfl * volume / open);
                    }
                    c
                }
            };
        }
        for (pipe, links) in self.pipes.iter().zip(&self.links) {
            let speeds = links.map(|l| if l.opening > 0.0 { beside[l.node] } else { 0.0 });
            dt = dt.min(pipe.max_dt_beside(cfl, speeds));
        }
        dt
    }

    /// Advance by `dt`. Returns for each pipe the flows at its start and its end, positive into the pipe, averaged over the
    /// step. After an error the network keeps the state it had. A network with ends of the caller needs [`Self::step_with`].
    pub fn step(&mut self, dt: f64) -> Result<Vec<[EndFlow; 2]>> {
        self.step_with(dt, |_, _| vec![])
    }

    /// As [`Self::step`], with the ends of the [`Node::Caller`] nodes asked for at each of the two stages: `ends` gets the number
    /// of the stage, 0 at the beginning of the step or 1 at its end, and these ends in the order of their nodes, and gives
    /// one [`End`] for each.
    pub fn step_with(
        &mut self,
        dt: f64,
        mut ends: impl FnMut(usize, &[CallerEnd]) -> Vec<End>,
    ) -> Result<Vec<[EndFlow; 2]>> {
        positive("dt", dt)?;
        let old: Vec<Content> = self.pipes.iter().map(|p| p.content().clone()).collect();
        let old_stores = self.stores.clone();
        let result = self.two_stages(dt, &mut ends, &old, &old_stores);
        if result.is_err() {
            self.stores = old_stores;
            for (pipe, old) in self.pipes.iter_mut().zip(old) {
                pipe.restore(old)?;
            }
        }
        result
    }

    fn two_stages(
        &mut self,
        dt: f64,
        ends: &mut impl FnMut(usize, &[CallerEnd]) -> Vec<End>,
        old: &[Content],
        old_stores: &[Option<Store>],
    ) -> Result<Vec<[EndFlow; 2]>> {
        let mut next = old.to_vec();
        let first = self.stage(dt, |at| ends(0, at), &mut next)?;
        for (pipe, next) in self.pipes.iter_mut().zip(&next) {
            pipe.read(next)?;
        }
        self.check_stores()?;
        let second = self.stage(dt, |at| ends(1, at), &mut next)?;
        for ((pipe, next), old) in self.pipes.iter_mut().zip(next).zip(old) {
            pipe.finish(next, old)?;
        }
        for (new, old) in self.stores.iter_mut().flatten().zip(old_stores.iter().flatten()) {
            new.mass = 0.5 * (new.mass + old.mass);
            new.energy = 0.5 * (new.energy + old.energy);
            for (a, b) in new.species.iter_mut().zip(&old.species) {
                *a = 0.5 * (*a + b);
            }
        }
        self.check_stores()?;
        let both = first.into_iter().zip(second);
        Ok(both.map(|([a0, a1], [b0, b1])| [mean(a0, b0), mean(a1, b1)]).collect())
    }

    /// Add `dt` times the rates of the present state to the contents `next` of the pipes and to the plenums.
    fn stage(
        &mut self,
        dt: f64,
        ends: impl FnOnce(&[CallerEnd]) -> Vec<End>,
        next: &mut [Content],
    ) -> Result<Vec<[EndFlow; 2]>> {
        let flows = self.flows(ends)?;
        for ((pipe, flows), next) in self.pipes.iter().zip(&flows).zip(next) {
            pipe.add_rate(dt, flows, next);
        }
        for (store, ends) in self.stores.iter_mut().zip(&self.ends) {
            let Some(store) = store else { continue };
            for &(pipe, side) in ends {
                let flow = &flows[pipe][side];
                store.mass -= dt * flow.mass;
                store.energy -= dt * flow.enthalpy;
                for (a, b) in store.species.iter_mut().zip(&flow.species) {
                    *a -= dt * b;
                }
            }
        }
        Ok(flows)
    }

    fn check_stores(&self) -> Result<()> {
        for (i, s) in self.stores.iter().enumerate() {
            if let Some(s) = s {
                let t = self.plenum(i).map_or(f64::NAN, |v| v.t);
                if !(s.mass.is_finite() && t.is_finite() && s.mass > 0.0 && t > 0.0) {
                    return Err(Error::Numerical(format!(
                        "network: plenum {i} holds {} kg and {} J; the time step may be too large",
                        s.mass, s.energy
                    )));
                }
            }
        }
        Ok(())
    }

    /// The flows at all pipe ends in the present state.
    fn flows(&self, ends: impl FnOnce(&[CallerEnd]) -> Vec<End>) -> Result<Vec<[EndFlow; 2]>> {
        let inside: Vec<[GasState; 2]> = self.pipes.iter().map(Pipe::inside).collect();
        let area = |(pipe, side): (usize, usize)| self.pipes[pipe].end_areas()[side];
        let asked: Vec<CallerEnd> = self
            .nodes
            .iter()
            .enumerate()
            .filter(|(_, n)| matches!(n, Node::Caller))
            .map(|(node, _)| {
                let at = self.ends[node][0];
                CallerEnd {
                    node,
                    area: area(at),
                    inside: inside[at.0][at.1].clone(),
                }
            })
            .collect();
        let given = ends(&asked);
        if given.len() != asked.len() {
            return Err(invalid(
                "network.ends",
                format!(
                    "{} ends of the caller need as many answers, got {}",
                    asked.len(),
                    given.len()
                ),
            ));
        }
        let mut given = given.into_iter();
        let mut flows: Vec<[Option<EndFlow>; 2]> = vec![[None, None]; self.pipes.len()];
        for (i, node) in self.nodes.iter().enumerate() {
            let at = &self.ends[i];
            let mut put = |k: usize, flow: EndFlow| flows[at[k].0][at[k].1] = Some(flow);
            let gas_at = |k: usize| &inside[at[k].0][at[k].1];
            let volume = match node {
                Node::Surroundings(v) => Some(v.clone()),
                _ => self.plenum(i),
            };
            match node {
                Node::Closed => {
                    for k in 0..at.len() {
                        put(k, end_flow_of(&self.gas, gas_at(k), area(at[k]), &End::Closed)?);
                    }
                }
                Node::Surroundings(_) | Node::Plenum { .. } => {
                    let Some(outside) = volume else { continue };
                    let mut end = End::open(outside);
                    for k in 0..at.len() {
                        if let End::Opening { area, .. } = &mut end {
                            *area = self.links[at[k].0][at[k].1].opening;
                        }
                        put(k, end_flow_of(&self.gas, gas_at(k), area(at[k]), &end)?);
                    }
                }
                Node::Caller => {
                    let Some(end) = given.next() else { continue };
                    end.check(&self.gas, self.species)?;
                    put(0, end_flow_of(&self.gas, gas_at(0), area(at[0]), &end)?);
                }
                Node::Junction => {
                    let ends: Vec<_> = (0..at.len()).map(|k| (gas_at(k), area(at[k]))).collect();
                    for (k, flow) in junction_flows_of(&self.gas, &ends)?.into_iter().enumerate() {
                        put(k, flow);
                    }
                }
                Node::Throttle { area: open } => {
                    let ends = [0, 1].map(|k| (gas_at(k), area(at[k])));
                    let [a, b] = throttle_flows_of(&self.gas, ends, *open)?;
                    put(0, a);
                    put(1, b);
                }
            }
        }
        flows
            .into_iter()
            .map(|[a, b]| match (a, b) {
                (Some(a), Some(b)) => Ok([a, b]),
                _ => Err(Error::Other("network: a pipe end without a flow".into())),
            })
            .collect()
    }
}

fn check_opening(path: &str, open: f64) -> Result<()> {
    if open.is_nan() || open < 0.0 {
        return Err(invalid(path, format!("an opening is zero or positive, got {open}")));
    }
    Ok(())
}

fn check_volume(path: &str, v: &Volume, species: usize) -> Result<()> {
    positive(&format!("{path}.p"), v.p)?;
    positive(&format!("{path}.t"), v.t)?;
    fractions(&format!("{path}.y"), &v.y, species)
}

/// Walls at all these ends.
fn walls<'a>(gas: &Mixture, ends: impl IntoIterator<Item = &'a (&'a GasState, f64)>) -> Result<Vec<EndFlow>> {
    ends.into_iter()
        .map(|(inside, area)| end_flow_of(gas, inside, *area, &End::Closed))
        .collect()
}

/// The flows at pipe ends that meet without a volume at one static pressure (ADR 1629, amendment 2). Each end is the gas there,
/// its velocity positive out of the pipe, and the section.
pub fn junction_flows(gas: impl IntoMixture, ends: &[(&GasState, f64)]) -> Result<Vec<EndFlow>> {
    junction_flows_of(&gas.into_mixture()?, ends)
}

fn junction_flows_of(gas: &Mixture, ends: &[(&GasState, f64)]) -> Result<Vec<EndFlow>> {
    let own: Vec<Gas> = ends.iter().map(|(inside, _)| gas.at(&inside.y)).collect();
    let waves: Vec<Wave> = ends.iter().zip(&own).map(|(e, own)| Wave::new(own, e.0)).collect();
    let closed: Vec<(f64, f64)> = waves.iter().map(|w| w.behind(0.0)).collect();
    let mut low = 0;
    let mut high = 0;
    for (k, c) in closed.iter().enumerate() {
        if c.0 < closed[low].0 {
            low = k;
        }
        if c.0 > closed[high].0 {
            high = k;
        }
    }
    let (lo, hi) = (closed[low].0, closed[high].0);
    if lo == hi {
        return walls(gas, ends);
    }
    // Pressure, density and velocity of the gas a pipe gives, and its mass flow.
    let gives = |k: usize, p: f64| {
        let u1 = waves[k].unrestricted(p);
        let (p1, rho1) = waves[k].behind(u1);
        (p1, rho1, u1, rho1 * u1 * ends[k].1)
    };
    let enthalpy =
        |k: usize, p1: f64, rho1: f64, u1: f64| own[k].enthalpy(waves[k].temperature(p1, rho1)) + 0.5 * u1 * u1;
    // The mass given and the mixture of it; the gas about to be given where there is none yet.
    let given = |p: f64| {
        let (mut mass, mut heat, mut y) = (0.0, 0.0, vec![0.0; ends[0].0.y.len()]);
        for k in (0..ends.len()).filter(|k| closed[*k].0 > p) {
            let (p1, rho1, u1, m) = gives(k, p);
            mass += m;
            heat += m * enthalpy(k, p1, rho1, u1);
            for (a, b) in y.iter_mut().zip(&ends[k].0.y) {
                *a += m * b;
            }
        }
        let (mass, gas, h) = if mass > 0.0 {
            y.iter_mut().for_each(|y| *y /= mass);
            (mass, gas.at(&y), heat / mass)
        } else {
            (0.0, own[high], enthalpy(high, closed[high].0, closed[high].1, 0.0))
        };
        (mass, Supply::new(gas, h, gas.temperature(h)))
    };
    // Density and speed of the gas a pipe takes.
    let takes = |k: usize, p: f64, supply: &Supply| {
        let w = (waves[k].change(p) - waves[k].u).max(0.0).min(supply.sonic);
        (p / (supply.nozzle.r * supply.below(w)), w)
    };
    let excess = |p: f64| {
        let (mass, supply) = given(p);
        let taken: f64 = (0..ends.len())
            .filter(|k| closed[*k].0 <= p)
            .map(|k| {
                let (rho1, w) = takes(k, p, &supply);
                rho1 * w * ends[k].1
            })
            .sum();
        taken - mass
    };
    // the pressure cannot be told apart below its own rounding
    let tol = (1e-15 * (hi - lo)).max(4.0 * f64::EPSILON * hi);
    let p = bracketed_to(tol, excess, lo, excess(lo), hi, excess(hi));
    let (_, supply) = given(p);
    let species = ends[0].0.y.len();
    let mut flows = walls(gas, ends)?;
    let (mut mass, mut heat, mut parts) = (0.0, 0.0, vec![0.0; species]);
    let mut taken = 0.0;
    for (k, flow) in flows.iter_mut().enumerate() {
        let area = ends[k].1;
        if closed[k].0 > p {
            let (p1, rho1, u1, m) = gives(k, p);
            flow.mass = -m;
            flow.enthalpy = -m * enthalpy(k, p1, rho1, u1);
            flow.species = ends[k].0.y.iter().map(|y| -m * y).collect();
            flow.force = (p1 + rho1 * u1 * u1) * area;
            flow.pressure = p1;
            flow.temperature = waves[k].temperature(p1, rho1);
            mass -= flow.mass;
            heat -= flow.enthalpy;
            for (a, b) in parts.iter_mut().zip(&flow.species) {
                *a -= b;
            }
        } else {
            let (rho1, w) = takes(k, p, &supply);
            flow.mass = rho1 * w * area;
            flow.force = (p + rho1 * w * w) * area;
            flow.pressure = p;
            flow.temperature = supply.temperature(w);
            taken += flow.mass;
        }
    }
    if !(mass > 0.0 && taken > 0.0) {
        return walls(gas, ends);
    }
    // What was given is shared in proportion, so that nothing is lost.
    for (flow, _) in flows.iter_mut().zip(&closed).filter(|(_, c)| c.0 <= p) {
        let share = flow.mass / taken;
        flow.mass = share * mass;
        flow.enthalpy = share * heat;
        flow.species = parts.iter().map(|m| share * m).collect();
    }
    Ok(flows)
}

/// The flows at two pipe ends with an opening of the effective area `open` between them (ADR 1629, amendment 2).
pub fn throttle_flows(gas: impl IntoMixture, ends: [(&GasState, f64); 2], open: f64) -> Result<[EndFlow; 2]> {
    throttle_flows_of(&gas.into_mixture()?, ends, open)
}

fn throttle_flows_of(gas: &Mixture, ends: [(&GasState, f64); 2], open: f64) -> Result<[EndFlow; 2]> {
    let own = ends.map(|(inside, _)| gas.at(&inside.y));
    let waves = [0, 1].map(|k| Wave::new(&own[k], ends[k].0));
    let closed = [waves[0].behind(0.0).0, waves[1].behind(0.0).0];
    let open = open.min(ends[0].1).min(ends[1].1);
    let wall = |k: usize| end_flow_of(gas, ends[k].0, ends[k].1, &End::Closed);
    if open <= 0.0 || closed[0] == closed[1] {
        return Ok([wall(0)?, wall(1)?]);
    }
    let (from, to) = if closed[0] > closed[1] { (0, 1) } else { (1, 0) };
    let ((y, area), below) = ((&ends[from].0.y, ends[from].1), ends[to].1);
    let nozzle = nozzle_gas(&own[from], ends[from].0.t);
    // state 1 before the opening at the velocity u1: pressure, density, mass flow, total enthalpy
    let before = |u1: f64| {
        let (p1, rho1) = waves[from].behind(u1);
        let h = own[from].enthalpy(waves[from].temperature(p1, rho1)) + 0.5 * u1 * u1;
        (p1, rho1, rho1 * u1 * area, h)
    };
    // gas that enters a pipe is never refused, whatever its flow
    let behind = |m: f64, h: f64| {
        if m > 0.0 {
            let supply = Supply::new(own[from], h, own[from].temperature(h));
            given_inflow(&supply, &waves[to], m / below).0
        } else {
            closed[to]
        }
    };
    let balance = |u1: f64| {
        let (p1, rho1, m, h) = before(u1);
        let (p0, t0) = waves[from].total(p1, rho1, u1);
        m * m - (open * nozzle.nozzle_flux(p0, t0, behind(m, h))).powi(2)
    };
    let fastest = waves[from].fastest(0.0);
    let at_fastest = balance(fastest);
    let u1 = if at_fastest <= 0.0 {
        fastest
    } else {
        bracketed_to(1e-15 * fastest, balance, 0.0, balance(0.0), fastest, at_fastest)
    };
    let (p1, rho1, m, h) = before(u1);
    if m <= 0.0 {
        return Ok([wall(0)?, wall(1)?]);
    }
    let into = End::Flow {
        mass: m,
        enthalpy: m * h,
        species: y.iter().map(|y| m * y).collect(),
    };
    let taken = end_flow_of(gas, ends[to].0, below, &into)?;
    let gave = EndFlow {
        mass: -taken.mass,
        enthalpy: -taken.enthalpy,
        species: taken.species.iter().map(|s| -s).collect(),
        force: (p1 + rho1 * u1 * u1) * area,
        pressure: p1,
        temperature: waves[from].temperature(p1, rho1),
    };
    Ok(if from == 0 { [gave, taken] } else { [taken, gave] })
}

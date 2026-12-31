//! F-1503 (ADR 1646, amendment 6): a heated plate and a heated channel with k-omega SST in the variable-density solver. Rows A2
//! (friction and velocity against the incompressible solver), C1 to C3 (heat transfer of the plate), C4 and C5 (heat transfer
//! and friction of the channel). Limits as registered; every test prints its numbers before its assertion, also when a run has
//! not settled.
//!
//! Units: speed, density and temperature of the oncoming gas are 1. Equation numbers S4 are those of Lienhard and Lienhard, A
//! Heat Transfer Textbook, 6th edition, version 6.00 (<https://ahtt.mit.edu>); S5 is Reynolds, Kays and Kline, NASA Memorandum
//! 12-1-58W, Eq. 9.

use rcfd_fv::bc::FixedValue;
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::simple::{Coupling, SimpleSettings, SimpleSolver};
use rcfd_fv::varden::{DensityMode, EddyClosure, IdealGas, Property, VarDensitySolver, VdSettings};
use rcfd_fv::{FvGeometry, ScalarField, Symmetry, VectorField};
use rcfd_mesh::gen::{box_2d_graded, expansion_for_end_cell, Grading};
use rcfd_mesh::layers::{first_cell_height_from_y_plus, flat_plate_u_tau};
use rcfd_turb::sst::variable_density::VarDensitySst;
use rcfd_turb::KOmegaSst;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

const PR: f64 = 0.71;
/// Sutherland's constant of air over 300 K, the temperature that is 1 here.
const SUTHERLAND: f64 = 110.4 / 300.0;

fn largest(v: &[f64]) -> f64 {
    v.iter().map(|x| x.abs()).fold(0.0, f64::max)
}

/// What one iteration leaves: the fields, and the friction and heat of the wall faces from a tenth of the length on.
type State = (Vec<Vec<f64>>, Vec<f64>);

/// Iterate until the last ten changes of every field are below 1e-9 of its largest value, at most 20000 times (the rule of ADR
/// 1646). A run that ends there without it has settled too if, in its last 1000 iterations, every wall value stayed within
/// 1e-6 of itself and every field changed by less than 1e-7 per iteration (amendment 7). Prints the changes on the way, and
/// which of the two rules held; returns whether one did.
fn settle(name: &str, mut step: impl FnMut() -> State) -> bool {
    const LAST: usize = 20_000;
    const WINDOW: usize = 1000;
    let ((mut old, _), mut quiet) = (step(), 0);
    let (mut range, mut largest_change): (Vec<[f64; 2]>, f64) = (Vec::new(), 0.0);
    for it in 2..=LAST {
        let (new, wall) = step();
        let change: Vec<f64> = new
            .iter()
            .zip(&old)
            .map(|(a, b)| a.iter().zip(b).map(|(x, y)| (x - y).abs()).fold(0.0, f64::max) / largest(a))
            .collect();
        if it % 1000 == 0 {
            println!("{name}: iteration {it}, changes {change:?}");
        }
        if new.iter().flatten().chain(&wall).any(|x| !x.is_finite()) {
            println!("{name}: not finite at iteration {it}");
            return false;
        }
        quiet = if change.iter().all(|c| *c < 1e-9) { quiet + 1 } else { 0 };
        if quiet == 10 {
            println!("{name}: settled after {it} iterations (first rule)");
            return true;
        }
        if it > LAST - WINDOW {
            if range.is_empty() {
                range = wall.iter().map(|v| [*v; 2]).collect();
            }
            for (r, v) in range.iter_mut().zip(&wall) {
                *r = [r[0].min(*v), r[1].max(*v)];
            }
            largest_change = change.iter().fold(largest_change, |a, c| a.max(*c));
        }
        old = new;
    }
    let apart = range.iter().map(|[a, b]| (b - a) / a.abs().max(b.abs()));
    let apart = apart.fold(0.0, f64::max);
    let held = !range.is_empty() && apart <= 1e-6 && largest_change <= 1e-7;
    println!(
        "{name}: NOT settled by the first rule after {LAST} iterations; in the last {WINDOW} the wall values stayed within {apart:.1e} \
         (limit 1e-6), the fields changed by at most {largest_change:.1e} (limit 1e-7): {}",
        if held { "settled by the second rule" } else { "NOT settled" }
    );
    held
}

/// A flow over the wall `ymin` below a symmetry plane.
struct Setup {
    geom: Arc<FvGeometry>,
    length: f64,
    nu: f64,
    k: f64,
    omega: f64,
}

impl Setup {
    /// The plate of `flat_plate_sst.rs`: length 2, height 1, `U L/nu` = 1e7 at its end, first cell centre at `y_plus` there.
    fn plate(cells: [usize; 2], y_plus: f64, growth: f64, layers: usize) -> Setup {
        let nu = 2e-7;
        let first = first_cell_height_from_y_plus(y_plus, flat_plate_u_tau(1.0, nu, 2.0), nu);
        let wall = Grading::WallLayers {
            first,
            growth,
            layers,
            both: false,
        };
        let grading = [Grading::Expansion(8.0), wall];
        Setup::new(cells, [2.0, 1.0], grading, nu, [2.25e-7, 125.0])
    }

    /// The lower half of a channel, 50 hydraulic diameters long, inlet Reynolds number 4e4 on that diameter, which is 4.
    fn channel() -> Setup {
        let nu = 4.0 / 4e4;
        let first = first_cell_height_from_y_plus(0.5, (filonenko(4e4) / 8.0).sqrt(), nu);
        let y = Grading::Expansion(1.0 / expansion_for_end_cell(60, 1.0, first).unwrap());
        let k = 1.5 * 0.04_f64.powi(2);
        Setup::new([200, 60], [200.0, 1.0], [Grading::Uniform, y], nu, [k, k / (10.0 * nu)])
    }

    fn new(n: [usize; 2], l: [f64; 2], grading: [Grading; 2], nu: f64, [k, omega]: [f64; 2]) -> Setup {
        let mesh = box_2d_graded(n[0], n[1], l[0], l[1], grading, false, false).unwrap();
        let geom = Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap());
        let length = l[0];
        Setup {
            geom,
            length,
            nu,
            k,
            omega,
        }
    }

    fn velocity(&self) -> VectorField {
        let g = &self.geom;
        let mut u = VectorField::uniform("U", g, [1.0, 0.0, 0.0]);
        u.set_bc(g, "xmin", Box::new(FixedValue::vector([1.0, 0.0, 0.0])))
            .unwrap();
        u.set_bc(g, "ymin", Box::new(FixedValue::vector([0.0; 3]))).unwrap();
        u.set_bc(g, "ymax", Box::new(Symmetry)).unwrap();
        u
    }

    fn scalar(&self, name: &str, value: f64, fixed: &[(&str, f64)]) -> ScalarField {
        let mut f = ScalarField::uniform(name, &self.geom, value);
        for (patch, v) in fixed {
            f.set_bc(&self.geom, patch, Box::new(FixedValue::scalar(*v))).unwrap();
        }
        f
    }

    /// Wall faces with their owner cells, from the inlet on.
    fn wall(&self) -> Vec<(usize, usize)> {
        let g = &self.geom;
        let x = |c: usize| g.mesh.cell_centres()[c][0];
        let faces = g.mesh.patch("ymin").unwrap().faces();
        let mut out: Vec<(usize, usize)> = faces.map(|f| (f, g.mesh.owner()[f])).collect();
        out.sort_by(|a, b| x(a.1).total_cmp(&x(b.1)));
        out
    }

    /// The gas over a wall of temperature `t_wall`; low-Mach, or compressible with the Mach number given.
    fn gas(&self, name: &str, t_wall: f64, mach: Option<f64>, mu: Property) -> Gas {
        let r = mach.map_or(1.0, |m| 1.0 / (1.4 * m * m));
        let gas = IdealGas { r, cp: 3.5 * r };
        let k = match mu {
            Property::Constant(v) => Property::Constant(v * gas.cp / PR),
            Property::Sutherland { reference, t_ref, s } => Property::Sutherland {
                reference: reference * gas.cp / PR,
                t_ref,
                s,
            },
        };
        let mut s = VdSettings::new(gas, mu, k, Coupling::Simplec);
        s.reference_pressure = r;
        s.alpha_u = 0.8;
        // as a case file has it: averaged, the symmetry plane brakes the flow along it (amendment 7)
        s.component_diag_correction = true;
        let level = if mach.is_some() {
            r
        } else {
            s.mode = DensityMode::LowMach;
            0.0
        };
        let g = self.geom.clone();
        let p = self.scalar("p", level, &[("xmax", level)]);
        let t = self.scalar("T", 1.0, &[("xmin", 1.0), ("ymin", t_wall)]);
        let mut flow = VarDensitySolver::new(g.clone(), self.velocity(), p, t, s).unwrap();
        let mut model = VarDensitySst::with_walls(g.clone(), &["ymin"], self.k, self.omega).unwrap();
        for (q, v) in [(&mut model.k, self.k), (&mut model.omega, self.omega)] {
            q.relax = 0.6;
            q.field.set_bc(&g, "xmin", Box::new(FixedValue::scalar(v))).unwrap();
        }
        let model = Arc::new(Mutex::new(model));
        flow.closure = Some(model.clone());
        let mu_w = mu.at(t_wall);
        let (faces, laminar) = (self.wall(), vec![PR; g.mesh.n_faces()]);
        let wall = |flow: &VarDensitySolver, m: &VarDensitySst| -> Vec<WallPoint> {
            let (mu_t, heat) = (m.mu_t_faces(), m.heat_faces(&laminar));
            let y_plus: BTreeMap<usize, f64> = m.y_plus().into_iter().collect();
            let point = |&(f, c): &(usize, usize)| {
                let y = g.dn[f - g.n_internal];
                WallPoint {
                    x: g.mesh.cell_centres()[c][0],
                    shear: (mu_w + mu_t[f]) * flow.u.values[c][0] / y,
                    heat: gas.cp * (mu_w / PR + heat[f]) * (t_wall - flow.t.values[c]) / y,
                    y_plus: y_plus[&f],
                }
            };
            faces.iter().map(point).collect()
        };
        let start = self.length / 10.0;
        let settled = settle(name, || {
            flow.iterate();
            let m = model.lock().unwrap();
            let fields = vec![
                flow.u.values.iter().map(|v| v[0]).collect(),
                m.k.field.values.clone(),
                m.omega.field.values.clone(),
                flow.t.values.clone(),
            ];
            let points = wall(&flow, &m);
            let judged = points.iter().filter(|w| w.x >= start);
            (fields, judged.flat_map(|w| [w.shear, w.heat]).collect())
        });
        let wall = wall(&flow, &model.lock().unwrap());
        Gas {
            wall,
            cp: gas.cp,
            settled,
            flow,
        }
    }
}

struct WallPoint {
    x: f64,
    /// Friction and heat given to the gas, per area.
    shear: f64,
    heat: f64,
    y_plus: f64,
}

struct Gas {
    wall: Vec<WallPoint>,
    cp: f64,
    settled: bool,
    flow: VarDensitySolver,
}

/// `value(point)` at `x`, linear between the points.
fn at<P>(points: &[P], x: f64, position: impl Fn(&P) -> f64, value: impl Fn(&P) -> f64) -> f64 {
    let i = points.partition_point(|p| position(p) < x).clamp(1, points.len() - 1);
    let (a, b) = (&points[i - 1], &points[i]);
    let s = (x - position(a)) / (position(b) - position(a));
    value(a) * (1.0 - s) + value(b) * s
}

/// Speed over the wall in the column of cells nearest to `x`, from the wall up.
fn profile(g: &FvGeometry, u: &VectorField, x: f64) -> Vec<f64> {
    let centres = g.mesh.cell_centres();
    let near = centres
        .iter()
        .map(|c| c[0])
        .min_by(|a, b| (a - x).abs().total_cmp(&(b - x).abs()))
        .unwrap();
    let mut cells: Vec<usize> = (0..g.n_cells())
        .filter(|&c| (centres[c][0] - near).abs() < 1e-9)
        .collect();
    cells.sort_by(|a, b| centres[*a][1].total_cmp(&centres[*b][1]));
    cells.iter().map(|&c| u.values[c][0]).collect()
}

/// A2.
#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: two flat plates, run in release")]
fn a2_a_slightly_heated_plate_has_the_friction_of_the_incompressible_one() {
    let plate = Setup::plate([140, 110], 0.5, 1.1, 70);
    let g = plate.geom.clone();
    let mut s = SimpleSettings::new(plate.nu, Coupling::Simplec);
    s.alpha_u = 0.8;
    s.convection = ConvScheme::LinearUpwind;
    let p = plate.scalar("p", 0.0, &[("xmax", 0.0)]);
    let mut flow = SimpleSolver::new(g.clone(), plate.velocity(), p, s);
    flow.component_diag_correction = true;
    let mut model = KOmegaSst::new(g.clone(), plate.nu, &["ymin"], plate.k, plate.omega).unwrap();
    model.relax_turb = 0.6;
    for (q, v) in [(&mut model.k, plate.k), (&mut model.omega, plate.omega)] {
        q.set_bc(&g, "xmin", Box::new(FixedValue::scalar(v))).unwrap();
    }
    let faces = plate.wall();
    let friction_at = |flow: &SimpleSolver, model: &KOmegaSst| -> Vec<(f64, f64)> {
        let nut: BTreeMap<usize, f64> = model.wall_nut.iter().copied().collect();
        let at = |&(f, c): &(usize, usize)| {
            let shear = (plate.nu + nut[&f]) * flow.u.values[c][0] / g.dn[f - g.n_internal];
            (g.mesh.cell_centres()[c][0], shear)
        };
        faces.iter().map(at).collect()
    };
    let settled = settle("A2 incompressible", || {
        model.update(&flow.u, &flow.phi);
        flow.nu_face = Some(model.nu_face());
        flow.iterate();
        let fields = vec![
            flow.u.values.iter().map(|v| v[0]).collect(),
            model.k.values.clone(),
            model.omega.values.clone(),
        ];
        let wall = friction_at(&flow, &model)
            .into_iter()
            .filter(|w| w.0 >= 0.1 * plate.length);
        (fields, wall.map(|w| w.1).collect())
    });
    let gas = plate.gas("A2 gas", 1.01, Some(0.2), Property::Constant(plate.nu));

    let mut friction = 0.0_f64;
    for ((_, old), w) in friction_at(&flow, &model).into_iter().zip(&gas.wall) {
        if (0.2..=1.99).contains(&w.x) {
            friction = friction.max((w.shear / old - 1.0).abs());
        }
    }
    let (a, b) = (profile(&g, &gas.flow.u, 0.97), profile(&g, &flow.u, 0.97));
    let speed = a.iter().zip(&b).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
    let cf = 2.0 * at(&gas.wall, 0.97, |w| w.x, |w| w.shear);
    println!("A2 friction off by {friction:.2e}, speed at x = 0.97 by {speed:.2e}, limit 1e-2; cf(0.97) {cf:.6}");
    assert!(settled && gas.settled, "not settled");
    assert!(friction <= 1e-2 && speed <= 1e-2, "{friction} {speed}");
}

/// S4 Eq. 6.102.
fn white(re_x: f64) -> f64 {
    0.455 / (0.06 * re_x).ln().powi(2)
}

/// Stanton number of a plate, S4 Eq. 6.111 with 6.102, and the factor for a gas on S4 p. 327.
fn stanton(re_x: f64, t_wall: f64) -> f64 {
    let half = white(re_x) / 2.0;
    half / (1.0 + 12.7 * (PR.powf(2.0 / 3.0) - 1.0) * half.sqrt()) * t_wall.powf(-0.4)
}

/// S5 Eq. 9 with the same factor.
fn stanton_measured(re_x: f64, t_wall: f64) -> f64 {
    0.0296 * re_x.powf(-0.2) * PR.powf(-0.4) * t_wall.powf(-0.4)
}

fn air(nu: f64) -> Property {
    Property::Sutherland {
        reference: nu,
        t_ref: 1.0,
        s: SUTHERLAND,
    }
}

/// The plate at three Reynolds numbers; the largest distance of its Stanton number from S4.
fn heated_plate(name: &str, setup: &Setup, t_wall: f64) -> (f64, bool) {
    let gas = setup.gas(name, t_wall, None, air(setup.nu));
    let mut worst = 0.0_f64;
    for re_x in [1e6, 2e6, 3.5e6] {
        let value = |v: fn(&WallPoint) -> f64| at(&gas.wall, re_x * setup.nu, |w| w.x, v);
        let st = value(|w| w.heat) / (gas.cp * (t_wall - 1.0));
        let (s4, s5) = (stanton(re_x, t_wall), stanton_measured(re_x, t_wall));
        let cf = 2.0 * value(|w| w.shear);
        println!(
            "{name} Re_x {re_x:.1e}: y+ {:.2}, St {st:.4e}, over S4 {:.3}, over S5 {:.3}; cf {cf:.4e}, over S4 6.102 {:.3}",
            value(|w| w.y_plus),
            st / s4,
            st / s5,
            cf / white(re_x)
        );
        let off = (st / s4 - 1.0).abs();
        worst = if off.is_nan() { f64::INFINITY } else { worst.max(off) };
    }
    (worst, gas.settled)
}

/// C1: the wall 4 percent warmer, y+ 0.5.
#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: a flat plate, run in release")]
fn c1_heat_transfer_of_a_plate_with_a_resolved_wall() {
    let (off, settled) = heated_plate("C1", &Setup::plate([140, 110], 0.5, 1.1, 70), 1.04);
    println!("C1 worst {off:.3}, limit 0.11");
    assert!(settled, "not settled");
    assert!(off <= 0.11, "{off}");
}

/// C2.
#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: a flat plate, run in release")]
fn c2_heat_transfer_of_a_plate_with_a_wall_function() {
    let (off, settled) = heated_plate("C2", &Setup::plate([140, 60], 30.0, 1.1, 30), 1.04);
    println!("C2 worst {off:.3}, limit 0.11");
    assert!(settled, "not settled");
    assert!(off <= 0.11, "{off}");
}

/// C3, reported.
#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: two flat plates, run in release")]
fn c3_a_hot_plate_and_a_coarse_mesh() {
    let hot = heated_plate("C3 hot", &Setup::plate([140, 110], 0.5, 1.1, 70), 1.5);
    let coarse = heated_plate("C3 coarse", &Setup::plate([70, 55], 1.0, 1.21, 35), 1.04);
    println!("C3 worst: hot {hot:?}, coarse {coarse:?} (reported)");
    assert!(hot.0.is_finite() && coarse.0.is_finite());
}

/// S4 Eq. 7.42.
fn filonenko(re: f64) -> f64 {
    (1.82 * re.log10() - 1.64).powi(-2)
}

/// S4 Eq. 7.41.
fn gnielinski(re: f64) -> f64 {
    let f = filonenko(re) / 8.0;
    f * (re - 1000.0) * PR / (1.0 + 12.7 * f.sqrt() * (PR.powf(2.0 / 3.0) - 1.0))
}

/// C4 and C5.
#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: two channels, run in release")]
fn c4_c5_heat_transfer_and_friction_of_a_channel() {
    let channel = Setup::channel();
    let g = channel.geom.clone();
    let (mut worst, mut settled) = (0.0_f64, true);
    for t_wall in [1.05, 2.0] {
        let name = format!("C4 Tw/T_in {t_wall}");
        let gas = channel.gas(&name, t_wall, None, air(channel.nu));
        settled &= gas.settled;
        // mean temperature and mass flow of every column of cells
        let step = 200.0 / gas.wall.len() as f64;
        let mut bulk = vec![[0.0; 3]; gas.wall.len()];
        for c in 0..g.n_cells() {
            let x = g.mesh.cell_centres()[c][0];
            let b = &mut bulk[(x / step) as usize];
            let flow = gas.flow.rho[c] * gas.flow.u.values[c][0] * g.mesh.cell_volumes()[c];
            b[0] += flow;
            b[1] += flow * gas.flow.t.values[c];
            b[2] += g.mesh.cell_volumes()[c];
        }
        let columns: Vec<(&WallPoint, f64, f64)> = gas
            .wall
            .iter()
            .zip(&bulk)
            .map(|(w, b)| (w, b[1] / b[0], b[0] / b[2]))
            .collect();
        for diameters in [20.0, 30.0, 40.0] {
            let value = |v: &dyn Fn(&(&WallPoint, f64, f64)) -> f64| at(&columns, 4.0 * diameters, |c| c.0.x, v);
            let (t_bulk, flux) = (value(&|c| c.1), value(&|c| c.2));
            let mu = air(channel.nu).at(t_bulk);
            let re = flux * 4.0 / mu;
            let nu = value(&|c| c.0.heat) / (t_wall - t_bulk) * 4.0 * PR / (mu * gas.cp);
            let expected = gnielinski(re) * (t_bulk / t_wall).powf(0.47);
            // the density at the mean temperature is 1/T, so that rho u^2 = flux^2 T
            let f = 8.0 * value(&|c| c.0.shear) / (flux * flux * t_bulk);
            let f_expected = filonenko(re) * (t_bulk / t_wall).powf(0.23);
            println!(
                "{name} at {diameters} diameters: Re {re:.3e}, Tb {t_bulk:.4}, y+ {:.2}, Nu {nu:.2}, over S4 {:.3}; C5 f {f:.5}, over S4 {:.3} (reported)",
                value(&|c| c.0.y_plus),
                nu / expected,
                f / f_expected
            );
            let off = (nu / expected - 1.0).abs();
            worst = if off.is_nan() { f64::INFINITY } else { worst.max(off) };
        }
    }
    println!("C4 worst {worst:.3}, limit 0.20");
    assert!(settled, "not settled");
    assert!(worst <= 0.20, "{worst}");
}

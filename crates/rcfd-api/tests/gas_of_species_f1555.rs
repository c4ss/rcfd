//! ADR 1693, F-1555: a gas of several species in the variable-density solver, first pull request (closed vessels). The rows G1 to
//! G6, G8 to G12 and G19 and their limits are those of the registration and its amendments; G7 is
//! `crates/rcfd-fv/tests/varden_bits_f1555.rs`.

mod five_species;

use five_species::{five, species_of};
use rcfd_api::case::{Case, Diagnostic};
use rcfd_api::sim::Simulation;
use rcfd_core::vec3;
use rcfd_fv::bc::{FixedValue, Symmetry};
use rcfd_fv::convection::{ConvScheme, TvdLimiter};
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::simple::Coupling;
use rcfd_fv::varden::{
    GasMixture, GasSpecies, IdealGas, Property, SpeciesDiffusion, ThermoRange, TransientSettings, VarDensitySolver,
    VdSettings,
};
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_mesh::gen::box_2d;
use rcfd_mesh::surface::box_surface;
use rcfd_mesh::tetmesh::{tetrahedralize, TetOptions};
use rcfd_reactor::mech::{Mechanism, R_GAS};
use rcfd_reactor::toy;
use std::collections::BTreeMap;
use std::f64::consts::PI;
use std::path::{Path, PathBuf};
use std::sync::Arc;

const P0: f64 = 101_325.0;
const WALLS: [&str; 4] = ["xmin", "xmax", "ymin", "ymax"];

fn worst(v: impl IntoIterator<Item = f64>) -> f64 {
    v.into_iter()
        .map(f64::abs)
        .fold(0.0, |a, b| if a.is_nan() || b.is_nan() { f64::NAN } else { b.max(a) })
}

// ---- data -------------------------------------------------------------------------------------------------------------

/// A species with `cp/R = cp_r + slope (T - 300 K)` and the enthalpy of formation `h_r` (over the gas constant, K).
fn simple(name: &str, w: f64, cp_r: f64, slope: f64, h_r: f64, d: f64) -> GasSpecies {
    GasSpecies {
        name: name.into(),
        w,
        ranges: vec![ThermoRange {
            t_low: 100.0,
            t_high: 5000.0,
            a: [0.0, 0.0, cp_r - 300.0 * slope, slope, 0.0, 0.0, 0.0],
            b: h_r,
        }],
        diffusion: SpeciesDiffusion::Diffusivity(d),
        relax: 1.0,
    }
}

// ---- the solver -------------------------------------------------------------------------------------------------------

struct Setup {
    cells: [usize; 2],
    size: [f64; 2],
    mu: f64,
    k: f64,
    scheme: TimeScheme,
    slip: bool,
}

const BOX: Setup = Setup {
    cells: [20, 4],
    size: [0.1, 0.02],
    mu: 1.8e-5,
    k: 0.2,
    scheme: TimeScheme::ImplicitEuler,
    slip: false,
};

impl Setup {
    fn settings(&self, gas: IdealGas) -> VdSettings {
        let mut s = VdSettings::new(
            gas,
            Property::Constant(self.mu),
            Property::Constant(self.k),
            Coupling::Simplec,
        );
        s.reference_pressure = P0;
        s.alpha_h = 1.0;
        s.transient = Some(TransientSettings {
            scheme: self.scheme,
            max_inner: 300,
            tol: 1e-12,
        });
        for (c, rel) in [
            (&mut s.momentum_solver, 1e-10),
            (&mut s.pressure_solver, 1e-10),
            (&mut s.energy_solver, 1e-10),
        ] {
            c.tol_rel = rel;
            c.tol_abs = 1e-20;
            c.max_iter = 20000;
        }
        s
    }

    fn geom(&self) -> Arc<FvGeometry> {
        let mesh = box_2d(self.cells[0], self.cells[1], self.size[0], self.size[1], false, false).unwrap();
        Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap())
    }

    /// A closed box of pressure `P0`; `state` gives the temperature and the mass fractions at a point. Without a mixture the gas is
    /// that of `s`.
    fn solver(
        &self,
        mix: Option<&GasMixture>,
        s: VdSettings,
        state: impl Fn([f64; 3]) -> (f64, Vec<f64>),
    ) -> VarDensitySolver {
        self.solver_on(self.geom(), mix, s, state)
    }

    /// The same in the vessel `g`, whose patches are all walls.
    fn solver_on(
        &self,
        g: Arc<FvGeometry>,
        mix: Option<&GasMixture>,
        mut s: VdSettings,
        state: impl Fn([f64; 3]) -> (f64, Vec<f64>),
    ) -> VarDensitySolver {
        let mut u = VectorField::uniform("U", &g, [0.0; 3]);
        for p in g
            .mesh
            .patches()
            .iter()
            .filter(|p| p.faces().any(|f| !g.empty[f]))
            .map(|p| &p.name)
        {
            if self.slip {
                u.set_bc(&g, p, Box::new(Symmetry)).unwrap();
            } else {
                u.set_bc(&g, p, Box::new(FixedValue::vector([0.0; 3]))).unwrap();
            }
        }
        let p = ScalarField::uniform("p", &g, P0);
        let t = ScalarField::from_fn("T", &g, |x| state(x).0);
        let n = mix.map_or(0, |m| m.species.len());
        let y = (0..n)
            .map(|k| ScalarField::from_fn("Y", &g, |x| state(x).1[k]))
            .collect();
        s.mixture = mix.cloned();
        VarDensitySolver::with_species(g, u, p, t, s, y).unwrap()
    }
}

fn air() -> IdealGas {
    IdealGas { r: 287.0, cp: 1004.5 }
}

/// Largest and mean number of inner iterations, and the largest change left at the end of a step.
#[derive(Default)]
struct Effort {
    most: usize,
    sum: usize,
    steps: usize,
    change: f64,
}

impl Effort {
    fn step(&mut self, sol: &mut VarDensitySolver, dt: f64) {
        let i = sol.advance(dt).unwrap();
        self.most = self.most.max(i.inner);
        self.sum += i.inner;
        self.steps += 1;
        self.change = worst([self.change, i.change]);
    }
}

impl std::fmt::Display for Effort {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mean = self.sum as f64 / self.steps.max(1) as f64;
        write!(
            f,
            "inner iterations: most {}, mean {mean:.1}; largest change left {:.1e}",
            self.most, self.change
        )
    }
}

/// `sum m cv T` of the state, the scale of every energy.
fn thermal_energy(sol: &VarDensitySolver, mix: &GasMixture) -> f64 {
    let vol = sol.geom.mesh.cell_volumes();
    (0..vol.len())
        .map(|c| {
            let g = mix.gas(sol.t.values[c], |k| sol.y[k].values[c]);
            vol[c] * sol.rho[c] * (g.cp - g.r) * sol.t.values[c]
        })
        .sum()
}

/// What G2, G3, G4 and G10 read of one box.
struct Mixed {
    t: f64,
    p: f64,
    mass: f64,
    energy: f64,
    low: f64,
    high: f64,
    sum: f64,
    state: f64,
}

/// Two gases, each in half of the box, at 300 and 600 K, 30 decay times of the slowest mode in 1600 steps.
/// Diffusivity and conductivity are 100 times those of air (amendment 4): the end state does not depend on them, and the steps are
/// short enough for the round-off of the pressure.
fn mix_in_a_box(mix: &GasMixture, t_end: f64, name: &str) -> Mixed {
    let half = BOX.size[0] / 2.0;
    let start = |x: [f64; 3]| {
        if x[0] < half {
            (300.0, vec![1.0, 0.0])
        } else {
            (600.0, vec![0.0, 1.0])
        }
    };
    let quick = Setup { k: 20.0, ..BOX };
    let mut sol = quick.solver(Some(mix), quick.settings(air()), start);
    let (m0, e0) = ([sol.species_mass(0), sol.species_mass(1)], sol.mixture_energy());
    let scale = thermal_energy(&sol, mix);
    // the slowest decay: diffusion of the species, or of heat at the end with at most 4.2 R0 per mole
    let cp_volume = 1.16 * P0 / 460.0 * 4.2;
    let slowest = (quick.k / cp_volume).min(2e-2);
    let decay = (BOX.size[0] / PI).powi(2) / slowest;
    let dt = 30.0 * decay / 1600.0;
    let mut out = Mixed {
        t: 0.0,
        p: 0.0,
        mass: 0.0,
        energy: 0.0,
        low: 0.0,
        high: 1.0,
        sum: 0.0,
        state: 0.0,
    };
    let (mut effort, mut wave) = (Effort::default(), 0.0_f64);
    for _ in 0..1600 {
        effort.step(&mut sol, dt);
        out.mass = worst([
            out.mass,
            sol.species_mass(0) / m0[0] - 1.0,
            sol.species_mass(1) / m0[1] - 1.0,
        ]);
        out.energy = worst([out.energy, (sol.mixture_energy() - e0) / scale]);
        let p = &sol.p.values;
        let mean = p.iter().sum::<f64>() / p.len() as f64;
        wave = worst(p.iter().map(|p| p / mean - 1.0).chain([wave]));
        for c in 0..p.len() {
            let (a, b) = (sol.y[0].values[c], sol.y[1].values[c]);
            out.low = out.low.min(a).min(b);
            out.high = out.high.max(a).max(b);
            out.sum = worst([out.sum, a + b - 1.0]);
            let w = 1.0 / (a / mix.species[0].w + b / mix.species[1].w);
            let rho = p[c] * w / (R_GAS * sol.t.values[c]);
            out.state = worst([out.state, sol.rho[c] / rho - 1.0]);
        }
    }
    let p_end = P0 / 2.0 * (1.0 / 300.0 + 1.0 / 600.0) * t_end;
    out.t = worst(sol.t.values.iter().map(|t| t / t_end - 1.0));
    out.p = worst(sol.p.values.iter().map(|p| p / p_end - 1.0));
    // the same box and step without species: one gas at the two temperatures
    let mut one = quick.solver(None, quick.settings(air()), start);
    let mut plain = Effort::default();
    (0..1600).for_each(|_| plain.step(&mut one, dt));
    println!("{name}: end {t_end:.6} K, {p_end:.3} Pa, step {dt:.3} s");
    println!("  with species    {effort}");
    println!("  without species {plain}");
    println!("  largest pressure difference in the box over its mean {wave:.2e} (no limit)");
    println!("  G1 rho in the solver against p W/(R T): {:.2e} (1e-12)", out.state);
    println!("  T {:.2e}, p {:.2e} (1e-6)", out.t, out.p);
    println!("  G4 mass {:.2e} (1e-10), energy {:.2e} (1e-8)", out.mass, out.energy);
    println!(
        "  G10 Y from {:.2e} (-1e-10) to 1 {:+.2e} (1e-10), sum {:.2e} (1e-14)",
        out.low,
        out.high - 1.0,
        out.sum
    );
    out
}

impl Mixed {
    fn check(&self) {
        assert!(self.state <= 1e-12, "G1: density {:.3e}", self.state);
        assert!(
            self.t <= 1e-6 && self.p <= 1e-6,
            "end state: T {:.3e}, p {:.3e}",
            self.t,
            self.p
        );
        assert!(self.mass <= 1e-10, "G4: mass of a species {:.3e}", self.mass);
        assert!(self.energy <= 1e-8, "G4: energy {:.3e}", self.energy);
        assert!(
            self.low >= -1e-10 && self.high <= 1.0 + 1e-10,
            "G10: {} to {}",
            self.low,
            self.high
        );
        assert!(self.sum <= 1e-14, "G10: sum {:.3e}", self.sum);
    }
}

// ---- library checks ---------------------------------------------------------------------------------------------------

/// A sequence of numbers in 0 to 1 that is the same in every run.
struct Random(u64);

impl Random {
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

#[test]
fn g1_density_heat_capacity_and_enthalpy_are_those_of_the_species() {
    let m = five();
    let mix = GasMixture::new(m.species.iter().map(|s| species_of(&m, &s.name, 0.0)).collect());
    let mut r = Random(1555);
    let mut e = [0.0_f64; 4];
    for _ in 0..1000 {
        let raw: Vec<f64> = (0..5).map(|_| -(r.next().max(1e-12)).ln()).collect();
        let sum: f64 = raw.iter().sum();
        let y: Vec<f64> = raw.iter().map(|v| v / sum).collect();
        // the two pieces of a record meet at 1000 K to a few digits only, so there T(h) is not unique
        let t = loop {
            let t = 250.0 + 3250.0 * r.next();
            if (t - 1000.0_f64).abs() > 1.0 {
                break t;
            }
        };
        let p = 1e4 * 1000f64.powf(r.next());
        let f = |k: usize| y[k];
        let (cp, h) = mix.cp_h(t, f);
        let (cp_ref, h_ref) = (m.cp_mass(t, &y), m.h_mass(t, &y));
        let rho_ref = p * m.mean_w(&y) / (R_GAS * t);
        let guess = 250.0 + 3250.0 * r.next();
        for (e, d) in e.iter_mut().zip([
            mix.gas(t, f).rho(p, t) / rho_ref - 1.0,
            cp / cp_ref - 1.0,
            (h - h_ref) / (cp_ref * t),
            mix.t_from_h(h_ref, guess, f) / t - 1.0,
        ]) {
            *e = worst([*e, d]);
        }
    }
    println!(
        "G1: rho {:.2e}, cp {:.2e}, h {:.2e}, T from h {:.2e} (1e-12)",
        e[0], e[1], e[2], e[3]
    );
    assert!(e.iter().all(|e| *e <= 1e-12), "G1: {e:?}");
    panic!("numbers only");
}

#[test]
fn g2_g4_g10_two_gases_of_constant_heat_capacity_mix_to_the_closed_form() {
    let mix = GasMixture::new(vec![
        simple("light", 0.004, 2.5, 0.0, 0.0, 2e-2),
        simple("heavy", 0.044, 4.5, 0.0, 0.0, 2e-2),
    ]);
    mix_in_a_box(&mix, 5.0 / (1.5 / 300.0 + 3.5 / 600.0), "G2").check();
    panic!("numbers only");
}

#[test]
fn g3_g4_g10_nitrogen_and_carbon_dioxide_mix_to_the_root_of_their_polynomials() {
    let m = five();
    let mix = GasMixture::new(vec![species_of(&m, "N2", 2e-2), species_of(&m, "CO2", 2e-2)]);
    // moles of each half over p0 V / (2 R0), and the internal energy of a mole over R0
    let s = ["N2", "CO2"].map(|n| &m.species[m.species_index(n).unwrap()]);
    let n = [1.0 / 300.0, 1.0 / 600.0];
    let u = |k: usize, t: f64| s[k].h_rt(t) * t - t;
    let at = |t: f64| n[0] * u(0, t) + n[1] * u(1, t);
    let start = n[0] * u(0, 300.0) + n[1] * u(1, 600.0);
    let (mut lo, mut hi) = (300.0, 600.0);
    for _ in 0..100 {
        let mid = 0.5 * (lo + hi);
        if at(mid) < start {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    mix_in_a_box(&mix, 0.5 * (lo + hi), "G3").check();
    panic!("numbers only");
}

#[test]
fn g20_hot_gases_between_cold_walls_lose_the_heat_that_leaves() {
    let mix = GasMixture::new(vec![
        simple("light", 0.004, 2.5, 0.0, 0.0, 2e-4),
        simple("heavy", 0.044, 4.5, 0.0, 0.0, 2e-4),
    ]);
    let half = BOX.size[0] / 2.0;
    let start = |x: [f64; 3]| {
        let light = if x[0] < half { 1.0 } else { 0.0 };
        (3000.0, vec![light, 1.0 - light])
    };
    // amendment 5: with the default of 0.9 the inner iterations of this box do not end
    let settings = VdSettings {
        alpha_u: 0.7,
        ..BOX.settings(air())
    };
    let mut sol = BOX.solver(Some(&mix), settings, start);
    let g = sol.geom.clone();
    for w in WALLS {
        sol.t.set_bc(&g, w, Box::new(FixedValue::scalar(400.0))).unwrap();
    }
    let (m0, e0) = ([sol.species_mass(0), sol.species_mass(1)], sol.mixture_energy());
    let scale = thermal_energy(&sol, &mix);
    let (dt, mut effort, mut left, mut e) = (5e-5, Effort::default(), 0.0, [0.0_f64; 2]);
    for _ in 0..400 {
        effort.step(&mut sol, dt);
        left += dt * WALLS.iter().map(|w| sol.heat_flow_out(w).unwrap()).sum::<f64>();
        e[0] = worst((0..2).map(|k| sol.species_mass(k) / m0[k] - 1.0).chain([e[0]]));
        e[1] = worst([e[1], (sol.mixture_energy() - e0 + left) / scale]);
    }
    println!("G20 heat lost {:.3e} of the start energy; {effort}", left / scale);
    println!("G20 mass of a species {:.2e} (1e-10), energy {:.2e} (1e-8)", e[0], e[1]);
    assert!(e[0] <= 1e-10 && e[1] <= 1e-8 && left > 0.01 * scale, "G20: {e:?}");
    panic!("numbers only");
}

#[test]
fn g21_the_balance_has_the_wall_heat_of_slanted_cells() {
    let mut surface = box_surface([0.0; 3], [0.05, 0.02, 0.02], [10, 4, 4]);
    surface.tags.fill(0);
    let options = TetOptions {
        size: Some(0.005),
        ..TetOptions::default()
    };
    let tets = tetrahedralize(&surface, &options).unwrap();
    let mesh = tets.to_mesh(&BTreeMap::from([(0, "wall".to_string())])).unwrap();
    let g = Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap());
    let m = five();
    let mix = GasMixture::new(["CO2", "N2"].map(|n| species_of(&m, n, 1e-4)).to_vec());
    let mut settings = BOX.settings(air());
    settings.transient.as_mut().unwrap().tol = 1e-10;
    let mut sol = BOX.solver_on(g.clone(), Some(&mix), settings, |_| (1500.0, vec![0.3, 0.7]));
    sol.t.set_bc(&g, "wall", Box::new(FixedValue::scalar(400.0))).unwrap();
    let (start, scale) = (sol.mixture_energy(), thermal_energy(&sol, &mix));
    let (dt, mut effort, mut lost) = (5e-5, Effort::default(), 0.0);
    for _ in 0..100 {
        effort.step(&mut sol, dt);
        lost += dt * sol.heat_flow_out("wall").unwrap();
    }
    let e = (sol.mixture_energy() - start + lost) / scale;
    println!(
        "G21 {} cells: heat lost {:.3e}, energy {e:.2e} (1e-7); {effort}",
        g.n_cells(),
        lost / scale
    );
    assert!(lost > 0.01 * scale, "G21: no heat lost");
    assert!(e.abs() <= 1e-7, "G21: {e:e}");
    panic!("numbers only");
}

#[test]
fn g5_a_uniform_mixture_stays_uniform() {
    let m = five();
    let mix = GasMixture::new(["H2", "CO2", "N2"].map(|n| species_of(&m, n, 1e-4)).to_vec());
    let y0 = [0.05, 0.3, 0.65];
    let mut e = [0.0_f64; 3];
    for scheme in [TimeScheme::ImplicitEuler, TimeScheme::Bdf2] {
        let b = Setup { scheme, ..BOX };
        let mut sol = b.solver(Some(&mix), b.settings(air()), |_| (450.0, y0.to_vec()));
        let mut effort = Effort::default();
        for _ in 0..50 {
            effort.step(&mut sol, 1e-4);
            for (k, y0) in y0.iter().enumerate() {
                e[0] = worst(sol.y[k].values.iter().map(|y| y - y0).chain([e[0]]));
            }
            e[1] = worst(sol.t.values.iter().map(|t| t / 450.0 - 1.0).chain([e[1]]));
            e[2] = worst(sol.p.values.iter().map(|p| p / P0 - 1.0).chain([e[2]]));
        }
        println!("G5 {scheme:?}: {effort}");
    }
    println!("G5: Y {:.2e}, T {:.2e}, p {:.2e} (1e-12)", e[0], e[1], e[2]);
    assert!(e.iter().all(|e| *e <= 1e-12), "G5: {e:?}");
    panic!("numbers only");
}

/// Largest differences of `u` (over the speed of sound), `T`, `p` and `rho` (relative) between two solvers.
fn differences(a: &VarDensitySolver, b: &VarDensitySolver, sound: f64) -> [f64; 4] {
    let rel = |a: &[f64], b: &[f64]| worst(a.iter().zip(b).map(|(a, b)| a / b - 1.0));
    let u =
        a.u.values
            .iter()
            .zip(&b.u.values)
            .map(|(a, b)| vec3::norm(vec3::sub(*a, *b)) / sound);
    [
        worst(u),
        rel(&a.t.values, &b.t.values),
        rel(&a.p.values, &b.p.values),
        rel(&a.rho, &b.rho),
    ]
}

#[test]
fn g6_one_species_of_constant_heat_capacity_is_the_gas_of_today() {
    let w = 0.028;
    let gas = IdealGas {
        r: R_GAS / w,
        cp: 3.5 * R_GAS / w,
    };
    let mut all = 0.0;
    for cavity in [false, true] {
        for formation in [0.0, -13e6] {
            let b = Setup {
                cells: if cavity { [16, 16] } else { [8, 8] },
                size: [0.05, 0.05],
                mu: 2e-5,
                k: 0.03,
                scheme: TimeScheme::Bdf2,
                slip: false,
            };
            let mix = GasMixture::new(vec![simple("only", w, 3.5, 0.0, formation / gas.r, 0.0)]);
            let start = |_: [f64; 3]| (300.0, vec![1.0]);
            let mut s = b.settings(gas);
            if cavity {
                s.gravity = [0.0, -9.81, 0.0];
            } else {
                s.heat_source = 2e5;
            }
            let mut pair = [None, Some(&mix)].map(|m| {
                let mut sol = b.solver(m, s.clone(), start);
                if cavity {
                    let g = sol.geom.clone();
                    sol.t.set_bc(&g, "xmin", Box::new(FixedValue::scalar(330.0))).unwrap();
                }
                sol
            });
            let mut effort = [Effort::default(), Effort::default()];
            let mut e = [0.0_f64; 4];
            for _ in 0..40 {
                for (sol, effort) in pair.iter_mut().zip(&mut effort) {
                    effort.step(sol, 0.01);
                }
                let d = differences(&pair[1], &pair[0], gas.sound_speed(300.0));
                e.iter_mut().zip(d).for_each(|(e, d)| *e = worst([*e, d]));
            }
            let speed = worst(pair[0].u.values.iter().map(|u| vec3::norm(*u)));
            println!("G6 cavity {cavity}, formation {formation:.1e} J/kg: fastest {speed:.3} m/s");
            println!("  gas of today: {}\n  one species:  {}", effort[0], effort[1]);
            println!(
                "  u/c {:.2e}, T {:.2e}, p {:.2e}, rho {:.2e} (1e-10)",
                e[0], e[1], e[2], e[3]
            );
            all = worst(e.into_iter().chain([all]));
        }
    }
    assert!(all <= 1e-10, "G6: {all:.3e}");
    panic!("numbers only");
}

#[test]
fn g8_interdiffusion_follows_the_closed_form_at_second_order() {
    let (d, a, length) = (1e-4, 0.4, 0.05);
    let w = [0.004, 0.044];
    let mix = GasMixture::new(vec![
        simple("light", w[0], 2.5, 0.0, 0.0, d),
        simple("heavy", w[1], 4.5, 0.0, 0.0, d),
    ]);
    let rate = d * (PI / length).powi(2);
    let t_end = 0.5 / rate;
    let errors: Vec<f64> = [(20, 20), (40, 80), (80, 320)]
        .into_iter()
        .map(|(n, steps)| {
            let b = Setup {
                cells: [n, 1],
                size: [length, length / n as f64],
                slip: true,
                ..BOX
            };
            let x_light = |x: f64, t: f64| 0.5 + a * (PI * x / length).cos() * (-rate * t).exp();
            let start = |x: [f64; 3]| {
                let x = x_light(x[0], 0.0);
                let y = x * w[0] / (x * w[0] + (1.0 - x) * w[1]);
                (300.0, vec![y, 1.0 - y])
            };
            let mut sol = b.solver(Some(&mix), b.settings(air()), start);
            let mut effort = Effort::default();
            (0..steps).for_each(|_| effort.step(&mut sol, t_end / steps as f64));
            let cc = sol.geom.mesh.cell_centres();
            let e = worst((0..n).map(|c| {
                let moles = [0, 1].map(|k| sol.y[k].values[c] / w[k]);
                (moles[0] / (moles[0] + moles[1]) - x_light(cc[c][0], t_end)) / a
            }));
            let dt = worst(sol.t.values.iter().map(|t| t / 300.0 - 1.0));
            println!("G8 {n} cells, {steps} steps: error {e:.3e} of the amplitude, T {dt:.1e}; {effort}");
            e
        })
        .collect();
    let order = [0, 1].map(|i| (errors[i] / errors[i + 1]).log2());
    println!(
        "G8: orders {:.3}, {:.3} (last: 2 within 0.5), finest {:.3e} (1e-3)",
        order[0], order[1], errors[2]
    );
    assert!(errors[2] <= 1e-3, "G8: finest {:.3e}", errors[2]);
    assert!((order[1] - 2.0).abs() <= 0.5, "G8: order {:.3}", order[1]);
    panic!("numbers only");
}

#[test]
fn g9_gases_of_one_temperature_stay_at_it_whatever_their_heat_capacities() {
    // equal molar masses: density and pressure stay too; a swirl of 10 mm/s gives the schemes something to carry
    let mut all = [0.0_f64; 2];
    for scheme in [
        ConvScheme::Upwind,
        ConvScheme::Tvd(TvdLimiter::VanLeer),
        ConvScheme::Central,
    ] {
        let mut mix = GasMixture::new(vec![
            simple("steep", 0.028, 3.6, 4e-3, 2000.0, 1e-5),
            simple("flat", 0.028, 2.6, 5e-4, -5000.0, 1e-5),
        ]);
        mix.convection = scheme;
        let size = 0.01;
        let b = Setup {
            cells: [16, 16],
            size: [size, size],
            slip: true,
            ..BOX
        };
        let start = |x: [f64; 3]| {
            let y = if x[0] < size / 2.0 { 0.9 } else { 0.1 };
            (400.0, vec![y, 1.0 - y])
        };
        let g = b.geom();
        let swirl = |x: [f64; 3]| {
            let (sx, cx) = (PI * x[0] / size).sin_cos();
            let (sy, cy) = (PI * x[1] / size).sin_cos();
            [1e-2 * sx * cy, -1e-2 * cx * sy, 0.0]
        };
        let mut u = VectorField::uniform("U", &g, [0.0; 3]);
        for p in WALLS {
            u.set_bc(&g, p, Box::new(Symmetry)).unwrap();
        }
        u.values = g.mesh.cell_centres().iter().map(|x| swirl(*x)).collect();
        let mut s = b.settings(air());
        s.mixture = Some(mix.clone());
        let y = (0..2)
            .map(|k| ScalarField::from_fn("Y", &g, |x| start(x).1[k]))
            .collect();
        let (p, t) = (ScalarField::uniform("p", &g, P0), ScalarField::uniform("T", &g, 400.0));
        let mut sol = VarDensitySolver::with_species(g, u, p, t, s, y).unwrap();
        let (mut effort, mut e) = (Effort::default(), [0.0_f64; 2]);
        for _ in 0..240 {
            effort.step(&mut sol, 2.5e-3);
            e[0] = worst(sol.t.values.iter().map(|t| t / 400.0 - 1.0).chain([e[0]]));
            e[1] = worst(sol.p.values.iter().map(|p| p / P0 - 1.0).chain([e[1]]));
        }
        let spread = sol.y[0]
            .values
            .iter()
            .fold([1.0_f64, 0.0_f64], |[a, b], y| [a.min(*y), b.max(*y)]);
        println!(
            "G9 {scheme:?}: T {:.2e}, p {:.2e} (1e-9); Y at the end {:.3} to {:.3}; {effort}",
            e[0], e[1], spread[0], spread[1]
        );
        all = [worst([all[0], e[0]]), worst([all[1], e[1]])];
    }
    assert!(
        all[0] <= 1e-9 && all[1] <= 1e-9,
        "G9: T {:.3e}, p {:.3e}",
        all[0],
        all[1]
    );
    panic!("numbers only");
}

// ---- case file --------------------------------------------------------------------------------------------------------

const STEP: f64 = 0.05;

/// Helium and carbon dioxide with constant heat capacities.
fn two_gases() -> String {
    toy::thermo_text(&[
        ("HE", vec![("HE", 1.0)], 2.5, 0.0, 4.0),
        ("CO2", vec![("C", 1.0), ("O", 2.0)], 4.5, -47000.0, 4.0),
    ])
}

/// The box of G2 as a case; `data` is the line that names the thermodynamic data.
fn case_text(data: &str) -> String {
    let mut s = format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = 20\nny = 4\nlx = 0.1\nly = 0.02\n\
         [solver]\nalgorithm = \"pimple\"\ntime_scheme = \"euler\"\ndt = {STEP:?}\nend_time = 1.0\nalpha_u = 0.9\nalpha_p = 1.0\n\
         momentum_rel_tol = 1e-10\nmomentum_max_iter = 20000\npressure_rel_tol = 1e-10\npressure_abs_tol = 1e-20\n\
         pressure_max_iter = 20000\n\
         [energy]\nenabled = true\nrelax = 1.0\n\
         [initial]\npressure = {P0:?}\ntemperature_expression = \"if(x < 0.05 [m], 300 [K], 600 [K])\"\n\
         [fluid]\ndensity = \"ideal_gas\"\nviscosity = 1.8e-5\nconductivity = 0.2\ninner_iterations = 300\ninner_tolerance = 1e-12\n\
         {data}\n\
         [species.HE]\ndiffusivity = 2e-4\ninitial_expression = \"if(x < 0.05 [m], 1, 0)\"\n[species.CO2]\nremainder = true\n"
    );
    for w in WALLS {
        s += &format!("[boundaries.{w}]\nvelocity = \"fixed\"\n");
    }
    s
}

fn inline_data() -> String {
    format!("thermo_text = '''\n{}'''", two_gases())
}

fn said(d: &[Diagnostic]) -> String {
    d.iter().map(|d| format!("\n  {d}")).collect()
}

fn parse(text: &str) -> Result<Case, Vec<Diagnostic>> {
    Case::parse_toml(text)
}

#[test]
fn g11_a_case_file_gives_the_run_of_the_library() {
    let case = parse(&case_text(&inline_data())).unwrap_or_else(|e| panic!("{}", said(&e)));
    let mut sim = Simulation::new(&case).unwrap_or_else(|e| panic!("{}", said(&e)));
    let steps = sim.run(20);
    assert_eq!(steps, 20);
    let m = Mechanism::from_chemkin("ELEMENTS HE C O END\nSPECIES HE CO2 END\n", Some(&two_gases())).unwrap();
    let mix = GasMixture::new(vec![species_of(&m, "HE", 2e-4), species_of(&m, "CO2", 2e-4)]);
    let mut lib = BOX.solver(Some(&mix), BOX.settings(air()), |x| {
        if x[0] < 0.05 {
            (300.0, vec![1.0, 0.0])
        } else {
            (600.0, vec![0.0, 1.0])
        }
    });
    let mut effort = Effort::default();
    (0..20).for_each(|_| effort.step(&mut lib, STEP));
    println!("G11 library: {effort}");
    let mut all = 0.0;
    for (name, want) in [
        ("T", &lib.t.values),
        ("p", &lib.p.values),
        ("rho", &lib.rho),
        ("HE", &lib.y[0].values),
        ("CO2", &lib.y[1].values),
    ] {
        let have = sim.field(name).unwrap();
        let scale = worst(want.iter().copied());
        let e = worst(have.iter().zip(want).map(|(a, b)| (a - b) / scale));
        println!("G11 {name}: {e:.2e} (1e-8)");
        all = worst([all, e]);
    }
    assert!(all <= 1e-8, "G11: {all:.3e}");
    for s in ["HE", "CO2"] {
        assert_eq!(sim.field_unit(s), Some("-"), "unit of {s}");
    }
    let warned = sim.take_runtime_warnings();
    assert!(
        warned.iter().all(|w| w["kind"] != "species_data_range"),
        "no species leaves its data here: {warned:?}"
    );
    panic!("numbers only");
}

/// The base case with every `(from, to)` replaced once and `more` added at the end.
fn changed(edits: &[(&str, &str)], more: &str) -> String {
    let mut s = case_text(&inline_data());
    for (from, to) in edits {
        assert_eq!(s.matches(from).count(), 1, "'{from}' in the base case");
        s = s.replace(from, to);
    }
    s + more
}

/// The error of a case, from its settings or from its construction.
fn refused(text: &str) -> Vec<Diagnostic> {
    match parse(text) {
        Err(e) => e,
        Ok(c) => Simulation::new(&c).err().unwrap_or_default(),
    }
}

#[test]
fn g12_what_a_gas_of_several_species_does_not_take_is_refused_at_its_key() {
    let ideal = "density = \"ideal_gas\"";
    let xmin = "[boundaries.xmin]\nvelocity = \"fixed\"";
    let he = "[species.HE]\n";
    let co2 = "remainder = true\n";
    let data = inline_data();
    let rows: Vec<(&str, String)> = vec![
        ("solver.algorithm", changed(&[("\"pimple\"", "\"simplec\"")], "")),
        (
            "fluid.mode",
            changed(&[(ideal, "density = \"ideal_gas\"\nmode = \"low_mach\"")], ""),
        ),
        (
            "fluid.density",
            changed(&[(ideal, "density = \"real_gas\"\nspecies = \"CO2\"")], ""),
        ),
        (
            "fluid.gas_constant",
            changed(&[(ideal, "density = \"ideal_gas\"\ngas_constant = 300.0")], ""),
        ),
        (
            "fluid.gamma",
            changed(&[(ideal, "density = \"ideal_gas\"\ngamma = 1.3")], ""),
        ),
        ("fluid.conductivity", changed(&[("conductivity = 0.2\n", "")], "")),
        (
            "turbulence.model",
            changed(&[], "[turbulence]\nmodel = \"k_epsilon\"\n"),
        ),
        (
            "turbulence.model",
            changed(&[], "[turbulence]\nmodel = \"k_omega_sst\"\n"),
        ),
        ("scalars", changed(&[], "[scalars.dye]\ndiffusivity = 1e-5\n")),
        (
            "chemistry.model",
            changed(&[], "[chemistry]\nmodel = \"finite_rate\"\n"),
        ),
        ("particles.enabled", changed(&[], "[particles]\nenabled = true\n")),
        ("restart.from", changed(&[], "[restart]\nfrom = \"state.rst\"\n")),
        (
            "limits.scalar.enabled",
            changed(&[], "[limits.scalar]\nenabled = true\n"),
        ),
        ("dynamic_mesh.enabled", changed(&[], "[dynamic_mesh]\nenabled = true\n")),
        ("mesh.sliding", changed(&[], "[mesh.sliding]\nangular_velocity = 1.0\n")),
        ("mesh.overset", changed(&[], "[mesh.overset]\n")),
        ("mixing_plane.enabled", changed(&[], "[mixing_plane]\nenabled = true\n")),
        (
            "mesh.periodic_x",
            changed(&[("nx = 20\n", "nx = 20\nperiodic_x = true\n")], ""),
        ),
        (
            "mesh.periodic_pairs",
            changed(&[], "[mesh.periodic_pairs.sides]\na = \"xmin\"\nb = \"xmax\"\n"),
        ),
        (
            "boundaries.xmin.inlet",
            changed(
                &[(
                    xmin,
                    "[boundaries.xmin]\ninlet = \"stagnation\"\ntotal_pressure_value = 2e5\ntemperature_value = 300.0",
                )],
                "",
            ),
        ),
        (
            "boundaries.xmin.velocity",
            changed(&[(xmin, "[boundaries.xmin]\nvelocity = \"zero_gradient\"")], ""),
        ),
        (
            "boundaries.xmin.pressure",
            changed(
                &[(
                    xmin,
                    "[boundaries.xmin]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\npressure_value = 1e5",
                )],
                "",
            ),
        ),
        // found with the mesh: a fixed velocity that goes through its patch
        (
            "species",
            changed(
                &[(
                    xmin,
                    "[boundaries.xmin]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]",
                )],
                "",
            ),
        ),
        (
            "reports.out.type",
            changed(
                &[],
                "[reports.out]\ntype = \"scalar_flux\"\nscalar = \"HE\"\npatch = \"xmin\"\n",
            ),
        ),
        (
            "species.HE.source",
            changed(&[(he, "[species.HE]\nsource = 1.0\n")], ""),
        ),
        (
            "species.HE.boundaries.xmin.type",
            changed(&[], "[species.HE.boundaries.xmin]\ntype = \"fixed\"\nvalue = 1.0\n"),
        ),
        (
            "species.CO2.initial_expression",
            changed(&[(co2, "remainder = true\ninitial_expression = \"x / 1 [m]\"\n")], ""),
        ),
        (
            "species.CO2.initial",
            changed(&[(co2, "remainder = true\ninitial = 0.5\n")], ""),
        ),
        ("species.XE", changed(&[], "[species.XE]\ndiffusivity = 1e-5\n")),
        ("fluid.thermo", changed(&[(data.as_str(), "")], "")),
        (
            "fluid.thermo_text",
            changed(&[(data.as_str(), "thermo_text = \"THERMO\\nHE\\n\"")], ""),
        ),
        (
            "fluid.thermo_text",
            changed(&[(data.as_str(), &format!("{data}\nthermo = \"gases.dat\""))], ""),
        ),
        // the keys of this feature where nothing would read them
        ("fluid.thermo_text", changed(&[(ideal, "density = \"constant\"")], "")),
        (
            "initial.temperature_expression",
            changed(&[(ideal, "density = \"constant\"")], ""),
        ),
        (
            "species.HE.initial_expression",
            changed(&[(ideal, "density = \"constant\"")], ""),
        ),
    ];
    let mut missed = Vec::new();
    for (key, text) in &rows {
        let e = refused(text);
        // turbulence beside species by name: the solver alone may come to take it (amendment 7)
        let named = |d: &&Diagnostic| *key != "turbulence.model" || d.message.contains("several species");
        let hit = e.iter().filter(|d| d.path == *key).find(named);
        println!("G12 {key}: {}", hit.map_or("NOT REFUSED", |d| d.message.as_str()));
        if hit.is_none_or(|d| d.message.len() < 20) {
            missed.push(format!("{key}: {}", said(&e)));
        }
    }
    assert!(missed.is_empty(), "G12:\n{}", missed.join("\n"));
    panic!("numbers only");
}

/// A new folder of this test run under the temporary folder.
fn folder(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rcfd_f1555_{name}_{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn g19_the_data_file_stays_inside_the_project() {
    let root = folder("g19");
    let inside = root.join("project");
    std::fs::create_dir_all(&inside).unwrap();
    for f in [root.join("gases.dat"), inside.join("gases.dat")] {
        std::fs::write(f, two_gases()).unwrap();
    }
    let read = |file: &str| {
        let text = case_text(&format!("thermo = '{file}'"));
        Case::parse_toml_with(&text, Path::new(&inside), Some(&inside))
    };
    let good = read("gases.dat");
    let listed = good.as_ref().map(|c| {
        rcfd_api::inputs::case_inputs(c)
            .into_iter()
            .map(|i| (i.key, i.path))
            .collect::<Vec<_>>()
    });
    let absolute = root.join("gases.dat").display().to_string();
    let outside = ["../gases.dat", absolute.as_str()].map(|f| read(f).err().unwrap_or_default());
    // an entry of `set` that names the outside file is refused at the same key (F-1603)
    let named = |file: &str| serde_json::json!({ "fluid": { "thermo": file } });
    let brought = |file: &str| rcfd_runner::files::brought_in(&inside, &inside, &named("gases.dat"), &named(file));
    let by_set = brought("../gases.dat");
    assert!(brought("gases.dat").is_empty(), "G19");
    assert_eq!(by_set.len(), 1, "G19: {by_set:?}");
    assert_eq!(by_set[0].key, "fluid.thermo", "G19");
    std::fs::remove_dir_all(&root).unwrap();
    println!("G19 inside: {listed:?}");
    match &listed {
        Ok(l) => assert_eq!(*l, [("fluid.thermo".to_string(), inside.join("gases.dat"))]),
        Err(e) => panic!("G19: the file inside is refused:{}", said(e)),
    }
    for e in &outside {
        println!("G19 outside:{}", said(e));
        assert!(
            e.iter()
                .any(|d| d.path == "fluid.thermo" && d.message.contains("outside")),
            "G19:{}",
            said(e)
        );
    }
    panic!("numbers only");
}

/// Not a row of the registration: the warning that the ADR promises for a temperature outside the data comes once.
#[test]
fn a_temperature_outside_the_data_is_said_once() {
    // the record ends at 550 K in place of 6000 K; its switch lies at 400 K
    let data = inline_data()
        .replace("   200.000  1000.000  6000.000", "   200.000   400.000   550.000")
        .replace("   200.000  6000.000 1000.00", "   200.000   550.000  400.00");
    let mut text = case_text(&data);
    text = text.replace("end_time = 1.0", "end_time = 0.15");
    let case = parse(&text).unwrap_or_else(|e| panic!("{}", said(&e)));
    let mut sim = Simulation::new(&case).unwrap_or_else(|e| panic!("{}", said(&e)));
    sim.run(3);
    let warned = sim.take_runtime_warnings();
    let of: Vec<_> = warned.iter().filter(|w| w["kind"] == "species_data_range").collect();
    assert_eq!(of.len(), 1, "{warned:?}");
    // both are there by then: helium has diffused into the hot half
    assert!(of[0]["species"] == "CO2" || of[0]["species"] == "HE");
    println!("{}", of[0]["message"]);
    panic!("numbers only");
}

#[test]
fn g21_a_step_that_ends_far_from_its_end_is_said_once_and_marks_the_result() {
    let run = |inner: &str| {
        let text = changed(
            &[("inner_iterations = 300", inner), ("end_time = 1.0", "end_time = 0.2")],
            "",
        );
        let case = parse(&text).unwrap_or_else(|e| panic!("{}", said(&e)));
        let mut sim = Simulation::new(&case).unwrap_or_else(|e| panic!("{}", said(&e)));
        sim.run(4);
        let mut all = sim.take_runtime_warnings();
        all.retain(|w| w["kind"] == "species_step_open");
        let reason = sim.stop_reason().unwrap_or_default().to_string();
        let monitor = ["mass_error", "energy_error"].map(|m| sim.monitors.last(m).unwrap());
        let row = sim.html_report().contains("Mass or energy not kept");
        println!(
            "G21 {} {all:?}; {reason}; {monitor:?}",
            sim.status_json()["gas_balance"]
        );
        (
            all.len(),
            sim.status_json()["gas_balance"].clone(),
            reason,
            monitor,
            row,
        )
    };
    let (open, closed) = (run("inner_iterations = 1"), run("inner_iterations = 300"));
    assert!(
        open.0 == 1 && closed.0 == 0,
        "G21: warnings {} and {}",
        open.0,
        closed.0
    );
    assert!(open.1["sound"] == false && open.1["open_steps"] == 4, "G21 {}", open.1);
    assert!(open.2.contains("not sound") && open.4, "G21 {}", open.2);
    assert!(
        closed.1["sound"] == true && closed.1["open_steps"] == 0,
        "G21 {}",
        closed.1
    );
    assert!(!closed.2.contains("not sound") && !closed.4, "G21 {}", closed.2);
    assert!(closed.3[0] <= 1e-6 && closed.3[1] <= 1e-6, "G21 {:?}", closed.3);
    panic!("numbers only");
}

//! ADR 1766, F-1682: a flame started by a spark in a closed vessel on a fixed mesh. The rows and limits are those of the
//! registration and its amendments. The gas is the invented burnt gas of ADR 1674 (`rcfd_reactor::toy`): ten species of constant heat
//! capacity, so that a thin flame in a closed vessel has a pressure in closed form.

use rcfd_api::case::{Case, Diagnostic};
use rcfd_api::sim::Simulation;
use rcfd_core::vec3::{self, Vec3};
use rcfd_mesh::gen::{box_mesh, warp, Grading};
use rcfd_mesh::mesh::{BoundarySpec, Mesh, PatchKind};
use rcfd_mesh::surface::icosphere;
use rcfd_mesh::tetmesh::{tetrahedralize, TetOptions};
use rcfd_reactor::equil::{equilibrium, Constraint};
use rcfd_reactor::mech::{Mechanism, R_GAS};
use rcfd_reactor::toy;
use std::collections::BTreeMap;
use std::f64::consts::PI;
use std::path::PathBuf;

const P0: f64 = 1e5;
const T0: f64 = 300.0;

fn worst(v: impl IntoIterator<Item = f64>) -> f64 {
    v.into_iter()
        .map(f64::abs)
        .fold(0.0, |a, b| if a.is_nan() || b.is_nan() { f64::NAN } else { b.max(a) })
}

fn said(d: &[Diagnostic]) -> String {
    d.iter().map(|d| format!("\n  {d}")).collect()
}

/// The thermodynamic records of the gas as text.
fn data(m: &Mechanism) -> String {
    let mut s = String::from("THERMO ALL\n   200.000  1000.000  6000.000\n");
    for sp in &m.species {
        let atoms: Vec<(&str, f64)> = m
            .elements
            .iter()
            .zip(&sp.atoms)
            .filter(|(_, n)| **n > 0.0)
            .map(|(e, n)| (e.as_str(), *n))
            .collect();
        s += &toy::thermo_record(&sp.name, &atoms, sp.low, sp.high);
    }
    s + "END\n"
}

/// Fresh gas (mass shares) and its equilibrium at constant volume and energy.
struct Gas {
    m: Mechanism,
    fresh: Vec<f64>,
    end: rcfd_reactor::equil::Equilibrium,
}

impl Gas {
    fn new() -> Self {
        let m = toy::burnt_gas();
        let x = toy::burnt_gas_mix(&m, 1.0);
        let end = equilibrium(&m, &x, T0, P0, Constraint::UV).unwrap();
        Gas {
            fresh: m.x_to_y(&x),
            end,
            m,
        }
    }

    fn r(&self, y: &[f64]) -> f64 {
        R_GAS / self.m.mean_w(y)
    }
}

/// A mesh on disk, removed at the end.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str, mesh: &Mesh) -> Self {
        let dir = std::env::temp_dir().join(format!("rcfd_f1682_{name}_{}", std::process::id()));
        rcfd_io::openfoam::write_dir(mesh, &dir).unwrap();
        Folder(dir)
    }

    fn text(&self) -> String {
        format!("source = \"file\"\nfile = {:?}", self.0.to_string_lossy())
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A case: the mesh, the patches with their condition, the flame.
struct Vessel {
    mesh: String,
    walls: Vec<(&'static str, String)>,
    dt: f64,
    speed: f64,
    /// More keys of `[flame]`.
    flame: String,
    /// Middle, radius, time and duration.
    spark: (Vec3, f64, f64, f64),
    tolerance: f64,
}

const SLIP: &str = "velocity = \"symmetry\"";
const STICK: &str = "velocity = \"fixed\"";

impl Vessel {
    fn text(&self, gas: &Gas) -> String {
        let (at, radius, time, duration) = self.spark;
        let mut s = format!(
            "[mesh]\n{}\n[solver]\nalgorithm = \"pimple\"\ntime_scheme = \"euler\"\ndt = {:?}\nend_time = 1.0\n\
             convection = \"tvd_van_leer\"\nmomentum_rel_tol = 1e-3\npressure_rel_tol = 1e-3\npressure_abs_tol = 1e-20\n\
             [energy]\nenabled = true\nrelax = 1.0\n[initial]\npressure = {P0:?}\ntemperature = {T0:?}\n\
             [fluid]\ndensity = \"ideal_gas\"\nviscosity = 1.8e-5\nconductivity = 0.03\ninner_iterations = 200\n\
             inner_tolerance = {:?}\nthermo_text = '''\n{}'''\n\
             [flame]\nmodel = \"progress_variable\"\nspeed = {:?}\n{}\n\
             [flame.sparks.one]\nposition = [{:?}, {:?}, {:?}]\nradius = {radius:?}\ntime = {time:?}\n\
             duration = {duration:?}\n",
            self.mesh,
            self.dt,
            self.tolerance,
            data(&gas.m),
            self.speed,
            self.flame,
            at[0],
            at[1],
            at[2],
        );
        for (sp, y) in gas.m.species.iter().zip(&gas.fresh) {
            s += &format!("[species.{}]\ninitial = {y:?}\n", sp.name);
        }
        for (w, c) in &self.walls {
            s += &format!("[boundaries.{w}]\n{c}\n");
        }
        s
    }

    fn start(&self, gas: &Gas) -> Simulation {
        let case = Case::parse_toml(&self.text(gas)).unwrap_or_else(|e| panic!("{}", said(&e)));
        Simulation::new(&case).unwrap_or_else(|e| panic!("{}", said(&e)))
    }
}

/// Sums over the vessel, from the fields that a run writes.
#[derive(Debug, Clone)]
struct Sums {
    volume: f64,
    p: f64,
    mass: f64,
    burnt: f64,
    energy: f64,
    thermal: f64,
    /// Energy without the enthalpies of formation, counted from the start temperature.
    warm: f64,
    atoms: Vec<f64>,
}

fn sums(sim: &Simulation, gas: &Gas) -> Sums {
    let f = |n: &str| sim.field(n).unwrap();
    let (rho, t, p, c) = (f("rho"), f("T"), f("p"), f("burnt"));
    let y: Vec<Vec<f64>> = gas.m.species.iter().map(|s| f(&s.name)).collect();
    let u = &sim.velocity().values;
    let mut s = Sums {
        volume: 0.0,
        p: 0.0,
        mass: 0.0,
        burnt: 0.0,
        energy: 0.0,
        thermal: 0.0,
        warm: 0.0,
        atoms: vec![0.0; gas.m.elements.len()],
    };
    for (i, v) in sim.geom.mesh.cell_volumes().iter().enumerate() {
        let yi: Vec<f64> = y.iter().map(|y| y[i]).collect();
        let m = v * rho[i];
        let (h, h0) = (gas.m.h_mass(t[i], &yi), gas.m.h_mass(T0, &yi));
        let kin = 0.5 * vec3::dot(u[i], u[i]);
        s.volume += v;
        s.p += v * p[i];
        s.mass += m;
        s.burnt += m * c[i];
        s.energy += m * (h + kin) - v * p[i];
        s.warm += m * (h - h0 + kin) - v * p[i];
        s.thermal += m * gas.m.cv_mass(t[i], &yi) * t[i];
        for (a, e) in s.atoms.iter_mut().zip(gas.m.element_mass_fractions(&yi)) {
            *a += m * e;
        }
    }
    s.p /= s.volume;
    s
}

/// A flame without thickness in a closed vessel: the pressure and the volume of the burnt gas for its mass. Both gases have constant
/// heat capacities, so the energy of the burnt gas depends on its pressure and volume only, however its temperature is spread.
struct Thin {
    volume: f64,
    mass: f64,
    r: [f64; 2],
    cp: [f64; 2],
    form: [f64; 2],
}

impl Thin {
    fn new(gas: &Gas, volume: f64) -> Self {
        let y = [&gas.fresh, &gas.end.y];
        let r = y.map(|y| gas.r(y));
        let cp = y.map(|y| gas.m.cp_mass(T0, y));
        Thin {
            volume,
            mass: P0 * volume / (r[0] * T0),
            r,
            cp,
            form: [0, 1].map(|i| gas.m.h_mass(T0, y[i]) - cp[i] * T0),
        }
    }

    fn fresh_t(&self, p: f64) -> f64 {
        T0 * (p / P0).powf(self.r[0] / self.cp[0])
    }

    fn fresh_rho(&self, p: f64) -> f64 {
        p / (self.r[0] * self.fresh_t(p))
    }

    /// Pressure and burnt volume for the burnt mass `b`.
    fn state(&self, b: f64) -> (f64, f64) {
        let [cv_u, cv_b] = [0, 1].map(|i| self.cp[i] - self.r[i]);
        let start = self.mass * (cv_u * T0 + self.form[0]);
        let burnt_volume = |p: f64| self.volume - (self.mass - b) / self.fresh_rho(p);
        let energy = |p: f64| {
            (self.mass - b) * (cv_u * self.fresh_t(p) + self.form[0])
                + b * self.form[1]
                + cv_b / self.r[1] * p * burnt_volume(p)
        };
        let (mut lo, mut hi) = (0.5 * P0, 50.0 * P0);
        for _ in 0..200 {
            let mid = 0.5 * (lo + hi);
            if energy(mid) < start {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        (0.5 * (lo + hi), burnt_volume(0.5 * (lo + hi)))
    }

    /// Burnt mass at the times `t`, from `b0` at the first; `area` of the flame for the burnt volume, `speed` for the pressure.
    fn burn(&self, t: &[f64], b0: f64, area: &dyn Fn(f64) -> f64, speed: &dyn Fn(f64) -> f64) -> Vec<f64> {
        let rate = |b: f64| {
            let (p, v) = self.state(b.min(self.mass));
            if b >= self.mass {
                0.0
            } else {
                self.fresh_rho(p) * speed(p) * area(v)
            }
        };
        let mut out = vec![b0];
        for w in t.windows(2) {
            let mut b = out[out.len() - 1];
            let h = (w[1] - w[0]) / 4.0;
            for _ in 0..4 {
                let k = rate(b);
                b = (b + h * rate(b + 0.5 * h * k)).min(self.mass);
            }
            out.push(b);
        }
        out
    }
}

/// Time at which `v` first passes `at`.
fn passes(t: &[f64], v: &[f64], at: f64) -> f64 {
    for i in 1..v.len() {
        if v[i - 1] < at && v[i] >= at {
            return t[i - 1] + (t[i] - t[i - 1]) * (at - v[i - 1]) / (v[i] - v[i - 1]);
        }
    }
    f64::NAN
}

// ---- meshes -----------------------------------------------------------------------------------------------------------

/// A box of `n` bricks, each cut into six tetrahedra about its diagonal; one patch `wall`.
fn tetrahedra(n: [usize; 3], l: [f64; 3]) -> Mesh {
    let id = |p: [usize; 3]| p[0] + (n[0] + 1) * (p[1] + (n[1] + 1) * p[2]);
    let mut points = Vec::new();
    for k in 0..=n[2] {
        for j in 0..=n[1] {
            for i in 0..=n[0] {
                points.push([0, 1, 2].map(|d| l[d] * [i, j, k][d] as f64 / n[d] as f64));
            }
        }
    }
    let mut cells: Vec<Vec<Vec<usize>>> = Vec::new();
    for q in 0..n[0] * n[1] * n[2] {
        let at = [q % n[0], q / n[0] % n[1], q / (n[0] * n[1])];
        for order in [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]] {
            let mut p = at;
            let mut v = vec![id(p)];
            for d in order {
                p[d] += 1;
                v.push(id(p));
            }
            let face = |out: usize| (0..4).filter(|&i| i != out).map(|i| v[i]).collect();
            cells.push((0..4).map(face).collect());
        }
    }
    let mut seen: BTreeMap<Vec<usize>, usize> = BTreeMap::new();
    for f in cells.iter().flatten() {
        let mut f = f.clone();
        f.sort_unstable();
        *seen.entry(f).or_default() += 1;
    }
    let wall = BoundarySpec {
        name: "wall".into(),
        kind: PatchKind::Wall,
        faces: seen.into_iter().filter(|(_, n)| *n == 1).map(|(f, _)| f).collect(),
    };
    Mesh::from_cell_faces(points, &cells, &[wall]).unwrap()
}

/// A cone of a ball of the radius `r`, 0.05 of the radius wide, from 1 percent of the radius on, `n` cells long (amendments 3, 5).
fn cone(n: usize, r: f64) -> Mesh {
    let hole = 0.01 * r;
    let b = box_mesh([n, 1, 1], [r - hole, 1.0, 1.0], [Grading::Uniform; 3]).unwrap();
    warp(&b, |[x, y, z]| {
        let s = x + hole;
        [s, s * 0.05 * (y - 0.5), s * 0.05 * (z - 0.5)]
    })
    .unwrap()
}

// ---- the vessel -------------------------------------------------------------------------------------------------------

fn closed_box(gas: &Gas, wall: &str, tolerance: f64) -> (Vessel, f64) {
    let v = Vessel {
        mesh: "generator = \"box_2d\"\nnx = 40\nny = 20\nlx = 0.1\nly = 0.05".into(),
        walls: ["xmin", "xmax", "ymin", "ymax"].map(|w| (w, wall.to_string())).to_vec(),
        dt: 5e-5,
        speed: 2.0,
        flame: String::new(),
        spark: ([0.03, 0.02, 0.0], 0.008, 0.0, 0.0),
        tolerance,
    };
    (v, gas.end.p)
}

#[test]
fn v1_v2_v3_c1_a_closed_vessel_burns_out_and_keeps_everything() {
    let gas = Gas::new();
    let (v, want) = closed_box(&gas, STICK, 1e-11);
    let mut sim = v.start(&gas);
    let s0 = sums(&sim, &gas);
    let per_mass = gas.m.h_mass(T0, &gas.fresh) - gas.m.h_mass(T0, &gas.end.y);
    let mut e = [0.0_f64; 4];
    let mut s = s0.clone();
    for n in 1..=400 {
        sim.run(1);
        s = sums(&sim, &gas);
        e[0] = worst([e[0], s.mass / s0.mass - 1.0]);
        let of = s.atoms.iter().zip(&s0.atoms).map(|(a, b)| a / b - 1.0);
        e[1] = worst(of.chain([e[1]]));
        e[2] = worst([e[2], (s.energy - s0.energy) / s0.thermal]);
        e[3] = worst([e[3], ((s.warm - s0.warm) / (s0.mass * per_mass)) - s.burnt / s0.mass]);
        if n % 20 == 0 {
            println!("  t {:.4e} p {:.5e} burnt {:.6}", sim.time(), s.p, s.burnt / s.mass);
        }
    }
    println!(
        "V1 end pressure {:.6e}, constant volume {want:.6e}: {:.3e} (1e-2); unburnt {:.2e}",
        s.p,
        s.p / want - 1.0,
        1.0 - s.burnt / s.mass
    );
    println!(
        "V2 mass {:.2e} (1e-10), elements {:.2e} (1e-10), energy {:.2e} (1e-8)",
        e[0], e[1], e[2]
    );
    println!("V3 heat set free against the mass burnt {:.2e} (1e-8)", e[3]);
    // C1: the species follow from the share of burnt gas, and the monitors from the fields
    let c = sim.field("burnt").unwrap();
    let mut species = 0.0_f64;
    for (k, sp) in gas.m.species.iter().enumerate() {
        let y = sim.field(&sp.name).unwrap();
        species = worst(
            y.iter()
                .zip(&c)
                .map(|(y, c)| y - gas.fresh[k] - c * (gas.end.y[k] - gas.fresh[k]))
                .chain([species]),
        );
    }
    let last = |name: &str| sim.monitors.last(name).unwrap_or_else(|| panic!("no monitor {name}"));
    let pm = last("flame_pressure") / s.p - 1.0;
    let bm = last("flame_burnt_share") - s.burnt / s.mass;
    println!("C1 species {species:.2e}, pressure {pm:.2e}, burnt share {bm:.2e} (1e-8)");
    assert!((s.p / want - 1.0).abs() <= 1e-2, "V1");
    assert!(e[0] <= 1e-10 && e[1] <= 1e-10 && e[2] <= 1e-8, "V2: {e:?}");
    assert!(e[3] <= 1e-8, "V3: {:.3e}", e[3]);
    assert!(worst([species, pm, bm]) <= 1e-8, "C1");
}

#[test]
fn w1_walls_of_given_temperature_take_the_heat_that_leaves() {
    let gas = Gas::new();
    let wall = format!("{STICK}\ntemperature = \"fixed\"\ntemperature_value = 400.0");
    let (v, want) = closed_box(&gas, &wall, 1e-11);
    let reports: String = ["xmin", "xmax", "ymin", "ymax"]
        .iter()
        .map(|w| format!("[reports.q_{w}]\ntype = \"heat_flow\"\npatch = \"{w}\"\n"))
        .collect();
    let case = Case::parse_toml(&(v.text(&gas) + &reports)).unwrap_or_else(|e| panic!("{}", said(&e)));
    let mut sim = Simulation::new(&case).unwrap_or_else(|e| panic!("{}", said(&e)));
    let s0 = sums(&sim, &gas);
    let (mut left, mut off, mut s) = (0.0, 0.0_f64, s0.clone());
    for _ in 0..400 {
        sim.run(1);
        s = sums(&sim, &gas);
        for w in ["xmin", "xmax", "ymin", "ymax"] {
            left += v.dt * sim.monitors.last(&format!("q_{w}")).expect("the report of a wall");
        }
        off = worst([off, (s.energy - s0.energy + left) / s0.thermal]);
    }
    println!(
        "W1 heat through the walls {left:.4e} J, {:.3e} of the start energy; balance {off:.2e} (1e-8); end pressure {:.5e} of {want:.5e}",
        left / s0.thermal,
        s.p
    );
    assert!(off <= 1e-8, "W1: {off:.3e}");
    assert!(s.p < 0.999 * want, "W1");
}

/// Amendment 4: at a wide tolerance the errors of the inner iterations do not add up over the steps.
#[test]
fn e1_e2_the_energy_left_by_a_step_goes_into_the_next() {
    let gas = Gas::new();
    let run = |tolerance: f64, steps: usize| {
        let (mut v, _) = closed_box(&gas, STICK, tolerance);
        v.dt = 0.02 / steps as f64;
        let mut sim = v.start(&gas);
        let e0 = sums(&sim, &gas);
        let (mut off, mut p) = (0.0_f64, 0.0);
        for _ in 0..steps {
            sim.run(1);
            let s = sums(&sim, &gas);
            off = worst([off, (s.energy - e0.energy) / e0.thermal]);
            p = s.p;
        }
        println!("E1 tolerance {tolerance:.0e}, {steps} steps: energy {off:.2e}, end pressure {p:.6e}");
        (off, p)
    };
    let (coarse, fine, sharp) = (run(1e-5, 200), run(1e-5, 400), run(1e-9, 200));
    let dp = coarse.1 / sharp.1 - 1.0;
    println!(
        "E1 energy {:.2e}, {:.2e} (2e-5); E2 end pressure {dp:.2e} (1e-4)",
        coarse.0, fine.0
    );
    assert!(worst([coarse.0, fine.0]) <= 2e-5, "E1");
    assert!(dp.abs() <= 1e-4, "E2");
}

#[test]
fn n1_without_a_spark_nothing_burns() {
    let gas = Gas::new();
    let (mut v, _) = closed_box(&gas, STICK, 1e-10);
    v.spark.2 = 0.5;
    let mut sim = v.start(&gas);
    sim.run(40);
    let of = |name: &str, want: f64| worst(sim.field(name).unwrap().iter().map(|x| x / want - 1.0));
    let (t, p) = (of("T", T0), of("p", P0));
    let burnt = sim.field("burnt").unwrap();
    println!("N1 T {t:.2e}, p {p:.2e} (1e-12)");
    assert!(burnt.iter().all(|c| c.to_bits() == 0), "N1: gas has burnt");
    assert!(t <= 1e-12 && p <= 1e-12, "N1");
}

// ---- plane flame ------------------------------------------------------------------------------------------------------

/// What a plane flame in a duct of 0.1 m does from 20 to 70 percent of the length: its speed over the one given, less 1, the error of
/// its place in shares of the way, and whether there was the warning.
fn plane(gas: &Gas, name: &str, mesh: Result<Mesh, String>, h: f64, flame: &str) -> (f64, f64, bool) {
    let length = 0.1;
    let folder = mesh.as_ref().ok().map(|m| Folder::new(name, m));
    let v = Vessel {
        mesh: folder
            .as_ref()
            .map_or_else(|| mesh.clone().err().unwrap_or_default(), Folder::text),
        walls: match folder {
            Some(_) => vec![("wall", SLIP.to_string())],
            None => ["xmin", "xmax", "ymin", "ymax"].map(|w| (w, SLIP.to_string())).to_vec(),
        },
        dt: 0.025 * h,
        speed: 2.0,
        flame: flame.into(),
        // a ball so large that its surface is a plane at 8 percent of the length
        spark: ([0.08 * length - 100.0, 0.0, 0.0], 100.0, 0.0, 8e-4),
        tolerance: 1e-7,
    };
    let mut sim = v.start(gas);
    let area = sim.geom.mesh.cell_volumes().iter().sum::<f64>() / length;
    let thin = Thin::new(gas, area * length);
    let (mut t, mut burnt, mut p, mut place) = (vec![], vec![], vec![], vec![]);
    let mut warned = false;
    for _ in 0..4000 {
        sim.run(1);
        let s = sums(&sim, gas);
        warned |= sim
            .take_runtime_warnings()
            .iter()
            .any(|w| w["kind"] == "flame_too_thin");
        // the place where the share of burnt gas is one half, from its integral over the length
        let c = sim.field("burnt").unwrap();
        let vol = sim.geom.mesh.cell_volumes();
        let x = c.iter().zip(vol).map(|(c, v)| c * v).sum::<f64>() / area;
        if x > 0.2 * length {
            t.push(sim.time());
            burnt.push(s.burnt);
            p.push(s.p);
            place.push(x);
        }
        if x > 0.7 * length {
            break;
        }
    }
    assert!(
        place.last().is_some_and(|x| *x > 0.7 * length),
        "{name}: the flame did not arrive"
    );
    let n = t.len() - 1;
    let swept: f64 = (0..n)
        .map(|i| 0.5 * (thin.fresh_rho(p[i]) + thin.fresh_rho(p[i + 1])) * area * (t[i + 1] - t[i]))
        .sum();
    let speed = (burnt[n] - burnt[0]) / swept / v.speed - 1.0;
    let want = thin.burn(&t, burnt[0], &|_| area, &|_| v.speed);
    let (x0, x1) = (thin.state(want[0]).1 / area, thin.state(want[n]).1 / area);
    let way = ((place[n] - place[0]) - (x1 - x0)) / (x1 - x0);
    println!("{name}: speed {speed:+.3e}, way {way:+.3e} (2e-2), {n} steps, warning {warned}");
    (speed, way, warned)
}

fn duct(n: usize) -> Result<Mesh, String> {
    Err(format!(
        "generator = \"box_2d\"\nnx = {n}\nny = 2\nlx = 0.1\nly = {:?}",
        0.2 / n as f64
    ))
}

#[test]
fn p1_a_plane_flame_on_boxes_has_the_speed_given() {
    let gas = Gas::new();
    for n in [100, 200] {
        let (s, w, warned) = plane(&gas, &format!("P1 {n} cells"), duct(n), 0.1 / n as f64, "");
        assert!(s.abs() <= 0.02 && w.abs() <= 0.02 && !warned, "P1");
    }
}

#[test]
fn p2_a_plane_flame_on_tetrahedra_has_the_speed_given() {
    let gas = Gas::new();
    for n in [50, 100] {
        let h = 0.1 / n as f64;
        let mesh = tetrahedra([n, 2, 2], [0.1, 2.0 * h, 2.0 * h]);
        let (s, w, warned) = plane(&gas, &format!("P2_{n}"), Ok(mesh), h, "");
        // the way on the coarse mesh misses its 2 percent (amendment 5)
        let way = if n == 50 { 0.025 } else { 0.02 };
        assert!(s.abs() <= 0.02 && w.abs() <= way && !warned, "P2");
    }
}

#[test]
fn p3_a_mesh_too_coarse_for_the_front_gives_a_warning() {
    let gas = Gas::new();
    for cells in [1.0, 2.0, 3.0, 5.0, 8.0] {
        let flame = format!("thickness = {:?}", cells * 1e-3);
        let (s, w, warned) = plane(&gas, &format!("P3 {cells} cells across"), duct(100), 1e-3, &flame);
        assert_eq!(warned, cells < 3.0, "P3");
        assert!(cells < 3.0 || (s.abs() <= 0.02 && w.abs() <= 0.02), "P3");
    }
}

// ---- burning ball -----------------------------------------------------------------------------------------------------

/// A burning ball in a closed sphere of 0.05 m against the integration for a thin flame: the error of the time at half the rise of
/// the pressure, the largest error of the pressure up to 90 percent of the rise over the end pressure, and the end pressure.
fn ball(
    gas: &Gas,
    name: &str,
    mesh: &Mesh,
    whole: f64,
    patches: &[&'static str],
    h: f64,
    flame: &str,
    power: [f64; 2],
) -> [f64; 4] {
    let folder = Folder::new(name, mesh);
    let v = Vessel {
        mesh: folder.text(),
        walls: patches.iter().map(|w| (*w, SLIP.to_string())).collect(),
        dt: 0.025 * h,
        speed: 2.0,
        flame: format!(
            "{flame}\npressure_exponent = {:?}\ntemperature_exponent = {:?}",
            power[0], power[1]
        ),
        spark: ([0.0; 3], 0.006_f64.max(4.0 * h), 0.0, 0.0),
        tolerance: 1e-7,
    };
    let mut sim = v.start(gas);
    let s0 = sums(&sim, gas);
    // the mesh is a part of a sphere of its own volume
    let part = s0.volume / whole;
    let thin = Thin::new(gas, s0.volume);
    let (mut t, mut burnt, mut p) = (vec![], vec![], vec![]);
    for _ in 0..6000 {
        sim.run(1);
        let s = sums(&sim, gas);
        if s.burnt > 0.01 * s.mass {
            t.push(sim.time());
            burnt.push(s.burnt);
            p.push(s.p);
        }
        if s.burnt > (1.0 - 1e-6) * s.mass {
            break;
        }
    }
    let area = |v: f64| part * 4.0 * PI * (3.0 * (v / part).max(0.0) / (4.0 * PI)).powf(2.0 / 3.0);
    let speed = |p: f64| v.speed * (p / P0).powf(power[0]) * (thin.fresh_t(p) / T0).powf(power[1]);
    let want: Vec<f64> = thin
        .burn(&t, burnt[0], &area, &speed)
        .iter()
        .map(|b| thin.state(*b).0)
        .collect();
    let rise = |share: f64| P0 + share * (gas.end.p - P0);
    let (have, due) = (passes(&t, &p, rise(0.5)), passes(&t, &want, rise(0.5)));
    let error = p
        .iter()
        .zip(&want)
        .filter(|(_, w)| **w <= rise(0.9))
        .map(|(p, w)| (p - w) / gas.end.p);
    let between = |v: &[f64]| passes(&t, v, rise(0.9)) - passes(&t, v, rise(0.1));
    let out = [
        have / due - 1.0,
        worst(error),
        p[p.len() - 1] / gas.end.p - 1.0,
        between(&p) / between(&want) - 1.0,
    ];
    println!(
        "{name}: {} steps, half the rise at {have:.5e} s, thin flame {due:.5e} s",
        t.len()
    );
    for share in [0.1, 0.25, 0.5, 0.75, 0.9] {
        let (a, b) = (passes(&t, &p, rise(share)), passes(&t, &want, rise(share)));
        println!(
            "  {:3.0} % of the rise: {a:.5e} s, thin flame {b:.5e} s, {:+.2e}",
            100.0 * share,
            a / b - 1.0
        );
    }
    println!(
        "  time {:+.3e}, pressure {:.3e}, end pressure {:+.3e}, 10 to 90 percent {:+.3e}",
        out[0], out[1], out[2], out[3]
    );
    out
}

const SIDES: [&str; 6] = ["xmin", "xmax", "ymin", "ymax", "zmin", "zmax"];

fn cones(gas: &Gas, name: &str, power: [f64; 2]) {
    let whole = 4.0 / 3.0 * PI * 0.05_f64.powi(3);
    let [coarse, fine] = [100, 200].map(|n| {
        let h = 0.05 / n as f64;
        ball(gas, &format!("{name}_{n}"), &cone(n, 0.05), whole, &SIDES, h, "", power)
    });
    assert!(fine[0].abs() <= 0.01, "{name}: time {:.3e}", fine[0]);
    assert!(fine[1] <= 0.02, "{name}: pressure {:.3e}", fine[1]);
    assert!(fine[1] < coarse[1], "{name}: the finer mesh is not the better one");
}

#[test]
fn b1_a_burning_ball_with_a_constant_speed() {
    cones(&Gas::new(), "B1", [0.0, 0.0]);
}

#[test]
fn b2_a_burning_ball_whose_speed_follows_pressure_and_temperature() {
    cones(&Gas::new(), "B2", [-0.3, 1.8]);
}

#[test]
#[ignore = "heavy: a whole sphere of tetrahedra; run once for ADR 1766 B3"]
fn b3_a_burning_ball_in_a_sphere_of_tetrahedra() {
    let gas = Gas::new();
    let opt = TetOptions {
        size: Some(0.05 / 22.0),
        ..TetOptions::default()
    };
    let mesh = tetrahedralize(&icosphere(0.05, 4), &opt)
        .unwrap()
        .to_mesh(&BTreeMap::new())
        .unwrap();
    let names: Vec<&'static str> = mesh.patches().iter().map(|p| &*p.name.clone().leak()).collect();
    println!("B3 {} cells, patches {names:?}", mesh.n_cells());
    let whole: f64 = mesh.cell_volumes().iter().sum();
    let e = ball(&gas, "B3", &mesh, whole, &names, 0.05 / 22.0, "", [0.0, 0.0]);
    assert!(e[0].abs() <= 0.05, "B3: time {:.3e}", e[0]);
    assert!(e[2].abs() <= 0.01, "B3: end pressure {:.3e}", e[2]);
    assert!(e[3].abs() <= 0.05, "B3: 10 to 90 percent {:.3e}", e[3]);
}

/// A ball in the cone with `n` cells along the radius of 0.05 m, from the spark on, against a thin flame that starts at a point: the
/// error of the time to 10 percent of the rise, of the time from there to 90 percent, and the burnt gas at the end of the spark over
/// that of a sharp ball, less 1.
fn from_the_spark(gas: &Gas, n: usize) -> [f64; 3] {
    let (r, ball, speed) = (0.05, 0.005, 1.0);
    let h = r / n as f64;
    let folder = Folder::new(&format!("from_the_spark_{n}"), &cone(n, r));
    let v = Vessel {
        mesh: folder.text(),
        walls: SIDES.iter().map(|w| (*w, SLIP.to_string())).collect(),
        dt: 0.025 * h / speed,
        speed,
        flame: format!("thickness = {:?}", 5.0 * h),
        spark: ([0.0; 3], ball, 0.0, 0.0),
        tolerance: 1e-6,
    };
    let mut sim = v.start(gas);
    let whole = 4.0 / 3.0 * PI * r.powi(3);
    let s0 = sums(&sim, gas);
    let part = s0.volume / whole;
    let thin = Thin::new(gas, s0.volume);
    let area = |v: f64| part * 4.0 * PI * (3.0 * (v / part).max(0.0) / (4.0 * PI)).powf(2.0 / 3.0);
    // the density ratio at the start: both gases have the same enthalpy
    let hot = (thin.cp[0] * T0 + thin.form[0] - thin.form[1]) / thin.cp[1];
    let sigma = thin.r[1] * hot / (thin.r[0] * T0);
    let lit = ball / (sigma * speed);
    let sharp = whole * part * (ball / r).powi(3) * P0 / (thin.r[1] * hot);
    let (mut t, mut p, mut burnt) = (vec![0.0], vec![P0], vec![0.0]);
    while t.len() < 40 * n && burnt[burnt.len() - 1] < (1.0 - 1e-6) * s0.mass {
        sim.run(1);
        let s = sums(&sim, gas);
        t.push(sim.time());
        p.push(s.p);
        burnt.push(s.burnt);
    }
    // the thin flame reaches the radius `ball` at the end of the spark
    let fine: Vec<f64> = (0..4000)
        .map(|i| lit + (t[t.len() - 1] - lit) * f64::from(i) / 3999.0)
        .collect();
    let want: Vec<f64> = thin
        .burn(&fine, sharp, &area, &|_| speed)
        .iter()
        .map(|b| thin.state(*b).0)
        .collect();
    let rise = |share: f64| P0 + share * (gas.end.p - P0);
    let have = [0.1, 0.9].map(|s| passes(&t, &p, rise(s)));
    let due = [0.1, 0.9].map(|s| passes(&fine, &want, rise(s)));
    let ends = t.iter().position(|t| *t >= lit * (1.0 - 1e-9)).unwrap();
    let out = [
        have[0] / due[0] - 1.0,
        (have[1] - have[0]) / (due[1] - due[0]) - 1.0,
        burnt[ends] / sharp - 1.0,
    ];
    println!(
        "{n} cells: 10 % at {:.4e} s (thin {:.4e}, {:+.2e}), 10 to 90 % {:+.2e}, burnt gas of the ball {:+.2e}",
        have[0], due[0], out[0], out[1], out[2]
    );
    out
}

#[test]
fn b4_b5_the_time_from_the_spark_is_that_of_a_thin_flame() {
    let gas = Gas::new();
    let e = from_the_spark(&gas, 40);
    let f = from_the_spark(&gas, 160);
    assert!(
        e[0].abs() <= 0.03 && e[1].abs() <= 0.05 && e[2].abs() <= 0.1,
        "B4: {e:?}"
    );
    assert!(f[0].abs() <= 0.01 && f[1].abs() <= 0.02, "B5: {f:?}");
}

// ---- refusals and warnings --------------------------------------------------------------------------------------------

#[test]
fn c2_what_a_flame_does_not_take_is_refused_at_its_key() {
    let gas = Gas::new();
    let (v, _) = closed_box(&gas, STICK, 1e-7);
    let text = v.text(&gas);
    let with = |from: &str, to: &str| {
        assert!(text.contains(from), "{from}");
        text.replacen(from, to, 1)
    };
    let spark = "[flame.sparks.one]";
    let no_spark = text[..text.find(spark).unwrap()].to_string() + &text[text.find("[species.").unwrap()..];
    let rows: Vec<(&str, String)> = vec![
        ("flame.speed", with("speed = 2.0", "speed = 0.0")),
        ("flame.sparks", no_spark),
        ("flame.sparks.one.radius", with("radius = 0.008", "radius = 0.0")),
        ("flame.sparks.one", with("position = [0.03,", "position = [3.0,")),
        (
            "initial.temperature_expression",
            with("temperature = 300.0", "temperature_expression = \"300 [K]\""),
        ),
        (
            "species.N2.initial_expression",
            with("[species.N2]", "[species.N2]\ninitial_expression = \"0.5\""),
        ),
        (
            "species.N2.diffusivity",
            with("[species.N2]", "[species.N2]\ndiffusivity = 1e-5"),
        ),
        (
            "turbulence.model",
            with("[flame]", "[turbulence]\nmodel = \"k_omega_sst\"\n[flame]"),
        ),
        (
            "dynamic_mesh.enabled",
            with("[flame]", "[dynamic_mesh]\nenabled = true\n[flame]"),
        ),
        (
            "boundaries.xmin.velocity",
            with(
                "[boundaries.xmin]\nvelocity = \"fixed\"",
                "[boundaries.xmin]\nvelocity = \"zero_gradient\"",
            ),
        ),
        (
            "boundaries.xmin.pressure",
            with(
                "[boundaries.xmin]\nvelocity = \"fixed\"",
                "[boundaries.xmin]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"",
            ),
        ),
        (
            "boundaries.xmin.inlet",
            with(
                "[boundaries.xmin]\nvelocity = \"fixed\"",
                "[boundaries.xmin]\ninlet = \"stagnation\"",
            ),
        ),
        ("species.N2.burnt", with("[species.N2]", "[species.N2]\nburnt = 0.5")),
        (
            "flame.burnt",
            with("speed = 2.0", "speed = 2.0\nburnt = \"given\"").replacen(
                "[species.N2]",
                "[species.N2]\nburnt = 1.0",
                1,
            ),
        ),
    ];
    for (key, text) in rows {
        let faults = match Case::parse_toml(&text) {
            Err(e) => e,
            Ok(case) => Simulation::new(&case).err().unwrap_or_default(),
        };
        assert!(faults.iter().any(|d| d.path == key), "C2 {key}:{}", said(&faults));
        if ["turbulence", "dynamic_mesh", "boundaries"]
            .iter()
            .any(|t| key.starts_with(t))
        {
            let named = |d: &Diagnostic| d.path == key && d.message.contains("a flame");
            assert!(
                faults.iter().any(named),
                "C2 {key} does not name the flame:{}",
                said(&faults)
            );
        }
    }
    // a gas without species has no flame
    let plain = "[mesh]\ngenerator = \"box_2d\"\nnx = 4\nny = 4\n[fluid]\ndensity = \"ideal_gas\"\n[flame]\n\
                 model = \"progress_variable\"\nspeed = 1.0\n";
    let faults = Case::parse_toml(plain).expect_err("a flame without species");
    assert!(faults.iter().any(|d| d.path == "flame.model"), "C2:{}", said(&faults));
}

#[test]
fn c2_a_small_spark_and_a_long_step_are_said() {
    let gas = Gas::new();
    let (mut v, _) = closed_box(&gas, STICK, 1e-7);
    v.spark.1 = 0.004;
    v.dt = 1e-3;
    let mut sim = v.start(&gas);
    let mut kinds = Vec::new();
    for _ in 0..3 {
        sim.run(1);
        kinds.extend(sim.take_runtime_warnings().iter().map(|w| w["kind"].to_string()));
    }
    for want in ["spark_too_small", "flame_step"] {
        let n = kinds.iter().filter(|k| k.contains(want)).count();
        assert_eq!(n, 1, "C2 {want}: {kinds:?}");
    }
}

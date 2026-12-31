//! The duct of tetrahedra with a moving end and an opening, for tests of a gas without species (F-1695, F-1696).
#![allow(dead_code)]

use rcfd_api::case::{Case, Diagnostic};
use rcfd_api::sim::Simulation;
use rcfd_mesh::mesh::{BoundarySpec, Mesh, PatchKind};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// A box of `n` bricks, each cut into six tetrahedra about its diagonal; patches `open` (x = 0), `piston` (x = l) and `side`.
pub fn tetrahedra(n: [usize; 3], l: [f64; 3]) -> Mesh {
    bricks(
        n,
        l,
        |_| true,
        ["side", "open", "piston"],
        |p| [p[0] < 1e-12, (p[0] - l[0]).abs() < 1e-12],
    )
}

/// A bent port of `w` bricks of the size `h` a side: `n[0]` along x, then up to `n[1]` along y at the far end. Patches `inlet` (x = 0),
/// `open` (the top) and `side`.
pub fn bent_port(n: [usize; 2], w: usize, h: f64) -> Mesh {
    let top = n[1] as f64 * h;
    bricks(
        [n[0], n[1], w],
        [n[0] as f64 * h, top, w as f64 * h],
        |at| at[1] < w || at[0] >= n[0] - w,
        ["side", "inlet", "open"],
        |p| [p[0] < 1e-12, (p[1] - top).abs() < 1e-12],
    )
}

/// The bricks that `keep` takes, each cut into six tetrahedra. An outer face lies in the second or third patch if all its points are at
/// that end, else in the first.
fn bricks(
    n: [usize; 3],
    l: [f64; 3],
    keep: impl Fn([usize; 3]) -> bool,
    names: [&str; 3],
    ends: impl Fn([f64; 3]) -> [bool; 2],
) -> Mesh {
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
        if !keep(at) {
            continue;
        }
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
    // the points in use
    let mut new = vec![usize::MAX; points.len()];
    let mut used = Vec::new();
    for p in cells.iter_mut().flatten().flatten() {
        if new[*p] == usize::MAX {
            new[*p] = used.len();
            used.push(points[*p]);
        }
        *p = new[*p];
    }
    let points = used;
    let mut seen: BTreeMap<Vec<usize>, usize> = BTreeMap::new();
    for f in cells.iter().flatten() {
        let mut f = f.clone();
        f.sort_unstable();
        *seen.entry(f).or_default() += 1;
    }
    // the ends of x, and the rest
    let outer: Vec<Vec<usize>> = seen.into_iter().filter(|(_, n)| *n == 1).map(|(f, _)| f).collect();
    let name_of = |f: &[usize]| {
        let at = |end: usize| f.iter().all(|&p| ends(points[p])[end]);
        names[usize::from(at(0)) + 2 * usize::from(at(1))]
    };
    let patches = names.map(|name| BoundarySpec {
        name: name.into(),
        kind: PatchKind::Wall,
        faces: outer.iter().filter(|f| name_of(f) == name).cloned().collect(),
    });
    Mesh::from_cell_faces(points.clone(), &cells, &patches).unwrap()
}

/// The duct of 1080 tetrahedra on disk, removed at the end.
pub struct Duct(pub PathBuf);

impl Duct {
    pub fn new(name: &str) -> Self {
        Self::of(name, &tetrahedra([20, 3, 3], [0.1, 0.015, 0.015]))
    }

    /// Another mesh in its place.
    pub fn of(name: &str, mesh: &Mesh) -> Self {
        let dir = std::env::temp_dir().join(format!("rcfd_gas_duct_{name}_{}", std::process::id()));
        rcfd_io::openfoam::write_dir(mesh, &dir).unwrap();
        Duct(dir)
    }
}

impl Drop for Duct {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub const FIXED: &str = "temperature = \"fixed\"\ntemperature_value = 300.0";
pub const FREE: &str = "temperature = \"zero_gradient\"";
pub const IDEAL: &str = "density = \"ideal_gas\"\ninner_iterations = 100\ninner_tolerance = 1e-9\n";
pub const MOVES: &str = "[dynamic_mesh]\nenabled = true\ndeformation = \"smoothing\"\nmoving_patches = [\"piston\"]\n\
                     fixed_patches = [\"open\"]\n\
                     displacement_expression_x = \"-0.015 [m] * (1 - cos(2 * 3.141592653589793 * t / 0.1 [s]))\"\n";

/// A case of the duct: gas at the start, conditions of the two ends, keys of `[fluid]`, time scheme, more tables.
pub struct Setting<'a> {
    pub start: f64,
    pub open: String,
    pub piston: &'a str,
    pub fluid: &'a str,
    pub scheme: &'a str,
    pub more: &'a str,
    /// Steps up to the end of the run.
    pub steps: usize,
    /// Keys of the convection scheme.
    pub convection: &'a str,
}

pub const REAL: &str = "eos = \"peng_robinson\"\nspecies = \"N2\"\n";
pub const DT: f64 = 2.5e-4;

impl Setting<'_> {
    /// The trial: gas of the temperature `start`, the opening with `temperature`, the other end moving.
    pub fn trial(start: f64, temperature: &str) -> Self {
        Setting {
            start,
            open: format!("velocity = \"zero_gradient\"\npressure = \"fixed\"\npressure_value = 1e5\n{temperature}\n"),
            piston: "velocity = \"fixed\"\n",
            fluid: IDEAL,
            scheme: "euler",
            more: MOVES,
            steps: 400,
            convection: "convection = \"upwind\"\n",
        }
    }

    pub fn start(&self, duct: &Duct) -> Simulation {
        let text = format!(
            "[mesh]\nsource = \"file\"\nfile = {:?}\n[fluid]\n{}viscosity = 1.8e-5\nconductivity = 0.03\nreference_pressure = 1e5\n\
             [energy]\nenabled = true\nrelax = 1.0\n[initial]\ntemperature = {:?}\npressure = 1e5\n\
             [boundaries.side]\nvelocity = \"symmetry\"\n[boundaries.open]\n{}[boundaries.piston]\n{}\
             [solver]\nalgorithm = \"pimple\"\ntime_scheme = \"{}\"\ndt = {DT:?}\nend_time = {:?}\n{}\
             momentum_rel_tol = 1e-6\npressure_rel_tol = 1e-6\n\
             [reports.mass]\ntype = \"volume_integral\"\nfield = \"rho\"\n\
             [reports.out_open]\ntype = \"mass_flow\"\npatch = \"open\"\n\
             [reports.out_piston]\ntype = \"mass_flow\"\npatch = \"piston\"\n{}",
            duct.0.to_string_lossy(),
            self.fluid,
            self.start,
            self.open,
            self.piston,
            self.scheme,
            self.steps as f64 * DT,
            self.convection,
            self.more,
        );
        let said = |e: Vec<Diagnostic>| -> String { e.iter().map(|d| format!("\n  {d}")).collect() };
        let case = Case::parse_toml(&text).unwrap_or_else(|e| panic!("{}", said(e)));
        Simulation::new(&case).unwrap_or_else(|e| panic!("{}", said(e)))
    }
}

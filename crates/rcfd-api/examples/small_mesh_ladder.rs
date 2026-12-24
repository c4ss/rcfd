//! F-1185 (ADR 1473, amendment 1): times of a pressure solve without and with AMG and of one momentum step on meshes of
//! 2000 to 100 000 cells, and of two shipped cases, on the threads that `RAYON_NUM_THREADS` gives.
//!
//! `cargo run -p rcfd-api --release --example small_mesh_ladder` prints one line of JSON for each: its name, the cells, the
//! digest of the result (FNV-1a 64 over the bits) and the median seconds of one run. The example uses only API that
//! a55a05f15 has, so the same file times the code before F-1185.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_core::vec3::Vec3;
use rcfd_fv::bc::FaceCoeffs;
use rcfd_fv::convection::{convection, face_flux, ConvScheme};
use rcfd_fv::diffusion::laplacian;
use rcfd_fv::gradient::least_squares;
use rcfd_fv::FvGeometry;
use rcfd_linalg::SolveControl;
use rcfd_mesh::gen::{box_mesh, Grading};
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

const BOXES: [[usize; 3]; 12] = [
    [45, 45, 1],
    [84, 84, 1],
    [141, 141, 1],
    [200, 200, 1],
    [224, 224, 1],
    [316, 316, 1],
    [13, 13, 13],
    [19, 19, 19],
    [27, 27, 27],
    [34, 34, 34],
    [37, 37, 37],
    [46, 46, 46],
];

/// The shipped cases and their steps.
const CASES: [(&str, usize); 2] = [
    ("example-projects/wind-tunnel/cases/cylinder-re100.toml", 60),
    ("example-projects/wind-tunnel/cases/step-re800.toml", 60),
];

fn digest(values: &[f64]) -> u64 {
    let bytes = values.iter().flat_map(|v| v.to_bits().to_le_bytes());
    bytes.fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// Runs `f` for about 0.15 s, at least 5 times after a first one that does not count, and prints the median.
fn time(name: &str, cells: usize, mut f: impl FnMut() -> Vec<f64>) {
    let d = digest(&f());
    let (start, mut runs) = (Instant::now(), Vec::new());
    while runs.len() < 5 || start.elapsed().as_secs_f64() < 0.15 {
        let t = Instant::now();
        let x = f();
        runs.push(t.elapsed().as_secs_f64());
        assert_eq!(digest(&x), d, "{name}: a second run gave other bits");
    }
    print(name, cells, d, median(runs));
}

fn median(mut runs: Vec<f64>) -> f64 {
    runs.sort_by(f64::total_cmp);
    runs[runs.len() / 2]
}

fn print(name: &str, cells: usize, digest: u64, s: f64) {
    println!("{{\"id\": \"{name}\", \"cells\": {cells}, \"digest\": \"{digest:016x}\", \"s\": {s:.7}}}");
}

fn ladder(n: [usize; 3]) {
    let size = n.map(|k| k as f64 / n[0] as f64);
    let g = FvGeometry::new(Arc::new(box_mesh(n, size, [Grading::Uniform; 3]).unwrap())).unwrap();
    let cells = g.mesh.n_cells();
    let name = |what: &str| format!("{}-{}-{cells}", what, if n[2] > 1 { "3d" } else { "2d" });
    let nb = g.dn.len();
    // the value 0 given on every boundary face, but for the front and back of a plane, which have no gradient
    let area = &g.mesh.face_area_vectors()[g.n_internal..];
    let fixed: Vec<FaceCoeffs> = (0..nb)
        .map(|i| {
            let free = n[2] == 1 && area[i][2] != 0.0;
            FaceCoeffs {
                a: if free { 1.0 } else { 0.0 },
                b: 0.0,
                c: if free { 0.0 } else { -1.0 / g.dn[i] },
                d: 0.0,
            }
        })
        .collect();
    let at = |x: &Vec3| (5.0 * x[0]).sin() * (4.0 * x[1]).cos() + 0.3 * x[2];
    let source: Vec<f64> = g.mesh.cell_centres().iter().map(at).collect();
    let faces = g.mesh.face_centres().len();
    let mut p = laplacian(&g, &vec![1.0; faces], &fixed, None);
    p.b = source.iter().map(|s| s / cells as f64).collect();
    let ctl = SolveControl {
        tol_rel: 1e-6,
        ..SolveControl::default()
    };
    time(&name("pressure"), cells, || {
        let mut x = vec![0.0; cells];
        p.solve(&mut x, &ctl);
        x
    });
    time(&name("pressure-amg"), cells, || {
        let mut x = vec![0.0; cells];
        p.solve_amg(&mut x, &ctl);
        x
    });
    let turning = |x: &Vec3| [x[1] - 0.5, 0.5 - x[0], 0.0];
    let u: Vec<Vec3> = g.mesh.cell_centres().iter().map(turning).collect();
    let phi = face_flux(&g, &u, &vec![[0.0; 3]; nb]);
    let nu = vec![0.01; faces];
    time(&name("momentum"), cells, || {
        let grad = least_squares(&g, &source, &vec![0.0; nb]);
        let mut m = convection(&g, &phi, &source, &fixed, ConvScheme::LinearUpwind, Some(&grad));
        m.add(&laplacian(&g, &nu, &fixed, Some(&grad)));
        m.relax(0.7, &source);
        let mut x = source.clone();
        m.solve(&mut x, &ctl);
        x
    });
}

fn shipped(file: &str, steps: usize) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(file);
    let text = std::fs::read_to_string(&path).expect("case file readable");
    let case = Case::parse_toml_in(&text, path.parent().unwrap()).unwrap_or_else(|d| panic!("{file}: {d:?}"));
    let (mut runs, mut last) = (Vec::new(), (0, 0));
    for _ in 0..3 {
        let mut sim = Simulation::new(&case).unwrap_or_else(|d| panic!("{file}: {d:?}"));
        let t = Instant::now();
        sim.run(steps);
        runs.push(t.elapsed().as_secs_f64());
        let p = sim.field("p").unwrap();
        last = (
            p.len(),
            digest(&[p, sim.field("ux").unwrap(), sim.flux().to_vec()].concat()),
        );
    }
    let name = path.file_stem().unwrap().to_string_lossy().into_owned();
    print(&name, last.0, last.1, median(runs));
}

fn main() {
    BOXES.into_iter().for_each(ladder);
    CASES.into_iter().for_each(|(f, steps)| shipped(f, steps));
}

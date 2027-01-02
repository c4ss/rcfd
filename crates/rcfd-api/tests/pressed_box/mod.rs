//! The box of tetrahedra pressed flat and the case on it, for the tests of carried scalars on steep cells (F-1797, F-1801).

#![allow(dead_code)] // each test takes what it needs

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

/// A box pressed flat: 5 x 5 x 5 bricks of six tetrahedra each, height `1/press`, inner points moved by up to `shift` of a brick by
/// a generator of its own.
pub struct Pressed {
    pub press: f64,
    pub shift: f64,
    pub seed: u64,
    pub degrees: f64,
}

/// Steepest face 82 degrees. With a diffusivity that changes 1 : 100 the eigenvalues of a sweep are -1.37 to 0.88.
pub const STEEP: Pressed = Pressed {
    press: 6.59,
    shift: 0.2,
    seed: 31,
    degrees: 82.0,
};
/// The same with 1 : 1000 has an eigenvalue of 1.99, which no relaxation cures.
pub const HARD: Pressed = Pressed {
    press: 5.83,
    shift: 0.2,
    seed: 5,
    degrees: 82.0,
};
/// Even diffusivity: -1.056.
pub const STEEPEST: Pressed = Pressed {
    press: 9.9,
    shift: 0.2,
    seed: 13,
    degrees: 84.9,
};
/// With 1 : 100: -0.71 to 0.63.
pub const CALM: Pressed = Pressed {
    press: 4.14,
    shift: 0.12,
    seed: 3,
    degrees: 75.0,
};

impl Pressed {
    fn write(&self, path: &Path) {
        const N: usize = 5;
        let mut state = self.seed * 2_654_435_761 % (1 << 32);
        let mut random = || {
            state = (1_664_525 * state + 1_013_904_223) % (1 << 32);
            2.0 * (state as f64 / (1u64 << 32) as f64) - 1.0
        };
        let m = N + 1;
        let mut points = Vec::new();
        for n in 0..m * m * m {
            let mut p = [n / (m * m), n / m % m, n % m].map(|i| i as f64);
            for x in &mut p {
                if *x > 0.0 && *x < N as f64 {
                    *x += self.shift * random();
                }
            }
            points.push([p[0] / N as f64, p[1] / N as f64, p[2] / N as f64 / self.press]);
        }
        let mut cells: Vec<[usize; 4]> = Vec::new();
        for n in 0..N * N * N {
            let first = [n / (N * N), n / N % N, n % N];
            for order in [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]] {
                let mut at = first;
                let id = |a: [usize; 3]| (a[0] * m + a[1]) * m + a[2];
                let mut q = [id(at); 4];
                for (i, k) in order.into_iter().enumerate() {
                    at[k] += 1;
                    q[i + 1] = id(at);
                }
                let e = [1, 2, 3].map(|i| [0, 1, 2].map(|d| points[q[i]][d] - points[q[0]][d]));
                let det = e[0][0] * (e[1][1] * e[2][2] - e[1][2] * e[2][1])
                    - e[0][1] * (e[1][0] * e[2][2] - e[1][2] * e[2][0])
                    + e[0][2] * (e[1][0] * e[2][1] - e[1][1] * e[2][0]);
                cells.push(if det > 0.0 { q } else { [q[0], q[2], q[1], q[3]] });
            }
        }
        let mut faces: BTreeMap<[usize; 3], Vec<[usize; 3]>> = BTreeMap::new();
        for q in &cells {
            for f in [[0, 2, 1], [0, 1, 3], [1, 2, 3], [0, 3, 2]] {
                let face = f.map(|i| q[i]);
                let mut key = face;
                key.sort_unstable();
                faces.entry(key).or_default().push(face);
            }
        }
        let outer: Vec<_> = faces.values().filter(|f| f.len() == 1).map(|f| f[0]).collect();
        let mut o = String::from(
            "$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n6\n2 1 \"inlet\"\n2 2 \"outlet\"\n2 3 \"side\"\n2 4 \"bottom\"\n\
             2 5 \"top\"\n3 6 \"fluid\"\n$EndPhysicalNames\n$Nodes\n",
        );
        writeln!(o, "{}", points.len()).unwrap();
        for (i, p) in points.iter().enumerate() {
            writeln!(o, "{} {:?} {:?} {:?}", i + 1, p[0], p[1], p[2]).unwrap();
        }
        writeln!(o, "$EndNodes\n$Elements\n{}", outer.len() + cells.len()).unwrap();
        for (i, f) in outer.iter().enumerate() {
            let all = |d: usize, x: f64| f.iter().all(|&v| (points[v][d] - x).abs() < 1e-12);
            let tag = match () {
                () if all(0, 0.0) => 1,
                () if all(0, 1.0) => 2,
                () if all(2, 0.0) => 4,
                () if all(2, 1.0 / self.press) => 5,
                () => 3,
            };
            writeln!(o, "{} 2 2 {tag} {tag} {} {} {}", i + 1, f[0] + 1, f[1] + 1, f[2] + 1).unwrap();
        }
        for (i, q) in cells.iter().enumerate() {
            let n = outer.len() + i + 1;
            writeln!(o, "{n} 4 2 6 6 {} {} {} {}", q[0] + 1, q[1] + 1, q[2] + 1, q[3] + 1).unwrap();
        }
        o.push_str("$EndElements\n");
        std::fs::write(path, o).unwrap();
    }

    /// A diffusivity of the size `d` that changes from `low * d` to `d` over the height.
    pub fn jump(&self, d: f64, low: f64) -> String {
        let k = 9.4 * self.press;
        format!("diffusivity_expression = \"{d:?} [m^2/s]*({low:?} + max(0, sin({k:?}*z/1 [m])))\"\n")
    }
}

/// A uniform flow of `speed` along the box; `scalar` are the lines of `[scalars.warm]`, which is 1 at the start and the inlet and 0 at
/// bottom and top.
pub fn flow(dir: &Path, mesh: &Pressed, speed: f64, solver: &str, scalar: &str, more: &str) -> String {
    let file = dir.join("box.msh");
    mesh.write(&file);
    let file = file.to_string_lossy().replace('\\', "/");
    format!(
        r#"[mesh]
source = "file"
file = "{file}"
[physics]
nu = 0.02
[initial]
velocity = [{speed:?}, 0.0, 0.0]
[boundaries.inlet]
velocity = "fixed"
velocity_value = [{speed:?}, 0.0, 0.0]
[boundaries.outlet]
velocity = "zero_gradient"
pressure = "fixed"
[boundaries.side]
velocity = "symmetry"
[boundaries.bottom]
velocity = "symmetry"
[boundaries.top]
velocity = "symmetry"
[solver]
convection = "linear_upwind"
{solver}
[scalars.warm]
initial = 1.0
{scalar}
[scalars.warm.boundaries.inlet]
type = "fixed"
value = 1.0
[scalars.warm.boundaries.bottom]
type = "fixed"
value = 0.0
[scalars.warm.boundaries.top]
type = "fixed"
value = 0.0
{more}"#
    )
}

pub fn steady(iterations: usize, guard: &str) -> String {
    format!(
        "algorithm = \"simplec\"\nalpha_u = 0.7\nmax_iterations = {iterations}\ntolerance_u = 1e-13\ntolerance_p = 1e-13\n{guard}"
    )
}

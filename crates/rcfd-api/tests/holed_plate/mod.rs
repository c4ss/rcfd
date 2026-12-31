//! A quarter of a square plate with a round hole of radius 1 as a Gmsh file of Tet10 cells whose edges lie on the arc, and
//! its case with `[growth]` (F-1662, ADR 1744).
#![allow(dead_code)] // each test uses a part

use std::collections::BTreeMap;
use std::f64::consts::FRAC_PI_2;
use std::path::{Path, PathBuf};

type Vec3 = [f64; 3];

/// The plate: half its width, its thickness, the cells round the quarter of the hole and from it to the edge.
#[derive(Clone, Copy)]
pub struct Plate {
    pub half: f64,
    pub thick: f64,
    pub cells: [usize; 2],
}

/// The plate of ADR 1744.
pub const WIDE: Plate = Plate {
    half: 20.0,
    thick: 0.3,
    cells: [24, 24],
};

/// Twice the numbers of a node along the way out, round the hole and through the thickness.
type Node = [usize; 3];

const SIDES: [&str; 7] = ["hole", "right", "bottom", "left", "back", "front", "top"];
/// The ends of the edges of a cell in the order of Gmsh.
const EDGES: [[usize; 2]; 6] = [[0, 1], [1, 2], [0, 2], [0, 3], [2, 3], [1, 3]];

/// Six times the volume of a tetrahedron, negative when it is turned over.
fn six_volumes(x: &[Vec3; 4]) -> f64 {
    let [a, b, c]: [Vec3; 3] = std::array::from_fn(|i| std::array::from_fn(|k| x[i + 1][k] - x[0][k]));
    a[0] * (b[1] * c[2] - b[2] * c[1]) + a[1] * (b[2] * c[0] - b[0] * c[2]) + a[2] * (b[0] * c[1] - b[1] * c[0])
}

impl Plate {
    fn corner(&self, [i, j, k]: Node) -> Vec3 {
        let [round, out] = self.cells;
        let (s, c) = match j {
            0 => (0.0, 1.0),
            _ if j == 2 * round => (1.0, 0.0),
            _ => (FRAC_PI_2 * j as f64 / (2 * round) as f64).sin_cos(),
        };
        let edge = self.half / c.max(s);
        let q = self.half.powf(i as f64 / (2 * out) as f64);
        let share = (q - 1.0) / (self.half - 1.0);
        let r = if i == 2 * out {
            edge
        } else {
            (1.0 - share) * q + share * edge
        };
        [r * c, r * s, 0.5 * k as f64 * self.thick]
    }

    /// The side of the plate that all of `nodes` lie on.
    fn side(&self, nodes: &[Node]) -> Option<usize> {
        let [round, out] = self.cells;
        let all = |axis: usize, at: usize| nodes.iter().all(|n| n[axis] == at);
        if all(0, 2 * out) {
            return Some(if nodes.iter().all(|n| n[1] <= round) { 1 } else { 6 });
        }
        [(0, 0, 0), (1, 0, 2), (1, 2 * round, 3), (2, 0, 4), (2, 2, 5)]
            .into_iter()
            .find(|&(axis, at, _)| all(axis, at))
            .map(|(_, _, side)| side)
    }

    /// The text of the file, format 2.2.
    pub fn msh(&self) -> String {
        let [round, out] = self.cells;
        assert!(round % 2 == 0, "a node on the diagonal");
        let mut tags: BTreeMap<Node, usize> = BTreeMap::new();
        let mut points: Vec<Vec3> = Vec::new();
        let mut tag = |n: Node, at: &dyn Fn() -> Vec3| {
            *tags.entry(n).or_insert_with(|| {
                points.push(at());
                points.len()
            })
        };
        let middle = |a: Node, b: Node| -> Node { std::array::from_fn(|k| (a[k] + b[k]) / 2) };
        let mut list = |corners: &[Node], edges: &[[usize; 2]]| -> String {
            let mut all: Vec<String> = corners
                .iter()
                .map(|&n| tag(n, &|| self.corner(n)).to_string())
                .collect();
            for &[a, b] in edges {
                let (a, b) = (corners[a], corners[b]);
                let n = middle(a, b);
                // only the edges on the hole are curved
                let at = || {
                    if n[0] == 0 {
                        return self.corner(n);
                    }
                    let (a, b) = (self.corner(a), self.corner(b));
                    std::array::from_fn(|k| 0.5 * (a[k] + b[k]))
                };
                all.push(tag(n, &at).to_string());
            }
            all.join(" ")
        };
        let mut cells = Vec::new();
        for i in 0..out {
            for j in 0..round {
                for order in [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]] {
                    let mut c = [[2 * i, 2 * j, 0]; 4];
                    for (step, axis) in order.into_iter().enumerate() {
                        c[step + 1..].iter_mut().for_each(|n| n[axis] += 2);
                    }
                    let x = c.map(|n| self.corner(n));
                    if six_volumes(&x) < 0.0 {
                        c.swap(1, 2);
                    }
                    for f in [[0, 1, 2], [0, 1, 3], [0, 2, 3], [1, 2, 3]] {
                        let f = f.map(|a| c[a]);
                        if let Some(side) = self.side(&f) {
                            let nodes = list(&f, &[[0, 1], [1, 2], [0, 2]]);
                            cells.push(format!("9 2 {0} {0} {nodes}", side + 1));
                        }
                    }
                    cells.push(format!("11 2 9 9 {}", list(&c, &EDGES)));
                }
            }
        }
        let mut s = String::from("$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n8\n");
        for (i, name) in SIDES.iter().enumerate() {
            s += &format!("2 {} \"{name}\"\n", i + 1);
        }
        s += &format!("3 9 \"plate\"\n$EndPhysicalNames\n$Nodes\n{}\n", points.len());
        for (i, p) in points.iter().enumerate() {
            s += &format!("{} {:?} {:?} {:?}\n", i + 1, p[0], p[1], p[2]);
        }
        s += &format!("$EndNodes\n$Elements\n{}\n", cells.len());
        for (i, c) in cells.iter().enumerate() {
            s += &format!("{} {c}\n", i + 1);
        }
        s + "$EndElements\n"
    }
}

/// The case of the plate in `plate.msh`: tension `s[0]` along x and `s[1]` along y, then `more`.
pub fn case(s: [f64; 2], more: &str) -> String {
    let held = [("x", "left"), ("y", "bottom"), ("z", "back")].map(|(axis, side)| {
        format!(
            "[node_sets.{axis}0]\nby = \"surface\"\nsurface = \"{side}\"\n[constraints.{axis}]\nset = \
             \"{axis}0\"\ncomponents = [\"{axis}\"]\n"
        )
    });
    format!(
        "title = \"plate\"\n[mesh]\nsource = \"file\"\nfile = \"plate.msh\"\nelement_order = \"file\"\n\
         [materials.steel]\nelement_set = \"plate\"\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\n{}\
         [output]\nvtu = \"r.vtu\"\nreport = \"r.json\"\n{}{}{more}",
        held.concat(),
        pull("along", "right", [s[0], 0.0]),
        pull("across", "top", [0.0, s[1]]),
    )
}

/// A load `name` that pulls at a side.
pub fn pull(name: &str, side: &str, s: [f64; 2]) -> String {
    format!(
        "[loads.{name}]\nkind = \"traction\"\nset = \"{side}\"\ntraction = [{:?}, {:?}, 0.0]\n",
        s[0], s[1]
    )
}

/// The case `text` on a mesh that a run wrote to `file`: it holds the node sets, so their tables go.
pub fn on_written(text: &str, file: &str) -> String {
    let mut out = text.replace(
        "\"plate.msh\"\nelement_order = \"file\"",
        &format!("\"{file}/growth.rcfdmesh\""),
    );
    while let Some(start) = out.find("[node_sets.") {
        let end = start + 1 + out[start + 1..].find('[').unwrap();
        out.replace_range(start..end, "");
    }
    out
}

/// A folder of the test `name` with the mesh of `plate`.
pub fn folder(name: &str, plate: Plate) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("f1662-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("plate.msh"), plate.msh()).unwrap();
    dir
}

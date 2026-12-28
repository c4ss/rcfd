//! Quarters of round bodies as Gmsh 2.2 text, with second-order cells whose edges lie on the arcs (F-1651, ADR 1732).

use rcfd_core::vec3::Vec3;
use rcfd_fem::ElementKind;
use std::collections::BTreeMap;
use std::f64::consts::PI;

/// A quarter of a ring round the z axis. Its volume group is `<name>`; its surfaces are `<name>_bore`, `_rim`, `_y0` (the
/// plane y = 0), `_x0`, `_low`, `_high`, and `_mid` between the two halves of an even number of cells along the axis.
pub struct Ring<'a> {
    pub name: &'a str,
    /// The radii of the bore and the rim.
    pub radii: [f64; 2],
    pub high: f64,
    /// Cells through the wall, round the quarter and along the axis.
    pub cells: [usize; 3],
}

const SIDES: [&str; 7] = ["bore", "rim", "y0", "x0", "low", "high", "mid"];

/// The nodes of a ring by twice their grid numbers, so that a mid-edge node has a place too. The places in between are those
/// of the arc.
struct Nodes<'a> {
    ring: &'a Ring<'a>,
    tags: BTreeMap<[usize; 3], usize>,
}

impl Nodes<'_> {
    fn node(&mut self, points: &mut Vec<Vec3>, g: [usize; 3]) -> usize {
        *self.tags.entry(g).or_insert_with(|| {
            let of = |k: usize| g[k] as f64 / (2 * self.ring.cells[k]) as f64;
            let [a, b] = self.ring.radii;
            let (r, angle) = (a + (b - a) * of(0), 0.5 * PI * of(1));
            points.push([r * angle.cos(), r * angle.sin(), self.ring.high * of(2)]);
            points.len()
        })
    }

    /// The tags of a cell or a face: its corners, then the nodes at the middle of `edges`.
    fn cell(&mut self, points: &mut Vec<Vec3>, corners: &[[usize; 3]], edges: &[[usize; 2]]) -> String {
        let mut all = corners.to_vec();
        all.extend(
            edges
                .iter()
                .map(|&[a, b]| std::array::from_fn(|k| (corners[a][k] + corners[b][k]) / 2)),
        );
        let tags: Vec<String> = all.into_iter().map(|g| self.node(points, g).to_string()).collect();
        tags.join(" ")
    }
}

/// The corners of the cells of the grid cell `(i, j, k)`: itself, or six tetrahedra round its diagonal.
fn cells(tets: bool, [i, j, k]: [usize; 3]) -> Vec<Vec<[usize; 3]>> {
    let at = |d: [usize; 3]| [2 * (i + d[0]), 2 * (j + d[1]), 2 * (k + d[2])];
    if !tets {
        let square = [[0, 0], [1, 0], [1, 1], [0, 1]];
        return vec![(0..8)
            .map(|a| at([square[a % 4][0], square[a % 4][1], a / 4]))
            .collect()];
    }
    let orders = [
        ([0, 1, 2], true),
        ([1, 2, 0], true),
        ([2, 0, 1], true),
        ([0, 2, 1], false),
        ([1, 0, 2], false),
        ([2, 1, 0], false),
    ];
    let one = |(order, even): ([usize; 3], bool)| {
        let mut d = [0; 3];
        let mut c = vec![at(d)];
        for axis in order {
            d[axis] = 1;
            c.push(at(d));
        }
        if !even {
            c.swap(1, 2);
        }
        c
    };
    orders.into_iter().map(one).collect()
}

/// `rings` side by side in one file, of 10-node tetrahedra or of 20-node hexahedra.
pub fn rings(rings: &[Ring], tets: bool) -> String {
    let kind = if tets { ElementKind::Tet10 } else { ElementKind::Hex20 };
    let (volume, face) = if tets { (11, 9) } else { (17, 16) };
    let (mut names, mut points) = (Vec::new(), Vec::new());
    let (mut solids, mut faces) = (Vec::new(), Vec::new());
    for ring in rings {
        let group = names.len() + 1;
        names.push(format!("3 {group} \"{}\"", ring.name));
        let halves = ring.cells[2] % 2 == 0;
        for (s, side) in SIDES.iter().enumerate().filter(|(_, side)| halves || **side != "mid") {
            names.push(format!("2 {} \"{}_{side}\"", group + 1 + s, ring.name));
        }
        let n = ring.cells;
        let planes = [
            (0, 0),
            (0, 2 * n[0]),
            (1, 0),
            (1, 2 * n[1]),
            (2, 0),
            (2, 2 * n[2]),
            (2, n[2]),
        ];
        let mut nodes = Nodes {
            ring,
            tags: BTreeMap::new(),
        };
        for k in 0..n[2] {
            for (j, i) in (0..n[1]).flat_map(|j| (0..n[0]).map(move |i| (j, i))) {
                for corners in cells(tets, [i, j, k]) {
                    let c = nodes.cell(&mut points, &corners, kind.edges());
                    solids.push(format!("{volume} 2 {group} {group} {c}"));
                    for f in kind.faces() {
                        let f: Vec<[usize; 3]> = f[..kind.face_corners()].iter().map(|&a| corners[a]).collect();
                        let round: Vec<[usize; 2]> = (0..f.len()).map(|a| [a, (a + 1) % f.len()]).collect();
                        for (s, &(axis, at)) in planes.iter().enumerate() {
                            // the face in the middle once, from below
                            let wanted = s < 6 || (halves && 2 * k < n[2]);
                            if wanted && f.iter().all(|g| g[axis] == at) {
                                let g = group + 1 + s;
                                faces.push(format!("{face} 2 {g} {g} {}", nodes.cell(&mut points, &f, &round)));
                            }
                        }
                    }
                }
            }
        }
    }
    solids.extend(faces);
    msh(&names, &points, &solids)
}

/// A Gmsh 2.2 file of `points` and `elements` (type, tags and nodes) with the physical `names`.
pub fn msh(names: &[String], points: &[Vec3], elements: &[String]) -> String {
    let mut s = format!(
        "$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n{}\n",
        names.len()
    );
    s += &names.join("\n");
    s += &format!("\n$EndPhysicalNames\n$Nodes\n{}\n", points.len());
    for (i, p) in points.iter().enumerate() {
        s += &format!("{} {:?} {:?} {:?}\n", i + 1, p[0], p[1], p[2]);
    }
    s += &format!("$EndNodes\n$Elements\n{}\n", elements.len());
    for (i, e) in elements.iter().enumerate() {
        s += &format!("{} {e}\n", i + 1);
    }
    s + "$EndElements\n"
}

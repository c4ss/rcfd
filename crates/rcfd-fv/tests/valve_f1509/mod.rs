//! Two chambers, one layer of cells deep, joined by an orifice that a plate covers (F-1509, ADR 1673 amendment 5). The seat is a
//! wall across `x > 1` between `y = 1` and `1.2`; the plate covers `x < 1.5` from the height `gap` above it. The gap is
//! `1 < x < 1.5`; one mouth is at `x = 1`, below, the other at `x = 1.5`, above.
#![allow(dead_code)]

use rcfd_core::vec3::Vec3;
use rcfd_mesh::mesh::BoundarySpec;
use rcfd_mesh::{Mesh, PatchKind};
use std::collections::HashMap;

/// Top of the seat.
pub const SEAT: f64 = 1.2;
/// Depth of the layer.
pub const DEPTH: f64 = 0.1;
/// Part of the height of the gap that a shut mesh keeps open above the seat.
const SLIT: f64 = 0.0;

/// One of its meshes.
#[derive(Debug, Clone, Copy)]
pub struct Valve {
    /// Height of the gap (m).
    pub gap: f64,
    /// The mesh leaves the gap out.
    pub shut: bool,
    /// Heights of the bottom and the top.
    pub ends: [f64; 2],
    /// A solid block in the upper chamber, lifted by this.
    pub block: Option<f64>,
    /// The seat ends before the outlet side: a second way between the chambers.
    pub leak: bool,
    /// The faces of `bottom` are on `outer`.
    pub bare: bool,
    /// Cells along `x` and `y` between the lines of the shape.
    pub cells: ([usize; 5], [usize; 7]),
    /// Times as many of them.
    pub fine: usize,
}

pub const COARSE: ([usize; 5], [usize; 7]) = ([8, 6, 4, 3, 5], [8, 2, 2, 2, 6, 3, 5]);
pub const OTHER: ([usize; 5], [usize; 7]) = ([9, 4, 5, 4, 4], [7, 3, 2, 2, 7, 2, 6]);

impl Valve {
    pub fn new(gap: f64, shut: bool, cells: ([usize; 5], [usize; 7])) -> Valve {
        Valve {
            gap,
            shut,
            ends: [0.0, 3.0],
            block: None,
            leak: false,
            bare: false,
            cells,
            fine: 1,
        }
    }

    /// The lower chamber with its half of the gap.
    pub fn below(&self, x: Vec3) -> bool {
        x[1] < 1.0 || (x[1] < SEAT + self.gap && x[0] < 1.25)
    }

    /// The patch behind the face at `x` of a cell, whose other side is `y`; `None` where the other side is flow.
    fn solid(&self, y: Vec3) -> Option<&'static str> {
        let inside = |a: [f64; 2], b: [f64; 2]| a[0] < y[0] && y[0] < a[1] && b[0] < y[1] && y[1] < b[1];
        let roof = SEAT + self.gap;
        let bottom = if self.shut { SEAT + SLIT * self.gap } else { roof };
        if y[1] < self.ends[0] {
            Some(if self.bare { "outer" } else { "bottom" })
        } else if y[1] > self.ends[1] {
            Some("top")
        } else if y[0] < 0.0 && y[1] < 1.0 {
            Some("inlet")
        } else if y[0] > 3.0 && y[1] < 1.0 {
            Some("outlet")
        } else if y[0] < 0.0 || y[0] > 3.0 {
            Some("outer")
        } else if inside([1.0, if self.leak { 2.4 } else { 9.0 }], [1.0, SEAT]) {
            Some("seat")
        } else if inside([-1.0, 1.5], [roof, roof + 0.2]) {
            Some("plate")
        } else if self.shut && inside([1.0, 1.25], [bottom, roof]) {
            // the strips: the one at x = 1 belongs to the plate, the other to the seat
            Some("plate")
        } else if self.shut && inside([1.25 - 1e-9, 1.5], [bottom, roof]) {
            Some("seat")
        } else if self.block.is_some_and(|s| inside([2.0, 2.4], [2.2 + s, 2.5 + s])) {
            Some("block")
        } else {
            None
        }
    }

    pub fn mesh(&self) -> Mesh {
        let s = self.block.unwrap_or(0.0);
        let roof = SEAT + self.gap;
        let [low, high] = self.ends;
        let lines = |at: &[f64], n: &[usize]| {
            let mut out = vec![at[0]];
            for (w, n) in at.windows(2).zip(n) {
                let n = n * self.fine;
                out.extend((1..=n).map(|i| w[0] + (w[1] - w[0]) * i as f64 / n as f64));
            }
            out
        };
        let x = lines(&[0.0, 1.0, 1.5, 2.0, 2.4, 3.0], &self.cells.0);
        let y = lines(
            &[low, 1.0, SEAT, roof, roof + 0.2, 2.2 + s, 2.5 + s, high],
            &self.cells.1,
        );
        let mid = |v: &[f64], i: isize| {
            let n = v.len() as isize - 1;
            if i < 0 {
                v[0] - 1.0
            } else if i >= n {
                v[n as usize] + 1.0
            } else {
                0.5 * (v[i as usize] + v[i as usize + 1])
            }
        };
        let names = [
            "inlet", "outlet", "outer", "bottom", "top", "plate", "seat", "block", "front", "back",
        ];
        let mut faces: Vec<Vec<Vec<usize>>> = vec![Vec::new(); names.len()];
        let (mut points, mut ids) = (Vec::new(), HashMap::new());
        let mut cells = Vec::new();
        for j in 0..y.len() as isize - 1 {
            for i in 0..x.len() as isize - 1 {
                if self.solid([mid(&x, i), mid(&y, j), 0.0]).is_some() {
                    continue;
                }
                let mut id = |a: isize, b: isize, k: usize| {
                    *ids.entry((a, b, k)).or_insert_with(|| {
                        points.push([x[a as usize], y[b as usize], k as f64 * DEPTH]);
                        points.len() - 1
                    })
                };
                let [front, back] = [0, 1].map(|k| [(0, 0), (1, 0), (1, 1), (0, 1)].map(|(a, b)| id(i + a, j + b, k)));
                let mut cell = vec![front.to_vec(), back.to_vec()];
                faces[8].push(front.to_vec());
                faces[9].push(back.to_vec());
                // below, right, above, left
                for (k, (a, b)) in [(0, -1), (1, 0), (0, 1), (-1, 0)].into_iter().enumerate() {
                    let m = (k + 1) % 4;
                    let face = vec![front[k], front[m], back[m], back[k]];
                    if let Some(p) = self.solid([mid(&x, i + a), mid(&y, j + b), 0.0]) {
                        let p = names.iter().position(|n| *n == p).unwrap();
                        faces[p].push(face.clone());
                    }
                    cell.push(face);
                }
                cells.push(cell);
            }
        }
        let patches: Vec<BoundarySpec> = (names.iter().zip(faces))
            .filter(|(n, _)| **n != "block" || self.block.is_some())
            .map(|(n, faces)| BoundarySpec {
                name: n.to_string(),
                kind: if matches!(*n, "front" | "back") {
                    PatchKind::Empty
                } else if matches!(*n, "plate" | "seat" | "block") {
                    PatchKind::Wall
                } else {
                    PatchKind::Generic
                },
                faces,
            })
            .collect();
        Mesh::from_cell_faces(points, &cells, &patches).unwrap()
    }
}

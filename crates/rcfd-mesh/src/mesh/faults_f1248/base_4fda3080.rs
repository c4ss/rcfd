//! The text of `Mesh::validate` at commit 4fda3080f, before F-1248 moved its checks of a cell to one function (ADR 1298, V1):
//! a frozen copy for the comparison only, not to be edited.

use crate::mesh::{err, Mesh};
use rcfd_core::{vec3, Result};

impl Mesh {
    pub(super) fn validate_base(&self) -> Result<()> {
        let nf = self.n_faces();
        let ni = self.n_internal_faces();
        for f in 0..ni {
            if self.topo.owner[f] >= self.topo.neighbour[f] {
                return err(format!("internal face {f}: owner must be < neighbour"));
            }
            if f > 0
                && (self.topo.owner[f - 1], self.topo.neighbour[f - 1]) >= (self.topo.owner[f], self.topo.neighbour[f])
            {
                return err(format!(
                    "internal face {f}: faces must be ordered by (owner, neighbour) with no duplicates"
                ));
            }
        }
        let mut next = ni;
        for p in &self.topo.patches {
            if p.start != next {
                return err(format!("patch '{}' does not start at face {next}", p.name));
            }
            next += p.size;
        }
        if next != nf {
            return err(format!("patches cover faces up to {next} but mesh has {nf} faces"));
        }
        let mut names: Vec<&str> = self.topo.patches.iter().map(|p| p.name.as_str()).collect();
        names.sort_unstable();
        if names.windows(2).any(|w| w[0] == w[1]) {
            return err("duplicate patch names");
        }
        for c in 0..self.n_cells {
            let range = self.cell_face_offsets[c]..self.cell_face_offsets[c + 1];
            if range.len() < 4 {
                return err(format!("cell {c} has fewer than 4 faces"));
            }
            let mut edges: Vec<(usize, usize)> = Vec::new();
            let mut sum = vec3::ZERO;
            let mut mag = 0.0;
            for &f in &self.cell_faces[range] {
                let ids = self.face_points(f);
                let is_owner = self.topo.owner[f] == c;
                let n = ids.len();
                for i in 0..n {
                    let (a, b) = (ids[i], ids[(i + 1) % n]);
                    edges.push(if is_owner { (a, b) } else { (b, a) });
                }
                let sf = if is_owner {
                    self.face_area_vectors[f]
                } else {
                    vec3::scale(self.face_area_vectors[f], -1.0)
                };
                sum = vec3::add(sum, sf);
                mag += vec3::norm(sf);
            }
            edges.sort_unstable();
            if edges.windows(2).any(|w| w[0] == w[1]) {
                return err(format!(
                    "cell {c}: a directed edge appears twice (inconsistent face orientation)"
                ));
            }
            for &(a, b) in &edges {
                if edges.binary_search(&(b, a)).is_err() {
                    return err(format!(
                        "cell {c} is not closed: edge ({a},{b}) has no matching reverse edge"
                    ));
                }
            }
            if vec3::norm(sum) > 1e-9 * mag.max(1e-300) {
                return err(format!("cell {c}: face area vectors do not sum to zero"));
            }
            if self.cell_volumes[c] <= 0.0 {
                return err(format!("cell {c} has non-positive volume {}", self.cell_volumes[c]));
            }
        }
        for f in 0..ni {
            let d = vec3::sub(
                self.cell_centres[self.topo.neighbour[f]],
                self.cell_centres[self.topo.owner[f]],
            );
            if vec3::dot(d, self.face_area_vectors[f]) <= 0.0 {
                return err(format!(
                    "internal face {f}: normal does not point from owner to neighbour"
                ));
            }
        }
        for z in self.topo.cell_zones.iter() {
            if z.ids.iter().any(|&c| c >= self.n_cells) {
                return err(format!("cell zone '{}' has out-of-range cell", z.name));
            }
        }
        for z in self.topo.face_zones.iter() {
            if z.ids.iter().any(|&f| f >= nf) {
                return err(format!("face zone '{}' has out-of-range face", z.name));
            }
        }
        Ok(())
    }
}

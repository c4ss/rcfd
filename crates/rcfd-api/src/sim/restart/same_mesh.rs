//! Is the mesh of a restart file the mesh of the run (F-1353, ADR 1431)? The C libraries of two systems give last digits of their
//! own, so the points of a generated mesh, and with them its hash, differ between Windows and Linux.

use super::{io, Simulation};
use rcfd_core::vec3::Vec3;
use rcfd_core::Result;
use rcfd_io::container::{mesh_from_bytes, Container};
use rcfd_mesh::Mesh;
use serde_json::{json, Value};

/// The largest distance between the two positions of a point, over the largest coordinate of the mesh (ADR 1431 D1). Between
/// Windows and Linux rounding gave 1.6e-12, and the smallest real difference 5.9e-5.
const OF_SIZE: f64 = 1e-10;
/// The same over the shortest edge at the point, for thin cells (1.1e-9 and 5.8e-2).
const OF_EDGE: f64 = 1e-6;

/// The mesh of a restart file beside the mesh of the run.
pub(in crate::sim) enum MeshOfFile {
    /// The same hash.
    Same,
    /// The same topology, and points that differ by rounding: the largest distance between two positions of a point.
    Rounding(f64),
    /// Another mesh, or one that the file does not hold.
    Other,
}

fn distance(a: &Vec3, b: &Vec3) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// The largest distance between the two positions of a point when `a` and `b` are the same mesh up to rounding.
fn rounding(a: &Mesh, b: &Mesh) -> Option<f64> {
    let (s, t) = (a.topology(), b.topology());
    let same_topology = s.points.len() == t.points.len()
        && s.face_offsets == t.face_offsets
        && s.face_points == t.face_points
        && s.owner == t.owner
        && s.neighbour == t.neighbour
        && s.patches == t.patches
        && s.cell_zones == t.cell_zones
        && s.face_zones == t.face_zones;
    if !same_topology {
        return None;
    }
    let size = s.points.iter().flatten().fold(0.0_f64, |m, x| m.max(x.abs()));
    let mut edge = vec![f64::INFINITY; s.points.len()];
    for f in s.face_offsets.windows(2) {
        let points = &s.face_points[f[0]..f[1]];
        for (i, &p) in points.iter().enumerate() {
            let q = points[(i + 1) % points.len()];
            let e = distance(&s.points[p], &s.points[q]);
            if e > 0.0 {
                edge[p] = edge[p].min(e);
                edge[q] = edge[q].min(e);
            }
        }
    }
    let mut largest = 0.0_f64;
    for ((p, q), e) in s.points.iter().zip(&t.points).zip(&edge) {
        let d = distance(p, q);
        // a distance that is not a number is refused as well
        let within = d <= OF_SIZE * size && d <= OF_EDGE * e;
        if !within {
            return None;
        }
        largest = largest.max(d);
    }
    Some(largest)
}

impl Simulation {
    /// The mesh of the file `c` beside that of this run. With an equal hash nothing else is read.
    pub(in crate::sim) fn mesh_of_file(&self, c: &Container, meta: &Value) -> MeshOfFile {
        let hash = meta["mesh_hash"].as_str();
        if hash == Some(self.mesh_hash_hex().as_str()) {
            return MeshOfFile::Same;
        }
        c.get("mesh")
            .and_then(|b| mesh_from_bytes(b).ok())
            .filter(|m| hash == Some(format!("{:016x}", m.content_hash()).as_str()))
            .and_then(|m| rounding(&self.geom.mesh, &m))
            .map_or(MeshOfFile::Other, MeshOfFile::Rounding)
    }

    /// For an exact restart: an error for another mesh, else what [`note_rounding`](Self::note_rounding) has to say.
    pub(in crate::sim) fn check_mesh_of_file(&self, c: &Container, meta: &Value) -> Result<Option<f64>> {
        match self.mesh_of_file(c, meta) {
            MeshOfFile::Same => Ok(None),
            MeshOfFile::Rounding(d) => Ok(Some(d)),
            MeshOfFile::Other => Err(io("checkpoint was written for a different mesh")),
        }
    }

    /// The one message of a restart from a mesh that differs by rounding.
    pub(in crate::sim) fn note_rounding(&mut self, largest: Option<f64>) {
        let Some(d) = largest else { return };
        self.landing_warnings.push(json!({
            "kind": "restart_mesh_rounding",
            "largest_difference": d,
            "message": format!(
                "the restart file was written with the same mesh up to rounding (another system or version): the points differ by \
                 at most {d:e} in the unit of the mesh; the run continues from the file on its own mesh"
            ),
        }));
    }
}

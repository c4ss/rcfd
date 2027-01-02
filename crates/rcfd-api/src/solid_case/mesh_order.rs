//! F-1651 (ADR 1732): a solid case reads a Gmsh file with the corner nodes of its cells. Where the file has more, the setup,
//! the report and the programs say how many nodes are left out and which key takes them. `mesh.element_order` = "file" takes
//! them, and the curved cells it gives are checked (amendment 1).

use super::{diag, shell_sections, str_at, SolidCase, SolidSetup};
use crate::case::Diagnostic;
use rcfd_fem::curved::{worst_points, CurvedCell};
use rcfd_fem::SolidMesh;
use rcfd_io::gmsh_solid::{LeftOut, SolidImportOptions};
use serde_json::{Map, Value};
use std::path::Path;

/// The key of `[mesh]`, read outside the schema (A1).
pub(super) const KEY: &str = "element_order";

/// A curved cell that keeps less of its shape is refused (A4, A5) ...
const REFUSED: f64 = 0.1;
/// ... and one that keeps less than this is warned of.
const WARNED: f64 = 0.5;

/// How far a mid-edge node may lie from the middle of its edge, over the length of the edge, and still be the node that
/// `mesh.quadratic` makes there (D2): above the rounding of a file in single precision.
const IN_THE_MIDDLE: f64 = 1.0e-6;

impl SolidCase {
    /// Whether `mesh.element_order` is "file".
    pub(super) fn file_order(&self) -> bool {
        self.raw["mesh"][KEY] == "file"
    }

    /// The mesh of a `.msh` file with its cells as they are, in a case with `[preloads]` with the surfaces inside it.
    pub(super) fn read_as_in_file(&self, path: &Path) -> Result<SolidMesh, Diagnostic> {
        let options = SolidImportOptions::default();
        let read = if self.given("preloads") {
            rcfd_io::gmsh_solid::read_file_with_interior_surfaces(path, &options)
        } else {
            rcfd_io::gmsh_solid::read_file_with_prisms(path, &options)
        };
        read.map(|(mesh, _)| mesh)
            .map_err(|e| diag(&self.text, "mesh.file", format!("{}: {e}", path.display())))
    }

    /// The refusals of the key (A1, B1) in `mesh`, the raw table `[table]`, which reads a file or not.
    pub(super) fn element_order_error(&self, table: &str, mesh: &Value, from_file: bool) -> Option<Diagnostic> {
        let v = mesh.get(KEY)?;
        let is_msh = from_file
            && Path::new(str_at(mesh, "file"))
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("msh"));
        let m = if v != "file" && v != "linear" {
            format!(
                "expected \"linear\" (the corners of the cells) or \"file\" (the cells as the file has them), got {v}"
            )
        } else if !is_msh {
            "applies to a Gmsh .msh file".to_string()
        } else {
            let other = ["quadratic", "prisms"].into_iter().find(|k| mesh.get(*k).is_some());
            let k = other.filter(|_| v == "file")?;
            format!("\"file\" takes every cell as the file has it: leave out {table}.{k}")
        };
        Some(diag(&self.text, &format!("{table}.{KEY}"), m))
    }

    /// The check of the cells taken from the file as they are (A4): an error for one that is folded or nearly so at a point
    /// where the calculation evaluates it, a warning in `said` for one that has lost much of its shape. `by_key`: the cells
    /// are read by [`KEY`], not by `mesh.prisms`.
    pub(super) fn curved_cells(
        &self,
        mesh: &SolidMesh,
        by_key: bool,
        said: &mut Vec<Diagnostic>,
    ) -> Result<(), Diagnostic> {
        let all = worst_points(mesh);
        let below = |limit: f64| -> Option<(usize, CurvedCell)> {
            let bad: Vec<&CurvedCell> = all.iter().filter(|c| c.shape_kept < limit).collect();
            let worst = bad
                .iter()
                .min_by(|a, b| a.shape_kept.total_cmp(&b.shape_kept).then(a.det_j.total_cmp(&b.det_j)))?;
            Some((bad.len(), **worst))
        };
        let folded = all.iter().filter(|c| c.det_j <= 0.0).count();
        let refused = below(REFUSED).filter(|_| folded > 0 || by_key);
        let Some((n, c)) = refused.or_else(|| below(WARNED)) else {
            return Ok(());
        };
        let sets: Vec<&str> = mesh
            .element_set_names()
            .filter(|s| *s != "all" && mesh.element_set(s).is_some_and(|m| m.contains(&c.element)))
            .collect();
        let place = format!(
            "element {} (element sets: {}) at ({:.6e}, {:.6e}, {:.6e})",
            c.element,
            sets.join(", "),
            c.x[0],
            c.x[1],
            c.x[2]
        );
        let fix = "make the mesh finer where the surface is curved, or let the mesh generator optimise the second-order cells";
        if folded > 0 {
            let m = format!(
                "{folded} of the {} second-order cells are folded by the mid-edge nodes of the file; the worst: {place} with det J = \
                 {:e}. To repair: {fix}",
                all.len(),
                c.det_j
            );
            return Err(diag(&self.text, "mesh.file", m));
        }
        let m = format!(
            "{n} of the {} second-order cells keep less than {} percent of their shape where their edges are curved; the worst: \
             {place} with {:.1} percent. The stress there is not reliable: {fix}",
            all.len(),
            if refused.is_some() { 100.0 * REFUSED } else { 100.0 * WARNED },
            100.0 * c.shape_kept
        );
        let d = diag(&self.text, "mesh.file", m);
        if refused.is_some() {
            return Err(d);
        }
        said.push(d);
        Ok(())
    }

    /// The warning for a file read without the nodes `left` (D2, D3); `None` where the calculation has them anyway.
    pub(super) fn nodes_left_out(&self, mesh: &Value, left: &LeftOut) -> Option<Diagnostic> {
        let file = str_at(mesh, "file");
        let LeftOut {
            in_file,
            used,
            cells,
            off_middle,
        } = left;
        let (what, key) = match cells[..] {
            [(11, n)] => (format!("its {n} cells are 10-node tetrahedra"), true),
            [(17, n)] => (format!("its {n} cells are 20-node hexahedra"), true),
            _ => ("not all its cells are linear".to_string(), false),
        };
        let fix = if key {
            "mesh.element_order = \"file\" takes the cells of the file as they are, with their curved edges"
        } else {
            "no key takes them: export the mesh with 10-node tetrahedra alone or with 20-node hexahedra alone, and set \
             mesh.element_order = \"file\""
        };
        if mesh["quadratic"].as_bool().unwrap_or(false) {
            if *off_middle <= IN_THE_MIDDLE {
                return None;
            }
            let m = format!(
                "the cells of '{file}' have {in_file} nodes and only the {used} at their corners are used ({what}): \
                 mesh.quadratic = true puts nodes of its own in the middle of straight edges, where those of the file lie up to \
                 {:.2} percent of the edge beside it, so a curved surface is calculated with flat faces. In its place: {fix}",
                100.0 * off_middle
            );
            return Some(diag(&self.text, "mesh.quadratic", m));
        }
        let straight = if matches!(cells[..], [(11, _)]) {
            " (mesh.quadratic = true gives them nodes in the middle of straight edges)"
        } else {
            ""
        };
        let m = format!(
            "the cells of '{file}' have {in_file} nodes and only the {used} at their corners are used ({what}): the \
             calculation has linear cells, which are stiffer and have flat faces. To use the nodes of the file: {fix}{straight}"
        );
        Some(diag(&self.text, "mesh.file", m))
    }
}

impl SolidSetup {
    /// [`SolidSetup::mesh_warnings`] as texts, each with its key first, as the `warnings` of a report have them; behind them
    /// the hints of [`SolidSetup::flat_face_hints`].
    pub fn mesh_warning_texts(&self) -> Vec<String> {
        let text = |w: &Diagnostic| format!("{}: {}", w.path, w.message);
        let own = self.mesh_warnings.iter().map(text);
        own.chain(self.flat_face_hints()).collect()
    }
}

/// Adds them to the `warnings` of a report; nothing without one.
pub(super) fn add_to_report(report: &mut Map<String, Value>, setup: &SolidSetup) {
    for text in setup.mesh_warning_texts() {
        shell_sections::warn(report, text);
    }
}

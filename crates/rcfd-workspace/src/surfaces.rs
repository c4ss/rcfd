//! The names of the surfaces of a solid run (F-1616, ADR 1699): the surface sets of its mesh, as patches of the stored mesh
//! where they do not meet, and in full as face zones [`SET`]`<name>` where they do. Whoever asks a run's mesh for a patch by
//! its name asks [`faces`], and whoever lists them [`names`]. A run that was stored without them gets them back by [`recall`].

use rcfd_api::solid_case::SolidCase;
use rcfd_fem::SolidMesh;
use rcfd_mesh::{BoundarySpec, Mesh, PatchKind};
use rcfd_project::records::{hash_bytes, RunRecord};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Before the name of a set in the name of the face zone that keeps it (ADR 1699 D2). No reader of a flow mesh writes it.
const SET: &str = "surface:";
/// The patch of the outer faces that no patch took ([`Mesh::from_cell_faces`]).
const REST: &str = "defaultFaces";

/// The names a surface of `mesh` can be asked for by: its patches, then the sets that are none.
pub(crate) fn names(mesh: &Mesh) -> Vec<&str> {
    let patches = mesh.patches().iter().map(|p| p.name.as_str());
    let sets = mesh.face_zones().iter().filter_map(|z| z.name.strip_prefix(SET));
    patches.chain(sets).collect()
}

/// The faces of the patch or set `name`; `None` for no such name.
pub(crate) fn faces(mesh: &Mesh, name: &str) -> Option<Vec<usize>> {
    if let Some(p) = mesh.patch(name) {
        return Some(p.faces().collect());
    }
    let zone = |z: &&rcfd_mesh::Zone| z.name.strip_prefix(SET) == Some(name);
    mesh.face_zones().iter().find(zone).map(|z| z.ids.clone())
}

/// The faces of `name`, or of the whole outer surface without one.
pub(crate) fn faces_or_all(mesh: &Mesh, name: Option<&str>) -> Option<Vec<usize>> {
    match name {
        Some(n) => faces(mesh, n),
        None => Some((mesh.n_internal_faces()..mesh.n_faces()).collect()),
    }
}

/// The cells of an FE mesh of volume elements by their faces, over the corner nodes that are used, in node order.
struct Cells {
    points: Vec<[f64; 3]>,
    faces: Vec<Vec<Vec<usize>>>,
    /// The place of a node among `points`.
    place: Vec<usize>,
}

impl Cells {
    fn of(mesh: &SolidMesh) -> Result<Cells, String> {
        let n = mesh.nodes().len();
        let mut used = vec![false; n];
        for e in 0..mesh.n_elements() {
            for &a in &mesh.element_nodes(e)[..mesh.element_kind(e).corners()] {
                used[a] = true;
            }
        }
        let mut place = vec![usize::MAX; n];
        let mut points = Vec::new();
        for a in 0..n {
            if used[a] {
                place[a] = points.len();
                points.push(mesh.nodes()[a]);
            }
        }
        let mut faces = Vec::with_capacity(mesh.n_elements());
        for e in 0..mesh.n_elements() {
            let kind = mesh.element_kind(e);
            if kind.face_corners() == 0 {
                return Err(format!("element {e} is a {} (not a volume element)", kind.name()));
            }
            faces.push((0..kind.n_faces()).map(|f| corners(mesh, &place, e, f)).collect());
        }
        Ok(Cells { points, faces, place })
    }

    fn mesh(&self, boundary: &[BoundarySpec]) -> Result<Mesh, String> {
        Mesh::from_cell_faces(self.points.clone(), &self.faces, boundary).map_err(|e| e.to_string())
    }
}

/// The corner nodes of local face `f` of element `e`, by their place among the points of the cells.
fn corners(mesh: &SolidMesh, place: &[usize], e: usize, f: usize) -> Vec<usize> {
    let kind = mesh.element_kind(e);
    let nodes = mesh.element_nodes(e);
    kind.faces()[f][..kind.corners_of_face(f)]
        .iter()
        .map(|&l| place[nodes[l]])
        .collect()
}

/// The outer faces of `cells` in each surface set of `mesh`: sets without one left out, the smallest first, equal ones by
/// name.
fn sets(mesh: &SolidMesh, place: &[usize], cells: &Mesh) -> Vec<(String, Vec<usize>)> {
    let mut known: Vec<&str> = mesh.surface_set_names().filter(|n| *n != REST).collect();
    if known.is_empty() {
        return Vec::new();
    }
    known.sort_unstable();
    let key = |mut f: Vec<usize>| {
        f.sort_unstable();
        f
    };
    let outer: HashMap<Vec<usize>, usize> = (cells.n_internal_faces()..cells.n_faces())
        .map(|f| (key(cells.face_points(f).to_vec()), f))
        .collect();
    let mut out: Vec<(String, Vec<usize>)> = known
        .into_iter()
        .map(|name| {
            let refs = mesh.surface_set(name).unwrap_or_default().iter();
            let mut ids: Vec<usize> = refs
                .filter_map(|r| outer.get(&key(corners(mesh, place, r.element, r.face))).copied())
                .collect();
            ids.sort_unstable();
            ids.dedup();
            (name.to_string(), ids)
        })
        .filter(|(_, ids)| !ids.is_empty())
        .collect();
    out.sort_by_key(|(_, ids)| ids.len());
    out
}

/// `mesh` as finite-volume cells with one patch, as runs were stored before F-1616: one cell for each element, its faces the
/// kind's local faces by their corner nodes (ADR 0840 D3).
pub fn plain_mesh(mesh: &SolidMesh) -> Result<Mesh, String> {
    Cells::of(mesh)?.mesh(&[])
}

/// [`plain_mesh`] with the surface sets of `mesh` (ADR 1699 D1 to D3).
pub fn named_mesh(mesh: &SolidMesh) -> Result<Mesh, String> {
    let cells = Cells::of(mesh)?;
    let plain = cells.mesh(&[])?;
    let mut taken = vec![false; plain.n_faces()];
    let mut patches = Vec::new();
    let mut whole = Vec::new();
    for (name, ids) in sets(mesh, &cells.place, &plain) {
        if ids.iter().any(|&f| taken[f]) {
            whole.push(name);
            continue;
        }
        ids.iter().for_each(|&f| taken[f] = true);
        patches.push(BoundarySpec {
            name,
            kind: PatchKind::Generic,
            faces: ids.iter().map(|&f| plain.face_points(f).to_vec()).collect(),
        });
    }
    if patches.is_empty() {
        return Ok(plain);
    }
    patches.sort_by(|a, b| a.name.cmp(&b.name));
    let mut out = cells.mesh(&patches)?;
    if !whole.is_empty() {
        let all = sets(mesh, &cells.place, &out);
        add(&mut out, all.into_iter().filter(|(name, _)| whole.contains(name)))?;
    }
    Ok(out)
}

/// Keeps each of `sets` in full as a face zone of `mesh`.
fn add(mesh: &mut Mesh, sets: impl Iterator<Item = (String, Vec<usize>)>) -> Result<(), String> {
    for (name, ids) in sets {
        mesh.add_face_zone(&format!("{SET}{name}"), ids)
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Why the surfaces of a solid run have no names.
pub(crate) struct Unnamed {
    pub why: String,
    /// The mesh file it hangs on: when that changes it is worth another look.
    pub file: Option<PathBuf>,
}

fn unnamed(why: impl Into<String>) -> Unnamed {
    Unnamed {
        why: why.into(),
        file: None,
    }
}

/// Gives `stored`, the mesh of the run in folder `run`, the names it was stored without (ADR 1699 D6). A run that is no
/// solid one, or whose mesh has names, is left as it is.
pub(crate) fn recall(run: &Path, stored: &mut Mesh) -> Result<(), Unnamed> {
    let nameless = matches!(stored.patches(), [p] if p.name == REST) && stored.face_zones().is_empty();
    let Ok(text) = std::fs::read(run.join("case.snapshot")) else {
        return Ok(());
    };
    if !nameless || !rcfd_runner::mesh::solid_case(&text, Path::new("case.toml")) {
        return Ok(());
    }
    let rec: RunRecord =
        rcfd_project::atomic::read_json(&run.join("run.json")).map_err(|e| unnamed(format!("run.json: {e}")))?;
    if hash_bytes(&text) != rec.case_snapshot_hash {
        return Err(unnamed("the run's case.snapshot is not the one it was started with"));
    }
    let root = run.parent().and_then(Path::parent).unwrap_or(run);
    let text = String::from_utf8_lossy(&text);
    let mesh = match mesh_file(root, &rec, &text)? {
        None => read(&text, root).map_err(unnamed),
        Some((file, dir)) => read(&text, &dir).map_err(|why| Unnamed { why, file: Some(file) }),
    }?;
    let cells = Cells::of(&mesh).map_err(unnamed)?;
    let again = cells.mesh(&[]).map_err(unnamed)?;
    if again.content_hash() != stored.content_hash() {
        return Err(unnamed("the mesh made of the case now is not the one the run stored"));
    }
    let sets = sets(&mesh, &cells.place, &again);
    if sets.is_empty() {
        return Err(unnamed("its mesh has no surface sets"));
    }
    add(stored, sets.into_iter()).map_err(unnamed)
}

/// The mesh of the case `text`, whose paths start at `dir`.
fn read(text: &str, dir: &Path) -> Result<SolidMesh, String> {
    let said = |d: Vec<rcfd_api::case::Diagnostic>| {
        let first = d.first().map(|d| format!("{}: {}", d.path, d.message));
        format!("the mesh of its case does not read ({})", first.unwrap_or_default())
    };
    SolidCase::parse_toml_in(text, dir)
        .and_then(|c| c.mesh_with_sets())
        .map_err(said)
}

/// The mesh file of the run `rec`, still the one it was started with, and the folder from which its case `text` finds it;
/// `None` for a case that makes its mesh itself.
fn mesh_file(root: &Path, rec: &RunRecord, text: &str) -> Result<Option<(PathBuf, PathBuf)>, Unnamed> {
    let case: toml::Table = toml::from_str(text).map_err(|e| unnamed(format!("case.snapshot: {e}")))?;
    if case.contains_key("bodies") {
        return Err(unnamed("no hash was recorded for the mesh files of its bodies"));
    }
    let named = |dir: &Path| rcfd_runner::mesh::case_mesh(text.as_bytes(), Path::new("case.toml"), dir, &[]);
    if named(root).is_none() {
        return Ok(None);
    }
    let rel = rec.mesh.as_deref().unwrap_or_default();
    let Some(want) = rec.mesh_hash.as_deref().filter(|_| !rel.is_empty()) else {
        return Err(unnamed(
            "no hash of its mesh file was recorded at the start, so it is not known whether the file is still the same",
        ));
    };
    let file = rcfd_project::paths::resolve_in(root, rel).map_err(|_| {
        unnamed(format!(
            "its mesh file {rel} is not read: it does not lie inside the project"
        ))
    })?;
    let gone = |why: String| Unnamed {
        why,
        file: Some(file.clone()),
    };
    match rcfd_runner::mesh::mesh_hash(&file) {
        None => return Err(gone(format!("its mesh file {rel} is gone or does not read"))),
        Some(h) if h != want => return Err(gone(format!("its mesh file {rel} has changed since the run"))),
        Some(_) => {}
    }
    let real = |p: &Path| std::fs::canonicalize(p).ok();
    let own = root.join(&rec.case).parent().map(Path::to_path_buf);
    let dirs = [own, rec.case_dir.as_ref().map(PathBuf::from)];
    let dir = dirs
        .into_iter()
        .flatten()
        .find(|d| named(d).and_then(|p| real(&p)).is_some_and(|p| Some(p) == real(&file)))
        .ok_or_else(|| gone(format!("its case no longer leads to the mesh file {rel}")))?;
    Ok(Some((file, dir)))
}

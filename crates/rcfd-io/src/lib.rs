//! Mesh readers/writers and the native versioned rcfd case container.
//!
//! * [`gmsh`] - Gmsh `.msh` v2.x and v4.1, ASCII and binary (F-013); [`gmsh_solid`] reads one into a solid mesh with
//!   shells by named group and mid-edge nodes kept (F-1039, ADR 0991)
//! * [`openfoam`] - OpenFOAM `polyMesh` reader and writer (F-014)
//! * [`fluent`] - Fluent `.msh` / `.cas` reader, ASCII and binary sections, 2D and 3D (F-014, F-118)
//! * [`stl`], [`tecplot`], [`plot3d`], [`xdmf`] - interchange formats (F-119, ADR 0011)
//! * [`ensight`] - EnSight Gold case/geometry/variable export, ASCII and C Binary (F-103, ADR 0048)
//! * [`obj`], [`gltf`] - OBJ and glTF 2.0 (`.gltf`, `.glb`) surface readers with stated units and one patch per object
//!   (F-280, ADR 0184)
//! * [`nastran`] - finite-element load deck (pressure and temperature loads), [`registry`] - format list with a conformance case per format (F-237, ADR 0051)
//! * [`container`] - native case/data container (F-015)
//! * [`calculix`] - CalculiX input decks (`.inp`): nodes, C3D4 and C3D8 elements, node and element sets, element-face
//!   surfaces (F-1037, ADR 0954)
//! * [`exodus`] - Exodus II in netCDF classic and 64-bit-offset form: blocks, side sets, node sets (F-1036, ADR 0951)
//! * [`cgns`] - CGNS unstructured meshes in HDF5 form: one base, one zone, linear and polyhedral elements (F-014, ADR 1214)
//! * [`cgns_write`] - CGNS unstructured mesh export in HDF5 form, on a minimal HDF5 writer (F-103, ADR 1216)
//! * [`hdf5`] - read-only HDF5, the core of the format: superblocks 0 to 3, groups, compact and contiguous data (F-014, ADR 1211)
//! * [`native_mesh`] - native region-annotated mesh file `.rcfdmesh` in that container (F-1087, ADR 0944)
//! * [`engine_data`] - the EPA test data package of the Honda L15B7 engine, as fetched (F-1526, ADR 1632)
//! * [`region_roles`] - ground-truth region roles of an evaluation set, a scorer and the name-guess baseline (F-1022, ADR 0935)
//! * [`recipe`] - mesh recipes: a source mesh by path and hash and region-defining steps (F-1027, ADR 0946)
//!
//! All formats are implemented from their public documentation.

pub mod calculix;
pub mod cases;
pub mod cgns;
pub mod cgns_write;
pub mod common;
pub mod container;
pub mod datapack;
pub mod engine_data;
pub mod ensight;
pub mod exodus;
pub mod fluent;
pub mod gltf;
pub mod gmsh;
pub mod gmsh_solid;
pub mod guard;
pub mod hdf5;
pub mod nastran;
pub mod native_mesh;
pub mod obj;
pub mod openfoam;
pub mod plot3d;
pub mod recipe;
pub mod region_roles;
pub mod registry;
pub mod stl;
pub mod tecplot;
pub mod vtk;
pub mod xdmf;

/// Read a `.msh` file of either family: Fluent (starts with a parenthesis) or Gmsh (`$MeshFormat`).
/// The second value lists non-fatal notes, for example Fluent sections that were skipped.
pub fn read_msh_with_notes(path: impl AsRef<std::path::Path>) -> rcfd_core::Result<(rcfd_mesh::Mesh, Vec<String>)> {
    read_msh_keeping(path, &mut None)
}

/// [`read_msh_with_notes`], keeping a mesh that `Mesh::validate` refuses in `failed` (`Mesh::from_topology_keeping`; ADR 1298 D4).
pub fn read_msh_keeping(
    path: impl AsRef<std::path::Path>,
    failed: &mut Option<rcfd_mesh::mesh::MeshTopology>,
) -> rcfd_core::Result<(rcfd_mesh::Mesh, Vec<String>)> {
    read_msh_with_dropped(path, failed).map(|(m, notes, _)| (m, notes))
}

/// [`read_msh_keeping`], with the elements of a Fluent file that are not in the mesh, counted by kind (ADR 1339; always empty for
/// a Gmsh file).
#[allow(clippy::type_complexity)]
pub fn read_msh_with_dropped(
    path: impl AsRef<std::path::Path>,
    failed: &mut Option<rcfd_mesh::mesh::MeshTopology>,
) -> rcfd_core::Result<(rcfd_mesh::Mesh, Vec<String>, Vec<(String, usize)>)> {
    let path = path.as_ref();
    let bytes = std::fs::read(path)?;
    let first = bytes.iter().copied().find(|b| !b.is_ascii_whitespace());
    if first == Some(b'(') || bytes.starts_with(&[0x1f, 0x8b]) || bytes.starts_with(b"\x89HDF") {
        let (mesh, rep) = fluent::read_bytes_keeping(&bytes, &fluent::Options::default(), failed)?;
        let mut notes = Vec::new();
        if rep.dimension == 2 {
            notes.push("Fluent 2D mesh extruded to one layer of depth 1 (frontAndBack empty patch)".to_string());
        }
        if !rep.ignored_sections.is_empty() {
            let list: Vec<String> = rep.ignored_sections.iter().map(|(i, n)| format!("{i} x{n}")).collect();
            notes.push(format!("Fluent sections not read: {}", list.join(", ")));
        }
        Ok((mesh, notes, rep.dropped))
    } else {
        gmsh::read_file_keeping(path, failed).map(|(m, r)| (m, r.notes, Vec::new()))
    }
}

/// Read a `.msh` file of either family (see [`read_msh_with_notes`]).
pub fn read_msh_file(path: impl AsRef<std::path::Path>) -> rcfd_core::Result<rcfd_mesh::Mesh> {
    read_msh_with_notes(path).map(|(m, _)| m)
}

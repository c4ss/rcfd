//! The base lattice that a built `cavity_2d`, `box_2d` or `box_3d` records in its mesh file, and what `[mesh.adapt]` makes of
//! it (F-1095, ADR 1364).
//!
//! `build_mesh` writes the lattice (`provided/lattice`). An adaptive case on the file takes the lattice of the recorded
//! recipe; the section must say the same, and the case's mesh must be the one the recipe builds. Nothing of the record is
//! used unchecked. A run changes its mesh in memory only, so the record stays that of the mesh in the file.

use crate::case::{Case, Diagnostic};
use rcfd_io::native_mesh::{mesh_differences, read_lattice, Lattice};
use serde_json::{json, Map, Value};

/// The record of a generator case: the base lattice with `max_level` 0, since how far a run refines is the case's
/// `mesh.adapt.max_level`. `None` for a mesh that the generator path does not adapt.
pub fn of_generator(case: &Case) -> Option<Lattice> {
    crate::sim::generator_lattice(case)
}

/// The recipe, as a generator case, behind the lattice of `case`'s mesh file, or what the file lacks or records wrongly.
pub(crate) fn of_file(case: &Case) -> Result<Case, String> {
    let file = case.get("mesh.file").ok();
    let file = file.as_ref().and_then(Value::as_str).unwrap_or_default();
    let got = crate::built::file_of(case).and_then(read_lattice).flatten().ok_or_else(|| {
        format!(
            "mesh.file = \"{file}\" holds no section 'provided/lattice' {}",
            again(case).unwrap_or_else(|| "(build_mesh writes it for cavity_2d, for a uniform box_2d without wall layers or a periodic side, and for box_3d of section box)".into())
        )
    })?;
    let no_recipe = || {
        format!("mesh.file = \"{file}\" holds no build recipe of cavity_2d, box_2d or box_3d with its counts, so its lattice cannot be built again")
    };
    let recipe = crate::built::of(case).ok_or_else(no_recipe)?.case;
    let want = of_generator(&recipe).ok_or_else(no_recipe)?;
    match differing(&got, &want) {
        Some(field) => Err(format!(
            "the lattice of mesh.file = \"{file}\" does not fit its recipe: 'provided/lattice' records {field} than the recipe builds"
        )),
        None => Ok(recipe),
    }
}

/// How to build the file again with its lattice: the `build_mesh` call of its recipe, for a file that a build before F-1095
/// wrote (ADR 1364, amendment 2). `None` where the recipe's mesh has no lattice.
fn again(case: &Case) -> Option<String> {
    let built = crate::built::of(case)?;
    of_generator(&built.case)?;
    let given = built.params.iter().filter(|(_, v)| v["default"] != true);
    let params: Map<String, Value> = given.map(|(k, v)| (k.clone(), v["value"].clone())).collect();
    let call = json!({"family": built.family, "params": params});
    Some(format!("because it was built before build_mesh recorded the lattice; build it again under another name with build_mesh {call} and give the new file as mesh.file"))
}

/// The case's mesh, as its run reads the file, against the mesh of `recipe`: the first difference.
pub(crate) fn mesh_fits(case: &Case, recipe: &Case) -> Result<(), Vec<Diagnostic>> {
    let mesh = crate::sim::build_mesh(case)?;
    let want = crate::sim::build_mesh(recipe)?;
    match mesh_differences(&mesh, &want).first() {
        Some(first) => Err(vec![refused(&format!(
            "the case's mesh is not the one that the file's recipe builds, bit for bit ({first}); a scaled, paired, adapted or otherwise changed mesh does not have that lattice"
        ))]),
        None => Ok(()),
    }
}

/// The refusal of a mesh file under `[mesh.adapt]` (ADR 1364 D4).
pub(crate) fn refused(why: &str) -> Diagnostic {
    Diagnostic {
        path: "mesh.source".into(),
        line: None,
        message: format!("a mesh file is not available with [mesh.adapt] unless it provides its base lattice: {why}"),
    }
}

/// The first field in which two lattices differ, coordinates by their bits.
fn differing(a: &Lattice, b: &Lattice) -> Option<String> {
    let bits = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
    for (axis, name) in ["x", "y", "z"].iter().enumerate() {
        if bits(&a.coords[axis]) != bits(&b.coords[axis]) {
            return Some(format!("other coordinates along {name} (coords)"));
        }
    }
    if a.axes != b.axes {
        return Some(format!("other refined axes (axes = {:?})", a.axes));
    }
    if a.max_level != b.max_level {
        return Some(format!("another level (max_level = {})", a.max_level));
    }
    let side = ["xmin", "xmax", "ymin", "ymax", "zmin", "zmax"];
    (0..6).find(|i| a.patches[*i] != b.patches[*i]).map(|i| {
        let (name, kind) = &a.patches[i];
        format!("another patch at the side {} (patches: '{name}', {kind:?})", side[i])
    })
}

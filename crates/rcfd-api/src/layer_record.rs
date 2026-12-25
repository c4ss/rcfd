//! The layer stack that a built `box_3d` records in its mesh file, and what layering makes of it (F-1094, ADR 1361).
//!
//! `build_mesh` writes the stack (`provided/layer_stack`) with its axis, its number of layers and its piston patch
//! (`provided/layering`). A layering case on the file takes the stack of the recorded recipe; the two sections must say the
//! same, and `dynmesh` compares the rebuilt mesh with the case's. Nothing of the record is used unchecked.

use crate::case::{Case, Diagnostic};
use rcfd_io::native_mesh::{read_layer_stack, LayerStackRecord, LAYERING};
use rcfd_mesh::layering::{ExtrudedStack, LayerStack};
use serde_json::{json, Value};

/// What a file with a layer stack records.
#[derive(Debug, Clone, PartialEq)]
pub struct LayerRecord {
    /// The section `provided/layer_stack`.
    pub stack: LayerStackRecord,
    /// The section `provided/layering`: `{"axis", "layers", "piston_patch"}`.
    pub layering: Value,
}

/// The record of a generator case: `None` for another generator than `box_3d` and for a box of one layer, which has no
/// stack.
pub fn of_generator(case: &Case) -> Result<Option<LayerRecord>, Vec<Diagnostic>> {
    let layers = case.get("mesh.nx").ok().and_then(|v| v.as_i64()).unwrap_or(0);
    let generator = case.get("mesh.generator").ok();
    if generator.as_ref().and_then(Value::as_str) != Some("box_3d") || layers < 2 {
        return Ok(None);
    }
    Ok(Some(LayerRecord {
        stack: crate::dynmesh::layer_stack(case)?,
        layering: json!({"axis": "x", "layers": layers, "piston_patch": "xmax"}),
    }))
}

/// The recipe, as a generator case, behind the layer stack of `case`'s mesh file, or what the file lacks or records
/// wrongly.
pub fn of_file(case: &Case) -> Result<Case, String> {
    let file = case.get("mesh.file").ok();
    let file = file.as_ref().and_then(Value::as_str).unwrap_or_default();
    let (stack, layering) = crate::built::file_of(case)
        .and_then(read_layer_stack)
        .unwrap_or_default();
    let missing = |section: &str| {
        format!(
            "mesh.file = \"{file}\" holds no section '{section}' (build_mesh writes it for the family box_3d with at least 2 layers)"
        )
    };
    let stack = stack.ok_or_else(|| missing("provided/layer_stack"))?;
    let layering = layering.ok_or_else(|| missing(LAYERING))?;
    let no_recipe = || {
        format!("mesh.file = \"{file}\" holds no build recipe of the family box_3d with its counts, so its layer stack cannot be built again")
    };
    let recipe = crate::built::of(case)
        .filter(|b| b.family == "box_3d")
        .ok_or_else(no_recipe)?
        .case;
    let want = of_generator(&recipe).ok().flatten().ok_or_else(no_recipe)?;
    let unfit = |what: String| format!("the layer stack of mesh.file = \"{file}\" does not fit its recipe: {what}");
    let got: Value = serde_json::from_slice(&layering).unwrap_or_default();
    for key in ["axis", "layers", "piston_patch"] {
        if got[key] != want.layering[key] {
            return Err(unfit(format!(
                "'{LAYERING}' records {key} = {}, the recipe builds {}",
                got[key], want.layering[key]
            )));
        }
    }
    if let Some(field) = differing(&stack, &want.stack) {
        return Err(unfit(format!(
            "'provided/layer_stack' records another {field} than the recipe builds"
        )));
    }
    Ok(recipe)
}

/// The first field in which two stacks differ, by bits.
fn differing(a: &LayerStackRecord, b: &LayerStackRecord) -> Option<&'static str> {
    let bits = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
    let heights = |xs: (&[f64], &[f64]), h: [[f64; 3]; 2]| {
        if bits(xs.0) != bits(xs.1) {
            return Some("set of layer planes (xs)");
        }
        (bits(&h[0]) != bits(&h[1])).then_some("layer height or threshold (h0, a_min, a_max)")
    };
    match (a, b) {
        (LayerStackRecord::Planar(a), LayerStackRecord::Planar(b)) => {
            let h = |s: &LayerStack| [s.h0, s.a_min, s.a_max];
            heights((&a.xs[..], &b.xs[..]), [h(a), h(b)])
                .or_else(|| (a.cross != b.cross || bits(&a.size) != bits(&b.size)).then_some("cross-section"))
        }
        (LayerStackRecord::Extruded(a), LayerStackRecord::Extruded(b)) => {
            let h = |s: &ExtrudedStack| [s.h0, s.a_min, s.a_max];
            heights((&a.xs[..], &b.xs[..]), [h(a), h(b)])
                .or_else(|| (a.section != b.section).then_some("cross-section"))
        }
        _ => Some("form (planar or extruded)"),
    }
}

//! The table of the layers at each wall for the replies and for `rcfd check-mesh` (F-1846, ADR 1902 D3).

use rcfd_api::case::Case;
use rcfd_io::native_mesh::NativeMesh;
use rcfd_mesh::boundary_layers::WallLayers;
use rcfd_mesh::layer_table::{layers_by_group, GroupLayers, Spread, STEPS};
use rcfd_mesh::Mesh;
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::path::Path;

/// The most groups in a reply.
const MAX_GROUPS: usize = 20;

/// What the layers over `g` came to.
pub(crate) fn reached(g: &GroupLayers) -> Value {
    let spread = |s: &Spread| json!({"least": s.least, "tenth": s.tenth, "middle": s.middle, "largest": s.largest});
    let over = |i: usize| {
        let within = g.free.over_box[i].map(|[min, max]| json!({"min": min, "max": max}));
        json!({"area": g.free.over[i], "share": g.free.over[i] / g.area, "box": within})
    };
    json!({"wanted": g.wanted, "height": spread(&g.height), "layers": spread(&g.layers), "area": g.area,
        "without": g.without, "below_half": g.below_half, "lowest": g.lowest,
        "free_over_last": {"middle": g.free.middle, "largest": g.free.largest, "place": g.free.place, "above": g.free.above,
            "over_5": over(0), "over_10": over(1)}})
}

/// The height of all layers asked for at each group of a mesh that `build_mesh` made with layers, from its recipe.
pub fn wanted(recipe: &Value) -> BTreeMap<String, f64> {
    let steps = recipe["steps"].as_array().map_or(&[][..], Vec::as_slice);
    let groups = steps
        .iter()
        .filter_map(|s| s["params"]["layers"]["value"].as_object())
        .flatten();
    let total = |w: &Value| {
        let stack = WallLayers {
            first: w["first"].as_f64()?,
            growth: w["growth"].as_f64()?,
            count: usize::try_from(w["count"].as_u64()?).ok()?,
        };
        Some(stack.total())
    };
    groups.filter_map(|(k, w)| Some((k.clone(), total(w)?))).collect()
}

/// [`wanted`] of a native mesh, with the lengths times `scale`.
pub(crate) fn wanted_of(nm: &NativeMesh, scale: f64) -> BTreeMap<String, f64> {
    let all = nm.recipe.as_ref().map(wanted).unwrap_or_default();
    all.into_iter().map(|(k, h)| (k, h * scale)).collect()
}

/// [`wanted`] of the mesh file `path`; empty for a file that is not native or does not say.
pub fn wanted_of_file(path: &Path, scale: f64) -> BTreeMap<String, f64> {
    let native = path.extension().is_some_and(|e| e == rcfd_io::native_mesh::EXTENSION);
    let read = native.then(|| rcfd_io::native_mesh::read_file(path).ok()).flatten();
    read.map(|nm| wanted_of(&nm, scale)).unwrap_or_default()
}

/// The number that `case` multiplies the lengths of its mesh file with.
pub(crate) fn scale(case: &Case) -> f64 {
    case.get("mesh.scale").ok().and_then(|v| v.as_f64()).unwrap_or(1.0)
}

/// [`wanted`] of the mesh file that `case` names, in the lengths of the case.
pub fn wanted_of_case(case: &Case) -> BTreeMap<String, f64> {
    let text = |k: &str| case.get(k).ok().and_then(|v| v.as_str().map(String::from));
    match (text("mesh.source").as_deref(), text("mesh.file")) {
        (Some("file"), Some(file)) => wanted_of_file(&case.base_dir.join(file), scale(case)),
        _ => BTreeMap::new(),
    }
}

/// The table of `mesh`; `wanted` is asked only if there are layers.
fn table(mesh: &Mesh, wanted: impl FnOnce() -> BTreeMap<String, f64>) -> Vec<GroupLayers> {
    let all = layers_by_group(mesh, &BTreeMap::new());
    let wanted = if all.is_empty() { BTreeMap::new() } else { wanted() };
    if wanted.is_empty() {
        return all;
    }
    layers_by_group(mesh, &wanted)
}

/// The table of `mesh` for a reply, `None` without layers.
pub fn layers(mesh: &Mesh, wanted: impl FnOnce() -> BTreeMap<String, f64>) -> Option<Value> {
    let all = table(mesh, wanted);
    if all.is_empty() {
        return None;
    }
    let groups: Map<String, Value> = all
        .iter()
        .take(MAX_GROUPS)
        .map(|g| (g.name.clone(), reached(g)))
        .collect();
    let warnings: Vec<String> = all.iter().take(MAX_GROUPS).flat_map(GroupLayers::warnings).collect();
    let mut v = json!({"groups": groups});
    if !warnings.is_empty() {
        v["warnings"] = json!(warnings);
    }
    if all.len() > MAX_GROUPS {
        v["groups_omitted"] = json!(all.len() - MAX_GROUPS);
    }
    Some(v)
}

/// The table as lines of text.
pub fn lines(mesh: &Mesh, wanted: impl FnOnce() -> BTreeMap<String, f64>) -> Vec<String> {
    let all = table(mesh, wanted);
    let mut out = Vec::new();
    let over = |g: &GroupLayers| {
        let at = |p: [f64; 3]| format!("({:.3e}, {:.3e}, {:.3e})", p[0], p[1], p[2]);
        let of = |((x, a), b): ((f64, f64), Option<[[f64; 3]; 2]>)| {
            let within = b.map_or(String::new(), |[min, max]| {
                format!(", all between {} and {}", at(min), at(max))
            });
            format!(
                "more than {x} over {:.1} % of the area ({a:.3e}{within})",
                100.0 * a / g.area
            )
        };
        STEPS
            .into_iter()
            .zip(g.free.over)
            .zip(g.free.over_box)
            .map(of)
            .collect::<Vec<_>>()
            .join(", ")
    };
    for g in &all {
        let spread = |s: &Spread, f: fn(f64) -> String| [s.least, s.tenth, s.middle, s.largest].map(f).join(" / ");
        let asked = g.wanted.map_or(String::new(), |w| format!(" of {w:.3e} asked"));
        out.push(format!(
            "layers at '{}': height {}{asked}, number {} (least / tenth / middle / largest by area); free cell over the last \
             layer {:.1} in the middle, {:.1} at most, {}",
            g.name,
            spread(&g.height, |x| format!("{x:.3e}")),
            spread(&g.layers, |x| format!("{x}")),
            g.free.middle,
            g.free.largest,
            over(g)
        ));
    }
    out.extend(
        all.iter()
            .flat_map(GroupLayers::warnings)
            .map(|w| format!("warning: layers: {w}")),
    );
    out
}

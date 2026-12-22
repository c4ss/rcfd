//! What a case's mesh file says of a rotor (F-1100, ADR 1366): the build family of its recipe, or a rotor cell zone together
//! with a rotational periodic pair. The canvas's flow category reads it; nothing of a run does.

use crate::case::Case;
use rcfd_io::native_mesh::{has_magic, read_recipe, read_regions};
use rcfd_mesh::Patch;
use serde_json::Value;
use std::io::Read;
use std::path::{Path, PathBuf};

/// The build family that is a rotor passage by itself.
const FAMILY: &str = "axial_fan_sector";

/// Why `case`'s mesh file makes it a rotor's flow, naming the region (D5). `None` for a generator, for a file without such
/// regions, and for a file that is missing, does not read or lies outside the case's sandbox (D7).
pub fn of_mesh_file(case: &Case) -> Option<String> {
    let path = file(case)?;
    let region =
        region(case, &path).map(|(zone, a, b)| format!("the cell zone {zone} with the rotational pair {a} / {b}"));
    if records_family(&path) {
        let at = region.map(|r| format!(": {r}")).unwrap_or_default();
        return Some(format!("mesh.file records the family {FAMILY}{at}"));
    }
    region.map(|r| format!("mesh.file provides {r}"))
}

fn text(case: &Case, path: &str) -> String {
    let v = case.get(path).ok();
    v.as_ref().and_then(Value::as_str).unwrap_or_default().to_string()
}

fn file(case: &Case) -> Option<PathBuf> {
    let name = text(case, "mesh.file");
    if text(case, "mesh.source") != "file" || name.is_empty() {
        return None;
    }
    if let Some(root) = &case.sandbox {
        if crate::case::outside_sandbox(root, &case.base_dir, &name).is_some() {
            return None;
        }
    }
    // `join` keeps an absolute file as it is
    let path = case.base_dir.join(name);
    path.exists().then_some(path)
}

/// D4: the recipe is one build of the fan family.
fn records_family(path: &Path) -> bool {
    let Some((recipe, _)) = read_recipe(path) else {
        return false;
    };
    let step = &recipe["steps"][0];
    recipe["form"] == 1
        && recipe["steps"].as_array().is_some_and(|s| s.len() == 1)
        && step["kind"] == "build"
        && step["family"] == FAMILY
}

/// D2, D3: the first rotor zone and the first rotational pair of the case's mesh.
fn region(case: &Case, path: &Path) -> Option<(String, String, String)> {
    let named = case_pairs(case);
    let (patches, zones) = if has_magic(path) {
        read_regions(path)?
    } else if !named.is_empty() || rcfd_io::recipe::is_recipe(path) || is_gmsh(path) {
        let mesh = crate::sim::build_mesh(case).ok()?;
        let zones = mesh.cell_zones().iter().map(|z| (z.name.clone(), z.ids.len()));
        (mesh.patches().to_vec(), zones.collect())
    } else {
        return None;
    };
    let excluded = crate::mesh_exclude::zones(case);
    let (zone, _) = zones
        .into_iter()
        .find(|(name, cells)| *cells > 0 && is_rotor(name) && !excluded.contains(name))?;
    let (a, b) = of_file(&patches).or_else(|| {
        let has = |name: &str| patches.iter().any(|p| p.name == name);
        named.into_iter().find(|(a, b)| has(a) && has(b))
    })?;
    Some((zone, a, b))
}

/// The word `rotor` in a zone's name, split where no letter stands.
fn is_rotor(name: &str) -> bool {
    name.split(|c: char| !c.is_alphabetic())
        .any(|word| word.eq_ignore_ascii_case("rotor"))
}

fn of_file(patches: &[Patch]) -> Option<(String, String)> {
    patches
        .iter()
        .filter(|p| p.rotation.is_some())
        .find_map(|p| Some((p.name.clone(), p.periodic_with.clone()?)))
}

/// The rotational entries of `mesh.periodic_pairs`.
fn case_pairs(case: &Case) -> Vec<(String, String)> {
    use crate::periodic_pairs::{names, TABLE};
    names(case)
        .iter()
        .map(|n| format!("{TABLE}.{n}"))
        .filter(|at| text(case, &format!("{at}.type")) == "rotational")
        .map(|at| (text(case, &format!("{at}.a")), text(case, &format!("{at}.b"))))
        .collect()
}

/// A Gmsh file, the one format beside the native one that can hold a rotational pair.
fn is_gmsh(path: &Path) -> bool {
    let mut head = [0u8; 11];
    let read = std::fs::File::open(path).and_then(|mut f| f.read_exact(&mut head));
    read.is_ok() && &head == b"$MeshFormat"
}

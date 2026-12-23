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
    let region = region(case, &path);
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

/// D2, D3: the first rotor zone and the first rotational pair of the case's mesh, with where the pair is from.
fn region(case: &Case, path: &Path) -> Option<String> {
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
    let has = |name: &str| patches.iter().any(|p| p.name == name);
    let pair = of_file(&patches, &named).or_else(|| named.into_iter().find(|p| has(&p.a) && has(&p.b)))?;
    Some(format!(
        "the cell zone {zone} with the rotational pair {} / {} of {}",
        pair.a, pair.b, pair.from
    ))
}

/// The word `rotor` in a zone's name, split where no letter stands.
fn is_rotor(name: &str) -> bool {
    name.split(|c: char| !c.is_alphabetic())
        .any(|word| word.eq_ignore_ascii_case("rotor"))
}

/// A rotational pair: its patches, and the file or the entry of the case that makes it.
struct Pair {
    a: String,
    b: String,
    from: String,
}

/// The first pair of the file. A mesh built as the run builds it also has the pairs of the case; those are `named`, and no
/// patch is in both, because `mesh.periodic_pairs` refuses a patch that the file pairs.
fn of_file(patches: &[Patch], named: &[Pair]) -> Option<Pair> {
    let of_case = |name: &String| named.iter().any(|p| p.a == *name || p.b == *name);
    let mut own = patches.iter().filter(|p| p.rotation.is_some() && !of_case(&p.name));
    own.find_map(|p| {
        Some(Pair {
            a: p.name.clone(),
            b: p.periodic_with.clone()?,
            from: "the file".into(),
        })
    })
}

/// The rotational entries of `mesh.periodic_pairs`.
fn case_pairs(case: &Case) -> Vec<Pair> {
    use crate::periodic_pairs::{names, TABLE};
    names(case)
        .iter()
        .map(|n| format!("{TABLE}.{n}"))
        .filter(|at| text(case, &format!("{at}.type")) == "rotational")
        .map(|at| Pair {
            a: text(case, &format!("{at}.a")),
            b: text(case, &format!("{at}.b")),
            from: at,
        })
        .collect()
}

/// A Gmsh file, the one format beside the native one that can hold a rotational pair.
fn is_gmsh(path: &Path) -> bool {
    let mut head = [0u8; 11];
    let read = std::fs::File::open(path).and_then(|mut f| f.read_exact(&mut head));
    read.is_ok() && &head == b"$MeshFormat"
}

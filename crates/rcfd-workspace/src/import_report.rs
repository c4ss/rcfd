//! What `import_mesh` records beside an imported mesh (F-1024, ADR 0990): the length unit, the census of a Gmsh file's
//! elements and the import warnings, and the sidecar `meshes/<name>.import.json` that holds them with the region
//! inventory of `inspect_mesh`.
//!
//! The census (ADR 0990 D3) is a second pass over a Gmsh file's bytes in the layout the reader of `rcfd_io::gmsh` parses
//! (MSH 2.2 and 4.1, ASCII and binary): elements by type, elements in no physical group, and the `$PhysicalNames`
//! entries. The reader is not changed; an element is dropped when its type is neither a cell nor a surface of the reader's
//! classification (lines and points). The warnings (ADR 0990 D4) are counts over that census and the mesh's region names.

use crate::text_len;
use rcfd_mesh::Mesh;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

/// The values of `length_unit` (ADR 0990 D1).
pub const LENGTH_UNITS: [&str; 5] = ["m", "cm", "mm", "in", "unknown"];
/// The unit of an import that names none.
pub const DEFAULT_LENGTH_UNIT: &str = "unknown";
/// What `import_mesh` and `new_case` say of a mesh whose unit is not stated (F-1685, ADR 1769 D4).
pub const UNIT_HINT: &str =
    "the unit of the mesh's coordinates is not stated, and start_run refuses a case with this mesh \
    until the case says it: write mesh.scale (1 for metres, 0.001 for millimetres)";
/// The suffix of a sidecar's file name.
pub const SIDECAR_SUFFIX: &str = ".import.json";

/// Element types the reader reads as cells.
const CELL_TYPES: [i64; 11] = [4, 5, 6, 7, 11, 12, 13, 14, 17, 18, 19];
/// Element types the reader reads as surfaces.
const SURFACE_TYPES: [i64; 5] = [2, 3, 9, 10, 16];

/// The census of a Gmsh file's elements.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Census {
    /// The format version of `$MeshFormat`.
    pub version: f64,
    /// Elements by type.
    pub by_type: BTreeMap<i64, usize>,
    /// Elements in no physical group.
    pub untagged: usize,
    /// The `$PhysicalNames` entries as (dimension, name), in file order.
    pub names: Vec<(i64, String)>,
}

impl Census {
    /// Every element of the file.
    pub fn total(&self) -> usize {
        self.by_type.values().sum()
    }
    /// Elements read as cells.
    pub fn cells(&self) -> usize {
        self.count(|t| CELL_TYPES.contains(&t))
    }
    /// Elements the reader drops, by type.
    pub fn dropped(&self) -> BTreeMap<i64, usize> {
        self.by_type
            .iter()
            .filter(|(t, _)| !CELL_TYPES.contains(t) && !SURFACE_TYPES.contains(t))
            .map(|(t, n)| (*t, *n))
            .collect()
    }
    fn count(&self, f: impl Fn(i64) -> bool) -> usize {
        self.by_type.iter().filter(|(t, _)| f(**t)).map(|(_, n)| n).sum()
    }
}

struct Scan<'a> {
    data: &'a [u8],
    pos: usize,
    binary: bool,
    big_endian: bool,
}

fn fail<T>(m: impl Into<String>) -> Result<T, String> {
    Err(m.into())
}

impl Scan<'_> {
    fn token(&mut self) -> Result<String, String> {
        while self.pos < self.data.len() && self.data[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
        let s = self.pos;
        while self.pos < self.data.len() && !self.data[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
        if s == self.pos {
            return fail("unexpected end of file");
        }
        Ok(String::from_utf8_lossy(&self.data[s..self.pos]).into_owned())
    }
    fn line_rest(&mut self) -> String {
        while self.pos < self.data.len() && (self.data[self.pos] == b' ' || self.data[self.pos] == b'\t') {
            self.pos += 1;
        }
        let s = self.pos;
        while self.pos < self.data.len() && self.data[self.pos] != b'\n' {
            self.pos += 1;
        }
        String::from_utf8_lossy(&self.data[s..self.pos])
            .trim_end_matches('\r')
            .to_string()
    }
    fn skip_newline(&mut self) {
        if self.data.get(self.pos) == Some(&b'\r') {
            self.pos += 1;
        }
        if self.data.get(self.pos) == Some(&b'\n') {
            self.pos += 1;
        }
    }
    fn bytes<const N: usize>(&mut self) -> Result<[u8; N], String> {
        if self.pos + N > self.data.len() {
            return fail("unexpected end of binary data");
        }
        let mut b = [0u8; N];
        b.copy_from_slice(&self.data[self.pos..self.pos + N]);
        self.pos += N;
        if self.big_endian {
            b.reverse();
        }
        Ok(b)
    }
    fn int(&mut self) -> Result<i64, String> {
        if self.binary {
            Ok(i64::from(i32::from_le_bytes(self.bytes::<4>()?)))
        } else {
            let t = self.token()?;
            t.parse().map_err(|_| format!("expected integer, got '{t}'"))
        }
    }
    fn size(&mut self) -> Result<usize, String> {
        if self.binary {
            Ok(u64::from_le_bytes(self.bytes::<8>()?) as usize)
        } else {
            let t = self.token()?;
            t.parse().map_err(|_| format!("expected unsigned integer, got '{t}'"))
        }
    }
    fn float(&mut self) -> Result<(), String> {
        if self.binary {
            self.bytes::<8>().map(|_| ())
        } else {
            self.token().map(|_| ())
        }
    }
    fn end(&mut self, name: &str) -> Result<(), String> {
        let marker = format!("$End{name}");
        let hay = &self.data[self.pos..];
        match hay.windows(marker.len()).position(|w| w == marker.as_bytes()) {
            Some(i) => {
                self.pos += i + marker.len();
                Ok(())
            }
            None => fail(format!("missing {marker}")),
        }
    }
}

/// Nodes of an element type, as the reader's table.
fn nodes_per_type(t: i64) -> Option<usize> {
    Some(match t {
        1 => 2,
        2 => 3,
        3 => 4,
        4 => 4,
        5 => 8,
        6 => 6,
        7 => 5,
        8 => 3,
        9 => 6,
        10 => 9,
        11 => 10,
        12 => 27,
        13 => 18,
        14 => 14,
        15 => 1,
        16 => 8,
        17 => 20,
        18 => 15,
        19 => 13,
        _ => return None,
    })
}

/// The census of a Gmsh file held in `data` (ADR 0990 D3).
pub fn census(data: &[u8]) -> Result<Census, String> {
    let mut r = Scan {
        data,
        pos: 0,
        binary: false,
        big_endian: false,
    };
    let mut c = Census::default();
    // (dim, entity) -> has a physical tag (4.1)
    let mut grouped: BTreeMap<(i64, i64), bool> = BTreeMap::new();
    while let Ok(tok) = r.token() {
        match tok.as_str() {
            "$MeshFormat" => {
                let v = r.token()?;
                c.version = v.parse().map_err(|_| format!("bad version '{v}'"))?;
                let ft: i64 = r.token()?.parse().map_err(|_| "bad file-type".to_string())?;
                r.token()?;
                r.binary = ft == 1;
                if r.binary {
                    r.skip_newline();
                    let one = r.bytes::<4>()?;
                    r.big_endian = match (i32::from_le_bytes(one), i32::from_be_bytes(one)) {
                        (1, _) => false,
                        (_, 1) => true,
                        _ => return fail("bad binary endianness marker"),
                    };
                }
                r.end("MeshFormat")?;
            }
            "$PhysicalNames" => {
                let n: usize = r.token()?.parse().map_err(|_| "bad PhysicalNames count".to_string())?;
                for _ in 0..n {
                    let dim: i64 = r.token()?.parse().map_err(|_| "bad physical dim".to_string())?;
                    r.token()?;
                    let name = r.line_rest();
                    c.names.push((dim, name.trim().trim_matches('"').to_string()));
                }
                r.end("PhysicalNames")?;
            }
            "$Entities" if c.version >= 4.0 => {
                entities(&mut r, &mut grouped)?;
                r.end("Entities")?;
            }
            "$Elements" => {
                if c.version >= 4.0 {
                    elements_v4(&mut r, &grouped, &mut c)?;
                } else {
                    elements_v2(&mut r, &mut c)?;
                }
                r.end("Elements")?;
            }
            t if t.starts_with("$End") => {}
            t if t.starts_with('$') => r.end(&t[1..])?,
            other => return fail(format!("unexpected token '{other}'")),
        }
    }
    if c.version == 0.0 {
        return fail("missing $MeshFormat");
    }
    Ok(c)
}

fn entities(r: &mut Scan, grouped: &mut BTreeMap<(i64, i64), bool>) -> Result<(), String> {
    if r.binary {
        r.skip_newline();
    }
    let counts = [r.size()?, r.size()?, r.size()?, r.size()?];
    for (dim, &n) in counts.iter().enumerate() {
        for _ in 0..n {
            let tag = r.int()?;
            for _ in 0..if dim == 0 { 3 } else { 6 } {
                r.float()?;
            }
            let np = r.size()?;
            let mut any = false;
            for _ in 0..np {
                any |= r.int()? != 0;
            }
            if dim > 0 {
                for _ in 0..r.size()? {
                    r.int()?;
                }
            }
            grouped.insert((dim as i64, tag), any);
        }
    }
    Ok(())
}

fn elements_v2(r: &mut Scan, c: &mut Census) -> Result<(), String> {
    let n: usize = r.token()?.parse().map_err(|_| "bad element count".to_string())?;
    let add = |c: &mut Census, etype: i64, phys: i64| {
        *c.by_type.entry(etype).or_default() += 1;
        if phys == 0 {
            c.untagged += 1;
        }
    };
    if r.binary {
        r.skip_newline();
        let mut done = 0;
        while done < n {
            let etype = r.int()?;
            let num = r.int()? as usize;
            let ntags = r.int()? as usize;
            let nn = nodes_per_type(etype).ok_or_else(|| format!("unknown element type {etype}"))?;
            for _ in 0..num {
                r.int()?;
                let mut first = 0;
                for k in 0..ntags {
                    let t = r.int()?;
                    if k == 0 {
                        first = t;
                    }
                }
                for _ in 0..nn {
                    r.int()?;
                }
                add(c, etype, first);
            }
            done += num;
        }
    } else {
        for _ in 0..n {
            r.int()?;
            let etype = r.int()?;
            let ntags = r.int()? as usize;
            let nn = nodes_per_type(etype).ok_or_else(|| format!("unknown element type {etype}"))?;
            let mut first = 0;
            for k in 0..ntags {
                let t = r.int()?;
                if k == 0 {
                    first = t;
                }
            }
            for _ in 0..nn {
                r.int()?;
            }
            add(c, etype, first);
        }
    }
    Ok(())
}

fn elements_v4(r: &mut Scan, grouped: &BTreeMap<(i64, i64), bool>, c: &mut Census) -> Result<(), String> {
    if r.binary {
        r.skip_newline();
    }
    let blocks = r.size()?;
    for _ in 0..3 {
        r.size()?;
    }
    for _ in 0..blocks {
        let dim = r.int()?;
        let entity = r.int()?;
        let etype = r.int()?;
        let n = r.size()?;
        let nn = nodes_per_type(etype).ok_or_else(|| format!("unknown element type {etype}"))?;
        for _ in 0..n * (nn + 1) {
            r.size()?;
        }
        *c.by_type.entry(etype).or_default() += n;
        if !grouped.get(&(dim, entity)).copied().unwrap_or(false) {
            c.untagged += n;
        }
    }
    Ok(())
}

/// The fallback name `entity_<d>_<t>` of an unnamed Gmsh entity, as (d, t).
fn fallback(name: &str) -> Option<(i64, i64)> {
    let rest = name.strip_prefix("entity_")?;
    let (d, t) = rest.split_once('_')?;
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    if !digits(d) || !digits(t) {
        return None;
    }
    Some((d.parse().ok()?, t.parse().ok()?))
}

/// A warning for each group of `mesh` that is nearly plane (ADR 1805 D10).
pub fn nearly_plane(mesh: &Mesh) -> Vec<Value> {
    rcfd_mesh::nearly_plane::nearly_plane_groups(mesh)
        .iter()
        .map(|g| {
            json!({"code": "nearly_plane_group", "name": g.name, "points": g.off, "of": g.of, "distance": g.distance,
                "place": g.place, "normal": g.normal, "message": g.to_string()})
        })
        .collect()
}

/// The import warnings of ADR 0990 D4: from the census of a Gmsh file (`Some`, or the error of a census that failed),
/// and from the region names of `mesh`. `gmsh` says the file is a Gmsh file.
pub fn warnings(census: Option<&Result<Census, String>>, mesh: &Mesh, gmsh: bool) -> Vec<Value> {
    let mut out = Vec::new();
    let mut dims: BTreeMap<String, BTreeSet<i64>> = BTreeMap::new();
    match census {
        Some(Ok(c)) => {
            let total = c.total();
            if total - c.untagged == 0 {
                out.push(json!({"code": "no_physical_groups", "elements": total,
                    "message": format!("the Gmsh file has no physical groups: none of its {total} elements is in one, so every region has a fallback name entity_<dim>_<tag>")}));
            }
            if c.version < 3.0 && c.untagged > 0 {
                out.push(json!({"code": "msh2_untagged_elements", "elements": c.untagged, "of": total,
                    "message": format!("{} of the {total} elements of this MSH 2 file carry no physical tag", c.untagged)}));
            }
            let dropped = c.dropped();
            let n: usize = dropped.values().sum();
            if n > 0 {
                let by: Vec<Value> = dropped.iter().map(|(t, k)| json!({"type": t, "elements": k})).collect();
                out.push(json!({"code": "dropped_elements", "elements": n, "by_type": by,
                    "message": format!("the reader dropped {n} elements that are neither cells nor faces (lines and points)")}));
            }
            for (d, name) in &c.names {
                dims.entry(name.clone()).or_default().insert(*d);
            }
        }
        Some(Err(e)) => {
            out.push(json!({"code": "census_failed",
                "message": format!("the elements of the Gmsh file could not be counted: {e}")}));
        }
        None => {}
    }
    for z in mesh.cell_zones() {
        dims.entry(z.name.clone()).or_default().insert(3);
    }
    for p in mesh.patches() {
        dims.entry(p.name.clone()).or_default().insert(2);
    }
    for z in mesh.face_zones() {
        dims.entry(z.name.clone()).or_default().insert(2);
    }
    for z in mesh.node_sets() {
        dims.entry(z.name.clone()).or_default().insert(0);
    }
    for (name, d) in &dims {
        if d.len() >= 2 {
            let list: Vec<i64> = d.iter().copied().collect();
            out.push(
                json!({"code": "name_in_two_dimensions", "name": name, "dimensions": list,
                "message": format!("the region name '{name}' is used in dimensions {list:?}")}),
            );
        }
    }
    out.extend(nearly_plane(mesh));
    if gmsh {
        let regions = mesh
            .patches()
            .iter()
            .map(|p| ("patch", p.name.clone()))
            .chain(mesh.cell_zones().iter().map(|z| ("cell_zone", z.name.clone())))
            .chain(mesh.face_zones().iter().map(|z| ("face_zone", z.name.clone())));
        for (region, name) in regions {
            if let Some((d, t)) = fallback(&name) {
                out.push(json!({"code": "fallback_name", "name": name, "region": region, "dimension": d, "tag": t,
                    "message": format!("the {region} '{name}' has no physical name: its name is the fallback of entity {t} of dimension {d}")}));
            }
        }
    }
    out
}

/// The warning `dropped_elements` of a reader that counts by kind (ADR 1339 D2); `None` when nothing was dropped.
pub fn dropped_elements(by_kind: &[(String, usize)]) -> Option<Value> {
    let n: usize = by_kind.iter().map(|(_, k)| k).sum();
    if n == 0 {
        return None;
    }
    let by: Vec<Value> = by_kind.iter().map(|(t, k)| json!({"type": t, "elements": k})).collect();
    let list: Vec<String> = by_kind.iter().map(|(t, k)| format!("{k} {t}")).collect();
    Some(json!({"code": "dropped_elements", "elements": n, "by_type": by,
        "message": format!("the reader dropped {n} elements that are not part of the mesh: {}", list.join(", "))}))
}

/// Add the keys of ADR 0990 D6 to an `import_mesh` result `v` already cut to the budget: the old keys are not touched;
/// `warnings` is cut from the end while the text is over `budget`.
pub fn add_new_fields(
    v: &mut Value,
    length_unit: &str,
    sidecar: Option<&str>,
    sidecar_written: bool,
    warnings: &[Value],
    budget: usize,
) {
    v["length_unit"] = json!(length_unit);
    v["sidecar"] = json!(sidecar);
    v["sidecar_written"] = json!(sidecar_written);
    v["warnings_total"] = json!(warnings.len());
    v["warnings"] = json!(warnings);
    while text_len(v) > budget {
        match v["warnings"].as_array_mut() {
            Some(a) if !a.is_empty() => {
                a.pop();
            }
            _ => break,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::TEXT_BUDGET;

    /// ADR 0990 U1: the new fields never cut the old keys, and the warnings are cut to the budget.
    #[test]
    fn u1_warnings_cut_to_the_budget() {
        let old = json!({"source": "incoming/x.msh", "patches": vec!["p".repeat(100); 290], "notes": []});
        let before = text_len(&old);
        let warnings: Vec<Value> = (0..2000)
            .map(|i| json!({"code": "fallback_name", "name": format!("entity_2_{i}")}))
            .collect();
        let mut v = old.clone();
        add_new_fields(
            &mut v,
            "mm",
            Some("meshes/x.msh.import.json"),
            true,
            &warnings,
            TEXT_BUDGET,
        );
        let len = text_len(&v);
        let kept = v["warnings"].as_array().unwrap().clone();
        let old_same = ["source", "patches", "notes"].iter().all(|k| v[*k] == old[*k]);
        let prefix = kept.len() < warnings.len() && kept[..] == warnings[..kept.len()];
        let ok = old_same && len <= TEXT_BUDGET && prefix && v["warnings_total"] == 2000;
        println!(
            "U1: old {before} bytes, whole {len} bytes, {} of 2000 warnings kept, old keys same {old_same}: {}",
            kept.len(),
            if ok { "met" } else { "MISSED" }
        );
        assert!(ok);
    }
}

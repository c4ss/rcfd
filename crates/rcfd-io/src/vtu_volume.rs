//! Reader of the volume files that rcfd writes (`solution.vtu`, [`crate::vtk::vtu_string`]; F-1733, ADR 1789 D8): the mesh
//! and its cell arrays. Only that form is read: one piece, polyhedral cells with their faces, text numbers. The file does
//! not name the patches, so all outer faces are one patch.

use rcfd_core::cancel;
use rcfd_core::vec3::Vec3;
use rcfd_core::{Error, Result};
use rcfd_mesh::mesh::MeshTopology;
use rcfd_mesh::{Mesh, Patch, PatchKind};
use std::collections::HashMap;
use std::str::FromStr;

/// A mesh with its cell arrays.
#[derive(Debug, Clone)]
pub struct Volume {
    /// The mesh; the patches of the run are not in the file.
    pub mesh: Mesh,
    /// Name, numbers for each cell and values of each array, in the order of the file.
    pub arrays: Vec<(String, usize, Vec<f64>)>,
}

impl Volume {
    /// The array `name` with one number for each cell.
    pub fn scalar(&self, name: &str) -> Option<&[f64]> {
        let a = self.arrays.iter().find(|a| a.0 == name && a.1 == 1);
        a.map(|a| a.2.as_slice())
    }

    /// The array `name` with three numbers for each cell.
    pub fn vector(&self, name: &str) -> Option<Vec<Vec3>> {
        let a = self.arrays.iter().find(|a| a.0 == name && a.1 == 3)?;
        Some(a.2.chunks_exact(3).map(|v| [v[0], v[1], v[2]]).collect())
    }
}

fn bad(why: impl std::fmt::Display) -> Error {
    Error::Other(format!("not a volume file of rcfd: {why}"))
}

/// The value of `name="..."` in a tag.
fn attribute<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let key = format!(" {name}=\"");
    let from = tag.find(&key)? + key.len();
    tag[from..].find('"').map(|n| &tag[from..from + n])
}

/// What stands between `<name ...>` and `</name>`; `None` without that part.
fn part<'a>(text: &'a str, name: &str) -> Result<Option<&'a str>> {
    let Some(at) = text.find(&format!("<{name}>")) else {
        return Ok(None);
    };
    let body = &text[at + name.len() + 2..];
    let end = body.find(&format!("</{name}>"));
    let end = end.ok_or_else(|| bad(format!("<{name}> does not end; was the file cut off?")))?;
    Ok(Some(&body[..end]))
}

/// The arrays of a part: their tags and their text.
fn arrays(mut body: &str) -> Result<Vec<(&str, &str)>> {
    let mut out = Vec::new();
    while let Some(at) = body.find("<DataArray") {
        let rest = &body[at..];
        let open = rest.find('>').ok_or_else(|| bad("a tag does not end"))?;
        let tag = &rest[..open];
        if attribute(tag, "format") != Some("ascii") {
            return Err(bad("its numbers are not written as text"));
        }
        let end = rest.find("</DataArray>").ok_or_else(|| bad("an array does not end"))?;
        out.push((tag, &rest[open + 1..end]));
        body = &rest[end + "</DataArray>".len()..];
    }
    Ok(out)
}

fn numbers<T: FromStr>(text: &str, what: &str) -> Result<Vec<T>> {
    let mut out = Vec::new();
    for (i, w) in text.split_ascii_whitespace().enumerate() {
        cancel::step(i);
        let x = w.parse().map_err(|_| bad(format!("'{w}' in {what} is no number")))?;
        out.push(x);
    }
    Ok(out)
}

/// Read the text of a volume file.
pub fn read_volume(text: &str) -> Result<Volume> {
    let pieces = text.matches("<Piece ").count();
    if !text.contains("type=\"UnstructuredGrid\"") || pieces != 1 {
        return Err(bad(format!("{pieces} pieces of an unstructured grid, not one")));
    }
    let named = |name: &str| part(text, name)?.ok_or_else(|| bad(format!("no <{name}>")));
    let points = arrays(named("Points")?)?;
    let points: Vec<f64> = numbers(points.first().ok_or_else(|| bad("no points"))?.1, "the points")?;
    if points.len() % 3 != 0 {
        return Err(bad("a point has not three numbers"));
    }
    let points: Vec<Vec3> = points.chunks_exact(3).map(|p| [p[0], p[1], p[2]]).collect();
    let cells = arrays(named("Cells")?)?;
    let of = |name: &str| cells.iter().find(|a| attribute(a.0, "Name") == Some(name)).map(|a| a.1);
    let (Some(faces), Some(ends)) = (of("faces"), of("faceoffsets")) else {
        return Err(bad("its cells have no list of faces"));
    };
    let faces: Vec<usize> = numbers(faces, "the faces")?;
    let ends: Vec<usize> = numbers(ends, "the ends of the faces")?;
    let short = || bad("the list of faces does not fit the cells");
    // The writer gives each face as its cell sees it from outside, so the first cell of a face is its owner and the loop is
    // as the mesh had it. Guessing the outside from the shape, as `Mesh::from_cell_faces` does, fails for polyhedra that are
    // not convex.
    struct Face<'a> {
        owner: usize,
        neighbour: Option<usize>,
        points: &'a [usize],
    }
    let mut list: Vec<Face> = Vec::new();
    let mut known: HashMap<Vec<usize>, usize> = HashMap::new();
    let mut from = 0;
    for (c, &end) in ends.iter().enumerate() {
        cancel::step(c);
        let (&n, mut own) = faces
            .get(from..end)
            .and_then(<[usize]>::split_first)
            .ok_or_else(short)?;
        for _ in 0..n {
            let (&m, rest) = own.split_first().ok_or_else(short)?;
            let points = rest.get(..m).ok_or_else(short)?;
            own = &rest[m..];
            let mut key = points.to_vec();
            key.sort_unstable();
            match known.get(&key) {
                None => {
                    known.insert(key, list.len());
                    list.push(Face {
                        owner: c,
                        neighbour: None,
                        points,
                    });
                }
                Some(&f) if list[f].neighbour.is_none() && list[f].owner != c => list[f].neighbour = Some(c),
                Some(_) => return Err(bad("a face has more than two cells")),
            }
        }
        if !own.is_empty() {
            return Err(short());
        }
        from = end;
    }
    drop(known);
    // inner faces first, by their cells
    list.sort_by_key(|f| (f.neighbour.is_none(), f.owner, f.neighbour));
    let neighbour: Vec<usize> = list.iter().filter_map(|f| f.neighbour).collect();
    let mut face_offsets = vec![0];
    let mut face_points = Vec::new();
    for f in &list {
        face_points.extend_from_slice(f.points);
        face_offsets.push(face_points.len());
    }
    let mesh = Mesh::from_topology(MeshTopology {
        points,
        face_offsets,
        face_points,
        owner: list.iter().map(|f| f.owner).collect(),
        patches: vec![Patch {
            name: "outside".into(),
            kind: PatchKind::Generic,
            start: neighbour.len(),
            size: list.len() - neighbour.len(),
            periodic_with: None,
            rotation: None,
        }],
        neighbour,
        cell_zones: Vec::new(),
        face_zones: Vec::new(),
    })?;
    let mut fields = Vec::new();
    for (tag, body) in arrays(part(text, "CellData")?.unwrap_or_default())? {
        let name = attribute(tag, "Name").ok_or_else(|| bad("an array has no name"))?;
        let comps = attribute(tag, "NumberOfComponents").map_or(Some(1), |c| c.parse().ok());
        let comps: usize = comps.ok_or_else(|| bad(format!("the size of '{name}' is no number")))?;
        let values = numbers(body, name)?;
        if comps.checked_mul(ends.len()) != Some(values.len()) {
            return Err(bad(format!(
                "'{name}' has {} numbers for {} cells",
                values.len(),
                list.len()
            )));
        }
        fields.push((name.to_string(), comps, values));
    }
    Ok(Volume { mesh, arrays: fields })
}

//! Reads the `.vtu` of a finite-element result back (F-1659, ADR 1741): the points, the cells and the point arrays asked for,
//! from the ASCII text of one piece as [`crate::vtk::fe_vtu_string`] writes it. The numbers there are the shortest that read
//! back to the same bits, so nothing is lost.

use crate::vtk::{vtk_cell_nodes, CellLabels};
use rcfd_core::cancel::step;
use rcfd_core::vec3::Vec3;
use std::collections::BTreeMap;
use std::path::Path;

/// The mesh and some point arrays of a `.vtu`.
#[derive(Debug, Clone, PartialEq)]
pub struct FeVtu {
    /// The points in their undeformed place.
    pub points: Vec<Vec3>,
    /// The cells in the order of the file: runs of one VTK cell type with their nodes, flat, in VTK's node order.
    pub blocks: Vec<(u8, Vec<usize>)>,
    /// The arrays asked for that the file has: components per point, and the values.
    pub point_data: BTreeMap<String, (usize, Vec<f64>)>,
}

/// The value of `name` in the text of a tag.
fn attribute<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    tag.match_indices(name).find_map(|(i, _)| {
        let before = tag[..i].chars().next_back()?;
        let rest = tag[i + name.len()..].trim_start().strip_prefix('=')?.trim_start();
        let quote = rest.chars().next().filter(|c| matches!(c, '"' | '\''))?;
        let rest = &rest[1..];
        before
            .is_whitespace()
            .then(|| rest.find(quote).map(|end| &rest[..end]))?
    })
}

/// The arrays of the section `<name ...> ... </name>`: the text of each tag and what is between it and its end.
fn arrays<'a>(text: &'a str, name: &str) -> Result<Vec<(&'a str, &'a str)>, String> {
    let cut = || format!("the section <{name}> is not complete");
    let Some(start) = text.find(&format!("<{name}")) else {
        return Ok(Vec::new());
    };
    let body = &text[start..];
    let end = body.find(&format!("</{name}>")).ok_or_else(cut)?;
    let mut rest = &body[..end];
    let mut out = Vec::new();
    while let Some(i) = rest.find("<DataArray") {
        rest = &rest[i..];
        let open = rest.find('>').ok_or_else(cut)?;
        let tag = &rest[..open];
        let close = rest.find("</DataArray>").ok_or_else(cut)?;
        if close < open {
            return Err(cut());
        }
        if attribute(tag, "format").is_some_and(|f| f != "ascii") {
            return Err("the arrays are not ASCII text".to_string());
        }
        out.push((tag, &rest[open + 1..close]));
        rest = &rest[close..];
    }
    Ok(out)
}

fn numbers<T: std::str::FromStr>(text: &str, what: &str) -> Result<Vec<T>, String> {
    let mut out = Vec::new();
    for (i, w) in text.split_ascii_whitespace().enumerate() {
        step(i);
        out.push(w.parse().map_err(|_| format!("{what}: '{w}' is not a number"))?);
    }
    Ok(out)
}

/// Reads the text of a `.vtu`, with the point arrays `wanted`. Refuses another kind of file, more than one piece, arrays that
/// are not ASCII, a cell type that no finite element has, and counts that do not agree.
pub fn parse_fe_vtu(text: &str, wanted: &[&str]) -> Result<FeVtu, String> {
    if !text.contains("<UnstructuredGrid") {
        return Err("not a .vtu file (no <UnstructuredGrid>)".to_string());
    }
    let pieces = text.matches("<Piece").count();
    if pieces != 1 {
        return Err(format!("{pieces} pieces: expected one"));
    }
    let points = arrays(text, "Points")?;
    let [(_, points)] = points[..] else {
        return Err("no array of points".to_string());
    };
    let flat: Vec<f64> = numbers(points, "Points")?;
    if flat.is_empty() || flat.len() % 3 != 0 || flat.iter().any(|x| !x.is_finite()) {
        return Err("Points: expected three finite numbers for each point".to_string());
    }
    let points: Vec<Vec3> = flat.chunks_exact(3).map(|p| [p[0], p[1], p[2]]).collect();
    let cells = arrays(text, "Cells")?;
    let of_cells = |name: &str| {
        let found = cells.iter().find(|(tag, _)| attribute(tag, "Name") == Some(name));
        let (_, body) = found.ok_or_else(|| format!("no array '{name}' of the cells"))?;
        numbers::<usize>(body, name)
    };
    let (connectivity, offsets, types) = (of_cells("connectivity")?, of_cells("offsets")?, of_cells("types")?);
    if offsets.len() != types.len() || types.is_empty() || offsets.last() != Some(&connectivity.len()) {
        return Err("the arrays of the cells do not agree".to_string());
    }
    if let Some(p) = connectivity.iter().find(|&&p| p >= points.len()) {
        return Err(format!("a cell names point {p}, the file has {}", points.len()));
    }
    let mut blocks: Vec<(u8, Vec<usize>)> = Vec::new();
    let mut from = 0;
    for (cell, (&to, &kind)) in offsets.iter().zip(&types).enumerate() {
        step(cell);
        let kind = u8::try_from(kind).unwrap_or(0);
        let n = vtk_cell_nodes(kind).ok_or_else(|| format!("cell {cell}: type {kind} is not supported"))?;
        if to != from + n {
            return Err(format!(
                "cell {cell}: type {kind} has {n} nodes, the offsets say otherwise"
            ));
        }
        if blocks.last().map(|b| b.0) != Some(kind) {
            blocks.push((kind, Vec::new()));
        }
        if let Some(b) = blocks.last_mut() {
            b.1.extend_from_slice(&connectivity[from..to]);
        }
        from = to;
    }
    let mut point_data = BTreeMap::new();
    for (tag, body) in arrays(text, "PointData")? {
        let Some(name) = attribute(tag, "Name").filter(|n| wanted.contains(n)) else {
            continue;
        };
        let components = match attribute(tag, "NumberOfComponents") {
            None => 1,
            Some(c) => c.parse().map_err(|_| format!("{name}: '{c}' components"))?,
        };
        let values: Vec<f64> = numbers(body, name)?;
        if values.len() != components * points.len() {
            let (have, n) = (values.len(), points.len());
            return Err(format!(
                "{name}: {have} values for {n} points with {components} components"
            ));
        }
        point_data.insert(name.to_string(), (components, values));
    }
    Ok(FeVtu {
        points,
        blocks,
        point_data,
    })
}

/// [`parse_fe_vtu`] of a file.
pub fn read_fe_vtu(path: impl AsRef<Path>, wanted: &[&str]) -> Result<FeVtu, String> {
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    parse_fe_vtu(&text, wanted)
}

/// The text of an attribute without the escapes of [`crate::vtk::with_cell_labels`].
fn plain(text: &str) -> String {
    let marks = [("&lt;", "<"), ("&gt;", ">"), ("&quot;", "\""), ("&amp;", "&")];
    marks.iter().fold(text.to_string(), |t, (a, b)| t.replace(a, b))
}

/// The whole numbers of the cells with their names, as [`crate::vtk::with_cell_labels`] writes them (F-1687); empty for a file
/// without them.
pub fn read_cell_labels(path: impl AsRef<Path>) -> Result<Vec<CellLabels>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let whole = |list: Vec<(&str, &str)>| {
        let own = list
            .into_iter()
            .filter(|(tag, _)| attribute(tag, "type") == Some("Int32"));
        let named = own.filter_map(|(tag, body)| Some((plain(attribute(tag, "Name")?), body.to_string())));
        named.collect::<Vec<_>>()
    };
    let fields = whole(arrays(&text, "FieldData")?);
    let of_cell = |(name, body): (String, String)| {
        let mut names = Vec::new();
        for (field, number) in &fields {
            if let Some(of) = field.strip_prefix(&name).and_then(|f| f.strip_prefix(':')) {
                let number = number.trim().parse().map_err(|_| format!("{field}: not a number"))?;
                names.push((of.to_string(), number));
            }
        }
        let values = numbers(&body, &name)?;
        Ok(CellLabels { name, values, names })
    };
    whole(arrays(&text, "CellData")?).into_iter().map(of_cell).collect()
}

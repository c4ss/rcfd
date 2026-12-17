//! Flamelet table file (F-129, ADR 1203): a plain text format for a [`FlameletTable`] with its species names, its writer and
//! its reader. The format is specified in `docs/flamelet-table-format.md`. Numbers are written in the shortest form that
//! parses back to the same `f64` (`{:e}`), so a table read back is bit-identical to the one written.

use crate::flamelet::{FlameletError, FlameletTable};
use std::path::Path;

const NAME: &str = "rcfd-flamelet-table";
const VERSION: &str = "1";

fn nums(v: &[f64]) -> String {
    v.iter().map(|x| format!(" {x:e}")).collect()
}

/// The file text of `table` with the names of its species (in the order of the table's mass-fraction rows).
pub fn write(table: &FlameletTable, species: &[String]) -> Result<String, FlameletError> {
    let bad = |m: String| Err(FlameletError(m));
    for (i, s) in species.iter().enumerate() {
        if s.is_empty() || s.contains(char::is_whitespace) || species[..i].contains(s) {
            return bad(format!("species name {s:?} is empty, holds white space or repeats"));
        }
    }
    let n = table.z.len();
    if table.t.len() != table.chi_st.len() || table.y.len() != table.chi_st.len() {
        return bad(format!(
            "{} chi_st values but {} T rows and {} Y rows",
            table.chi_st.len(),
            table.t.len(),
            table.y.len()
        ));
    }
    let mut all = table.z.iter().chain(&table.chi_st).chain(&table.extinction_chi);
    let mut rows = table.t.iter().flatten().chain(table.y.iter().flatten().flatten());
    if let Some(x) = all.find(|x| !x.is_finite()).or_else(|| rows.find(|x| !x.is_finite())) {
        return bad(format!("non-finite number {x} in the table"));
    }
    let ext = table.extinction_chi.map_or("none".to_string(), |x| format!("{x:e}"));
    let mut out = format!(
        "format {NAME} {VERSION}\nspecies {}\nz{}\nchi_st{}\nextinction {ext}\n",
        species.join(" "),
        nums(&table.z),
        nums(&table.chi_st)
    );
    for (i, (t, y)) in table.t.iter().zip(&table.y).enumerate() {
        if t.len() != n || y.len() != species.len() || y.iter().any(|r| r.len() != n) {
            return bad(format!(
                "flamelet {}: rows must have {n} values and there must be {} species rows",
                i + 1,
                species.len()
            ));
        }
        out += &format!("flamelet {}\nT{}\n", i + 1, nums(t));
        for (s, r) in species.iter().zip(y) {
            out += &format!("Y {s}{}\n", nums(r));
        }
    }
    out += "end\n";
    Ok(out)
}

fn err(line: usize, field: &str, what: String) -> FlameletError {
    FlameletError(format!("line {line}, field {field}: {what}"))
}

fn numbers(line: usize, field: &str, toks: &[&str]) -> Result<Vec<f64>, FlameletError> {
    toks.iter()
        .map(|s| match s.parse::<f64>() {
            Ok(x) if x.is_finite() => Ok(x),
            Ok(_) => Err(err(line, field, format!("non-finite number {s}"))),
            Err(_) => Err(err(line, field, format!("{s:?} is not a number"))),
        })
        .collect()
}

fn increasing(line: usize, field: &str, v: &[f64]) -> Result<(), FlameletError> {
    match (1..v.len()).find(|&i| !(v[i] > v[i - 1])) {
        Some(i) => Err(err(
            line,
            field,
            format!("values are not strictly increasing at value {}", i + 1),
        )),
        None => Ok(()),
    }
}

/// The next record, whose keyword must be `key`, without its keyword; `label` is the field named if the file ends before it.
fn next_record<'a>(
    recs: &mut impl Iterator<Item = (usize, Vec<&'a str>)>,
    total: usize,
    key: &str,
    label: &str,
) -> Result<(usize, Vec<&'a str>), FlameletError> {
    let (l, t) = recs
        .next()
        .ok_or_else(|| err(total + 1, label, "end of file before this record".into()))?;
    if t[0] != key {
        return Err(err(l, t[0], format!("expected the record {key}")));
    }
    Ok((l, t[1..].to_vec()))
}

/// The species names and the table of a file's text. An error names the line and the field (the record's keyword).
pub fn read(text: &str) -> Result<(Vec<String>, FlameletTable), FlameletError> {
    let total = text.lines().count();
    let mut recs = text
        .lines()
        .enumerate()
        .map(|(i, l)| (i + 1, l.split_whitespace().collect::<Vec<_>>()))
        .filter(|(_, t)| !t.is_empty() && !t[0].starts_with('#'));
    let mut next = |key: &str, label: &str| next_record(&mut recs, total, key, label);

    let (l, t) = next("format", "format")?;
    if t.first() != Some(&NAME) {
        return Err(err(
            l,
            "format",
            format!("format name {:?} is not {NAME}", t.first().unwrap_or(&"")),
        ));
    }
    if t.len() != 2 || t[1] != VERSION {
        return Err(err(
            l,
            "format",
            format!("version {:?} is not {VERSION}", t.get(1).unwrap_or(&"")),
        ));
    }
    let (l, t) = next("species", "species")?;
    if t.is_empty() {
        return Err(err(l, "species", "no species".into()));
    }
    if let Some(i) = (1..t.len()).find(|&i| t[..i].contains(&t[i])) {
        return Err(err(l, "species", format!("duplicate species {}", t[i])));
    }
    let species: Vec<String> = t.iter().map(|s| s.to_string()).collect();
    let (l, t) = next("z", "z")?;
    let z = numbers(l, "z", &t)?;
    if z.len() < 2 {
        return Err(err(l, "z", format!("{} values, at least 2 are needed", z.len())));
    }
    increasing(l, "z", &z)?;
    let (l, t) = next("chi_st", "chi_st")?;
    let chi_st = numbers(l, "chi_st", &t)?;
    if chi_st.is_empty() || !(chi_st[0] > 0.0) {
        return Err(err(
            l,
            "chi_st",
            "at least one value is needed, and values must be positive".into(),
        ));
    }
    increasing(l, "chi_st", &chi_st)?;
    let (l, t) = next("extinction", "extinction")?;
    let extinction_chi = match t[..] {
        ["none"] => None,
        [s] => match numbers(l, "extinction", &[s])?[0] {
            x if x > 0.0 => Some(x),
            x => return Err(err(l, "extinction", format!("value {x} is not positive"))),
        },
        _ => return Err(err(l, "extinction", "expected none or one number".into())),
    };

    let n = z.len();
    let (mut tt, mut yy) = (Vec::new(), Vec::new());
    for i in 1..=chi_st.len() {
        let (l, t) = next("flamelet", "flamelet")?;
        if t != [i.to_string().as_str()] {
            return Err(err(l, "flamelet", format!("expected flamelet {i}")));
        }
        let (l, t) = next("T", "T")?;
        let row = numbers(l, "T", &t)?;
        if row.len() != n {
            return Err(err(l, "T", format!("{} values, the z grid has {n}", row.len())));
        }
        tt.push(row);
        let mut y = Vec::new();
        for (k, s) in species.iter().enumerate() {
            let (l, t) = next("Y", &format!("Y {s}"))?;
            let Some(&name) = t.first() else {
                return Err(err(l, "Y", "no species name".into()));
            };
            let field = format!("Y {name}");
            if name != s {
                return Err(err(
                    l,
                    &field,
                    match species.iter().position(|x| x == name) {
                        None => format!("unknown species {name}"),
                        Some(j) if j < k => format!("duplicate species {name}"),
                        Some(_) => format!("expected species {s}"),
                    },
                ));
            }
            let row = numbers(l, &field, &t[1..])?;
            if row.len() != n {
                return Err(err(l, &field, format!("{} values, the z grid has {n}", row.len())));
            }
            y.push(row);
        }
        yy.push(y);
    }
    let (l, t) = next("end", "end")?;
    if !t.is_empty() {
        return Err(err(l, "end", "the record end has no values".into()));
    }
    if let Some((l, t)) = recs.next() {
        return Err(err(l, t[0], "content after the record end".into()));
    }
    let table = FlameletTable {
        z,
        chi_st,
        t: tt,
        y: yy,
        extinction_chi,
    };
    Ok((species, table))
}

/// [`read`] of the file at `path`.
pub fn read_file(path: &Path) -> Result<(Vec<String>, FlameletTable), FlameletError> {
    let text = std::fs::read_to_string(path).map_err(|e| FlameletError(format!("{}: {e}", path.display())))?;
    read(&text)
}

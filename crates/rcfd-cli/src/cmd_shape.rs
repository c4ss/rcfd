//! `rcfd shape`: the shape of a closed surface in numbers (F-1571, ADR 1675): wall thickness, ratio, distance, draft,
//! undercut, area and volume, by `rcfd_mesh::shape_report`, as a table or as JSON (docs/shape-report.md).

use super::{FAIL, INVALID, OK, USAGE_ERR};
use rcfd_io::common::{length_factor, SurfaceImport};
use rcfd_io::named_surface;
use rcfd_mesh::narrow::{narrow_places, Bounds, Narrow};
use rcfd_mesh::shape_report::{check_closed, shape_report, ShapeEntry, ShapeOptions, ShapeReport};
use rcfd_mesh::wall_shape::FEATURE_ANGLE_DEG;
use serde_json::{json, Value};
use std::fmt::Write as _;

const VALUE_OPTS: [&str; 8] = [
    "--unit",
    "--within",
    "--pull",
    "--between",
    "--spacing",
    "--size",
    "--weld",
    "--out",
];

/// The exit code and one line of standard error.
type Stop = (u8, String);

fn usage<T>(msg: impl Into<String>) -> Result<T, Stop> {
    Err((USAGE_ERR, msg.into()))
}

struct Args<'a> {
    file: &'a str,
    values: Vec<(&'a str, &'a str)>,
    json: bool,
}

impl<'a> Args<'a> {
    fn parse(args: &'a [String]) -> Result<Self, Stop> {
        let (mut files, mut values, mut json) = (Vec::new(), Vec::new(), false);
        let mut rest = args.iter().map(String::as_str);
        while let Some(a) = rest.next() {
            if VALUE_OPTS.contains(&a) {
                let Some(v) = rest.next() else {
                    return usage(format!("{a} needs a value"));
                };
                values.push((a, v));
            } else if a == "--json" {
                json = true;
            } else if a.starts_with("--") {
                return usage(format!("shape: unknown option '{a}'"));
            } else {
                files.push(a);
            }
        }
        let [file] = files[..] else {
            return usage("shape takes exactly one surface, mesh or case");
        };
        Ok(Args { file, values, json })
    }

    fn get(&self, name: &str) -> Option<&'a str> {
        self.values.iter().rev().find(|(n, _)| *n == name).map(|(_, v)| *v)
    }

    fn length(&self, name: &str) -> Result<Option<f64>, Stop> {
        let Some(s) = self.get(name) else { return Ok(None) };
        match s.trim().parse::<f64>() {
            Ok(v) if v.is_finite() && v > 0.0 => Ok(Some(v)),
            _ => usage(format!("{name} '{s}': not a length above zero")),
        }
    }
}

/// The direction of `--pull`.
fn direction(s: &str) -> Result<[f64; 3], Stop> {
    let v: Vec<f64> = s.split(',').filter_map(|p| p.trim().parse().ok()).collect();
    match v[..] {
        [x, y, z] if s.split(',').count() == 3 && [x, y, z].iter().all(|c| c.is_finite()) && [x, y, z] != [0.0; 3] => {
            Ok([x, y, z])
        }
        _ => usage(format!("--pull '{s}': expected x,y,z, not all zero")),
    }
}

/// The two regions of `--between`; a name may hold a comma as long as only one reading fits.
fn pair(s: &str, names: &[String]) -> Result<(u32, u32), Stop> {
    let find = |n: &str| names.iter().position(|x| x == n.trim()).map(|k| k as u32);
    let cuts = s.match_indices(',').map(|(i, _)| (&s[..i], &s[i + 1..]));
    let fits: Vec<(u32, u32)> = cuts.filter_map(|(a, b)| find(a).zip(find(b))).collect();
    match fits[..] {
        [(a, b)] if a != b => Ok((a, b)),
        _ => usage(format!(
            "--between '{s}': expected two different regions a,b of: {}",
            names.join(", ")
        )),
    }
}

fn read(a: &Args) -> Result<SurfaceImport, Stop> {
    let fail = |e: rcfd_core::Error| (FAIL, e.to_string());
    let read = match named_surface::read_file(a.file) {
        Some(s) => s.map_err(fail)?,
        None => {
            let mesh = super::read_mesh(a.file, &[]).map_err(|e| (FAIL, e))?;
            named_surface::of_mesh(&mesh).map_err(fail)?
        }
    };
    match a.length("--weld")? {
        Some(l) => named_surface::weld(&read, l).map_err(fail),
        None => Ok(read),
    }
}

fn number(v: f64) -> String {
    let s = format!("{v:.6}");
    if v != 0.0 && (v.abs() < 1e-2 || v.abs() >= 1e9) {
        return format!("{v:.6e}");
    }
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

fn place(p: [f64; 3]) -> String {
    format!("({})", p.map(number).join(", "))
}

/// The lines of the whole surface or of one region.
fn rows(e: &ShapeEntry, unit: &str) -> String {
    let mut out = String::new();
    let mut row = |what: &str, value: String| {
        let _ = writeln!(out, "  {what:<28}{value}");
    };
    row("area", format!("{} {unit}2", number(e.area)));
    row(
        "volume",
        e.volume
            .map_or("not closed by itself".into(), |v| format!("{} {unit}3", number(v))),
    );
    row("bounds", format!("{} to {}", place(e.low), place(e.high)));
    row(
        "least thickness",
        e.least_thickness.map_or("no opposite wall".into(), |w| {
            format!("{} {unit} at {}, to {}", number(w.value), place(w.at), place(w.to))
        }),
    );
    if let Some(b) = e.greatest_thickness {
        let text = format!(
            "{} {unit} at {}, ball about {}",
            number(b.value),
            place(b.at),
            place(b.centre)
        );
        row("greatest thickness", text);
    }
    if let Some(q) = e.ratio {
        let (a, b) = (q.thick, q.thin);
        let text = format!(
            "{}: {} {unit} at {}, {} {unit} at {}",
            number(q.value),
            number(a.value),
            place(a.at),
            number(b.value),
            place(b.at)
        );
        row("thickness ratio", text);
    }
    if let Some(d) = e.draft {
        row(
            "least draft",
            d.least_deg.zip(d.least_at).map_or("all undercut".into(), |(a, p)| {
                format!("{} degrees at {}", number(a), place(p))
            }),
        );
        let at = d
            .undercut_at
            .map_or(String::new(), |p| format!(", one point {}", place(p)));
        row("undercut area", format!("{} {unit}2{at}", number(d.undercut_area)));
        row(
            "undercut area, one way",
            format!("{} {unit}2", number(d.one_way_undercut_area)),
        );
    }
    out
}

fn table(r: &ShapeReport, unit: &str) -> String {
    let mut text = format!("whole surface\n{}", rows(&r.total, unit));
    for e in &r.regions {
        let _ = write!(text, "region {}\n{}", e.name.as_deref().unwrap_or(""), rows(e, unit));
    }
    for b in &r.between {
        let (p, q) = (place(b.at_a), place(b.at_b));
        let _ = writeln!(
            text,
            "distance {} to {}: {} {unit}, {p} to {q}",
            b.a,
            b.b,
            number(b.distance)
        );
    }
    let _ = writeln!(
        text,
        "{} surface points, spacing {} {unit}",
        r.points,
        number(r.spacing)
    );
    for n in &r.notes {
        let _ = writeln!(text, "note: {n}");
    }
    text
}

/// The places that are narrow for cells of `--size` (ADR 1821).
fn narrow_table(n: &Narrow, unit: &str) -> String {
    let mut text = format!(
        "{} narrow places for cells of {} {unit} (at most {} {unit} wide)\n",
        n.total,
        number(n.size),
        number(n.limit)
    );
    for p in &n.places {
        let mark = if p.warns() { "warning: " } else { "" };
        let _ = writeln!(text, "  {mark}{}", p.say(unit));
    }
    if n.total > n.places.len() {
        let _ = writeln!(text, "  and {} more", n.total - n.places.len());
    }
    text
}

fn run(args: &[String]) -> Result<(), Stop> {
    let a = Args::parse(args)?;
    let Some(unit) = a.get("--unit") else {
        return usage("shape needs --unit, the length the file is in (for example mm); it is never guessed");
    };
    let metres = length_factor(unit).or_else(|e| usage(format!("--unit: {e}")))?;
    let mut opt = ShapeOptions {
        spacing: a.length("--spacing")?,
        within: a.length("--within")?,
        pull: a.get("--pull").map(direction).transpose()?,
        ..Default::default()
    };
    let s = read(&a)?;
    for (_, v) in a.values.iter().filter(|(n, _)| *n == "--between") {
        opt.between.push(pair(v, &s.patches)?);
    }
    check_closed(&s.surface, &s.patches).map_err(|e| (INVALID, format!("{}: {e}", a.file)))?;
    let mut r = shape_report(&s.surface, &s.patches, &opt).map_err(|e| (FAIL, format!("{}: {e}", a.file)))?;
    r.notes.splice(0..0, s.notes);
    let mut doc: Value = serde_json::to_value(&r).map_err(|e| (FAIL, e.to_string()))?;
    doc["format"] = json!("rcfd-shape-report");
    doc["version"] = json!(1);
    doc["file"] = json!(a.file);
    doc["unit"] = json!(unit.trim());
    doc["metres_per_unit"] = json!(metres);
    doc["pull"] = json!(opt.pull);
    doc["within"] = json!(opt.within);
    let narrow = a
        .length("--size")?
        .map(|size| narrow_places(&s.surface, &s.patches, Bounds::Part, size, FEATURE_ANGLE_DEG));
    if let Some(n) = &narrow {
        doc["narrow"] = serde_json::to_value(n).map_err(|e| (FAIL, e.to_string()))?;
    }
    let text = format!("{doc:#}\n");
    if let Some(out) = a.get("--out") {
        std::fs::write(out, &text).map_err(|e| (FAIL, format!("cannot write {out}: {e}")))?;
    }
    if a.json {
        print!("{text}");
    } else {
        print!("{}", table(&r, unit.trim()));
        if let Some(n) = &narrow {
            print!("{}", narrow_table(n, unit.trim()));
        }
    }
    Ok(())
}

/// `rcfd shape <file> --unit <length> [options]`; see the usage text.
pub fn cmd_shape(args: &[String]) -> u8 {
    match run(args) {
        Ok(()) => OK,
        Err((code, msg)) => {
            eprintln!("error: {msg}");
            code
        }
    }
}

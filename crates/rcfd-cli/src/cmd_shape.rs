//! `rcfd shape`: the shape of a closed surface in numbers (F-1571, ADR 1675): wall thickness, ratio, distance, draft,
//! undercut, inner radius, roundness, area and volume, by `rcfd_mesh::shape_report`, as a table or as JSON
//! (docs/shape-report.md).

use super::{FAIL, INVALID, OK, USAGE_ERR};
use rcfd_api::solid_case::SolidCase;
use rcfd_io::common::SurfaceImport;
use rcfd_io::named_surface;
use rcfd_mesh::narrow::Narrow;
use rcfd_mesh::shape_report::{ShapeEntry, ShapeReport};
use rcfd_runner::mesh::solid_case;
use rcfd_workspace::shape::{NoShape, ShapeRequest};
use std::fmt::Write as _;
use std::path::Path;

const VALUE_OPTS: [&str; 11] = [
    "--unit",
    "--within",
    "--pull",
    "--between",
    "--spacing",
    "--size",
    "--weld",
    "--round",
    "--sections",
    "--result",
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
    let v: Option<Vec<f64>> = s.split(',').map(|p| p.trim().parse().ok()).collect();
    match v.and_then(|v| <[f64; 3]>::try_from(v).ok()) {
        Some(d) if d != [0.0; 3] && d.iter().all(|c| c.is_finite()) => Ok(d),
        _ => usage(format!("--pull '{s}': expected x,y,z, not all zero")),
    }
}

/// The two regions of `--between`; a name may hold a comma as long as only one reading fits.
fn pair(s: &str, names: &[String]) -> Result<(String, String), Stop> {
    let known = |n: &str| names.iter().find(|x| *x == n.trim()).cloned();
    let cuts = s.match_indices(',').map(|(i, _)| (&s[..i], &s[i + 1..]));
    let mut fits = cuts.filter_map(|(a, b)| known(a).zip(known(b)));
    match (fits.next(), fits.next()) {
        (Some((a, b)), None) if a != b => Ok((a, b)),
        _ => usage(format!(
            "--between '{s}': expected two different regions a,b of: {}",
            names.join(", ")
        )),
    }
}

/// The solid mesh of a solid case file.
fn solid_mesh(file: &str) -> Option<Result<rcfd_fem::SolidMesh, Stop>> {
    let path = Path::new(file);
    let is_toml = path.extension().is_some_and(|e| e == "toml");
    if !(is_toml && std::fs::read(path).is_ok_and(|b| solid_case(&b, path))) {
        return None;
    }
    let mesh = SolidCase::load(path).and_then(|c| c.mesh_with_sets());
    Some(mesh.map_err(|d| {
        let all: Vec<String> = d.iter().map(ToString::to_string).collect();
        (INVALID, format!("{file}: {}", all.join("; ")))
    }))
}

fn read(a: &Args) -> Result<SurfaceImport, Stop> {
    let fail = |e: rcfd_core::Error| (FAIL, e.to_string());
    let result = a.get("--result");
    if let Some(mesh) = solid_mesh(a.file) {
        let moved = match result {
            Some(f) => {
                let text = std::fs::read_to_string(f).map_err(|e| (FAIL, format!("cannot read {f}: {e}")))?;
                Some(named_surface::displacement(&text).map_err(|e| (FAIL, format!("{f}: {e}")))?)
            }
            None => None,
        };
        return named_surface::of_solid(&mesh?, moved.as_deref()).map_err(fail);
    }
    if result.is_some() {
        return usage(format!(
            "--result needs the solid case it is a result of; {} is none",
            a.file
        ));
    }
    match named_surface::read_file(a.file) {
        Some(s) => s.map_err(fail),
        None => {
            let mesh = super::read_mesh(a.file, &[]).map_err(|e| (FAIL, e))?;
            named_surface::of_mesh(&mesh).map_err(fail)
        }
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
    let inner = e.inner_radius;
    if let Some(r) = inner.least {
        let mut text = format!("{} {unit} at {}", number(r.value), place(r.at));
        if inner.sharp_edge_length > 0.0 {
            let _ = write!(text, ", sharp for {} {unit}", number(inner.sharp_edge_length));
        }
        if let Some(r) = inner.least_round.filter(|_| r.value == 0.0) {
            let _ = write!(text, "; least round one {} {unit} at {}", number(r.value), place(r.at));
        }
        row("least inner radius", text);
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
    for q in &r.round {
        let _ = writeln!(
            text,
            "round {}: diameter {} {unit}, roundness {} {unit}, taper {} degrees, axis {} through {}",
            q.name,
            number(q.diameter),
            number(q.roundness),
            number(q.taper_deg),
            place(q.axis),
            place(q.axis_at)
        );
        for s in &q.sections {
            let [low, high] = s.heights.map(number);
            let _ = writeln!(
                text,
                "  height {low} to {high}: diameter {} {unit}, roundness {} {unit}, high at {}, low at {}, {} points",
                number(s.diameter),
                number(s.roundness),
                place(s.high_at),
                place(s.low_at),
                s.points
            );
        }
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
    let many = |name: &'static str| a.values.iter().filter(move |(n, _)| *n == name).map(|(_, v)| *v);
    let mut q = ShapeRequest {
        unit: a.get("--unit").map(String::from),
        within: a.length("--within")?,
        spacing: a.length("--spacing")?,
        weld: a.length("--weld")?,
        size: a.length("--size")?,
        pull: a.get("--pull").map(direction).transpose()?,
        round: many("--round").map(String::from).collect(),
        ..Default::default()
    };
    if let Some(n) = a.get("--sections") {
        q.sections = Some(
            n.parse()
                .or_else(|_| usage(format!("--sections '{n}': not a whole number")))?,
        );
    }
    let stop = |e: NoShape| match e {
        NoShape::Asked(key, why) => (USAGE_ERR, format!("--{key}: {why}")),
        NoShape::Open(m) => (INVALID, m),
        NoShape::Failed(m) => (FAIL, m),
    };
    q.check().map_err(stop)?;
    let s = read(&a)?;
    for v in many("--between") {
        q.between.push(pair(v, &s.patches)?);
    }
    let unit = q.unit.as_deref().unwrap_or("").trim().to_string();
    let (r, narrow, doc) = q.report(s, a.file).map_err(stop)?;
    let text = format!("{doc:#}\n");
    if let Some(out) = a.get("--out") {
        std::fs::write(out, &text).map_err(|e| (FAIL, format!("cannot write {out}: {e}")))?;
    }
    if a.json {
        print!("{text}");
    } else {
        print!("{}", table(&r, &unit));
        if let Some(n) = &narrow {
            print!("{}", narrow_table(n, &unit));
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

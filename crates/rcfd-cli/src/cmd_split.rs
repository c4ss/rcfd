//! `rcfd split`: a body of a mesh split along surfaces into two with the same nodes on both sides (F-1770, ADR 1826), by
//! `rcfd_io::solid_split` (docs/split-a-body.md).

use super::{FAIL, INVALID, OK, USAGE_ERR};
use rcfd_core::vec3::{norm, unit, Vec3};
use rcfd_io::solid_split::{self, sliver_text, split, SplitReport, SplitRequest};
use rcfd_io::{gmsh_write, named_surface};
use rcfd_mesh::body_split::{ClosedSurface, CutSurface};
use serde_json::json;
use std::path::Path;

/// The exit code and one line of standard error.
type Stop = (u8, String);

fn usage<T>(msg: impl Into<String>) -> Result<T, Stop> {
    Err((USAGE_ERR, msg.into()))
}

fn numbers(text: &str) -> Option<Vec3> {
    let v: Vec<f64> = text.split(',').map(|p| p.trim().parse().ok()).collect::<Option<_>>()?;
    let v: Vec3 = v.try_into().ok()?;
    v.iter().all(|c| c.is_finite()).then_some(v)
}

/// `--plane` or `--cylinder`, its numbers parted by colons.
fn shape(option: &str, text: &str) -> Result<CutSurface, Stop> {
    let parts: Vec<&str> = text.split(':').collect();
    let way = |t: &str| numbers(t).filter(|v| norm(*v) > 0.0).map(unit);
    let (surface, form) = match option {
        "--plane" => {
            let s = match parts[..] {
                [o, n] => numbers(o)
                    .zip(way(n))
                    .map(|(origin, normal)| CutSurface::Plane { origin, normal }),
                _ => None,
            };
            (s, "x,y,z:nx,ny,nz")
        }
        _ => {
            let s = match parts[..] {
                [o, d, r] => {
                    let radius = r.trim().parse::<f64>().ok().filter(|r| r.is_finite() && *r > 0.0);
                    numbers(o)
                        .zip(way(d))
                        .zip(radius)
                        .map(|((origin, axis), radius)| CutSurface::Cylinder { origin, axis, radius })
                }
                _ => None,
            };
            (s, "x,y,z:dx,dy,dz:radius, the radius above zero")
        }
    };
    surface.map_or_else(
        || {
            usage(format!(
                "{option} '{text}': expected {form}, the direction not all zero"
            ))
        },
        Ok,
    )
}

fn closed(file: &str) -> Result<CutSurface, Stop> {
    let s = named_surface::read_file(file)
        .ok_or((
            USAGE_ERR,
            format!("--surface '{file}': expected a .stl, .obj, .gltf or .glb file"),
        ))?
        .map_err(|e| (FAIL, e.to_string()))?;
    let s = ClosedSurface::new(s.surface).map_err(|e| (INVALID, format!("{file}: {e}")))?;
    Ok(CutSurface::Closed(Box::new(s)))
}

fn table(r: &SplitReport, out: &str) -> String {
    let mut lines = Vec::new();
    for b in &r.bodies {
        let pieces = if b.pieces == 1 {
            String::new()
        } else {
            format!(", in {} pieces", b.pieces)
        };
        lines.push(format!(
            "body {}: {} cells, volume {:.6e}{pieces}",
            b.name, b.cells, b.volume
        ));
    }
    for f in &r.faces {
        let off = f
            .off
            .zip(f.off_rms)
            .map_or("on none of the surfaces".into(), |(d, rms)| {
                format!("nodes at most {d:.1e} off the surface, rms {rms:.1e}")
            });
        lines.push(format!(
            "faces {} and {}: {} faces, {} nodes and area {:.6e} each, {off}",
            f.names[0], f.names[1], f.faces, f.nodes, f.area
        ));
    }
    for d in &r.divided {
        lines.push(format!(
            "face {} is on both bodies, and has a name for each part: {}",
            d.name,
            d.parts.join(" and ")
        ));
    }
    if !r.divided.is_empty() {
        lines.push(
            "  (a solid case reads the names of the parts; a flow case and check-mesh know only the whole)".into(),
        );
    }
    lines.push(format!(
        "{} nodes moved, {} edges cut, {} repairs",
        r.moved_nodes, r.cut_edges, r.repairs
    ));
    if let Some([a, b]) = r.worst_quality {
        lines.push(format!(
            "worst cell: quality {a:.4} before, {b:.4} after (1 is regular, 0 is flat)"
        ));
    }
    if r.slivers_before > 0 {
        lines.push(format!("{} slivers were there before", r.slivers_before));
    }
    lines.push(format!("wrote {out}\n"));
    lines.join("\n")
}

fn run(args: &[String]) -> Result<(), Stop> {
    let (mut files, mut json_out) = (Vec::new(), false);
    let (mut body, mut name, mut out) = (None, None, None);
    let mut shapes: Vec<(&str, &str)> = Vec::new();
    let mut rest = args.iter().map(String::as_str);
    while let Some(a) = rest.next() {
        match a {
            "--json" => json_out = true,
            "--body" | "--name" | "--out" | "--cylinder" | "--plane" | "--surface" => {
                let Some(v) = rest.next() else {
                    return usage(format!("{a} needs a value"));
                };
                let once = match a {
                    "--body" => &mut body,
                    "--name" => &mut name,
                    "--out" => &mut out,
                    _ => {
                        shapes.push((a, v));
                        continue;
                    }
                };
                if once.replace(v).is_some() {
                    return usage(format!("{a} is given twice"));
                }
            }
            _ if a.starts_with("--") => return usage(format!("split: unknown option '{a}'")),
            _ => files.push(a),
        }
    }
    let [file] = files[..] else {
        return usage("split takes exactly one mesh");
    };
    let Some(name) = name else {
        return usage("split needs --name, the name of the new body");
    };
    let Some(out) = out else {
        return usage("split needs --out, the .msh file to write");
    };
    if !Path::new(out)
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("msh"))
    {
        return usage(format!("--out '{out}': expected a .msh file"));
    }
    if shapes.is_empty() {
        return usage("split needs at least one of --cylinder, --plane and --surface");
    }
    let mut surfaces: Vec<(String, CutSurface)> = Vec::new();
    for (option, v) in shapes {
        let (given, v) = v.split_once('=').map_or((None, v), |(n, v)| (Some(n), v));
        let kind = &option[2..];
        let like = |n: &str| surfaces.iter().any(|s| s.0 == n);
        let own = || {
            let mut i = 1;
            let mut n = kind.to_string();
            while like(&n) {
                i += 1;
                n = format!("{kind}{i}");
            }
            n
        };
        let n = given.map_or_else(own, str::to_string);
        let s = if option == "--surface" {
            closed(v)?
        } else {
            shape(option, v)?
        };
        surfaces.push((n, s));
    }
    if Path::new(out).exists() {
        return Err((INVALID, format!("{out} exists already")));
    }

    let fail = |e: rcfd_core::Error| (FAIL, e.to_string());
    let (solid, interior) = match solid_split::read_gmsh(file).map_err(fail)? {
        Some(s) => s,
        None => {
            let mesh = super::read_mesh(file, &[]).map_err(|e| (FAIL, e))?;
            solid_split::of_mesh(&mesh).map_err(|e| (INVALID, format!("{file}: {e}")))?
        }
    };
    let request = SplitRequest {
        body: body.map(str::to_string),
        name: name.to_string(),
        surfaces,
    };
    let (mesh, report) = split(&solid, &interior, &request).map_err(|e| (INVALID, format!("{file}: {e}")))?;
    let text = gmsh_write::to_string(&mesh).map_err(fail)?;
    std::fs::write(out, text).map_err(|e| (FAIL, format!("cannot write {out}: {e}")))?;
    for n in &report.notes {
        eprintln!("note: {n}");
    }
    if report.slivers > 0 {
        eprintln!("warning: {} slivers; the worst:", report.slivers);
        for s in &report.worst_slivers {
            eprintln!("warning: {}", sliver_text(s));
        }
    }
    if json_out {
        println!(
            "{:#}",
            json!({"format": "rcfd-split", "version": 1, "file": file, "out": out, "report": report})
        );
    } else {
        print!("{}", table(&report, out));
    }
    Ok(())
}

/// `rcfd split <mesh> --name <new body> --out <file.msh> ...`; see the usage text.
pub fn cmd_split(args: &[String]) -> u8 {
    match run(args) {
        Ok(()) => OK,
        Err((code, msg)) => {
            eprintln!("error: {msg}");
            code
        }
    }
}

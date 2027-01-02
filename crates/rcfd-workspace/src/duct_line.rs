//! Where along a duct the total pressure is lost (F-1733, ADR 1789), from the `solution.vtu` of a finished run. One answer
//! for `sample_field` and `rcfd project sample` with `line: {points, mean: "flow"}` and for `rcfd post <folder> --along`,
//! which needs no project. The numbers are [`rcfd_post::duct_line`]'s.

use crate::{err, RpcError, Workspace, NOT_FOUND, PARAMS, REFUSED, VALIDATION};
use rcfd_api::case::Case;
use rcfd_io::container::{mesh_from_bytes, Container};
use rcfd_io::vtu_volume::{read_volume, Volume};
use rcfd_mesh::Mesh;
use rcfd_post::duct_line::{
    cuts_seen, partings, spread, spread_of, Curve, Cut, Fields, Relation, Spread, Values, MAX_CUTS,
};
use rcfd_post::face_flow;
use rcfd_post::section::Section;
use rcfd_project::Project;
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

/// The field of the answer.
pub const FIELD: &str = "p_total";
/// How many cuts a line has when nobody says.
pub const CUTS: usize = 20;
/// Most points of a line.
pub const MAX_POINTS: usize = 200;
/// A share of flow back above which the answer has a note.
const BACK: f64 = 0.01;
/// How much less area and flow than its neighbour the first or the last cut may have without a note.
const SHORT: f64 = 0.02;
/// The result file of a run.
const FILE: &str = "solution.vtu";
/// The file beside it with the solver's fluxes through the faces.
const FLUXES: &str = "restart.rcfd";
/// How far the state in [`FLUXES`] may be from the solution: a part of the largest speed and of the mesh's size.
const SAME: f64 = 1e-9;

/// A run: its name in the answer, its result file and its case.
pub struct Source {
    /// Name.
    pub name: String,
    /// The `solution.vtu`.
    pub file: PathBuf,
    /// The case it was made with.
    pub case: Case,
}

/// The relation of a case with its description, the pressure field it takes, and what is to be said beside.
struct Setting {
    relation: Relation,
    said: Value,
    pressure: &'static str,
    notes: Vec<&'static str>,
}

fn setting(case: &Case) -> Result<Setting, String> {
    let get = |k: &str| case.get(k).unwrap_or(Value::Null);
    let positive = |k: &str| {
        let v = get(k).as_f64().filter(|x| x.is_finite() && *x > 0.0);
        v.ok_or_else(|| format!("{k} of the case is no positive number"))
    };
    let refuse = |why: &str| Err(format!("no total pressure is given for this run: {why}"));
    if get("multiphase.enabled") == true {
        return refuse("it has two fluids (multiphase.enabled), and rcfd has no total pressure for a mixture");
    }
    if rcfd_api::sim::has_mesh_overset(case) {
        return refuse("the meshes of [mesh.overset] lie over each other, so a cut would count some flow twice");
    }
    let frame = |n: &String| get(&format!("sources.{n}.type")) == "rotating_frame";
    if case.tree.names("sources").unwrap_or_default().iter().any(frame) {
        return refuse("its velocity is relative to a rotating frame (a source of the type rotating_frame)");
    }
    let gas = |table: &str, pressure| -> Result<(Relation, Value, &'static str), String> {
        let gamma = positive(&format!("{table}.gamma"))?;
        let gas_constant = positive(&format!("{table}.gas_constant"))?;
        let said = json!({"density": "ideal_gas", "gamma": gamma, "gas_constant": gas_constant});
        Ok((Relation::IdealGas { gamma, gas_constant }, said, pressure))
    };
    let algorithm = get("solver.algorithm");
    let density = get("fluid.density");
    let (relation, said, pressure) = if algorithm == "compressible" {
        gas("compressible", "p")?
    } else if density == "ideal_gas" {
        gas("fluid", "p_abs")?
    } else if density == "constant" {
        let rho = positive("physics.rho")?;
        (
            Relation::Constant { rho },
            json!({"density": "constant", "rho": rho}),
            "p",
        )
    } else {
        let why = format!("fluid.density is {density}, and the relation used here holds for constant and ideal_gas");
        return refuse(&why);
    };
    let mut notes = Vec::new();
    let pull = |k: &str| {
        get(k)
            .as_array()
            .is_some_and(|g| g.iter().any(|x| x.as_f64() != Some(0.0)))
    };
    if pull("physics.gravity") || pull("physics.body_force") {
        notes.push("the case has gravity or a body force: p_total changes along it without a loss");
    }
    let steady = match algorithm.as_str() {
        Some("compressible") => get("compressible.mode") == "steady",
        Some("piso" | "pimple") => false,
        _ => true,
    };
    if !steady {
        notes.push("a run in time, at its last state: the flow may differ from cut to cut without an error");
    }
    if rcfd_api::sim::has_mesh_sliding(case) {
        notes.push("the mesh has a sliding interface: a cut across it may be seen as two parts, of which one is taken");
    }
    Ok(Setting {
        relation,
        said,
        pressure,
        notes,
    })
}

fn fields(v: &mut Volume, s: &Setting) -> Result<Fields, String> {
    let missing = |name: &str| {
        format!("the file has no '{name}', which the total pressure needs: did output.fields of the case leave it out?")
    };
    let scalar = |name: &str| v.scalar(name).map(<[f64]>::to_vec).ok_or_else(|| missing(name));
    let gas = matches!(s.relation, Relation::IdealGas { .. });
    Ok(Fields {
        u: v.vector("U").ok_or_else(|| missing("U"))?,
        p: scalar(s.pressure)?,
        t: if gas { Some(scalar("T")?) } else { None },
    })
}

/// A mesh, the flux through each of its faces and the density, or why they do not count.
type Fluxes = Result<(Mesh, Vec<f64>, f64), String>;

/// The mesh, the flux through each of its faces and the density, from the file beside the solution; `None` without that file,
/// and the reason when it does not count (ADR 1824 D3).
fn fluxes(run: &Source, relation: Relation, mesh: &Mesh, u: &[[f64; 3]]) -> Option<Fluxes> {
    let file = run.file.with_file_name(FLUXES);
    if !file.is_file() {
        return None;
    }
    let read = || {
        let Relation::Constant { rho } = relation else {
            return Err("the density of the run is not constant".into());
        };
        if rcfd_api::sim::has_mesh_sliding(&run.case) {
            return Err(
                "the mesh has a sliding interface, and the fluxes may be counted relative to the moving part".into(),
            );
        }
        let unread = |e: String| format!("it cannot be read: {e}");
        let c = Container::read_file(&file).map_err(|e| unread(e.to_string()))?;
        let own = mesh_from_bytes(c.get("mesh").ok_or("it holds no mesh")?).map_err(|e| unread(e.to_string()))?;
        let numbers = |name: &str| c.get_f64s(name).map_err(|e| unread(e.to_string()));
        let (phi, speeds) = (numbers("phi")?, numbers("u")?);
        if own.n_cells() != mesh.n_cells() || phi.len() != own.n_faces() || speeds.len() != 3 * u.len() {
            return Err("it is of another mesh than the solution".into());
        }
        let far = |a: &[f64], b: &[f64; 3]| a.iter().zip(b).map(|(a, b)| (a - b).powi(2)).sum::<f64>().sqrt();
        let (a, b) = (own.cell_centres(), mesh.cell_centres());
        let size = b.iter().map(|x| far(x, &b[0])).fold(0.0, f64::max);
        // written so that no number counts as another state
        if !a.iter().zip(b).all(|(a, b)| far(a, b) <= SAME * size) {
            return Err("it is of another mesh than the solution".into());
        }
        let largest = u.iter().map(|u| far(u, &[0.0; 3])).fold(0.0, f64::max);
        if !speeds.chunks_exact(3).zip(u).all(|(a, b)| far(a, b) <= SAME * largest) {
            return Err("it holds another state than the solution".into());
        }
        Ok((own, phi, rho))
    };
    Some(read())
}

/// The points of a line from JSON.
pub fn points_of(v: &Value) -> Result<Vec<[f64; 3]>, String> {
    let point = |p: &Value| {
        let p: Vec<f64> = p.as_array()?.iter().map(Value::as_f64).collect::<Option<_>>()?;
        <[f64; 3]>::try_from(p).ok().filter(|p| p.iter().all(|x| x.is_finite()))
    };
    let list = v.as_array().filter(|a| (2..=MAX_POINTS).contains(&a.len()));
    let list = list.and_then(|a| a.iter().map(point).collect::<Option<Vec<_>>>());
    list.ok_or_else(|| format!("is a list of 2 to {MAX_POINTS} places [x, y, z] of finite numbers (m)"))
}

/// One run cut along the line: the answer about it and the cuts.
fn one(run: &Source, line: &Curve, n: usize) -> Result<(Value, Vec<Cut>, Relation), RpcError> {
    let no = |code: i64, why: String| err(code, format!("{}: {why}", run.name));
    let s = setting(&run.case).map_err(|e| no(VALIDATION, e))?;
    let text = std::fs::read_to_string(&run.file);
    let text = text.map_err(|e| no(NOT_FOUND, format!("{}: {e}", run.file.display())))?;
    let mut volume = read_volume(&text).map_err(|e| no(VALIDATION, e.to_string()))?;
    drop(text);
    let f = fields(&mut volume, &s).map_err(|e| no(VALIDATION, e))?;
    let faces = fluxes(run, s.relation, &volume.mesh, &f.u);
    let mut by_faces = vec![None; n];
    let mut see = |i: usize, at: ([f64; 3], [f64; 3]), cut: &Section| {
        if let Some(Ok((mesh, phi, rho))) = &faces {
            by_faces[i] = Some(rho * face_flow::through(mesh, phi, at, &cut.cells()));
        }
    };
    let all = cuts_seen(&volume.mesh, &f, s.relation, line, n, Values::Linear, &mut see);
    let all = all.map_err(|e| no(VALIDATION, e.to_string()))?;
    let through = || all.iter().flat_map(|c| c.through.as_ref());
    let first = through().find_map(|t| t.p_total);
    let mut rows = Vec::with_capacity(all.len());
    for (c, by_faces) in all.iter().zip(&by_faces) {
        let mut row = json!({"s": c.s, "point": c.point, "normal": c.normal});
        match &c.through {
            Err(why) => row["why"] = json!(why),
            Ok(t) => {
                row["area"] = json!(t.area);
                row["parts"] = json!(t.parts);
                row["taken"] = json!(t.taken);
                row["away"] = json!(t.away);
                row["p_total"] = json!(t.p_total);
                row["lost"] = json!(t.p_total.zip(first).map(|(p, first)| first - p));
                row["mass_flow"] = json!(t.net());
                row["out"] = json!(t.out);
                row["back"] = json!(t.back);
                row["back_share"] = json!(t.back_share());
                if let Some(q) = by_faces {
                    row["face_flow"] = json!(q);
                }
            }
        }
        rows.push(row);
    }
    let mut notes: Vec<String> = s.notes.iter().map(|n| n.to_string()).collect();
    let both = through().filter(|t| t.back_share() > BACK).count();
    if both > 0 {
        notes.push(format!(
            "through {both} of {n} cuts more than 1 % of the flow goes back (back_share): their mean stands for the net \
             flow only and can lie outside the values in the cut"
        ));
    }
    if through().any(|t| t.net() < 0.0) {
        notes.push("the flow runs against the line in some cuts: lost is then a gain along the flow".into());
    }
    let solid: Vec<f64> = through().map(|t| t.away).filter(|a| *a > 0.0).collect();
    if !solid.is_empty() {
        notes.push(format!(
            "in {} of {n} cuts the line runs through a solid part in the duct: the cut takes the gas round it, at most {:.3e} m \
             from the line (away)",
            solid.len(),
            solid.iter().copied().fold(0.0, f64::max)
        ));
    }
    let split = through().filter(|t| t.taken > 1).count();
    if split > 0 {
        notes.push(format!(
            "in {split} of {n} cuts a solid part splits the duct: its pieces (taken) are counted together"
        ));
    }
    // a plane that is a little oblique to the end face of the mesh leaves it: the usual slip with a line from end to end
    let mut inside = 0..n;
    for (end, next, which) in [(0, 1, "first"), (n - 1, n - 2, "last")] {
        if let (Ok(a), Ok(b)) = (&all[end].through, &all[next].through) {
            let less = |a: f64, b: f64| a.abs() < (1.0 - SHORT) * b.abs();
            if less(a.area, b.area) && less(a.net(), b.net()) {
                inside = if end == 0 { 1..inside.end } else { inside.start..end };
                notes.push(format!(
                    "the {which} cut has less area and less flow than the one beside it: the line may end where the mesh ends \
                     and the cut run out of it; let the line end a little inside the duct"
                ));
            }
        }
    }
    notes.extend(partings(&all[inside]));
    let off = all.iter().filter(|c| c.through.is_err()).count();
    if off > 0 {
        notes.push(format!("{off} of {n} cuts have no value; each says why"));
    }
    let of = |f: Spread| json!({"mean": f.mean, "min": f.min, "max": f.max, "spread": f.spread});
    let flow = spread(&all).map(of);
    let mut said = json!({"run": run.name, "relation": s.said, "cuts": rows, "flow": flow, "notes": notes});
    if let Some(faces) = &faces {
        let known: Vec<f64> = by_faces.iter().flatten().copied().collect();
        let mut about = match faces {
            Ok(_) => spread_of(&known).map_or_else(|| json!({}), of),
            Err(why) => json!({"why": why}),
        };
        about["file"] = json!(FLUXES);
        about["used"] = json!(faces.is_ok());
        said["face_flow"] = about;
    }
    Ok((said, all, s.relation))
}

/// The answer for `run`, and against `other` when given, on the smooth line through `points` with `n` cuts.
pub fn along(run: &Source, other: Option<&Source>, points: &[[f64; 3]], n: usize) -> Result<Value, RpcError> {
    if !(2..=MAX_CUTS).contains(&n) {
        return Err(err(PARAMS, format!("a line has 2 to {MAX_CUTS} cuts, not {n}")));
    }
    let line = Curve::new(points).map_err(|e| err(PARAMS, e.to_string()))?;
    let (mut v, _, relation) = one(run, &line, n)?;
    v["length"] = json!(line.length());
    v["units"] = json!({"length": "m", "p_total": "Pa", "mass_flow": "kg/s"});
    if let Some(other) = other {
        let (o, _, theirs) = one(other, &line, n)?;
        let less = |a: &Value, b: &Value| a.as_f64().zip(b.as_f64()).map(|(a, b)| a - b);
        let rows = v["cuts"].as_array().into_iter().flatten();
        let rows = rows.zip(o["cuts"].as_array().into_iter().flatten());
        let rows: Vec<Value> = rows
            .map(|(a, b)| {
                json!({"s": a["s"], "p_total": less(&a["p_total"], &b["p_total"]), "lost": less(&a["lost"], &b["lost"])})
            })
            .collect();
        if relation != theirs {
            if let Some(notes) = v["notes"].as_array_mut() {
                notes.push(json!("the two runs have different density settings"));
            }
        }
        v["against"] = o;
        v["difference"] = json!(rows);
    }
    Ok(v)
}

/// The run in a results folder, a run's folder or a `solution.vtu`; `case` names its case file where the folder does not
/// belong to a run of a project.
pub fn source_at(path: &Path, case: Option<&Path>) -> Result<Source, RpcError> {
    let files = [path.to_path_buf(), path.join(FILE), path.join("output").join(FILE)];
    let Some(file) = files.into_iter().find(|f| f.is_file()) else {
        return Err(err(NOT_FOUND, format!("{}: no {FILE} there", path.display())));
    };
    let name = path.display().to_string();
    if let Some(at) = case {
        let said = |e: String| err(VALIDATION, format!("{}: {e}", at.display()));
        let case = Case::load(at).map_err(|d| said(d.iter().map(|d| d.to_string()).collect::<Vec<_>>().join("; ")))?;
        return Ok(Source { name, file, case });
    }
    // <project>/runs/<id>/output/solution.vtu
    let full = file
        .canonicalize()
        .map_err(|e| err(NOT_FOUND, format!("{name}: {e}")))?;
    let run = full.ancestors().nth(2).filter(|d| d.join("case.snapshot").is_file());
    let known = run.and_then(|dir| {
        let project = Project::open(dir.ancestors().nth(2)?).ok()?;
        crate::value_state::case_as_run(&project, dir.file_name()?.to_str()?, dir)
    });
    let case = known.ok_or_else(|| {
        let why = "its case is not known, and the total pressure follows from the case's density setting: name it with --case";
        err(VALIDATION, format!("{name}: {why}"))
    })?;
    Ok(Source { name, file, case })
}

impl Workspace {
    fn source_of(&self, id: &str) -> Result<Source, RpcError> {
        let dir = self.project().run_dir(id).ok().filter(|d| d.join("run.json").is_file());
        let dir = dir.ok_or_else(|| err(NOT_FOUND, format!("{id}: no such run")))?;
        let file = dir.join("output").join(FILE);
        if !file.is_file() {
            let why = format!("{id} has no output/{FILE}: a run writes it at its end");
            return Err(err(REFUSED, why));
        }
        let case = self.settings_of(id, &dir);
        let case = case.ok_or_else(|| err(VALIDATION, format!("the case of {id} cannot be read")))?;
        Ok(Source {
            name: id.into(),
            file,
            case,
        })
    }

    /// The answer of `sample_field` for `line: {points, n, mean: "flow", against}`.
    pub(crate) fn along_line(&self, args: &Value) -> Result<Value, RpcError> {
        let empty = Map::new();
        let line = args["line"].as_object().unwrap_or(&empty);
        for (known, given, of) in [
            (&["points", "n", "mean", "against"][..], line, "line."),
            (
                &["run", "field", "line", "reason"][..],
                args.as_object().unwrap_or(&empty),
                "",
            ),
        ] {
            let other = given.iter().find(|(k, v)| !v.is_null() && !known.contains(&k.as_str()));
            if let Some((k, _)) = other {
                let why = format!(
                    "'{of}{k}' does not go with mean: \"flow\", which takes {}",
                    known.join(", ")
                );
                return Err(err(PARAMS, why));
            }
        }
        if args["field"] != FIELD {
            return Err(err(
                PARAMS,
                format!("mean: \"flow\" is given for the field {FIELD} only"),
            ));
        }
        let run = args["run"].as_str().ok_or_else(|| err(PARAMS, "'run' is a run id"))?;
        let points = points_of(&args["line"]["points"]).map_err(|e| err(PARAMS, format!("line.points {e}")))?;
        let n = match line.get("n").filter(|n| !n.is_null()) {
            None => CUTS,
            Some(n) => {
                let whole = n.as_u64().and_then(|n| usize::try_from(n).ok());
                whole.ok_or_else(|| err(PARAMS, "line.n is a whole number"))?
            }
        };
        let other = match line.get("against").filter(|a| !a.is_null()) {
            None => None,
            Some(a) => {
                let id = a.as_str().ok_or_else(|| err(PARAMS, "line.against is a run id"))?;
                Some(self.source_of(id)?)
            }
        };
        along(&self.source_of(run)?, other.as_ref(), &points, n)
    }
}

/// The answer as CSV, one line for each cut.
pub fn csv(v: &Value) -> String {
    const OF: [&str; 10] = [
        "area",
        "parts",
        "p_total",
        "lost",
        "mass_flow",
        "out",
        "back",
        "back_share",
        "taken",
        "away",
    ];
    let text = |v: &Value| if v.is_number() { v.to_string() } else { String::new() };
    let two = v.get("against").is_some();
    let faces = |v: &Value| v["face_flow"]["used"] == true;
    let (own, theirs) = (faces(v), faces(&v["against"]));
    let mut out = format!("s,x,y,z,nx,ny,nz,{}", OF.join(","));
    if two {
        out += ",against_p_total,against_lost,against_mass_flow,p_total_difference,lost_difference";
    }
    out += ",why";
    for (is, name) in [(own, ",face_flow"), (theirs, ",against_face_flow")] {
        out += if is { name } else { "" };
    }
    out += "\n";
    for (i, c) in v["cuts"].as_array().into_iter().flatten().enumerate() {
        let mut row = vec![text(&c["s"])];
        row.extend(
            ["point", "normal"]
                .iter()
                .flat_map(|k| (0..3).map(move |j| text(&c[k][j]))),
        );
        row.extend(OF.iter().map(|k| text(&c[k])));
        let mut why = c["why"].as_str().unwrap_or_default();
        if two {
            let o = &v["against"]["cuts"][i];
            row.extend(["p_total", "lost", "mass_flow"].iter().map(|k| text(&o[k])));
            row.extend(["p_total", "lost"].iter().map(|k| text(&v["difference"][i][k])));
            if why.is_empty() {
                why = o["why"].as_str().unwrap_or_default();
            }
        }
        row.push(format!("\"{}\"", why.replace('"', "\"\"")));
        row.extend(own.then(|| text(&c["face_flow"])));
        row.extend(theirs.then(|| text(&v["against"]["cuts"][i]["face_flow"])));
        out += &(row.join(",") + "\n");
    }
    out
}

fn table(v: &Value, difference: Option<&Value>) -> String {
    let num = |v: &Value| v.as_f64().map_or("-".into(), |x| format!("{x:.5e}"));
    let mut out = format!(
        "{}\n{:>12} {:>13} {:>13} {:>13} {:>13} {:>8}",
        v["run"].as_str().unwrap_or_default(),
        "s [m]",
        "area [m2]",
        "p_total [Pa]",
        "lost [Pa]",
        "flow [kg/s]",
        "back"
    );
    let faces = &v["face_flow"];
    if faces["used"] == true {
        out += &format!(" {:>13}", "by faces");
    }
    if difference.is_some() {
        out += &format!(" {:>13} {:>13}", "d p_total", "d lost");
    }
    out += "\n";
    for (i, c) in v["cuts"].as_array().into_iter().flatten().enumerate() {
        out += &format!("{:>12}", num(&c["s"]));
        if let Some(why) = c["why"].as_str() {
            out += &format!(" {why}\n");
            continue;
        }
        for k in ["area", "p_total", "lost", "mass_flow"] {
            out += &format!(" {:>13}", num(&c[k]));
        }
        out += &format!(" {:>6.2} %", 100.0 * c["back_share"].as_f64().unwrap_or(0.0));
        if faces["used"] == true {
            out += &format!(" {:>13}", num(&c["face_flow"]));
        }
        if let Some(d) = difference {
            out += &format!(" {:>13} {:>13}", num(&d[i]["p_total"]), num(&d[i]["lost"]));
        }
        out += "\n";
    }
    let f = &v["flow"];
    if let Some(s) = f["spread"].as_f64() {
        let (mean, least, most) = (num(&f["mean"]), num(&f["min"]), num(&f["max"]));
        out += &format!(
            "flow {mean} kg/s, from {least} to {most}: spread {:.3} %, the measure of error in a steady run\n",
            100.0 * s
        );
    }
    if let Some(s) = faces["spread"].as_f64() {
        let (mean, least, most) = (num(&faces["mean"]), num(&faces["min"]), num(&faces["max"]));
        out += &format!(
            "by faces {mean} kg/s, from {least} to {most}: spread {:.5} %, from the solver's own fluxes in {FLUXES}\n",
            100.0 * s
        );
    }
    if let Some(why) = faces["why"].as_str() {
        out += &format!("the solver's own fluxes in {FLUXES} are not used: {why}\n");
    }
    for n in v["notes"].as_array().into_iter().flatten() {
        out += &format!("note: {}\n", n.as_str().unwrap_or_default());
    }
    out
}

/// The answer as a table to read.
pub fn text(v: &Value) -> String {
    let mut out = table(v, v.get("difference"));
    if let Some(o) = v.get("against") {
        out += "\nagainst (d is the first run less this one)\n";
        out += &table(o, None);
    }
    out
}

//! The shape of a closed surface in numbers (F-1571, ADR 1675 D13, D14): what the command `rcfd shape` and `inspect_mesh`
//! with `shape` share, the request, the refusals and the JSON answer, and the tool's side, where every file is confined to
//! the project. The numbers are of `rcfd_mesh::shape_report`.

use crate::inventory::{page, page_args};
use crate::{err, project_error as perr, text_len, RpcError, Workspace, PARAMS, TEXT_BUDGET, VALIDATION};
use rcfd_io::common::{length_factor, SurfaceImport};
use rcfd_io::named_surface;
use rcfd_mesh::narrow::{narrow_places, Bounds, Narrow};
use rcfd_mesh::shape_report::{check_closed, shape_report, ShapeOptions, ShapeReport, MAX_SECTIONS};
use rcfd_mesh::wall_shape::FEATURE_ANGLE_DEG;
use rcfd_project::atomic;
use serde_json::{json, Value};

/// What is asked of a surface. Lengths are in its own unit; regions have their names.
#[derive(Debug, Clone, Default)]
pub struct ShapeRequest {
    /// The length the surface is in; required.
    pub unit: Option<String>,
    /// See [`ShapeOptions::within`].
    pub within: Option<f64>,
    /// See [`ShapeOptions::pull`].
    pub pull: Option<[f64; 3]>,
    /// The pairs of regions whose distance is wanted.
    pub between: Vec<(String, String)>,
    /// See [`ShapeOptions::spacing`].
    pub spacing: Option<f64>,
    /// Join points nearer than this first.
    pub weld: Option<f64>,
    /// The regions whose roundness is wanted.
    pub round: Vec<String>,
    /// See [`ShapeOptions::sections`].
    pub sections: Option<usize>,
    /// The cell size for which narrow places are named (F-1765, ADR 1821).
    pub size: Option<f64>,
}

/// Why there is no report.
#[derive(Debug, Clone, PartialEq)]
pub enum NoShape {
    /// The request is at fault: the key and what is wrong with it.
    Asked(&'static str, String),
    /// The surface is not closed.
    Open(String),
    /// Anything else.
    Failed(String),
}

fn length(key: &'static str, v: Option<f64>) -> Result<(), NoShape> {
    match v {
        Some(v) if !(v.is_finite() && v > 0.0) => Err(NoShape::Asked(key, format!("{v} is not a length above zero"))),
        _ => Ok(()),
    }
}

impl ShapeRequest {
    /// Refuses what is wrong without reading a file; gives the metres in the unit.
    pub fn check(&self) -> Result<f64, NoShape> {
        let Some(unit) = self.unit.as_deref() else {
            let why = "the length the file is in is required, for example mm; it is never guessed";
            return Err(NoShape::Asked("unit", why.into()));
        };
        let metres = length_factor(unit).map_err(|e| NoShape::Asked("unit", e.to_string()))?;
        length("within", self.within)?;
        length("spacing", self.spacing)?;
        length("weld", self.weld)?;
        length("size", self.size)?;
        if self
            .pull
            .is_some_and(|d| d == [0.0; 3] || d.iter().any(|x| !x.is_finite()))
        {
            return Err(NoShape::Asked(
                "pull",
                "expected three finite numbers, not all zero".into(),
            ));
        }
        if self.sections.is_some_and(|n| !(1..=MAX_SECTIONS).contains(&n)) {
            return Err(NoShape::Asked("sections", format!("expected 1 to {MAX_SECTIONS}")));
        }
        Ok(metres)
    }

    /// The report of `s`, which was read from `file`, its narrow places if a cell size is asked for, and the JSON document of
    /// both.
    pub fn report(&self, s: SurfaceImport, file: &str) -> Result<(ShapeReport, Option<Narrow>, Value), NoShape> {
        let metres = self.check()?;
        let failed = |e: &dyn std::fmt::Display| NoShape::Failed(format!("{file}: {e}"));
        let s = match self.weld {
            Some(l) => named_surface::weld(&s, l).map_err(|e| failed(&e))?,
            None => s,
        };
        let names = &s.patches;
        let tag = |key: &'static str, name: &str| {
            let at = names.iter().position(|n| n == name);
            at.map(|k| k as u32).ok_or_else(|| {
                let all = names.join(", ");
                NoShape::Asked(key, format!("no region '{name}'; there are: {all}"))
            })
        };
        let mut opt = ShapeOptions {
            spacing: self.spacing,
            within: self.within,
            pull: self.pull,
            ..Default::default()
        };
        opt.sections = self.sections.unwrap_or(opt.sections);
        for (a, b) in &self.between {
            if a == b {
                return Err(NoShape::Asked("between", format!("'{a}' twice: expected two regions")));
            }
            opt.between.push((tag("between", a)?, tag("between", b)?));
        }
        for r in &self.round {
            opt.round.push(tag("round", r)?);
        }
        check_closed(&s.surface, names).map_err(|e| NoShape::Open(format!("{file}: {e}")))?;
        let mut r = shape_report(&s.surface, names, &opt).map_err(|e| failed(&e))?;
        r.notes.splice(0..0, s.notes);
        let mut doc = serde_json::to_value(&r).map_err(|e| NoShape::Failed(e.to_string()))?;
        doc["format"] = json!("rcfd-shape-report");
        doc["version"] = json!(1);
        doc["file"] = json!(file);
        doc["unit"] = json!(self.unit.as_deref().map(str::trim));
        doc["metres_per_unit"] = json!(metres);
        doc["pull"] = json!(self.pull);
        doc["within"] = json!(self.within);
        let places = |size| narrow_places(&s.surface, names, Bounds::Part, size, FEATURE_ANGLE_DEG);
        let narrow = self.size.map(places);
        if let Some(n) = &narrow {
            doc["narrow"] = json!(n);
        }
        Ok((r, narrow, doc))
    }
}

fn asked(key: &str, why: impl std::fmt::Display) -> RpcError {
    err(PARAMS, format!("shape.{key}: {why}"))
}

/// `shape` of the arguments, and the project path of `result`.
fn request(shape: &Value) -> Result<(ShapeRequest, Option<&str>), RpcError> {
    let keys = shape.as_object().ok_or_else(|| err(PARAMS, "shape: an object"))?;
    let mut q = ShapeRequest::default();
    let mut result = None;
    for (key, v) in keys {
        let number = || v.as_f64().ok_or_else(|| asked(key, "a number"));
        let text = || v.as_str().ok_or_else(|| asked(key, "a text"));
        let list = || v.as_array().ok_or_else(|| asked(key, "a list"));
        let name = |v: &Value| {
            v.as_str()
                .map(String::from)
                .ok_or_else(|| asked(key, "names of regions"))
        };
        match key.as_str() {
            "unit" => q.unit = Some(text()?.to_string()),
            "within" => q.within = Some(number()?),
            "spacing" => q.spacing = Some(number()?),
            "weld" => q.weld = Some(number()?),
            "size" => q.size = Some(number()?),
            "sections" => q.sections = Some(v.as_u64().ok_or_else(|| asked(key, "a whole number"))? as usize),
            "result" => result = Some(text()?),
            "pull" => {
                let d: Option<Vec<f64>> = list()?.iter().map(Value::as_f64).collect();
                let d = d.and_then(|d| <[f64; 3]>::try_from(d).ok());
                q.pull = Some(d.ok_or_else(|| asked(key, "three numbers"))?);
            }
            "round" => q.round = list()?.iter().map(name).collect::<Result<_, _>>()?,
            "between" => {
                for p in list()? {
                    let p = p.as_array().map(Vec::as_slice);
                    let Some([a, b]) = p else {
                        return Err(asked(key, "a list of pairs of regions, [[\"a\", \"b\"]]"));
                    };
                    q.between.push((name(a)?, name(b)?));
                }
            }
            _ => {
                let all = "unit, within, pull, between, spacing, weld, size, round, sections, result";
                return Err(asked(key, format!("no such key; there are: {all}")));
            }
        }
    }
    Ok((q, result))
}

fn refusal(e: NoShape) -> RpcError {
    match e {
        NoShape::Asked(key, why) => asked(key, why),
        NoShape::Open(m) | NoShape::Failed(m) => err(VALIDATION, m),
    }
}

impl Workspace {
    /// `inspect_mesh` with `shape` (ADR 1675 D14): the report of a surface file of the project, of a mesh under `meshes/`,
    /// or of a case's mesh, its regions paged. Reads only.
    pub(crate) fn inspect_shape(&self, args: &Value, shape: &Value) -> Result<Value, RpcError> {
        let (q, result) = request(shape)?;
        q.check().map_err(refusal)?;
        let (offset, limit) = page_args(args)?;
        let displacement = match result {
            Some(given) => {
                let p = self.project.resolve(given).map_err(perr)?;
                let bytes = atomic::read(&p).map_err(perr)?;
                let text = std::str::from_utf8(&bytes).map_err(|_| asked("result", format!("{given} is not text")))?;
                let d = named_surface::displacement(text);
                Some(d.map_err(|e| err(VALIDATION, format!("shape.result: {given}: {e}")))?)
            }
            None => None,
        };
        let (s, file) = self.shape_surface(args, displacement.as_deref())?;
        let (_, _, mut whole) = q.report(s, &file).map_err(refusal)?;
        let Value::Array(regions) = whole["regions"].take() else {
            return Err(err(VALIDATION, "the report has no regions"));
        };
        whole["regions_total"] = json!(regions.len());
        whole["offset"] = json!(offset);
        if text_len(&whole) > TEXT_BUDGET * 3 / 4 {
            return Err(err(
                VALIDATION,
                "the answer is too long: ask for fewer sections, round regions or pairs",
            ));
        }
        let (list, next) = page(&whole, &regions, offset, limit, TEXT_BUDGET);
        whole["regions"] = json!(list);
        whole["next_offset"] = json!(next);
        Ok(whole)
    }

    /// The surface of `case` or `path`, and the file's name in the project.
    fn shape_surface(&self, args: &Value, displacement: Option<&[f64]>) -> Result<(SurfaceImport, String), RpcError> {
        let of = |key: &str| args.get(key).and_then(Value::as_str);
        let given = match (of("case"), of("path")) {
            (Some(c), None) => c,
            (None, Some(p)) => p,
            _ => return Err(err(PARAMS, "inspect_mesh: give exactly one of case and path")),
        };
        let p = self.project.resolve(given).map_err(perr)?;
        let file = self.rel(&p);
        let failed = |e: &dyn std::fmt::Display| err(VALIDATION, format!("{file}: {e}"));
        if displacement.is_some() && of("case").is_none() {
            return Err(asked("result", "needs the solid case it is a result of, as case"));
        }
        if of("path").is_some() && named_surface::is_surface(&p) {
            let bytes = atomic::read(&p).map_err(perr)?;
            let folder = file.rsplit_once('/').map_or("", |(f, _)| f);
            // a file beside a glTF is one more file named by the caller: the project resolves it, links refused
            let mut refused = None;
            let read = named_surface::from_bytes(&p, &bytes, |name| {
                let rel = if folder.is_empty() {
                    name.to_string()
                } else {
                    format!("{folder}/{name}")
                };
                let read = self.project.resolve(&rel).and_then(|p| atomic::read(&p));
                read.or_else(|e| {
                    refused = Some(perr(e));
                    // the reader stops; its text is not shown, the refusal is
                    rcfd_io::gltf::no_external(name)
                })
            });
            return match (read, refused) {
                (_, Some(e)) => Err(e),
                (read, None) => Ok((read.map_err(|e| failed(&e))?, file.clone())),
            };
        }
        let (mesh, solid) = match of("case") {
            Some(c) => self.case_meshes(c)?,
            None => self.path_meshes(given)?,
        };
        let s = match (mesh, solid) {
            (None, Some(solid)) => named_surface::of_solid(&solid, displacement),
            (Some(_), _) if displacement.is_some() => {
                return Err(asked("result", format!("{file} is not a solid case")));
            }
            (Some(mesh), _) => named_surface::of_mesh(&mesh),
            (None, None) => return Err(err(VALIDATION, format!("{file}: no mesh"))),
        };
        Ok((s.map_err(|e| failed(&e))?, file.clone()))
    }
}

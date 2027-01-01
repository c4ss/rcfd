//! F-1101 (ADR 1355): the mesh files of a study over build parameters. Each variant's mesh is built by the command
//! `build_mesh` as `meshes/<mesh>_v<hash>.rcfdmesh` with its recipe, the hash being that of the family and every
//! parameter. A file is used only when it equals its recipe and the recipe is the variant's.

use super::recorded;
use super::refined::given_again;
use crate::journal::Actor;
use crate::Workspace;
use rcfd_api::built::Step;
use rcfd_api::case::Case;
use rcfd_api::study::VariantMeshes;
use rcfd_project::paths::canonicalize;
use rcfd_project::records::hash_bytes;
use serde_json::{json, Map, Value};
use std::path::Path;
use std::sync::Mutex;

/// The builder for the cases of one project.
#[derive(Debug)]
pub struct ProjectMeshes {
    ws: Workspace,
    /// One build at a time: two points may have one mesh.
    building: Mutex<()>,
    /// What the `reason` of a mesh's journal line starts with.
    maker: String,
}

/// A variant's mesh: its name for `build_mesh`, the value of `mesh.file`, and every parameter.
struct Variant {
    name: String,
    file: String,
    params: Map<String, Value>,
}

/// Equal as recorded values: a number equals its other spelling (`1` and `1.0`).
fn same(a: &Value, b: &Value) -> bool {
    a == b || (a.is_number() && b.is_number() && a.as_f64() == b.as_f64())
}

impl ProjectMeshes {
    /// The builder for the cases of `ws`.
    pub fn new(ws: Workspace) -> ProjectMeshes {
        ProjectMeshes::for_tool(ws, "rcfd study")
    }

    /// [`ProjectMeshes::new`] for the meshes that `maker` asks for (F-1292).
    pub fn for_tool(ws: Workspace, maker: &str) -> ProjectMeshes {
        ProjectMeshes {
            ws,
            building: Mutex::new(()),
            maker: maker.to_string(),
        }
    }

    /// The builder for the project folder that `case`'s file lies in, its journal lines naming the actor `cli`.
    pub fn of_case(case: &Case) -> Result<ProjectMeshes, String> {
        let dir = match case.base_dir.as_os_str().is_empty() {
            true => Path::new("."),
            false => &case.base_dir,
        };
        let dir = canonicalize(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        let root = dir
            .ancestors()
            .find(|d| d.join(rcfd_project::project::MANIFEST).is_file())
            .ok_or_else(|| {
                format!(
                    "a study over a build parameter writes mesh files into a project, and {} lies in none",
                    dir.display()
                )
            })?;
        Ok(ProjectMeshes::new(
            Workspace::open(root)?.with_actor(Actor::this_process("cli")),
        ))
    }

    /// The project.
    pub fn workspace(&self) -> &Workspace {
        &self.ws
    }

    /// The variant of `base` with the build parameters `set` (ADR 1355 D2).
    fn variant(&self, base: &Case, step: &Step, set: &[(String, Value)]) -> Result<Variant, String> {
        let old = base
            .get("mesh.file")
            .ok()
            .and_then(|v| v.as_str().map(String::from))
            .unwrap_or_default();
        let path = canonicalize(&base.base_dir.join(&old)).map_err(|e| format!("mesh.file {old}: {e}"))?;
        let meshes = self.ws.root().join("meshes");
        if canonicalize(&meshes).ok().as_deref() != path.parent() {
            return Err(format!(
                "mesh.file {old} is not directly in {}, where build_mesh writes",
                meshes.display()
            ));
        }
        let mut params = Map::new();
        for (p, v) in &step.params {
            params.insert(p.clone(), v["value"].clone());
        }
        for (p, v) in set {
            params.insert(p.clone(), v.clone());
        }
        let mut key = json!({"family": step.family, "params": params});
        // ADR 1758 D9: the numbers belong to one script
        if let Some((script, hash)) = step.script() {
            let now = self.ws.project.resolve(script).map_err(|e| e.to_string())?;
            let now = std::fs::read(now).map_err(|e| format!("{script}: {e}"))?;
            if hash_bytes(&now) != hash {
                return Err(format!(
                    "{script} is not the script that mesh.file {old} was made from; build that mesh again under a new \
                     name and make a new study"
                ));
            }
            key["script"] = json!(hash);
        }
        let hash = hash_bytes(key.to_string().as_bytes());
        let stem = Path::new(&old).file_stem().and_then(|s| s.to_str()).unwrap_or_default();
        let name = format!("{stem}_v{}", hash.trim_start_matches("fnv64:"));
        let folder = old.rfind(['/', '\\']).map_or("", |i| &old[..=i]);
        Ok(Variant {
            file: format!("{folder}{name}.rcfdmesh"),
            name,
            params,
        })
    }

    /// Build `v`, or make sure that the file of its name is that build (D3, D4).
    fn make(&self, step: &Step, set: &[(String, Value)], v: &Variant, what: &str) -> Result<(), String> {
        let path = self.ws.root().join("meshes").join(format!("{}.rcfdmesh", v.name));
        let _one = self.building.lock().unwrap_or_else(|e| e.into_inner());
        if path.exists() {
            let r = self
                .ws
                .build_mesh(&json!({"name": v.name, "verify": true}))
                .map_err(|e| e.message)?;
            if r["equal"] != true {
                return Err("the file exists and is not the mesh of its recipe; move it away".into());
            }
        } else {
            let mut params = given_again(&step.params);
            for (p, x) in set {
                params.insert(p.clone(), x.clone());
            }
            let reason: String = format!("{}: {what}", self.maker)
                .chars()
                .take(crate::journal::MAX_REASON)
                .collect();
            let args = json!({"name": v.name, "family": step.family, "params": params, "reason": reason});
            self.ws.build_mesh(&args).map_err(|e| e.message)?;
        }
        let (family, values) = rcfd_io::native_mesh::read_recipe(&path)
            .and_then(|(recipe, _)| recorded(&recipe).ok())
            .ok_or("the file's build recipe does not read")?;
        let differs = v
            .params
            .iter()
            .find(|(p, x)| !values.get(*p).is_some_and(|y| same(x, y)))
            .map(|(p, x)| format!("{p} = {}, not {x}", values.get(p).unwrap_or(&Value::Null)));
        match differs {
            _ if family != step.family => Err(format!("the file is of family {family}, not {}", step.family)),
            Some(d) => Err(format!(
                "the file is another variant's: it was built with {d}; move it away"
            )),
            None => Ok(()),
        }
    }
}

impl VariantMeshes for ProjectMeshes {
    fn place(&self, base: &Case, step: &Step, set: &[(String, Value)]) -> Result<String, String> {
        self.variant(base, step, set).map(|v| v.file)
    }

    fn build(&self, base: &Case, step: &Step, set: &[(String, Value)]) -> Result<String, String> {
        let v = self.variant(base, step, set)?;
        let stem = v.name.rsplit_once("_v").map_or("", |(s, _)| s);
        let what = set
            .iter()
            .map(|(p, x)| format!("recipe:{stem}.{p} = {x}"))
            .collect::<Vec<_>>()
            .join(", ");
        self.make(step, set, &v, &what)
            .map_err(|m| format!("meshes/{}.rcfdmesh ({what}) is not built: {m}", v.name))?;
        Ok(v.file)
    }
}

//! F-1098 (ADR 1020): the benchmark registry's mesh recipes as families of `build_mesh`.
//!
//! The registry (`rcfd_io::cases`, F-006) names its own generators in `case.json` (`cavity_2d`, `channel`, `box`,
//! `backward_step`). Each is a family `registry_<generator>` with the registry's parameters (D1); the build is the
//! registry's own `CaseDef::generate_mesh`, called unchanged on a recipe made of the call's parameters (D2). The file,
//! the journal line and the reply are those of the flow families (`build.rs`).

use super::{native_bytes, Built, Refusal, RCFD_VERSION};
use rcfd_io::cases::{CaseDef, MeshRecipe, Reference};
use serde_json::{json, Map, Value};
use std::path::PathBuf;

/// A registry family: its name, the registry's generator and its parameters (sorted).
pub(super) struct RegistryFamily {
    /// The family's name.
    pub name: &'static str,
    /// The registry's generator name (`mesh.generator` of `case.json`).
    pub generator: &'static str,
    /// Its parameters: the keys of `mesh.params`, and `level` for the cavity.
    pub params: &'static [&'static str],
}

/// The registry families (ADR 1020 D1).
pub(super) const REGISTRY_FAMILIES: [RegistryFamily; 4] = [
    RegistryFamily {
        name: "registry_cavity_2d",
        generator: "cavity_2d",
        params: &["level", "n", "size"],
    },
    RegistryFamily {
        name: "registry_channel",
        generator: "channel",
        params: &["l", "n", "two_d", "x_grading", "y_grading", "z_grading"],
    },
    RegistryFamily {
        name: "registry_box",
        generator: "box",
        params: &["l", "n", "x_grading", "y_grading", "z_grading"],
    },
    RegistryFamily {
        name: "registry_backward_step",
        generator: "backward_step",
        params: &["depth", "h_in", "l_in", "l_out", "n", "step", "x_ratio", "y_ratio"],
    },
];

/// The registry family of this name.
pub(super) fn family(name: &str) -> Option<&'static RegistryFamily> {
    REGISTRY_FAMILIES.iter().find(|f| f.name == name)
}

/// The names of the registry families.
pub(super) fn names() -> impl Iterator<Item = &'static str> {
    REGISTRY_FAMILIES.iter().map(|f| f.name)
}

/// D4: the default of a parameter the registry fills in (`Null` for an absent key the registry reads as absent).
fn default_of(p: &str) -> Value {
    match p {
        "level" => json!(0),
        "size" => json!(1.0),
        "two_d" => json!(false),
        _ => Value::Null,
    }
}

/// D3: what is wrong with a given value before the registry's code reads it, if anything.
fn wrong(fam: &RegistryFamily, p: &str, v: &Value) -> Option<String> {
    let len = |n: usize| match v.as_array() {
        Some(a) if a.len() == n => None,
        _ => Some(format!("{p} must be a list of {n} values")),
    };
    match (fam.generator, p) {
        ("box", "n" | "l") => len(3),
        ("backward_step", "n") => len(4),
        (_, "level") => v
            .as_u64()
            .is_none()
            .then(|| "level must be a non-negative integer".to_string()),
        (_, "size" | "x_ratio" | "y_ratio") => (!v.is_number()).then(|| format!("{p} must be a number")),
        (_, "two_d") => (!v.is_boolean()).then(|| "two_d must be true or false".to_string()),
        (_, "x_grading" | "y_grading" | "z_grading") => {
            let ok = v.as_object().is_some_and(|m| {
                m.len() == 1
                    && ["symmetric", "expansion"]
                        .iter()
                        .any(|k| m.get(*k).is_some_and(Value::is_number))
            });
            (!ok).then(|| format!("{p} is {{\"symmetric\": r}} or {{\"expansion\": r}}"))
        }
        _ => None,
    }
}

/// The cells of the build before it is made (F-1365, ADR 1448 D1), as `CaseDef::generate_mesh` reads `n` and `level`; None
/// for an `n` it refuses.
pub(super) fn cells(fam: &RegistryFamily, params: &Map<String, Value>) -> Option<u64> {
    let n: Vec<u64> = params
        .get("n")?
        .as_array()?
        .iter()
        .map(Value::as_u64)
        .collect::<Option<_>>()?;
    match (fam.generator, n.as_slice()) {
        ("cavity_2d", n) => {
            let level = params.get("level").and_then(Value::as_u64).unwrap_or(0) as usize;
            let k = *n.get(level.min(n.len().saturating_sub(1)))?;
            Some(k.saturating_mul(k))
        }
        ("channel" | "box", &[x, y, z]) => Some(x.saturating_mul(y).saturating_mul(z)),
        // no cells upstream of the step below the inlet
        ("backward_step", &[up, down, inlet, step]) => Some(
            up.saturating_mul(inlet)
                .saturating_add(down.saturating_mul(inlet.saturating_add(step))),
        ),
        _ => None,
    }
}

/// The registry's error located in the call's arguments: `/params/<k>` when it names `param '<k>'` of the family.
fn located(fam: &RegistryFamily, message: String) -> Refusal {
    let at = fam
        .params
        .iter()
        .find(|k| message.contains(&format!("param '{k}'")))
        .map_or_else(|| "/params".to_string(), |k| format!("/params/{k}"));
    (at, message)
}

/// D2 to D4: check the parameters, build the mesh by the registry's own code, materialise the parameters, make the
/// recipe and the native file's bytes.
pub(super) fn build(fam: &RegistryFamily, params: &Map<String, Value>) -> Result<Built, Vec<Refusal>> {
    let valid = fam.params.join(", ");
    let mut out = Vec::new();
    for (k, v) in params {
        if !fam.params.contains(&k.as_str()) {
            out.push((
                format!("/params/{k}"),
                format!("unknown parameter '{k}' of family {}; valid: {valid}", fam.name),
            ));
        } else if !v.is_null() {
            if let Some(m) = wrong(fam, k, v) {
                out.push((format!("/params/{k}"), m));
            }
        }
    }
    if !out.is_empty() {
        return Err(out);
    }
    let given = |p: &str| params.get(p).filter(|v| !v.is_null());
    let level = given("level").and_then(Value::as_u64).unwrap_or(0) as usize;
    let recipe_params: Map<String, Value> = params
        .iter()
        .filter(|(k, v)| k.as_str() != "level" && !v.is_null())
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    let case = CaseDef {
        id: fam.name.to_string(),
        title: String::new(),
        description: String::new(),
        physics: Value::Null,
        mesh: MeshRecipe {
            generator: Some(fam.generator.to_string()),
            params: Value::Object(recipe_params),
            note: None,
            file: None,
        },
        boundary_conditions: Value::Null,
        reference: Reference {
            citation: String::new(),
            files: Vec::new(),
            data: Value::Null,
            tolerance: String::new(),
        },
        roadmap: Vec::new(),
        dir: PathBuf::new(),
    };
    let mesh = case
        .generate_mesh(level)
        .map_err(|e| vec![located(fam, e.to_string())])?;
    let mut materialised = Map::new();
    for p in fam.params {
        let value = given(p).cloned().unwrap_or_else(|| default_of(p));
        materialised.insert(p.to_string(), json!({"value": value, "default": given(p).is_none()}));
    }
    let recipe = json!({
        "form": 1,
        "steps": [{
            "kind": "build",
            "family": fam.name,
            "params": Value::Object(materialised.clone()),
            "rcfd_version": RCFD_VERSION,
        }],
    });
    let bytes = native_bytes(&mesh, Default::default(), &recipe)?;
    Ok(Built {
        mesh,
        params: materialised,
        recipe,
        bytes,
    })
}

/// D6: the bytes a recorded registry recipe rebuilds; `None` when the family is not a registry family.
pub(super) fn rebuilt(fam: &str, values: &Map<String, Value>, recipe: &Value) -> Result<Option<Vec<u8>>, Vec<Refusal>> {
    let Some(f) = family(fam) else {
        return Ok(None);
    };
    let built = build(f, values)?;
    native_bytes(&built.mesh, Default::default(), recipe).map(Some)
}

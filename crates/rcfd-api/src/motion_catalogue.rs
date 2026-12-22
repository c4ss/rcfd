//! The motions, connectors and techniques of the catalogue `list_features` (F-1075, ADR 1275): the motion kinds and DOFs,
//! each connector type with its parameters, and each technique with the motions it takes and the regions it needs.
//!
//! The kinds, types and parameters are read from the schemas of `[motions]` and `[connectors]` and from the key tables of
//! their load check ([`crate::motions`]). What the checks of a technique accept is not held as data, so [`TECHNIQUES`]
//! states it (as `MESH_NEEDS` states the mesh needs) and `list_features_f1075.rs` compares it with the checks.

use crate::motions::{
    connectors_schema, motions_schema, CONNECTORS, CONNECTOR_KEYS, DOF, MOTIONS, MOTION_KEYS, ROTATION_KEYS,
    TRANSLATION, TRANSLATION_KEYS,
};
use rcfd_core::settings::{Kind, Schema};
use serde_json::{json, Value};

/// A region the motion of a technique needs.
struct Region {
    path: &'static str,
    kinds: &'static [&'static str],
    need: &'static str,
}

/// A technique that takes a motion of `[motions]`.
struct Technique {
    /// The registry feature.
    feature: &'static str,
    /// The key that names the motion.
    motion_path: &'static str,
    /// The kinds it takes, each with its DOFs.
    motions: &'static [(&'static str, &'static [&'static str])],
    regions: &'static [Region],
    /// The items that state the validation of driving it by a motion.
    items: &'static [&'static str],
}

/// The techniques (ADR 1275 D4).
const TECHNIQUES: &[Technique] = &[
    Technique {
        feature: "sliding",
        motion_path: "mesh.sliding.motion",
        motions: &[("prescribed", &[DOF]), ("solved", &[DOF])],
        regions: &[
            Region {
                path: "motions.{name}.region",
                kinds: &["cell_zone"],
                need: "required: the rotor block of the interface pair, the cell zone rotor of the generators or the \
                       rotor_zone of the mesh.interfaces entry that mesh.sliding.interface names",
            },
            Region {
                path: "motions.{name}.force_patches",
                kinds: &["patch"],
                need: "solved: the walls whose fluid torque loads the motion; empty = the rotor walls",
            },
        ],
        items: &["F-1069"],
    },
    Technique {
        feature: "dynamic_mesh",
        motion_path: "dynamic_mesh.region_motion",
        motions: &[("prescribed", &[DOF]), ("solved", &[DOF, TRANSLATION])],
        regions: &[
            Region {
                path: "dynamic_mesh.moving_patches",
                kinds: &["patch"],
                need: "at least one (a rigid prescribed motion may name none); motions.{name}.region stays empty",
            },
            Region {
                path: "motions.{name}.force_patches",
                kinds: &["patch"],
                need: "solved: the walls whose fluid load drives the motion; empty = the moving patches",
            },
        ],
        items: &["F-1070"],
    },
    Technique {
        feature: "rotating_frame",
        motion_path: "sources.{name}.motion",
        motions: &[("prescribed", &[DOF]), ("solved", &[DOF])],
        regions: &[
            Region {
                path: "sources.{name}.cell_zone",
                kinds: &["cell_zone"],
                need: "the zone of the frame when sources.{name}.zone = cell_zone; motions.{name}.region is empty or \
                       this zone",
            },
            Region {
                path: "sources.{name}.laboratory_walls",
                kinds: &["patch"],
                need: "the walls of the zone at rest in the laboratory; empty = every wall turns with the frame",
            },
            Region {
                path: "motions.{name}.force_patches",
                kinds: &["patch"],
                need:
                    "solved: walls that turn with the frame, whose fluid torque loads the motion; empty = all of them",
            },
        ],
        items: &["F-1071"],
    },
];

/// The roadmap items that state the validation of a motion kind, a DOF or a connector type (ADR 1275 D6).
const ITEMS: &[(&str, &[&str])] = &[
    ("fixed", &["F-1069"]),
    ("prescribed", &["F-1065", "F-1069"]),
    ("solved", &["F-1066", "F-1069"]),
    (DOF, &["F-1066", "F-1069"]),
    (TRANSLATION, &["F-1070"]),
    ("spring", &["F-1062", "F-1069"]),
    ("damper", &["F-1062", "F-1069"]),
    ("constant", &["F-1062", "F-1069"]),
    ("table", &["F-1063", "F-1069"]),
    ("limit", &["F-1063", "F-1069"]),
    ("brake", &["F-1063", "F-1069"]),
    ("controller", &["F-1064", "F-1069"]),
];

/// The validation of `items`, each of them done when written.
fn done(items: &[&str]) -> Value {
    json!({"status": "done", "items": items})
}

/// The validation of the kind, DOF or type `name`; without a row, `todo` with no item (a test refuses it).
fn validation(name: &str) -> Value {
    match ITEMS.iter().find(|(n, _)| *n == name) {
        Some((_, items)) => done(items),
        None => json!({"status": "todo", "items": []}),
    }
}

/// The parameter at `path`; an object is given by its fields.
fn parameters(path: &str, s: &Schema, out: &mut Vec<Value>) {
    if let Kind::Object(fields) = &s.kind {
        for f in fields {
            parameters(&format!("{path}.{}", f.name), &f.schema, out);
        }
        return;
    }
    let mut p = json!({
        "path": path,
        "type": s.to_json_schema()["type"],
        "default": s.default_value(),
        "doc": s.doc,
    });
    if let Kind::Enum { allowed, .. } = &s.kind {
        p["values"] = json!(allowed);
    }
    out.push(p);
}

/// The common parameters of the named table `table`, and each value of its key `by` with the parameters that `keys` gives it.
fn by_value(
    table: &str,
    schema: &Schema,
    by: &str,
    keys: &[(&str, &[&str])],
) -> (Vec<Value>, Vec<(String, Vec<Value>)>) {
    let none = Vec::new();
    let fields = match &schema.kind {
        Kind::Named(item) => match &item.kind {
            Kind::Object(fields) => fields,
            _ => &none,
        },
        _ => &none,
    };
    let list = |wanted: &dyn Fn(&str) -> bool| {
        let mut out = Vec::new();
        for f in fields.iter().filter(|f| wanted(&f.name)) {
            parameters(&format!("{table}.{{name}}.{}", f.name), &f.schema, &mut out);
        }
        out
    };
    let values = match fields.iter().find(|f| f.name == by).map(|f| &f.schema.kind) {
        Some(Kind::Enum { allowed, .. }) => allowed.clone(),
        _ => Vec::new(),
    };
    let common = list(&|k| !keys.iter().any(|(q, _)| *q == k));
    let each = values
        .into_iter()
        .map(|v| {
            let own = list(&|k| keys.iter().any(|(q, owners)| *q == k && owners.contains(&v.as_str())));
            (v, own)
        })
        .collect();
    (common, each)
}

/// Adds the keys `motions`, `connectors` and `techniques` to `page` (ADR 1275 D5); `features` are the entries of
/// [`crate::feature_catalogue::catalogue`].
pub(crate) fn add(page: &mut Value, features: &[Value]) {
    let (common, kinds) = by_value(MOTIONS, &motions_schema(), "kind", &MOTION_KEYS);
    let names: Vec<&str> = kinds.iter().map(|(k, _)| k.as_str()).collect();
    let paths = |keys: &[&str]| -> Vec<String> { keys.iter().map(|k| format!("{MOTIONS}.{{name}}.{k}")).collect() };
    page["motions"] = json!({
        "case_path": format!("{MOTIONS}.{{name}}"),
        "parameters": common,
        "kinds": kinds.iter()
            .map(|(k, p)| json!({"kind": k, "parameters": p, "validation": validation(k)}))
            .collect::<Vec<_>>(),
        "dofs": [
            {"dof": DOF, "kinds": names, "not_with": paths(&TRANSLATION_KEYS), "validation": validation(DOF)},
            {"dof": TRANSLATION, "kinds": ["solved"], "not_with": paths(&ROTATION_KEYS), "validation": validation(TRANSLATION)},
        ],
    });
    let (common, types) = by_value(CONNECTORS, &connectors_schema(), "type", &CONNECTOR_KEYS);
    page["connectors"] = json!({
        "case_path": format!("{CONNECTORS}.{{name}}"),
        "parameters": common,
        "types": types.iter()
            .map(|(t, p)| json!({"type": t, "parameters": p, "validation": validation(t)}))
            .collect::<Vec<_>>(),
    });
    page["techniques"] = TECHNIQUES
        .iter()
        .map(|t| {
            let entry = features.iter().find(|e| e["name"] == t.feature).unwrap_or(&Value::Null);
            json!({
                "name": t.feature,
                "case_path": entry["case_path"],
                "motion_path": t.motion_path,
                "motions": t.motions.iter().map(|(k, d)| json!({"kind": k, "dofs": d})).collect::<Vec<_>>(),
                "regions": t.regions.iter()
                    .map(|r| json!({"path": r.path, "region_kinds": r.kinds, "need": r.need}))
                    .collect::<Vec<_>>(),
                "attachments": entry["attachments"],
                "mesh_needs": entry["mesh_needs"],
                "validation": entry["validation"],
                "motion_validation": done(t.items),
            })
        })
        .collect();
}

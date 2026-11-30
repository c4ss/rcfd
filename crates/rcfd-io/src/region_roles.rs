//! Region roles of an imported mesh: ground-truth files, a scorer for a role assignment and the name-guess baseline
//! (F-1022, ADR 0935).
//!
//! A truth file names every region of a mesh with its role: the kind, the feature (case key) that uses it and its pair
//! partner. An assignment, made by a client or by [`guess_kind_assignment`], gives roles by region name; [`score`] counts
//! per truth region whether the assignment is correct, wrong or missing.

use crate::common::guess_kind;
use rcfd_core::{Error, Result};
use rcfd_mesh::{Mesh, PatchKind};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

/// Entities a region can be.
pub const ENTITIES: &[&str] = &["patch", "cell_zone", "face_zone", "node_set"];
/// Role kinds.
pub const KINDS: &[&str] = &[
    "wall",
    "inlet",
    "outlet",
    "symmetry",
    "empty",
    "periodic",
    "interface",
    "rotor_zone",
    "stator_zone",
    "solid_zone",
    "fixed_support",
    "load_surface",
];
/// Features (case keys of ADR 0932's data model) that use a region.
pub const FEATURES: &[&str] = &[
    "boundaries",
    "mesh.periodic_pairs",
    "mesh.interfaces",
    "sources",
    "solid.materials",
    "solid.node_sets",
    "none",
];

/// The role of one region.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Role {
    /// Role kind, one of [`KINDS`].
    pub kind: String,
    /// The feature that uses the region, one of [`FEATURES`].
    pub feature: String,
    /// The region's pair partner.
    pub partner: Option<String>,
}

/// One region of a truth file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TruthRegion {
    /// Region name as the reader returns it.
    pub name: String,
    /// Entity, one of [`ENTITIES`].
    pub entity: String,
    /// Its role.
    pub role: Role,
}

/// A ground-truth file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Truth {
    /// Mesh name.
    pub mesh: String,
    /// Mesh file or directory, relative to the truth file.
    pub file: String,
    /// Reader: `openfoam` or `gmsh`.
    pub reader: String,
    /// How the mesh was made.
    pub made_by: String,
    /// Every region of the mesh.
    pub regions: Vec<TruthRegion>,
}

/// A role assignment: roles by region name.
pub type Assignment = BTreeMap<String, Role>;

#[derive(Deserialize)]
struct RawRegion {
    name: String,
    #[serde(default)]
    entity: Option<String>,
    kind: String,
    feature: String,
    #[serde(default)]
    partner: Option<String>,
}

#[derive(Deserialize)]
struct RawTruth {
    form: u32,
    mesh: String,
    file: String,
    reader: String,
    made_by: String,
    regions: Vec<RawRegion>,
}

#[derive(Deserialize)]
struct RawAssignment {
    regions: Vec<RawRegion>,
}

fn bad<T>(msg: String) -> Result<T> {
    Err(Error::Io(format!("region roles: {msg}")))
}

fn check_role(r: &RawRegion) -> Result<Role> {
    if !KINDS.contains(&r.kind.as_str()) {
        return bad(format!("region '{}': unknown kind '{}'", r.name, r.kind));
    }
    if !FEATURES.contains(&r.feature.as_str()) {
        return bad(format!("region '{}': unknown feature '{}'", r.name, r.feature));
    }
    Ok(Role {
        kind: r.kind.clone(),
        feature: r.feature.clone(),
        partner: r.partner.clone(),
    })
}

fn no_duplicates(regions: &[RawRegion]) -> Result<()> {
    let mut seen = BTreeSet::new();
    for r in regions {
        if !seen.insert(r.name.as_str()) {
            return bad(format!("region '{}' given twice", r.name));
        }
    }
    Ok(())
}

/// Parse a truth file.
pub fn parse_truth(text: &str) -> Result<Truth> {
    let raw: RawTruth = serde_json::from_str(text).or_else(|e| bad(format!("truth file: {e}")))?;
    if raw.form != 1 {
        return bad(format!("truth file: unknown form {}", raw.form));
    }
    no_duplicates(&raw.regions)?;
    let mut regions = Vec::with_capacity(raw.regions.len());
    for r in &raw.regions {
        let entity = r.entity.clone().unwrap_or_default();
        if !ENTITIES.contains(&entity.as_str()) {
            return bad(format!("region '{}': unknown entity '{entity}'", r.name));
        }
        regions.push(TruthRegion {
            name: r.name.clone(),
            entity,
            role: check_role(r)?,
        });
    }
    Ok(Truth {
        mesh: raw.mesh,
        file: raw.file,
        reader: raw.reader,
        made_by: raw.made_by,
        regions,
    })
}

/// Parse a role assignment (`{"regions": [{name, kind, feature, partner}]}`; other fields are ignored, so a truth file
/// is also an assignment).
pub fn parse_assignment(text: &str) -> Result<Assignment> {
    let raw: RawAssignment = serde_json::from_str(text).or_else(|e| bad(format!("assignment: {e}")))?;
    no_duplicates(&raw.regions)?;
    let mut out = Assignment::new();
    for r in &raw.regions {
        out.insert(r.name.clone(), check_role(r)?);
    }
    Ok(out)
}

/// Outcome for one truth region.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// Kind, feature and partner all equal the truth's.
    Correct,
    /// Assigned, with the fields that differ.
    Wrong(Vec<String>),
    /// Not assigned.
    Missing,
}

/// The score of an assignment against a truth.
#[derive(Debug, Clone, PartialEq)]
pub struct Score {
    /// Per truth region, in the truth's order.
    pub per_region: Vec<(String, Outcome)>,
    /// Correct regions.
    pub correct: usize,
    /// Wrong regions.
    pub wrong: usize,
    /// Missing regions.
    pub missing: usize,
    /// Assigned names that are not truth regions.
    pub unknown: Vec<String>,
    /// Share correct: correct / truth regions.
    pub share: f64,
}

fn show(p: &Option<String>) -> &str {
    p.as_deref().unwrap_or("none")
}

/// Score `assignment` against `truth`.
pub fn score(truth: &Truth, assignment: &Assignment) -> Score {
    let mut per_region = Vec::with_capacity(truth.regions.len());
    let (mut correct, mut wrong, mut missing) = (0, 0, 0);
    for t in &truth.regions {
        let outcome = match assignment.get(&t.name) {
            None => Outcome::Missing,
            Some(a) => {
                let mut diff = Vec::new();
                if a.kind != t.role.kind {
                    diff.push(format!("kind {} (truth {})", a.kind, t.role.kind));
                }
                if a.feature != t.role.feature {
                    diff.push(format!("feature {} (truth {})", a.feature, t.role.feature));
                }
                if a.partner != t.role.partner {
                    diff.push(format!(
                        "partner {} (truth {})",
                        show(&a.partner),
                        show(&t.role.partner)
                    ));
                }
                if diff.is_empty() {
                    Outcome::Correct
                } else {
                    Outcome::Wrong(diff)
                }
            }
        };
        match outcome {
            Outcome::Correct => correct += 1,
            Outcome::Wrong(_) => wrong += 1,
            Outcome::Missing => missing += 1,
        }
        per_region.push((t.name.clone(), outcome));
    }
    let names: BTreeSet<&str> = truth.regions.iter().map(|r| r.name.as_str()).collect();
    let unknown = assignment
        .keys()
        .filter(|k| !names.contains(k.as_str()))
        .cloned()
        .collect();
    let share = if truth.regions.is_empty() {
        0.0
    } else {
        correct as f64 / truth.regions.len() as f64
    };
    Score {
        per_region,
        correct,
        wrong,
        missing,
        unknown,
        share,
    }
}

impl Score {
    /// One line per truth region, then the unknown names and the summary line.
    pub fn report(&self) -> String {
        let mut s = String::new();
        for (name, o) in &self.per_region {
            let _ = match o {
                Outcome::Correct => writeln!(s, "{name}: correct"),
                Outcome::Wrong(d) => writeln!(s, "{name}: wrong ({})", d.join("; ")),
                Outcome::Missing => writeln!(s, "{name}: missing"),
            };
        }
        for u in &self.unknown {
            let _ = writeln!(s, "{u}: unknown (not a region of the truth)");
        }
        let _ = writeln!(
            s,
            "correct {} wrong {} missing {} unknown {} share {}",
            self.correct,
            self.wrong,
            self.missing,
            self.unknown.len(),
            self.share
        );
        s
    }
}

/// The region names of a mesh against a truth: (names of the mesh the truth does not name, truth names the mesh does
/// not have). A `node_set` entry is looked up among the patches, the form a node set takes in a Gmsh file read by rcfd.
pub fn coverage(truth: &Truth, mesh: &Mesh) -> (Vec<String>, Vec<String>) {
    let mut have: BTreeSet<String> = mesh.patches().iter().map(|p| p.name.clone()).collect();
    have.extend(mesh.cell_zones().iter().map(|z| z.name.clone()));
    have.extend(mesh.face_zones().iter().map(|z| z.name.clone()));
    let named: BTreeSet<String> = truth.regions.iter().map(|r| r.name.clone()).collect();
    let unnamed = have.difference(&named).cloned().collect();
    let absent = named.difference(&have).cloned().collect();
    (unnamed, absent)
}

/// The name guess as an assignment: [`guess_kind`] on each patch name; `Generic` gives no entry.
pub fn guess_kind_assignment<'a>(patch_names: impl IntoIterator<Item = &'a str>) -> Assignment {
    let mut out = Assignment::new();
    for n in patch_names {
        let kind = match guess_kind(n) {
            PatchKind::Wall => "wall",
            PatchKind::Inlet => "inlet",
            PatchKind::Outlet => "outlet",
            PatchKind::Symmetry => "symmetry",
            PatchKind::Empty => "empty",
            _ => continue,
        };
        out.insert(
            n.to_string(),
            Role {
                kind: kind.into(),
                feature: "boundaries".into(),
                partner: None,
            },
        );
    }
    out
}

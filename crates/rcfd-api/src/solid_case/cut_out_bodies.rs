//! F-1772 (ADR 1828): `[cut_out.bodies]`, the body of the finished run for each body of a cut-out, named by the user. Two
//! meshes of bodies that touch lie a little in each other at round faces and corners, where the place of a cell does not say
//! which body it belongs to.

use super::cut_out::TABLE;
use super::*;
use rcfd_core::cancel::step;
use rcfd_fem::sample::{Place, Sampler};
use rcfd_io::vtk::CellLabels;
use std::collections::{BTreeMap, BTreeSet};

/// The table of this module in `[cut_out]`.
pub(super) const KEY: &str = "bodies";

/// How far a node of a cut face may lie outside its named body, as a share of the longest edge of the cell there: the height
/// of an arc over its chord for 8 cells round a circle (D4).
pub(super) const OUTSIDE: f64 = 0.1;

/// The arrays with the names of the cells in the file of a run, in the order in which a name is looked for (D1).
const KINDS: [&str; 3] = ["body", "element_set", "material"];

/// The schema of `[cut_out.bodies]`.
pub(super) fn schema() -> Schema {
    let place = Schema::list(Schema::float(0.0).dim(Dimension::LENGTH));
    let entry = Schema::object()
        .doc("A body of the cut-out and the body of the finished run it belongs to (F-1772, ADR 1828)")
        .field(
            "element_set",
            Schema::string("").doc("The element set of this mesh (required)"),
        )
        .field(
            "finished",
            Schema::string("").doc("The name in the finished run: of a body, an element set or a material"),
        )
        .field(
            "finished_at",
            place.doc("In the place of finished: a place inside the body of the finished run (3 lengths)"),
        );
    Schema::named(entry).doc("The body of the finished run for each body of the cut-out; absent = by their places")
}

/// How the finished run names the body of an entry.
#[derive(Debug, Clone, PartialEq)]
struct Entry {
    name: String,
    set: String,
    /// `finished` and the kind of name it is, or `finished_at`.
    given: Value,
    /// The bodies of the finished run it allows.
    allowed: BTreeSet<usize>,
}

/// How far the nodes of a body lie outside.
#[derive(Debug, Clone, Default, PartialEq)]
pub(super) struct Distances {
    nodes: usize,
    outside: usize,
    largest: f64,
    at: Option<(Vec3, f64)>,
}

impl Distances {
    pub(super) fn add(&mut self, p: &Place, x: Vec3, limit: f64) {
        self.nodes += 1;
        self.outside += usize::from(p.distance > 0.0);
        if p.distance > self.largest {
            (self.largest, self.at) = (p.distance, Some((x, limit)));
        }
    }

    fn add_to(&self, out: &mut Map<String, Value>) {
        out.insert("nodes".into(), json!(self.nodes));
        out.insert("nodes_outside".into(), json!(self.outside));
        out.insert("largest_distance".into(), json!(self.largest));
        if let Some((x, limit)) = self.at {
            out.insert("largest_distance_at".into(), json!(x));
            out.insert("limit".into(), json!(limit));
        }
    }
}

/// The bodies of the cut-out that the user named.
#[derive(Debug, Clone, Default)]
pub(super) struct Named {
    entries: Vec<Entry>,
    /// For a body of the cut-out its entry.
    of: BTreeMap<usize, usize>,
    /// For each entry the cells that were looked at, and how many of them have their centre outside.
    cells: Vec<(usize, usize)>,
    /// The volume of those cells, and of those outside.
    volumes: Vec<(f64, f64)>,
}

fn key(name: &str, k: &str) -> String {
    format!("{TABLE}.{KEY}.{name}.{k}")
}

/// The bodies of the finished run with a cell of the name `name`, and the kind of name.
fn by_name(labels: &[CellLabels], name: &str, sampler: &Sampler) -> Option<(&'static str, BTreeSet<usize>)> {
    KINDS.into_iter().find_map(|kind| {
        let numbered = labels.iter().filter(|l| l.name == kind).find_map(|l| {
            let (_, number) = l.names.iter().find(|(n, _)| n == name)?;
            Some((l, *number))
        });
        // a set that meets a smaller one has an array of its own
        let own = || {
            labels
                .iter()
                .find(|l| l.name == format!("{kind}:{name}"))
                .map(|l| (l, 1))
        };
        let (l, number) = numbered.or_else(own)?;
        let cells = l.values.iter().enumerate().filter(|(_, v)| **v == number);
        let found: BTreeSet<usize> = cells.map(|(e, _)| sampler.part_of(e)).collect();
        (!found.is_empty()).then_some((kind, found))
    })
}

/// All names in the file, for a refusal.
fn known(labels: &[CellLabels]) -> String {
    let mut out = BTreeSet::new();
    for l in labels {
        out.extend(l.names.iter().map(|(n, _)| n.as_str()));
        out.extend(l.name.split_once(':').map(|(_, n)| n));
    }
    out.into_iter().collect::<Vec<_>>().join(", ")
}

impl Named {
    pub(super) fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The entry of the body `root` of the cut-out.
    pub(super) fn entry(&self, root: usize) -> Option<usize> {
        self.of.get(&root).copied()
    }

    /// The name of an entry.
    pub(super) fn name(&self, entry: usize) -> &str {
        &self.entries[entry].name
    }

    /// `part_of` without the nodes of the bodies that have an entry.
    pub(super) fn others(&self, part_of: &[Option<usize>]) -> Vec<Option<usize>> {
        let other = |r: &Option<usize>| r.filter(|r| !self.of.contains_key(r));
        part_of.iter().map(other).collect()
    }

    pub(super) fn none(&self) -> Vec<Distances> {
        vec![Distances::default(); self.entries.len()]
    }

    /// The entry of the report (D6): `cut` of the nodes on the cut faces, `heat` of all nodes that took a temperature.
    pub(super) fn said(&self, cut: &[Distances], heat: Option<&[Distances]>) -> Value {
        let mut out = Map::new();
        for (i, e) in self.entries.iter().enumerate() {
            let mut v = e.given.as_object().cloned().unwrap_or_default();
            v.insert("element_set".into(), json!(e.set));
            cut[i].add_to(&mut v);
            v.insert("cells".into(), json!(self.cells[i].0));
            v.insert("cells_outside".into(), json!(self.cells[i].1));
            let (all, outside) = self.volumes[i];
            v.insert(
                "volume_outside".into(),
                json!(if all > 0.0 { outside / all } else { 0.0 }),
            );
            if let Some(h) = heat {
                let mut own = Map::new();
                h[i].add_to(&mut own);
                // no node is refused for the distance of its temperature
                own.remove("limit");
                v.insert("temperature".into(), Value::Object(own));
            }
            out.insert(e.name.clone(), Value::Object(v));
        }
        Value::Object(out)
    }
}

impl SolidCase {
    /// The refusals of `[cut_out.bodies]` that need no mesh.
    pub(super) fn cut_out_bodies_errors(&self, table: &Value) -> Vec<Diagnostic> {
        let t = &self.text;
        let mut out = Vec::new();
        for name in sorted_names(&table[KEY]) {
            let v = &table[KEY][&name];
            if str_at(v, "element_set").is_empty() {
                out.push(diag(
                    t,
                    &key(&name, "element_set"),
                    "required: an element set of this mesh",
                ));
            }
            let (by, at) = (str_at(v, "finished"), floats(v, "finished_at"));
            if by.is_empty() == at.is_empty() {
                let m = "required, or finished_at in its place, and not both: the body of the finished run";
                out.push(diag(t, &key(&name, "finished"), m));
            } else if !at.is_empty() && at.len() != 3 {
                let m = format!("expected 3 values, got {}", at.len());
                out.push(diag(t, &key(&name, "finished_at"), m));
            }
        }
        out
    }

    /// Reads the entries: which bodies of the finished run each one allows, and for which bodies of the cut-out it holds.
    pub(super) fn cut_out_named(
        &self,
        table: &Value,
        mesh: &SolidMesh,
        part_of: &[Option<usize>],
        sampler: &Sampler,
        finished: (&SolidMesh, &Path),
    ) -> Result<Named, Vec<Diagnostic>> {
        let names = sorted_names(&table[KEY]);
        if names.is_empty() {
            return Ok(Named::default());
        }
        let one = |name: &str, k: &str, m: String| vec![diag(&self.text, &key(name, k), m)];
        let (whole, path) = finished;
        let labels = rcfd_io::vtu_read::read_cell_labels(path)
            .map_err(|m| vec![diag(&self.text, "cut_out.result", format!("{}: {m}", path.display()))])?;
        let labels: Vec<CellLabels> = labels
            .into_iter()
            .filter(|l| l.values.len() == whole.n_elements())
            .collect();
        let bodies: BTreeSet<usize> = (0..whole.n_elements()).map(|e| sampler.part_of(e)).collect();
        let mut named = Named::default();
        for name in names {
            let v = &table[KEY][&name];
            let set = str_at(v, "element_set").to_string();
            let Some(cells) = mesh.element_set(&set) else {
                let known: Vec<&str> = mesh.element_set_names().collect();
                let m = format!(
                    "element set '{set}' does not exist (element sets: {})",
                    known.join(", ")
                );
                return Err(one(&name, "element_set", m));
            };
            let by = str_at(v, "finished");
            let (given, allowed) = if by.is_empty() {
                let at = vec3_of(&floats(v, "finished_at"));
                let holds = |b: &usize| sampler.find(at, Some(*b), 0.0).is_some();
                let found: BTreeSet<usize> = bodies.iter().copied().filter(holds).collect();
                if found.len() != 1 {
                    let m = match found.len() {
                        0 => format!("{at:?} lies in no body of the finished run: give a place inside it"),
                        n => format!("{at:?} lies in {n} bodies of the finished run: give a place inside one alone"),
                    };
                    return Err(one(&name, "finished_at", m));
                }
                (json!({"finished_at": at}), found)
            } else if let Some((kind, found)) = by_name(&labels, by, sampler) {
                (json!({"finished": by, "found_as": kind}), found)
            } else {
                let known = known(&labels);
                let m = if known.is_empty() {
                    "the finished run has no names: it is older than they are, or has one material and no [bodies]. Give a \
                     place inside the body: finished_at"
                        .to_string()
                } else {
                    format!("the finished run has no body, element set or material '{by}' (it has: {known})")
                };
                return Err(one(&name, "finished", m));
            };
            let i = named.entries.len();
            for &e in cells {
                let Some(root) = part_of[mesh.element_nodes(e)[0]] else {
                    continue;
                };
                match named.of.get(&root) {
                    Some(&other) if other != i => {
                        if named.entries[other].allowed != allowed {
                            let m = format!(
                                "it lies in the same body of this mesh as that of {TABLE}.{KEY}.{}, and names another body of \
                                 the finished run",
                                named.entries[other].name
                            );
                            return Err(one(&name, "element_set", m));
                        }
                    }
                    _ => {
                        named.of.insert(root, i);
                    }
                }
            }
            named.entries.push(Entry {
                name,
                set,
                given,
                allowed,
            });
        }
        named.cells = vec![(0, 0); named.entries.len()];
        named.volumes = vec![(0.0, 0.0); named.entries.len()];
        Ok(named)
    }

    /// The body of the finished run for each named body of the cut-out that has cells in `cells`, pairs of a cell and its body;
    /// a pair that does not fit is refused (D2, D4).
    pub(super) fn cut_out_pairs(
        &self,
        mesh: &SolidMesh,
        sampler: &Sampler,
        cells: &[(usize, usize)],
        named: &mut Named,
    ) -> Result<BTreeMap<usize, usize>, Vec<Diagnostic>> {
        let mut by_body: BTreeMap<usize, Vec<(Vec3, f64)>> = BTreeMap::new();
        for &(e, root) in cells.iter().filter(|(_, root)| named.of.contains_key(root)) {
            by_body
                .entry(root)
                .or_default()
                .push((centre(mesh, e), mesh.element_volume(e)));
        }
        let mut out = BTreeMap::new();
        for (root, cells) in by_body {
            let i = named.of[&root];
            let entry = &named.entries[i];
            // the cells and the volume that each allowed body holds, and if there is none the closest one; by volume, since a
            // fine mesh has most of its cells where the two meshes differ (D8)
            let mut held: BTreeMap<usize, (usize, f64)> = BTreeMap::new();
            let mut first: Option<(f64, usize)> = None;
            for (k, &(x, volume)) in cells.iter().enumerate() {
                step(k);
                for &b in &entry.allowed {
                    let reach = first.map_or(f64::INFINITY, |f| f.0);
                    let Some(p) = sampler.find(x, Some(b), reach) else {
                        continue;
                    };
                    if p.distance == 0.0 {
                        let h = held.entry(b).or_default();
                        *h = (h.0 + 1, h.1 + volume);
                    }
                    if first.is_none_or(|f| p.distance < f.0) {
                        first = Some((p.distance, b));
                    }
                }
            }
            let most = held.iter().max_by(|a, b| a.1 .1.total_cmp(&b.1 .1).then(b.0.cmp(a.0)));
            let Some(body) = most.map(|(b, _)| *b).or(first.map(|f| f.1)) else {
                continue;
            };
            let (inside, volume) = held.get(&body).copied().unwrap_or_default();
            let all: f64 = cells.iter().map(|c| c.1).sum();
            // written so that no number counts as outside
            let fits = 2.0 * volume >= all;
            if !fits {
                let off = cells
                    .iter()
                    .map(|c| c.0)
                    .find(|x| sampler.find(*x, Some(body), 0.0).is_none());
                let m = format!(
                    "{} of {} cells of this body, {:.0} % of their volume, as at {:?}, lie outside the body of the finished run \
                     that it is given: is it the right one?",
                    cells.len() - inside,
                    cells.len(),
                    100.0 * (1.0 - volume / all),
                    off.unwrap_or_default()
                );
                return Err(vec![diag(&self.text, &format!("{TABLE}.{KEY}.{}", entry.name), m)]);
            }
            named.cells[i].0 += cells.len();
            named.cells[i].1 += cells.len() - inside;
            named.volumes[i].0 += all;
            named.volumes[i].1 += (all - volume).max(0.0);
            out.insert(root, body);
        }
        Ok(out)
    }
}

/// The mean of the corners of a cell.
pub(super) fn centre(mesh: &SolidMesh, e: usize) -> Vec3 {
    let corners = &mesh.element_nodes(e)[..mesh.element_kind(e).corners()];
    [0, 1, 2].map(|k| {
        let sum: f64 = corners.iter().map(|&n| mesh.nodes()[n][k]).sum();
        sum / corners.len() as f64
    })
}

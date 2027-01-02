//! F-1665 (ADR 1747): where `[fatigue]` judges a part. A place is a node with one of the materials that meet there: it has
//! the stress of that material alone and its strengths, and the node shows the worst of its places. A part whose different
//! materials share no node has one place for each node.

use super::*;
use rcfd_fem::recover::{first_equal_materials, nodal_average_by_material};

const NOTE: &str = "each material at a shared node is judged with its own stress; at the edge where a joint of two materials \
                    meets a free surface the stress grows with every finer mesh, so a worst node there says more of the \
                    mesh than of the part";

/// The places of a model: the nodes with their first material, then the further materials of shared nodes.
#[derive(Debug, Clone, PartialEq)]
pub struct Places {
    nodes: usize,
    /// The node of each place and its material, the first of equal ones; `None` at a node of no element.
    at: Vec<(usize, Option<usize>)>,
    /// The entries of [`SolidModel::materials`] at each place: more than one where equal ones meet.
    entries: Vec<Vec<usize>>,
}

/// The place that decides at each node.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Deciding {
    /// On life and damage.
    pub life: Vec<usize>,
    /// On the safety factor; empty without a design life.
    pub safety: Vec<usize>,
    /// On the safety against yield; empty without one.
    pub yielding: Vec<usize>,
    /// On the lower safety factor of both measures of the mean (ADR 1737 D19); empty without them.
    pub lower: Vec<usize>,
}

impl Places {
    /// The places of `model`.
    pub(super) fn of(model: &SolidModel) -> Result<Places, FemError> {
        let (mesh, first) = (model.mesh(), first_equal_materials(model));
        let nodes = mesh.nodes().len();
        let mut found: Vec<Vec<(usize, Vec<usize>)>> = vec![Vec::new(); nodes];
        for (e, &m) in model.material_indices()?.iter().enumerate() {
            for &n in mesh.element_nodes(e) {
                match found[n].iter_mut().find(|(f, _)| *f == first[m]) {
                    Some((_, entries)) if entries.contains(&m) => {}
                    Some((_, entries)) => entries.push(m),
                    None => found[n].push((first[m], vec![m])),
                }
            }
        }
        found.iter_mut().for_each(|f| f.sort_by_key(|(m, _)| *m));
        let (mut at, mut entries) = (Vec::with_capacity(nodes), Vec::with_capacity(nodes));
        for (n, f) in found.iter_mut().enumerate() {
            let (m, e) = if f.is_empty() {
                (None, Vec::new())
            } else {
                let (m, e) = f.remove(0);
                (Some(m), e)
            };
            at.push((n, m));
            entries.push(e);
        }
        for (n, f) in found.into_iter().enumerate() {
            for (m, e) in f {
                at.push((n, Some(m)));
                entries.push(e);
            }
        }
        Ok(Places { nodes, at, entries })
    }

    /// The nodes of the material `entry` of `model` alone, ascending, each a place that decides for itself (ADR 1771 D5).
    pub(super) fn alone(model: &SolidModel, entry: usize) -> Places {
        let (mesh, set) = (model.mesh(), &model.materials()[entry].0);
        let mut nodes: Vec<usize> = (mesh.element_set(set).unwrap_or_default().iter())
            .flat_map(|&e| mesh.element_nodes(e))
            .copied()
            .collect();
        nodes.sort_unstable();
        nodes.dedup();
        Places {
            nodes: nodes.len(),
            entries: vec![vec![entry]; nodes.len()],
            at: nodes.into_iter().map(|n| (n, Some(entry))).collect(),
        }
    }

    /// The number of places.
    pub(super) fn len(&self) -> usize {
        self.at.len()
    }

    /// The node of a place.
    pub(super) fn node(&self, place: usize) -> usize {
        self.at[place].0
    }

    /// The entries of the materials at a place.
    pub(super) fn entries(&self, place: usize) -> &[usize] {
        &self.entries[place]
    }

    /// Whether different materials share a node.
    fn shared(&self) -> bool {
        self.at.len() > self.nodes
    }

    /// The stress of every place, from the values at the integration points; the error names a node without one.
    pub(super) fn stress(
        &self,
        model: &SolidModel,
        field: &IntegrationPointField,
        values: &[[f64; 6]],
    ) -> Result<Vec<[f64; 6]>, String> {
        let all = nodal_average_by_material(model, field, values).map_err(|e| e.to_string())?;
        self.at
            .iter()
            .map(|&(n, m)| {
                let of = all.get(n).and_then(|at| at.iter().find(|(k, _)| Some(*k) == m));
                of.map(|(_, s)| *s).ok_or_else(|| format!("node {n} has no stress"))
            })
            .collect()
    }

    /// For each node the place that is not `better` than another one of the node; the first of equal ones.
    pub(super) fn decide(&self, better: impl Fn(usize, usize) -> bool) -> Vec<usize> {
        let mut out: Vec<usize> = (0..self.nodes).collect();
        for place in self.nodes..self.at.len() {
            let least = &mut out[self.at[place].0];
            if better(*least, place) {
                *least = place;
            }
        }
        out
    }

    /// Brings `field` from the places to the nodes (D4) and gives the places that decide.
    pub(super) fn to_nodes(&self, field: &mut FatigueField) -> Deciding {
        let p = &field.points;
        let life = self.decide(|a, b| {
            let (a, b) = (&p[a], &p[b]);
            b.life < a.life || (b.life == a.life && b.equivalent_amplitude > a.equivalent_amplitude)
        });
        let safety = if p.iter().all(|x| x.safety_factor.is_some()) {
            self.decide(|a, b| p[b].safety_factor < p[a].safety_factor)
        } else {
            Vec::new()
        };
        if self.shared() {
            let of = |n: usize| PointFatigue {
                safety_factor: safety.get(n).and_then(|&s| p[s].safety_factor),
                ..p[life[n]]
            };
            field.points = (0..self.nodes).map(of).collect();
        }
        Deciding {
            life,
            safety,
            ..Deciding::default()
        }
    }

    /// The name of the material of a place, of all where equal ones meet; `names` are pairs of element set and name.
    fn name(&self, model: &SolidModel, names: &[(String, String)], place: usize) -> String {
        let of = |&m: &usize| {
            let set = &model.materials()[m].0;
            let name = names.iter().find(|(s, _)| s == set).map(|(_, n)| n);
            name.unwrap_or(set).as_str()
        };
        self.entries[place].iter().map(of).collect::<Vec<_>>().join(" and ")
    }

    /// The name of the material of a place where different materials share nodes; `None` elsewhere.
    pub(super) fn material(&self, model: &SolidModel, names: &[(String, String)], place: usize) -> Option<String> {
        self.shared().then(|| self.name(model, names, place))
    }

    /// The text of an error whose point is a place: with the node, and the material at a shared node (D7).
    pub(super) fn error(&self, model: &SolidModel, names: &[(String, String)], text: String) -> String {
        let number = |rest: &str| rest.split(|c: char| !c.is_ascii_digit()).next()?.parse::<usize>().ok();
        let Some(at) = text.find("point ") else { return text };
        let Some(place) = number(&text[at + 6..]).filter(|&p| self.shared() && p < self.len()) else {
            return text;
        };
        let node = self.node(place);
        if (0..self.len()).filter(|&p| self.node(p) == node).count() < 2 {
            return text;
        }
        let (head, tail) = (&text[..at], &text[at + 6 + place.to_string().len()..]);
        format!(
            "{head}point {node}, material '{}'{tail}",
            self.name(model, names, place)
        )
    }

    /// Adds the entries of D6 to the report; `numbers`: whether an entry of the materials uses the numbers of `[fatigue]`.
    pub(super) fn add_to_report(
        &self,
        r: &mut Map<String, Value>,
        model: &SolidModel,
        names: &[(String, String)],
        deciding: &Deciding,
        numbers: impl Fn(usize) -> bool,
    ) {
        if !self.shared() {
            return;
        }
        for (key, of) in [
            ("largest_damage", &deciding.life),
            ("smallest_safety_factor", &deciding.safety),
            ("smallest_yield_safety_factor", &deciding.yielding),
            ("smallest_safety_factor_of_both", &deciding.lower),
        ] {
            let Some(entry) = r.get_mut(key) else { continue };
            let node = entry["node"].as_u64().and_then(|n| of.get(n as usize));
            if let Some(&place) = node {
                entry["material"] = json!(self.name(model, names, place));
            }
        }
        let mut nodes: Vec<usize> = self.at[self.nodes..].iter().map(|a| a.0).collect();
        nodes.dedup();
        let mut same: Vec<(usize, String)> = Vec::new();
        for (place, (node, m)) in self.at.iter().enumerate() {
            let Some(m) = *m else { continue };
            let use_them = nodes.binary_search(node).is_ok() && self.entries[place].iter().any(|&e| numbers(e));
            if use_them && !same.iter().any(|s| s.0 == m) {
                same.push((m, self.name(model, names, place)));
            }
        }
        same.sort();
        let mut v = json!({"nodes": nodes.len(), "note": NOTE});
        if same.len() > 1 {
            v["same_strengths"] = same.into_iter().map(|s| s.1).collect();
        }
        r.insert("material_interface".into(), v);
    }
}

impl SolidCase {
    /// The element set and the name of every material table.
    pub(super) fn material_names(&self) -> Vec<(String, String)> {
        let (d, x) = (self.data(), self.ext());
        let tables = ["orthotropic_materials", "viscoelastic_materials", "creep_materials"];
        let tables = std::iter::once(&d["materials"]).chain(tables.iter().map(|t| &x[*t]));
        tables
            .flat_map(|t| {
                let of = |n: String| (str_at(&t[&n], "element_set").to_string(), n);
                sorted_names(t).into_iter().map(of).collect::<Vec<_>>()
            })
            .collect()
    }
}

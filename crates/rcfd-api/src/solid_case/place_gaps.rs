//! F-1660 (ADR 1742): the gap or the interference of a contact as an expression of the place or as a table, in
//! `[contacts.<name>]` of [`super::bodies`], which calls this module.

use super::bodies::BodiesSetup;
use super::*;
use rcfd_core::expr::{Context, Expr};
use rcfd_core::table::{CsvSpec, Extrapolation, Table};
use rcfd_core::units::Quantity;
use rcfd_core::vec3::{cross, dot, norm, sub};
use rcfd_fem::contact::place::PlaceGap;
use rcfd_fem::contact::ContactSet;
use std::sync::Arc;

/// The names of the coordinates, those about the axis last, with whether each is a length.
const COORDINATES: [(&str, bool); 6] = [
    ("x", true),
    ("y", true),
    ("z", true),
    ("r", true),
    ("theta", false),
    ("s", true),
];
/// Why a gap does not go with `drawn_distance = "ignore"`.
pub(super) const NOT_IGNORED: &str =
    "a gap says that the surfaces do not lie on each other, `drawn_distance = \"ignore\"` that \
                                      they do; give one of them";
const KEYS: [&str; 2] = ["gap", "interference"];

/// Above this share of the mean face size of the first surface a gap belongs into the mesh (D4).
const LARGE: f64 = 0.05;

/// The gap by the place of one contact, for the report.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct GivenGap {
    key: &'static str,
    smallest: f64,
    largest: f64,
    /// The mean face size of the first surface, m.
    face: f64,
}

impl GivenGap {
    /// The largest interference; `None` for a gap.
    pub(super) fn interference(&self) -> Option<f64> {
        (self.key == "interference").then_some(self.largest)
    }

    /// Adds `given_gap` or `given_interference` to the entry of the contact.
    pub(super) fn add_to(&self, entry: &mut Value) {
        entry[format!("given_{}", self.key)] = json!({"smallest": self.smallest, "largest": self.largest});
    }
}

/// The warnings of the gaps that are large against the cells.
pub(super) fn warnings(report: &mut Map<String, Value>, setup: &BodiesSetup) {
    for ((name, _), given) in setup.contacts.iter().zip(&setup.given_gaps) {
        let Some(g) = given else { continue };
        let size = g.smallest.abs().max(g.largest.abs());
        if size > LARGE * g.face {
            let m = format!(
                "contacts.{name}.{}: up to {size:.3e} m, {:.0} % of the mean size of the faces of the first surface (limit \
                 {:.0} %): the surface used is the one of the mesh, so a shape as large as this belongs into the mesh",
                g.key,
                100.0 * size / g.face,
                100.0 * LARGE
            );
            shell_sections::warn(report, m);
        }
    }
}

/// Takes the values of `gap` and `interference` that are no lengths out of the tables of the bodies: expressions, by the
/// path of the key. A text that reads as a number with or without a unit stays.
pub(super) fn take_texts(tables: &mut Value) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let contacts = tables.get_mut("contacts").and_then(Value::as_object_mut);
    for (name, contact) in contacts.into_iter().flatten() {
        let Some(contact) = contact.as_object_mut() else {
            continue;
        };
        for key in KEYS {
            let text = contact.get(key).and_then(Value::as_str);
            if let Some(text) = text.filter(|t| Quantity::parse(t).is_err()).map(str::to_string) {
                contact.remove(key);
                out.insert(format!("contacts.{name}.{key}"), text);
            }
        }
    }
    out
}

/// The axis of a contact: a point, the direction and the directions of `theta` = 0 and 90 degrees.
#[derive(Clone, Copy)]
struct Axis {
    point: Vec3,
    along: Vec3,
    zero: Vec3,
    quarter: Vec3,
}

impl Axis {
    fn new(point: Vec3, direction: Vec3) -> Axis {
        let unit = |v: Vec3| {
            let l = norm(v);
            v.map(|c| c / l)
        };
        let along = unit(direction);
        // towards x, or towards y when the axis is along x
        let towards = if along[1].hypot(along[2]) < 1e-9 {
            [0.0, 1.0, 0.0]
        } else {
            [1.0, 0.0, 0.0]
        };
        let part = dot(towards, along);
        let zero = unit(sub(towards, along.map(|c| part * c)));
        Axis {
            point,
            along,
            zero,
            quarter: cross(along, zero),
        }
    }

    /// `r`, `theta` and `s` of a place.
    fn of(&self, x: Vec3) -> Vec3 {
        let d = sub(x, self.point);
        let (a, b) = (dot(d, self.zero), dot(d, self.quarter));
        [a.hypot(b), b.atan2(a), dot(d, self.along)]
    }
}

/// The six coordinates of a place, those about the axis 0 without one.
fn coordinates(axis: Option<Axis>, x: Vec3) -> [f64; 6] {
    let c = axis.map_or([0.0; 3], |a| a.of(x));
    [x[0], x[1], x[2], c[0], c[1], c[2]]
}

/// The columns of the header of a CSV text, without their units.
fn columns(text: &str) -> Vec<String> {
    let header = text
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty() && !l.starts_with('#'));
    let names = header.unwrap_or("").split([',', ';', '\t']);
    names
        .map(|c| c.split('[').next().unwrap_or("").trim().to_string())
        .collect()
}

impl SolidCase {
    /// The tables of the contacts, `(key, file)`.
    pub(super) fn gap_tables(&self) -> Vec<(String, String)> {
        let contacts = self.bodies.as_ref().map_or(&Value::Null, |b| &b["contacts"]);
        let file = |name: String| {
            let file = str_at(&contacts[&name], "table").to_string();
            (!file.is_empty()).then(|| (format!("contacts.{name}.table"), file))
        };
        sorted_names(contacts).into_iter().filter_map(file).collect()
    }

    /// The refusals of the keys (ADR 1742 D1, D2 and D10).
    pub(super) fn place_errors(&self, v: &Value) -> Vec<Diagnostic> {
        let t = &self.text;
        let mut out = Vec::new();
        let contacts = &v["contacts"];
        for name in sorted_names(contacts) {
            let at = |k: &str| format!("contacts.{name}.{k}");
            let c = &contacts[&name];
            let table = self.given(&at("table"));
            for k in KEYS.into_iter().filter(|k| table && self.given(&at(k))) {
                out.push(diag(t, &at("table"), format!("in the place of {k}, not with it")));
            }
            if table && str_at(c, "table").is_empty() {
                out.push(diag(t, &at("table"), "required: a file name"));
            }
            let by_place = table || KEYS.iter().any(|k| self.gap_texts.contains_key(&at(k)));
            for (k, empty_ok) in [("axis", false), ("axis_point", true)] {
                if !self.given(&at(k)) {
                    continue;
                }
                let x = floats(c, k);
                if !by_place {
                    let m = "applies to a gap or an interference by an expression or a table";
                    out.push(diag(t, &at(k), m));
                } else if !(x.len() == 3 || (empty_ok && x.is_empty())) || x.iter().any(|v| !v.is_finite()) {
                    out.push(diag(t, &at(k), format!("expected 3 finite numbers, got {x:?}")));
                } else if k == "axis" && x.iter().all(|&v| v == 0.0) {
                    out.push(diag(t, &at(k), "a direction, not zero"));
                }
            }
            if self.given(&at("axis_point")) && !self.given(&at("axis")) {
                out.push(diag(t, &at("axis_point"), "applies with axis"));
            }
        }
        if v["contact_solver"]["open_start"] == true {
            let key = "contact_solver.open_start";
            let why =
                "the result then depends on the path, and that of a body that does not touch yet is open (ADR 1742)";
            if let Some(n) = sorted_names(contacts)
                .iter()
                .find(|n| f64_at(&contacts[*n], "friction") > 0.0)
            {
                out.push(diag(
                    t,
                    key,
                    format!("does not apply with contacts.{n}.friction: {why}"),
                ));
            }
            if self.given("contact_solver.stages") {
                out.push(diag(
                    t,
                    key,
                    format!("does not apply with contact_solver.stages: {why}"),
                ));
            }
        }
        out
    }

    /// Gives the pairs of `setup` their gaps by the place, and `setup` what the report says of them.
    pub(super) fn place_gaps(
        &self,
        contacts: &Value,
        model: &SolidModel,
        setup: &mut BodiesSetup,
    ) -> Result<(), Vec<Diagnostic>> {
        let mut found = Vec::new();
        for (name, _) in &setup.contacts {
            found.push(self.place_gap(name, &contacts[name]).map_err(|e| vec![e])?);
        }
        if found.iter().all(Option::is_none) {
            return Ok(());
        }
        let refused = |key: &str, m: String| vec![diag(&self.text, key, m)];
        let set =
            ContactSet::new(model, &setup.pairs(), &setup.options).map_err(|e| refused("contacts", setup.told(&e)))?;
        for (k, gap) in found.into_iter().enumerate() {
            let Some(ByPlace { path, key, said, value }) = gap else {
                setup.given_gaps.push(None);
                continue;
            };
            if key == "gap" && setup.contacts[k].1.ignore_drawn {
                return Err(refused(&path, NOT_IGNORED.to_string()));
            }
            let (mut smallest, mut largest) = (f64::INFINITY, f64::NEG_INFINITY);
            for x in set.places(k) {
                let v = value(x);
                if !v.is_finite() {
                    let m = format!(
                        "no finite value at the contact point ({:e}, {:e}, {:e}) m; a table has none outside its rows",
                        x[0], x[1], x[2]
                    );
                    return Err(refused(&path, m));
                }
                (smallest, largest) = (smallest.min(v), largest.max(v));
            }
            let pair = &mut setup.contacts[k].1;
            let faces = model.mesh().surface_set(&pair.contactor).unwrap_or(&[]);
            let area: f64 = faces.iter().map(|&f| model.mesh().face_area(f)).sum();
            pair.place_gap = Some(match key {
                "gap" => PlaceGap::new(said, move |x| value(x)),
                _ => PlaceGap::new(said, move |x| -value(x)),
            });
            setup.given_gaps.push(Some(GivenGap {
                key,
                smallest,
                largest,
                face: (area / faces.len().max(1) as f64).sqrt(),
            }));
        }
        Ok(())
    }

    /// The gap by the place of the contact `name`; `None` for a length.
    fn place_gap(&self, name: &str, contact: &Value) -> Result<Option<ByPlace>, Diagnostic> {
        let at = |k: &str| format!("contacts.{name}.{k}");
        let three = |k: &str| <[f64; 3]>::try_from(floats(contact, k)).ok();
        let axis = three("axis").map(|a| Axis::new(three("axis_point").unwrap_or([0.0; 3]), a));
        let known = if axis.is_some() { 6 } else { 3 };
        let about = format!("{:?}, {:?}", three("axis"), three("axis_point"));
        for key in KEYS {
            let path = at(key);
            let Some(text) = self.gap_texts.get(&path) else {
                continue;
            };
            let refused = |m: String| diag(&self.text, &path, m);
            let expr = Expr::parse(text).map_err(|e| refused(e.render(text)))?;
            let mut context = Context::new();
            for (c, length) in &COORDINATES[..known] {
                context.add_var(c, if *length { Dimension::LENGTH } else { Dimension::NONE });
            }
            let compiled = expr.compile(&context).map_err(|e| {
                let more = if axis.is_none() {
                    "\n(x, y and z are known; r, theta and s need the key axis)"
                } else {
                    ""
                };
                refused(format!("{}{more}", e.render(text)))
            })?;
            if compiled.dimension() != Dimension::LENGTH {
                return Err(refused(format!("a length is needed, '{text}' is not one")));
            }
            return Ok(Some(ByPlace {
                path,
                key,
                said: format!("{key} = {text}; axis {about}"),
                value: Arc::new(move |x| compiled.eval(&coordinates(axis, x)[..known])),
            }));
        }
        let file = str_at(contact, "table");
        if file.is_empty() {
            return Ok(None);
        }
        let path = at("table");
        let refused = |m: String| diag(&self.text, &path, m);
        let text = std::fs::read_to_string(self.base_dir.join(file)).map_err(|e| refused(format!("{file}: {e}")))?;
        let header = columns(&text);
        let own: Vec<usize> = (0..6)
            .filter(|&k| header.iter().any(|h| h == COORDINATES[k].0))
            .collect();
        let keys: Vec<&'static str> = KEYS.into_iter().filter(|k| header.iter().any(|h| h == k)).collect();
        if own.is_empty() || own.len() > 2 || keys.len() != 1 || header.len() != own.len() + 1 {
            return Err(refused(format!(
                "{file}: the columns are {}; needed: one or two of x, y, z, r, theta, s, and gap or interference",
                header.join(", ")
            )));
        }
        if axis.is_none() && own.iter().any(|&k| k > 2) {
            return Err(refused(format!("{file}: r, theta and s need the key axis")));
        }
        let spec = CsvSpec {
            inputs: own.iter().map(|&k| COORDINATES[k].0.to_string()).collect(),
            outputs: vec![keys[0].to_string()],
            units: Vec::new(),
            extrapolation: Extrapolation::Error,
        };
        let table = Table::from_csv(file, &text, &spec).map_err(|e| refused(e.to_string()))?;
        let lengths = own.iter().map(|&k| COORDINATES[k].1).chain([true]);
        for (column, length) in table.inputs.iter().chain(&table.outputs).zip(lengths) {
            let want = if length { Dimension::LENGTH } else { Dimension::NONE };
            if column.dim.is_some_and(|d| d != want) {
                return Err(refused(format!(
                    "{file}: the unit of the column '{}' is of another kind",
                    column.name
                )));
            }
        }
        Ok(Some(ByPlace {
            path,
            key: keys[0],
            said: format!("{table:?}; axis {about}"),
            value: Arc::new(move |x| {
                let all = coordinates(axis, x);
                let at: Vec<f64> = own.iter().map(|&k| all[k]).collect();
                table.eval(0, &at)
            }),
        }))
    }
}

/// A gap by the place as read.
struct ByPlace {
    path: String,
    key: &'static str,
    said: String,
    value: Arc<dyn Fn(Vec3) -> f64 + Send + Sync>,
}

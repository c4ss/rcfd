//! What a check says of the surfaces of each contact and each tie (F-1694, ADR 1779): the gap of the meshes, how far from
//! parallel they lie, and the nodes of one beyond the outline of the other.

use super::*;
use rcfd_fem::tie::{surface_fit, Overhang, SurfaceFit};

/// The surfaces of a contact or a tie.
#[derive(Debug, Clone, PartialEq)]
pub struct JointFit {
    /// `contacts` or `ties`.
    pub table: &'static str,
    /// The name of its table.
    pub name: String,
    /// The two surface sets, the first one first.
    pub surfaces: [String; 2],
    /// How they lie to each other in the mesh.
    pub fit: SurfaceFit,
    /// The keys `gap` or `interference` change the gap of the mesh.
    given: bool,
    /// The largest interference that the case gives, m; 0 without one.
    interference: f64,
    /// The contact leaves the gap of the mesh out: `drawn_distance = "ignore"`.
    ignored: bool,
    /// Whether the contact takes the parts of the first faces that lie opposite (F-1699, ADR 1784).
    cut: bool,
    /// Whether it would with cells without nodes on their edges.
    untreated: bool,
}

/// The part of the interference that the distance of the drawn meshes may have without a warning (F-1736, ADR 1792).
const DRAWN: f64 = 0.1;

fn overhang(o: &Overhang) -> Value {
    let mut v = json!({"points": o.nodes, "edge_points": o.edge_nodes, "beyond": o.beyond, "edge_points_beyond": o.edge_beyond});
    if o.beyond > 0 {
        v["largest_overhang"] = json!({"length": o.length, "edges_of_the_face": o.edges, "place": o.place});
    }
    v
}

fn at(x: [f64; 3]) -> String {
    format!("({:.4e}, {:.4e}, {:.4e})", x[0], x[1], x[2])
}

/// Whether the faces of `surface` have no nodes on their edges.
fn corners_only(mesh: &SolidMesh, surface: &str) -> bool {
    let faces = mesh.surface_set(surface).unwrap_or_default();
    faces.iter().all(|&f| mesh.face_nodes(f).len() <= 4)
}

impl JointFit {
    /// The numbers, lengths in metres and angles in degrees.
    pub fn json(&self) -> Value {
        let f = &self.fit;
        let mut v = json!({"surfaces": self.surfaces, "first_over_second": overhang(&f.first),
                           "second_over_first": overhang(&f.second)});
        let b = &f.first.beside;
        let mut beside = json!({"points": b.nodes});
        if b.nodes > 0 {
            beside["largest_overhang"] = json!({"length": b.length, "edges_of_the_face": b.edges, "place": b.place});
        }
        v["first_over_second"]["a_little_beside"] = beside;
        if let Some([low, high]) = f.gap {
            let one = |(value, place): (f64, [f64; 3])| json!({"value": value, "place": place});
            v["mesh_gap"] = json!({"smallest": one(low), "largest": one(high)});
            if self.ignored {
                v["mesh_gap"]["left_out"] = json!(true);
            }
        }
        if let Some((value, place)) = f.angle {
            v["angle_from_parallel"] = json!({"largest": {"value": value, "place": place}, "mean": f.mean_angle});
        }
        v
    }

    /// One line for a reader.
    pub fn line(&self) -> String {
        let f = &self.fit;
        let mut s = format!("{}.{}: ", self.table, self.name);
        match f.gap {
            Some([low, high]) => {
                s += &format!(
                    "gap of the meshes {:.3e} m at {} to {:.3e} m at {} (below 0: overlap)",
                    low.0,
                    at(low.1),
                    high.0,
                    at(high.1)
                );
                if self.ignored {
                    s += ", which `drawn_distance = \"ignore\"` leaves out";
                }
                if self.given {
                    s += ", without the gap or interference of the case";
                }
            }
            None => s += "no point of the first surface lies opposite the second",
        }
        match f.angle {
            Some((angle, _)) if angle < 5e-4 => s += "; parallel",
            Some((angle, place)) => {
                s += &format!(
                    "; up to {angle:.3} degrees from parallel at {}, {:.3} in the mean",
                    at(place),
                    f.mean_angle
                )
            }
            None => {}
        }
        let both = [("first", "second", &f.first), ("second", "first", &f.second)];
        for (own, other, o) in both.into_iter().filter(|b| b.2.beyond > 0) {
            s += &format!(
                "; {} of the {} points of the {own} surface lie beyond the outline of the {other}, by up to {:.3e} m ({:.2} \
                 edges of the faces there)",
                o.beyond, o.nodes, o.length, o.edges
            );
            if own == "first" && o.beyond > o.beside.nodes && !self.cut {
                let what = if self.table == "ties" { "stresses" } else { "pressures" };
                s += &format!(
                    ", where the edge of the second carries: single {what} in the row at that edge are not reliable either, the \
                     mean and the points further in are"
                );
            }
        }
        s
    }

    /// What is wrong with the outlines: points of the first surface a little beside the second. `None` without one, also when
    /// the first goes beyond by half a face or more: that is its shape, and [`JointFit::line`] tells it.
    pub fn warning(&self) -> Option<String> {
        let o = &self.fit.first;
        let b = &o.beside;
        if b.nodes == 0 || self.cut {
            return None;
        }
        let [first, second] = &self.surfaces;
        let what = if self.table == "ties" {
            "They are tied to its edge, and the stress near them is not reliable"
        } else {
            "They bear nothing, and the pressure near them is not reliable"
        };
        let untreated = if self.untreated {
            ". `sliding = \"small\"` does not treat the outline of cells with nodes on their edges, such as ten-node tetrahedra"
        } else {
            ""
        };
        Some(format!(
            "outlines do not match: {} of the {} points of surface '{first}' lie a little beside surface '{second}', by up to \
             {:.3e} m or {:.2} edges of the faces there, at {}. {what}, though most of their area may lie on it{untreated}. Give both the \
             same outline, or let them differ by half a face or more, or give the surface that ends inside the other first",
            b.nodes,
            o.nodes,
            b.length,
            b.edges,
            at(b.place)
        ))
    }

    /// Says when the meshes themselves lie apart or into each other by more than a tenth of the interference: the contact
    /// adds that distance to it (F-1736, ADR 1792).
    pub fn drawn_warning(&self) -> Option<String> {
        let [low, high] = self.fit.gap?;
        let (drawn, place) = if low.0.abs() > high.0.abs() { low } else { high };
        if self.ignored || !(self.interference > 0.0 && drawn.abs() > DRAWN * self.interference) {
            return None;
        }
        Some(format!(
            "the two meshes lie {} by up to {:.3e} m at {}, {:.0} % of the interference of {:.3e} m (limit {:.0} %). The contact \
             adds this distance to the interference, so the pressure can be wrong by a multiple, and more so where heat takes a \
             part of the interference away. The flat faces of two meshes with different cells on a round surface do this: give \
             both surfaces the same nodes and faces, or, where they are meant to lie on each other, set `drawn_distance = \
             \"ignore\"` for this contact and `sliding = \"small\"` in [contact_solver]. If the distance is meant, as with a crown, \
             the result is the one of that shape",
            if drawn < 0.0 { "into each other" } else { "apart" },
            drawn.abs(),
            at(place),
            100.0 * drawn.abs() / self.interference,
            self.interference,
            100.0 * DRAWN
        ))
    }
}

impl SolidCase {
    /// The case whose [`SolidCase::build`] leaves out [`SolidCase::joint_fits`], for a program that first asks whether the
    /// memory of the run is within a limit and looks at the joints itself after that (ADR 1779, amendment 1).
    pub fn fits_later(mut self) -> SolidCase {
        self.fits_later = true;
        self
    }

    /// Looks at the surfaces of the contacts and the ties of a built case; what is wrong with them goes to
    /// [`SolidSetup::mesh_warnings`].
    pub fn joint_fits(&self, setup: &mut SolidSetup) {
        let said = &mut setup.mesh_warnings;
        let (Some(v), Some(bodies)) = (&self.bodies, &mut setup.bodies) else {
            return;
        };
        let given = |name: &str, key: &str| match &v["contacts"][name][key] {
            Value::Number(n) => n.as_f64() != Some(0.0),
            other => !other.is_null(),
        };
        // `given_gaps` is empty where no contact has a gap by the place
        let of_pair = bodies
            .contacts
            .iter()
            .enumerate()
            .map(|(k, (name, pair))| match bodies.given_gaps.get(k) {
                Some(Some(g)) => (name.clone(), g.interference().unwrap_or(0.0)),
                _ => (name.clone(), -pair.offset),
            });
        let ignoring = |name: &str| bodies.contacts.iter().any(|(n, p)| n == name && p.ignore_drawn);
        let interferences: BTreeMap<String, f64> = of_pair.collect();
        for table in ["contacts", "ties"] {
            for name in v[table].as_object().into_iter().flat_map(|t| t.keys()) {
                let sets = v[table][name]["surfaces"].as_array();
                let sets: Vec<&str> = sets.into_iter().flatten().filter_map(Value::as_str).collect();
                let [first, second] = sets[..] else { continue };
                let path = format!("{table}.{name}");
                let interference = interferences.get(name).filter(|_| table == "contacts");
                match surface_fit(setup.model.mesh(), first, second) {
                    Ok(fit) => {
                        let small = table == "contacts" && bodies.options.small_sliding;
                        let corners = corners_only(setup.model.mesh(), first);
                        let joint = JointFit {
                            table,
                            name: name.clone(),
                            surfaces: [first, second].map(String::from),
                            fit,
                            given: table == "contacts"
                                && ["gap", "interference", "table"].iter().any(|k| given(name, k)),
                            interference: interference.copied().unwrap_or(0.0),
                            ignored: table == "contacts" && ignoring(name),
                            cut: small && corners,
                            untreated: small && !corners,
                        };
                        said.extend(joint.drawn_warning().map(|m| diag(&self.text, &path, m)));
                        said.extend(joint.warning().map(|m| diag(&self.text, &path, m)));
                        bodies.fits.push(joint);
                    }
                    Err(e) => said.push(diag(
                        &self.text,
                        &path,
                        format!("how the surfaces lie to each other was not found: {e}"),
                    )),
                }
            }
        }
    }
}

impl SolidSetup {
    /// How the surfaces of each contact and each tie lie to each other in the mesh, contacts first.
    pub fn joints(&self) -> &[JointFit] {
        self.bodies.as_ref().map_or(&[], |b| &b.fits)
    }

    /// Adds `contacts` and `ties`, each by name, to the answer of a check; nothing without them.
    pub fn joints_to(&self, answer: &mut Value) {
        for j in self.joints() {
            answer[j.table][&j.name] = j.json();
        }
    }
}

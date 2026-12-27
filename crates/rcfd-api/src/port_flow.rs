//! Port-flow reports of the case file (F-1499, ADR 1624): `discharge_coefficient`, `flow_coefficient`, `tumble_ratio` and
//! `swirl_ratio` with the optional table `[reports.<n>.port_flow]`, evaluated by [`rcfd_post::port_flow`]. They read patches and
//! cell zones by name, so they work on a mesh of any source. No reference value has a default: one that is missing is refused.

use crate::case::{Case, Diagnostic};
use crate::cht::ChtModel;
use crate::sim::{get_f, get_s, get_v};
use rcfd_core::settings::Schema;
use rcfd_core::units::Dimension;
use rcfd_core::vec3::{self, Vec3};
use rcfd_core::{Error, Result};
use rcfd_mesh::{Mesh, Patch, PatchKind};
use rcfd_post::port_flow as lib;

/// The report types of this module.
pub const TYPES: [&str; 4] = [
    "discharge_coefficient",
    "flow_coefficient",
    "tumble_ratio",
    "swirl_ratio",
];

/// The keys of the table a type uses, in the order of the schema; `form` decides between the two sets of a discharge coefficient.
fn used(kind: &str, form: &str) -> &'static [&'static str] {
    match (kind, form) {
        ("discharge_coefficient", "compressible") => &[
            "form",
            "reference_area",
            "flow",
            "upstream_pressure",
            "downstream_pressure",
            "upstream_temperature",
            "gas_constant",
            "gamma",
        ],
        ("discharge_coefficient", _) => &[
            "form",
            "reference_area",
            "flow",
            "upstream_pressure",
            "downstream_pressure",
            "density",
        ],
        ("flow_coefficient", _) => &[
            "reference_area",
            "flow",
            "upstream_pressure",
            "downstream_pressure",
            "density",
        ],
        _ => &["axis", "centre", "reference_speed", "zone"],
    }
}

/// The optional table `reports.<n>.port_flow`, absent from a case that does not write it.
pub fn schema() -> Schema {
    let positive = |dim: Dimension, doc: &str| Schema::float(0.0).at_least(0.0).dim(dim).doc(doc);
    let list = |doc: &str| Schema::list(Schema::float(0.0)).doc(doc);
    Schema::object()
        .optional()
        .doc("Reference values of the report types discharge_coefficient, flow_coefficient, tumble_ratio and swirl_ratio (F-1499, ADR 1624). None has a default: a value the type needs and that is not set is an error")
        .field(
            "form",
            Schema::enumeration("unset", &["unset", "compressible", "incompressible"]).doc("discharge_coefficient, required: compressible = mdot sqrt(R T0) / (A p0) over the isentropic orifice function of downstream_pressure / upstream_pressure (Thobois et al. 2005, Eq. 1; for a run with a density that varies, below the choked ratio); incompressible = Q / (A sqrt(2 dp / density)) (Theodorakakos 2024, Eq. 1)"),
        )
        .field(
            "reference_area",
            positive(Dimension::LENGTH.powi(2), "Reference area [m^2]. discharge_coefficient: compressible the area on the inner seat diameter, incompressible the orifice area between valve and seat; flow_coefficient: the inner seat area. For a sector or half model the area of that part"),
        )
        .field(
            "flow",
            Schema::enumeration("out", &["out", "in"]).doc("Which way the flow goes through the patch: out of the domain (as mass_flow counts) or in. A flow the other way is an error of the report, not a positive number"),
        )
        .field(
            "upstream_pressure",
            positive(Dimension::PRESSURE, "Upstream pressure [Pa], absolute; for form = compressible the stagnation pressure. Also absolute in a constant-density run, whose boundary pressures are kinematic (p / rho): only the difference counts there"),
        )
        .field(
            "downstream_pressure",
            positive(Dimension::PRESSURE, "Downstream pressure [Pa], absolute, below upstream_pressure"),
        )
        .field(
            "upstream_temperature",
            positive(Dimension::TEMPERATURE, "form = compressible: upstream stagnation temperature [K]"),
        )
        .field(
            "gas_constant",
            positive(Dimension::SPECIFIC_HEAT, "form = compressible: specific gas constant [J/(kg K)] of the reference state"),
        )
        .field(
            "gamma",
            Schema::float(0.0).at_least(0.0).doc("form = compressible: ratio of the specific heats, above 1"),
        )
        .field(
            "density",
            positive(Dimension::DENSITY, "flow_coefficient and form = incompressible: density [kg/m^3] of the reference state, which turns the mass flow into Q. In a constant-density run it must be physics.rho"),
        )
        .field(
            "axis",
            list("tumble_ratio and swirl_ratio: the axis [x, y, z], any length above zero. Swirl: the cylinder axis; tumble: an axis normal to it"),
        )
        .field("centre", list("tumble_ratio and swirl_ratio: a point [m] on the axis"))
        .field(
            "reference_speed",
            Schema::float(0.0)
                .dim(Dimension::ANGULAR_VELOCITY)
                .doc("tumble_ratio and swirl_ratio: speed of the crankshaft [rad/s] the rotation is divided by; not zero, its sign counts"),
        )
        .field(
            "zone",
            Schema::string("").doc("tumble_ratio and swirl_ratio: the cell zone that is summed, such as the cylinder; empty = every cell"),
        )
}

fn diag(path: String, message: impl Into<String>) -> Diagnostic {
    Diagnostic {
        path,
        line: None,
        message: message.into(),
    }
}

fn table(name: &str) -> String {
    format!("reports.{name}.port_flow")
}

/// The numbers of the list at `path`.
fn numbers(case: &Case, path: &str) -> Vec<f64> {
    let v = case.get(path).ok();
    let list = v.as_ref().and_then(|v| v.as_array());
    list.into_iter()
        .flatten()
        .map(|x| x.as_f64().unwrap_or(f64::NAN))
        .collect()
}

/// `(2 / (gamma + 1))^(gamma / (gamma - 1))`: at a lower pressure ratio the isentropic flow is choked.
fn critical_ratio(gamma: f64) -> f64 {
    (2.0 / (gamma + 1.0)).powf(gamma / (gamma - 1.0))
}

/// The checks that need no mesh (ADR 1624 D4).
pub fn check(case: &Case) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    let tree = case.tree.to_json();
    for n in case.tree.names("reports").unwrap_or_default() {
        let (kind, t) = (get_s(case, &format!("reports.{n}.type")), table(&n));
        let written = tree["reports"][n.as_str()].get("port_flow");
        if !TYPES.contains(&kind.as_str()) {
            if written.is_some() {
                out.push(diag(
                    t,
                    format!(
                        "report type '{kind}' does not use this table; it is for {}",
                        TYPES.join(", ")
                    ),
                ));
            }
            continue;
        }
        if crate::vof::enabled(case) {
            out.push(diag(
                format!("reports.{n}.type"),
                format!("report type '{kind}' is not available with multiphase.enabled (it assumes one density)"),
            ));
        }
        check_values(case, &kind, &t, &mut out);
    }
    out
}

fn check_values(case: &Case, kind: &str, t: &str, out: &mut Vec<Diagnostic>) {
    let at = |k: &str| format!("{t}.{k}");
    let form = get_s(case, &at("form"));
    if kind == "discharge_coefficient" && form == "unset" {
        out.push(diag(
            at("form"),
            "name the form of the discharge coefficient: \"compressible\" or \"incompressible\"",
        ));
        return;
    }
    let used = used(kind, &form);
    // a key the type does not read would be silently ignored
    if let rcfd_core::settings::Kind::Object(fields) = &schema().kind {
        for f in fields.iter().filter(|f| !used.contains(&f.name.as_str())) {
            if case.get(&at(&f.name)).is_ok_and(|v| v != f.schema.default_value()) {
                let with = if kind == "discharge_coefficient" && f.name != "form" {
                    format!(" with form = \"{form}\"")
                } else {
                    String::new()
                };
                out.push(diag(
                    at(&f.name),
                    format!("report type '{kind}'{with} does not use this key; remove it"),
                ));
            }
        }
    }
    let mut missing = false;
    for (k, what) in [
        ("reference_area", "the reference area [m^2]"),
        ("upstream_pressure", "the upstream pressure [Pa, absolute]"),
        ("downstream_pressure", "the downstream pressure [Pa, absolute]"),
        ("upstream_temperature", "the upstream stagnation temperature [K]"),
        ("gas_constant", "the specific gas constant [J/(kg K)]"),
        ("gamma", "the ratio of the specific heats"),
        ("density", "the density [kg/m^3] of the reference state"),
    ] {
        let v = get_f(case, &at(k));
        if used.contains(&k) && !(v.is_finite() && v > 0.0) {
            missing = true;
            out.push(diag(
                at(k),
                format!("report type '{kind}' needs {what}, above zero; it has no default"),
            ));
        }
    }
    if used.contains(&"axis") {
        for (k, what) in [("axis", "the axis"), ("centre", "a point on the axis")] {
            let v = numbers(case, &at(k));
            if v.len() != 3 || !v.iter().all(|x| x.is_finite()) {
                out.push(diag(
                    at(k),
                    format!("report type '{kind}' needs {what} as [x, y, z]; it has no default"),
                ));
            } else if k == "axis" && vec3::norm([v[0], v[1], v[2]]) == 0.0 {
                out.push(diag(at(k), "the axis has length zero; give its direction"));
            }
        }
        let w = get_f(case, &at("reference_speed"));
        if !w.is_finite() || w == 0.0 {
            out.push(diag(
                at("reference_speed"),
                format!("report type '{kind}' needs the reference speed [rad/s], not zero; it has no default"),
            ));
        }
        return;
    }
    if get_s(case, &format!("{}.patch", t.trim_end_matches(".port_flow"))).is_empty() {
        out.push(diag(
            format!("{}.patch", t.trim_end_matches(".port_flow")),
            format!("report type '{kind}' needs the patch that the flow goes through"),
        ));
    }
    if missing {
        return;
    }
    let (p0, p1) = (
        get_f(case, &at("upstream_pressure")),
        get_f(case, &at("downstream_pressure")),
    );
    if p1 >= p0 {
        out.push(diag(
            at("downstream_pressure"),
            format!("the downstream pressure {p1} Pa must be below the upstream pressure {p0} Pa"),
        ));
    }
    let constant = !crate::comp::enabled(case) && !crate::vd::enabled(case);
    if used.contains(&"gamma") {
        let gamma = get_f(case, &at("gamma"));
        if gamma <= 1.0 {
            out.push(diag(at("gamma"), format!("gamma = {gamma} must be above 1")));
        } else if p1 / p0 < critical_ratio(gamma) {
            out.push(diag(
                at("downstream_pressure"),
                format!(
                    "the pressure ratio {:.4} is below the critical ratio {:.4} of gamma = {gamma}: the reference flow is choked, and \
                     the formula is for a flow that is not (ADR 1624)",
                    p1 / p0,
                    critical_ratio(gamma)
                ),
            ));
        }
        if constant {
            out.push(diag(
                at("form"),
                "this run has a constant density; use form = \"incompressible\", or a solver whose density varies",
            ));
        }
    } else if constant {
        let (rho, run) = (get_f(case, &at("density")), get_f(case, "physics.rho"));
        if (rho - run).abs() > 1e-12 * run.abs() {
            out.push(diag(
                at("density"),
                format!("the density {rho} kg/m^3 is not that of this constant-density run, physics.rho = {run}"),
            ));
        }
    }
}

/// Why no flow can go through `patch`, by its kind and its boundary conditions; `None` where it can.
fn closed(case: &Case, patch: &Patch) -> Option<String> {
    match patch.kind {
        PatchKind::Cyclic => return Some("it is a side of a periodic pair".into()),
        PatchKind::Empty => return Some("it is an empty patch of a two-dimensional mesh".into()),
        _ => {}
    }
    let on_plane = |k: &str| get_s(case, &format!("mixing_plane.{k}")) == patch.name;
    if crate::mixing_run::enabled(case) && (on_plane("upstream_patch") || on_plane("downstream_patch")) {
        return None;
    }
    let b = format!("boundaries.{}", patch.name);
    let text = |k: &str| get_s(case, &format!("{b}.{k}"));
    let still = vec3::norm(get_v(case, &format!("{b}.velocity_value"), [0.0; 3])) == 0.0;
    if crate::comp::enabled(case) {
        let bc = text("compressible_bc");
        return match bc.as_str() {
            "slip" | "impedance" | "mass_spring_damper" => Some(format!("{b}.compressible_bc = \"{bc}\" is a wall")),
            "auto" | "" if patch.kind != PatchKind::Outlet => Some(format!(
                "{b}.compressible_bc = \"auto\" is a wall or symmetry plane here"
            )),
            "fixed" if still => Some(format!("{b}.velocity_value is zero")),
            _ => None,
        };
    }
    if crate::bc_cat::kind(case, &patch.name) != "none" {
        return None;
    }
    let velocity = text("velocity");
    if velocity == "symmetry" || crate::wall_motion::is_wall_motion(case, &patch.name) {
        return Some(format!("{b}.velocity = \"{velocity}\" lets nothing through"));
    }
    let by_other_key = ["velocity_expression_x", "velocity_expression_y", "velocity_expression_z", "velocity_udf", "profile"]
        .iter()
        .any(|k| !text(k).trim().is_empty())
        // sets the velocity of its patch itself (F-1203)
        || case.tree.to_json()["mesh"]["sliding"].get("radial_inlet").is_some();
    (velocity == "fixed" && still && !by_other_key)
        .then(|| format!("{b} is a wall (velocity = \"fixed\" with the value zero)"))
}

/// The checks that need the mesh (ADR 1624 D4). A patch the mesh lacks is refused with those of the other reports.
pub(crate) fn check_mesh(case: &Case, mesh: &Mesh, cht: Option<&ChtModel>) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for n in case.tree.names("reports").unwrap_or_default() {
        let (kind, t) = (get_s(case, &format!("reports.{n}.type")), table(&n));
        match kind.as_str() {
            "discharge_coefficient" | "flow_coefficient" => {
                let name = get_s(case, &format!("reports.{n}.patch"));
                if let Some(why) = mesh.patch(&name).and_then(|p| closed(case, p)) {
                    out.push(diag(
                        format!("reports.{n}.patch"),
                        format!("no flow goes through the patch '{name}': {why}"),
                    ));
                }
            }
            "tumble_ratio" | "swirl_ratio" => {
                let zone = get_s(case, &format!("{t}.zone"));
                let ids = match mesh.cell_zone(&zone) {
                    _ if zone.is_empty() => None,
                    Some(z) => Some(z.ids.as_slice()),
                    None => {
                        out.push(diag(format!("{t}.zone"), format!("mesh has no cell zone '{zone}'")));
                        continue;
                    }
                };
                let solid = |m: &ChtModel| match ids {
                    Some(ids) => ids.iter().any(|&c| m.label[c] > 0),
                    None => m.label.iter().any(|&l| l > 0),
                };
                if cht.is_some_and(solid) {
                    out.push(diag(
                        format!("{t}.zone"),
                        "the sum has cells of a solid in it; name a cell zone of the fluid",
                    ));
                }
                out.extend(off_axis(case, mesh, &t));
            }
            _ => {}
        }
    }
    out
}

/// A rotationally periodic mesh is one sector of a turn. Its sum stands for all of them only about the axis of the turn.
fn off_axis(case: &Case, mesh: &Mesh, t: &str) -> Option<Diagnostic> {
    let rot = mesh.patches().iter().find_map(|p| p.rotation)?;
    let axis = vec3::unit(get_v(case, &format!("{t}.axis"), [0.0, 0.0, 1.0]));
    let turn = vec3::unit(rot.axis);
    let size = mesh
        .points()
        .iter()
        .map(|&x| vec3::norm(vec3::sub(x, rot.origin)))
        .fold(0.0, f64::max);
    let r = vec3::sub(get_v(case, &format!("{t}.centre"), [0.0; 3]), rot.origin);
    let (key, what) = if vec3::norm(vec3::cross(axis, turn)) > 1e-9 {
        ("axis", "the axis is not parallel to")
    } else if vec3::norm(vec3::cross(r, turn)) > 1e-9 * size {
        ("centre", "the centre is not on")
    } else {
        return None;
    };
    Some(diag(
        format!("{t}.{key}"),
        format!(
            "{what} the axis {turn:?} through {:?} of the rotationally periodic mesh: the sectors that the mesh leaves out would add \
             another sum, so the ratio needs the full mesh",
            rot.origin
        ),
    ))
}

/// The reference values of one report.
#[derive(Debug, Clone)]
pub struct PortFlow {
    compressible: bool,
    area: f64,
    inflow: bool,
    p_up: f64,
    p_down: f64,
    t_up: f64,
    r_gas: f64,
    gamma: f64,
    density: f64,
    axis: Vec3,
    centre: Vec3,
    speed: f64,
    zone: String,
}

impl PortFlow {
    /// The table of the report `name`.
    pub fn from_case(case: &Case, name: &str) -> PortFlow {
        let t = table(name);
        let f = |k: &str| get_f(case, &format!("{t}.{k}"));
        let v = |k: &str| get_v(case, &format!("{t}.{k}"), [0.0; 3]);
        PortFlow {
            compressible: get_s(case, &format!("{t}.form")) == "compressible",
            area: f("reference_area"),
            inflow: get_s(case, &format!("{t}.flow")) == "in",
            p_up: f("upstream_pressure"),
            p_down: f("downstream_pressure"),
            t_up: f("upstream_temperature"),
            r_gas: f("gas_constant"),
            gamma: f("gamma"),
            density: f("density"),
            axis: v("axis"),
            centre: v("centre"),
            speed: f("reference_speed"),
            zone: get_s(case, &format!("{t}.zone")),
        }
    }

    /// The discharge coefficient, or with `flow_coefficient` the flow coefficient, of the mass flow `out` [kg/s] that leaves
    /// the domain through `patch`.
    pub(crate) fn coefficient(&self, patch: &str, out: f64, flow_coefficient: bool) -> Result<f64> {
        let mdot = if self.inflow { -out } else { out };
        if mdot.is_nan() || mdot <= 0.0 {
            let (asked, other) = if self.inflow { ("in", "out") } else { ("out", "in") };
            return Err(Error::Other(format!(
                "the mass flow out of the domain through '{patch}' is {out:.6e} kg/s, and port_flow.flow = \"{asked}\"; if the flow \
                 is to go the other way, set port_flow.flow = \"{other}\""
            )));
        }
        if self.compressible {
            return lib::discharge_coefficient_compressible(
                mdot,
                self.area,
                self.r_gas,
                self.t_up,
                self.p_up,
                self.p_down,
                self.gamma,
            );
        }
        let q = mdot / self.density;
        let c = lib::flow_coefficients_incompressible(q, self.area, self.area, self.p_up - self.p_down, self.density)?;
        Ok(if flow_coefficient { c.cf } else { c.cd })
    }

    /// The tumble or swirl ratio of the cell fields `rho` and `u`.
    pub(crate) fn rotation(&self, mesh: &Mesh, rho: &[f64], u: &[Vec3]) -> Result<f64> {
        let (c, a, w) = (self.centre, self.axis, self.speed);
        if self.zone.is_empty() {
            return lib::rotation_ratio(mesh, rho, u, c, a, w);
        }
        let zone = mesh
            .cell_zone(&self.zone)
            .ok_or_else(|| Error::PathNotFound(format!("cell zone '{}'", self.zone)))?;
        lib::rotation_ratio_cells(mesh, rho, u, zone.ids.iter().copied(), c, a, w)
    }
}

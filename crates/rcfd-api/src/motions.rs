//! The optional tables `[motions.<name>]` and `[connectors.<name>]` of a case (F-1069, ADR 1241; the data model of ADR
//! 0941): named motions (fixed, prescribed or solved, a rotation about an axis) and named connectors between the solved
//! DOFs, read into the specifications of `rcfd_fv::region_dof` (F-1062, F-1063, F-1064). `[mesh.sliding] motion = <name>`
//! hands a motion to the sliding join as the motion source of F-1065 and F-1066 ([`drive`]).
//!
//! A case without the tables never reaches this module beyond the name lists of [`check`], and keeps its data, text and
//! hash (both tables are optional).

use crate::case::{Case, Diagnostic};
use crate::motion_history::Recorder;
use crate::sim::{get_f, get_i, get_s, get_v};
use rcfd_core::settings::Schema;
use rcfd_core::units::Dimension;
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::fsi::Relaxation;
use rcfd_fv::motion_coupling::RotationCoupling;
use rcfd_fv::motion_mesh::{MotionSource, Prescribed, SolvedRotation, SolvedSource, SolvedTranslation, TimeFn};
use rcfd_fv::region_dof::{
    Argument, ConnectorKind, ConnectorSpec, ControlLaw, DofRef, DofSpec, DofSystem, Engage, ExtraConnectorSpec,
    ExtraKind, Extrapolation, LimitAction, LimitOn, Measure, MotionSpec,
};
use rcfd_fv::sixdof::Integrator;
use serde_json::Value;

/// Path of the motions.
pub const MOTIONS: &str = "motions";

/// Path of the connectors.
pub const CONNECTORS: &str = "connectors";

/// The one DOF of a motion (ADR 1241 choice 1).
pub(crate) const DOF: &str = "rotation";

/// The other DOF a solved motion can have in its place, for a dynamic mesh (F-1070, ADR 1258).
pub(crate) const TRANSLATION: &str = "translation";

/// The keys of a solved motion that a translation refuses.
pub(crate) const ROTATION_KEYS: [&str; 3] = ["inertia_from", "initial.angle", "initial.angular_velocity"];

/// The keys of a solved motion that a rotation refuses (F-1070, ADR 1306).
pub(crate) const TRANSLATION_KEYS: [&str; 3] = ["mass", "initial.position", "initial.velocity"];

/// A limit's bound at or beyond this size is no bound (ADR 1241 choice 3).
const NO_BOUND: f64 = 1e300;

/// The keys of a motion that belong to some kinds only (ADR 1241 choice 8).
pub(crate) const MOTION_KEYS: [(&str, &[&str]); 8] = [
    ("angular_velocity", &["prescribed"]),
    ("angle_expression", &["prescribed"]),
    ("inertia", &["solved"]),
    ("mass", &["solved"]),
    ("inertia_from", &["solved"]),
    ("initial", &["solved"]),
    ("force_patches", &["solved"]),
    ("coupling", &["solved"]),
];

/// The keys of `[motions.<name>.coupling]` that belong to the implicit scheme (F-1067, ADR 1306).
const COUPLING_KEYS: [(&str, &[&str]); 5] = [
    ("relaxation", &["implicit"]),
    ("first_factor", &["implicit"]),
    ("tolerance", &["implicit"]),
    ("torque_scale", &["implicit"]),
    ("max_iterations", &["implicit"]),
];

/// The keys of a connector that belong to some types only.
pub(crate) const CONNECTOR_KEYS: [(&str, &[&str]); 20] = [
    ("stiffness", &["spring"]),
    ("rest", &["spring"]),
    ("damping", &["damper"]),
    ("value", &["constant"]),
    ("against", &["table", "limit"]),
    ("points", &["table"]),
    ("extrapolation", &["table"]),
    ("min", &["limit"]),
    ("max", &["limit"]),
    ("action", &["limit"]),
    ("restitution", &["limit"]),
    ("torque", &["brake"]),
    ("engage", &["brake"]),
    ("law", &["controller"]),
    ("measured", &["controller"]),
    ("setpoint", &["controller"]),
    ("kp", &["controller"]),
    ("ki", &["controller"]),
    ("output_limits", &["controller"]),
    ("expression", &["controller"]),
];

/// The optional named table `motions` (absent from a case that does not write it).
pub fn motions_schema() -> Schema {
    let rate = |doc: &str| Schema::float(0.0).dim(Dimension::ANGULAR_VELOCITY).doc(doc);
    let own = |d: f64, doc: &str| Schema::float(d).hash_omit_default().write_omit_default().doc(doc);
    Schema::named(
        Schema::object()
            .doc("A named motion of a region (F-1069, ADR 1241)")
            .field(
                "region",
                Schema::string("").doc("The cell zone the motion moves; empty = a lumped inertia that moves no mesh"),
            )
            .field(
                "kind",
                Schema::enumeration("fixed", &["fixed", "prescribed", "solved"]).doc("fixed: the region does not move; prescribed: a function of time (angular_velocity or angle_expression); solved: the rotation is integrated from the fluid torque on the rotor walls and the connectors, with its inertia"),
            )
            .field(
                "axis",
                Schema::list(Schema::float(0.0)).doc("Direction [x, y, z] of the rotation axis, any length but zero (required unless fixed)"),
            )
            .field(
                "origin",
                Schema::list(Schema::float(0.0).dim(Dimension::LENGTH))
                    .unit("m")
                    .doc("A point [x, y, z] of the rotation axis, in m; empty = the origin. For a translation the reference point (the centre of mass) at t = 0: the DOF's position is its coordinate along the unit axis, so it starts at axis . origin + initial.position"),
            )
            .field(
                "dofs",
                Schema::list(Schema::string("")).doc("The degrees of freedom; empty = [\"rotation\"], the rotation about axis; [\"translation\"], solved along axis, for dynamic_mesh.region_motion (F-1070, ADR 1258); a connector names it <motion>.rotation or <motion>.translation"),
            )
            .field(
                "angular_velocity",
                rate("prescribed: the constant angular velocity [rad/s] about axis (right-handed); not with angle_expression"),
            )
            .field(
                "angle_expression",
                Schema::string("").doc("prescribed: the angle theta(t) as an expression of t (dimensionless, radian); not with angular_velocity"),
            )
            .field(
                "inertia",
                Schema::float(0.0)
                    .at_least(0.0)
                    .unit("kg m^2")
                    .doc("solved: the moment of inertia about the axis, kg m^2, of the whole rotor (also on a sector pair); not with inertia_from. For a translation the mass, kg (or mass)"),
            )
            .field(
                "mass",
                Schema::float(0.0)
                    .at_least(0.0)
                    .unit("kg")
                    .hash_omit_default()
                    .write_omit_default()
                    .doc("solved translation: the mass, kg (F-1070, ADR 1306); not with inertia"),
            )
            .field(
                "inertia_from",
                Schema::object()
                    .optional()
                    .doc("solved: the inertia about the axis from an element set of a solid case (F-1068, ADR 1028); not with inertia")
                    .field("solid_case", Schema::string("").doc("The solid case file, relative to this case's folder"))
                    .field("set", Schema::string("").doc("An element set of the solid case's mesh")),
            )
            .field(
                "initial",
                Schema::object()
                    .optional()
                    .doc("solved: the state at t = 0. Absent = at rest at angle 0")
                    .field("angle", Schema::float(0.0).doc("Angle at t = 0, rad"))
                    .field("angular_velocity", rate("Angular velocity at t = 0 [rad/s]; the rotor walls start at it"))
                    // F-1070, ADR 1306: left out of the hash and the text while zero
                    .field(
                        "position",
                        Schema::float(0.0)
                            .dim(Dimension::LENGTH)
                            .hash_omit_default()
                            .write_omit_default()
                            .doc("translation: the distance [m] along the unit axis from origin to the reference point at t = 0, where the mesh as given is (ADR 1306)"),
                    )
                    .field(
                        "velocity",
                        Schema::float(0.0)
                            .dim(Dimension::VELOCITY)
                            .hash_omit_default()
                            .write_omit_default()
                            .doc("translation: the velocity [m/s] along the axis at t = 0 (ADR 1306)"),
                    ),
            )
            .field(
                "force_patches",
                Schema::list(Schema::string("")).doc("solved: the wall patches whose fluid torque loads the motion; empty = the rotor walls of the technique (the patches with rotor faces and velocity = fixed 0). A turning wall of [mesh.sliding.pressure] named here is on the shaft: it turns at the motion's speed (F-1224, ADR 1263)"),
            )
            .field(
                "coupling",
                Schema::object()
                    .optional()
                    .doc("solved: the coupling of the motion with the flow. Absent = explicit")
                    .field(
                        "scheme",
                        Schema::enumeration("explicit", &["explicit", "implicit"]).doc("explicit: the fluid load of the start of the step (ADR 1233), unstable for a rotor lighter than the fluid it drives; implicit: every step iterates motion and flow on the fluid torque until it is converged (F-1067, ADR 1274), for the motion of [mesh.sliding]"),
                    )
                    // ADR 1306: left out of the hash and the text while they hold their default
                    .field(
                        "relaxation",
                        Schema::enumeration("aitken", &["aitken", "least_squares", "fixed"])
                            .hash_omit_default()
                            .write_omit_default()
                            .doc("implicit: the update of the torque: Aitken's factor (at most 2), the least-squares update of ADR 0261 or a fixed factor"),
                    )
                    .field(
                        "first_factor",
                        own(0.5, "implicit: the fixed factor, or the factor of the first update of a step, above 0 and below 2. I/(I + I_1), I_1 the inertia of the fluid that one step moves, does not overshoot (ADR 1274)"),
                    )
                    .field(
                        "tolerance",
                        own(1e-8, "implicit: converged when |T_new - T| <= tolerance max(|T_new|, torque_scale); positive"),
                    )
                    .field(
                        "torque_scale",
                        own(0.0, "implicit: the floor of the torque in the convergence test, N m on the whole rotor, not negative").at_least(0.0),
                    )
                    .field(
                        "max_iterations",
                        Schema::int(20)
                            .at_least(1.0)
                            .hash_omit_default()
                            .write_omit_default()
                            .doc("implicit: the cap of the flow solves of one step, at least 1; a step that does not converge within it stops the run"),
                    ),
            ),
    )
    .optional()
    .doc("Named motions (F-1069, ADR 1241; the data model of ADR 0941): each entry is a rotation about axis through origin that is fixed, prescribed or solved. [mesh.sliding] motion = <name> turns the rotor block of the sliding pair by it; dynamic_mesh.region_motion = <name> moves the moving patches of a dynamic mesh by it (F-1070, ADR 1258). A solved motion that no technique names is checked and not advanced. Absent = none")
}

/// The optional named table `connectors` (absent from a case that does not write it).
pub fn connectors_schema() -> Schema {
    let num = |d: f64, doc: &str| Schema::float(d).write_omit_default().doc(doc);
    Schema::named(
        Schema::object()
            .doc("A named connector between a solved DOF and ground or a second solved DOF (F-1069, ADR 1241)")
            .field(
                "type",
                Schema::enumeration("spring", &["spring", "damper", "constant", "table", "limit", "brake", "controller"]).doc("The law of the load L, which acts as +L on a and -L on b, with d = q_a - q_b (q_b = 0 for ground): spring L = -stiffness (d - rest); damper L = -damping d'; constant L = value; table L by points against d', d or t; limit an end stop or a speed limit on d or d'; brake a friction torque with stick and slip; controller a PI law or an expression (F-1062, F-1063, F-1064)"),
            )
            .field("a", Schema::string("").doc("The first DOF, <motion>.rotation or <motion>.translation of a solved motion (required); on a translation the units below are m, N, N/m, N s/m"))
            .field(
                "b",
                Schema::string("ground").doc("The second DOF, <motion>.rotation or <motion>.translation of a solved motion, or ground"),
            )
            .field("stiffness", num(0.0, "spring: stiffness, N m/rad, not negative"))
            .field("rest", num(0.0, "spring: the rest value of d, rad"))
            .field("damping", num(0.0, "damper: damping, N m s/rad, not negative"))
            .field("value", num(0.0, "constant: the torque, N m"))
            .field(
                "against",
                Schema::enumeration("speed", &["speed", "position", "time"])
                    .write_omit_default()
                    .doc("table: the argument (d', d or t); limit: the bounded quantity (speed or position)"),
            )
            .field(
                "points",
                Schema::list(Schema::list(Schema::float(0.0)))
                    .write_omit_default()
                    .doc("table: the points [[x, y], ...], x strictly increasing, at least two, linear between them"),
            )
            .field(
                "extrapolation",
                Schema::enumeration("refuse", &["refuse", "hold"])
                    .write_omit_default()
                    .doc("table: outside the points, refuse = the step is refused naming the connector, hold = the end value"),
            )
            .field("min", num(-NO_BOUND, "limit: the lower bound; at or below -1e300 = none"))
            .field("max", num(NO_BOUND, "limit: the upper bound; at or above 1e300 = none"))
            .field(
                "action",
                Schema::enumeration("stop", &["stop", "end_run"])
                    .write_omit_default()
                    .doc("limit: stop = a position bound reverses the relative rate with the restitution, a speed bound holds the rate at the bound; end_run = the run ends at the event"),
            )
            .field(
                "restitution",
                Schema::float(0.0)
                    .range(0.0, 1.0)
                    .write_omit_default()
                    .doc("limit with stop on a position: the restitution in [0, 1]"),
            )
            .field("torque", num(0.0, "brake: the friction torque, N m, not negative"))
            .field(
                "engage",
                Schema::object()
                    .optional()
                    .doc("brake: when it engages; one of the two keys, not negative. Absent = at time 0")
                    .field("at_speed", Schema::float(-1.0).doc("When abs(d') first reaches this speed [rad/s]; negative = not used"))
                    .field("at_time", Schema::float(-1.0).doc("At this time [s]; negative = not used")),
            )
            .field(
                "law",
                Schema::enumeration("pi", &["pi", "expression"])
                    .write_omit_default()
                    .doc("controller: pi = L = kp e + ki z, e = setpoint - measured, z' = e, clamped to output_limits with the integral frozen while clamped; expression = L is the value of expression"),
            )
            .field(
                "measured",
                Schema::string("")
                    .write_omit_default()
                    .doc("controller pi: the measured quantity, <motion>.rotation.speed or <motion>.rotation.position"),
            )
            .field("setpoint", num(0.0, "controller pi: the setpoint of the measured quantity"))
            .field("kp", num(0.0, "controller pi: the proportional gain"))
            .field("ki", num(0.0, "controller pi: the integral gain"))
            .field(
                "output_limits",
                Schema::list(Schema::float(0.0))
                    .write_omit_default()
                    .doc("controller pi: [min, max] of the output; empty = none"),
            )
            .field(
                "expression",
                Schema::string("")
                    .write_omit_default()
                    .doc("controller expression: the load as an expression of t and <motion>.rotation.position, <motion>.rotation.speed (SI numbers)"),
            ),
    )
    .optional()
    .doc("Named connectors between the solved DOFs of [motions] (F-1069, ADR 1241; the data model of ADR 0941): springs, dampers, constant and table loads, limits, brakes and controllers of rcfd_fv::region_dof. Absent = none")
}

fn at(path: impl Into<String>, message: impl Into<String>) -> Diagnostic {
    Diagnostic {
        path: path.into(),
        line: None,
        message: message.into(),
    }
}

/// The list at `path` when it holds `n` finite numbers.
fn numbers(case: &Case, path: &str, n: usize) -> Option<Vec<f64>> {
    let v = case.get(path).ok()?;
    let x: Vec<f64> = v
        .as_array()?
        .iter()
        .filter_map(Value::as_f64)
        .filter(|x| x.is_finite())
        .collect();
    (x.len() == n && v.as_array()?.len() == n).then_some(x)
}

/// The strings of the list at `path` (empty: no such list).
pub(crate) fn strings(case: &Case, path: &str) -> Vec<String> {
    let v = case.get(path).ok();
    let a = v.as_ref().and_then(Value::as_array);
    a.map_or(Vec::new(), |a| {
        a.iter().filter_map(|s| s.as_str().map(String::from)).collect()
    })
}

/// Whether the entry at `entry` holds the optional table or key `key`.
pub(crate) fn holds(case: &Case, entry: &str, key: &str) -> bool {
    case.get(entry).ok().is_some_and(|v| v.get(key).is_some())
}

pub(crate) fn names(case: &Case, table: &str) -> Vec<String> {
    case.tree.names(table).unwrap_or_default()
}

/// The axis of motion `n`: three finite numbers not all zero.
fn axis(case: &Case, n: &str) -> Option<Vec3> {
    let a = numbers(case, &format!("{MOTIONS}.{n}.axis"), 3)?;
    a.iter().any(|c| *c != 0.0).then_some([a[0], a[1], a[2]])
}

/// The axis and origin of the rotation `name` (F-1074, ADR 1300 D4); `None` without a usable axis, or for a translation.
pub(crate) fn axis_and_origin(case: &Case, name: &str) -> Option<(Vec3, Vec3)> {
    if translates(case, name) {
        return None;
    }
    Some((
        axis(case, name)?,
        get_v(case, &format!("{MOTIONS}.{name}.origin"), [0.0; 3]),
    ))
}

/// The keys of `table` set on the entry `entry` whose `what` is `owner` although they belong to others.
fn foreign(case: &Case, entry: &str, what: &str, owner: &str, table: &[(&str, &[&str])]) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for (key, owners) in table {
        let path = format!("{entry}.{key}");
        let Ok(schema) = case.tree.schema_at(&path) else {
            continue;
        };
        let set = if schema.optional {
            holds(case, entry, key)
        } else {
            case.get(&path).is_ok_and(|v| v != schema.default_value())
        };
        if set && !owners.contains(&owner) {
            out.push(at(
                path,
                format!(
                    "{key} is for {what} = {}, not for {what} = \"{owner}\"; remove it",
                    owners.join(" or ")
                ),
            ));
        }
    }
    out
}

/// Checks of the two tables that need the case alone (ADR 1241, "At load"); empty without them.
pub fn check(case: &Case) -> Vec<Diagnostic> {
    let (motions, connectors) = (names(case, MOTIONS), names(case, CONNECTORS));
    if motions.is_empty() && connectors.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    for (i, n) in motions.iter().enumerate() {
        let entry = format!("{MOTIONS}.{n}");
        let p = |f: &str| format!("{entry}.{f}");
        let kind = get_s(case, &p("kind"));
        let no_axis = case.get(&p("axis")).is_ok_and(|v| v == Value::Array(Vec::new()));
        if axis(case, n).is_none() && !(kind == "fixed" && no_axis) {
            out.push(at(
                p("axis"),
                "a rotation needs axis = [x, y, z], three finite numbers not all zero (an axis of zero length has no direction)",
            ));
        }
        if numbers(case, &p("origin"), 0)
            .or(numbers(case, &p("origin"), 3))
            .is_none()
        {
            out.push(at(
                p("origin"),
                "expected 3 finite numbers [x, y, z] (or an empty list for the origin)",
            ));
        }
        let dofs = strings(case, &p("dofs"));
        if !dofs.is_empty() && dofs != [DOF] && dofs != [TRANSLATION] {
            out.push(at(
                p("dofs"),
                format!("dofs = {dofs:?}: a motion has one DOF, \"{DOF}\" or \"{TRANSLATION}\" (six are motion = \"six_dof\" of [dynamic_mesh])"),
            ));
        }
        if dofs == [TRANSLATION] {
            if kind != "solved" {
                out.push(at(
                    p("dofs"),
                    "a translation is solved; displacement_expression_x, _y, _z of [dynamic_mesh] prescribe one",
                ));
            }
            if holds(case, &entry, "inertia_from") {
                out.push(at(
                    p("inertia_from"),
                    "inertia_from is for a rotation: a translation has its mass in mass or inertia",
                ));
            }
            if ["initial.angle", "initial.angular_velocity"]
                .iter()
                .any(|k| get_f(case, &p(k)) != 0.0)
            {
                out.push(at(
                    p("initial"),
                    "angle and angular_velocity are for a rotation: a translation starts at position with velocity",
                ));
            }
            if get_f(case, &p("mass")) != 0.0 && get_f(case, &p("inertia")) != 0.0 {
                out.push(at(p("mass"), "a translation takes mass or inertia, not both"));
            }
        } else if kind == "solved" {
            for k in TRANSLATION_KEYS {
                if get_f(case, &p(k)) != 0.0 {
                    out.push(at(
                        p(k),
                        format!("{k} is for a translation, dofs = [\"{TRANSLATION}\"]; remove it"),
                    ));
                }
            }
        }
        out.extend(foreign(case, &entry, "kind", &kind, &MOTION_KEYS));
        if kind == "prescribed" {
            let expr = !get_s(case, &p("angle_expression")).trim().is_empty();
            if expr && get_f(case, &p("angular_velocity")) != 0.0 {
                out.push(at(
                    p("angle_expression"),
                    "a prescribed motion takes angular_velocity or angle_expression, not both",
                ));
            }
            if !get_f(case, &p("angular_velocity")).is_finite() {
                out.push(at(p("angular_velocity"), "the angular velocity must be finite"));
            }
            out.extend(crate::dynmesh::compile_t(case, &p("angle_expression"), Dimension::NONE).err());
        }
        if kind == "solved" && holds(case, &entry, "inertia_from") {
            if get_f(case, &p("inertia")) != 0.0 {
                out.push(at(
                    p("inertia_from"),
                    "a solved motion takes inertia or inertia_from, not both",
                ));
            }
            let v = case.get(&p("inertia_from")).unwrap_or(Value::Null);
            out.extend(
                crate::inertia_from::parse(&v, &p("inertia_from"))
                    .err()
                    .unwrap_or_default(),
            );
        }
        if kind == "solved" && holds(case, &entry, "coupling") {
            out.extend(check_coupling(case, n));
        }
        let region = get_s(case, &p("region"));
        if let Some(first) = motions[..i]
            .iter()
            .find(|m| !region.is_empty() && get_s(case, &format!("{MOTIONS}.{m}.region")) == region)
        {
            out.push(at(
                p("region"),
                format!("the region '{region}' is moved by two motions, '{first}' and '{n}'; a region moves under at most one motion"),
            ));
        }
    }
    for c in &connectors {
        let entry = format!("{CONNECTORS}.{c}");
        out.extend(foreign(
            case,
            &entry,
            "type",
            &get_s(case, &format!("{entry}.type")),
            &CONNECTOR_KEYS,
        ));
    }
    if out.is_empty() {
        out.extend(system(case, false).err().unwrap_or_default());
    }
    out
}

/// The checks of `[motions.<n>.coupling]` of a solved motion (F-1067, ADR 1306).
fn check_coupling(case: &Case, n: &str) -> Vec<Diagnostic> {
    let entry = format!("{MOTIONS}.{n}.coupling");
    let p = |k: &str| format!("{entry}.{k}");
    let scheme = get_s(case, &p("scheme"));
    let mut out = foreign(case, &entry, "scheme", &scheme, &COUPLING_KEYS);
    if scheme != "implicit" {
        return out;
    }
    if get_s(case, "mesh.sliding.motion") != n {
        out.push(at(
            p("scheme"),
            "the implicit coupling is that of the motion [mesh.sliding] names; a dynamic mesh has [dynamic_mesh.region_coupling], a rotating frame the explicit step",
        ));
    }
    let (factor, tolerance) = (get_f(case, &p("first_factor")), get_f(case, &p("tolerance")));
    if !(factor > 0.0 && factor < 2.0) {
        out.push(at(p("first_factor"), "the factor must be above 0 and below 2"));
    }
    if !(tolerance > 0.0 && tolerance.is_finite()) {
        out.push(at(p("tolerance"), "the tolerance must be positive and finite"));
    }
    out
}

/// The sub-iteration that `[motions.<n>.coupling]` asks for (F-1067, ADR 1306); `None`: the explicit step.
fn rotation_coupling(case: &Case, n: &str) -> Option<RotationCoupling> {
    let p = |k: &str| format!("{MOTIONS}.{n}.coupling.{k}");
    if get_s(case, &p("scheme")) != "implicit" {
        return None;
    }
    let initial = get_f(case, &p("first_factor"));
    Some(RotationCoupling {
        relaxation: match get_s(case, &p("relaxation")).as_str() {
            "fixed" => Relaxation::Fixed(initial),
            // the cap and the column filter of `rcfd_fv::cosim`
            "least_squares" => Relaxation::LeastSquares { initial, filter: 1e-2 },
            _ => Relaxation::Aitken { initial, max: 2.0 },
        },
        tolerance: get_f(case, &p("tolerance")),
        torque_scale: get_f(case, &p("torque_scale")),
        max_iterations: get_i(case, &p("max_iterations")).max(1) as usize,
    })
}

/// The DOF of motion `n`: `rotation`, or `translation` (F-1070, ADR 1258).
pub(crate) fn dof(case: &Case, n: &str) -> &'static str {
    if strings(case, &format!("{MOTIONS}.{n}.dofs")) == [TRANSLATION] {
        TRANSLATION
    } else {
        DOF
    }
}

/// Whether motion `n` is a translation.
pub(crate) fn translates(case: &Case, n: &str) -> bool {
    dof(case, n) == TRANSLATION
}

/// The DOF `<motion>.rotation` or `<motion>.translation` named at `path` (`s` its text), of a solved motion.
fn end(case: &Case, path: &str, s: &str) -> Result<DofRef, Diagnostic> {
    let solved: Vec<String> = names(case, MOTIONS)
        .into_iter()
        .filter(|m| get_s(case, &format!("{MOTIONS}.{m}.kind")) == "solved")
        .collect();
    let (motion, d) = s.rsplit_once('.').unwrap_or((s, ""));
    if d == dof(case, motion) && solved.iter().any(|m| m == motion) {
        return Ok(DofRef::new(motion, d));
    }
    let kind = get_s(case, &format!("{MOTIONS}.{motion}.kind"));
    let why = if d == DOF && kind != "solved" && names(case, MOTIONS).iter().any(|m| m == motion) {
        format!("'{motion}' is a {kind} motion and a connector acts on a solved DOF")
    } else {
        format!("there is no DOF '{s}'")
    };
    let ends: Vec<String> = solved.iter().map(|m| format!("{m}.{}", dof(case, m))).collect();
    Err(at(
        path,
        format!(
            "{why} (the solved DOFs: {}); an end is <motion>.{DOF} or <motion>.{TRANSLATION}",
            ends.join(", ")
        ),
    ))
}

/// The connector `c` as the library's specification: a linear connector or an extra one.
fn connector(case: &Case, c: &str) -> Result<Result<ConnectorSpec, ExtraConnectorSpec>, Diagnostic> {
    let p = |f: &str| format!("{CONNECTORS}.{c}.{f}");
    let f = |k: &str| get_f(case, &p(k));
    let a = end(case, &p("a"), &get_s(case, &p("a")))?;
    let b = match get_s(case, &p("b")).as_str() {
        "ground" => None,
        s => Some(end(case, &p("b"), s)?),
    };
    let linear = |kind| {
        Ok(Ok(ConnectorSpec {
            name: c.into(),
            kind,
            a: a.clone(),
            b: b.clone(),
        }))
    };
    let kind = match get_s(case, &p("type")).as_str() {
        // ADR 1258: the linear spring of a translation
        "spring" if a.dof == TRANSLATION => {
            return linear(ConnectorKind::LinearSpring {
                stiffness: f("stiffness"),
                rest: f("rest"),
            })
        }
        // ADR 1241 choice 7: the other DOF is a rotation
        "spring" => {
            return linear(ConnectorKind::TorsionalSpring {
                stiffness: f("stiffness"),
                rest: f("rest"),
            })
        }
        "damper" => return linear(ConnectorKind::Damper { damping: f("damping") }),
        "constant" => return linear(ConnectorKind::ConstantLoad { value: f("value") }),
        "table" => {
            let rows = case.get(&p("points")).ok().and_then(|v| v.as_array().cloned());
            let mut points = Vec::new();
            for r in rows.unwrap_or_default() {
                match r
                    .as_array()
                    .map(|r| r.iter().filter_map(Value::as_f64).collect::<Vec<f64>>())
                {
                    Some(x) if x.len() == 2 && r.as_array().is_some_and(|r| r.len() == 2) => points.push([x[0], x[1]]),
                    _ => return Err(at(p("points"), "each point of a table is [x, y], two numbers")),
                }
            }
            ExtraKind::Table {
                against: match get_s(case, &p("against")).as_str() {
                    "position" => Argument::Position,
                    "time" => Argument::Time,
                    _ => Argument::Speed,
                },
                points,
                extrapolation: match get_s(case, &p("extrapolation")).as_str() {
                    "hold" => Extrapolation::Hold,
                    _ => Extrapolation::Refuse,
                },
            }
        }
        "limit" => ExtraKind::Limit {
            on: match get_s(case, &p("against")).as_str() {
                "speed" => LimitOn::Speed,
                "position" => LimitOn::Position,
                _ => {
                    return Err(at(
                        p("against"),
                        "a limit bounds the speed or the position, not the time",
                    ))
                }
            },
            min: Some(f("min")).filter(|x| *x > -NO_BOUND),
            max: Some(f("max")).filter(|x| *x < NO_BOUND),
            action: match get_s(case, &p("action")).as_str() {
                "end_run" => LimitAction::EndRun,
                _ => LimitAction::Stop {
                    restitution: f("restitution"),
                },
            },
        },
        "brake" => ExtraKind::Brake {
            torque: f("torque"),
            engage: match (f("engage.at_speed"), f("engage.at_time")) {
                _ if !holds(case, &format!("{CONNECTORS}.{c}"), "engage") => Engage::AtTime(0.0),
                (s, t) if s >= 0.0 && t < 0.0 => Engage::AtSpeed(s),
                (s, t) if t >= 0.0 && s < 0.0 => Engage::AtTime(t),
                _ => {
                    return Err(at(
                        p("engage"),
                        "engage takes one of at_speed and at_time, not negative",
                    ))
                }
            },
        },
        _ if get_s(case, &p("law")) == "expression" => {
            if !get_s(case, &p("measured")).is_empty() {
                return Err(at(
                    p("measured"),
                    "measured is for law = \"pi\"; an expression names what it measures",
                ));
            }
            ExtraKind::Controller(ControlLaw::Expression {
                source: get_s(case, &p("expression")),
            })
        }
        _ => {
            if !get_s(case, &p("expression")).is_empty() {
                return Err(at(p("expression"), "expression is for law = \"expression\""));
            }
            let m = get_s(case, &p("measured"));
            let (dof, quantity) = match m.rsplit_once('.') {
                Some((d, "speed")) => (d, Measure::Speed),
                Some((d, "position")) => (d, Measure::Position),
                _ => {
                    return Err(at(
                        p("measured"),
                        format!("measured = \"{m}\": expected <motion>.{DOF}.speed or <motion>.{DOF}.position"),
                    ))
                }
            };
            let limits = numbers(case, &p("output_limits"), 0).or(numbers(case, &p("output_limits"), 2));
            let Some(limits) = limits else {
                return Err(at(
                    p("output_limits"),
                    "output_limits is [min, max], two finite numbers, or empty",
                ));
            };
            ExtraKind::Controller(ControlLaw::Pi {
                measured: end(case, &p("measured"), dof)?,
                quantity,
                setpoint: f("setpoint"),
                kp: f("kp"),
                ki: f("ki"),
                min: limits.first().copied(),
                max: limits.get(1).copied(),
            })
        }
    };
    Ok(Err(ExtraConnectorSpec {
        name: c.into(),
        kind,
        a,
        b,
    }))
}

/// A refusal of the library at the entry its message names (`connector '<name>'` or `motion '<name>'`).
fn located(e: String) -> Diagnostic {
    let named = |prefix: &str, table: &str| {
        let name = e.strip_prefix(prefix)?.split('\'').next()?;
        Some(format!("{table}.{name}"))
    };
    let path = named("connector '", CONNECTORS).or(named("motion '", MOTIONS));
    at(path.unwrap_or(MOTIONS.into()), e)
}

/// The DOF system of the case: every solved motion and every connector, each in name order; `None` without either.
/// With `resolve` an `inertia_from` is taken from its solid case (the run); without, it stands as 1 (the load checks).
fn system(case: &Case, resolve: bool) -> Result<Option<DofSystem>, Vec<Diagnostic>> {
    let mut motions = Vec::new();
    for n in names(case, MOTIONS) {
        let p = |f: &str| format!("{MOTIONS}.{n}.{f}");
        if get_s(case, &p("kind")) != "solved" {
            continue;
        }
        let (axis, origin) = (axis(case, &n).unwrap_or([0.0; 3]), get_v(case, &p("origin"), [0.0; 3]));
        let mass = get_f(case, &p("mass"));
        let inertia = if mass != 0.0 {
            mass
        } else if !holds(case, &format!("{MOTIONS}.{n}"), "inertia_from") {
            get_f(case, &p("inertia"))
        } else if resolve {
            let key = p("inertia_from");
            let spec = crate::inertia_from::parse(&case.get(&key).unwrap_or(Value::Null), &key)?;
            crate::inertia_from::resolve_in(&case.base_dir, case.sandbox.as_deref(), &spec, axis, origin, &key)?
        } else {
            1.0
        };
        let start = (
            get_f(case, &p("initial.angle")),
            get_f(case, &p("initial.angular_velocity")),
        );
        let region = get_s(case, &p("region"));
        motions.push(MotionSpec {
            name: n.clone(),
            region: (!region.is_empty()).then_some(region),
            dofs: vec![if translates(case, &n) {
                // ADR 1258: the coordinate of the reference point along the unit axis; ADR 1306: from there
                DofSpec::translation(TRANSLATION, axis, inertia).starting(
                    vec3::dot(vec3::unit(axis), origin) + get_f(case, &p("initial.position")),
                    get_f(case, &p("initial.velocity")),
                )
            } else {
                DofSpec::rotation(DOF, axis, origin, inertia).starting(start.0, start.1)
            }],
        });
    }
    let (mut linear, mut extra) = (Vec::new(), Vec::new());
    for c in names(case, CONNECTORS) {
        match connector(case, &c).map_err(|e| vec![e])? {
            Ok(l) => linear.push(l),
            Err(x) => extra.push(x),
        }
    }
    if motions.is_empty() && linear.is_empty() && extra.is_empty() {
        return Ok(None);
    }
    DofSystem::with_connectors(motions, linear, extra, false)
        .map(Some)
        .map_err(|e| vec![located(e)])
}

/// The checks of `[mesh.sliding] motion = <name>` against its pair (ADR 1241): the pair turns the cell zone `zone` about
/// `pair_axis` through `pair_origin`; `planar` and `sector` say which pair it is.
pub(crate) fn check_sliding(
    case: &Case,
    name: &str,
    (planar, sector): (bool, bool),
    zone: &str,
    (pair_origin, pair_axis): (Vec3, Vec3),
) -> Vec<Diagnostic> {
    let key = "mesh.sliding.motion";
    let all = names(case, MOTIONS);
    let p = |f: &str| format!("{MOTIONS}.{name}.{f}");
    let kind = get_s(case, &p("kind"));
    let fault = if !all.iter().any(|m| m == name) {
        Some(format!(
            "no motion '{name}' in [motions] (the motions: {})",
            all.join(", ")
        ))
    } else if get_f(case, "mesh.sliding.angular_velocity") != 0.0 {
        Some(format!("[mesh.sliding] takes angular_velocity or motion, not both: the speed is the motion's, set in [motions.{name}]"))
    } else if kind == "fixed" {
        Some(format!("the motion '{name}' is fixed and cannot turn the rotor block; make it prescribed or solved, or remove motion"))
    } else if planar {
        Some("the planar slider of box_2d translates at its slide_velocity; a motion turns a rotor block".to_string())
    } else {
        None
    };
    if let Some(message) = fault {
        return vec![at(key, message)];
    }
    let mut out = Vec::new();
    if translates(case, name) {
        out.push(at(
            p("dofs"),
            "the sliding pair turns its rotor block; a translation moves a dynamic mesh (dynamic_mesh.region_motion)",
        ));
    }
    let region = get_s(case, &p("region"));
    if region != zone {
        out.push(at(
            p("region"),
            format!("region = \"{region}\" is not the region the sliding pair turns: its rotor block is the cell zone '{zone}'"),
        ));
    }
    // the unit axes equal in direction and sense, the motion's origin on the pair's axis, to round-off
    if let Some(a) = axis(case, name) {
        let (a, b) = (vec3::unit(a), vec3::unit(pair_axis));
        if vec3::norm(vec3::cross(a, b)) > 1e-12 || vec3::dot(a, b) < 0.0 {
            out.push(at(
                p("axis"),
                format!(
                    "the axis is not the sliding pair's, {pair_axis:?}: the rotor block turns about its pair's axis"
                ),
            ));
        }
        let o = get_v(case, &p("origin"), [0.0; 3]);
        if vec3::norm(vec3::cross(vec3::sub(o, pair_origin), b)) > 1e-12 * (1.0 + vec3::norm(o)) {
            out.push(at(
                p("origin"),
                format!("the origin is not on the sliding pair's axis, {pair_axis:?} through {pair_origin:?}"),
            ));
        }
    }
    if sector && kind == "prescribed" && get_f(case, &p("angular_velocity")) < 0.0 {
        out.push(at(
            p("angular_velocity"),
            "the rotor sector takes a constant angular_velocity >= 0 only; to turn it backwards give the same motion as an angle_expression, for a speed of -2 rad/s angle_expression = \"-2 [rad/s] * t\" (ADR 1398)",
        ));
    }
    out
}

/// What a motion gives the sliding loop.
pub(crate) struct Drive {
    /// The motion source.
    pub source: Box<dyn MotionSource + Send + Sync>,
    /// A solved motion's `force_patches` (empty: the rotor walls).
    pub force_patches: Vec<String>,
    /// A solved motion's initial speed, which the rotor walls start at.
    pub initial_speed: f64,
    /// The recorder of the run's motions (F-1072, ADR 1260).
    pub history: Recorder,
    /// The sub-iteration of a solved motion's step (F-1067, ADR 1306); `None`: explicit.
    pub coupling: Option<RotationCoupling>,
}

/// The `force_patches` of motion `name` (empty: not written, or no such motion).
pub(crate) fn force_patches(case: &Case, name: &str) -> Vec<String> {
    strings(case, &format!("{MOTIONS}.{name}.force_patches"))
}

/// The key that gives the angle of the prescribed motion `name`, and the angle [rad] as a function of time (F-1327, ADR 1398
/// D4); `None` for another kind or an expression that does not compile (a located error elsewhere).
pub(crate) fn prescribed_angle(case: &Case, name: &str) -> Option<(String, TimeFn<f64>)> {
    let p = |f: &str| format!("{MOTIONS}.{name}.{f}");
    if get_s(case, &p("kind")) != "prescribed" {
        return None;
    }
    let speed = get_f(case, &p("angular_velocity"));
    Some(
        match crate::dynmesh::compile_t(case, &p("angle_expression"), Dimension::NONE).ok()? {
            Some(c) => (p("angle_expression"), Box::new(move |t| c.eval(&[0.0, 0.0, 0.0, t]))),
            None => (p("angular_velocity"), Box::new(move |t| speed * t)),
        },
    )
}

/// The prescribed motion `name` about `axis` through `origin`: its expression, or its constant speed.
fn prescribed(case: &Case, name: &str, origin: Vec3, axis: Vec3) -> Result<Prescribed, Vec<Diagnostic>> {
    let p = |f: &str| format!("{MOTIONS}.{name}.{f}");
    let angle = crate::dynmesh::compile_t(case, &p("angle_expression"), Dimension::NONE).map_err(|e| vec![e])?;
    Ok(match angle {
        // the form of the dynamic mesh (ADR 1232): the expression at [0, 0, 0, t]
        Some(c) => Prescribed::new(
            origin,
            axis,
            Box::new(move |t| c.eval(&[0.0, 0.0, 0.0, t])),
            Box::new(|_| vec3::ZERO),
        ),
        None => Prescribed::constant_speed(origin, axis, get_f(case, &p("angular_velocity"))),
    })
}

/// The source of a motion for a dynamic mesh (F-1070, ADR 1258).
pub(crate) enum RegionDrive {
    /// A prescribed rotation.
    Prescribed(Prescribed),
    /// A solved rotation or translation, with the recorder of the run's motions (F-1298, ADR 1363).
    Solved(Box<dyn SolvedSource + Send + Sync>, Recorder),
}

/// The source of motion `name` for a dynamic mesh, about or along its own axis.
pub(crate) fn region_drive(case: &Case, name: &str) -> Result<RegionDrive, Vec<Diagnostic>> {
    let p = |f: &str| format!("{MOTIONS}.{name}.{f}");
    let origin = get_v(case, &p("origin"), [0.0; 3]);
    if get_s(case, &p("kind")) != "solved" {
        let axis = axis(case, name).unwrap_or([0.0, 0.0, 1.0]);
        return prescribed(case, name, origin, axis).map(RegionDrive::Prescribed);
    }
    let system = system(case, true)?.ok_or_else(|| vec![at(p("kind"), "no solved motion")])?;
    let refused = |e| vec![at(format!("{MOTIONS}.{name}"), e)];
    let source: Box<dyn SolvedSource + Send + Sync> = if translates(case, name) {
        Box::new(SolvedTranslation::new(system, name, TRANSLATION, origin, Integrator::Rk4).map_err(refused)?)
    } else {
        Box::new(SolvedRotation::new(system, name, DOF, Integrator::Rk4, 1).map_err(refused)?)
    };
    let axis = axis(case, name).unwrap_or([0.0, 0.0, 1.0]);
    let history = Recorder::new(name, vec3::unit(axis), 1.0, 0.0, &solved(case)).translating(&translations(case));
    Ok(RegionDrive::Solved(source, history))
}

/// The solved motions.
fn solved(case: &Case) -> Vec<String> {
    names(case, MOTIONS)
        .into_iter()
        .filter(|m| get_s(case, &format!("{MOTIONS}.{m}.kind")) == "solved")
        .collect()
}

/// The solved motions that are translations.
fn translations(case: &Case) -> Vec<String> {
    solved(case).into_iter().filter(|m| translates(case, m)).collect()
}

/// The source of motion `name` for a sliding pair about `axis` through `origin` (ADR 1241, "The run"); `period` is the
/// pitch of a sector pair in rad.
pub(crate) fn drive(
    case: &Case,
    name: &str,
    origin: Vec3,
    axis: Vec3,
    period: Option<f64>,
) -> Result<Drive, Vec<Diagnostic>> {
    let p = |f: &str| format!("{MOTIONS}.{name}.{f}");
    // ADR 1260: the torque of the whole rotor from that of one sector
    let whole = |sectors: f64, start_angle: f64, solved: &[String]| {
        Recorder::new(name, vec3::unit(axis), sectors, start_angle, solved).translating(&translations(case))
    };
    if get_s(case, &p("kind")) != "solved" {
        let angle = crate::dynmesh::compile_t(case, &p("angle_expression"), Dimension::NONE).map_err(|e| vec![e])?;
        let start = angle.map_or(0.0, |c| c.eval(&[0.0; 4]));
        return Ok(Drive {
            source: Box::new(prescribed(case, name, origin, axis)?),
            force_patches: Vec::new(),
            initial_speed: 0.0,
            history: whole(period.map_or(1.0, |p| std::f64::consts::TAU / p), start, &[]),
            coupling: None,
        });
    }
    // ADR 1233: the pair carries one of `sectors` equal sectors of the rotor
    let sectors = match period {
        None => 1,
        Some(pitch) => {
            let n = std::f64::consts::TAU / pitch;
            if (n - n.round()).abs() > 1e-9 * n {
                return Err(vec![at(
                    format!("{MOTIONS}.{name}"),
                    format!("a solved motion on a sector pair needs a pitch of a whole fraction of a turn (2 pi / N); the pitch is {pitch} rad, 2 pi / {n}"),
                )]);
            }
            n.round() as usize
        }
    };
    let system = system(case, true)?.ok_or_else(|| vec![at(p("kind"), "no solved motion")])?;
    let solved = solved(case);
    let source = SolvedRotation::new(system, name, DOF, Integrator::Rk4, sectors)
        .map_err(|e| vec![at(format!("{MOTIONS}.{name}"), e)])?;
    Ok(Drive {
        source: Box::new(source),
        force_patches: force_patches(case, name),
        initial_speed: get_f(case, &p("initial.angular_velocity")),
        history: whole(sectors as f64, 0.0, &solved),
        coupling: rotation_coupling(case, name),
    })
}

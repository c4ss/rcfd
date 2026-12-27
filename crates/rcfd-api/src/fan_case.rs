//! Case hook of the parametric axial-fan periodic-sector mesh (`mesh.generator = "axial_fan_sector"`, ADR 0065).
//!
//! The settings live in the nested section `mesh.fan`. The blade is described by a hub and a tip station with a linear
//! variation in between (the library [`rcfd_mesh::fan`] accepts any number of stations). Angles are given in degrees.
//! Patches of the mesh: `inlet`, `outlet`, `hub`, `shroud`, `blade`, and the rotational pair `seam_lo` / `seam_hi`
//! (cyclic, angle 2 pi / n_blades, applied by the mesh). The cell zone `rotor` covers all cells.
//!
//! `mesh.fan.topology = "h_slit"` (default) is the lower-fidelity hex mesh with blunt (axially truncated) blade edges
//! (ADR 0065). `"c_grid"` selects the body-fitted C-grid passage mesh with the true blade edges (ADR 0068,
//! [`rcfd_mesh::fan_cgrid`]); it uses `n_up`, `n_chord`, `n_down`, `n_side`, `n_span`, `n_gap`, `n_bl`, `growth` and the
//! first-cell controls like the default topology, plus `n_nose`, `n_core` and `front_gap`; `n_mid`, `trunc_le` and `trunc_te`
//! are ignored there. Neither mesh is validated for accurate fan performance prediction (docs/meshing.md).
//!
//! `mesh.fan.rear_z` puts a duct behind either passage in which the hub has ended (F-880, ADR 1563, [`rcfd_mesh::rear_duct`]);
//! it adds the walls `hub_end` and `shaft`.

use crate::case::{Case, Diagnostic};
use crate::sim::{get_b, get_f, get_i, get_s};
use rcfd_core::settings::Schema;
use rcfd_core::units::Dimension;
use rcfd_mesh::fan::{AxialFan, SectionFamily, Station};
use rcfd_mesh::fan_cgrid::{build_cgrid_mesh_with, CGridOptions, CGridSpec};
use rcfd_mesh::fan_gap::{gap_misfit, RadialKind};
use rcfd_mesh::fan_mesh::{build_sector_mesh_with, first_cell_height_from_yplus, FirstCell, SectorOptions, SectorSpec};
use rcfd_mesh::fan_offset::{build_offset_seam_mesh, build_refinable_offset_seam_mesh, build_settled_offset_seam_mesh};
use rcfd_mesh::rear_duct::{add_rear_duct, Passage, RearDuct};
use rcfd_mesh::Mesh;

/// Schema of the `mesh.fan` section.
pub fn schema() -> Schema {
    let len = |v: f64, doc: &str| Schema::float(v).at_least(0.0).dim(Dimension::LENGTH).doc(doc);
    let ang = |v: f64, doc: &str| Schema::float(v).range(-85.0, 85.0).doc(doc);
    let cnt = |v: i64, lo: f64, doc: &str| Schema::int(v).range(lo, 100000.0).doc(doc);
    Schema::object()
        .doc("Axial-fan periodic single-passage sector (mesh.generator = axial_fan_sector, ADR 0065): hub and tip station of a blade with linear variation in between, and the hex mesh controls. Lower-fidelity mesh with blunt axially truncated blade edges; not validated for accurate fan performance prediction")
        .field("n_blades", cnt(5, 2.0, "Blade count N; the sector angle is 2 pi / N"))
        .field("r_hub", len(0.1, "Hub radius [m]"))
        .field("r_tip", len(0.3, "Blade tip radius [m]"))
        .field("tip_clearance", len(0.01, "Tip clearance [m]; the shroud radius is r_tip + tip_clearance"))
        .field("axial_extent", len(0.7, "Axial length of the domain [m] (inlet at z = 0)"))
        .field("z_le_root", len(0.3, "Axial position of the hub leading edge [m]"))
        .field(
            "family",
            Schema::enumeration("naca4", &["naca4", "circular_arc"])
                .doc("Section family: NACA 4-digit (closed trailing edge) or double circular arc"),
        )
        .field("hub_chord", len(0.10, "Chord at the hub [m]"))
        .field("tip_chord", len(0.07, "Chord at the tip [m]"))
        .field("hub_stagger", ang(35.0, "Stagger at the hub [deg]: angle of the chord from the axis, positive turns the trailing edge toward -theta"))
        .field("tip_stagger", ang(20.0, "Stagger at the tip [deg]"))
        .field("hub_camber", Schema::float(0.04).range(0.0, 0.2).doc("Maximum camber at the hub (chord fraction)"))
        .field("tip_camber", Schema::float(0.04).range(0.0, 0.2).doc("Maximum camber at the tip (chord fraction)"))
        .field("camber_pos", Schema::float(0.4).range(0.05, 0.95).doc("Position of the maximum camber (chord fraction; NACA 4-digit only)"))
        .field("hub_thickness", Schema::float(0.10).range(0.005, 0.4).doc("Maximum thickness at the hub (chord fraction)"))
        .field("tip_thickness", Schema::float(0.06).range(0.005, 0.4).doc("Maximum thickness at the tip (chord fraction)"))
        .field("hub_sweep", Schema::float(0.0).dim(Dimension::LENGTH).doc("Axial shift of the leading edge at the hub [m]"))
        .field("tip_sweep", Schema::float(0.01).dim(Dimension::LENGTH).doc("Axial shift of the leading edge at the tip [m]"))
        .field("hub_lean", Schema::float(0.0).dim(Dimension::LENGTH).doc("Tangential shift of the leading edge at the hub [m]"))
        .field("tip_lean", Schema::float(0.005).dim(Dimension::LENGTH).doc("Tangential shift of the leading edge at the tip [m]"))
        .field("n_up", cnt(22, 1.0, "Axial cells from the inlet to the leading-edge plane"))
        .field("n_chord", cnt(24, 1.0, "Axial cells along the truncated chord"))
        .field("n_down", cnt(22, 1.0, "Axial cells from the trailing-edge plane to the outlet"))
        .field("n_side", cnt(20, 1.0, "Pitchwise cells from each seam to the blade (including the boundary layers)"))
        .field("n_mid", cnt(3, 1.0, "Pitchwise cells across the blunt edge faces"))
        .field("n_span", cnt(30, 1.0, "Radial cells from the hub to the blade tip"))
        .field("n_gap", cnt(18, 1.0, "Radial cells in the tip gap"))
        .field("n_bl", cnt(5, 0.0, "Boundary-layer cells with exact geometric growth on every wall"))
        .field("growth", Schema::float(1.2).range(1.0, 2.0).doc("Growth ratio of the boundary-layer cells"))
        .field("first_cell_height", Schema::float(0.0).at_least(0.0).dim(Dimension::LENGTH).doc("First cell height [m]; 0 = take it from y_plus"))
        .field("y_plus", Schema::float(30.0).at_least(0.0).doc("Target y+ of the first cell centre when first_cell_height = 0 (flat-plate estimate at the mid-span chord)"))
        .field("ref_speed", Schema::float(90.0).at_least(0.0).doc("Relative speed [m/s] for the y+ estimate"))
        .field("nu", Schema::float(1.5e-5).at_least(0.0).doc("Kinematic viscosity [m^2/s] for the y+ estimate"))
        .field("trunc_le", Schema::float(0.02).range(0.0, 0.3).doc("Leading-edge truncation (chord fraction)"))
        .field("trunc_te", Schema::float(0.01).range(0.0, 0.3).doc("Trailing-edge truncation (chord fraction)"))
        .field(
            "topology",
            Schema::enumeration("h_slit", &["h_slit", "c_grid"])
                .doc("Mesh topology: h_slit (ADR 0065, blunt truncated blade edges) or c_grid (ADR 0068, body-fitted C-grid with the true blade edges; ignores n_mid, trunc_le and trunc_te)"),
        )
        .field("n_nose", cnt(8, 1.0, "c_grid only: cells from the leading edge to each seam corner (n_nose + 2 must not exceed n_chord)"))
        .field("n_core", cnt(2, 1.0, "c_grid only: cells across the blade thickness in the tip gap above the blade"))
        .field("front_gap", Schema::float(0.3).at_least(0.0).doc("c_grid only: axial distance of the front edge of the leading-edge fan ahead of the leading edge, in local chords"))
        .field("include_blade", Schema::boolean(true).doc("false leaves the blade footprint filled: an empty passage with the same nodes (verification)"))
        .field(
            "c_grid_construction",
            Schema::enumeration("pursuit", &["pursuit", "smoothed", "camber_seam", "camber_seam_h", "offset_seam", "offset_seam_refinable", "offset_seam_settled"])
                .doc("c_grid only: pursuit (ADR 0068, the default), smoothed (ADR 0072: elliptic in-plane smoothing with periodic seams and the radial remap of the far grid; better orthogonality, more robust against the controls) or camber_seam (ADR 0079: smoothed, plus seams that follow the blade where straight seams leave no margin, a fitted tip-gap block, the accepted ADR 0079 quality changes and a checked control range) or camber_seam_h (ADR 0083: camber_seam with the changes accepted by ADR 0083: a post-smoothing untangling and lean-following wall stacks) or offset_seam (F-1300, ADR 1368: for a strongly staggered fan; the periodic seams match with an offset along the blade, taken from pitch and stagger, and the wake strip ends inside the domain; ignores front_gap) or offset_seam_refinable (F-1347, ADR 1422: offset_seam with other rules for the placement of the nodes, so that its largest non-orthogonality does not grow as the mesh is refined) or offset_seam_settled (F-1375, ADR 1466: offset_seam_refinable with its nodes placed to rounding, so that Windows and Linux make the same mesh; the other two differ between the systems, offset_seam even in its largest angle)"),
        )
        .field(
            "c_grid_grading",
            Schema::enumeration("capped", &["capped", "radial_geometric", "wake_geometric", "radial_wake_geometric"])
                .doc("c_grid only, experimental (ADR 0181, not accepted): capped (the default, the construction above) or one geometric ratio solved to fill the length instead of the capped growth, for the span layers (radial_geometric: h1 at hub and tip, no stack-to-middle jump), the wake axial cells (wake_geometric), or both")
                .hash_omit_default(),
        )
        .field(
            "span_grading",
            Schema::enumeration("geometric", &["geometric", "capped"])
                .hash_omit_default()
                .write_omit_default()
                .doc("h_slit only (F-1266, ADR 1365): how the span cells between the wall layers of hub and tip grow. geometric (the default): by one ratio up to mid-span, where they can be long and skew the thin cells behind the blunt trailing edge. capped: they stop at 1.5 times their mean, as the c_grid's do; same cell count, wall layers and smallest cell"),
        )
        .field("station_radius", flist("Optional radial stations [m] of the blade (ADR 0075): when this list is not empty, the station_* lists (all of the same length, first radius r_hub, last radius r_tip, strictly increasing) replace the hub_* / tip_* values and the blade varies linearly between neighbouring stations"))
        .field("station_chord", flist("Chord [m] at each station_radius"))
        .field("station_stagger", flist("Stagger [deg] at each station_radius (angle of the chord from the axis, as hub_stagger)"))
        .field("station_camber", flist("Maximum camber (chord fraction) at each station_radius"))
        .field("station_camber_pos", flist("Position of the maximum camber (chord fraction) at each station_radius; empty = camber_pos everywhere"))
        .field("station_thickness", flist("Maximum thickness (chord fraction) at each station_radius"))
        .field("station_sweep", flist("Axial shift [m] of the leading edge at each station_radius; empty = 0"))
        .field("station_lean", flist("Tangential shift [m] of the leading edge at each station_radius; empty = 0"))
        .field("rear_z", flist("Optional duct behind the passage (F-880, ADR 1563): when this list is not empty, the hub ends at z = axial_extent and the casing goes on through the points (rear_z, rear_radius); each entry is the distance [m] of a point behind axial_extent, growing, the last one the new outlet. Adds the walls hub_end and shaft; needs rear_radius, shaft_radius, n_rear and n_shaft").hash_omit_default().write_omit_default())
        .field("rear_radius", flist("Casing radius [m] at each rear_z, for example of a diffuser; the first piece starts at r_tip + tip_clearance").hash_omit_default().write_omit_default())
        .field("shaft_radius", len(0.0, "With rear_z: radius [m] of the shaft behind the hub, from the end of the hub to the outlet; between 0 and r_hub").hash_omit_default().write_omit_default())
        .field("n_rear", cnt(0, 0.0, "With rear_z: axial cells behind the end of the hub").hash_omit_default().write_omit_default())
        .field("n_shaft", cnt(0, 0.0, "With rear_z: radial cells from the hub radius down to the shaft, behind the hub (at least 2 n_bl + 1)").hash_omit_default().write_omit_default())
}

fn flist(doc: &str) -> Schema {
    Schema::list(Schema::float(0.0)).doc(doc)
}

/// The numbers of the list `mesh.fan.<key>` (empty when unset).
fn list_of(case: &Case, key: &str) -> Vec<f64> {
    case.tree
        .get(&format!("mesh.fan.{key}"))
        .ok()
        .as_ref()
        .and_then(|v| {
            v.as_array()
                .map(|a| a.iter().map(|x| x.as_f64().unwrap_or(f64::NAN)).collect())
        })
        .unwrap_or_default()
}

/// Lists of the optional station form, in the order of [`Station`]'s fields after the radius.
const STATION_LISTS: [&str; 7] = [
    "station_chord",
    "station_stagger",
    "station_camber",
    "station_camber_pos",
    "station_thickness",
    "station_sweep",
    "station_lean",
];

/// Located problems of the optional station lists (ADR 0075 H2): every list given must have the length of `station_radius`
/// (`station_camber_pos`, `station_sweep` and `station_lean` may be empty), the others are required.
pub fn station_problems(case: &Case) -> Vec<Diagnostic> {
    let r = list_of(case, "station_radius");
    let mut out = Vec::new();
    if r.is_empty() {
        for k in STATION_LISTS {
            if !list_of(case, k).is_empty() {
                out.push(Diagnostic {
                    path: format!("mesh.fan.{k}"),
                    line: None,
                    message: "station lists need mesh.fan.station_radius".into(),
                });
            }
        }
        return out;
    }
    for k in STATION_LISTS {
        let v = list_of(case, k);
        let optional = matches!(k, "station_camber_pos" | "station_sweep" | "station_lean");
        if (v.is_empty() && !optional) || (!v.is_empty() && v.len() != r.len()) {
            out.push(Diagnostic {
                path: format!("mesh.fan.{k}"),
                line: None,
                message: format!("needs {} values (one per station_radius), has {}", r.len(), v.len()),
            });
        }
    }
    out
}

/// The stations of the optional list form, or `None` when `station_radius` is empty.
fn stations_of(case: &Case) -> Option<Vec<Station>> {
    let r = list_of(case, "station_radius");
    if r.is_empty() {
        return None;
    }
    let get = |k: &str, i: usize, default: f64| list_of(case, k).get(i).copied().unwrap_or(default);
    let cp = get_f(case, "mesh.fan.camber_pos");
    Some(
        (0..r.len())
            .map(|i| Station {
                radius: r[i],
                chord: get("station_chord", i, f64::NAN),
                stagger: get("station_stagger", i, f64::NAN).to_radians(),
                camber: get("station_camber", i, f64::NAN),
                camber_pos: get("station_camber_pos", i, cp),
                thickness: get("station_thickness", i, f64::NAN),
                sweep: get("station_sweep", i, 0.0),
                lean: get("station_lean", i, 0.0),
            })
            .collect(),
    )
}

/// Library path `stations[i].field` as the case path `station_field[i]`.
fn station_path(path: &str) -> String {
    if let Some(rest) = path.strip_prefix("stations[") {
        if let Some((i, field)) = rest.split_once("].") {
            return format!("station_{field}[{i}]");
        }
    }
    path.to_string()
}

/// The fan described by `mesh.fan`.
pub fn fan_of(case: &Case) -> AxialFan {
    let f = |k: &str| get_f(case, &format!("mesh.fan.{k}"));
    let family = if get_s(case, "mesh.fan.family") == "circular_arc" {
        SectionFamily::CircularArc
    } else {
        SectionFamily::Naca4
    };
    let st = |pre: &str| Station {
        radius: 0.0,
        chord: f(&format!("{pre}_chord")),
        stagger: f(&format!("{pre}_stagger")).to_radians(),
        camber: f(&format!("{pre}_camber")),
        camber_pos: f("camber_pos"),
        thickness: f(&format!("{pre}_thickness")),
        sweep: f(&format!("{pre}_sweep")),
        lean: f(&format!("{pre}_lean")),
    };
    let mut fan = AxialFan::linear(
        get_i(case, "mesh.fan.n_blades").max(0) as usize,
        f("r_hub"),
        f("r_tip"),
        f("tip_clearance"),
        f("axial_extent"),
        f("z_le_root"),
        family,
        st("hub"),
        st("tip"),
    );
    if let Some(stations) = stations_of(case) {
        fan.stations = stations;
    }
    fan
}

/// The mesh controls described by `mesh.fan`.
pub fn spec_of(case: &Case) -> SectorSpec {
    let n = |k: &str| get_i(case, &format!("mesh.fan.{k}")).max(0) as usize;
    let f = |k: &str| get_f(case, &format!("mesh.fan.{k}"));
    let h1 = f("first_cell_height");
    SectorSpec {
        n_up: n("n_up"),
        n_chord: n("n_chord"),
        n_down: n("n_down"),
        n_side: n("n_side"),
        n_mid: n("n_mid"),
        n_span: n("n_span"),
        n_gap: n("n_gap"),
        n_bl: n("n_bl"),
        growth: f("growth"),
        first_cell: if h1 > 0.0 {
            FirstCell::Height(h1)
        } else {
            FirstCell::YPlus {
                y_plus: f("y_plus"),
                speed: f("ref_speed"),
                nu: f("nu"),
            }
        },
        trunc_le: f("trunc_le"),
        trunc_te: f("trunc_te"),
        include_blade: get_b(case, "mesh.fan.include_blade"),
    }
}

/// The C-grid controls described by `mesh.fan`.
pub fn cgrid_spec_of(case: &Case) -> CGridSpec {
    let n = |k: &str| get_i(case, &format!("mesh.fan.{k}")).max(0) as usize;
    let f = |k: &str| get_f(case, &format!("mesh.fan.{k}"));
    let h = spec_of(case);
    CGridSpec {
        n_up: n("n_up"),
        n_chord: n("n_chord"),
        n_down: n("n_down"),
        n_side: n("n_side"),
        n_nose: n("n_nose"),
        n_core: n("n_core"),
        n_span: n("n_span"),
        n_gap: n("n_gap"),
        n_bl: n("n_bl"),
        growth: f("growth"),
        first_cell: h.first_cell,
        front_gap: f("front_gap"),
        include_blade: h.include_blade,
    }
}

/// Whether the case asks for capped span cells (F-1266, ADR 1365).
fn span_capped(case: &Case) -> bool {
    get_s(case, "mesh.fan.span_grading") == "capped"
}

/// Whether a value of `c_grid_construction` is one of the three whose seams match with an offset.
pub(crate) fn offset_seam(construction: &str) -> bool {
    matches!(
        construction,
        "offset_seam" | "offset_seam_refinable" | "offset_seam_settled"
    )
}

/// How the generator of the case divides the span and the tip gap.
fn radial_kind(case: &Case) -> RadialKind {
    if get_s(case, "mesh.fan.topology") != "c_grid" {
        return RadialKind::HSlit {
            span_capped: span_capped(case),
        };
    }
    let how = get_s(case, "mesh.fan.c_grid_construction");
    let grading = get_s(case, "mesh.fan.c_grid_grading");
    RadialKind::CGrid {
        gap_fitted: matches!(how.as_str(), "camber_seam" | "camber_seam_h") || offset_seam(&how),
        span_geometric: !offset_seam(&how) && matches!(grading.as_str(), "radial_geometric" | "radial_wake_geometric"),
    }
}

/// A number in few digits, as a case file takes it.
fn short(x: f64) -> String {
    format!("{:e}", format!("{x:.2e}").parse::<f64>().unwrap_or(x))
}

/// F-1325 (ADR 1399): the wall layers do not fit the tip gap of the case's fan, with settings that do; `None` when they fit or
/// when the generator stops at something else first. Nothing is built.
pub fn tip_gap_problem(case: &Case) -> Option<Diagnostic> {
    let (fan, spec) = (fan_of(case), spec_of(case));
    let m = gap_misfit(&fan, &spec, radial_kind(case))?;
    let (nb, n_gap) = (spec.n_bl, spec.n_gap);
    let from = match spec.first_cell {
        FirstCell::Height(_) => "",
        FirstCell::YPlus { .. } => " (from y_plus, ref_speed and nu, because first_cell_height is 0)",
    };
    let mut text = format!(
        "the wall layers do not fit the tip clearance of {} m: n_bl = {nb} cells on the blade tip and {nb} on the shroud, from a first \
         cell of {} m{from}, take {} m and leave {} of the n_gap = {n_gap} cells between them. ",
        short(fan.tip_clearance),
        short(m.first_cell),
        short(m.stacks),
        n_gap.saturating_sub(2 * nb),
    );
    match m.fit {
        Some(f) if f.n_bl == nb => {
            text += &format!("Set first_cell_height = {:e}: it fits with n_bl = {nb}", f.first_cell);
        }
        Some(f) => {
            text += &format!(
                "No first_cell_height fits with n_bl = {nb} and these counts; the largest n_bl that does is {}: set n_bl = {}",
                f.n_bl, f.n_bl
            );
            if !f.kept {
                text += &format!(" and first_cell_height = {:e}", f.first_cell);
            }
        }
        None if n_gap < 3 => {
            text += "No first_cell_height and no n_bl fit: n_gap must be at least 3, one cell for each wall and one between them";
        }
        None => {
            text += "No first_cell_height fits the tip gap, the span and the lines along the chord together, with this n_bl or a \
                     smaller one; change n_gap, n_span or n_chord";
        }
    }
    if let Some(f) = m.fit {
        text += ". The first cell height holds at every wall of the passage";
        text += &wall_treatment(case, &fan, f.first_cell).unwrap_or_default();
    }
    Some(Diagnostic {
        path: "mesh.fan.n_gap".into(),
        line: None,
        message: text,
    })
}

/// The one speed [rad/s] at which the case turns its fan about z through the origin, if there is one.
fn fan_speed(case: &Case) -> Option<f64> {
    let mut found = None;
    for n in case.tree.names("sources").unwrap_or_default() {
        let at = |k: &str| format!("sources.{n}.{k}");
        let w = get_f(case, &at("angular_velocity")).abs();
        if !matches!(get_s(case, &at("type")).as_str(), "rotating_frame" | "mrf") || w == 0.0 {
            continue;
        }
        // an unset (empty) axis is z, an unset origin the origin
        let off_z =
            |k: &str| crate::sources::gv(case, &at(k)).is_some_and(|v| v.is_none_or(|v| v[0] != 0.0 || v[1] != 0.0));
        let along_z = !off_z("rotation_axis") && !off_z("rotation_origin");
        if found.replace(w).is_some() || !along_z {
            return None;
        }
    }
    found
}

/// What the first cell height `h` means for the wall treatment of the case (ADR 1399 D4), or `None` where the case does not
/// have the speed, the viscosity or a wall treatment to tell it.
fn wall_treatment(case: &Case, fan: &AxialFan, h: f64) -> Option<String> {
    let model = get_s(case, "turbulence.model");
    let nu = get_f(case, "physics.nu");
    if !matches!(model.as_str(), "k_epsilon" | "k_omega_sst" | "spalart_allmaras")
        || crate::comp::enabled(case)
        || crate::vd::enabled(case)
        || nu <= 0.0
    {
        return None;
    }
    let w = fan_speed(case)?;
    // the height of y+ = 1 at the radius, by the estimate mesh.fan.y_plus uses; y+ is proportional to the height
    let y = |r: f64| h / first_cell_height_from_yplus(1.0, w * r, nu, fan.station_at(r).chord);
    let (a, b) = (y(fan.r_hub), y(fan.r_tip));
    let (least, most) = (a.min(b), a.max(b));
    let place = if most < 5.0 {
        "in the viscous sublayer"
    } else if least >= 30.0 {
        "in the log layer"
    } else {
        "not everywhere in the viscous sublayer (below 5) nor in the log layer (above 30)"
    };
    let digits = |x: f64| format!("{}", format!("{x:.1e}").parse::<f64>().unwrap_or(x));
    let mut text = format!(
        ". On the blade its centre lies at y+ of about {} to {} (hub to tip at {} rad/s, flat-plate estimate without the axial \
         speed), {place}",
        digits(a),
        digits(b),
        short(w)
    );
    if model == "k_epsilon" && get_s(case, "turbulence.wall_function") == "standard" && least < 30.0 {
        text += "; turbulence.wall_function = \"standard\" is meant for the log layer";
    }
    if model == "k_omega_sst" && get_s(case, "turbulence.wall_omega") == "low_re" && most > 5.0 {
        text += "; turbulence.wall_omega = \"low_re\" needs y+ of order 1";
    }
    Some(text)
}

/// The duct behind the passage that `mesh.fan.rear_z` asks for (F-880, ADR 1563), or `None` without it.
pub(crate) fn rear_duct_of(case: &Case) -> Option<RearDuct> {
    let (z, r) = (list_of(case, "rear_z"), list_of(case, "rear_radius"));
    let n = |k: &str| get_i(case, &format!("mesh.fan.{k}")).max(0) as usize;
    (!z.is_empty()).then(|| RearDuct {
        casing: z.into_iter().zip(r).collect(),
        shaft_radius: get_f(case, "mesh.fan.shaft_radius"),
        n_axial: n("n_rear"),
        n_shaft: n("n_shaft"),
    })
}

/// The passage in front of that duct.
fn passage_of(case: &Case) -> Passage {
    let (fan, spec) = (fan_of(case), spec_of(case));
    Passage {
        r_hub: fan.r_hub,
        r_shroud: fan.r_tip + fan.tip_clearance,
        first_cell: match spec.first_cell {
            FirstCell::Height(h) => h,
            FirstCell::YPlus { y_plus, speed, nu } => {
                let mid = fan.station_at(0.5 * (fan.r_hub + fan.r_tip));
                first_cell_height_from_yplus(y_plus, speed, nu, mid.chord)
            }
        },
        growth: spec.growth,
        n_bl: spec.n_bl,
    }
}

/// Located problems of the rear duct's keys, before anything is built.
fn rear_duct_problems(case: &Case) -> Vec<Diagnostic> {
    let at = |k: &str, message: String| Diagnostic {
        path: format!("mesh.fan.{k}"),
        line: None,
        message,
    };
    let (z, r) = (list_of(case, "rear_z"), list_of(case, "rear_radius"));
    let Some(duct) = rear_duct_of(case) else {
        let set = |k: &&str| get_f(case, &format!("mesh.fan.{k}")) != 0.0;
        let counts = |k: &&str| get_i(case, &format!("mesh.fan.{k}")) != 0;
        let mut alone: Vec<&str> = ["shaft_radius"].into_iter().filter(set).collect();
        alone.extend(["n_rear", "n_shaft"].into_iter().filter(counts));
        if !r.is_empty() {
            alone.push("rear_radius");
        }
        return alone
            .into_iter()
            .map(|k| at(k, "needs mesh.fan.rear_z, the duct it belongs to".into()))
            .collect();
    };
    if z.len() != r.len() {
        return vec![at(
            "rear_radius",
            format!("needs {} values (one per rear_z), has {}", z.len(), r.len()),
        )];
    }
    duct.problems(&passage_of(case))
        .into_iter()
        .map(|e| at(&e.path, e.message))
        .collect()
}

/// Build the sector mesh of the case, with the duct behind it if the case has one; problems are reported with their
/// `mesh.fan.*` path where the library names one.
pub fn build(case: &Case) -> std::result::Result<Mesh, Vec<Diagnostic>> {
    let problems = rear_duct_problems(case);
    if !problems.is_empty() {
        return Err(problems);
    }
    let mesh = build_passage(case)?;
    let Some(duct) = rear_duct_of(case) else {
        return Ok(mesh);
    };
    add_rear_duct(&mesh, &passage_of(case), &duct).map_err(|errs| {
        errs.into_iter()
            .map(|e| Diagnostic {
                path: format!("mesh.fan.{}", e.path),
                line: None,
                message: e.message,
            })
            .collect()
    })
}

/// The passage itself.
fn build_passage(case: &Case) -> std::result::Result<Mesh, Vec<Diagnostic>> {
    let problems = station_problems(case);
    if !problems.is_empty() {
        return Err(problems);
    }
    if let Some(d) = tip_gap_problem(case) {
        return Err(vec![d]);
    }
    let fan = fan_of(case);
    let listed = !list_of(case, "station_radius").is_empty();
    let to_diag = |errs: Vec<rcfd_mesh::fan::FanError>| -> Vec<Diagnostic> {
        errs.into_iter()
            .map(|e| Diagnostic {
                path: format!("mesh.fan.{}", if listed { station_path(&e.path) } else { e.path }),
                line: None,
                message: e.message,
            })
            .collect()
    };
    if get_s(case, "mesh.fan.topology") == "c_grid" {
        if span_capped(case) {
            return Err(vec![Diagnostic {
                path: "mesh.fan.span_grading".into(),
                line: None,
                message: "capped is an option of topology = \"h_slit\"; the span cells of the c_grid are capped already (see c_grid_grading)".into(),
            }]);
        }
        let how = get_s(case, "mesh.fan.c_grid_construction");
        if offset_seam(&how) {
            if get_s(case, "mesh.fan.c_grid_grading") != "capped" {
                return Err(vec![Diagnostic {
                    path: "mesh.fan.c_grid_grading".into(),
                    line: None,
                    message: format!("is not an option of c_grid_construction = \"{how}\", whose span and wake cells have one grading; leave it at \"capped\""),
                }]);
            }
            let build = match how.as_str() {
                "offset_seam" => build_offset_seam_mesh,
                "offset_seam_refinable" => build_refinable_offset_seam_mesh,
                _ => build_settled_offset_seam_mesh,
            };
            return build(&fan, &cgrid_spec_of(case)).map(|s| s.mesh).map_err(to_diag);
        }
        let mut opts = match get_s(case, "mesh.fan.c_grid_construction").as_str() {
            "smoothed" => CGridOptions {
                radial_remap: true,
                smoothing: true,
                ..CGridOptions::default()
            },
            "camber_seam" => CGridOptions::camber_seam_construction(),
            "camber_seam_h" => CGridOptions::camber_seam_h_construction(),
            _ => CGridOptions::default(),
        };
        // ADR 0181 (opt-in): the default "capped" leaves both flags false, so the default construction is unchanged
        let grading = get_s(case, "mesh.fan.c_grid_grading");
        opts.radial_geometric = matches!(grading.as_str(), "radial_geometric" | "radial_wake_geometric");
        opts.wake_geometric = matches!(grading.as_str(), "wake_geometric" | "radial_wake_geometric");
        return build_cgrid_mesh_with(&fan, &cgrid_spec_of(case), &opts)
            .map(|s| s.mesh)
            .map_err(to_diag);
    }
    let opts = SectorOptions {
        span_capped: span_capped(case),
    };
    build_sector_mesh_with(&fan, &spec_of(case), &opts)
        .map(|s| s.mesh)
        .map_err(to_diag)
}

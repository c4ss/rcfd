// ADR 1465: the record of this file, the primary ADR of its tests.
//! F-1374 (ADR 1465): the room behind the small fan of ADR 1435 has two steady flows at one profile, a free jet and a jet along the wall.
//! Runs in time say which one comes from still air, from each of the two, and with a fan that stands free in place of one in a plate; the
//! exchange with the passage is brought to rest in the wall jet. No validation: no measured data of this fan exist. In the suite: which
//! flow and the end of a run (K1), the free-standing body (K2), the disturbance and the swirl (K3), the cases (K4).
//! The flow runs are one ignored test, `run_fan_jets`, that reads the environment:
//!
//! `F1374_RUN` (a name of `IN_TIME`, `wall-chain`, `exit-body`), `F1374_START` (folder with `last.json`, `exit-6` and `room-7` of the chain
//! of ADR 1435 and its `room-rest`), `F1374_OUT` (folder; `wall-chain` goes on from what it finds there, `exit-body` needs `rest-body`
//! there), `F1374_MINUTES`, `F1374_MOST` (steps or iterations of a smoke run).
use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_fv::bc::{FixedValue, Profile};
use rcfd_io::native_mesh::{write_file, NativeMesh};
use rcfd_mesh::fan::Station;
use rcfd_mesh::fan_design::ComputerFan;
use rcfd_mesh::subset::remove_cells;
use rcfd_mesh::{gen, Mesh};
use rcfd_post::remap::RemapMethod;
use serde_json::{json, Value};
use std::f64::consts::{PI, TAU};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const RHO: f64 = 1.2;
const NU: f64 = 1.5e-5;
const OMEGA: f64 = 3000.0 * TAU / 60.0;
const FLOW: f64 = 0.018_368_35;
/// Total rise of the reduced-order model [Pa], the scale of every pressure here.
const SCALE: f64 = 32.6437;
/// Largest change of a pressure [Pa] between two rounds at rest.
const REST: f64 = 0.01 * SCALE;
/// Share of the room's answer that goes to the passage.
const RELAXATION: f64 = 1.0 / 3.0;
/// The last round of ADR 1435, and the most rounds in the wall jet.
const START: usize = 6;
const ROUNDS: usize = 8;
/// Iterations over which a run has to stand still.
const WINDOW: usize = 1000;
const FASTEST: f64 = 180.0;
const PASSAGES: f64 = 7.0;
const SLICE_DEG: f64 = 10.0;
const SLICES: f64 = 360.0 / SLICE_DEG;

// ---------------------------------------------------------------- the exchange

/// The rings of faces of a patch normal to z, from the axis outwards.
struct Rings {
    faces: Vec<Vec<usize>>,
    /// Inner and outer radius.
    edge: Vec<[f64; 2]>,
    /// Radius of the face centres.
    r: Vec<f64>,
    area: Vec<f64>,
}

fn rings(m: &Mesh, patch: &str) -> Rings {
    let radius = |x: [f64; 3]| x[0].hypot(x[1]);
    let mut faces: Vec<([f64; 2], usize)> = m
        .patch(patch)
        .unwrap()
        .faces()
        // the patch of a body has faces on its side too
        .filter(|f| m.face_area_vectors()[*f][2].abs() > 0.5 * m.face_area(*f))
        .map(|f| {
            let r: Vec<f64> = m.face_points(f).iter().map(|p| radius(m.points()[*p])).collect();
            ([-largest(&r.iter().map(|v| -v).collect::<Vec<_>>()), largest(&r)], f)
        })
        .collect();
    faces.sort_by(|a, b| a.0[0].total_cmp(&b.0[0]));
    let tiny = 1e-6 * faces.last().unwrap().0[1];
    let mut out = Rings {
        faces: vec![],
        edge: vec![],
        r: vec![],
        area: vec![],
    };
    for (e, f) in faces {
        if out.edge.last().is_none_or(|l| e[0] - l[0] > tiny) {
            out.faces.push(vec![]);
            out.edge.push(e);
        }
        out.faces.last_mut().unwrap().push(f);
    }
    for fs in &out.faces {
        let a: Vec<f64> = fs.iter().map(|f| m.face_area_vectors()[*f][2].abs()).collect();
        let total: f64 = a.iter().sum();
        let r = |f: &usize| radius(m.face_centres()[*f]);
        out.r
            .push(fs.iter().zip(&a).map(|(f, a)| a * r(f)).sum::<f64>() / total);
        out.area.push(total);
    }
    out
}

/// What crosses a plane: per ring the means over the area of the radial and absolute circumferential speed and of the pressure [Pa], and the
/// volume flux over the area as axial speed (where air flows back, the speed on a pressure outlet is not the flux); of the whole circumference the volume flow and the flow of angular momentum over the density, in +z.
#[derive(Clone, Default)]
struct Plane {
    edge: Vec<[f64; 2]>,
    r: Vec<f64>,
    u: Vec<[f64; 3]>,
    p: Vec<f64>,
    flow: f64,
    momentum: f64,
    /// Means weighted with the outflow.
    k: f64,
    omega: f64,
}

/// The plane `patch` of a run whose frame turns at `rate`, with `sectors` of it in the circumference.
fn plane(sim: &Simulation, rings: &Rings, rate: f64, sectors: f64, rho: f64) -> Plane {
    let g = &sim.geom;
    let (cf, sf, phi) = (g.mesh.face_centres(), g.mesh.face_area_vectors(), sim.flux());
    let ub = sim.velocity().boundary_values(g);
    let pb = sim.boundary_field("p").unwrap();
    let turbulence = [sim.boundary_field("k").ok(), sim.boundary_field("omega").ok()];
    let mut out = Plane {
        edge: rings.edge.clone(),
        r: rings.r.clone(),
        ..Default::default()
    };
    let (mut outflow, mut kw) = (0.0, [0.0; 2]);
    for (faces, area) in rings.faces.iter().zip(&rings.area) {
        let (mut u, mut p) = ([0.0; 3], 0.0);
        for &f in faces {
            let (b, x, a) = (f - g.n_internal, cf[f], sf[f][2].abs());
            let r = x[0].hypot(x[1]);
            let w = ub[b];
            let c = [
                (x[0] * w[0] + x[1] * w[1]) / r,
                (x[0] * w[1] - x[1] * w[0]) / r + rate * r,
                phi[f] * sf[f][2].signum() / a,
            ];
            (0..3).for_each(|i| u[i] += a / area * c[i]);
            p += a / area * rho * pb[b];
            let q = phi[f] * sf[f][2].signum();
            out.flow += sectors * q;
            out.momentum += sectors * q * r * c[1];
            outflow += q.max(0.0);
            for (s, t) in kw.iter_mut().zip(&turbulence) {
                *s += q.max(0.0) * t.as_ref().map_or(0.0, |t| t[b]);
            }
        }
        out.u.push(u);
        out.p.push(p);
    }
    [out.k, out.omega] = kw.map(|s| s / outflow);
    out
}

/// Share of the area of the ring `to` that the ring `from` covers.
fn share(from: [f64; 2], to: [f64; 2]) -> f64 {
    let (a, b) = (from[0].max(to[0]), from[1].min(to[1]));
    if b > a {
        (b * b - a * a) / (to[1] * to[1] - to[0] * to[0])
    } else {
        0.0
    }
}

/// The change of the speeds over the radius in ring `i`, from its neighbours; 0 for a plane of one ring.
fn slope(p: &Plane, i: usize) -> [f64; 3] {
    let (a, b) = (i.saturating_sub(1), (i + 1).min(p.r.len() - 1));
    std::array::from_fn(|c| {
        if a == b {
            0.0
        } else {
            (p.u[b][c] - p.u[a][c]) / (p.r[b] - p.r[a])
        }
    })
}

/// The speeds of `from` on the rings `to` of another mesh, 0 outside of `from`, with its volume flow and angular momentum; and the
/// two factors that this took.
fn lay(from: &Plane, to: &Rings, sectors: f64) -> (Vec<[f64; 3]>, [f64; 2]) {
    let mut u: Vec<[f64; 3]> = to
        .edge
        .iter()
        .map(|t| {
            let (mut s, mut covered) = ([0.0; 3], 0.0);
            for (i, e) in from.edge.iter().enumerate() {
                let part = share(*e, *t);
                if part > 0.0 {
                    covered += part;
                    let (d, g) = (0.5 * (e[0].max(t[0]) + e[1].min(t[1])) - from.r[i], slope(from, i));
                    (0..3).for_each(|c| s[c] += part * (from.u[i][c] + d * g[c]));
                }
            }
            // a ring that `from` covers in part has the whole swirl in a smaller flow
            if covered > 0.0 {
                s[0] /= covered;
                s[1] /= covered;
            }
            s
        })
        .collect();
    let flow: f64 = u.iter().zip(&to.area).map(|(u, a)| sectors * a * u[2]).sum();
    let f = from.flow / flow;
    let momentum: f64 = (0..u.len())
        .map(|i| sectors * to.area[i] * f * u[i][2] * to.r[i] * u[i][1])
        .sum();
    let m = from.momentum / momentum;
    for v in &mut u {
        v[2] *= f;
        v[1] *= m;
    }
    (u, [f, m])
}

/// The `tables` entry and the three speeds of a patch that takes the profile `u` over the radii `r`.
fn as_inflow(r: &[f64], u: &[[f64; 3]]) -> (Value, [String; 3]) {
    let mut data = String::from("r [m], ur [m/s], ut [m/s], uz [m/s]\n");
    for (r, u) in r.iter().zip(u) {
        let _ = writeln!(data, "{r:e}, {:e}, {:e}, {:e}", u[0], u[1], u[2]);
    }
    let r = "sqrt(x*x+y*y)";
    (
        json!({"data": data, "inputs": ["r"], "extrapolation": "clamp"}),
        [
            format!("(exit_ur({r})*x-exit_ut({r})*y)/{r}"),
            format!("(exit_ur({r})*y+exit_ut({r})*x)/{r}"),
            format!("exit_uz({r})"),
        ],
    )
}

/// `y` over `x`, linear, held at the ends.
fn at(x: &[f64], y: &[f64], v: f64) -> f64 {
    let i = x.partition_point(|a| *a < v);
    if i == 0 {
        return y[0];
    }
    if i == x.len() {
        return y[i - 1];
    }
    y[i - 1] + (y[i] - y[i - 1]) * (v - x[i - 1]) / (x[i] - x[i - 1])
}

/// Hold the pressure `p` [Pa] over the radii `r` on a patch; gives the kinematic value of every face.
fn give_pressure(sim: &mut Simulation, patch: &str, r: &[f64], p: &[f64], rho: f64) -> Vec<f64> {
    let geom = sim.geom.clone();
    let m = &geom.mesh;
    let values: Vec<f64> = m
        .patch(patch)
        .unwrap()
        .faces()
        .map(|f| m.face_centres()[f])
        .map(|x| at(r, p, x[0].hypot(x[1])) / rho)
        .collect();
    let faces = Profile::PerFace(values.iter().map(|v| [*v, 0.0, 0.0]).collect());
    let solver = sim.simple_solver_mut().unwrap();
    solver.p.set_bc(&geom, patch, Box::new(FixedValue(faces))).unwrap();
    values
}

/// The pressure that a passage gets next.
fn relax(old: &[f64], new: &[f64]) -> Vec<f64> {
    old.iter().zip(new).map(|(a, b)| a + RELAXATION * (b - a)).collect()
}

// ---------------------------------------------------------------- the cases

fn fan_radii() -> [f64; 2] {
    let f = ComputerFan::rom_reference();
    [f.r_hub, f.r_tip + f.tip_gap]
}

fn inflow() -> f64 {
    let [a, b] = fan_radii();
    FLOW / (PI * (b * b - a * a))
}

/// The passage of ADR 1381 on mesh C, cut at the frame's exit plane; its outlet takes a pressure from outside.
fn passage() -> String {
    let (w, cz, f) = (OMEGA, inflow(), ComputerFan::rom_reference().axial_fan(0, 0.03, 0.0));
    let list = |get: fn(&Station) -> f64| -> Vec<f64> { f.stations.iter().map(get).collect() };
    let (counts, first) = ([10, 28, 14, 10, 3, 2, 21, 9, 3], 7e-5);
    let mut fan = json!({
        "n_blades": f.n_blades, "r_hub": f.r_hub, "r_tip": f.r_tip, "tip_clearance": f.tip_clearance,
        "axial_extent": f.axial_extent, "z_le_root": f.z_le_root,
        "station_radius": list(|s| s.radius), "station_chord": list(|s| s.chord),
        "station_stagger": list(|s| s.stagger.to_degrees()), "station_camber": list(|s| s.camber),
        "station_camber_pos": list(|s| s.camber_pos), "station_thickness": list(|s| s.thickness),
        "station_sweep": list(|s| s.sweep), "station_lean": list(|s| s.lean), "first_cell_height": first,
        "topology": "c_grid", "c_grid_construction": "offset_seam", "growth": 1.2
    });
    let names = [
        "n_up", "n_chord", "n_down", "n_side", "n_nose", "n_core", "n_span", "n_gap", "n_bl",
    ];
    for (k, n) in names.iter().zip(counts) {
        fan[*k] = json!(n);
    }
    let k = 1.5 * (0.01 * cz).powi(2);
    let length = 0.07 * 2.0 * (fan_radii()[1] - fan_radii()[0]);
    let (ex, ey) = (format!("{w:?} [1/s] * y"), format!("-{w:?} [1/s] * x"));
    let moment = |p: &str| json!({"type": "moment", "patch": p, "direction": [0.0, 0.0, 1.0]});
    text(json!({
        "title": format!("rom_reference at {FLOW} m^3/s and 3000 rpm, one passage to the exit plane, mesh C (F-1356, not validated)"),
        "mesh": {"source": "generator", "generator": "axial_fan_sector", "fan": fan},
        "physics": {"nu": NU, "rho": RHO},
        "turbulence": {"model": "k_omega_sst"},
        "initial": {"velocity": [0.0, 0.0, cz], "velocity_expression_x": ex, "velocity_expression_y": ey},
        "boundaries": {
            "inlet": {
                "velocity": "fixed", "velocity_value": [0.0, 0.0, cz], "velocity_expression_x": ex, "velocity_expression_y": ey,
                "turbulence": "inlet", "turbulence_spec": "values", "k_value": k, "omega_value": k.sqrt() / (0.09f64.powf(0.25) * length)
            },
            "outlet": {"velocity": "zero_gradient", "pressure": "fixed"},
            "hub": {"velocity": "fixed"},
            "blade": {"velocity": "fixed"},
            "shroud": {
                "velocity": "moving_wall", "wall_rotation_rate": -w, "wall_velocity_projection": "tangential", "turbulence": "wall"
            }
        },
        "sources": {"frame": {
            "type": "rotating_frame", "rotation_axis": [0.0, 0.0, 1.0], "angular_velocity": w, "centrifugal": true
        }},
        "solver": solver(),
        "reports": {
            "m_blade": moment("blade"), "m_hub": moment("hub"), "p_in": {"type": "area_average", "patch": "inlet"}
        }
    }))
}

fn solver() -> Value {
    json!({
        "algorithm": "simplec", "convection": "upwind", "max_iterations": 100_000, "tolerance_u": 1e-9, "tolerance_p": 1e-9
    })
}

fn text(c: Value) -> String {
    Case::from_json(&c).unwrap_or_else(|e| panic!("{e:?}")).to_toml()
}

/// Cells over the radius and along the axis, radius and length [m] of a room.
#[derive(Clone, Copy)]
struct Room {
    nr: usize,
    nz: usize,
    radius: f64,
    length: f64,
    grading: f64,
}

const ROOM: Room = Room {
    nr: 160,
    nz: 200,
    radius: 0.3,
    length: 0.5,
    grading: 8.0,
};

impl Room {
    fn of(name: &str) -> Room {
        match name {
            "rest-large" => Room {
                nr: 183,
                nz: 300,
                radius: 0.45,
                length: 0.75,
                grading: 10.9,
            },
            _ => ROOM,
        }
    }

    fn mesh(&self) -> Mesh {
        let g = gen::Grading::Expansion(self.grading);
        let angle = SLICE_DEG.to_radians();
        gen::annulus_3d_sector(2, self.nr, self.nz, 1e-3, self.radius, self.length, angle, g).unwrap()
    }

    /// The room with the profile `u` over the radii `r` on `zmin`.
    fn case(&self, r: &[f64], u: &[[f64; 3]], k: f64, omega: f64) -> String {
        let (table, [ex, ey, ez]) = as_inflow(r, u);
        text(json!({
            "title": "the room behind the fan, a slice about the axis at rest (F-1374, not validated)",
            "mesh": {
                "source": "generator", "generator": "annulus_3d_sector", "nx": 2, "ny": self.nr, "nz": self.nz, "r_in": 1e-3,
                "r_out": self.radius, "lz": self.length, "sector_angle": SLICE_DEG, "grading": self.grading
            },
            "physics": {"nu": NU, "rho": RHO},
            "turbulence": {"model": "k_omega_sst", "k_initial": 0.01, "omega_initial": 100.0},
            "tables": {"exit": table},
            "boundaries": {
                "zmin": {
                    "velocity": "fixed", "velocity_expression_x": ex, "velocity_expression_y": ey, "velocity_expression_z": ez,
                    "turbulence": "inlet", "turbulence_spec": "values", "k_value": k, "omega_value": omega
                },
                "inner": {"velocity": "fixed", "turbulence": "wall"},
                "outer": {"bc_kind": "opening"},
                "zmax": {"bc_kind": "pressure_outlet"}
            },
            "solver": solver()
        }))
    }
}

/// Radius that splits the ring of cells at the edge of the jet from the next one, and depth of the frame [m].
const EDGE: f64 = 0.0599;
const DEPTH: f64 = 0.025;
/// Height of a cell and the room behind the intake of a body [m].
const DZ: f64 = 0.0025;
const BEHIND: f64 = 0.2;

/// The runs in time, the first four with the room of ADR 1435 as it is.
const IN_TIME: [&str; 13] = [
    "rest",
    "free",
    "wall",
    "rest-dt",
    "rest-swirl-more",
    "rest-swirl-less",
    "rest-turb",
    "rest-large",
    "rest-plate",
    "rest-scheme",
    "rest-body",
    "rest-disc",
    "body-disturbed",
];

/// The mesh of a room whose plate is a patch of its own (`plate`), or in which a body stands free (`body`, `disc`), and the height of
/// the jet's plane in it. Patches: `exit`, `plate` or `body`, `intake`, and those of the annulus.
fn cut(name: &str) -> (Mesh, f64) {
    let (below, radius) = match name {
        "rest-plate" => (DZ, f64::INFINITY),
        "rest-body" | "body-disturbed" => (BEHIND, EDGE),
        "rest-disc" => (BEHIND, 0.1),
        n => panic!("no cut room {n}"),
    };
    let layers = (below / DZ).round() as usize;
    let whole = Room {
        nz: ROOM.nz + layers,
        length: ROOM.length + below,
        ..ROOM
    }
    .mesh();
    let c = whole.cell_centres();
    let pick = |from: f64, to: f64, inner: f64, outer: f64| -> Vec<usize> {
        (0..whole.n_cells())
            .filter(|i| {
                let r = c[*i][0].hypot(c[*i][1]);
                r > inner && r < outer && c[*i][2] > from && c[*i][2] < to
            })
            .collect()
    };
    let exit = pick(below - DZ, below, 0.0, EDGE);
    let rest = pick(
        below - if name == "rest-plate" { DZ } else { DEPTH },
        below,
        0.0,
        radius,
    );
    let intake = pick(below - DEPTH, below - DEPTH + DZ, 0.0, EDGE);
    let groups: Vec<(&str, &[usize])> = if name == "rest-plate" {
        vec![("exit", &exit), ("plate", &rest)]
    } else {
        vec![("exit", &exit), ("intake", &intake), ("body", &rest)]
    };
    (remove_cells(&whole, &groups).unwrap(), below)
}

/// The case of a run in time, the patch of the jet and the height of its plane; the mesh of a cut room goes to a file in `out`.
fn in_time(name: &str, exit: &Plane, out: &Path) -> (Value, &'static str, f64) {
    let own_mesh = ["rest-plate", "rest-body", "rest-disc", "body-disturbed"]
        .contains(&name)
        .then(|| cut(name));
    let room = Room::of(name);
    let (patch, height) = own_mesh.as_ref().map_or(("zmin", 0.0), |(_, z)| ("exit", *z));
    let ring = own_mesh
        .as_ref()
        .map_or_else(|| rings(&room.mesh(), patch), |(m, _)| rings(m, patch));
    let (mut u, _) = lay(exit, &ring, SLICES);
    let swirl = match name {
        "rest-swirl-more" => 1.1,
        "rest-swirl-less" => 0.9,
        _ => 1.0,
    };
    u.iter_mut().for_each(|u| u[1] *= swirl);
    let (k, omega) = if name == "rest-turb" {
        (4.0 * exit.k, 2.0 * exit.omega)
    } else {
        (exit.k, exit.omega)
    };
    let mut c = Case::parse_toml(&room.case(&ring.r, &u, k, omega))
        .unwrap()
        .tree
        .to_json();
    c["title"] = json!(format!(
        "the room behind the fan in time, {name} (F-1374, not validated)"
    ));
    for (key, v) in [
        ("algorithm", json!("pimple")),
        ("time_scheme", json!("bdf2")),
        ("dt", json!(if name == "rest-dt" { 2.5e-4 } else { 5e-4 })),
        ("end_time", json!(100.0)),
        ("n_outer", json!(3)),
        ("n_correctors", json!(2)),
        (
            "convection",
            json!(if name == "rest-scheme" {
                "linear_upwind"
            } else {
                "upwind"
            }),
        ),
    ] {
        c["solver"][key] = v;
    }
    let mut jet = c["boundaries"]["zmin"].clone();
    let r = "sqrt(x*x+y*y)";
    if let Some([from, to]) = disturbed(name) {
        // the disturbance: for a while the radial speed is raised by the axial one
        for (key, along) in [("velocity_expression_x", "x"), ("velocity_expression_y", "y")] {
            let old = jet[key].as_str().unwrap().to_string();
            jet[key] = json!(format!(
                "{old} + if(t > {from:?} [s], if(t < {to:?} [s], exit_uz({r}), 0 [m/s]), 0 [m/s])*{along}/{r}"
            ));
        }
    }
    let Some((mesh, _)) = own_mesh else {
        c["boundaries"]["zmin"] = jet;
        return (c, patch, height);
    };
    // a patch of a cut room has faces on its side: there the wall stands still
    for key in [
        "velocity_expression_x",
        "velocity_expression_y",
        "velocity_expression_z",
    ] {
        jet[key] = json!(format!(
            "if(z > {:?} [m], {}, 0 [m/s])",
            height - 0.2 * DZ,
            jet[key].as_str().unwrap()
        ));
    }
    let wall = json!({"velocity": "fixed", "turbulence": "wall"});
    let b = c["boundaries"].as_object_mut().unwrap();
    b.insert("exit".into(), jet);
    if name == "rest-plate" {
        b.remove("zmin");
        b.insert("plate".into(), wall);
    } else {
        // the air that the fan takes from the room, evenly over the ring of the passage
        let into = rings(&mesh, "intake");
        let part: Vec<f64> = into.edge.iter().map(|e| share(fan_radii(), *e)).collect();
        let area: f64 = part.iter().zip(&into.area).map(|(p, a)| SLICES * p * a).sum();
        let mut data = String::from("r [m], uz [m/s]\n");
        for (r, p) in into.r.iter().zip(&part) {
            let _ = writeln!(data, "{r:e}, {:e}", p * exit.flow / area);
        }
        let floor = height - DEPTH + 0.2 * DZ;
        b.insert("zmin".into(), json!({"bc_kind": "pressure_outlet"}));
        b.insert("body".into(), wall);
        b.insert(
            "intake".into(),
            json!({
                "velocity": "fixed", "turbulence": "zero_gradient",
                "velocity_expression_z": format!("if(z < {floor:?} [m], intake_uz({r}), 0 [m/s])")
            }),
        );
        c["tables"]["intake"] = json!({"data": data, "inputs": ["r"], "extrapolation": "clamp"});
    }
    let file = out.join(format!("{name}.rcfdmesh"));
    let native = NativeMesh {
        mesh: Some(mesh),
        ..Default::default()
    };
    write_file(&file, &native).unwrap();
    c["mesh"] = json!({"source": "file", "file": file.to_str().unwrap().replace('\\', "/")});
    (c, patch, height)
}

// ---------------------------------------------------------------- the rules

fn largest(x: &[f64]) -> f64 {
    x.iter().fold(f64::NEG_INFINITY, |a, b| a.max(*b))
}

fn range(x: &[f64]) -> f64 {
    largest(x) + largest(&x.iter().map(|v| -v).collect::<Vec<_>>())
}

fn mean(x: &[f64]) -> f64 {
    x.iter().sum::<f64>() / x.len() as f64
}

/// The criterion of ADR 1381: residuals, and each watched series with what 5e-3 is a share of (`None`: its own mean).
fn settled(residuals: &[f64], series: &[(&[f64], Option<f64>)]) -> bool {
    let n = residuals.len();
    n >= 2 * WINDOW
        && largest(&residuals[n - WINDOW..]) <= 1e-4
        && series.iter().all(|(x, scale)| {
            let x = &x[n - WINDOW..];
            range(x) / scale.unwrap_or(mean(x).abs()) <= 5e-3
        })
}

/// The end of a passage run after `res.len()` iterations: settled by ADR 1381, never before iteration 2000, so that no mean over the last
/// 1000 holds the start. That the solver calls the run converged does not end it.
fn passage_ends(res: &[f64], torque: &[f64], rise: &[f64], _converged: bool) -> bool {
    res.len() % 500 == 0 && settled(res, &[(torque, None), (rise, Some(SCALE))])
}

/// The end of a room run: the two pressures of the jet stand still, never before iteration 3000. Its residuals do not judge it.
fn room_ends(jet: &[f64], edge: &[f64]) -> bool {
    let n = jet.len();
    n >= 3 * WINDOW && n % 500 == 0 && [jet, edge].iter().all(|x| range(&x[n - WINDOW..]) <= 0.05)
}

/// E1: static rise into the room [Pa] and torque of two rounds in a row.
fn small_step(before: [f64; 2], now: [f64; 2]) -> bool {
    (now[0] - before[0]).abs() <= REST && (now[1] - before[1]).abs() <= 0.01 * now[1].abs()
}

/// E1 and E3: a small step, and a room that answers the pressure [Pa] that the passage holds, but for `difference`.
fn at_rest(before: [f64; 2], now: [f64; 2], difference: f64) -> bool {
    small_step(before, now) && difference <= REST
}

/// The mean over the jet's part of the rings `edge` of `f(ring)`.
fn over_jet(edge: &[[f64; 2]], f: impl Fn(usize) -> f64) -> f64 {
    let jet = fan_radii();
    let (mut sum, mut area) = (0.0, 0.0);
    for (i, e) in edge.iter().enumerate() {
        let a = share(jet, *e) * (e[1] * e[1] - e[0] * e[0]);
        sum += a * if a > 0.0 { f(i) } else { 0.0 };
        area += a;
    }
    sum / area
}

/// Time for which a jet is disturbed [s].
const DISTURBED: f64 = 0.2;

/// Begin and end of the disturbance of a run [s].
fn disturbed(name: &str) -> Option<[f64; 2]> {
    match name {
        "free" => Some([-1.0, DISTURBED]),
        "body-disturbed" => Some([1.0, 1.0 + DISTURBED]),
        _ => None,
    }
}

/// Largest axial speed 0.1 m behind the fan [m/s]: above the first the jet is free, below the second it runs along the wall.
const FREE: f64 = 1.0;
const WALL: f64 = 0.5;

fn flow_of(forward: f64) -> &'static str {
    if forward > FREE {
        "free jet"
    } else if forward < WALL {
        "wall jet"
    } else {
        "between"
    }
}

/// Whether a run in time is over, from its two pressures and the axial speed at every step, `second` steps to a second: `still`,
/// `repeats`, or `None`.
fn over(jet: &[f64], edge: &[f64], forward: &[f64], second: usize) -> Option<&'static str> {
    let n = jet.len();
    if n < 2 * second {
        return None;
    }
    let (now, before) = (n - second..n, n - 2 * second..n - second);
    if [jet, edge].iter().all(|x| range(&x[now.clone()]) <= 0.05) {
        return Some("still");
    }
    let alike = |x: &[f64]| {
        let (a, b) = (&x[before.clone()], &x[now.clone()]);
        (mean(a) - mean(b)).abs() <= 0.05 && (range(a) - range(b)).abs() <= 0.25 * range(a).max(range(b))
    };
    let same = flow_of(mean(&forward[before.clone()])) == flow_of(mean(&forward[now.clone()]));
    (alike(jet) && alike(edge) && same).then_some("repeats")
}

/// The cells of the layer 0.1 m behind the plane at `height`.
fn layer(m: &Mesh, height: f64) -> Vec<usize> {
    let z = height + 0.1;
    (0..m.n_cells())
        .filter(|c| (z..z + DZ).contains(&m.cell_centres()[*c][2]))
        .collect()
}

fn forward(sim: &Simulation, layer: &[usize]) -> f64 {
    let u = &sim.velocity().values;
    layer.iter().map(|c| u[*c][2]).fold(f64::NEG_INFINITY, f64::max)
}

// ---------------------------------------------------------------- tests

/// A profile like that of the fan: swirl, and air that flows back at the hub.
fn made_up() -> Plane {
    let ([a, b], n) = (fan_radii(), 30);
    let e = |i: usize| a + (b - a) * i as f64 / n as f64;
    let mut p = Plane {
        k: 0.0236,
        omega: 4100.0,
        ..Default::default()
    };
    for i in 0..n {
        let r = 0.5 * (e(i) + e(i + 1));
        let u = [0.2, 3.0 + 20.0 * r, 100.0 * (r - 0.03)];
        let q = PI * (e(i + 1).powi(2) - e(i).powi(2)) * u[2];
        p.edge.push([e(i), e(i + 1)]);
        p.r.push(r);
        p.p.push(0.0);
        p.flow += q;
        p.momentum += q * r * u[1];
        p.u.push(u);
    }
    p
}

fn folder(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rcfd-f1374-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn build(c: &Value) -> Simulation {
    Simulation::new(&Case::from_json(c).unwrap_or_else(|e| panic!("{e:?}"))).unwrap_or_else(|e| panic!("{e:?}"))
}

#[test]
fn k1_which_flow_and_the_end_of_a_run() {
    assert_eq!([2.9, 0.7, 0.0].map(flow_of), ["free jet", "between", "wall jet"]);
    let run = |seconds: f64, w: &dyn Fn(f64) -> f64, f: &dyn Fn(f64) -> f64| {
        let t: Vec<f64> = (0..(seconds * 100.0) as usize).map(|i| i as f64 / 100.0).collect();
        let x: Vec<f64> = t.iter().map(|t| f(*t)).collect();
        let w: Vec<f64> = t.iter().map(|t| w(*t)).collect();
        let still = vec![-1.4; t.len()];
        let both = [over(&x, &still, &w, 100), over(&still, &x, &w, 100)];
        assert_eq!(both[0], both[1]);
        both[0]
    };
    let free = |_: f64| 2.9;
    let wave = |t: f64| (TAU * 5.0 * t).sin();
    assert_eq!(run(2.0, &free, &|_| -2.5), Some("still"));
    assert_eq!(run(1.9, &free, &|_| -2.5), None);
    // what came before the last second does not count for `still`
    assert_eq!(run(3.0, &free, &|t| if t < 1.9 { 9.0 } else { -2.5 }), Some("still"));
    assert_eq!(run(3.0, &free, &wave), Some("repeats"));
    assert_eq!(run(3.0, &free, &|t| wave(t) + 0.1 * t), None);
    assert_eq!(run(3.0, &free, &|t| wave(t) * (-t).exp()), None);
    // the same pressures, but the jet went over to the wall
    assert_eq!(run(3.0, &|t| if t < 2.0 { 2.9 } else { 0.1 }, &wave), None);
}

#[test]
fn k2_a_body_that_stands_free() {
    let (dir, profile) = (folder("k2"), made_up());
    for (name, radius) in [("rest-body", 0.06), ("rest-disc", 0.1)] {
        let (c, patch, height) = in_time(name, &profile, &dir);
        let mut sim = build(&c);
        let m = &sim.geom.mesh;
        let around = |patch: &str| {
            let points = m.patch(patch).unwrap().faces().flat_map(|f| m.face_points(f).to_vec());
            points.map(|p| m.points()[p]).fold([0.0f64, 1.0, 0.0], |a, x| {
                [a[0].max(x[0].hypot(x[1])), a[1].min(x[2]), a[2].max(x[2])]
            })
        };
        let (exit, body, intake) = (around("exit"), around("body"), around("intake"));
        println!(
            "K2 {name}: exit {exit:?}, body {body:?}, intake {intake:?}, {} cells",
            m.n_cells()
        );
        assert!((body[0] - radius).abs() < 1.5e-3 && exit[0] >= fan_radii()[1] && exit[0] < 0.0602);
        assert!((exit[2] - BEHIND).abs() < 1e-9 && (intake[1] - (BEHIND - DEPTH)).abs() < 1e-9);
        let disc = |patch: &str| SLICES * rings(m, patch).area.iter().sum::<f64>();
        // two flat cells stand for the arc of the slice
        let part = (SLICE_DEG.to_radians() / 2.0).sin() / (SLICE_DEG.to_radians() / 2.0);
        let ring = PI * (exit[0].powi(2) - 1e-6) * part;
        assert!((disc("exit") / ring - 1.0).abs() < 1e-9 && (disc("intake") / ring - 1.0).abs() < 1e-9);
        sim.step();
        let (m, flux) = (&sim.geom.mesh, sim.flux());
        let through = |patch: &str| SLICES * m.patch(patch).unwrap().faces().map(|f| flux[f]).sum::<f64>();
        println!(
            "K2 {name}: out of the exit {:e}, into the intake {:e}",
            through("exit"),
            through("intake")
        );
        assert!((through("exit") / profile.flow + 1.0).abs() < 1e-9);
        assert!((through("intake") / profile.flow - 1.0).abs() < 1e-9);
        assert_eq!((patch, height), ("exit", BEHIND));
        assert!(!layer(m, height).is_empty());
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn k3_the_disturbance_and_the_swirl() {
    let (dir, profile) = (folder("k3"), made_up());
    let at_step = |name: &str, dt: f64, steps: usize| {
        let (mut c, patch, _) = in_time(name, &profile, &dir);
        c["solver"]["dt"] = json!(dt);
        let mut sim = build(&c);
        for _ in 0..steps {
            sim.step();
        }
        plane(&sim, &rings(&sim.geom.mesh, patch), 0.0, SLICES, RHO)
    };
    let worst = |a: &Plane, f: &dyn Fn([f64; 3]) -> [f64; 3], b: &Plane| {
        let d =
            a.u.iter()
                .zip(&b.u)
                .flat_map(|(a, b)| (0..3).map(move |i| (f(*b)[i] - a[i]).abs()));
        d.fold(0.0, f64::max)
    };
    let plain = at_step("rest", 1e-3, 1);
    let during = at_step("free", 1e-3, 1);
    let after = at_step("free", 0.11, 2);
    let more = at_step("rest-swirl-more", 1e-3, 1);
    // the body's jet is left alone at first, disturbed from 1.0 to 1.2 s, and left alone again
    let [body, before, turned, later] = [
        ("rest-body", 1),
        ("body-disturbed", 1),
        ("body-disturbed", 2),
        ("body-disturbed", 3),
    ]
    .map(|(name, steps)| at_step(name, 0.55, steps));
    let e = [
        worst(&before, &|u| u, &body),
        worst(&turned, &|u| [u[0] + u[2], u[1], u[2]], &body),
        worst(&later, &|u| u, &body),
        worst(&during, &|u| [u[0] + u[2], u[1], u[2]], &plain),
        worst(&after, &|u| u, &plain),
        worst(&more, &|u| [u[0], 1.1 * u[1], u[2]], &plain),
    ];
    println!("K3 {e:?}, flow {:e} {:e}", during.flow, plain.flow);
    assert!(e.iter().all(|e| *e < 1e-9));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn k4_the_cases_and_a_steady_start() {
    let (dir, profile) = (folder("k4"), made_up());
    for name in IN_TIME {
        let (c, _, _) = in_time(name, &profile, &dir);
        Case::from_json(&c).unwrap_or_else(|e| panic!("{name} {e:?}"));
    }
    let ring = rings(&ROOM.mesh(), "zmin");
    let (u, _) = lay(&profile, &ring, SLICES);
    let mut steady =
        Simulation::new(&Case::parse_toml(&ROOM.case(&ring.r, &u, profile.k, profile.omega)).unwrap()).unwrap();
    for _ in 0..3 {
        steady.step();
    }
    let file = dir.join("steady.rcfd");
    steady.save_restart(&file).unwrap();
    let mut sim = build(&in_time("wall", &profile, &dir).0);
    sim.restart_from(&file, RemapMethod::Gradient, None).unwrap();
    assert_eq!(sim.velocity().values, steady.velocity().values);
    sim.step();
    assert!(sim.failure().is_none());
    std::fs::remove_dir_all(dir).unwrap();
}

// ---------------------------------------------------------------- the runs

fn to_json(p: &Plane) -> Value {
    json!({
        "edge": p.edge, "r": p.r, "u": p.u, "p": p.p, "flow": p.flow, "momentum": p.momentum, "k": p.k, "omega": p.omega
    })
}

fn from_json(v: &Value) -> Plane {
    let of = |k: &str| v[k].clone();
    Plane {
        edge: serde_json::from_value(of("edge")).unwrap(),
        r: serde_json::from_value(of("r")).unwrap(),
        u: serde_json::from_value(of("u")).unwrap(),
        p: serde_json::from_value(of("p")).unwrap(),
        flow: v["flow"].as_f64().unwrap(),
        momentum: v["momentum"].as_f64().unwrap(),
        k: v["k"].as_f64().unwrap(),
        omega: v["omega"].as_f64().unwrap(),
    }
}

/// The mean of planes on the same rings.
fn mean_plane(all: &[Plane]) -> Plane {
    let n = all.len() as f64;
    let sum = |f: &dyn Fn(&Plane) -> f64| all.iter().map(f).sum::<f64>() / n;
    let mut m = all[0].clone();
    for i in 0..m.r.len() {
        m.p[i] = sum(&|p| p.p[i]);
        (0..3).for_each(|c| m.u[i][c] = sum(&|p| p.u[i][c]));
    }
    (m.flow, m.momentum) = (sum(&|p| p.flow), sum(&|p| p.momentum));
    (m.k, m.omega) = (sum(&|p| p.k), sum(&|p| p.omega));
    m
}

/// Mean pressure of a plane of the room on the part that the jet fills, and on the ring at its edge [Pa].
fn jet_pressure(p: &Plane) -> [f64; 2] {
    let last = p.edge.iter().rposition(|e| share(fan_radii(), *e) > 0.0).unwrap();
    [over_jet(&p.edge, |i| p.p[i]), p.p[last]]
}

struct Setup {
    out: PathBuf,
    end: Instant,
    most: Option<usize>,
}

impl Setup {
    /// Make the run `tag`, or read what it gave; `None` if the time ran out in it or it diverged. `given`: the pressure over the
    /// radius on the outlet of a passage.
    fn run(&self, tag: &str, case: &str, from: Option<&Path>, given: Option<(&[f64], &[f64])>) -> Option<Value> {
        let file = |e: &str| self.out.join(format!("{tag}.{e}"));
        if let Ok(done) = std::fs::read_to_string(file("json")) {
            return Some(serde_json::from_str(&done).unwrap());
        }
        std::fs::write(file("toml"), case).unwrap();
        let is_room = tag.starts_with("room");
        let mut sim = Simulation::new(&Case::parse_toml(case).unwrap()).unwrap_or_else(|e| panic!("{e:?}"));
        // a run that the time cut goes on from its own file
        let own = file("rcfd");
        if let Some(p) = own.exists().then_some(own.as_path()).or(from) {
            println!("START {tag} from {}", p.display());
            sim.restart_from(p, RemapMethod::Gradient, None).unwrap();
        }
        if let Some((r, p)) = given {
            give_pressure(&mut sim, "outlet", r, p, RHO);
        }
        println!("RUN {tag}: {} cells", sim.geom.n_cells());
        let (patch, rate, sectors) = if is_room {
            ("zmin", 0.0, SLICES)
        } else {
            ("outlet", OMEGA, PASSAGES)
        };
        let ring = rings(&sim.geom.mesh, patch);
        let most = self.most.unwrap_or(if is_room { 6000 } else { 4000 });
        let cz = inflow();
        let mut csv = String::from("iteration,res_u,res_p,continuity,a,b,c,imbalance,max_speed\n");
        let (mut res, mut series): (Vec<f64>, [Vec<f64>; 3]) = (vec![], Default::default());
        let mut seen: Vec<Plane> = vec![];
        let (t0, mut stop, mut imbalance) = (Instant::now(), "iterations", 0.0);
        let ends = |s: &[Vec<f64>; 3], res: &[f64], converged: bool| {
            if is_room {
                room_ends(&s[0], &s[1])
            } else {
                passage_ends(res, &s[0], &s[1], converged)
            }
        };
        for i in 1..=most {
            let st = sim.step();
            let u = &sim.simple_solver().unwrap().u.values;
            let speed = u.iter().map(|v| v[0].hypot(v[1]).hypot(v[2])).fold(0.0, f64::max);
            let now = plane(&sim, &ring, rate, sectors, RHO);
            let m = |k: &str| sim.monitors.last(k).unwrap_or(f64::NAN);
            // room: mean pressure of the jet, pressure at its edge, volume flow; passage: torque, static rise with the area mean at
            // the outlet (less that mean, it is the rise into the room), backflow
            let area: f64 = ring.area.iter().sum();
            let at_exit = now.p.iter().zip(&ring.area).map(|(p, a)| p * a).sum::<f64>() / area;
            let flux = sim.flux();
            let through = |patch: &str| -> f64 {
                let q = sim.geom.mesh.patch(patch).unwrap().faces().map(|f| flux[f]);
                q.sum::<f64>()
            };
            let values = if is_room {
                let [p, e] = jet_pressure(&now);
                imbalance = (through("zmin") + through("outer") + through("zmax")) / through("zmin").abs();
                [p, e, now.flow]
            } else {
                let q: f64 = ring.faces.iter().flatten().map(|f| (-flux[*f]).max(0.0)).sum();
                imbalance = (through("inlet") + through("outlet")) / through("inlet").abs();
                let into = -RHO * (m("p_in") + 0.5 * cz * cz);
                [
                    -PASSAGES * (m("m_blade") + m("m_hub")),
                    at_exit + into,
                    q * PASSAGES / now.flow,
                ]
            };
            let _ = writeln!(
                csv,
                "{i},{:e},{:e},{:e},{:e},{:e},{:e},{imbalance:e},{speed:e}",
                st.res_u, st.res_p, st.continuity, values[0], values[1], values[2]
            );
            res.push(st.res_u.max(st.res_p));
            series.iter_mut().zip(values).for_each(|(s, v)| s.push(v));
            if i % 10 == 0 {
                seen.push(now);
            }
            if i % 100 == 0 {
                println!(
                    "{tag} {i:5}: {:.5e} {:.4} {:.4}, u {:.2e} p {:.2e} c {:.2e}, speed {speed:.1} | {:.0} s",
                    values[0],
                    values[1],
                    values[2],
                    st.res_u,
                    st.res_p,
                    st.continuity,
                    t0.elapsed().as_secs_f64()
                );
            }
            // the air of a room starts at rest, and its first iterations are too fast
            let too_fast = speed > FASTEST && (i > 100 || !is_room);
            let finite = values
                .iter()
                .chain([&st.res_u, &st.res_p, &speed])
                .all(|x| x.is_finite());
            if !finite || too_fast || sim.steady_divergence().is_some() || sim.failure().is_some() {
                stop = "diverged";
                break;
            }
            if ends(&series, &res, st.done) {
                stop = "settled";
                break;
            }
            if Instant::now() > self.end {
                stop = "time";
                break;
            }
        }
        std::fs::write(file("csv"), &csv).unwrap();
        let n = res.len();
        let last = n.saturating_sub(WINDOW)..n;
        let verdict = match stop {
            "diverged" | "settled" => stop,
            _ => "not settled",
        };
        let part: Vec<&[f64]> = series.iter().map(|s| &s[last.clone()]).collect();
        let mean3: Vec<f64> = part.iter().map(|s| mean(s)).collect();
        let range3: Vec<f64> = part.iter().map(|s| range(s)).collect();
        println!(
            "VERDICT {tag} at {n}: {verdict}, stop {stop}; means {mean3:?}, ranges {range3:?}, residuals at most {:.2e}, balance {imbalance:.2e}, {:.0} s",
            largest(&res[last]),
            t0.elapsed().as_secs_f64()
        );
        if let Some(d) = sim.steady_divergence_message() {
            println!("GUARD {tag}: {d}");
        }
        sim.export_vtu(&self.out, tag).unwrap();
        if stop == "diverged" {
            return None;
        }
        sim.save_restart(&own).unwrap();
        if stop == "time" {
            return None;
        }
        let ahead = if is_room {
            forward(&sim, &layer(&sim.geom.mesh, 0.0))
        } else {
            f64::NAN
        };
        let plane = mean_plane(&seen[seen.len().saturating_sub(WINDOW / 10)..]);
        let done = json!({"tag": tag, "verdict": verdict, "n": n, "forward": ahead, "mean": mean3, "range": range3, "plane": to_json(&plane)});
        std::fs::write(file("json"), done.to_string()).unwrap();
        Some(done)
    }

    /// The room behind the plane `exit` of a passage.
    fn room(&self, tag: &str, name: &str, exit: &Plane, from: Option<&Path>) -> Option<Value> {
        let room = Room::of(name);
        let ring = rings(&room.mesh(), "zmin");
        let (u, factor) = lay(exit, &ring, SLICES);
        println!(
            "EXCHANGE {tag}: factors {factor:?} (E2), flow {:e} m^3/s, angular momentum {:e} N m, k {:.4}, omega {:.1}",
            exit.flow,
            RHO * exit.momentum,
            exit.k,
            exit.omega
        );
        let done = self.run(tag, &room.case(&ring.r, &u, exit.k, exit.omega), from, None)?;
        let [jet, edge] = jet_pressure(&from_json(&done["plane"]));
        println!("ROOM {tag}: mean pressure of the jet at the plane {jet:.4} Pa, at its edge {edge:.4} Pa");
        Some(done)
    }
}

/// Static rise into the room and torque of a passage run whose outlet has the pressure of the room.
fn into_room(run: &Value) -> [f64; 2] {
    let p = from_json(&run["plane"]);
    let area: Vec<f64> = p.edge.iter().map(|e| e[1] * e[1] - e[0] * e[0]).collect();
    let at_exit = p.p.iter().zip(&area).map(|(p, a)| p * a).sum::<f64>() / area.iter().sum::<f64>();
    let m = |i: usize| run["mean"][i].as_f64().unwrap();
    let out = [m(1) - at_exit, m(0)];
    println!(
        "RISE {}: into the room {:.4} Pa, at the exit plane {:.4} Pa, torque {:.6e} N m, backflow {:.4}",
        run["tag"],
        out[0],
        m(1),
        out[1],
        m(2)
    );
    out
}

fn read(path: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn list(v: &Value) -> Vec<f64> {
    serde_json::from_value(v.clone()).unwrap()
}
/// A run in time (ADR 1465).
fn run_in_time(s: &Setup, name: &str, start: &Path) {
    let last = read(&start.join("last.json"));
    let (c, patch, height) = in_time(name, &from_json(&last["profile"]), &s.out);
    let mut sim = build(&c);
    let from = match name {
        "free" => Some("room-7.rcfd"),
        "wall" => Some("room-rest.rcfd"),
        _ => None,
    };
    if let Some(f) = from {
        let how = sim.restart_from(&start.join(f), RemapMethod::Gradient, None).unwrap();
        println!("START {name} from {f}: {how}");
    }
    let dt = c["solver"]["dt"].as_f64().unwrap();
    let second = (1.0 / dt).round() as usize;
    // when the end is judged for the first time, in half seconds, and the longest run [s]
    let (first, longest) = match name {
        "rest-dt" => (4, 3),
        "body-disturbed" => (7, 6),
        _ => (4, 5),
    };
    let most = s.most.unwrap_or(longest * second);
    let ring = rings(&sim.geom.mesh, patch);
    let ahead = layer(&sim.geom.mesh, height);
    println!(
        "RUN {name}: {} cells, {most} steps of {dt} s at most",
        sim.geom.n_cells()
    );
    let open: Vec<usize> = ["zmin", "exit", "plate", "body", "intake", "outer", "zmax", "inner"]
        .iter()
        .filter_map(|p| sim.geom.mesh.patch(p))
        .flat_map(|p| p.faces())
        .collect();
    let (mut series, mut seen): ([Vec<f64>; 3], Vec<Plane>) = Default::default();
    let mut csv = String::from("time,jet,edge,forward,balance,max_speed\n");
    let (t0, mut stop, mut balance) = (Instant::now(), "not still", 0.0f64);
    for i in 1..=most {
        let st = sim.step();
        let now = plane(&sim, &ring, 0.0, SLICES, RHO);
        let [jet, edge] = jet_pressure(&now);
        let w = forward(&sim, &ahead);
        let flux = sim.flux();
        let off = SLICES * open.iter().map(|f| flux[*f]).sum::<f64>() / now.flow;
        balance = balance.max(off.abs());
        let u = &sim.velocity().values;
        let speed = u.iter().map(|v| v[0].hypot(v[1]).hypot(v[2])).fold(0.0, f64::max);
        let _ = writeln!(csv, "{:e},{jet:e},{edge:e},{w:e},{off:e},{speed:e}", i as f64 * dt);
        series.iter_mut().zip([jet, edge, w]).for_each(|(s, v)| s.push(v));
        if i % 10 == 0 {
            seen.push(now);
        }
        if i % (second / 20) == 0 || i == most {
            println!(
                "{name} {:.3} s: jet {jet:.4} edge {edge:.4} Pa, forward {w:.3} m/s, u {:.1e} p {:.1e}, speed {speed:.1} | {:.0} s",
                i as f64 * dt,
                st.res_u,
                st.res_p,
                t0.elapsed().as_secs_f64()
            );
        }
        if ![jet, edge, w, speed].iter().all(|x| x.is_finite())
            || (speed > FASTEST && i > 100)
            || sim.failure().is_some()
        {
            stop = "diverged";
            break;
        }
        if 2 * i >= first * second && i % (second / 2) == 0 {
            if let Some(how) = over(&series[0], &series[1], &series[2], second) {
                stop = how;
                break;
            }
        }
        if Instant::now() > s.end {
            stop = "cut";
            break;
        }
    }
    let n = series[0].len();
    let window = n.saturating_sub(second)..n;
    let of = |f: fn(&[f64]) -> f64| -> Vec<f64> { series.iter().map(|x| f(&x[window.clone()])).collect() };
    let (m, r) = (of(mean), of(range));
    println!(
        "VERDICT {name} at {:.3} s: {stop}, {}; last second: jet {:.4}, edge {:.4} Pa, forward {:.3} m/s; ranges {r:?}; balance {balance:.1e}, {:.0} s",
        n as f64 * dt,
        flow_of(m[2]),
        m[0],
        m[1],
        m[2],
        t0.elapsed().as_secs_f64()
    );
    std::fs::write(s.out.join(format!("{name}.csv")), &csv).unwrap();
    sim.export_vtu(&s.out, name).unwrap();
    if stop != "diverged" {
        let plane = mean_plane(&seen[seen.len().saturating_sub(second / 10)..]);
        let done = json!({"tag": name, "verdict": stop, "n": n, "mean": m, "range": r, "plane": to_json(&plane)});
        std::fs::write(s.out.join(format!("{name}.json")), done.to_string()).unwrap();
    }
}

/// The exchange of ADR 1435 in the wall jet, from `exit-6` and `room-rest`.
fn wall_chain(s: &Setup, start: &Path) {
    let last = read(&start.join("last.json"));
    let (r, mut held) = (list(&last["r"]), list(&last["held"]));
    let mut answer = from_json(&read(&start.join("room-rest.json"))["plane"]);
    let mut before = into_room(&read(&start.join(format!("exit-{START}.json"))));
    let (mut exit_file, mut room_file) = (start.join(format!("exit-{START}.rcfd")), start.join("room-rest.rcfd"));
    for k in 1..=ROUNDS {
        let next = relax(&held, &answer.p);
        let tag = format!("exit-w{k}");
        let Some(run) = s.run(&tag, &passage(), Some(&exit_file), Some((&r, &next))) else {
            return println!("CHAIN ends in {tag}");
        };
        if s.most.is_none() && run["verdict"] != "settled" && run["range"][1].as_f64().unwrap() > REST {
            return println!("CHAIN ends: the static rise of {tag} swings by itself, the passage is the cause");
        }
        let now = into_room(&run);
        exit_file = s.out.join(format!("{tag}.rcfd"));
        println!(
            "ROUND {k}: static rise into the room changes by {:.4} Pa, torque by {:.3} % (E1)",
            now[0] - before[0],
            100.0 * (now[1] / before[1] - 1.0)
        );
        let tag = format!("room-w{k}");
        let Some(room) = s.room(&tag, "room", &from_json(&run["plane"]), Some(&room_file)) else {
            return println!("CHAIN ends in {tag}");
        };
        room_file = s.out.join(format!("{tag}.rcfd"));
        answer = from_json(&room["plane"]);
        let difference = over_jet(&answer.edge, |i| (answer.p[i] - next[i]).abs());
        let ahead = room["forward"].as_f64().unwrap();
        println!(
            "ROUND {k}: the room answers {difference:.4} Pa away (E3), {ahead:.3} m/s forward, {}",
            flow_of(ahead)
        );
        if s.most.is_none() && ahead > FREE {
            return println!("CHAIN ends: the room of round {k} is a free jet");
        }
        if s.most.is_none() && room["range"][0].as_f64().unwrap() > REST {
            return println!("CHAIN ends: the pressure of {tag} swings by itself, the room is the cause");
        }
        if at_rest(before, now, difference) {
            return println!("CHAIN at rest after round {k} (E1, E3)");
        }
        (held, before) = (next, now);
    }
    println!("CHAIN not at rest after round {ROUNDS}");
}

/// One relaxed round of the passage towards the pressure behind the fan that stands free.
fn exit_body(s: &Setup, start: &Path) {
    let last = read(&start.join("last.json"));
    let (r, held) = (list(&last["r"]), list(&last["held"]));
    let answer = from_json(&read(&s.out.join("rest-body.json"))["plane"]);
    let on: Vec<f64> = r.iter().map(|r| at(&answer.r, &answer.p, *r)).collect();
    let from = start.join(format!("exit-{START}.rcfd"));
    let Some(run) = s.run("exit-body", &passage(), Some(&from), Some((&r, &relax(&held, &on)))) else {
        return println!("BODY ends in exit-body");
    };
    let (new, old) = (
        into_room(&run),
        into_room(&read(&start.join(format!("exit-{START}.json")))),
    );
    println!(
        "BODY: static rise into the room {:+.4} Pa, torque {:+.3} %, against exit-{START}",
        new[0] - old[0],
        100.0 * (new[1] / old[1] - 1.0)
    );
}

#[test]
#[ignore = "the flow runs of ADR 1465, chosen by the environment"]
fn run_fan_jets() {
    let env = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
    let name = env("F1374_RUN").expect("F1374_RUN");
    let minutes: f64 = env("F1374_MINUTES").map_or(1e6, |v| v.parse().unwrap());
    let s = Setup {
        out: PathBuf::from(env("F1374_OUT").expect("F1374_OUT")),
        end: Instant::now() + Duration::from_secs_f64(60.0 * minutes),
        most: env("F1374_MOST").map(|v| v.parse().unwrap()),
    };
    std::fs::create_dir_all(&s.out).unwrap();
    let start = PathBuf::from(env("F1374_START").expect("F1374_START"));
    match name.as_str() {
        "wall-chain" => wall_chain(&s, &start),
        "exit-body" => exit_body(&s, &start),
        n if IN_TIME.contains(&n) => run_in_time(&s, n, &start),
        n => panic!("unknown run {n}"),
    }
}

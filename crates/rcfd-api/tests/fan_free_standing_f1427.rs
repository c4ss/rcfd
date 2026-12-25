// ADR 1548: the record of this file, the primary ADR of its tests.
//! F-1427 (ADR 1548): the static rise of the small fan of ADR 1435 when it stands free, with the room in time. Three time steps and two
//! convection schemes say what the pressure behind the fan depends on; the exchange with the passage is brought to rest with a steady
//! room and with the time means of the room. No validation: no measured data of this fan exist. In the suite: the end of a run (K1), a
//! run that goes on from its own file (K2), which cause (K3), the cases (K4). Exchange, room and body are copied from
//! `fan_room_jets_f1374.rs` (ADR 1465).
//! The flow runs are one ignored test, `run_fan_free_standing`, that reads the environment:
//!
//! `F1427_TRACK` (`time`, `rest`, `scheme`, `more`, `low`, `fixed`, `steady`, `exchange`, `extra`, `last`), `F1427_START` (folder with `last.json` and `exit-6` of
//! the chain of ADR 1435), `F1427_OUT` (folder with what the tracks made so far; a run that the time cut goes on from there),
//! `F1427_MINUTES`, `F1427_MOST` (steps or iterations of a smoke run).
use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_fv::bc::{FixedValue, Profile};
use rcfd_fv::ddt::History;
use rcfd_fv::pimple::{PimpleState, StepInfo};
use rcfd_io::container::Container;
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
        "title": format!("rom_reference at {FLOW} m^3/s and 3000 rpm, one passage to the exit plane, mesh C (F-1427, not validated)"),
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

/// Cells over the radius and along the axis behind the fan, radius and length [m], and grading of the room of ADR 1435.
const NR: usize = 160;
const NZ: usize = 200;
const RADIUS: f64 = 0.3;
const LENGTH: f64 = 0.5;
const GRADING: f64 = 8.0;
/// Radius that splits the ring of cells at the edge of the jet from the next one, and depth of the frame [m].
const EDGE: f64 = 0.0599;
const DEPTH: f64 = 0.025;
/// Height of a cell and the room behind the intake of the body [m]. The jet's plane is at the height `BEHIND`.
const DZ: f64 = 0.0025;
const BEHIND: f64 = 0.2;

/// The room in which the round body of the fan stands free. Patches: `exit`, `intake`, `body`, and those of the annulus.
fn body_mesh() -> Mesh {
    let layers = (BEHIND / DZ).round() as usize;
    let (nz, length, angle) = (NZ + layers, LENGTH + BEHIND, SLICE_DEG.to_radians());
    let whole =
        gen::annulus_3d_sector(2, NR, nz, 1e-3, RADIUS, length, angle, gen::Grading::Expansion(GRADING)).unwrap();
    let c = whole.cell_centres();
    let pick = |from: f64, to: f64| -> Vec<usize> {
        (0..whole.n_cells())
            .filter(|i| c[*i][0].hypot(c[*i][1]) < EDGE && c[*i][2] > from && c[*i][2] < to)
            .collect()
    };
    let exit = pick(BEHIND - DZ, BEHIND);
    let intake = pick(BEHIND - DEPTH, BEHIND - DEPTH + DZ);
    let rest = pick(BEHIND - DEPTH, BEHIND);
    remove_cells(&whole, &[("exit", &exit), ("intake", &intake), ("body", &rest)]).unwrap()
}

/// Step [s], convection scheme and outer iterations of a run in time.
#[derive(Clone, Copy)]
struct Time {
    dt: f64,
    scheme: &'static str,
    outer: usize,
}

const fn upwind(dt: f64) -> Time {
    Time {
        dt,
        scheme: "upwind",
        outer: 3,
    }
}

const fn second_order(dt: f64) -> Time {
    Time {
        dt,
        scheme: "linear_upwind",
        outer: 3,
    }
}

/// The free-standing fan that blows the plane `exit` of a passage into the room, steady or in time; its mesh goes to a file in `out`.
/// With the two factors of `lay`.
fn room(exit: &Plane, time: Option<Time>, out: &Path) -> (Value, [f64; 2]) {
    let mesh = body_mesh();
    let ring = rings(&mesh, "exit");
    let (u, factors) = lay(exit, &ring, SLICES);
    let (table, speeds) = as_inflow(&ring.r, &u);
    // the patches of the body have faces on its side too: there the wall stands still
    let [ex, ey, ez] = speeds.map(|e| format!("if(z > {:?} [m], {e}, 0 [m/s])", BEHIND - 0.2 * DZ));
    // the air that the fan takes from the room, evenly over the ring of the passage
    let into = rings(&mesh, "intake");
    let part: Vec<f64> = into.edge.iter().map(|e| share(fan_radii(), *e)).collect();
    let area: f64 = part.iter().zip(&into.area).map(|(p, a)| SLICES * p * a).sum();
    let mut data = String::from("r [m], uz [m/s]\n");
    for (r, p) in into.r.iter().zip(&part) {
        let _ = writeln!(data, "{r:e}, {:e}", p * exit.flow / area);
    }
    let floor = BEHIND - DEPTH + 0.2 * DZ;
    let file = out.join("body.rcfdmesh");
    if !file.exists() {
        let native = NativeMesh {
            mesh: Some(mesh),
            ..Default::default()
        };
        write_file(&file, &native).unwrap();
    }
    let mut c = json!({
        "title": "the room around a fan that stands free, a slice about the axis at rest (F-1427, not validated)",
        "mesh": {"source": "file", "file": file.to_str().unwrap().replace('\\', "/")},
        "physics": {"nu": NU, "rho": RHO},
        "turbulence": {"model": "k_omega_sst", "k_initial": 0.01, "omega_initial": 100.0},
        "tables": {"exit": table, "intake": {"data": data, "inputs": ["r"], "extrapolation": "clamp"}},
        "boundaries": {
            "exit": {
                "velocity": "fixed", "velocity_expression_x": ex, "velocity_expression_y": ey, "velocity_expression_z": ez,
                "turbulence": "inlet", "turbulence_spec": "values", "k_value": exit.k, "omega_value": exit.omega
            },
            "intake": {
                "velocity": "fixed", "turbulence": "zero_gradient",
                "velocity_expression_z": format!("if(z < {floor:?} [m], intake_uz(sqrt(x*x+y*y)), 0 [m/s])")
            },
            "body": {"velocity": "fixed", "turbulence": "wall"},
            "inner": {"velocity": "fixed", "turbulence": "wall"},
            "outer": {"bc_kind": "opening"},
            "zmin": {"bc_kind": "pressure_outlet"},
            "zmax": {"bc_kind": "pressure_outlet"}
        },
        "solver": solver()
    });
    if let Some(t) = time {
        c["solver"] = json!({
            "algorithm": "pimple", "time_scheme": "bdf2", "dt": t.dt, "end_time": 1000.0, "n_outer": t.outer, "n_correctors": 2,
            "convection": t.scheme, "tolerance_u": 1e-9, "tolerance_p": 1e-9
        });
    }
    (c, factors)
}

// ---------------------------------------------------------------- the state of a run in time

/// Write the state of a run in time with `more` beside it: the program writes no restart file with these outlets.
fn save_state(sim: &mut Simulation, more: &Value, path: &Path) {
    let turbulence = sim.turbulence_model_mut().unwrap().restart_state().unwrap();
    let solver = sim.pimple_solver().unwrap();
    let s = solver.snapshot();
    let mut c = Container::new();
    c.put_f64s("u", &s.u.iter().flatten().copied().collect::<Vec<_>>());
    c.put_f64s("p", &s.p);
    c.put_f64s("phi", &s.phi);
    c.put_f64s("nu_face", solver.nu_face.as_ref().unwrap());
    // an opening takes its pressure from the speed at its faces of the step before (`Catalogue::refresh`)
    let (g, at_faces) = (&sim.geom, sim.velocity().boundary_values(&sim.geom));
    let outer = g.mesh.patch("outer").unwrap().faces();
    c.put_f64s(
        "u.outer",
        &outer.flat_map(|f| at_faces[f - g.n_internal]).collect::<Vec<_>>(),
    );
    let mut history = vec![];
    for (i, h) in s.hist_u.iter().chain([&s.phi_hist]).enumerate() {
        c.put_f64s(&format!("h{i}.old"), &h.old);
        for (name, v) in [("older", &h.older), ("oldest", &h.oldest)] {
            if let Some(v) = v {
                c.put_f64s(&format!("h{i}.{name}"), v);
            }
        }
        history.push(json!([h.dt_old, h.dt_older]));
    }
    for (name, v) in &turbulence {
        c.put_f64s(&format!("turb.{name}"), v);
    }
    let last = s.last.unwrap();
    c.put_f64s(
        "last",
        &[
            last.time,
            last.dt,
            last.courant,
            last.continuity,
            last.res_u,
            last.res_p,
        ],
    );
    let names: Vec<&String> = turbulence.iter().map(|t| &t.0).collect();
    let meta = json!({
        "step_no": s.step_no, "time": s.time, "history": history, "turbulence": names, "last": [last.step, last.p_iters], "more": more
    });
    c.put("meta", meta.to_string().into_bytes());
    let part = path.with_extension("part");
    c.write_file(&part).unwrap();
    std::fs::rename(&part, path).unwrap();
}

/// Give a new simulation on the same mesh the state of a file; gives what was written beside it.
fn load_state(sim: &mut Simulation, path: &Path) -> Value {
    let c = Container::read_file(path).unwrap();
    let meta: Value = serde_json::from_slice(c.get("meta").unwrap()).unwrap();
    let of = |name: &str| c.get_f64s(name).unwrap();
    let maybe = |name: String| c.get(&name).is_some().then(|| of(&name));
    let hist = |i: usize| History {
        old: of(&format!("h{i}.old")),
        older: maybe(format!("h{i}.older")),
        dt_old: meta["history"][i][0].as_f64(),
        oldest: maybe(format!("h{i}.oldest")),
        dt_older: meta["history"][i][1].as_f64(),
    };
    let (l, n) = (of("last"), |v: &Value| v.as_u64().unwrap() as usize);
    let state = PimpleState {
        u: of("u").chunks_exact(3).map(|v| [v[0], v[1], v[2]]).collect(),
        p: of("p"),
        phi: of("phi"),
        time: meta["time"].as_f64().unwrap(),
        step_no: n(&meta["step_no"]),
        hist_u: std::array::from_fn(hist),
        phi_hist: hist(3),
        last: Some(StepInfo {
            step: n(&meta["last"][0]),
            time: l[0],
            dt: l[1],
            courant: l[2],
            continuity: l[3],
            res_u: l[4],
            res_p: l[5],
            p_iters: n(&meta["last"][1]),
        }),
    };
    let names: Vec<String> = serde_json::from_value(meta["turbulence"].clone()).unwrap();
    let turbulence: Vec<(String, Vec<f64>)> = names
        .into_iter()
        .map(|n| (n.clone(), of(&format!("turb.{n}"))))
        .collect();
    let geom = sim.geom.clone();
    let model = sim.turbulence_model_mut().unwrap();
    model.restore_state(&turbulence).unwrap();
    let solver = sim.pimple_solver_mut().unwrap();
    solver.restore(&state).unwrap();
    solver.nu_face = Some(of("nu_face"));
    let faces = of("u.outer").chunks_exact(3).map(|v| [v[0], v[1], v[2]]).collect();
    solver
        .u
        .set_bc(&geom, "outer", Box::new(FixedValue(Profile::PerFace(faces))))
        .unwrap();
    meta["more"].clone()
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

/// *Repeats in the mean*: the means of both pressures over the last 2 s and over the 2 s before, in a shorter run over its two halves,
/// differ by at most `REST`, and the flow is the same.
fn repeats_in_the_mean(jet: &[f64], edge: &[f64], forward: &[f64], second: usize) -> bool {
    let n = jet.len();
    let w = (2 * second).min(n / 2);
    let two = |x: &[f64]| [mean(&x[n - 2 * w..n - w]), mean(&x[n - w..])];
    let [a, b] = two(forward);
    w > 0
        && flow_of(a) == flow_of(b)
        && [jet, edge].iter().all(|x| {
            let [a, b] = two(x);
            (a - b).abs() <= REST
        })
}

/// What makes the pressure of the jet depend on the step, from the means [Pa] of `t05/on`, `t025/on` and `t025`.
fn cause(t05_on: f64, t025_on: f64, t025: f64) -> &'static str {
    let same = |a: f64, b: f64| (a - b).abs() <= REST;
    match (same(t025_on, t05_on), same(t025, t025_on)) {
        (true, true) => "C1, a start-up that had not ended",
        (true, false) => "C2, two states, the start decides",
        (false, true) => "C3, the step",
        (false, false) => "C2 or C3, not told apart",
    }
}

/// The step of the chain in time, from the means of `t1`, if it has one, and `t05/on`.
fn step_of_the_chain(t1: Option<f64>, t05_on: f64) -> f64 {
    match t1 {
        Some(t1) if (t1 - t05_on).abs() <= REST => 1e-3,
        _ => 5e-4,
    }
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
    let d = std::env::temp_dir().join(format!("rcfd-f1427-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn build(c: &Value) -> Simulation {
    Simulation::new(&Case::from_json(c).unwrap_or_else(|e| panic!("{e:?}"))).unwrap_or_else(|e| panic!("{e:?}"))
}

#[test]
fn k1_the_end_of_a_run() {
    assert_eq!([2.9, 0.7, 0.0].map(flow_of), ["free jet", "between", "wall jet"]);
    let run = |seconds: f64, w: &dyn Fn(f64) -> f64, f: &dyn Fn(f64) -> f64| {
        let t: Vec<f64> = (0..(seconds * 100.0).round() as usize)
            .map(|i| i as f64 / 100.0)
            .collect();
        let x: Vec<f64> = t.iter().map(|t| f(*t)).collect();
        let w: Vec<f64> = t.iter().map(|t| w(*t)).collect();
        let still = vec![-0.5; t.len()];
        let both = [(&x, &still), (&still, &x)].map(|(j, e)| (over(j, e, &w, 100), repeats_in_the_mean(j, e, &w, 100)));
        assert_eq!(both[0], both[1]);
        both[0]
    };
    let free = |_: f64| 2.9;
    let wave = |t: f64| (TAU * 5.0 * t).sin();
    let fast = |t: f64| (TAU * 4.0 * t).sin();
    // two notes that do not fit into a second: irregular from one second to the next, the same in the mean
    let irregular = |t: f64| (TAU * 1.3 * t).sin() + (TAU * 3.1 * t).sin();
    assert_eq!(run(2.0, &free, &|_| -2.3), (Some("still"), true));
    assert_eq!(run(1.9, &free, &|_| -2.3).0, None);
    assert_eq!(run(4.0, &free, &wave), (Some("repeats"), true));
    assert_eq!(run(6.0, &free, &irregular), (None, true));
    // a drift, and a fall from one level to the other
    assert_eq!(run(4.0, &free, &|t| wave(t) - 0.25 * t), (None, false));
    assert!(!run(4.0, &free, &|t| if t < 2.5 { -0.1 } else { -2.3 + 0.2 * wave(t) }).1);
    // a short run is judged by its halves
    assert_eq!(
        run(2.5, &free, &|t| fast(t) + if t < 1.25 { 0.0 } else { 0.3 }),
        (None, true)
    );
    assert_eq!(
        run(2.5, &free, &|t| fast(t) + if t < 1.25 { 0.0 } else { 0.4 }),
        (None, false)
    );
    // the same pressures, but the jet went over to the wall
    assert_eq!(run(4.0, &|t| if t < 2.2 { 2.9 } else { 0.0 }, &wave), (None, false));
}

#[test]
fn k2_a_run_goes_on_from_its_own_file() {
    let (dir, profile) = (folder("k2"), made_up());
    let c = room(&profile, Some(upwind(5e-4)), &dir).0;
    let file = dir.join("a.state");
    let mut whole = build(&c);
    for i in 0..6 {
        if i == 3 {
            save_state(&mut whole, &json!({"n": 3}), &file);
        }
        whole.step();
    }
    let mut second = build(&c);
    assert_eq!(load_state(&mut second, &file), json!({"n": 3}));
    for _ in 0..3 {
        second.step();
    }
    let bits = |sim: &mut Simulation| {
        let turbulence = sim.turbulence_model_mut().unwrap().restart_state().unwrap();
        let s = sim.pimple_solver().unwrap().snapshot();
        let mut all: Vec<u64> = s.u.iter().flatten().map(|v| v.to_bits()).collect();
        all.extend(s.p.iter().chain(&s.phi).map(|v| v.to_bits()));
        all.extend(turbulence.iter().flat_map(|t| &t.1).map(|v| v.to_bits()));
        (s.step_no, s.time.to_bits(), all)
    };
    let (a, b) = (bits(&mut whole), bits(&mut second));
    let differ = a.2.iter().zip(&b.2).filter(|(a, b)| a != b).count();
    println!("K2 {} values, {differ} differ", a.2.len());
    assert!(a == b);
    // another step and another scheme from the same file
    for time in [upwind(1e-3), upwind(2.5e-4), second_order(5e-4)] {
        let mut other = build(&room(&profile, Some(time), &dir).0);
        load_state(&mut other, &file);
        let before = other.pimple_solver().unwrap().snapshot().time;
        other.step();
        assert!(other.failure().is_none());
        let step = other.pimple_solver().unwrap().snapshot().time - before;
        assert!((step / time.dt - 1.0).abs() < 1e-9, "{step}");
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn k3_which_cause_and_the_step_of_the_chain() {
    // t05/on, t025/on, t025
    assert!(cause(-2.3, -2.2, -2.4).starts_with("C1"));
    assert!(cause(-2.3, -2.2, -0.1).starts_with("C2,"));
    assert!(cause(-2.3, -0.1, -0.2).starts_with("C3"));
    assert!(cause(-2.3, -1.2, -0.1).starts_with("C2 or C3"));
    assert_eq!(step_of_the_chain(Some(-2.1), -2.3), 1e-3);
    assert_eq!(step_of_the_chain(Some(-1.9), -2.3), 5e-4);
    assert_eq!(step_of_the_chain(None, -2.3), 5e-4);
}

#[test]
fn k4_the_cases_and_the_steady_room() {
    let (dir, profile) = (folder("k4"), made_up());
    for t in [1e-3, 5e-4, 2.5e-4]
        .into_iter()
        .flat_map(|dt| [upwind(dt), second_order(dt)])
    {
        Case::from_json(&room(&profile, Some(t), &dir).0).unwrap_or_else(|e| panic!("{e:?}"));
    }
    Case::parse_toml(&passage()).unwrap_or_else(|e| panic!("{e:?}"));
    let mut sim = build(&room(&profile, None, &dir).0);
    sim.step();
    let flux = sim.flux();
    let through = |patch: &str| {
        let faces = sim.geom.mesh.patch(patch).unwrap().faces();
        SLICES * faces.map(|f| flux[f]).sum::<f64>() / profile.flow
    };
    println!("K4 exit {:e}, intake {:e}", through("exit"), through("intake"));
    assert!((through("exit") + 1.0).abs() < 1e-9 && (through("intake") - 1.0).abs() < 1e-9);
    assert!(!layer(&sim.geom.mesh, BEHIND).is_empty());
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

struct Setup {
    /// What ADR 1435 left, and what the tracks made so far.
    start: PathBuf,
    out: PathBuf,
    end: Instant,
    most: Option<usize>,
}

fn read(path: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))).unwrap()
}

fn list(v: &Value) -> Vec<f64> {
    serde_json::from_value(v.clone()).unwrap()
}

fn plane_of(run: &Value) -> Plane {
    from_json(&run["plane"])
}

/// Mean pressure of the jet of a run [Pa].
fn jet_of(run: &Value) -> f64 {
    run["mean"][0].as_f64().unwrap()
}

fn fastest(sim: &Simulation) -> f64 {
    let u = &sim.velocity().values;
    u.iter().map(|v| v[0].hypot(v[1]).hypot(v[2])).fold(0.0, f64::max)
}

/// The faces through which air can cross the edge of the room.
fn open_faces(m: &Mesh) -> Vec<usize> {
    let patches = ["exit", "intake", "body", "inner", "outer", "zmin", "zmax"];
    patches.iter().flat_map(|p| m.patch(p).unwrap().faces()).collect()
}

/// A run in time: its name, what it starts from, and the longest time [s].
struct InTime<'a> {
    tag: &'a str,
    time: Time,
    from: Option<PathBuf>,
    longest: f64,
}

impl Setup {
    fn file(&self, tag: &str, end: &str) -> PathBuf {
        self.out.join(format!("{tag}.{end}"))
    }

    /// What a run gave, if it is over.
    fn done(&self, tag: &str) -> Option<Value> {
        let f = self.file(tag, "json");
        f.exists().then(|| read(&f))
    }

    /// The state in which a run in time ended.
    fn state(&self, tag: &str) -> Option<PathBuf> {
        self.done(tag).map(|_| self.file(tag, "state"))
    }

    fn write(&self, tag: &str, done: &Value) {
        std::fs::write(self.file(tag, "json"), done.to_string()).unwrap();
    }

    /// `new`, but in a smoke run `old`: after a few steps the pressure of a room is that of its start, which stops a passage.
    fn gently(&self, old: &[f64], new: Vec<f64>) -> Vec<f64> {
        if self.most.is_some() {
            old.to_vec()
        } else {
            new
        }
    }

    fn last(&self) -> Value {
        read(&self.start.join("last.json"))
    }

    /// Make a steady run, or read what it gave; `None` if the time ran out in it or it diverged. `given`: the pressure over the
    /// radius on the outlet of a passage; without it the run is a room.
    fn steady(&self, tag: &str, case: Value, from: Option<&Path>, given: Option<(&[f64], &[f64])>) -> Option<Value> {
        if let Some(done) = self.done(tag) {
            return Some(done);
        }
        let mut sim = build(&case);
        // a run that the time cut goes on from its own file; one that diverged left its series only and is not made again
        let own = self.file(tag, "rcfd");
        if self.file(tag, "csv").exists() && !own.exists() {
            println!("RUN {tag} has diverged before");
            return None;
        }
        if let Some(p) = own.exists().then_some(own.as_path()).or(from) {
            println!("START {tag} from {}", p.display());
            sim.restart_from(p, RemapMethod::Gradient, None).unwrap();
        }
        if let Some((r, p)) = given {
            give_pressure(&mut sim, "outlet", r, p, RHO);
        }
        println!("RUN {tag}: {} cells", sim.geom.n_cells());
        let is_room = given.is_none();
        let (patch, rate, sectors) = if is_room {
            ("exit", 0.0, SLICES)
        } else {
            ("outlet", OMEGA, PASSAGES)
        };
        let ring = rings(&sim.geom.mesh, patch);
        let area: f64 = ring.area.iter().sum();
        let open = if is_room {
            open_faces(&sim.geom.mesh)
        } else {
            let of = |p| sim.geom.mesh.patch(p).unwrap().faces();
            of("inlet").chain(of("outlet")).collect()
        };
        let most = self.most.unwrap_or(if is_room { 6000 } else { 4000 });
        let cz = inflow();
        let mut csv = String::from("iteration,res_u,res_p,continuity,a,b,c,imbalance,max_speed\n");
        let (mut res, mut series): (Vec<f64>, [Vec<f64>; 3]) = (vec![], Default::default());
        let mut seen: Vec<Plane> = vec![];
        let (t0, mut stop, mut imbalance) = (Instant::now(), "iterations", 0.0);
        for i in 1..=most {
            let st = sim.step();
            let speed = fastest(&sim);
            let now = plane(&sim, &ring, rate, sectors, RHO);
            let m = |k: &str| sim.monitors.last(k).unwrap_or(f64::NAN);
            let flux = sim.flux();
            imbalance = sectors * open.iter().map(|f| flux[*f]).sum::<f64>() / now.flow;
            // room: mean pressure of the jet, pressure at its edge, volume flow; passage: torque, static rise with the area mean at
            // the outlet (less that mean, it is the rise into the room), backflow
            let values = if is_room {
                let [p, e] = jet_pressure(&now);
                [p, e, now.flow]
            } else {
                let at_exit = now.p.iter().zip(&ring.area).map(|(p, a)| p * a).sum::<f64>() / area;
                let q: f64 = ring.faces.iter().flatten().map(|f| (-flux[*f]).max(0.0)).sum();
                [
                    -PASSAGES * (m("m_blade") + m("m_hub")),
                    at_exit - RHO * (m("p_in") + 0.5 * cz * cz),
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
            if i % 10 == 0 || i == most {
                seen.push(now);
            }
            if i % 200 == 0 {
                println!(
                    "{tag} {i:5}: {:.5e} {:.4} {:.4}, u {:.2e} p {:.2e}, speed {speed:.1} | {:.0} s",
                    values[0],
                    values[1],
                    values[2],
                    st.res_u,
                    st.res_p,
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
            let ends = if is_room {
                room_ends(&series[0], &series[1])
            } else {
                passage_ends(&res, &series[0], &series[1], st.done)
            };
            if ends {
                stop = "settled";
                break;
            }
            if Instant::now() > self.end {
                stop = "time";
                break;
            }
        }
        std::fs::write(self.file(tag, "csv"), &csv).unwrap();
        let n = res.len();
        let last = n.saturating_sub(WINDOW)..n;
        let verdict = match stop {
            "diverged" | "settled" => stop,
            _ => "not settled",
        };
        let of = |f: fn(&[f64]) -> f64| -> Vec<f64> { series.iter().map(|s| f(&s[last.clone()])).collect() };
        let (m, r) = (of(mean), of(range));
        println!(
            "VERDICT {tag} at {n}: {verdict}, stop {stop}; means {m:?}, ranges {r:?}, residuals at most {:.2e}, balance {imbalance:.2e}, {:.0} s",
            largest(&res[last.clone()]),
            t0.elapsed().as_secs_f64()
        );
        if stop == "diverged" {
            return None;
        }
        sim.save_restart(&own).unwrap();
        if stop == "time" {
            return None;
        }
        let ahead = if is_room {
            forward(&sim, &layer(&sim.geom.mesh, BEHIND))
        } else {
            f64::NAN
        };
        let plane = mean_plane(&seen[seen.len().saturating_sub(WINDOW / 10)..]);
        let done = json!({"tag": tag, "verdict": verdict, "n": n, "forward": ahead, "mean": m, "range": r, "plane": to_json(&plane)});
        self.write(tag, &done);
        Some(done)
    }

    /// Make a run in time behind the plane `exit` of a passage, or go on with it, or read what it gave; `None` if the time ran out
    /// in it or it diverged. Its state is in a file every 20 minutes and at its end.
    fn in_time(&self, run: InTime, exit: &Plane) -> Option<Value> {
        let InTime {
            tag,
            time,
            from,
            longest,
        } = run;
        if let Some(done) = self.done(tag) {
            return Some(done);
        }
        let (c, factors) = room(exit, Some(time), &self.out);
        println!("EXCHANGE {tag}: factors {factors:?} (E2), flow {:e} m^3/s", exit.flow);
        let mut sim = build(&c);
        let own = self.file(tag, "state");
        let (mut series, mut seen): ([Vec<f64>; 3], Vec<Plane>) = Default::default();
        let (mut balance, mut spent) = (0.0f64, 0.0);
        if own.exists() {
            let more = load_state(&mut sim, &own);
            series = serde_json::from_value(more["series"].clone()).unwrap();
            seen = more["seen"].as_array().unwrap().iter().map(from_json).collect();
            (balance, spent) = (more["balance"].as_f64().unwrap(), more["spent"].as_f64().unwrap());
            println!("START {tag} goes on after {} steps", series[0].len());
        } else if let Some(from) = from {
            load_state(&mut sim, &from);
            println!("START {tag} from {}", from.display());
        } else {
            println!("START {tag} from still air");
        }
        let second = (1.0 / time.dt).round() as usize;
        let most = self.most.unwrap_or((longest * second as f64).round() as usize);
        let ring = rings(&sim.geom.mesh, "exit");
        let (ahead, open) = (layer(&sim.geom.mesh, BEHIND), open_faces(&sim.geom.mesh));
        println!(
            "RUN {tag}: {} cells, {most} steps of {} s at most, {}, {} outer iterations",
            sim.geom.n_cells(),
            time.dt,
            time.scheme,
            time.outer
        );
        let (t0, mut stop, mut saved) = (Instant::now(), "not still", Instant::now());
        for i in series[0].len() + 1..=most {
            let st = sim.step();
            let now = plane(&sim, &ring, 0.0, SLICES, RHO);
            let [jet, edge] = jet_pressure(&now);
            let w = forward(&sim, &ahead);
            let flux = sim.flux();
            balance = balance.max((SLICES * open.iter().map(|f| flux[*f]).sum::<f64>() / now.flow).abs());
            let speed = fastest(&sim);
            series.iter_mut().zip([jet, edge, w]).for_each(|(s, v)| s.push(v));
            if i % 10 == 0 || i == most {
                seen.push(now);
                // no mean goes further back than 2 s
                if seen.len() > second / 5 {
                    seen.remove(0);
                }
            }
            if i % (second / 20) == 0 || i == most {
                println!(
                    "{tag} {:.3} s: jet {jet:.4} edge {edge:.4} Pa, forward {w:.3} m/s, u {:.1e} p {:.1e}, speed {speed:.1} | {:.0} s",
                    i as f64 * time.dt,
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
            if i % (second / 2) == 0 {
                let [j, e, w] = &series;
                if let Some(how) = over(j, e, w, second) {
                    stop = how;
                    break;
                }
                // an irregular run ends by its mean; an even one only at its longest time
                let four = time.scheme != "upwind" && i >= 4 * second;
                if (four || i == most) && repeats_in_the_mean(j, e, w, second) {
                    stop = "repeats in the mean";
                    break;
                }
            }
            let cut = Instant::now() > self.end;
            if cut || saved.elapsed() > Duration::from_secs(1200) {
                let more = json!({
                    "series": series, "seen": seen.iter().map(to_json).collect::<Vec<_>>(), "balance": balance,
                    "spent": spent + t0.elapsed().as_secs_f64()
                });
                save_state(&mut sim, &more, &own);
                saved = Instant::now();
            }
            if cut {
                println!("CUT {tag} after {i} steps, its state is in a file");
                return None;
            }
        }
        spent += t0.elapsed().as_secs_f64();
        let n = series[0].len();
        // the last second; for an irregular run the last two, or the last half
        let w = if stop == "repeats in the mean" {
            (2 * second).min(n / 2)
        } else {
            second.min(n)
        };
        let of = |f: fn(&[f64]) -> f64| -> Vec<f64> { series.iter().map(|x| f(&x[n - w..])).collect() };
        let (m, r) = (of(mean), of(range));
        println!(
            "VERDICT {tag} at {:.3} s: {stop}, {}; last {:.2} s: jet {:.4}, edge {:.4} Pa, forward {:.3} m/s; ranges {r:?}; balance {balance:.1e}, {spent:.0} s",
            n as f64 * time.dt,
            flow_of(m[2]),
            w as f64 * time.dt,
            m[0],
            m[1],
            m[2],
        );
        let mut csv = String::from("time,jet,edge,forward\n");
        for i in 0..n {
            let t = (i + 1) as f64 * time.dt;
            let _ = writeln!(csv, "{t:e},{:e},{:e},{:e}", series[0][i], series[1][i], series[2][i]);
        }
        std::fs::write(self.file(tag, "csv"), &csv).unwrap();
        if stop == "diverged" {
            return None;
        }
        save_state(&mut sim, &json!({}), &own);
        sim.export_vtu(&self.out, tag).unwrap();
        let plane = mean_plane(&seen[seen.len().saturating_sub((w / 10).max(1))..]);
        let done = json!({
            "tag": tag, "verdict": stop, "n": n, "dt": time.dt, "forward": m[2], "mean": m, "range": r, "balance": balance,
            "plane": to_json(&plane)
        });
        self.write(tag, &done);
        Some(done)
    }

    /// The exchange of ADR 1435: passage and room in turn from the first answer on, `names` for the two. Gives, once it has ended, the
    /// pressure that the last passage held and how it ended.
    fn chain(
        &self,
        names: [&str; 2],
        first: First,
        answer: &mut dyn FnMut(&str, &Plane, &str) -> Option<Value>,
    ) -> Option<Value> {
        let First {
            r,
            mut held,
            exit,
            mut exit_file,
            room,
        } = first;
        let (mut before, mut room_tag, mut reply) = (into_room(&exit), format!("{}0", names[1]), room);
        let rounds = if self.most.is_some() { 1 } else { ROUNDS };
        let mut how = "not at rest";
        let mut round = 0;
        while round < rounds {
            round += 1;
            let p = plane_of(&reply);
            let on: Vec<f64> = r.iter().map(|r| at(&p.r, &p.p, *r)).collect();
            let next = self.gently(&held, relax(&held, &on));
            let tag = format!("{}{round}", names[0]);
            let run = self.steady(&tag, passage_case(), Some(&exit_file), Some((&r, &next)))?;
            let now = into_room(&run);
            exit_file = self.file(&tag, "rcfd");
            println!(
                "ROUND {tag}: static rise into the room changes by {:.4} Pa, torque by {:.3} % (E1)",
                now[0] - before[0],
                100.0 * (now[1] / before[1] - 1.0)
            );
            let next_room = format!("{}{round}", names[1]);
            let Some(new) = answer(&next_room, &plane_of(&run), &room_tag) else {
                if Instant::now() > self.end {
                    return None;
                }
                (held, before) = (next, now);
                how = "a room diverged";
                break;
            };
            reply = new;
            room_tag = next_room;
            let p = plane_of(&reply);
            let difference = over_jet(&p.edge, |i| (p.p[i] - at(&r, &next, p.r[i])).abs());
            let ahead = reply["forward"].as_f64().unwrap();
            println!(
                "ROUND {tag}: the room answers {difference:.4} Pa away (E3), jet {:.4}, edge {:.4} Pa, {ahead:.3} m/s forward, {}, {}",
                jet_of(&reply),
                reply["mean"][1].as_f64().unwrap(),
                flow_of(ahead),
                reply["verdict"]
            );
            let rest = at_rest(before, now, difference);
            (held, before) = (next, now);
            if reply["steady"] == true && reply["range"][0].as_f64().unwrap() > REST {
                how = "the room swings by itself";
                break;
            }
            if self.most.is_none() && reply["verdict"] == "not still" {
                how = "a room in time did not end";
                break;
            }
            if rest {
                how = "at rest";
                break;
            }
        }
        println!("CHAIN {}: {how} after round {round}", names[0]);
        Some(json!({"how": how, "round": round, "r": r, "held": held, "rise": before}))
    }
}

/// What a chain starts from: the pressure `held` over the radii `r` by the passage run `exit`, its file, and the room's answer to it.
struct First {
    r: Vec<f64>,
    held: Vec<f64>,
    exit: Value,
    exit_file: PathBuf,
    room: Value,
}

fn passage_case() -> Value {
    Case::parse_toml(&passage()).unwrap().tree.to_json()
}

/// The steady exchange, from the last round of ADR 1435.
fn steady_track(s: &Setup) -> Option<()> {
    if s.done("steady").is_some() {
        return Some(());
    }
    let last = s.last();
    let mut answer = |tag: &str, exit: &Plane, from: &str| {
        let (c, factors) = room(exit, None, &s.out);
        println!("EXCHANGE {tag}: factors {factors:?} (E2), flow {:e} m^3/s", exit.flow);
        let from = (!from.is_empty()).then(|| s.file(from, "rcfd"));
        let mut done = s.steady(tag, c, from.as_deref(), None)?;
        done["steady"] = json!(true);
        Some(done)
    };
    let first = answer("body-s0", &from_json(&last["profile"]), "")?;
    let start = First {
        r: list(&last["r"]),
        held: list(&last["held"]),
        exit: read(&s.start.join(format!("exit-{START}.json"))),
        exit_file: s.start.join(format!("exit-{START}.rcfd")),
        room: first,
    };
    let done = s.chain(["exit-s", "body-s"], start, &mut answer)?;
    s.write("steady", &done);
    Some(())
}

/// The exchange with the room in time, from the last round of the steady one.
fn exchange_track(s: &Setup) -> Option<()> {
    if s.done("exchange").is_some() {
        return Some(());
    }
    let steady = s.done("steady").expect("the steady exchange comes first");
    let exit_tag = format!("exit-s{}", steady["round"]);
    // ADR 1548, amendment 4
    let on = s.done("t05-more").expect("t05-more comes first");
    if s.most.is_none() && !["still", "repeats"].contains(&on["verdict"].as_str().unwrap()) {
        println!("CHAIN in time is left out: t05-more is {}", on["verdict"]);
        return Some(());
    }
    let dt = step_of_the_chain(s.done("t1").as_ref().map(jet_of), jet_of(&on));
    println!("CHAIN in time from {exit_tag}, step {dt} s");
    let mut answer = |tag: &str, exit: &Plane, from: &str| {
        let from = if from.is_empty() { "t05-more" } else { from };
        let run = InTime {
            tag,
            time: upwind(dt),
            from: s.state(from),
            longest: 3.0,
        };
        s.in_time(run, exit)
    };
    let exit = s.done(&exit_tag).unwrap();
    let first = answer("time-0", &plane_of(&exit), "")?;
    let start = First {
        r: list(&steady["r"]),
        held: list(&steady["held"]),
        exit_file: s.file(&exit_tag, "rcfd"),
        exit,
        room: first,
    };
    let mut done = s.chain(["exit-t", "time-"], start, &mut answer)?;
    done["dt"] = json!(dt);
    s.write("exchange", &done);
    Some(())
}

/// The passage brought to rest against one answer, the mean of `t05-more` (ADR 1548, amendment 4).
fn fixed_track(s: &Setup) -> Option<()> {
    if s.done("fixed").is_some() {
        return Some(());
    }
    let last = s.last();
    let room = s.done("t05-more").expect("t05-more comes first");
    let start = First {
        r: list(&last["r"]),
        held: list(&last["held"]),
        exit: read(&s.start.join(format!("exit-{START}.json"))),
        exit_file: s.start.join(format!("exit-{START}.rcfd")),
        room: room.clone(),
    };
    let done = s.chain(["exit-f", "fixed-"], start, &mut |_, _, _| {
        let mut same = room.clone();
        same["verdict"] = json!("the same answer");
        Some(same)
    })?;
    s.write("fixed", &done);
    Some(())
}

/// Mean pressure of the jet of `rest/body` [Pa] (ADR 1465): 0.5 ms from still air, it repeats.
const REST_BODY: f64 = -2.2808;

/// Which cause it is, and `t025-outer` where it is asked for.
fn extra_track(s: &Setup) -> Option<()> {
    let [on05, on025, rest025] =
        ["t05-on", "t025-on", "t025"].map(|t| s.done(t).unwrap_or_else(|| panic!("{t} first")));
    let [a, b, c] = [&on05, &on025, &rest025].map(jet_of);
    println!(
        "CAUSE t05/on {a:.4}, t025/on {b:.4}, t025 {c:.4} Pa: {}",
        cause(a, b, c)
    );
    let profile = from_json(&s.last()["profile"]);
    let make = |tag: &str, time: Time, from: &str, longest: f64| {
        let from = s.state(from);
        s.in_time(
            InTime {
                tag,
                time,
                from,
                longest,
            },
            &profile,
        )
    };
    // ADR 1548, amendment 3: only if the two runs with 0.25 ms end at one level, and it is not that of `rest/body` of ADR 1465
    let one_level = (c - b).abs() <= REST && (b - REST_BODY).abs() > REST;
    if one_level || s.most.is_some() {
        let time = Time {
            outer: 6,
            ..upwind(2.5e-4)
        };
        make("t025-outer", time, "t05-on", 1.0)?;
    }
    Some(())
}

/// The passage with the pressure of the exchange in time at rest and what another step, another scheme, or a steady room adds to it.
fn last_track(s: &Setup) -> Option<()> {
    let get = |t: &str| s.done(t).unwrap_or_else(|| panic!("{t} comes first"));
    let steady = get("steady");
    // ADR 1548, amendment 4: the exchange in time, or the passage at rest against one answer
    let (name, chain) = match s.done("exchange") {
        Some(c) if c["how"] == "at rest" => ("exit-t", c),
        _ => ("exit-f", get("fixed")),
    };
    println!("LAST from {name}{}", chain["round"]);
    let (r, held) = (list(&chain["r"]), list(&chain["held"]));
    let base = list(&chain["rise"]);
    let from = s.file(&format!("{name}{}", chain["round"]), "rcfd");
    let mut sum = 0.0;
    let mut shifts = vec![
        ("exit-step", "t025".to_string(), "t05-more".to_string()),
        ("exit-scheme", "s05-low".into(), "t05-more".into()),
    ];
    if steady["how"] != "at rest" {
        // ADR 1548, amendment 2: the last steady room that ended, and the room in time at its profile
        let round = steady["round"].as_u64().unwrap();
        let pair = if steady["how"] == "a room diverged" {
            assert_eq!(round, 1, "no room in time has the profile of a later round");
            ("body-s0".to_string(), "t05-more".to_string())
        } else {
            (format!("body-s{round}"), "time-0".to_string())
        };
        shifts.push(("exit-steady", pair.0, pair.1));
    }
    for (tag, a, b) in shifts {
        let (pa, pb) = (plane_of(&get(&a)), plane_of(&get(&b)));
        let with: Vec<f64> = r
            .iter()
            .zip(&held)
            .map(|(r, h)| h + at(&pa.r, &pa.p, *r) - at(&pb.r, &pb.p, *r))
            .collect();
        let with = s.gently(&held, with);
        let run = s.steady(tag, passage_case(), Some(&from), Some((&r, &with)))?;
        let now = into_room(&run);
        println!(
            "SHIFT {tag} ({a} less {b}): rise {:+.4} Pa, torque {:+.3} %",
            now[0] - base[0],
            100.0 * (now[1] / base[1] - 1.0)
        );
        if tag != "exit-steady" {
            sum += (now[0] - base[0]).abs();
        }
    }
    println!(
        "ANSWER rise {:.4} Pa in time ({}), {:.4} Pa steady ({}); step and scheme together {sum:.4} Pa",
        base[0],
        chain["how"],
        steady["rise"][0].as_f64().unwrap(),
        steady["how"]
    );
    Some(())
}

/// Runs in time one after the other, each from the end of the one before.
fn row_track(s: &Setup, runs: &[(&'static str, Time, Option<&str>, f64)]) -> Option<()> {
    let profile = from_json(&s.last()["profile"]);
    for (tag, time, from, longest) in runs {
        // a run whose forerunner diverged starts from still air; a diverged run has left its series
        if let Some(f) = from {
            assert!(s.file(f, "csv").exists(), "{f} comes first");
        }
        let from = from.and_then(|f| s.state(f));
        let run = InTime {
            tag,
            time: *time,
            from,
            longest: *longest,
        };
        if s.in_time(run, &profile).is_none() && Instant::now() > s.end {
            return None;
        }
    }
    Some(())
}

#[test]
#[ignore = "the flow runs of ADR 1548, chosen by the environment"]
fn run_fan_free_standing() {
    let env = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
    let minutes: f64 = env("F1427_MINUTES").map_or(1e6, |v| v.parse().unwrap());
    let s = Setup {
        start: PathBuf::from(env("F1427_START").expect("F1427_START")),
        out: PathBuf::from(env("F1427_OUT").expect("F1427_OUT")),
        end: Instant::now() + Duration::from_secs_f64(60.0 * minutes),
        most: env("F1427_MOST").map(|v| v.parse().unwrap()),
    };
    std::fs::create_dir_all(&s.out).unwrap();
    let track = env("F1427_TRACK").expect("F1427_TRACK");
    let over = match track.as_str() {
        "time" => row_track(
            &s,
            &[
                ("t1", upwind(1e-3), None, 6.0),
                ("t05-on", upwind(5e-4), Some("t1"), 3.0),
                ("t025-on", upwind(2.5e-4), Some("t05-on"), 2.5),
            ],
        ),
        "rest" => row_track(&s, &[("t025", upwind(2.5e-4), None, 5.0)]),
        "scheme" => row_track(
            &s,
            &[
                ("s1", second_order(1e-3), Some("t1"), 6.0),
                ("s05", second_order(5e-4), Some("s1"), 5.0),
                ("s025", second_order(2.5e-4), Some("s05"), 4.0),
            ],
        ),
        // ADR 1548, amendment 4
        "more" => row_track(&s, &[("t05-more", upwind(5e-4), Some("t05-on"), 4.0)]),
        "fixed" => fixed_track(&s),
        // ADR 1548, amendment 3: in place of `scheme`
        "low" => row_track(&s, &[("s05-low", second_order(5e-4), Some("t05-more"), 5.0)]),
        "steady" => steady_track(&s),
        "exchange" => exchange_track(&s),
        "extra" => extra_track(&s),
        "last" => last_track(&s),
        t => panic!("unknown track {t}"),
    };
    println!(
        "TRACK {track}: {}",
        if over.is_some() { "over" } else { "cut or ended early" }
    );
}

// ADR 1435: the record of this file, the primary ADR of its tests.
//! F-1356 (ADR 1435): the exchange of ADR 1413 between the passage of the small fan and a room at rest, continued from its last state
//! until it stands still. New against ADR 1413: the axial speed that goes to the room is the volume flux of the ring, the relaxation is
//! 1/3, and no mean holds the start of a run. No validation: no measured data of this fan exist. In the suite: the exchange on a free
//! vortex (X1), the flux with backflow (N1), the ends of the runs (N2), the rounds (N3), the cases (N4).
//! The flow runs are one ignored test, `run_fan_room`, that reads the environment:
//!
//! `F1356_RUN` (`chain`, `fine`, `fine-free`, `rest`), `F1356_START` (folder with the files of ADR 1413), `F1356_OUT` (folder; a chain goes on
//! from what it finds there, the others need what the chain left there), `F1356_MINUTES`, `F1356_MOST` (iterations of a smoke run).
use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_fv::bc::{FixedValue, Profile};
use rcfd_mesh::fan::Station;
use rcfd_mesh::fan_design::ComputerFan;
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
/// The last round of ADR 1413, and the last one allowed here.
const START: usize = 4;
const LAST: usize = 12;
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
            "room/fine" => Room {
                nr: 240,
                nz: 300,
                ..ROOM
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
            "title": "the room behind the fan, a slice about the axis at rest (F-1356, not validated)",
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

/// Root mean square over the jet of the difference of two lists on the same rings.
fn rms(edge: &[[f64; 2]], a: &[f64], b: &[f64]) -> f64 {
    over_jet(edge, |i| (a[i] - b[i]).powi(2)).sqrt()
}

// ---------------------------------------------------------------- tests

const UP: [usize; 3] = [16, 32, 6];
const DOWN: [usize; 3] = [2, 50, 8];
const RI: f64 = 0.5;
const RO: f64 = 1.0;
const GAMMA: f64 = 0.4;
/// A level of the pressure that nothing but the far end of the downstream part knows [Pa].
const LEVEL: f64 = 7.0;

fn vortex_p(r: f64) -> f64 {
    LEVEL - 0.5 * RHO * GAMMA * GAMMA / (r * r)
}

/// One part of the duct of X1: `far` at one end, the exchange at the other.
fn duct(cells: [usize; 3], angle: f64, rate: f64, mut boundaries: Value, table: Value) -> Simulation {
    let r2 = "(x*x+y*y)";
    for w in ["inner", "outer"] {
        boundaries[w] = json!({
            "velocity": "fixed", "velocity_expression_x": format!("-(0.4 [m^2/s]/{r2} - {rate:?} [1/s])*y"),
            "velocity_expression_y": format!("(0.4 [m^2/s]/{r2} - {rate:?} [1/s])*x"), "velocity_expression_z": "1 [m/s]"
        });
    }
    let mut c = json!({
        "mesh": {
            "source": "generator", "generator": "annulus_3d_sector", "nx": cells[0], "ny": cells[1], "nz": cells[2], "r_in": RI,
            "r_out": RO, "lz": 0.4, "sector_angle": angle
        },
        "physics": {"nu": 0.02, "rho": RHO},
        "initial": {"velocity": [0.0, 0.0, 1.0]},
        "boundaries": boundaries,
        "solver": {
            "algorithm": "simplec", "convection": "linear_upwind", "max_iterations": 3000, "tolerance_u": 1e-9, "tolerance_p": 1e-9
        }
    });
    if rate != 0.0 {
        c["sources"] = json!({"frame": {
            "type": "rotating_frame", "rotation_axis": [0.0, 0.0, 1.0], "angular_velocity": rate, "centrifugal": true
        }});
    }
    if !table.is_null() {
        c["tables"] = json!({"exit": table});
    }
    Simulation::new(&Case::from_json(&c).unwrap_or_else(|e| panic!("{e:?}"))).unwrap_or_else(|e| panic!("{e:?}"))
}

/// The largest error of the swirl and of the axial speed as a share of the largest speed, and of the pressure as a share of the
/// difference between the cylinders.
fn errors(s: &Plane) -> [f64; 3] {
    let speed = 1f64.hypot(GAMMA / RI);
    let head = vortex_p(RO) - vortex_p(RI);
    let worst = |f: &dyn Fn(usize) -> f64| (0..s.r.len()).map(|i| f(i).abs()).fold(0.0, f64::max);
    [
        worst(&|i| s.u[i][0].hypot(s.u[i][1] - GAMMA / s.r[i]) / speed),
        worst(&|i| (s.u[i][2] - 1.0) / speed),
        worst(&|i| (s.p[i] - vortex_p(s.r[i])) / head),
    ]
}

#[test]
fn x1_a_free_vortex_crosses_the_plane() {
    const RATE: f64 = 1.0;
    let g = gen::Grading::Uniform;
    let below = gen::annulus_3d_sector(DOWN[0], DOWN[1], DOWN[2], RI, RO, 0.4, SLICE_DEG.to_radians(), g).unwrap();
    let ring = rings(&below, "zmin");
    let hub = vortex_p(rings(&below, "zmax").r[0]);
    let mut given: Option<Vec<f64>> = None;
    let mut last = None;
    for round in 1..=3 {
        let inlet = json!({
            "velocity": "fixed", "velocity_expression_x": format!("-(0.4 [m^2/s]/(x*x+y*y) - {RATE:?} [1/s])*y"),
            "velocity_expression_y": format!("(0.4 [m^2/s]/(x*x+y*y) - {RATE:?} [1/s])*x"), "velocity_expression_z": "1 [m/s]"
        });
        // as in the fan runs: radial equilibrium at first, then the pressure from the other side
        let outlet = if given.is_some() {
            json!({"velocity": "zero_gradient", "pressure": "fixed"})
        } else {
            json!({"bc_kind": "radial_equilibrium_outlet", "radial_reference": "area_average", "radial_frame_rate": RATE})
        };
        let mut up = duct(
            UP,
            360.0 / PASSAGES,
            RATE,
            json!({"zmin": inlet, "zmax": outlet}),
            Value::Null,
        );
        if let Some(p) = &given {
            give_pressure(&mut up, "zmax", &ring.r, p, RHO);
        }
        let n = up.run(3000);
        let out = plane(&up, &rings(&up.geom.mesh, "zmax"), RATE, PASSAGES, RHO);
        let (u, factor) = lay(&out, &ring, SLICES);
        let (table, [ex, ey, ez]) = as_inflow(&ring.r, &u);
        let mut down = duct(
            DOWN,
            SLICE_DEG,
            0.0,
            json!({
                "zmin": {"velocity": "fixed", "velocity_expression_x": ex, "velocity_expression_y": ey, "velocity_expression_z": ez},
                "zmax": {"bc_kind": "radial_equilibrium_outlet", "radial_reference": "hub", "bc_pressure": hub}
            }),
            table,
        );
        let m = down.run(3000);
        let into = plane(&down, &rings(&down.geom.mesh, "zmin"), 0.0, SLICES, RHO);
        println!(
            "X1 round {round}: {n} and {m} iterations, converged {} {}",
            up.is_converged(),
            down.is_converged()
        );
        println!("X1 round {round}: errors {:?} {:?}", errors(&out), errors(&into));
        given = Some(given.as_ref().map_or_else(|| into.p.clone(), |g| relax(g, &into.p)));
        last = Some((out, into, factor));
    }
    let (out, into, factor) = last.unwrap();
    let (up, down) = (errors(&out), errors(&into));
    let worst: [f64; 3] = std::array::from_fn(|i| up[i].max(down[i]));
    let kept = [into.flow / out.flow - 1.0, into.momentum / out.momentum - 1.0];
    println!("X2 factors {factor:?}, kept to {kept:?}");
    assert!(worst.iter().all(|e| *e <= 0.02), "X1 {worst:?}");
    assert!(factor.iter().all(|f| (0.98..=1.02).contains(f)), "X2 {factor:?}");
    assert!(kept.iter().all(|k| k.abs() <= 1e-10), "X2 {kept:?}");
}

#[test]
fn n1_the_flux_goes_to_the_room_where_air_flows_back() {
    let mut sim = Simulation::new(&Case::parse_toml(&passage()).unwrap()).unwrap();
    let geom = sim.geom.clone();
    let m = &geom.mesh;
    // through the inner part air flows back on half of the circumference, and there the speed on the face is a fifth of the flux
    let flow = |x: [f64; 3]| {
        let (r, a) = (x[0].hypot(x[1]), x[1].atan2(x[0]));
        3.0 - 200.0 * (0.045 - r).max(0.0) * (1.0 + (PASSAGES * a).cos())
    };
    let faces: Vec<usize> = m.patch("outlet").unwrap().faces().collect();
    let speeds = faces
        .iter()
        .map(|f| m.face_centres()[*f])
        .map(|x| {
            let (r, w) = (x[0].hypot(x[1]), flow(x));
            let t = 4.0 + 20.0 * r - OMEGA * r;
            [-t * x[1] / r, t * x[0] / r, if w < 0.0 { 0.2 * w } else { w }]
        })
        .collect();
    let solver = sim.simple_solver_mut().unwrap();
    let bc = Box::new(FixedValue(Profile::PerFace(speeds)));
    solver.u.set_bc(&geom, "outlet", bc).unwrap();
    let mut back = 0.0;
    for f in &faces {
        solver.phi[*f] = flow(m.face_centres()[*f]) * m.face_area_vectors()[*f][2];
        back += (-solver.phi[*f]).max(0.0) * PASSAGES;
    }
    let ring = rings(m, "outlet");
    let p = plane(&sim, &ring, OMEGA, PASSAGES, RHO);
    let of_profile: f64 = p.u.iter().zip(&ring.area).map(|(u, a)| PASSAGES * a * u[2]).sum();
    let to = rings(&ROOM.mesh(), "zmin");
    let (u, factor) = lay(&p, &to, SLICES);
    let into: f64 = u.iter().zip(&to.area).map(|(u, a)| SLICES * a * u[2]).sum();
    // negative control: the area mean of the speed on the faces, as in ADR 1413
    let speed = sim.velocity().boundary_values(&geom);
    let mut old = p.clone();
    for (u, (faces, area)) in old.u.iter_mut().zip(ring.faces.iter().zip(&ring.area)) {
        u[2] = faces
            .iter()
            .map(|f| m.face_area_vectors()[*f][2].abs() / area * speed[*f - geom.n_internal][2])
            .sum();
    }
    let before = lay(&old, &to, SLICES).1;
    println!(
        "N1 back {:.3}, factors {factor:?}, with the area mean {before:?}",
        back / p.flow
    );
    assert!(back / p.flow > 0.02);
    assert!((of_profile / p.flow - 1.0).abs() <= 1e-12 && (into / p.flow - 1.0).abs() <= 1e-12);
    assert!(factor.iter().all(|f| (0.98..=1.02).contains(f)));
    assert!(before.iter().any(|f| !(0.98..=1.02).contains(f)));
}

#[test]
fn n2_the_end_of_a_run() {
    let still = |n: usize| vec![1.0; n];
    let passage = |n: usize, res: f64, f: &dyn Fn(f64) -> f64, converged: bool| {
        let x: Vec<f64> = (0..n).map(|i| f(i as f64)).collect();
        passage_ends(&vec![res; n], &still(n), &x, converged) && passage_ends(&vec![res; n], &x, &still(n), converged)
    };
    assert!(passage(2000, 1e-6, &|_| 1.0, false));
    // early "converged", as after 926 and 1045 iterations in ADR 1413, does not end it
    assert!(!passage(926, 1e-9, &|_| 1.0, true) && !passage(1500, 1e-9, &|_| 1.0, true));
    assert!(!passage(2100, 1e-6, &|_| 1.0, true));
    // the start does not count, a swing, a drift and large residuals do
    assert!(passage(2000, 1e-6, &|i| if i < 1000.0 { 9.0 } else { 1.0 }, false));
    assert!(!passage(2000, 1e-6, &|i| 1.0 + 0.2 * (i / 20.0).sin(), false));
    assert!(!passage(2000, 1e-6, &|i| 1.0 + 3e-4 * i, false));
    assert!(!passage(2000, 2e-4, &|_| 1.0, false));
    let room = |n: usize, f: &dyn Fn(f64) -> f64| {
        let x: Vec<f64> = (0..n).map(|i| f(i as f64)).collect();
        room_ends(&x, &still(n)) && room_ends(&still(n), &x)
    };
    assert!(room(3000, &|i| if i < 2000.0 { 9.0 } else { 1.0 }));
    assert!(!room(2500, &|_| 1.0) && !room(3100, &|_| 1.0));
    assert!(!room(3000, &|i| 1.0 + 1e-4 * i) && !room(3000, &|i| 1.0 + 0.03 * (i / 20.0).sin()));
}

#[test]
fn n3_the_rounds() {
    // passage and room as one line: the room answers -1.8 times the pressure that the passage holds, the rise -4 times
    let rounds = |next: &dyn Fn(f64, f64) -> f64| {
        let (room, rise) = (|g: f64| -3.0 - 1.8 * (g + 3.0), |g: f64| 18.0 - 4.0 * (g + 3.0));
        let (mut g, mut before) = (-2.6, None);
        for k in START + 1..=LAST {
            g = next(g, room(g));
            let now = [rise(g), 2.9e-3];
            if before.is_some_and(|b| at_rest(b, now, (room(g) - g).abs())) {
                return Some((k, g));
            }
            before = Some(now);
        }
        None
    };
    let (k, g) = rounds(&|g, p| relax(&[g], &[p])[0]).expect("N3 not at rest");
    println!("N3 at rest after round {k} at {g}");
    assert!(k < LAST && (g + 3.0).abs() < 0.05);
    assert!(rounds(&|_, p| p).is_none());
    // small steps far from the room's answer are no rest
    let t = 2.9e-3;
    assert!(at_rest([18.0, t], [18.3, 1.009 * t], 0.3));
    assert!(!at_rest([18.0, t], [18.1, t], 0.4));
    assert!(!at_rest([18.0, t], [18.4, t], 0.0));
    assert!(!at_rest([18.0, t], [18.0, 1.011 * t], 0.0));
}

#[test]
fn n4_the_cases() {
    let [a, b] = fan_radii();
    for name in ["room", "room/fine"] {
        let room = Room::of(name);
        let ring = rings(&room.mesh(), "zmin");
        assert_eq!(ring.r.len(), room.nr);
        let u: Vec<[f64; 3]> = ring
            .r
            .iter()
            .map(|r| if (a..b).contains(r) { [0.1, 4.0, 3.0] } else { [0.0; 3] })
            .collect();
        Case::parse_toml(&room.case(&ring.r, &u, 1.0, 2000.0)).unwrap();
    }
    let t = passage();
    let mut sim = Simulation::new(&Case::parse_toml(&t).unwrap()).unwrap();
    assert_eq!(Case::parse_toml(&t).unwrap().to_toml(), t);
    let r: Vec<f64> = (0..20).map(|i| a + (b - a) * (i as f64 + 0.5) / 20.0).collect();
    let p: Vec<f64> = r.iter().map(|r| -20.0 + 300.0 * r).collect();
    let given = give_pressure(&mut sim, "outlet", &r, &p, RHO);
    sim.step();
    let held = sim.boundary_field("p").unwrap();
    let n = sim.geom.n_internal;
    let outlet = sim.geom.mesh.patch("outlet").unwrap();
    assert_eq!(outlet.faces().map(|f| held[f - n]).collect::<Vec<_>>(), given);
    assert!(range(&given) > 5.0);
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
        let plane = mean_plane(&seen[seen.len().saturating_sub(WINDOW / 10)..]);
        let done =
            json!({"tag": tag, "verdict": verdict, "n": n, "mean": mean3, "range": range3, "plane": to_json(&plane)});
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

/// The profile of the last passage of ADR 1413, read from its restored state.
fn restored(start: &Path) -> Plane {
    let mut sim = Simulation::new(&Case::parse_toml(&passage()).unwrap()).unwrap();
    sim.restart_from(&start.join(format!("exit-{START}.rcfd")), RemapMethod::Gradient, None)
        .unwrap();
    let p = plane(&sim, &rings(&sim.geom.mesh, "outlet"), OMEGA, PASSAGES, RHO);
    println!(
        "START: flow {:e} m^3/s, angular momentum {:e} N m",
        p.flow,
        RHO * p.momentum
    );
    p
}

/// `rho Um u_z` over the rings of a plane [Pa].
fn thrust(p: &Plane) -> Vec<f64> {
    p.u.iter().map(|u| RHO * inflow() * u[2]).collect()
}

fn chain(s: &Setup, start: &Path) {
    let old = read(&start.join("last.json"));
    let (r, mut held) = (list(&old["r"]), list(&old["p"]));
    // of the two sides: the profile that the next room gets, and what the last room got and answered
    let mut exit = restored(start);
    let mut room_before: Option<(Plane, Plane)> = None;
    let mut before = into_room(&old["exit"]);
    let mut gains: Vec<[f64; 2]> = vec![];
    let mut stood = false;
    let file = |kind: &str, k: usize| {
        let dir = if k == START { start } else { s.out.as_path() };
        dir.join(format!("{kind}-{k}.rcfd"))
    };
    for k in START + 1..=LAST + 1 {
        let tag = format!("room-{k}");
        let Some(room) = s.room(&tag, "room", &exit, Some(&file("room", k - 1))) else {
            return println!("CHAIN ends in {tag}");
        };
        if s.most.is_none() && room["range"][0].as_f64().unwrap() > REST {
            return println!("CHAIN ends: the pressure of {tag} swings by itself, the room is the cause");
        }
        let answer = from_json(&room["plane"]);
        assert!(answer.r.iter().zip(&r).all(|(a, b)| (a - b).abs() < 1e-9));
        let difference = over_jet(&answer.edge, |i| (answer.p[i] - held[i]).abs());
        let mut gain = [f64::NAN; 2];
        if let Some((got, gave)) = &room_before {
            gain[1] = rms(&answer.edge, &answer.p, &gave.p) / rms(&exit.edge, &thrust(&exit), &thrust(got));
        }
        println!(
            "ROUND {k}: the room answers {difference:.4} Pa away from what the passage holds (E3), amplifies by {:.3}",
            gain[1]
        );
        let last = json!({"round": k - 1, "r": r, "held": held, "profile": to_json(&exit), "answer": to_json(&answer)});
        std::fs::write(s.out.join("last.json"), last.to_string()).unwrap();
        if stood && difference <= REST {
            return println!("CHAIN at rest after round {} (E1, E3)", k - 1);
        }
        if k > LAST {
            break;
        }
        let next = relax(&held, &answer.p);
        let tag = format!("exit-{k}");
        let run = s.run(&tag, &passage(), Some(&file("exit", k - 1)), Some((&r, &next)));
        let Some(run) = run else {
            return println!("CHAIN ends in {tag}");
        };
        if s.most.is_none() && run["verdict"] != "settled" && run["range"][1].as_f64().unwrap() > REST {
            return println!("CHAIN ends: the static rise of {tag} swings by itself, the passage is the cause");
        }
        let (now, new) = (into_room(&run), from_json(&run["plane"]));
        gain[0] = rms(&new.edge, &thrust(&new), &thrust(&exit)) / rms(&answer.edge, &next, &held);
        gains.push(gain);
        println!(
            "ROUND {k}: static rise into the room changes by {:.4} Pa, torque by {:.3} % (E1); the passage amplifies by {:.3}",
            now[0] - before[0],
            100.0 * (now[1] / before[1] - 1.0),
            gain[0]
        );
        stood = small_step(before, now);
        room_before = Some((exit, answer));
        (exit, held, before) = (new, next, now);
        if k == LAST && !stood {
            break;
        }
    }
    let last = &gains[gains.len() - 3..];
    let of = |i: usize| mean(&last.iter().map(|g| g[i]).collect::<Vec<_>>());
    println!(
        "CHAIN not at rest after round {LAST}: the passage amplifies by {:.3}, the room by {:.3}",
        of(0),
        of(1)
    );
}

/// A room `name` with the profile that the last room had, from the file `from` or from rest; for a finer one also a relaxed round of the
/// passage with its answer (V1 to V4).
fn beside(s: &Setup, name: &str, tag: &str, from: Option<&Path>) {
    let last = read(&s.out.join("last.json"));
    let (r, held) = (list(&last["r"]), list(&last["held"]));
    let Some(room) = s.room(&format!("room-{tag}"), name, &from_json(&last["profile"]), from) else {
        return println!("BESIDE ends in room-{tag}");
    };
    let answer = from_json(&room["plane"]);
    let [new, old] = [jet_pressure(&answer), jet_pressure(&from_json(&last["answer"]))];
    println!(
        "BESIDE {tag}: mean pressure of the jet {:+.4} Pa, at its edge {:+.4} Pa",
        new[0] - old[0],
        new[1] - old[1]
    );
    if name == "room" {
        return;
    }
    let on: Vec<f64> = r.iter().map(|r| at(&answer.r, &answer.p, *r)).collect();
    let old = format!("exit-{}", last["round"]);
    let from = s.out.join(format!("{old}.rcfd"));
    let next = relax(&held, &on);
    let Some(run) = s.run(&format!("exit-{tag}"), &passage(), Some(&from), Some((&r, &next))) else {
        return println!("BESIDE ends in exit-{tag}");
    };
    let (new, before) = (into_room(&run), into_room(&read(&s.out.join(format!("{old}.json")))));
    println!(
        "BESIDE {tag}: static rise into the room {:+.4} Pa, torque {:+.3} %, against {old}",
        new[0] - before[0],
        100.0 * (new[1] / before[1] - 1.0)
    );
}

#[test]
#[ignore = "the flow runs of ADR 1435, chosen by the environment"]
fn run_fan_room() {
    let env = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
    let name = env("F1356_RUN").expect("F1356_RUN");
    let minutes: f64 = env("F1356_MINUTES").map_or(1e6, |v| v.parse().unwrap());
    let s = Setup {
        out: PathBuf::from(env("F1356_OUT").expect("F1356_OUT")),
        end: Instant::now() + Duration::from_secs_f64(60.0 * minutes),
        most: env("F1356_MOST").map(|v| v.parse().unwrap()),
    };
    std::fs::create_dir_all(&s.out).unwrap();
    let start = || PathBuf::from(env("F1356_START").expect("F1356_START"));
    match name.as_str() {
        "chain" => chain(&s, &start()),
        "fine" => beside(&s, "room/fine", "fine", None),
        "fine-free" => beside(&s, "room/fine", "fine-free", Some(&start().join("room-fine.rcfd"))),
        "rest" => beside(&s, "room", "rest", None),
        n => panic!("unknown run {n}"),
    }
}

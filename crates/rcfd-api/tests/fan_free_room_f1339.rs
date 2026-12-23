// ADR 1413: the record of this file, the primary ADR of its tests.
//! F-1339 (ADR 1413): the small 120 mm fan of ADR 1381 blowing into a free room. The passage stays in its rotating frame and ends at
//! the frame's exit plane; the room is a thin slice about the axis at rest. The two exchange means over the circumference: speeds to
//! the room, pressure back. No validation: no measured data of this fan exist. In the suite: the exchange on a free vortex (X1, X2), the
//! recovery formula (P1), the means over the rings (P2), the pressure on the passage's outlet (P3), the cases and the rules (P4).
//! The flow runs are one ignored test, `run_free_room`, that reads the environment:
//!
//! `F1339_RUN` (`chain`, `exit/M`, `room/fine`, `room/large`, `room/turb`), `F1339_OUT` (folder; a chain goes on from what it finds
//! there), `F1339_LAST` (`last.json` of the chain, for the other runs), `F1339_MINUTES`, `F1339_LEAST` and `F1339_MOST` (smoke runs).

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
const MATTERS: f64 = 0.03;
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

/// What crosses a plane: per ring the means over the area of the radial, absolute circumferential and axial speed and of the pressure
/// [Pa]; of the whole circumference the volume flow and the flow of angular momentum over the density, in +z.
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
                w[2],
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

/// The pressure that a passage gets next: that of the room in the first round, then the mean of the old and the new one.
fn blend(old: Option<&Vec<f64>>, new: &[f64]) -> Vec<f64> {
    old.map_or_else(
        || new.to_vec(),
        |g| g.iter().zip(new).map(|(a, b)| 0.5 * (a + b)).collect(),
    )
}

/// The gain in pressure of a swirling jet whose edge is at the pressure of the room (Witte and others 2023, equation 10) [Pa].
fn recovery(edge: &[[f64; 2]], r: &[f64], ut: &[f64], rho: f64) -> f64 {
    let g: Vec<f64> = r.iter().zip(ut).map(|(r, u)| rho * u * u / r).collect();
    let n = r.len();
    let mut p = -g[n - 1] * (edge[n - 1][1] - r[n - 1]);
    let (mut sum, mut area) = (0.0, 0.0);
    for i in (0..n).rev() {
        if i + 1 < n {
            p -= 0.5 * (g[i] + g[i + 1]) * (r[i + 1] - r[i]);
        }
        let a = edge[i][1].powi(2) - edge[i][0].powi(2);
        sum -= a * p;
        area += a;
    }
    sum / area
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

/// The passage of ADR 1381 on mesh `C` or `M`, cut at the frame's exit plane. `given`: its outlet takes a pressure from outside, else
/// it is in radial equilibrium about an area mean of 0.
fn passage(mesh: &str, given: bool) -> String {
    let (w, cz, f) = (OMEGA, inflow(), ComputerFan::rom_reference().axial_fan(0, 0.03, 0.0));
    let list = |get: fn(&Station) -> f64| -> Vec<f64> { f.stations.iter().map(get).collect() };
    let (counts, first) = match mesh {
        "C" => ([10, 28, 14, 10, 3, 2, 21, 9, 3], 7e-5),
        "M" => ([14, 40, 20, 14, 4, 2, 30, 12, 4], 5e-5),
        m => panic!("unknown mesh {m}"),
    };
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
    let outlet = if given {
        json!({"velocity": "zero_gradient", "pressure": "fixed"})
    } else {
        json!({
            "bc_kind": "radial_equilibrium_outlet", "radial_reference": "area_average", "bc_pressure": 0.0, "radial_frame_rate": w
        })
    };
    let k = 1.5 * (0.01 * cz).powi(2);
    let length = 0.07 * 2.0 * (fan_radii()[1] - fan_radii()[0]);
    let (ex, ey) = (format!("{w:?} [1/s] * y"), format!("-{w:?} [1/s] * x"));
    let moment = |p: &str| json!({"type": "moment", "patch": p, "direction": [0.0, 0.0, 1.0]});
    text(json!({
        "title": format!("rom_reference at {FLOW} m^3/s and 3000 rpm, one passage to the exit plane, mesh {mesh} (F-1339, not validated)"),
        "mesh": {"source": "generator", "generator": "axial_fan_sector", "fan": fan},
        "physics": {"nu": NU, "rho": RHO},
        "turbulence": {"model": "k_omega_sst"},
        "initial": {"velocity": [0.0, 0.0, cz], "velocity_expression_x": ex, "velocity_expression_y": ey},
        "boundaries": {
            "inlet": {
                "velocity": "fixed", "velocity_value": [0.0, 0.0, cz], "velocity_expression_x": ex, "velocity_expression_y": ey,
                "turbulence": "inlet", "turbulence_spec": "values", "k_value": k, "omega_value": k.sqrt() / (0.09f64.powf(0.25) * length)
            },
            "outlet": outlet,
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
            // the same ratio from cell to cell and nearly the same first cell
            "room/large" => Room {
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
            "title": "the room behind the fan, a slice about the axis at rest (F-1339, not validated)",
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

/// E1: static rise into the room [Pa] and torque of two rounds in a row.
fn at_rest(before: [f64; 2], now: [f64; 2]) -> bool {
    (now[0] - before[0]).abs() <= 0.01 * SCALE && (now[1] - before[1]).abs() <= 0.01 * now[1].abs()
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
fn x1_x2_a_free_vortex_crosses_the_plane() {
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
        given = Some(blend(given.as_ref(), &into.p));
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

/// Rings of equal width between two radii.
fn even(a: f64, b: f64, n: usize) -> (Vec<[f64; 2]>, Vec<f64>) {
    let e = |i: usize| a + (b - a) * i as f64 / n as f64;
    let edge: Vec<[f64; 2]> = (0..n).map(|i| [e(i), e(i + 1)]).collect();
    let r = edge.iter().map(|e| 0.5 * (e[0] + e[1])).collect();
    (edge, r)
}

#[test]
fn p1_the_recovery_of_a_solid_rotation() {
    let ([a, b], w) = (fan_radii(), 120.0);
    let (edge, r) = even(a, b, 200);
    let ut: Vec<f64> = r.iter().map(|r| w * r).collect();
    let (got, exact) = (recovery(&edge, &r, &ut, RHO), RHO * w * w * (b * b - a * a) / 4.0);
    println!("P1 {got} against {exact}");
    assert!((got / exact - 1.0).abs() <= 1e-3);
}

#[test]
fn p2_the_means_over_the_rings_keep_a_flow_that_depends_on_the_radius() {
    let [a, b] = fan_radii();
    let speeds = |r: f64| [0.3 * r / b, 2.0 + 3.0 * r / b, 4.0 - 2.0 * (r / b).powi(2)];
    // the passage gives relative speeds in its frame; here they are set as a boundary condition and read back
    let mut sim = Simulation::new(&Case::parse_toml(&passage("C", true)).unwrap()).unwrap();
    let geom = sim.geom.clone();
    let m = &geom.mesh;
    let faces: Vec<[f64; 3]> = m
        .patch("outlet")
        .unwrap()
        .faces()
        .map(|f| m.face_centres()[f])
        .map(|x| {
            let r = x[0].hypot(x[1]);
            let c = speeds(r);
            let t = c[1] - OMEGA * r;
            [(c[0] * x[0] - t * x[1]) / r, (c[0] * x[1] + t * x[0]) / r, c[2]]
        })
        .collect();
    let bc = Box::new(FixedValue(Profile::PerFace(faces)));
    sim.simple_solver_mut().unwrap().u.set_bc(&geom, "outlet", bc).unwrap();
    let ring = rings(m, "outlet");
    let mut p = plane(&sim, &ring, OMEGA, PASSAGES, RHO);
    println!("P2 {} rings from {:?} to {:?}", p.r.len(), p.edge[0], p.edge.last());
    assert!((p.edge[0][0] - a).abs() < 1e-9 && (p.edge.last().unwrap()[1] - b).abs() < 1e-9);
    let worst = |r: &[f64], u: &[[f64; 3]]| {
        (0..r.len())
            .flat_map(|i| (0..3).map(move |c| (i, c)))
            .map(|(i, c)| (u[i][c] - speeds(r[i])[c]).abs() / 5.0)
            .fold(0.0, f64::max)
    };
    let e = worst(&p.r, &p.u);
    println!("P2 the rings differ by {e:.2e} of the speed");
    assert!(e <= 1e-3);
    // the solver has not moved, so the flows are formed from the means
    let sum = |r: &[f64], area: &[f64], u: &[[f64; 3]], n: f64| {
        let q: f64 = (0..r.len()).map(|i| n * area[i] * u[i][2]).sum();
        let l: f64 = (0..r.len()).map(|i| n * area[i] * u[i][2] * r[i] * u[i][1]).sum();
        [q, l]
    };
    [p.flow, p.momentum] = sum(&p.r, &ring.area, &p.u, PASSAGES);
    let to = rings(&ROOM.mesh(), "zmin");
    let (u, factor) = lay(&p, &to, SLICES);
    let after = sum(&to.r, &to.area, &u, SLICES);
    println!("P2 factors {factor:?}, after {after:?}");
    assert!((after[0] / p.flow - 1.0).abs() <= 1e-12 && (after[1] / p.momentum - 1.0).abs() <= 1e-12);
    assert!(factor.iter().all(|f| (0.98..=1.02).contains(f)));
}

#[test]
fn p3_the_outlet_of_the_passage_holds_the_given_pressure() {
    let mut sim = Simulation::new(&Case::parse_toml(&passage("C", true)).unwrap()).unwrap();
    let (_, r) = even(fan_radii()[0], fan_radii()[1], 20);
    let p: Vec<f64> = r.iter().map(|r| -20.0 + 300.0 * r).collect();
    let given = give_pressure(&mut sim, "outlet", &r, &p, RHO);
    sim.step();
    let held = sim.boundary_field("p").unwrap();
    let n = sim.geom.n_internal;
    let faces: Vec<f64> = sim
        .geom
        .mesh
        .patch("outlet")
        .unwrap()
        .faces()
        .map(|f| held[f - n])
        .collect();
    assert_eq!(faces, given);
    assert!(range(&given) > 5.0);
}

#[test]
fn p4_the_cases_and_the_rules() {
    let [a, b] = fan_radii();
    for name in ["room/1", "room/fine", "room/large"] {
        let room = Room::of(name);
        let ring = rings(&room.mesh(), "zmin");
        assert_eq!(ring.r.len(), room.nr);
        let u: Vec<[f64; 3]> = ring
            .r
            .iter()
            .map(|r| if (a..b).contains(r) { [0.1, 4.0, 3.0] } else { [0.0; 3] })
            .collect();
        let case = Case::parse_toml(&room.case(&ring.r, &u, 1.0, 2000.0)).unwrap();
        if name != "room/1" {
            continue; // the two larger ones take a minute to build; their runs do it
        }
        let sim = Simulation::new(&case).unwrap();
        let near = ring.edge.iter().find(|e| e[1] > b).unwrap();
        println!(
            "P4 {name}: {} cells, {:.2e} m at the edge of the jet",
            sim.geom.n_cells(),
            near[1] - near[0]
        );
        // the speeds come back from the text of the case, turned into the frame of the axis
        let got = plane(&sim, &ring, 0.0, SLICES, RHO);
        for (g, u) in got.u.iter().zip(&u) {
            assert!((0..3).all(|i| (g[i] - u[i]).abs() < 1e-9), "{g:?} {u:?}");
        }
    }
    for (mesh, given) in [("C", false), ("C", true), ("M", true)] {
        let t = passage(mesh, given);
        assert_eq!(Case::parse_toml(&t).unwrap().to_toml(), t);
        assert_eq!(t.contains("bc_kind = \"radial_equilibrium_outlet\""), !given);
    }
    // settled or not
    let n = 2 * WINDOW;
    let run = |n: usize, res: f64, f: &dyn Fn(f64) -> f64| {
        let x: Vec<f64> = (0..n).map(|i| f(i as f64)).collect();
        settled(&vec![res; n], &[(&x, None)]) && settled(&vec![res; n], &[(&x, Some(1.0))])
    };
    assert!(run(n, 1e-6, &|_| 1.0));
    assert!(!run(n - 1, 1e-6, &|_| 1.0));
    assert!(!run(n, 2e-4, &|_| 1.0));
    assert!(!run(n, 1e-6, &|i| 1.0 + 1e-5 * i));
    assert!(!run(n, 1e-6, &|i| 1.0 + 0.005 * (i / 20.0).sin()));
    // at rest only if both stand still
    let t = 2.9e-3;
    assert!(at_rest([30.0, t], [30.3, 1.009 * t]));
    assert!(!at_rest([30.0, t], [30.4, t]));
    assert!(!at_rest([30.0, t], [30.0, 1.011 * t]));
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
    let jet = fan_radii();
    let (mut sum, mut area, mut edge) = (0.0, 0.0, f64::NAN);
    for (e, p) in p.edge.iter().zip(&p.p) {
        let a = share(jet, *e) * (e[1] * e[1] - e[0] * e[0]);
        sum += a * p;
        area += a;
        if a > 0.0 {
            edge = *p;
        }
    }
    [sum / area, edge]
}

struct Setup {
    out: PathBuf,
    end: Instant,
    least: usize,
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
        let watched = |s: &[Vec<f64>; 3], res: &[f64]| {
            if is_room {
                settled(res, &[(&s[0], Some(SCALE))])
            } else {
                settled(res, &[(&s[0], None), (&s[1], Some(SCALE))])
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
            if i % 100 == 0 || st.done {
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
            if st.done {
                stop = "converged";
                break;
            }
            if i >= self.least && i % 500 == 0 && watched(&series, &res) {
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
            "diverged" => "diverged",
            "converged" => "settled",
            _ if watched(&series, &res) => "settled",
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
        let more = if name == "room/turb" { [4.0, 2.0] } else { [1.0, 1.0] };
        println!(
            "EXCHANGE {tag}: factors {factor:?} (E2), flow {:e} m^3/s, angular momentum {:e} N m, k {:.4}, omega {:.1}, recovery {:.4} Pa",
            exit.flow,
            RHO * exit.momentum,
            exit.k,
            exit.omega,
            recovery(&exit.edge, &exit.r, &exit.u.iter().map(|u| u[1]).collect::<Vec<_>>(), RHO)
        );
        let done = self.run(
            tag,
            &room.case(&ring.r, &u, more[0] * exit.k, more[1] * exit.omega),
            from,
            None,
        )?;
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

fn chain(s: &Setup) {
    let file = |t: &str| s.out.join(format!("{t}.rcfd"));
    let Some(mut exit) = s.run("exit-0", &passage("C", false), None, None) else {
        return println!("CHAIN ends in exit-0");
    };
    let mut given: Option<Vec<f64>> = None;
    let mut before: Option<[f64; 2]> = None;
    for k in 1..=4 {
        let (tag, old) = (format!("room-{k}"), file(&format!("room-{}", k - 1)));
        let from = (k > 1).then_some(old.as_path());
        let Some(room) = s.room(&tag, "room", &from_json(&exit["plane"]), from) else {
            return println!("CHAIN ends in {tag}");
        };
        // a smoke run is too short to judge
        if s.most.is_none() && room["range"][0].as_f64().unwrap() > MATTERS * SCALE {
            return println!("CHAIN ends: the pressure of {tag} swings");
        }
        let new = from_json(&room["plane"]);
        let p = blend(given.as_ref(), &new.p);
        let (tag, old) = (format!("exit-{k}"), file(&format!("exit-{}", k - 1)));
        let run = s.run(&tag, &passage("C", true), Some(&old), Some((&new.r, &p)));
        let Some(run) = run else {
            return println!("CHAIN ends in {tag}");
        };
        let now = into_room(&run);
        let last = json!({"exit": run, "r": new.r, "p": p});
        std::fs::write(s.out.join("last.json"), last.to_string()).unwrap();
        if before.is_some_and(|b| at_rest(b, now)) {
            return println!("CHAIN at rest after round {k} (E1)");
        }
        (exit, given, before) = (run, Some(p), Some(now));
    }
    println!("CHAIN not at rest after four rounds (E1)");
}

/// The first `most` iterations of the passage and of the room behind it (amendment 5): the room must hold.
fn trial(s: &Setup) {
    let exit = s
        .run("exit-0", &passage("C", false), None, None)
        .expect("TRIAL: the passage does not hold");
    let room = s.room("room-1", "room", &from_json(&exit["plane"]), None);
    assert!(room.is_some(), "TRIAL: the room does not hold");
    println!("TRIAL: the room holds");
}

#[test]
#[ignore = "the flow runs of ADR 1413, chosen by the environment"]
fn run_free_room() {
    let env = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
    let name = env("F1339_RUN").expect("F1339_RUN");
    let minutes: f64 = env("F1339_MINUTES").map_or(1e6, |v| v.parse().unwrap());
    let s = Setup {
        out: PathBuf::from(env("F1339_OUT").expect("F1339_OUT")),
        end: Instant::now() + Duration::from_secs_f64(60.0 * minutes),
        least: env("F1339_LEAST").map_or(2 * WINDOW, |v| v.parse().unwrap()),
        most: env("F1339_MOST").map(|v| v.parse().unwrap()),
    };
    std::fs::create_dir_all(&s.out).unwrap();
    match name.as_str() {
        "trial" => return trial(&s),
        "chain" => return chain(&s),
        _ => {}
    }
    let last = std::fs::read_to_string(env("F1339_LAST").expect("F1339_LAST")).unwrap();
    let last: Value = serde_json::from_str(&last).unwrap();
    let of = |k: &str| -> Vec<f64> { serde_json::from_value(last[k].clone()).unwrap() };
    let tag = name.replace('/', "-");
    match name.as_str() {
        "exit/M" => {
            if let Some(run) = s.run(&tag, &passage("M", true), None, Some((&of("r"), &of("p")))) {
                into_room(&run);
            }
        }
        "room/fine" | "room/large" | "room/turb" => {
            s.room(&tag, &name, &from_json(&last["exit"]["plane"]), None);
        }
        n => panic!("unknown run {n}"),
    }
}

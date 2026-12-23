// ADR 1412: the record of this file, the primary ADR of its tests.
//! F-1338 (ADR 1412): the small 120 mm fan of ADR 1381 with an outlet in radial equilibrium, on three meshes of one family and one of
//! another type, towards stall, with the outlet further away and with another scheme, and the default fan with this outlet. No
//! validation: no measured data of these fans exist. In the suite: the cases (P1), the grid convergence index (P2), the criterion and the
//! rules (P3). The flow runs are one ignored test, `run_one_fan`, that reads its run from the environment:
//!
//! `F1338_RUN` (a name of [`RUNS`]), `F1338_SCHEME` (`solver.convection` of the run `design/M/scheme`, with `F1338_FROM`, the restart
//! file it starts from), `F1338_ITER`, `F1338_MINUTES` (the run stops itself), `F1338_OUT` (folder of the case file, the table of every
//! iteration, the restart file and the final fields).
//!
//! The case, the criterion and the flow through a patch are those of `fan_cycle_f1326.rs`, which is not edited.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_mesh::fan::Station;
use rcfd_mesh::fan_design::ComputerFan;
use rcfd_mesh::quality::check_mesh;
use rcfd_post::remap::RemapMethod;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::PathBuf;
use std::time::{Duration, Instant};

const RHO: f64 = 1.2;
const NU: f64 = 1.5e-5;
const RPM: f64 = 3000.0;
const BLADES: f64 = 7.0;
/// Iterations over which a run has to stand still, and the least length of a run that can be judged.
const WINDOW: usize = 1000;
const LEAST: usize = 2000;
/// A run that is settled here stops.
const FIRST: usize = 3000;
/// Ten times the tip speed.
const FASTEST: f64 = 180.0;
/// The share from which a change matters (ADR 1412).
const MATTERS: f64 = 0.03;
const RUNS: [&str; 9] = [
    "design/C",
    "design/M",
    "design/F",
    "design/H",
    "stall/C",
    "stall/M",
    "design/C/far",
    "default/M",
    "design/M/scheme",
];

fn omega() -> f64 {
    RPM * std::f64::consts::TAU / 60.0
}

/// One run of ADR 1412.
#[derive(Clone, Copy)]
struct Run<'a> {
    name: &'a str,
    /// `solver.convection`; `upwind` for every run but `design/M/scheme`.
    scheme: &'a str,
}

impl Run<'_> {
    fn part(&self, n: usize) -> &str {
        self.name.split('/').nth(n).unwrap_or("")
    }

    fn mesh(&self) -> &str {
        self.part(1)
    }

    fn tag(&self) -> String {
        self.name.replace('/', "-")
    }

    fn design(&self) -> ComputerFan {
        if self.part(0) == "default" {
            ComputerFan::default()
        } else {
            ComputerFan::rom_reference()
        }
    }

    /// Volume flow of the whole fan [m^3/s] and total rise of the reduced-order model there [Pa], the scale of the static rise.
    fn point(&self) -> (f64, f64) {
        match self.part(0) {
            "design" => (0.018_368_35, 32.6437),
            "stall" => (0.011_303_6, 45.87),
            "default" => (0.065025, 69.32),
            n => panic!("unknown point {n}"),
        }
    }

    /// Axial speed of the inflow [m/s].
    fn inflow(&self) -> f64 {
        let f = self.design();
        let r = f.r_tip + f.tip_gap;
        self.point().0 / (std::f64::consts::PI * (r * r - f.r_hub * f.r_hub))
    }

    fn mesh_keys(&self) -> Value {
        let far = self.part(2) == "far";
        let f = self.design().axial_fan(0, 0.03, 0.04);
        let list = |get: fn(&Station) -> f64| -> Vec<f64> { f.stations.iter().map(get).collect() };
        let (counts, first) = match self.mesh() {
            "C" => (Some([10, 28, 14, 10, 3, 2, 21, 9, 3]), 7e-5),
            "M" => (Some([14, 40, 20, 14, 4, 2, 30, 12, 4]), 5e-5),
            "F" => (Some([20, 56, 28, 20, 6, 3, 42, 17, 5]), 3.5e-5),
            "H" => (None, 5e-5),
            m => panic!("unknown mesh {m}"),
        };
        let mut keys = json!({
            "n_blades": f.n_blades, "r_hub": f.r_hub, "r_tip": f.r_tip, "tip_clearance": f.tip_clearance,
            "axial_extent": f.axial_extent, "z_le_root": f.z_le_root,
            "station_radius": list(|s| s.radius), "station_chord": list(|s| s.chord),
            "station_stagger": list(|s| s.stagger.to_degrees()), "station_camber": list(|s| s.camber),
            "station_camber_pos": list(|s| s.camber_pos), "station_thickness": list(|s| s.thickness),
            "station_sweep": list(|s| s.sweep), "station_lean": list(|s| s.lean), "first_cell_height": first
        });
        if let Some(counts) = counts {
            let names = [
                "n_up", "n_chord", "n_down", "n_side", "n_nose", "n_core", "n_span", "n_gap", "n_bl",
            ];
            for (k, n) in names.iter().zip(counts) {
                keys[*k] = json!(n);
            }
            keys["topology"] = json!("c_grid");
            keys["c_grid_construction"] = json!("offset_seam");
            keys["growth"] = json!(1.2);
        }
        if far {
            // the mesh that the rule of ADR 1402 found
            keys["axial_extent"] = json!(f.axial_extent + 0.04);
            keys["n_down"] = json!(24);
        }
        keys
    }

    fn case_text(&self) -> String {
        let (w, cz, f, flow) = (omega(), self.inflow(), self.design(), self.point().0);
        let k = 1.5 * (0.01 * cz).powi(2);
        let length = 0.07 * 2.0 * (f.r_tip + f.tip_gap - f.r_hub);
        let (ex, ey) = (format!("{w:?} [1/s] * y"), format!("-{w:?} [1/s] * x"));
        let moment = |p: &str| json!({"type": "moment", "patch": p, "direction": [0.0, 0.0, 1.0]});
        let on = |t: &str, p: &str| json!({"type": t, "patch": p});
        let fan = if self.part(0) == "default" {
            "default"
        } else {
            "rom_reference"
        };
        let mut c = json!({
            "title": format!("{fan} at {flow} m^3/s and {RPM} rpm, one passage, mesh {} (F-1312, not validated)", self.mesh()),
            "mesh": {"source": "generator", "generator": "axial_fan_sector", "fan": self.mesh_keys()},
            "physics": {"nu": NU, "rho": RHO},
            "turbulence": {"model": "k_omega_sst"},
            "initial": {"velocity": [0.0, 0.0, cz], "velocity_expression_x": ex, "velocity_expression_y": ey},
            "boundaries": {
                "inlet": {
                    "velocity": "fixed", "velocity_value": [0.0, 0.0, cz], "velocity_expression_x": ex,
                    "velocity_expression_y": ey, "turbulence": "inlet", "turbulence_spec": "values", "k_value": k,
                    "omega_value": k.sqrt() / (0.09f64.powf(0.25) * length)
                },
                "outlet": {
                        "bc_kind": "radial_equilibrium_outlet", "radial_reference": "area_average", "bc_pressure": 0.0,
                        "radial_frame_rate": w
                    },
                "hub": {"velocity": "fixed"},
                "blade": {"velocity": "fixed"},
                "shroud": {
                    "velocity": "moving_wall", "wall_rotation_rate": -w, "wall_velocity_projection": "tangential",
                    "turbulence": "wall"
                }
            },
            "sources": {"frame": {
                "type": "rotating_frame", "rotation_axis": [0.0, 0.0, 1.0], "angular_velocity": w, "centrifugal": true
            }},
            "solver": {
                "algorithm": "simplec", "convection": self.scheme, "max_iterations": 100_000, "tolerance_u": 1e-9, "tolerance_p": 1e-9
            },
            "reports": {
                "m_blade": moment("blade"), "m_hub": moment("hub"), "m_shroud": moment("shroud"),
                "m_in": on("mass_flow", "inlet"), "m_out": on("mass_flow", "outlet"),
                "p_in": on("area_average", "inlet"), "p_out": on("area_average", "outlet"),
                "yp_blade": {"type": "y_plus", "patch": "blade", "statistic": "max"}
            }
        });
        if self.mesh() == "H" {
            c["solver"]["velocity_correction"] = json!("face_flux");
        }
        Case::from_json(&c)
            .unwrap_or_else(|e| panic!("{}: {e:?}", self.name))
            .to_toml()
    }
}

/// What the criterion looks at and what a run gives, one entry per iteration.
#[derive(Default)]
struct History {
    res_u: Vec<f64>,
    res_p: Vec<f64>,
    /// Rotor torque from the walls and from the balance of the angular momentum [N m].
    torque: Vec<f64>,
    balance: Vec<f64>,
    /// Total and static rise [Pa].
    total: Vec<f64>,
    rise: Vec<f64>,
    /// Flow back through the outlet as a share of the net flow.
    back: Vec<f64>,
}

/// The verdict of ADR 1381 for a run that ends after `n` iterations.
fn verdict(h: &History, n: usize, stop: &str, scale: f64) -> &'static str {
    if stop == "diverged" {
        return "diverged";
    }
    if stop == "converged" {
        return "settled";
    }
    if n < LEAST {
        return "not settled";
    }
    let w = n - WINDOW..n;
    let (t, r) = (&h.torque[w.clone()], &h.rise[w.clone()]);
    let ok = largest(&h.res_u[w.clone()]) <= 1e-4
        && largest(&h.res_p[w]) <= 1e-4
        && range(t) / mean(t).abs() <= 5e-3
        && range(r) / scale <= 5e-3;
    if ok {
        "settled"
    } else {
        "not settled"
    }
}

/// Order and grid convergence index (relative) on the finest of three meshes with the constant ratio `r`: the rule of ADR 1397.
fn convergence(coarse: f64, medium: f64, fine: f64, r: f64) -> (Option<f64>, f64) {
    let (d1, d2) = (medium - fine, coarse - medium);
    let band = |factor: f64, p: f64| factor * (d1 / fine).abs() / (r.powf(p) - 1.0);
    if d2 / d1 > 1.0 {
        let p = (d2 / d1).ln() / r.ln();
        (Some(p), band(1.25, p.min(2.0)))
    } else {
        (None, band(3.0, 2.0))
    }
}

/// Whether a change matters (ADR 1412): `[torque, total rise, efficiency, static rise]` of two runs, the last on its scale.
fn matters(a: [f64; 4], b: [f64; 4], scale: f64) -> bool {
    (0..4).any(|i| (a[i] - b[i]).abs() / if i == 3 { scale } else { b[i].abs() } > MATTERS)
}

fn largest(x: &[f64]) -> f64 {
    x.iter().fold(f64::NEG_INFINITY, |a, b| a.max(*b))
}

fn range(x: &[f64]) -> f64 {
    largest(x) + largest(&x.iter().map(|v| -v).collect::<Vec<_>>())
}

fn mean(x: &[f64]) -> f64 {
    x.iter().sum::<f64>() / x.len() as f64
}

/// The period of a series in iterations and the correlation at it (ADR 1402): the largest autocorrelation in the first positive
/// stretch away from 0; none below a correlation of 0.5 or a range of 5e-3 of `scale`.
fn period(x: &[f64], scale: f64) -> Option<(usize, f64)> {
    if range(x) < 5e-3 * scale {
        return None;
    }
    let m = mean(x);
    let at = |k: usize| {
        let n = x.len() - k;
        (0..n).map(|i| (x[i] - m) * (x[i + k] - m)).sum::<f64>() / n as f64
    };
    let c: Vec<f64> = (0..x.len() / 2).map(|k| at(k) / at(0)).collect();
    let down = c.iter().position(|v| *v < 0.0)?;
    let up = down + c[down..].iter().position(|v| *v > 0.0)?;
    let end = c[up..].iter().position(|v| *v <= 0.0).map_or(c.len(), |n| up + n);
    let best = (up..end).max_by(|a, b| c[*a].total_cmp(&c[*b]))?;
    (c[best] >= 0.5).then_some((best, c[best]))
}

/// Flow, mass-averaged absolute total pressure [Pa] and flux of angular momentum [N m] of the whole fan through a patch, in +z,
/// and the share of the flow that goes the other way.
fn through(sim: &Simulation, patch: &str) -> [f64; 4] {
    let g = &sim.geom;
    let (cf, sf) = (g.mesh.face_centres(), g.mesh.face_area_vectors());
    let ub = sim.velocity().boundary_values(g);
    let pb = sim.boundary_field("p").unwrap();
    let phi = sim.flux();
    let (mut q, mut e, mut l, mut back) = (0.0, 0.0, 0.0, 0.0);
    for f in g.mesh.patch(patch).unwrap().faces() {
        let b = f - g.n_internal;
        let s = phi[f] * sf[f][2].signum();
        let (x, w) = (cf[f], ub[b]);
        let c = [w[0] - omega() * x[1], w[1] + omega() * x[0], w[2]];
        q += s;
        e += s * (pb[b] + 0.5 * (c[0] * c[0] + c[1] * c[1] + c[2] * c[2]));
        l += s * (x[0] * c[1] - x[1] * c[0]);
        back += (-s).max(0.0);
    }
    [BLADES * q, RHO * e / q, BLADES * RHO * l, back / q]
}

/// Every setting of a case with its path.
fn flat(at: &str, v: &Value, out: &mut BTreeMap<String, Value>) {
    match v {
        Value::Object(o) => o.iter().for_each(|(k, v)| flat(&format!("{at}.{k}"), v, out)),
        v => {
            out.insert(at.trim_start_matches('.').to_string(), v.clone());
        }
    }
}

#[test]
fn p1_every_run_is_a_case_file_with_its_own_changes() {
    let of = |name: &str, scheme: &str| {
        let text = Run { name, scheme }.case_text();
        let c = Case::parse_toml(&text).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        assert_eq!(c.to_toml(), text, "{name}");
        let mut all = BTreeMap::new();
        flat("", &c.tree.to_json(), &mut all);
        all
    };
    let base = of("design/C", "upwind");
    let outlet = |k: &str| base[&format!("boundaries.outlet.{k}")].clone();
    assert_eq!(outlet("bc_kind"), "radial_equilibrium_outlet");
    assert_eq!(outlet("radial_reference"), "area_average");
    assert_eq!(outlet("radial_frame_rate"), base["sources.frame.angular_velocity"]);
    assert_eq!(base["sources.frame.centrifugal"], true);
    let point = ["title", "boundaries.inlet.", "initial.velocity"];
    for (name, scheme, keys) in [
        ("design/M", "upwind", vec!["title", "mesh.fan."]),
        ("design/F", "upwind", vec!["title", "mesh.fan."]),
        (
            "design/H",
            "upwind",
            vec!["title", "mesh.fan.", "solver.velocity_correction"],
        ),
        ("stall/C", "upwind", point.to_vec()),
        ("stall/M", "upwind", [&point[..], &["mesh.fan."]].concat()),
        (
            "design/C/far",
            "upwind",
            vec!["mesh.fan.axial_extent", "mesh.fan.n_down"],
        ),
        ("default/M", "upwind", [&point[..], &["mesh.fan."]].concat()),
        (
            "design/M/scheme",
            "tvd_minmod",
            vec!["title", "mesh.fan.", "solver.convection"],
        ),
    ] {
        assert!(RUNS.contains(&name));
        let other = of(name, scheme);
        let differ: Vec<&String> = base
            .keys()
            .chain(other.keys().filter(|k| !base.contains_key(*k)))
            .filter(|k| base.get(*k) != other.get(*k))
            .collect();
        println!("P1 {name}: {differ:?}");
        assert!(
            differ.iter().all(|k| keys.iter().any(|p| k.starts_with(p))),
            "P1 {name}: {differ:?}"
        );
        assert!(
            keys.iter().all(|p| differ.iter().any(|k| k.starts_with(p))),
            "P1 {name}: {differ:?}"
        );
    }
}

#[test]
fn p2_the_grid_convergence_index_on_the_published_example() {
    // NASA Glenn, "Examining Spatial (Grid) Convergence": pressure recovery on three meshes, ratio 2
    let (p, gci) = convergence(0.96178, 0.96854, 0.97050, 2.0);
    println!("P2 order {:?}, index {:.6} %", p, 100.0 * gci);
    assert!((p.unwrap() - 1.786170).abs() < 5e-7);
    assert!((100.0 * gci - 0.103083).abs() < 5e-7);
}

#[test]
fn p3_the_criterion_and_the_rules_on_made_up_numbers() {
    let run = |torque: &dyn Fn(f64) -> f64, res: f64| {
        let h = History {
            res_u: vec![res; FIRST],
            res_p: vec![1e-6; FIRST],
            rise: vec![15.0; FIRST],
            torque: (0..FIRST).map(|n| torque(n as f64)).collect(),
            ..Default::default()
        };
        verdict(&h, FIRST, "iterations", 32.6437)
    };
    let wave = |t: f64| (std::f64::consts::TAU * t / 164.0).sin();
    assert_eq!(run(&|_| 3e-3, 1e-6), "settled");
    assert_eq!(run(&|_| 3e-3, 2e-4), "not settled");
    assert_eq!(run(&|n| 3e-3 * (1.0 + 1e-5 * n), 1e-6), "not settled");
    assert_eq!(run(&|n| 3e-3 * (1.0 + 0.005 * wave(n)), 1e-6), "not settled");
    assert_eq!(verdict(&History::default(), 0, "diverged", 1.0), "diverged");
    // each number just below and just above 3 %, the static rise on its scale and not on itself
    let (b, scale) = ([3e-3, 30.0, 0.6, 5.0], 32.6437);
    assert!(!matters(b, b, scale));
    for i in 0..4 {
        for (share, expected) in [(0.029, false), (0.031, true), (-0.029, false), (-0.031, true)] {
            let mut a = b;
            a[i] += share * if i == 3 { scale } else { b[i] };
            assert_eq!(matters(a, b, scale), expected, "{i} {share}");
        }
    }
    // differences that grow or change their sign give no order and the wider band
    for (c, m, f) in [(1.01_f64, 1.02_f64, 1.04_f64), (1.02, 1.0, 1.02)] {
        let (p, gci) = convergence(c, m, f, 1.411);
        assert_eq!(p, None);
        assert!((gci - 3.0 * ((m - f) / f).abs() / (1.411f64.powi(2) - 1.0)).abs() < 1e-12);
    }
}

/// What a run gives over its last window, or at its end if it converged: torque, total rise, efficiency, static rise.
fn values(run: &Run, h: &History, n: usize, stop: &str) -> [f64; 4] {
    let of = |x: &[f64]| {
        if stop == "converged" {
            x[n - 1]
        } else {
            mean(&x[n.saturating_sub(WINDOW)..n])
        }
    };
    let (t, p) = (of(&h.torque), of(&h.total));
    [t, p, run.point().0 * p / (t * omega()), of(&h.rise)]
}

/// The lines of the window that ends after `n` iterations.
fn report(run: &Run, h: &History, n: usize, stop: &str) -> &'static str {
    let (tag, scale) = (run.tag(), run.point().1);
    let v = verdict(h, n, stop, scale);
    let w = n.saturating_sub(WINDOW)..n;
    let (t, r, b) = (&h.torque[w.clone()], &h.rise[w.clone()], &h.back[w.clone()]);
    let [torque, total, eta, rise] = values(run, h, n, stop);
    println!(
        "VERDICT {tag} at {n}: {v}, stop {stop}; residuals u {:.2e} p {:.2e} at most; range of torque {:.2e}, of static rise {:.2e} of the scale; period {:?}",
        largest(&h.res_u[w.clone()]),
        largest(&h.res_p[w.clone()]),
        range(t) / mean(t).abs(),
        range(r) / scale,
        period(r, scale)
    );
    let balance = mean(&h.balance[w]);
    println!(
        "VALUES {tag} at {n}: torque {torque:.6e} N m, total {total:.4} Pa, static {rise:.4} Pa ({:.4} to {:.4}), efficiency {eta:.5}, \
         backflow {:.4} ({:.4} to {:.4}), balance torque {balance:.6e} N m, false part {:.4} of the torque",
        -largest(&r.iter().map(|v| -v).collect::<Vec<_>>()),
        largest(r),
        mean(b),
        -largest(&b.iter().map(|v| -v).collect::<Vec<_>>()),
        largest(b),
        (balance - torque) / torque
    );
    v
}

#[test]
#[ignore = "one flow run of ADR 1412, chosen by the environment"]
fn run_one_fan() {
    let env = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
    let name = env("F1338_RUN").expect("F1338_RUN");
    assert!(RUNS.contains(&name.as_str()), "{name}");
    let scheme = env("F1338_SCHEME").unwrap_or_else(|| "upwind".into());
    assert_eq!(
        scheme != "upwind",
        name == "design/M/scheme",
        "the scheme belongs to one run"
    );
    let run = Run {
        name: &name,
        scheme: &scheme,
    };
    let iterations: usize = env("F1338_ITER").map_or(6000, |v| v.parse().unwrap());
    let minutes: f64 = env("F1338_MINUTES").map_or(1e6, |v| v.parse().unwrap());
    let end = Instant::now() + Duration::from_secs_f64(60.0 * minutes);
    let out = PathBuf::from(env("F1338_OUT").expect("F1338_OUT"));
    std::fs::create_dir_all(&out).unwrap();
    let (tag, cz) = (run.tag(), run.inflow());
    let file = out.join(format!("{tag}.toml"));
    std::fs::write(&file, run.case_text()).unwrap();
    let mut sim = Simulation::new(&Case::parse_toml(&std::fs::read_to_string(&file).unwrap()).unwrap())
        .unwrap_or_else(|e| panic!("{e:?}"));
    let q = check_mesh(&sim.geom.mesh);
    println!(
        "RUN {tag}, {scheme}: {} cells, {:.2} degrees, skewness {:.3}, {}",
        q.n_cells,
        q.max_non_orthogonality,
        q.max_skewness,
        std::env::consts::OS
    );
    if let Some(p) = env("F1338_FROM") {
        sim.restart_from(&PathBuf::from(p), RemapMethod::Gradient, None)
            .unwrap();
    }
    let mut csv = String::from(
        "iteration,res_u,res_p,continuity,torque,balance,total,static,back,m_shroud,m_in,m_out,max_speed\n",
    );
    let mut h = History::default();
    let t0 = Instant::now();
    let mut stop = "iterations";
    for i in 1..=iterations {
        let st = sim.step();
        let u = &sim.simple_solver().unwrap().u.values;
        let speed = u.iter().map(|v| v[0].hypot(v[1]).hypot(v[2])).fold(0.0, f64::max);
        let m = |k: &str| sim.monitors.last(k).unwrap_or(f64::NAN);
        let (from, to) = (through(&sim, "inlet"), through(&sim, "outlet"));
        let values = [
            -BLADES * (m("m_blade") + m("m_hub")),
            to[2] - from[2] + BLADES * m("m_shroud"),
            to[1] - from[1],
            RHO * (m("p_out") - m("p_in") - 0.5 * cz * cz),
            to[3],
        ];
        let _ = write!(csv, "{i},{:e},{:e},{:e}", st.res_u, st.res_p, st.continuity);
        for v in values.iter().chain(&[m("m_shroud"), m("m_in"), m("m_out"), speed]) {
            let _ = write!(csv, ",{v:e}");
        }
        csv.push('\n');
        h.res_u.push(st.res_u);
        h.res_p.push(st.res_p);
        for (x, v) in [&mut h.torque, &mut h.balance, &mut h.total, &mut h.rise, &mut h.back]
            .into_iter()
            .zip(values)
        {
            x.push(v);
        }
        if i % 100 == 0 || st.done {
            println!(
                "{tag} {i:5}: torque {:.5e} N m, total {:.4} static {:.4} Pa, backflow {:.3}, u {:.2e} p {:.2e} c {:.2e}, speed {speed:.1} | {:.0} s",
                values[0],
                values[2],
                values[3],
                values[4],
                st.res_u,
                st.res_p,
                st.continuity,
                t0.elapsed().as_secs_f64()
            );
        }
        let finite = values
            .iter()
            .chain([&st.res_u, &st.res_p, &speed])
            .all(|x| x.is_finite());
        if !finite || speed > FASTEST || sim.steady_divergence().is_some() || sim.failure().is_some() {
            stop = "diverged";
            break;
        }
        if st.done {
            stop = if st.converged { "converged" } else { "done" };
            break;
        }
        if i == FIRST && i < iterations && report(&run, &h, i, "iterations") == "settled" {
            break;
        }
        if Instant::now() > end {
            stop = "time";
            break;
        }
    }
    std::fs::write(out.join(format!("{tag}.csv")), &csv).unwrap();
    let n = h.res_u.len();
    report(&run, &h, n, stop);
    if let Some(d) = sim.steady_divergence_message() {
        println!("GUARD {tag}: {d}");
    }
    let m = |k: &str| sim.monitors.last(k).unwrap_or(f64::NAN);
    println!(
        "MASS {tag}: balance {:.2e}, y+ on the blade at most {:.2}, {n} iterations in {:.0} s",
        (m("m_in") + m("m_out")).abs() / m("m_in").abs(),
        m("yp_blade"),
        t0.elapsed().as_secs_f64()
    );
    if stop != "diverged" {
        sim.save_restart(&out.join(format!("{tag}.rcfd"))).unwrap();
    }
    sim.export_vtu(&out, &tag).unwrap();
}

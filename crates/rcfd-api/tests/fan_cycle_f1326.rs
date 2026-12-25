// ADR 1402: the record of this file, the primary ADR of its tests.
//! F-1326 (ADR 1402): the steady iteration of the small 120 mm fan of ADR 1381 cycles; one change per run says whether that belongs
//! to the outlet. No validation: no measured data of this fan exist. In the suite: the cases (P1), the mesh with the outlet twice as
//! far away (P2), the period and the criterion (P3) and the place of a swing (P4). The flow runs are one ignored test, `run_one_change`,
//! that reads its run from the environment:
//!
//! `F1326_RUN` (`base`, `radial`, `far`, `minmod`, `lowre`), `F1326_ITER`, `F1326_MINUTES` (the run stops itself), `F1326_OUT` (folder
//! of the case files, the tables of every iteration and of the swing of every cell, and the final fields).
//!
//! The case, the criterion and the flow through a patch are those of `first_fan_flow_f1312.rs`, which is not edited.

use rcfd_api::case::Case;
use rcfd_api::sim::{build_mesh, Simulation};
use rcfd_mesh::fan::Station;
use rcfd_mesh::fan_design::ComputerFan;
use rcfd_mesh::quality::check_mesh;
use rcfd_mesh::Mesh;
use rcfd_post::remap::RemapMethod;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const RHO: f64 = 1.2;
const NU: f64 = 1.5e-5;
const RPM: f64 = 3000.0;
const BLADES: f64 = 7.0;
/// Volume flow of the whole fan [m^3/s].
const FLOW: f64 = 0.018_368_35;
/// Total rise of the reduced-order model at the point [Pa], the scale of the static rise.
const SCALE: f64 = 32.6437;
/// Iterations over which a run has to stand still, and the least length of a run that can be judged.
const WINDOW: usize = 1000;
const LEAST: usize = 2000;
/// The length after which ADR 1381 judged.
const FIRST: usize = 3000;
/// Ten times the tip speed.
const FASTEST: f64 = 180.0;
/// Length of the outlet zone [m].
const OUTLET_ZONE: f64 = 0.015;
const RUNS: [&str; 5] = ["base", "radial", "far", "minmod", "lowre"];
const ZONES: [&str; 6] = ["ahead", "hub corner", "blade", "tip", "wake", "outlet"];

fn omega() -> f64 {
    RPM * std::f64::consts::TAU / 60.0
}

fn design() -> ComputerFan {
    ComputerFan::rom_reference()
}

/// Axial speed of the inflow [m/s].
fn inflow() -> f64 {
    let f = design();
    let r = f.r_tip + f.tip_gap;
    FLOW / (std::f64::consts::PI * (r * r - f.r_hub * f.r_hub))
}

/// `mesh.fan` of mesh C.
fn mesh_keys() -> Value {
    let f = design().axial_fan(0, 0.03, 0.04);
    let list = |get: fn(&Station) -> f64| -> Vec<f64> { f.stations.iter().map(get).collect() };
    json!({
        "n_blades": f.n_blades, "r_hub": f.r_hub, "r_tip": f.r_tip, "tip_clearance": f.tip_clearance,
        "axial_extent": f.axial_extent, "z_le_root": f.z_le_root,
        "station_radius": list(|s| s.radius), "station_chord": list(|s| s.chord),
        "station_stagger": list(|s| s.stagger.to_degrees()), "station_camber": list(|s| s.camber),
        "station_camber_pos": list(|s| s.camber_pos), "station_thickness": list(|s| s.thickness),
        "station_sweep": list(|s| s.sweep), "station_lean": list(|s| s.lean),
        "first_cell_height": 7e-5, "growth": 1.2, "topology": "c_grid", "c_grid_construction": "offset_seam",
        "n_up": 10, "n_chord": 28, "n_down": 14, "n_side": 10, "n_nose": 3, "n_core": 2, "n_span": 21, "n_gap": 9, "n_bl": 3
    })
}

/// The case of run `rom_reference/design/C/G` of ADR 1381, with other keys of `mesh.fan` for the run `far`.
fn base_case(fan: Value) -> Value {
    let (w, cz, f) = (omega(), inflow(), design());
    let k = 1.5 * (0.01 * cz).powi(2);
    let length = 0.07 * 2.0 * (f.r_tip + f.tip_gap - f.r_hub);
    let (ex, ey) = (format!("{w:?} [1/s] * y"), format!("-{w:?} [1/s] * x"));
    let moment = |p: &str| json!({"type": "moment", "patch": p, "direction": [0.0, 0.0, 1.0]});
    let on = |t: &str, p: &str| json!({"type": t, "patch": p});
    json!({
        "title": format!("rom_reference at {FLOW} m^3/s and {RPM} rpm, one passage, mesh C (F-1312, not validated)"),
        "mesh": {"source": "generator", "generator": "axial_fan_sector", "fan": fan},
        "physics": {"nu": NU, "rho": RHO},
        "turbulence": {"model": "k_omega_sst"},
        "initial": {"velocity": [0.0, 0.0, cz], "velocity_expression_x": ex, "velocity_expression_y": ey},
        "boundaries": {
            "inlet": {
                "velocity": "fixed", "velocity_value": [0.0, 0.0, cz], "velocity_expression_x": ex,
                "velocity_expression_y": ey, "turbulence": "inlet", "turbulence_spec": "values", "k_value": k,
                "omega_value": k.sqrt() / (0.09f64.powf(0.25) * length)
            },
            "outlet": {"velocity": "zero_gradient", "pressure": "fixed"},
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
            "algorithm": "simplec", "convection": "upwind", "max_iterations": 100_000, "tolerance_u": 1e-9, "tolerance_p": 1e-9
        },
        "reports": {
            "m_blade": moment("blade"), "m_hub": moment("hub"), "m_shroud": moment("shroud"),
            "m_in": on("mass_flow", "inlet"), "m_out": on("mass_flow", "outlet"),
            "p_in": on("area_average", "inlet"), "p_out": on("area_average", "outlet"),
            "yp_blade": {"type": "y_plus", "patch": "blade", "statistic": "max"}
        }
    })
}

/// The one change of a run.
fn change(run: &str, c: &mut Value) {
    match run {
        "base" => {}
        "radial" => {
            c["boundaries"]["outlet"] = json!({
                "bc_kind": "radial_equilibrium_outlet", "radial_reference": "area_average", "bc_pressure": 0.0,
                "radial_frame_rate": omega()
            });
        }
        "far" => {
            let n = far_count().expect("a mesh by the rule of ADR 1402");
            c["mesh"]["fan"]["axial_extent"] = json!(far_extent());
            c["mesh"]["fan"]["n_down"] = json!(n);
        }
        "minmod" => c["solver"]["convection"] = json!("tvd_minmod"),
        "lowre" => c["turbulence"]["wall_omega"] = json!("low_re"),
        n => panic!("unknown run {n}"),
    }
}

/// The text of the case file.
fn case_text(run: &str) -> String {
    let mut c = base_case(mesh_keys());
    change(run, &mut c);
    Case::from_json(&c).unwrap_or_else(|e| panic!("{run}: {e:?}")).to_toml()
}

fn far_extent() -> f64 {
    mesh_keys()["axial_extent"].as_f64().unwrap() + 0.04
}

/// The longest cell [m] at the outlet: volume over face area.
fn outlet_cell(m: &Mesh) -> f64 {
    let (own, sf, vol) = (m.owner(), m.face_area_vectors(), m.cell_volumes());
    m.patch("outlet")
        .unwrap()
        .faces()
        .map(|f| vol[own[f]] / sf[f][2].abs())
        .fold(0.0, f64::max)
}

fn mesh_with(extent: f64, n_down: u64) -> Option<Mesh> {
    let mut keys = mesh_keys();
    keys["axial_extent"] = json!(extent);
    keys["n_down"] = json!(n_down);
    build_mesh(&Case::from_json(&base_case(keys)).unwrap()).ok()
}

/// `n_down` of the run `far`: the smallest even number above 14 with which the outlet's cells are not longer than in `base`, the
/// angle is at most 70 degrees and the skewness at most 4.
fn far_count() -> Option<u64> {
    let own = outlet_cell(&mesh_with(far_extent() - 0.04, 14).unwrap());
    (16..=40).step_by(2).find(|n| {
        mesh_with(far_extent(), *n).is_some_and(|m| {
            let (q, l) = (check_mesh(&m), outlet_cell(&m));
            println!(
                "FAR n_down {n}: {} cells, {:.2} degrees, skewness {:.3}, outlet cell {:.3} mm against {:.3}",
                q.n_cells,
                q.max_non_orthogonality,
                q.max_skewness,
                1e3 * l,
                1e3 * own
            );
            l <= own && q.max_non_orthogonality <= 70.0 && q.max_skewness <= 4.0
        })
    })
}

/// What the criterion looks at, one entry per iteration.
#[derive(Default)]
struct History {
    res_u: Vec<f64>,
    res_p: Vec<f64>,
    /// Rotor torque [N m].
    torque: Vec<f64>,
    /// Static rise [Pa].
    rise: Vec<f64>,
    /// Flow back through the outlet as a share of the net flow.
    back: Vec<f64>,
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

/// The verdict of ADR 1381 for a run that ends after `n` iterations.
fn verdict(h: &History, n: usize, stop: &str) -> &'static str {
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
        && range(r) / SCALE <= 5e-3;
    if ok {
        "settled"
    } else {
        "not settled"
    }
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

/// The zone of every cell, as an index into [`ZONES`].
fn zones(m: &Mesh) -> Vec<usize> {
    let (f, cf) = (design(), m.face_centres());
    let z_of = |patch: &str| m.patch(patch).unwrap().faces().map(|f| cf[f][2]).collect::<Vec<_>>();
    let blade = z_of("blade");
    let (z0, z1) = (largest(&blade) - range(&blade), largest(&blade));
    let end = largest(&z_of("outlet"));
    m.cell_centres()
        .iter()
        .map(|c| {
            let s = (c[0].hypot(c[1]) - f.r_hub) / (f.r_tip - f.r_hub);
            let name = if c[2] < z0 {
                "ahead"
            } else if c[2] > end - OUTLET_ZONE {
                "outlet"
            } else if c[2] > z1 {
                "wake"
            } else if s < 0.15 {
                "hub corner"
            } else if s > 0.9 {
                "tip"
            } else {
                "blade"
            };
            ZONES.iter().position(|n| *n == name).unwrap()
        })
        .collect()
}

/// The share of each zone in the volume of the cells with the largest swing that together fill 1 % of the mesh.
fn seat(swing: &[f64], vol: &[f64], zone: &[usize]) -> [f64; 6] {
    let mut order: Vec<usize> = (0..swing.len()).collect();
    order.sort_by(|a, b| swing[*b].total_cmp(&swing[*a]));
    let want = 0.01 * vol.iter().sum::<f64>();
    let (mut share, mut sum) = ([0.0; 6], 0.0);
    for c in order {
        if sum >= want {
            break;
        }
        sum += vol[c];
        share[zone[c]] += vol[c];
    }
    share.map(|v| v / sum)
}

/// Smallest and largest value of the velocity components and the pressure of every cell over a window.
struct Bounds {
    lo: Vec<[f64; 4]>,
    hi: Vec<[f64; 4]>,
}

impl Bounds {
    fn new(n: usize) -> Bounds {
        Bounds {
            lo: vec![[f64::INFINITY; 4]; n],
            hi: vec![[f64::NEG_INFINITY; 4]; n],
        }
    }

    fn see(&mut self, u: &[[f64; 3]], p: &[f64]) {
        for (c, (u, p)) in u.iter().zip(p).enumerate() {
            for (q, v) in [u[0], u[1], u[2], *p].into_iter().enumerate() {
                self.lo[c][q] = self.lo[c][q].min(v);
                self.hi[c][q] = self.hi[c][q].max(v);
            }
        }
    }

    /// Swing of the velocity [m/s] and of the pressure [Pa] of every cell.
    fn swing(&self) -> (Vec<f64>, Vec<f64>) {
        let d = |c: usize, q: usize| self.hi[c][q] - self.lo[c][q];
        let n = self.lo.len();
        (
            (0..n).map(|c| d(c, 0).hypot(d(c, 1)).hypot(d(c, 2))).collect(),
            (0..n).map(|c| RHO * d(c, 3)).collect(),
        )
    }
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
fn p1_every_run_is_a_case_file_with_its_one_change() {
    let of = |run: &str| {
        let text = case_text(run);
        let c = Case::parse_toml(&text).unwrap_or_else(|e| panic!("{run}: {e:?}"));
        assert_eq!(c.to_toml(), text, "{run}");
        let mut all = BTreeMap::new();
        flat("", &c.tree.to_json(), &mut all);
        all
    };
    let base = of("base");
    for (run, keys) in [
        (
            "radial",
            &[
                "boundaries.outlet.bc_kind",
                "boundaries.outlet.bc_pressure",
                "boundaries.outlet.pressure",
                "boundaries.outlet.radial_frame_rate",
                "boundaries.outlet.radial_reference",
                "boundaries.outlet.velocity",
            ][..],
        ),
        ("far", &["mesh.fan.axial_extent", "mesh.fan.n_down"][..]),
        ("minmod", &["solver.convection"][..]),
        ("lowre", &["turbulence.wall_omega"][..]),
    ] {
        let other = of(run);
        let differ: Vec<&str> = base
            .keys()
            .chain(other.keys().filter(|k| !base.contains_key(*k)))
            .filter(|k| base.get(*k) != other.get(*k))
            .map(String::as_str)
            .collect();
        println!("P1 {run}: {differ:?}");
        // `velocity` and `pressure` must be at their defaults beside a kind; they differ only where the base's words are not that
        assert!(differ.iter().all(|k| keys.contains(k)), "P1 {run}: {differ:?}");
        let must = if run == "radial" { &keys[..1] } else { keys };
        assert!(must.iter().all(|k| differ.contains(k)), "P1 {run}: {differ:?}");
    }
}

#[test]
fn p2_the_far_outlet_has_a_mesh_by_the_rule() {
    let n = far_count().expect("P2: no n_down up to 40");
    let z = |m: &Mesh| {
        let cf = m.face_centres();
        largest(&m.patch("outlet").unwrap().faces().map(|f| cf[f][2]).collect::<Vec<_>>())
    };
    let (near, far) = (
        mesh_with(far_extent() - 0.04, 14).unwrap(),
        mesh_with(far_extent(), n).unwrap(),
    );
    println!("P2 n_down {n}: outlet at {:.4} m against {:.4}", z(&far), z(&near));
    assert!((z(&far) - z(&near) - 0.04).abs() < 1e-9);
}

#[test]
fn p3_the_period_and_the_criterion_on_made_up_series() {
    let x: Vec<f64> = (0..WINDOW).map(|n| n as f64).collect();
    let wave = |t: f64| (std::f64::consts::TAU * t / 164.0).sin();
    let of = |f: &dyn Fn(f64) -> f64| period(&x.iter().map(|n| f(*n)).collect::<Vec<_>>(), SCALE);
    let (n, c) = of(&|n| 7.0 + 8.0 * wave(n) + 1e-3 * n).unwrap();
    println!("P3 period {n}, correlation {c:.3}");
    assert!(n.abs_diff(164) <= 1, "{n}");
    // a small congruential generator: no period
    let mut state = 1u64;
    let noise: Vec<f64> = (0..WINDOW)
        .map(|_| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (state >> 40) as f64 / f64::from(1 << 24)
        })
        .collect();
    assert_eq!(period(&noise, 1.0), None);
    assert_eq!(of(&|_| 7.0), None);
    let run = |torque: &dyn Fn(f64) -> f64, res: f64| {
        let t: Vec<f64> = (0..FIRST).map(|n| torque(n as f64)).collect();
        let h = History {
            res_u: vec![res; FIRST],
            res_p: vec![1e-6; FIRST],
            rise: vec![7.0; FIRST],
            torque: t,
            back: Vec::new(),
        };
        verdict(&h, FIRST, "iterations")
    };
    assert_eq!(run(&|_| 3e-3, 1e-6), "settled");
    assert_eq!(run(&|_| 3e-3, 2e-4), "not settled");
    assert_eq!(run(&|n| 3e-3 * (1.0 + 1e-5 * n), 1e-6), "not settled");
    assert_eq!(run(&|n| 3e-3 * (1.0 + 0.005 * wave(n)), 1e-6), "not settled");
    assert_eq!(verdict(&History::default(), 0, "diverged"), "diverged");
}

#[test]
fn p4_a_swing_is_found_in_its_zone() {
    let m = mesh_with(far_extent() - 0.04, 14).unwrap();
    let (f, vol, cc, zone) = (design(), m.cell_volumes(), m.cell_centres(), zones(&m));
    let total: f64 = vol.iter().sum();
    for (q, name) in ZONES.iter().enumerate() {
        let mut b = Bounds::new(vol.len());
        for sign in [-1.0, 1.0] {
            let u: Vec<[f64; 3]> = zone
                .iter()
                .map(|z| {
                    if *z == q {
                        [0.0, 2.0 * sign, 1.0]
                    } else {
                        [0.1 * sign, 5.0, 0.0]
                    }
                })
                .collect();
            b.see(&u, &vec![0.0; vol.len()]);
        }
        let share = seat(&b.swing().0, vol, &zone);
        let cells: Vec<usize> = (0..vol.len()).filter(|c| zone[*c] == q).collect();
        let r = mean(&cells.iter().map(|c| cc[*c][0].hypot(cc[*c][1])).collect::<Vec<_>>());
        let v = cells.iter().map(|c| vol[*c]).sum::<f64>() / total;
        println!(
            "P4 {name}: {} cells, {:.1} % of the volume, mean radius {:.4} m, share {:.2}",
            cells.len(),
            100.0 * v,
            r,
            share[q]
        );
        assert!(share[q] > 0.5, "P4 {name}: {share:?}");
        // the names mean what they say
        match *name {
            "hub corner" => assert!(r < f.r_hub + 0.15 * (f.r_tip - f.r_hub)),
            "tip" => assert!(r > f.r_tip - 0.1 * (f.r_tip - f.r_hub)),
            _ => {}
        }
    }
}

/// The lines of one window that ends after `n` iterations.
fn report(tag: &str, h: &History, n: usize, stop: &str) {
    let v = verdict(h, n, stop);
    if n < WINDOW {
        println!("VERDICT {tag} at {n}: {v}, stop {stop}");
        return;
    }
    let w = n - WINDOW..n;
    let (t, r, b) = (&h.torque[w.clone()], &h.rise[w.clone()], &h.back[w.clone()]);
    println!(
        "VERDICT {tag} at {n}: {v}, stop {stop}; residuals u {:.2e} p {:.2e} at most; period of the static rise {:?}, of the torque {:?}",
        largest(&h.res_u[w.clone()]),
        largest(&h.res_p[w]),
        period(r, SCALE),
        period(t, mean(t).abs())
    );
    println!(
        "WINDOW {tag} at {n}: torque mean {:.6e} N m, range {:.6}; static rise mean {:.4} Pa, range {:.4} Pa, {:.4} of the scale; backflow mean {:.4}, range {:.4}",
        mean(t),
        range(t) / mean(t).abs(),
        mean(r),
        range(r),
        range(r) / SCALE,
        mean(b),
        range(b)
    );
}

/// Where the swing of a window sits; writes it for every cell.
fn place(sim: &Simulation, tag: &str, n: usize, b: &Bounds, zone: &[usize], out: &Path) {
    let m = &sim.geom.mesh;
    let (cc, vol) = (m.cell_centres(), m.cell_volumes());
    let (su, sp) = b.swing();
    for (what, s, unit) in [("velocity", &su, "m/s"), ("pressure", &sp, "Pa")] {
        let share = seat(s, vol, zone);
        let of = |q: usize| {
            let cells = || zone.iter().enumerate().filter(move |(_, z)| **z == q).map(|(c, _)| c);
            cells().map(|c| s[c] * vol[c]).sum::<f64>() / cells().map(|c| vol[c]).sum::<f64>()
        };
        let line: Vec<String> = (0..6)
            .map(|q| format!("{} {:.2} ({:.3} {unit})", ZONES[q], share[q], of(q)))
            .collect();
        println!(
            "SEAT {tag} at {n}, {what}: share of the largest swing (mean swing): {}",
            line.join(", ")
        );
        let mut order: Vec<usize> = (0..s.len()).collect();
        order.sort_by(|a, b| s[*b].total_cmp(&s[*a]));
        for c in order.into_iter().take(8) {
            println!(
                "TOP {tag} at {n}, {what}: {:.4} {unit} at r {:.4} z {:.4}, {}",
                s[c],
                cc[c][0].hypot(cc[c][1]),
                cc[c][2],
                ZONES[zone[c]]
            );
        }
    }
    let mut csv = String::from("x,y,z,volume,zone,swing_u,swing_p\n");
    for c in 0..vol.len() {
        let _ = writeln!(
            csv,
            "{:.6e},{:.6e},{:.6e},{:.4e},{},{:.4e},{:.4e}",
            cc[c][0], cc[c][1], cc[c][2], vol[c], ZONES[zone[c]], su[c], sp[c]
        );
    }
    std::fs::write(out.join(format!("{tag}-swing-{n}.csv")), csv).unwrap();
}

/// Runs a simulation, writes the table of every iteration and says what the run gives. Returns how it stopped.
fn march(sim: &mut Simulation, tag: &str, iterations: usize, end: Instant, out: &Path) -> &'static str {
    let cz = inflow();
    let zone = zones(&sim.geom.mesh);
    let vol = sim.geom.mesh.cell_volumes().to_vec();
    let mut size = [0.0; 6];
    zone.iter().zip(&vol).for_each(|(z, v)| size[*z] += v);
    let mut csv = String::from(
        "iteration,res_u,res_p,continuity,m_blade,m_hub,m_shroud,m_in,m_out,p_in,p_out,total,back,max_speed",
    );
    for z in ZONES {
        let _ = write!(csv, ",uz {z},p {z}");
    }
    csv.push('\n');
    let (mut h, mut bounds) = (History::default(), Bounds::new(vol.len()));
    let t0 = Instant::now();
    let mut stop = "iterations";
    for i in 1..=iterations {
        let st = sim.step();
        let s = sim.simple_solver().unwrap();
        let speed =
            s.u.values
                .iter()
                .map(|v| v[0].hypot(v[1]).hypot(v[2]))
                .fold(0.0, f64::max);
        if (i - 1) % WINDOW == 0 {
            bounds = Bounds::new(vol.len());
        }
        bounds.see(&s.u.values, &s.p.values);
        let mut means = [[0.0; 2]; 6];
        for (c, z) in zone.iter().enumerate() {
            means[*z][0] += vol[c] / size[*z] * s.u.values[c][2];
            means[*z][1] += vol[c] / size[*z] * RHO * s.p.values[c];
        }
        let m = |k: &str| sim.monitors.last(k).unwrap_or(f64::NAN);
        let torque = -BLADES * (m("m_blade") + m("m_hub"));
        let rise = RHO * (m("p_out") - m("p_in") - 0.5 * cz * cz);
        let (from, to) = (through(sim, "inlet"), through(sim, "outlet"));
        let _ = write!(csv, "{i},{:e},{:e},{:e}", st.res_u, st.res_p, st.continuity);
        for k in ["m_blade", "m_hub", "m_shroud", "m_in", "m_out", "p_in", "p_out"] {
            let _ = write!(csv, ",{:e}", m(k));
        }
        let _ = write!(csv, ",{:e},{:e},{speed:e}", to[1] - from[1], to[3]);
        for z in means {
            let _ = write!(csv, ",{:e},{:e}", z[0], z[1]);
        }
        csv.push('\n');
        h.res_u.push(st.res_u);
        h.res_p.push(st.res_p);
        h.torque.push(torque);
        h.rise.push(rise);
        h.back.push(to[3]);
        if i % 100 == 0 || st.done {
            println!(
                "{tag} {i:5}: torque {torque:.5e} N m, static rise {rise:.4} Pa, backflow {:.3}, u {:.2e} p {:.2e} c {:.2e}, speed {speed:.1} | {:.0} s",
                to[3],
                st.res_u,
                st.res_p,
                st.continuity,
                t0.elapsed().as_secs_f64()
            );
        }
        let finite = [st.res_u, st.res_p, torque, rise, speed].iter().all(|x| x.is_finite());
        if !finite || speed > FASTEST || sim.steady_divergence().is_some() || sim.failure().is_some() {
            stop = "diverged";
            break;
        }
        if st.done {
            stop = if st.converged { "converged" } else { "done" };
            break;
        }
        if i == FIRST && i < iterations {
            report(tag, &h, i, "iterations");
            place(sim, tag, i, &bounds, &zone, out);
        }
        if Instant::now() > end {
            stop = "time";
            break;
        }
    }
    std::fs::write(out.join(format!("{tag}.csv")), &csv).unwrap();
    let n = h.res_u.len();
    report(tag, &h, n, stop);
    if n >= WINDOW && n % WINDOW == 0 {
        place(sim, tag, n, &bounds, &zone, out);
    }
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
    stop
}

#[test]
#[ignore = "one flow run of ADR 1402, chosen by the environment"]
fn run_one_change() {
    let env = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
    let run = env("F1326_RUN").expect("F1326_RUN");
    assert!(RUNS.contains(&run.as_str()), "{run}");
    let iterations: usize = env("F1326_ITER").map_or(6000, |v| v.parse().unwrap());
    let minutes: f64 = env("F1326_MINUTES").map_or(1e6, |v| v.parse().unwrap());
    let end = Instant::now() + Duration::from_secs_f64(60.0 * minutes);
    let out = PathBuf::from(env("F1326_OUT").expect("F1326_OUT"));
    std::fs::create_dir_all(&out).unwrap();
    // every run starts from its case file
    let open = |run: &str| {
        let file = out.join(format!("{run}.toml"));
        std::fs::write(&file, case_text(run)).unwrap();
        let sim = Simulation::new(&Case::parse_toml(&std::fs::read_to_string(&file).unwrap()).unwrap());
        let sim = sim.unwrap_or_else(|e| panic!("{e:?}"));
        let q = check_mesh(&sim.geom.mesh);
        println!(
            "RUN {run}: {} cells, {:.2} degrees, skewness {:.3}, {}",
            q.n_cells,
            q.max_non_orthogonality,
            q.max_skewness,
            std::env::consts::OS
        );
        sim
    };
    let mut sim = open(&run);
    let stop = march(&mut sim, &run, iterations, end, &out);
    sim.export_vtu(&out, &run).unwrap();
    if run == "minmod" && stop == "diverged" {
        let mut first = open("base");
        assert_ne!(march(&mut first, "minmod-start", 1000, end, &out), "diverged");
        let file = out.join("minmod-start.rcfd");
        first.save_restart(&file).unwrap();
        let mut again = open("minmod");
        again.restart_from(&file, RemapMethod::Gradient, None).unwrap();
        march(&mut again, "minmod-restarted", iterations, end, &out);
        again.export_vtu(&out, "minmod-restarted").unwrap();
    }
}

// ADR 1397: the record of this file, the primary ADR of its tests.
//! F-1324 (ADR 1397): convection schemes for the flow of the 120 mm fan of the library, on the seam-offset meshes of ADR 1381.
//! No validation: no measured data of this fan exist. In the suite: what every scheme makes of a flow without swirl on this mesh
//! (S1 to S3), the cases (P1), the grid convergence index (P2) and the criterion of a settled run (P3). The flow runs are one
//! ignored test, `run_one_scheme`, that reads its run from the environment:
//!
//! `F1324_RUN` (flow/mesh/arm/change, as `design/M/T/none`), `F1324_START` (`upwind`, `rest` or a restart file), `F1324_ITER`,
//! `F1324_MINUTES` (the run stops itself), `F1324_OUT` (folder of the case files, the tables of every iteration and the
//! restart files).

use rcfd_api::case::Case;
use rcfd_api::sim::{build_mesh, conv_scheme, Simulation};
use rcfd_fv::bc::FaceCoeffs;
use rcfd_fv::convection::convection;
use rcfd_fv::gradient::{least_squares, limiter, Limiter};
use rcfd_mesh::fan::Station;
use rcfd_mesh::fan_design::ComputerFan;
use rcfd_mesh::quality::check_mesh;
use rcfd_post::remap::RemapMethod;
use serde_json::{json, Value};
use std::fmt::Write as _;
use std::path::PathBuf;
use std::time::Instant;

const RHO: f64 = 1.2;
const NU: f64 = 1.5e-5;
const RPM: f64 = 3000.0;
const BLADES: f64 = 7.0;
/// Iterations over which a run has to stand still, and the least length of a run that can be judged.
const WINDOW: usize = 1000;
const LEAST: usize = 2000;
/// Largest range over the window: of the mean, and for the static rise of the total rise of the reduced-order model [Pa].
const RANGE: f64 = 5e-3;
const MODEL_RISE: f64 = 69.32;
/// Ten times the tip speed.
const FASTEST: f64 = 180.0;
/// The mean over the window of ADR 1381 for the wall torque on mesh M [N m].
const WALL_TORQUE: f64 = 0.012556;

fn omega() -> f64 {
    RPM * std::f64::consts::TAU / 60.0
}

/// One run of ADR 1397.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Run<'a> {
    flow: &'a str,
    mesh: &'a str,
    arm: &'a str,
    change: &'a str,
}

impl<'a> Run<'a> {
    fn parse(s: &'a str) -> Run<'a> {
        let v: Vec<&str> = s.split('/').collect();
        assert_eq!(v.len(), 4, "{s}: flow/mesh/arm/change");
        Run {
            flow: v[0],
            mesh: v[1],
            arm: v[2],
            change: v[3],
        }
    }

    fn tag(&self) -> String {
        format!("{}-{}-{}-{}", self.flow, self.mesh, self.arm, self.change)
    }

    /// The `upwind` run this one starts from: the same flow, mesh and wall, the default relaxation.
    fn upwind(&self) -> Run<'a> {
        Run {
            arm: "U",
            change: if self.change == "low_re" { "low_re" } else { "none" },
            ..*self
        }
    }

    /// Volume flow of the whole fan [m^3/s].
    fn flow(&self) -> f64 {
        match self.flow {
            "design" => 0.065025,
            "mid" => 0.0554625,
            "low" => 0.0459,
            p => panic!("unknown flow {p}"),
        }
    }

    /// Axial speed of the inflow [m/s].
    fn inflow(&self) -> f64 {
        let f = ComputerFan::default();
        let r = f.r_tip + f.tip_gap;
        self.flow() / (std::f64::consts::PI * (r * r - f.r_hub * f.r_hub))
    }

    fn mesh_keys(&self) -> Value {
        let (counts, first) = match self.mesh {
            "C" => ([10, 28, 14, 10, 3, 2, 21, 9, 3], 7e-5),
            "M" => ([14, 40, 20, 14, 4, 2, 30, 12, 4], 5e-5),
            "F" => ([20, 56, 28, 20, 6, 3, 42, 17, 5], 3.5e-5),
            "W" => ([14, 40, 20, 16, 4, 2, 30, 16, 6], 2.5e-5),
            m => panic!("unknown mesh {m}"),
        };
        let f = ComputerFan::default().axial_fan(0, 0.03, 0.04);
        let list = |get: fn(&Station) -> f64| -> Vec<f64> { f.stations.iter().map(get).collect() };
        let mut keys = json!({
            "n_blades": f.n_blades, "r_hub": f.r_hub, "r_tip": f.r_tip, "tip_clearance": f.tip_clearance,
            "axial_extent": f.axial_extent, "z_le_root": f.z_le_root,
            "station_radius": list(|s| s.radius), "station_chord": list(|s| s.chord),
            "station_stagger": list(|s| s.stagger.to_degrees()), "station_camber": list(|s| s.camber),
            "station_camber_pos": list(|s| s.camber_pos), "station_thickness": list(|s| s.thickness),
            "station_sweep": list(|s| s.sweep), "station_lean": list(|s| s.lean),
            "first_cell_height": first, "topology": "c_grid", "c_grid_construction": "offset_seam", "growth": 1.2
        });
        let names = [
            "n_up", "n_chord", "n_down", "n_side", "n_nose", "n_core", "n_span", "n_gap", "n_bl",
        ];
        for (k, n) in names.iter().zip(counts) {
            keys[*k] = json!(n);
        }
        keys
    }

    fn solver(&self) -> Value {
        let mut s = json!({
            "algorithm": "simplec", "convection": "upwind", "max_iterations": 100_000, "tolerance_u": 1e-9, "tolerance_p": 1e-9
        });
        match self.arm {
            "U" => {}
            "T" => s["convection"] = json!("tvd_minmod"),
            "L" => {
                s["convection"] = json!("linear_upwind");
                s["linear_upwind_limiter"] = json!("barth_jespersen");
            }
            n => panic!("unknown arm {n}"),
        }
        match self.change {
            "none" | "low_re" => {}
            "K1" => s["velocity_correction"] = json!("face_flux"),
            "K2" => s["alpha_p"] = json!(0.5),
            "K3" => s["alpha_u"] = json!(0.7),
            n => panic!("unknown change {n}"),
        }
        s
    }

    /// The text of the case file.
    fn case_text(&self) -> String {
        let (w, cz, f) = (omega(), self.inflow(), ComputerFan::default());
        let k = 1.5 * (0.01 * cz).powi(2);
        let length = 0.07 * 2.0 * (f.r_tip + f.tip_gap - f.r_hub);
        let (ex, ey) = (format!("{w:?} [1/s] * y"), format!("-{w:?} [1/s] * x"));
        let moment = |p: &str| json!({"type": "moment", "patch": p, "direction": [0.0, 0.0, 1.0]});
        let on = |t: &str, p: &str| json!({"type": t, "patch": p});
        let case = json!({
            "title": format!("ComputerFan::default() at {} m^3/s and {RPM} rpm, one passage, {} (F-1324, not validated)", self.flow(), self.tag()),
            "mesh": {"source": "generator", "generator": "axial_fan_sector", "fan": self.mesh_keys()},
            "physics": {"nu": NU, "rho": RHO},
            "turbulence": {
                "model": "k_omega_sst", "wall_omega": if self.change == "low_re" { "low_re" } else { "automatic" }
            },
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
            "solver": self.solver(),
            "reports": {
                "m_blade": moment("blade"), "m_hub": moment("hub"), "m_shroud": moment("shroud"),
                "m_in": on("mass_flow", "inlet"), "m_out": on("mass_flow", "outlet"),
                "p_in": on("area_average", "inlet"), "p_out": on("area_average", "outlet"),
                "yp_blade": {"type": "y_plus", "patch": "blade", "statistic": "max"},
                "yp_mean": {"type": "y_plus", "patch": "blade", "statistic": "average"}
            }
        });
        Case::from_json(&case)
            .unwrap_or_else(|e| panic!("{}: {e:?}", self.tag()))
            .to_toml()
    }

    fn case(&self) -> Case {
        Case::parse_toml(&self.case_text()).unwrap_or_else(|e| panic!("{}: {e:?}", self.tag()))
    }
}

/// What the criterion looks at, one entry per iteration: rotor torque of the walls, balance torque [N m], total rise and static
/// rise [Pa].
type Monitors = [Vec<f64>; 4];

/// Mean and range over the window.
fn window(x: &[f64]) -> (f64, f64) {
    let w = &x[x.len().saturating_sub(WINDOW)..];
    let (lo, hi) = w
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(*v), b.max(*v)));
    (w.iter().sum::<f64>() / w.len() as f64, hi - lo)
}

/// The verdict of ADR 1397; `grown`: the message of F-1315 stands at the end.
fn verdict(h: &Monitors, stop: &str, grown: bool) -> (&'static str, String) {
    if stop == "diverged" {
        return ("diverged", String::new());
    }
    if stop == "converged" {
        return ("settled", "residuals below the tolerance".into());
    }
    let n = h[0].len();
    if n < LEAST {
        return ("not settled", format!("only {n} iterations"));
    }
    let mut ranges = [0.0; 4];
    for (i, x) in h.iter().enumerate() {
        let (mean, range) = window(x);
        ranges[i] = range / if i == 3 { MODEL_RISE } else { mean.abs() };
    }
    let ok = !grown && ranges.iter().all(|r| *r <= RANGE);
    (
        if ok { "settled" } else { "not settled" },
        format!("grown: {grown}; ranges over {WINDOW} iterations of torque, balance, total, static: {ranges:.6?}"),
    )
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

/// `Q dp_t / (T omega)`.
fn efficiency(flow: f64, total_rise: f64, torque: f64) -> f64 {
    flow * total_rise / (torque * omega())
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

/// The names of `solver.convection`, without `upwind`.
const OTHERS: [&str; 13] = [
    "tvd_minmod",
    "linear_upwind",
    "central",
    "quick",
    "tvd_van_leer",
    "tvd_van_albada",
    "tvd_superbee",
    "tvd_muscl",
    "tvd_koren",
    "blended",
    "high_resolution",
    "compressive",
    "bounded_central",
];

/// Torque [N m] of the whole fan that a scheme makes of a flow without swirl, `[inside, at the seam]`: the uniform axial flow
/// seen from the rotor, on the mesh of `sim`. The convection operator of the solver less the exact face values, times the arm of
/// the cell, with the sign of the false part of the balance.
fn false_torque(sim: &Simulation, speed: f64, scheme: &str, limited: bool) -> [f64; 2] {
    let g = &sim.geom;
    let (cc, cf, sf) = (g.mesh.cell_centres(), g.mesh.face_centres(), g.mesh.face_area_vectors());
    let (own, nei) = (g.mesh.owner(), g.mesh.neighbour());
    let exact = |x: [f64; 3]| [omega() * x[1], -omega() * x[0], speed];
    let mut u = sim.velocity().clone();
    for (v, x) in u.values.iter_mut().zip(cc) {
        *v = exact(*x);
    }
    let phi: Vec<f64> = (0..g.mesh.n_faces())
        .map(|f| {
            let v = exact(cf[f]);
            v[0] * sf[f][0] + v[1] * sf[f][1] + v[2] * sf[f][2]
        })
        .collect();
    let is_seam = |f: usize| f >= g.n_internal && g.coupled_face[f - g.n_internal];
    let scheme = conv_scheme(scheme).unwrap();
    let mut sums = [0.0; 2];
    for k in 0..2 {
        let cells: Vec<f64> = u.values.iter().map(|v| v[k]).collect();
        let mut bc = u.boundary_coeffs(g, k);
        for f in (g.n_internal..g.mesh.n_faces()).filter(|f| !is_seam(*f)) {
            bc[f - g.n_internal] = FaceCoeffs::from_value(0.0, exact(cf[f])[k], 1.0);
        }
        let values: Vec<f64> = (g.n_internal..g.mesh.n_faces())
            .map(|f| bc[f - g.n_internal].value(cells[own[f]]))
            .collect();
        let mut grad = least_squares(g, &cells, &values);
        if limited {
            let psi = limiter(g, &cells, &values, &grad, Limiter::BarthJespersen);
            for (v, s) in grad.iter_mut().zip(psi) {
                *v = v.map(|x| s * x);
            }
        }
        for (part, sum) in sums.iter_mut().enumerate() {
            // the operator is linear in the flux: only the faces of this part carry one
            let flux: Vec<f64> = (0..phi.len())
                .map(|f| {
                    let mine = if part == 1 { is_seam(f) } else { f < g.n_internal };
                    if mine {
                        phi[f]
                    } else {
                        0.0
                    }
                })
                .collect();
            let m = convection(g, &flux, &cells, &bc, scheme, Some(&grad));
            let mut out: Vec<f64> = (0..cells.len()).map(|c| m.a.diag[c] * cells[c] - m.b[c]).collect();
            for f in 0..g.n_internal {
                out[own[f]] += m.a.upper[f] * cells[nei[f]];
                out[nei[f]] += m.a.lower[f] * cells[own[f]];
            }
            for f in 0..phi.len() {
                let through = flux[f] * exact(cf[f])[k];
                out[own[f]] -= through;
                if f < g.n_internal {
                    out[nei[f]] += through;
                }
            }
            // z x x: the arm of the y component is x, that of the x component -y
            let arm = |x: [f64; 3]| if k == 0 { -x[1] } else { x[0] };
            *sum -= BLADES * RHO * out.iter().zip(cc).map(|(o, x)| o * arm(*x)).sum::<f64>();
        }
    }
    sums
}

#[test]
fn s_what_every_scheme_makes_of_a_flow_without_swirl() {
    let r = Run::parse("design/C/T/none");
    let sim = Simulation::new(&r.case()).unwrap_or_else(|e| panic!("{e:?}"));
    let of = |name: &str, limited: bool| {
        let [inside, seam] = false_torque(&sim, r.inflow(), name, limited);
        println!(
            "S {name}{}: {:.4e} N m, inside {inside:.4e}, seam {seam:.4e}",
            if limited { " + barth_jespersen" } else { "" },
            inside + seam
        );
        inside + seam
    };
    let upwind = of("upwind", false);
    for name in OTHERS {
        of(name, false);
    }
    assert!(upwind.abs() >= 1e-3, "S2: {upwind:e}");
    let (t, l) = (of("tvd_minmod", false), of("linear_upwind", true));
    let limit = 0.02 * WALL_TORQUE;
    assert!(
        t.abs() <= limit && l.abs() <= limit,
        "S1: T {t:e}, L {l:e}, limit {limit:e}"
    );
}

#[test]
fn p1_every_run_is_a_case_file_with_its_own_settings() {
    let mut runs: Vec<Run> = Vec::new();
    for mesh in ["C", "M", "F"] {
        for arm in ["U", "T", "L"] {
            for change in ["none", "K1", "K2", "K3"] {
                runs.push(Run {
                    flow: "design",
                    mesh,
                    arm,
                    change,
                });
            }
        }
    }
    for s in ["design/W/T/none", "design/W/L/low_re", "mid/M/T/none", "low/M/L/none"] {
        runs.push(Run::parse(s));
    }
    for r in runs {
        let c = r.case();
        assert_eq!(Case::parse_toml(&c.to_toml()).unwrap().to_toml(), c.to_toml(), "{r:?}");
        let get = |k: &str| c.tree.get(k).unwrap_or_else(|_| panic!("{k}"));
        let (scheme, limiter) = match r.arm {
            "T" => ("tvd_minmod", "none"),
            "L" => ("linear_upwind", "barth_jespersen"),
            _ => ("upwind", "none"),
        };
        let pick = |change: &str, there: Value, else_: Value| if r.change == change { there } else { else_ };
        for (key, want) in [
            ("solver.algorithm", json!("simplec")),
            ("solver.convection", json!(scheme)),
            ("solver.linear_upwind_limiter", json!(limiter)),
            (
                "solver.velocity_correction",
                pick("K1", json!("face_flux"), json!("gradient")),
            ),
            ("solver.alpha_p", pick("K2", json!(0.5), json!(1.0))),
            ("solver.alpha_u", pick("K3", json!(0.7), json!(0.9))),
            (
                "turbulence.wall_omega",
                pick("low_re", json!("low_re"), json!("automatic")),
            ),
        ] {
            let is = get(key);
            let same = is
                .as_str()
                .map_or(is.as_f64() == want.as_f64(), |s| Some(s) == want.as_str());
            assert!(same, "P1 {r:?} {key}: {want}");
        }
        let inflow: Value = serde_json::from_str(&c.to_json_string()).unwrap();
        let speed = inflow["boundaries"]["inlet"]["velocity_value"][2].as_f64();
        assert_eq!(speed, Some(r.inflow()), "P1 {r:?}");
        if (r.mesh, r.arm, r.change) == ("C", "T", "none") {
            let q = check_mesh(&build_mesh(&c).unwrap_or_else(|e| panic!("{e:?}")));
            assert_eq!(q.n_cells, 36675);
        }
    }
}

#[test]
fn p2_the_grid_convergence_index_of_a_published_example() {
    // NASA Glenn, "Examining Spatial (Grid) Convergence": 0.97050, 0.96854, 0.96178 with a ratio of 2
    let (p, index) = convergence(0.96178, 0.96854, 0.97050, 2.0);
    assert!((p.unwrap() - 1.786170).abs() < 5e-7, "P2 order {p:?}");
    assert!((100.0 * index - 0.103083).abs() < 5e-7, "P2 index {index}");
    // no order: the rule for two meshes
    let (p, index) = convergence(1.02, 1.01, 1.02, 2.0);
    assert!(p.is_none() && (index - 3.0 * 0.01 / 1.02 / 3.0).abs() < 1e-12);
}

#[test]
fn p3_the_criterion_tells_a_settled_run_from_the_others() {
    let series = |i: usize, f: &dyn Fn(f64) -> f64| -> Monitors {
        let mut h: Monitors = [0.013, 0.013, 50.0, 4.0].map(|m| vec![m; 3000]);
        for (n, v) in h[i].iter_mut().enumerate() {
            *v += f(n as f64) * if i == 3 { MODEL_RISE } else { *v };
        }
        h
    };
    for i in 0..4 {
        let of = |f: &dyn Fn(f64) -> f64, grown| verdict(&series(i, f), "iterations", grown).0;
        assert_eq!(of(&|n| (-n / 200.0).exp(), false), "settled", "{i}");
        assert_eq!(of(&|n| 1e-5 * n, false), "not settled", "{i}");
        assert_eq!(of(&|n| 0.005 * (n / 9.0).sin(), false), "not settled", "{i}");
        assert_eq!(of(&|_| 0.0, true), "not settled", "{i}");
    }
    let still = series(0, &|_| 0.0);
    assert_eq!(verdict(&still, "diverged", false).0, "diverged");
    assert_eq!(
        verdict(&still.map(|v| v[..1500].to_vec()), "time", false).0,
        "not settled"
    );
}

/// Runs a simulation, writes the table of every iteration and says what the run gives. Returns how it stopped.
fn march(sim: &mut Simulation, r: &Run, iterations: usize, end: Instant, out: &std::path::Path) -> &'static str {
    let (tag, cz) = (r.tag(), r.inflow());
    let mut csv = String::from(
        "iteration,res_u,res_p,continuity,torque,balance,total,static,m_blade,m_hub,m_shroud,m_in,m_out,max_speed,alternation,change_p,change_u,at_r,at_z\n",
    );
    let mut h: Monitors = Default::default();
    let mut p0 = sim.simple_solver().unwrap().p.values.clone();
    let mut u0 = sim.velocity().values.clone();
    let mut dp0 = vec![0.0; p0.len()];
    let mut alternations = Vec::new();
    let t0 = Instant::now();
    let mut stop = "iterations";
    for i in 1..=iterations {
        let st = sim.step();
        let s = sim.simple_solver().unwrap();
        let dp: Vec<f64> = s.p.values.iter().zip(&p0).map(|(a, b)| a - b).collect();
        let norm = |v: &[f64]| v.iter().map(|x| x * x).sum::<f64>().sqrt();
        let dot: f64 = dp.iter().zip(&dp0).map(|(a, b)| a * b).sum();
        let alternation = dot / (norm(&dp) * norm(&dp0)).max(1e-300);
        let size = |v: [f64; 3]| (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        let speed = s.u.values.iter().map(|v| size(*v)).fold(0.0, f64::max);
        let (cell, change) =
            s.u.values
                .iter()
                .zip(&u0)
                .map(|(a, b)| size([a[0] - b[0], a[1] - b[1], a[2] - b[2]]))
                .enumerate()
                .fold((0, 0.0), |a, b| if b.1 > a.1 { b } else { a });
        let at = sim.geom.mesh.cell_centres()[cell];
        let m = |k: &str| sim.monitors.last(k).unwrap_or(f64::NAN);
        let (from, to) = (through(sim, "inlet"), through(sim, "outlet"));
        let values = [
            -BLADES * (m("m_blade") + m("m_hub")),
            to[2] - from[2] + BLADES * m("m_shroud"),
            to[1] - from[1],
            RHO * (m("p_out") - m("p_in") - 0.5 * cz * cz),
        ];
        let _ = writeln!(
            csv,
            "{i},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{speed:e},{alternation:.4},{:e},{change:e},{:.5},{:.5}",
            st.res_u,
            st.res_p,
            st.continuity,
            values[0],
            values[1],
            values[2],
            values[3],
            m("m_blade"),
            m("m_hub"),
            m("m_shroud"),
            m("m_in"),
            m("m_out"),
            norm(&dp) / (dp.len() as f64).sqrt(),
            at[0].hypot(at[1]),
            at[2]
        );
        for (x, v) in h.iter_mut().zip(values) {
            x.push(v);
        }
        alternations.push(alternation);
        if i % 100 == 0 || st.done {
            println!(
                "{tag} {i:5}: torque {:.5e} balance {:.5e} N m, total {:.3} static {:.3} Pa, u {:.2e} p {:.2e} c {:.2e}, speed {speed:.1}, \
                 alternation {alternation:.3}, change {change:.1e} at r {:.4} z {:.4} | {:.0} s",
                values[0],
                values[1],
                values[2],
                values[3],
                st.res_u,
                st.res_p,
                st.continuity,
                at[0].hypot(at[1]),
                at[2],
                t0.elapsed().as_secs_f64()
            );
        }
        p0.clone_from(&s.p.values);
        u0.clone_from(&s.u.values);
        dp0 = dp;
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
        if Instant::now() > end {
            stop = "time";
            break;
        }
    }
    std::fs::write(out.join(format!("{tag}.csv")), &csv).unwrap();
    let grown = sim.residual_growth().map(|g| g.message(true));
    let (v, how) = verdict(&h, stop, grown.is_some());
    let last = &alternations[alternations.len().saturating_sub(100)..];
    println!(
        "VERDICT {tag}: {v}, stop {stop} after {} in {:.0} s, alternation {:.3}; {how}",
        h[0].len(),
        t0.elapsed().as_secs_f64(),
        last.iter().sum::<f64>() / last.len() as f64
    );
    if let Some(d) = sim.steady_divergence_message().or(grown) {
        println!("GUARD {tag}: {d}");
    }
    let m = |k: &str| sim.monitors.last(k).unwrap_or(f64::NAN);
    let [t, b, total, rise] = [0, 1, 2, 3].map(|i| {
        if stop == "converged" {
            *h[i].last().unwrap()
        } else {
            window(&h[i]).0
        }
    });
    println!(
        "VALUES {tag}: torque {t:.6e} balance {b:.6e} N m, false part {:.4e} N m, share {:.5}, total {total:.4} static {rise:.4} Pa, \
         efficiency {:.5}, static {:.5}, on the balance torque {:.5}",
        b - t,
        (b - t) / t,
        efficiency(r.flow(), total, t),
        efficiency(r.flow(), rise, t),
        efficiency(r.flow(), total, b)
    );
    println!(
        "WALLS {tag}: blade {:.5e} hub {:.5e} shroud {:.5e} N m, y+ on the blade at most {:.2}, mean {:.2}; mass balance {:.2e}, \
         backflow at the outlet {:.4}",
        -BLADES * m("m_blade"),
        -BLADES * m("m_hub"),
        -BLADES * m("m_shroud"),
        m("yp_blade"),
        m("yp_mean"),
        (m("m_in") + m("m_out")).abs() / m("m_in").abs(),
        through(sim, "outlet")[3]
    );
    budget(sim, &tag, b - t);
    if stop != "diverged" {
        sim.save_restart(&out.join(format!("{tag}.rcfd"))).unwrap();
    }
    stop
}

#[test]
#[ignore = "one flow run of ADR 1397, chosen by the environment"]
fn run_one_scheme() {
    let env = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
    let name = env("F1324_RUN").expect("F1324_RUN");
    let r = Run::parse(&name);
    let start = env("F1324_START").expect("F1324_START");
    let iterations: usize = env("F1324_ITER").map_or(4000, |v| v.parse().unwrap());
    let minutes: f64 = env("F1324_MINUTES").map_or(1e6, |v| v.parse().unwrap());
    let end = Instant::now() + std::time::Duration::from_secs_f64(60.0 * minutes);
    let out = PathBuf::from(env("F1324_OUT").expect("F1324_OUT"));
    std::fs::create_dir_all(&out).unwrap();
    // every part starts from a case file
    let open = |r: &Run| {
        let file = out.join(format!("{}.toml", r.tag()));
        std::fs::write(&file, r.case_text()).unwrap();
        let c = Case::parse_toml(&std::fs::read_to_string(&file).unwrap()).unwrap();
        Simulation::new(&c).unwrap_or_else(|e| panic!("{e:?}"))
    };
    let from = match start.as_str() {
        "rest" => None,
        "upwind" => {
            let u = r.upwind();
            assert_ne!(march(&mut open(&u), &u, iterations.min(1000), end, &out), "diverged");
            Some(out.join(format!("{}.rcfd", u.tag())))
        }
        path => Some(PathBuf::from(path)),
    };
    let mut sim = open(&r);
    let q = check_mesh(&sim.geom.mesh);
    println!(
        "RUN {} from {start}: {} cells, {:.2} degrees, skewness {:.3}, {}",
        r.tag(),
        q.n_cells,
        q.max_non_orthogonality,
        q.max_skewness,
        std::env::consts::OS
    );
    if let Some(p) = from {
        sim.restart_from(&p, RemapMethod::Gradient, None).unwrap();
    }
    march(&mut sim, &r, iterations, end, &out);
}

/// Where the torque that does not come from the walls arises (the budget of ADR 1381). Every momentum equation is multiplied by
/// the arm `z x x_P` of its cell and all are summed, with the face fluxes, velocities and pressures of the solver. A flux that
/// two cells share then leaves its value times the difference of their arms, which has no counterpart at a wall; the Coriolis
/// sources should add up to the flux of `omega r^2` through the ends. [N m] of the whole fan; `rest` is the viscous part, the
/// residual and the arms at the walls.
fn budget(sim: &Simulation, tag: &str, excess: f64) {
    let g = &sim.geom;
    let m = &g.mesh;
    let (cc, cf, sf, vol) = (
        m.cell_centres(),
        m.face_centres(),
        m.face_area_vectors(),
        m.cell_volumes(),
    );
    let (own, nei) = (m.owner(), m.neighbour());
    let (u, phi) = (&sim.velocity().values, sim.flux());
    let p = &sim.simple_solver().unwrap().p.values;
    let k = BLADES * RHO;
    let about_z = |x: [f64; 3], v: [f64; 3]| x[0] * v[1] - x[1] * v[0];
    let r2 = |x: [f64; 3]| x[0] * x[0] + x[1] * x[1];
    let mix = |w: f64, a: [f64; 3], b: [f64; 3]| [0, 1, 2].map(|i| w * a[i] + (1.0 - w) * b[i]);
    // axial bins: before, within and behind the blade
    let (z0, z1) = m
        .patch("blade")
        .unwrap()
        .faces()
        .fold((f64::MAX, f64::MIN), |(a, b), f| (a.min(cf[f][2]), b.max(cf[f][2])));
    let bin = |z: f64| usize::from(z >= z0) + usize::from(z > z1);
    let [mut upwind, mut linear, mut pressure, mut coriolis] = [[[0.0; 3]; 2]; 4];
    let mut turned = vec![0.0; g.n_cells()];
    for f in 0..g.n_internal {
        let (o, n, w, b) = (own[f], nei[f], g.weights[f], bin(cf[f][2]));
        let arms = |v: [f64; 3]| about_z(cc[o], v) - about_z(cc[n], v);
        upwind[0][b] -= k * phi[f] * arms(if phi[f] > 0.0 { u[o] } else { u[n] });
        linear[0][b] -= k * phi[f] * arms(mix(w, u[o], u[n]));
        pressure[0][b] -= k * (w * p[o] + (1.0 - w) * p[n]) * arms(sf[f]);
        turned[o] += phi[f] * r2(cf[f]);
        turned[n] -= phi[f] * r2(cf[f]);
    }
    for pair in g.periodic_pairs().unwrap() {
        for (f, h, w) in [(pair.f, pair.g, pair.w), (pair.g, pair.f, 1.0 - pair.w)] {
            // the partner's velocity in the sector of `f`: turned by the angle between the two faces
            let (a, c) = (own[f], own[h]);
            let turn = cf[f][1].atan2(cf[f][0]) - cf[h][1].atan2(cf[h][0]);
            let (s, co) = turn.sin_cos();
            let v = u[c];
            let other = [co * v[0] - s * v[1], s * v[0] + co * v[1], v[2]];
            let b = bin(cf[f][2]);
            upwind[1][b] -= k * phi[f] * about_z(cc[a], if phi[f] > 0.0 { u[a] } else { other });
            linear[1][b] -= k * phi[f] * about_z(cc[a], mix(w, u[a], other));
            pressure[1][b] -= k * (w * p[a] + (1.0 - w) * p[c]) * about_z(cc[a], sf[f]);
            turned[a] += phi[f] * r2(cf[f]);
        }
    }
    for f in ["inlet", "outlet"].iter().flat_map(|n| m.patch(n).unwrap().faces()) {
        turned[own[f]] += phi[f] * r2(cf[f]);
    }
    let mut at_wall = vec![false; g.n_cells()];
    for f in ["blade", "hub", "shroud"]
        .iter()
        .flat_map(|n| m.patch(n).unwrap().faces())
    {
        at_wall[own[f]] = true;
    }
    for c in 0..g.n_cells() {
        // what the fluxes turn, less what the source at the cell centre gives
        let radial = u[c][0] * cc[c][0] + u[c][1] * cc[c][1];
        coriolis[usize::from(at_wall[c])][bin(cc[c][2])] += k * omega() * (turned[c] - 2.0 * vol[c] * radial);
    }
    let sum = |x: &[[f64; 3]; 2]| x.iter().flatten().sum::<f64>();
    for (name, x, halves) in [
        ("momentum, upwind", &upwind, ["inside", "seam"]),
        ("momentum, linear", &linear, ["inside", "seam"]),
        ("pressure", &pressure, ["inside", "seam"]),
        ("Coriolis", &coriolis, ["cells off the walls", "cells at walls"]),
    ] {
        println!(
            "BUDGET {tag}: {name} {:.4e} N m; before, within, behind the blade: {} {:.7?}, {} {:.7?}",
            sum(x),
            halves[0],
            x[0],
            halves[1],
            x[1]
        );
    }
    // what the scheme leaves: with `upwind` close to the line "momentum, upwind"
    println!(
        "BUDGET {tag}: not from the walls {excess:.4e}, less pressure and Coriolis {:.4e} N m",
        excess - sum(&pressure) - sum(&coriolis)
    );
}

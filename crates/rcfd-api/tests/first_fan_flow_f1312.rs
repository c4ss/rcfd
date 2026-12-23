// ADR 1381: the record of this file, the primary ADR of its tests.
//! F-1312 (ADR 1381): the flow of the two 120 mm fans of the library on the seam-offset mesh of ADR 1368, steady in the frame of
//! the rotor. No validation: no measured data of these fans exist. In the suite: the operating points of the reduced-order model
//! (P1), the cases (P2), the criterion of a settled run (P3) and the sign of the efficiency (P4). The flow runs are one ignored
//! test, `run_one_fan`, that reads its run from the environment:
//!
//! `F1312_RUN` (fan/point/mesh/setting, as `default/design/M/F`), `F1312_ITER`, `F1312_MINUTES` (the run stops itself),
//! `F1312_OUT` (folder of the case file, the table of every iteration and the final fields).

use rcfd_api::case::Case;
use rcfd_api::sim::{build_mesh, Simulation};
use rcfd_mesh::fan::Station;
use rcfd_mesh::fan_design::ComputerFan;
use rcfd_mesh::quality::check_mesh;
use rcfd_post::fan_rom::{FanPoint, FanRom, Operating, RomFan, RomModel};
use serde_json::{json, Value};
use std::fmt::Write as _;
use std::path::PathBuf;

const RHO: f64 = 1.2;
const NU: f64 = 1.5e-5;
const RPM: f64 = 3000.0;
const BLADES: f64 = 7.0;
/// Iterations over which a run has to stand still, and the least length of a run that can be judged.
const WINDOW: usize = 1000;
const LEAST: usize = 2000;
/// Ten times the tip speed.
const FASTEST: f64 = 180.0;

fn omega() -> f64 {
    RPM * std::f64::consts::TAU / 60.0
}

/// One run of the table of ADR 1381.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Run<'a> {
    fan: &'a str,
    point: &'a str,
    mesh: &'a str,
    setting: &'a str,
}

impl<'a> Run<'a> {
    fn parse(s: &'a str) -> Run<'a> {
        let v: Vec<&str> = s.split('/').collect();
        assert_eq!(v.len(), 4, "{s}: fan/point/mesh/setting");
        Run {
            fan: v[0],
            point: v[1],
            mesh: v[2],
            setting: v[3],
        }
    }

    fn tag(&self) -> String {
        format!("{}-{}-{}-{}", self.fan, self.point, self.mesh, self.setting)
    }

    fn design(&self) -> ComputerFan {
        match self.fan {
            "default" => ComputerFan::default(),
            "rom_reference" => ComputerFan::rom_reference(),
            n => panic!("unknown fan {n}"),
        }
    }

    /// Volume flow of the whole fan [m^3/s].
    fn flow(&self) -> f64 {
        match (self.fan, self.point) {
            ("default", "design") => 0.065025,
            ("default", "stall") => 0.0459,
            ("rom_reference", "design") => 0.018_368_35,
            ("rom_reference", "stall") => 0.011_303_6,
            p => panic!("unknown point {p:?}"),
        }
    }

    /// Axial speed of the inflow [m/s].
    fn inflow(&self) -> f64 {
        let f = self.design();
        let r = f.r_tip + f.tip_gap;
        self.flow() / (std::f64::consts::PI * (r * r - f.r_hub * f.r_hub))
    }

    fn model(&self) -> FanPoint {
        let fan = RomFan::from_axial_fan(&self.design().axial_fan(0, 0.0, 0.0)).unwrap();
        let op = Operating {
            rpm: RPM,
            rho: RHO,
            nu: NU,
        };
        FanRom::new(fan, RomModel::default())
            .unwrap()
            .point(&op, self.flow())
            .unwrap()
    }

    fn mesh_keys(&self) -> Value {
        let f = self.design().axial_fan(0, 0.03, 0.04);
        let list = |get: fn(&Station) -> f64| -> Vec<f64> { f.stations.iter().map(get).collect() };
        let mut keys = json!({
            "n_blades": f.n_blades, "r_hub": f.r_hub, "r_tip": f.r_tip, "tip_clearance": f.tip_clearance,
            "axial_extent": f.axial_extent, "z_le_root": f.z_le_root,
            "station_radius": list(|s| s.radius), "station_chord": list(|s| s.chord),
            "station_stagger": list(|s| s.stagger.to_degrees()), "station_camber": list(|s| s.camber),
            "station_camber_pos": list(|s| s.camber_pos), "station_thickness": list(|s| s.thickness),
            "station_sweep": list(|s| s.sweep), "station_lean": list(|s| s.lean),
            "first_cell_height": if self.mesh == "C" { 7e-5 } else { 5e-5 }
        });
        let counts = match self.mesh {
            "M" => [14, 40, 20, 14, 4, 2, 30, 12, 4],
            "C" => [10, 28, 14, 10, 3, 2, 21, 9, 3],
            "H" => return keys,
            m => panic!("unknown mesh {m}"),
        };
        let names = [
            "n_up", "n_chord", "n_down", "n_side", "n_nose", "n_core", "n_span", "n_gap", "n_bl",
        ];
        for (k, n) in names.iter().zip(counts) {
            keys[*k] = json!(n);
        }
        keys["topology"] = json!("c_grid");
        keys["c_grid_construction"] = json!("offset_seam");
        keys["growth"] = json!(1.2);
        keys
    }

    fn solver(&self) -> Value {
        let mut s = json!({
            "algorithm": "simplec", "convection": "upwind", "max_iterations": 100_000, "tolerance_u": 1e-9, "tolerance_p": 1e-9
        });
        match self.setting {
            "G" => {}
            "F" => s["velocity_correction"] = json!("face_flux"),
            n => panic!("unknown setting {n}"),
        }
        s
    }

    /// The text of the case file.
    fn case_text(&self) -> String {
        let (w, cz, f) = (omega(), self.inflow(), self.design());
        let k = 1.5 * (0.01 * cz).powi(2);
        let length = 0.07 * 2.0 * (f.r_tip + f.tip_gap - f.r_hub);
        let (ex, ey) = (format!("{w:?} [1/s] * y"), format!("-{w:?} [1/s] * x"));
        let moment = |p: &str| json!({"type": "moment", "patch": p, "direction": [0.0, 0.0, 1.0]});
        let on = |t: &str, p: &str| json!({"type": t, "patch": p});
        let case = json!({
            "title": format!("{} at {} m^3/s and {RPM} rpm, one passage, mesh {} (F-1312, not validated)", self.fan, self.flow(), self.mesh),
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
                "yp_blade": {"type": "y_plus", "patch": "blade", "statistic": "max"}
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

/// The 20 runs of ADR 1381.
fn runs() -> Vec<Run<'static>> {
    let mut all = Vec::new();
    for fan in ["default", "rom_reference"] {
        for (point, meshes) in [("design", &["M", "C", "H"][..]), ("stall", &["M", "C"][..])] {
            for mesh in meshes {
                for setting in ["G", "F"] {
                    all.push(Run {
                        fan,
                        point,
                        mesh,
                        setting,
                    });
                }
            }
        }
    }
    all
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
}

/// The verdict of ADR 1381; `scale` is the total rise of the reduced-order model at the point.
fn verdict(h: &History, stop: &str, scale: f64) -> (&'static str, String) {
    if stop == "diverged" {
        return ("diverged", String::new());
    }
    if stop == "converged" {
        return ("settled", "residuals below the tolerance".into());
    }
    let n = h.res_u.len();
    if n < LEAST {
        return ("not settled", format!("only {n} iterations"));
    }
    let w = n - WINDOW..n;
    let max = |x: &[f64]| x.iter().fold(f64::NEG_INFINITY, |a, b| a.max(*b));
    let min = |x: &[f64]| x.iter().fold(f64::INFINITY, |a, b| a.min(*b));
    let (u, p) = (max(&h.res_u[w.clone()]), max(&h.res_p[w.clone()]));
    let (t, r) = (&h.torque[w.clone()], &h.rise[w]);
    let mean = t.iter().sum::<f64>() / WINDOW as f64;
    let (dt, dr) = ((max(t) - min(t)) / mean.abs(), (max(r) - min(r)) / scale);
    let ok = u <= 1e-4 && p <= 1e-4 && dt <= 5e-3 && dr <= 5e-3;
    (
        if ok { "settled" } else { "not settled" },
        format!("over {WINDOW} iterations: residuals u {u:.2e}, p {p:.2e}; range of torque {dt:.2e}, of rise {dr:.2e}"),
    )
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

#[test]
fn p1_the_reduced_order_model_gives_the_registered_points() {
    for (fan, point, dp_t, dp_s, torque, eta) in [
        ("default", "design", 69.319, 23.374, 0.017_258_2, 0.831_36),
        ("default", "stall", 41.058, 11.332, 0.011_804_7, 0.508_16),
        ("rom_reference", "design", 32.6437, 22.3786, 0.003_473_45, 0.549_49),
        ("rom_reference", "stall", 45.8706, 26.2972, 0.003_307_55, 0.498_99),
    ] {
        let p = Run {
            fan,
            point,
            mesh: "C",
            setting: "G",
        }
        .model();
        println!(
            "P1 {fan} {point}: total {:.4} Pa, static {:.4} Pa, torque {:.6e} N m, efficiency {:.4}, {} strips stalled",
            p.dp_t,
            p.dp_s,
            p.torque,
            p.eta_t,
            p.stalled.len()
        );
        for (name, got, want) in [
            ("total rise", p.dp_t, dp_t),
            ("static rise", p.dp_s, dp_s),
            ("torque", p.torque, torque),
            ("efficiency", p.eta_t, eta),
        ] {
            assert!(
                (got - want).abs() <= 1e-3 * want.abs(),
                "P1 {fan} {point} {name}: {got} {want}"
            );
        }
    }
}

#[test]
fn p2_every_run_is_a_case_file_with_its_own_setting() {
    assert_eq!(runs().len(), 20);
    for r in runs() {
        let c = r.case();
        assert_eq!(Case::parse_toml(&c.to_toml()).unwrap().to_toml(), c.to_toml(), "{r:?}");
        let set = c.tree.get("solver.velocity_correction").unwrap();
        let want = if r.setting == "F" { "face_flux" } else { "gradient" };
        assert_eq!(set.as_str(), Some(want), "P2 {r:?}");
        if (r.mesh, r.point) == ("C", "design") {
            let q = check_mesh(&build_mesh(&c).unwrap_or_else(|e| panic!("{e:?}")));
            println!(
                "P2 {}: {} cells, {:.2} degrees, skewness {:.3}",
                r.tag(),
                q.n_cells,
                q.max_non_orthogonality,
                q.max_skewness
            );
            Simulation::new(&c).unwrap_or_else(|e| panic!("{e:?}"));
        }
    }
}

#[test]
fn p3_the_criterion_tells_a_settled_run_from_the_others() {
    let of = |res: &dyn Fn(f64) -> f64, torque: &dyn Fn(f64) -> f64| {
        let x: Vec<f64> = (0..3000).map(f64::from).collect();
        let h = History {
            res_u: x.iter().map(|n| res(*n)).collect(),
            res_p: x.iter().map(|_| 1e-6).collect(),
            torque: x.iter().map(|n| torque(*n)).collect(),
            rise: x.iter().map(|n| 20.0 + (-n / 100.0).exp()).collect(),
        };
        verdict(&h, "iterations", 40.0).0
    };
    let still = |_: f64| 0.01;
    assert_eq!(of(&|_| 1e-6, &still), "settled");
    assert_eq!(of(&|_| 1e-6, &|n| 0.01 * (1.0 + 1e-5 * n)), "not settled");
    assert_eq!(
        of(&|_| 1e-6, &|n| 0.01 * (1.0 + 0.005 * (n / 9.0).sin())),
        "not settled"
    );
    assert_eq!(of(&|_| 2e-4, &still), "not settled");
    assert_eq!(of(&|n| 1e-6 * 1.01f64.powf(n), &still), "not settled");
    assert_eq!(verdict(&History::default(), "diverged", 40.0).0, "diverged");
    assert_eq!(verdict(&History::default(), "time", 40.0).0, "not settled");
}

#[test]
fn p4_a_reversed_torque_has_a_negative_efficiency() {
    // the design point of the reduced-order model, as if it had been computed
    let good = efficiency(0.065025, 69.319, 0.017_258);
    assert!(good > 0.0 && good <= 1.0, "P4 {good}");
    assert!(efficiency(0.065025, 69.319, -0.017_258) < 0.0);
    assert!(efficiency(0.065025, 69.319, 0.012) > 1.0);
}

#[test]
#[ignore = "one flow run of ADR 1381, chosen by the environment"]
fn run_one_fan() {
    let env = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
    let name = env("F1312_RUN").expect("F1312_RUN");
    let r = Run::parse(&name);
    let iterations: usize = env("F1312_ITER").map_or(3000, |v| v.parse().unwrap());
    let minutes: f64 = env("F1312_MINUTES").map_or(f64::INFINITY, |v| v.parse().unwrap());
    let out = PathBuf::from(env("F1312_OUT").expect("F1312_OUT"));
    std::fs::create_dir_all(&out).unwrap();
    let tag = r.tag();
    let file = out.join(format!("{tag}.toml"));
    std::fs::write(&file, r.case_text()).unwrap();
    // the run starts from the file
    let c = Case::parse_toml(&std::fs::read_to_string(&file).unwrap()).unwrap();
    let mut sim = Simulation::new(&c).unwrap_or_else(|e| panic!("{e:?}"));
    let q = check_mesh(&sim.geom.mesh);
    println!(
        "RUN {tag}: {} cells, {:.2} degrees, skewness {:.3}, {}",
        q.n_cells,
        q.max_non_orthogonality,
        q.max_skewness,
        std::env::consts::OS
    );
    let (cz, model) = (r.inflow(), r.model());
    let mut csv = String::from(
        "iteration,res_u,res_p,continuity,m_blade,m_hub,m_shroud,m_in,m_out,p_in,p_out,max_speed,alternation,change_p\n",
    );
    let mut h = History::default();
    let mut p0 = sim.simple_solver().unwrap().p.values.clone();
    let mut dp0 = vec![0.0; p0.len()];
    let mut alternations = Vec::new();
    let t0 = std::time::Instant::now();
    let mut stop = "iterations";
    for _ in 0..iterations {
        let st = sim.step();
        let s = sim.simple_solver().unwrap();
        let dp: Vec<f64> = s.p.values.iter().zip(&p0).map(|(a, b)| a - b).collect();
        let norm = |v: &[f64]| v.iter().map(|x| x * x).sum::<f64>().sqrt();
        let dot: f64 = dp.iter().zip(&dp0).map(|(a, b)| a * b).sum();
        let alternation = dot / (norm(&dp) * norm(&dp0)).max(1e-300);
        let speed =
            s.u.values
                .iter()
                .map(|v| v.iter().map(|x| x * x).sum::<f64>())
                .fold(0.0, f64::max)
                .sqrt();
        let m = |k: &str| sim.monitors.last(k).unwrap_or(f64::NAN);
        let torque = -BLADES * (m("m_blade") + m("m_hub"));
        let rise = RHO * (m("p_out") - m("p_in") - 0.5 * cz * cz);
        let _ = writeln!(
            csv,
            "{},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{speed:e},{alternation:.4},{:e}",
            st.index,
            st.res_u,
            st.res_p,
            st.continuity,
            m("m_blade"),
            m("m_hub"),
            m("m_shroud"),
            m("m_in"),
            m("m_out"),
            m("p_in"),
            m("p_out"),
            norm(&dp) / (dp.len() as f64).sqrt()
        );
        h.res_u.push(st.res_u);
        h.res_p.push(st.res_p);
        h.torque.push(torque);
        h.rise.push(rise);
        alternations.push(alternation);
        if st.index % 100 == 0 || st.done {
            println!(
                "{tag} {:5}: torque {torque:.5e} N m, static rise {rise:.4} Pa, u {:.2e} p {:.2e} c {:.2e}, speed {speed:.1}, alternation {alternation:.3} | {:.0} s",
                st.index,
                st.res_u,
                st.res_p,
                st.continuity,
                t0.elapsed().as_secs_f64()
            );
        }
        p0.clone_from(&s.p.values);
        dp0 = dp;
        let finite = [st.res_u, st.res_p, torque, rise, speed].iter().all(|x| x.is_finite());
        if !finite || speed > FASTEST || sim.steady_divergence().is_some() || sim.failure().is_some() {
            stop = "diverged";
            break;
        }
        if st.done {
            stop = if st.converged { "converged" } else { "done" };
            break;
        }
        if t0.elapsed().as_secs_f64() > 60.0 * minutes {
            stop = "time";
            break;
        }
    }
    std::fs::write(out.join(format!("{tag}.csv")), &csv).unwrap();
    let n = h.res_u.len();
    let (v, how) = verdict(&h, stop, model.dp_t);
    let last = &alternations[n.saturating_sub(100)..];
    println!(
        "VERDICT {tag}: {v}, stop {stop} after {n} in {:.0} s, alternation {:.3}; {how}",
        t0.elapsed().as_secs_f64(),
        last.iter().sum::<f64>() / last.len() as f64
    );
    if let Some(d) = sim.steady_divergence_message() {
        println!("GUARD {tag}: {d}");
    }
    let m = |k: &str| sim.monitors.last(k).unwrap_or(f64::NAN);
    let (blade, hub, shroud) = (-BLADES * m("m_blade"), -BLADES * m("m_hub"), -BLADES * m("m_shroud"));
    let (i, o) = (through(&sim, "inlet"), through(&sim, "outlet"));
    let (torque, total) = (blade + hub, o[1] - i[1]);
    let rise = h.rise.last().copied().unwrap_or(f64::NAN);
    println!(
        "MASS {tag}: in {:.6e} out {:.6e} kg/s of a passage, balance {:.2e}, flow {:.6e} m^3/s, backflow at the outlet {:.4}",
        m("m_in"),
        m("m_out"),
        (m("m_in") + m("m_out")).abs() / m("m_in").abs(),
        i[0],
        o[3]
    );
    println!(
        "POWER {tag}: blade {blade:.5e} hub {hub:.5e} shroud {shroud:.5e} N m, total rise {total:.4} Pa, static rise {rise:.4} Pa, shaft {:.4} W, efficiency {:.4}",
        torque * omega(),
        efficiency(r.flow(), total, torque)
    );
    let excess = o[2] - i[2] - (torque + shroud);
    println!(
        "SWIRL {tag}: angular momentum in {:.4e} out {:.4e} N m, not from the walls {excess:.4e} N m, {:.4} of the rotor torque; y+ on the blade at most {:.2}",
        i[2],
        o[2],
        excess / torque,
        m("yp_blade")
    );
    println!(
        "MODEL {tag}: blade torque {:.4} of the model's, total rise {:.4}, static rise {:.4}, model efficiency {:.4}",
        blade / model.torque,
        total / model.dp_t,
        rise / model.dp_s,
        model.eta_t
    );
    budget(&sim, &tag, excess);
    sim.export_vtu(&out, &tag).unwrap();
}

/// Where the torque that does not come from the walls arises (addendum 1 of ADR 1381). Every momentum equation is multiplied by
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
    let parts = sum(&upwind) + sum(&pressure) + sum(&coriolis);
    println!(
        "BUDGET {tag}: parts {parts:.4e}, not from the walls {excess:.4e}, rest {:.4e} N m",
        excess - parts
    );
}

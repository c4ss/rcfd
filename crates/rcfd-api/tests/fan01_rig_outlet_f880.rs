// ADR 1563: the record of this file, the primary ADR of its tests.
//! F-880 (ADR 1563): FAN-01 with the hub ending where the rig ends it and with the duct and diffuser of the rig, at the design
//! point, against the band of F-870 and against the passage of the rotor alone. In the suite: the mesh of the rig (G1 on M1), the
//! cell count before the build (G5), the refusals (G6) and a case without the keys (G7). Ignored: the other meshes, the answers
//! from the results of the runs (`F880_RESULTS`, a folder), and the flow runs, one test that reads its run from the environment:
//!
//! `F880_RUN` (as `B-M1`; `B-M1p` is the same with `alpha_p` 0.5, `B-M1c` with
//! `simplec_boundary_compensation`), `F880_OUT` (folder of case, table, result and restart files), `F880_FROM` (folder of an earlier part of
//! the same run, which then goes on), `F880_ITER` (the longest run, 6000), `F880_MINUTES` (the run stops itself).

use rcfd_api::case::Case;
use rcfd_api::mesh_preview::mesh_cells;
use rcfd_api::sim::{build_mesh, Simulation};
use rcfd_mesh::quality::check_mesh;
use rcfd_post::remap::RemapMethod;
use serde_json::{json, Value};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const BLADES: f64 = 9.0;
const R_HUB: f64 = 0.124;
const R_DUCT: f64 = 0.25;
const RPM: f64 = 1486.0;
/// Assumed, as in ADR 0762.
const RHO: f64 = 1.2;
const NU: f64 = 1.5e-5;
/// Volume flow of the whole fan [m^3/s].
const FLOW: f64 = 1.4032;
/// Measured: pressure rise [Pa], shaft power [W], casing pressure at x = 90 mm [Pa]; and the bands (ADRs 0762 and 0831).
const MEASURED: [f64; 3] = [126.46, 333.30, 113.90];
const BANDS: [f64; 3] = [29.75, 32.98, 22.34];
/// The pressure rise of the passage of ADR 0762 [Pa].
const OLD_RISE: f64 = 73.99;
/// Positions along the axis [m], z = x + 0.0784 with x from the upstream hub face: the root of the leading edge, the casing tap,
/// the end of the hub, and the outlet of the diffuser.
const Z_ROOT: f64 = 0.1;
const Z_TAP: f64 = 0.1684;
const Z_END: f64 = 0.1829;
const Z_DIFFUSER: f64 = 0.3647;
/// The casing behind the end of the hub: distance and radius [m].
const CASING: [(f64, f64); 3] = [(0.042, 0.25), (0.17, 0.275), (0.1818, 0.275)];
/// As ADR 1546: window, first look, longest run, longest start with `upwind`, how often a run saves its state; largest range.
const WINDOW: usize = 1000;
const LOOK: usize = 3000;
const LONGEST: usize = 6000;
const START: usize = 1000;
const SAVE: usize = 500;
const RANGE: f64 = 5e-3;
/// Pressure rise of B-M1 over its iterations 2001 to 6000 [Pa] (amendment 5).
const RIG_M1_RANGE: std::ops::RangeInclusive<f64> = 93.84..=105.50;
/// Ten times the tip speed.
const FASTEST: f64 = 385.0;

fn omega() -> f64 {
    RPM * std::f64::consts::TAU / 60.0
}

fn inflow() -> f64 {
    FLOW / (std::f64::consts::PI * (R_DUCT * R_DUCT - R_HUB * R_HUB))
}

/// The 16 sections of ADR 0075: radius, chord [mm], stagger, camber, its place, thickness, x and angle of the leading edge.
fn sections() -> Vec<Vec<f64>> {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../validation-data/reference/w34d_fan01_cad_sections.csv");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let rows: Vec<Vec<f64>> = text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("r_mm"))
        .map(|l| l.split(',').take(8).map(|v| v.trim().parse().unwrap()).collect())
        .filter(|r: &Vec<f64>| r[0] != 247.0)
        .collect();
    assert_eq!(rows.len(), 16);
    rows
}

/// One run: geometry (A rotor only, B the rig, H thick shaft, L longer pipe) and mesh; `start`: its first iterations.
#[derive(Debug, Clone, Copy)]
struct Run<'a> {
    geometry: &'a str,
    mesh: &'a str,
    /// `alpha_p` 0.5, without which the pressure of some runs swings from one iteration to the next until they fail (amendment 5).
    eased: bool,
    /// `simplec_boundary_compensation`, and a fixed length (amendment 6).
    compensated: bool,
    start: bool,
}

impl<'a> Run<'a> {
    fn of(name: &'a str) -> Run<'a> {
        let (geometry, mesh) = name.split_once('-').expect("a run as B-M1");
        assert!(["A", "B", "H", "L"].contains(&geometry), "{name}");
        let plain = mesh.strip_suffix(['p', 'c']);
        Run {
            geometry,
            mesh: plain.unwrap_or(mesh),
            eased: mesh.ends_with('p'),
            compensated: mesh.ends_with('c'),
            start: false,
        }
    }

    fn tag(&self) -> String {
        let p = match (self.eased, self.compensated) {
            (true, _) => "p",
            (_, true) => "c",
            _ => "",
        };
        let u = if self.start { "-U" } else { "" };
        format!("{}-{}{p}{u}", self.geometry, self.mesh)
    }

    /// The longest run, and the iterations at its end that have to be flat.
    fn length(&self) -> (usize, usize) {
        match (self.compensated, self.geometry, self.mesh) {
            (false, ..) => (LONGEST, WINDOW),
            (true, "B", "M1") => (8000, 3 * WINDOW),
            (true, "A", "M1") => (LONGEST, 3 * WINDOW),
            _ => (4500, 2 * WINDOW),
        }
    }

    fn rig(&self) -> bool {
        self.geometry != "A"
    }

    /// The plane where the pressure of the room is taken [m].
    fn station(&self) -> f64 {
        if self.rig() {
            Z_DIFFUSER
        } else {
            0.4
        }
    }

    fn mesh_keys(&self) -> Value {
        // n_up, n_chord, n_down, n_side, n_nose, n_core, n_span, n_gap, n_bl; n_rear, n_shaft; n_down of A
        let (counts, rear, down) = match self.mesh {
            "M1" => ([12, 24, 12, 20, 6, 1, 21, 10, 2], [30, 18], 20),
            "M1y" => ([12, 24, 12, 40, 6, 1, 21, 10, 2], [30, 26], 20),
            "M2" => ([17, 34, 17, 28, 8, 2, 30, 14, 2], [42, 25], 28),
            m => panic!("unknown mesh {m}"),
        };
        let s = sections();
        let (x0, t0) = (s[0][6], s[0][7]);
        let list = |f: &dyn Fn(&[f64]) -> f64| -> Vec<f64> { s.iter().map(|r| f(r)).collect() };
        let mut keys = json!({
            "n_blades": 9, "r_hub": R_HUB, "r_tip": 0.2475, "tip_clearance": 0.0025, "axial_extent": if self.rig() { Z_END } else { 0.4 },
            "z_le_root": Z_ROOT,
            "station_radius": list(&|s| s[0] * 1e-3), "station_chord": list(&|s| s[1] * 1e-3),
            "station_stagger": list(&|s| s[2]), "station_camber": list(&|s| s[3]),
            "station_camber_pos": list(&|s| s[4]), "station_thickness": list(&|s| s[5]),
            "station_sweep": list(&|s| (s[6] - x0) * 1e-3),
            "station_lean": list(&|s| s[0] * 1e-3 * (s[7] - t0).to_radians()),
            "first_cell_height": 5.65e-4, "growth": 1.2, "topology": "c_grid", "c_grid_construction": "offset_seam_settled"
        });
        let names = [
            "n_up", "n_chord", "n_down", "n_side", "n_nose", "n_core", "n_span", "n_gap", "n_bl",
        ];
        for (k, n) in names.iter().zip(counts) {
            keys[*k] = json!(n);
        }
        if self.rig() {
            let mut casing = CASING.to_vec();
            if self.geometry == "L" {
                casing.push((0.4818, 0.275));
            }
            keys["rear_z"] = casing.iter().map(|c| c.0).collect();
            keys["rear_radius"] = casing.iter().map(|c| c.1).collect();
            keys["shaft_radius"] = json!(if self.geometry == "H" { 0.055 } else { 0.019 });
            keys["n_rear"] = json!(if self.geometry == "L" { 80 } else { rear[0] });
            keys["n_shaft"] = json!(rear[1]);
        } else {
            keys["n_down"] = json!(down);
        }
        keys
    }

    /// The text of the case file.
    fn case_text(&self) -> String {
        let (w, cz) = (omega(), inflow());
        let k = 1.5 * (0.01 * cz).powi(2);
        let (ex, ey) = (format!("{w:?} [1/s] * y"), format!("-{w:?} [1/s] * x"));
        let moment = |p: &str| json!({"type": "moment", "patch": p, "direction": [0.0, 0.0, 1.0]});
        let on = |t: &str, p: &str| json!({"type": t, "patch": p});
        let mut case = json!({
            "title": format!("FAN-01 at its design point, {} (F-880, ADR 1563)", self.tag()),
            "mesh": {"source": "generator", "generator": "axial_fan_sector", "fan": self.mesh_keys()},
            "physics": {"nu": NU, "rho": RHO},
            "turbulence": {"model": "k_omega_sst", "convection": "upwind"},
            "initial": {"velocity": [0.0, 0.0, cz], "velocity_expression_x": ex, "velocity_expression_y": ey},
            "boundaries": {
                "inlet": {
                    "velocity": "fixed", "velocity_value": [0.0, 0.0, cz], "velocity_expression_x": ex,
                    "velocity_expression_y": ey, "turbulence": "inlet", "turbulence_spec": "values", "k_value": k,
                    "omega_value": k.sqrt() / (0.09f64.powf(0.25) * 0.0176)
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
                "algorithm": "simplec", "convection": if self.start { "upwind" } else { "tvd_minmod" },
                "max_iterations": 100_000, "tolerance_u": 1e-9, "tolerance_p": 1e-9
            },
            "reports": {
                "m_blade": moment("blade"), "m_hub": moment("hub"), "m_shroud": moment("shroud"),
                "m_in": on("mass_flow", "inlet"), "m_out": on("mass_flow", "outlet"), "p_in": on("area_average", "inlet"),
                "yp_blade": {"type": "y_plus", "patch": "blade", "statistic": "max"},
                "yp_mean": {"type": "y_plus", "patch": "blade", "statistic": "average"}
            }
        });
        if self.compensated {
            case["solver"]["simplec_boundary_compensation"] = json!(true);
        }
        if self.eased {
            case["solver"]["alpha_p"] = json!(0.5);
        }
        if self.rig() {
            case["boundaries"]["outlet"] = json!({
                "bc_kind": "radial_equilibrium_outlet", "radial_reference": "area_average", "bc_pressure": 0.0,
                "radial_frame_rate": w
            });
            for wall in ["hub_end", "shaft"] {
                case["boundaries"][wall] = json!({"velocity": "fixed"});
                case["reports"][format!("m_{wall}")] = moment(wall);
            }
        }
        Case::from_json(&case)
            .unwrap_or_else(|e| panic!("{}: {e:?}", self.tag()))
            .to_toml()
    }

    fn case(&self) -> Case {
        Case::parse_toml(&self.case_text()).unwrap_or_else(|e| panic!("{}: {e:?}", self.tag()))
    }
}

/// G1 and G5 on the mesh of a run; the gates hold for the meshes of the rig, those of A are stated.
fn measured(name: &str) {
    let (r, t0) = (Run::of(name), Instant::now());
    let case = r.case();
    let m = build_mesh(&case).unwrap_or_else(|e| panic!("G1 {name}: {e:?}"));
    let q = check_mesh(&m);
    let is = [q.max_non_orthogonality, q.max_skewness, q.max_aspect_ratio];
    let met = is[0] <= 70.0 && is[1] <= 2.0 && is[2] <= 300.0;
    println!(
        "MESH {name}: {} cells, {:.2} degrees, skewness {:.3}, aspect ratio {:.1}, gates met {met}, {:.1} s",
        q.n_cells,
        is[0],
        is[1],
        is[2],
        t0.elapsed().as_secs_f64()
    );
    assert_eq!(mesh_cells(&case), Some(q.n_cells as u64), "G5 {name}");
    assert!(q.n_cells <= 700_000, "{name}: cell cap");
    assert!(met || !r.rig(), "G1 {name}: {is:?}");
}

#[test]
fn g1_the_mesh_of_the_rig() {
    measured("B-M1");
}

#[test]
#[ignore = "builds one mesh, chosen by F880_RUN, some minutes"]
fn g1_one_mesh() {
    measured(&std::env::var("F880_RUN").expect("F880_RUN"));
}

/// A small passage of the default fan with these keys of `mesh.fan` on top.
fn small(more: Value) -> Result<Case, Vec<rcfd_api::case::Diagnostic>> {
    let mut fan = json!({
        "n_up": 8, "n_chord": 12, "n_down": 8, "n_side": 10, "n_mid": 1, "n_span": 16, "n_gap": 7, "n_bl": 2,
        "first_cell_height": 1e-3
    });
    for (k, v) in more.as_object().unwrap() {
        fan[k] = v.clone();
    }
    Case::from_json(&json!({"mesh": {"source": "generator", "generator": "axial_fan_sector", "fan": fan}}))
}

fn rear() -> Value {
    json!({"rear_z": [0.05, 0.2], "rear_radius": [0.31, 0.34], "shaft_radius": 0.02, "n_rear": 10, "n_shaft": 8})
}

#[test]
fn g5_the_cells_are_known_before_the_build() {
    for topology in [
        json!({"topology": "h_slit"}),
        json!({"topology": "h_slit", "n_mid": 3}),
        json!({"topology": "c_grid", "n_nose": 4}),
        // the small fan of ADR 1412, since this construction refuses the default fan on so coarse a mesh
        json!({
            "topology": "c_grid", "c_grid_construction": "offset_seam", "n_blades": 7, "r_hub": 0.0215, "r_tip": 0.058,
            "tip_clearance": 0.001, "axial_extent": 0.095, "z_le_root": 0.032, "first_cell_height": 7e-5, "growth": 1.2,
            "station_radius": [0.0215, 0.03975, 0.058], "station_chord": [0.016, 0.029, 0.036],
            "station_stagger": [69.8, 75.4, 77.6], "station_camber": [0.0, 0.0, 0.0], "station_camber_pos": [0.4, 0.4, 0.4],
            "station_thickness": [0.055, 0.042, 0.035], "station_sweep": [0.0, 0.0, 0.0],
            "station_lean": [0.0, 0.002775073510670984, 0.00809832772925369],
            "n_up": 10, "n_chord": 28, "n_down": 14, "n_side": 10, "n_nose": 3, "n_core": 2, "n_span": 21, "n_gap": 9, "n_bl": 3
        }),
    ] {
        let mut with = rear();
        for (k, v) in topology.as_object().unwrap() {
            with[k] = v.clone();
        }
        if topology["r_hub"].is_number() {
            with["rear_radius"] = json!([0.06, 0.063]);
            with["shaft_radius"] = json!(0.005);
        }
        let (front, all) = (small(topology.clone()).unwrap(), small(with).unwrap());
        let built = |c: &Case| {
            build_mesh(c)
                .unwrap_or_else(|e| panic!("G5 {topology}: {e:?}"))
                .n_cells() as u64
        };
        let counted = mesh_cells(&all).unwrap() - mesh_cells(&front).unwrap();
        let added = built(&all) - built(&front);
        println!("G5 {topology}: {added} cells added");
        assert!(added > 0, "G5 {topology}");
        assert_eq!(counted, added, "G5 {topology}");
    }
}

#[test]
fn g6_what_cannot_be_built_is_refused_at_its_key() {
    for (change, path) in [
        (json!({"rear_radius": [0.31]}), "rear_radius"),
        (json!({"rear_z": [0.2, 0.05]}), "rear_z[1]"),
        (json!({"rear_z": [0.0, 0.05]}), "rear_z[0]"),
        (json!({"rear_radius": [0.31, 0.09]}), "rear_radius[1]"),
        (json!({"rear_radius": [0.37, 0.37]}), "rear_radius[0]"),
        (json!({"shaft_radius": 0.0}), "shaft_radius"),
        (json!({"shaft_radius": 0.1}), "shaft_radius"),
        (json!({"n_rear": 2}), "n_rear"),
        (json!({"n_shaft": 4}), "n_shaft"),
        // without rear_z every other key is alone
        (
            json!({"rear_z": [], "shaft_radius": 0.0, "n_rear": 0, "n_shaft": 0}),
            "rear_radius",
        ),
        (
            json!({"rear_z": [], "rear_radius": [], "n_rear": 0, "n_shaft": 0}),
            "shaft_radius",
        ),
        (
            json!({"rear_z": [], "rear_radius": [], "shaft_radius": 0.0, "n_shaft": 0}),
            "n_rear",
        ),
        (
            json!({"rear_z": [], "rear_radius": [], "shaft_radius": 0.0, "n_rear": 0}),
            "n_shaft",
        ),
    ] {
        let mut with = rear();
        for (k, v) in change.as_object().unwrap() {
            with[k] = v.clone();
        }
        let e = match small(with).and_then(|c| build_mesh(&c)) {
            Ok(_) => panic!("G6 {change}: built"),
            Err(e) => e,
        };
        println!("G6 {change}: {}: {}", e[0].path, e[0].message);
        assert_eq!(e[0].path, format!("mesh.fan.{path}"), "G6 {change}");
    }
}

#[test]
fn g7_a_case_without_the_keys_stays() {
    let of = |fan: Value| {
        let c = small(fan).unwrap();
        (
            build_mesh(&c).unwrap().content_hash(),
            c.tree.content_hash(),
            c.to_toml() + &c.to_json_string(),
        )
    };
    let absent = of(json!({}));
    let named = of(json!({"rear_z": [], "rear_radius": [], "shaft_radius": 0.0, "n_rear": 0, "n_shaft": 0}));
    assert!(absent == named, "G7 the defaults named");
    let with = of(rear());
    for k in ["rear_z", "rear_radius", "shaft_radius", "n_rear", "n_shaft"] {
        assert!(!absent.2.contains(k) && with.2.contains(k), "G7 {k}");
    }
    assert!(with.0 != absent.0 && with.1 != absent.1, "G7");
}

/// The columns of a table: residuals, wall torque of the rotor and balance torque [N m], total rise [Pa], pressure rise from the
/// chamber to the room [Pa], the same with the area mean of the station, share of the flow that comes back at the outlet, casing
/// pressure at the tap [Pa], moment on the casing, mass flows, largest speed, largest and mean y+ on the blade.
const COLUMNS: [&str; 15] = [
    "res_u",
    "res_p",
    "torque",
    "balance",
    "total",
    "rise",
    "rise_mean",
    "back",
    "casing",
    "m_shroud",
    "m_in",
    "m_out",
    "speed",
    "yp_max",
    "yp_mean",
];
const TORQUE: usize = 2;
const BALANCE: usize = 3;
const TOTAL: usize = 4;
const RISE: usize = 5;
const RISE_MEAN: usize = 6;
const CASING_P: usize = 8;

/// What a run gives, one row per iteration, over all its parts.
#[derive(Default)]
struct History(Vec<[f64; COLUMNS.len()]>);

impl History {
    /// Mean and range of a column over the window at the end.
    fn window(&self, c: usize) -> (f64, f64) {
        self.over(c, WINDOW)
    }

    /// The same over the last `n` iterations.
    fn over(&self, c: usize, n: usize) -> (f64, f64) {
        let w = &self.0[self.0.len().saturating_sub(n)..];
        let (lo, hi) = w.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| {
            (a.min(v[c]), b.max(v[c]))
        });
        (w.iter().map(|v| v[c]).sum::<f64>() / w.len() as f64, hi - lo)
    }

    fn text(&self) -> String {
        let mut text = format!("iteration,{}\n", COLUMNS.join(","));
        for (i, row) in self.0.iter().enumerate() {
            let _ = write!(text, "{}", i + 1);
            for v in row {
                let _ = write!(text, ",{v:e}");
            }
            text.push('\n');
        }
        text
    }

    fn read(text: &str) -> History {
        let row = |l: &str| {
            let v: Vec<f64> = l.split(',').skip(1).map(|x| x.parse().unwrap()).collect();
            v.try_into().unwrap()
        };
        History(text.lines().skip(1).map(row).collect())
    }

    /// The iteration after which the pressure rise stays within its limit of its end (amendment 6).
    fn rest(&self) -> usize {
        let end = self.0.last().unwrap()[RISE];
        let away = |v: &[f64; COLUMNS.len()]| (v[RISE] - end).abs() > RANGE * MEASURED[0];
        self.0.iter().rposition(away).map_or(0, |i| i + 1)
    }

    /// Amendment 1, point 5, over the last `flat` iterations; `grown`: the solver's guard of growing residuals has spoken.
    fn stands_still(&self, grown: bool, flat: usize) -> bool {
        self.0.len() >= 2 * WINDOW.max(flat / 2)
            && !grown
            && [TORQUE, BALANCE, TOTAL, RISE].into_iter().all(|c| {
                let (mean, range) = self.over(c, flat);
                range <= RANGE * if c == RISE { MEASURED[0] } else { mean.abs() }
            })
    }
}

#[test]
fn s1_a_run_ends_when_it_stands_still_and_not_before() {
    let table = |n: usize, column: usize, f: &dyn Fn(f64) -> f64| {
        History(
            (0..n)
                .map(|i| {
                    let mut row = [1.0; COLUMNS.len()];
                    row[column] += f(i as f64) * if column == RISE { MEASURED[0] } else { 1.0 };
                    row
                })
                .collect(),
        )
    };
    for c in [TORQUE, BALANCE, TOTAL, RISE] {
        let settling = table(LOOK, c, &|n| (-n / 200.0).exp());
        assert!(
            settling.stands_still(false, WINDOW) && !settling.stands_still(true, WINDOW),
            "{c}"
        );
        assert!(
            !table(2 * WINDOW - 1, c, &|_| 0.0).stands_still(false, WINDOW),
            "{c}: short"
        );
        assert!(
            !table(LOOK, c, &|n| 1e-5 * n).stands_still(false, WINDOW),
            "{c}: drifts"
        );
        assert!(
            !table(LOOK, c, &|n| 0.005 * (n / 9.0).sin()).stands_still(false, WINDOW),
            "{c}: swings"
        );
    }
    // a state that is left after 4000 iterations is flat at 4000 over any window, and not at 5000 over the last 2000
    let moved = |n: usize| table(n, RISE, &|i| if i < 4000.0 { 0.0 } else { 0.1 });
    assert!(moved(4000).stands_still(false, 3 * WINDOW));
    assert!(!moved(5000).stands_still(false, 2 * WINDOW) && moved(5000).stands_still(false, WINDOW));
    assert_eq!((moved(5000).rest(), moved(4000).rest()), (4000, 0));
    let h = table(5, TORQUE, &|n| n / 3.0);
    assert_eq!(History::read(&h.text()).0, h.0);
}

/// Flow [m^3/s], mass-averaged absolute total pressure [Pa] and flux of angular momentum [N m] of the whole fan through a patch,
/// in +z, and the share of the flow that goes the other way.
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

/// Faces with weights, over which a pressure is averaged.
type Weighted = Vec<(usize, f64)>;

/// Where the pressures of ADR 1563 are taken.
struct Stations {
    /// All faces of the plane of the room, and those beyond 0.97 of the casing radius there, by area.
    room: Weighted,
    edge: Weighted,
    /// The faces of the casing that the plane x = 90 mm cuts, by the length of the cut.
    tap: Weighted,
}

impl Stations {
    fn of(sim: &Simulation, z: f64) -> Stations {
        let m = &sim.geom.mesh;
        let (centre, area) = (m.face_centres(), m.face_area_vectors());
        let level = |f: usize| m.face_points(f).iter().all(|&n| (m.points()[n][2] - z).abs() < 1e-9);
        let room: Weighted = (0..m.n_faces())
            .filter(|&f| level(f))
            .map(|f| (f, area[f][2].abs()))
            .collect();
        let radius = |x: &[f64; 3]| x[0].hypot(x[1]);
        let casing = room
            .iter()
            .flat_map(|(f, _)| m.face_points(*f))
            .map(|&n| radius(&m.points()[n]))
            .fold(0.0, f64::max);
        let edge: Weighted = room
            .iter()
            .copied()
            .filter(|(f, _)| radius(&centre[*f]) > 0.97 * casing)
            .collect();
        let mut tap = Vec::new();
        for f in m.patch("shroud").unwrap().faces() {
            let p: Vec<[f64; 3]> = m.face_points(f).iter().map(|&n| m.points()[n]).collect();
            let mut cut: Vec<[f64; 2]> = Vec::new();
            for (i, a) in p.iter().enumerate() {
                let b = p[(i + 1) % p.len()];
                if (a[2] < Z_TAP) != (b[2] < Z_TAP) {
                    let s = (Z_TAP - a[2]) / (b[2] - a[2]);
                    cut.push([a[0] + s * (b[0] - a[0]), a[1] + s * (b[1] - a[1])]);
                }
            }
            if let [a, b] = cut[..] {
                tap.push((f, (a[0] - b[0]).hypot(a[1] - b[1])));
            }
        }
        assert!(!edge.is_empty() && edge.len() < room.len(), "the plane of the room");
        // the cuts go once round one passage
        let round: f64 = tap.iter().map(|t| t.1).sum::<f64>() * BLADES / (std::f64::consts::TAU * R_DUCT);
        assert!((round - 1.0).abs() < 0.01, "the plane of the tap: {round}");
        Stations { room, edge, tap }
    }

    /// The mean pressure over some faces [Pa]; a face inside the domain takes the mean of its two cells.
    fn mean(sim: &Simulation, on: &Weighted) -> f64 {
        let g = &sim.geom;
        let pb = sim.boundary_field("p").unwrap();
        let p = &sim.simple_solver().unwrap().p.values;
        let at = |f: usize| match f.checked_sub(g.n_internal) {
            Some(b) => pb[b],
            None => 0.5 * (p[g.mesh.owner()[f]] + p[g.mesh.neighbour()[f]]),
        };
        RHO * on.iter().map(|(f, w)| w * at(*f)).sum::<f64>() / on.iter().map(|v| v.1).sum::<f64>()
    }
}

/// What stands in the plane at `z`, in the absolute frame against the chamber [Pa] (amendment 6): a reading without a limit.
fn plane(sim: &Simulation, tag: &str, z: f64) {
    const RINGS: usize = 8;
    let (g, at) = (&sim.geom, Stations::of(sim, z));
    let m = &g.mesh;
    let (centre, area) = (m.face_centres(), m.face_area_vectors());
    let (ub, uc) = (
        sim.velocity().boundary_values(g),
        &sim.simple_solver().unwrap().u.values,
    );
    let chamber = Stations::mean(sim, &at_inlet(sim)) + 0.5 * RHO * inflow().powi(2);
    let radius = |f: usize| centre[f][0].hypot(centre[f][1]);
    let far = at.room.iter().map(|v| radius(v.0)).fold(0.0, f64::max) * (1.0 + 1e-9);
    let near = at.room.iter().map(|v| radius(v.0)).fold(f64::INFINITY, f64::min);
    // per ring: area, pressure, axial and tangential speed by area; over the plane: flow, and by flow the pressure and heads
    let mut rings = [[0.0; 4]; RINGS];
    let mut by_flow = [0.0; 5];
    for &(f, a) in &at.room {
        let u = match f.checked_sub(g.n_internal) {
            Some(b) => ub[b],
            None => {
                let (p, q) = (uc[m.owner()[f]], uc[m.neighbour()[f]]);
                [0, 1, 2].map(|i| 0.5 * (p[i] + q[i]))
            }
        };
        let (x, r) = (centre[f], radius(f));
        let c = [u[0] - omega() * x[1], u[1] + omega() * x[0], u[2]];
        let (ct, cr) = ((x[0] * c[1] - x[1] * c[0]) / r, (x[0] * c[0] + x[1] * c[1]) / r);
        let p = Stations::mean(sim, &vec![(f, 1.0)]) - chamber;
        let k = ((r - near) / (far - near) * RINGS as f64) as usize;
        for (s, v) in rings[k.min(RINGS - 1)].iter_mut().zip([1.0, p, c[2], ct]) {
            *s += a * v;
        }
        let q = sim.flux()[f] * area[f][2].signum();
        let head = |v: f64| 0.5 * RHO * v * v;
        for (s, v) in by_flow.iter_mut().zip([1.0, p, head(c[2]), head(ct), head(cr)]) {
            *s += q * v;
        }
    }
    let (edge, mean) = (
        Stations::mean(sim, &at.edge) - chamber,
        Stations::mean(sim, &at.room) - chamber,
    );
    let width = (far - near) / RINGS as f64;
    let mut swirl = 0.0;
    let mut lines = String::new();
    for (k, v) in rings.iter().enumerate() {
        let r = near + (k as f64 + 0.5) * width;
        let [p, cz, ct] = [1, 2, 3].map(|i| v[i] / v[0]);
        swirl += RHO * ct * ct / r * width;
        let _ = write!(lines, " | r {:.0}: {p:.1} Pa {cz:.2} {ct:.2} m/s", 1e3 * r);
    }
    let h = [1, 2, 3, 4].map(|i| by_flow[i] / by_flow[0]);
    println!(
        "PLANE {tag} at z = {z}: edge {edge:.2}, area mean {mean:.2}, edge less mean {:.2}, swirl integral {swirl:.2}; by flow: static \
         {:.2}, axial head {:.2}, tangential {:.2}, radial {:.2}, total {:.2} Pa",
        edge - mean, h[0], h[1], h[2], h[3], h.iter().sum::<f64>()
    );
    println!("RINGS {tag} static pressure, axial and tangential speed{lines}");
}

/// The faces of the inlet by area.
fn at_inlet(sim: &Simulation) -> Weighted {
    let m = &sim.geom.mesh;
    let faces = m.patch("inlet").unwrap().faces();
    faces.map(|f| (f, m.face_area_vectors()[f][2].abs())).collect()
}

#[test]
#[ignore = "reads the plane of the room from the saved state of a run, F880_RUN in F880_FROM"]
fn tell_the_plane() {
    let name = std::env::var("F880_RUN").expect("F880_RUN");
    let from = PathBuf::from(std::env::var("F880_FROM").expect("F880_FROM"));
    let r = Run::of(&name);
    let mut sim = Simulation::new(&r.case()).unwrap_or_else(|e| panic!("{e:?}"));
    sim.restart_from(&from.join(format!("{name}.rcfd")), RemapMethod::Gradient, None)
        .unwrap();
    plane(&sim, &name, r.station());
    if r.geometry == "L" {
        plane(&sim, "L-M1 at its outlet", Z_END + 0.4818);
    }
}

/// The state of a run on disk: its table and its restart file, enough for a later part to go on.
fn save(sim: &mut Simulation, h: &History, out: &Path, tag: &str) {
    std::fs::write(out.join(format!("{tag}.csv")), h.text()).unwrap();
    sim.save_restart(&out.join(format!("{tag}.rcfd"))).unwrap();
}

/// Runs a simulation after the rows of `h`, to `most` iterations or to `end`, and says what it gives. Returns how it stopped.
fn march(sim: &mut Simulation, r: &Run, h: &mut History, (most, end): (usize, Instant), out: &Path) -> &'static str {
    let (tag, before, t0) = (r.tag(), h.0.len(), Instant::now());
    let at = Stations::of(sim, r.station());
    let mut stop = "iterations";
    for i in before + 1..=most {
        let st = sim.step();
        let u = &sim.simple_solver().unwrap().u.values;
        let speed = u.iter().map(|v| v[0].hypot(v[1]).hypot(v[2])).fold(0.0, f64::max);
        let m = |k: &str| sim.monitors.last(k).unwrap_or(f64::NAN);
        let (from, to) = (through(sim, "inlet"), through(sim, "outlet"));
        let mut rotor = m("m_blade") + m("m_hub");
        if r.rig() {
            rotor += m("m_hub_end") + m("m_shaft");
        }
        let chamber = RHO * (m("p_in") + 0.5 * inflow().powi(2));
        let row = [
            st.res_u,
            st.res_p,
            -BLADES * rotor,
            to[2] - from[2] + BLADES * m("m_shroud"),
            to[1] - from[1],
            Stations::mean(sim, &at.edge) - chamber,
            Stations::mean(sim, &at.room) - chamber,
            to[3],
            Stations::mean(sim, &at.tap) - chamber,
            m("m_shroud"),
            m("m_in"),
            m("m_out"),
            speed,
            m("yp_blade"),
            m("yp_mean"),
        ];
        h.0.push(row);
        if i % 100 == 0 || st.done {
            println!(
                "{tag} {i:5}: torque {:.5} balance {:.5} N m, total {:.3} rise {:.3} casing {:.3} Pa, u {:.2e} p {:.2e}, speed {speed:.1} | {:.0} s",
                row[TORQUE], row[BALANCE], row[TOTAL], row[RISE], row[CASING_P], st.res_u, st.res_p, t0.elapsed().as_secs_f64()
            );
        }
        let broken = sim.steady_divergence().is_some() || sim.failure().is_some();
        if !row.iter().all(|x| x.is_finite()) || speed > FASTEST || broken {
            stop = "diverged";
        } else if st.done {
            stop = if st.converged { "converged" } else { "done" };
        } else if !r.start && !r.compensated && i >= LOOK && h.stands_still(sim.residual_growth().is_some(), WINDOW) {
            stop = "settled";
        } else if Instant::now() > end {
            stop = "time";
        }
        if stop != "iterations" {
            break;
        }
        if i % SAVE == 0 {
            save(sim, h, out, &tag);
        }
    }
    if stop == "diverged" {
        std::fs::write(out.join(format!("{tag}.csv")), h.text()).unwrap();
    } else {
        save(sim, h, out, &tag);
    }
    // for the workflow: whether another part is needed
    std::fs::write(out.join("stop"), stop).unwrap();
    let settled =
        stop == "converged" || (stop != "diverged" && h.stands_still(sim.residual_growth().is_some(), r.length().1));
    let seconds = t0.elapsed().as_secs_f64();
    tell(sim, r, h, settled, out);
    println!(
        "TIME {tag}: stop {stop}, iterations {} to {} in {seconds:.0} s, {:.3} s each",
        before + 1,
        h.0.len(),
        seconds / (h.0.len() - before) as f64
    );
    if let Some(d) = sim
        .steady_divergence_message()
        .or(sim.residual_growth().map(|g| g.message(true)))
    {
        println!("GUARD {tag}: {d}");
    }
    stop
}

/// The lines and the file of the result at the end of a part.
fn tell(sim: &Simulation, r: &Run, h: &History, settled: bool, out: &Path) {
    let (tag, last) = (r.tag(), h.0.last().unwrap());
    let [t, b, total, rise, mean, casing] = [TORQUE, BALANCE, TOTAL, RISE, RISE_MEAN, CASING_P].map(|c| h.window(c));
    let mass = (last[10] + last[11]).abs() / last[10].abs();
    println!(
        "VALUES {tag} at {}, {} cells: settled {settled}; torque {:.5} balance {:.5} N m, power {:.2} W, total {:.3}, rise {:.3} (area \
         mean {:.3}), casing {:.3} Pa; ranges {:.1e} {:.1e} N m, {:.1e} {:.1e} {:.1e} {:.1e} Pa",
        h.0.len(), sim.geom.n_cells(), t.0, b.0, t.0 * omega(), total.0, rise.0, mean.0, casing.0, t.1, b.1, total.1, rise.1, mean.1,
        casing.1
    );
    println!(
        "WALLS {tag}: y+ on the blade at most {:.1}, mean {:.1}; mass balance {mass:.2e}, backflow at the outlet {:.4}",
        last[13], last[14], last[7]
    );
    println!("REST {tag}: after iteration {} of {}", h.rest(), h.0.len());
    plane(sim, &tag, r.station());
    let result = json!({
        "run": tag, "rest": h.rest(), "cells": sim.geom.n_cells(), "iterations": h.0.len(), "settled": settled, "torque": t.0, "balance": b.0,
        "total": total.0, "rise": rise.0, "rise_range": rise.1, "rise_mean": mean.0, "power": t.0 * omega(),
        "power_range": t.1 * omega(), "casing": casing.0, "casing_range": casing.1, "mass": mass, "back": last[7]
    });
    std::fs::write(out.join(format!("{tag}.json")), format!("{result:#}\n")).unwrap();
}

#[test]
#[ignore = "one flow run of ADR 1563 or a part of it, chosen by the environment"]
fn run_one() {
    let env = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
    let name = env("F880_RUN").expect("F880_RUN");
    let r = Run::of(&name);
    let minutes: f64 = env("F880_MINUTES").map_or(1e6, |v| v.parse().unwrap());
    let most = env("F880_ITER").map_or(r.length().0, |v| v.parse().unwrap());
    let end = Instant::now() + Duration::from_secs_f64(60.0 * minutes);
    let out = PathBuf::from(env("F880_OUT").expect("F880_OUT"));
    std::fs::create_dir_all(&out).unwrap();
    // every part starts from a case file
    let open = |r: &Run| {
        let file = out.join(format!("{}.toml", r.tag()));
        std::fs::write(&file, r.case_text()).unwrap();
        let c = Case::parse_toml(&std::fs::read_to_string(&file).unwrap()).unwrap();
        Simulation::new(&c).unwrap_or_else(|e| panic!("{e:?}"))
    };
    let mut h = History::default();
    let from = match env("F880_FROM").map(PathBuf::from) {
        Some(d) => {
            h = History::read(&std::fs::read_to_string(d.join(format!("{}.csv", r.tag()))).unwrap());
            d.join(format!("{}.rcfd", r.tag()))
        }
        None => {
            let u = Run { start: true, ..r };
            let stop = march(&mut open(&u), &u, &mut History::default(), (START.min(most), end), &out);
            assert_ne!(stop, "diverged");
            out.join(format!("{}.rcfd", u.tag()))
        }
    };
    let mut sim = open(&r);
    println!(
        "RUN {} from {}, after {} iterations",
        r.tag(),
        from.display(),
        h.0.len()
    );
    sim.restart_from(&from, RemapMethod::Gradient, None).unwrap();
    assert!(h.0.len() < most, "the run has its {most} iterations already");
    march(&mut sim, &r, &mut h, (most, end), &out);
}

#[test]
#[ignore = "reads the results of the flow runs of ADR 1563"]
fn tell_the_answers() {
    let folder = PathBuf::from(std::env::var("F880_RESULTS").expect("F880_RESULTS"));
    let get = |run: &str| -> Option<Value> {
        let text = std::fs::read_to_string(folder.join(format!("{run}.json"))).ok()?;
        Some(serde_json::from_str(&text).unwrap())
    };
    let of = |v: &Value, k: &str| v[k].as_f64().unwrap();
    for run in [
        "A-M1", "A-M1p", "A-M1yp", "A-M2", "B-M1", "B-M1p", "B-M1yp", "B-M2p", "H-M1", "L-M1",
    ] {
        match get(run) {
            Some(v) => println!("S1, A1 {run}: settled {}, mass {:.1e}", v["settled"], of(&v, "mass")),
            None => println!("S1 {run}: no result"),
        }
    }
    if let (Some(a), Some(b)) = (get("A-M1"), get("A-M1p")) {
        let d = [
            of(&b, "rise") - of(&a, "rise"),
            of(&b, "torque") / of(&a, "torque") - 1.0,
        ];
        println!(
            "C1: A-M1p less A-M1 {d:.5?}, met {}",
            d[0].abs() <= RANGE * MEASURED[0] && d[1].abs() <= RANGE
        );
    }
    // amendment 5, point 2; the range is that of B-M1 over the iterations 2001 to 6000
    let rig_m1 = match get("B-M1p") {
        Some(p) if p["settled"] == true && RIG_M1_RANGE.contains(&of(&p, "rise")) => "B-M1p",
        _ => "B-M1",
    };
    println!("B on M1 is {rig_m1}");
    // point 4: a run on M2 that has not settled gives no number, and M1 stands in for it
    let fine = get("B-M2p").filter(|v| v["settled"] == true);
    let on = if fine.is_some() { "B-M2p" } else { rig_m1 };
    if let Some(b) = get(on) {
        for (i, (id, key)) in [("P1", "rise"), ("P2", "power"), ("P3", "casing")]
            .into_iter()
            .enumerate()
        {
            let off = of(&b, key) - MEASURED[i];
            println!(
                "{id} {on}: {key} {:.3} against {} , distance {off:.3}, band {}, met {}",
                of(&b, key),
                MEASURED[i],
                BANDS[i],
                off.abs() <= BANDS[i]
            );
        }
        println!(
            "P4 {on} less the passage of ADR 0762: {:.3} Pa",
            of(&b, "rise") - OLD_RISE
        );
    }
    let change = |rig: &str, rotor: &str| Some(of(&get(rig)?, "rise") - of(&get(rotor)?, "rise"));
    let (m1, m1y, m2) = (
        change(rig_m1, "A-M1"),
        change("B-M1yp", "A-M1yp"),
        fine.as_ref().and(change("B-M2p", "A-M2")),
    );
    println!("P4 B less A on M1, M1y, M2: {m1:.3?} {m1y:.3?} {m2:.3?} Pa");
    if let (Some(a), Some(y), Some(b)) = (m1, m1y, m2) {
        let error = [3.0 * (b - a).abs(), 3.0 * (y - a).abs()];
        println!(
            "E1: three times the differences {error:.3?} Pa, met {}",
            error.iter().all(|e| *e < b.abs())
        );
    }
    let c = |run: &str| get(run).filter(|v| v["settled"] == true);
    let rest = |run: &str| c(run).map(|v| of(&v, "rest"));
    println!(
        "amendment 6: rest of A-M1c {:?}, B-M1c {:?}; 2500 at most for the runs of 4500",
        rest("A-M1c"),
        rest("B-M1c")
    );
    for (run, without) in [
        ("A-M1c", "A-M1"),
        ("A-M2c", "A-M2"),
        ("B-M1c", "B-M1"),
        ("B-M2c", "B-M2"),
        ("L-M1c", "L-M1"),
    ] {
        if let Some(v) = get(run) {
            let d = |i: usize, k: &str| of(&v, k) - MEASURED[i];
            println!(
                "{run}: settled {}, mass {:.1e}; rise {:.2} Pa ({:.2}), power {:.2} W ({:.2}), casing {:.2} Pa ({:.2}); without the key {:.2?} Pa",
                v["settled"], of(&v, "mass"), of(&v, "rise"), d(0, "rise"), of(&v, "power"), d(1, "power"), of(&v, "casing"),
                d(2, "casing"), get(without).map(|o| of(&o, "rise"))
            );
        }
    }
    let less = |a: &str, b: &str| Some(of(&c(a)?, "rise") - of(&c(b)?, "rise"));
    println!(
        "with the key: B less A {:.2?} on M1, {:.2?} on M2; L less B {:.2?} Pa",
        less("B-M1c", "A-M1c"),
        less("B-M2c", "A-M2c"),
        less("L-M1c", "B-M1c")
    );
    for run in ["H-M1", "L-M1"] {
        if let (Some(v), Some(b)) = (get(run), get(rig_m1)) {
            let d = |k: &str| of(&v, k) - of(&b, k);
            println!(
                "E2 {run} less {rig_m1}: rise {:.3} Pa, power {:.3} W, casing {:.3} Pa",
                d("rise"),
                d("power"),
                d("casing")
            );
        }
    }
}

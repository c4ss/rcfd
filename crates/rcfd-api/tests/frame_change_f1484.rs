//! F-1484 (ADR 1612): a plane between a turning passage and a resting room changes the frame.
//!
//! T1, the trap as it was before the key, is in the record of ADR 1612 (run 52078847216 at e801177fd). The case of T1 is E1
//! here with the key, and N1 without it.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_api::validate_case::{validate, Input};
use rcfd_core::vec3;
use rcfd_fv::VectorField;
use rcfd_mesh::fan::Station;
use rcfd_mesh::fan_design::ComputerFan;
use serde_json::json;
use std::f64::consts::{PI, TAU};
use std::path::Path;

/// Inner and outer radius and length of the sector [m], speed of the zone [rad/s], `Omega r` at the outer wall [m/s].
const R: [f64; 2] = [0.05, 0.1];
const LENGTH: f64 = 0.1;
const EDGE: f64 = 0.5 * LENGTH;
const OMEGA: f64 = 20.0;
const TIP: f64 = OMEGA * R[1];

/// A vortex between two walls that turn and slide: `u_theta = a r + b / r`, `u_z = c ln r + d`, an exact solution.
#[derive(Clone, Copy)]
struct Vortex {
    a: f64,
    b: f64,
    c: f64,
    d: f64,
}

const REST: Vortex = Vortex {
    a: 0.0,
    b: 0.0,
    c: 0.0,
    d: 0.0,
};

impl Vortex {
    /// The velocity seen from the room.
    fn at(&self, x: [f64; 3]) -> [f64; 3] {
        let r2 = x[0] * x[0] + x[1] * x[1];
        let w = self.a + self.b / r2;
        [-w * x[1], w * x[0], 0.5 * self.c * r2.ln() + self.d]
    }

    /// The `velocity` of all walls and ends as the case writes it; the zone below `edge` has it in its frame.
    fn walls(&self, edge: f64) -> String {
        let w = format!(
            "({:?} [1/s] + {:?} [m^2/s] / (x^2 + y^2) - if(z < {edge:?} [m], {OMEGA:?} [1/s], 0 [1/s]))",
            self.a, self.b
        );
        let z = format!(
            "{:?} [m/s] * 0.5 * ln((x^2 + y^2) / 1 [m^2]) + {:?} [m/s]",
            self.c, self.d
        );
        ["inner", "outer", "zmin", "zmax"]
            .map(|p| {
                format!(
                    "[boundaries.{p}]\nvelocity = \"fixed\"\nvelocity_expression_x = \"-{w} * y\"\nvelocity_expression_y = \"{w} * x\"\nvelocity_expression_z = \"{z}\"\n"
                )
            })
            .concat()
    }
}

/// The zone below `edge`, with `key` as more lines of the source.
fn frame(edge: f64, key: &str) -> String {
    format!(
        "[sources.frame]\ntype = \"rotating_frame\"\nangular_velocity = {OMEGA:?}\nzone = \"box\"\nbox_min = [-1.0, -1.0, -1.0]\nbox_max = [1.0, 1.0, {edge:?}]\n{key}"
    )
}

/// The sector with `m` times 8 x 5 x 10 cells.
fn sector(m: usize, nu: f64, vortex: Vortex, edge: f64, sources: &str) -> String {
    format!(
        "[mesh]\ngenerator = \"annulus_3d_sector\"\nnx = {}\nny = {}\nnz = {}\nr_in = {:?}\nr_out = {:?}\nlz = {LENGTH:?}\nsector_angle = 40.0\n[physics]\nnu = {nu:?}\nrho = 1.0\n{}{sources}[solver]\nalgorithm = \"simplec\"\nconvection = \"linear_upwind\"\nmax_iterations = 4000\ntolerance_u = 1e-11\ntolerance_p = 1e-11\n",
        8 * m,
        5 * m,
        10 * m,
        R[0],
        R[1],
        vortex.walls(edge)
    )
}

const KEY: &str = "frame_change = true\n";

fn built(text: &str) -> Simulation {
    let case = Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}\n{text}"))
}

/// The run and its largest error of the velocity in the zone and outside, in parts of `Omega r` at the outer wall.
fn solved(name: &str, text: &str, vortex: Vortex, edge: f64) -> (Simulation, [f64; 2]) {
    let mut sim = built(text);
    let n = sim.run(4000);
    let (mut most, mut sum, mut count) = ([0.0f64; 2], [0.0f64; 2], [0usize; 2]);
    for (x, u) in sim.geom.mesh.cell_centres().iter().zip(&sim.velocity().values) {
        let k = usize::from(x[2] > edge);
        let w = [OMEGA, 0.0][k];
        let seen = [u[0] - w * x[1], u[1] + w * x[0], u[2]];
        let e = vec3::norm(vec3::sub(seen, vortex.at(*x))) / TIP;
        most[k] = most[k].max(e);
        sum[k] += e * e;
        count[k] += 1;
    }
    let mean = [0, 1].map(|k| (sum[k] / count[k].max(1) as f64).sqrt());
    let last = sim.last().expect("a run");
    println!(
        "{name}: {n} iterations, converged {}, residuals {:.1e} {:.1e}; largest error in the zone {:.3e}, outside {:.3e}; root mean square {:.3e}, {:.3e}",
        sim.is_converged(),
        last.res_u,
        last.res_p,
        most[0],
        most[1],
        mean[0],
        mean[1]
    );
    assert!(sim.failure().is_none(), "{name}: {:?}", sim.failure());
    (sim, most)
}

/// E1 to E4: the error outside the zone on two meshes, next to the same flow wholly in the room's frame.
fn exact(name: &str, nu: f64, vortex: Vortex) -> Simulation {
    let mut errors = Vec::new();
    let mut fine = None;
    for m in [2, 4] {
        let one = sector(m, nu, vortex, 0.0, "");
        solved(&format!("{name} mesh {m}, one frame"), &one, vortex, 0.0);
        let two = sector(m, nu, vortex, EDGE, &frame(EDGE, KEY));
        let (sim, e) = solved(&format!("{name} mesh {m}, two frames"), &two, vortex, EDGE);
        errors.push(e[1]);
        fine = Some(sim);
    }
    let ratio = errors[0] / errors[1];
    println!(
        "{name}: outside the zone {:.3e} and {:.3e} of Omega r, ratio {ratio:.2}",
        errors[0], errors[1]
    );
    assert!(errors[1] <= 0.01, "{name}: {errors:?}");
    assert!(ratio >= 2.8, "{name}: {errors:?}, ratio {ratio}");
    fine.expect("two meshes")
}

/// Kinematic viscosity for the Reynolds number 20 of the largest axial speed on the gap.
const NU: f64 = TIP * (R[1] - R[0]) / 20.0;

/// E1 and E4 on the coarser mesh alone, held to the limit of the finer one, and E5: the fast tests of the records below.
#[test]
fn e1_e4_e5_on_the_coarser_mesh() {
    for (name, nu, vortex) in [("E1", 0.02, REST), ("E4", NU, backflow())] {
        let text =
            sector(2, nu, vortex, EDGE, &frame(EDGE, KEY)).replace("max_iterations = 4000", "max_iterations = 1000");
        let (sim, e) = solved(&format!("{name} mesh 2, fast"), &text, vortex, EDGE);
        assert!(e[1] <= 0.01, "{name}: {e:?}");
        balances(&sim, name, 1e-6);
    }
}

#[test]
#[ignore = "heavy record of ADR 1612, several minutes"]
fn e1_air_at_rest_beside_the_turning_half_stays_at_rest() {
    exact("E1", 0.02, REST);
}

#[test]
#[ignore = "heavy record of ADR 1612, several minutes"]
fn e2_a_solid_vortex_passes_unchanged() {
    for d in [TIP, -TIP] {
        let v = Vortex {
            a: 0.5 * OMEGA,
            d,
            ..REST
        };
        exact(&format!("E2 u_z {d}"), NU, v);
    }
}

#[test]
#[ignore = "heavy record of ADR 1612, several minutes"]
fn e3_a_free_vortex_passes_unchanged() {
    for d in [TIP, -TIP] {
        let v = Vortex {
            b: 0.5 * TIP * R[0],
            d,
            ..REST
        };
        exact(&format!("E3 u_z {d}"), NU, v);
    }
}

/// The vortex of E4: air goes to the room at the inner and comes back at the outer wall.
fn backflow() -> Vortex {
    let span = (R[1] / R[0]).ln();
    Vortex {
        a: 0.25 * OMEGA,
        b: 0.25 * TIP * R[0],
        c: -2.0 * TIP / span,
        d: TIP + 2.0 * TIP * R[0].ln() / span,
    }
}

/// E5: mass, axial and angular momentum over the plane, seen from both sides.
fn balances(sim: &Simulation, name: &str, limit: f64) {
    let carried = carried(sim, sim.velocity(), sim.flux(), false);
    let gross = carried.gross;
    for (k, what) in ["volume", "axial momentum", "angular momentum"].iter().enumerate() {
        let [a, b] = [carried.sides[0][k], carried.sides[1][k]];
        println!("E5 {name} {what}: {a:.12e} and {b:.12e}, gross {:.3e}", gross[k]);
        assert!((a + b).abs() <= limit * gross[k], "E5 {name} {what}: {a} {b}");
    }
}

#[test]
#[ignore = "heavy record of ADR 1612, several minutes"]
fn e4_e5_a_vortex_with_backflow_passes_and_the_plane_keeps_the_balances() {
    let sim = exact("E4", NU, backflow());
    balances(&sim, "E4", 1e-10);
}

struct Carried {
    /// Volume, axial and absolute angular momentum out of the zone's side and out of the room's side.
    sides: [[f64; 3]; 2],
    gross: [f64; 3],
}

/// What the flux `phi` carries over the plane with the face values of `u`: the linear mean, or `upwind`.
fn carried(sim: &Simulation, u: &VectorField, phi: &[f64], upwind: bool) -> Carried {
    let geom = &sim.geom;
    let mesh = &geom.mesh;
    let coeffs = [0, 1, 2].map(|k| u.boundary_coeffs(geom, k));
    let mut out = Carried {
        sides: [[0.0; 3]; 2],
        gross: [0.0; 3],
    };
    for (side, name) in ["frame_frame", "frame_room"].iter().enumerate() {
        for f in mesh.patch(name).expect("a cut patch").faces() {
            let own = u.values[mesh.owner()[f]];
            let i = f - geom.n_internal;
            let mut v = [0, 1, 2].map(|k| {
                let c = &coeffs[k][i];
                match (upwind, phi[f] > 0.0) {
                    (false, _) => c.value(own[k]),
                    (true, true) => own[k],
                    // the cell across, as the convection reads it
                    (true, false) => c.b / (1.0 - c.a),
                }
            });
            let x = mesh.face_centres()[f];
            if side == 0 {
                v = vec3::add(v, vec3::cross([0.0, 0.0, OMEGA], x));
            }
            let parts = [1.0, v[2], x[0] * v[1] - x[1] * v[0]];
            for k in 0..3 {
                out.sides[side][k] += phi[f] * parts[k];
                out.gross[k] += (phi[f] * parts[k]).abs();
            }
        }
    }
    out
}

/// The sector with the plane, for the checks that need no run.
fn plane() -> Simulation {
    built(&sector(2, NU, REST, EDGE, &frame(EDGE, KEY)))
}

/// C1: a field that is linear in each half has one face value and one normal gradient on both sides.
#[test]
fn c1_a_linear_field_has_one_value_and_one_gradient_on_the_plane() {
    let sim = plane();
    let geom = &sim.geom;
    let mesh = &geom.mesh;
    let mut u = sim.velocity().clone();
    // one linear field of the room, seen from the zone in the zone
    let linear = |x: [f64; 3]| {
        [
            0.3 + 2.0 * x[0] - 5.0 * x[1] + 4.0 * x[2],
            -0.2 + 7.0 * x[0] + x[1] - 3.0 * x[2],
            1.0 - 6.0 * x[0] + 2.0 * x[1] + 9.0 * x[2],
        ]
    };
    for (x, v) in mesh.cell_centres().iter().zip(&mut u.values) {
        *v = linear(*x);
        if x[2] < EDGE {
            *v = vec3::sub(*v, vec3::cross([0.0, 0.0, OMEGA], *x));
        }
    }
    let coeffs = [0, 1, 2].map(|k| u.boundary_coeffs(geom, k));
    let (mut value, mut slope, mut faces) = (0.0f64, 0.0f64, 0);
    for (side, name) in ["frame_frame", "frame_room"].iter().enumerate() {
        for f in mesh.patch(name).expect("a cut patch").faces() {
            let own = u.values[mesh.owner()[f]];
            let i = f - geom.n_internal;
            let (x, n) = (mesh.face_centres()[f], geom.normal(f));
            let mut v = [0, 1, 2].map(|k| coeffs[k][i].value(own[k]));
            if side == 0 {
                v = vec3::add(v, vec3::cross([0.0, 0.0, OMEGA], x));
            }
            value = value.max(vec3::norm(vec3::sub(v, linear(x))) / TIP);
            let g = [0, 1, 2].map(|k| coeffs[k][i].c * own[k] + coeffs[k][i].d);
            let want = vec3::scale([4.0, -3.0, 9.0], n[2]);
            slope = slope.max(vec3::norm(vec3::sub(g, want)) * EDGE / TIP);
            faces += 1;
        }
    }
    println!("C1: {faces} faces, value {value:.2e}, normal gradient times the half length {slope:.2e} of Omega r");
    assert_eq!(faces, 2 * 16 * 10);
    assert!(value <= 1e-12 && slope <= 1e-12, "C1: {value} {slope}");
}

/// C2: whatever the field and the direction of the air, what leaves one side enters the other.
#[test]
fn c2_any_field_carries_the_same_over_both_sides() {
    let sim = plane();
    let geom = &sim.geom;
    let mut seed = 14840u64;
    let mut random = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (seed >> 11) as f64 / (1u64 << 52) as f64 - 1.0
    };
    let mut u = sim.velocity().clone();
    for v in &mut u.values {
        *v = [0.0; 3].map(|_: f64| TIP * random());
    }
    let mut phi = vec![0.0; geom.mesh.n_faces()];
    let at = geom
        .mesh
        .patches()
        .iter()
        .position(|p| p.name == "frame_frame")
        .unwrap();
    let partner = geom.periodic_partner[at].as_ref().unwrap();
    for (f, &g) in geom.mesh.patches()[at].faces().zip(partner) {
        phi[f] = random();
        phi[g] = -phi[f];
    }
    for upwind in [true, false] {
        let c = carried(&sim, &u, &phi, upwind);
        for k in 0..3 {
            let [a, b] = [c.sides[0][k], c.sides[1][k]];
            println!("C2 upwind {upwind} part {k}: {a:.15e} and {b:.15e}");
            assert!(a != 0.0 && (a + b).abs() <= 1e-12 * c.gross[k], "C2: {a} {b}");
        }
    }
}

/// The errors of a text: those of the reader, else those of the built simulation.
fn refusals(text: &str) -> Vec<(String, String)> {
    let errors = match Case::parse_toml(text) {
        Err(e) => e,
        Ok(c) => Simulation::new(&c).err().unwrap_or_default(),
    };
    errors.into_iter().map(|d| (d.path, d.message)).collect()
}

/// N1: what the key does not support, and a zone that ends inside the mesh without it, are refused by name.
#[test]
fn n1_every_refusal_is_at_its_key_and_names_the_new_one() {
    let base = sector(2, NU, REST, EDGE, &frame(EDGE, KEY));
    assert_eq!(refusals(&base), [], "N1 the case itself");
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let report = |text: &str| {
        let input = Input {
            text,
            is_json: false,
            solid: false,
            base_dir: root,
            root,
            confine: &|_, _| Ok(()),
        };
        validate(&input).diagnostics
    };
    let errors = |text: &str| {
        report(text)
            .into_iter()
            .filter(|d| d["severity"] == "error")
            .collect::<Vec<_>>()
    };
    assert_eq!(
        errors(&base),
        Vec::<serde_json::Value>::new(),
        "N1 validate_case, the case itself"
    );

    // the trap: the same without the key
    let trap = base.replace(KEY, "");
    let found = refusals(&trap);
    println!("N1 trap: {found:?}");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].0, "sources.frame.zone");
    assert!(found[0].1.contains("sources.frame.frame_change = true"));
    let found = errors(&trap);
    assert!(
        found.len() == 1 && found[0]["code"] == "VC120" && found[0]["path"] == "sources.frame.zone",
        "{found:?}"
    );

    // set-ups that are right without the key
    let rest = trap.replace(&format!("angular_velocity = {OMEGA:?}"), "angular_velocity = 0.0");
    assert_eq!(refusals(&rest), [], "N1 a frame at rest");
    let whole = trap.replace(&format!("1.0, 1.0, {EDGE:?}"), "1.0, 1.0, 1.0");
    assert_eq!(refusals(&whole), [], "N1 the whole mesh");
    let other = frame(1.0, "")
        .replace("sources.frame", "sources.other")
        .replace("-1.0, -1.0, -1.0", &format!("-1.0, -1.0, {EDGE:?}"));
    let two = trap.replace("[solver]", &format!("{other}[solver]"));
    assert_eq!(refusals(&two), [], "N1 two zones of one frame");

    let source = |more: &str| base.replace("[solver]", &format!("{more}[solver]"));
    let solver = |more: &str| base.replace("[solver]\n", &format!("[solver]\n{more}\n"));
    let frame_line = |a: &str, b: &str| base.replace(a, b);
    let transient = "algorithm = \"pimple\"\ndt = 1e-3\nend_time = 1e-2";
    let steady = "algorithm = \"simplec\"";
    let key = "sources.frame.frame_change";
    let k_epsilon = "[turbulence]\nmodel = \"k_epsilon\"\n";
    let cases = [
        ("pimple", frame_line(steady, transient), "solver.algorithm"),
        ("compressible", frame_line(steady, "algorithm = \"compressible\""), "solver.algorithm"),
        ("mrf", frame_line("\"rotating_frame\"", "\"mrf\""), key),
        ("zone all", frame_line("zone = \"box\"", "zone = \"all\""), key),
        (
            "second frame",
            source("[sources.b]\ntype = \"mrf\"\nangular_velocity = 1.0\nzone = \"all\"\n"),
            key,
        ),
        (
            "motion",
            source("[motions.m]\nkind = \"prescribed\"\naxis = [0.0, 0.0, 1.0]\ndofs = [\"rotation\"]\nangular_velocity = 1.0\n")
                .replace(KEY, "frame_change = true\nmotion = \"m\"\n"),
            key,
        ),
        ("k-epsilon", source(k_epsilon), "turbulence.model"),
        ("energy", source("[energy]\nenabled = true\n"), "energy.enabled"),
        ("scalar", source("[scalars.s]\ndiffusivity = 1.0\n"), "scalars"),
        (
            "solid",
            source("[solids.s]\nzone = \"all\"\nconductivity = 1.0\ndensity = 1.0\nspecific_heat = 1.0\n"),
            "solids",
        ),
        (
            "partner gradient",
            solver("periodic_gradient = \"partner_cell\""),
            "solver.periodic_gradient",
        ),
        (
            "no edge",
            frame_line(&format!("1.0, 1.0, {EDGE:?}"), "1.0, 1.0, 1.0"),
            "sources.frame.zone",
        ),
        (
            "a plane along the axis",
            frame_line(&format!("1.0, 1.0, {EDGE:?}"), "1.0, 0.02, 1.0"),
            "sources.frame.zone",
        ),
        ("a cylinder", cylinder(), "sources.frame.zone"),
    ];
    let mut missed = Vec::new();
    for (name, text, path) in cases {
        let found = refusals(&text);
        println!("N1 {name}: {found:?}");
        if !found.iter().any(|(p, m)| p == path && m.contains("frame_change")) {
            missed.push(name);
        }
    }
    assert!(missed.is_empty(), "N1 not refused by name: {missed:?}");
}

/// A sector whose zone `rotor` ends at a cylinder.
fn cylinder() -> String {
    let wall = |p: &str| format!("[boundaries.{p}]\nvelocity = \"fixed\"\n");
    let walls = ["inner", "outer", "zmin", "zmax"].map(wall).concat();
    format!(
        "[mesh]\ngenerator = \"annulus_3d_sector_cylindrical_interface\"\nnx = 24\nnx_right = 20\nsector_angle = 60.0\nny = 16\nnz = 1\nny_right = 8\nnz_right = 1\nr_in = 1.0\nr_interface = 1.5\nr_out = 2.0\nlz = 0.1\n[physics]\nnu = 1.0\n{walls}[sources.frame]\ntype = \"rotating_frame\"\nangular_velocity = 1.0\nzone = \"cell_zone\"\ncell_zone = \"rotor\"\n{KEY}[solver]\nalgorithm = \"simplec\"\n"
    )
}

// ---------------------------------------------------------------- P1, P2, X1: a fan passage with a duct behind the hub

const RHO: f64 = 1.2;
const SPEED: f64 = 3000.0 * TAU / 60.0;
/// Flow of the settled run A/U of ADR 1590, addendum 4 [m^3/s].
const FLOW: f64 = 0.018_368_35;
/// Length of the passage up to the end of the hub, distance of the plane behind it, and of the outlet [m].
const PLANE: f64 = 0.01;
const OUTLET: f64 = 0.04;
/// The shaft goes on with this part of the hub radius: a step of 0.65 mm, the smallest that holds the wall cells.
const SHAFT: f64 = 0.97;

/// The fan of the settled run (ADR 1612, amendment 3; the default fan of amendment 2 does not come to rest here).
fn fan() -> ComputerFan {
    ComputerFan::rom_reference()
}

/// One passage of [`fan`] with the counts of mesh A of ADR 1427 up to the end of the hub, then a duct about a shaft that turns
/// with it. All of it in the frame of the rotor, or with a plane [`PLANE`] behind the hub from where on it is solved in the
/// room's frame.
fn passage(two_frames: bool, algorithm: &str, model: &str) -> String {
    let fan = fan();
    let f = fan.axial_fan(0, 0.03, 0.0);
    let casing = fan.r_tip + fan.tip_gap;
    let (w, cz) = (SPEED, FLOW / (PI * (casing.powi(2) - fan.r_hub.powi(2))));
    let list = |get: fn(&Station) -> f64| -> Vec<f64> { f.stations.iter().map(get).collect() };
    let mut keys = json!({
        "n_blades": f.n_blades, "r_hub": f.r_hub, "r_tip": f.r_tip, "tip_clearance": f.tip_clearance,
        "axial_extent": f.axial_extent, "z_le_root": f.z_le_root,
        "station_radius": list(|s| s.radius), "station_chord": list(|s| s.chord),
        "station_stagger": list(|s| s.stagger.to_degrees()), "station_camber": list(|s| s.camber),
        "station_camber_pos": list(|s| s.camber_pos), "station_thickness": list(|s| s.thickness),
        "station_sweep": list(|s| s.sweep), "station_lean": list(|s| s.lean), "first_cell_height": 5e-5,
        "topology": "c_grid", "c_grid_construction": "offset_seam_refinable", "c_grid_grading": "capped", "growth": 1.2,
        "rear_z": [PLANE, OUTLET], "rear_radius": [casing, casing], "shaft_radius": SHAFT * f.r_hub, "n_rear": 20, "n_shaft": 9
    });
    let names = [
        "n_up", "n_chord", "n_down", "n_side", "n_nose", "n_core", "n_span", "n_gap", "n_bl",
    ];
    for (k, n) in names.iter().zip([8, 28, 16, 8, 4, 2, 20, 12, 4]) {
        keys[*k] = json!(n);
    }
    let plane = f.axial_extent + PLANE;
    // the speed of the frame where the point is, and a wall that turns with `rate`
    let of_frame = if two_frames {
        format!("if(z < {plane:?} [m], {w:?} [1/s], 0 [1/s])")
    } else {
        format!("{w:?} [1/s]")
    };
    let wall = |rate: f64| {
        json!({
            "velocity": "fixed", "turbulence": "wall",
            "velocity_expression_x": format!("({of_frame} - {rate:?} [1/s]) * y"),
            "velocity_expression_y": format!("({rate:?} [1/s] - {of_frame}) * x")
        })
    };
    let k = 1.5 * (0.01 * cz).powi(2);
    let length = 0.07 * 2.0 * (casing - f.r_hub);
    let turning = json!({"velocity": "fixed", "turbulence": "wall"});
    let mut inlet = json!({
        "velocity": "fixed", "velocity_value": [0.0, 0.0, cz], "velocity_expression_x": format!("{w:?} [1/s] * y"),
        "velocity_expression_y": format!("-{w:?} [1/s] * x"), "turbulence": "inlet", "turbulence_spec": "values"
    });
    if model == "k_omega_sst" {
        inlet["k_value"] = json!(k);
        inlet["omega_value"] = json!(k.sqrt() / (0.09f64.powf(0.25) * length));
    } else {
        inlet["nutilde_value"] = json!(4.5e-5);
    }
    let mut source = json!({"type": "rotating_frame", "angular_velocity": w});
    if two_frames {
        source["zone"] = json!("box");
        source["box_min"] = json!([-1.0, -1.0, -1.0]);
        source["box_max"] = json!([1.0, 1.0, plane]);
        source["frame_change"] = json!(true);
    }
    let moment = |p: &str| json!({"type": "moment", "patch": p, "direction": [0.0, 0.0, 1.0]});
    let case = json!({
        "mesh": {"source": "generator", "generator": "axial_fan_sector", "fan": keys},
        "physics": {"nu": 1.5e-5, "rho": RHO},
        "turbulence": {"model": model},
        "initial": {
            "velocity": [0.0, 0.0, cz], "velocity_expression_x": format!("{of_frame} * y"),
            "velocity_expression_y": format!("-{of_frame} * x")
        },
        "boundaries": {
            "inlet": inlet,
            "outlet": {
                "bc_kind": "radial_equilibrium_outlet", "radial_reference": "area_average", "bc_pressure": 0.0,
                "radial_frame_rate": if two_frames { 0.0 } else { w }
            },
            "hub": turning, "blade": turning, "hub_end": turning, "shaft": wall(w), "shroud": wall(0.0)
        },
        "sources": {"frame": source},
        "solver": {
            "algorithm": algorithm, "convection": "upwind", "simplec_boundary_compensation": algorithm == "simplec",
            "max_iterations": 100_000, "tolerance_u": 1e-12, "tolerance_p": 1e-12
        },
        "reports": {
            "m_blade": moment("blade"), "m_hub": moment("hub"), "p_in": {"type": "area_average", "patch": "inlet"},
            "m_in": {"type": "mass_flow", "patch": "inlet"}, "m_out": {"type": "mass_flow", "patch": "outlet"}
        }
    });
    Case::from_json(&case).unwrap_or_else(|e| panic!("{e:?}")).to_toml()
}

/// Torque on blade and hub [N m] of the whole rotor and static rise [Pa].
fn values(sim: &Simulation) -> [f64; 2] {
    let m = |k: &str| sim.monitors.last(k).expect("a report");
    [-7.0 * (m("m_blade") + m("m_hub")), -RHO * m("p_in")]
}

const LONGEST: usize = 3000;

/// At most [`LONGEST`] iterations, ended when both values range over at most 1e-4 of their scales in the last 500. The means
/// over these 500, and whether the run came to rest: that range, and a residual below 1e-3 at 2000 iterations.
fn run_passage(name: &str, two_frames: bool, algorithm: &str, model: &str) -> (Simulation, [f64; 2], bool) {
    let start = std::time::Instant::now();
    let mut sim = built(&passage(two_frames, algorithm, model));
    println!("{name}: {} cells", sim.geom.n_cells());
    let scale = [0.0029, dynamic()];
    let mut rows: Vec<[f64; 2]> = Vec::new();
    let (mut at_2000, mut rest) = (f64::NAN, false);
    for i in 1..=LONGEST {
        sim.run(1);
        assert!(sim.failure().is_none(), "{name}: {:?} at {i}", sim.failure());
        rows.push(values(&sim));
        let last = sim.last().expect("a step");
        if i % 250 == 0 {
            println!("{name} {i}: {:?} {:.2e} {:.2e}", values(&sim), last.res_u, last.res_p);
        }
        if i == 2000 {
            at_2000 = last.res_u;
        }
        rest = i >= 2000
            && (0..2).all(|k| {
                let w = rows[i - 500..].iter().map(|r| r[k]);
                w.clone().fold(f64::MIN, f64::max) - w.fold(f64::MAX, f64::min) <= 1e-4 * scale[k]
            });
        if rest {
            break;
        }
    }
    let n = rows.len();
    let tail = &rows[n - 500..];
    let mean = [0, 1].map(|k| tail.iter().map(|r| r[k]).sum::<f64>() / 500.0);
    let range = [0, 1].map(|k| {
        let w = tail.iter().map(|r| r[k]);
        w.clone().fold(f64::MIN, f64::max) - w.fold(f64::MAX, f64::min)
    });
    let m = |k: &str| sim.monitors.last(k).expect("a report");
    println!(
        "{name} VALUES: {n} iterations in {:.0} s, torque {:.5e} N m (range {:.1e}), static rise {:.4} Pa (range {:.1e}), mass in {:.6e} out {:.6e}, residual at 2000 {at_2000:.2e}, at rest {rest}",
        start.elapsed().as_secs_f64(),
        mean[0],
        range[0],
        mean[1],
        range[1],
        m("m_in"),
        m("m_out")
    );
    (sim, mean, rest && at_2000 < 1e-3)
}

/// Both frames, one after the other. `None` if the control in one frame does not come to rest: then nothing is said about the
/// plane. If only the case with the plane does not, that is the failure of ADR 0082, and the test ends.
fn pair(name: &str, algorithm: &str, model: &str) -> Option<(Simulation, [f64; 2])> {
    let (_, one, rest) = run_passage(&format!("{name}, one frame"), false, algorithm, model);
    if !rest {
        println!("{name}: NO CONTROL, the case in one frame does not come to rest");
        return None;
    }
    let (sim, two, rest) = run_passage(&format!("{name}, two frames"), true, algorithm, model);
    let d = compared(name, one, two);
    assert!(
        rest,
        "{name}: the stop rule of ADR 1612, only the case with the plane does not come to rest"
    );
    Some((sim, d))
}

/// `rho (Omega r)^2 / 2` at the casing [Pa].
fn dynamic() -> f64 {
    let fan = fan();
    0.5 * RHO * (SPEED * (fan.r_tip + fan.tip_gap)).powi(2)
}

/// Differences of torque (relative) and of the static rise in parts of [`dynamic`].
fn compared(name: &str, one: [f64; 2], two: [f64; 2]) -> [f64; 2] {
    let d = [(two[0] / one[0] - 1.0).abs(), (two[1] - one[1]).abs() / dynamic()];
    println!(
        "{name}: torque differs by {:.3} %, static rise by {:.3} %",
        100.0 * d[0],
        100.0 * d[1]
    );
    d
}

/// X1: the run of the passage from its restart file goes on with the same bits.
fn continued(sim: &mut Simulation) {
    let dir = std::env::temp_dir().join(format!("rcfd-f1484-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("passage.rcfd");
    sim.save_restart(&file).unwrap();
    let mut other = built(&passage(true, "simplec", "k_omega_sst"));
    other.load_restart(&file).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    sim.run(20);
    other.run(20);
    let same = sim.velocity().values == other.velocity().values
        && sim.pressure().values == other.pressure().values
        && sim.flux() == other.flux();
    println!("X1: 20 iterations after the restart, same bits {same}");
    assert!(same, "X1");
}

#[test]
#[ignore = "heavy record of ADR 1612, about an hour"]
fn p1_x1_a_fan_passage_in_one_and_in_two_frames() {
    let (mut sim, simplec) = pair("P1 simplec", "simplec", "k_omega_sst").expect("a control that comes to rest");
    continued(&mut sim);
    let simple = pair("P1 simple", "simple", "k_omega_sst")
        .expect("a control that comes to rest")
        .1;
    for (name, d) in [("simplec", simplec), ("simple", simple)] {
        assert!(d.iter().all(|x| *x <= 0.01), "P1 {name}: {d:?}");
    }
}

/// P2 may differ, and is then explained in the record; so only the plane's failure to come to rest is asserted.
#[test]
#[ignore = "heavy record of ADR 1612, about half an hour"]
fn p2_the_passage_with_spalart_allmaras() {
    pair("P2", "simplec", "spalart_allmaras");
}

/// The two set-ups of P1 are accepted and the plane lies on a layer of cells.
#[test]
fn p1_the_passage_is_accepted_with_the_plane() {
    let case = Case::parse_toml(&passage(true, "simplec", "k_omega_sst")).unwrap();
    let mesh = rcfd_api::sim::build_mesh(&case).unwrap_or_else(|e| panic!("{e:?}"));
    let (a, b) = (
        mesh.patch("frame_frame").unwrap().size,
        mesh.patch("frame_room").unwrap().size,
    );
    println!("P1 mesh: {} cells, {a} and {b} faces on the plane", mesh.n_cells());
    assert!(a == b && a > 0);
}

// ADR 1368: the record of this file, the primary ADR of its tests.
//! F-1300 (ADR 1368): `mesh.fan.c_grid_construction = "offset_seam"`, a fan passage whose periodic seams match with an offset
//! along the blade. Both 120 mm fans of the library come below 70 degrees and a skewness of 4 from a case file; the seam pairs are exact
//! rotation images and conserve; uniform flow and solid-body swirl are as exact as with no offset.

use rcfd_api::case::{Case, Diagnostic};
use rcfd_api::fan_case::{cgrid_spec_of, fan_of};
use rcfd_api::mesh_preview::cell_estimate;
use rcfd_api::sim::{build_mesh, Simulation};
use rcfd_fv::FvGeometry;
use rcfd_mesh::fan::AxialFan;
use rcfd_mesh::fan_cgrid::{build_cgrid_mesh_with, CGridOptions, CGridSpec};
use rcfd_mesh::fan_design::ComputerFan;
use rcfd_mesh::fan_mesh::FirstCell;
use rcfd_mesh::fan_offset::{build_offset_seam_mesh, build_with_offset, walk_angle, OffsetSeamMesh};
use rcfd_mesh::quality::{check_mesh, compute_metrics};
use rcfd_mesh::Mesh;
use serde_json::{json, Value};
use std::sync::Arc;

type V3 = [f64; 3];

/// `mesh.fan` of the fan `f` with the registered counts.
fn fan_keys(f: &AxialFan) -> Value {
    let list = |get: fn(&rcfd_mesh::fan::Station) -> f64| -> Vec<f64> { f.stations.iter().map(get).collect() };
    json!({
        "topology": "c_grid", "c_grid_construction": "offset_seam",
        "n_blades": f.n_blades, "r_hub": f.r_hub, "r_tip": f.r_tip, "tip_clearance": f.tip_clearance,
        "axial_extent": f.axial_extent, "z_le_root": f.z_le_root,
        "station_radius": list(|s| s.radius), "station_chord": list(|s| s.chord),
        "station_stagger": list(|s| s.stagger.to_degrees()), "station_camber": list(|s| s.camber),
        "station_camber_pos": list(|s| s.camber_pos), "station_thickness": list(|s| s.thickness),
        "station_sweep": list(|s| s.sweep), "station_lean": list(|s| s.lean),
        "n_up": 14, "n_chord": 40, "n_down": 20, "n_side": 14, "n_nose": 4, "n_core": 2, "n_span": 30, "n_gap": 12,
        "n_bl": 4, "growth": 1.2, "first_cell_height": 5e-5
    })
}

fn case_of(keys: Value) -> Case {
    Case::from_json(&json!({"mesh": {"source": "generator", "generator": "axial_fan_sector", "fan": keys}}))
        .unwrap_or_else(|e| panic!("{e:?}"))
}

/// (name, fan, registered offset, cells of the model)
fn both() -> [(&'static str, AxialFan, usize, usize); 2] {
    [
        ("default", ComputerFan::default().axial_fan(0, 0.03, 0.04), 26, 102_420),
        (
            "rom_reference",
            ComputerFan::rom_reference().axial_fan(0, 0.03, 0.04),
            45,
            121_572,
        ),
    ]
}

/// The library mesh of a case, with its bookkeeping.
fn library(c: &Case) -> OffsetSeamMesh {
    build_offset_seam_mesh(&fan_of(c), &cgrid_spec_of(c)).unwrap_or_else(|e| panic!("{e:?}"))
}

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn norm(a: V3) -> f64 {
    dot(a, a).sqrt()
}

/// `a` turned by `angle` about the z axis.
fn turn(a: V3, angle: f64) -> V3 {
    let (s, c) = angle.sin_cos();
    [c * a[0] - s * a[1], s * a[0] + c * a[1], a[2]]
}

/// The seam pairs `(f, g, angle)` as the solver pairs them: turning `f` by `angle` gives `g`.
fn pairs(geom: &FvGeometry, sector: f64) -> Vec<(usize, usize, f64)> {
    let lo = geom.mesh.patch("seam_lo").unwrap().faces();
    let list = geom.periodic_pairs().unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(list.len(), lo.len(), "every seam face has a partner");
    list.iter()
        .map(|p| (p.f, p.g, if lo.contains(&p.f) { sector } else { -sector }))
        .collect()
}

fn shortest_edge(m: &Mesh) -> f64 {
    let p = m.points();
    let mut least = f64::INFINITY;
    for f in 0..m.n_faces() {
        let ids = m.face_points(f);
        for (i, &a) in ids.iter().enumerate() {
            least = least.min(norm(sub(p[a], p[ids[(i + 1) % ids.len()]])));
        }
    }
    least
}

/// The largest angle [deg] between a seam face's normal and the line of centres across the pair.
fn angle_across(geom: &FvGeometry, sector: f64) -> f64 {
    let m = &geom.mesh;
    let mut worst = 0.0_f64;
    for (f, g, angle) in pairs(geom, sector) {
        let there = turn(m.cell_centres()[m.owner()[g]], -angle);
        let d = sub(there, m.cell_centres()[m.owner()[f]]);
        let s = m.face_area_vectors()[f];
        worst = worst.max((dot(d, s) / (norm(d) * norm(s))).clamp(-1.0, 1.0).acos().to_degrees());
    }
    worst
}

/// Distance of the owners' centres from the faces of a wall patch, smallest and largest.
fn wall_distance(m: &Mesh, patch: &str) -> (f64, f64) {
    m.patch(patch)
        .unwrap()
        .faces()
        .fold((f64::INFINITY, 0.0), |(lo, hi), f| {
            let s = m.face_area_vectors()[f];
            let y = (dot(sub(m.face_centres()[f], m.cell_centres()[m.owner()[f]]), s) / norm(s)).abs();
            (lo.min(y), hi.max(y))
        })
}

fn report(tag: &str, m: &Mesh) {
    let r = check_mesh(m);
    let q = compute_metrics(m);
    println!(
        "{tag}: {} cells, non-orthogonality {:.3} (mean {:.2}, {} faces above 60), skewness {:.4}, aspect ratio {:.1}, volume ratio {:.2}, smallest volume {:.3e}, shortest edge {:.3e}",
        r.n_cells,
        r.max_non_orthogonality,
        r.mean_non_orthogonality,
        q.non_orthogonality.iter().filter(|a| **a > 60.0).count(),
        r.max_skewness,
        r.max_aspect_ratio,
        r.max_volume_ratio,
        r.min_volume,
        shortest_edge(m)
    );
    for patch in ["blade", "hub", "shroud"] {
        let (lo, hi) = wall_distance(m, patch);
        println!("{tag}: first centre {lo:.3e} to {hi:.3e} m from {patch}");
    }
}

#[test]
fn q_both_computer_fans_come_inside_the_limits() {
    let mut missed = Vec::new();
    for (name, fan, _, model) in both() {
        let m = build_mesh(&case_of(fan_keys(&fan))).unwrap_or_else(|e| panic!("{e:?}"));
        report(&format!("Q {name} (model {model} cells)"), &m);
        let r = check_mesh(&m);
        let across = angle_across(&FvGeometry::new(Arc::new(m)).unwrap(), fan.sector_angle());
        println!("Q {name}: across the seam {across:.3} degrees, errors {:?}", r.errors);
        for (row, value, limit) in [
            ("Q1", r.max_non_orthogonality, 70.0),
            ("Q2", r.max_skewness, 4.0),
            ("Q3", across, 70.0),
            ("Q4", r.max_aspect_ratio, 1000.0),
            ("Q4 errors", r.errors.len() as f64, 0.0),
        ] {
            if value.is_nan() || value > limit {
                missed.push(format!("{row} {name}: {value} above {limit}"));
            }
        }
    }
    assert!(missed.is_empty(), "{missed:?}");
}

/// The chord stations of the blade nodes, as fractions of the chord.
fn chord_station(i: usize, n: usize) -> f64 {
    let u = i as f64 / n as f64;
    0.85 * 0.5 * (1.0 - (std::f64::consts::PI * u).cos()) + 0.15 * u
}

#[test]
fn b_no_walk_from_blade_to_blade_beats_the_bound() {
    let n_chord = 40;
    let mut missed = Vec::new();
    for (name, fan, offset, _) in both() {
        let g = library(&case_of(fan_keys(&fan)));
        let (us, up) = g.seam_nodes_from_nose;
        let rows = 14;
        let (mut nearest, mut formula, mut walks) = (f64::INFINITY, 0.0_f64, 0);
        for k in [0, 15, 30] {
            let r = g.radii[k];
            let st = fan.station_at(r);
            let pitch = r * fan.sector_angle();
            let (sg, cg) = st.stagger.sin_cos();
            // across the channel towards the suction side's neighbour, and against the chord
            let (n, t) = ([-sg, -cg], [cg, -sg]);
            let at = |i: usize, j: usize, back: f64| -> [f64; 2] {
                let p = g.c_point(i, j, k);
                [p[2], r * p[1].atan2(p[0]) - back]
            };
            let minus = |a: [f64; 2], b: [f64; 2]| [a[0] - b[0], a[1] - b[1]];
            let angle = |a: [f64; 2], b: [f64; 2]| {
                let (l, c) = (a[0].hypot(a[1]) * b[0].hypot(b[1]), a[0] * b[0] + a[1] * b[1]);
                (c / l).clamp(-1.0, 1.0).acos().to_degrees()
            };
            for x in 0..g.h - us {
                // the column between suction nodes us + x and us + x + 1, and its partner on the next blade
                let (i, q) = (g.h - us - x - 1, g.h + up + x);
                let (mut centres, mut lines) = (Vec::new(), Vec::new());
                let mut cell = |i: usize, j: usize, back: f64| {
                    let c = [
                        at(i, j, back),
                        at(i + 1, j, back),
                        at(i + 1, j + 1, back),
                        at(i, j + 1, back),
                    ];
                    centres.push([0, 1].map(|d| c.iter().map(|p| p[d]).sum::<f64>() / 4.0));
                };
                (0..rows).for_each(|j| cell(i, j, 0.0));
                (0..rows).rev().for_each(|j| cell(q, j, pitch));
                (1..=rows).for_each(|j| lines.push(minus(at(i + 1, j, 0.0), at(i, j, 0.0))));
                (1..rows)
                    .rev()
                    .for_each(|j| lines.push(minus(at(q + 1, j, pitch), at(q, j, pitch))));
                let (mut worst, mut fan_out) = (0.0_f64, 0.0_f64);
                for (c, l) in centres.windows(2).zip(&lines) {
                    let step = minus(c[1], c[0]);
                    let mut normal = [l[1], -l[0]];
                    if normal[0] * n[0] + normal[1] * n[1] < 0.0 {
                        normal = [-normal[0], -normal[1]];
                    }
                    worst = worst.max(angle(step, normal));
                    fan_out = fan_out.max(angle(normal, n));
                }
                let d = minus(centres[2 * rows - 1], centres[0]);
                let beta = angle(d, n);
                nearest = nearest.min(worst - (beta - fan_out));
                walks += 1;
                // the formula, where both ends are on the blade
                let mid = |u: usize| 0.5 * (chord_station(u, n_chord) + chord_station(u + 1, n_chord)) * st.chord;
                let mut expected = f64::NAN;
                if us + x < n_chord {
                    expected = walk_angle(pitch, st.stagger, mid(us + x) - mid(up + x));
                    formula = formula.max((beta - expected).abs());
                }
                if x == 0 {
                    println!(
                        "B {name} layer {k}: walk at {beta:.2} degrees ({:+.2} mm along the chord), formula {expected:.2}, lines turned by {fan_out:.2}, worst step {worst:.2}",
                        1e3 * (d[0] * t[0] + d[1] * t[1])
                    );
                }
            }
        }
        println!("B {name}: {walks} walks, worst step above the bound by at least {nearest:.3} degrees, formula off by at most {formula:.3}");
        // B3: the lean over the span, without the offset and with it
        let without = (g.radii[..=30].iter())
            .map(|&r| walk_angle(r * fan.sector_angle(), fan.station_at(r).stagger, 0.0))
            .fold(0.0, f64::max);
        let with = g.lean.1.max(-g.lean.0);
        println!(
            "B3 {name}: offset {} nodes, lean without it {without:.2}, with it {:.2} to {:.2} degrees",
            g.offset(),
            g.lean.0,
            g.lean.1
        );
        let floor = if name == "default" { 61.0 } else { 77.0 };
        for (row, ok) in [
            ("B1", walks > 0 && nearest >= -1e-9),
            ("B2", formula <= 4.0),
            ("B3 offset", g.offset() == offset),
            ("B3 without", without > floor),
            ("B3 with", with < 50.0),
        ] {
            if !ok {
                missed.push(format!("{row} {name}"));
            }
        }
    }
    assert!(missed.is_empty(), "{missed:?}");
}

/// P1: the seam nodes, and the solver's pairing of the faces.
#[test]
fn p1_every_seam_node_and_face_has_its_rotation_image() {
    for (name, fan, _, _) in both() {
        let g = library(&case_of(fan_keys(&fan)));
        let sector = fan.sector_angle();
        let mut nodes = 0.0_f64;
        for k in 0..g.radii.len() {
            for &(lo, hi) in &g.seam_pairs {
                let (a, b) = (g.grid[k * g.stride + lo], g.grid[k * g.stride + hi]);
                nodes = nodes.max(norm(sub(turn(a, sector), b)));
            }
        }
        let geom = FvGeometry::new(Arc::new(g.mesh.clone())).unwrap();
        let (mut faces, mut n) = (0.0_f64, 0);
        for (f, h, angle) in pairs(&geom, sector) {
            let c = geom.mesh.face_centres();
            faces = faces.max(norm(sub(turn(c[f], angle), c[h])));
            n += 1;
        }
        println!("P1 {name}: {n} pairs, nodes {nodes:.2e} m, face centres {faces:.2e} m");
        assert!(nodes <= 1e-12 && faces <= 1e-12, "P1 {name}");
    }
}

/// The empty passage of the test blade: the default fan with 30, 35 and 40 degrees of stagger, on small counts.
fn test_passage() -> (AxialFan, CGridSpec) {
    let mut fan = ComputerFan::default().axial_fan(0, 0.03, 0.04);
    for (s, deg) in fan.stations.iter_mut().zip([30.0_f64, 35.0, 40.0]) {
        s.stagger = deg.to_radians();
    }
    let spec = CGridSpec {
        n_up: 8,
        n_chord: 24,
        n_down: 12,
        n_side: 10,
        n_nose: 4,
        n_core: 2,
        n_span: 14,
        n_gap: 7,
        n_bl: 2,
        growth: 1.2,
        first_cell: FirstCell::Height(2e-4),
        front_gap: 0.3,
        include_blade: false,
    };
    (fan, spec)
}

/// The offsets of rows S: a matching seam and nine nodes.
const OFFSETS: [usize; 2] = [0, 9];

/// A flow case on the test passage with `offset` nodes, through a native mesh file.
fn flow(offset: usize, tail: &str) -> Simulation {
    let (fan, spec) = test_passage();
    let g = build_with_offset(&fan, &spec, offset).unwrap_or_else(|e| panic!("{e:?}"));
    flow_on(g.mesh, &format!("offset {offset}"), tail)
}

/// A flow case on `mesh`, through a native mesh file.
fn flow_on(mesh: Mesh, name: &str, tail: &str) -> Simulation {
    let r = check_mesh(&mesh);
    println!(
        "S {name}: {} cells, non-orthogonality {:.2}, skewness {:.3}",
        r.n_cells, r.max_non_orthogonality, r.max_skewness
    );
    let file = std::env::temp_dir().join(format!(
        "rcfd_f1300_{}_{}_{}.rcfdmesh",
        std::process::id(),
        name.replace(' ', "_"),
        tail.len()
    ));
    write_native(&file, mesh);
    let path = file.to_string_lossy().replace('\\', "/");
    let text = format!("[mesh]\nsource = \"file\"\nfile = \"{path}\"\n[physics]\nnu = 1e-3\nrho = 1.0\n{tail}");
    let case = Case::parse_toml(&text).unwrap_or_else(|e| panic!("{e:?}"));
    let sim = Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}"));
    std::fs::remove_file(&file).unwrap();
    sim
}

fn write_native(file: &std::path::Path, mesh: Mesh) {
    let native = rcfd_io::native_mesh::NativeMesh {
        mesh: Some(mesh),
        ..Default::default()
    };
    rcfd_io::native_mesh::write_file(file, &native).unwrap();
}

fn solver(iterations: usize) -> String {
    format!("[solver]\nalgorithm = \"simplec\"\nconvection = \"upwind\"\nmax_iterations = {iterations}\ntolerance_u = 1e-11\ntolerance_p = 1e-11\n")
}

/// Largest and root-mean-square distance of the velocity from `exact` at the cell centres.
fn error(sim: &Simulation, exact: impl Fn(V3) -> V3) -> (f64, f64) {
    let [x, y, z] = ["ux", "uy", "uz"].map(|n| sim.field(n).unwrap());
    let centres = sim.geom.mesh.cell_centres();
    let (mut most, mut sum) = (0.0_f64, 0.0);
    for (c, &at) in centres.iter().enumerate() {
        let e = norm(sub([x[c], y[c], z[c]], exact(at)));
        most = most.max(e);
        sum += e * e;
    }
    (most, (sum / centres.len() as f64).sqrt())
}

#[test]
fn s1_a_uniform_flow_crosses_the_offset_seam() {
    let fixed = "velocity = \"fixed\"\nvelocity_value = [0.0, 0.0, 1.0]\n";
    let mut tail = String::from("[initial]\nvelocity = [0.0, 0.0, 1.0]\n");
    for p in ["inlet", "hub", "shroud"] {
        tail += &format!("[boundaries.{p}]\n{fixed}");
    }
    tail += "[boundaries.outlet]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n";
    tail += &solver(400);
    let errors = OFFSETS.map(|offset| {
        let mut sim = flow(offset, &tail);
        let n = sim.run(400);
        assert!(sim.failure().is_none(), "{:?}", sim.failure());
        let e = error(&sim, |_| [0.0, 0.0, 1.0]);
        println!(
            "S1 offset {offset}: {n} iterations, error {:.2e} at most, {:.2e} rms",
            e.0, e.1
        );
        e.0
    });
    assert!(errors.iter().all(|e| *e <= 1e-8), "S1 {errors:?}");
}

/// The swirl of S2: every boundary moves with it.
fn swirl() -> String {
    let mut tail = String::new();
    for p in ["inlet", "outlet", "hub", "shroud"] {
        tail += &format!("[boundaries.{p}]\nvelocity = \"fixed\"\nvelocity_expression_x = \"-20.0 [1/s] * y\"\nvelocity_expression_y = \"20.0 [1/s] * x\"\nvelocity_expression_z = \"0.0 [m/s]\"\n");
    }
    tail + &solver(1500)
}

/// Without a limit (ADR 1368 amendment 2): the swirl of S2 on the same blade with the older matching construction `smoothed`.
#[test]
#[ignore = "information without a limit (ADR 1368 amendment 2)"]
fn a2_the_swirl_on_the_older_matching_construction_is_reported() {
    let (fan, mut spec) = test_passage();
    spec.n_nose = 6;
    let opts = CGridOptions {
        radial_remap: true,
        smoothing: true,
        ..CGridOptions::default()
    };
    match build_cgrid_mesh_with(&fan, &spec, &opts) {
        Err(e) => println!("A2 smoothed: refused, {e:?}"),
        Ok(g) => {
            let mut sim = flow_on(g.mesh, "smoothed", &swirl());
            let n = sim.run(1500);
            let e = error(&sim, |x| [-20.0 * x[1], 20.0 * x[0], 0.0]);
            println!(
                "A2 smoothed: {n} iterations, failure {:?}, error {:.4e} at most, {:.4e} rms (m/s)",
                sim.failure(),
                e.0,
                e.1
            );
        }
    }
}

/// S2 and P2 on the same runs.
#[test]
fn s2_a_solid_body_swirl_is_as_exact_and_its_fluxes_cancel_over_the_pairs() {
    let tail = swirl();
    let sector = test_passage().0.sector_angle();
    let mut fluxes = Vec::new();
    let errors = OFFSETS.map(|offset| {
        let mut sim = flow(offset, &tail);
        let n = sim.run(1500);
        assert!(sim.failure().is_none(), "{:?}", sim.failure());
        let e = error(&sim, |x| [-20.0 * x[1], 20.0 * x[0], 0.0]);
        // rho = 1: mass flux and rho phi u + p S of every seam face
        let geom = &sim.geom;
        let (phi, first) = (sim.flux(), geom.mesh.n_internal_faces());
        let (u, p) = (sim.velocity().boundary_values(geom), sim.pressure().boundary_values(geom));
        let momentum = |f: usize| -> V3 {
            let s = geom.mesh.face_area_vectors()[f];
            [0, 1, 2].map(|d| phi[f] * u[f - first][d] + p[f - first] * s[d])
        };
        let (mut mass, mut all_mass, mut force, mut all_force) = (0.0_f64, 0.0, 0.0_f64, 0.0);
        for (f, g, angle) in pairs(geom, sector) {
            let (a, b) = (turn(momentum(f), angle), momentum(g));
            mass = mass.max((phi[f] + phi[g]).abs());
            force = force.max(norm([a[0] + b[0], a[1] + b[1], a[2] + b[2]]));
            all_mass += phi[f].abs() + phi[g].abs();
            all_force += norm(a) + norm(b);
        }
        println!(
            "S2 offset {offset}: {n} iterations, error {:.4e} at most, {:.4e} rms (m/s); P2 worst pair: mass {:.2e}, momentum {:.2e} of the seam's",
            e.0,
            e.1,
            mass / all_mass,
            force / all_force
        );
        assert!(all_mass > 0.0 && all_force > 0.0, "something crosses the seam");
        fluxes.push((mass / all_mass).max(force / all_force));
        e
    });
    let [a, b] = errors;
    println!("S2 ratios {:.3} and {:.3}", b.0 / a.0, b.1 / a.1);
    assert!(fluxes[1] <= 1e-12, "P2 {fluxes:?}");
    assert!(b.0 <= 1.1 * a.0 && b.1 <= 1.1 * a.1, "S2 {errors:?}");
}

#[test]
fn w_the_wall_cells_and_the_volume_are_kept() {
    let mut missed = Vec::new();
    for (name, fan, _, _) in both() {
        let g = library(&case_of(fan_keys(&fan)));
        let (mut worst, mut n) = (0.0_f64, 0);
        for k in 0..=30 {
            let r = g.radii[k];
            let plane = |i: usize, j: usize| {
                let p = g.c_point(i, j, k);
                [p[2], r * p[1].atan2(p[0])]
            };
            for i in g.n_wake..=2 * g.h - g.n_wake {
                for q in 0..4 {
                    let (a, b) = (plane(i, q), plane(i, q + 1));
                    let wanted = 5e-5 * 1.2_f64.powi(q as i32);
                    worst = worst.max(((a[0] - b[0]).hypot(a[1] - b[1]) / wanted - 1.0).abs());
                    n += 1;
                }
            }
        }
        let ring = 0.5 * fan.sector_angle() * (fan.r_shroud().powi(2) - fan.r_hub.powi(2)) * fan.axial_extent;
        let passage = ring - fan.blade_surface(200, 60).unwrap().volume();
        let volume = check_mesh(&g.mesh).total_volume / passage - 1.0;
        println!("W1 {name}: {n} wall cells, height off by at most {worst:.2e}; W2 volume off by {volume:.2e}");
        for (row, ok) in [("W1", worst <= 1e-9), ("W2", volume.abs() <= 2e-3)] {
            if !ok {
                missed.push(format!("{row} {name}"));
            }
        }
    }
    assert!(missed.is_empty(), "{missed:?}");
}

#[test]
fn n2_what_cannot_be_built_is_refused_by_name() {
    let default = &both()[0].1;
    let with = |key: &str, value: Value| -> Vec<Diagnostic> {
        let mut keys = fan_keys(default);
        keys[key] = value;
        let d = build_mesh(&case_of(keys)).expect_err("N2 refused");
        println!("N2 {key}: {d:?}");
        d
    };
    for (key, value, at, said) in [
        (
            "station_stagger",
            json!([0.0, 40.0, 79.0]),
            "c_grid_construction",
            "cannot reach 70 deg",
        ),
        (
            "c_grid_grading",
            json!("wake_geometric"),
            "c_grid_grading",
            "offset_seam",
        ),
        ("n_down", json!(1), "n_down", "at least 2"),
    ] {
        let d = with(key, value);
        assert!(
            d.iter()
                .any(|d| d.path == format!("mesh.fan.{at}") && d.message.contains(said)),
            "N2 {key}: {d:?}"
        );
    }
}

#[test]
fn f_the_routes_agree_and_the_estimate_counts() {
    for (name, fan, _, _) in both() {
        let c = case_of(fan_keys(&fan));
        let built = build_mesh(&c).unwrap_or_else(|e| panic!("{e:?}"));
        let hash = built.content_hash();
        assert_eq!(hash, library(&c).mesh.content_hash(), "F1 {name} library");
        let file = std::env::temp_dir().join(format!("rcfd_f1300_{}_{name}.rcfdmesh", std::process::id()));
        let (n, estimate) = (built.n_cells() as u64, cell_estimate(&c));
        write_native(&file, built);
        let back = rcfd_io::native_mesh::read_file(&file).unwrap().mesh.unwrap();
        std::fs::remove_file(&file).unwrap();
        println!("F {name}: mesh hash {hash:?}, {n} cells, estimate {estimate:?}");
        assert_eq!(hash, back.content_hash(), "F1 {name} file");
        assert_eq!(estimate, Some(n), "F2 {name}");
    }
}

/// Without a limit: the coarse counts of ADR 0118, on which the model has 85 to 87 degrees.
#[test]
#[ignore = "information without a limit (ADR 1368)"]
fn a_the_coarse_counts_are_reported() {
    for (name, fan, _, _) in both() {
        let mut keys = fan_keys(&fan);
        for (k, n) in [
            ("n_up", 8),
            ("n_chord", 24),
            ("n_down", 8),
            ("n_side", 10),
            ("n_nose", 2),
            ("n_span", 10),
            ("n_gap", 7),
            ("n_bl", 2),
        ] {
            keys[k] = json!(n);
        }
        match build_mesh(&case_of(keys)) {
            Ok(m) => report(&format!("A {name}"), &m),
            Err(e) => println!("A {name}: refused, {e:?}"),
        }
    }
}

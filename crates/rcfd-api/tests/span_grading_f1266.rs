// ADR 1365: the record of this file, the primary ADR of its tests.
//! F-1266 (ADR 1365): `mesh.fan.span_grading = "capped"` brings the axial fan passage with every other key of `mesh.fan` at its
//! default inside the limits of the rules SV101 (70 degrees) and SV102 (skewness 4), with the cell count, the wall layers and the
//! smallest cell of the default. Rows Q, W, C, N1, N2 and S1 of the registration; N3 is in `rcfd-workspace`.

use rcfd_api::case::{Case, Diagnostic};
use rcfd_api::sim::{build_mesh, Simulation};
use rcfd_mesh::fan_design::ComputerFan;
use rcfd_mesh::fan_mesh::{build_sector_mesh_with, FirstCell, SectorOptions, SectorSpec};
use rcfd_mesh::quality::{check_mesh, compute_metrics};
use rcfd_mesh::Mesh;
use serde_json::{json, Value};

/// The generator with the keys `fan` of `mesh.fan` and nothing else.
fn try_case(fan: Value) -> Result<Case, Vec<Diagnostic>> {
    Case::from_json(&json!({"mesh": {"source": "generator", "generator": "axial_fan_sector", "fan": fan}}))
}

fn case(fan: Value) -> Case {
    try_case(fan).unwrap_or_else(|e| panic!("{e:?}"))
}

fn mesh(fan: Value) -> Mesh {
    build_mesh(&case(fan)).unwrap_or_else(|e| panic!("{e:?}"))
}

/// The radii of the node layers, read on the inlet plane z = 0.
fn radii(m: &Mesh) -> Vec<f64> {
    let mut r: Vec<f64> = m
        .points()
        .iter()
        .filter(|p| p[2] == 0.0)
        .map(|p| p[0].hypot(p[1]))
        .collect();
    r.sort_by(f64::total_cmp);
    r.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
    r
}

fn shortest_edge(m: &Mesh) -> f64 {
    let p = m.points();
    let mut least = f64::INFINITY;
    for f in 0..m.n_faces() {
        let ids = m.face_points(f);
        for (i, &a) in ids.iter().enumerate() {
            let (a, b) = (p[a], p[ids[(i + 1) % ids.len()]]);
            least = least.min(((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt());
        }
    }
    least
}

#[test]
fn q_capped_span_brings_the_default_passage_inside_the_limits() {
    let (a, b) = (
        check_mesh(&mesh(json!({}))),
        check_mesh(&mesh(json!({"span_grading": "capped"}))),
    );
    for (tag, r) in [("default", &a), ("capped", &b)] {
        println!(
            "Q {tag}: {} cells, skewness {:.4}, non-orthogonality {:.3} (mean {:.3}), aspect ratio {:.2}, volume ratio {:.3}, warnings {:?}",
            r.n_cells, r.max_skewness, r.max_non_orthogonality, r.mean_non_orthogonality, r.max_aspect_ratio, r.max_volume_ratio, r.warnings
        );
    }
    assert!(b.max_skewness <= 4.0, "Q1 skewness {}", b.max_skewness);
    assert!(b.max_non_orthogonality <= 70.0, "Q2 angle {}", b.max_non_orthogonality);
    assert!(b.max_aspect_ratio <= a.max_aspect_ratio, "Q3 aspect ratio");
    assert!(
        b.max_volume_ratio <= a.max_volume_ratio * (1.0 + 1e-9),
        "Q3 volume ratio"
    );
    assert!(b.warnings.is_empty() && b.errors.is_empty(), "Q3 {:?}", b.warnings);
    assert_eq!((a.n_cells, b.n_cells), (138_192, 138_192), "Q4");
}

#[test]
fn w_capped_span_keeps_the_smallest_cell_and_the_wall_layers() {
    let (a, b) = (mesh(json!({})), mesh(json!({"span_grading": "capped"})));
    let (qa, qb) = (check_mesh(&a), check_mesh(&b));
    let (ea, eb) = (shortest_edge(&a), shortest_edge(&b));
    println!(
        "W1 smallest volume {:.6e} and {:.6e}, shortest edge {ea:.6e} and {eb:.6e}",
        qa.min_volume, qb.min_volume
    );
    assert!(qb.min_volume >= (1.0 - 1e-9) * qa.min_volume, "W1 volume");
    assert!(eb >= (1.0 - 1e-9) * ea, "W1 edge");
    // the defaults: 30 span cells, 18 gap cells, 5 wall cells
    let (n_span, n_gap, nb) = (30, 18, 5);
    let (ra, rb) = (radii(&a), radii(&b));
    assert_eq!((ra.len(), rb.len()), (n_span + n_gap + 1, n_span + n_gap + 1));
    let worst = (0..=nb)
        .chain(n_span - nb..=n_span + n_gap)
        .map(|k| (ra[k] - rb[k]).abs())
        .fold(0.0, f64::max);
    println!(
        "W2 largest change of a wall-layer or gap radius {worst:.2e} m; first cell {:.4e} m",
        rb[1] - rb[0]
    );
    assert!(worst <= 1e-12, "W2 {worst:e}");
    let ratio = |r: &[f64]| -> f64 {
        let h: Vec<f64> = r[..=n_span].windows(2).map(|w| w[1] - w[0]).collect();
        h.windows(2).map(|w| (w[1] / w[0]).max(w[0] / w[1])).fold(0.0, f64::max)
    };
    println!(
        "W3 largest ratio of neighbouring span cells {:.4} and {:.4}",
        ratio(&ra),
        ratio(&rb)
    );
    assert!(ratio(&rb) <= 2.5, "W3");
    let dv = (qb.total_volume / qa.total_volume - 1.0).abs();
    println!("W4 change of the total volume {dv:.2e}");
    assert!(dv <= 1e-3, "W4 {dv}");
}

/// Controls: the measures see the fault of the default passage where the diagnosis puts it, and a blade whose section does not
/// change along the span does not have it on the same long span cells.
#[test]
fn c_the_fault_is_the_trailing_band_at_mid_span_and_needs_a_varying_section() {
    let m = mesh(json!({}));
    let q = compute_metrics(&m);
    let (f, skew) = q
        .skewness
        .iter()
        .copied()
        .enumerate()
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .unwrap();
    let angle = q.non_orthogonality.iter().copied().fold(0.0, f64::max);
    let c = m.face_centres()[f];
    let r = c[0].hypot(c[1]);
    // the trailing plane of the span layer that holds the face: the largest z of the blade patch at that radius
    let blade = m.patch("blade").unwrap();
    let zb = (blade.start..blade.start + blade.size)
        .map(|b| m.face_centres()[b])
        .filter(|p| (p[0].hypot(p[1]) - r).abs() < 2e-3)
        .map(|p| p[2])
        .fold(f64::NEG_INFINITY, f64::max);
    println!(
        "C1 skewness {skew:.4} at r {r:.4}, z {:.6}, trailing plane {zb:.6}; angle {angle:.3}",
        c[2]
    );
    assert!(skew > 7.0 && angle > 73.0, "C1");
    assert!(c[2] > zb && c[2] - zb < 1e-3 && (0.15..=0.25).contains(&r), "C1 place");
    let even = json!({
        "hub_chord": 0.085, "tip_chord": 0.085, "hub_stagger": 27.5, "tip_stagger": 27.5, "hub_thickness": 0.08,
        "tip_thickness": 0.08, "hub_sweep": 0.005, "tip_sweep": 0.005, "hub_lean": 0.0025, "tip_lean": 0.0025
    });
    let s = check_mesh(&mesh(even)).max_skewness;
    println!("C2 equal sections at hub and tip: skewness {s:.4}");
    assert!(s <= 4.0, "C2 {s}");
}

#[test]
fn n1_the_default_keeps_mesh_hash_and_text() {
    let of = |fan: Value| {
        let c = case(fan);
        (
            build_mesh(&c).unwrap().content_hash(),
            c.tree.content_hash(),
            c.to_toml() + &c.to_json_string(),
        )
    };
    let (absent, named, capped) = (
        of(json!({})),
        of(json!({"span_grading": "geometric"})),
        of(json!({"span_grading": "capped"})),
    );
    assert!(absent == named, "N1 the default named");
    assert!(!absent.2.contains("span_grading") && capped.2.contains("span_grading"));
    assert!(
        capped.0 != absent.0 && capped.1 != absent.1 && capped.2 != absent.2,
        "N1 capped"
    );
}

#[test]
fn n2_capped_with_the_c_grid_and_an_unknown_value_are_refused_at_the_key() {
    let c = case(json!({"span_grading": "capped", "topology": "c_grid"}));
    let d = build_mesh(&c).err().expect("N2 refused");
    println!("N2 {d:?}");
    assert_eq!(d[0].path, "mesh.fan.span_grading");
    let d = try_case(json!({"span_grading": "uniform"}))
        .err()
        .expect("N2 unknown value");
    println!("N2 {d:?}");
    assert_eq!(d[0].path, "mesh.fan.span_grading");
}

#[test]
fn s1_the_shipped_passage_with_capped_span_converges_and_conserves_mass() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../cases/axial_fan_sector/axial_fan_sector.toml"
    );
    let shipped = std::fs::read_to_string(path).unwrap();
    let mut text = shipped.replace("[mesh.fan]", "[mesh.fan]\nspan_grading = \"capped\"");
    assert_ne!(text, shipped);
    for p in ["hub", "shroud", "blade", "seam_lo", "seam_hi"] {
        text += &format!("\n[reports.m_{p}]\ntype = \"mass_flow\"\npatch = \"{p}\"\n");
    }
    let c = Case::parse_toml(&text).unwrap_or_else(|e| panic!("{e:?}"));
    let mut sim = Simulation::new(&c).unwrap_or_else(|e| panic!("{e:?}"));
    let n = sim.run(6000);
    let m = |k: &str| sim.monitors.last(k).unwrap();
    let names = [
        "m_in",
        "m_out",
        "m_hub",
        "m_shroud",
        "m_blade",
        "m_seam_lo",
        "m_seam_hi",
    ];
    let all = names.iter().map(|k| m(k)).sum::<f64>().abs() / m("m_in").abs();
    println!(
        "S1 {n} iterations, converged {}, mass over all patches {all:.2e} of the inflow",
        sim.is_converged()
    );
    assert!(sim.failure().is_none() && sim.is_converged(), "S1 converged");
    assert!(all <= 1e-8, "S1 mass {all:e}");
}

/// Amendment 1, information without a limit: the flow of the shipped case on the default passage and on the capped one, 300
/// iterations each: torque on the blade, pressure rise and residuals side by side. Heavy (two runs on 138192 cells).
#[test]
#[ignore = "information without a limit, two runs on 138192 cells (ADR 1365 amendment 1)"]
fn f1_the_flow_on_the_default_and_the_capped_passage_is_reported() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../cases/axial_fan_sector/axial_fan_sector.toml"
    );
    let shipped = std::fs::read_to_string(path).unwrap();
    // the shipped case without its mesh.fan keys: every one at its default
    let (head, rest) = shipped.split_once("[mesh.fan]").unwrap();
    let (_, flow) = rest.split_once("[physics]").unwrap();
    for grading in ["geometric", "capped"] {
        let text = format!(
            "{head}[mesh.fan]\nspan_grading = \"{grading}\"\n[physics]{flow}\n[reports.torque]\ntype = \"moment\"\npatch = \"blade\"\ndirection = [0.0, 0.0, 1.0]\n[reports.p_in]\ntype = \"area_average\"\npatch = \"inlet\"\n[reports.p_out]\ntype = \"area_average\"\npatch = \"outlet\"\n"
        );
        let c = Case::parse_toml(&text).unwrap_or_else(|e| panic!("{e:?}"));
        let mut sim = Simulation::new(&c).unwrap_or_else(|e| panic!("{e:?}"));
        println!("F1 {grading}: {} cells", sim.geom.mesh.n_cells());
        for _ in 0..6 {
            sim.run(50);
            assert!(sim.failure().is_none(), "{:?}", sim.failure());
            let l = sim.last().unwrap();
            let m = |k: &str| sim.monitors.last(k).unwrap();
            println!(
                "F1 {grading} {:4}: torque {:.6e} N m, pressure rise {:.6e} Pa, residuals u {:.2e} p {:.2e} continuity {:.2e}",
                l.index,
                m("torque"),
                m("p_out") - m("p_in"),
                l.res_u,
                l.res_p,
                l.continuity
            );
        }
    }
}

/// Reported without a limit: the two 120 mm fans at the h_slit specs of ADR 0118, whose stagger sets the angle.
#[test]
fn r_the_computer_fans_are_reported() {
    let spec = SectorSpec {
        n_up: 8,
        n_chord: 16,
        n_down: 8,
        n_side: 10,
        n_mid: 2,
        n_span: 10,
        n_gap: 7,
        n_bl: 2,
        growth: 1.2,
        first_cell: FirstCell::Height(5e-5),
        trunc_le: 0.02,
        trunc_te: 0.01,
        include_blade: true,
    };
    for (tag, fan) in [
        ("default", ComputerFan::default()),
        ("rom_reference", ComputerFan::rom_reference()),
    ] {
        for span_capped in [false, true] {
            let s =
                build_sector_mesh_with(&fan.axial_fan(0, 0.03, 0.04), &spec, &SectorOptions { span_capped }).unwrap();
            let q = s.quality();
            println!(
                "R {tag}, capped {span_capped}: {} cells, skewness {:.3}, non-orthogonality {:.2}, volume ratio {:.1}",
                s.mesh.n_cells(),
                q.max_skewness,
                q.max_non_orthogonality,
                q.max_volume_ratio
            );
        }
    }
}

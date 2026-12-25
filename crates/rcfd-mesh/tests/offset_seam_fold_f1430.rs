// ADR 1549: the record of this file, the primary ADR of its tests.
//! F-1430 (ADR 1549): meshes of `offset_seam_settled` that were refused with folded layers although their counts allow a valid
//! mesh. The limits are those registered there. No validation, and no flow was run on these meshes.

use rcfd_mesh::fan::AxialFan;
use rcfd_mesh::fan_cgrid::CGridSpec;
use rcfd_mesh::fan_design::ComputerFan;
use rcfd_mesh::fan_mesh::FirstCell;
use rcfd_mesh::fan_offset::*;
use rcfd_mesh::quality::check_mesh;
use std::path::PathBuf;
use std::time::Instant;

/// `n_up, n_chord, n_down, n_side, n_nose, n_core, n_span, n_gap, n_bl`, the first cell [m] and the growth.
fn spec(name: &str) -> CGridSpec {
    let fine = |side, nose| ([20, 42, 28, side, nose, 3, 42, 17, 6], 3.54e-5, 1.1376);
    let middle = |side| ([14, 30, 20, side, 4, 2, 30, 12, 4], 5e-5, 1.2);
    let (n, first, growth): ([usize; 9], f64, f64) = match name {
        // refused before
        "A56" => fine(56, 6),
        "A57" => fine(57, 6),
        "A58" => fine(58, 6),
        "A59" => fine(59, 6),
        "B7" => fine(57, 7),
        "B5" => fine(57, 5),
        "F2" => fine(79, 6),
        "X" => ([20, 42, 28, 56, 6, 2, 30, 12, 4], 5e-5, 1.2),
        // built before
        "S1" => ([10, 21, 14, 10, 3, 1, 21, 8, 3], 7.07e-5, 1.2),
        "M" => ([14, 40, 20, 14, 4, 2, 30, 12, 4], 5e-5, 1.2),
        "R1" => ([11, 30, 16, 11, 3, 2, 23, 9, 3], 6.67e-5, 1.2752),
        "A40" => fine(40, 6),
        "R" => middle(14),
        "Y56" => middle(56),
        "F0" => ([10, 21, 14, 40, 3, 1, 21, 8, 3], 7.07e-5, 1.2942),
        "Z" => ([14, 30, 20, 56, 4, 2, 42, 17, 4], 5e-5, 1.2),
        _ => panic!("{name}"),
    };
    CGridSpec {
        n_up: n[0],
        n_chord: n[1],
        n_down: n[2],
        n_side: n[3],
        n_nose: n[4],
        n_core: n[5],
        n_span: n[6],
        n_gap: n[7],
        n_bl: n[8],
        growth,
        first_cell: FirstCell::Height(first),
        front_gap: 0.3,
        include_blade: true,
    }
}

fn fan() -> AxialFan {
    ComputerFan::default().axial_fan(0, 0.03, 0.04)
}

fn names() -> Vec<String> {
    let list = std::env::var("F1430_MESHES").expect("F1430_MESHES, a list with commas");
    list.split(',').map(str::to_string).collect()
}

/// Builds a mesh and says what misses.
fn quality(name: &str, missed: &mut Vec<String>) {
    let (fan, spec, t0) = (fan(), spec(name), Instant::now());
    let m = match build_settled_offset_seam_mesh(&fan, &spec) {
        Ok(m) => m.mesh,
        Err(e) => {
            println!("MESH {name}: refused after {:.0} s, {e:?}", t0.elapsed().as_secs_f64());
            missed.push(format!("{name}: refused"));
            return;
        }
    };
    let seconds = t0.elapsed().as_secs_f64();
    let q = check_mesh(&m);
    let (angle, skewness) = (q.max_non_orthogonality, q.max_skewness);
    println!(
        "MESH {name}: {} cells, {angle:.2} degrees, skewness {skewness:.3}, built in {seconds:.0} s",
        q.n_cells
    );
    if !(angle <= 70.0 && skewness <= 4.0) {
        missed.push(format!("{name}: {angle} degrees, skewness {skewness}"));
    }
    if offset_seam_cells_of(&fan, &spec, true) != Some(q.n_cells) {
        missed.push(format!("{name}: the estimate of the cells"));
    }
}

/// B1 to B4 and T1: the meshes of `F1430_MESHES`.
#[test]
#[ignore = "builds fine meshes, minutes each"]
fn b1_the_refused_meshes_are_built() {
    let mut missed = Vec::new();
    names().iter().for_each(|n| quality(n, &mut missed));
    assert!(missed.is_empty(), "{missed:#?}");
}

/// H1: a digest of the points of every mesh that was built before; run on both commits.
#[test]
#[ignore = "prints digests to compare two commits"]
fn h1_the_digests_of_the_built_meshes() {
    for (which, fan) in [
        ("default", fan()),
        ("rom", ComputerFan::rom_reference().axial_fan(0, 0.03, 0.04)),
    ] {
        let all = ["S1", "M", "R1", "A40", "R", "Y56", "F0", "Z"];
        for name in &all[..if which == "rom" { 3 } else { all.len() }] {
            let m = build_settled_offset_seam_mesh(&fan, &spec(name)).unwrap().mesh;
            // FNV-1a over the bits of the coordinates
            let hash = m.points().iter().flatten().fold(0xcbf2_9ce4_8422_2325_u64, |h, v| {
                v.to_bits()
                    .to_le_bytes()
                    .iter()
                    .fold(h, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x100_0000_01b3))
            });
            println!("H1 {which} {name}: {} cells, {hash:016x}", m.n_cells());
        }
    }
}

/// H2: the construction of ADR 1422 repeats recorded results, so also its refusals stay.
#[test]
#[ignore = "a fine mesh, some minutes"]
fn h2_the_refinable_construction_still_refuses() {
    let e = build_refinable_offset_seam_mesh(&fan(), &spec("A56")).unwrap_err();
    println!("H2: {e:?}");
    assert!(e[0]
        .message
        .contains("stay folded with these counts; change n_nose, n_side or n_chord"));
}

/// H3: a wall stack of 7 mm on the default fan leaves no valid layer, whatever the start, and the message is that of before.
#[test]
fn h3_a_layer_that_no_way_opens_is_refused() {
    let mut s = spec("S1");
    s.first_cell = FirstCell::Height(2e-3);
    let e = build_settled_offset_seam_mesh(&fan(), &s).unwrap_err();
    println!("H3: {e:?}");
    assert_eq!((e.len(), e[0].path.as_str()), (1, "c_grid_construction"));
    let text = &e[0].message;
    assert!(
        text.starts_with("offset_seam: the cells of the layer at r = "),
        "{text}"
    );
    assert!(
        text.ends_with(" m stay folded with these counts; change n_nose, n_side or n_chord"),
        "{text}"
    );
}

/// L1: the points of the meshes of `F1430_MESHES` go to the folder `F1430_POINTS`, or are compared with those that lie there.
#[test]
#[ignore = "writes or compares points, for two systems"]
fn l1_the_same_mesh_on_two_systems() {
    let folder = PathBuf::from(std::env::var("F1430_POINTS").expect("F1430_POINTS"));
    std::fs::create_dir_all(&folder).unwrap();
    for name in names() {
        let m = build_settled_offset_seam_mesh(&fan(), &spec(&name)).unwrap().mesh;
        let file = folder.join(format!("{name}.points"));
        let Ok(bytes) = std::fs::read(&file) else {
            let bytes: Vec<u8> = m.points().iter().flatten().flat_map(|v| v.to_le_bytes()).collect();
            std::fs::write(&file, bytes).unwrap();
            println!("L1 {name}: written on {}", std::env::consts::OS);
            continue;
        };
        let other: Vec<f64> = bytes
            .chunks_exact(8)
            .map(|b| f64::from_le_bytes(b.try_into().unwrap()))
            .collect();
        assert_eq!(other.len(), 3 * m.points().len(), "L1 {name}: points");
        let size = other.iter().fold(0.0_f64, |a, v| a.max(v.abs()));
        let far = (m.points().iter().zip(other.chunks_exact(3)))
            .map(|(a, b)| (0..3).map(|c| (a[c] - b[c]).powi(2)).sum::<f64>().sqrt())
            .fold(0.0_f64, f64::max);
        println!(
            "L1 {name}: {:.1e} of the size apart, compared on {}",
            far / size,
            std::env::consts::OS
        );
        assert!(far <= 1e-9 * size, "L1 {name}");
    }
}

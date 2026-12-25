// ADR 1466: the record of this file, the primary ADR of its tests.
//! F-1375 (ADR 1466): a mesh of `offset_seam_settled` does not depend on the last digits of its inputs, nor on the operating
//! system. The limits are those registered there. No validation: the fans here have not been measured.

use rcfd_mesh::fan::*;
use rcfd_mesh::fan_cgrid::CGridSpec;
use rcfd_mesh::fan_design::ComputerFan;
use rcfd_mesh::fan_mesh::FirstCell;
use rcfd_mesh::fan_offset::*;
use rcfd_mesh::mesh::Mesh;
use rcfd_mesh::quality::check_mesh;
use std::path::PathBuf;

/// `n_up, n_chord, n_down, n_side, n_nose, n_core, n_span, n_gap, n_bl`, the first cell [m] and the growth.
type Counts = ([usize; 9], f64, f64);

fn counts(name: &str) -> Counts {
    match name {
        "S1" => ([10, 21, 14, 10, 3, 1, 21, 8, 3], 7.07e-5, 1.2),
        "M" => ([14, 40, 20, 14, 4, 2, 30, 12, 4], 5e-5, 1.2),
        "R1" => ([11, 30, 16, 11, 3, 2, 23, 9, 3], 6.67e-5, 1.2752),
        "R3" => ([21, 60, 30, 21, 6, 3, 45, 18, 6], 3.33e-5, 1.1292),
        _ => panic!("{name}"),
    }
}

/// The known and the held-out set-ups: fan and counts.
const KNOWN: [(&str, &str); 6] = [
    ("default", "S1"),
    ("default", "M"),
    ("default", "R1"),
    ("rom", "S1"),
    ("rom", "M"),
    ("rom", "R1"),
];
const HELD_OUT: [(&str, &str); 6] = [
    ("V1", "S1"),
    ("V1", "R1"),
    ("V2", "S1"),
    ("V2", "R1"),
    ("V3", "S1"),
    ("V3", "R1"),
];

fn spec((n, first, growth): Counts) -> CGridSpec {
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

fn fan(name: &str) -> AxialFan {
    // blades; hub, tip, gap; extent and leading edge; then hub and tip of chord, stagger, camber, thickness; sweep and lean
    type Row = (usize, [f64; 3], [f64; 2], [[f64; 2]; 4], [f64; 2]);
    let (n_blades, r, z, v, tip): Row = match name {
        "default" => return ComputerFan::default().axial_fan(0, 0.03, 0.04),
        "rom" => return ComputerFan::rom_reference().axial_fan(0, 0.03, 0.04),
        "V1" => (
            5,
            [0.018, 0.046, 0.0008],
            [0.08, 0.025],
            [[0.020, 0.034], [58.0, 71.0], [0.04, 0.02], [0.07, 0.04]],
            [0.002, 0.003],
        ),
        "V2" => (
            9,
            [0.030, 0.070, 0.001],
            [0.10, 0.03],
            [[0.018, 0.026], [48.0, 63.0], [0.05, 0.03], [0.08, 0.05]],
            [0.0, 0.0],
        ),
        "V3" => (
            6,
            [0.025, 0.060, 0.001],
            [0.09, 0.03],
            [[0.022, 0.030], [62.0, 74.0], [0.03, 0.03], [0.06, 0.04]],
            [0.0, 0.004],
        ),
        _ => panic!("{name}"),
    };
    let station = |i: usize| Station {
        radius: r[i],
        chord: v[0][i],
        stagger: v[1][i].to_radians(),
        camber: v[2][i],
        camber_pos: 0.4,
        thickness: v[3][i],
        sweep: tip[0] * i as f64,
        lean: tip[1] * i as f64,
    };
    AxialFan {
        n_blades,
        r_hub: r[0],
        r_tip: r[1],
        tip_clearance: r[2],
        axial_extent: z[0],
        z_le_root: z[1],
        family: SectionFamily::Naca4,
        stations: vec![station(0), station(1)],
    }
}

/// The input whose last digits change.
#[derive(Clone, Copy, Debug)]
enum Input {
    Stagger,
    Chord,
    Place,
}

fn changed(name: &str, input: Input, k: i32) -> AxialFan {
    let (mut fan, w) = (fan(name), 1.0 + f64::from(k) * 2.3e-16);
    match input {
        Input::Stagger => fan.stations.iter_mut().for_each(|s| s.stagger *= w),
        Input::Chord => fan.stations.iter_mut().for_each(|s| s.chord *= w),
        Input::Place => {
            fan.z_le_root *= w;
            fan.stations.iter_mut().for_each(|s| s.lean *= w);
        }
    }
    fan
}

/// The largest distance of a point from its partner over the largest coordinate.
fn apart(a: &[[f64; 3]], b: &[[f64; 3]]) -> f64 {
    assert_eq!(a.len(), b.len());
    let size = a.iter().flatten().fold(0.0_f64, |m, v| m.max(v.abs()));
    a.iter().zip(b).fold(0.0_f64, |m, (a, b)| {
        m.max(((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt())
    }) / size
}

fn angle(m: &Mesh) -> f64 {
    check_mesh(m).max_non_orthogonality
}

/// The spread of the largest angle and the largest d / R over the changes `-most..=most`; what misses goes to `missed`.
/// None if both later constructions refuse the set-up.
fn last_digits(set: (&str, &str), input: Input, most: i32, missed: &mut Vec<String>) -> Option<()> {
    let spec = spec(counts(set.1));
    let build = |k| build_settled_offset_seam_mesh(&changed(set.0, input, k), &spec).map(|m| m.mesh);
    let base = match build(0) {
        Ok(m) => m,
        Err(e) => {
            println!("{set:?}: refused, {e:?}");
            if build_refinable_offset_seam_mesh(&fan(set.0), &spec).is_ok() {
                missed.push(format!("{set:?}: refused by the new construction only"));
            }
            return None;
        }
    };
    let (mut least, mut top, mut far) = (f64::INFINITY, f64::NEG_INFINITY, 0.0_f64);
    for k in -most..=most {
        let m = build(k).unwrap_or_else(|e| panic!("{set:?} {input:?} {k}: {e:?}"));
        let a = angle(&m);
        (least, top) = (least.min(a), top.max(a));
        far = far.max(apart(m.points(), base.points()));
    }
    println!(
        "{set:?} {input:?}: {} cells, {} changes, {top:.4} degrees, spread {:.1e}, d/R {far:.1e}",
        base.n_cells(),
        2 * most + 1,
        top - least
    );
    // a NaN misses too
    if !(top - least <= 0.1 && far <= 1e-9) {
        missed.push(format!("{set:?} {input:?}: spread {}, d/R {far}", top - least));
    }
    Some(())
}

#[test]
fn d1_the_last_phase_alone_decides_whether_a_last_digit_is_forgotten() {
    let spec = spec(counts("S1"));
    let far = |build: fn(&AxialFan, &CGridSpec) -> Result<OffsetSeamMesh, Vec<FanError>>| {
        let [a, b] = [0, 1].map(|k| build(&changed("default", Input::Stagger, k), &spec).unwrap().mesh);
        apart(a.points(), b.points())
    };
    let (today, settled) = (
        far(build_refinable_offset_seam_mesh),
        far(build_settled_offset_seam_mesh),
    );
    println!("D1: d/R {today:.1e} with today's last phase, {settled:.1e} with Newton's method");
    assert!(today >= 1e-6, "D1: {today}");
    assert!(settled <= 1e-12, "D1: {settled}");
}

#[test]
fn x_the_last_digits_do_not_change_the_mesh() {
    let mut missed = Vec::new();
    last_digits(KNOWN[0], Input::Stagger, 2, &mut missed).expect("the default fan");
    last_digits(HELD_OUT[0], Input::Stagger, 2, &mut missed);
    assert!(missed.is_empty(), "{missed:?}");
}

#[test]
#[ignore = "about 500 meshes, tens of minutes; run once for ADR 1466 (F-1375)"]
fn x_twenty_five_changes_of_every_set_up() {
    let mut missed = Vec::new();
    for set in KNOWN {
        last_digits(set, Input::Stagger, 12, &mut missed).expect("a known fan");
    }
    let mut built = 0;
    for set in HELD_OUT {
        let one = last_digits(set, Input::Stagger, 12, &mut missed);
        if one.is_some() && set.1 == "S1" {
            built += 1;
            last_digits(set, Input::Chord, 12, &mut missed);
            last_digits(set, Input::Place, 12, &mut missed);
        }
    }
    if built < 2 {
        missed.push(format!("{built} held-out blades are built"));
    }
    assert!(missed.is_empty(), "{missed:?}");
}

#[test]
#[ignore = "four meshes of up to 411444 cells; run once for ADR 1466 (F-1375)"]
fn x4_the_finest_mesh_of_a_study() {
    let mut missed = Vec::new();
    for name in ["default", "rom"] {
        let [a, b] = [0, 1].map(|k| {
            build_settled_offset_seam_mesh(&changed(name, Input::Stagger, k), &spec(counts("R3")))
                .unwrap()
                .mesh
        });
        let far = apart(a.points(), b.points());
        println!(
            "X4 {name}: {} cells, {:.4} degrees, d/R {far:.1e}",
            a.n_cells(),
            angle(&a)
        );
        if far.is_nan() || far > 1e-9 {
            missed.push(format!("X4 {name}: {far}"));
        }
    }
    assert!(missed.is_empty(), "{missed:?}");
}

#[test]
#[ignore = "36 meshes; run once for ADR 1466 (F-1375)"]
fn w_the_angle_is_no_worse_than_that_of_today() {
    let mut missed = Vec::new();
    for (i, set) in KNOWN.into_iter().chain(HELD_OUT).enumerate() {
        let (fan, spec) = (fan(set.0), spec(counts(set.1)));
        let of = |r: Result<OffsetSeamMesh, Vec<FanError>>| r.ok().map(|m| check_mesh(&m.mesh));
        let old = of(build_offset_seam_mesh(&fan, &spec)).map(|q| q.max_non_orthogonality);
        let refinable = of(build_refinable_offset_seam_mesh(&fan, &spec)).map(|q| q.max_non_orthogonality);
        let Some(q) = of(build_settled_offset_seam_mesh(&fan, &spec)) else {
            println!("W {set:?}: refused; refinable {refinable:?}, offset_seam {old:?}");
            continue;
        };
        let a = q.max_non_orthogonality;
        println!(
            "W {set:?}: {} cells, {a:.4} degrees, skewness {:.3}; refinable {refinable:.4?}, offset_seam {old:.4?}",
            q.n_cells, q.max_skewness
        );
        if refinable.is_some_and(|b| a > b + 0.5) {
            missed.push(format!("W1 {set:?}: {a} against {refinable:?}"));
        }
        if old.is_some_and(|b| a > b + 2.0) {
            missed.push(format!("W2 {set:?}: {a} against {old:?}"));
        }
        if i < KNOWN.len() && (a > 70.0 || q.max_skewness > 4.0) {
            missed.push(format!("W2 {set:?}: {a} degrees, skewness {}", q.max_skewness));
        }
    }
    assert!(missed.is_empty(), "{missed:?}");
}

/// The file of a set-up in the folder `F1375_POINTS`, written on one system.
fn file(system: &str, form: &str, set: (&str, &str)) -> PathBuf {
    let dir = PathBuf::from(std::env::var("F1375_POINTS").expect("F1375_POINTS"));
    dir.join(format!("{system}-{form}-{}-{}.bin", set.0, set.1))
}

/// The two constructions that the systems are compared with.
type Build = fn(&AxialFan, &CGridSpec) -> Result<OffsetSeamMesh, Vec<FanError>>;
const FORMS: [(&str, Build); 2] = [
    ("settled", build_settled_offset_seam_mesh),
    ("refinable", build_refinable_offset_seam_mesh),
];

#[test]
#[ignore = "writes the points of 24 meshes to the folder F1375_POINTS; the first half of L1 of ADR 1466 (F-1375)"]
fn l_write_the_points_of_this_system() {
    for (form, build) in FORMS {
        for set in KNOWN.into_iter().chain(HELD_OUT) {
            let Ok(m) = build(&fan(set.0), &spec(counts(set.1))) else {
                println!("L {form} {set:?}: refused");
                continue;
            };
            let m = m.mesh;
            // the number of cells, then the points
            let mut out = (m.n_cells() as u64).to_le_bytes().to_vec();
            m.points().iter().flatten().for_each(|v| out.extend(v.to_le_bytes()));
            std::fs::write(file(std::env::consts::OS, form, set), out).unwrap();
        }
    }
}

#[test]
#[ignore = "reads the points of 24 meshes of Windows and of Linux from F1375_POINTS; the second half of L1 of ADR 1466 (F-1375)"]
fn l_windows_and_linux_make_the_same_mesh() {
    let read = |system: &str, form: &str, set| -> Option<(u64, Vec<[f64; 3]>)> {
        let bytes = std::fs::read(file(system, form, set)).ok()?;
        let v: Vec<[u8; 8]> = bytes.chunks_exact(8).map(|b| b.try_into().unwrap()).collect();
        let x: Vec<f64> = v[1..].iter().map(|b| f64::from_le_bytes(*b)).collect();
        Some((
            u64::from_le_bytes(v[0]),
            x.chunks_exact(3).map(|x| [x[0], x[1], x[2]]).collect(),
        ))
    };
    let mut missed = Vec::new();
    let mut control = 0.0_f64;
    for (form, build) in FORMS {
        for set in KNOWN.into_iter().chain(HELD_OUT) {
            let (a, b) = match (read("windows", form, set), read("linux", form, set)) {
                (Some(a), Some(b)) => (a, b),
                (None, None) => {
                    println!("L {form} {set:?}: refused on both");
                    continue;
                }
                _ => {
                    missed.push(format!("L {form} {set:?}: on one system only"));
                    continue;
                }
            };
            assert_eq!(a.0, b.0, "L {form} {set:?}: cells");
            let far = apart(&a.1, &b.1);
            if form == "refinable" {
                control = control.max(far);
                println!("L2 {set:?}: d/R {far:.1e}");
                continue;
            }
            // the shortest edge at every point, for the bound of a restart (ADR 1431)
            let m = build(&fan(set.0), &spec(counts(set.1))).unwrap().mesh;
            let mut edge = vec![f64::INFINITY; a.1.len()];
            for f in 0..m.n_faces() {
                let nodes = m.face_points(f);
                for (i, &p) in nodes.iter().enumerate() {
                    let q = nodes[(i + 1) % nodes.len()];
                    let l = (0..3).map(|c| (a.1[p][c] - a.1[q][c]).powi(2)).sum::<f64>().sqrt();
                    edge[p] = edge[p].min(l);
                    edge[q] = edge[q].min(l);
                }
            }
            let share = (0..a.1.len()).fold(0.0_f64, |m, p| {
                m.max((0..3).map(|c| (a.1[p][c] - b.1[p][c]).powi(2)).sum::<f64>().sqrt() / edge[p])
            });
            println!(
                "L1 {set:?}: {} cells, d/R {far:.1e}, d over the shortest edge {share:.1e}",
                a.0
            );
            if far.is_nan() || far > 1e-9 {
                missed.push(format!("L1 {set:?}: {far}"));
            }
        }
    }
    println!("L2: at most {control:.1e}");
    if control.is_nan() || control < 1e-6 {
        missed.push(format!("L2: {control}"));
    }
    assert!(missed.is_empty(), "{missed:?}");
}

#[test]
#[ignore = "prints 12 hashes, to compare two builds, and the time to build M; H1 and T1 of ADR 1466 (F-1375)"]
fn h_print_the_hashes_of_the_present_constructions() {
    for set in KNOWN {
        let (fan, spec) = (fan(set.0), spec(counts(set.1)));
        let old = build_offset_seam_mesh(&fan, &spec).map(|m| m.mesh.content_hash());
        let refinable = build_refinable_offset_seam_mesh(&fan, &spec).map(|m| m.mesh.content_hash());
        println!("H1 {set:?}: {old:x?} {refinable:x?}");
    }
    let (fan, spec) = (fan("default"), spec(counts("M")));
    for (form, build) in FORMS {
        let t = std::time::Instant::now();
        build(&fan, &spec).unwrap();
        println!("T1 {form}: {:.1} s", t.elapsed().as_secs_f64());
    }
}

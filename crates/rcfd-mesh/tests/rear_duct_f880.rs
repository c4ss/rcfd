// ADR 1563: the record of this file, the primary ADR of its tests.
//! F-880 (ADR 1563): the duct behind a fan passage whose hub has ended, on a small passage. Where its walls lie (G2), its volume
//! against the bodies of revolution with the arcs replaced by the chords of the grid (G3), and the passage in front of it, which
//! stays as it is (G4).

use rcfd_mesh::fan::{AxialFan, SectionFamily, Station};
use rcfd_mesh::fan_mesh::{build_sector_mesh, FirstCell, SectorSpec};
use rcfd_mesh::rear_duct::{add_rear_duct, patch_points, Passage, RearDuct};
use rcfd_mesh::Mesh;

const R_HUB: f64 = 0.124;
const R_DUCT: f64 = 0.25;
const END: f64 = 0.5;
const SHAFT: f64 = 0.019;
/// The duct of the rig behind the end of the hub: cylinder, diffuser, cylinder [m].
const RIG: [(f64, f64); 3] = [(0.042, 0.25), (0.17, 0.275), (0.1818, 0.275)];

fn passage() -> Mesh {
    let station = |chord: f64, stagger: f64, thickness: f64| Station {
        radius: 0.0,
        chord,
        stagger: stagger.to_radians(),
        camber: 0.04,
        camber_pos: 0.4,
        thickness,
        sweep: 0.0,
        lean: 0.0,
    };
    let fan = AxialFan::linear(
        9,
        R_HUB,
        0.24,
        R_DUCT - 0.24,
        END,
        0.2,
        SectionFamily::Naca4,
        station(0.08, 35.0, 0.10),
        station(0.07, 20.0, 0.06),
    );
    let spec = SectorSpec {
        n_up: 8,
        n_chord: 12,
        n_down: 8,
        n_side: 10,
        n_mid: 1,
        n_span: 16,
        n_gap: 7,
        n_bl: 2,
        growth: 1.2,
        first_cell: FirstCell::Height(1e-3),
        trunc_le: 0.02,
        trunc_te: 0.01,
        include_blade: true,
    };
    build_sector_mesh(&fan, &spec).unwrap().mesh
}

fn front() -> Passage {
    Passage {
        r_hub: R_HUB,
        r_shroud: R_DUCT,
        first_cell: 1e-3,
        growth: 1.2,
        n_bl: 2,
    }
}

fn duct(casing: &[(f64, f64)]) -> RearDuct {
    RearDuct {
        casing: casing.to_vec(),
        shaft_radius: SHAFT,
        n_axial: 20,
        n_shaft: 12,
    }
}

fn radius(x: &[f64; 3]) -> f64 {
    x[0].hypot(x[1])
}

/// The casing of the rig, written out a second time.
fn contour(z: f64) -> f64 {
    if z <= 0.042 {
        0.25
    } else if z <= 0.17 {
        0.25 + 0.025 * (z - 0.042) / 0.128
    } else {
        0.275
    }
}

#[test]
fn g2_the_walls_lie_where_the_rig_has_them() {
    let m = add_rear_duct(&passage(), &front(), &duct(&RIG)).unwrap();
    let worst = |name: &str, f: &dyn Fn(&[f64; 3]) -> f64| {
        let p = patch_points(&m, name);
        assert!(!p.is_empty(), "{name}");
        p.iter().map(f).fold(0.0, f64::max)
    };
    let behind = |x: &[f64; 3]| (x[2] - END).max(0.0);
    let off = [
        worst("hub_end", &|x| (x[2] - END).abs()),
        worst("hub_end", &|x| (radius(x) - R_HUB).max(SHAFT - radius(x)).max(0.0)),
        worst("shroud", &|x| (radius(x) - contour(behind(x))).abs()),
        worst("shaft", &|x| (radius(x) - SHAFT).abs()),
        worst("hub", &|x| (radius(x) - R_HUB).abs().max(behind(x))),
        worst("outlet", &|x| (x[2] - END - 0.1818).abs()),
    ];
    println!("G2: largest distances {off:?} m");
    assert!(off.iter().all(|d| *d <= 1e-12), "G2 {off:?}");
    // the corners of the casing are planes of the grid, and the first cell behind the hub has its height
    let mut z: Vec<f64> = patch_points(&m, "shaft").iter().map(|x| x[2] - END).collect();
    z.sort_by(f64::total_cmp);
    z.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
    assert_eq!(z.len(), 21, "G2 planes");
    for (corner, _) in RIG {
        assert!(z.iter().any(|v| (v - corner).abs() <= 1e-12), "G2 corner {corner}");
    }
    assert!((z[1] / 1e-3 - 1.0).abs() <= 1e-6, "G2 first cell {}", z[1]);
}

/// Sum of the sines of the angle steps of the outlet edges of the passage at the radius `r`: twice the area of the polygon over r^2.
fn sines(m: &Mesh, r: f64) -> f64 {
    let mut sum = 0.0;
    for f in m.patch("outlet").unwrap().faces() {
        let p: Vec<[f64; 3]> = m.face_points(f).iter().map(|&n| m.points()[n]).collect();
        for (i, a) in p.iter().enumerate() {
            let b = &p[(i + 1) % p.len()];
            if (radius(a) - r).abs() < 1e-9 && (radius(b) - r).abs() < 1e-9 {
                sum += (a[0] * b[1] - a[1] * b[0]).abs() / (radius(a) * radius(b));
            }
        }
    }
    sum
}

#[test]
fn g3_the_volume_is_that_of_the_bodies_of_revolution() {
    let p = passage();
    let (casing, hub) = (sines(&p, R_DUCT), sines(&p, R_HUB));
    for (name, contour, limit) in [("cylinder", &[(0.1818, R_DUCT)][..], 1e-12), ("rig", &RIG[..], 1e-3)] {
        let m = add_rear_duct(&p, &front(), &duct(contour)).unwrap();
        let added: f64 = m.cell_volumes()[p.n_cells()..].iter().sum();
        let (mut last, mut want) = ((0.0, R_DUCT), 0.0);
        for &(z, r) in contour {
            let square = (last.1 * last.1 + last.1 * r + r * r) / 3.0;
            want += 0.5 * (z - last.0) * (casing * square - hub * SHAFT * SHAFT);
            last = (z, r);
        }
        let off = (added / want - 1.0).abs();
        println!("G3 {name}: {added:.9e} against {want:.9e} m^3, {off:.2e}");
        assert!(off <= limit, "G3 {name}: {off:e}");
        // every cell is inside a zone, and the periodic pair closes
        assert_eq!(m.cell_zones()[0].ids.len(), m.n_cells(), "G3 {name}: zone");
        let faces = |n: &str| m.patch(n).unwrap().faces();
        assert_eq!(faces("seam_lo").len(), faces("seam_hi").len());
        for (a, b) in faces("seam_lo").zip(faces("seam_hi")) {
            let (x, y) = (m.face_centres()[a], m.face_centres()[b]);
            let (s, c) = (std::f64::consts::TAU / 9.0).sin_cos();
            let turned = [c * x[0] - s * x[1], s * x[0] + c * x[1], x[2]];
            let d = (0..3).map(|i| (turned[i] - y[i]).abs()).fold(0.0, f64::max);
            assert!(d <= 1e-12, "G3 {name}: seam {d:e}");
        }
    }
}

#[test]
fn g4_the_passage_in_front_stays() {
    let p = passage();
    let m = add_rear_duct(&p, &front(), &duct(&RIG)).unwrap();
    let same = |a: &[f64], b: &[f64]| a.iter().zip(b).all(|(a, b)| a.to_bits() == b.to_bits());
    for (a, b) in p.points().iter().zip(m.points()) {
        assert!(same(a, b), "G4 points");
    }
    let mut outlet = vec![false; p.n_cells()];
    for f in p.patch("outlet").unwrap().faces() {
        outlet[p.owner()[f]] = true;
    }
    let mut worst: f64 = 0.0;
    for (c, (a, b)) in p.cell_volumes().iter().zip(m.cell_volumes()).enumerate() {
        if outlet[c] {
            worst = worst.max((a / b - 1.0).abs());
        } else {
            assert_eq!(a.to_bits(), b.to_bits(), "G4 cell {c}");
        }
    }
    println!("G4: cells at the old outlet differ by {worst:.2e} at most");
    assert!(worst <= 1e-14, "G4 {worst:e}");
}

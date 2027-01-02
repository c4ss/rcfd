//! ADR 1902 (F-1846), T1 to T3: the table of the layers at a wall against columns of cells made by hand.

use rcfd_mesh::gen;
use rcfd_mesh::layer_table::{layers_by_group, GroupLayers, Spread};
use rcfd_mesh::mesh::BoundarySpec;
use rcfd_mesh::{Mesh, PatchKind};
use std::collections::BTreeMap;

/// Columns that stand alone: the area of the wall triangle, the heights of the prisms on it and of the tetrahedron on top.
fn columns(all: &[(f64, &[f64], f64)]) -> Mesh {
    let (mut points, mut cells) = (Vec::new(), Vec::new());
    let (mut wall, mut rest) = (Vec::new(), Vec::new());
    for (i, (area, layers, free)) in all.iter().enumerate() {
        let (x, l, mut z) = (10.0 * i as f64, (2.0 * area).sqrt(), 0.0);
        let mut ring = |z: f64| {
            points.extend([[x, 0.0, z], [x + l, 0.0, z], [x, l, z]]);
            points.len() - 3
        };
        let mut a = ring(0.0);
        wall.push(vec![a, a + 2, a + 1]);
        for h in *layers {
            z += h;
            let b = ring(z);
            let sides = [(0, 1), (1, 2), (2, 0)].map(|(p, q)| vec![a + p, a + q, b + q, b + p]);
            let mut faces = vec![vec![a, a + 2, a + 1], vec![b, b + 1, b + 2]];
            faces.extend(sides.clone());
            rest.extend(sides);
            cells.push(faces);
            a = b;
        }
        points.push([x + l / 3.0, l / 3.0, z + free]);
        let top = points.len() - 1;
        let sides = [(0, 1), (1, 2), (2, 0)].map(|(p, q)| vec![a + p, a + q, top]);
        let mut faces = vec![vec![a, a + 2, a + 1]];
        faces.extend(sides.clone());
        rest.extend(sides);
        cells.push(faces);
    }
    let of = |name: &str, kind, faces| BoundarySpec {
        name: name.into(),
        kind,
        faces,
    };
    let boundary = [of("wall", PatchKind::Wall, wall), of("rest", PatchKind::Generic, rest)];
    Mesh::from_cell_faces(points, &cells, &boundary).unwrap()
}

/// The entry of the wall, the only one.
fn table(m: &Mesh, wanted: Option<f64>) -> GroupLayers {
    let wanted: BTreeMap<String, f64> = wanted.map(|w| ("wall".to_string(), w)).into_iter().collect();
    let mut t = layers_by_group(m, &wanted);
    assert_eq!(t.len(), 1, "{t:?}");
    t.remove(0)
}

fn near(what: &str, a: f64, b: f64) {
    assert!((a - b).abs() <= 1e-12 * b.abs().max(1.0), "{what}: {a}, not {b}");
}

fn spread(what: &str, s: Spread, by_hand: [f64; 4]) {
    for (a, b) in [s.least, s.tenth, s.middle, s.largest].into_iter().zip(by_hand) {
        near(what, a, b);
    }
}

#[test]
fn t1_the_table_by_hand() {
    // 5 % without layers, 15 % with one of 0.1, 45 % with two of 0.1 and 0.2, and three small ones of 35 % together
    let low = (0.35 / 3.0, [0.1, 0.1, 0.2]);
    let m = columns(&[
        (0.05, &[], 1.0),
        (0.15, &[0.1], 0.9),
        (0.45, &[0.1, 0.2], 0.4),
        (low.0, &low.1, 1.0),
        (low.0, &low.1, 1.2),
        (low.0, &low.1, 1.4),
    ]);
    let t = table(&m, Some(0.5));
    near("area", t.area, 1.0);
    near("without", t.without, 0.05);
    spread("height", t.height, [0.0, 0.1, 0.3, 0.4]);
    spread("layers", t.layers, [0.0, 1.0, 2.0, 3.0]);
    // ratios: 9 over 0.15, 2 over 0.45, and 5, 6, 7; half of the 0.95 is reached at 5
    near("middle", t.free.middle, 5.0);
    near("largest", t.free.largest, 9.0);
    near("place", t.free.place[2], 0.1);
    near("place", (t.free.place[0] / 10.0).floor(), 1.0);
    near("above", t.free.above, 0.0);
    near("below half", t.below_half.unwrap(), 0.2);
    near("lowest", (t.lowest[0] / 10.0).floor(), 0.0);
    assert_eq!(table(&m, None).below_half, None);
}

/// T7: how much of a wall has a free cell of more than 5 and of more than 10 times the last layer.
#[test]
fn t7_the_area_over_five_and_ten() {
    let one: &[f64] = &[0.1];
    let m = columns(&[
        (0.2, &[], 1.0),
        (0.3, one, 0.49),
        (0.1, one, 0.51),
        (0.25, one, 0.99),
        (0.15, one, 1.01),
    ]);
    let t = table(&m, None);
    near("more than 5", t.free.over[0], 0.5);
    near("more than 10", t.free.over[1], 0.15);
    // the corners of the wall faces there: the legs of a triangle of area a are sqrt(2 a) long
    let long = |a: f64| (2.0 * a).sqrt();
    let boxes = [
        [[20.0, 0.0, 0.0], [40.0 + long(0.15), long(0.25), 0.0]],
        [[40.0, 0.0, 0.0], [40.0 + long(0.15), long(0.15), 0.0]],
    ];
    for (found, by_hand) in t.free.over_box.iter().zip(boxes) {
        let found = found.expect("a box");
        for (a, b) in found.iter().flatten().zip(by_hand.iter().flatten()) {
            near("box", *a, *b);
        }
    }
    // a wall that is coarse everywhere has no place that stands out
    assert!(t.warnings().is_empty(), "{:?}", t.warnings());
    let fine = table(&columns(&[(1.0, one, 0.2)]), None);
    assert_eq!(fine.free.over.map(f64::to_bits), [0, 0]);
    assert_eq!(fine.free.over_box, [None, None]);
}

#[test]
fn t2_no_layers_no_table() {
    let g = gen::Grading::Uniform;
    let none = BTreeMap::new();
    assert!(layers_by_group(&gen::box_mesh([4, 3, 2], [1.0; 3], [g; 3]).unwrap(), &none).is_empty());
    assert!(layers_by_group(&columns(&[(0.5, &[], 1.0), (0.2, &[], 2.0)]), &none).is_empty());
}

/// The warnings of a wall whose part `share` has the column `odd`, and the rest `usual`, with a height asked of 1.
fn said(share: f64, odd: (&[f64], f64), usual: (&[f64], f64)) -> Vec<String> {
    let m = columns(&[(1.0 - share, usual.0, usual.1), (share, odd.0, odd.1)]);
    let t = table(&m, Some(1.0));
    let w = t.warnings();
    println!("{share}: {w:?}");
    if !w.is_empty() {
        let place = if t.free.above > 0.0 { t.free.place } else { t.lowest };
        assert!(
            (10.0..12.0).contains(&place[0]),
            "the place is in the second column: {place:?}"
        );
    }
    w
}

#[test]
fn t3_what_is_a_warning() {
    // the free cell: two layers of half the height, a middle ratio of 2
    let (two, usual): (&[f64], _) = (&[0.5, 0.5], 1.0);
    assert!(said(0.1, (two, 2.95), (two, usual)).is_empty());
    assert!(said(0.009, (two, 3.05), (two, usual)).is_empty());
    let w = said(0.011, (two, 3.05), (two, usual));
    assert!(w.len() == 1 && w[0].contains("the free cell"), "{w:?}");
    // the height: 0.6 of the one asked in the middle, always the same ratio
    let high = (&[0.3, 0.3][..], 0.6);
    assert!(said(0.1, (&[0.255, 0.255], 0.51), high).is_empty());
    assert!(said(0.009, (&[0.245, 0.245], 0.49), high).is_empty());
    let w = said(0.011, (&[0.245, 0.245], 0.49), high);
    assert!(w.len() == 1 && w[0].contains("less than half"), "{w:?}");
}

//! F-1659 (ADR 1741), R1: a `.vtu` of a finite-element result read back has equal bits; X1: what the reader refuses.

use rcfd_io::vtk::{fe_vtu_string, vtk_cell_nodes, FeArray, FeCellBlock};
use rcfd_io::vtu_read::parse_fe_vtu;

/// Numbers with all digits, some very small, large or negative.
fn awkward(n: usize) -> Vec<f64> {
    (0..n)
        .map(|i| (i as f64 + 0.1).sin() / 3.0 * 10f64.powi(i as i32 % 37 - 18))
        .collect()
}

fn bits(a: &[f64]) -> Vec<u64> {
    a.iter().map(|x| x.to_bits()).collect()
}

type Cells = Vec<(u8, Vec<usize>)>;

fn written() -> (Vec<[f64; 3]>, Cells, String) {
    let flat = awkward(3 * 60);
    let points: Vec<[f64; 3]> = flat.chunks(3).map(|p| [p[0], p[1], p[2]]).collect();
    let mut blocks = Vec::new();
    for (b, kind) in [10u8, 12, 24, 25].into_iter().enumerate() {
        let n = vtk_cell_nodes(kind).unwrap();
        let cells: Vec<usize> = (0..2 * n).map(|i| (7 * i + 11 * b) % 60).collect();
        blocks.push((kind, cells));
    }
    let given: Vec<FeCellBlock> = blocks
        .iter()
        .map(|(cell_type, connectivity)| FeCellBlock {
            cell_type: *cell_type,
            connectivity,
        })
        .collect();
    let (u, t, other) = (awkward(180), awkward(60), awkward(360));
    let array = |name, components, values| FeArray {
        name,
        components,
        values,
    };
    let point_data = [
        array("stress", 6, &other[..]),
        array("displacement", 3, &u),
        array("temperature", 1, &t),
    ];
    let text = fe_vtu_string(&points, &given, &point_data, &[]).unwrap();
    (points, blocks, text)
}

#[test]
fn r1_a_file_read_back_has_equal_bits() {
    let (points, blocks, text) = written();
    let read = parse_fe_vtu(&text, &["displacement", "temperature", "pressure"]).unwrap();
    assert_eq!(bits(&read.points.concat()), bits(&points.concat()), "points");
    assert_eq!(read.blocks, blocks, "cells");
    assert_eq!(read.point_data.len(), 2, "only what is asked for and there");
    let (three, u) = &read.point_data["displacement"];
    let (one, t) = &read.point_data["temperature"];
    assert_eq!((*three, *one), (3, 1));
    assert_eq!(bits(u), bits(&awkward(180)), "displacement");
    assert_eq!(bits(t), bits(&awkward(60)), "temperature");
    println!("R1: 60 points, 4 kinds of cells, 2 fields: equal bits (limit equal) met");
}

#[test]
fn x1_other_files_are_refused() {
    let (_, _, text) = written();
    let wanted = ["displacement"];
    let first = text.find("<Piece").unwrap();
    let points = text.find("<Points>").unwrap();
    let number = points + text[points..].find("format=\"ascii\">").unwrap() + "format=\"ascii\">".len();
    let cases = [
        ("not a vtu", "solid ascii".to_string(), "not a .vtu"),
        (
            "two pieces",
            format!("{}<Piece/>{}", &text[..first], &text[first..]),
            "2 pieces",
        ),
        ("binary", text.replace("\"ascii\"", "\"binary\""), "not ASCII"),
        ("cut off", text[..text.len() / 2].to_string(), ""),
        (
            "a word",
            format!("{}\nzero {}", &text[..number], &text[number..]),
            "not a number",
        ),
    ];
    for (name, text, want) in cases {
        let said = parse_fe_vtu(&text, &wanted).expect_err(name);
        println!("X1 {name}: {said}");
        assert!(said.contains(want), "{name}: {said}");
    }
}

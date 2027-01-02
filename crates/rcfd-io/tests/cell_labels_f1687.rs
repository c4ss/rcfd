//! F-1687 (ADR 1771), check M: `with_cell_labels` puts whole numbers and their names into a finished `.vtu` text, changes
//! no other byte, writes every name so that it can be read back, and refuses a taken name and a wrong length.

use rcfd_io::vtk::{fe_vtu_string, with_cell_labels, CellLabels, FeArray, FeCellBlock};

/// Two tetrahedra, with a cell array when `cells` is given.
fn text(cells: Option<&str>) -> String {
    let nodes = [
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, 1.0],
        [1.0, 1.0, 1.0],
    ];
    let block = FeCellBlock {
        cell_type: 10,
        connectivity: &[0, 1, 2, 3, 1, 2, 3, 4],
    };
    let array = |name| FeArray {
        name,
        components: 1,
        values: &[0.1, 0.2],
    };
    let cells: Vec<FeArray> = cells.into_iter().map(array).collect();
    fe_vtu_string(&nodes, &[block], &[], &cells).unwrap()
}

fn labels(name: &str, values: Vec<i32>, names: &[&str]) -> CellLabels {
    CellLabels {
        name: name.into(),
        values,
        names: names.iter().map(|n| n.to_string()).zip(1..).collect(),
    }
}

/// The text without the block of names and without the arrays of whole numbers of the cells.
fn without(text: &str, own: &str) -> String {
    let (head, rest) = text.split_once("<FieldData>\n").unwrap();
    let (_, rest) = rest.split_once("</FieldData>\n").unwrap();
    let start = rest.find(&format!("<DataArray type=\"Int32\" Name=\"{own}\"")).unwrap();
    let end = rest[start..].find("</CellData>\n").unwrap() + start;
    format!("{head}{}{}", &rest[..start], &rest[end..])
}

#[test]
fn m_the_names_can_be_read_back_and_nothing_else_changes() {
    let odd = "a<b> & \"c\"";
    let with = with_cell_labels(
        &text(Some("stress")),
        &[labels("material", vec![2, 1], &["steel", odd])],
    )
    .unwrap();
    println!("{with}");
    assert_eq!(without(&with, "material"), text(Some("stress")));
    let mut names = Vec::new();
    for line in with.lines().filter(|l| l.contains("NumberOfTuples=\"1\"")) {
        let name = line.split("Name=\"").nth(1).unwrap().split('"').next().unwrap();
        let name = name
            .replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&quot;", "\"")
            .replace("&amp;", "&");
        let number: i32 = line
            .split('>')
            .nth(1)
            .unwrap()
            .split('<')
            .next()
            .unwrap()
            .parse()
            .unwrap();
        names.push((name, number));
    }
    assert_eq!(
        names,
        [("material:steel".to_string(), 1), (format!("material:{odd}"), 2)]
    );
    let values = with.split("Name=\"material\"").nth(1).unwrap();
    let values = values.split('>').nth(1).unwrap().split('<').next().unwrap();
    assert_eq!(values.split_whitespace().collect::<Vec<_>>(), ["2", "1"]);
    // a file without cell arrays gets the block, before the points
    let bare = with_cell_labels(&text(None), &[labels("material", vec![1, 1], &["steel"])]).unwrap();
    let (cells, points) = (bare.find("<CellData>").unwrap(), bare.find("<Points>").unwrap());
    assert!(bare.find("<Piece ").unwrap() < cells && cells < points, "{bare}");
    assert_eq!(bare.matches("</CellData>").count(), 1);
    // and one without labels stays as it is
    assert_eq!(with_cell_labels(&text(None), &[]).unwrap(), text(None));
}

#[test]
fn m_a_taken_name_and_a_wrong_length_are_refused() {
    let plain = text(Some("stress"));
    let refused = |l: &[CellLabels]| with_cell_labels(&plain, l).unwrap_err().to_string();
    let taken = refused(&[labels("stress", vec![1, 1], &[])]);
    let twice = refused(&[labels("a", vec![1, 1], &[]), labels("a", vec![1, 1], &[])]);
    let short = refused(&[labels("a", vec![1], &[])]);
    println!("{taken}\n{twice}\n{short}");
    assert!(taken.contains("'stress'") && taken.contains("taken"));
    assert!(twice.contains("'a'") && twice.contains("taken"));
    assert!(short.contains("1 values for 2 cells"));
}

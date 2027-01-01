//! F-1787 (ADR 1843): the reader of flat `.msh` files. What a file gives: nodes, elements, sets; and what is refused (K).

use rcfd_fem::half_section::{FlatKind, LAYER_DEGREES};
use rcfd_io::gmsh_flat::read_bytes;

/// Two triangles and a quadrilateral over [0, 2] x [0, 1], a node that no element has, and named lines and points.
const FILE: &str = "$MeshFormat
2.2 0 8
$EndMeshFormat
$PhysicalNames
4
0 4 \"corner\"
1 1 \"axis\"
1 2 \"top\"
2 3 \"bar\"
$EndPhysicalNames
$Nodes
7
1 0 0 0
2 1 0 0
9 5 5 0
3 2 0 0
4 2 1 0
5 1 1 0
6 0 1 0
$EndNodes
$Elements
7
1 15 2 4 4 3
2 1 2 1 1 1 6
3 1 2 2 2 4 5
4 1 2 2 2 5 6
5 2 2 3 3 1 2 5
6 2 2 3 3 1 5 6
7 3 2 3 3 2 3 4 5
$EndElements
";

#[test]
fn a_flat_file_gives_its_nodes_elements_and_sets() {
    let m = read_bytes(FILE.as_bytes()).unwrap();
    assert_eq!(m.nodes.len(), 6, "the node without an element is left out");
    assert_eq!(m.nodes[2], [2.0, 0.0, 0.0]);
    assert_eq!(m.n_elements(), 3);
    let list = |k: FlatKind| &m.blocks.iter().find(|b| b.0 == k).unwrap().1;
    assert_eq!(list(FlatKind::Tri3)[..], [0, 1, 4, 0, 4, 5]);
    assert_eq!(list(FlatKind::Quad4)[..], [1, 2, 3, 4]);
    assert_eq!(m.edge_sets["axis"], [[0, 5]]);
    assert_eq!(m.edge_sets["top"], [[3, 4], [4, 5]]);
    assert_eq!(m.node_sets["top"], [3, 4, 5]);
    assert_eq!(m.node_sets["corner"], [2]);
    assert_eq!(m.element_sets["bar"].len(), 3);
    assert_eq!(m.element_sets["all"].len(), 3);
    // the layer has the faces of the top, and none for the line on the axis
    let layer = m.turned(1, LAYER_DEGREES).unwrap();
    assert_eq!(layer.surface_set("top").unwrap().len(), 2);
    assert!(layer.surface_set("axis").is_none() && layer.node_set("axis").is_some());
}

#[test]
fn k_files_that_are_refused() {
    let says = |text: &str, words: &str| {
        let e = read_bytes(text.as_bytes()).unwrap_err().to_string();
        println!("K {e}");
        assert!(e.contains(words), "{e}");
    };
    let cell = FILE.replace("7 3 2 3 3 2 3 4 5", "7 4 2 3 3 1 2 3 5");
    says(&cell, "volume cells");
    let nine = FILE.replace("7 3 2 3 3 2 3 4 5", "7 10 2 3 3 2 3 4 5 1 1 1 1 1");
    says(&nine, "9 nodes");
    let lines = FILE.replace("5 2 2 3 3 1 2 5", "5 1 2 1 1 1 2");
    let lines = lines.replace("6 2 2 3 3 1 5 6", "6 1 2 1 1 1 5");
    let lines = lines.replace("7 3 2 3 3 2 3 4 5", "7 1 2 1 1 2 3");
    says(&lines, "no triangle and no quadrilateral");
}

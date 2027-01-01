//! ADR 1789 (F-1733), check H: a volume file that rcfd wrote gives its mesh and fields back.

use rcfd_io::vtk::{vtu_string, VtkField, VtkValues};
use rcfd_io::vtu_volume::read_volume;
use rcfd_mesh::gen::{backward_step, box_mesh, warp, Grading, StepSpec};
use rcfd_mesh::polydual::tet_to_polydual;
use rcfd_mesh::surface::TriSurface;
use rcfd_mesh::tetmesh::{tetrahedralize, TetOptions};
use rcfd_mesh::Mesh;
use std::collections::BTreeMap;

/// A box bent about z.
fn turned() -> Mesh {
    let m = box_mesh([6, 4, 3], [1.5, 1.0, 0.7], [Grading::Uniform; 3]).unwrap();
    warp(&m, |p| [(2.0 - p[1]) * p[0].cos(), (2.0 - p[1]) * p[0].sin(), p[2]]).unwrap()
}

fn meshes() -> Vec<(&'static str, Mesh)> {
    let points = (0..8).map(|i| [0, 1, 2].map(|d| f64::from(i >> d & 1) * 1.1)).collect();
    let quads = [
        [0, 4, 6, 2],
        [1, 3, 7, 5],
        [0, 1, 5, 4],
        [2, 6, 7, 3],
        [0, 2, 3, 1],
        [4, 5, 7, 6],
    ];
    let tris = quads
        .iter()
        .flat_map(|q| [[q[0], q[1], q[2]], [q[0], q[2], q[3]]])
        .collect();
    let options = TetOptions {
        size: Some(0.3),
        ..TetOptions::default()
    };
    let tets = tetrahedralize(&TriSurface::new(points, tris), &options).unwrap();
    let names = BTreeMap::new();
    let step = StepSpec {
        n: [4, 8, 3, 3],
        step: 1.0,
        h_in: 1.0,
        l_in: 2.0,
        l_out: 4.0,
        depth: 0.5,
    };
    vec![
        ("hexahedra of a bend", turned()),
        ("one layer", backward_step(step).unwrap()),
        ("tetrahedra", tets.to_mesh(&names).unwrap()),
        ("polyhedra", tet_to_polydual(&tets, &names).unwrap()),
    ]
}

fn write(m: &Mesh, fields: &[(&'static str, VtkValues)]) -> String {
    let fields: Vec<VtkField> = fields
        .iter()
        .map(|(name, values)| VtkField { name, values: *values })
        .collect();
    vtu_string(m, &fields).unwrap()
}

#[test]
fn h_the_file_gives_mesh_and_fields_back() {
    for (kind, m) in meshes() {
        let p: Vec<f64> = m
            .cell_centres()
            .iter()
            .map(|c| (7.3 * c[0] + c[1]).sin() / 3.0)
            .collect();
        let u: Vec<[f64; 3]> = m
            .cell_centres()
            .iter()
            .map(|c| [c[1] / 7.0, -c[0] * 1e-9, 1e12 / 3.0])
            .collect();
        let text = write(&m, &[("U", VtkValues::Vector(&u)), ("p", VtkValues::Scalar(&p))]);
        let v = read_volume(&text).unwrap();
        assert_eq!(v.mesh.points(), m.points(), "{kind}");
        assert_eq!(v.scalar("p").unwrap(), p, "{kind}");
        assert_eq!(v.vector("U").unwrap(), u, "{kind}");
        assert!(v.scalar("U").is_none() && v.vector("p").is_none() && v.scalar("T").is_none());
        assert_eq!(v.mesh.n_cells(), m.n_cells(), "{kind}");
        assert_eq!(v.mesh.n_faces(), m.n_faces(), "{kind}");
        for (a, b) in v.mesh.cell_volumes().iter().zip(m.cell_volumes()) {
            assert!((a / b - 1.0).abs() <= 1e-12, "{kind}: {a} {b}");
        }
        let areas = |m: &Mesh| {
            let mut a: Vec<f64> = m
                .face_area_vectors()
                .iter()
                .map(|s| rcfd_core::vec3::norm(*s))
                .collect();
            a.sort_by(f64::total_cmp);
            a
        };
        for (a, b) in areas(&v.mesh).iter().zip(areas(&m)) {
            assert!((a / b - 1.0).abs() <= 1e-12, "{kind}: {a} {b}");
        }
    }
}

#[test]
fn a_file_that_is_not_whole_or_of_another_kind_is_refused() {
    let m = turned();
    let p = vec![1.0; m.n_cells()];
    let text = write(&m, &[("p", VtkValues::Scalar(&p))]);
    assert!(read_volume(&text).is_ok());
    let no = |t: &str, part: &str| {
        let e = read_volume(t).unwrap_err().to_string();
        assert!(e.contains(part), "{e}");
    };
    no("", "pieces");
    no(&text[..text.len() / 3], "not a volume file");
    no(&text.replace("ascii", "appended"), "not written as text");
    no(&text.replace("\"faces\"", "\"other\""), "list of faces");
    no(
        &text.replacen("Name=\"p\"", "Name=\"p\" NumberOfComponents=\"3\"", 1),
        "numbers for",
    );
}

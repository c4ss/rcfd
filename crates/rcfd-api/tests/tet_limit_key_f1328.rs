//! F-1328 (ADR 1405 amendment 5): the key `limit_face_angle` of `[dynamic_mesh.remeshing]`. K1 to K3 with the limits registered
//! there, on the case K: the box 1 x 0.1 x 0.1 with 20 x 2 x 2 squares and `h0` 0.025.

use rcfd_api::case::Case;
use rcfd_api::dynmesh::check_case_mesh;
use rcfd_api::sim::build_mesh;
use rcfd_mesh::quality::check_mesh;
use rcfd_mesh::remesh::{box_planes, RemeshSettings, TetRemesher};
use rcfd_mesh::surface::box_surface;
use rcfd_mesh::tetmesh::{tetrahedralize, TetOptions};

const KEY: &str = "dynamic_mesh.remeshing.limit_face_angle";

fn case(line: &str) -> Case {
    let text = format!(
        r#"
[mesh]
generator = "box_3d"
nx = 20
ny = 2
nz = 2
lx = 1.0
ly = 0.1
lz = 0.1

[solver]
algorithm = "compressible"

[dynamic_mesh]
enabled = true
deformation = "remeshing"
moving_patches = ["xmax"]
displacement_expression_x = "0 [m]"

[dynamic_mesh.remeshing]
h0 = 0.025
{line}
"#
    );
    Case::parse_toml(&text).unwrap_or_else(|d| panic!("{d:?}"))
}

/// K1: without the key, and with `true`, the mesh is that of the library's default options and the case hash is one.
#[test]
fn k1_the_default_keeps_the_mesh_and_the_hash() {
    let opt = TetOptions {
        size: Some(0.025),
        quality_sweeps: 3,
        ..TetOptions::default()
    };
    let hi = [1.0, 0.1, 0.1];
    let tm = tetrahedralize(&box_surface([0.0; 3], hi, [20, 2, 2]), &opt).unwrap();
    let r = TetRemesher::from_tet_mesh(&tm, box_planes([0.0; 3], hi), RemeshSettings::for_size(0.025)).unwrap();
    let want = r.mesh().unwrap().content_hash();
    let (absent, on) = (case(""), case("limit_face_angle = true"));
    assert_eq!(build_mesh(&absent).unwrap().content_hash(), want);
    assert_eq!(build_mesh(&on).unwrap().content_hash(), want);
    assert_eq!(absent.tree.content_hash(), on.tree.content_hash());
    assert!(!on.to_toml().contains("limit_face_angle"));
}

/// K2: by default the mesh keeps the limit, and the case hash is another.
#[test]
fn k2_the_key_repairs_the_mesh() {
    let (off, on) = (case("limit_face_angle = false"), case(""));
    let angle = |c: &Case| check_mesh(&build_mesh(c).unwrap()).max_non_orthogonality;
    let (a, b) = (angle(&off), angle(&on));
    println!("K2: worst face {a:.3} -> {b:.3}");
    assert!(a > 85.0 && b <= 85.0, "{a} {b}");
    assert_ne!(off.tree.content_hash(), on.tree.content_hash());
}

/// K3: the error names the worst face and the key, and the key only where it helps.
#[test]
fn k3_the_error_names_the_key() {
    let off = case("limit_face_angle = false");
    let mesh = build_mesh(&off).unwrap();
    let (plain, q) = (check_mesh(&mesh), check_case_mesh(&off, &mesh));
    println!("K3: {:?}", q.errors);
    assert_eq!(q.errors.len(), 1);
    assert_eq!(
        q.errors[0],
        format!("{}; {KEY} = true repairs such faces", plain.errors[0])
    );
    assert!(plain.errors[0].contains("the worst is face "));

    let on = case("limit_face_angle = true");
    assert!(check_case_mesh(&on, &build_mesh(&on).unwrap()).is_ok());
    // the key on, or no table: the text of the library
    assert_eq!(check_case_mesh(&on, &mesh), plain);
    assert_eq!(check_case_mesh(&Case::new(), &mesh), plain);
}

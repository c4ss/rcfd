//! ADR 1844 (F-1788), S8: `check-mesh` and `convert` read the `.rcfdmesh` file that `build-mesh` writes.

use rcfd_io::native_mesh::{write_file, NativeMesh};
use rcfd_mesh::gen::{box_mesh, Grading};
use std::process::Command;

#[test]
fn s8_a_native_mesh_file_is_checked_and_converted() {
    let dir = std::env::temp_dir().join(format!("rcfd-f1788-cli-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mesh = box_mesh([3, 2, 2], [1.0; 3], [Grading::Uniform; 3]).unwrap();
    let file = dir.join("box.rcfdmesh");
    let native = NativeMesh {
        mesh: Some(mesh.clone()),
        ..NativeMesh::default()
    };
    write_file(&file, &native).unwrap();
    let run = |args: &[&std::ffi::OsStr]| {
        let o = Command::new(env!("CARGO_BIN_EXE_rcfd")).args(args).output().unwrap();
        let err = String::from_utf8_lossy(&o.stderr).to_string();
        assert!(o.status.success(), "{args:?}: {err}");
        String::from_utf8(o.stdout).unwrap()
    };
    let said = run(&["check-mesh".as_ref(), file.as_ref(), "--json".as_ref()]);
    let q: serde_json::Value = serde_json::from_str(&said).unwrap();
    assert_eq!(q["n_cells"], mesh.n_cells());
    assert_eq!(q["n_faces"], mesh.owner().len());
    assert_eq!(q["n_patches"], mesh.patches().len());
    let out = dir.join("box.vtu");
    let said = run(&["convert".as_ref(), file.as_ref(), out.as_ref()]);
    assert!(said.contains(&format!("converted {} cells", mesh.n_cells())), "{said}");
    assert!(out.exists());
    std::fs::remove_dir_all(&dir).unwrap();
}

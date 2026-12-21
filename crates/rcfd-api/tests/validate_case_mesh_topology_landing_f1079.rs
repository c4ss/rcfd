//! F-1079, ADR 1251: the mesh-topology diagnostics of ADRs 1077 and 1082 on what main gained since. C1 `cad_export` under a
//! well-posed case; C2 its two blocks joined by `mesh.interfaces`; P1 meshes of 6-node and 15-node prisms (`mesh.prisms`),
//! whose faces have 3 or 4 corners. No MG code may fire. Each test prints its numbers and `met` or `MISSED` before its one
//! assertion.

use rcfd_api::validate_case::{validate, Input, Report};
use serde_json::Value;
use std::path::PathBuf;

/// `validate_case`'s report of `cases/<case>.toml` on `mesh` of `crates/rcfd-io/tests/data`, in a project of the test's own.
fn report(case: &str, mesh: &str, solid: bool) -> Report {
    let here = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("f1251_{}_{case}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let base = root.join("cases");
    std::fs::create_dir_all(&base).unwrap();
    std::fs::create_dir_all(root.join("meshes")).unwrap();
    let from = here.join("../rcfd-io/tests/data").join(mesh);
    std::fs::copy(&from, root.join("meshes").join(from.file_name().unwrap())).unwrap();
    let text = std::fs::read_to_string(here.join(format!(
        "tests/validate_case_mesh_topology_landing_f1079/cases/{case}.toml"
    )))
    .unwrap();
    let confine = |_k: &str, _f: &str| -> Result<(), String> { Ok(()) };
    let r = validate(&Input {
        text: &text,
        is_json: false,
        solid,
        base_dir: &base,
        root: &root,
        confine: &confine,
    });
    let _ = std::fs::remove_dir_all(&root);
    r
}

/// The diagnostics whose code starts with one of `codes`.
fn of<'a>(r: &'a Report, codes: &[&str]) -> Vec<&'a Value> {
    r.diagnostics
        .iter()
        .filter(|d| {
            d["code"]
                .as_str()
                .is_some_and(|c| codes.iter().any(|x| c.starts_with(x)))
        })
        .collect()
}

fn show(ds: &[&Value]) -> String {
    ds.iter()
        .map(|d| format!("{} {} {}: {}", d["code"], d["path"], d["region"], d["message"]))
        .collect::<Vec<_>>()
        .join("; ")
}

fn verdict(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

#[test]
fn c1_cad_export_well_posed() {
    let r = report("c1_cad", "region_roles/cad_export.msh", false);
    let (fail, mg) = (of(&r, &["VC1"]), of(&r, &["MG"]));
    let ok = fail.is_empty() && mg.is_empty();
    println!(
        "C1: {} case, mesh or set-up faults [{}], {} MG [{}]; limit built, 0 MG: {}",
        fail.len(),
        show(&fail),
        mg.len(),
        show(&mg),
        verdict(ok)
    );
    assert!(ok);
}

#[test]
fn c2_declared_interface() {
    let r = report("c2_interface", "region_roles/cad_export.msh", false);
    let (fail, mg) = (of(&r, &["VC100", "VC101", "VC110"]), of(&r, &["MG"]));
    // the join's own refusal (ADR 0112) is recorded, not a miss (ADR 1251)
    let refused = !fail.is_empty() && fail.iter().all(|d| d.to_string().contains("non-orthogonal"));
    let ok = mg.is_empty() && (fail.is_empty() || refused);
    println!(
        "C2: {} case or mesh faults [{}], refused by the join {refused}, {} MG [{}]; limit 0 MG: {}",
        fail.len(),
        show(&fail),
        mg.len(),
        show(&mg),
        verdict(ok)
    );
    assert!(ok);
}

#[test]
fn p1_prism_meshes_are_clean() {
    let mut ok = true;
    for (case, mesh) in [
        ("p1_wedge6", "gmsh_f1042_wedge6_v4.1.msh"),
        ("p1_wedge15", "gmsh_f1042_wedge15_straight_v4.1.msh"),
    ] {
        let r = report(case, mesh, true);
        let (fail, mg) = (of(&r, &["VS"]), of(&r, &["MG"]));
        ok &= fail.is_empty() && mg.is_empty();
        println!(
            "P1: {case}: {} read or build faults [{}], {} MG [{}]",
            fail.len(),
            show(&fail),
            mg.len(),
            show(&mg)
        );
    }
    println!("P1: limit each built, 0 MG: {}", verdict(ok));
    assert!(ok);
}

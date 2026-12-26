//! F-1247 (ADR 1299), row B1: the reports of `validate_case` on clean shell cases, on s00 and on the shipped examples,
//! against digests recorded from the base commit 01fda03b0. This file names nothing the base commit does not have.

use rcfd_api::validate_case::{validate, Input, Report};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// Recorded from the base commit: triangles, layup, two sections, s00, the shipped examples together.
const RECORDED: [u64; 5] = [
    0xe8d5_d864_14f5_66ed,
    0x46d9_9495_3655_586d,
    0x6180_2e64_3394_6e3e,
    0x1efa_e249_bfa9_d16d,
    0x39ea_9ad8_0b1b_3699,
];

fn report(text: &str, base: &Path, root: &Path) -> Report {
    validate(&Input {
        text,
        is_json: false,
        solid: text.contains("[materials."),
        base_dir: base,
        root,
        confine: &|_, _| Ok(()),
    })
}

fn digest(reports: &[Report]) -> u64 {
    // RP106 (ADR 1419) came after the recording: the shipped fan case has it, and nothing else may change
    let old = |r: &Report| -> Vec<Value> {
        let all = r.diagnostics.iter();
        all.filter(|d| d["code"] != "RP106").cloned().collect()
    };
    let all: Vec<_> = reports
        .iter()
        .map(|r| json!([r.kind, old(r), r.spec, r.setup_graph]))
        .collect();
    let step = |h: u64, b: u8| (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3);
    let text = json!(all).to_string();
    assert!(!text.contains("rcfd-api"), "a path of this checkout in a report");
    text.bytes().fold(0xcbf2_9ce4_8422_2325, step)
}

/// A grid of 4 x 3 cells on [0, 2] x [0, 1.5]; the cells of `i >= 2` in the group `tip`, cut in triangles on request.
fn mesh(triangles: bool) -> String {
    let mut s =
        "$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n2\n2 1 \"skin\"\n2 2 \"tip\"\n$EndPhysicalNames\n\
                 $Nodes\n20\n"
            .to_string();
    for k in 0..20 {
        s += &format!("{} {:?} {:?} 0.0\n", k + 1, 0.5 * (k % 5) as f64, 0.5 * (k / 5) as f64);
    }
    let mut cells: Vec<(usize, Vec<usize>)> = Vec::new();
    for k in 0..12 {
        let (i, a) = (k % 4, (k / 4) * 5 + k % 4 + 1);
        let group = 1 + usize::from(i >= 2);
        if triangles {
            cells.push((group, vec![a, a + 1, a + 6]));
            cells.push((group, vec![a, a + 6, a + 5]));
        } else {
            cells.push((group, vec![a, a + 1, a + 6, a + 5]));
        }
    }
    s += &format!("$EndNodes\n$Elements\n{}\n", cells.len());
    for (n, (group, ids)) in cells.iter().enumerate() {
        let ids: Vec<String> = ids.iter().map(usize::to_string).collect();
        let kind = ids.len() - 1;
        s += &format!("{} {kind} 2 {group} {group} {}\n", n + 1, ids.join(" "));
    }
    s + "$EndElements\n"
}

const HOMOGENEOUS: &str = "thickness = 0.01\nmaterial = \"steel\"\n";
const LAYUP: &str =
    "plies = [{ material = \"steel\", thickness = 0.004, angle = 0.0 }, { material = \"light\", thickness = \
                     0.006, angle = 90.0 }]\n";

fn case(file: &str, skin: &str) -> String {
    format!(
        "[mesh]\nsource = \"file\"\nfile = \"{file}\"\n\n[materials.steel]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\n\
         density = 7850.0\n\n[materials.light]\nyoungs_modulus = 7.0e10\npoisson_ratio = 0.33\ndensity = 2700.0\n\n\
         [shell_sections.a]\nelement_set = \"skin\"\n{skin}\n[shell_sections.b]\nelement_set = \"tip\"\nthickness = 0.02\n\
         material = \"light\"\n\n[node_sets.root]\nbox_min = [-1.0e-6, -9.0, -9.0]\nbox_max = [1.0e-6, 9.0, 9.0]\n\n\
         [constraints.root]\nset = \"root\"\ncomponents = [\"x\", \"y\", \"z\"]\nrotations = [\"x\", \"y\", \"z\"]\n\n\
         [loads.g]\nkind = \"gravity\"\nacceleration = [0.0, 0.0, -9.81]\n"
    )
}

#[test]
fn b1_reports_of_clean_cases_keep_their_bytes() {
    let here = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("f1247_bits_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("t.msh"), mesh(true)).unwrap();
    std::fs::write(dir.join("q.msh"), mesh(false)).unwrap();
    let mut got = Vec::new();
    for (name, text) in [
        ("triangles", case("t.msh", HOMOGENEOUS)),
        ("layup", case("q.msh", LAYUP)),
        ("two sections", case("q.msh", HOMOGENEOUS)),
    ] {
        let r = report(&text, &dir, &dir);
        println!("B1 {name}: {:?}", r.diagnostics);
        assert!(!r.diagnostics.iter().any(|d| d["severity"] == "error"), "{name}");
        got.push(digest(&[r]));
    }
    let text = std::fs::read_to_string(here.join("tests/validate_case_mesh_topology_f1079/cases/s00.toml")).unwrap();
    let text = text.replace("../meshes/", "");
    got.push(digest(&[report(
        &text,
        &here.join("../rcfd-io/tests/data/region_roles"),
        &here,
    )]));
    let mut cases: Vec<PathBuf> = Vec::new();
    for project in std::fs::read_dir(here.join("../../example-projects"))
        .unwrap()
        .flatten()
    {
        if let Ok(list) = std::fs::read_dir(project.path().join("cases")) {
            cases.extend(list.flatten().map(|e| e.path()));
        }
    }
    cases.sort();
    let examples: Vec<Report> = cases
        .iter()
        .map(|c| report(&std::fs::read_to_string(c).unwrap(), c.parent().unwrap(), &here))
        .collect();
    println!("B1 {} example cases", examples.len());
    got.push(digest(&examples));
    println!("B1 digests: {got:#018x?}");
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(got, RECORDED, "B1");
}

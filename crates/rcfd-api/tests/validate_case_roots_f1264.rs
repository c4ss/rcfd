//! F-1264 (ADR 1310 addendum 2), rows R1 to R3: two tests of F-1247 (ADR 1299) with the project's folder as the root, in place of a
//! folder that does not hold the meshes: `b1_reports_of_clean_cases_keep_their_bytes` with its five recorded digests as they are,
//! and `e1_the_shipped_meshes_have_none`; and what the roots of the two tests give since F-1264.

use rcfd_api::validate_case::{validate, Input, Report};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// Those of `validate_case_shell_default_bits_f1247`, recorded there from the base commit 01fda03b0.
const RECORDED: [u64; 5] = [
    0xe8d5_d864_14f5_66ed,
    0x46d9_9495_3655_586d,
    0x6180_2e64_3394_6e3e,
    0x1efa_e249_bfa9_d16d,
    0x06c1_c1a0_1c0c_b92f,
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
    let all: Vec<_> = reports
        .iter()
        .map(|r| json!([r.kind, r.diagnostics, r.spec, r.setup_graph]))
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

const GENERATORS: [&str; 16] = [
    "cavity_2d",
    "box_2d",
    "channel_2d",
    "channel_2d_interface",
    "cylinder_ogrid",
    "wedge_2d",
    "nozzle_2d",
    "annulus_3d",
    "annulus_3d_interface",
    "annulus_3d_stage",
    "annulus_3d_cylindrical_interface",
    "annulus_3d_sector_cylindrical_interface",
    "annulus_3d_sector",
    "pipe_sweep",
    "axial_fan_sector",
    "box_3d",
];

fn code<'a>(r: &'a Report, code: &str) -> Vec<&'a Value> {
    r.diagnostics.iter().filter(|d| d["code"] == code).collect()
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap().flatten() {
        let (p, q) = (e.path(), to.join(e.file_name()));
        if p.is_dir() {
            copy_dir(&p, &q);
        } else {
            std::fs::copy(&p, q).unwrap();
        }
    }
}

#[test]
fn r1_reports_of_clean_cases_keep_their_bytes() {
    let here = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("f1264_bits_{}", std::process::id()));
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
        println!("R1 {name}: {:?}", r.diagnostics);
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
        .map(|c| {
            report(
                &std::fs::read_to_string(c).unwrap(),
                c.parent().unwrap(),
                c.parent().unwrap().parent().unwrap(),
            )
        })
        .collect();
    println!("R1 {} example cases", examples.len());
    got.push(digest(&examples));
    println!("R1 digests: {got:#018x?}");
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(got, RECORDED, "R1");
}

#[test]
fn r2_r3_the_shipped_meshes_have_none() {
    let here = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("f1264_{}_e1", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    copy_dir(
        &here.join("tests/validate_case_mesh_topology_f1079/cases"),
        &dir.join("cases"),
    );
    copy_dir(&here.join("../rcfd-io/tests/data/region_roles"), &dir.join("meshes"));
    let mut cases: Vec<(String, String, PathBuf)> = Vec::new();
    for name in ["c01", "e_sector", "e_cad", "s00"] {
        let text = std::fs::read_to_string(dir.join(format!("cases/{name}.toml"))).unwrap();
        cases.push((name.into(), text, dir.join("cases")));
    }
    for g in GENERATORS {
        cases.push((g.into(), format!("[mesh]\ngenerator = \"{g}\"\n"), dir.clone()));
    }
    let mut examples = 0;
    for project in std::fs::read_dir(here.join("../../example-projects"))
        .unwrap()
        .flatten()
    {
        for c in std::fs::read_dir(project.path().join("cases"))
            .into_iter()
            .flatten()
            .flatten()
        {
            let text = std::fs::read_to_string(c.path()).unwrap();
            cases.push((c.path().display().to_string(), text, project.path().join("cases")));
            examples += 1;
        }
    }
    let (mut built, mut found) = (0, 0);
    for (name, text, base) in &cases {
        let r = report(text, base, base.parent().unwrap());
        let mesh = |d: &&Value| {
            let at = d["path"] == "mesh" || d["path"] == "mesh.file";
            at && (d["code"] == "VC110" || d["code"] == "VS110" || d["code"] == "VC100" || d["code"] == "VS100")
        };
        let failed: Vec<&Value> = r.diagnostics.iter().filter(mesh).collect();
        built += usize::from(failed.is_empty());
        if !failed.is_empty() {
            println!("R2 {name}: not built: {failed:?}");
        }
        found += code(&r, "MG004").len();
    }
    println!(
        "R2: {built} of {} built ({examples} examples), {found} MG004 (0)",
        cases.len()
    );
    assert!(built == cases.len() && examples > 0 && found == 0, "R2");

    // R3: the roots of the two tests; `validate` refuses a mesh outside them
    let mut rows = 0;
    for (name, text, base) in &cases {
        let outside = text.contains("file = \"../meshes/") && !text.contains("[materials.");
        for root in [base.as_path(), here.as_path()] {
            if root == here && !outside {
                continue;
            }
            let r = report(text, base, root);
            let refused = code(&r, "VC110")
                .iter()
                .any(|d| d["path"] == "mesh.file" && d["message"].to_string().contains("outside the sandbox"));
            println!("R3 {name}: mesh above the cases {outside}, refused {refused}");
            assert_eq!(refused, outside, "R3 {name}: {:?}", r.diagnostics);
            rows += usize::from(refused);
        }
    }
    println!("R3: {rows} refusals");
    assert!(rows > 0, "R3");
    std::fs::remove_dir_all(&dir).unwrap();
}

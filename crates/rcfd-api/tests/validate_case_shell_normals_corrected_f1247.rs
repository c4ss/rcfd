//! F-1247, ADR 1299 amendment 1: S1 to S4, L1, L2 and W1 of `validate_case_shell_normals_f1247.rs` with a corrected set-up:
//! `case` writes the second material only where a layup names it. A material without an `element_set` that no section uses
//! goes on the element set `all`, so the first set-up was refused (VS110) before any MG004. No limit is changed.

use rcfd_api::validate_case::{page, validate, Input, Report};
use rcfd_core::vec3::Vec3;
use rcfd_io::gmsh_solid::{read_file, SolidImportOptions};
use rcfd_io::native_mesh::{write_file, NativeMesh};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

// --------------------------------------------------------------------------------------------------------- the shell meshes

/// Nodes and shells `(group, nodes)`; a shell shares the node at its place.
#[derive(Default)]
struct Sheet {
    nodes: Vec<Vec3>,
    shells: Vec<(usize, Vec<usize>)>,
}

impl Sheet {
    fn shell(&mut self, group: usize, corners: &[Vec3], flipped: bool) {
        let mut ids: Vec<usize> = corners.iter().map(|p| self.node(*p)).collect();
        if flipped {
            ids.reverse();
        }
        self.shells.push((group, ids));
    }
    fn node(&mut self, p: Vec3) -> usize {
        self.nodes.iter().position(|q| *q == p).unwrap_or_else(|| {
            self.nodes.push(p);
            self.nodes.len() - 1
        })
    }
    fn msh(&self, groups: &[&str]) -> String {
        let mut s = format!(
            "$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n{}\n",
            groups.len()
        );
        for (i, name) in groups.iter().enumerate() {
            s += &format!("2 {} \"{name}\"\n", i + 1);
        }
        s += &format!("$EndPhysicalNames\n$Nodes\n{}\n", self.nodes.len());
        for (i, p) in self.nodes.iter().enumerate() {
            s += &format!("{} {:?} {:?} {:?}\n", i + 1, p[0], p[1], p[2]);
        }
        s += &format!("$EndNodes\n$Elements\n{}\n", self.shells.len());
        for (i, (group, ids)) in self.shells.iter().enumerate() {
            let list: Vec<String> = ids.iter().map(|n| (n + 1).to_string()).collect();
            let (g, kind) = (group + 1, ids.len() - 1);
            s += &format!("{} {kind} 2 {g} {g} {}\n", i + 1, list.join(" "));
        }
        s + "$EndElements\n"
    }
}

/// The corners of the cell (i, j) of a flat grid of unit cells.
fn cell(i: usize, j: usize) -> [Vec3; 4] {
    let (x, y) = (i as f64, j as f64);
    [
        [x, y, 0.0],
        [x + 1.0, y, 0.0],
        [x + 1.0, y + 1.0, 0.0],
        [x, y + 1.0, 0.0],
    ]
}

/// A grid of `nx` by `ny` cells in the group of `group(i, j)`, flipped where `flip(i, j)`.
fn grid(nx: usize, ny: usize, group: fn(usize, usize) -> usize, flip: impl Fn(usize, usize) -> bool) -> Sheet {
    let mut s = Sheet::default();
    for j in 0..ny {
        for i in 0..nx {
            s.shell(group(i, j), &cell(i, j), flip(i, j));
        }
    }
    s
}

/// T: a grid of 4 x 3 with a sheet of 3 cells standing on its middle line.
fn junction(sheet_flipped: bool, flip: impl Fn(usize, usize) -> bool) -> Sheet {
    let mut s = grid(4, 3, |_, _| 0, flip);
    for j in 0..3 {
        let (a, b) = (j as f64, j as f64 + 1.0);
        s.shell(
            0,
            &[[2.0, a, 0.0], [2.0, b, 0.0], [2.0, b, 1.0], [2.0, a, 1.0]],
            sheet_flipped,
        );
    }
    s
}

// ------------------------------------------------------------------------------------------------------------ the cases

const HOMOGENEOUS: &str = "thickness = 0.01\nmaterial = \"steel\"\n";
const LAYUP: &str =
    "plies = [{ material = \"steel\", thickness = 0.004, angle = 0.0 }, { material = \"light\", thickness = \
                     0.006, angle = 90.0 }]\n";

/// A case with a section for each `(set, body)`, clamped at x = 0; `mesh` lines beside the file.
fn case(file: &str, mesh: &str, sections: &[(&str, &str)]) -> String {
    let mut s = format!(
        "[mesh]\nsource = \"file\"\nfile = \"{file}\"\n{mesh}\n[materials.steel]\nyoungs_modulus = 2.0e11\n\
         poisson_ratio = 0.3\ndensity = 7850.0\n\n[node_sets.root]\nbox_min = [-1.0e-6, -9.0, -9.0]\nbox_max = [1.0e-6, 9.0, 9.0]\n\n\
         [constraints.root]\nset = \"root\"\ncomponents = [\"x\", \"y\", \"z\"]\nrotations = [\"x\", \"y\", \"z\"]\n"
    );
    if sections.iter().any(|(_, body)| body.contains("light")) {
        s += "\n[materials.light]\nyoungs_modulus = 7.0e10\npoisson_ratio = 0.33\ndensity = 2700.0\n";
    }
    for (set, body) in sections {
        s += &format!("\n[shell_sections.s_{set}]\nelement_set = \"{set}\"\n{body}");
    }
    s
}

/// A temporary folder of its own.
fn folder(tag: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("f1247_{}_{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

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

fn code<'a>(r: &'a Report, code: &str) -> Vec<&'a Value> {
    r.diagnostics.iter().filter(|d| d["code"] == code).collect()
}

/// The MG004 of a report whose model was built.
fn mg004(r: &Report) -> Vec<&Value> {
    assert!(
        code(r, "VS100").is_empty() && code(r, "VS110").is_empty(),
        "not built: {:?}",
        r.diagnostics
    );
    code(r, "MG004")
}

/// The counts of the MG004 of a sheet whose groups all have a section.
fn counts(dir: &Path, sheet: &Sheet, groups: &[&str]) -> Vec<u64> {
    std::fs::write(dir.join("m.msh"), sheet.msh(groups)).unwrap();
    let sections: Vec<(&str, &str)> = groups.iter().map(|g| (*g, HOMOGENEOUS)).collect();
    let r = report(&case("m.msh", "", &sections), dir, dir);
    mg004(&r)
        .iter()
        .map(|d| d["misoriented_edges"].as_u64().unwrap())
        .collect()
}

fn snapshot(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let files = std::fs::read_dir(dir).unwrap().flatten().map(|e| e.path());
    files.map(|p| (p.clone(), std::fs::read(&p).unwrap())).collect()
}

// ----------------------------------------------------------------------------------------------------------- the seeds

#[test]
fn s1_w1_seeded_sets_give_the_counts_of_the_hand() {
    let dir = folder("s1");
    let skin = |flip: fn(usize, usize) -> bool| grid(4, 3, |_, _| 0, flip);
    let mut triangles = Sheet::default();
    for k in 0..12 {
        let (i, j) = (k % 4, k / 4);
        let c = cell(i, j);
        // The lower triangle of the cell (1, 1) has its three edges inside the set.
        triangles.shell(0, &[c[0], c[1], c[2]], (i, j) == (1, 1));
        triangles.shell(0, &[c[0], c[2], c[3]], false);
    }
    let mut missed = 0;
    for (name, sheet, want) in [
        ("inner quadrilateral", skin(|i, j| (i, j) == (1, 1)), 4),
        ("corner", skin(|i, j| (i, j) == (0, 0)), 2),
        ("two neighbours", skin(|i, j| j == 1 && (i == 1 || i == 2)), 6),
        ("two columns", skin(|i, _| i < 2), 3),
        ("inner triangle", triangles, 3),
    ] {
        std::fs::write(dir.join("m.msh"), sheet.msh(&["skin"])).unwrap();
        let text = case("m.msh", "", &[("skin", HOMOGENEOUS)]);
        std::fs::write(dir.join("case.toml"), &text).unwrap();
        let before = snapshot(&dir);
        let r = report(&text, &dir, &dir);
        let same = before == snapshot(&dir);
        let got: Vec<u64> = mg004(&r)
            .iter()
            .map(|d| d["misoriented_edges"].as_u64().unwrap())
            .collect();
        println!("S1 {name}: {got:?} (one with {want}); W1 files unchanged: {same}");
        missed += usize::from(got != [want] || !same);
    }
    assert_eq!(missed, 0, "S1, W1");
}

#[test]
fn s2_random_flips_against_a_count_over_the_flips() {
    let dir = folder("s2");
    let (nx, ny) = (6usize, 5usize);
    let mut state = 20_261_222u64;
    let mut coin = || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (state >> 40) % 2 == 1
    };
    let mut equal = 0;
    let mut total = 0;
    for _ in 0..20 {
        let mut sheet = Sheet::default();
        // Per cell: the flips of the shells at its lower, right, upper and left edge.
        let mut at = Vec::new();
        let mut want = 0u64;
        for k in 0..nx * ny {
            let c = cell(k % nx, k / nx);
            if coin() {
                let f = coin();
                sheet.shell(0, &c, f);
                at.push([f; 4]);
            } else {
                let (f, g) = (coin(), coin());
                sheet.shell(0, &[c[0], c[1], c[2]], f);
                sheet.shell(0, &[c[0], c[2], c[3]], g);
                want += u64::from(f != g);
                at.push([f, f, g, g]);
            }
        }
        for k in 0..nx * ny {
            if k % nx + 1 < nx {
                want += u64::from(at[k][1] != at[k + 1][3]);
            }
            if k + nx < nx * ny {
                want += u64::from(at[k][2] != at[k + nx][0]);
            }
        }
        let got: u64 = counts(&dir, &sheet, &["skin"]).iter().sum();
        equal += usize::from(got == want);
        total += want;
    }
    println!("S2: {equal} of 20 equal, {total} edges in all");
    assert!(equal == 20 && total > 0, "S2");
}

#[test]
fn s3_the_diagnostic_is_at_the_set() {
    let dir = folder("s3");
    let sheet = grid(4, 3, |_, _| 0, |i, j| (i, j) == (1, 1));
    std::fs::write(dir.join("m.msh"), sheet.msh(&["skin"])).unwrap();
    let text = case("m.msh", "", &[("skin", HOMOGENEOUS)]);
    let r = report(&text, &dir, &dir);
    let found = mg004(&r);
    println!("S3: {found:?}");
    assert_eq!(found.len(), 1, "S3");
    let d = found[0];
    let line = text.lines().position(|l| l.starts_with("element_set")).unwrap() + 1;
    assert_eq!(d["severity"], "error");
    assert_eq!(d["check"], "topology");
    assert_eq!(d["path"], "shell_sections.s_skin.element_set");
    assert_eq!(d["line"], line);
    assert_eq!(d["region"], "skin");
    assert_eq!(d["misoriented_edges"], 4);
    let options = SolidImportOptions {
        shell_groups: vec!["skin".into()],
    };
    let mesh = read_file(dir.join("m.msh"), &options).unwrap().0;
    let place = |v: &Value| mesh.nodes()[v.as_u64().unwrap() as usize];
    let corners = cell(1, 1);
    let edges = d["edges"].as_array().unwrap();
    assert_eq!(edges.len(), 4);
    for e in edges {
        let (p, q) = (place(&e[0]), place(&e[1]));
        let length = (p[0] - q[0]).abs() + (p[1] - q[1]).abs();
        assert!(corners.contains(&p) && corners.contains(&q) && length == 1.0, "S3 {e}");
    }
    assert_eq!(page(&r, "case.toml", 0, 10, 100_000)["ok"], false);
}

#[test]
fn s4_layups_and_native_files_too() {
    let dir = folder("s4");
    let sheet = grid(4, 3, |_, _| 0, |i, j| (i, j) == (1, 1));
    std::fs::write(dir.join("m.msh"), sheet.msh(&["skin"])).unwrap();
    let options = SolidImportOptions {
        shell_groups: vec!["skin".into()],
    };
    let native = NativeMesh {
        solid: Some(read_file(dir.join("m.msh"), &options).unwrap().0),
        ..Default::default()
    };
    write_file(dir.join("m.rcfdmesh"), &native).unwrap();
    for (name, file, body) in [("layup", "m.msh", LAYUP), ("native file", "m.rcfdmesh", HOMOGENEOUS)] {
        let r = report(&case(file, "", &[("skin", body)]), &dir, &dir);
        let found = mg004(&r);
        println!("S4 {name}: {found:?}");
        assert_eq!(found.len(), 1, "S4 {name}");
        assert_eq!(found[0]["misoriented_edges"], 4, "S4 {name}");
        let plies = found[0]["message"].as_str().unwrap().contains("plies");
        assert_eq!(plies, name == "layup", "S4 {name}");
    }
}

// ------------------------------------------------------------------------------------------------- the legitimate meshes

#[test]
fn l1_l2_free_edges_junctions_and_parts_are_not_counted() {
    let dir = folder("l1");
    let mut parts = grid(2, 2, |_, _| 0, |_, _| false);
    for c in [cell(5, 0), cell(6, 0)] {
        parts.shell(0, &c, true);
    }
    let mut closed = Sheet::default();
    let p = |i: usize| [(i & 1) as f64, (i >> 1 & 1) as f64, (i >> 2) as f64];
    for f in [
        [0, 2, 3, 1],
        [4, 5, 7, 6],
        [0, 1, 5, 4],
        [2, 6, 7, 3],
        [0, 4, 6, 2],
        [1, 3, 7, 5],
    ] {
        closed.shell(0, &f.map(p), false);
    }
    let mut met = 0;
    for (name, sheet, groups) in [
        ("grid", grid(4, 3, |_, _| 0, |_, _| false), &["skin"][..]),
        ("every cell flipped", grid(4, 3, |_, _| 0, |_, _| true), &["skin"]),
        ("T", junction(false, |_, _| false), &["skin"]),
        ("T, the sheet flipped", junction(true, |_, _| false), &["skin"]),
        ("two parts", parts, &["skin"]),
        ("closed box", closed, &["skin"]),
        (
            "two sections",
            grid(4, 3, |i, _| usize::from(i >= 2), |i, _| i >= 2),
            &["skin", "tip"],
        ),
    ] {
        let got = counts(&dir, &sheet, groups);
        println!("L1 {name}: {got:?} (none)");
        met += usize::from(got.is_empty());
    }
    // The flipped cell lies in `tip`, which the case leaves out.
    let sheet = grid(4, 3, |i, _| usize::from(i >= 2), |i, j| (i, j) == (2, 1));
    let both = counts(&dir, &sheet, &["skin", "tip"]);
    let sections = [("skin", HOMOGENEOUS), ("tip", HOMOGENEOUS)];
    let r = report(&case("m.msh", "excluded_sets = [\"tip\"]\n", &sections), &dir, &dir);
    println!("L1 excluded set: {:?} (none), with it {both:?}", mg004(&r));
    met += usize::from(mg004(&r).is_empty() && both == [3]);
    let l2 = counts(&dir, &junction(false, |i, j| (i, j) == (1, 1)), &["skin"]);
    println!("L1 {met} of 8; L2 {l2:?} (one with 3)");
    assert_eq!(met, 8, "L1");
    assert_eq!(l2, [3], "L2");
}

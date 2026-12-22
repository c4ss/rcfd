//! F-1041 (ADR 1293, row B1): the bytes of the report and the `.vtu` of four static cases with shell sections and without the keys
//! of F-1041. The digests were recorded from a build of the base commit 98f992842, before F-1041.

use rcfd_api::solid_case::run_solid_case_any;
use rcfd_core::vec3::Vec3;

fn fnv(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

/// An element of a `.msh` file: Gmsh type, physical group (from 1), nodes (from 0).
type Element = (u8, usize, Vec<usize>);

/// A Gmsh 2.2 file with the physical groups `(dimension, name)`.
fn msh(groups: &[(u8, &str)], nodes: &[Vec3], elements: &[Element]) -> String {
    let mut s = format!(
        "$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n{}\n",
        groups.len()
    );
    for (i, (d, name)) in groups.iter().enumerate() {
        s += &format!("{d} {} \"{name}\"\n", i + 1);
    }
    s += &format!("$EndPhysicalNames\n$Nodes\n{}\n", nodes.len());
    for (i, p) in nodes.iter().enumerate() {
        s += &format!("{} {:?} {:?} {:?}\n", i + 1, p[0], p[1], p[2]);
    }
    s += &format!("$EndNodes\n$Elements\n{}\n", elements.len());
    for (i, (kind, group, ids)) in elements.iter().enumerate() {
        let ids: Vec<String> = ids.iter().map(|n| (n + 1).to_string()).collect();
        s += &format!("{} {kind} 2 {group} {group} {}\n", i + 1, ids.join(" "));
    }
    s + "$EndElements\n"
}

/// A grid of `nx x ny` quadrilaterals on `[x0, x0 + a] x [y0, y0 + b]` with the height `z(x)`.
fn grid(
    (x0, a, nx): (f64, f64, usize),
    (y0, b, ny): (f64, f64, usize),
    z: fn(f64) -> f64,
) -> (Vec<Vec3>, Vec<Vec<usize>>) {
    let id = |i: usize, j: usize| j * (nx + 1) + i;
    let mut nodes = Vec::new();
    for j in 0..=ny {
        for i in 0..=nx {
            let x = x0 + a * i as f64 / nx as f64;
            nodes.push([x, y0 + b * j as f64 / ny as f64, z(x)]);
        }
    }
    let cells =
        (0..ny).flat_map(|j| (0..nx).map(move |i| vec![id(i, j), id(i + 1, j), id(i + 1, j + 1), id(i, j + 1)]));
    (nodes, cells.collect())
}

/// The panel of ADR 1288; with `triangles` the cells of `tip` are cut in two.
fn panel(triangles: bool) -> String {
    let (nodes, cells) = grid((0.0, 1.0, 8), (0.0, 0.5, 4), |x| 0.1 * x * x);
    let mut elements = Vec::new();
    for c in cells {
        let tip = nodes[c[0]][0] > 0.49;
        if tip && triangles {
            elements.push((2, 2, vec![c[0], c[1], c[2]]));
            elements.push((2, 2, vec![c[0], c[2], c[3]]));
        } else {
            elements.push((3, 1 + usize::from(tip), c));
        }
    }
    msh(&[(2, "skin"), (2, "tip")], &nodes, &elements)
}

/// A plate `[0, 1]^2` of 2 x 2 quadrilaterals at z = 0 (`plate`) and a box of 4 x 1 x 1 hexahedra from z = 1 (`box`), apart.
fn plate_and_box() -> String {
    let (mut nodes, mut cells, mut n) = (String::new(), String::new(), 0);
    let mut put = |x: f64, y: f64, z: f64| {
        n += 1;
        nodes += &format!("{n} {x:?} {y:?} {z:?}\n");
    };
    for j in 0..3 {
        for i in 0..3 {
            put(0.5 * i as f64, 0.5 * j as f64, 0.0);
        }
    }
    for i in 0..5 {
        for (y, z) in [(0.0, 1.0), (1.0, 1.0), (1.0, 2.0), (0.0, 2.0)] {
            put(0.25 * i as f64, y, z);
        }
    }
    for (e, a) in [1, 2, 4, 5].into_iter().enumerate() {
        cells += &format!("{} 3 2 1 1 {a} {} {} {}\n", e + 1, a + 1, a + 4, a + 3);
    }
    for i in 0..4 {
        let ids: Vec<String> = (10 + 4 * i..18 + 4 * i).map(|k| k.to_string()).collect();
        cells += &format!("{} 5 2 2 2 {}\n", i + 5, ids.join(" "));
    }
    format!("$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n2\n2 1 \"plate\"\n3 2 \"box\"\n$EndPhysicalNames\n$Nodes\n29\n{nodes}$EndNodes\n$Elements\n8\n{cells}$EndElements\n")
}

fn sheet(name: &str, x: (f64, f64, usize), y: (f64, f64, usize)) -> String {
    let (nodes, cells) = grid(x, y, |_| 0.0);
    let elements: Vec<Element> = cells.into_iter().map(|c| (3, 1, c)).collect();
    msh(&[(2, name)], &nodes, &elements)
}

fn mesh_table(file: &str) -> String {
    format!("[mesh]\nsource = \"file\"\nfile = \"{file}\"\n")
}

const STEEL: &str = "\n[materials.steel]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\ndensity = 7850.0\n";
const ALUMINIUM: &str = "\n[materials.aluminium]\nyoungs_modulus = 7.0e10\npoisson_ratio = 0.33\ndensity = 2700.0\n";
const PLY: &str = "\n[orthotropic_materials.ud]\nyoungs_moduli = [10.0e9, 4.0e9, 4.0e9]\npoisson_ratios = [0.35, 0.35, 0.45]\nshear_moduli = [1.6e9, 1.6e9, 1.4e9]\ndensity = 1400.0\nexpansion = [2.0e-5, 6.0e-5, 6.0e-5]\n";
const ROOT: &str = "\n[node_sets.root]\nbox_min = [-1.0e-6, -9.0, -9.0]\nbox_max = [1.0e-6, 9.0, 9.0]\n\n[constraints.root]\nset = \"root\"\ncomponents = [\"x\", \"y\", \"z\"]\nrotations = [\"x\", \"y\", \"z\"]\n";
const EDGE: &str = "\n[node_sets.edge]\nbox_min = [0.999999, -9.0, -9.0]\nbox_max = [1.000001, 9.0, 9.0]\n";
const GRAVITY: &str = "\n[loads.gravity]\nkind = \"gravity\"\nacceleration = [1.0, -2.0, -9.81]\n";
const SPIN: &str =
    "\n[loads.spin]\nkind = \"centrifugal\"\naxis = [0.2, 0.3, 1.0]\norigin = [0.1, 0.05, -0.1]\nspeed = 20.0\n";
const PULL: &str = "\n[loads.pull]\nkind = \"nodal_force\"\nset = \"edge\"\nforce = [5.0, -3.0, 20.0]\n";
const ORIENTATION: &str = "orientation = [1.0, 1.0, 0.0]\n";

fn thick(name: &str, set: &str, t: &str, material: &str) -> String {
    format!("\n[shell_sections.{name}]\nelement_set = \"{set}\"\nthickness = {t}\nmaterial = \"{material}\"\n")
}

/// The model part of the case of a panel: mesh, materials, sections and the held root.
fn panel_case(layup: bool) -> String {
    let (file, skin) = if layup {
        let ply = |m: &str, a: f64| format!("  {{ material = \"{m}\", thickness = \"2 mm\", angle = {a:?} }},\n");
        let plies = ply("ud", 0.0) + &ply("ud", 30.0) + &ply("aluminium", -45.0) + &ply("ud", 90.0);
        let skin = format!("\n[shell_sections.a]\nelement_set = \"skin\"\nplies = [\n{plies}]\n{ORIENTATION}");
        ("p.msh", PLY.to_string() + &skin)
    } else {
        ("t.msh", thick("a", "skin", "\"8 mm\"", "steel"))
    };
    let steel = if layup { "" } else { STEEL };
    mesh_table(file) + steel + ALUMINIUM + &skin + &thick("b", "tip", "0.005", "aluminium") + ROOT + EDGE
}

const OMEGA0: f64 = 535.0652;

fn strip_case(more: &str, load: &str) -> String {
    let ply = |a: f64| format!("  {{ material = \"ud\", thickness = 0.0005, angle = {a:?} }},\n");
    let plies = ply(0.0) + &ply(90.0) + &ply(90.0) + &ply(0.0);
    mesh_table("strip.msh")
        + PLY
        + &format!("\n[shell_sections.strip]\nelement_set = \"strip\"\n{more}plies = [\n{plies}]\n")
        + ROOT
        + "\n[constraints.twist]\nset = \"strip\"\nrotations = [\"x\"]\n"
        + &format!("\n[loads.spin]\nkind = \"centrifugal\"\naxis = [0.0, 0.0, 1.0]\nspeed = {OMEGA0:?}\n{load}")
}

/// The plate, a layup with `keys` in its section, and the box beside it, apart, each held at x = 0.
fn box_case(keys: &str) -> String {
    let ply = |a: f64| format!("  {{ material = \"ud\", thickness = 0.005, angle = {a:?} }},\n");
    let mut s = mesh_table("box.msh") + PLY;
    s += "\n[materials.of_box]\nelement_set = \"box\"\nyoungs_modulus = 1.0e9\npoisson_ratio = 0.3\ndensity = 1000.0\n";
    s += &format!(
        "\n[shell_sections.a]\nelement_set = \"plate\"\n{keys}plies = [\n{}{}]\n",
        ply(0.0),
        ply(90.0)
    );
    for (name, lo, hi, more) in [
        ("root", -0.5, 0.5, "rotations = [\"x\", \"y\", \"z\"]\n"),
        ("foot", 0.5, 9.0, ""),
    ] {
        s += &format!("\n[node_sets.{name}]\nbox_min = [-1.0e-6, -9.0, {lo:?}]\nbox_max = [1.0e-6, 9.0, {hi:?}]\n");
        s += &format!("\n[constraints.{name}]\nset = \"{name}\"\ncomponents = [\"x\", \"y\", \"z\"]\n{more}");
    }
    s + GRAVITY
}

/// Case, digest of the `.vtu`, digest of the report without the paths of its output files.
const DIGESTS: [(&str, u64, u64); 4] = [
    ("t", 0xc194_d2fe_4106_8a1d, 0x369b_7878_36c4_1277),
    ("p", 0x1fcd_e4f4_9683_2896, 0x4e65_b9f2_d20d_3af8),
    ("strip", 0x95c8_579c_0df7_f4ac, 0x53de_b8ec_6364_9118),
    ("box", 0x7ef9_78f0_248f_4f5f, 0x8e1e_aa8f_304a_4832),
];

/// The same with the whole report, as recorded for run 1.
const RUN_1: [(&str, u64, u64); 4] = [
    ("t", 0xc194_d2fe_4106_8a1d, 0x9700_923f_ea3d_266d),
    ("p", 0x1fcd_e4f4_9683_2896, 0xb2d5_7af7_182b_77ba),
    ("strip", 0x95c8_579c_0df7_f4ac, 0xa6fc_0500_fd79_2f56),
    ("box", 0x7ef9_78f0_248f_4f5f, 0xeaf1_1f12_4512_261e),
];

/// The digests of the four cases, the report by `of_report`; fails naming the cases with others than `digests`.
fn compare(tag: &str, digests: &[(&str, u64, u64)], of_report: fn(&str) -> u64) {
    let dir =
        std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("f1041_bits_{tag}_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut other = Vec::new();
    for (name, vtu, report) in digests.iter().copied() {
        let (mesh, case) = match name {
            "t" => (panel(true), panel_case(false) + GRAVITY + SPIN + PULL),
            "p" => (panel(false), panel_case(true) + GRAVITY + SPIN + PULL),
            "strip" => (sheet("strip", (0.0, 0.1, 40), (-0.01, 0.02, 4)), strip_case("", "")),
            _ => (plate_and_box(), box_case("")),
        };
        std::fs::write(dir.join(format!("{name}.msh")), mesh).unwrap();
        let path = dir.join(format!("{name}.toml"));
        let output = "\n[output]\nvtu = \"out.vtu\"\nreport = \"out.json\"\n";
        std::fs::write(&path, case + output).unwrap();
        run_solid_case_any(&path, None).unwrap();
        let read = |f: &str| std::fs::read_to_string(dir.join(f)).unwrap();
        let got = (fnv(read("out.vtu").as_bytes()), of_report(&read("out.json")));
        println!("(\"{name}\", 0x{:016x}, 0x{:016x}),", got.0, got.1);
        if got != (vtu, report) {
            other.push(name);
        }
    }
    assert!(other.is_empty(), "other bytes: {other:?}");
}

/// The digest of a report without the lines of the paths of its output files, which hold the folder of the run.
fn without_paths(report: &str) -> u64 {
    let kept: Vec<&str> = report
        .lines()
        .filter(|l| !l.contains("out.json") && !l.contains("out.vtu"))
        .collect();
    assert_eq!(kept.len() + 2, report.lines().count());
    fnv(kept.join("\n").as_bytes())
}

#[test]
fn b1_the_bytes_without_the_keys() {
    compare("b1", &DIGESTS, without_paths);
}

/// B1 as first written (amendment 2): the digests of the whole reports, which hold the folder of the run.
#[test]
#[ignore = "ADR 1293 amendment 2: the record of run 1 of B1; the report states paths with the process id"]
fn b1_run_1_with_the_paths() {
    compare("run1", &RUN_1, |r| fnv(r.as_bytes()));
}

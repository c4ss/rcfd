//! ADR 1153, F-1160: the solid case key `mesh.prisms` reads a Gmsh file through `gmsh_solid::read_file_with_prisms`.
//!
//! Rows C1, C2, C3, B1 and R1 of the registration. The prism files are written at run time into `CARGO_TARGET_TMPDIR`
//! (Gmsh 2.2 ASCII, the layout of `prism_box` of ADR 1000: each square of the (x, y) grid split by its diagonal from its
//! lowest corner, swept through z); the Hex8 file is `crates/rcfd-io/tests/data/exodus_cantilever_hex8.msh`. Each test
//! prints its numbers and `met` or `MISSED` per row before its one assertion.

use rcfd_api::case::Diagnostic;
use rcfd_api::solid_case::{self, SolidCase, SolidOutcome, SolidRun};
use rcfd_io::gmsh_solid::{read_file_with_prisms, SolidImportOptions};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

const L: f64 = 10.0;
const P: f64 = 1e-3;

fn row(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

fn messages(d: &[Diagnostic]) -> String {
    d.iter()
        .map(|x| format!("{}: {}", x.path, x.message))
        .collect::<Vec<_>>()
        .join("; ")
}

fn data() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../rcfd-io/tests/data")
}

fn tmp() -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
}

/// Writes the cantilever `[0, L] x [0, 1] x [0, 1]` of `n` cells as prisms (6 or 15 nodes) and returns its file name;
/// `who` (the test) keeps the files of tests that run at once apart.
fn prism_file(who: &str, n: [usize; 3], quadratic: bool) -> String {
    let name = format!(
        "f1160_{who}_{}_{}x{}x{}.msh",
        if quadratic { "wedge15" } else { "wedge6" },
        n[0],
        n[1],
        n[2]
    );
    let size = [L, 1.0, 1.0];
    let tag = |i: usize, j: usize, k: usize| 1 + i + (n[0] + 1) * (j + (n[1] + 1) * k);
    let mut nodes: Vec<[f64; 3]> = Vec::new();
    for k in 0..=n[2] {
        for j in 0..=n[1] {
            for i in 0..=n[0] {
                nodes.push([
                    size[0] * i as f64 / n[0] as f64,
                    size[1] * j as f64 / n[1] as f64,
                    size[2] * k as f64 / n[2] as f64,
                ]);
            }
        }
    }
    let mut cells = Vec::new();
    for k in 0..n[2] {
        for j in 0..n[1] {
            for i in 0..n[0] {
                for tri in [
                    [(i, j), (i + 1, j), (i + 1, j + 1)],
                    [(i, j), (i + 1, j + 1), (i, j + 1)],
                ] {
                    let mut c: Vec<usize> = tri.iter().map(|&(a, b)| tag(a, b, k)).collect();
                    c.extend(tri.iter().map(|&(a, b)| tag(a, b, k + 1)));
                    cells.push(c);
                }
            }
        }
    }
    // Mid-edge nodes at 0.5 (a + b), one per edge, numbered after the corners.
    let mut mids: std::collections::BTreeMap<(usize, usize), usize> = Default::default();
    let mut mid = |a: usize, b: usize, nodes: &mut Vec<[f64; 3]>| -> usize {
        let key = (a.min(b), a.max(b));
        *mids.entry(key).or_insert_with(|| {
            let (p, q) = (nodes[key.0 - 1], nodes[key.1 - 1]);
            nodes.push([0.5 * (p[0] + q[0]), 0.5 * (p[1] + q[1]), 0.5 * (p[2] + q[2])]);
            nodes.len()
        })
    };
    let mut elems: Vec<(u32, u32, Vec<usize>)> = Vec::new();
    let mut faces: Vec<(u32, Vec<usize>)> = Vec::new();
    for c in &cells {
        for (a, b) in [(0, 1), (1, 2), (2, 0)] {
            let face = vec![c[a], c[b], c[b + 3], c[a + 3]];
            for (phys, x) in [(2, 0.0), (3, L)] {
                if face.iter().all(|&t| nodes[t - 1][0] == x) {
                    faces.push((phys, face.clone()));
                }
            }
        }
    }
    for c in &cells {
        let mut e = c.clone();
        if quadratic {
            for (a, b) in [(0, 1), (1, 2), (2, 0), (3, 4), (4, 5), (5, 3), (0, 3), (1, 4), (2, 5)] {
                e.push(mid(c[a], c[b], &mut nodes));
            }
        }
        elems.push((if quadratic { 18 } else { 6 }, 1, e));
    }
    for (phys, f) in &faces {
        let mut e = f.clone();
        if quadratic {
            for i in 0..4 {
                e.push(mid(f[i], f[(i + 1) % 4], &mut nodes));
            }
        }
        elems.push((if quadratic { 16 } else { 3 }, *phys, e));
    }
    let mut s = String::from(
        "$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n3\n3 1 \"solid\"\n2 2 \"xmin\"\n2 3 \"xmax\"\n\
         $EndPhysicalNames\n$Nodes\n",
    );
    writeln!(s, "{}", nodes.len()).unwrap();
    for (i, p) in nodes.iter().enumerate() {
        writeln!(s, "{} {:?} {:?} {:?}", i + 1, p[0], p[1], p[2]).unwrap();
    }
    writeln!(s, "$EndNodes\n$Elements\n{}", elems.len()).unwrap();
    for (i, (ty, phys, e)) in elems.iter().enumerate() {
        let tags: Vec<String> = e.iter().map(usize::to_string).collect();
        writeln!(s, "{} {ty} 2 {phys} {phys} {}", i + 1, tags.join(" ")).unwrap();
    }
    s.push_str("$EndElements\n");
    std::fs::write(tmp().join(&name), s).unwrap();
    name
}

/// The cantilever case of ADR 1000 W6 on `file`, with `extra` lines in `[mesh]`.
fn cantilever(file: &str, extra: &str) -> String {
    format!(
        r#"title = "F-1160 cantilever of ADR 1000 W6"

[mesh]
source = "file"
file = "{file}"
{extra}

[materials.m]
element_set = "all"
youngs_modulus = 1.0
poisson_ratio = 0.0
density = 1.0

[constraints.root]
set = "xmin"
components = ["x", "y", "z"]

[loads.tip]
kind = "traction"
set = "xmax"
traction = [0.0, 0.0, {P:?}]

[analysis]
type = "static"

[solver]
method = "direct"
"#
    )
}

/// `cantilever_hex8.toml` (ADR 0438) as in `calculix_solid_f1037.rs`, its node sets by box, `extra` lines in `[mesh]`.
fn hex8_case(file: &str, extra: &str) -> String {
    format!(
        r#"title = "cantilever L/h = 20, Hex8 20 x 2 x 2 from a file"

[mesh]
source = "file"
file = "{file}"
{extra}

[node_sets.root_n0]
box_min = [-1e-9, -1e-9, 0.049999999]
box_max = [1e-9, 1e-9, 0.050000001]

[node_sets.root_n1]
box_min = [-1e-9, 0.099999999, 0.049999999]
box_max = [1e-9, 0.100000001, 0.050000001]

[materials.steel]
element_set = "all"
youngs_modulus = 2.0e11
poisson_ratio = 0.3
density = 7850.0

[constraints.root_n0]
set = "root_n0"
components = ["y", "z"]

[constraints.root_n1]
set = "root_n1"
components = ["z"]

[constraints.root_x]
set = "xmin"
components = ["x"]

[loads.tip]
kind = "traction"
set = "xmax"
traction = [0.0, 0.0, -1.0e5]

[analysis]
type = "static"

[solver]
method = "direct"
"#
    )
}

fn run_in(text: &str, base: &Path) -> Result<SolidRun, String> {
    let setup = SolidCase::parse_toml_in(text, base)
        .and_then(|c| c.build())
        .map_err(|e| messages(&e))?;
    solid_case::run(setup).map_err(|e| messages(&e))
}

fn displacements(r: &SolidRun) -> Vec<f64> {
    match &r.outcome {
        SolidOutcome::Static { result, .. } => result.displacement_values().to_vec(),
        SolidOutcome::Modal(_) => Vec::new(),
    }
}

/// The number of values that differ in their bits (a length mismatch counts every value).
fn differing(a: &[f64], b: &[f64]) -> usize {
    if a.len() != b.len() {
        return a.len().max(b.len());
    }
    a.iter().zip(b).filter(|(x, y)| x.to_bits() != y.to_bits()).count()
}

#[test]
fn c1_key_reads_through_read_file_with_prisms() {
    let mut ok = true;
    for (n, quad) in [([80, 2, 4], false), ([20, 1, 2], true)] {
        let file = prism_file("c1", n, quad);
        let built = SolidCase::parse_toml_in(&cantilever(&file, "prisms = true"), &tmp()).and_then(|c| c.build());
        let want = read_file_with_prisms(tmp().join(&file), &SolidImportOptions::default());
        let met = match (&built, &want) {
            (Ok(s), Ok((m, _))) => s.model.mesh() == m,
            _ => false,
        };
        ok &= met;
        println!(
            "C1 {file}: case {}, read_file_with_prisms {}: meshes equal {met}: {}",
            built
                .as_ref()
                .map_or_else(|e| messages(e), |s| format!("{} elements", s.model.mesh().n_elements())),
            want.as_ref()
                .map_or_else(|e| e.to_string(), |(m, _)| format!("{} elements", m.n_elements())),
            row(met)
        );
    }
    assert!(ok, "C1 missed");
}

#[test]
fn c2_cantilever_of_adr_1000_w6() {
    let (b, h, e_mod) = (1.0, 1.0, 1.0);
    let g = e_mod / 2.0;
    let i = b * h * h * h / 12.0;
    let beam = P * L * L * L / (3.0 * e_mod * i) + P * L / (5.0 / 6.0 * g * b * h);
    println!("C2: Timoshenko tip deflection {beam:.6}");
    let mut ok = true;
    for (n, quad, limit) in [([20, 1, 2], true, 2e-2), ([80, 2, 4], false, 5e-2)] {
        let file = prism_file("c2", n, quad);
        match run_in(&cantilever(&file, "prisms = true"), &tmp()) {
            Ok(r) => {
                let mesh = r.setup.model.mesh();
                let tip = mesh.surface_set_nodes("xmax").unwrap_or_default();
                let SolidOutcome::Static { result, .. } = &r.outcome else {
                    panic!("static expected")
                };
                let uz = tip.iter().map(|&v| result.displacement(v)[2]).sum::<f64>() / tip.len().max(1) as f64;
                let rel = (uz - beam).abs() / beam;
                let met = !tip.is_empty() && rel <= limit;
                ok &= met;
                println!(
                    "C2 {file}: {} elements, {} tip nodes, mean tip u_z {uz:.6}, relative {rel:.3e} (limit {limit:e}): {}",
                    mesh.n_elements(),
                    tip.len(),
                    row(met)
                );
            }
            Err(e) => {
                ok = false;
                println!("C2 {file}: did not run: {e}: MISSED");
            }
        }
    }
    assert!(ok, "C2 missed");
}

#[test]
fn c3_linear_file_reads_the_same_with_the_key() {
    let file = "exodus_cantilever_hex8.msh";
    let a = run_in(&hex8_case(file, ""), &data()).map(|r| displacements(&r));
    let b = run_in(&hex8_case(file, "prisms = true"), &data()).map(|r| displacements(&r));
    let (ok, what) = match (&a, &b) {
        (Ok(a), Ok(b)) => {
            let d = differing(a, b);
            (
                !a.is_empty() && d == 0,
                format!("{} values, {d} differing (limit 0)", a.len()),
            )
        }
        _ => (false, format!("did not run: {:?} {:?}", a.err(), b.err())),
    };
    println!(
        "C3 {file} with prisms = true against without the key: {what}: {}",
        row(ok)
    );
    assert!(ok, "C3 missed");
}

#[test]
fn b1_without_the_key_the_old_path() {
    let file = "exodus_cantilever_hex8.msh";
    let a = run_in(&hex8_case(file, ""), &data()).map(|r| displacements(&r));
    let b = run_in(&hex8_case(file, "prisms = false"), &data()).map(|r| displacements(&r));
    let (m1, what) = match (&a, &b) {
        (Ok(a), Ok(b)) => {
            let d = differing(a, b);
            (
                !a.is_empty() && d == 0,
                format!("{} values, {d} differing (limit 0)", a.len()),
            )
        }
        _ => (false, format!("did not run: {:?} {:?}", a.err(), b.err())),
    };
    println!(
        "B1 {file} with prisms = false against without the key: {what}: {}",
        row(m1)
    );
    let w6 = prism_file("b1", [80, 2, 4], false);
    let n1 = run_in(&cantilever(&w6, ""), &tmp()).map(|_| ());
    let m = n1.err().unwrap_or_else(|| "ran, not refused".into());
    let m2 = m.starts_with("mesh.file:") && m.contains("cell 0: a prism (5 faces) is not converted");
    println!("B1 N1 {w6} without the key: \"{m}\": {}", row(m2));
    assert!(m1 && m2, "B1 missed");
}

#[test]
fn r1_refusals_of_the_key() {
    let w6 = prism_file("r1", [80, 2, 4], false);
    let (t, d) = (tmp(), data());
    let box_case = cantilever("unused.msh", "prisms = true").replace(
        "source = \"file\"\nfile = \"unused.msh\"",
        "source = \"generator\"\nlengths = [10.0, 1.0, 1.0]\ndivisions = [10, 1, 1]",
    );
    let rows: [(&str, String, &PathBuf, &str, &str); 4] = [
        (
            "prisms = \"yes\"",
            cantilever(&w6, "prisms = \"yes\""),
            &t,
            "mesh.prisms:",
            "true or false",
        ),
        (
            "box generator",
            box_case,
            &t,
            "mesh.prisms:",
            "applies to source = file",
        ),
        (
            "calculix_cantilever_hex8.inp",
            hex8_case("calculix_cantilever_hex8.inp", "prisms = true"),
            &d,
            "mesh.prisms:",
            "applies to a Gmsh .msh file",
        ),
        (
            "N2 quadratic = true on the Wedge6 file",
            cantilever(&w6, "prisms = true\nquadratic = true"),
            &t,
            "mesh.quadratic:",
            "",
        ),
    ];
    let mut n = 0;
    for (what, text, base, path, words) in &rows {
        let m = run_in(text, base).err().unwrap_or_else(|| "ran, not refused".into());
        let met = m.contains(path) && m.contains(words);
        n += usize::from(met);
        println!("R1 {what}: \"{m}\": {}", row(met));
    }
    println!("R1: {n} of 4 refused with their words (limit 4 of 4): {}", row(n == 4));
    assert_eq!(n, 4, "R1 missed");
}

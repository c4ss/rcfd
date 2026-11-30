//! ADR 0951, F-1036: a solid case reads an Exodus II mesh (`mesh.file` with the extension `.exo` or `.e`).
//!
//! Rows S1 and S2 of the registration. The meshes are the samples of `crates/rcfd-io/tests/data` written by
//! `gen_exodus_samples.py` (ADR 0951 D9), each with its Gmsh twin. Each test prints its numbers and `met` or `MISSED` per row
//! before its one assertion.

use rcfd_api::case::Diagnostic;
use rcfd_api::solid_case::{self, SolidCase, SolidOutcome};
use std::path::{Path, PathBuf};

fn data() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../rcfd-io/tests/data")
}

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

/// `cantilever_hex8.toml` (ADR 0438) without `[output]`, its mesh the file `file`; the node sets by box when `boxes`.
fn cantilever(file: &str, boxes: bool) -> String {
    let sets = if boxes {
        r#"
[node_sets.root_n0]
box_min = [-1e-9, -1e-9, 0.049999999]
box_max = [1e-9, 1e-9, 0.050000001]

[node_sets.root_n1]
box_min = [-1e-9, 0.099999999, 0.049999999]
box_max = [1e-9, 0.100000001, 0.050000001]
"#
    } else {
        ""
    };
    format!(
        r#"title = "cantilever L/h = 20, Hex8 20 x 2 x 2 from a file"

[mesh]
source = "file"
file = "{file}"
{sets}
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

/// The tetrahedral sample with `xmin` clamped and `defaultFaces` loaded, quadratic (ADR 0951 S2).
fn tet_quadratic(file: &str) -> String {
    format!(
        r#"title = "two tetrahedral blocks, quadratic"

[mesh]
source = "file"
file = "{file}"
quadratic = true

[materials.steel]
element_set = "all"
youngs_modulus = 2.0e11
poisson_ratio = 0.3
density = 7850.0

[constraints.clamp]
set = "xmin"
components = ["x", "y", "z"]

[loads.push]
kind = "traction"
set = "defaultFaces"
traction = [0.0, 0.0, -1.0e3]

[analysis]
type = "static"

[solver]
method = "direct"
"#
    )
}

/// The static displacements of a case text, or its diagnostics.
fn run(text: &str) -> Result<Vec<f64>, String> {
    let setup = SolidCase::parse_toml_in(text, &data())
        .and_then(|c| c.build())
        .map_err(|e| messages(&e))?;
    let r = solid_case::run(setup).map_err(|e| messages(&e))?;
    match r.outcome {
        SolidOutcome::Static { result, .. } => Ok(result.displacement_values().to_vec()),
        SolidOutcome::Modal(_) => Err("static expected".into()),
    }
}

/// `max abs(b - a) / max abs(a)`.
fn rel_diff(a: &[f64], b: &[f64]) -> f64 {
    if a.len() != b.len() {
        return f64::INFINITY;
    }
    let scale = a.iter().fold(0.0f64, |m, x| m.max(x.abs()));
    a.iter().zip(b).fold(0.0f64, |m, (x, y)| m.max((x - y).abs())) / scale
}

#[test]
fn s1_exodus_cantilever_reproduces_gmsh() {
    let a = run(&cantilever("exodus_cantilever_hex8.msh", true)).unwrap_or_else(|e| panic!("A: {e}"));
    let tip = a.iter().fold(0.0f64, |m, x| m.max(x.abs()));
    println!("S1 A (Gmsh twin): {} displacement values, max abs {tip:e} m", a.len());
    let mut ok = !a.is_empty();
    for (id, file) in [
        ("B", "exodus_cantilever_hex8.exo"),
        ("C", "exodus_cantilever_hex8_64.e"),
    ] {
        match run(&cantilever(file, false)) {
            Ok(u) => {
                let d = rel_diff(&a, &u);
                let met = d <= 1e-12;
                ok &= met;
                println!(
                    "S1 {id} ({file}): max abs(u - u_A) / max abs(u_A) = {d:e} (limit 1e-12): {}",
                    row(met)
                );
            }
            Err(e) => {
                ok = false;
                println!("S1 {id} ({file}): did not run: {e}: MISSED");
            }
        }
    }
    assert!(ok, "S1 missed");
}

#[test]
fn s2_solid_case_refusals_keep_their_paths() {
    let mut ok = true;
    let hdf5 = run(&cantilever("exodus_netcdf4_signature.exo", false));
    let m = hdf5
        .as_ref()
        .err()
        .cloned()
        .unwrap_or_else(|| "ran, not refused".into());
    let met = m.starts_with("mesh.file:") && m.contains("ADR 0048 D7");
    ok &= met;
    println!("S2 netCDF-4 signature: \"{m}\": {}", row(met));
    let vtk = run(&cantilever("x.vtk", false));
    let m = vtk.as_ref().err().cloned().unwrap_or_else(|| "ran, not refused".into());
    let met = m == "mesh.file: 'x.vtk': only Gmsh .msh files are read";
    ok &= met;
    println!("S2 x.vtk: \"{m}\": {}", row(met));
    let e = run(&tet_quadratic("exodus_tet_two_blocks.exo"));
    let g = run(&tet_quadratic("exodus_tet_two_blocks.msh"));
    let met = match (&e, &g) {
        (Ok(ue), Ok(ug)) => {
            let d = rel_diff(ug, ue);
            println!(
                "S2 quadratic: both ran, {} values, max abs(u_exo - u_msh) / max abs(u_msh) = {d:e}",
                ue.len()
            );
            d <= 1e-12
        }
        (Err(me), Err(mg)) => {
            println!("S2 quadratic: both refused: \"{me}\" and \"{mg}\"");
            me.replace("exodus_tet_two_blocks.exo", "F") == mg.replace("exodus_tet_two_blocks.msh", "F")
        }
        _ => {
            println!("S2 quadratic: different outcomes: {e:?} and {g:?}");
            false
        }
    };
    ok &= met;
    println!("S2 quadratic, same path for the .exo and its twin: {}", row(met));
    assert!(ok, "S2 missed");
}

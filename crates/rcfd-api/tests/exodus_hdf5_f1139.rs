//! ADR 0964, F-1139: a file named `.exo` or `.e` whose first 8 bytes are the HDF5 signature (a netCDF-4 Exodus file) is
//! sent to the Exodus reader in the flow case, which refuses it naming ADR 0048 D7, instead of the Fluent HDF5 refusal.
//!
//! Rows H1, K1, K3 and K4 of the registration, on the sample `exodus_netcdf4_signature.exo` of ADR 0951 and files written
//! at run time. Each test prints its numbers and `met` or `MISSED` per row before its one assertion.

use rcfd_api::case::{Case, Diagnostic};
use rcfd_api::sim::build_mesh;
use rcfd_io::exodus::HDF5_SIGNATURE;
use rcfd_io::{calculix, exodus, native_mesh};
use rcfd_mesh::Mesh;
use std::path::{Path, PathBuf};

fn data_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../rcfd-io/tests/data")
}

fn work_dir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rcfd-f1139-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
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

/// The path as the case text names it (forward slashes), which is how the flow case's diagnostic shows it.
fn shown(path: &Path) -> String {
    path.display().to_string().replace('\\', "/")
}

fn flow_case(path: &Path, dir: &Path) -> Case {
    let file = shown(path);
    let text = format!("[mesh]\nsource = \"file\"\nfile = \"{file}\"\n");
    Case::parse_toml_in(&text, dir).unwrap_or_else(|e| panic!("{e:?}\n{text}"))
}

/// The flow case's mesh, or its diagnostics: their number and their messages as one string.
fn flow_mesh(path: &Path, dir: &Path) -> Result<Mesh, (usize, String)> {
    build_mesh(&flow_case(path, dir)).map_err(|e| (e.len(), messages(&e)))
}

fn flow_outcome(path: &Path, dir: &Path) -> Result<Mesh, String> {
    flow_mesh(path, dir).map_err(|(_, m)| m)
}

/// The old path: `read_msh_file`, its error given as the flow case's diagnostic.
fn old_path(path: &Path) -> Result<Mesh, String> {
    rcfd_io::read_msh_file(path).map_err(|e| format!("mesh.file: {}: {e}", shown(path)))
}

/// The Exodus outcome: `exodus::read_file`, its error given as the flow case's diagnostic.
fn exodus_outcome(path: &Path) -> Result<Mesh, String> {
    exodus::read_file(path).map_err(|e| format!("mesh.file: {}: {e}", shown(path)))
}

/// ADR 0964 D1, written here on its own: the extension `exo` or `e` in any letter case and the 8 bytes of the HDF5
/// signature at byte 0.
fn is_hdf5_exodus(path: &Path) -> bool {
    let ext = path
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    (ext == "exo" || ext == "e")
        && std::fs::read(path)
            .map(|b| b.starts_with(&HDF5_SIGNATURE))
            .unwrap_or(false)
}

/// ADR 0962 D1 (F-1137, merged before this work by the maintainer's answer of 2026-12-04): the extension `.inp` in any
/// letter case and `*` as the first byte that is not ASCII whitespace.
fn is_deck(path: &Path) -> bool {
    let ext = path
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    ext == "inp"
        && std::fs::read(path)
            .ok()
            .and_then(|b| b.into_iter().find(|c| !c.is_ascii_whitespace()))
            == Some(b'*')
}

fn starts_with_cdf(path: &Path) -> bool {
    std::fs::read(path).map(|b| b.starts_with(b"CDF")).unwrap_or(false)
}

/// The signature file: the 8 bytes of the HDF5 signature followed by `zeros` zero bytes.
fn signature_file(path: &Path, zeros: usize) {
    let mut b = HDF5_SIGNATURE.to_vec();
    b.extend(vec![0u8; zeros]);
    std::fs::write(path, b).unwrap();
}

/// Compare two outcomes: both read with equal topology (coordinates by their bits), equal `content_hash` and (if asked)
/// equal node sets, or both refused with the same message.
fn same_outcome(a: &Result<Mesh, String>, b: &Result<Mesh, String>, sets: bool) -> Result<String, String> {
    match (a, b) {
        (Ok(x), Ok(y)) => {
            let bits = |m: &Mesh| -> Vec<u64> { m.points().iter().flatten().map(|v| v.to_bits()).collect() };
            if x.topology() != y.topology() || bits(x) != bits(y) {
                return Err("read by both, topologies differ".into());
            }
            if x.content_hash() != y.content_hash() {
                return Err(format!(
                    "content_hash {:016x} and {:016x}",
                    x.content_hash(),
                    y.content_hash()
                ));
            }
            let ns = |m: &Mesh| -> Vec<(String, Vec<usize>)> {
                m.node_sets().iter().map(|z| (z.name.clone(), z.ids.clone())).collect()
            };
            if sets && ns(x) != ns(y) {
                return Err("node sets differ".into());
            }
            Ok(format!(
                "read by both, {} cells, hash {:016x}",
                x.n_cells(),
                x.content_hash()
            ))
        }
        (Err(x), Err(y)) if x == y => Ok(format!("refused by both: {x}")),
        (x, y) => Err(format!(
            "outcomes differ: {:?} and {:?}",
            x.as_ref().map(Mesh::n_cells),
            y.as_ref().map(Mesh::n_cells)
        )),
    }
}

#[test]
fn h1_flow_case_sends_hdf5_exo_to_the_exodus_reader() {
    let data = data_dir();
    let dir = work_dir("h1");
    let sample = data.join("exodus_netcdf4_signature.exo");
    let mut files = vec![sample.clone()];
    for name in ["n4.e", "N4.EXO", "n4.E"] {
        let p = dir.join(name);
        std::fs::copy(&sample, &p).unwrap();
        files.push(p);
    }
    let big = dir.join("big.exo");
    signature_file(&big, 4096);
    files.push(big);
    let mut met = 0;
    for p in &files {
        let name = p.file_name().unwrap().to_string_lossy().to_string();
        let got = flow_mesh(p, &dir);
        let want = exodus_outcome(p);
        let ok = match (&got, &want) {
            (Err((n, g)), Err(w)) => {
                let ok = *n == 1 && g == w && g.contains("ADR 0048 D7") && !g.contains("HDF5 (.cas.h5)");
                println!(
                    "H1 {name}: {n} diagnostic(s): {g}; equal to the Exodus outcome: {}",
                    g == w
                );
                ok
            }
            _ => {
                println!("H1 {name}: not refused by both (flow case read: {})", got.is_ok());
                false
            }
        };
        println!("H1 {name}: {}", row(ok));
        met += usize::from(ok);
    }
    let ok = met == files.len();
    println!("H1: {met} of {}: {}", files.len(), row(ok));
    let _ = std::fs::remove_dir_all(&dir);
    assert!(ok, "H1 missed");
}

#[test]
fn k1_other_hdf5_names_keep_the_fluent_refusal() {
    let dir = work_dir("k1");
    let names = ["x.cas.h5", "x.h5", "x.cas", "x.msh", "x", "x.exo.bak", "x.ex"];
    let mut met = 0;
    for name in names {
        let p = dir.join(name);
        signature_file(&p, 56);
        let got = flow_outcome(&p, &dir);
        let want = old_path(&p);
        let r = same_outcome(&got, &want, false);
        let ok = r.is_ok() && got.as_ref().err().is_some_and(|e| e.contains("HDF5 (.cas.h5)"));
        println!("K1 {name}: {}: {}", r.unwrap_or_else(|e| e), row(ok));
        met += usize::from(ok);
    }
    let ok = met == names.len();
    println!("K1: {met} of {}: {}", names.len(), row(ok));
    let _ = std::fs::remove_dir_all(&dir);
    assert!(ok, "K1 missed");
}

#[test]
fn k3_every_other_file_keeps_its_path() {
    let data = data_dir();
    let dir = work_dir("k3");
    let mut files: Vec<PathBuf> = std::fs::read_dir(&data)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.is_file())
        .collect();
    files.sort();
    let copy = |from: &str, to: &str| -> PathBuf {
        let p = dir.join(to);
        std::fs::copy(data.join(from), &p).unwrap();
        p
    };
    files.push(copy("exodus_cantilever_hex8.msh", "twin.exo"));
    files.push(copy("exodus_cantilever_hex8.msh", "twin.e"));
    files.push(copy("exodus_cantilever_hex8.exo", "classic_named.msh"));
    files.push(copy("exodus_cantilever_hex8_64.e", "offset64_named.msh"));
    let (mut old, mut cdf, mut d1, mut decks, mut native, mut bad) = (0, 0, 0, 0, 0, 0);
    for p in &files {
        let name = p.file_name().unwrap().to_string_lossy().to_string();
        if native_mesh::has_magic(p) {
            native += 1;
            println!("K3 {name}: native magic, counted and passed over");
            continue;
        }
        let got = flow_outcome(p, &dir);
        let (want, sets, kind) = if starts_with_cdf(p) {
            cdf += 1;
            (exodus_outcome(p), true, "CDF")
        } else if is_hdf5_exodus(p) {
            d1 += 1;
            (exodus_outcome(p), true, "D1")
        } else if is_deck(p) {
            decks += 1;
            (
                calculix::read_file(p)
                    .map(|(m, _)| m)
                    .map_err(|e| format!("mesh.file: {}: {e}", shown(p))),
                true,
                "deck",
            )
        } else {
            old += 1;
            (old_path(p), false, "old path")
        };
        match same_outcome(&got, &want, sets) {
            Ok(s) => println!("K3 {name} ({kind}): {s}: met"),
            Err(s) => {
                bad += 1;
                println!("K3 {name} ({kind}): {s}: MISSED");
            }
        }
    }
    let ok = bad == 0 && old > 0 && cdf > 0 && d1 == 1;
    println!(
        "K3: {} files: {old} on the old path, {cdf} with the CDF magic, {d1} of D1, {decks} decks, {native} native; \
         {bad} differences: {}",
        files.len(),
        row(ok)
    );
    let _ = std::fs::remove_dir_all(&dir);
    assert!(ok, "K3 missed");
}

#[test]
fn k4_not_the_signature_at_byte_0_keeps_the_old_path() {
    let dir = work_dir("k4");
    let p4 = dir.join("p4.exo");
    let mut b = b"\x89HDF".to_vec();
    b.extend([0u8; 60]);
    std::fs::write(&p4, b).unwrap();
    let ub = dir.join("ub.exo");
    let mut b = vec![0u8; 512];
    b.extend(HDF5_SIGNATURE);
    b.extend([0u8; 56]);
    std::fs::write(&ub, b).unwrap();
    let mut met = 0;
    for p in [&p4, &ub] {
        let name = p.file_name().unwrap().to_string_lossy().to_string();
        let r = same_outcome(&flow_outcome(p, &dir), &old_path(p), false);
        let ok = r.is_ok();
        println!("K4 {name}: {}: {}", r.unwrap_or_else(|e| e), row(ok));
        met += usize::from(ok);
    }
    let ok = met == 2;
    println!("K4: {met} of 2: {}", row(ok));
    let _ = std::fs::remove_dir_all(&dir);
    assert!(ok, "K4 missed");
}

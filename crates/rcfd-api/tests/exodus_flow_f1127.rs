//! ADR 0958, F-1127: Exodus II meshes in the flow case, recognised by the netCDF magic `CDF` before the Fluent and Gmsh
//! dispatch.
//!
//! Rows F1 and F2 of the registration, on the samples of ADR 0951 in `crates/rcfd-io/tests/data`. Each test prints its
//! numbers and `met` or `MISSED` per row before its one assertion.

use rcfd_api::case::{Case, Diagnostic};
use rcfd_api::mesh_preview::cell_estimate;
use rcfd_api::sim::build_mesh;
use rcfd_io::{calculix, exodus, gmsh, native_mesh};
use rcfd_mesh::Mesh;
use std::path::{Path, PathBuf};

fn data_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../rcfd-io/tests/data")
}

fn work_dir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rcfd-f1127-{}-{tag}", std::process::id()));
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

/// The flow case's mesh, or its diagnostics as one message.
fn flow_mesh(path: &Path, dir: &Path) -> Result<Mesh, String> {
    build_mesh(&flow_case(path, dir)).map_err(|e| messages(&e))
}

/// The differences between two meshes' topologies (coordinates by their bits), as in ADR 0951's tests.
fn topology_differences(a: &Mesh, b: &Mesh) -> Vec<String> {
    let mut d = Vec::new();
    let (ta, tb) = (a.topology(), b.topology());
    let bits = |m: &Mesh| -> Vec<u64> { m.points().iter().flatten().map(|x| x.to_bits()).collect() };
    if bits(a) != bits(b) {
        d.push(format!("points ({} and {})", a.n_points(), b.n_points()));
    }
    if ta.face_offsets != tb.face_offsets || ta.face_points != tb.face_points {
        d.push("faces".into());
    }
    if ta.owner != tb.owner || ta.neighbour != tb.neighbour {
        d.push("owner or neighbour".into());
    }
    if ta.patches != tb.patches {
        d.push("patches".into());
    }
    if ta.cell_zones != tb.cell_zones {
        d.push("cell zones".into());
    }
    if ta.face_zones != tb.face_zones {
        d.push("face zones".into());
    }
    if ta != tb && d.is_empty() {
        d.push("topology (==)".into());
    }
    d
}

fn node_sets(m: &Mesh) -> Vec<(String, Vec<usize>)> {
    m.node_sets().iter().map(|z| (z.name.clone(), z.ids.clone())).collect()
}

/// ADR 0962 D1: the extension `.inp` in any letter case and `*` as the first byte that is not ASCII whitespace (the
/// edit of this test approved by the maintainer on 2026-12-04, ADR 0962 question 1, option (a)).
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

/// ADR 0964 D1: the extension `exo` or `e` in any letter case and the 8 bytes of the HDF5 signature at byte 0 (the edit of
/// this test approved by the maintainer on 2026-12-04, ADR 0964 question 1, option (a)).
fn is_hdf5_exodus(path: &Path) -> bool {
    let ext = path
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    (ext == "exo" || ext == "e")
        && std::fs::read(path)
            .map(|b| b.starts_with(&exodus::HDF5_SIGNATURE))
            .unwrap_or(false)
}

/// The outcome of the old path: the native reader for a file with its magic, else `read_msh_file`, as the flow case's
/// diagnostic would give it.
fn old_path(path: &Path) -> Result<Mesh, String> {
    assert!(!native_mesh::has_magic(path), "{} has the native magic", path.display());
    rcfd_io::read_msh_file(path).map_err(|e| format!("mesh.file: {}: {e}", shown(path)))
}

/// Compare two outcomes: both read with equal topology, equal `content_hash` and (if asked) equal node sets, or both
/// refused with the same message.
fn same_outcome(a: &Result<Mesh, String>, b: &Result<Mesh, String>, sets: bool) -> Result<String, String> {
    match (a, b) {
        (Ok(x), Ok(y)) => {
            let d = topology_differences(x, y);
            if !d.is_empty() {
                return Err(format!("read by both, differences {d:?}"));
            }
            if x.content_hash() != y.content_hash() {
                return Err(format!(
                    "content_hash {:016x} and {:016x}",
                    x.content_hash(),
                    y.content_hash()
                ));
            }
            if sets && node_sets(x) != node_sets(y) {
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
fn f1_flow_case_builds_the_gmsh_twins() {
    let data = data_dir();
    let dir = work_dir("f1");
    let mut met = 0;
    let samples = [
        ("exodus_cantilever_hex8.exo", "exodus_cantilever_hex8.msh"),
        ("exodus_cantilever_hex8_64.e", "exodus_cantilever_hex8.msh"),
        ("exodus_tet_two_blocks.exo", "exodus_tet_two_blocks.msh"),
    ];
    for (exo, twin) in samples {
        let (pe, pt) = (data.join(exo), data.join(twin));
        let got = flow_mesh(&pe, &dir);
        let twin_case = flow_mesh(&pt, &dir).unwrap_or_else(|e| panic!("{twin}: {e}"));
        let twin_read = gmsh::read_file(&pt).unwrap_or_else(|e| panic!("{twin}: {e}"));
        let direct = exodus::read_file(&pe).unwrap_or_else(|e| panic!("{exo}: {e}"));
        let estimate = cell_estimate(&flow_case(&pe, &dir));
        let ok = match &got {
            Ok(m) => {
                let d_case = topology_differences(m, &twin_case);
                let d_read = topology_differences(m, &twin_read);
                let sets = node_sets(m);
                let sets_ok = sets == node_sets(&direct) && !sets.is_empty();
                let bare = Mesh::from_topology(m.topology().clone()).unwrap().content_hash();
                let hash_ok = bare == twin_case.content_hash();
                println!(
                    "F1 {exo}: {} cells, {} points; differences from the twin's flow case {d_case:?}, from gmsh::read_file \
                     {d_read:?}; node sets {:?} (equal to exodus::read_file: {sets_ok}); hash without node sets {bare:016x}, \
                     twin {:016x}; hash as built {:016x}; cell_estimate {estimate:?}",
                    m.n_cells(),
                    m.n_points(),
                    sets.iter().map(|(n, ids)| format!("{n}:{}", ids.len())).collect::<Vec<_>>(),
                    twin_case.content_hash(),
                    m.content_hash()
                );
                d_case.is_empty() && d_read.is_empty() && sets_ok && hash_ok && estimate.is_none()
            }
            Err(e) => {
                println!("F1 {exo}: refused: {e}");
                false
            }
        };
        println!("F1 {exo}: {}", row(ok));
        met += usize::from(ok);
    }
    let ok = met == samples.len();
    println!("F1: {met} of {}: {}", samples.len(), row(ok));
    let _ = std::fs::remove_dir_all(&dir);
    assert!(ok, "F1 missed");
}

#[test]
fn f2_dispatch_by_magic_keeps_every_other_path() {
    let data = data_dir();
    let dir = work_dir("f2");
    let mut files: Vec<PathBuf> = std::fs::read_dir(&data)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.is_file())
        .collect();
    files.sort();
    // renamed copies: the Gmsh twin under the Exodus extensions, the Exodus files under `.msh`
    let copy = |from: &str, to: &str| -> PathBuf {
        let p = dir.join(to);
        std::fs::copy(data.join(from), &p).unwrap();
        p
    };
    files.push(copy("exodus_cantilever_hex8.msh", "twin.exo"));
    files.push(copy("exodus_cantilever_hex8.msh", "twin.e"));
    files.push(copy("exodus_cantilever_hex8.exo", "classic_named.msh"));
    files.push(copy("exodus_cantilever_hex8_64.e", "offset64_named.msh"));
    let (mut old, mut magic, mut native, mut bad) = (0, 0, 0, 0);
    for p in &files {
        let name = p.file_name().unwrap().to_string_lossy().to_string();
        if native_mesh::has_magic(p) {
            native += 1;
            println!("F2 {name}: native magic, its branch comes first and is unchanged");
            continue;
        }
        let got = flow_mesh(p, &dir);
        let (want, sets) = if starts_with_cdf(p) || is_hdf5_exodus(p) {
            magic += 1;
            (
                exodus::read_file(p).map_err(|e| format!("mesh.file: {}: {e}", shown(p))),
                true,
            )
        } else if is_deck(p) {
            (
                calculix::read_file(p)
                    .map(|(m, _)| m)
                    .map_err(|e| format!("mesh.file: {}: {e}", shown(p))),
                true,
            )
        } else {
            old += 1;
            (old_path(p), false)
        };
        let mut r = same_outcome(&got, &want, sets);
        let words = match name.as_str() {
            "exodus_wedge6.exo" => Some("WEDGE6"),
            "exodus_cdf5_signature.exo" => Some("CDF5"),
            _ => None,
        };
        if let (Some(w), Ok(_)) = (words, &r) {
            if !got.as_ref().err().is_some_and(|e| e.contains(w)) {
                r = Err(format!("not refused naming {w}"));
            }
        }
        match &r {
            Ok(s) => println!("F2 {name}: {s}: met"),
            Err(s) => {
                bad += 1;
                println!("F2 {name}: {s}: MISSED");
            }
        }
    }
    let ok = bad == 0 && magic > 0 && old > 0;
    println!(
        "F2: {} files: {old} without the magic, {magic} with it, {native} native; {bad} differences: {}",
        files.len(),
        row(ok)
    );
    let _ = std::fs::remove_dir_all(&dir);
    assert!(ok, "F2 missed");
}

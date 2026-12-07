//! ADR 0962, F-1137: CalculiX `.inp` decks in the flow case, recognised by the extension `.inp` and a first byte that is
//! not blank equal to `*`, in the dispatch F-1127 adds for Exodus.
//!
//! Rows F1 and F2 of the registration, on the decks of ADR 0954 and ADR 0957 in `crates/rcfd-io/tests/data`. Each test
//! prints its numbers and `met` or `MISSED` per row before its one assertion.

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
    let d = std::env::temp_dir().join(format!("rcfd-f1137-{}-{tag}", std::process::id()));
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

/// The differences between two meshes' topologies (coordinates by their bits), as in ADR 0958's tests.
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

/// ADR 0962 D1, written here on its own: the extension `.inp` in any letter case and `*` as the first byte that is not
/// ASCII whitespace.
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

/// Today's path of a file without the native magic: Exodus for a file starting with `CDF` (F-1127), else
/// `read_msh_file`, as the flow case's diagnostic would give it.
fn todays_path(path: &Path) -> Result<Mesh, String> {
    assert!(!native_mesh::has_magic(path), "{} has the native magic", path.display());
    // The netCDF-4 sample's row (F-1139, ADR 0987 E2, approved by the maintainer on 2026-12-04): the Exodus outcome.
    let r = if starts_with_cdf(path) || path.ends_with("exodus_netcdf4_signature.exo") {
        exodus::read_file(path)
    } else {
        rcfd_io::read_msh_file(path)
    };
    r.map_err(|e| format!("mesh.file: {}: {e}", shown(path)))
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

/// The Gmsh-written box against its `.msh` by ADR 0954 I4's measures.
fn box_against_twin(m: &Mesh, twin: &Mesh) -> (bool, String) {
    let (ta, tb) = (m.topology(), twin.topology());
    let faces = ta.face_offsets == tb.face_offsets && ta.face_points == tb.face_points;
    let owners = ta.owner == tb.owner && ta.neighbour == tb.neighbour;
    let patches = ta.patches == tb.patches && ta.face_zones == tb.face_zones;
    let zone =
        |t: &rcfd_mesh::mesh::MeshTopology, n: &str| t.cell_zones.iter().find(|z| z.name == n).map(|z| z.ids.clone());
    let solid = zone(ta, "solid").is_some() && zone(ta, "solid") == zone(tb, "solid");
    let volume1 = zone(ta, "Volume1") == Some((0..m.n_cells()).collect());
    let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for p in twin.points() {
        for k in 0..3 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
    }
    let diag = ((hi[0] - lo[0]).powi(2) + (hi[1] - lo[1]).powi(2) + (hi[2] - lo[2]).powi(2)).sqrt();
    let same_n = m.n_points() == twin.n_points();
    let dmax = if same_n {
        m.points()
            .iter()
            .zip(twin.points())
            .flat_map(|(a, b)| (0..3).map(move |k| (a[k] - b[k]).abs()))
            .fold(0.0f64, f64::max)
    } else {
        f64::INFINITY
    };
    let rel = dmax / diag;
    let ok = faces && owners && patches && solid && volume1 && same_n && rel <= 1e-12;
    (
        ok,
        format!(
            "faces {faces}, owner and neighbour {owners}, patches and face zones {patches}, zone solid {solid}, Volume1 every \
             cell {volume1}, {} and {} points, max abs coordinate difference / diagonal ({diag:.4}) = {rel:.3e} (limit 1e-12)",
            m.n_points(),
            twin.n_points()
        ),
    )
}

#[test]
fn f1_flow_case_builds_the_gmsh_twins() {
    let data = data_dir();
    let dir = work_dir("f1");
    let mut met = 0;
    let samples = [
        ("calculix_cantilever_hex8.inp", "exodus_cantilever_hex8.msh"),
        ("calculix_tet_two_blocks.inp", "exodus_tet_two_blocks.msh"),
        ("calculix_every_face_hex8.inp", "calculix_every_face_hex8.msh"),
        ("calculix_every_face_tet4.inp", "calculix_every_face_tet4.msh"),
    ];
    for (inp, twin) in samples {
        let (pi, pt) = (data.join(inp), data.join(twin));
        let got = flow_mesh(&pi, &dir);
        let twin_case = flow_mesh(&pt, &dir).unwrap_or_else(|e| panic!("{twin}: {e}"));
        let twin_read = gmsh::read_file(&pt).unwrap_or_else(|e| panic!("{twin}: {e}"));
        let direct = calculix::read_file(&pi).unwrap_or_else(|e| panic!("{inp}: {e}")).0;
        let estimate = cell_estimate(&flow_case(&pi, &dir));
        let ok = match &got {
            Ok(m) => {
                let d_case = topology_differences(m, &twin_case);
                let d_read = topology_differences(m, &twin_read);
                let sets = node_sets(m);
                let sets_ok = sets == node_sets(&direct);
                let bare = Mesh::from_topology(m.topology().clone()).unwrap().content_hash();
                let hash_ok = bare == twin_case.content_hash();
                println!(
                    "F1 {inp}: {} cells, {} points; differences from the twin's flow case {d_case:?}, from gmsh::read_file \
                     {d_read:?}; node sets {:?} (equal to calculix::read_file: {sets_ok}); hash without node sets \
                     {bare:016x}, twin {:016x}; hash as built {:016x}; cell_estimate {estimate:?}",
                    m.n_cells(),
                    m.n_points(),
                    sets.iter().map(|(n, ids)| format!("{n}:{}", ids.len())).collect::<Vec<_>>(),
                    twin_case.content_hash(),
                    m.content_hash()
                );
                d_case.is_empty() && d_read.is_empty() && sets_ok && hash_ok && estimate.is_none()
            }
            Err(e) => {
                println!("F1 {inp}: refused: {e}");
                false
            }
        };
        println!("F1 {inp}: {}", row(ok));
        met += usize::from(ok);
    }
    // the Gmsh-written deck of ADR 0954 against the .msh of the same model, by ADR 0954 I4's measures
    let (pi, pt) = (data.join("calculix_gmsh_box.inp"), data.join("calculix_gmsh_box.msh"));
    let box_ok = match flow_mesh(&pi, &dir) {
        Ok(m) => {
            let twin = flow_mesh(&pt, &dir).unwrap_or_else(|e| panic!("calculix_gmsh_box.msh: {e}"));
            let direct = calculix::read_file(&pi).unwrap().0;
            let d_direct = topology_differences(&m, &direct);
            let (ok, text) = box_against_twin(&m, &twin);
            println!(
                "F1 calculix_gmsh_box.inp: {} cells; {text}; differences from calculix::read_file {d_direct:?}",
                m.n_cells()
            );
            ok && d_direct.is_empty()
        }
        Err(e) => {
            println!("F1 calculix_gmsh_box.inp: refused: {e}");
            false
        }
    };
    println!("F1 calculix_gmsh_box.inp: {}", row(box_ok));
    let ok = met == samples.len() && box_ok;
    println!(
        "F1: {met} of {} bit for bit, the box {}: {}",
        samples.len(),
        row(box_ok),
        row(ok)
    );
    let _ = std::fs::remove_dir_all(&dir);
    assert!(ok, "F1 missed");
}

/// A small Fluent 2D mesh text (one square cell), to be named `.inp`.
const FLUENT_TEXT: &str = "(0 \"one cell\")\n(2 2)\n(10 (0 1 4 0))\n(10 (1 1 4 1 2)(\n0 0\n1 0\n1 1\n0 1\n))\n\
(12 (0 1 1 0))\n(12 (2 1 1 1 1))\n(13 (0 1 4 0))\n(13 (3 1 4 3 2)(\n1 2 1 0\n2 3 1 0\n3 4 1 0\n4 1 1 0\n))\n";

#[test]
fn f2_deck_dispatch_keeps_every_other_path() {
    let data = data_dir();
    let dir = work_dir("f2");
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
    files.push(copy("exodus_cantilever_hex8.msh", "gmsh_twin.inp"));
    files.push(copy("calculix_cantilever_hex8.inp", "deck_upper.INP"));
    files.push(copy("calculix_cantilever_hex8.inp", "deck_named.msh"));
    files.push(copy("exodus_cantilever_hex8.exo", "exodus_named.inp"));
    let fluent = dir.join("fluent_named.inp");
    std::fs::write(&fluent, FLUENT_TEXT).unwrap();
    files.push(fluent);
    let blank = dir.join("blank_led.inp");
    let mut text = b"\n\n  ".to_vec();
    text.extend(std::fs::read(data.join("calculix_tet_two_blocks.inp")).unwrap());
    std::fs::write(&blank, text).unwrap();
    files.push(blank);
    let (mut today, mut decks, mut native, mut bad) = (0, 0, 0, 0);
    for p in &files {
        let name = p.file_name().unwrap().to_string_lossy().to_string();
        if native_mesh::has_magic(p) {
            native += 1;
            println!("F2 {name}: native magic, its branch comes first and is unchanged");
            continue;
        }
        let got = flow_mesh(p, &dir);
        let (want, sets, kind) = if is_deck(p) {
            decks += 1;
            (
                calculix::read_file(p)
                    .map(|(m, _)| m)
                    .map_err(|e| format!("mesh.file: {}: {e}", shown(p))),
                true,
                "deck",
            )
        } else {
            today += 1;
            (todays_path(p), false, "today's path")
        };
        let mut r = same_outcome(&got, &want, sets);
        if name == "calculix_c3d10.inp" && r.is_ok() && !got.as_ref().err().is_some_and(|e| e.contains("C3D10")) {
            r = Err("not refused naming C3D10".into());
        }
        match &r {
            Ok(s) => println!("F2 {name} ({kind}): {s}: met"),
            Err(s) => {
                bad += 1;
                println!("F2 {name} ({kind}): {s}: MISSED");
            }
        }
    }
    let ok = bad == 0 && decks > 0 && today > 0;
    println!(
        "F2: {} files: {decks} decks, {today} on today's path, {native} native; {bad} differences: {}",
        files.len(),
        row(ok)
    );
    let _ = std::fs::remove_dir_all(&dir);
    assert!(ok, "F2 missed");
}

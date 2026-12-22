//! ADR 1355 (F-1101): `rcfd study` over a build parameter, `recipe:<mesh>.<param>`. V1 to V5 and N1 to N3 of the
//! registration. "The twin" is the same study of the generator case over the `mesh` keys. N1 and N2 are the negative
//! controls: a variant whose mesh is not built, or whose file is another's, fails by name and runs on no other mesh. Every
//! row prints its numbers and `met` or `MISSED` before its assertion.

use rcfd_api::case::Case;
use rcfd_api::sim::build_mesh;
use rcfd_api::study::{self, StudyOptions, VariantMeshes};
use rcfd_io::native_mesh::{self, mesh_differences, NativeMesh};
use rcfd_mesh::Mesh;
use rcfd_workspace::build::variant::ProjectMeshes;
use rcfd_workspace::Workspace;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

fn met(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

/// A fresh empty folder outside every project.
fn scratch(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rcfd-f1101-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// A fresh project `proj` in a scratch folder, and the workspace on it.
fn setup(tag: &str) -> (PathBuf, Workspace) {
    let dir = scratch(tag).join("proj");
    rcfd_project::Project::create(&dir, tag, "test").unwrap();
    let ws = Workspace::open(&dir).unwrap();
    (ws.root().to_path_buf(), ws)
}

/// `build_mesh` of `family` with `params` as `name`.
fn build(ws: &Workspace, name: &str, family: &str, params: &Value) {
    ws.build_mesh(&json!({"name": name, "family": family, "params": params}))
        .unwrap_or_else(|e| panic!("{name}: {}", e.message));
}

/// A project with the 8 x 8 base mesh `cavity`.
fn cavity_project(tag: &str) -> (PathBuf, Workspace) {
    let (root, ws) = setup(tag);
    build(&ws, "cavity", "cavity_2d", &square(8, 8));
    (root, ws)
}

fn square(nx: u64, ny: u64) -> Value {
    json!({"nx": nx, "ny": ny, "lx": 1.0, "ly": 1.0})
}

const FILE: &str = "source = \"file\"\nfile = \"../meshes/cavity.rcfdmesh\"\n";
const GENERATOR: &str = "generator = \"cavity_2d\"\nnx = 8\nny = 8\nlx = 1.0\nly = 1.0\n";

/// The cavity of S1 on `mesh` with `study`.
fn cavity(mesh: &str, study: &str) -> String {
    format!(
        r#"title = "f1101"
[mesh]
{mesh}
[physics]
nu = 0.1
[boundaries.lid]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]
[boundaries.walls]
velocity = "fixed"
[solver]
algorithm = "simplec"
tolerance_u = 1e-6
max_iterations = 2000
[reports.mean]
type = "volume_average"
field = "speed"
[reports.top]
type = "maximum"
field = "speed"
{study}"#
    )
}

fn list(name: &str, path: &str, values: &str) -> String {
    format!("[study.parameters.{name}]\npath = \"{path}\"\nvalues = [{values}]\n")
}

/// S1 over the two paths.
fn s1(nx: &str, ny: &str) -> String {
    format!(
        "[study]\ncombine = \"zip\"\n{}{}",
        list("nx", nx, "4, 8, 16"),
        list("ny", ny, "4, 8, 16")
    )
}

/// S2 over the path of `nx`.
fn s2(nx: &str) -> String {
    format!("{}{}", list("nx", nx, "4, 8, 16"), list("nu", "physics.nu", "0.1, 0.2"))
}

/// S3 (`4, 0, 8`) and S4 (`4, 8`).
fn over_nx(values: &str) -> String {
    list("nx", "recipe:cavity.nx", values)
}

fn write_case(root: &Path, name: &str, text: &str) -> PathBuf {
    let p = root.join("cases").join(name);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(&p, text).unwrap();
    p
}

/// A run of `rcfd study`: exit code, the summary, stderr.
struct Ran {
    code: i32,
    summary: Value,
    stderr: String,
}

fn study(case: &Path, out: &Path, more: &[&str]) -> Ran {
    let o = Command::new(env!("CARGO_BIN_EXE_rcfd"))
        .arg("study")
        .arg(case)
        .arg("--out")
        .arg(out)
        .args(["--quiet", "--json"])
        .args(more)
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&o.stdout).into_owned();
    Ran {
        code: o.status.code().unwrap_or(-1),
        summary: serde_json::from_str(text.lines().last().unwrap_or("null")).unwrap_or(Value::Null),
        stderr: String::from_utf8_lossy(&o.stderr).into_owned(),
    }
}

/// The rows of `out/table.json` without their fingerprints, which hold the mesh section.
fn rows(out: &Path) -> Vec<Value> {
    let t: Value = serde_json::from_slice(&std::fs::read(out.join("table.json")).unwrap()).unwrap();
    let mut rows = t["rows"].as_array().unwrap().clone();
    for r in &mut rows {
        r.as_object_mut().unwrap().remove("fingerprint");
    }
    rows
}

fn all_ok(rows: &[Value]) -> bool {
    rows.iter()
        .all(|r| r["status"] == "ok" && r["reports"]["mean"].is_f64() && r["reports"]["top"].is_f64())
}

fn tables(out: &Path) -> (Vec<u8>, Vec<u8>) {
    let read = |n: &str| std::fs::read(out.join(n)).unwrap();
    (read("table.json"), read("table.csv"))
}

/// Every file under `root` with its bytes (relative paths with `/`).
fn snapshot(root: &Path) -> BTreeMap<String, Vec<u8>> {
    fn go(root: &Path, dir: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                go(root, &p, out);
            } else {
                let rel = p.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
                out.insert(rel, std::fs::read(&p).unwrap_or_default());
            }
        }
    }
    let mut out = BTreeMap::new();
    go(root, root, &mut out);
    out
}

/// The variants' mesh files of a project: name without extension by the recorded `nx`.
fn variants(root: &Path) -> BTreeMap<u64, String> {
    snapshot(&root.join("meshes"))
        .into_keys()
        .filter_map(|f| f.strip_suffix(".rcfdmesh").map(String::from))
        .filter(|n| n.starts_with("cavity_v"))
        .map(|n| {
            let (recipe, _) = native_mesh::read_recipe(root.join("meshes").join(format!("{n}.rcfdmesh"))).unwrap();
            (recipe["steps"][0]["params"]["nx"]["value"].as_u64().unwrap(), n)
        })
        .collect()
}

/// The `mesh_built` lines of the project's journal.
fn built_lines(root: &Path) -> usize {
    std::fs::read_to_string(root.join(".rcfd/edits.jsonl"))
        .unwrap_or_default()
        .lines()
        .filter(|l| serde_json::from_str::<Value>(l).is_ok_and(|v| v["kind"] == "mesh_built"))
        .count()
}

fn mesh_of(path: &Path) -> Mesh {
    native_mesh::read_file(path).unwrap().mesh.unwrap()
}

#[test]
fn v1_v2_the_convergence_study_is_the_generators() {
    let (root, ws) = cavity_project("v1");
    let out = root.parent().unwrap().to_path_buf();
    let (a, b) = (out.join("built"), out.join("twin"));
    let case = write_case(
        &root,
        "c.toml",
        &cavity(FILE, &s1("recipe:cavity.nx", "recipe:cavity.ny")),
    );
    let twin = write_case(&root, "t.toml", &cavity(GENERATOR, &s1("mesh.nx", "mesh.ny")));
    let (ra, rb) = (study(&case, &a, &[]), study(&twin, &b, &[]));
    assert_eq!((ra.code, rb.code), (0, 0), "{}{}", ra.stderr, rb.stderr);
    let (x, y) = (rows(&a), rows(&b));
    let mut same = 0;
    for i in 0..3 {
        let file = |d: &Path, n: &str| std::fs::read(study::point_dir(d, i).join(n)).unwrap();
        let bytes = ["solution.vtu", "monitors.csv"]
            .iter()
            .all(|n| file(&a, n) == file(&b, n));
        println!("V1 point {i}: {} files equal {bytes}", x[i]);
        same += usize::from(bytes && x[i] == y[i]);
    }
    let ok = same == 3 && x.len() == 3 && y.len() == 3 && all_ok(&x);
    println!("V1 {same} of 3 equal: {}", met(ok));

    let mut equal = 0;
    for (n, name) in variants(&root) {
        let path = |name: &str, ext: &str| root.join("meshes").join(format!("{name}{ext}"));
        let text = GENERATOR.replace('8', &n.to_string());
        let generator = build_mesh(&Case::parse_toml(&format!("[mesh]\n{text}")).unwrap()).unwrap();
        let d = mesh_differences(&mesh_of(&path(&name, ".rcfdmesh")), &generator);
        let direct = format!("direct_{n}");
        build(&ws, &direct, "cavity_2d", &square(n, n));
        let bytes = [".rcfdmesh", ".recipe.json"]
            .iter()
            .all(|e| std::fs::read(path(&name, e)).unwrap() == std::fs::read(path(&direct, e)).unwrap());
        println!("V2 {name} nx {n}: {} differences, bytes equal {bytes}", d.len());
        equal += usize::from(d.is_empty() && bytes);
    }
    println!("V2 {equal} of 3: {}", met(equal == 3));
    assert!(ok, "V1\n{x:#?}\n{y:#?}");
    assert_eq!(equal, 3, "V2");
}

#[test]
fn v3_v5_points_share_a_mesh_and_the_table_is_reproducible() {
    let (root, _) = cavity_project("v3");
    let out = root.parent().unwrap().to_path_buf();
    let text = cavity(FILE, &s2("recipe:cavity.nx"));
    let case = write_case(&root, "c.toml", &text);
    let twin = write_case(&root, "t.toml", &cavity(GENERATOR, &s2("mesh.nx")));
    let before = snapshot(&root);
    let lines = built_lines(&root);
    let r = study(&case, &out.join("a"), &["--no-fields"]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let after = snapshot(&root);
    let new: Vec<&String> = after.keys().filter(|k| !before.contains_key(*k)).collect();
    let kept = before
        .iter()
        .all(|(k, v)| k.starts_with(".rcfd/") || after.get(k) == Some(v));
    let made = built_lines(&root) - lines;
    let new = new.iter().filter(|k| k.starts_with("meshes/")).count();
    let rt = study(&twin, &out.join("t"), &["--no-fields"]);
    assert_eq!(rt.code, 0, "{}", rt.stderr);
    let (x, y) = (rows(&out.join("a")), rows(&out.join("t")));
    let equal = x.iter().zip(&y).filter(|(a, b)| a == b).count();
    let ok = equal == 6 && x.len() == 6 && all_ok(&x) && new == 6 && made == 3 && variants(&root).len() == 3 && kept;
    println!(
        "V3 rows equal {equal} of 6, new files in meshes {new}, mesh_built lines {made}, others kept {kept}: {}",
        met(ok)
    );

    let want = tables(&out.join("a"));
    let (p, _) = cavity_project("v5_parallel");
    let rp = study(
        &write_case(&p, "c.toml", &text),
        &out.join("p"),
        &["--no-fields", "--parallel", "3"],
    );
    let parallel = rp.code == 0 && tables(&out.join("p")) == want;
    let (q, _) = cavity_project("v5_resume");
    let case = write_case(&q, "c.toml", &text);
    let r1 = study(&case, &out.join("q"), &["--no-fields", "--max-new-points", "2"]);
    let r2 = study(&case, &out.join("q"), &["--no-fields", "--resume"]);
    let resumed = r1.code == 0 && r2.code == 0 && tables(&out.join("q")) == want;
    let (run, skipped) = (r2.summary["run"].clone(), r2.summary["skipped"].clone());
    let once = [&p, &q].iter().all(|d| built_lines(d) == lines + 3);
    let v5 = parallel && resumed && run == 4 && skipped == 2 && once;
    println!("V5 parallel equal {parallel}, resumed equal {resumed}, run {run}, skipped {skipped}, each mesh built once {once}: {}", met(v5));
    assert!(ok, "V3\n{x:#?}\n{y:#?}");
    assert!(v5, "V5 {}{}{}", rp.stderr, r1.stderr, r2.stderr);
}

/// The `mesh.fan` of the shipped h_slit example (`cases/axial_fan_sector`).
fn fan(n_blades: u64) -> Value {
    json!({
        "n_blades": n_blades, "r_hub": 0.10, "r_tip": 0.30, "tip_clearance": 0.01, "axial_extent": 0.7, "z_le_root": 0.3,
        "family": "naca4", "hub_chord": 0.10, "tip_chord": 0.07, "hub_stagger": 35.0, "tip_stagger": 20.0,
        "hub_camber": 0.04, "tip_camber": 0.04, "camber_pos": 0.4, "hub_thickness": 0.10, "tip_thickness": 0.06,
        "tip_sweep": 0.01, "tip_lean": 0.005, "n_up": 8, "n_chord": 12, "n_down": 8, "n_side": 10, "n_mid": 1,
        "n_span": 16, "n_gap": 7, "n_bl": 2, "growth": 1.2, "first_cell_height": 1e-3,
    })
}

#[test]
fn v4_every_flow_family_is_built_for_its_variant() {
    let (root, ws) = setup("v4");
    let sets = [
        (
            "box_2d",
            json!({"nx": 8, "ny": 10, "lx": 2.0, "ly": 1.0, "grading": 2.0}),
            "grading",
            "kind = \"linspace\"\nstart = 1.0\nstop = 2.0\ncount = 3",
            vec![json!(1.0), json!(1.5), json!(2.0)],
        ),
        (
            "pipe_sweep",
            json!({"nx": 5, "ny": 3, "nz": 4, "r_out": 0.5, "lz": 1.0}),
            "nz",
            "values = [4, 6]",
            vec![json!(4), json!(6)],
        ),
        (
            "registry_cavity_2d",
            json!({"n": [4], "size": 1.0}),
            "size",
            "values = [1, 2]",
            vec![json!(1.0), json!(2.0)],
        ),
        (
            "axial_fan_sector",
            fan(5),
            "n_blades",
            "values = [4, 5]",
            vec![json!(4), json!(5)],
        ),
    ];
    let (mut equal, mut all) = (0, 0);
    for (family, params, p, sweep, values) in &sets {
        build(&ws, family, family, params);
        let text = format!(
            "[mesh]\nsource = \"file\"\nfile = \"../meshes/{family}.rcfdmesh\"\n[study.parameters.v]\npath = \"recipe:{family}.{p}\"\n{sweep}\n"
        );
        let case = Case::load(write_case(&root, &format!("{family}.toml"), &text)).unwrap_or_else(|d| panic!("{d:?}"));
        let step = rcfd_api::built::step(&case).unwrap();
        let meshes = ProjectMeshes::of_case(&case).unwrap();
        let points = study::plan(&case, true).unwrap().points();
        assert_eq!(points.len(), values.len(), "{family}");
        for (i, (point, v)) in points.iter().zip(values).enumerate() {
            all += 1;
            let set = [(p.to_string(), point.values[0].1.clone())];
            let named = meshes.place(&case, &step, &set).unwrap();
            let file = meshes.build(&case, &step, &set).unwrap();
            assert_eq!(named, file, "{family} {i}");
            let mut direct = params.clone();
            direct[*p] = v.clone();
            let name = format!("{family}_direct{i}");
            build(&ws, &name, family, &direct);
            let want = mesh_of(&root.join("meshes").join(format!("{name}.rcfdmesh")));
            let d = mesh_differences(&mesh_of(&case.base_dir.join(&file)), &want);
            println!(
                "V4 {family} {p} = {v}: {file}, {} cells, {} differences",
                want.n_cells(),
                d.len()
            );
            equal += usize::from(d.is_empty());
        }
    }
    println!("V4 {equal} of {all}: {}", met(equal == 9 && all == 9));
    assert_eq!((equal, all), (9, 9), "V4");
}

/// Whether `row` failed by name: not run, no report value, and a message with `needles`.
fn failed_by_name(row: &Value, needles: &[&str]) -> bool {
    let m = row["message"].as_str().unwrap_or_default();
    row["status"] == "failed"
        && row["exit_code"] == 3
        && row["iterations"] == 0
        && row["reports"]["mean"].is_null()
        && row["reports"]["top"].is_null()
        && needles.iter().all(|n| m.contains(n))
}

/// S4 in a project of its own: the project, its output folder.
fn s4(tag: &str) -> (PathBuf, PathBuf) {
    let (root, _) = cavity_project(tag);
    let out = root.parent().unwrap().join("s4");
    let r = study(
        &write_case(&root, "c.toml", &cavity(FILE, &over_nx("4, 8"))),
        &out,
        &["--no-fields"],
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    (root, out)
}

#[test]
fn n1_a_variant_that_does_not_build_fails_by_name() {
    let (_, good) = s4("n1_good");
    let (root, _) = cavity_project("n1");
    let out = root.parent().unwrap().join("s3");
    let r = study(
        &write_case(&root, "c.toml", &cavity(FILE, &over_nx("4, 0, 8"))),
        &out,
        &[],
    );
    let x = rows(&out);
    let message = x[1]["message"].as_str().unwrap_or_default().to_string();
    let name = message
        .split("meshes/")
        .nth(1)
        .and_then(|s| s.split(' ').next())
        .unwrap_or("none")
        .to_string();
    let named = name.starts_with("cavity_v") && name.ends_with(".rcfdmesh");
    let by_name = named && failed_by_name(&x[1], &["recipe:cavity.nx = 0", "/params/nx"]);
    let absent = !root.join("meshes").join(&name).exists() && variants(&root).len() == 2;
    let not_run = !study::point_dir(&out, 1).exists();
    let mut others = vec![x[0].clone(), x[2].clone()];
    others[1]["point"] = json!(1);
    let same = others == rows(&good);
    let ok = r.code == 3 && x.len() == 3 && by_name && absent && not_run && same;
    println!(
        "N1 exit {}, message '{message}', no file {absent}, not run {not_run}, the others equal {same}: {}",
        r.code,
        met(ok)
    );
    assert!(ok, "N1\n{x:#?}");
}

#[test]
fn n2_a_file_that_is_not_the_variants_is_not_used() {
    let (from, good) = s4("n2_good");
    let names = variants(&from);
    let read = |n: u64, ext: &str| std::fs::read(from.join("meshes").join(format!("{}{ext}", names[&n]))).unwrap();
    let (mesh, recipe) = (".rcfdmesh", ".recipe.json");
    let mut changed = read(8, mesh);
    let mid = changed.len() / 2;
    changed[mid] ^= 1;
    let plants = [
        (
            "the 4-cell variant's files",
            read(4, mesh),
            Some(read(4, recipe)),
            "another variant's",
        ),
        (
            "one byte changed",
            changed,
            Some(read(8, recipe)),
            "not the mesh of its recipe",
        ),
        ("no recipe beside it", read(8, mesh), None, "recipe.json"),
    ];
    let want = tables(&good);
    let mut count = 0;
    for (i, (what, m, rec, says)) in plants.iter().enumerate() {
        let (root, _) = cavity_project(&format!("n2_{i}"));
        let at = |ext: &str| root.join("meshes").join(format!("{}{ext}", names[&8]));
        std::fs::write(at(mesh), m).unwrap();
        if let Some(rec) = rec {
            std::fs::write(at(recipe), rec).unwrap();
        }
        let case = write_case(&root, "c.toml", &cavity(FILE, &over_nx("4, 8")));
        let out = root.parent().unwrap().join("o");
        let r = study(&case, &out, &["--no-fields"]);
        let x = rows(&out);
        let file = format!("{}{mesh}", names[&8]);
        let by_name = failed_by_name(&x[1], &[&file, "recipe:cavity.nx = 8", says]);
        let kept = std::fs::read(at(mesh)).unwrap() == *m && std::fs::read(at(recipe)).ok() == *rec;
        std::fs::remove_file(at(mesh)).unwrap();
        let _ = std::fs::remove_file(at(recipe));
        let again = study(&case, &out, &["--no-fields", "--resume"]);
        let mended = again.code == 0 && tables(&out) == want;
        let ok = r.code == 3 && x[0]["status"] == "ok" && by_name && kept && mended;
        println!(
            "N2 {what}: exit {}, '{}', kept {kept}, resumed equal {mended}: {}",
            r.code,
            x[1]["message"],
            met(ok)
        );
        count += usize::from(ok);
    }
    println!("N2 {count} of 3: {}", met(count == 3));
    assert_eq!(count, 3, "N2");
}

#[test]
fn n3_refusals_write_nothing() {
    let (root, _) = cavity_project("n3");
    let out = root.parent().unwrap().join("o");
    let plain = NativeMesh {
        mesh: Some(mesh_of(&root.join("meshes/cavity.rcfdmesh"))),
        ..NativeMesh::default()
    };
    std::fs::write(
        root.join("meshes/plain.rcfdmesh"),
        native_mesh::to_bytes(&plain).unwrap(),
    )
    .unwrap();
    let nx = |path: &str| list("nx", path, "4, 8");
    let swept = format!(
        "{}[study.parameters.file]\npath = \"mesh.file\"\nstrings = [\"../meshes/cavity.rcfdmesh\"]\n",
        over_nx("4, 8")
    );
    let cases = [
        (
            "another mesh name",
            cavity(FILE, &nx("recipe:duct.nx")),
            "nx",
            "'cavity', not 'duct'",
        ),
        (
            "unknown parameter",
            cavity(FILE, &nx("recipe:cavity.nz")),
            "nx",
            "valid: lx, ly, nx, ny",
        ),
        (
            "generator",
            cavity(GENERATOR, &nx("recipe:cavity.nx")),
            "nx",
            "no build recipe",
        ),
        (
            "no recipe",
            cavity(&FILE.replace("cavity", "plain"), &nx("recipe:plain.nx")),
            "nx",
            "no build recipe",
        ),
        (
            "mesh.file swept",
            cavity(FILE, &swept),
            "file",
            "both choose the mesh file",
        ),
    ];
    let mut count = 0;
    for (i, (what, text, p, says)) in cases.iter().enumerate() {
        let case = write_case(&root, &format!("c{i}.toml"), text);
        let before = snapshot(&root);
        let r = study(&case, &out, &[]);
        let at = format!("study.parameters.{p}.path");
        let ok = r.code == 3
            && r.stderr.contains(&at)
            && r.stderr.contains(says)
            && !out.exists()
            && snapshot(&root) == before;
        println!("N3 {what}: exit {}, '{}': {}", r.code, r.stderr.trim(), met(ok));
        count += usize::from(ok);
    }
    // the same files outside a project
    let outside = scratch("n3_outside");
    std::fs::create_dir_all(outside.join("meshes")).unwrap();
    std::fs::copy(
        root.join("meshes/cavity.rcfdmesh"),
        outside.join("meshes/cavity.rcfdmesh"),
    )
    .unwrap();
    let case = write_case(&outside, "c.toml", &cavity(FILE, &over_nx("4, 8")));
    let before = snapshot(&outside);
    let r = study(&case, &out, &[]);
    let ok = r.code == 3 && r.stderr.contains("lies in none") && !out.exists() && snapshot(&outside) == before;
    println!(
        "N3 outside a project: exit {}, '{}': {}",
        r.code,
        r.stderr.trim(),
        met(ok)
    );
    count += usize::from(ok);
    // the library without a builder
    let opts = StudyOptions {
        out_dir: out.clone(),
        ..StudyOptions::default()
    };
    let e = study::run_study(&Case::load(&case).unwrap(), &opts, &mut |_| {})
        .err()
        .unwrap_or_default();
    let ok =
        e.len() == 1 && e[0].path == "study.parameters.nx.path" && e[0].message.contains("build_mesh") && !out.exists();
    println!("N3 no builder: {e:?}: {}", met(ok));
    count += usize::from(ok);
    println!("N3 {count} of 7: {}", met(count == 7));
    assert_eq!(count, 7, "N3");
}

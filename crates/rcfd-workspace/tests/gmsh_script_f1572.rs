//! ADR 1758 (F-1572), checks B1 to B3, S1 and S2: a Gmsh script as the file of the family `surface`. Gmsh is a stand-in,
//! built here from `fixtures/gmsh_script/stand_in.rs`.

use rcfd_io::native_mesh;
use rcfd_mesh::Mesh;
use rcfd_project::Project;
use rcfd_workspace::{RpcError, Workspace};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, MutexGuard, OnceLock};

const DUCT: &str = include_str!("fixtures/gmsh_script/duct.geo");
const STAND_IN: &str = include_str!("fixtures/gmsh_script/stand_in.rs");
const FOLDERS: &str = "RCFD_GMSH_SCRIPTS";
const VARS: [&str; 2] = [FOLDERS, "RCFD_GMSH"];

fn fresh(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("rcfd-f1572-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn compiled() -> &'static Path {
    static EXE: OnceLock<PathBuf> = OnceLock::new();
    EXE.get_or_init(|| {
        let dir = fresh("stand-in");
        let (source, exe) = (dir.join("stand_in.rs"), dir.join("stand-in.exe"));
        std::fs::write(&source, STAND_IN).unwrap();
        let rustc = std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
        let o = Command::new(rustc)
            .args(["--edition", "2021", "-o"])
            .args([&exe, &source])
            .output()
            .expect("rustc starts");
        assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
        exe
    })
}

/// A project with the script `scripts/duct.geo`, its folder allowed, and the stand-in. The tests change the environment of
/// the process, so one runs at a time.
struct Shop {
    root: PathBuf,
    ws: Workspace,
    gmsh: PathBuf,
    before: Vec<(&'static str, Option<OsString>)>,
    _turn: MutexGuard<'static, ()>,
}

impl Drop for Shop {
    fn drop(&mut self) {
        for (k, v) in &self.before {
            match v {
                Some(v) => std::env::set_var(k, v),
                None => std::env::remove_var(k),
            }
        }
    }
}

impl Shop {
    fn new(tag: &str) -> Shop {
        static TURN: Mutex<()> = Mutex::new(());
        let turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
        let before = VARS.iter().map(|v| (*v, std::env::var_os(v))).collect();
        let (dir, gmsh) = (fresh(tag), fresh(&format!("{tag}-gmsh")));
        std::fs::remove_dir_all(&dir).unwrap();
        Project::create(&dir, tag, "test").unwrap();
        let root = Project::open(&dir).unwrap().root().to_path_buf();
        let exe = gmsh.join(format!("gmsh{}", std::env::consts::EXE_SUFFIX));
        std::fs::copy(compiled(), &exe).unwrap();
        std::env::set_var("RCFD_GMSH", &exe);
        std::fs::create_dir_all(root.join("scripts")).unwrap();
        std::fs::write(root.join("scripts/duct.geo"), DUCT).unwrap();
        std::env::set_var(FOLDERS, root.join("scripts"));
        Shop {
            ws: Workspace::open(&root).unwrap(),
            root,
            gmsh,
            before,
            _turn: turn,
        }
    }

    fn set(&self, file: &str, text: &str) {
        std::fs::write(self.gmsh.join(file), text).unwrap();
    }

    /// The arguments of each start.
    fn calls(&self) -> Vec<Vec<String>> {
        let text = std::fs::read_to_string(self.gmsh.join("calls")).unwrap_or_default();
        text.lines()
            .map(|l| l.split('\u{1f}').map(str::to_string).collect())
            .collect()
    }

    fn build(&self, name: &str, params: Value) -> Result<Value, RpcError> {
        self.ws
            .build_mesh(&json!({"name": name, "family": "surface", "params": params}))
    }

    fn mesh(&self, name: &str) -> Mesh {
        let file = self.root.join(format!("meshes/{name}.rcfdmesh"));
        native_mesh::read_file(file).unwrap().mesh.unwrap()
    }

    fn files(&self) -> BTreeMap<PathBuf, Vec<u8>> {
        let (mut out, mut todo) = (BTreeMap::new(), vec![self.root.clone()]);
        while let Some(d) = todo.pop() {
            for e in std::fs::read_dir(&d).unwrap().flatten() {
                match e.path() {
                    p if p.is_dir() => todo.push(p),
                    p => {
                        out.insert(p.clone(), std::fs::read(&p).unwrap());
                    }
                }
            }
        }
        out
    }
}

/// The one diagnostic of a refusal: its place and its text.
fn told(r: Result<Value, RpcError>) -> (String, String) {
    let e = r.expect_err("refused");
    println!("{} {}", e.code, e.message);
    let d = e.data.unwrap_or_default()["diagnostics"].clone();
    assert_eq!(d.as_array().unwrap().len(), 1, "{d}");
    let text = |k: &str| d[0][k].as_str().unwrap().to_string();
    (text("path"), text("message"))
}

/// A link to the folder `target`; a junction on Windows, which needs no right.
fn link(target: &Path, link: &Path) {
    #[cfg(unix)]
    std::os::unix::fs::symlink(target, link).unwrap();
    #[cfg(windows)]
    {
        let plain = |p: &Path| p.to_string_lossy().trim_start_matches(r"\\?\").replace('/', "\\");
        let o = Command::new("cmd")
            .args(["/C", "mklink", "/J", &plain(link), &plain(target)])
            .output()
            .unwrap();
        assert!(o.status.success(), "{o:?}");
    }
}

#[test]
fn b1_a_script_becomes_its_mesh() {
    let shop = Shop::new("b1");
    let mm = json!({"file": "scripts/duct.geo", "unit": "mm", "s": 1.25});
    let r = shop.build("mm", mm).unwrap();
    let calls = shop.calls();
    assert_eq!(calls.len(), 2, "{calls:?}");
    assert_eq!(calls[0], ["-version"]);
    let registered = "in.geo -3 -format msh41 -v 2 -nt 1 -setnumber s 1.25 -o out.msh";
    assert_eq!(calls[1].join(" "), registered);
    shop.build("m", json!({"file": "scripts/duct.geo", "unit": "m", "s": 1.25}))
        .unwrap();
    let (mm, m) = (shop.mesh("mm"), shop.mesh("m"));
    // a prism over 24 corners on the ellipse
    let volume = 6.0 * 12.0 * (std::f64::consts::PI / 12.0).sin();
    for (name, mesh, want) in [("mm", &mm, volume * 1e-9), ("m", &m, volume)] {
        let off = (mesh.total_volume() / want - 1.0).abs();
        let names: Vec<&str> = mesh.patches().iter().map(|p| p.name.as_str()).collect();
        let zones: Vec<&str> = mesh.cell_zones().iter().map(|z| z.name.as_str()).collect();
        println!(
            "B1 {name}: volume off by {off:e} (limit 1e-9), {names:?}, {zones:?}, {} cells",
            mesh.n_cells()
        );
        assert!(off <= 1e-9, "{off:e}");
        assert_eq!(
            names.iter().filter(|n| ["inlet", "outlet", "wall"].contains(n)).count(),
            3
        );
        assert_eq!((names.len(), zones), (3, vec!["fluid"]));
    }
    assert_eq!(
        r["surface"]["converter"],
        json!({"program": "gmsh", "version": "4.15.2"})
    );
    let recipe = std::fs::read(shop.root.join(r["recipe"].as_str().unwrap())).unwrap();
    let step = serde_json::from_slice::<Value>(&recipe).unwrap()["steps"][0].clone();
    assert_eq!(step["params"]["s"], json!({"value": 1.25, "default": false}));
    assert!(
        step["params"].get("top").is_none(),
        "a number that was not given is not recorded"
    );
    assert_eq!(step["sources"][0]["path"], "scripts/duct.geo");
}

#[test]
fn b2_what_is_refused_has_its_place() {
    let shop = Shop::new("b2");
    let before = shop.files();
    let good = json!({"file": "scripts/duct.geo", "unit": "m"});
    for (key, value, words) in [
        ("nc", json!(8), "s, top"),
        ("size", json!(0.1), "s, top"),
        ("s", json!("1.2"), "a number"),
    ] {
        let mut p = good.clone();
        p[key] = value;
        let (place, m) = told(shop.build("m", p));
        assert_eq!(place, format!("/params/{key}"));
        assert!(m.contains(words), "{m}");
    }
    let (place, m) = told(shop.build("m", json!({"file": "scripts/duct.geo"})));
    assert!(place == "/params/unit" && m.contains("unit is required"), "{place} {m}");
    assert!(shop.calls().is_empty(), "nothing of this starts Gmsh");
    assert_eq!(before, shop.files());
    for word in ["Include", "Merge", "ShapeFromFile"] {
        let file = shop.root.join("scripts/more.geo");
        std::fs::write(&file, format!("// {word} \"a\"\nx = 1;\n{word} \"other.geo\";\n")).unwrap();
        let (place, m) = told(shop.build("m", json!({"file": "scripts/more.geo", "unit": "m"})));
        assert!(
            place == "/params/file" && m.contains("line 3") && m.contains(word),
            "{m}"
        );
        std::fs::remove_file(&file).unwrap();
    }
    assert!(shop.calls().is_empty(), "nothing of this starts Gmsh");
    for (mode, words) in [
        ("no volume", "no usable mesh of volume cells"),
        ("no name", "without a name"),
    ] {
        shop.set("mode", mode);
        let (place, m) = told(shop.build("m", good.clone()));
        assert!(place == "/params/file" && m.contains(words), "{m}");
    }
    shop.set("mode", "good");
    let (_, m) = told(shop.build(
        "m",
        json!({"file": "scripts/duct.geo", "unit": "m", "s": 1.5, "top": 1.2}),
    ));
    assert!(m.contains("no shape for s = 1.5"), "{m}");
    assert_eq!(before, shop.files());
}

#[test]
fn b3_verify_runs_the_script_again() {
    let shop = Shop::new("b3");
    shop.build("m", json!({"file": "scripts/duct.geo", "unit": "mm", "s": 0.8}))
        .unwrap();
    let verify = || shop.ws.build_mesh(&json!({"name": "m", "verify": true}));
    let r = verify().unwrap();
    assert_eq!(
        (&r["equal"], &r["converter"]["same_version"]),
        (&json!(true), &json!(true)),
        "{r}"
    );
    shop.set("version", "4.16.0");
    let r = verify().unwrap();
    let note = r["converter"]["note"].as_str().unwrap();
    assert!(
        r["equal"] == true && note.contains("4.15.2") && note.contains("4.16.0"),
        "{r}"
    );
    std::fs::write(shop.root.join("scripts/duct.geo"), format!("{DUCT} ")).unwrap();
    let (_, m) = told(verify());
    assert!(m.contains("scripts/duct.geo is not the file"), "{m}");
    std::fs::write(shop.root.join("scripts/duct.geo"), DUCT).unwrap();
    std::env::remove_var(FOLDERS);
    let e = verify().expect_err("verify starts the script too");
    assert!(e.message.contains(FOLDERS), "{}", e.message);
}

#[test]
fn s1_a_script_runs_only_from_a_folder_that_the_user_allows() {
    let shop = Shop::new("s1");
    let outside = fresh("s1-outside");
    for d in ["other", "scripts-too"] {
        std::fs::create_dir_all(shop.root.join(d)).unwrap();
    }
    let good = json!({"file": "scripts/duct.geo", "unit": "m"});
    let before = shop.files();
    let there = |p: &str| shop.root.join(p).into_os_string();
    let several = std::env::join_paths([there("other"), outside.clone().into_os_string()]).unwrap();
    for (what, value) in [
        ("absent", None),
        ("empty", Some(OsString::new())),
        ("relative", Some("scripts".into())),
        ("a dot", Some(".".into())),
        ("others", Some(several)),
        ("a name that begins alike", Some(there("scripts-too"))),
        ("the script itself", Some(there("scripts/duct.geo"))),
        ("no folder", Some(there("nowhere"))),
    ] {
        match value {
            Some(v) => std::env::set_var(FOLDERS, v),
            None => std::env::remove_var(FOLDERS),
        }
        let (place, m) = told(shop.build("m", good.clone()));
        println!("S1 {what}: {m}");
        assert!(
            place == "/params/file" && m.contains(FOLDERS) && m.contains("any program"),
            "{what}: {m}"
        );
    }
    // a link that leads out of an allowed folder
    std::fs::write(outside.join("evil.geo"), DUCT).unwrap();
    std::env::set_var(FOLDERS, shop.root.join("scripts"));
    let way = shop.root.join("scripts/way");
    link(&outside, &way);
    for file in ["scripts/way/evil.geo", "scripts/../../evil.geo"] {
        let (_, m) = told(shop.build("m", json!({"file": file, "unit": "m"})));
        println!("S1 {file}: {m}");
    }
    let _ = std::fs::remove_dir(&way).or_else(|_| std::fs::remove_file(&way));
    assert_eq!(before, shop.files());
    assert!(shop.calls().is_empty(), "the stand-in never started");

    // the folder by another name is that folder
    let by_link = outside.join("scripts");
    link(&shop.root.join("scripts"), &by_link);
    let plain = |p: &Path| p.to_string_lossy().trim_start_matches(r"\\?\").to_string();
    let round = format!(
        "{0}{1}other{1}..{1}scripts",
        plain(&shop.root),
        std::path::MAIN_SEPARATOR
    );
    for (i, entry) in [by_link.clone().into_os_string(), round.into()].into_iter().enumerate() {
        println!("S1 allowed as {}", entry.to_string_lossy());
        std::env::set_var(FOLDERS, std::env::join_paths([there("other"), entry]).unwrap());
        shop.build(&format!("m{i}"), good.clone()).unwrap();
    }
    let _ = std::fs::remove_dir(&by_link).or_else(|_| std::fs::remove_file(&by_link));
}

#[test]
fn s2_nothing_but_the_environment_allows_a_script() {
    let shop = Shop::new("s2");
    std::env::remove_var(FOLDERS);
    let folder = shop.root.join("scripts").to_string_lossy().into_owned();
    let set = format!("{FOLDERS} = '{folder}'\n");
    for file in [".env", ".rcfd/config.toml", "scripts/.env"] {
        let at = shop.root.join(file);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, &set).unwrap();
    }
    let before = shop.files();
    let good = json!({"file": "scripts/duct.geo", "unit": "m"});
    let mut as_number = good.clone();
    as_number[FOLDERS] = json!(folder);
    let outer = json!({"name": "m", "family": "surface", "params": good, FOLDERS: folder});
    for r in [
        shop.build("m", good.clone()),
        shop.build("m", as_number),
        shop.ws.build_mesh(&outer),
    ] {
        let e = r.expect_err("refused");
        assert!(e.message.contains(FOLDERS), "{}", e.message);
    }
    assert_eq!(before, shop.files());
    assert!(shop.calls().is_empty(), "the stand-in never started");
}

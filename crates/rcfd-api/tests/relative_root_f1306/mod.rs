#![allow(dead_code)]
//! The folders of the F-1306 tests (ADR 1375), shared by `rcfd-api`, `rcfd-cli` and `rcfd-mcp`: a root `a/b/proj` with a flow case and
//! a solid case on one Gmsh box, and the same files in a folder `out` one, two and three levels above it.

use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fmt::Write;
use std::path::{Path, PathBuf};

/// A structured hexahedral box `[0, 1] x [0, 1] x [z0, z1]` of `n` cells as Gmsh 2.2 text: the surface groups `low` (z0),
/// `high` (z1) and `side`, the volume group `volume`.
fn box_msh(n: [usize; 3], z0: f64, z1: f64, low: &str, high: &str, side: &str, volume: &str) -> String {
    let [nx, ny, nz] = n;
    let id = |i: usize, j: usize, k: usize| 1 + i + (nx + 1) * (j + (ny + 1) * k);
    let mut s = format!(
        "$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n4\n2 1 \"{low}\"\n2 2 \"{high}\"\n2 3 \"{side}\"\n3 4 \
         \"{volume}\"\n$EndPhysicalNames\n$Nodes\n{}\n",
        (nx + 1) * (ny + 1) * (nz + 1)
    );
    for k in 0..=nz {
        for j in 0..=ny {
            for i in 0..=nx {
                let z = z0 + (z1 - z0) * k as f64 / nz as f64;
                writeln!(
                    s,
                    "{} {} {} {z}",
                    id(i, j, k),
                    i as f64 / nx as f64,
                    j as f64 / ny as f64
                )
                .unwrap();
            }
        }
    }
    let mut e: Vec<String> = Vec::new();
    let mut quad = |g: usize, a: [usize; 4]| e.push(format!("3 2 {g} {g} {} {} {} {}", a[0], a[1], a[2], a[3]));
    for j in 0..ny {
        for i in 0..nx {
            quad(1, [id(i, j, 0), id(i, j + 1, 0), id(i + 1, j + 1, 0), id(i + 1, j, 0)]);
            quad(
                2,
                [id(i, j, nz), id(i + 1, j, nz), id(i + 1, j + 1, nz), id(i, j + 1, nz)],
            );
        }
    }
    for k in 0..nz {
        for i in 0..nx {
            quad(3, [id(i, 0, k), id(i + 1, 0, k), id(i + 1, 0, k + 1), id(i, 0, k + 1)]);
            quad(
                3,
                [id(i, ny, k), id(i, ny, k + 1), id(i + 1, ny, k + 1), id(i + 1, ny, k)],
            );
        }
        for j in 0..ny {
            quad(3, [id(0, j, k), id(0, j, k + 1), id(0, j + 1, k + 1), id(0, j + 1, k)]);
            quad(
                3,
                [id(nx, j, k), id(nx, j + 1, k), id(nx, j + 1, k + 1), id(nx, j, k + 1)],
            );
        }
    }
    for k in 0..nz {
        for j in 0..ny {
            for i in 0..nx {
                let c = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)];
                let mut h = String::from("5 2 4 4");
                for kk in [k, k + 1] {
                    for (a, b) in c {
                        write!(h, " {}", id(a, b, kk)).unwrap();
                    }
                }
                e.push(h);
            }
        }
    }
    writeln!(s, "$EndNodes\n$Elements\n{}", e.len()).unwrap();
    for (i, x) in e.iter().enumerate() {
        writeln!(s, "{} {x}", i + 1).unwrap();
    }
    s + "$EndElements\n"
}

/// A flow case on the mesh file `mesh`, with `more` appended.
pub fn flow(mesh: &str, more: &str) -> String {
    format!(
        "title = \"f1306 flow\"\n[mesh]\nsource = \"file\"\nfile = {}\n[physics]\nnu = 0.01\n[boundaries.low]\nvelocity = \"fixed\"\n\
         [boundaries.high]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n[boundaries.side]\nvelocity = \"fixed\"\n[solver]\n\
         algorithm = \"simplec\"\nconvection = \"upwind\"\nmax_iterations = 5\ntolerance_u = 1e-14\ntolerance_p = 1e-14\n{more}",
        json!(mesh)
    )
}

/// A solid case on the mesh file `mesh`, with `more` appended (its `[output]` too).
pub fn solid(mesh: &str, more: &str) -> String {
    format!(
        "title = \"f1306 solid\"\n[mesh]\nsource = \"file\"\nfile = {}\n[materials.steel]\nyoungs_modulus = \"200 GPa\"\n\
         poisson_ratio = 0.3\ndensity = 7850.0\n[constraints.base]\nset = \"low\"\ncomponents = [\"x\", \"y\", \"z\"]\n\
         [loads.p]\nkind = \"traction\"\nset = \"high\"\ntraction = [0.0, 0.0, 1000.0]\n{more}",
        json!(mesh)
    )
}

/// `link` -> the folder `target`; a junction on Windows, which needs no privilege.
pub fn folder_link(target: &Path, link: &Path) {
    #[cfg(unix)]
    std::os::unix::fs::symlink(target, link).unwrap();
    #[cfg(windows)]
    assert!(std::process::Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .arg(link.to_string_lossy().replace('/', "\\"))
        .arg(target.to_string_lossy().replace('/', "\\"))
        .output()
        .unwrap()
        .status
        .success());
}

/// The folders of one server.
pub struct Folder {
    pub top: PathBuf,
}

impl Folder {
    /// In the folder `at` of the test's own, with the name `tag`.
    pub fn new(at: &Path, tag: &str) -> Folder {
        let top = at.join(format!("f1306_{}_{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&top);
        std::fs::create_dir_all(&top).unwrap();
        // one spelling: absolute, without the prefix that `canonicalize` gives
        let top = top.canonicalize().unwrap().to_string_lossy().replace("\\\\?\\", "");
        let f = Folder { top: top.into() };
        let mesh = box_msh([4, 4, 4], 0.0, 1.0, "low", "high", "side", "volume");
        for d in ["a/b/out", "a/out", "out", "a/b/proj/in"] {
            f.put(&format!("{d}/m.msh"), &mesh);
            f.put(&format!("{d}/o.toml"), &flow("m.msh", ""));
            f.put(&format!("{d}/s.toml"), &solid("m.msh", ""));
            f.put(&format!("{d}/sub/keep.txt"), "x");
        }
        f.put("a/b/proj/meshes/m.msh", &mesh);
        f.put("a/b/proj/cases/flow.toml", &flow("m.msh", ""));
        f.put("a/b/proj/cases/m.msh", &mesh);
        for at in ["a/b/proj", "a/b/proj/cases"] {
            folder_link(&f.top.join("a/b/out"), &f.top.join(at).join("lk"));
        }
        f
    }

    pub fn put(&self, name: &str, text: &str) {
        let p = self.top.join(name);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }

    pub fn root(&self) -> PathBuf {
        ["a", "b", "proj"].iter().fold(self.top.clone(), |p, s| p.join(s))
    }

    /// The outside files, one to three levels above the root, as written from `cases` or from the root: an id and the prefix of a leaf.
    pub fn seeds(&self, from_cases: bool) -> Vec<(String, String)> {
        let near = if from_cases { "../" } else { "" };
        let mut v: Vec<(String, String)> = (1..=3)
            .map(|n| (format!("up {n}"), format!("{near}{}out/", "../".repeat(n))))
            .collect();
        let abs = self.top.join("out").to_string_lossy().replace('\\', "/");
        v.push(("absolute".into(), format!("{abs}/")));
        v.push(("link".into(), "lk/".into()));
        v
    }

    /// Every file outside the root, with its bytes.
    pub fn outside(&self) -> BTreeMap<String, Vec<u8>> {
        let mut out = BTreeMap::new();
        let mut stack = vec![self.top.clone()];
        while let Some(d) = stack.pop() {
            for e in std::fs::read_dir(&d).unwrap().flatten() {
                let p = e.path();
                if p == self.root() {
                    continue;
                }
                let name = p.strip_prefix(&self.top).unwrap().to_string_lossy().into_owned();
                if p.is_dir() {
                    out.insert(name, Vec::new());
                    stack.push(p);
                } else {
                    out.insert(name, std::fs::read(&p).unwrap());
                }
            }
        }
        out
    }

    /// `v` without the name of this folder, times and durations.
    pub fn plain(&self, v: &Value) -> Value {
        let top = self.top.to_string_lossy().into_owned();
        let forms = [top.replace('\\', "\\\\"), top.clone(), top.replace('\\', "/")];
        match v {
            Value::String(s) => {
                // a text that is JSON itself is compared as what it says
                if let Some(x) = serde_json::from_str::<Value>(s)
                    .ok()
                    .filter(|x| x.is_object() || x.is_array())
                {
                    return self.plain(&x);
                }
                json!(forms.iter().fold(s.clone(), |s, f| s.replace(f.as_str(), "TOP")))
            }
            Value::Array(a) => json!(a.iter().map(|x| self.plain(x)).collect::<Vec<_>>()),
            Value::Object(o) => Value::Object(
                o.iter()
                    .filter(|(k, _)| !["elapsed_s", "wall_s", "created", "resolved", "seconds"].contains(&k.as_str()))
                    .map(|(k, x)| (k.clone(), self.plain(x)))
                    .collect(),
            ),
            x => x.clone(),
        }
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        for at in ["lk", "cases/lk"] {
            let link = self.root().join(at);
            #[cfg(unix)]
            let _ = std::fs::remove_file(link);
            #[cfg(windows)]
            let _ = std::fs::remove_dir(link);
        }
        let _ = std::fs::remove_dir_all(&self.top);
    }
}

/// The roots of the registration: a name, the working folder below `top` and the root as given. With a drive and no slash, on Windows,
/// it starts from the working folder of that drive, which is the process's own.
pub fn roots(f: &Folder) -> Vec<(&'static str, PathBuf, String)> {
    let b = f.top.join("a").join("b");
    let mut v = vec![
        ("proj", b.clone(), "proj".to_string()),
        (".", f.root(), ".".into()),
        ("../proj", b.join("out"), "../proj".into()),
        ("./proj/", b.clone(), "./proj/".into()),
    ];
    if cfg!(windows) {
        let drive = f.top.to_string_lossy()[..2].to_string();
        v.push(("drive", b, format!("{drive}proj")));
    }
    v
}

/// Prints the rows and fails with every one that is not met.
pub fn report(id: &str, rows: &[(String, bool)]) {
    for (t, ok) in rows {
        let t: String = t.chars().take(600).collect();
        println!("  {t}: {}", if *ok { "met" } else { "MISSED" });
    }
    let met = rows.iter().filter(|r| r.1).count();
    println!(
        "{id}: {met} of {}: {}",
        rows.len(),
        if met == rows.len() { "met" } else { "MISSED" }
    );
    assert!(met == rows.len() && !rows.is_empty(), "{id}");
}

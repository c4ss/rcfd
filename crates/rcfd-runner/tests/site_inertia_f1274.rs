//! F-1274 (ADR 1317), check S1: a run on a site carries the solid case that a motion's `inertia_from` names, with that case's
//! mesh file, and gives the local run's bytes. The site is the `exec` site of the tests of ADR 0739: a second folder on this
//! machine.

use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::{Duration, Instant};

const RUNNER: &str = env!("CARGO_BIN_EXE_rcfd-runner");

/// The solved rotor of F-1261's test, two steps.
const ROTOR: &str = "[mesh]\ngenerator = \"annulus_3d_cylindrical_interface\"\nnx = 48\nnx_right = 40\nny = 3\nnz = 1\nny_right = 3\n\
    nz_right = 1\nr_in = 1.0\nr_interface = 1.5\nr_out = 2.0\nlz = 0.1\n\n[mesh.sliding]\nmotion = \"rotor\"\nrotor_walls = \"rotating\"\n\n\
    [physics]\nnu = 1.0\n\n[boundaries.inner]\nvelocity = \"fixed\"\n\n[boundaries.outer]\nvelocity = \"fixed\"\n\n\
    [boundaries.zmin]\nvelocity = \"symmetry\"\n\n[boundaries.zmax]\nvelocity = \"symmetry\"\n\n\
    [solver]\nalgorithm = \"piso\"\ndt = 0.005\nend_time = 0.01\n\n\
    [motions.rotor]\nregion = \"rotor\"\nkind = \"solved\"\naxis = [0.0, 0.0, 1.0]\n\n\
    [motions.rotor.initial]\nangular_velocity = 1.0\n\n\
    [motions.rotor.inertia_from]\nsolid_case = \"../solid/box.toml\"\nset = \"all\"\n";

/// The project, the site's work folder and the sites file, in a folder of the test's own.
struct Env {
    root: PathBuf,
    project: PathBuf,
    work: PathBuf,
}

impl Env {
    fn new() -> Env {
        let engine = Path::new(RUNNER).parent().unwrap();
        let rcfd = engine.join(format!("rcfd{}", std::env::consts::EXE_SUFFIX));
        assert!(rcfd.is_file(), "{} missing (cargo build -p rcfd-cli)", rcfd.display());
        let root = std::env::temp_dir().join(format!("rcfd_site_f1274_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let (project, work) = (root.join("proj"), root.join("site"));
        for d in ["cases", "solid", "meshes", ".rcfd"] {
            std::fs::create_dir_all(project.join(d)).unwrap();
        }
        let config = json!({"max_runs": 2, "cpu_threads": 8, "mem_budget_mb": 100_000, "poll_ms": 100,
            "adopt_probe_ms": 500, "cancel_grace_ms": 10_000});
        std::fs::write(project.join(".rcfd/runner-config.json"), config.to_string()).unwrap();
        let manifest = json!({"name": "f1274 test", "created": "now"});
        std::fs::write(project.join("rcfd-project.json"), manifest.to_string()).unwrap();
        let sites = format!(
            "[site.fake]\nkind = \"exec\"\nengine = {}\nwork = {}\nmax_runs = 2\ncpu_threads = 8\nmem_budget_mb = 100000\n\
             confirmed = \"exec\"\n",
            json!(engine.display().to_string()),
            json!(work.display().to_string())
        );
        std::fs::write(root.join("sites.toml"), sites).unwrap();
        Env { root, project, work }
    }

    fn runner(&self, args: &[&str], project: &Path) -> Output {
        let mut c = Command::new(RUNNER);
        c.env("RCFD_SITES_FILE", self.root.join("sites.toml"))
            .env("RCFD_TEST_EXEC_SITES", "1")
            .args(args)
            .arg("--project")
            .arg(project)
            .arg("--quiet");
        out_by_file(c, &self.root)
    }

    /// Starts `case` and waits for its end: the run's folder and its last status.
    fn run(&self, case: &str, extra: &[&str]) -> (PathBuf, Value) {
        let o = self.runner(&[&["start", case], extra].concat(), &self.project);
        assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
        let dir = self
            .project
            .join("runs")
            .join(String::from_utf8_lossy(&o.stdout).trim());
        let t0 = Instant::now();
        loop {
            let st: Value = std::fs::read(dir.join("status.json"))
                .ok()
                .and_then(|b| serde_json::from_slice(&b).ok())
                .unwrap_or(Value::Null);
            if ["finished", "failed", "cancelled"].iter().any(|s| st["state"] == *s) {
                return (dir, st);
            }
            assert!(t0.elapsed() < Duration::from_secs(120), "{}: {st}", dir.display());
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}

impl Drop for Env {
    fn drop(&mut self) {
        let _ = self.runner(&["shutdown"], &self.project);
        for m in std::fs::read_dir(self.work.join("projects"))
            .into_iter()
            .flatten()
            .flatten()
        {
            let _ = self.runner(&["shutdown"], &m.path());
        }
        if !std::thread::panicking() {
            let _ = std::fs::remove_dir_all(&self.root);
        }
    }
}

/// The output of `c` through files, not pipes: on Windows a runner the command starts inherits its handles (ADR 0146),
/// so a pipe would stay open until that runner exits.
fn out_by_file(mut c: Command, dir: &Path) -> Output {
    use std::sync::atomic::{AtomicU64, Ordering};
    static N: AtomicU64 = AtomicU64::new(0);
    let n = N.fetch_add(1, Ordering::SeqCst);
    std::fs::create_dir_all(dir).unwrap();
    let (o, e) = (dir.join(format!("out-{n}.txt")), dir.join(format!("err-{n}.txt")));
    let status = c
        .stdin(std::process::Stdio::null())
        .stdout(std::fs::File::create(&o).unwrap())
        .stderr(std::fs::File::create(&e).unwrap())
        .status()
        .unwrap();
    Output {
        status,
        stdout: std::fs::read(&o).unwrap_or_default(),
        stderr: std::fs::read(&e).unwrap_or_default(),
    }
}

#[test]
fn s1_a_site_run_carries_the_solid_case_of_inertia_from() {
    let env = Env::new();
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let solid = std::fs::read_to_string(crates.join("rcfd-api/tests/solid_cases/gmsh_uniaxial.toml")).unwrap();
    let old = "\"../../../rcfd-io/tests/data/tet_v4.1_ascii.msh\"";
    assert!(solid.contains(old));
    std::fs::write(
        env.project.join("solid/box.toml"),
        solid.replace(old, "\"../meshes/tet.msh\""),
    )
    .unwrap();
    std::fs::copy(
        crates.join("rcfd-io/tests/data/tet_v4.1_ascii.msh"),
        env.project.join("meshes/tet.msh"),
    )
    .unwrap();
    let case = env.project.join("cases/rotor.toml");
    std::fs::write(&case, ROTOR).unwrap();
    let case = case.display().to_string();
    let (local, a) = env.run(&case, &[]);
    let (remote, b) = env.run(&case, &["--site", "fake"]);
    let mut out = vec![
        (format!("local {a}"), a["state"] == "finished"),
        (format!("site {b}"), b["state"] == "finished"),
    ];
    for f in ["output/solution.vtu", "output/motions/rotor.csv"] {
        let (l, r) = (std::fs::read(local.join(f)), std::fs::read(remote.join(f)));
        let sizes = [&l, &r].map(|x| x.as_ref().map_or(0, Vec::len));
        out.push((
            format!("{f}: {sizes:?} bytes"),
            l.is_ok_and(|l| r.is_ok_and(|r| l == r && !l.is_empty())),
        ));
    }
    for (t, ok) in &out {
        println!("S1: {t}: {}", if *ok { "met" } else { "MISSED" });
    }
    assert!(out.iter().all(|r| r.1), "S1");
}

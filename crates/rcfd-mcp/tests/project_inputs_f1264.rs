//! F-1264 (ADR 1310): a run started in a project reads the files its case names from inside the project only. Checks T1 to
//! T4, V1, E1 and E2 of the registration; every row prints its numbers and `met` or `MISSED` before the one assertion of its
//! test. The runs are started with the runner's client: the refusal tested is the runner's and the solver's, whatever a tool
//! asks before it submits. The file names nothing that the base commit does not have, so that E1 and E2 are recorded there.

mod common;

use common::Mcp;
use rcfd_api::case::Case;
use rcfd_api::solid_case::run_solid_case_any;
use rcfd_io::native_mesh::{write_file, NativeMesh};
use rcfd_runner::client::Client;
use rcfd_runner::records::{RunSettings, RunState};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::Duration;

const OUTSIDE: &str = "outside the sandbox";
/// Recorded from the base commit 2d22d2325: the controls through the runner (E1), the runs by hand (E2).
const RECORDED: [u64; 2] = [0x277c_983e_f3ba_9467, 0x8889_12d7_24e3_f85b];

/// Prints the rows and fails with every one that is not met.
fn report(id: &str, rows: &[(String, bool)]) {
    for (t, ok) in rows {
        println!("{id}: {t}: {}", if *ok { "met" } else { "MISSED" });
    }
    assert!(rows.iter().all(|r| r.1), "{id}");
}

/// FNV-1a 64, going on from `h`.
fn digest(h: u64, bytes: &[u8]) -> u64 {
    bytes
        .iter()
        .fold(h, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x0000_0100_0000_01b3))
}

const START: u64 = 0xcbf2_9ce4_8422_2325;

fn exe(name: &str) -> PathBuf {
    let p = common::binaries().with_file_name(format!("{name}{}", std::env::consts::EXE_SUFFIX));
    assert!(p.is_file(), "{} missing", p.display());
    p
}

fn text_of(o: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    )
}

// ---- the cases ----

const BODY: &str = "[boundaries.lid]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n[boundaries.walls]\nvelocity = \"fixed\"\n\
    [solver]\nalgorithm = \"simplec\"\nconvection = \"upwind\"\nmax_iterations = 3\n";
const CAVITY: &str = "[mesh]\ngenerator = \"cavity_2d\"\nnx = 6\nny = 6\n[physics]\nnu = 0.01\n";

fn cavity(tail: &str) -> String {
    format!("{CAVITY}{BODY}{tail}")
}

fn on_mesh(file: &str) -> String {
    format!(
        "[mesh]\nsource = \"file\"\nfile = {}\n[physics]\nnu = 0.01\n{BODY}",
        json!(file)
    )
}

fn chemistry(mechanism: &str, thermo: &str) -> String {
    format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = 3\nny = 3\n[physics]\nnu = 0.01\nrho = 1.0\n\
         [boundaries.xmin]\nvelocity = \"fixed\"\n[boundaries.xmax]\nvelocity = \"fixed\"\n\
         [boundaries.ymin]\nvelocity = \"fixed\"\n[boundaries.ymax]\nvelocity = \"fixed\"\n\
         [solver]\nalgorithm = \"piso\"\ndt = 1e-3\nend_time = 2e-3\n\
         [species.A]\ndiffusivity = 1e-5\ninitial = 1.0\n[species.B]\ndiffusivity = 1e-5\ninitial = 0.0\nremainder = true\n\
         [chemistry]\nmodel = \"finite_rate\"\ndensity = 1.0\ntemperature = 1000.0\nmechanism = {}\nthermo = {}\n",
        json!(mechanism),
        json!(thermo)
    )
}

/// The profile of the lid from a table.
fn table(file: &str) -> String {
    cavity(&format!("[tables.lid]\nfile = {}\ninputs = [\"x\"]\n", json!(file))).replace(
        "velocity_value = [1.0, 0.0, 0.0]",
        "velocity_value = [1.0, 0.0, 0.0]\nprofile = \"lid\"",
    )
}

fn udf(file: &str) -> String {
    cavity(&format!("[udf.u]\nfile = {}\nmonitor = true\n", json!(file)))
}

fn restart(from: &str, source: &str) -> String {
    cavity(&format!(
        "[restart]\nfrom = {}\nsource_case = {}\n",
        json!(from),
        json!(source)
    ))
}

/// The solved rotor of F-1261's test, two steps.
fn rotor(file: &str) -> String {
    format!(
        "[mesh]\ngenerator = \"annulus_3d_cylindrical_interface\"\nnx = 48\nnx_right = 40\nny = 3\nnz = 1\nny_right = 3\nnz_right = 1\n\
         r_in = 1.0\nr_interface = 1.5\nr_out = 2.0\nlz = 0.1\n\n[mesh.sliding]\nmotion = \"rotor\"\nrotor_walls = \"rotating\"\n\n\
         [physics]\nnu = 1.0\n\n[boundaries.inner]\nvelocity = \"fixed\"\n\n[boundaries.outer]\nvelocity = \"fixed\"\n\n\
         [boundaries.zmin]\nvelocity = \"symmetry\"\n\n[boundaries.zmax]\nvelocity = \"symmetry\"\n\n\
         [solver]\nalgorithm = \"piso\"\ndt = 0.005\nend_time = 0.01\n\n\
         [motions.rotor]\nregion = \"rotor\"\nkind = \"solved\"\naxis = [0.0, 0.0, 1.0]\n\n\
         [motions.rotor.initial]\nangular_velocity = 1.0\n\n\
         [motions.rotor.inertia_from]\nsolid_case = {}\nset = \"all\"\n",
        json!(file)
    )
}

const STEEL: &str = "\n[materials.steel]\nyoungs_modulus = 2.1e11\npoisson_ratio = 0.3\ndensity = 7.85\n";

/// A bar of `8 x 2 x 2` cells from `x0`, made by the solid case itself, then `tail`.
fn bar(x0: f64, tail: &str) -> String {
    format!(
        "[mesh]\nelement = \"hex8\"\norigin = [{x0:?}, 0.0, 0.0]\nlengths = [0.5, 0.1, 0.08]\ndivisions = [8, 2, 2]\n{STEEL}\n\
         [constraints.c]\nset = \"xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n\
         [loads.g]\nkind = \"gravity\"\nacceleration = [0.0, -9.81, 0.0]\n{tail}"
    )
}

fn with_part(part: &str) -> String {
    bar(
        0.5,
        &format!("\n[superelements.half]\nfile = {}\nset = \"xmin\"\n", json!(part)),
    )
}

fn solid_mesh(file: &str) -> String {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("../rcfd-api/tests/solid_cases/gmsh_uniaxial.toml");
    let t = std::fs::read_to_string(p).unwrap();
    let old = "\"../../../rcfd-io/tests/data/tet_v4.1_ascii.msh\"";
    assert!(t.contains(old));
    t.replace(old, &json!(file).to_string())
}

/// `A => B` and its constant-`cp` thermodynamic data, as `rcfd_reactor::toy::isomer_texts` writes them.
fn isomer() -> (String, String) {
    let mech = "ELEMENTS X/20.0/ END\nSPECIES A B END\nREACTIONS\nA => B  1.0E2 0.0 0.0\nEND\n";
    let mut thermo = String::from("THERMO ALL\n   200.000  1000.000  6000.000\n");
    let f = |v: &[f64]| v.iter().map(|x| format!("{x:>15.8e}")).collect::<String>();
    for name in ["A", "B"] {
        let head = format!(
            "{name:<18}{:<6}X   1               G{:>10.3}{:>10.3}{:>8.2}",
            "TOY", 200.0, 6000.0, 1000.0
        );
        let rows = [
            head,
            f(&[2.5, 0.0, 0.0, 0.0, 0.0]),
            f(&[0.0, 4.0, 2.5, 0.0, 0.0]),
            f(&[0.0, 0.0, 0.0, 4.0]),
        ];
        for (i, r) in rows.iter().enumerate() {
            thermo += &format!("{r:<79}{}\n", i + 1);
        }
    }
    (mech.into(), thermo + "END\n")
}

/// `(module (func (export "rcfd_abi_version") (result i32) i32.const 1)
///          (func (export "monitor") (param f64 x 9) (result f64) local.get 4))`
fn wasm() -> Vec<u8> {
    let mut m = b"\0asm\x01\0\0\0".to_vec();
    let mut section = |id: u8, body: Vec<u8>| {
        m.push(id);
        m.push(body.len() as u8);
        m.extend(body);
    };
    let mut types = vec![2, 0x60, 0, 1, 0x7f, 0x60, 9];
    types.extend([0x7c; 9]);
    types.extend([1, 0x7c]);
    section(1, types);
    section(3, vec![2, 0, 1]);
    let mut exports = vec![2];
    for (i, n) in ["rcfd_abi_version", "monitor"].iter().enumerate() {
        exports.push(n.len() as u8);
        exports.extend(n.bytes());
        exports.extend([0, i as u8]);
    }
    section(7, exports);
    section(10, vec![2, 4, 0, 0x41, 1, 0x0b, 4, 0, 0x20, 4, 0x0b]);
    m
}

/// `link` to the folder `target` (a junction on Windows, which needs no privilege).
fn dir_link(target: &Path, link: &Path) {
    #[cfg(unix)]
    std::os::unix::fs::symlink(target, link).unwrap();
    #[cfg(windows)]
    {
        let native = |p: &Path| p.to_string_lossy().replace('/', "\\");
        let made = Command::new("cmd")
            .args(["/C", "mklink", "/J", &native(link), &native(target)])
            .output()
            .unwrap();
        assert!(made.status.success(), "{made:?}");
    }
}

// ---- the folder ----

/// One case of the project: its name, the key that leads to the file, its text.
struct Seed {
    name: &'static str,
    key: &'static str,
    text: String,
}

/// `project` and `outside` in a folder of the test's own; the same good files lie in both.
struct Folder {
    dir: PathBuf,
    client: Client,
}

impl Folder {
    fn new(tag: &str) -> Folder {
        let dir = common::scratch(&format!("f1264-{tag}"));
        let project = dir.join("project");
        rcfd_project::Project::create(&project, "f1264", "test").unwrap();
        for d in ["cases", "meshes", ".rcfd"] {
            std::fs::create_dir_all(project.join(d)).unwrap();
        }
        let config = json!({"max_runs": 4, "cpu_threads": 8, "mem_budget_mb": 100_000, "poll_ms": 50,
                            "adopt_probe_ms": 500, "cancel_grace_ms": 10_000});
        std::fs::write(project.join(".rcfd/runner-config.json"), config.to_string()).unwrap();
        let f = Folder {
            client: Client::new(&project, exe("rcfd-runner")),
            dir,
        };
        for d in ["outside", "project/data"] {
            f.fill(d);
        }
        // the recipe's source must lie below its folder, so an outside one is reached through a link there
        dir_link(&f.dir.join("outside"), &project.join("meshes/out"));
        dir_link(&project.join("data"), &project.join("meshes/in"));
        std::fs::copy(project.join("data/a.rcfdmesh"), project.join("meshes/a.rcfdmesh")).unwrap();
        for (name, source) in [
            ("out-file", "out/a.rcfdmesh"),
            ("out-folder", "out/foam"),
            ("in-file", "a.rcfdmesh"),
        ] {
            let hash = rcfd_project::filehash::hash_path(&project.join("meshes").join(source))
                .unwrap()
                .hash;
            let v = json!({"form": 1, "source": {"path": source, "hash": hash}, "steps": []});
            f.put(&format!("project/meshes/{name}.recipe.json"), v.to_string());
        }
        f.put("project/cases/source-out.toml", on_mesh("../../outside/a.rcfdmesh"));
        f
    }

    /// The files of every key, in the folder `d`.
    fn fill(&self, d: &str) {
        let at = |n: &str| self.dir.join(d).join(n);
        std::fs::create_dir_all(self.dir.join(d)).unwrap();
        let case = Case::parse_toml(&cavity("")).unwrap();
        let mesh = NativeMesh {
            mesh: Some(rcfd_api::sim::build_mesh(&case).unwrap()),
            ..Default::default()
        };
        write_file(at("a.rcfdmesh"), &mesh).unwrap();
        self.put(&format!("{d}/plain.toml"), cavity(""));
        let (mechanism, thermo) = isomer();
        self.put(&format!("{d}/a.mech"), mechanism);
        self.put(&format!("{d}/a.thermo"), thermo);
        self.put(&format!("{d}/t.csv"), "x,ux\n0,0.5\n1,1.0\n");
        self.put(&format!("{d}/u.wasm"), wasm());
        self.put(&format!("{d}/bar.toml"), bar(0.0, ""));
        self.put(
            &format!("{d}/part.toml"),
            bar(
                0.0,
                "\n[reduction]\ninterface = \"xmax\"\nmodes = 3\nfile = \"part.cms\"\n",
            ),
        );
        run_solid_case_any(at("part.toml"), None).unwrap();
        let tet = Path::new(env!("CARGO_MANIFEST_DIR")).join("../rcfd-io/tests/data/tet_v4.1_ascii.msh");
        std::fs::copy(tet, at("tet.msh")).unwrap();
        for (what, out) in [("convert", at("foam")), ("run", at("first"))] {
            let mut c = Command::new(exe("rcfd"));
            c.arg(what).arg(at("plain.toml"));
            if what == "run" {
                c.arg("--out");
            }
            let o = c.arg(out).output().unwrap();
            // 5: the last iteration is reached
            let code = o.status.code();
            assert!(matches!(code, Some(0 | 5)), "{what}: {code:?} {}", text_of(&o));
        }
    }

    fn put(&self, name: &str, text: impl AsRef<[u8]>) {
        std::fs::write(self.dir.join(name), text).unwrap();
    }

    fn project(&self) -> PathBuf {
        self.dir.join("project")
    }

    /// The seeds and controls whose files lie in the folder that `at` names for a file.
    fn cases(&self, at: &dyn Fn(&str) -> String) -> Vec<Seed> {
        let inside = |n: &str| format!("../data/{n}");
        let s = |name, key, text| Seed { name, key, text };
        vec![
            s("mesh", "mesh.file", on_mesh(&at("a.rcfdmesh"))),
            s(
                "mechanism",
                "chemistry.mechanism",
                chemistry(&at("a.mech"), &inside("a.thermo")),
            ),
            s(
                "thermo",
                "chemistry.thermo",
                chemistry(&inside("a.mech"), &at("a.thermo")),
            ),
            s("table", "tables.lid.file", table(&at("t.csv"))),
            s("udf", "udf.u.file", udf(&at("u.wasm"))),
            s("restart", "restart.from", restart(&at("first/restart.rcfd"), "")),
            s(
                "source",
                "restart.source_case",
                restart(&inside("first/restart.rcfd"), &at("plain.toml")),
            ),
            s(
                "inertia",
                "motions.rotor.inertia_from.solid_case",
                rotor(&at("bar.toml")),
            ),
            s("solid mesh", "mesh.file", solid_mesh(&at("tet.msh"))),
            s("solid part", "superelements.half.file", with_part(&at("part.cms"))),
        ]
    }

    /// The 23 seeds.
    fn seeds(&self) -> Vec<Seed> {
        let absolute = self.dir.join("outside").to_string_lossy().replace('\\', "/");
        let mut v = self.cases(&|n| format!("../../outside/{n}"));
        v.extend(self.cases(&|n| format!("{absolute}/{n}")));
        for name in ["out-file", "out-folder"] {
            v.push(Seed {
                name: if name == "out-file" {
                    "recipe of a file"
                } else {
                    "recipe of a folder"
                },
                key: "mesh.file",
                text: on_mesh(&format!("../meshes/{name}.recipe.json")),
            });
        }
        v.push(Seed {
            name: "the source case's mesh",
            key: "restart.source_case",
            text: restart("../data/first/restart.rcfd", "source-out.toml"),
        });
        v
    }

    /// The same cases with every file inside the project (the case with a reduced part is not run in a project, ADR 0840), and
    /// one mesh behind a link that leads inside.
    fn controls(&self) -> Vec<Seed> {
        let mut v = self.cases(&|n| format!("../data/{n}"));
        v.retain(|s| s.name != "solid part");
        v.push(Seed {
            name: "recipe",
            key: "mesh.file",
            text: on_mesh("../meshes/in-file.recipe.json"),
        });
        v.push(Seed {
            name: "link",
            key: "mesh.file",
            text: on_mesh("../meshes/in/a.rcfdmesh"),
        });
        v
    }

    /// Writes each case as `cases/<tag><i>.toml`; the paths.
    fn write(&self, tag: &str, seeds: &[Seed]) -> Vec<PathBuf> {
        seeds
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let p = self.project().join(format!("cases/{tag}{i}.toml"));
                std::fs::write(&p, &s.text).unwrap();
                p
            })
            .collect()
    }

    /// Runs the cases through the runner: the id, the state, the reason and whether a solver was launched.
    fn run_all(&self, cases: &[PathBuf], settings: &RunSettings) -> Vec<(String, RunState, String, bool)> {
        let ids: Vec<String> = cases.iter().map(|c| self.client.submit(c, settings).unwrap()).collect();
        self.client.ensure_runner().unwrap();
        ids.into_iter()
            .map(|id| {
                let st = self.client.wait(&id, Duration::from_secs(120)).unwrap();
                let events = std::fs::read_to_string(self.project().join("runs").join(&id).join("events.jsonl"));
                let launched = events.unwrap().contains("\"launched\"");
                (id, st.state, st.reason.unwrap_or_default(), launched)
            })
            .collect()
    }

    /// The digest of the files in `dir` that repeat from run to run, the test's folder and the run's id taken out.
    fn digest_of(&self, h: u64, dir: &Path, id: &str) -> u64 {
        let mut files = Vec::new();
        let mut stack = vec![dir.to_path_buf()];
        while let Some(d) = stack.pop() {
            for e in std::fs::read_dir(d).unwrap().flatten() {
                if e.path().is_dir() {
                    stack.push(e.path());
                } else {
                    files.push(e.path());
                }
            }
        }
        files.sort();
        let own = self.dir.to_string_lossy().into_owned();
        let forms = [own.replace('\\', "\\\\"), own.replace('\\', "/"), own];
        files.iter().fold(h, |h, p| {
            let name = p.strip_prefix(dir).unwrap().to_string_lossy().replace('\\', "/");
            let mut bytes = std::fs::read(p).unwrap();
            if let Ok(t) = std::str::from_utf8(&bytes) {
                let t = forms.iter().fold(t.to_string(), |t, f| t.replace(f.as_str(), "<dir>"));
                let t = if id.is_empty() { t } else { t.replace(id, "<id>") };
                bytes = t.into_bytes();
            }
            let d = digest(digest(START, name.as_bytes()), &bytes);
            if std::env::var_os("F1264_FILES").is_some() {
                println!("FILE {name} {d:#018x} {} bytes", bytes.len());
            }
            digest(h, &d.to_le_bytes())
        })
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = self.client.shutdown(Duration::from_secs(10));
        // the links first: what they lead to is not theirs to remove
        for l in ["out", "in"] {
            let l = self.project().join("meshes").join(l);
            let _ = std::fs::remove_dir(&l).or_else(|_| std::fs::remove_file(&l));
        }
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// The digest `d` against `want` of the base. It was recorded on Windows; elsewhere the mathematics library may round otherwise,
/// and the digest is printed only.
fn row(what: &str, d: u64, want: u64) -> (String, bool) {
    (
        format!("{what}: digest {d:#018x} (base {want:#018x})"),
        d == want || !cfg!(windows),
    )
}

fn refused(reason: &str, key: &str) -> bool {
    reason.contains(key) && reason.contains(OUTSIDE) && reason.contains("import_mesh")
}

// ---- the rows ----

#[test]
fn t1_t2_a_project_run_refuses_each_outside_file_at_its_key() {
    let f = Folder::new("t1");
    let seeds = f.seeds();
    let mut out = vec![(format!("{} seeds", seeds.len()), seeds.len() == 23)];
    let paths = f.write("t", &seeds);
    for (s, (_, state, reason, launched)) in seeds.iter().zip(f.run_all(&paths, &RunSettings::default())) {
        let ok = state == RunState::Failed && refused(&reason, s.key) && !launched;
        out.push((format!("T1 {}: {state:?}, launched {launched}, {reason:?}", s.name), ok));
    }
    let settings = RunSettings {
        mem_mb: Some(50),
        ..RunSettings::default()
    };
    for (i, s) in seeds.iter().enumerate().take(10) {
        if !["mesh", "restart", "solid mesh"].contains(&s.name) {
            continue;
        }
        for (id, state, reason, _) in f.run_all(&paths[i..=i], &settings) {
            let step = f.client.status(&id).unwrap().step;
            out.push((
                format!("T2 {} with mem_mb: {state:?}, step {step}, {reason:?}", s.name),
                state == RunState::Failed && refused(&reason, s.key) && step == 0,
            ));
        }
    }
    report("T1, T2", &out);
}

fn inputs(case: &Path, root: Option<&Path>) -> (i32, String) {
    let mut c = Command::new(exe("rcfd"));
    c.arg("check").arg(case).args(["--inputs", "--json"]);
    if let Some(r) = root {
        c.arg("--root").arg(r);
    }
    let o = c.output().unwrap();
    (o.status.code().unwrap_or(-1), text_of(&o))
}

#[test]
fn t3_t4_the_inputs_of_a_site_run_and_the_example_projects() {
    let f = Folder::new("t3");
    let seeds = f.seeds();
    let paths = f.write("t", &seeds);
    let mut out = Vec::new();
    for (s, p) in seeds.iter().zip(&paths) {
        let flow = !s.name.starts_with("solid");
        if !flow || !["mesh.file", "tables.lid.file", "restart.from", "restart.source_case"].contains(&s.key) {
            continue;
        }
        let (code, text) = inputs(p, Some(&f.project()));
        let (free, _) = inputs(p, None);
        // the line of the refused key holds no hash
        let hashed = text
            .find('{')
            .and_then(|i| {
                serde_json::Deserializer::from_str(&text[i..])
                    .into_iter::<Value>()
                    .next()?
                    .ok()
            })
            .and_then(|v| {
                let of = v["inputs"].as_array()?.iter().find(|x| x["key"] == s.key)?.clone();
                Some(of.get("hash").is_some())
            })
            .unwrap_or(false);
        let ok = code == 3 && text.contains(s.key) && text.contains(OUTSIDE) && !hashed && free == 0;
        out.push((
            format!("T3 {}: exit {code}, hash {hashed}; without --root exit {free}", s.name),
            ok,
        ));
    }
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut n = 0;
    for folder in ["example-projects", "example-projects-linux"] {
        for p in std::fs::read_dir(repo.join(folder))
            .unwrap()
            .flatten()
            .map(|e| e.path())
        {
            for c in std::fs::read_dir(p.join("cases")).into_iter().flatten().flatten() {
                let (code, text) = inputs(&c.path(), Some(&p));
                n += 1;
                if code != 0 {
                    out.push((format!("T4 {}: exit {code} {text}", c.path().display()), false));
                }
            }
        }
    }
    out.push((format!("T4 {n} example cases asked"), n > 0));
    report("T3, T4", &out);
}

#[test]
fn v1_e1_a_case_that_validates_runs_with_its_bytes() {
    let f = Folder::new("v1");
    let seeds = f.seeds();
    let controls = f.controls();
    f.write("t", &seeds);
    let paths = f.write("c", &controls);
    let mut out = Vec::new();
    {
        let mut mcp = Mcp::start(&["--project", &f.project().to_string_lossy()]);
        let mut errors = |case: String| -> Vec<String> {
            let r = mcp.call("validate_case", json!({"case": case}));
            assert_eq!(r["isError"], false, "{r}");
            let ds = r["structuredContent"]["diagnostics"].as_array().unwrap().clone();
            ds.iter()
                .filter(|d| d["severity"] == "error")
                .map(|d| format!("{} {}", d["path"], d["message"]))
                .collect()
        };
        for (i, s) in seeds.iter().enumerate() {
            let e = errors(format!("cases/t{i}.toml"));
            out.push((format!("V1 seed {}: {e:?}", s.name), !e.is_empty()));
        }
        for (i, s) in controls.iter().enumerate().filter(|(_, s)| s.name != "link") {
            let e = errors(format!("cases/c{i}.toml"));
            out.push((format!("V1 inside {}: {e:?}", s.name), e.is_empty()));
        }
    }
    let mut h = START;
    for (s, (id, state, reason, _)) in controls.iter().zip(f.run_all(&paths, &RunSettings::default())) {
        println!("RUN {}", s.name);
        let dir = f.project().join("runs").join(&id);
        if dir.join("output").is_dir() {
            h = f.digest_of(h, &dir.join("output"), &id);
            h = digest(h, &std::fs::read(dir.join("residuals.jsonl")).unwrap());
        }
        out.push((
            format!("V1 run {}: {state:?} {reason:?}", s.name),
            state == RunState::Finished,
        ));
    }
    out.push(row("E1 output of the controls", h, RECORDED[0]));
    report("V1, E1", &out);
}

#[test]
fn e2_runs_by_hand_read_outside_files_as_before() {
    let f = Folder::new("e2");
    let seeds = f.seeds();
    let paths = f.write("t", &seeds);
    let mut out = Vec::new();
    let mut h = START;
    for (i, s) in seeds.iter().enumerate().filter(|(i, _)| *i < 10 || *i >= 20) {
        println!("RUN {}", s.name);
        let to = f.dir.join(format!("by-hand/{i}"));
        std::fs::create_dir_all(&to).unwrap();
        let mut c = Command::new(exe(if s.name.starts_with("solid") {
            "rcfd-solid-run"
        } else {
            "rcfd"
        }));
        let o = c.arg("run").arg(&paths[i]).arg("--out").arg(&to).output().unwrap();
        let code = o.status.code().unwrap_or(-1);
        // a case with a reduced part is not run as a project run (ADR 0840): it gets past its files and ends there
        let good = if s.name == "solid part" {
            code == 2
        } else {
            matches!(code, 0 | 5)
        };
        out.push((format!("E2 {}: exit {code}", s.name), good));
        if !good {
            println!("{}", text_of(&o));
        }
        h = f.digest_of(h, &to, "");
    }
    out.push(row("E2 output by hand", h, RECORDED[1]));
    report("E2", &out);
}

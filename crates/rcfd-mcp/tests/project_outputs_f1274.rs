//! F-1274 (ADR 1317): a run started in a project writes no file outside its run's output folder by a name taken from its case.
//! Checks W1 to W4, L1, I1, E1 and E2 of the registration; every row prints its numbers and `met` or `MISSED` before the one
//! assertion of its test. The runs are started with the runner's client, so that the refusal tested is the runner's and the
//! solver's. The file names nothing that the base commit does not have, so that E1 and E2 are recorded there.

mod common;

use common::Mcp;
use rcfd_api::case::Case;
use rcfd_api::solid_case::run_solid_case_any;
use rcfd_io::native_mesh::{write_file, NativeMesh};
use rcfd_mesh::edit::merge_patches;
use rcfd_project::filehash::hash_path;
use rcfd_runner::client::Client;
use rcfd_runner::records::{RunSettings, RunState};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::Duration;

const OUTSIDE: &str = "outside the run's output folder";
/// The settings' own refusal: the name of an object has letters, digits, `_` and `-` only.
const NO_NAME: &str = "invalid object name";
/// So a patch that a mesh file calls otherwise has no `boundaries` entry, which every solver with wall files asks for.
const NO_CONDITION: &str = "no boundary condition for mesh patch";
/// Recorded from the base commit 1da1015d4: the controls through the runner (E1), the runs by hand (E2).
const RECORDED: [u64; 2] = [0x71b8_3afc_ae39_2b80, 0xdcac_2442_9a97_1620];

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

/// The solved rotor of F-1261's test, two steps, its motion named `name`.
fn rotor(name: &str) -> String {
    let name = json!(name);
    format!(
        "[mesh]\ngenerator = \"annulus_3d_cylindrical_interface\"\nnx = 48\nnx_right = 40\nny = 3\nnz = 1\nny_right = 3\nnz_right = 1\n\
         r_in = 1.0\nr_interface = 1.5\nr_out = 2.0\nlz = 0.1\n\n[mesh.sliding]\nmotion = {name}\nrotor_walls = \"rotating\"\n\n\
         [physics]\nnu = 1.0\n\n[boundaries.inner]\nvelocity = \"fixed\"\n\n[boundaries.outer]\nvelocity = \"fixed\"\n\n\
         [boundaries.zmin]\nvelocity = \"symmetry\"\n\n[boundaries.zmax]\nvelocity = \"symmetry\"\n\n\
         [solver]\nalgorithm = \"piso\"\ndt = 0.005\nend_time = 0.01\n\n\
         [motions.{name}]\nregion = \"rotor\"\nkind = \"solved\"\naxis = [0.0, 0.0, 1.0]\ninertia = 1.0\n\n\
         [motions.{name}.initial]\nangular_velocity = 1.0\n"
    )
}

/// A chain of one stage of two time steps.
fn stage(name: &str) -> String {
    let name = json!(name);
    cavity(&format!("[chain]\nsequence = [{name}]\n[chain.stages.{name}]\n"))
        .replace("simplec", "piso")
        .replace("max_iterations = 3", "dt = 0.01\nend_time = 0.02")
}

fn sample(name: &str) -> String {
    cavity(&format!(
        "[postprocessing.samples.{}]\ntype = \"line\"\np0 = [0.1, 0.5, 0.0]\np1 = [0.9, 0.5, 0.0]\n",
        json!(name)
    ))
}

const SIDE: &str = "[boundaries.side]\nvelocity = \"fixed\"\n";

/// The square of the mesh file `file`, with the file of each wall patch asked for.
fn walls(file: &str) -> String {
    on_mesh(file)
        .replace("[boundaries.walls]\nvelocity = \"fixed\"\n", SIDE)
        .replace("boundaries.lid", "boundaries.ymax")
        + "[postprocessing]\nderived = [\"wall_shear\"]\n"
}

const BAR: &str = "[mesh]\nelement = \"hex8\"\nlengths = [1.0, 0.1, 0.1]\ndivisions = [6, 1, 1]\n\n\
    [materials.steel]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.0\ndensity = 7850.0\n\n\
    [constraints.root]\nset = \"xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n";
const TIP: &str = "\n[loads.tip]\nkind = \"nodal_force\"\nset = \"xmax\"\nforce = [0.25, 0.0, 0.0]\n";

/// A case whose key `key` names the file `file`; its other output files keep their own names.
fn solid(key: &str, file: &str) -> String {
    let file = json!(file);
    let random = |extra: String| {
        format!(
            "{BAR}{TIP}\n[random_vibration]\nmodes = 1\ndamping_ratio = 0.02\nthreads = 1\nspectrum_frequencies = [0.0, 12619.67]\n\
             spectrum_values = [1.0, 1.0]\nset = \"xmax\"\ncomponents = [\"x\"]\n{extra}"
        )
    };
    match key {
        "output.vtu" => format!("{BAR}{TIP}\n[output]\nvtu = {file}\n"),
        "output.report" => format!("{BAR}{TIP}\n[output]\nreport = {file}\n"),
        "reduction.file" => format!("{BAR}{TIP}\n[reduction]\ninterface = \"xmax\"\nmodes = 2\nfile = {file}\n"),
        "rotating.table" => {
            format!("{BAR}\n[rotating]\naxis = [0.0, 0.0, 1.0]\nspeeds = [0.0, 10.0]\nmodes = 2\ntable = {file}\n")
        }
        "mass_properties.file" => {
            format!("{BAR}{TIP}\n[mass_properties]\nsets = [\"all\"]\nfile = {file}\n")
        }
        "random_vibration.table" => random(format!("table = {file}\n")),
        "random_vibration.stress_table" => random(format!("stress = true\nstress_table = {file}\n")),
        _ => panic!("no case for the output key {key}"),
    }
}

fn solid_mesh(file: &str) -> String {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("../rcfd-api/tests/solid_cases/gmsh_uniaxial.toml");
    let t = std::fs::read_to_string(p).unwrap();
    let old = "\"../../../rcfd-io/tests/data/tet_v4.1_ascii.msh\"";
    assert!(t.contains(old));
    t.replace(old, &json!(file).to_string())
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

/// One case of the project: what it is, the key whose name leads outside, the words of its refusal, its text.
struct Seed {
    name: String,
    key: String,
    words: &'static str,
    text: String,
}

/// `project` and `outside` in a folder of the test's own.
struct Folder {
    dir: PathBuf,
    client: Client,
}

impl Folder {
    fn new(tag: &str) -> Folder {
        let dir = common::scratch(&format!("f1274-{tag}"));
        let project = dir.join("project");
        rcfd_project::Project::create(&project, "f1274", "test").unwrap();
        for d in ["cases", "meshes", ".rcfd", "solid", "../outside"] {
            std::fs::create_dir_all(project.join(d)).unwrap();
        }
        let config = json!({"max_runs": 4, "cpu_threads": 8, "mem_budget_mb": 100_000, "poll_ms": 50,
                            "adopt_probe_ms": 500, "cancel_grace_ms": 10_000});
        std::fs::write(project.join(".rcfd/runner-config.json"), config.to_string()).unwrap();
        Folder {
            client: Client::new(&project, exe("rcfd-runner")),
            dir,
        }
    }

    fn project(&self) -> PathBuf {
        self.dir.join("project")
    }

    /// The folder `outside` as a case writes it.
    fn outside(&self) -> String {
        self.dir.join("outside").to_string_lossy().replace('\\', "/")
    }

    /// `meshes/<file>`: a square whose three resting walls are the one patch `walls`; the lid is `ymax`.
    fn mesh(&self, file: &str, walls: &str) -> String {
        let square = cavity("")
            .replace("cavity_2d", "box_2d")
            .replace("boundaries.lid", "boundaries.ymax");
        let square = square.replace("boundaries.walls", "boundaries.ymin");
        let mesh = rcfd_api::sim::build_mesh(&Case::parse_toml(&square).unwrap()).unwrap();
        let mesh = NativeMesh {
            mesh: Some(merge_patches(&mesh, &["xmin", "xmax", "ymin"], walls).unwrap()),
            ..Default::default()
        };
        write_file(self.project().join("meshes").join(file), &mesh).unwrap();
        format!("../meshes/{file}")
    }

    /// The 18 solid seeds.
    fn solid_seeds(&self) -> Vec<Seed> {
        let o = self.outside();
        let mut v = Vec::new();
        for (i, key) in rcfd_api::solid_case::OUTPUT_KEYS.iter().enumerate() {
            let mut files = vec![format!("../evil{i}"), format!("{o}/evil{i}")];
            if key.starts_with("output.") {
                files.push(format!("../../../../outside/evil{i}-up"));
                files.push(format!("x/../../evil{i}-down-up"));
            }
            v.extend(files.into_iter().map(|f| Seed {
                name: format!("{key} = {f:?}"),
                key: key.to_string(),
                words: OUTSIDE,
                text: solid(key, &f),
            }));
        }
        v
    }

    /// The 8 flow seeds.
    fn flow_seeds(&self) -> Vec<Seed> {
        let o = self.outside();
        let mut v = Vec::new();
        let mut add = |key: &str, words, name: &str, text| {
            v.push(Seed {
                name: format!("{key} {name:?}"),
                key: key.into(),
                words,
                text,
            })
        };
        for n in [format!("{o}/evil-m1"), format!("{o}//evil-m2")] {
            add("motions", NO_NAME, &n, rotor(&n));
        }
        for n in [format!("{o}/evil-s1"), "../../../../outside/evil-s2".into()] {
            add("chain.stages", NO_NAME, &n, stage(&n));
        }
        for n in ["x/../../evil-l1", "x/../../../../../outside/evil-l2"] {
            add("postprocessing.samples", NO_NAME, n, sample(n));
        }
        for (i, n) in ["x/../../evil-p1", "x/../../../../../outside/evil-p2"]
            .iter()
            .enumerate()
        {
            let file = self.mesh(&format!("p{i}.rcfdmesh"), n);
            add("boundaries.x/..", NO_CONDITION, n, walls(&file).replace(SIDE, ""));
        }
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
            if std::env::var_os("F1274_FILES").is_some() {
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

fn refused(reason: &str, s: &Seed) -> bool {
    reason.contains(&s.key) && reason.contains(s.words) && !reason.contains("import_mesh")
}

/// Every file below `dir` with its bytes, the folders `skip` left out.
fn files(dir: &Path, skip: &[PathBuf]) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut out = BTreeMap::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for p in std::fs::read_dir(d).unwrap().flatten().map(|e| e.path()) {
            if skip.contains(&p) {
                continue;
            }
            if p.is_dir() {
                stack.push(p);
            } else {
                out.insert(p.clone(), std::fs::read(&p).unwrap());
            }
        }
    }
    out
}

// ---- the rows ----

#[test]
fn w1_to_w4_a_project_run_refuses_each_name_that_leads_outside() {
    let f = Folder::new("w1");
    let solid_seeds = f.solid_seeds();
    let flow = f.flow_seeds();
    let mut out = vec![(
        format!("{} solid and {} flow seeds", solid_seeds.len(), flow.len()),
        (solid_seeds.len(), flow.len()) == (18, 8),
    )];
    let (a, b) = (f.write("s", &solid_seeds), f.write("f", &flow));
    let skip = [f.project().join("runs"), f.project().join(".rcfd")];
    let before = files(&f.dir, &skip);
    for (id, seeds, paths) in [("W1", &solid_seeds, &a), ("W3", &flow, &b)] {
        for (s, (_, state, reason, launched)) in seeds.iter().zip(f.run_all(paths, &RunSettings::default())) {
            let ok = state == RunState::Failed && refused(&reason, s) && !launched;
            out.push((
                format!("{id} {}: {state:?}, launched {launched}, {reason:?}", s.name),
                ok,
            ));
        }
    }
    let settings = RunSettings {
        mem_mb: Some(50),
        ..RunSettings::default()
    };
    let first = |key: &str| solid_seeds.iter().position(|s| s.key == key).unwrap();
    let (vtu, report_) = (first("output.vtu"), first("output.report"));
    for (s, p) in [
        (&solid_seeds[vtu], &a[vtu]),
        (&solid_seeds[report_], &a[report_]),
        (&flow[0], &b[0]),
        (&flow[2], &b[2]),
        (&flow[6], &b[6]),
    ] {
        for (id, state, reason, _) in f.run_all(std::slice::from_ref(p), &settings) {
            let step = f.client.status(&id).unwrap().step;
            out.push((
                format!("W2 {} with mem_mb: {state:?}, step {step}, {reason:?}", s.name),
                state == RunState::Failed && refused(&reason, s) && step == 0,
            ));
        }
    }
    let after = files(&f.dir, &skip);
    let new: Vec<_> = after.keys().filter(|p| before.get(*p) != after.get(*p)).collect();
    out.push((
        format!("W4 {} files before, {} after, new {new:?}", before.len(), after.len()),
        before == after,
    ));
    let named: Vec<PathBuf> = files(&f.project().join("runs"), &[])
        .into_keys()
        .filter(|p| p.to_string_lossy().contains("evil"))
        .collect();
    out.push((
        format!("W4 in the runs, by a name of a case: {named:?}"),
        named.is_empty(),
    ));
    report("W1 to W4", &out);
}

#[test]
fn l1_validate_case_and_a_run_agree_on_links_that_stay_inside() {
    let f = Folder::new("l1");
    let at = |n: &str| f.project().join("data").join(n);
    std::fs::create_dir_all(f.project().join("data")).unwrap();
    f.mesh("../data/a.rcfdmesh", "side");
    let tet = Path::new(env!("CARGO_MANIFEST_DIR")).join("../rcfd-io/tests/data/tet_v4.1_ascii.msh");
    std::fs::copy(tet, at("tet.msh")).unwrap();
    std::fs::write(at("part.toml"), solid("reduction.file", "part.cms")).unwrap();
    run_solid_case_any(at("part.toml"), None).unwrap();
    for n in ["a.rcfdmesh", "tet.msh", "part.cms"] {
        std::fs::copy(at(n), f.dir.join("outside").join(n)).unwrap();
    }
    dir_link(&f.project().join("data"), &f.project().join("meshes/in"));
    dir_link(&f.dir.join("outside"), &f.project().join("meshes/out"));
    let seeds = |link: &str| {
        let s = |key: &str, text| Seed {
            name: format!("{key} behind the link {link}"),
            key: key.into(),
            words: "",
            text,
        };
        let part = json!(format!("../meshes/{link}/part.cms"));
        vec![
            s(
                "mesh.file",
                on_mesh(&format!("../meshes/{link}/a.rcfdmesh"))
                    .replace("boundaries.walls", "boundaries.side")
                    .replace("boundaries.lid", "boundaries.ymax"),
            ),
            s("mesh.file", solid_mesh(&format!("../meshes/{link}/tet.msh"))),
            s(
                "superelements.half.file",
                format!("{BAR}{TIP}\n[superelements.half]\nfile = {part}\nset = \"xmax\"\n"),
            ),
        ]
    };
    let (inside, outside) = (seeds("in"), seeds("out"));
    let paths = f.write("i", &inside);
    f.write("o", &outside);
    let mut out = Vec::new();
    {
        let mut mcp = Mcp::start(&["--project", &f.project().to_string_lossy()]);
        for (tag, list) in [("i", &inside), ("o", &outside)] {
            for (i, s) in list.iter().enumerate() {
                let r = mcp.call("validate_case", json!({"case": format!("cases/{tag}{i}.toml")}));
                assert_eq!(r["isError"], false, "{r}");
                let at_key: Vec<String> = r["structuredContent"]["diagnostics"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter(|d| d["severity"] == "error" && d["path"].as_str().unwrap_or("").contains(&s.key))
                    .map(|d| d["message"].to_string())
                    .collect();
                out.push((format!("L1 {}: {at_key:?}", s.name), at_key.is_empty() == (tag == "i")));
            }
        }
    }
    for (s, (_, state, reason, _)) in inside.iter().zip(f.run_all(&paths[..2], &RunSettings::default())) {
        out.push((
            format!("L1 run, {}: {state:?} {reason:?}", s.name),
            state == RunState::Finished,
        ));
    }
    report("L1", &out);
}

#[test]
fn i1_check_inputs_lists_the_solid_case_of_inertia_from_and_its_files_once() {
    let f = Folder::new("i1");
    let p = f.project();
    let blade = |up: &str| {
        solid_mesh(&format!("{up}meshes/tet.msh"))
            + &format!("\n[superelements.half]\nfile = \"{up}meshes/part.cms\"\nset = \"inlet\"\n")
    };
    std::fs::write(p.join("solid/blade.toml"), blade("../")).unwrap();
    std::fs::write(f.dir.join("outside/blade.toml"), blade("../project/")).unwrap();
    std::fs::write(p.join("meshes/tet.msh"), "a mesh, not read").unwrap();
    std::fs::write(p.join("meshes/part.cms"), "a part, not read").unwrap();
    let text = |file: &str| {
        let from = format!(
            "[motions.one.inertia_from]\nsolid_case = {}\nset = \"all\"\n",
            json!(file)
        );
        rotor("one").replace("inertia = 1.0\n", "")
            + &from
            + "[motions.two]\nregion = \"stator\"\nkind = \"solved\"\naxis = [0.0, 0.0, 1.0]\n"
            + &from.replace("motions.one", "motions.two")
    };
    let ask = |name: &str, file: &str| {
        let c = p.join("cases").join(name);
        std::fs::write(&c, text(file)).unwrap();
        let mut cmd = Command::new(exe("rcfd"));
        cmd.arg("check").arg(&c).args(["--inputs", "--json", "--root"]).arg(&p);
        let o = cmd.output().unwrap();
        let v: Value = serde_json::from_slice(&o.stdout).unwrap_or_else(|e| panic!("{e}: {}", text_of(&o)));
        (o.status.code().unwrap_or(-1), v["inputs"].as_array().unwrap().clone())
    };
    let mut out = Vec::new();
    let (code, list) = ask("in.toml", "../solid/blade.toml");
    out.push((
        format!("I1 exit {code}, {} files", list.len()),
        code == 0 && list.len() == 3,
    ));
    for (key, file) in [
        ("motions.one.inertia_from.solid_case", "solid/blade.toml"),
        ("mesh.file", "meshes/tet.msh"),
        ("superelements.half.file", "meshes/part.cms"),
    ] {
        let want = hash_path(&p.join(file)).unwrap();
        let hits: Vec<&Value> = list
            .iter()
            .filter(|i| i["key"].as_str().unwrap().ends_with(key))
            .collect();
        let ok = hits.len() == 1 && hits[0]["hash"] == want.hash.as_str() && hits[0]["bytes"] == want.bytes;
        out.push((format!("I1 {key}: {hits:?}"), ok));
    }
    let (code, list) = ask("out.toml", "../../outside/blade.toml");
    out.push((
        format!("I1 outside: exit {code}, {list:?}"),
        code == 3
            && list.len() == 1
            && list[0]["key"] == "motions.one.inertia_from.solid_case"
            && list[0]["error"].is_string()
            && list[0].get("hash").is_none(),
    ));
    report("I1", &out);
}

#[test]
fn e1_names_that_stay_inside_keep_their_bytes() {
    let f = Folder::new("e1");
    let mesh = f.mesh("w.rcfdmesh", "side");
    let s = |name: &str, text| Seed {
        name: name.into(),
        key: String::new(),
        words: "",
        text,
    };
    let mut controls = vec![
        s("vtu", solid("output.vtu", "./named.vtu")),
        s("report", solid("output.report", "named.json")),
        s("motion", rotor("rotor")),
        s("stage", stage("st-a")),
        s("sample", sample("s1")),
        s("patch", walls(&mesh)),
    ];
    if cfg!(windows) {
        // elsewhere the folder `sub` must exist
        controls.push(s("vtu down and up", solid("output.vtu", "sub/../named.vtu")));
    }
    let paths = f.write("c", &controls);
    let mut out = Vec::new();
    let mut h = START;
    for (s, (id, state, reason, _)) in controls.iter().zip(f.run_all(&paths, &RunSettings::default())) {
        println!("RUN {}", s.name);
        let dir = f.project().join("runs").join(&id).join("output");
        if dir.is_dir() {
            h = f.digest_of(h, &dir, &id);
        }
        out.push((
            format!("E1 run {}: {state:?} {reason:?}", s.name),
            state == RunState::Finished,
        ));
    }
    out.push(row("E1 output of the controls", h, RECORDED[0]));
    report("E1", &out);
}

#[test]
fn e2_runs_by_hand_write_where_the_case_says() {
    let f = Folder::new("e2");
    let o = f.outside();
    let seeds: Vec<(&str, String)> = vec![
        ("evil.vtu", solid("output.vtu", &format!("{o}/evil.vtu"))),
        ("evil.json", solid("output.report", "../../outside/evil.json")),
        ("evil-up.vtu", solid("output.vtu", "../../outside/evil-up.vtu")),
        ("evil-abs.json", solid("output.report", &format!("{o}/evil-abs.json"))),
    ];
    let mut out = Vec::new();
    for (i, (file, text)) in seeds.iter().enumerate() {
        let case = f.project().join(format!("cases/h{i}.toml"));
        std::fs::write(&case, text).unwrap();
        let to = f.dir.join(format!("by-hand/{i}"));
        std::fs::create_dir_all(&to).unwrap();
        let mut c = Command::new(exe("rcfd-solid-run"));
        let r = c.arg("run").arg(&case).arg("--out").arg(&to).output().unwrap();
        let code = r.status.code().unwrap_or(-1);
        let made = f.dir.join("outside").join(file).is_file();
        if !made {
            println!("{}", text_of(&r));
        }
        out.push((format!("E2 {file}: exit {code}, written {made}"), code == 0 && made));
    }
    let h = f.digest_of(START, &f.dir.join("outside"), "");
    let h = f.digest_of(h, &f.dir.join("by-hand"), "");
    out.push(row("E2 output by hand", h, RECORDED[1]));
    report("E2", &out);
}

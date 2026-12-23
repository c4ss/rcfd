// ADR 1431: the record of this file, the primary ADR of its tests.
//! F-1353 (ADR 1431): a restart file goes from one system to the other. The meshes of two systems differ in last digits. Rows A1
//! to A3 (the files of both systems), B1 (the number in the message), N1 to N4 (a mesh that is refused). The words of the command
//! line are in the file of the same name in `rcfd-cli`.

mod f1353;

use rcfd_api::case::Case;
use rcfd_api::sim::{build_mesh, Simulation};
use rcfd_io::container::{mesh_from_bytes, mesh_to_bytes, Container};
use rcfd_mesh::mesh::{Mesh, MeshTopology};
use rcfd_post::remap::RemapMethod;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

fn sim(t: &str) -> Simulation {
    let c = Case::parse_toml(t).unwrap_or_else(|e| panic!("{e:?}\n{t}"));
    Simulation::new(&c).unwrap_or_else(|e| panic!("{e:?}\n{t}"))
}

fn tmp(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rcfd_f1353_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn steps(s: &mut Simulation, n: usize) {
    for _ in 0..n {
        s.step();
        assert!(s.failure().is_none(), "{:?}", s.failure());
    }
}

/// Everything a user can read of the state.
fn state(s: &Simulation) -> Vec<(String, Vec<f64>)> {
    let mut out = vec![("flux".into(), s.flux().to_vec()), ("time".into(), vec![s.time()])];
    for name in ["ux", "uy", "uz", "p", "k", "omega", "nut"] {
        if let Ok(v) = s.field(name) {
            assert!(v.iter().all(|x| x.is_finite()), "{name} is not finite");
            out.push((name.to_string(), v));
        }
    }
    out
}

fn bits(s: &Simulation) -> Vec<(String, Vec<u64>)> {
    let as_bits = |(n, v): (String, Vec<f64>)| (n, v.iter().map(|x| x.to_bits()).collect());
    state(s).into_iter().map(as_bits).collect()
}

/// The `restart_mesh_rounding` warnings that `s` has not handed out yet.
fn said(s: &mut Simulation) -> Vec<Value> {
    let all = s.take_runtime_warnings();
    all.into_iter()
        .filter(|w| w["kind"] == "restart_mesh_rounding")
        .collect()
}

fn mesh_in(file: &Path) -> Mesh {
    mesh_from_bytes(Container::read_file(file).unwrap().get("mesh").unwrap()).unwrap()
}

fn mesh_of(t: &str) -> Mesh {
    build_mesh(&Case::parse_toml(t).unwrap()).unwrap()
}

fn largest_distance(a: &Mesh, b: &Mesh) -> f64 {
    let (a, b) = (&a.topology().points, &b.topology().points);
    let d = |p: &[f64; 3], q: &[f64; 3]| ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2) + (p[2] - q[2]).powi(2)).sqrt();
    a.iter().zip(b).map(|(p, q)| d(p, q)).fold(0.0, f64::max)
}

/// Writes the files of this system, for the folder `tests/f1353`: `F1353_WRITE=<folder>` and `--ignored`.
#[test]
#[ignore = "writes the committed files of this system"]
fn write_the_files_of_this_system() {
    let dir = PathBuf::from(std::env::var("F1353_WRITE").expect("F1353_WRITE"));
    for (name, t) in f1353::all() {
        let mut s = sim(&t);
        steps(&mut s, 12);
        s.save_restart(&dir.join(format!("{name}_{}.rcfd", std::env::consts::OS)))
            .unwrap();
    }
}

/// A1 and B1: both files of each sector are restored bit for bit, and only a mesh with other last digits brings the message.
#[test]
fn a1_b1_the_files_of_both_systems_are_continued() {
    for (name, t) in f1353::all() {
        let own = mesh_of(&t);
        let mut others = 0;
        for system in f1353::SYSTEMS {
            let file = f1353::file(name, system);
            let of_file = mesh_in(&file);
            let differs = own.content_hash() != of_file.content_hash();
            others += usize::from(differs);
            let largest = largest_distance(&own, &of_file);
            let c = Container::read_file(&file).unwrap();
            for by_load in [true, false] {
                let id = format!("{name}, {system}, load_restart {by_load}");
                let mut s = sim(&t);
                if by_load {
                    s.load_restart(&file).unwrap_or_else(|e| panic!("{id}: {e}"));
                } else {
                    let r = s.restart_from(&file, RemapMethod::Gradient, None).unwrap();
                    assert_eq!(r["restart"], "exact", "{id}: {r}");
                    assert_eq!(
                        r.get("mesh_rounding"),
                        differs.then(|| json!(largest)).as_ref(),
                        "{id}: {r}"
                    );
                }
                let w = said(&mut s);
                assert_eq!(w.len(), usize::from(differs), "{id}: {w:?}");
                if differs {
                    println!("{id}: {}", w[0]["message"]);
                    assert_eq!(w[0]["largest_difference"], json!(largest), "{id}");
                    let words = w[0]["message"].as_str().unwrap();
                    assert!(words.contains(&format!("{largest:e}")), "{id}: {words}");
                }
                assert!(s.flux() == c.get_f64s("phi").unwrap(), "{id}: flux");
                assert!(s.field("p").unwrap() == c.get_f64s("p").unwrap(), "{id}: p");
                let u = c.get_f64s("u").unwrap();
                for (k, f) in ["ux", "uy", "uz"].iter().enumerate() {
                    let part: Vec<f64> = u.iter().skip(k).step_by(3).copied().collect();
                    assert!(s.field(f).unwrap() == part, "{id}: {f}");
                }
                if name == "sst" {
                    for f in ["k", "omega"] {
                        assert!(
                            s.field(f).unwrap() == c.get_f64s(&format!("turb.{f}")).unwrap(),
                            "{id}: {f}"
                        );
                    }
                }
                // a file written now holds the mesh of this run and the count of the file
                let dir = tmp("a1");
                let again = dir.join("again.rcfd");
                s.save_restart(&again).unwrap();
                assert_eq!(mesh_in(&again).content_hash(), own.content_hash());
                let c = Container::read_file(&again).unwrap();
                let meta: Value = serde_json::from_slice(c.get("meta").unwrap()).unwrap();
                assert_eq!(meta["iteration"], 12, "{id}");
                std::fs::remove_dir_all(&dir).unwrap();
            }
        }
        assert!(others >= 1, "{name}: neither file is of another system");
    }
}

/// A2: 12 steps later the run from the file of the other system is that from the own file, up to the tolerance of the solvers.
#[test]
fn a2_the_continued_runs_agree() {
    for (name, t) in f1353::all() {
        let [a, b] = f1353::SYSTEMS.map(|system| {
            let mut s = sim(&t);
            s.load_restart(&f1353::file(name, system)).unwrap();
            steps(&mut s, 12);
            state(&s)
        });
        for ((f, x), (_, y)) in a.iter().zip(&b).filter(|(x, _)| x.0 != "flux" && x.0 != "time") {
            let size = x.iter().fold(0.0_f64, |m, v| m.max(v.abs()));
            let d = x.iter().zip(y).map(|(p, q)| (p - q).abs()).fold(0.0, f64::max) / size;
            println!("A2 {name} {f}: {d:e}");
            assert!(d <= 1e-8, "{name} {f}: {d:e}");
        }
    }
}

/// A3: a steady file of the other system starts a transient run.
#[test]
fn a3_a_steady_file_starts_a_transient_run() {
    let own = mesh_of(&f1353::steady()).content_hash();
    for system in f1353::SYSTEMS {
        let file = f1353::file("steady", system);
        let differs = own != mesh_in(&file).content_hash();
        let mut s = sim(&f1353::pimple());
        let r = s.restart_from(&file, RemapMethod::Gradient, None).unwrap();
        assert_eq!(r["restart"], "initialised", "{r}");
        assert_eq!(r.get("mesh_rounding").is_some(), differs, "{r}");
        assert_eq!(said(&mut s).len(), usize::from(differs));
        assert!(s.flux() == Container::read_file(&file).unwrap().get_f64s("phi").unwrap());
        steps(&mut s, 2);
    }
}

/// A copy of the file with the mesh that `edit` makes of its own, and the hash of that mesh.
fn planted(file: &Path, to: &Path, edit: &dyn Fn(&mut MeshTopology)) {
    let c = Container::read_file(file).unwrap();
    let mut topo = mesh_in(file).topology().clone();
    edit(&mut topo);
    let mesh = Mesh::from_topology(topo).unwrap();
    let mut meta: Value = serde_json::from_slice(c.get("meta").unwrap()).unwrap();
    meta["mesh_hash"] = json!(format!("{:016x}", mesh.content_hash()));
    let mut d = Container::new();
    for n in c.names() {
        match n {
            "meta" => d.put(n, meta.to_string().into_bytes()),
            "mesh" => d.put(n, mesh_to_bytes(&mesh)),
            _ => d.put(n, c.get(n).unwrap().to_vec()),
        }
    }
    d.write_file(to).unwrap();
}

/// A file of `t` after two steps on this system.
fn fresh(t: &str, dir: &Path) -> PathBuf {
    let f = dir.join("fresh.rcfd");
    let mut s = sim(t);
    steps(&mut s, 2);
    s.save_restart(&f).unwrap();
    f
}

/// Does `load_restart` take the file? A refusal has the words of before, and leaves the simulation as it was, without a message.
fn taken(t: &str, file: &Path) -> bool {
    let mut s = sim(t);
    let before = bits(&s);
    match s.load_restart(file) {
        Ok(()) => {
            assert_eq!(said(&mut s).len(), 1);
            true
        }
        Err(e) => {
            assert!(e.to_string().contains("written for a different mesh"), "{e}");
            assert!(bits(&s) == before, "changed by a refused file");
            assert!(s.take_runtime_warnings().is_empty());
            false
        }
    }
}

/// N1: the bound on the size of the mesh. The largest coordinate of the sector is 2.
#[test]
fn n1_a_difference_above_the_bound_is_refused() {
    let dir = tmp("n1");
    let to = dir.join("moved.rcfd");
    for (name, t) in f1353::all() {
        let file = fresh(&t, &dir);
        for (part, ok) in [(0.9e-10, true), (1.1e-10, false)] {
            planted(&file, &to, &|m| m.points[7][2] += part * 2.0);
            assert_eq!(taken(&t, &to), ok, "{name}: {part:e} of the size");
        }
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

/// N2: the bound on the edges, in cells that are 1e-5 thin in a channel of length 1.
#[test]
fn n2_thin_cells_have_a_bound_of_their_own() {
    let dir = tmp("n2");
    let to = dir.join("moved.rcfd");
    let t = "[mesh]\ngenerator = \"channel_2d\"\nnx = 4\nny = 2\nlx = 1.0\nly = 2e-5\ndepth = 0.1\n[physics]\nnu = 0.1\n\
             [boundaries.inlet]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n\
             [boundaries.outlet]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n[boundaries.walls]\nvelocity = \"fixed\"\n\
             [solver]\nalgorithm = \"simplec\"\nconvection = \"upwind\"\n";
    let file = fresh(t, &dir);
    for (part, ok) in [(0.9e-6, true), (1.1e-6, false)] {
        planted(&file, &to, &|m| m.points[7][0] += part * 1e-5);
        assert_eq!(taken(t, &to), ok, "{part:e} of the edge");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

/// N3: equal points and another topology, a mesh that is not that of the hash, no mesh.
#[test]
fn n3_another_topology_is_refused() {
    let dir = tmp("n3");
    let to = dir.join("other.rcfd");
    let t = f1353::steady();
    let file = fresh(&t, &dir);
    type Edit = Box<dyn Fn(&mut MeshTopology)>;
    let edits: Vec<(&str, Edit)> = vec![
        (
            "patch",
            Box::new(|m| m.patches.iter_mut().find(|p| p.name == "zmin").unwrap().name = "other".into()),
        ),
        (
            "zone",
            Box::new(|m| {
                m.cell_zones.push(rcfd_mesh::mesh::Zone {
                    name: "other".into(),
                    ids: vec![0],
                })
            }),
        ),
        (
            "face",
            Box::new(|m| m.face_points[m.face_offsets[0]..m.face_offsets[1]].rotate_left(1)),
        ),
    ];
    for (id, edit) in &edits {
        planted(&file, &to, edit.as_ref());
        assert!(!taken(&t, &to), "{id}");
    }
    let changed = |mesh: bool| {
        // a point within the bound: the mesh alone would be taken
        planted(&file, &to, &|m| m.points[7][2] += 1e-12);
        let c = Container::read_file(&to).unwrap();
        let mut d = Container::new();
        for n in c.names().into_iter().filter(|n| mesh || *n != "mesh") {
            d.put(n, c.get(n).unwrap().to_vec());
        }
        if mesh {
            d.put("mesh", mesh_to_bytes(&mesh_in(&file)));
        }
        d.write_file(&to).unwrap();
    };
    planted(&file, &to, &|m| m.points[7][2] += 1e-12);
    assert!(taken(&t, &to), "the control");
    changed(true);
    assert!(!taken(&t, &to), "not the mesh of the hash");
    changed(false);
    assert!(!taken(&t, &to), "no mesh");
    std::fs::remove_dir_all(&dir).unwrap();
}

/// N4: `restart_from` with a mesh that is not the same: a laminar file is transferred, a turbulent one refused, as before.
#[test]
fn n4_restart_from_does_what_it_did() {
    let dir = tmp("n4");
    let to = dir.join("moved.rcfd");
    for (name, t) in [("steady", f1353::steady()), ("sst", f1353::sst())] {
        planted(&fresh(&t, &dir), &to, &|m| m.points[7][2] += 1e-6);
        let mut s = sim(&t);
        let before = bits(&s);
        match s.restart_from(&to, RemapMethod::Gradient, None) {
            Ok(r) => {
                assert_eq!((name, &r["restart"]), ("steady", &json!("transferred")), "{r}");
                assert!(r.get("mesh_rounding").is_none(), "{r}");
                assert_eq!(s.iteration(), 0);
            }
            Err(e) => {
                assert_eq!(name, "sst", "{e}");
                assert!(e.to_string().contains("written on another mesh"), "{e}");
                assert!(bits(&s) == before);
            }
        }
        assert!(said(&mut s).is_empty(), "{name}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

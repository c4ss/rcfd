//! ADR 1489 (F-1082): the family `bladed_rotor_head` of `build_mesh` through the MCP server. The checks A1, A2, G1 to G3,
//! Q1 to Q3, EQ, EI, NC, TQ, B, R and S of the registration; M5 is in `rcfd_mesh::rotor_head`. Every test prints its
//! numbers and `met` or `MISSED` per row before its assertion.

mod common;

use common::*;
use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_mcp::policy::Policy;
use rcfd_mcp::McpServer;
use rcfd_mesh::Mesh;
use rcfd_project::Project;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::PI;
use std::path::{Path, PathBuf};

const FAMILY: &str = "bladed_rotor_head";
const STEPS: usize = 5;

/// The rows of one check: printed as they come, asserted at the end.
struct Rows(&'static str, bool);

impl Rows {
    fn row(&mut self, ok: bool, text: impl std::fmt::Display) {
        println!("{}: {text}: {}", self.0, if ok { "met" } else { "MISSED" });
        self.1 &= ok;
    }
    fn end(self) {
        assert!(self.1, "{}: a row is missed", self.0);
    }
}

struct Head {
    root: PathBuf,
    server: McpServer,
}

impl Head {
    fn new(name: &str) -> Head {
        let dir = project(&format!("f1082{name}"));
        let root = Project::open(&dir).unwrap().root().to_path_buf();
        let server = server(&root, Policy::default());
        Head { root, server }
    }

    fn build(&self, name: &str, params: &Value) -> Value {
        ok(&call(
            &self.server,
            "build_mesh",
            json!({"family": FAMILY, "params": params, "name": name}),
        ))
    }

    fn mesh(&self, name: &str) -> Mesh {
        let file = self.root.join(format!("meshes/{name}.rcfdmesh"));
        rcfd_io::native_mesh::read_file(file).unwrap().mesh.unwrap()
    }

    /// The whole answer of `inspect_mesh` with every page of its regions.
    fn inspect(&self, path: &str) -> Value {
        let page = |offset: u64| {
            ok(&call(
                &self.server,
                "inspect_mesh",
                json!({"path": path, "offset": offset, "limit": 200}),
            ))
        };
        let mut whole = page(0);
        while let Some(n) = whole["next_offset"].as_u64() {
            let next = page(n);
            let more = next["regions"].as_array().unwrap().clone();
            whole["regions"].as_array_mut().unwrap().extend(more);
            whole["next_offset"] = next["next_offset"].clone();
        }
        whole
    }
}

/// `a` with the keys of `b`.
fn with(mut a: Value, b: Value) -> Value {
    a.as_object_mut().unwrap().extend(b.as_object().unwrap().clone());
    a
}

/// The heads of the registration.
fn t() -> Value {
    json!({"station_radius": [0.2, 0.6, 1.0], "chord": [0.3, 0.3, 0.2], "twist": [40.0, 30.0, 20.0], "thickness": [0.03, 0.03, 0.02]})
}
fn tp() -> Value {
    with(t(), json!({"passage": true}))
}
fn c() -> Value {
    with(
        t(),
        json!({"n_up": 6, "n_chord": 6, "n_down": 7, "n_side": 5, "n_mid": 1, "n_span": 7, "n_gap": 3, "n_outer": 4}),
    )
}
fn cp() -> Value {
    with(c(), json!({"passage": true}))
}
fn cm() -> Value {
    with(cp(), json!({"twist": [-40.0, -30.0, -20.0]}))
}

/// Every file under `root` with its bytes.
fn snapshot(root: &Path) -> BTreeMap<String, Vec<u8>> {
    let (mut out, mut open) = (BTreeMap::new(), vec![root.to_path_buf()]);
    while let Some(dir) = open.pop() {
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                open.push(p);
            } else {
                let rel = p.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
                out.insert(rel, std::fs::read(&p).unwrap());
            }
        }
    }
    out
}

/// The tables of the reply's `case_entries` as TOML.
fn entries(reply: &Value) -> String {
    let mut s = String::new();
    for (table, named) in reply["case_entries"].as_object().unwrap() {
        for (name, keys) in named.as_object().unwrap() {
            s += &format!("\n[{table}.{name}]\n");
            for (k, v) in keys.as_object().unwrap() {
                s += &format!("{k} = {v}\n");
            }
        }
    }
    s
}

/// The motion of a run: the prescribed speed, a free rotor, or one with its two connectors.
#[derive(Clone, Copy, PartialEq)]
enum Turn {
    Prescribed,
    Free,
    Connectors,
}

/// The run of the registration on the mesh file `file`.
fn case(file: &str, entries: &str, turn: Turn) -> String {
    let (sliding, motion) = match turn {
        Turn::Prescribed => ("angular_velocity = 1.0", ""),
        _ => (
            "motion = \"rotor\"",
            "\n[motions.rotor]\nregion = \"rotor\"\nkind = \"solved\"\naxis = [0.0, 0.0, 1.0]\ninertia = 0.5\n",
        ),
    };
    let connectors = match turn {
        Turn::Connectors => "\n[connectors.drag]\ntype = \"table\"\na = \"rotor.rotation\"\nagainst = \"speed\"\npoints = [[-2.0, 0.02], [-1.0, 0.005], [0.0, 0.0], [1.0, -0.005], [2.0, -0.02]]\n\n[connectors.load]\ntype = \"constant\"\na = \"rotor.rotation\"\nvalue = -0.001\n",
        _ => "",
    };
    format!(
        r#"[mesh]
source = "file"
file = "{file}"

[mesh.sliding]
interface = "rotor"
{sliding}
{entries}{motion}{connectors}
[physics]
nu = 0.05

[initial]
velocity = [0.0, 0.0, 1.0]

[boundaries.inflow]
velocity = "fixed"
velocity_value = [0.0, 0.0, 1.0]

[boundaries.outflow]
velocity = "zero_gradient"
pressure = "fixed"

[boundaries.outer]
velocity = "symmetry"

[boundaries.hub]
velocity = "fixed"

[boundaries.blade]
velocity = "fixed"

[solver]
algorithm = "piso"
convection = "central"
non_orthogonal_correctors = 2
momentum_rel_tol = 1e-10
pressure_rel_tol = 1e-10
momentum_max_iter = 5000
pressure_max_iter = 5000
dt = 0.01
end_time = 10.0
"#
    )
}

/// The fields after the steps: ux, uy, uz, p, face flux, and the angle and speed of a solved rotor.
fn run(root: &Path, text: &str) -> Vec<(&'static str, Vec<f64>)> {
    let case = Case::parse_toml_in(text, &root.join("cases")).unwrap_or_else(|d| panic!("{d:?}\n{text}"));
    let mut sim = Simulation::new(&case).unwrap_or_else(|d| panic!("{d:?}"));
    let n = sim.run(STEPS);
    assert!(n == STEPS && sim.failure().is_none(), "{n} steps, {:?}", sim.failure());
    let mut out: Vec<_> = ["ux", "uy", "uz", "p"]
        .map(|f| (f, sim.field(f).unwrap()))
        .into_iter()
        .collect();
    out.push(("flux", sim.flux().to_vec()));
    if let Some(h) = sim.motion_histories().first() {
        out.push(("angle", h.angle.clone()));
        out.push(("speed", h.speed.clone()));
    }
    out
}

/// The largest difference over the largest value.
fn rel(a: &[f64], b: &[f64]) -> f64 {
    if a.len() != b.len() {
        return f64::INFINITY;
    }
    let size = |v: &mut dyn Iterator<Item = f64>| v.fold(0.0f64, |m, x| m.max(x.abs()));
    let d = size(&mut a.iter().zip(b).map(|(x, y)| x - y));
    let s = size(&mut b.iter().copied());
    if d == 0.0 {
        0.0
    } else {
        d / s
    }
}

fn patch_area(m: &Mesh, name: &str) -> f64 {
    let sf = m.face_area_vectors();
    m.patch(name)
        .unwrap()
        .faces()
        .map(|f| sf[f].iter().map(|x| x * x).sum::<f64>().sqrt())
        .sum()
}

fn volume(m: &Mesh) -> f64 {
    m.cell_volumes().iter().sum()
}

#[test]
fn a1_a2_the_files_the_regions_and_the_sidecar() {
    let mut rows = Rows("A1", true);
    let h = Head::new("a");
    for (name, params, passage) in [("t", t(), false), ("tp", tp(), true)] {
        let before = snapshot(&h.root);
        let reply = h.build(name, &params);
        let after = snapshot(&h.root);
        let changed: Vec<&String> = after.keys().filter(|k| before.get(*k) != after.get(*k)).collect();
        let files = ["rcfdmesh", "rcfdmesh.import.json", "recipe.json"].map(|e| format!("meshes/{name}.{e}"));
        let want: Vec<&String> = files.iter().collect();
        rows.row(
            changed[0] == ".rcfd/edits.jsonl"
                && changed[1..] == want[..]
                && before.keys().all(|k| after.contains_key(k)),
            format!("{name}: files written {changed:?}"),
        );
        let log = |s: &BTreeMap<String, Vec<u8>>| {
            String::from_utf8(s.get(".rcfd/edits.jsonl").cloned().unwrap_or_default()).unwrap()
        };
        let (old, new) = (log(&before), log(&after));
        let line: Value = serde_json::from_str(new[old.len()..].trim()).unwrap_or_default();
        let listed: BTreeMap<String, String> = line["files"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|f| (f["path"].as_str().unwrap().into(), f["hash"].as_str().unwrap().into()))
            .collect();
        let hashes: BTreeMap<String, String> = files
            .iter()
            .map(|f| (f.clone(), rcfd_project::records::hash_bytes(&after[f])))
            .collect();
        rows.row(
            new.starts_with(&old) && line["kind"] == "mesh_built" && listed == hashes,
            format!("{name}: one journal line with the three files and their hashes"),
        );

        let m = h.mesh(name);
        let mut patches: Vec<&str> = "inflow outflow hub blade rotor_side stator_side outer"
            .split(' ')
            .collect();
        if passage {
            patches.extend(["theta_min", "theta_max"]);
        }
        let got: Vec<&str> = m.patches().iter().map(|p| p.name.as_str()).collect();
        let zones: Vec<(&str, usize)> = m.cell_zones().iter().map(|z| (z.name.as_str(), z.ids.len())).collect();
        rows.row(got == patches, format!("{name}: patches {got:?}"));
        rows.row(
            zones.iter().map(|z| z.0).eq(["rotor", "stator"]) && zones[0].1 + zones[1].1 == m.n_cells(),
            format!("{name}: zones {zones:?} of {} cells", m.n_cells()),
        );
        rows.row(
            m.patches().iter().all(|p| p.periodic_with.is_none()),
            format!("{name}: no patch is paired"),
        );
        let rotor: BTreeSet<usize> = m.cell_zones()[0].ids.iter().copied().collect();
        let mut points = [BTreeSet::new(), BTreeSet::new()];
        for f in 0..m.n_faces() {
            points[usize::from(!rotor.contains(&m.owner()[f]))].extend(m.face_points(f).iter().copied());
        }
        let shared = points[0].intersection(&points[1]).count();
        rows.row(shared == 0, format!("{name}: {shared} points in both blocks"));

        let recipe: Value = serde_json::from_slice(&after[&files[2]]).unwrap();
        let recorded = recipe["steps"][0]["params"].as_object().unwrap();
        let right = recorded.iter().all(|(k, v)| match params.get(k) {
            Some(given) => v["default"] == false && v["value"] == *given,
            None => v["default"] == true && !v["value"].is_null(),
        });
        rows.row(
            recorded.len() == 24 && right && params.as_object().unwrap().keys().all(|k| recorded.contains_key(k)),
            format!("{name}: {} parameters recorded with their default tag", recorded.len()),
        );

        rows.0 = "A2";
        let side: Value = serde_json::from_slice(&after[&files[1]]).unwrap();
        rows.row(
            side["length_unit"] == "m" && reply["sidecar"] == files[1].as_str(),
            format!("{name}: unit {} in {}", side["length_unit"], reply["sidecar"]),
        );
        let seen = h.inspect(&files[0]);
        let differ: Vec<&String> = side["inventory"]
            .as_object()
            .unwrap()
            .iter()
            .filter(|(k, v)| seen[k.as_str()] != **v)
            .map(|(k, _)| k)
            .collect();
        let regions = side["inventory"]["regions"].as_array().unwrap();
        rows.row(
            differ.is_empty() && regions.len() == patches.len() + 2,
            format!(
                "{name}: {} regions; keys other than inspect_mesh's: {differ:?}",
                regions.len()
            ),
        );
        let role = |n: &str| {
            regions
                .iter()
                .find(|r| r["name"] == n)
                .map(|r| r["suggestions"][0]["kind"].clone())
                .unwrap_or_default()
        };
        for p in &patches {
            println!("A2: {name}: {p} suggested as {}", role(p));
        }
        let have = ["hub", "blade", "inflow", "outflow"].map(|p| role(p).is_string());
        rows.row(
            have == [true; 4],
            format!("{name}: hub, blade, inflow, outflow have a role {have:?}"),
        );
        rows.0 = "A1";
    }
    rows.end();
}

#[test]
fn g1_the_blade_has_the_chord_and_the_twist_of_the_tables() {
    let mut rows = Rows("G1", true);
    let h = Head::new("g1");
    h.build("t", &t());
    let m = h.mesh("t");
    // the nodes of the first blade by layer, in the unrolled plane (z, r theta)
    let mut layers: BTreeMap<i64, Vec<[f64; 3]>> = BTreeMap::new();
    let ids: BTreeSet<usize> = m
        .patch("blade")
        .unwrap()
        .faces()
        .flat_map(|f| m.face_points(f).to_vec())
        .collect();
    for i in ids {
        let p = m.points()[i];
        let (r, theta) = (p[0].hypot(p[1]), p[1].atan2(p[0]));
        if theta.abs() < PI / 3.0 {
            layers
                .entry((r * 1e9).round() as i64)
                .or_default()
                .push([r, r * theta, p[2]]);
        }
    }
    let table = |v: [f64; 3], r: f64| {
        let i = usize::from(r > 0.6);
        v[i] + (v[i + 1] - v[i]) * (r - [0.2, 0.6][i]) / 0.4
    };
    let mut worst = [0.0f64; 3];
    for nodes in layers.values() {
        let r = nodes[0][0];
        let (z0, z1) = nodes
            .iter()
            .fold((f64::MAX, f64::MIN), |(a, b), p| (a.min(p[2]), b.max(p[2])));
        // the two ends: their middle and their width along s
        let end = |z: f64| {
            let s: Vec<f64> = nodes.iter().filter(|p| (p[2] - z).abs() < 1e-9).map(|p| p[1]).collect();
            let (a, b) = s.iter().fold((f64::MAX, f64::MIN), |(a, b), x| (a.min(*x), b.max(*x)));
            (0.5 * (a + b), b - a)
        };
        let ((s0, w), (s1, _)) = (end(z0), end(z1));
        let twist = (s0 - s1).atan2(z1 - z0);
        let (chord, want) = ((z1 - z0).hypot(s1 - s0), table([0.3, 0.3, 0.2], r));
        let want_twist = table([40.0, 30.0, 20.0], r).to_radians();
        worst[0] = worst[0].max((chord / want - 1.0).abs());
        worst[1] = worst[1].max((twist - want_twist).abs());
        // thickness / chord is 0.1 at every station
        worst[2] = worst[2].max((w * twist.cos() / (0.1 * want) - 1.0).abs());
    }
    rows.row(layers.len() == 13, format!("{} layers of blade nodes", layers.len()));
    rows.row(worst[0] <= 1e-12, format!("chord, relative {:.3e}", worst[0]));
    rows.row(worst[1] <= 1e-12, format!("twist {:.3e} rad", worst[1]));
    println!("G1: thickness, relative {:.3e} (not registered)", worst[2]);
    rows.end();
}

#[test]
fn g2_g3_volumes_and_areas() {
    let mut rows = Rows("G2", true);
    let h = Head::new("g2");
    for (name, p) in [("d", json!({})), ("t", t()), ("tp", tp())] {
        h.build(name, &p);
    }
    let d = h.mesh("d");
    let mut a: f64 = 0.0;
    let mut extent = vec![(f64::MAX, f64::MIN); d.n_cells()];
    let centre: Vec<f64> = d.cell_centres().iter().map(|c| c[1].atan2(c[0])).collect();
    for f in 0..d.n_faces() {
        let cells = [Some(d.owner()[f]), d.neighbour().get(f).copied()];
        for cell in cells.into_iter().flatten() {
            for &p in d.face_points(f) {
                let q = d.points()[p];
                // relative to the cell's centre, so that no cell is cut at the angle pi
                let x = (q[1].atan2(q[0]) - centre[cell] + 3.0 * PI).rem_euclid(2.0 * PI) - PI;
                extent[cell] = (extent[cell].0.min(x), extent[cell].1.max(x));
            }
        }
    }
    for (lo, hi) in extent {
        a = a.max(hi - lo);
    }
    let exact = PI * (2.6f64.powi(2) - 0.2f64.powi(2)) * 3.0 - 3.0 * 0.3 * 0.03 * 0.8;
    let short = 1.0 - volume(&d) / exact;
    let limit = 1.0 - a.sin() / a;
    rows.row(
        (0.0..=limit).contains(&short),
        format!("volume short by {short:.4e} of the exact one, limit {limit:.4e} (step {a:.4} rad)"),
    );
    rows.0 = "G3";
    let (full, one) = (h.mesh("t"), h.mesh("tp"));
    let x = (volume(&full) / (3.0 * volume(&one)) - 1.0).abs();
    rows.row(x <= 1e-12, format!("volume, relative {x:.3e}"));
    for p in full.patches() {
        let x = (patch_area(&full, &p.name) / (3.0 * patch_area(&one, &p.name)) - 1.0).abs();
        rows.row(x <= 1e-12, format!("area of {}, relative {x:.3e}", p.name));
    }
    rows.end();
}

#[test]
fn q1_q2_q3_the_quality_and_the_join() {
    let mut rows = Rows("Q", true);
    let h = Head::new("q");
    for (name, p) in [
        ("d", json!({})),
        ("t", t()),
        ("tp", tp()),
        ("o", json!({"n_blades": 1})),
    ] {
        let reply = h.build(name, &p);
        let q = &reply["quality"];
        println!("Q: {name}: {} cells, {q}", h.mesh(name).n_cells());
        let of = |k: &str| q[k].as_f64().unwrap_or(f64::NAN);
        let (angle, skew) = (of("max_non_orthogonality"), of("max_skewness"));
        rows.row(
            angle <= 70.0,
            format!("Q1 {name}: non-orthogonality {angle:.2} degrees"),
        );
        rows.row(skew <= 4.0, format!("Q2 {name}: skewness {skew:.3}"));
        if name != "tp" {
            let text = format!(
                "[mesh]\nsource = \"file\"\nfile = \"../meshes/{name}.rcfdmesh\"\n{}",
                entries(&reply)
            );
            let case = Case::parse_toml_in(&text, &h.root.join("cases")).unwrap();
            let joined = rcfd_api::sim::build_mesh(&case);
            let say = match &joined {
                Ok(m) => format!("{} cells, {} patches", m.n_cells(), m.patches().len()),
                Err(d) => format!("{d:?}"),
            };
            rows.row(joined.is_ok(), format!("Q3 {name}: joined: {say}"));
        }
    }
    rows.end();
}

#[test]
fn eq_ei_the_written_and_imported_copy_gives_the_same_run() {
    let mut rows = Rows("EQ", true);
    let h = Head::new("eq");
    for (name, params) in [("c", c()), ("cp", cp())] {
        let reply = h.build(name, &params);
        let copy = format!("{name}_copy");
        rcfd_io::openfoam::write_dir(&h.mesh(name), h.root.join(&copy).join("constant/polyMesh")).unwrap();
        let taken = ok(&call(
            &h.server,
            "import_mesh",
            json!({"path": copy, "length_unit": "m"}),
        ));
        let files = [
            reply["mesh_file"].as_str().unwrap(),
            taken["mesh_file"].as_str().unwrap(),
        ];
        println!("EQ: {name}: {files:?}");
        for (what, turn) in [("prescribed", Turn::Prescribed), ("solved", Turn::Connectors)] {
            let [a, b] = files.map(|f| run(&h.root, &case(f, &entries(&reply), turn)));
            rows.row(
                a.len() == b.len() && a.len() == if turn == Turn::Prescribed { 5 } else { 7 },
                format!("{name} {what}: {} fields", a.len()),
            );
            for ((f, x), (_, y)) in a.iter().zip(&b) {
                let d = rel(y, x);
                let size = x.iter().fold(0.0f64, |m, v| m.max(v.abs()));
                rows.row(
                    d <= 1e-12 && size > 0.0,
                    format!("{name} {what}: {f} (largest {size:.4e}): difference {d:.3e}"),
                );
            }
        }
        rows.0 = "EI";
        let [mut a, mut b] = files.map(|f| h.inspect(f.strip_prefix("../").unwrap()));
        for v in [&mut a, &mut b] {
            for k in ["source", "mesh_origin", "recipe", "provided"] {
                v.as_object_mut().unwrap().remove(k);
            }
        }
        let keys: BTreeSet<&String> = [&a, &b].iter().flat_map(|v| v.as_object().unwrap().keys()).collect();
        let differ: Vec<&&String> = keys.iter().filter(|k| a[k.as_str()] != b[k.as_str()]).collect();
        rows.row(
            differ.is_empty(),
            format!(
                "{name}: {} regions; keys that differ {differ:?}",
                a["regions"].as_array().unwrap().len()
            ),
        );
        rows.0 = "EQ";
    }
    rows.end();
}

#[test]
fn nc_tq_another_twist_gives_another_run_and_the_mirror_the_mirrored_one() {
    let mut rows = Rows("NC", true);
    let h = Head::new("nc");
    let runs = |turn: Turn| {
        [("cp", cp()), ("cm", cm())].map(|(name, params)| {
            let file = h.root.join(format!("meshes/{name}.rcfdmesh"));
            if file.exists() {
                std::fs::remove_file(&file).unwrap();
                std::fs::remove_file(h.root.join(format!("meshes/{name}.recipe.json"))).unwrap();
                std::fs::remove_file(h.root.join(format!("meshes/{name}.rcfdmesh.import.json"))).unwrap();
            }
            let reply = h.build(name, &params);
            run(
                &h.root,
                &case(reply["mesh_file"].as_str().unwrap(), &entries(&reply), turn),
            )
        })
    };
    let [a, b] = runs(Turn::Prescribed);
    let d = a.iter().zip(&b).map(|((_, x), (_, y))| rel(y, x)).fold(0.0, f64::max);
    rows.row(d >= 1e-3, format!("largest difference between the two twists {d:.3e}"));
    rows.0 = "TQ";
    let [a, b] = runs(Turn::Free).map(|r| *r.last().unwrap().1.last().unwrap());
    let sum = (a + b).abs() / a.abs();
    rows.row(a > 0.0, format!("speed {a:.6e} rad/s of the positive twist"));
    rows.row(b < 0.0, format!("speed {b:.6e} rad/s of the negative twist"));
    rows.row(sum <= 1e-6, format!("their sum over the first {sum:.3e}"));
    rows.end();
}

#[test]
fn b_the_same_parameters_build_the_same_bytes() {
    let mut rows = Rows("B", true);
    let heads = [Head::new("b1"), Head::new("b2")];
    let bytes = heads.each_ref().map(|h| {
        h.build("t", &t());
        ["t.rcfdmesh", "t.rcfdmesh.import.json", "t.recipe.json"]
            .map(|f| std::fs::read(h.root.join("meshes").join(f)).unwrap())
    });
    rows.row(
        bytes[0] == bytes[1],
        format!("{} bytes in two projects, equal", bytes[0][0].len()),
    );
    let h = &heads[0];
    let verify = || ok(&call(&h.server, "build_mesh", json!({"name": "t", "verify": true})))["equal"].clone();
    rows.row(verify() == true, "verify says equal");
    let mut changed = bytes[0][0].clone();
    // a byte near the end, in the data of the arrays or the footer: the rebuilt file differs from it either way
    let at = changed.len() / 2;
    changed[at] ^= 1;
    std::fs::write(h.root.join("meshes/t.rcfdmesh"), &changed).unwrap();
    let r = call(&h.server, "build_mesh", json!({"name": "t", "verify": true}));
    rows.row(
        r["structuredContent"]["equal"] != true,
        format!("verify after a changed byte: {}", r["structuredContent"]["equal"]),
    );
    rows.end();
}

#[test]
fn r_what_is_refused_and_where() {
    let mut rows = Rows("R", true);
    let h = Head::new("r");
    h.build("there", &cp());
    let before = snapshot(&h.root);
    for (params, at, text) in [
        (json!({"thickness": 0.0}), "thickness", "MG005"),
        (json!({"r_tip": 1.3}), "r_tip", "r_interface"),
        (json!({"r_tip": 1.4}), "r_tip", "r_interface"),
        (json!({"n_blades": 0}), "n_blades", "at least 1"),
        (json!({"n_blades": 2, "passage": true}), "n_blades", "180"),
        (json!({"r_outer": 1.2}), "r_outer", "r_interface"),
        (json!({"chord": [0.3, 0.2, 0.1]}), "chord", "stations"),
        (json!({"blades": 3}), "blades", "unknown parameter"),
    ] {
        let r = call(
            &h.server,
            "build_mesh",
            json!({"family": FAMILY, "params": params, "name": "x"}),
        );
        let e = &r["structuredContent"]["error"];
        let first = &e["data"]["diagnostics"][0];
        let message = first["message"].as_str().unwrap_or_default();
        rows.row(
            e["code"] == 1003 && first["path"] == format!("/params/{at}") && message.contains(text),
            format!("{params}: {} at {}: {message}", e["code"], first["path"]),
        );
    }
    let r = call(
        &h.server,
        "build_mesh",
        json!({"family": FAMILY, "params": {}, "name": "there"}),
    );
    rows.row(err_code(&r) == 1004, format!("an existing name: {}", err_code(&r)));
    rows.row(snapshot(&h.root) == before, "nothing is written");
    rows.end();
}

#[test]
fn s_no_case_key_or_solver_names_the_tool() {
    let mut rows = Rows("S", true);
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let (mut read, mut found) = (0, Vec::new());
    let mut open: Vec<PathBuf> = ["rcfd-api/src", "rcfd-fv/src"].map(|d| crates.join(d)).to_vec();
    while let Some(dir) = open.pop() {
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                open.push(p);
            } else if let Ok(text) = std::fs::read_to_string(&p) {
                read += 1;
                if text.contains("rotor_head") {
                    found.push(p);
                }
            }
        }
    }
    rows.row(
        read > 100 && found.is_empty(),
        format!("{read} files read, named in {found:?}"),
    );
    let schema = serde_json::to_string(&rcfd_api::schema::case_schema().to_json_schema()).unwrap();
    rows.row(
        schema.contains("mesh") && !schema.contains("rotor_head"),
        format!("the case schema, {} bytes", schema.len()),
    );
    rows.end();
}

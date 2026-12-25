//! ADR 1364 (F-1095): `[mesh.adapt]` on a built `cavity_2d`, `box_2d` or `box_3d` by the base lattice its file records. B1 to
//! B3, E1, E2, P1, L1 to L3, G1, V1, W1, W2 and R1 of the registration. The lattices, the parameters and the refusal texts
//! are written out here, not taken from the code under test; "the generator's mesh" is `rcfd_api::sim::build_mesh` of the
//! generator case.

mod common;

use common::{call, ok, project, rpc_call, server};
use rcfd_api::case::{Case, Diagnostic};
use rcfd_api::sim::{adapted_mesh, build_mesh, Simulation};
use rcfd_io::native_mesh::{self, mesh_differences, Lattice, NativeMesh};
use rcfd_mcp::policy::Policy;
use rcfd_mcp::McpServer;
use rcfd_mesh::adapt::AmrMesh;
use rcfd_mesh::gen::{axis_coords, Grading};
use rcfd_mesh::{Mesh, PatchKind};
use rcfd_project::records::hash_bytes;
use rcfd_project::Project;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

fn met(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

fn setup(name: &str) -> PathBuf {
    let dir = project(&format!("f1095{name}"));
    Project::open(&dir).unwrap().root().to_path_buf()
}

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

/// The part of ADR 0262's T-S after its `[mesh]` keys; `adapt` stands in its table.
fn cavity(adapt: &str) -> String {
    format!("[mesh.adapt]\n{adapt}\n[physics]\nnu = 0.01\n[boundaries.lid]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n[boundaries.walls]\nvelocity = \"fixed\"\n{SIMPLEC}")
}

const SIMPLEC: &str = "[solver]\nalgorithm = \"simplec\"\nconvection = \"linear_upwind\"\nnon_orthogonal_correctors = 1\nsimplec_non_orthogonal_compensation = true\n";

/// ADR 0262's T-C with two adaptation steps.
const CHANNEL: &str = "[mesh.adapt]\ncycles = 2\nmax_iterations = 2000\n[physics]\nnu = 0.01\n[boundaries.xmin]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n[boundaries.xmax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\npressure_value = 0.0\n[boundaries.ymin]\nvelocity = \"fixed\"\n[boundaries.ymax]\nvelocity = \"fixed\"\n[solver]\nalgorithm = \"simple\"\nalpha_u = 0.7\nalpha_p = 0.3\n";

/// ADR 0262's T-3 with two adaptation steps.
fn cube() -> String {
    let walls: String = ["xmin", "xmax", "ymin", "zmin", "zmax"]
        .iter()
        .map(|p| format!("[boundaries.{p}]\nvelocity = \"fixed\"\n"))
        .collect();
    format!("[mesh.adapt]\ncycles = 2\nmax_level = 2\nrefine_fraction = 0.25\nmax_iterations = 20\n[physics]\nnu = 0.01\n[boundaries.ymax]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n{walls}{SIMPLEC}")
}

/// ADR 1361's compressible piston (P1).
const PISTON: &str = "[solver]\nalgorithm = \"compressible\"\nend_time = 8.0\n[compressible]\nflux = \"hllc\"\nreconstruction = \"tvd_van_leer\"\nrk_order = 3\ncfl = 0.4\ngamma = 1.4\n[compressible.initial.left]\ndensity = 1.0\npressure = 1.0\n[dynamic_mesh]\nenabled = true\ndeformation = \"layering\"\nmoving_patches = [\"xmax\"]\ndisplacement_expression_x = \"-0.3 [m] * (1 - cos(pi * t / 4 [s]))\"\n";

/// K1 to K3: (family, parameters).
fn k(i: usize) -> (&'static str, Value) {
    match i {
        1 => ("cavity_2d", json!({"nx": 8, "ny": 5, "lx": 2.0})),
        2 => ("box_2d", json!({"nx": 16, "ny": 4, "lx": 2.0, "ly": 0.5})),
        3 => (
            "box_3d",
            json!({"nx": 4, "ny": 3, "nz": 5, "lx": 1.0, "ly": 0.75, "lz": 1.25}),
        ),
        _ => unreachable!(),
    }
}

/// N1 to N5: builds whose mesh `[mesh.adapt]` does not take.
fn without() -> [(&'static str, &'static str, Value); 5] {
    [
        ("n1", "box_2d", json!({"nx": 8, "ny": 5, "grading": 2.0})),
        (
            "n2",
            "box_2d",
            json!({"nx": 8, "ny": 12, "wall_layers": 3, "first_layer_height": 0.01}),
        ),
        ("n3", "box_2d", json!({"nx": 8, "ny": 5, "periodic_y": true})),
        (
            "n4",
            "box_3d",
            json!({"nx": 4, "ny": 3, "nz": 2, "section": "rectangles"}),
        ),
        ("n5", "channel_2d", json!({"nx": 8, "ny": 5})),
    ]
}

/// The lattice of a uniform box: `n` cells over the lengths `l`, the third axis refined or not, the six sides.
fn lattice(n: [usize; 3], l: [f64; 3], solid: bool, sides: [&str; 6]) -> Lattice {
    let side = |s: &str| {
        let kind = if s == "frontAndBack" {
            PatchKind::Empty
        } else {
            PatchKind::Wall
        };
        (s.to_string(), kind)
    };
    Lattice {
        coords: [0, 1, 2].map(|a| axis_coords(n[a], l[a], Grading::Uniform).unwrap()),
        axes: [true, true, solid],
        max_level: 0,
        patches: sides.map(side),
    }
}

const CAVITY_SIDES: [&str; 6] = ["walls", "walls", "walls", "lid", "frontAndBack", "frontAndBack"];

/// The lattices that K1 to K3 must record.
fn wanted(i: usize) -> Lattice {
    match i {
        1 => lattice([8, 5, 1], [2.0, 1.0, 2.0 / 8.0], false, CAVITY_SIDES),
        2 => lattice(
            [16, 4, 1],
            [2.0, 0.5, 2.0 / 16.0],
            false,
            ["xmin", "xmax", "ymin", "ymax", "frontAndBack", "frontAndBack"],
        ),
        _ => lattice(
            [4, 3, 5],
            [1.0, 0.75, 1.25],
            true,
            ["xmin", "xmax", "ymin", "ymax", "zmin", "zmax"],
        ),
    }
}

/// How the tools show a lattice.
fn shown(l: &Lattice) -> Value {
    let kinds: Vec<Value> = l
        .patches
        .iter()
        .map(|(n, k)| json!({"name": n, "kind": if *k == PatchKind::Empty { "empty" } else { "wall" }}))
        .collect();
    json!({"cells": l.coords.iter().map(|c| c.len() - 1).collect::<Vec<_>>(), "axes": l.axes, "max_level": 0, "patches": kinds})
}

/// Equal with every coordinate's bits.
fn same_lattice(a: &Lattice, b: &Lattice) -> bool {
    let bits = |l: &Lattice| {
        l.coords
            .clone()
            .map(|c| c.iter().map(|x| x.to_bits()).collect::<Vec<_>>())
    };
    a == b && bits(a) == bits(b)
}

fn generator_table(family: &str, params: &Value) -> Value {
    let mut t = params.clone();
    if let Some(s) = t.as_object_mut().unwrap().remove("section") {
        t["box_3d"] = json!({ "section": s });
    }
    t["source"] = json!("generator");
    t["generator"] = json!(family);
    t
}

fn file_table(file: &Path) -> Value {
    json!({"source": "file", "file": file.to_string_lossy()})
}

/// The case of `rest` with the `mesh` keys `mesh` beside its table `[mesh.adapt]`. The static checks are not run, so a case that
/// they refuse can be given to them.
fn case(mesh: Value, rest: &str) -> Case {
    // the physics is read on a mesh that both adaptation and layering take
    let head = if rest.contains("[mesh.adapt]") {
        "[mesh]\ngenerator = \"cavity_2d\"\n"
    } else {
        "[mesh]\ngenerator = \"box_3d\"\nnx = 20\n"
    };
    let mut v = Case::parse_toml(&format!("{head}{rest}"))
        .expect("the physics read")
        .tree
        .to_json();
    let adapt = v["mesh"].get("adapt").cloned();
    v["mesh"] = mesh;
    if let Some(a) = adapt {
        v["mesh"]["adapt"] = a;
    }
    let mut c = Case::new();
    c.tree.set("", v).expect("the settings fit the schema");
    c
}

/// The file `build_mesh` writes for `params`, and the reply.
fn build(s: &McpServer, root: &Path, name: &str, family: &str, params: &Value) -> (Value, PathBuf) {
    let r = call(
        s,
        "build_mesh",
        json!({"family": family, "params": params, "name": name}),
    );
    assert_eq!(r["isError"], false, "{name}: {r}");
    (
        r["structuredContent"].clone(),
        root.join(format!("meshes/{name}.rcfdmesh")),
    )
}

fn read(file: &Path) -> NativeMesh {
    native_mesh::read_file(file).expect("the built file reads")
}

/// `nm` changed by `edit` and written as `name`.
fn planted(root: &Path, name: &str, nm: &NativeMesh, edit: impl FnOnce(&mut NativeMesh)) -> PathBuf {
    let mut nm = nm.clone();
    edit(&mut nm);
    let file = root.join(format!("meshes/{name}.rcfdmesh"));
    native_mesh::write_file(&file, &nm).unwrap();
    file
}

/// The message at `mesh.source` of the static check and of the start of the run, `None` where it is not refused there.
fn refusals(c: &Case) -> [Option<String>; 2] {
    let at = |d: Vec<Diagnostic>| d.into_iter().find(|d| d.path == "mesh.source").map(|d| d.message);
    [
        at(rcfd_api::dynmesh::check(c)),
        at(Simulation::new(c).err().unwrap_or_default()),
    ]
}

const REFUSED: &str = "a mesh file is not available with [mesh.adapt] unless it provides its base lattice: ";

/// Each file refused at `mesh.source` by both checks with every word of its list: how many are.
fn refused_naming(id: &str, files: &[(&str, PathBuf, &[&str])]) -> usize {
    let mut n = 0;
    for (what, file, words) in files {
        let got = refusals(&case(file_table(file), &cavity("")));
        let good = got.iter().all(|g| {
            g.as_ref()
                .is_some_and(|t| t.starts_with(REFUSED) && words.iter().all(|w| t.contains(w)))
        });
        n += usize::from(good);
        println!("{id} {what}: {got:?}: {}", met(good));
    }
    println!("{id}: {n} of {}: {}", files.len(), met(n == files.len()));
    n
}

/// B1: the lattice in the file, the reply and `inspect_mesh`; none for the boxes that are not adapted.
#[test]
fn b1_the_file_records_its_base_lattice() {
    let root = setup("b1");
    let s = server(&root, Policy::default());
    let inspected = |name: &str| {
        ok(&call(
            &s,
            "inspect_mesh",
            json!({"path": format!("meshes/{name}.rcfdmesh")}),
        ))["provided"]["lattice"]
            .clone()
    };
    let mut n = 0;
    for i in 1..=3 {
        let (family, params) = k(i);
        let name = format!("k{i}");
        let (reply, file) = build(&s, &root, &name, family, &params);
        let want = wanted(i);
        let in_file = read(&file).provided.lattice.is_some_and(|l| same_lattice(&l, &want));
        let said = reply["provided"]["lattice"].clone();
        let good = in_file && said == shown(&want) && inspected(&name) == shown(&want);
        n += usize::from(good);
        println!("B1 K{i}: in the file {}, reply {said}: {}", met(in_file), met(good));
    }
    for (name, family, params) in without() {
        let (reply, file) = build(&s, &root, name, family, &params);
        let good = read(&file).provided.lattice.is_none()
            && reply["provided"]["lattice"].is_null()
            && inspected(name).is_null();
        n += usize::from(good);
        println!("B1 {name} {family}: no lattice: {}", met(good));
    }
    println!("B1: {n} of 8: {}", met(n == 8));
    assert_eq!(n, 8);
}

/// B2: the record's own mesh has the generator's points, cells and patches.
#[test]
fn b2_the_lattice_covers_the_generator_mesh() {
    let root = setup("b2");
    let s = server(&root, Policy::default());
    let points = |m: &Mesh| {
        let mut p: Vec<[u64; 3]> = m.points().iter().map(|p| p.map(f64::to_bits)).collect();
        p.sort_unstable();
        p
    };
    let patches = |m: &Mesh| {
        let mut p: Vec<(String, String, usize)> = m
            .patches()
            .iter()
            .map(|p| (p.name.clone(), format!("{:?}", p.kind), p.size))
            .collect();
        p.sort();
        p
    };
    let mut n = 0;
    for i in 1..=3 {
        let (family, params) = k(i);
        let (_, file) = build(&s, &root, &format!("k{i}"), family, &params);
        let l = read(&file).provided.lattice.expect("a lattice");
        let a = AmrMesh::new(l.coords, l.axes, l.max_level, l.patches)
            .unwrap()
            .to_mesh()
            .unwrap();
        let g = build_mesh(&case(generator_table(family, &params), &cavity(""))).unwrap();
        let good = points(&a) == points(&g) && a.n_cells() == g.n_cells() && patches(&a) == patches(&g);
        n += usize::from(good);
        println!(
            "B2 K{i}: {} points, {} cells, {:?}: {}",
            a.n_points(),
            a.n_cells(),
            patches(&a),
            met(good)
        );
    }
    println!("B2: {n} of 3: {}", met(n == 3));
    assert_eq!(n, 3);
}

/// B3: `verify` of the built files, of one as an older build wrote it, and of one with a changed lattice.
#[test]
fn b3_verify_rebuilds_the_file() {
    let root = setup("b3");
    let s = server(&root, Policy::default());
    let equal = |name: &str| ok(&call(&s, "build_mesh", json!({"name": name, "verify": true})))["equal"].clone();
    let mut n = 0;
    for i in 1..=3 {
        let (family, params) = k(i);
        let name = format!("k{i}");
        build(&s, &root, &name, family, &params);
        let got = equal(&name);
        n += usize::from(got == true);
        println!("B3 K{i}: equal {got}: {}", met(got == true));
    }
    let nm = read(&root.join("meshes/k1.rcfdmesh"));
    let recipe = |name: &str| {
        std::fs::copy(
            root.join("meshes/k1.recipe.json"),
            root.join(format!("meshes/{name}.recipe.json")),
        )
        .unwrap()
    };
    planted(&root, "old", &nm, |f| f.provided.lattice = None);
    recipe("old");
    planted(&root, "bent", &nm, |f| {
        let x = &mut f.provided.lattice.as_mut().unwrap().coords[0][3];
        *x = f64::from_bits(x.to_bits() + 1);
    });
    recipe("bent");
    let (old, bent) = (equal("old"), equal("bent"));
    n += usize::from(old == true) + usize::from(bent == false);
    println!("B3 without the section: equal {old}; with a changed lattice: equal {bent}");
    println!("B3: {n} of 5: {}", met(n == 5));
    assert_eq!(n, 5);
}

/// A1 to A6: (family, parameters, the rest of the case).
fn adaptive(i: usize) -> (&'static str, Value, String) {
    let eight = json!({"nx": 8, "ny": 8, "lx": 1.0, "ly": 1.0});
    match i {
        1 => {
            let text = std::fs::read_to_string(repo().join("cases/cavity/adapt_re100.toml")).unwrap();
            let rest = text[text.find("[mesh.adapt]").unwrap()..].to_string();
            ("cavity_2d", json!({"nx": 24, "ny": 24, "lx": 1.0, "ly": 1.0}), rest)
        }
        2 => ("cavity_2d", eight, cavity("")),
        3 => (k(2).0, k(2).1, CHANNEL.into()),
        4 => (
            "box_3d",
            json!({"nx": 4, "ny": 4, "nz": 4, "lx": 1.0, "ly": 1.0, "lz": 1.0}),
            cube(),
        ),
        5 => (
            "cavity_2d",
            eight,
            cavity("marking = \"target_count\"\ntarget_cells = 300\nindicator = \"edge_length\""),
        ),
        6 => (
            "cavity_2d",
            eight,
            format!(
                "{}[registers.top]\ntype = \"box\"\nbox_min = [0.0, 0.75, -1.0]\nbox_max = [1.0, 1.0, 1.0]\n",
                cavity("register = \"top\"\nregister_use = \"confine\"\ncycles = 3")
            ),
        ),
        _ => unreachable!(),
    }
}

/// E1: the file read back is the generator's mesh.
#[test]
fn e1_the_file_holds_the_generator_mesh() {
    let root = setup("e1");
    let s = server(&root, Policy::default());
    let mut n = 0;
    let ks = (1..=3).map(|i| (format!("k{i}"), k(i).0, k(i).1));
    let all = ks.chain((1..=6).map(|i| (format!("a{i}"), adaptive(i).0, adaptive(i).1)));
    for (name, family, params) in all {
        let (_, file) = build(&s, &root, &name, family, &params);
        let g = build_mesh(&case(generator_table(family, &params), &cavity(""))).unwrap();
        let d = mesh_differences(read(&file).mesh.as_ref().unwrap(), &g);
        n += usize::from(d.is_empty());
        println!(
            "E1 {name}: {} cells, differences {d:?}: {}",
            g.n_cells(),
            met(d.is_empty())
        );
    }
    println!("E1: {n} of 9: {}", met(n == 9));
    assert_eq!(n, 9);
}

/// E2 for one case: the whole adaptive run on the built file gives the generator path's records, lattice, mesh and bits.
fn same_run(i: usize) -> bool {
    let root = setup(&format!("e2{i}"));
    let s = server(&root, Policy::default());
    let (family, params, rest) = adaptive(i);
    let (_, file) = build(&s, &root, "a", family, &params);
    let run = |c: &Case| {
        let mut sim = Simulation::new(c).unwrap_or_else(|d| panic!("A{i}: {d:?}"));
        sim.run(10);
        assert!(sim.failure().is_none(), "A{i}: {:?}", sim.failure());
        sim
    };
    let gen = if i == 1 {
        Case::load(repo().join("cases/cavity/adapt_re100.toml")).unwrap()
    } else {
        case(generator_table(family, &params), &rest)
    };
    let t = std::time::Instant::now();
    let (g, f) = (run(&gen), run(&case(file_table(&file), &rest)));
    let cycles = g.adaptive_cycles().unwrap();
    let events = cycles.windows(2).filter(|w| w[1].cells > w[0].cells).count();
    let bits = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
    let u = |s: &Simulation| {
        s.velocity()
            .values
            .iter()
            .flat_map(|x| x.map(f64::to_bits))
            .collect::<Vec<_>>()
    };
    let d = mesh_differences(&f.geom.mesh, &g.geom.mesh);
    let same = [
        f.adaptive_cycles().unwrap() == cycles,
        f.adaptive_lattice().unwrap().levels() == g.adaptive_lattice().unwrap().levels(),
        d.is_empty(),
        u(&f) == u(&g),
        bits(&f.pressure().values) == bits(&g.pressure().values),
        bits(f.flux()) == bits(g.flux()),
        f.stop_reason() == g.stop_reason(),
    ];
    let good = same.iter().all(|x| *x) && events >= 2;
    println!(
        "E2 A{i}: cells {:?}, {events} adaptations; equal (records, levels, mesh, u, p, flux, stop reason) {same:?}, differences {d:?}; {:.1} s: {}",
        cycles.iter().map(|c| c.cells).collect::<Vec<_>>(),
        t.elapsed().as_secs_f64(),
        met(good)
    );
    good
}

/// E2: A2 to A6.
#[test]
fn e2_adaptive_runs_give_the_generator_bits() {
    let n = (2..=6).filter(|i| same_run(*i)).count();
    println!("E2: {n} of 5 without A1: {}", met(n == 5));
    assert_eq!(n, 5);
}

/// E2: A1, the case file of ADR 0262.
#[test]
fn e2_the_case_file_gives_the_generator_bits() {
    assert!(same_run(1), "E2 A1");
}

/// P1: the preview's meshes, before the first step and after the loop.
#[test]
fn p1_the_preview_shows_the_same_meshes() {
    let root = setup("p1");
    let s = server(&root, Policy::default());
    let (family, params, rest) = adaptive(2);
    let (_, file) = build(&s, &root, "a", family, &params);
    let (g, f) = (
        case(generator_table(family, &params), &rest),
        case(file_table(&file), &rest),
    );
    let first = mesh_differences(
        &rcfd_api::mesh_preview::run_mesh(&f).unwrap(),
        &rcfd_api::mesh_preview::run_mesh(&g).unwrap(),
    );
    let last = |c: &Case| adapted_mesh(c, &|| false).unwrap().unwrap();
    let (lg, lf) = (last(&g), last(&f));
    let end = mesh_differences(&lf.mesh, &lg.mesh);
    let good = first.is_empty() && end.is_empty() && lf.cycles == lg.cycles;
    println!(
        "P1: base {first:?}, final ({} cells) {end:?}: {}",
        lg.mesh.n_cells(),
        met(good)
    );
    assert!(good);
}

/// L1: a file without a lattice, or without the recipe behind it, is refused by name.
#[test]
fn l1_a_file_without_the_lattice_is_refused_by_name() {
    let root = setup("l1");
    let s = server(&root, Policy::default());
    let (_, k1) = build(&s, &root, "k1", k(1).0, &k(1).1);
    let nm = read(&k1);
    let bare = planted(&root, "bare", &nm, |f| f.provided.lattice = None);
    let no_recipe = planted(&root, "no_recipe", &nm, |f| f.recipe = None);
    let gmsh = root.join("meshes/cad.msh");
    std::fs::copy(
        repo().join("crates/rcfd-io/tests/data/region_roles/cad_export.msh"),
        &gmsh,
    )
    .unwrap();
    let other = |i: usize| {
        let (name, family, params) = without()[i].clone();
        build(&s, &root, name, family, &params).1
    };
    let section: &[&str] = &["holds no section 'provided/lattice'"];
    let n = refused_naming(
        "L1",
        &[
            ("a cavity without the section", bare, section),
            ("a cavity without its recipe", no_recipe, &["holds no build recipe"]),
            ("a graded box_2d", other(0), section),
            ("a box_3d of rectangles", other(3), section),
            ("a channel_2d", other(4), section),
            ("a Gmsh file", gmsh, section),
        ],
    );
    assert_eq!(n, 6);
}

/// L2: a lattice that its recipe does not build is refused, the mesh being untouched.
#[test]
fn l2_a_planted_lattice_is_refused_not_believed() {
    let root = setup("l2");
    let s = server(&root, Policy::default());
    let (_, k1) = build(&s, &root, "k1", k(1).0, &k(1).1);
    let nm = read(&k1);
    let with = |name: &str, edit: &dyn Fn(&mut Lattice)| {
        planted(&root, name, &nm, |f| edit(f.provided.lattice.as_mut().unwrap()))
    };
    let files: [(&str, PathBuf, &[&str]); 7] = [
        (
            "one coordinate one bit larger",
            with("bit", &|l| {
                l.coords[1][2] = f64::from_bits(l.coords[1][2].to_bits() + 1)
            }),
            &["coordinates along y"],
        ),
        (
            "the third axis refined",
            with("axes", &|l| l.axes[2] = true),
            &["axes = [true, true, true]"],
        ),
        ("max_level 2", with("level", &|l| l.max_level = 2), &["max_level = 2"]),
        (
            "lid renamed",
            with("name", &|l| l.patches[3].0 = "top".into()),
            &["side ymax", "'top'"],
        ),
        (
            "frontAndBack as wall",
            with("kind", &|l| {
                l.patches[4].1 = PatchKind::Wall;
                l.patches[5].1 = PatchKind::Wall;
            }),
            &["side zmin", "Wall"],
        ),
        (
            "the lattice of a 9 x 5 cavity",
            with("nine", &|l| {
                *l = lattice([9, 5, 1], [2.0, 1.0, 2.0 / 9.0], false, CAVITY_SIDES)
            }),
            &["coordinates along x"],
        ),
        (
            "a recipe of 9 x 5",
            planted(&root, "recipe9", &nm, |f| {
                f.recipe.as_mut().unwrap()["steps"][0]["params"]["nx"]["value"] = json!(9);
                f.provided.recipe_counts.insert("nx".into(), 9);
            }),
            &["coordinates along x"],
        ),
    ];
    let n = refused_naming("L2", &files);
    let untouched = refusals(&case(file_table(&k1), &cavity("")));
    println!(
        "L2: the untouched file {untouched:?}: {}",
        met(untouched == [None, None])
    );
    assert_eq!(n, 7);
    assert_eq!(untouched, [None, None]);
}

/// L3: a mesh that the recipe does not build is refused, though record and recipe fit each other.
#[test]
fn l3_a_mesh_that_the_recipe_does_not_build_is_refused() {
    let root = setup("l3");
    let s = server(&root, Policy::default());
    let (_, k2) = build(&s, &root, "k2", k(2).0, &k(2).1);
    let nm = read(&k2);
    let longer = planted(&root, "longer", &nm, |f| {
        let mut params = k(2).1;
        params["lx"] = json!(f64::from_bits(2.0f64.to_bits() + 1));
        f.mesh = Some(build_mesh(&case(generator_table("box_2d", &params), CHANNEL)).unwrap());
    });
    let renamed = planted(&root, "renamed", &nm, |f| {
        let mut t = f.mesh.as_ref().unwrap().topology().clone();
        t.patches.iter_mut().find(|p| p.name == "ymin").unwrap().name = "side".into();
        f.mesh = Some(Mesh::from_topology(t).unwrap());
    });
    let with = |key: &str, v: Value| {
        let mut t = file_table(&k2);
        t[key] = v;
        t
    };
    let mut n = 0;
    for (what, mesh) in [
        ("one bit longer", file_table(&longer)),
        ("ymin renamed", file_table(&renamed)),
        ("mesh.scale 2", with("scale", json!(2.0))),
        (
            "a periodic pair",
            with(
                "periodic_pairs",
                json!({"y": {"a": "ymin", "b": "ymax", "type": "translational", "offset": [0.0, 0.5, 0.0]}}),
            ),
        ),
    ] {
        let got = refusals(&case(mesh, CHANNEL))[1].clone();
        let good = got.as_ref().is_some_and(|t| {
            t.starts_with(REFUSED) && t.contains("the case's mesh is not the one that the file's recipe builds")
        });
        n += usize::from(good);
        println!("L3 {what}: {got:?}: {}", met(good));
    }
    println!("L3: {n} of 4: {}", met(n == 4));
    assert_eq!(n, 4);
}

/// G1: the texts of the base on the generator path and for a mesh file without a name.
#[test]
fn g1_the_generator_path_keeps_its_refusals() {
    let tail = "is not available with [mesh.adapt] (the adaptive steady loop runs laminar constant-property simple / simplec on a uniform box mesh, ADR 0262); remove the table [mesh.adapt] or this setting";
    let rows = [
        (
            generator_table("channel_2d", &json!({})),
            "mesh.generator",
            "mesh.generator = \"channel_2d\" (cavity_2d, box_2d and box_3d are)",
        ),
        (
            generator_table("box_2d", &json!({"grading": 2.0})),
            "mesh.grading",
            "a graded mesh",
        ),
        (
            generator_table("box_3d", &json!({"nx": 4, "section": "rectangles"})),
            "mesh.box_3d.section",
            "section = \"rectangles\"",
        ),
        (json!({"source": "file"}), "mesh.source", "a mesh file"),
    ];
    let mut n = 0;
    for (mesh, path, what) in rows {
        let got = rcfd_api::dynmesh::check(&case(mesh, &cavity("")));
        let good = got.len() == 1 && got[0].path == path && got[0].message == format!("{what} {tail}");
        n += usize::from(good);
        println!("G1 {what}: {got:?}: {}", met(good));
    }
    println!("G1: {n} of 4: {}", met(n == 4));
    assert_eq!(n, 4);
}

/// The case file `cases/<name>.toml` on `meshes/<name>.rcfdmesh`.
fn case_file(root: &Path, name: &str, rest: &str) -> String {
    let rel = format!("cases/{name}.toml");
    let text = format!("[mesh]\nsource = \"file\"\nfile = \"../meshes/{name}.rcfdmesh\"\n{rest}");
    std::fs::write(root.join(&rel), text).unwrap();
    rel
}

/// V1: `validate_case` takes a built cavity and names what another file lacks.
#[test]
fn v1_validate_case_takes_a_built_box() {
    let root = setup("v1");
    let s = server(&root, Policy::default());
    let errors = |rel: &str| -> Vec<Value> {
        let v = ok(&call(&s, "validate_case", json!({ "case": rel })));
        let all = v["diagnostics"].as_array().cloned().unwrap_or_default();
        all.into_iter().filter(|d| d["severity"] == "error").collect()
    };
    let (family, params, rest) = adaptive(2);
    let (_, file) = build(&s, &root, "a2", family, &params);
    planted(&root, "bare", &read(&file), |f| f.provided.lattice = None);
    let taken = errors(&case_file(&root, "a2", &rest));
    let bare = errors(&case_file(&root, "bare", &rest));
    let named = bare
        .iter()
        .any(|d| d["path"] == "mesh.source" && d["message"].as_str().is_some_and(|t| t.contains("'provided/lattice'")));
    println!("V1 built: errors {taken:?}: {}", met(taken.is_empty()));
    println!("V1 without the section: errors {bare:?}: {}", met(named));
    assert!(taken.is_empty() && named);
}

/// W1: an adaptive run leaves the mesh file alone, and its final mesh beside the old records is refused.
#[test]
fn w1_the_record_does_not_follow_an_adaptation() {
    let root = setup("w1");
    let s = server(&root, Policy::default());
    let (family, params, rest) = adaptive(2);
    let (_, file) = build(&s, &root, "a", family, &params);
    let before = std::fs::read(&file).unwrap();
    let mut sim = Simulation::new(&case(file_table(&file), &rest)).unwrap();
    sim.run(10);
    assert!(sim.failure().is_none(), "{:?}", sim.failure());
    let kept = std::fs::read(&file).unwrap() == before;
    let mesh = (*sim.geom.mesh).clone();
    let cells = mesh.n_cells();
    let adapted = planted(&root, "adapted", &read(&file), |f| f.mesh = Some(mesh));
    let got = refusals(&case(file_table(&adapted), &rest))[1].clone();
    let good = got
        .as_ref()
        .is_some_and(|t| t.starts_with(REFUSED) && t.contains("the case's mesh is not the one"));
    println!(
        "W1: file unchanged {kept}; the mesh of {cells} cells beside the records: {got:?}: {}",
        met(kept && good && cells > 64)
    );
    assert!(kept && good && cells > 64);
}

/// W2: a layering run leaves the mesh file alone, and its mesh with fewer layers beside the old records is refused.
#[test]
fn w2_the_record_does_not_follow_a_layer_event() {
    let root = setup("w2");
    let s = server(&root, Policy::default());
    let params = json!({"nx": 10, "ny": 1, "nz": 1, "lx": 1.0, "ly": 0.1, "lz": 0.1});
    let (_, file) = build(&s, &root, "a", "box_3d", &params);
    let before = std::fs::read(&file).unwrap();
    let mut sim = Simulation::new(&case(file_table(&file), PISTON)).unwrap();
    while sim.geom.n_cells() == 10 {
        let done = sim.step().done;
        assert!(
            sim.failure().is_none() && !done,
            "no layer was removed: {:?}",
            sim.failure()
        );
    }
    let kept = std::fs::read(&file).unwrap() == before;
    let mesh = (*sim.geom.mesh).clone();
    let cells = mesh.n_cells();
    let moved = planted(&root, "moved", &read(&file), |f| f.mesh = Some(mesh));
    let got = refusals(&case(file_table(&moved), PISTON))[1].clone();
    let good = got.as_ref().is_some_and(|t| {
        t.starts_with("layering needs the generated mesh") && t.contains("the case's mesh is not the one")
    });
    println!(
        "W2: file unchanged {kept}; the mesh of {cells} layers beside the records: {got:?}: {}",
        met(kept && good && cells < 10)
    );
    assert!(kept && good && cells < 10);
}

/// R1: a refined built cavity records the lattice of its own mesh, and adaptation takes it.
#[test]
fn r1_a_refined_box_records_its_own_lattice() {
    let root = setup("r1");
    let s = server(&root, Policy::default());
    let (family, params, rest) = adaptive(2);
    build(&s, &root, "a2", family, &params);
    let rel = case_file(&root, "a2", &rest);
    let hash = hash_bytes(&std::fs::read(root.join(&rel)).unwrap());
    let r = rpc_call(
        &s,
        "refine_case_mesh",
        json!({"case": rel, "factor": 2, "base_hash": hash, "reason": "finer"}),
    );
    assert_eq!(r["result"]["isError"], false, "{r}");
    let want = lattice([16, 16, 1], [1.0, 1.0, 1.0 / 16.0], false, CAVITY_SIDES);
    let same = read(&root.join("meshes/a2_x2.rcfdmesh"))
        .provided
        .lattice
        .is_some_and(|l| same_lattice(&l, &want));
    let refined = Case::load(root.join(&rel)).expect("the refined case reads");
    let starts = Simulation::new(&refined).map(|s| s.geom.n_cells());
    println!(
        "R1: the lattice of 16 x 16 {same}, the case starts with {starts:?} cells: {}",
        met(same && starts == Ok(256))
    );
    assert!(same && starts == Ok(256));
}

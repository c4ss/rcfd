//! F-1248, ADR 1298: MG007 of `validate_case`, the number of faulty cells of a mesh read that fails `Mesh::validate` and the
//! first of them, on seeded meshes with a registered number (S1 to S5), its absence elsewhere (S6), the unchanged VC110
//! beside it (S7) and nothing written (S8). Each test prints its numbers and `met` or `MISSED` before its one assertion.

use rcfd_api::validate_case::{validate, Input};
use rcfd_io::container::Container;
use rcfd_io::native_mesh::{self, NativeMesh};
use rcfd_mesh::gen::{box_mesh, Grading};
use rcfd_mesh::mesh::MeshTopology;
use rcfd_mesh::Mesh;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

const FLOW: &str = "[physics]\nnu = 0.01\n";
const SOLID: &str = "[materials.steel]\nyoungs_modulus = \"200 GPa\"\npoisson_ratio = 0.3\ndensity = 7850.0\n
[constraints.root]\nset = \"root\"\ncomponents = [\"x\", \"y\", \"z\"]\n
[loads.p]\nkind = \"traction\"\nset = \"wetted\"\ntraction = [0.0, 0.0, 1000.0]\n
[output]\nvtu = \"a.vtu\"\nreport = \"a.json\"\n";

/// A project of one test: a folder of its own with `cases` and `meshes`, removed at the end.
struct Project {
    root: PathBuf,
    /// S8: files changed, added or removed by `validate` so far, and the calls made.
    written: usize,
    calls: usize,
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn snapshot(dir: &Path, out: &mut BTreeMap<PathBuf, Vec<u8>>) {
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            snapshot(&p, out);
        } else {
            out.insert(p.clone(), std::fs::read(&p).unwrap());
        }
    }
}

impl Project {
    fn new(test: &str) -> Self {
        let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("f1248_{}_{test}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("cases")).unwrap();
        std::fs::create_dir_all(root.join("meshes")).unwrap();
        Project {
            root,
            written: 0,
            calls: 0,
        }
    }

    /// The path of a mesh as the case's reader forms it.
    fn mesh(&self, name: &str) -> PathBuf {
        self.root.join("cases").join(format!("../meshes/{name}"))
    }

    fn put(&self, name: &str, bytes: impl AsRef<[u8]>) {
        std::fs::write(self.root.join("meshes").join(name), bytes).unwrap();
    }

    /// The diagnostics of a case on `mesh`, with `keys` in its `[mesh]` table and `rest` after it.
    fn run(&mut self, mesh: &str, keys: &str, rest: &str, solid: bool) -> Vec<Value> {
        let text = format!("[mesh]\nsource = \"file\"\nfile = \"../meshes/{mesh}\"\n{keys}\n{rest}");
        let base = self.root.join("cases");
        std::fs::write(base.join("case.toml"), &text).unwrap();
        let (mut before, mut after) = (BTreeMap::new(), BTreeMap::new());
        snapshot(&self.root, &mut before);
        let r = validate(&Input {
            text: &text,
            is_json: false,
            solid,
            base_dir: &base,
            root: &self.root,
            confine: &|_: &str, _: &str| -> Result<(), String> { Ok(()) },
        });
        snapshot(&self.root, &mut after);
        self.calls += 1;
        self.written += before.keys().filter(|k| !after.contains_key(*k)).count();
        self.written += after.iter().filter(|(k, v)| before.get(*k) != Some(v)).count();
        r.diagnostics
    }

    fn nothing_written(&self) -> bool {
        println!(
            "S8: {} files written in {} calls; limit 0: {}",
            self.written,
            self.calls,
            verdict(self.written == 0)
        );
        self.written == 0
    }
}

fn verdict(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

fn codes(ds: &[Value]) -> Vec<&str> {
    ds.iter().filter_map(|d| d["code"].as_str()).collect()
}

/// S1 to S5 and S7 for one seed: one MG007 right after the read's own diagnostic, which holds `reader`'s text, with the
/// registered count, total and first cells.
fn fires(name: &str, ds: &[Value], reader: &str, count: usize, total: usize, cells: &[usize]) -> bool {
    let all = codes(ds);
    let at: Vec<usize> = (0..ds.len()).filter(|&i| all[i] == "MG007").collect();
    let Some(&i) = at.first() else {
        println!("{name}: no MG007 among {all:?}; limit 1, count {count}: MISSED");
        return false;
    };
    let v = &ds[i];
    let listed = v["first_cells"].as_array().unwrap();
    let got: Vec<usize> = listed.iter().map(|c| c["cell"].as_u64().unwrap() as usize).collect();
    let counted = at.len() == 1
        && v["count"] == count
        && v["cells_total"] == total
        && got[..] == cells[..cells.len().min(5)]
        && v["severity"] == "error"
        && v["path"] == "mesh.file";
    // S7: the read's diagnostic is what it was, and names the first listed cell
    let read = if i > 0 { ds[i - 1].clone() } else { Value::Null };
    let message = read["message"].as_str().unwrap_or_default();
    let kept = ["VC110", "VS110"].contains(&read["code"].as_str().unwrap_or_default())
        && message == reader
        && read["line"] == v["line"]
        && (count == 0 || message.ends_with(listed[0]["fault"].as_str().unwrap()))
        && (count > 0 || message.contains("internal face"));
    println!(
        "{name}: {} MG007, count {} of {}, first {got:?}: {}; registered {count} of {total}, {cells:?}: {}\n    {}\n  S7: {}: {message}: {}",
        at.len(),
        v["count"],
        v["cells_total"],
        listed.first().map_or("none", |c| c["fault"].as_str().unwrap()),
        verdict(counted),
        v["message"],
        read["code"],
        verdict(kept)
    );
    counted && kept
}

/// S6 for one mesh: no MG007, and a read diagnostic exactly where one is due.
fn silent(name: &str, ds: &[Value], refused: bool) -> bool {
    let all = codes(ds);
    let ok = !all.contains(&"MG007") && all.contains(&"VC110") == refused && !all.contains(&"VC100");
    println!("S6: {name}: {all:?}; limit 0 MG007, VC110 {refused}: {}", verdict(ok));
    ok
}

// ---- the seed O: a box as an OpenFOAM folder ------------------------------------------------------------------------

/// The lists of a mesh, to be changed and written as they are.
struct Lists {
    points: Vec<[f64; 3]>,
    faces: Vec<Vec<usize>>,
    owner: Vec<usize>,
    neighbour: Vec<usize>,
    patches: Vec<(String, usize, usize)>,
}

fn box_of(n: [usize; 3]) -> Mesh {
    box_mesh(n, n.map(|k| k as f64), [Grading::Uniform; 3]).unwrap()
}

fn seed_o() -> Lists {
    let m = box_of([4, 3, 2]);
    let t: &MeshTopology = m.topology();
    Lists {
        points: t.points.clone(),
        faces: (0..m.n_faces()).map(|f| m.face_points(f).to_vec()).collect(),
        owner: t.owner.clone(),
        neighbour: t.neighbour.clone(),
        patches: t.patches.iter().map(|p| (p.name.clone(), p.start, p.size)).collect(),
    }
}

impl Lists {
    fn write(&self, dir: &Path) {
        std::fs::create_dir_all(dir).unwrap();
        let file = |name: &str, class: &str, body: String| {
            let head = format!("FoamFile\n{{\n version 2.0;\n format ascii;\n class {class};\n object {name};\n}}\n\n");
            std::fs::write(dir.join(name), head + &body).unwrap();
        };
        let list = |rows: Vec<String>| format!("{}\n(\n{}\n)\n", rows.len(), rows.join("\n"));
        let labels = |v: &[usize]| list(v.iter().map(ToString::to_string).collect());
        file(
            "points",
            "vectorField",
            list(
                self.points
                    .iter()
                    .map(|p| format!("({:?} {:?} {:?})", p[0], p[1], p[2]))
                    .collect(),
            ),
        );
        let face = |f: &Vec<usize>| {
            let ids: Vec<String> = f.iter().map(ToString::to_string).collect();
            format!("{}({})", f.len(), ids.join(" "))
        };
        file("faces", "faceList", list(self.faces.iter().map(face).collect()));
        file("owner", "labelList", labels(&self.owner));
        file("neighbour", "labelList", labels(&self.neighbour));
        let patch = |(name, start, size): &(String, usize, usize)| {
            format!("{name}\n{{\n type wall;\n nFaces {size};\n startFace {start};\n}}")
        };
        file(
            "boundary",
            "polyBoundaryMesh",
            list(self.patches.iter().map(patch).collect()),
        );
    }
}

#[test]
fn s1_openfoam_seeds() {
    let mut p = Project::new("s1");
    let mut seeds: Vec<(&str, Lists, usize, Vec<usize>)> = Vec::new();

    let mut o = seed_o();
    let ni = o.neighbour.len();
    let mut cells = vec![3, 8, 23];
    for c in [3, 8, 23] {
        let f = (ni..o.owner.len()).find(|&f| o.owner[f] == c).unwrap();
        o.faces[f].reverse();
    }
    let f = (0..ni)
        .find(|&f| {
            let pair = [o.owner[f], o.neighbour[f]];
            pair.iter().all(|c| *c >= 12 && !cells.contains(c))
        })
        .unwrap();
    o.faces[f].reverse();
    cells.extend([o.owner[f], o.neighbour[f]]);
    cells.sort_unstable();
    seeds.push(("o1", o, 5, cells));

    let mut o = seed_o();
    o.points.iter_mut().for_each(|x| x[0] = -x[0]);
    seeds.push(("o2", o, 24, (0..24).collect()));

    let mut o = seed_o();
    o.faces.pop();
    let open = o.owner.pop().unwrap();
    o.patches.last_mut().unwrap().2 -= 1;
    seeds.push(("o3", o, 1, vec![open]));

    let mut o = seed_o();
    o.faces.swap(0, 1);
    o.owner.swap(0, 1);
    o.neighbour.swap(0, 1);
    seeds.push(("o4", o, 0, vec![]));

    let mut ok = true;
    for (name, lists, count, cells) in seeds {
        lists.write(&p.root.join("meshes").join(name));
        let path = p.mesh(name);
        let e = rcfd_io::openfoam::read_dir(&path).unwrap_err();
        let ds = p.run(name, "", FLOW, false);
        ok &= fires(
            &format!("S1 {name}"),
            &ds,
            &format!("{}: {e}", path.display()),
            count,
            24,
            &cells,
        );
    }
    ok &= p.nothing_written();
    assert!(ok);
}

// ---- the seed N: a native file ---------------------------------------------------------------------------------------

/// The box 20 x 20 x 20 as a native file; with `mirror` the sign of every x turned in the bytes of its section.
fn seed_n(mirror: bool) -> Vec<u8> {
    let nm = NativeMesh {
        mesh: Some(box_of([20, 20, 20])),
        ..Default::default()
    };
    let bytes = native_mesh::to_bytes(&nm).unwrap();
    if !mirror {
        return bytes;
    }
    let mut c = Container::from_bytes(&bytes).unwrap();
    let mut b = c.get("fv/mesh").unwrap().to_vec();
    let head = 8 + u64::from_le_bytes(b[..8].try_into().unwrap()) as usize;
    for i in 0..21 * 21 * 21 {
        b[head + 24 * i + 7] ^= 0x80;
    }
    c.put("fv/mesh", b);
    c.to_bytes()
}

#[test]
fn s2_native_file_with_every_cell_faulty() {
    let mut p = Project::new("s2");
    let name = "n.rcfdmesh";
    p.put(name, seed_n(true));
    let e = native_mesh::read_file(p.mesh(name))
        .map(|_| ())
        .unwrap_err()
        .to_string();
    let cells: Vec<usize> = (0..8000).collect();
    let mut ok = true;
    for (form, rest, solid) in [("flow", FLOW, false), ("solid", SOLID, true)] {
        let ds = p.run(name, "", rest, solid);
        ok &= fires(&format!("S2 {form}"), &ds, &e, 8000, 8000, &cells[..5]);
    }
    ok &= p.nothing_written();
    assert!(ok);
}

// ---- the seed H: twelve hexahedra, each with its own points -----------------------------------------------------------

const BAD: [usize; 3] = [2, 5, 9];

fn height(c: usize) -> f64 {
    1.0 + (c + 1) as f64 / 1024.0
}

/// The points of seed H, 8 per cell; with `bad` the corner 6 of the cells `BAD` at height -2.
fn seed_h(bad: bool) -> Vec<[f64; 3]> {
    let mut out = Vec::new();
    for c in 0..12 {
        let x = 3.0 * c as f64;
        for z in [0.0, 1.0] {
            for (a, b) in [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)] {
                out.push([x + a, b, z]);
            }
        }
        out[8 * c + 6][2] = if bad && BAD.contains(&c) { -2.0 } else { height(c) };
    }
    out
}

fn hex_faces(c: usize) -> Vec<Vec<usize>> {
    [
        [0, 1, 2, 3],
        [4, 5, 6, 7],
        [0, 1, 5, 4],
        [1, 2, 6, 5],
        [2, 3, 7, 6],
        [3, 0, 4, 7],
    ]
    .iter()
    .map(|f| f.iter().map(|i| 8 * c + i).collect())
    .collect()
}

/// Gmsh 2.2 text, with the physical surface `skin` on the lower face of cell 0.
fn h_gmsh(bad: bool) -> String {
    let mut s =
        String::from("$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n2\n2 1 \"skin\"\n3 2 \"body\"\n$EndPhysicalNames\n$Nodes\n96\n");
    for (i, x) in seed_h(bad).iter().enumerate() {
        let _ = writeln!(s, "{} {:?} {:?} {:?}", i + 1, x[0], x[1], x[2]);
    }
    s += "$EndNodes\n$Elements\n13\n1 3 2 1 1 1 2 3 4\n";
    for c in 0..12 {
        let ids: Vec<String> = (1..=8).map(|i| (8 * c + i).to_string()).collect();
        let _ = writeln!(s, "{} 5 2 2 2 {}", c + 2, ids.join(" "));
    }
    s + "$EndElements\n"
}

fn h_calculix(bad: bool) -> String {
    let mut s = String::from("*NODE\n");
    for (i, x) in seed_h(bad).iter().enumerate() {
        let _ = writeln!(s, "{}, {:?}, {:?}, {:?}", i + 1, x[0], x[1], x[2]);
    }
    s += "*ELEMENT, TYPE=C3D8\n";
    for c in 0..12 {
        let ids: Vec<String> = (1..=8).map(|i| (8 * c + i).to_string()).collect();
        let _ = writeln!(s, "{}, {}", c + 1, ids.join(", "));
    }
    s
}

fn h_fluent(bad: bool) -> String {
    let mut s = String::from("(0 \"F-1248 seed H\")\n(2 3)\n(10 (0 1 60 0 3))\n(10 (1 1 60 1 3)(\n");
    for x in seed_h(bad) {
        let _ = writeln!(s, "{:?} {:?} {:?}", x[0], x[1], x[2]);
    }
    s += "))\n(12 (0 1 c 0))\n(12 (7 1 c 1 4))\n(13 (0 1 48 0 0))\n(13 (3 1 48 3 4)(\n";
    for c in 0..12 {
        for f in hex_faces(c) {
            let ids: Vec<String> = f.iter().map(|i| format!("{:x}", i + 1)).collect();
            let _ = writeln!(s, "{} {:x} 0", ids.join(" "), c + 1);
        }
    }
    s + "))\n"
}

/// The CGNS file of the good mesh; with `bad` the 8 bytes of each bad height replaced.
fn h_cgns(bad: bool) -> Vec<u8> {
    let cells: Vec<Vec<Vec<usize>>> = (0..12).map(hex_faces).collect();
    let mesh = Mesh::from_cell_faces(seed_h(false), &cells, &[]).unwrap();
    let mut b = rcfd_io::cgns_write::write_bytes(&mesh).unwrap();
    if bad {
        for c in BAD {
            let old = height(c).to_le_bytes();
            let at: Vec<usize> = (0..b.len() - 7).filter(|&i| b[i..i + 8] == old).collect();
            assert_eq!(at.len(), 1, "the height of cell {c} is in the file once");
            b[at[0]..at[0] + 8].copy_from_slice(&(-2.0f64).to_le_bytes());
        }
    }
    b
}

/// The recipe with no steps of the mesh `source` of the project.
fn recipe(p: &Project, source: &str) -> String {
    let hash = rcfd_io::recipe::source_hash(&p.root.join("meshes").join(source)).unwrap();
    serde_json::json!({"form": 1, "source": {"path": source, "hash": hash}, "steps": []}).to_string()
}

/// Writes seed H in every form; the names of the meshes.
fn put_h(p: &Project, bad: bool) -> [&'static str; 5] {
    p.put("gmsh.msh", h_gmsh(bad));
    p.put("deck.inp", h_calculix(bad));
    p.put("fluent.msh", h_fluent(bad));
    p.put("h.cgns", h_cgns(bad));
    p.put("r.recipe.json", recipe(p, "gmsh.msh"));
    ["gmsh.msh", "deck.inp", "fluent.msh", "h.cgns", "r.recipe.json"]
}

/// The text of the refusal of `name` by its reader's own public function, as the case build puts it.
fn refusal(p: &Project, name: &str) -> String {
    let path = p.mesh(name);
    let e = match name {
        "deck.inp" => rcfd_io::calculix::read_file(&path),
        "h.cgns" => rcfd_io::cgns::read_file(&path),
        "e.exo" => rcfd_io::exodus::read_file(&path),
        "r.recipe.json" => return rcfd_io::recipe::build_file(&path).unwrap_err().to_string(),
        _ => rcfd_io::read_msh_file(&path),
    };
    format!("{}: {}", path.display(), e.unwrap_err())
}

#[test]
fn s3_seed_h_in_every_format() {
    let mut p = Project::new("s3");
    let mut ok = true;
    for name in put_h(&p, true) {
        let ds = p.run(name, "", FLOW, false);
        ok &= fires(&format!("S3 {name}"), &ds, &refusal(&p, name), 3, 12, &BAD);
    }
    ok &= p.nothing_written();
    assert!(ok);
}

// ---- the seed E: an Exodus file ---------------------------------------------------------------------------------------

/// `exodus_cantilever_hex8.exo`; with `bad` the corner nodes 20, 42 and 188 moved in y by three cell heights.
fn seed_e(bad: bool) -> Vec<u8> {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../rcfd-io/tests/data/exodus_cantilever_hex8.exo");
    let mut b = std::fs::read(file).unwrap();
    if bad {
        // the header's entry of `coordy`: name (8 bytes), rank, dimension, no attributes (8), type, size, begin
        let i = b.windows(8).position(|w| w == b"coordy\0\0").unwrap();
        let word = |k: usize| u32::from_be_bytes(b[i + k..i + k + 4].try_into().unwrap()) as usize;
        assert_eq!((word(8), word(24), word(28)), (1, 6, 8 * 189));
        let begin = word(32);
        for (node, y) in [(20, 0.15f64), (42, -0.05), (188, -0.05)] {
            b[begin + 8 * node..begin + 8 * node + 8].copy_from_slice(&y.to_be_bytes());
        }
    }
    b
}

const BAD_E: [usize; 3] = [19, 20, 79];

#[test]
fn s4_exodus() {
    let mut p = Project::new("s4");
    p.put("e.exo", seed_e(true));
    let ds = p.run("e.exo", "", FLOW, false);
    let mut ok = fires("S4 e.exo", &ds, &refusal(&p, "e.exo"), 3, 80, &BAD_E);
    ok &= p.nothing_written();
    assert!(ok);
}

#[test]
fn s5_solid_cases() {
    let mut p = Project::new("s5");
    p.put("e.exo", seed_e(true));
    put_h(&p, true);
    let shells =
        format!("{SOLID}\n[shell_sections.skin]\nelement_set = \"skin\"\nthickness = \"2 mm\"\nmaterial = \"steel\"\n");
    let mut ok = true;
    for (form, name, keys, rest, total, cells) in [
        ("gmsh", "gmsh.msh", "", SOLID, 12, BAD),
        ("gmsh with prisms", "gmsh.msh", "prisms = true", SOLID, 12, BAD),
        ("gmsh with shells", "gmsh.msh", "", shells.as_str(), 12, BAD),
        ("calculix", "deck.inp", "", SOLID, 12, BAD),
        ("exodus", "e.exo", "", SOLID, 80, BAD_E),
    ] {
        let ds = p.run(name, keys, rest, true);
        ok &= fires(&format!("S5 {form}"), &ds, &refusal(&p, name), 3, total, &cells);
    }
    ok &= p.nothing_written();
    assert!(ok);
}

#[test]
fn s6_no_code_where_the_read_does_not_fail_validate() {
    let mut p = Project::new("s6");
    let mut ok = true;
    for name in put_h(&p, false) {
        let ds = p.run(name, "", FLOW, false);
        ok &= silent(&format!("good {name}"), &ds, false);
    }
    p.put("e.exo", seed_e(false));
    p.put("n.rcfdmesh", seed_n(false));
    seed_o().write(&p.root.join("meshes/good"));
    for name in ["e.exo", "n.rcfdmesh", "good"] {
        let ds = p.run(name, "", FLOW, false);
        ok &= silent(&format!("good {name}"), &ds, false);
    }
    let mut o = seed_o();
    o.faces[0][0] = 9999;
    o.write(&p.root.join("meshes/point"));
    let ds = p.run("point", "", FLOW, false);
    ok &= silent("a point out of range", &ds, true);
    let pair = format!(
        "[mesh.periodic_pairs.x]\na = \"xmin\"\nb = \"nowhere\"\ntype = \"translational\"\noffset = [4.0, 0.0, 0.0]\n\n{FLOW}"
    );
    let ds = p.run("good", "", &pair, false);
    ok &= silent("a later step refused", &ds, true);
    ok &= p.nothing_written();
    assert!(ok);
}

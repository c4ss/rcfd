//! ADR 1111, F-1030: the case key `mesh.interfaces.<name>` splits a mesh file or recipe of two disconnected blocks into
//! the rotor and stator blocks and joins them through the frozen cylindrical join of `annulus_3d_cylindrical_interface`.
//! Checks J1, J2, X1, S1, R1 to R3, K1, K2 and NC1 of the registration, on its meshes G (mesh K2 of ADR 0109 by the
//! generator), F (G's two blocks in one file), Q (a recipe on F without its zone), X (F turned), C (a conformal annulus),
//! M (the 72-degree mesh of ADR 0112) and S (a sector with a periodic pair), written by the test into a folder under the
//! temporary directory. Each test prints its numbers and `met` or `MISSED` per row before its one assertion. Every case
//! text is a `format!` template, so `rules_w19c` E2 does not evaluate it.

use rcfd_api::case::{Case, Diagnostic};
use rcfd_api::sim::{build_mesh, Simulation};
use rcfd_core::vec3::Vec3;
use rcfd_io::native_mesh::{mesh_differences, write_file, NativeMesh};
use rcfd_mesh::gen::{annulus_3d, warp, Grading};
use rcfd_mesh::Mesh;
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

fn met(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

fn report(id: &str, rows: &[(String, bool)]) -> bool {
    for (t, ok) in rows {
        println!("{id}: {t}: {}", met(*ok));
    }
    rows.iter().all(|r| r.1)
}

/// A fresh folder for one test's files.
fn folder(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rcfd_f1030_{}_{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// The generator's mesh section of K2 (ADR 0109) with the interface radius `r_if`.
fn k2_generator(r_if: f64) -> String {
    format!(
        "[mesh]\ngenerator = \"annulus_3d_cylindrical_interface\"\nnx = 96\nny = 6\nnz = 4\nnx_right = 70\nny_right = 6\nnz_right = 6\ngrading = 3.0\nr_in = 0.5\nr_interface = {}\nr_out = 1.0\nlz = 0.4\n",
        r_if
    )
}

/// The generator's mesh section of M (T3 of `cylindrical_interface_w44b.rs`, refused by ADR 0112).
fn m_generator() -> String {
    format!(
        "[mesh]\ngenerator = \"annulus_3d_cylindrical_interface\"\nnx = {}\nny = 8\nnz = 2\nnx_right = 35\nny_right = 8\nnz_right = 3\nr_in = 0.5\nr_interface = 0.75\nr_out = 1.0\nlz = 0.4\n",
        48
    )
}

/// Case C2 of ADR 0109 after its mesh section (as `cylindrical_interface_w44b.rs` writes it).
const C2_REST: &str = "[physics]\nnu = 0.1\nrho = 1.0\n[boundaries.inner]\nvelocity = \"fixed\"\nvelocity_expression_x = \"-1.0 [m/s] * y / 1 [m]\"\nvelocity_expression_y = \"1.0 [m/s] * x / 1 [m]\"\n[boundaries.outer]\nvelocity = \"fixed\"\nvelocity_expression_x = \"-0.0 [m/s] * y / 1 [m]\"\nvelocity_expression_y = \"0.0 [m/s] * x / 1 [m]\"\n[boundaries.zmin]\nvelocity = \"symmetry\"\n[boundaries.zmax]\nvelocity = \"symmetry\"\n[solver]\nvelocity_correction = \"face_flux\"\nalgorithm = \"simplec\"\nconvection = \"linear_upwind\"\nnon_orthogonal_correctors = 1\nmax_iterations = 4000\ntolerance_u = 1e-10\ntolerance_p = 1e-10\n[sources.rotor]\ntype = \"mrf\"\nrotation_axis = [0.0, 0.0, 1.0]\nangular_velocity = 1.0\nzone = \"cell_zone\"\ncell_zone = \"rotor\"\n";

/// The entry `stage` of the key.
fn entry(zone: &str, rotor_patch: &str, stator_patch: &str, origin: Vec3, axis: Vec3) -> String {
    format!(
        "[mesh.interfaces.stage]\nrotor_zone = \"{}\"\nrotor_patch = \"{}\"\nstator_patch = \"{}\"\norigin = [{:?}, {:?}, {:?}]\naxis = [{:?}, {:?}, {:?}]\n",
        zone, rotor_patch, stator_patch, origin[0], origin[1], origin[2], axis[0], axis[1], axis[2]
    )
}

/// K_F's entry.
fn stage() -> String {
    entry("rotor", "rotor_side", "stator_side", [0.0; 3], [0.0, 0.0, 1.0])
}

/// The case with `mesh.source = "file"` naming `file`, then `rest`.
fn file_case(file: &Path, rest: &str) -> String {
    let f = file.to_string_lossy().replace('\\', "/");
    format!("[mesh]\nsource = \"file\"\nfile = \"{}\"\n{}", f, rest)
}

fn parse(text: &str) -> Case {
    Case::parse_toml(text).unwrap_or_else(|d| panic!("{d:?}\n{text}"))
}

fn built(text: &str) -> Mesh {
    build_mesh(&parse(text)).unwrap_or_else(|d| panic!("{d:?}"))
}

/// K2's blocks, the generator's calls (`cylindrical_interface_blocks` of `sim.rs`).
fn k2_blocks() -> (Mesh, Mesh) {
    (
        annulus_3d(96, 6, 4, 0.5, 0.75, 0.4, 0.0, Grading::Expansion(3.0)).unwrap(),
        annulus_3d(70, 6, 6, 0.75, 1.0, 0.4, 0.0, Grading::Expansion(1.0 / 3.0)).unwrap(),
    )
}

/// A part of a patch of `two_blocks`: the block, its patch, its point and cell offsets.
type Part<'a> = (&'a Mesh, &'a str, usize, usize);

/// Two blocks in one mesh (F of the registration): a's points then b's, a's internal faces then b's, the patches `inner`
/// (a's inner), `rotor_side` (a's outer), `stator_side` (b's inner), `outer` (b's outer), `zmin` and `zmax` (a's faces then
/// b's); with `zone` the cell zone `rotor` of a's cells.
fn two_blocks(a: &Mesh, b: &Mesh, zone: bool) -> Mesh {
    let (npa, nca) = (a.n_points(), a.n_cells());
    let mut points = a.points().to_vec();
    points.extend_from_slice(b.points());
    let (mut faces, mut owner, mut neighbour) = (Vec::new(), Vec::new(), Vec::new());
    for (m, dp, dc) in [(a, 0, 0), (b, npa, nca)] {
        for f in 0..m.n_internal_faces() {
            faces.push(m.face_points(f).iter().map(|q| q + dp).collect::<Vec<usize>>());
            owner.push(m.owner()[f] + dc);
            neighbour.push(m.neighbour()[f] + dc);
        }
    }
    let parts: [(&str, Vec<Part>); 6] = [
        ("inner", vec![(a, "inner", 0, 0)]),
        ("rotor_side", vec![(a, "outer", 0, 0)]),
        ("stator_side", vec![(b, "inner", npa, nca)]),
        ("outer", vec![(b, "outer", npa, nca)]),
        ("zmin", vec![(a, "zmin", 0, 0), (b, "zmin", npa, nca)]),
        ("zmax", vec![(a, "zmax", 0, 0), (b, "zmax", npa, nca)]),
    ];
    let mut patches = Vec::new();
    for (name, list) in parts {
        let mut size = 0;
        let kind = list[0].0.patch(list[0].1).unwrap().kind.clone();
        for (m, p, dp, dc) in list {
            for f in m.patch(p).unwrap().faces() {
                faces.push(m.face_points(f).iter().map(|q| q + dp).collect());
                owner.push(m.owner()[f] + dc);
                size += 1;
            }
        }
        patches.push((name.to_string(), kind, size));
    }
    let mut out = Mesh::from_face_lists(points, faces, owner, neighbour, patches).unwrap();
    if zone {
        out.add_cell_zone("rotor", (0..nca).collect()).unwrap();
    }
    out
}

fn write(m: &Mesh, path: PathBuf) -> PathBuf {
    write_file(
        &path,
        &NativeMesh {
            mesh: Some(m.clone()),
            ..Default::default()
        },
    )
    .unwrap();
    path
}

/// F: K2's blocks in one file with the zone `rotor`, in `dir`.
fn f_file(dir: &Path) -> PathBuf {
    let (a, b) = k2_blocks();
    write(&two_blocks(&a, &b, true), dir.join("f.rcfdmesh"))
}

/// The diagnostics of a case: those of parsing, else those of `build_mesh`; empty when both succeed.
fn diags(text: &str) -> Vec<Diagnostic> {
    match Case::parse_toml(text) {
        Err(d) => d,
        Ok(c) => build_mesh(&c).err().unwrap_or_default(),
    }
}

fn has(d: &[Diagnostic], path: &str, needle: &str) -> bool {
    d.iter().any(|x| x.path == path && x.message.contains(needle))
}

/// The largest absolute difference over the largest absolute value of `b` (absolute when `b` is zero).
fn rel(a: &[f64], b: &[f64]) -> f64 {
    assert_eq!(a.len(), b.len());
    let d = a.iter().zip(b).map(|(x, y)| (x - y).abs()).fold(0.0f64, f64::max);
    let s = b.iter().map(|x| x.abs()).fold(0.0f64, f64::max);
    if s > 0.0 {
        d / s
    } else {
        d
    }
}

fn flat(v: &[Vec3]) -> Vec<f64> {
    v.iter().flat_map(|x| x.iter().copied()).collect()
}

/// The four geometric differences of the registration (face centres and cell centres over r_out = 1.0, area vectors and
/// volumes relative), by position; counts must be equal.
fn geometry(m: &Mesh, g: &Mesh) -> [f64; 4] {
    let abs = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(x, y)| (x - y).abs()).fold(0.0f64, f64::max) / 1.0;
    [
        abs(&flat(m.face_centres()), &flat(g.face_centres())),
        rel(&flat(m.face_area_vectors()), &flat(g.face_area_vectors())),
        abs(&flat(m.cell_centres()), &flat(g.cell_centres())),
        rel(m.cell_volumes(), g.cell_volumes()),
    ]
}

fn counts(m: &Mesh) -> [usize; 4] {
    [m.n_points(), m.n_faces(), m.n_internal_faces(), m.n_cells()]
}

/// The rows of J1, J2 and X1: counts equal, then each geometric difference at most 1e-12.
fn compare(m: &Mesh, g: &Mesh) -> Vec<(String, bool)> {
    let (cm, cg) = (counts(m), counts(g));
    let mut rows = vec![(
        format!("counts (points, faces, internal faces, cells) {cm:?} against {cg:?}"),
        cm == cg,
    )];
    if cm != cg {
        return rows;
    }
    let d = geometry(m, g);
    for (name, v) in ["face centres", "area vectors", "cell centres", "volumes"]
        .iter()
        .zip(d)
    {
        rows.push((format!("{name}: {v:.3e} (limit 1e-12)"), v <= 1e-12));
    }
    rows
}

#[test]
fn j1_the_key_joins_the_two_blocks_of_one_file_as_the_generator() {
    let dir = folder("j1");
    let f = f_file(&dir);
    let m = built(&file_case(&f, &stage()));
    let g = built(&k2_generator(0.75));
    let mut rows = compare(&m, &g);
    rows.push((
        format!(
            "cell zones {:?} against the generator's",
            m.cell_zones()
                .iter()
                .map(|z| (&z.name, z.ids.len()))
                .collect::<Vec<_>>()
        ),
        m.cell_zones() == g.cell_zones(),
    ));
    let d = mesh_differences(&m, &g);
    println!("J1: mesh_differences against G (printed, no limit): {} {d:?}", d.len());
    assert!(report("J1", &rows));
}

#[test]
fn j2_the_key_on_a_recipe() {
    let dir = folder("j2");
    let (a, b) = k2_blocks();
    let f0 = write(&two_blocks(&a, &b, false), dir.join("f0.rcfdmesh"));
    let hash = rcfd_io::recipe::source_hash(&f0).unwrap();
    let recipe = json!({
        "form": 1,
        "source": {"path": "f0.rcfdmesh", "hash": hash},
        "steps": [{"kind": "cell_zone", "name": "rotor", "select": {"by": "cylinder", "radius": 0.75}}]
    });
    let q = dir.join("q.recipe.json");
    std::fs::write(&q, serde_json::to_string_pretty(&recipe).unwrap()).unwrap();
    let m = built(&file_case(&q, &stage()));
    let g = built(&k2_generator(0.75));
    let mut rows = compare(&m, &g);
    rows.push((
        "cell zones equal to the generator's".into(),
        m.cell_zones() == g.cell_zones(),
    ));
    assert!(report("J2", &rows));
}

#[test]
fn x1_an_axis_other_than_z_on_the_turned_mesh() {
    let dir = folder("x1");
    let (a, b) = k2_blocks();
    let t = 30f64.to_radians();
    let (c, s) = (t.cos(), t.sin());
    let shift = [0.3, -0.2, 0.1];
    let map = move |p: Vec3| {
        [
            p[0] + shift[0],
            c * p[1] - s * p[2] + shift[1],
            s * p[1] + c * p[2] + shift[2],
        ]
    };
    let x = write(&warp(&two_blocks(&a, &b, true), map).unwrap(), dir.join("x.rcfdmesh"));
    let axis = [0.0, -s, c];
    println!("X1: origin {shift:?}, axis {axis:?}");
    let m = built(&file_case(
        &x,
        &entry("rotor", "rotor_side", "stator_side", shift, axis),
    ));
    let g = warp(&built(&k2_generator(0.75)), map).unwrap();
    let rows = compare(&m, &g);
    assert!(report("X1", &rows));
}

/// ux, uy, uz, p and the face flux of a simulation.
fn fields(sim: &Simulation) -> Vec<Vec<f64>> {
    let mut out: Vec<Vec<f64>> = ["ux", "uy", "uz", "p"].iter().map(|f| sim.field(f).unwrap()).collect();
    out.push(sim.flux().to_vec());
    out
}

#[test]
fn s1_the_frozen_steady_run_on_the_joined_file() {
    let dir = folder("s1");
    let f = f_file(&dir);
    let run = |text: String| {
        let mut sim = Simulation::new(&parse(&text)).unwrap_or_else(|d| panic!("{d:?}"));
        let n = sim.run(100);
        (n, sim.failure().is_none(), fields(&sim))
    };
    let (ng, okg, g) = run(format!("{}{}", k2_generator(0.75), C2_REST));
    let (nk, okk, k) = run(format!("{}{}", file_case(&f, &stage()), C2_REST));
    let mut rows = vec![(
        format!("iterations {ng} (generator) and {nk} (key); no failure {okg} {okk}"),
        ng == nk && okg && okk,
    )];
    for (i, name) in ["ux", "uy", "uz", "p", "flux"].iter().enumerate() {
        let r = rel(&k[i], &g[i]);
        rows.push((format!("{name}: relative difference {r:.3e} (limit 1e-12)"), r <= 1e-12));
    }
    assert!(report("S1", &rows));
}

/// The numbers of a refusal message: the count after "share " and the point after "first at (".
fn shared_count_and_place(msg: &str) -> Option<(usize, Vec3)> {
    let n = msg.split("share ").nth(1)?.split(' ').next()?.parse().ok()?;
    let inside = msg.split("first at (").nth(1)?.split(')').next()?;
    let v: Vec<f64> = inside.split(", ").filter_map(|x| x.parse().ok()).collect();
    (v.len() == 3).then(|| (n, [v[0], v[1], v[2]]))
}

#[test]
fn r1_blocks_that_share_nodes_are_refused_with_the_place() {
    let dir = folder("r1");
    let mut c = annulus_3d(24, 4, 2, 0.5, 1.0, 0.4, 0.0, Grading::Uniform).unwrap();
    let inside: Vec<usize> = (0..c.n_cells())
        .filter(|&i| c.cell_centres()[i][0].hypot(c.cell_centres()[i][1]) < 0.75)
        .collect();
    c.add_cell_zone("rotor", inside).unwrap();
    let file = write(&c, dir.join("c.rcfdmesh"));
    let text = format!(
        "{}{}",
        file_case(&file, &entry("rotor", "inner", "outer", [0.0; 3], [0.0, 0.0, 1.0])),
        C2_REST
    );
    let at = "mesh.interfaces.stage";
    let b = build_mesh(&parse(&text)).err().unwrap_or_default();
    let s = Simulation::new(&parse(&text)).err().unwrap_or_default();
    let mut rows = vec![
        (
            format!("build_mesh refuses at {at}: {b:?}"),
            b.iter().any(|d| d.path == at),
        ),
        (
            format!("Simulation::new refuses at {at}"),
            s.iter().any(|d| d.path == at),
        ),
    ];
    let parsed = b.first().and_then(|d| shared_count_and_place(&d.message));
    let (n, x) = parsed.unwrap_or((0, [0.0; 3]));
    let r = x[0].hypot(x[1]);
    rows.push((format!("shared nodes {n} (72)"), n == 72));
    rows.push((
        format!("the place {x:?} at radius {r} (0.75 within 1e-12 relative)"),
        parsed.is_some() && ((r - 0.75) / 0.75).abs() <= 1e-12,
    ));
    assert!(report("R1", &rows));
}

#[test]
fn r2_the_70_degree_refusal_is_the_generators() {
    let dir = folder("r2");
    let a = annulus_3d(48, 8, 2, 0.5, 0.75, 0.4, 0.0, Grading::Uniform).unwrap();
    let b = annulus_3d(35, 8, 3, 0.75, 1.0, 0.4, 0.0, Grading::Uniform).unwrap();
    let file = write(&two_blocks(&a, &b, true), dir.join("m.rcfdmesh"));
    let key = build_mesh(&parse(&file_case(&file, &stage())))
        .err()
        .unwrap_or_default();
    let gen = build_mesh(&parse(&m_generator())).err().unwrap_or_default();
    let key_at = key.iter().find(|d| d.path == "mesh.interfaces.stage");
    let gen_at = gen.iter().find(|d| d.path == "mesh.r_interface");
    println!("R2: key {key:?}\nR2: generator {gen:?}");
    let rows = vec![
        ("the key refused at mesh.interfaces.stage".into(), key_at.is_some()),
        ("the generator refused at mesh.r_interface".into(), gen_at.is_some()),
        (
            "the generator's message is the key's followed by \"; mesh.isotropic_interface = true sizes them\"".into(),
            match (key_at, gen_at) {
                (Some(k), Some(g)) => g.message == format!("{}; mesh.isotropic_interface = true sizes them", k.message),
                _ => false,
            },
        ),
    ];
    assert!(report("R2", &rows));
}

#[test]
fn r3_refusals_are_located() {
    let dir = folder("r3");
    let f = f_file(&dir);
    let (a, b) = k2_blocks();
    let mut every = two_blocks(&a, &b, true);
    every.add_cell_zone("every", (0..every.n_cells()).collect()).unwrap();
    let every = write(&every, dir.join("every.rcfdmesh"));
    let mut sector = built(&format!(
        "[mesh]\ngenerator = \"annulus_3d_sector\"\nnx = {}\nny = 4\nnz = 3\nr_in = 0.5\nr_out = 1.0\nlz = 0.5\nsector_angle = 40.0\ngrading = 1.5\n",
        6
    ));
    let inside: Vec<usize> = (0..sector.n_cells())
        .filter(|&i| sector.cell_centres()[i][0].hypot(sector.cell_centres()[i][1]) < 0.75)
        .collect();
    sector.add_cell_zone("rotor", inside).unwrap();
    let sector = write(&sector, dir.join("s.rcfdmesh"));
    let z = [0.0, 0.0, 1.0];
    let e = "mesh.interfaces.stage";
    let cases: Vec<(&str, String, String, &str)> = vec![
        ("(a)", format!("{}{}", k2_generator(0.75), stage()), e.into(), "file"),
        (
            "(b)",
            file_case(&f, &entry("rotr", "rotor_side", "stator_side", [0.0; 3], z)),
            format!("{e}.rotor_zone"),
            "cell zones: rotor",
        ),
        (
            "(c)",
            file_case(&f, &entry("rotor", "nope", "stator_side", [0.0; 3], z)),
            format!("{e}.rotor_patch"),
            "rotor_side",
        ),
        (
            "(d)",
            file_case(&f, &entry("rotor", "rotor_side", "rotor_side", [0.0; 3], z)),
            format!("{e}.stator_patch"),
            "two patches",
        ),
        (
            "(e)",
            file_case(&f, &stage().replace("axis = [0.0, 0.0, 1.0]", "axis = []")),
            format!("{e}.axis"),
            "axis",
        ),
        (
            "(f)",
            file_case(&f, &entry("rotor", "stator_side", "rotor_side", [0.0; 3], z)),
            format!("{e}.rotor_patch"),
            "stator block",
        ),
        (
            "(g)",
            file_case(&every, &entry("every", "rotor_side", "stator_side", [0.0; 3], z)),
            format!("{e}.rotor_zone"),
            "every cell",
        ),
        (
            "(h)",
            file_case(&sector, &entry("rotor", "inner", "outer", [0.0; 3], z)),
            e.into(),
            "theta_min",
        ),
    ];
    let mut rows = Vec::new();
    for (id, text, path, needle) in cases {
        let d = diags(&text);
        rows.push((format!("{id} at {path}, \"{needle}\": {d:?}"), has(&d, &path, needle)));
    }
    let n = rows.iter().filter(|r| r.1).count();
    println!("R3: {n} of 8");
    assert!(report("R3", &rows));
}

#[test]
fn k1_the_json_schema_lists_the_optional_table() {
    let js = rcfd_api::schema::case_schema().to_json_schema();
    let m = &js["properties"]["mesh"];
    let t = &m["properties"]["interfaces"];
    let item = &t["additionalProperties"];
    let mut rows = vec![
        (
            format!("x-rcfd-optional {}", t["x-rcfd-optional"]),
            t["x-rcfd-optional"] == json!(true),
        ),
        (
            format!("x-rcfd-named-objects {}", t["x-rcfd-named-objects"]),
            t["x-rcfd-named-objects"] == json!(true),
        ),
    ];
    let want = [
        ("rotor_zone", "string"),
        ("rotor_patch", "string"),
        ("stator_patch", "string"),
        ("origin", "array"),
        ("axis", "array"),
    ];
    let props = item["properties"].as_object().cloned().unwrap_or_default();
    let keys: Vec<&String> = props.keys().collect();
    rows.push((
        format!("entry keys {keys:?}"),
        props.len() == want.len()
            && want
                .iter()
                .all(|(k, ty)| props.get(*k).is_some_and(|p| p["type"] == json!(ty))),
    ));
    let required: Vec<Value> = m["required"].as_array().cloned().unwrap_or_default();
    let key = |v: &Value| v.as_str().unwrap_or_default().to_string();
    let mut req = required.clone();
    let mut exp: Vec<Value> = m["properties"]
        .as_object()
        .unwrap()
        .iter()
        .filter(|(_, v)| v["x-rcfd-optional"] != json!(true))
        .map(|(k, _)| json!(k))
        .collect();
    req.sort_by_key(key);
    exp.sort_by_key(key);
    rows.push((
        format!(
            "mesh.required ({} names) does not name interfaces and is the other non-optional fields",
            required.len()
        ),
        !required.contains(&json!("interfaces")) && req == exp,
    ));
    let d = Case::new();
    rows.push((
        "Case::new() holds no interfaces".into(),
        d.tree.to_json()["mesh"].get("interfaces").is_none() && !d.to_toml().contains("mesh.interfaces"),
    ));
    let g = parse(&k2_generator(0.75));
    rows.push((
        "G's case holds no interfaces".into(),
        g.tree.to_json()["mesh"].get("interfaces").is_none() && !g.to_toml().contains("mesh.interfaces"),
    ));
    assert!(report("K1", &rows));
}

/// `schemaLeaves` of `apps/studio-web/tests/support/capabilities.ts` (lines 89 to 116): (path, type) of every leaf.
fn leaves(node: &Value, at: &mut Vec<String>, out: &mut Vec<(String, Value)>) {
    let mut inner = false;
    if let Some(props) = node.get("properties").and_then(Value::as_object) {
        for (k, v) in props {
            if v.is_object() {
                inner = true;
                at.push(k.clone());
                leaves(v, at, out);
                at.pop();
            }
        }
    }
    if let Some(ap) = node.get("additionalProperties").filter(|v| v.is_object()) {
        inner = true;
        at.push("*".into());
        leaves(ap, at, out);
        at.pop();
    }
    if let Some(items) = node.get("items").filter(|v| v.is_object()) {
        if items.get("properties").is_some_and(Value::is_object)
            || items.get("additionalProperties").is_some_and(Value::is_object)
        {
            inner = true;
            at.push("[]".into());
            leaves(items, at, out);
            at.pop();
        }
    }
    if !inner && !at.is_empty() {
        let ty = node
            .get("type")
            .filter(|t| t.is_string() || t.is_array())
            .cloned()
            .unwrap_or(Value::Null);
        out.push((at.join("."), ty));
    }
}

#[test]
#[ignore = "record of K2 as registered, met before the inventory edit (gate runs 49809554737, 49839410429); restated as K2b by ADR 1111 Amendment 2"]
fn k2_the_inventory_gains_only_the_five_keys() {
    let js = rcfd_api::schema::case_schema().to_json_schema();
    let mut live = Vec::new();
    leaves(&js, &mut Vec::new(), &mut live);
    let live: BTreeSet<String> = live.iter().map(|(p, t)| format!("case:{p} {t}")).collect();
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../apps/studio-web/capabilities/inventory.json");
    let inv: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    let committed: BTreeSet<String> = inv["capabilities"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| c["kind"] == json!("case_key"))
        .map(|c| {
            format!(
                "{} {}",
                c["id"].as_str().unwrap(),
                c.get("type").cloned().unwrap_or(Value::Null)
            )
        })
        .collect();
    let added: BTreeSet<String> = live.difference(&committed).cloned().collect();
    let removed: BTreeSet<String> = committed.difference(&live).cloned().collect();
    let want: BTreeSet<String> = [
        ("axis", "array"),
        ("origin", "array"),
        ("rotor_patch", "string"),
        ("rotor_zone", "string"),
        ("stator_patch", "string"),
    ]
    .iter()
    .map(|(k, t)| format!("case:mesh.interfaces.*.{k} \"{t}\""))
    .collect();
    println!("K2: live {} rows, committed {} rows", live.len(), committed.len());
    let rows = vec![
        (format!("live minus committed: {added:?}"), added == want),
        (format!("committed minus live: {removed:?}"), removed.is_empty()),
    ];
    assert!(report("K2", &rows));
}

/// K2b (ADR 1111 Amendment 2): after the maintainer's additive edit, the committed inventory holds the live `case_key`
/// rows, the five keys among them.
#[test]
fn k2b_the_inventory_holds_the_five_keys() {
    let js = rcfd_api::schema::case_schema().to_json_schema();
    let mut live = Vec::new();
    leaves(&js, &mut Vec::new(), &mut live);
    let live: BTreeSet<String> = live.iter().map(|(p, t)| format!("case:{p} {t}")).collect();
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../apps/studio-web/capabilities/inventory.json");
    let inv: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    let committed: BTreeSet<String> = inv["capabilities"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| c["kind"] == json!("case_key"))
        .map(|c| {
            format!(
                "{} {}",
                c["id"].as_str().unwrap(),
                c.get("type").cloned().unwrap_or(Value::Null)
            )
        })
        .collect();
    let five: BTreeSet<String> = [
        ("axis", "array"),
        ("origin", "array"),
        ("rotor_patch", "string"),
        ("rotor_zone", "string"),
        ("stator_patch", "string"),
    ]
    .iter()
    .map(|(k, t)| format!("case:mesh.interfaces.*.{k} \"{t}\""))
    .collect();
    println!("K2b: live {} rows, committed {} rows", live.len(), committed.len());
    let rows = vec![
        ("live equals committed".to_string(), live == committed),
        (format!("the five rows present: {five:?}"), five.is_subset(&committed)),
    ];
    assert!(report("K2b", &rows));
}

#[test]
fn nc1_the_comparison_sees_a_different_mesh() {
    let dir = folder("nc1");
    let f = f_file(&dir);
    let m = built(&file_case(&f, &stage()));
    let other = built(&k2_generator(0.76));
    let same = counts(&m) == counts(&other);
    let worst = if same {
        geometry(&m, &other).iter().copied().fold(0.0f64, f64::max)
    } else {
        0.0
    };
    let rows = vec![
        (format!("counts equal against r_interface 0.76: {same}"), same),
        (format!("largest difference {worst:.3e} (above 1e-12)"), worst > 1e-12),
    ];
    assert!(report("NC1", &rows));
}

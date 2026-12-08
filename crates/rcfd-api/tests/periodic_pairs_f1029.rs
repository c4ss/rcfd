//! ADR 1021, F-1029: the case key `mesh.periodic_pairs.<name>` makes two patches of a mesh file or recipe a periodic pair.
//! Checks P1 to P3, R1 to R3, G1, S1, S2, F1, K1 and NC1 of the registration, with its meshes S (an `annulus_3d_sector`),
//! T (a `box_2d` with `periodic_x`) and Q (a recipe on S's file), written by the test into a folder under the temporary
//! directory. Each test prints its numbers and `met` or `MISSED` per row before its one assertion.

use rcfd_api::case::{Case, Diagnostic};
use rcfd_api::sim::{build_mesh, Simulation};
use rcfd_core::vec3::{self, Vec3};
use rcfd_io::native_mesh::{mesh_differences, write_file, NativeMesh};
use rcfd_mesh::{Mesh, PatchKind};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

fn met(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

/// A fresh folder for one test's files.
fn folder(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rcfd_f1029_{}_{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// The mesh section of S with the sector angle `deg` (ADR 1008's R6).
fn sector_mesh(deg: f64) -> String {
    let (nx, ny, nz) = (6, 4, 3);
    format!(
        "[mesh]\ngenerator = \"annulus_3d_sector\"\nnx = {nx}\nny = {ny}\nnz = {nz}\nr_in = 0.5\nr_out = 1.0\nlz = 0.5\nsector_angle = {deg:?}\ngrading = 1.5\n"
    )
}

/// The mesh section of T.
fn channel_mesh() -> String {
    let (nx, ny) = (8, 6);
    format!("[mesh]\ngenerator = \"box_2d\"\nnx = {nx}\nny = {ny}\nlx = 1.0\nly = 0.5\nperiodic_x = true\n")
}

/// The steady case SW on S (without its mesh section): ADR 1008's `ANNULAR` with a solid-body swirl at `zmin`.
const SW: &str = "[physics]\nnu = 0.01\nrho = 1.0\n[initial]\nvelocity = [0.0, 0.0, 1.0]\n[boundaries.zmin]\nvelocity = \"fixed\"\nvelocity_expression_x = \"-1 [1/s] * y\"\nvelocity_expression_y = \"1 [1/s] * x\"\nvelocity_expression_z = \"1 [m/s]\"\n[boundaries.zmax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\npressure_value = 0.0\n[boundaries.inner]\nvelocity = \"fixed\"\n[boundaries.outer]\nvelocity = \"fixed\"\n[solver]\nalgorithm = \"simplec\"\nconvection = \"upwind\"\n";

/// The transient case SWt: SW with piso.
const SWT: &str = "[physics]\nnu = 0.01\nrho = 1.0\n[initial]\nvelocity = [0.0, 0.0, 1.0]\n[boundaries.zmin]\nvelocity = \"fixed\"\nvelocity_expression_x = \"-1 [1/s] * y\"\nvelocity_expression_y = \"1 [1/s] * x\"\nvelocity_expression_z = \"1 [m/s]\"\n[boundaries.zmax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\npressure_value = 0.0\n[boundaries.inner]\nvelocity = \"fixed\"\n[boundaries.outer]\nvelocity = \"fixed\"\n[solver]\nalgorithm = \"piso\"\nconvection = \"upwind\"\ndt = 0.01\nend_time = 1.0\n";

/// The steady case CH on T (without its mesh section).
const CH: &str = "[physics]\nnu = 0.1\nrho = 1.0\nbody_force = [1.0, 0.0, 0.0]\n[initial]\nvelocity = [0.0, 0.0, 0.0]\n[boundaries.ymin]\nvelocity = \"fixed\"\n[boundaries.ymax]\nvelocity = \"fixed\"\n[solver]\nalgorithm = \"simplec\"\nconvection = \"upwind\"\n";

/// The rotational entry `seam` of K_S with the angle `deg`.
fn seam(deg: f64) -> String {
    format!(
        "[mesh.periodic_pairs.seam]\na = \"theta_min\"\nb = \"theta_max\"\ntype = \"rotational\"\norigin = [0.0, 0.0, 0.0]\naxis = [0.0, 0.0, 1.0]\nangle = {deg:?}\n"
    )
}

/// The translational entry `x` of K_T with the offset `dx`.
fn shift(dx: f64) -> String {
    format!(
        "[mesh.periodic_pairs.x]\na = \"xmin\"\nb = \"xmax\"\ntype = \"translational\"\noffset = [{dx:?}, 0.0, 0.0]\n"
    )
}

fn parse(text: &str) -> Case {
    Case::parse_toml(text).unwrap_or_else(|d| panic!("{d:?}\n{text}"))
}

/// The case with `mesh.source = "file"` naming `file`, then `rest` (pair tables and the case).
fn file_case(file: &Path, rest: &str) -> String {
    let f = file.to_string_lossy().replace('\\', "/");
    format!("[mesh]\nsource = \"file\"\nfile = \"{f}\"\n{rest}")
}

fn generator(text: &str) -> Mesh {
    build_mesh(&parse(text)).unwrap_or_else(|d| panic!("{d:?}"))
}

/// `m` with the patches `names` made plain (generic, no partner, no rotation).
fn unpaired(m: &Mesh, names: &[&str]) -> Mesh {
    let mut topo = m.topology().clone();
    for p in topo.patches.iter_mut() {
        if names.contains(&p.name.as_str()) {
            p.kind = PatchKind::Generic;
            p.periodic_with = None;
            p.rotation = None;
        }
    }
    let out = Mesh::from_topology(topo).unwrap();
    for n in names {
        let p = out.patch(n).unwrap();
        assert!(p.kind == PatchKind::Generic && p.periodic_with.is_none() && p.rotation.is_none());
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

/// F_S: S's generator mesh written without its pair, in `dir`.
fn sector_file(dir: &Path) -> PathBuf {
    let g = generator(&sector_mesh(40.0));
    write(&unpaired(&g, &["theta_min", "theta_max"]), dir.join("s.rcfdmesh"))
}

/// F_T: T's generator mesh written without its pair, in `dir`.
fn channel_file(dir: &Path) -> PathBuf {
    let g = generator(&channel_mesh());
    write(&unpaired(&g, &["xmin", "xmax"]), dir.join("t.rcfdmesh"))
}

fn has(d: &[Diagnostic], path: &str, needle: &str) -> bool {
    d.iter().any(|x| x.path == path && x.message.contains(needle))
}

/// The diagnostics of a case: those of parsing, else those of `build_mesh`; empty when both succeed.
fn diags(text: &str) -> Vec<Diagnostic> {
    match Case::parse_toml(text) {
        Err(d) => d,
        Ok(c) => build_mesh(&c).err().unwrap_or_default(),
    }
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

/// G1's four relative differences (face centres, area vectors, cell centres, volumes) and the count of differing bits.
fn geometry(m: &Mesh, g: &Mesh, length: f64) -> ([f64; 4], usize) {
    let abs_over =
        |a: &[f64], b: &[f64], s: f64| a.iter().zip(b).map(|(x, y)| (x - y).abs()).fold(0.0f64, f64::max) / s;
    assert_eq!(m.n_faces(), g.n_faces());
    assert_eq!(m.n_cells(), g.n_cells());
    let (fa, fb) = (flat(m.face_centres()), flat(g.face_centres()));
    let (sa, sb) = (flat(m.face_area_vectors()), flat(g.face_area_vectors()));
    let (ca, cb) = (flat(m.cell_centres()), flat(g.cell_centres()));
    let (va, vb) = (m.cell_volumes().to_vec(), g.cell_volumes().to_vec());
    let bits = [(&fa, &fb), (&sa, &sb), (&ca, &cb), (&va, &vb)]
        .iter()
        .map(|(a, b)| {
            a.iter()
                .zip(b.iter())
                .filter(|(x, y)| x.to_bits() != y.to_bits())
                .count()
        })
        .sum();
    (
        [
            abs_over(&fa, &fb, length),
            rel(&sa, &sb),
            abs_over(&ca, &cb, length),
            rel(&va, &vb),
        ],
        bits,
    )
}

/// ux, uy, uz, p and the face flux of a simulation.
fn fields(sim: &Simulation) -> Vec<Vec<f64>> {
    let mut out: Vec<Vec<f64>> = ["ux", "uy", "uz", "p"].iter().map(|f| sim.field(f).unwrap()).collect();
    out.push(sim.flux().to_vec());
    out
}

fn fnv1a(v: &[Vec<f64>]) -> u64 {
    let mut acc = 0xcbf2_9ce4_8422_2325_u64;
    for x in v.iter().flatten() {
        for b in x.to_bits().to_le_bytes() {
            acc ^= u64::from(b);
            acc = acc.wrapping_mul(0x0100_0000_01b3);
        }
    }
    acc
}

const NAMES: [&str; 5] = ["ux", "uy", "uz", "p", "flux"];

/// The numbers after `key` in a message, up to the next space or `)` / `,`.
fn number_after(msg: &str, key: &str) -> f64 {
    let i = msg.find(key).unwrap_or_else(|| panic!("'{key}' not in: {msg}")) + key.len();
    let s: String = msg[i..]
        .chars()
        .take_while(|c| c.is_ascii_digit() || matches!(c, '.' | 'e' | 'E' | '-' | '+'))
        .collect();
    s.parse().unwrap_or_else(|e| panic!("{s}: {e} in {msg}"))
}

/// The place `(x, y, z)` after "at (" in a message.
fn place_of(msg: &str) -> Vec3 {
    let i = msg.find(" at (").unwrap() + 5;
    let j = i + msg[i..].find(')').unwrap();
    let v: Vec<f64> = msg[i..j].split(", ").map(|s| s.trim().parse().unwrap()).collect();
    [v[0], v[1], v[2]]
}

/// The test's own mismatch (D4 step 3, written again): for every face of `a` mapped by `t` its distance to the nearest
/// face of `b`, for every face of `b` its distance to the nearest mapped face of `a`, as (centre, own mismatch).
fn own_mismatch(m: &Mesh, a: &str, b: &str, t: &dyn Fn(Vec3) -> Vec3) -> Vec<(Vec3, f64)> {
    let cf = m.face_centres();
    let (pa, pb) = (m.patch(a).unwrap(), m.patch(b).unwrap());
    let mapped: Vec<Vec3> = pa.faces().map(|f| t(cf[f])).collect();
    let mut out = Vec::new();
    for (i, f) in pa.faces().enumerate() {
        let d = pb
            .faces()
            .map(|g| vec3::norm(vec3::sub(cf[g], mapped[i])))
            .fold(f64::INFINITY, f64::min);
        out.push((cf[f], d));
    }
    for g in pb.faces() {
        let d = mapped
            .iter()
            .map(|x| vec3::norm(vec3::sub(cf[g], *x)))
            .fold(f64::INFINITY, f64::min);
        out.push((cf[g], d));
    }
    out
}

/// R1 and R2: the refusal of `text` at `path` against the test's own worst mismatch of the mesh `m`.
fn refusal_rows(
    text: &str,
    path: &str,
    m: &Mesh,
    a: &str,
    b: &str,
    t: &dyn Fn(Vec3) -> Vec3,
    length: f64,
) -> Vec<(String, bool)> {
    let mut rows = Vec::new();
    let d = diags(text);
    let at: Vec<&Diagnostic> = d.iter().filter(|x| x.path == path).collect();
    rows.push((
        format!("build_mesh refuses at {path}: {d:?}"),
        at.len() == 1 && d.len() == 1,
    ));
    let sim = Simulation::new(&parse(text));
    let sim_ok = matches!(&sim, Err(e) if e.iter().any(|x| x.path == path));
    rows.push(("Simulation::new refuses at the same path".into(), sim_ok));
    let Some(x) = at.first() else {
        return rows;
    };
    let own = own_mismatch(m, a, b, t);
    let w_t = own.iter().map(|x| x.1).fold(0.0f64, f64::max);
    let w = number_after(&x.message, "worst mismatch ");
    let dw = (w - w_t).abs() / w_t;
    rows.push((
        format!("worst mismatch {w:e} against the test's {w_t:e}: relative {dw:.3e} (limit 1e-12)"),
        dw <= 1e-12,
    ));
    let p = place_of(&x.message);
    let found = own
        .iter()
        .filter(|(c, _)| vec3::norm(vec3::sub(*c, p)) <= 1e-12 * length)
        .map(|(_, e)| (e - w_t).abs() / w_t)
        .fold(f64::INFINITY, f64::min);
    rows.push((
        format!("place ({:e}, {:e}, {:e}) is a face centre whose own mismatch equals w_t: relative {found:.3e} (limit 1e-12)", p[0], p[1], p[2]),
        found <= 1e-12,
    ));
    rows
}

fn report(tag: &str, rows: &[(String, bool)]) -> bool {
    for (r, ok) in rows {
        println!("{tag}: {r}: {}", met(*ok));
    }
    let ok = rows.iter().all(|r| r.1);
    println!(
        "{tag}: {} of {} rows met: {}",
        rows.iter().filter(|r| r.1).count(),
        rows.len(),
        met(ok)
    );
    ok
}

fn rotation_bits(m: &Mesh, name: &str) -> Option<[u64; 7]> {
    m.patch(name).unwrap().rotation.map(|r| {
        [
            r.origin[0].to_bits(),
            r.origin[1].to_bits(),
            r.origin[2].to_bits(),
            r.axis[0].to_bits(),
            r.axis[1].to_bits(),
            r.axis[2].to_bits(),
            r.angle.to_bits(),
        ]
    })
}

#[test]
fn p1_rotational_pair_on_a_mesh_file() {
    let dir = folder("p1");
    let g = generator(&sector_mesh(40.0));
    let f = sector_file(&dir);
    let m = build_mesh(&parse(&file_case(&f, &seam(40.0)))).unwrap_or_else(|d| panic!("{d:?}"));
    let mut rows = Vec::new();
    for (n, partner) in [("theta_min", "theta_max"), ("theta_max", "theta_min")] {
        let p = m.patch(n).unwrap();
        rows.push((
            format!("{n} kind {:?}, partner {:?}", p.kind, p.periodic_with),
            p.kind == PatchKind::Cyclic && p.periodic_with.as_deref() == Some(partner),
        ));
        let (a, b) = (rotation_bits(&m, n), rotation_bits(&g, n));
        rows.push((
            format!("{n} rotation {:?} bits equal to the generator's", p.rotation),
            a.is_some() && a == b,
        ));
    }
    let d = mesh_differences(&m, &g);
    rows.push((
        format!("mesh_differences against G_S: {} {d:?} (limit 0)", d.len()),
        d.is_empty(),
    ));
    assert!(report("P1", &rows));
}

#[test]
fn p2_translational_pair_on_a_mesh_file() {
    let dir = folder("p2");
    let g = generator(&channel_mesh());
    let f = channel_file(&dir);
    let m = build_mesh(&parse(&file_case(&f, &shift(1.0)))).unwrap_or_else(|d| panic!("{d:?}"));
    let mut rows = Vec::new();
    for (n, partner) in [("xmin", "xmax"), ("xmax", "xmin")] {
        let p = m.patch(n).unwrap();
        rows.push((
            format!(
                "{n} kind {:?}, partner {:?}, rotation {:?}",
                p.kind, p.periodic_with, p.rotation
            ),
            p.kind == PatchKind::Cyclic && p.periodic_with.as_deref() == Some(partner) && p.rotation.is_none(),
        ));
    }
    let d = mesh_differences(&m, &g);
    rows.push((
        format!("mesh_differences against G_T: {} {d:?} (limit 0)", d.len()),
        d.is_empty(),
    ));
    assert!(report("P2", &rows));
}

#[test]
fn p3_rotational_pair_on_a_recipe() {
    let dir = folder("p3");
    let f = sector_file(&dir);
    let hash = rcfd_io::recipe::source_hash(&f).unwrap();
    let recipe = json!({
        "form": 1,
        "source": {"path": "s.rcfdmesh", "hash": hash},
        "steps": [{"kind": "cell_zone", "name": "rotor", "select": {"by": "cylinder", "radius": 2.0}}]
    });
    let q = dir.join("q.recipe.json");
    std::fs::write(&q, serde_json::to_string_pretty(&recipe).unwrap()).unwrap();
    let m = build_mesh(&parse(&file_case(&q, &seam(40.0)))).unwrap_or_else(|d| panic!("{d:?}"));
    let mut g = generator(&sector_mesh(40.0));
    let n = g.n_cells();
    g.add_cell_zone("rotor", (0..n).collect()).unwrap();
    let d = mesh_differences(&m, &g);
    let rows = vec![(
        format!(
            "recipe with the key: mesh_differences against G_S with the zone rotor ({n} cells): {} {d:?} (limit 0)",
            d.len()
        ),
        d.is_empty(),
    )];
    assert!(report("P3", &rows));
}

#[test]
fn r1_wrong_angle_is_refused_with_the_worst_mismatch_and_its_place() {
    let dir = folder("r1");
    let f = sector_file(&dir);
    let g = generator(&sector_mesh(40.0));
    let (s, c) = 39f64.to_radians().sin_cos();
    let rot = move |x: Vec3| [x[0] * c - x[1] * s, x[0] * s + x[1] * c, x[2]];
    let rows = refusal_rows(
        &file_case(&f, &seam(39.0)),
        "mesh.periodic_pairs.seam",
        &g,
        "theta_min",
        "theta_max",
        &rot,
        1.0,
    );
    assert!(report("R1", &rows));
}

#[test]
fn r2_wrong_offset_is_refused_with_the_worst_mismatch_and_its_place() {
    let dir = folder("r2");
    let f = channel_file(&dir);
    let g = generator(&channel_mesh());
    let t = |x: Vec3| [x[0] + 0.9, x[1], x[2]];
    let rows = refusal_rows(
        &file_case(&f, &shift(0.9)),
        "mesh.periodic_pairs.x",
        &g,
        "xmin",
        "xmax",
        &t,
        1.0,
    );
    assert!(report("R2", &rows));
}

#[test]
fn r3_refusals_are_located() {
    let dir = folder("r3");
    let f = sector_file(&dir);
    let g = generator(&sector_mesh(40.0));
    let paired = write(&g, dir.join("s_paired.rcfdmesh"));
    let at = |k: &str| format!("mesh.periodic_pairs.seam.{k}");
    let entry = |body: &str| format!("[mesh.periodic_pairs.seam]\n{body}");
    let rot = "type = \"rotational\"\naxis = [0.0, 0.0, 1.0]\nangle = 40.0\n";
    let cases: Vec<(&str, String, String, &str)> = vec![
        (
            "(a) unknown patch",
            file_case(&f, &entry(&format!("a = \"theta_lo\"\nb = \"theta_max\"\n{rot}"))),
            at("a"),
            "theta_min",
        ),
        (
            "(b) the key on a generator",
            format!("{}{}", sector_mesh(40.0), seam(40.0)),
            "mesh.periodic_pairs.seam".into(),
            "mesh.source",
        ),
        ("(c) already periodic", file_case(&paired, &seam(40.0)), at("a"), "theta_max"),
        (
            "(d) face counts differ",
            file_case(&f, &entry(&format!("a = \"theta_min\"\nb = \"zmin\"\n{rot}"))),
            "mesh.periodic_pairs.seam".into(),
            "has 12 faces and 'zmin' has 24",
        ),
        (
            "(e) tolerance above the solver's",
            file_case(&f, &format!("{}tolerance = 1.0\n", seam(40.0))),
            at("tolerance"),
            "solver",
        ),
        (
            "(f) a equal to b",
            file_case(&f, &entry(&format!("a = \"theta_min\"\nb = \"theta_min\"\n{rot}"))),
            at("b"),
            "two patches",
        ),
        (
            "(g) no axis",
            file_case(&f, &entry("a = \"theta_min\"\nb = \"theta_max\"\ntype = \"rotational\"\nangle = 40.0\n")),
            at("axis"),
            "axis",
        ),
        (
            "(h) angle 0",
            file_case(&f, &entry("a = \"theta_min\"\nb = \"theta_max\"\naxis = [0.0, 0.0, 1.0]\nangle = 0.0\n")),
            at("angle"),
            "not 0",
        ),
        (
            "(i) translational with an angle",
            file_case(
                &f,
                &entry("a = \"theta_min\"\nb = \"theta_max\"\ntype = \"translational\"\noffset = [1.0, 0.0, 0.0]\nangle = 10.0\n"),
            ),
            at("angle"),
            "rotational",
        ),
        (
            "(j) angle as a unit string",
            file_case(&f, &entry("a = \"theta_min\"\nb = \"theta_max\"\naxis = [0.0, 0.0, 1.0]\nangle = \"40 deg\"\n")),
            at("angle"),
            "plain number",
        ),
        (
            "(k) a patch in two entries",
            file_case(
                &f,
                &format!(
                    "[mesh.periodic_pairs.s1]\na = \"theta_min\"\nb = \"theta_max\"\n{rot}[mesh.periodic_pairs.s2]\na = \"theta_min\"\nb = \"zmax\"\n{rot}"
                ),
            ),
            "mesh.periodic_pairs.s2.a".into(),
            "another entry",
        ),
    ];
    let mut rows = Vec::new();
    for (what, text, path, needle) in &cases {
        let d = diags(text);
        rows.push((
            format!("{what}: at {path} with '{needle}': {d:?}"),
            has(&d, path, needle),
        ));
    }
    assert_eq!(rows.len(), 11);
    assert!(report("R3", &rows));
}

#[test]
fn g1_sector_geometry_to_1e_12() {
    let dir = folder("g1");
    let f = sector_file(&dir);
    let g = generator(&sector_mesh(40.0));
    let m = build_mesh(&parse(&file_case(&f, &seam(40.0)))).unwrap();
    let (r, bits) = geometry(&m, &g, 1.0);
    let rows: Vec<(String, bool)> = ["face centres", "area vectors", "cell centres", "volumes"]
        .iter()
        .zip(r)
        .map(|(n, x)| (format!("{n}: relative {x:.3e} (limit 1e-12)"), x <= 1e-12))
        .collect();
    println!("G1: values whose bits differ: {bits}");
    assert!(report("G1", &rows));
}

/// S1, S2: the steady run of `tail` on the generator section `gen` and on the file case `file`, 60 iterations each.
fn steady_rows(gen: &str, file: &str) -> Vec<(String, bool)> {
    let mut a = Simulation::new(&parse(gen)).unwrap_or_else(|d| panic!("{d:?}"));
    let mut b = Simulation::new(&parse(file)).unwrap_or_else(|d| panic!("{d:?}"));
    let (na, nb) = (a.run(60), b.run(60));
    let (fa, fb) = (fields(&a), fields(&b));
    let mut rows = vec![(format!("iterations {na} and {nb}"), na == nb)];
    for (k, n) in NAMES.iter().enumerate() {
        let r = rel(&fb[k], &fa[k]);
        rows.push((format!("{n}: relative {r:.3e} (limit 1e-12)"), r <= 1e-12));
    }
    println!(
        "hashes: generator {:016x}, file paired by the key {:016x}",
        fnv1a(&fa),
        fnv1a(&fb)
    );
    rows
}

#[test]
fn s1_steady_laminar_run_on_the_paired_sector_file() {
    let dir = folder("s1");
    let f = sector_file(&dir);
    let rows = steady_rows(
        &format!("{}{SW}", sector_mesh(40.0)),
        &file_case(&f, &format!("{}{SW}", seam(40.0))),
    );
    assert!(report("S1", &rows));
}

#[test]
fn s2_steady_laminar_run_on_the_paired_channel_file() {
    let dir = folder("s2");
    let f = channel_file(&dir);
    let rows = steady_rows(
        &format!("{}{CH}", channel_mesh()),
        &file_case(&f, &format!("{}{CH}", shift(1.0))),
    );
    assert!(report("S2", &rows));
}

/// SWt on `text` with `rotational_periodic_implicit = on`, 5 steps.
fn transient(text: &str, on: bool) -> Vec<Vec<f64>> {
    let mut sim = Simulation::new(&parse(text)).unwrap_or_else(|d| panic!("{d:?}"));
    sim.pimple_solver_mut()
        .expect("a piso case")
        .settings
        .coupled
        .rotational_implicit = on;
    for _ in 0..5 {
        sim.step();
    }
    fields(&sim)
}

#[test]
fn f1_implicit_rotational_mode_on_key_pairs() {
    let dir = folder("f1");
    let f = sector_file(&dir);
    let gen = format!("{}{SWT}", sector_mesh(40.0));
    let key = file_case(&f, &format!("{}{SWT}", seam(40.0)));
    let (a, b, off) = (transient(&gen, true), transient(&key, true), transient(&key, false));
    let mut rows = Vec::new();
    for (k, n) in NAMES.iter().enumerate() {
        let r = rel(&b[k], &a[k]);
        rows.push((
            format!("{n}: implicit on, key against generator, relative {r:.3e} (limit 1e-12)"),
            r <= 1e-12,
        ));
    }
    let ctrl = NAMES
        .iter()
        .enumerate()
        .map(|(k, _)| rel(&off[k], &b[k]))
        .fold(0.0f64, f64::max);
    let differ = b
        .iter()
        .flatten()
        .zip(off.iter().flatten())
        .any(|(x, y)| x.to_bits() != y.to_bits());
    rows.push((
        format!("control: the key mesh with the setting off differs from on (largest relative {ctrl:.3e})"),
        differ,
    ));
    println!(
        "hashes: generator on {:016x}, key on {:016x}, key off {:016x}",
        fnv1a(&a),
        fnv1a(&b),
        fnv1a(&off)
    );
    assert!(report("F1", &rows));
}

#[test]
fn k1_the_json_schema_lists_the_optional_table() {
    let js = rcfd_api::schema::case_schema().to_json_schema();
    let m = &js["properties"]["mesh"];
    let t = &m["properties"]["periodic_pairs"];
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
        ("a", "string"),
        ("b", "string"),
        ("type", "string"),
        ("origin", "array"),
        ("axis", "array"),
        ("angle", "number"),
        ("offset", "array"),
        ("tolerance", "number"),
    ];
    let props = item["properties"].as_object().cloned().unwrap_or_default();
    let keys: Vec<&String> = props.keys().collect();
    let types_ok = props.len() == want.len()
        && want
            .iter()
            .all(|(k, ty)| props.get(*k).is_some_and(|p| p["type"] == json!(ty)));
    rows.push((format!("entry keys {keys:?}"), types_ok));
    rows.push((
        format!(
            "type enum {}",
            props.get("type").map_or(Value::Null, |p| p["enum"].clone())
        ),
        props
            .get("type")
            .is_some_and(|p| p["enum"] == json!(["rotational", "translational"])),
    ));
    let required: Vec<Value> = m["required"].as_array().cloned().unwrap_or_default();
    let expect: Vec<Value> = m["properties"]
        .as_object()
        .unwrap()
        .iter()
        .filter(|(_, v)| v["x-rcfd-optional"] != json!(true))
        .map(|(k, _)| json!(k))
        .collect();
    let mut sorted_req = required.clone();
    let mut sorted_exp = expect.clone();
    let key = |v: &Value| v.as_str().unwrap_or_default().to_string();
    sorted_req.sort_by_key(key);
    sorted_exp.sort_by_key(key);
    rows.push((
        format!(
            "mesh.required ({} names) does not name periodic_pairs and is the other non-optional fields",
            required.len()
        ),
        !required.contains(&json!("periodic_pairs")) && sorted_req == sorted_exp,
    ));
    let d = Case::new();
    rows.push((
        "Case::new() data holds no periodic_pairs".into(),
        d.tree().to_json()["mesh"].get("periodic_pairs").is_none(),
    ));
    let s = parse(&sector_mesh(40.0));
    rows.push((
        "the generator case of S holds no periodic_pairs".into(),
        s.tree().to_json()["mesh"].get("periodic_pairs").is_none() && !s.to_toml().contains("periodic_pairs"),
    ));
    assert!(report("K1", &rows));
}

#[test]
fn nc1_the_comparison_sees_a_different_mesh() {
    let dir = folder("nc1");
    let f = sector_file(&dir);
    let m = build_mesh(&parse(&file_case(&f, &seam(40.0)))).unwrap();
    let other = generator(&sector_mesh(41.0));
    let d = mesh_differences(&m, &other);
    let (r, _) = geometry(&m, &other, 1.0);
    let worst = r.iter().copied().fold(0.0f64, f64::max);
    let rows = vec![
        (
            format!("mesh_differences against sector_angle 41: {} differences", d.len()),
            !d.is_empty(),
        ),
        (
            format!("G1's metric against it: largest {worst:.3e} (above 1e-12)"),
            worst > 1e-12,
        ),
    ];
    assert!(report("NC1", &rows));
}

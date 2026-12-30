//! F-1077, ADR 1319: the diagnostics MO of `validate_case` for `[motions]` and `[connectors]`. C1 every condition of ADR
//! 0941's catalogue that an older check refuses gives that check's code at its key, once and without an MO code (C1b: the
//! feature registry alone repeats three of them; C1c: a zone that a frame names too); C2 a wrong end of a connector has the
//! nearest names; N1 a seed for each new code, which runs; N2 the clean neighbours give none. Each test prints its rows with
//! `met` or `MISSED` before its one assertion. The case texts are templates, so `rules_w19c` does not read them.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_api::validate_case::{validate, Input, Report};
use rcfd_io::native_mesh::{write_file, NativeMesh};
use rcfd_mesh::gen::{annulus_3d, box_mesh, Grading};
use rcfd_mesh::Mesh;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// A closed box of 1.0 x 0.5 x 0.25 from the file `@FILE@`, whose cell zone `rotor` is `x > 0.5`.
const ROOM: &str = r#"[mesh]
source = "file"
file = "@FILE@"

[physics]
nu = 0.1

[boundaries.xmin]
velocity = "fixed"

[boundaries.xmax]
velocity = "fixed"

[boundaries.ymin]
velocity = "fixed"

[boundaries.ymax]
velocity = "fixed"

[boundaries.zmin]
velocity = "fixed"

[boundaries.zmax]
velocity = "fixed"

[solver]
algorithm = "pimple"
convection = "central"
dt = 0.005
end_time = 10.0
"#;

/// The turning annulus of ADR 1241, coarser, its mesh and its sliding table left open.
const TURNING: &str = r#"[mesh]
@MESH@

[mesh.sliding]
@SLIDING@

[physics]
nu = 1.0

[boundaries.inner]
velocity = "@INNER@"

[boundaries.outer]
velocity = "fixed"

[boundaries.zmin]
velocity = "symmetry"

[boundaries.zmax]
velocity = "symmetry"

[solver]
algorithm = "piso"
convection = "central"
non_orthogonal_correctors = 6
dt = 0.005
end_time = 10.0
"#;

/// A channel whose side `xmin` is moved by the motion `piston`.
const CHANNEL: &str = r#"[mesh]
generator = "box_2d"
nx = 20
ny = 2
lx = 1.0
ly = 0.2

[physics]
nu = 0.01

[boundaries.xmin]
velocity = "fixed"

[boundaries.xmax]
velocity = "zero_gradient"
pressure = "fixed"

[boundaries.ymin]
velocity = "symmetry"

[boundaries.ymax]
velocity = "symmetry"

[solver]
algorithm = "piso"
convection = "central"
dt = 0.005
end_time = 10.0

[dynamic_mesh]
enabled = true
moving_patches = ["xmin"]
fixed_patches = ["xmax"]
deformation = "smoothing"
region_motion = "piston"
"#;

const BLOCKS: &str = "ny = 4\nnz = 1\nny_right = 4\nnz_right = 1\nr_in = 1.0\nr_interface = 1.5\nr_out = 2.0\nlz = 0.1";

fn room(file: &str, tables: &str) -> String {
    format!("{}{tables}", ROOM.replace("@FILE@", file))
}

fn turning_on(mesh: &str, sliding: &str, inner: &str, tables: &str) -> String {
    let t = TURNING.replace("@MESH@", mesh).replace("@SLIDING@", sliding);
    format!("{}{tables}", t.replace("@INNER@", inner))
}

fn annulus() -> String {
    format!("generator = \"annulus_3d_cylindrical_interface\"\nnx = 48\nnx_right = 40\n{BLOCKS}")
}

fn sector() -> String {
    format!(
        "generator = \"annulus_3d_sector_cylindrical_interface\"\nnx = 8\nnx_right = 7\nsector_angle = 60.0\n{BLOCKS}"
    )
}

/// The annulus turned by the motion `rotor`.
fn turning(inner: &str, tables: &str) -> String {
    turning_on(&annulus(), "motion = \"rotor\"", inner, tables)
}

/// The annulus of two blocks in a mesh file, joined by the pair `stage` about `axis`.
fn stage(pair_axis: &str, tables: &str) -> String {
    let mesh = "source = \"file\"\nfile = \"pair.rcfdmesh\"";
    let pair = format!("\n[mesh.interfaces.stage]\nrotor_zone = \"rotor\"\nrotor_patch = \"rotor_side\"\nstator_patch = \"stator_side\"\naxis = {pair_axis}\n");
    turning_on(
        mesh,
        "interface = \"stage\"\nmotion = \"rotor\"",
        "fixed",
        &format!("{pair}{tables}"),
    )
}

fn channel(tables: &str) -> String {
    format!("{CHANNEL}{tables}")
}

/// `[motions.<name>]`, a solved rotation about z of inertia 1, with `more` lines.
fn motor(name: &str, more: &str) -> String {
    format!("\n[motions.{name}]\nkind = \"solved\"\naxis = [0.0, 0.0, 1.0]\ninertia = 1.0\n{more}\n")
}

fn rotor(more: &str) -> String {
    motor("rotor", &format!("region = \"rotor\"\n{more}"))
}

const PISTON: &str =
    "\n[motions.piston]\nkind = \"solved\"\ndofs = [\"translation\"]\naxis = [1.0, 0.0, 0.0]\ninertia = 1.0\n";

fn spin(name: &str) -> String {
    format!("initial = {{ {name} = 1.0 }}")
}

/// `[connectors.<name>]` of `kind` on the rotation of `a`, with `more` lines.
fn on(name: &str, kind: &str, a: &str, more: &str) -> String {
    format!("\n[connectors.{name}]\ntype = \"{kind}\"\na = \"{a}.rotation\"\n{more}\n")
}

fn between(name: &str, kind: &str, a: &str, b: &str, more: &str) -> String {
    on(name, kind, a, &format!("b = \"{b}.rotation\"\n{more}"))
}

fn torque() -> String {
    on("drive", "constant", "motor", "value = 1.0")
}

fn frame(kind: &str, zone: &str, motion: &str) -> String {
    format!("\n[sources.frame]\ntype = \"{kind}\"\nmotion = \"{motion}\"\n{zone}\n")
}

const IN_ROTOR: &str = "zone = \"cell_zone\"\ncell_zone = \"rotor\"";
/// All cells of `whole.rcfdmesh`: a frame that ends inside the mesh is refused (ADR 1612).
const IN_WHOLE: &str = "zone = \"cell_zone\"\ncell_zone = \"whole\"";

fn turns(more: &str) -> String {
    format!("\n[motions.spin]\nkind = \"prescribed\"\naxis = [0.0, 0.0, 1.0]\nangular_velocity = 1.0\n{more}\n")
}

/// `text` with `old` replaced by `new` (`old` must be there).
fn with(text: &str, old: &str, new: &str) -> String {
    assert!(text.contains(old), "the text has no {old:?}");
    text.replacen(old, new, 1)
}

// ---- the meshes ----

fn write_mesh(path: &Path, mesh: Mesh) {
    let native = NativeMesh {
        mesh: Some(mesh),
        ..Default::default()
    };
    write_file(path, &native).unwrap();
}

/// The box of `ROOM`, with the further zones `zones`.
fn box_with(zones: &[(&str, Vec<usize>)]) -> Mesh {
    let mut m = box_mesh([8, 4, 2], [1.0, 0.5, 0.25], [Grading::Uniform; 3]).unwrap();
    let ids = (0..m.n_cells()).filter(|&c| m.cell_centres()[c][0] > 0.5).collect();
    m.add_cell_zone("rotor", ids).unwrap();
    for (n, ids) in zones {
        m.add_cell_zone(n, ids.clone()).unwrap();
    }
    m
}

/// Two blocks of an annulus one after the other, not joined, as `motions_connectors_f1069.rs` makes them.
fn two_blocks() -> Mesh {
    let a = annulus_3d(48, 4, 1, 1.0, 1.5, 0.1, 0.0, Grading::Uniform).unwrap();
    let b = annulus_3d(40, 4, 1, 1.5, 2.0, 0.1, 0.0, Grading::Uniform).unwrap();
    let (np, nc) = (a.n_points(), a.n_cells());
    let points = [a.points(), b.points()].concat();
    let blocks = [(&a, 0, 0), (&b, np, nc)];
    let (mut faces, mut owner, mut neighbour) = (Vec::<Vec<usize>>::new(), Vec::new(), Vec::new());
    for (m, dp, dc) in blocks {
        for f in 0..m.n_internal_faces() {
            faces.push(m.face_points(f).iter().map(|q| q + dp).collect());
            owner.push(m.owner()[f] + dc);
            neighbour.push(m.neighbour()[f] + dc);
        }
    }
    let mut patches = Vec::new();
    for (name, parts) in [
        ("inner", vec![(0, "inner")]),
        ("rotor_side", vec![(0, "outer")]),
        ("stator_side", vec![(1, "inner")]),
        ("outer", vec![(1, "outer")]),
        ("zmin", vec![(0, "zmin"), (1, "zmin")]),
        ("zmax", vec![(0, "zmax"), (1, "zmax")]),
    ] {
        let first = owner.len();
        for (block, patch) in &parts {
            let (m, dp, dc) = blocks[*block];
            for f in m.patch(patch).unwrap().faces() {
                faces.push(m.face_points(f).iter().map(|q| q + dp).collect());
                owner.push(m.owner()[f] + dc);
            }
        }
        let kind = a.patch(parts[0].1).unwrap().kind.clone();
        patches.push((name.to_string(), kind, owner.len() - first));
    }
    let mut m = Mesh::from_face_lists(points, faces, owner, neighbour, patches).unwrap();
    m.add_cell_zone("rotor", (0..nc).collect()).unwrap();
    m
}

/// A folder of this test's own with the meshes of the cases.
fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("rcfd-f1077-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    write_mesh(&dir.join("box.rcfdmesh"), box_with(&[]));
    write_mesh(&dir.join("void.rcfdmesh"), box_with(&[("void", Vec::new())]));
    write_mesh(&dir.join("whole.rcfdmesh"), box_with(&[("whole", (0..64).collect())]));
    write_mesh(&dir.join("pair.rcfdmesh"), two_blocks());
    dir
}

// ---- the replies ----

fn report(dir: &Path, text: &str) -> Report {
    validate(&Input {
        text,
        is_json: false,
        solid: false,
        base_dir: dir,
        root: dir,
        confine: &|_, _| Ok(()),
    })
}

/// (code, path) of the diagnostics for which `keep` holds.
fn some(r: &Report, keep: impl Fn(&Value) -> bool) -> Vec<(String, String)> {
    let s = |d: &Value, k: &str| d[k].as_str().unwrap_or_default().to_string();
    let kept = r.diagnostics.iter().filter(|d| keep(d));
    kept.map(|d| (s(d, "code"), s(d, "path"))).collect()
}

fn is_mo(d: &Value) -> bool {
    d["code"].as_str().is_some_and(|c| c.starts_with("MO"))
}

fn is_error(d: &Value) -> bool {
    d["severity"] == "error"
}

fn pair(code: &str, path: &str) -> (String, String) {
    (code.into(), path.into())
}

/// The case builds and runs 2 steps.
fn runs(dir: &Path, text: &str) -> Result<(), String> {
    let c = Case::parse_toml_in(text, dir).map_err(|d| format!("{d:?}"))?;
    let mut s = Simulation::new(&c).map_err(|d| format!("{d:?}"))?;
    let n = s.run(2);
    match s.failure() {
        Some(f) => Err(f.to_string()),
        None if n == 0 => Err("no step".into()),
        None => Ok(()),
    }
}

struct Rows(&'static str, usize, usize);

impl Rows {
    fn row(&mut self, what: &str, met: bool, shown: String) {
        println!("{} {what}: {}: {shown}", self.0, if met { "met" } else { "MISSED" });
        self.1 += usize::from(met);
        self.2 += 1;
    }
    fn end(self, dir: &Path) {
        let _ = std::fs::remove_dir_all(dir);
        println!("{}: {} of {}", self.0, self.1, self.2);
        assert_eq!(self.1, self.2, "{}", self.0);
    }
}

// ---- C: the conditions older checks refuse ----

/// The wrong ends of connectors: the case, its path.
fn wrong_ends() -> Vec<(&'static str, String, &'static str)> {
    let two = || {
        format!(
            "{}{}",
            motor("motor", &spin("angular_velocity")),
            motor("generator", "")
        )
    };
    let boxed = |t: String| room("box.rcfdmesh", &t);
    let shaft = |b: &str| {
        format!("\n[connectors.shaft]\ntype = \"spring\"\na = \"motor.rotation\"\nb = \"{b}\"\nstiffness = 1.0\n")
    };
    vec![
        (
            "MO002 no such motion",
            boxed(two() + &on("drive", "constant", "motr", "value = 1.0")),
            "connectors.drive.a",
        ),
        (
            "MO002 no such DOF",
            boxed(two() + &shaft("generator.rotaton")),
            "connectors.shaft.b",
        ),
        (
            "MO002 a prescribed motion",
            boxed(
                two()
                    + &with(&turns(""), "motions.spin", "motions.motor_b")
                    + &on("drive", "constant", "motor_b", "value = 1.0"),
            ),
            "connectors.drive.a",
        ),
        (
            "MO002 measured",
            boxed(
                two()
                    + &on(
                        "drive",
                        "controller",
                        "motor",
                        "measured = \"moter.rotation.speed\"\nkp = 1.0",
                    ),
            ),
            "connectors.drive.measured",
        ),
    ]
}

fn covered() -> Vec<(&'static str, String, &'static str, &'static str)> {
    let boxed = |t: String| room("box.rcfdmesh", &t);
    let free = |t: &str| boxed(motor("motor", &spin("angular_velocity")) + t);
    let massless = |t: &str| boxed(with(&motor("motor", ""), "inertia = 1.0", "inertia = 0.0") + t);
    let fixed = |name: &str| format!("\n[motions.{name}]\nkind = \"fixed\"\n");
    let table = |points: &str| free(&on("drive", "table", "motor", &format!("points = {points}")));
    let simple = |t: &str| with(&boxed(t.into()), "\"pimple\"", "\"simple\"");
    let steady = |t: &str| with(t, "\"piso\"", "\"simple\"");
    let run = spin("angular_velocity");
    let mut out: Vec<(&str, String, &str, &str)> = vec![
        ("MO001 no connector", massless(""), "VC101", "motions.motor"),
        (
            "MO001 no spring to ground",
            massless(&on("drag", "damper", "motor", "damping = 1.0")),
            "VC101",
            "motions.motor",
        ),
        (
            "MO003 two motions on a region",
            boxed(
                motor("a", "region = \"rotor\"\norigin = [0.75, 0.25, 0.0]")
                    + &motor("b", "region = \"rotor\"\norigin = [0.75, 0.25, 0.0]"),
            ),
            "VC101",
            "motions.b.region",
        ),
        (
            "MO003 prescribed and solved",
            boxed(motor("motor", "angular_velocity = 1.0")),
            "VC101",
            "motions.motor.angular_velocity",
        ),
        (
            "MO003 a fixed motion slides",
            turning("fixed", &fixed("rotor")),
            "VC101",
            "mesh.sliding.motion",
        ),
        (
            "MO003 a fixed motion moves a mesh",
            channel(&fixed("piston")),
            "VC101",
            "dynamic_mesh.region_motion",
        ),
        (
            "MO003 a fixed motion turns a frame",
            boxed(fixed("spin") + &frame("rotating_frame", IN_ROTOR, "spin")),
            "VC101",
            "sources.frame.motion",
        ),
        (
            "MO003 a dynamic mesh beside the sliding pair",
            turning("fixed", &rotor(&run))
                + "\n[dynamic_mesh]\nenabled = true\nmoving_patches = [\"inner\"]\ndeformation = \"smoothing\"\n",
            "VC101",
            "dynamic_mesh.enabled",
        ),
        (
            "MO004 not the pair's zone",
            turning("fixed", &with(&rotor(&run), "region = \"rotor\"", "region = \"rotr\"")),
            "VC101",
            "motions.rotor.region",
        ),
        (
            "MO004 an empty zone",
            room("void.rcfdmesh", &motor("motor", &format!("region = \"void\"\n{run}"))),
            "MG002",
            "mesh",
        ),
        (
            "MO005 a zero axis",
            boxed(with(&motor("motor", &run), "[0.0, 0.0, 1.0]", "[0.0, 0.0, 0.0]")),
            "VC101",
            "motions.motor.axis",
        ),
        (
            "MO005 not the pair's axis",
            turning("fixed", &with(&rotor(&run), "[0.0, 0.0, 1.0]", "[1.0, 0.0, 0.0]")),
            "VC101",
            "motions.rotor.axis",
        ),
        (
            "MO005 the pair is no surface of revolution",
            stage(
                "[1.0, 0.0, 0.0]",
                &with(&rotor(&run), "[0.0, 0.0, 1.0]", "[1.0, 0.0, 0.0]"),
            ),
            "VC110",
            "mesh.interfaces.stage",
        ),
        (
            "MO006 an mrf zone",
            simple(&(turns("") + &frame("mrf", IN_ROTOR, "spin"))),
            "VC101",
            "sources.frame.motion",
        ),
        (
            "MO006 a frame on a steady algorithm",
            simple(&(turns("") + &frame("rotating_frame", IN_ROTOR, "spin"))),
            "VC101",
            "sources.frame.motion",
        ),
        (
            "MO006 sliding on a steady algorithm",
            steady(&turning("fixed", &rotor(&run))),
            "VC101",
            "solver.algorithm",
        ),
        (
            "MO006 a dynamic mesh on a steady algorithm",
            steady(&channel(PISTON)),
            "VC101",
            "dynamic_mesh.enabled",
        ),
        (
            "MO006 a translation on the sliding pair",
            turning("fixed", &rotor("dofs = [\"translation\"]")),
            "VC101",
            "motions.rotor.dofs",
        ),
        ("MO007 one point", table("[[0.0, 1.0]]"), "VC101", "connectors.drive"),
        (
            "MO007 not monotone",
            table("[[0.0, 1.0], [2.0, 0.5], [1.0, 0.0]]"),
            "VC101",
            "connectors.drive",
        ),
        (
            "MO007 the start is outside",
            table("[[2.0, 1.0], [3.0, 0.0]]"),
            "VC101",
            "connectors.drive",
        ),
        (
            "MO103 two inertias",
            boxed(motor(
                "motor",
                &format!("{run}\ninertia_from = {{ solid_case = \"a.toml\", set = \"b\" }}"),
            )),
            "VC101",
            "motions.motor.inertia_from",
        ),
    ];
    out.extend(wrong_ends().into_iter().map(|(what, t, path)| (what, t, "VC101", path)));
    out
}

/// The rows whose refusal the feature registry (F-1116) repeats: ADR 1319, Amendment 2.
const REPEATED: [&str; 3] = [
    "MO003 a dynamic mesh beside the sliding pair",
    "MO006 sliding on a steady algorithm",
    "MO006 a dynamic mesh on a steady algorithm",
];

/// The rows of C1 (`repeated`: those of [`REPEATED`]) against `met`, on the errors and the error wanted.
fn c1(name: &'static str, repeated: bool, met: impl Fn(&[(String, String)], (String, String)) -> bool) {
    let dir = folder(name);
    let mut rows = Rows(name, 0, 0);
    for (what, text, code, path) in covered() {
        if REPEATED.contains(&what) != repeated {
            continue;
        }
        let r = report(&dir, &text);
        let (errors, mo) = (some(&r, is_error), some(&r, is_mo));
        let ok = met(&errors, pair(code, path)) && mo.is_empty();
        rows.row(what, ok, format!("{errors:?} {mo:?}"));
    }
    assert_eq!(rows.2, if repeated { 3 } else { 23 }, "{name}: the rows");
    rows.end(&dir);
}

#[test]
fn c1_a_refused_condition_is_reported_once_by_its_own_check() {
    c1("C1", false, |errors, want| errors == [want]);
}

#[test]
#[ignore = "ADR 1319 Amendment 2, a record: two errors, the second VC240 or VC250 of the feature registry (F-1116)"]
fn c1_known_miss_the_feature_registry_repeats_three_refusals() {
    c1("C1-miss", true, |errors, want| errors == [want]);
}

#[test]
fn c1b_only_the_feature_registry_repeats_a_refusal() {
    c1("C1b", true, |errors, want| {
        errors.len() == 2 && errors[0] == want && matches!(errors[1].0.as_str(), "VC240" | "VC250")
    });
}

#[test]
fn c1c_a_zone_that_a_frame_and_its_motion_name_is_reported_at_the_frame() {
    let dir = folder("c1c");
    let zone = with(IN_ROTOR, "\"rotor\"", "\"rotr\"");
    let tables = turns("region = \"rotr\"") + &frame("rotating_frame", &zone, "spin");
    let r = report(&dir, &room("box.rcfdmesh", &tables));
    let (errors, mo) = (some(&r, is_error), some(&r, is_mo));
    let met = !errors.is_empty() && errors.iter().all(|e| e.1 == "sources.frame.cell_zone") && mo.is_empty();
    let mut rows = Rows("C1c", 0, 0);
    rows.row("a zone that is not there", met, format!("{errors:?} {mo:?}"));
    rows.end(&dir);
}

#[test]
fn c2_a_wrong_end_has_the_nearest_names() {
    let dir = folder("c2");
    let mut rows = Rows("C2", 0, 0);
    let first = [
        "motor.rotation",
        "generator.rotation",
        "motor.rotation",
        "motor.rotation",
    ];
    for ((what, text, path), first) in wrong_ends().into_iter().zip(first) {
        let r = report(&dir, &text);
        let d = r
            .diagnostics
            .iter()
            .find(|d| d["path"] == path)
            .cloned()
            .unwrap_or_default();
        let met = d["nearest"][0] == first
            && d["valid"] == json!(["generator.rotation", "motor.rotation"])
            && d["valid_total"] == 2;
        rows.row(what, met, format!("nearest {} valid {}", d["nearest"], d["valid"]));
    }
    rows.end(&dir);
}

// ---- N: the new codes ----

/// What an MO diagnostic must hold: code, severity, path, region.
type Want = (&'static str, &'static str, &'static str, Option<&'static str>);

fn seeds() -> Vec<(&'static str, String, Vec<Want>)> {
    let boxed = |t: String| room("box.rcfdmesh", &t);
    let run = spin("angular_velocity");
    let ring = |c: &str| boxed(motor("a", &run) + &motor("b", "") + &motor("c", "") + c);
    let spring = |n: &str, a: &str, b: &str| between(n, "spring", a, b, "stiffness = 1.0");
    let missing: Vec<Want> = vec![("MO004", "warning", "motions.motor.region", Some("rotr"))];
    let motor_at: Vec<Want> = vec![("MO104", "warning", "motions.motor", None)];
    vec![
        (
            "MO004 missing",
            boxed(motor("motor", &format!("region = \"rotr\"\n{run}"))),
            missing,
        ),
        (
            "MO004 excluded",
            with(
                &boxed(motor("motor", &format!("region = \"rotor\"\n{run}"))),
                "[physics]",
                "[mesh.exclude]\nzones = [\"rotor\"]\n\n[physics]",
            )
            .replace(
                "[boundaries.xmax]\nvelocity = \"fixed\"\n",
                "[boundaries.rotor]\nvelocity = \"fixed\"\n",
            ),
            vec![("MO004", "warning", "motions.motor.region", Some("rotor"))],
        ),
        (
            "MO005 no technique",
            boxed(motor("motor", &format!("region = \"rotor\"\n{run}"))),
            vec![("MO005", "warning", "motions.motor.axis", Some("rotor"))],
        ),
        (
            "MO005 a frame",
            room(
                "whole.rcfdmesh",
                &(turns("origin = [2.0, 0.0, 0.0]") + &frame("rotating_frame", IN_WHOLE, "spin")),
            ),
            vec![("MO005", "warning", "motions.spin.axis", Some("whole"))],
        ),
        (
            "MO101 a sliding pair",
            turning("symmetry", &rotor(&run)),
            vec![("MO101", "warning", "motions.rotor.force_patches", Some("rotor"))],
        ),
        (
            "MO101 a dynamic mesh",
            channel(&format!("{PISTON}force_patches = [\"xmax\"]\n{}\n", spin("velocity"))),
            vec![("MO101", "warning", "motions.piston.force_patches", None)],
        ),
        (
            "MO102 alone",
            boxed(motor("motor", "")),
            vec![("MO102", "warning", "motions.motor", None)],
        ),
        (
            "MO102 a pair",
            boxed(
                motor("a", "")
                    + &motor("b", "")
                    + &spring("shaft", "a", "b")
                    + &on("drag", "damper", "b", "damping = 1.0"),
            ),
            vec![
                ("MO102", "warning", "motions.a", None),
                ("MO102", "warning", "motions.b", None),
            ],
        ),
        (
            "MO104 a constant",
            boxed(motor("motor", "") + &torque()),
            motor_at.clone(),
        ),
        (
            "MO104 a table against time",
            boxed(
                motor("motor", "")
                    + &on(
                        "drive",
                        "table",
                        "motor",
                        "against = \"time\"\npoints = [[0.0, 1.0], [1.0, 1.0]]",
                    ),
            ),
            motor_at.clone(),
        ),
        (
            "MO104 an expression of the time",
            boxed(
                motor("motor", "")
                    + &on(
                        "drive",
                        "controller",
                        "motor",
                        "law = \"expression\"\nexpression = \"1.0 + t\"",
                    ),
            ),
            motor_at.clone(),
        ),
        (
            "MO104 a damper to a free inertia",
            boxed(
                motor("motor", "")
                    + &motor("wheel", "")
                    + &torque()
                    + &between("shaft", "damper", "motor", "wheel", "damping = 1.0"),
            ),
            motor_at,
        ),
        (
            "MO201 three springs",
            ring(&(spring("ab", "a", "b") + &spring("bc", "b", "c") + &spring("ca", "c", "a"))),
            vec![("MO201", "info", "connectors.ab", None)],
        ),
        (
            "MO201 two parallel springs",
            ring(&(spring("one", "a", "b") + &spring("two", "b", "a") + &spring("bc", "b", "c"))),
            vec![("MO201", "info", "connectors.one", None)],
        ),
    ]
}

#[test]
fn n1_each_new_code_fires_on_its_seed_which_runs() {
    let dir = folder("n1");
    let mut rows = Rows("N1", 0, 0);
    for (what, text, want) in seeds() {
        let r = report(&dir, &text);
        let mo: Vec<&Value> = r.diagnostics.iter().filter(|d| is_mo(d)).collect();
        let said = |d: &Value, k: &str| d[k].as_str().is_some_and(|s| !s.is_empty());
        let same = mo.len() == want.len()
            && mo.iter().zip(&want).all(|(d, (code, severity, path, region))| {
                d["code"] == *code
                    && d["severity"] == *severity
                    && d["path"] == *path
                    && d["region"] == json!(region)
                    && said(d, "message")
                    && said(d, "suggestion")
            });
        let (errors, ran) = (some(&r, is_error), runs(&dir, &text));
        let shown = format!("{mo:?} errors {errors:?} run {ran:?}");
        rows.row(what, same && errors.is_empty() && ran.is_ok(), shown);
    }
    assert_eq!(rows.2, 14, "N1: the rows");
    rows.end(&dir);
}

fn clean() -> Vec<(&'static str, String)> {
    let boxed = |t: String| room("box.rcfdmesh", &t);
    let run = spin("angular_velocity");
    let driven = |t: &str| boxed(motor("motor", "") + &torque() + t);
    let spring = |n: &str, a: &str, b: &str| between(n, "spring", a, b, "stiffness = 1.0");
    let three = || motor("a", &run) + &motor("b", "") + &motor("c", "");
    let ring = || spring("ab", "a", "b") + &spring("bc", "b", "c") + &spring("ca", "c", "a");
    let at = |x: &str, more: &str| {
        boxed(motor(
            "motor",
            &format!("region = \"rotor\"\norigin = [{x}, 0.25, 0.0]\n{more}"),
        ))
    };
    let no_table = |mesh: &str, tables: &str| turning_on(mesh, "", "fixed", tables).replace("[mesh.sliding]\n", "");
    vec![
        ("the zone is there", at("0.75", &run)),
        ("the axis on the face of the box", at("0.499999999", &run)),
        ("a sector about its axis", no_table(&sector(), &rotor(&run))),
        (
            "a frame about its zone",
            room(
                "whole.rcfdmesh",
                &(turns("origin = [0.75, 0.25, 0.0]") + &frame("rotating_frame", IN_WHOLE, "spin")),
            ),
        ),
        (
            "a solved frame with walls",
            room(
                "whole.rcfdmesh",
                &(motor("spin", "origin = [0.75, 0.25, 0.0]") + &frame("rotating_frame", IN_WHOLE, "spin")),
            ),
        ),
        ("a rotor with a wall", turning("fixed", &rotor(""))),
        (
            "a rotor on a sector",
            turning_on(&sector(), "motion = \"rotor\"", "fixed", &rotor("")),
        ),
        ("a rotor of a named pair", stage("[0.0, 0.0, 1.0]", &rotor(""))),
        (
            "a prescribed rotor",
            turning(
                "fixed",
                &with(&turns("region = \"rotor\""), "motions.spin", "motions.rotor"),
            ),
        ),
        ("a piston with a wall", channel(PISTON)),
        ("an initial rate", boxed(motor("motor", &run))),
        (
            "a spring off its rest",
            boxed(motor("motor", "") + &on("back", "spring", "motor", "stiffness = 1.0\nrest = 0.1")),
        ),
        (
            "a neighbour that turns",
            boxed(motor("a", &run) + &motor("b", "") + &spring("shaft", "a", "b")),
        ),
        (
            "driven with a limit",
            driven(&on("stop", "limit", "motor", "against = \"speed\"\nmax = 5.0")),
        ),
        (
            "driven with a brake",
            driven(&on("brake", "brake", "motor", "torque = 0.5")),
        ),
        (
            "driven with a damper",
            driven(&on("drag", "damper", "motor", "damping = 1.0")),
        ),
        (
            "driven with a table against the speed",
            driven(&on("load", "table", "motor", "points = [[0.0, 0.0], [5.0, -2.0]]")),
        ),
        (
            "driven with a spring to ground",
            driven(&on("back", "spring", "motor", "stiffness = 1.0")),
        ),
        (
            "driven with a controller of the speed",
            driven(&on(
                "govern",
                "controller",
                "motor",
                "measured = \"motor.rotation.speed\"\nsetpoint = 1.0\nkp = 1.0",
            )),
        ),
        (
            "driven with an expression of the speed",
            driven(&on(
                "windage",
                "controller",
                "motor",
                "law = \"expression\"\nexpression = \"-0.1 * motor.rotation.speed\"",
            )),
        ),
        (
            "driven against the fluid",
            turning("fixed", &(rotor("") + &on("drive", "constant", "rotor", "value = 1.0"))),
        ),
        (
            "driven through a shaft against the fluid",
            turning(
                "fixed",
                &(rotor("") + &motor("motor", "") + &torque() + &spring("shaft", "motor", "rotor")),
            ),
        ),
        (
            "a damper on the loop",
            boxed(three() + &ring() + &between("drag", "damper", "b", "c", "damping = 1.0")),
        ),
        (
            "a chain without a loop",
            boxed(three() + &spring("ab", "a", "b") + &spring("bc", "b", "c")),
        ),
        ("no motions", room("box.rcfdmesh", "")),
    ]
}

#[test]
fn n2_the_clean_neighbours_give_no_mo_code() {
    let dir = folder("n2");
    let mut rows = Rows("N2", 0, 0);
    for (what, text) in clean() {
        let r = report(&dir, &text);
        let (errors, mo) = (some(&r, is_error), some(&r, is_mo));
        let shown = format!("MO {mo:?} errors {errors:?}");
        rows.row(what, mo.is_empty() && errors.is_empty(), shown);
    }
    rows.end(&dir);
}

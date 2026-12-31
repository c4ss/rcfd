//! F-1660 (ADR 1742): the gap of a contact by the place (`gap`, `interference` as an expression, `table`, `axis`) and a body that
//! touches nothing at the start (`contact_solver.open_start`). G1 to G5: a ring pressed on a shaft; X1: the refusals of the
//! gap; O1, O2, O4: blocks between walls against closed forms; O3: a pin with clearance, up and down on one mesh, against
//! meshes moved into touch; O5: with a preload; X2: the refusals of the open start. Every value is printed.

use rcfd_api::solid_case::{run_solid_case_any, CaseRun, SolidOutcome, SolidRun};
use rcfd_fem::builders::tet_box;
use rcfd_fem::tie::assemble_parts;
use rcfd_fem::SolidMesh;
use serde_json::Value;
use std::f64::consts::PI;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

const FACES: [&str; 6] = ["xmin", "xmax", "ymin", "ymax", "zmin", "zmax"];

fn at_most(name: &str, value: f64, limit: f64) {
    println!("{name}: {value:.3e} (limit {limit:e})");
    assert!(value <= limit, "{name}: {value:e} above {limit:e}");
}

/// The relative difference of `a` from `b`.
fn off(a: f64, b: f64) -> f64 {
    (a / b - 1.0).abs()
}

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1660").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn try_run(dir: &Path, text: &str) -> Result<Box<SolidRun>, Vec<(String, String)>> {
    let file = dir.join("case.toml");
    std::fs::write(&file, text).unwrap();
    match run_solid_case_any(&file, None) {
        Ok(CaseRun::Solid(r)) => Ok(r),
        Ok(_) => panic!("not a plain run"),
        Err(d) => Err(d.into_iter().map(|d| (d.path, d.message)).collect()),
    }
}

/// The run of a case, and its `.vtu`.
fn run(dir: &Path, text: &str) -> (Box<SolidRun>, String) {
    let r = try_run(dir, text).unwrap_or_else(|d| panic!("{d:?}\n{text}"));
    let vtu = std::fs::read_to_string(dir.join("result.vtu")).unwrap();
    (r, vtu)
}

/// The refusal of a case, at `key` and with every one of `words`.
fn refused(dir: &Path, name: &str, text: &str, key: &str, words: &[&str]) {
    let said = match try_run(dir, text) {
        Ok(_) => panic!("{name}: not refused"),
        Err(d) => d,
    };
    println!("{name}: {said:?}");
    let ok = said
        .iter()
        .any(|(k, m)| k == key && words.iter().all(|w| m.contains(w)));
    assert!(ok, "{name}: expected {key} with {words:?}, got {said:?}");
}

fn displacement(r: &SolidRun) -> &[f64] {
    match &r.outcome {
        SolidOutcome::Static { result, .. } => result.displacement_values(),
        _ => panic!("not static"),
    }
}

/// The largest difference of two displacements over the largest value of the second.
fn apart(a: &SolidRun, b: &SolidRun) -> f64 {
    let (a, b) = (displacement(a), displacement(b));
    let size = b.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    a.iter().zip(b).fold(0.0f64, |m, (x, y)| m.max((x - y).abs())) / size
}

fn number(v: &Value, path: &str) -> f64 {
    let v = path.split('.').fold(v, |v, k| match k.parse::<usize>() {
        Ok(i) => &v[i],
        Err(_) => &v[k],
    });
    v.as_f64().unwrap_or_else(|| panic!("no number {path}: {v}"))
}

/// A part of a cylinder between the radii `a` and `b` and the angles `from` and `from + turn`, `n` cells along the radius,
/// 32 around and `m` along the axis; `moved` moves each node. The faces are `xmin` (bore), `xmax`, `ymin`, `ymax`, `zmin`,
/// `zmax`.
fn sector(
    [a, b]: [f64; 2],
    [from, turn]: [f64; 2],
    width: f64,
    n: usize,
    m: usize,
    moved: impl Fn([f64; 3]) -> [f64; 3],
) -> SolidMesh {
    let flat = tet_box([a, 0.0, 0.0], [b - a, turn, width], [n, 32, m]).unwrap();
    let round = |p: &[f64; 3]| {
        let t = from + p[1];
        moved([p[0] * t.cos(), p[0] * t.sin(), p[2]])
    };
    let mut mesh = SolidMesh::new(flat.nodes().iter().map(round).collect()).unwrap();
    for block in flat.blocks() {
        mesh.add_block(block.kind(), block.connectivity().to_vec()).unwrap();
    }
    mesh.add_element_set("all", flat.element_set("all").unwrap().to_vec())
        .unwrap();
    for set in FACES {
        mesh.add_surface_set(set, flat.surface_set(set).unwrap().to_vec())
            .unwrap();
    }
    mesh
}

/// Writes the linear tetrahedra of `parts` side by side as Gmsh 2.2 text; the sets are `<part>_<set>`, the volumes `<part>`.
fn write_msh(path: &Path, parts: &[(&str, &SolidMesh)]) {
    let mesh = assemble_parts(parts).unwrap();
    let mut names = String::new();
    let mut elements: Vec<String> = Vec::new();
    let mut line = |kind: usize, tag: usize, nodes: &[usize]| {
        let ids: Vec<String> = nodes.iter().map(|n| (n + 1).to_string()).collect();
        elements.push(format!("{kind} 2 {tag} {tag} {}", ids.join(" ")));
    };
    let mut tag = 0;
    for (part, _) in parts {
        for face in FACES {
            tag += 1;
            writeln!(names, "2 {tag} \"{part}_{face}\"").unwrap();
            for &f in mesh.surface_set(&format!("{part}.{face}")).unwrap() {
                line(2, tag, &mesh.face_nodes(f));
            }
        }
    }
    for (part, _) in parts {
        tag += 1;
        writeln!(names, "3 {tag} \"{part}\"").unwrap();
        for &e in mesh.element_set(&format!("{part}.all")).unwrap() {
            line(4, tag, mesh.element_nodes(e));
        }
    }
    let mut s = format!("$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n{tag}\n{names}$EndPhysicalNames\n");
    writeln!(s, "$Nodes\n{}", mesh.nodes().len()).unwrap();
    for (n, p) in mesh.nodes().iter().enumerate() {
        writeln!(s, "{} {:?} {:?} {:?}", n + 1, p[0], p[1], p[2]).unwrap();
    }
    writeln!(s, "$EndNodes\n$Elements\n{}", elements.len()).unwrap();
    for (e, l) in elements.iter().enumerate() {
        writeln!(s, "{} {l}", e + 1).unwrap();
    }
    s += "$EndElements\n";
    std::fs::write(path, s).unwrap();
}

/// `[constraints.<n>]` of zero displacement, one per `(set, component)`, in the order given.
fn held(sets: &[(&str, usize)]) -> String {
    let mut s = String::new();
    for (i, (set, k)) in sets.iter().enumerate() {
        let k = ["x", "y", "z"][*k];
        writeln!(s, "[constraints.c{i}]\nset = \"{set}\"\ncomponents = [\"{k}\"]\n").unwrap();
    }
    s
}

fn material(set: &str, e: f64, nu: f64, expansion: f64) -> String {
    let name = set.replace('.', "_");
    format!(
        "[materials.{name}]\nelement_set = \"{set}\"\nyoungs_modulus = {e:?}\npoisson_ratio = {nu:?}\n\
         expansion = {expansion:?}\n\n"
    )
}

const OUTPUT: &str = "[output]\nvtu = \"result.vtu\"\nreport = \"result.json\"\n\n";
const FIT: f64 = 2.0e-5;
const WIDTH: f64 = 0.005;

/// The fit of ADR 1677 with `rows` in the table of its contact; `grow` moves the nodes of the outside of the shaft.
fn fit(dir: &Path, rows: &str, grow: impl Fn(f64) -> f64) -> String {
    let quarter = [0.0, PI / 2.0];
    let shaft = sector([0.02, 0.04], quarter, WIDTH, 4, 2, |x| {
        let r = x[0].hypot(x[1]);
        let k = if r > 0.0399 { 1.0 + grow(x[2]) / r } else { 1.0 };
        [k * x[0], k * x[1], x[2]]
    });
    let ring = sector([0.04, 0.07], quarter, WIDTH, 5, 1, |x| x);
    write_msh(&dir.join("fit.msh"), &[("ring", &ring), ("shaft", &shaft)]);
    let sets = [
        ("ring_ymin", 1),
        ("ring_ymax", 0),
        ("ring_zmin", 2),
        ("shaft_ymin", 1),
        ("shaft_ymax", 0),
        ("shaft_zmin", 2),
    ];
    format!(
        "[mesh]\nsource = \"file\"\nfile = \"fit.msh\"\nquadratic = true\n\n{OUTPUT}{}{}{}[contacts.fit]\n\
         surfaces = [\"shaft_xmax\", \"ring_xmin\"]\n{rows}\n",
        material("ring", 2.1e11, 0.3, 0.0),
        material("shaft", 2.1e11, 0.3, 0.0),
        held(&sets)
    )
}

/// The interference that grows by 30 % along the axis, by `z`.
const GROWING: &str = "interference = \"2.0e-5 [m] * (1 + 0.3 * z / 5 [mm])\"";

#[test]
fn g1_a_constant_expression_gives_the_bytes_of_the_number() {
    let dir = scratch("g1");
    let (plain, vtu) = run(&dir, &fit(&dir, "interference = 2.0e-5", |_| 0.0));
    let (by_place, vtu2) = run(&dir, &fit(&dir, "interference = \"2.0e-5 [m] * 1.0\"", |_| 0.0));
    assert!(vtu == vtu2, "G1: another .vtu");
    let mut report = by_place.report.clone();
    let given = report["contacts"]["fit"]
        .as_object_mut()
        .unwrap()
        .remove("given_interference");
    println!("G1 {given:?}");
    assert_eq!(given.unwrap(), serde_json::json!({"smallest": FIT, "largest": FIT}));
    assert_eq!(report.to_string(), plain.report.to_string(), "G1: another report");
}

#[test]
fn g2_g4_g5_an_interference_along_the_axis_against_moved_nodes() {
    let dir = scratch("g2");
    let (a, _) = run(&dir, &fit(&dir, GROWING, |_| 0.0));
    let (b, _) = run(&dir, &fit(&dir, "", |z| FIT * (1.0 + 0.3 * z / WIDTH)));
    let (a, b) = (&a.report, &b.report);
    println!("G2 {}\n{}", a["contacts"]["fit"], b["contacts"]["fit"]);
    for (key, limit) in [("normal_force", 5e-3), ("largest_pressure", 2e-2)] {
        let path = format!("contacts.fit.{key}");
        at_most(&format!("G2 {key}"), off(number(a, &path), number(b, &path)), limit);
    }
    let given = &a["contacts"]["fit"]["given_interference"];
    let (low, high) = (number(given, "smallest") / FIT, number(given, "largest") / FIT);
    println!("G4 {low} {high}");
    assert!(
        (1.0..=1.05).contains(&low) && (1.3 * 0.95..=1.3).contains(&high),
        "G4: {given}"
    );
    assert!(
        a.get("warnings").is_none(),
        "G5: a warning at a small share: {}",
        a["warnings"]
    );
}

#[test]
fn g3_g5_axis_table_and_warning() {
    let dir = scratch("g3");
    let (by_z, _) = run(&dir, &fit(&dir, GROWING, |_| 0.0));
    let axis = "axis = [0.0, 0.0, 2.0]\naxis_point = [0.0, 0.0, -0.005]\n";
    let rows = format!("interference = \"2.0e-5 [m] * (0.7 + 0.3 * s / 5 [mm])\"\n{axis}");
    let (by_s, _) = run(&dir, &fit(&dir, &rows, |_| 0.0));
    at_most("G3 s", apart(&by_s, &by_z), 1e-9);
    std::fs::write(
        dir.join("crown.csv"),
        "z [mm], interference [um]\n0, 20\n2, 22.4\n5, 26\n",
    )
    .unwrap();
    let (by_table, _) = run(&dir, &fit(&dir, "table = \"crown.csv\"", |_| 0.0));
    at_most("G3 table", apart(&by_table, &by_z), 1e-9);

    let rows = "interference = \"2.0e-5 [m] * (1 + 0.2 * (x^2 - y^2) / (x^2 + y^2))\"";
    let (by_xy, _) = run(&dir, &fit(&dir, rows, |_| 0.0));
    let rows = "interference = \"2.0e-5 [m] * (1 + 0.2 * cos(2 * theta))\"\naxis = [0.0, 0.0, 1.0]";
    let (by_theta, _) = run(&dir, &fit(&dir, rows, |_| 0.0));
    at_most("G3 theta", apart(&by_theta, &by_xy), 1e-9);

    // G5: the mean face of the shaft, by the area of its outside
    let mesh = by_z.setup.model.mesh();
    let faces = mesh.surface_set("shaft_xmax").unwrap();
    let area: f64 = faces.iter().map(|&f| mesh.face_area(f)).sum();
    let large = 0.2 * (area / faces.len() as f64).sqrt();
    let rows = format!("interference = \"{large:?} [m] * (1 + 0 * z / 1 [m])\"");
    let (r, _) = run(&dir, &fit(&dir, &rows, |_| 0.0));
    println!("G5 {}", r.report["warnings"]);
    let said = r.report["warnings"][0].as_str().unwrap();
    assert!(
        said.contains("contacts.fit.interference") && said.contains("20 %"),
        "G5: {said}"
    );
}

#[test]
fn x1_the_refusals_of_the_gap() {
    let dir = scratch("x1");
    std::fs::write(dir.join("short.csv"), "z [mm], gap [um]\n0, 20\n2, 22\n").unwrap();
    std::fs::write(dir.join("other.csv"), "w [mm], gap [um]\n0, 20\n2, 22\n").unwrap();
    let (gap, over, table) = ("contacts.fit.gap", "contacts.fit.interference", "contacts.fit.table");
    let rows: [(&str, &str, &str, &[&str]); 8] = [
        (
            "not finite",
            "interference = \"1e-6 [m] / (0 * z / 1 [m])\"",
            over,
            &["no finite value at the contact point ("],
        ),
        ("syntax", "gap = \"2e-5 [m] * (1 +\"", gap, &["^"]),
        ("no length", "gap = \"2.0 * z / 1 [m]\"", gap, &["a length is needed"]),
        ("no axis", "gap = \"0.001 * r\"", gap, &["axis"]),
        (
            "both",
            "gap = \"0.001 * z\"\ninterference = \"0.001 * z\"",
            gap,
            &["one of"],
        ),
        (
            "with a table",
            "gap = 1.0e-5\ntable = \"short.csv\"",
            table,
            &["not with it"],
        ),
        (
            "no coordinate",
            "table = \"other.csv\"",
            table,
            &["the columns are w, gap"],
        ),
        (
            "outside the table",
            "table = \"short.csv\"",
            table,
            &["no finite value at the contact point ("],
        ),
    ];
    for (name, more, key, words) in rows {
        refused(&dir, &format!("X1 {name}"), &fit(&dir, more, |_| 0.0), key, words);
    }
}

const SIDE: f64 = 0.1;
const STIFF: f64 = 2.0e11;
const GAP: f64 = 3.0e-5;
const PRESS: f64 = 1.0e7;

/// Boxes along x, `(name, from, length, cells)`, of nu = 0, that move along x alone; those of `walls` are held at the end
/// given.
fn boxes(parts: &[(&str, f64, f64, usize)], walls: &[(&str, usize)]) -> String {
    let mut s = OUTPUT.to_string();
    for (name, from, length, cells) in parts {
        writeln!(
            s,
            "[bodies.{name}]\norigin = [{from:?}, 0.0, 0.0]\nlengths = [{length:?}, {SIDE:?}, {SIDE:?}]\n\
             divisions = [{cells}, 3, 3]\n"
        )
        .unwrap();
    }
    let mut sets: Vec<(String, usize)> = walls.to_vec().iter().map(|(s, k)| (s.to_string(), *k)).collect();
    for (name, ..) in parts {
        sets.extend([(format!("{name}.ymin"), 1), (format!("{name}.zmin"), 2)]);
    }
    let sets: Vec<(&str, usize)> = sets.iter().map(|(s, k)| (s.as_str(), *k)).collect();
    s + &material("all", STIFF, 0.0, 0.0) + &held(&sets)
}

fn contact(name: &str, first: &str, second: &str) -> String {
    format!("[contacts.{name}]\nsurfaces = [\"{first}\", \"{second}\"]\n\n")
}

fn push(set: &str, traction: f64) -> String {
    format!("[loads.push]\nkind = \"traction\"\nset = \"{set}\"\ntraction = [{traction:?}, 0.0, 0.0]\n\n")
}

const OPEN: &str = "[contact_solver]\nopen_start = true\ntolerance = 1.0e-13\n";

/// The mean displacement along `k` of the nodes of a set.
fn mean_move(r: &SolidRun, set: &str, k: usize) -> f64 {
    let model = &r.setup.model;
    let (nodes, dofs, u) = (model.mesh().node_set(set).unwrap(), model.dof_map(), displacement(r));
    nodes.iter().map(|&n| u[dofs.equation(n, k).unwrap()]).sum::<f64>() / nodes.len() as f64
}

/// O4: what the springs carried, and that nothing of the load along `k` is missing in the constraints.
fn check_held(name: &str, r: &SolidRun, load: f64, k: usize) {
    let own = &r.report["open_start"][0];
    println!("O4 {name}: {own}");
    at_most(&format!("O4 {name}, share held"), number(own, "share_held"), 1e-6);
    assert_eq!(number(own, "share_held_in_result"), 0.0);
    let SolidOutcome::Static { result, .. } = &r.outcome else {
        panic!("not static")
    };
    let dofs = r.setup.model.dof_map();
    let n = r.setup.model.mesh().nodes().len();
    let reactions = result.reactions().expect("reactions");
    let sum: f64 = (0..n).filter_map(|v| dofs.equation(v, k)).map(|e| reactions[e]).sum();
    at_most(&format!("O4 {name}, reactions"), (sum + load).abs() / load.abs(), 1e-6);
}

/// The block of 0.4 m between a wall at each side, `GAP` from both.
fn between() -> String {
    let parts = [
        ("left", -0.2 - GAP, 0.2, 2),
        ("block", 0.0, 0.4, 4),
        ("right", 0.4 + GAP, 0.2, 2),
    ];
    boxes(&parts, &[("left.xmin", 0), ("right.xmax", 0)])
        + &contact("low", "block.xmin", "left.xmax")
        + &contact("high", "block.xmax", "right.xmin")
}

#[test]
fn o1_o4_a_block_between_two_walls_pushed_both_ways() {
    let dir = scratch("o1");
    let load = PRESS * SIDE * SIDE;
    // the block bears the load over its length, the wall over its own
    let want = GAP + PRESS / STIFF * (0.4 + 0.2);
    for (sign, end, hit, free) in [(1.0, "block.xmin", "high", "low"), (-1.0, "block.xmax", "low", "high")] {
        let (r, _) = run(&dir, &(between() + &push(end, sign * PRESS) + OPEN));
        let force = number(&r.report, &format!("contacts.{hit}.normal_force"));
        at_most(&format!("O1 {hit}, force"), off(force, load), 1e-6);
        assert_eq!(number(&r.report, &format!("contacts.{free}.normal_force")), 0.0);
        at_most(
            &format!("O1 {hit}, moved"),
            off(sign * mean_move(&r, end, 0), want),
            1e-6,
        );
        check_held(hit, &r, sign * load, 0);
    }
}

#[test]
fn o2_o4_two_loose_blocks_in_a_row() {
    let dir = scratch("o2");
    let parts = [
        ("one", 0.0, 0.2, 2),
        ("two", 0.2 + GAP, 0.2, 2),
        ("wall", 0.4 + 3.0 * GAP, 0.2, 2),
    ];
    let text = boxes(&parts, &[("wall.xmax", 0)])
        + &contact("first", "one.xmax", "two.xmin")
        + &contact("second", "two.xmax", "wall.xmin")
        + &push("one.xmin", PRESS)
        + OPEN;
    let (r, _) = run(&dir, &text);
    let load = PRESS * SIDE * SIDE;
    for name in ["first", "second"] {
        let force = number(&r.report, &format!("contacts.{name}.normal_force"));
        at_most(&format!("O2 {name}"), off(force, load), 1e-6);
    }
    check_held("row", &r, load, 0);
}

const CLEAR: f64 = 2.0e-5;

/// Half a pin with clearance in half a ring, the pin moved by `by` along y in the mesh, with a load of `traction` along y.
fn pin(dir: &Path, by: f64, traction: f64) -> String {
    let half = [-PI / 2.0, PI];
    let pin = sector([0.004, 0.01 - CLEAR], half, 0.002, 4, 1, |x| [x[0], x[1] + by, x[2]]);
    let ring = sector([0.01, 0.02], half, 0.002, 4, 1, |x| x);
    write_msh(&dir.join("pin.msh"), &[("pin", &pin), ("ring", &ring)]);
    let sets = [
        ("pin_ymin", 0),
        ("pin_ymax", 0),
        ("pin_zmin", 2),
        ("pin_zmax", 2),
        ("ring_ymin", 0),
        ("ring_ymax", 0),
        ("ring_zmin", 2),
        ("ring_zmax", 2),
        ("ring_xmax", 1),
    ];
    format!(
        "[mesh]\nsource = \"file\"\nfile = \"pin.msh\"\nquadratic = true\n\n{OUTPUT}{}{}{}[loads.pull]\n\
         kind = \"traction\"\nset = \"pin_xmin\"\ntraction = [0.0, {traction:?}, 0.0]\n\n\
         [contacts.hole]\nsurfaces = [\"pin_xmax\", \"ring_xmin\"]\n\n",
        material("ring", STIFF, 0.3, 0.0),
        material("pin", STIFF, 0.3, 0.0),
        held(&sets)
    )
}

#[test]
fn o3_o4_a_pin_with_clearance_up_and_down_on_one_mesh() {
    let dir = scratch("o3");
    for (name, sign) in [("up", 1.0), ("down", -1.0)] {
        let traction = sign * 2.0e7;
        let (r, _) = run(
            &dir,
            &(pin(&dir, 0.0, traction) + "[contact_solver]\nopen_start = true\n"),
        );
        // by hand a tenth of the clearance further than to touch
        let (by_hand, _) = run(&dir, &pin(&dir, sign * 1.1 * CLEAR, traction));
        println!(
            "O3 {name} {}\n{}",
            r.report["contacts"]["hole"], by_hand.report["contacts"]["hole"]
        );
        let of = |r: &SolidRun, key: &str| number(&r.report, &format!("contacts.hole.{key}"));
        at_most(
            &format!("O3 {name}, force"),
            off(of(&r, "force.1"), of(&by_hand, "force.1")),
            5e-3,
        );
        let pressures = off(of(&r, "largest_pressure"), of(&by_hand, "largest_pressure"));
        at_most(&format!("O3 {name}, largest pressure"), pressures, 2e-2);
        let mesh = r.setup.model.mesh();
        let area: f64 = mesh
            .surface_set("pin_xmin")
            .unwrap()
            .iter()
            .map(|&f| mesh.face_area(f))
            .sum();
        check_held(name, &r, traction * area, 1);
    }
}

#[test]
fn o5_a_body_that_starts_open_beside_a_preload() {
    let dir = scratch("o5");
    let parts = [("block", 0.0, 0.4, 4), ("held", 0.4 + GAP, 0.4, 4)];
    let text = boxes(&parts, &[("held.xmax", 0)])
        + &contact("face", "block.xmax", "held.xmin")
        + &push("block.xmin", PRESS)
        + "[bodies.post]\norigin = [0.0, 1.0, 0.0]\nlengths = [0.4, 0.1, 0.1]\ndivisions = [4, 3, 3]\n\n"
        + &held(&[("post.xmin", 0), ("post.xmax", 0), ("post.ymin", 1), ("post.zmin", 2)]).replace("constraints.c", "constraints.p")
        + "[preloads.bolt]\nelement_set = \"post.all\"\norigin = [0.2, 1.0, 0.0]\nnormal = [1.0, 0.0, 0.0]\nforce = 3.0e4\n\n"
        + OPEN;
    let (r, _) = run(&dir, &text);
    println!(
        "O5 {}\n{}\n{}",
        r.report["preloads"], r.report["contacts"], r.report["open_start"]
    );
    let load = PRESS * SIDE * SIDE;
    at_most(
        "O5 contact",
        off(number(&r.report, "contacts.face.normal_force"), load),
        1e-6,
    );
    let bolt = number(&r.report, "preloads.bolt.force");
    at_most("O5 preload", off(bolt, 3.0e4), 1e-6);
    let ways = r.report["open_start"].as_array().unwrap();
    assert_eq!(ways.len(), 2);
    assert_eq!(ways[0]["while"], "tightening");
    at_most("O5 share held", number(&ways[1], "share_held"), 1e-6);
}

#[test]
fn x2_the_refusals_of_the_open_start() {
    let dir = scratch("x2");
    let parts = [("block", 0.0, 0.4, 4), ("wall", 0.4 + GAP, 0.2, 2)];
    let one = boxes(&parts, &[("wall.xmax", 0)]) + &contact("face", "block.xmax", "wall.xmin");
    let away = one.clone() + &push("block.xmin", -PRESS) + OPEN;
    refused(
        &dir,
        "X2 away",
        &away,
        "contacts",
        &["body 'block'", "away from every contact"],
    );
    let idle = one.clone() + &push("wall.xmin", PRESS) + OPEN;
    refused(
        &dir,
        "X2 no load",
        &idle,
        "contacts",
        &["body 'block'", "no load moves it"],
    );

    let free = one.replace(
        "[constraints.c1]\nset = \"block.ymin\"",
        "[constraints.c1]\nset = \"wall.ymax\"",
    );
    assert_ne!(free, one);
    // held along the line y = z = 0, so it can only turn about it; its flat end does not keep it from that
    let line = "[node_sets.line]\nbox_min = [-0.01, -0.001, -0.001]\nbox_max = [0.401, 0.001, 0.001]\n\n";
    let pin = one
        .replace("\"block.ymin\"", "\"line\"")
        .replace("\"block.zmin\"", "\"line\"");
    assert_eq!(pin.matches("\"line\"").count(), 2);
    let turns = pin + line + &push("block.xmin", PRESS) + OPEN;
    refused(
        &dir,
        "X2 free to turn",
        &turns,
        "contacts",
        &["body 'block'", "can still move"],
    );

    let slides = free + &push("block.xmin", PRESS) + OPEN;
    refused(
        &dir,
        "X2 free to slide",
        &slides,
        "contacts",
        &["body 'block'", "can still move"],
    );

    let key = "contact_solver.open_start";
    let rough =
        one.replace("[contacts.face]\n", "[contacts.face]\nfriction = 0.1\n") + &push("block.xmin", PRESS) + OPEN;
    refused(&dir, "X2 friction", &rough, key, &["contacts.face.friction"]);
    let staged = one.clone() + &push("block.xmin", PRESS) + OPEN + "stages = [[\"push\"]]\n";
    refused(&dir, "X2 stages", &staged, key, &["stages"]);
    let apart = "[bodies.stray]\norigin = [0.0, 1.0, 0.0]\nlengths = [0.1, 0.1, 0.1]\ndivisions = [1, 1, 1]\n\n";
    let stray = one + apart + &push("block.xmin", PRESS) + OPEN;
    refused(
        &dir,
        "X2 on no contact",
        &stray,
        "bodies.stray",
        &["body 'stray'", "nothing holds it"],
    );
}

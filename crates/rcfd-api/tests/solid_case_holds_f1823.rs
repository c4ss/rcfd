//! F-1823 (ADR 1879, part 2): `[holds.<name>]` in a case file. A ring pressed into a seat that warms unevenly, held by one node
//! or by its mean rotation (G), the same in a cycle (H, told), the share and its warning (B), and the refusals (K).

use rcfd_api::solid_case::{run_solid_case_any, CaseRun, SolidCase};
use serde_json::Value;
use std::f64::consts::PI;
use std::fmt::Write;
use std::path::{Path, PathBuf};

/// The axis of both rings.
const CENTRE: [f64; 2] = [0.7, -0.4];
/// The bore of the ring, the seat, and the outside of the seat.
const RADII: [f64; 3] = [0.02, 0.03, 0.045];
const HEIGHT: f64 = 0.01;
const ROUND: usize = 24;
const COLD: f64 = 293.15;
const MU: f64 = 0.15;

fn scratch(tag: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1823_holds").join(tag);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// The two rings of bricks as Gmsh 2.2 text.
fn write_rings(dir: &Path) {
    let names = ["ring_outer", "seat_inner", "ring", "seat"];
    let (mut nodes, mut elements) = (Vec::new(), Vec::new());
    for (body, cells) in [(0, 2), (1, 3)] {
        let first = nodes.len();
        let index = |i: usize, j: usize, k: usize| first + i + (cells + 1) * (j % ROUND + ROUND * k) + 1;
        for k in 0..3 {
            for j in 0..ROUND {
                let t = 2.0 * PI * j as f64 / ROUND as f64;
                for i in 0..=cells {
                    let r = RADII[body] + (RADII[body + 1] - RADII[body]) * i as f64 / cells as f64;
                    let (x, y) = (r * t.cos(), r * t.sin());
                    nodes.push([CENTRE[0] + x, CENTRE[1] + y, 0.5 * HEIGHT * k as f64]);
                }
            }
        }
        // the surface that meets the other ring
        let side = if body == 0 { cells } else { 0 };
        for k in 0..2 {
            for j in 0..ROUND {
                let quad = [
                    index(side, j, k),
                    index(side, j + 1, k),
                    index(side, j + 1, k + 1),
                    index(side, j, k + 1),
                ];
                elements.push((3, body + 1, quad.to_vec()));
                for i in 0..cells {
                    let layer = |l: usize| {
                        [
                            index(i, j, l),
                            index(i + 1, j, l),
                            index(i + 1, j + 1, l),
                            index(i, j + 1, l),
                        ]
                    };
                    elements.push((5, body + 3, [layer(k), layer(k + 1)].concat()));
                }
            }
        }
    }
    elements.sort();
    let mut s = String::from("$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n4\n");
    for (k, name) in names.iter().enumerate() {
        writeln!(s, "{} {} \"{name}\"", if k < 2 { 2 } else { 3 }, k + 1).unwrap();
    }
    writeln!(s, "$EndPhysicalNames\n$Nodes\n{}", nodes.len()).unwrap();
    for (n, p) in nodes.iter().enumerate() {
        writeln!(s, "{} {:?} {:?} {:?}", n + 1, p[0], p[1], p[2]).unwrap();
    }
    writeln!(s, "$EndNodes\n$Elements\n{}", elements.len()).unwrap();
    for (e, (kind, tag, ids)) in elements.iter().enumerate() {
        let ids: Vec<String> = ids.iter().map(usize::to_string).collect();
        writeln!(s, "{} {kind} 2 {tag} {tag} {}", e + 1, ids.join(" ")).unwrap();
    }
    s += "$EndElements\n";
    std::fs::write(dir.join("rings.msh"), s).unwrap();
}

/// The temperatures of the rings: both warm, the seat more at +x, the ring more at +y, or at +x like the seat with `mirror`.
/// The nodes are those of the mesh as it is read, which has other numbers than the file.
fn write_warm(dir: &Path, text: &str, mirror: bool) {
    let mesh = SolidCase::parse_toml_in(text, dir).unwrap().mesh_with_sets().unwrap();
    let mut in_ring = vec![false; mesh.nodes().len()];
    for &e in mesh.element_set("ring").unwrap() {
        mesh.element_nodes(e).iter().for_each(|&n| in_ring[n] = true);
    }
    let mut csv = String::from("node,temperature\n");
    for (n, p) in mesh.nodes().iter().enumerate() {
        let (x, y) = (p[0] - CENTRE[0], p[1] - CENTRE[1]);
        let lean = match (in_ring[n], mirror) {
            (false, _) => 0.5 * x,
            (true, false) => 0.3 * y,
            (true, true) => 0.3 * x,
        };
        writeln!(csv, "{n},{:?}", COLD + 100.0 * (1.0 + lean / RADII[1])).unwrap();
    }
    std::fs::write(dir.join("warm.csv"), csv).unwrap();
}

/// The ring in the seat; the seat stands on a piece of its outside, so that the heat moves the rest of it.
fn pressed(hold: &str, more: &str) -> String {
    let [cx, cy] = CENTRE;
    let (left, node) = (cx - RADII[2], cy + RADII[0]);
    format!(
        "[mesh]\nsource = \"file\"\nfile = \"rings.msh\"\n\n\
         [materials.steel]\nelement_set = \"all\"\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\nexpansion = 1.2e-5\n\n\
         [node_sets.foot]\nbox_min = [{:?}, {:?}, -1.0]\nbox_max = [{:?}, {:?}, 1.0]\n\n\
         [node_sets.one]\nbox_min = [{:?}, {:?}, -0.001]\nbox_max = [{:?}, {:?}, 0.001]\n\n\
         [constraints.foot]\nset = \"foot\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n\
         [contacts.fit]\nsurfaces = [\"ring_outer\", \"seat_inner\"]\nfriction = {MU:?}\ninterference = 1.0e-5\n\n\
         [temperature]\nreference = {COLD:?}\nfile = \"warm.csv\"\n\n{hold}{more}",
        left - 0.001,
        cy - 0.02,
        left + 0.002,
        cy + 0.02,
        cx - 0.001,
        node - 0.001,
        cx + 0.001,
        node + 0.001,
    )
}

/// The node at the top of the bore: across it lies the way in which the seat moves.
const NODE: &str = "[constraints.node]\nset = \"one\"\ncomponents = [\"x\"]\n\n";
const TURN: &str = "[holds.turn]\nelement_set = \"ring\"\nto_element_set = \"seat\"\naxis = [0.0, 0.0, 1.0]\n\n";
const SOLVER: &str = "[contact_solver]\nsliding = \"small\"\nsteps = 5\n";

fn run(tag: &str, text: &str) -> Result<Value, String> {
    let dir = scratch(tag);
    write_rings(&dir);
    if text.contains("warm.csv") {
        write_warm(&dir, text, tag.ends_with("mirror"));
    }
    let file = dir.join("case.toml");
    std::fs::write(&file, text).unwrap();
    let r = match run_solid_case_any(&file, None) {
        Ok(CaseRun::Solid(r)) => r.report.clone(),
        Ok(CaseRun::Part2(r)) => r.report.clone(),
        Ok(_) => panic!("{tag}: another kind of run"),
        Err(d) => return Err(d.iter().map(|d| format!("{}: {}\n", d.path, d.message)).collect()),
    };
    println!("{tag} {r:#}");
    Ok(r)
}

fn number(v: &Value) -> f64 {
    v.as_f64().unwrap_or_else(|| panic!("no number: {v}"))
}

fn warned(r: &Value, start: &str) -> usize {
    let all = r["warnings"].as_array().into_iter().flatten().filter_map(Value::as_str);
    all.filter(|m| m.starts_with(start)).count()
}

/// G: what a node and the mean rotation against the seat bear, N m. The node has to be named.
fn moments() -> (f64, f64) {
    let node = run("g_node", &pressed(NODE, SOLVER)).unwrap();
    let hold = run("g_hold", &pressed(TURN, SOLVER)).unwrap();
    let limit = |r: &Value| MU * number(&r["contacts"]["fit"]["normal_force"]) * RADII[1];
    let of_node = number(&node["reactions"]["node"][0]).abs() * RADII[0];
    let of_hold = number(&hold["holds"]["turn"]["moment"]).abs();
    println!(
        "G moment of the node {of_node:.4e} N m ({:.3e} of what friction bears), of the hold {of_hold:.4e} N m ({:.3e})",
        of_node / limit(&node),
        of_hold / limit(&hold)
    );
    assert_eq!(warned(&node, "constraints.node:"), 1, "the node is named");
    (of_node, of_hold)
}

/// G: the node drags the ring. What the relative hold bears is told here; its limit is in the next test. G2 tells the same of a
/// hold between the two surfaces of the fit.
#[test]
fn g_a_node_drags_a_ring() {
    let (of_node, of_hold) = moments();
    println!("G hold over node: {:.3e} (told here)", of_hold / of_node);
    assert!(of_node > 0.0 && of_hold.is_finite());
    let surfaces = "[holds.turn]\nsurface = \"ring_outer\"\nto_surface = \"seat_inner\"\naxis = [0.0, 0.0, 1.0]\n\n";
    let r = run("g_surfaces", &pressed(surfaces, SOLVER)).unwrap();
    let between = number(&r["holds"]["turn"]["moment"]).abs();
    println!(
        "G2 hold between the surfaces over node: {:.3e} (told)",
        between / of_node
    );
    assert!(between.is_finite());
}

/// G: the hold bears at most 1 % of what the node does.
#[test]
fn g_a_relative_hold_does_not_drag() {
    let (of_node, of_hold) = moments();
    assert!(of_hold <= 0.01 * of_node, "{of_hold:e} against {of_node:e}");
}

/// G3: with the ring warmer at the same side as the seat the case is its own mirror image, and nothing turns the ring.
#[test]
fn g_a_case_with_a_mirror_leaves_the_hold_free() {
    let r = run("g_mirror", &pressed(TURN, SOLVER)).unwrap();
    let moment = number(&r["holds"]["turn"]["moment"]).abs();
    let share = moment / (MU * number(&r["contacts"]["fit"]["normal_force"]) * RADII[1]);
    println!("G3 of what friction bears: {share:.3e} (limit 1e-3)");
    assert!(share <= 1e-3, "{share:e}");
}

/// H: the same in a cycle of a cold and a warm state; told, with no limit on the outcome.
#[test]
fn h_the_passes_of_a_cycle_are_told() {
    let cycle = format!(
        "{SOLVER}state_path = \"cycle\"\ncycle = [\"warm\", \"cold\"]\nmax_passes = 40\n\n\
         [fatigue]\nfrequency = 1.0\nfatigue_strength = 9.0e8\nfatigue_exponent = -0.09\nultimate_strength = 1.2e9\n\
         design_life = 1.0e6\n\n\
         [fatigue.states]\nwarm = [\"temperature\"]\ncold = []\n"
    );
    for (tag, hold) in [("h_node", NODE), ("h_hold", TURN)] {
        match run(tag, &pressed(hold, &cycle)) {
            Ok(r) => {
                println!("H {tag}: passes {}", r["passes"]);
                let states = r["states"].as_array().unwrap();
                assert_eq!(states.len(), 2);
                for s in states {
                    println!(
                        "H {tag} {}: reactions {}, last step {}",
                        s["name"],
                        s["reactions"],
                        last(s)["holds"]
                    );
                    assert!(hold == NODE || last(s)["holds"]["turn"]["moment"].is_number());
                }
            }
            Err(m) => {
                println!("H {tag}: {m}");
                assert!(m.contains("do not repeat"), "{m}");
            }
        }
    }
}

fn last(state: &Value) -> &Value {
    state["contact_steps"].as_array().unwrap().last().unwrap()
}

/// A box with a hold in every motion and a traction along x on one side.
fn held_box(push: f64, drop: &str, more: &str) -> String {
    let mut s = format!(
        "[bodies.part]\norigin = [0.3, 0.1, -0.2]\nlengths = [0.1, 0.1, 0.1]\ndivisions = [2, 2, 2]\n\n\
         [materials.steel]\nelement_set = \"all\"\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\n\n\
         [loads.press]\nkind = \"pressure\"\nset = \"part.xmin\"\npressure = 1.0e6\n\n\
         [loads.back]\nkind = \"pressure\"\nset = \"part.xmax\"\npressure = 1.0e6\n\n\
         [loads.push]\nkind = \"traction\"\nset = \"part.xmax\"\ntraction = [{push:?}, 0.0, 0.0]\n\n"
    );
    for (c, d) in [("x", "1.0, 0.0, 0.0"), ("y", "0.0, 1.0, 0.0"), ("z", "0.0, 0.0, 1.0")] {
        for (name, way) in [("move", "direction"), ("turn", "axis")] {
            let name = format!("{name}_{c}");
            if name != drop {
                write!(s, "[holds.{name}]\nelement_set = \"part.all\"\n{way} = [{d}]\n\n").unwrap();
            }
        }
    }
    s + more
}

/// M: every node of the body is held in some direction, and the body that it is held to does not move at all.
#[test]
fn m_a_guided_body_against_one_that_is_held_entirely() {
    let push = 1.0e6;
    let mut s = String::from(
        "[bodies.part]\nlengths = [0.3, 0.1, 0.1]\ndivisions = [3, 1, 1]\n\n\
         [bodies.wall]\norigin = [0.0, 0.5, 0.0]\nlengths = [0.1, 0.1, 0.1]\ndivisions = [1, 1, 1]\n\n\
         [materials.steel]\nelement_set = \"all\"\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\n\n\
         [holds.along]\nelement_set = \"part.all\"\nto_element_set = \"wall.all\"\ndirection = [1.0, 0.0, 0.0]\n\n",
    );
    for (name, set, ways) in [
        ("low", "part.ymin", "\"y\""),
        ("high", "part.ymax", "\"y\""),
        ("foot", "part.zmin", "\"z\""),
        ("wall", "wall.all", "\"x\", \"y\", \"z\""),
    ] {
        write!(s, "[constraints.{name}]\nset = \"{set}\"\ncomponents = [{ways}]\n\n").unwrap();
    }
    write!(
        s,
        "[loads.push]\nkind = \"traction\"\nset = \"part.xmax\"\ntraction = [{push:?}, 0.0, 0.0]\n"
    )
    .unwrap();
    let r = run("m", &s).unwrap();
    let off = (number(&r["holds"]["along"]["force"]) / (-push * 0.01) - 1.0).abs();
    println!("M force of the hold: {off:.3e} (limit 1e-8)");
    assert!(off <= 1e-8, "{}", r["holds"]);
}

/// B in a case file: what a hold bears, its share, and the warning.
#[test]
fn b_a_hold_that_bears_load_is_named() {
    let r = run("b_balanced", &held_box(0.0, "", "")).unwrap();
    for (name, h) in r["holds"].as_object().unwrap() {
        assert!(number(&h["share"]) < 1e-9, "{name}: {h}");
    }
    assert_eq!(warned(&r, "holds."), 0);
    let r = run("b_pushed", &held_box(2.0e5, "", "")).unwrap();
    let h = &r["holds"]["move_x"];
    // 0.2 MPa on 0.01 m2; the loads on the body: both pressures less the push on the one side
    assert!((number(&h["force"]) + 2000.0).abs() < 2000.0 * 1e-8, "{h}");
    assert!(
        (number(&h["share"]) - 2000.0 / (10_000.0 + 8_000.0)).abs() < 1e-6,
        "{h}"
    );
    assert_eq!(warned(&r, "holds.move_x:"), 1);
    assert_eq!(warned(&r, "holds."), 1);
}

/// K: the refusals, each at its key.
#[test]
fn k_refusals_by_key() {
    let turn = |body: &str| held_box(0.0, "turn_z", &format!("[holds.turn_z]\n{body}\n"));
    let set = "element_set = \"part.all\"\n";
    let axis = "axis = [0.0, 0.0, 1.0]\n";
    let with = |more: &str| held_box(0.0, "", more);
    let cases = [
        (
            "no set",
            turn(axis),
            "holds.turn_z:",
            "required: one of surface, element_set",
        ),
        (
            "two sets",
            turn(&format!("{set}surface = \"part.xmin\"\n{axis}")),
            "holds.turn_z:",
            "one of surface",
        ),
        ("no way", turn(set), "holds.turn_z:", "required: one of direction, axis"),
        (
            "two ways",
            turn(&format!("{set}{axis}direction = [1.0, 0.0, 0.0]\n")),
            "holds.turn_z:",
            "one of direction, axis",
        ),
        (
            "two others",
            turn(&format!(
                "{set}{axis}to_surface = \"part.xmin\"\nto_element_set = \"part.all\"\n"
            )),
            "holds.turn_z:",
            "at most one of to_surface, to_element_set",
        ),
        (
            "no direction",
            turn(&format!("{set}axis = [0.0, 0.0, 0.0]\n")),
            "holds.turn_z.axis:",
            "not all 0",
        ),
        (
            "two numbers",
            turn(&format!("{set}axis = [0.0, 1.0]\n")),
            "holds.turn_z.axis:",
            "3 numbers",
        ),
        (
            "unknown surface",
            turn(&format!("surface = \"none\"\n{axis}")),
            "holds.turn_z.surface:",
            "'none' does not exist",
        ),
        (
            "unknown element set",
            turn(&format!("{set}{axis}to_element_set = \"none\"\n")),
            "holds.turn_z.to_element_set:",
            "'none' does not exist",
        ),
        (
            "unknown key",
            turn(&format!("{set}{axis}set = \"none\"\n")),
            "holds.turn_z.set:",
            "",
        ),
        // what holds the body in every way but one
        ("loose", held_box(0.0, "turn_z", ""), "bodies.part:", "nothing holds it"),
        (
            "solver",
            with("[solver]\nmethod = \"cg\"\n"),
            "holds:",
            "does not apply with [solver]",
        ),
        (
            "modal",
            with("[analysis]\ntype = \"modal\"\nmodes = 2\n"),
            "holds:",
            "type = \"modal\"",
        ),
        (
            "nonlinear",
            with("[nonlinear]\nsteps = 2\n"),
            "holds:",
            "does not apply with [nonlinear]",
        ),
        (
            "rigid set",
            with("[rigid_sets.r]\nset = \"part.xmin\"\n"),
            "holds:",
            "does not apply with [rigid_sets]",
        ),
    ];
    let mut wrong = Vec::new();
    for (what, text, key, words) in cases {
        let said = run("k", &text).err().unwrap_or_else(|| "it ran".to_string());
        println!("K {what}: {said}");
        if !said.lines().any(|l| l.starts_with(key) && l.contains(words)) {
            wrong.push(what);
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

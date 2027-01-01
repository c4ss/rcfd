//! The general contact cases of F-1643 (ADR 1724), for its tests and its ladder.

use std::fmt::Write as _;

/// The side of the joint along x and y, m.
const SIDE: f64 = 0.02;

/// The cells of the cover and of the base for so many thousand nodes, or for a flat pair.
pub fn cells(thousand: &str) -> [[usize; 3]; 2] {
    match thousand {
        "1" => [[3, 4, 2], [2, 3, 2]],
        "5" => [[7, 7, 4], [8, 8, 4]],
        "20" => [[12, 12, 7], [13, 13, 7]],
        "60" => [[18, 18, 10], [19, 19, 10]],
        // thin plates, most of whose nodes lie at the contact
        "flat" => [[8, 8, 1], [9, 9, 1]],
        other => panic!("{other} thousand nodes"),
    }
}

/// `J`: a base and a cover on each other, nut, bolt and head tied beside them, preloaded, the cover lifted. `F`: the same with
/// friction, the lift put on and taken off. `T`: the same with a block tied on the cover and lifted there. `B`: base and
/// cover alone, pressed through a block tied on half of the cover. `P`: base and cover held below and above, with an
/// interference. `G`: one block without contact, by conjugate gradients. `solver` is the text of `[contact_solver]`.
pub fn case(kind: &str, [cover, base]: [[usize; 3]; 2], solver: &str) -> String {
    let mut s = String::from("[output]\nvtu = \"case.vtu\"\nreport = \"case.json\"\n\n");
    let mut add = |text: String| s += &text;
    let box_of = |name: &str, origin: [f64; 3], lengths: [f64; 3], divisions: [usize; 3]| {
        let mut t = format!("[bodies.{name}]\nelement = \"tet10\"\norigin = {origin:?}\n");
        writeln!(t, "lengths = {lengths:?}\ndivisions = {divisions:?}\n").unwrap();
        t
    };
    let bolted = ["J", "F", "T"].contains(&kind);
    let mut held = vec![("base.zmin", "z"), ("base.xmin", "x"), ("base.ymin", "y")];
    let mut ties = Vec::new();
    if kind == "G" {
        let divisions = [base[0], base[1], base[2] + cover[2]];
        add(box_of("base", [0.0, 0.0, -0.015], [SIDE, SIDE, 0.03], divisions));
    } else {
        add(box_of("base", [0.0, 0.0, -0.015], [SIDE, SIDE, 0.015], base));
        add(box_of("cover", [0.0, 0.0, 0.0], [SIDE, SIDE, 0.015], cover));
        held.extend([("cover.xmin", "x"), ("cover.ymin", "y")]);
    }
    if bolted {
        for (name, z, height) in [("nut", -0.013, 0.008), ("bolt", -0.005, 0.01), ("head", 0.005, 0.008)] {
            add(box_of(name, [SIDE, 0.004, z], [0.008, 0.012, height], [2, 2, 2]));
        }
        ties.extend([
            ("nut", "nut.xmin", "base.xmax"),
            ("head", "head.xmin", "cover.xmax"),
            ("low", "bolt.zmin", "nut.zmax"),
            ("high", "bolt.zmax", "head.zmin"),
        ]);
        add(format!(
            "[preloads.bolt]\nelement_set = \"bolt.all\"\norigin = [{SIDE:?}, 0.0, 0.0]\nnormal = [0.0, 0.0, 1.0]\nforce = 5000.0\n\n"
        ));
    }
    if ["B", "T"].contains(&kind) {
        let length = if kind == "B" { SIDE / 2.0 } else { SIDE };
        add(box_of("block", [0.0, 0.0, 0.015], [length, SIDE, 0.005], [2, 4, 1]));
        held.extend([("block.xmin", "x"), ("block.ymin", "y")]);
        ties.push(("press", "block.zmin", "cover.zmax"));
    }
    if kind == "P" {
        held.push(("cover.zmax", "z"));
    }
    add("[materials.steel]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\n\n".into());
    for (i, (set, k)) in held.into_iter().enumerate() {
        add(format!(
            "[constraints.c{i}]\nset = \"{set}\"\ncomponents = [\"{k}\"]\n\n"
        ));
    }
    for (name, a, b) in ties {
        add(format!("[ties.{name}]\nsurfaces = [\"{a}\", \"{b}\"]\n\n"));
    }
    let load = match kind {
        "J" | "F" => Some(("cover.zmax", 5.0e6)),
        "T" => Some(("block.zmax", 5.0e6)),
        "B" => Some(("block.zmax", -20.0e6)),
        "G" => Some(("base.zmax", -20.0e6)),
        _ => None,
    };
    if let Some((set, traction)) = load {
        add(format!(
            "[loads.push]\nkind = \"traction\"\nset = \"{set}\"\ntraction = [0.0, 0.0, {traction:?}]\n\n"
        ));
    }
    if kind == "G" {
        add("[solver]\nmethod = \"cg\"\n".into());
        return s;
    }
    let interference = if kind == "P" { 1e-5 } else { 1e-7 };
    add(format!(
        "[contacts.split]\nsurfaces = [\"cover.zmin\", \"base.zmax\"]\ninterference = {interference:?}\n"
    ));
    if kind == "F" {
        add("friction = 0.15\n".into());
    }
    add(format!("\n[contact_solver]\n{solver}\n"));
    if kind == "F" {
        add("stages = [[\"push\"], []]\n".into());
    }
    s
}

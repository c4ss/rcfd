//! F-1643 (ADR 1724): one contact case of the ladder with the bodies condensed or not, for its time, its peak memory (taken
//! from outside) and its answer.
//!
//! `contact_ladder_f1643 <J|B|G><thousand nodes: 1, 5, 20, 60> <off|on|auto> <folder>`

use rcfd_api::solid_case::{run_solid_case_any, watching, CaseRun, SolidOutcome, SolveLine};
use rcfd_fem::contact::condense::take_work;
use std::fmt::Write as _;
use std::path::Path;
use std::time::Instant;

const SIDE: f64 = 0.02;

fn case(kind: &str, [cover, base]: [[usize; 3]; 2], condense: &str) -> String {
    let mut s = String::from("[output]\nvtu = \"case.vtu\"\nreport = \"case.json\"\n\n");
    let mut body = |name: &str, origin: [f64; 3], lengths: [f64; 3], divisions: [usize; 3]| {
        writeln!(
            s,
            "[bodies.{name}]\nelement = \"tet10\"\norigin = {origin:?}\nlengths = {lengths:?}\ndivisions = {divisions:?}\n"
        )
        .unwrap();
    };
    let mut held = vec![("base.zmin", "z"), ("base.xmin", "x"), ("base.ymin", "y")];
    if kind == "G" {
        body(
            "base",
            [0.0, 0.0, -0.015],
            [SIDE, SIDE, 0.03],
            [base[0], base[1], base[2] + cover[2]],
        );
    } else {
        body("base", [0.0, 0.0, -0.015], [SIDE, SIDE, 0.015], base);
        body("cover", [0.0, 0.0, 0.0], [SIDE, SIDE, 0.015], cover);
        held.extend([("cover.xmin", "x"), ("cover.ymin", "y")]);
    }
    if kind == "J" {
        body("nut", [SIDE, 0.004, -0.013], [0.008, 0.012, 0.008], [2, 2, 2]);
        body("bolt", [SIDE, 0.004, -0.005], [0.008, 0.012, 0.01], [2, 2, 2]);
        body("head", [SIDE, 0.004, 0.005], [0.008, 0.012, 0.008], [2, 2, 2]);
    }
    if kind == "B" {
        // a block on half of the cover presses it, so that the other half lifts
        body("block", [0.0, 0.0, 0.015], [SIDE / 2.0, SIDE, 0.005], [2, 4, 1]);
        held.push(("block.xmin", "x"));
        held.push(("block.ymin", "y"));
    }
    s += "[materials.steel]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\n\n";
    for (i, (set, k)) in held.into_iter().enumerate() {
        writeln!(s, "[constraints.c{i}]\nset = \"{set}\"\ncomponents = [\"{k}\"]\n").unwrap();
    }
    let ties: &[(&str, &str, &str)] = match kind {
        "J" => &[
            ("nut", "nut.xmin", "base.xmax"),
            ("head", "head.xmin", "cover.xmax"),
            ("low", "bolt.zmin", "nut.zmax"),
            ("high", "bolt.zmax", "head.zmin"),
        ],
        "B" => &[("press", "block.zmin", "cover.zmax")],
        _ => &[],
    };
    for (name, a, b) in ties {
        writeln!(s, "[ties.{name}]\nsurfaces = [\"{a}\", \"{b}\"]\n").unwrap();
    }
    if kind == "J" {
        writeln!(
            s,
            "[preloads.bolt]\nelement_set = \"bolt.all\"\norigin = [{SIDE:?}, 0.0, 0.0]\nnormal = [0.0, 0.0, 1.0]\nforce = 5000.0\n"
        )
        .unwrap();
    }
    let (set, pressure) = match kind {
        "J" => ("cover.zmax", 2.0e3 / (SIDE * SIDE)),
        "B" => ("block.zmax", -20.0e6),
        _ => ("base.zmax", -20.0e6),
    };
    writeln!(
        s,
        "[loads.push]\nkind = \"traction\"\nset = \"{set}\"\ntraction = [0.0, 0.0, {pressure:?}]\n"
    )
    .unwrap();
    if kind == "G" {
        s += "[solver]\nmethod = \"cg\"\n";
    } else {
        writeln!(
            s,
            "[contacts.split]\nsurfaces = [\"cover.zmin\", \"base.zmax\"]\ninterference = 1e-7\n"
        )
        .unwrap();
        writeln!(s, "[contact_solver]\ncondense = \"{condense}\"").unwrap();
    }
    s
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [name, condense, folder] = &args[..] else {
        panic!("a case, a way and a folder");
    };
    let cells = match &name[1..] {
        "1" => [[3, 4, 2], [2, 3, 2]],
        "5" => [[7, 7, 4], [8, 8, 4]],
        "20" => [[12, 12, 7], [13, 13, 7]],
        "60" => [[18, 18, 10], [19, 19, 10]],
        other => panic!("{other} thousand nodes"),
    };
    let dir = Path::new(folder);
    std::fs::create_dir_all(dir).unwrap();
    let file = dir.join("case.toml");
    std::fs::write(&file, case(&name[..1], cells, condense)).unwrap();
    let begun = Instant::now();
    let say = move |l: &SolveLine| println!("{:9.2} {}", begun.elapsed().as_secs_f64(), l.text);
    let run = match watching(say, || run_solid_case_any(&file, None)) {
        Ok(CaseRun::Solid(r)) => r,
        Ok(_) => panic!("not a plain run"),
        Err(d) => {
            d.iter().for_each(|d| println!("{}: {}", d.path, d.message));
            println!("{:?}", take_work());
            std::process::exit(1);
        }
    };
    println!(
        "{name} {condense}: {:.2} s, {} nodes",
        begun.elapsed().as_secs_f64(),
        run.setup.model.mesh().nodes().len()
    );
    println!("{:?}", take_work());
    let SolidOutcome::Static { result, .. } = &run.outcome else {
        panic!("not static")
    };
    let mut text = String::new();
    for u in result.displacement_values() {
        writeln!(text, "{u:e}").unwrap();
    }
    std::fs::write(dir.join("displacement.txt"), text).unwrap();
}

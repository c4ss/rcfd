//! F-1681 (ADR 1765): a contact solve that goes round in a circle says where the bodies press on each other and what to do.
//! A cover on a flange, held by two bolts whose heads reach over it, with a low ridge in the cover under the edge of each
//! head. M1: the circle; M2: too few iterations; M3: the way that the message gives. Every message is printed.

use rcfd_api::solid_case::{run_solid_case_any, CaseRun, SolidRun};
use rcfd_fem::builders::tet_box;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// The cover along x, y and z, how far a head reaches over it, and the width of the shaft of a bolt, m.
const COVER: [f64; 3] = [0.06, 0.02, 0.012];
const REACH: f64 = 0.008;
const SHAFT: f64 = 0.01;
/// The height of the ridge, and where it lies from the end of the cover, m.
const RIDGE: f64 = 3e-5;
const UNDER: [f64; 2] = [0.003, 0.011];

struct Checks(Vec<String>);

impl Checks {
    fn holds(&mut self, name: &str, ok: bool, detail: &str) {
        println!("{name}: {detail} {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(format!("{name}: {detail}"));
        }
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:?}", self.0);
    }
}

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1681").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// The height of the upper face of the cover over its plane.
fn ridge(x: f64) -> f64 {
    let from_the_end = x.min(COVER[0] - x);
    if from_the_end > UNDER[0] && from_the_end < UNDER[1] {
        RIDGE
    } else {
        0.0
    }
}

/// The cover as Gmsh 2.2 text, of linear tetrahedra.
fn cover() -> String {
    let mesh = tet_box([0.0; 3], COVER, [12, 4, 2]).unwrap();
    let faces = ["xmin", "xmax", "ymin", "ymax", "zmin", "zmax"];
    let mut s = String::from("$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n7\n");
    for (i, name) in faces.iter().enumerate() {
        writeln!(s, "2 {} \"{name}\"", i + 1).unwrap();
    }
    writeln!(s, "3 7 \"solid\"\n$EndPhysicalNames\n$Nodes\n{}", mesh.nodes().len()).unwrap();
    for (n, p) in mesh.nodes().iter().enumerate() {
        let z = p[2] + ridge(p[0]) * p[2] / COVER[2];
        writeln!(s, "{} {:?} {:?} {z:?}", n + 1, p[0], p[1]).unwrap();
    }
    let mut cells: Vec<(usize, usize, Vec<usize>)> = Vec::new();
    for (i, name) in faces.iter().enumerate() {
        let of_set = mesh.surface_set(name).unwrap().iter();
        cells.extend(of_set.map(|&f| (2, i + 1, mesh.face_nodes(f).to_vec())));
    }
    cells.extend((0..mesh.n_elements()).map(|e| (4, 7, mesh.element_nodes(e).to_vec())));
    writeln!(s, "$EndNodes\n$Elements\n{}", cells.len()).unwrap();
    for (e, (kind, tag, nodes)) in cells.iter().enumerate() {
        let ids: Vec<String> = nodes.iter().map(|n| (n + 1).to_string()).collect();
        writeln!(s, "{} {kind} 2 {tag} {tag} {}", e + 1, ids.join(" ")).unwrap();
    }
    s + "$EndElements\n"
}

/// The case file; `solver` are further rows of `[contact_solver]`.
fn joint(solver: &str) -> String {
    let [length, width, thick] = COVER;
    let mut s = String::from(
        "[output]\nvtu = \"joint.vtu\"\nreport = \"joint.json\"\n\n[bodies.cover]\nfile = \"cover.msh\"\nquadratic = false\n\n",
    );
    let block = |name: &str, origin: [f64; 3], lengths: [f64; 3], divisions: [usize; 3]| {
        format!(
            "[bodies.{name}]\nelement = \"tet4\"\norigin = {origin:?}\nlengths = {lengths:?}\ndivisions = {divisions:?}\n\n"
        )
    };
    s += &block("base", [0.0, 0.0, -0.02], [length, width, 0.02], [13, 5, 3]);
    let mut held = vec![
        ("base.zmin".to_string(), "z"),
        ("base.ymin".into(), "y"),
        ("cover.ymin".into(), "y"),
        ("under".into(), "x"),
        ("edge".into(), "x"),
    ];
    let mut rest = String::new();
    for (side, shaft, head, foot, base) in [
        ("left", -SHAFT, -SHAFT, "xmax", "xmin"),
        ("right", length, length - REACH, "xmin", "xmax"),
    ] {
        s += &block(
            &format!("bolt_{side}"),
            [shaft, 0.004, -0.01],
            [SHAFT, 0.012, 0.01 + thick],
            [2, 2, 4],
        );
        s += &block(
            &format!("head_{side}"),
            [head, 0.004, thick],
            [SHAFT + REACH, 0.012, 0.006],
            [4, 3, 2],
        );
        s += &block(
            &format!("foot_{side}"),
            [shaft, 0.004, -0.016],
            [SHAFT, 0.012, 0.006],
            [2, 2, 2],
        );
        held.push((format!("head_{side}.ymin"), "y"));
        for (name, a, b) in [
            ("top", format!("bolt_{side}.zmax"), format!("head_{side}.zmin")),
            ("low", format!("bolt_{side}.zmin"), format!("foot_{side}.zmax")),
            ("nut", format!("foot_{side}.{foot}"), format!("base.{base}")),
        ] {
            writeln!(rest, "[ties.{name}_{side}]\nsurfaces = [\"{a}\", \"{b}\"]\n").unwrap();
        }
        writeln!(
            rest,
            "[preloads.{side}]\nelement_set = \"bolt_{side}.all\"\norigin = [{shaft:?}, 0.0, -0.003]\n\
             normal = [0.0, 0.0, 1.0]\nforce = 2.0e4\n\n\
             [contacts.seat_{side}]\nsurfaces = [\"head_{side}.zmin\", \"cover.zmax\"]\ninterference = 1.0e-7\n"
        )
        .unwrap();
    }
    s += "[materials.metal]\nelement_set = \"all\"\nyoungs_modulus = 7.2e10\npoisson_ratio = 0.33\n\n\
          [node_sets.under]\nbox_min = [-1e-6, -1e-6, -0.0201]\nbox_max = [1e-6, 1.0, -0.0199]\n\n\
          [node_sets.edge]\nbox_min = [-1e-6, -1e-6, -1e-6]\nbox_max = [1e-6, 1e-6, 1.0]\n\n";
    for (i, (set, k)) in held.iter().enumerate() {
        writeln!(s, "[constraints.c{i}]\nset = \"{set}\"\ncomponents = [\"{k}\"]\n").unwrap();
    }
    s += &rest;
    s + &format!(
        "[contacts.joint]\nsurfaces = [\"cover.zmin\", \"base.zmax\"]\ninterference = 1.0e-7\n\n\
         [contact_solver]\ncondense = \"on\"\n{solver}\n"
    )
}

fn run(name: &str, solver: &str) -> Result<Box<SolidRun>, String> {
    let dir = scratch(name);
    std::fs::write(dir.join("cover.msh"), cover()).unwrap();
    let file = dir.join("case.toml");
    std::fs::write(&file, joint(solver)).unwrap();
    match run_solid_case_any(&file, None) {
        Ok(CaseRun::Solid(r)) => Ok(r),
        Ok(_) => panic!("not a plain run"),
        Err(d) => Err(d.iter().map(|d| d.message.clone()).collect::<Vec<_>>().join("\n")),
    }
}

/// What a message says of the contact `name`: its largest pressure, Pa, its overlap, m, and the place.
fn pressed(said: &str, name: &str) -> Option<(f64, f64, [f64; 3])> {
    let named = format!("contact '{name}': ");
    let own = said.split(&named).skip(1);
    let own = own.filter_map(|s| s.split("; ").next()?.split_once("largest pressure "));
    let (_, own) = own.last()?;
    let (pressure, own) = own.split_once(" Pa with an overlap of ")?;
    let (overlap, own) = own.split_once(" m, at (")?;
    let place: Vec<f64> = own
        .split_once(')')?
        .0
        .split(", ")
        .filter_map(|v| v.parse().ok())
        .collect();
    Some((pressure.parse().ok()?, overlap.parse().ok()?, place.try_into().ok()?))
}

/// The force of a bolt over the whole part of its head above the cover, Pa: the largest pressure is no less.
const MEAN: f64 = 2.0e4 / (REACH * 0.012);
const HEADS: [&str; 2] = ["seat_left", "seat_right"];

/// The places of the message under the heads lie on the ridge, with a pressure over the mean one and an overlap.
fn places(c: &mut Checks, id: &str, said: &str) {
    let found: Vec<_> = HEADS.iter().filter_map(|name| pressed(said, name)).collect();
    let good = |&(pressure, overlap, x): &(f64, f64, [f64; 3])| {
        let over = x[0].min(COVER[0] - x[0]);
        pressure > MEAN && overlap > 0.0 && (0.0..=REACH).contains(&over) && (x[2] - COVER[2]).abs() < 1e-9
    };
    let ok = !found.is_empty() && found.iter().all(good);
    c.holds(&format!("{id} pressure, overlap and place"), ok, &format!("{found:?}"));
    for part in ["`steps`", "look at the two surfaces"] {
        c.holds(&format!("{id} advice"), said.contains(part), part);
    }
    c.holds(
        &format!("{id} length"),
        said.len() < 2000,
        &format!("{} characters", said.len()),
    );
}

#[test]
fn m1_a_circle_names_its_contacts_and_the_way_out() {
    let mut c = Checks(Vec::new());
    let said = run("m1", "").err().unwrap_or_default();
    println!("{said}");
    c.holds("M1 a circle", said.contains("the active set cycled 4 times"), "said");
    let turning = said.matches(" points open and close in turn").count();
    c.holds(
        "M1 the contacts",
        turning == 3,
        &format!("{turning} contacts with their points"),
    );
    places(&mut c, "M1", &said);
    c.finish();
}

#[test]
fn m2_so_does_a_solve_that_runs_out_of_iterations() {
    let mut c = Checks(Vec::new());
    let said = run("m2", "max_iterations = 3\n").err().unwrap_or_default();
    println!("{said}");
    c.holds("M2 the end", said.contains("not converged in 3 iterations"), "said");
    places(&mut c, "M2", &said);
    c.finish();
}

#[test]
fn m3_the_way_that_the_message_gives_goes_through() {
    let mut c = Checks(Vec::new());
    let r = run("m3", "steps = 10\n");
    c.holds(
        "M3 ten load steps",
        r.is_ok(),
        r.as_ref().err().map_or("solved", String::as_str),
    );
    c.finish();
}

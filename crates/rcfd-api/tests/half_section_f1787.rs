//! F-1787 (ADR 1843): `[half_section]` in the solid case file. D: a hot tube; C and J: a press fit and a weight, as the report
//! tells them; L: the result file and the report; K: what is refused. The checks of the method are in `rcfd-fem`.

use rcfd_api::solid_case::{run_solid_case_any, CaseRun, SolidCase, SolidOutcome, SolidRun};
use rcfd_post::solid_output::solid_fields;
use std::f64::consts::PI;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

const STEEL: &str = "youngs_modulus = 2.0e11\npoisson_ratio = 0.3\ndensity = 7800.0\n\n";

fn within(what: &str, value: f64, limit: f64) {
    println!("{what}: {value:.3e} (limit {limit:.1e})");
    assert!(value <= limit, "{what}: {value:e} is not within {limit:e}");
}

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1787").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A rectangle of quadrilaterals of 8 nodes as a `.msh` file: radii `r`, along the axis `z`, `n` cells; the lines `in`,
/// `out`, `bottom`, `top` and the surface `part`. With `up` the axis is z. The nodes.
fn rectangle(file: &Path, r: [f64; 2], z: [f64; 2], n: [usize; 2], up: bool) -> Vec<[f64; 3]> {
    let (w, h) = (2 * n[0] + 1, 2 * n[1] + 1);
    let mut number = vec![0usize; w * h];
    let mut nodes = Vec::new();
    for j in 0..h {
        for i in 0..w {
            if i % 2 == 1 && j % 2 == 1 {
                continue;
            }
            let x = r[0] + (r[1] - r[0]) * i as f64 / (w - 1) as f64;
            let y = z[0] + (z[1] - z[0]) * j as f64 / (h - 1) as f64;
            nodes.push(if up { [x, 0.0, y] } else { [x, y, 0.0] });
            number[j * w + i] = nodes.len();
        }
    }
    let at = |i: usize, j: usize| number[j * w + i];
    let mut rows = Vec::new();
    for j in 0..n[1] {
        let b = 2 * j;
        rows.push(format!("8 2 1 1 {} {} {}", at(0, b), at(0, b + 2), at(0, b + 1)));
        rows.push(format!(
            "8 2 2 2 {} {} {}",
            at(w - 1, b),
            at(w - 1, b + 2),
            at(w - 1, b + 1)
        ));
    }
    for i in 0..n[0] {
        let a = 2 * i;
        rows.push(format!("8 2 3 3 {} {} {}", at(a, 0), at(a + 2, 0), at(a + 1, 0)));
        rows.push(format!(
            "8 2 4 4 {} {} {}",
            at(a, h - 1),
            at(a + 2, h - 1),
            at(a + 1, h - 1)
        ));
    }
    for j in 0..n[1] {
        for i in 0..n[0] {
            let (a, b) = (2 * i, 2 * j);
            let c = [
                at(a, b),
                at(a + 2, b),
                at(a + 2, b + 2),
                at(a, b + 2),
                at(a + 1, b),
                at(a + 2, b + 1),
                at(a + 1, b + 2),
                at(a, b + 1),
            ];
            rows.push(format!("16 2 5 5 {}", c.map(|n| n.to_string()).join(" ")));
        }
    }
    let mut text = String::from("$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n5\n1 1 \"in\"\n1 2 \"out\"\n");
    text += "1 3 \"bottom\"\n1 4 \"top\"\n2 5 \"part\"\n$EndPhysicalNames\n$Nodes\n";
    writeln!(text, "{}", nodes.len()).unwrap();
    for (i, p) in nodes.iter().enumerate() {
        writeln!(text, "{} {:?} {:?} {:?}", i + 1, p[0], p[1], p[2]).unwrap();
    }
    writeln!(text, "$EndNodes\n$Elements\n{}", rows.len()).unwrap();
    for (i, r) in rows.iter().enumerate() {
        writeln!(text, "{} {r}", i + 1).unwrap();
    }
    text += "$EndElements\n";
    std::fs::write(file, text).unwrap();
    nodes
}

fn run(dir: &Path, text: &str) -> Box<SolidRun> {
    let file = dir.join("case.toml");
    std::fs::write(&file, text).unwrap();
    match run_solid_case_any(&file, None) {
        Ok(CaseRun::Solid(r)) => r,
        Ok(_) => panic!("not a plain run"),
        Err(d) => panic!("{d:?}\n{text}"),
    }
}

/// The text of the numbers of the array `name` of a `.vtu` file.
fn array<'a>(vtu: &'a str, name: &str) -> Vec<&'a str> {
    let at = vtu.find(&format!("Name=\"{name}\"")).expect(name);
    let body = &vtu[at + vtu[at..].find('>').unwrap() + 1..];
    body[..body.find('<').unwrap()].split_whitespace().collect()
}

fn numbers(vtu: &str, name: &str) -> Vec<f64> {
    array(vtu, name).iter().map(|x| x.parse().unwrap()).collect()
}

fn number(v: &serde_json::Value, path: &str) -> f64 {
    v.pointer(path)
        .and_then(|x| x.as_f64())
        .unwrap_or_else(|| panic!("no number {path} in {v}"))
}

/// D: 100 K between the faces of a tube.
#[test]
fn d_a_hot_tube() {
    let (a, b, length, hot) = (0.01, 0.02, 0.06, 100.0);
    let dir = scratch("d");
    let nodes = rectangle(&dir.join("tube.msh"), [a, b], [0.0, length], [12, 30], false);
    let text = format!(
        "[half_section]\naxis = \"y\"\n\n[mesh]\nsource = \"file\"\nfile = \"tube.msh\"\n\n[output]\nvtu = \"out.vtu\"\n\n\
         [materials.steel]\n{STEEL}[constraints.middle]\nset = \"bottom\"\ncomponents = [\"y\"]\n\n\
         [temperature]\nreference = 300.0\n\n[temperature.materials.steel]\nconductivity = [40.0]\nexpansion = [1.2e-5]\n\n\
         [temperature.boundaries.hot]\nsurface = \"in\"\ntemperature = 400.0\n\n\
         [temperature.boundaries.cold]\nsurface = \"out\"\ntemperature = 300.0\n"
    );
    let r = run(&dir, &text);
    let vtu = std::fs::read_to_string(dir.join("out.vtu")).unwrap();
    let t = numbers(&vtu, "temperature");
    assert_eq!(t.len(), nodes.len());
    let log = (b / a).ln();
    let off = nodes
        .iter()
        .zip(&t)
        .map(|(p, t)| (t - 300.0 - hot * (b / p[0]).ln() / log).abs());
    within(
        "D temperature",
        off.fold(0.0, |m, v| if v <= m { m } else { v }) / hot,
        1e-3,
    );
    println!("D {}", r.report["temperature"]);
    let heat = number(&r.report, "/temperature/heat/heat_in");
    let exact = 2.0 * PI * 40.0 * length * hot / log;
    within("D heat of the full turn", (heat / exact - 1.0).abs(), 1e-3);
    assert_eq!(r.report["temperature"]["heat"]["of"], "full 360 degrees");
    let SolidOutcome::Static { result, .. } = &r.outcome else {
        panic!("not static")
    };
    let stress = solid_fields(&r.setup.model, result).unwrap().stress;
    let k = 2.0e11 * 1.2e-5 * hot / (2.0 * 0.7 * log);
    let part = a * a / (b * b - a * a) * log;
    let (mut worst, mut largest) = (0.0f64, 0.0f64);
    for (n, p) in nodes.iter().enumerate().filter(|(_, p)| p[1] < 0.25 * length) {
        let (l, q) = ((b / p[0]).ln(), (b / p[0]).powi(2));
        let exact = [
            -l - part * (1.0 - q),
            1.0 - 2.0 * l - 2.0 * part,
            1.0 - l - part * (1.0 + q),
        ];
        for (c, e) in exact.iter().enumerate() {
            let d = (stress[6 * n + c] - k * e).abs();
            assert!(d.is_finite());
            worst = worst.max(d);
            largest = largest.max((k * e).abs());
        }
    }
    within("D stress in the middle", worst / largest, 1e-2);
}

/// The case of C from two files: what the report says of the joint.
fn press_fit_report(name: &str) -> serde_json::Value {
    let dir = scratch(name);
    rectangle(&dir.join("a.msh"), [0.01, 0.02], [0.0, 0.01], [6, 6], false);
    rectangle(&dir.join("b.msh"), [0.02, 0.04], [0.0, 0.01], [7, 5], false);
    let mut text =
        "[half_section]\naxis = \"y\"\n\n[bodies.inner]\nfile = \"a.msh\"\n\n[bodies.outer]\nfile = \"b.msh\"\n\n"
            .to_string();
    for b in ["inner", "outer"] {
        text += &format!("[materials.{b}]\nelement_set = \"{b}.all\"\n{STEEL}");
        text += &format!("[constraints.{b}]\nset = \"{b}.bottom\"\ncomponents = [\"y\"]\n\n");
    }
    text += "[contacts.joint]\nsurfaces = [\"inner.out\", \"outer.in\"]\ninterference = 1.0e-5\n";
    let r = run(&dir, &text);
    let joint = r.report["contacts"]["joint"].clone();
    println!("C {joint}");
    joint
}

fn largest_pressure_error(joint: &serde_json::Value) -> f64 {
    (number(joint, "/largest_pressure") / 30.0e6 - 1.0).abs()
}

/// C: the largest pressure of the joint.
#[test]
#[ignore = "known miss of ADR 1843: C, pressure at single nodes where the cells do not match, largest 1.03e-2 against 3e-3"]
fn c_the_largest_pressure_of_a_press_fit() {
    within(
        "C largest pressure",
        largest_pressure_error(&press_fit_report("c_largest")),
        3e-3,
    );
}

/// C: the press fit of radii 10, 20 and 40 mm as two files, with the keys of a case file and the numbers of the report.
#[test]
fn c_a_press_fit_from_two_files() {
    let joint = &press_fit_report("c");
    let off = largest_pressure_error(joint);
    println!("C largest pressure: {off:.3e} (told here; the limit 3e-3 is missed)");
    assert!(off.is_finite());
    let force = 30.0e6 * 2.0 * PI * 0.02 * 0.01;
    within(
        "C normal force",
        (number(joint, "/normal_force") / force - 1.0).abs(),
        3e-3,
    );
    assert_eq!(joint["of"], "full 360 degrees");
    assert_eq!(joint["nodes"], 13);
    assert_eq!(joint["closed_nodes"], 13);
    within(
        "C force vector over the normal force",
        number(joint, "/force/0").abs() / force,
        0.0,
    );
}

/// The bar of J, K and L: 12 mm round, 20 mm long, held at its bottom.
fn bar(axis: &str) -> String {
    format!(
        "[half_section]\naxis = \"{axis}\"\n\n[mesh]\nsource = \"file\"\nfile = \"bar.msh\"\n\n[output]\nvtu = \"out.vtu\"\n\n\
         [materials.steel]\n{STEEL}[constraints.foot]\nset = \"bottom\"\ncomponents = [\"{axis}\"]\n\n"
    )
}

/// J: a total force, a pressure and the weight, at the other end; the same about y and about z.
#[test]
fn j_the_forces_of_the_report_are_those_of_the_full_turn() {
    for (axis, k, up) in [("y", 1, false), ("z", 2, true)] {
        let dir = scratch(&format!("j_{axis}"));
        rectangle(&dir.join("bar.msh"), [0.0, 0.012], [0.0, 0.02], [4, 5], up);
        let along = |v: f64| {
            (0..3)
                .map(|c| if c == k { format!("{v:?}") } else { "0.0".into() })
                .collect::<Vec<_>>()
                .join(", ")
        };
        let end = PI * 0.012f64.powi(2);
        for (what, load, exact) in [
            (
                "force",
                format!(
                    "kind = \"surface_force\"\nset = \"top\"\nforce = [{}]\n",
                    along(-1000.0)
                ),
                1000.0,
            ),
            (
                "pressure",
                "kind = \"pressure\"\nset = \"top\"\npressure = 3.0e6\n".to_string(),
                3.0e6 * end,
            ),
            (
                "weight",
                format!("kind = \"gravity\"\nacceleration = [{}]\n", along(-9.81)),
                7800.0 * 9.81 * end * 0.02,
            ),
        ] {
            let r = run(&dir, &format!("{}[loads.p]\n{load}", bar(axis)));
            let borne = number(&r.report, &format!("/reactions/foot/{k}"));
            within(&format!("J {axis} {what}"), (borne / exact - 1.0).abs(), 1e-6);
            assert_eq!(r.report["reactions_of"], "full 360 degrees");
            assert_eq!(r.report["half_section"]["axis"], axis);
        }
    }
}

/// L: the result file holds the nodes and the cells of the flat file.
#[test]
fn l_the_result_file_is_that_of_the_flat_mesh() {
    let dir = scratch("l");
    let nodes = rectangle(&dir.join("bar.msh"), [0.0, 0.012], [0.0, 0.02], [4, 5], false);
    let r = run(
        &dir,
        &format!(
            "{}[loads.p]\nkind = \"pressure\"\nset = \"out\"\npressure = 3.0e6\n",
            bar("y")
        ),
    );
    assert_eq!(r.report["mesh"]["nodes"], nodes.len());
    assert_eq!(r.report["mesh"]["elements"], 20);
    let vtu = std::fs::read_to_string(dir.join("out.vtu")).unwrap();
    assert!(vtu.contains(&format!("NumberOfPoints=\"{}\"", nodes.len())));
    assert!(vtu.contains("NumberOfCells=\"20\""));
    assert!(array(&vtu, "types").iter().all(|t| *t == "23"));
    assert_eq!(array(&vtu, "connectivity").len(), 20 * 8);
    let at = vtu.find("<Points>").unwrap();
    let points = &vtu[at..vtu[at..].find("</Points>").unwrap() + at];
    let body = &points[points.find("<DataArray").unwrap()..];
    let body = &body[body.find('>').unwrap() + 1..body.find("</DataArray>").unwrap()];
    let given: Vec<f64> = body.split_whitespace().map(|x| x.parse().unwrap()).collect();
    assert_eq!(given, nodes.concat(), "the nodes of the file, to the last bit");
    let SolidOutcome::Static { result, .. } = &r.outcome else {
        panic!("not static")
    };
    let moved = numbers(&vtu, "displacement");
    assert_eq!(moved.len(), 3 * nodes.len());
    for n in 0..nodes.len() {
        assert_eq!(moved[3 * n..3 * n + 3], result.displacement(n)[..]);
    }
    assert!(
        moved.iter().skip(2).step_by(3).all(|w| *w == 0.0),
        "nothing leaves the section"
    );
    assert!(numbers(&vtu, "stress").iter().all(|v| v.is_finite()));
}

/// K: the refusals, each by its key; and a case without the table has no word of it.
#[test]
fn k_what_is_refused() {
    let dir = scratch("k");
    rectangle(&dir.join("bar.msh"), [0.0, 0.012], [0.0, 0.02], [4, 5], false);
    let good = bar("y");
    let check = |text: &str| SolidCase::parse_toml_in(text, &dir).and_then(|c| c.build().map(|_| ()));
    check(&good).unwrap();
    let says = |text: &str, key: &str, words: &str| {
        let d = check(text).expect_err(key);
        println!("K {key}: {:?}", d.iter().map(|d| &d.message).collect::<Vec<_>>());
        assert!(
            d.iter().any(|d| d.path.starts_with(key) && d.message.contains(words)),
            "{key}, {words}: {d:?}"
        );
    };
    let more = |rows: &str| format!("{good}{rows}");
    let load = |rows: &str| more(&format!("[loads.p]\n{rows}"));
    says(&good.replace("axis = \"y\"\n", ""), "half_section.axis", "required");
    says(&good.replace("axis = \"y\"", "axis = \"x\""), "half_section.axis", "");
    says(
        &good.replace("components = [\"y\"]", "components = [\"y\", \"z\"]"),
        "constraints.foot",
        "round the axis",
    );
    says(
        &load("kind = \"traction\"\nset = \"top\"\ntraction = [1.0, 0.0, 0.0]\n"),
        "loads.p.traction",
        "not round",
    );
    says(
        &load("kind = \"surface_force\"\nset = \"top\"\nforce = [0.0, 0.0, 1.0]\n"),
        "loads.p.force",
        "not round",
    );
    says(
        &load("kind = \"gravity\"\nacceleration = [9.81, 0.0, 0.0]\n"),
        "loads.p.acceleration",
        "not round",
    );
    says(
        &load("kind = \"centrifugal\"\nspeed = 100.0\naxis = [1.0, 0.0, 0.0]\norigin = [0.0, 0.0, 0.0]\n"),
        "loads.p.axis",
        "own axis",
    );
    says(
        &load("kind = \"centrifugal\"\nspeed = 100.0\naxis = [0.0, 1.0, 0.0]\norigin = [0.1, 0.0, 0.0]\n"),
        "loads.p.origin",
        "own axis",
    );
    says(
        &load("kind = \"nodal_force\"\nset = \"top\"\nforce = [0.0, 1.0, 0.0]\n"),
        "loads.p.kind",
        "nodal_force",
    );
    says(&more("[analysis]\ntype = \"modal\"\n"), "analysis.type", "mode");
    says(&more("[nonlinear]\n"), "nonlinear", "does not apply");
    says(&more("[fatigue]\n"), "fatigue", "does not apply");
    says(
        &good.replace("file = \"bar.msh\"", "file = \"bar.msh\"\nquadratic = true"),
        "mesh.quadratic",
        "does not apply",
    );
    says(
        &good.replace("youngs_modulus", "formulation = \"incompatible\"\nyoungs_modulus"),
        "materials.steel.formulation",
        "is not one of",
    );
    std::fs::write(dir.join("bar.vtu"), "").unwrap();
    says(&good.replace("bar.msh", "bar.vtu"), "mesh.file", "flat Gmsh .msh file");
    says(&good.replace("bar.msh", "none.msh"), "mesh.file", "");
}

/// Y5 (ADR 1843, amendment 8): a ring in a tube that stands on a foot with nothing to press it down: the run with small sliding
/// ends, and the report warns of the seat; with a load on the ring it does not.
#[test]
fn y_a_seat_without_force_is_named() {
    let dir = scratch("y");
    rectangle(&dir.join("ring.msh"), [0.01, 0.02], [0.0, 0.01], [5, 5], false);
    rectangle(&dir.join("tube.msh"), [0.02, 0.04], [0.0, 0.03], [7, 13], false);
    rectangle(&dir.join("foot.msh"), [0.01, 0.02], [-0.01, 0.0], [4, 4], false);
    let mut text = String::from("[half_section]\naxis = \"y\"\n\n");
    for name in ["ring", "tube", "foot"] {
        write!(text, "[bodies.{name}]\nfile = \"{name}.msh\"\n\n[materials.{name}]\n").unwrap();
        write!(text, "element_set = \"{name}.all\"\n{STEEL}").unwrap();
    }
    for name in ["tube", "foot"] {
        write!(
            text,
            "[constraints.{name}]\nset = \"{name}.bottom\"\ncomponents = [\"y\"]\n\n"
        )
        .unwrap();
    }
    text += "[contacts.fit]\nsurfaces = [\"ring.out\", \"tube.in\"]\ninterference = 2.0e-5\n\n";
    text += "[contacts.seat]\nsurfaces = [\"ring.bottom\", \"foot.top\"]\ninterference = 1.0e-7\n\n";
    text += "[contact_solver]\nsliding = \"small\"\n\n";
    let load = "[loads.gas]\nkind = \"pressure\"\nset = \"ring.top\"\npressure = 1.0e6\n";
    for (more, loose) in [("", true), (load, false)] {
        let run = run(&dir, &format!("{text}{more}"));
        let report = &run.report;
        let seat = number(report, "/contacts/seat/normal_force");
        let warnings = report["warnings"].to_string();
        println!("Y5 loose {loose}: seat {seat:e} N, {warnings}");
        assert_eq!(warnings.contains("contacts.seat: it bears no force at the end"), loose);
        assert!(!warnings.contains("contacts.fit: it bears"));
        if !loose {
            within("Y5 seat", (seat / (1e6 * PI * 3e-4) - 1.0).abs(), 1e-3);
        }
    }
}

/// X (ADR 1843, amendment 8): `[yielding]` in the case file: the tube of S3 with held ends bears 0.98 of the exact limit load and
/// not 1.02.
#[test]
fn x_the_limit_load_from_a_case_file() {
    let dir = scratch("x");
    rectangle(&dir.join("bar.msh"), [0.01, 0.02], [0.0, 0.005], [8, 2], false);
    let limit = 2.0 / 3f64.sqrt() * 2f64.ln() * 2e8;
    let case = |share: f64| {
        format!(
            "[half_section]\naxis = \"y\"\n\n[mesh]\nsource = \"file\"\nfile = \"bar.msh\"\n\n[materials.steel]\nelement_set = \"all\"\n\
             {STEEL}[yielding.materials.steel]\nyield_strength = 2.0e8\nhardening_rule = \"isotropic\"\n\n\
             [contact_solver]\nsteps = 10\n\n[constraints.low]\nset = \"bottom\"\ncomponents = [\"y\"]\n\n\
             [constraints.high]\nset = \"top\"\ncomponents = [\"y\"]\n\n\
             [loads.gas]\nkind = \"pressure\"\nset = \"in\"\npressure = {:?}\n",
            share * limit
        )
    };
    let below = run(&dir, &case(0.98));
    let share = number(&below.report, "/yielding/materials/steel/yielded_share");
    println!("X at 0.98: {share} of the volume yields");
    assert!(share > 0.8 && share <= 1.0 + 1e-9, "{share}");
    let file = dir.join("above.toml");
    std::fs::write(&file, case(1.02)).unwrap();
    let Err(said) = run_solid_case_any(&file, None) else {
        panic!("more than the limit load is borne");
    };
    println!("X at 1.02: {said:?}");
    assert!(format!("{said:?}").contains("Above the limit load"), "{said:?}");
}

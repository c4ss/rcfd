//! F-1675 (ADR 1759): tables of a material over a temperature that the case calculates itself, with every table of linear
//! equations. A free flat face against two held ones (A), a bar in closed form (B), every combination of equations, field,
//! material, states and solver in the check and in the run (C), and temperatures outside a table (D). Every value is printed.

use rcfd_api::case::Diagnostic;
use rcfd_api::solid_case::{run_solid_case_any, SolidCase};
use serde_json::Value;
use std::path::{Path, PathBuf};

const L: f64 = 0.4;
const W: f64 = 0.1;

/// The solvers of the case file; an empty text is `direct`.
const SOLVERS: [(&str, &str); 7] = [
    ("direct", ""),
    ("ic_fill", "[solver]\nmethod = \"cg\"\n\n"),
    (
        "block_jacobi",
        "[solver]\nmethod = \"cg\"\npreconditioner = \"block_jacobi\"\n\n",
    ),
    ("ic0", "[solver]\nmethod = \"cg\"\npreconditioner = \"ic0\"\n\n"),
    ("amg", "[solver]\nmethod = \"cg\"\npreconditioner = \"amg\"\n\n"),
    (
        "amg_quadratic",
        "[solver]\nmethod = \"cg\"\npreconditioner = \"amg_quadratic\"\n\n",
    ),
    (
        "amg_quadratic_smoothed",
        "[solver]\nmethod = \"cg\"\npreconditioner = \"amg_quadratic_smoothed\"\n\n",
    ),
];

fn scratch(tag: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1675").join(tag);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

struct Done {
    report: Value,
    arrays: Vec<(String, Vec<f64>)>,
}

impl Done {
    fn array(&self, name: &str) -> &[f64] {
        let found = self.arrays.iter().find(|a| a.0 == name);
        &found.unwrap_or_else(|| panic!("no array {name}")).1
    }
}

type Checked<T> = Result<T, Vec<Diagnostic>>;

/// The check of `text` and its run, in an own folder with the temperatures `field` as `t.csv`.
fn both(tag: &str, text: &str, field: Option<&[f64]>) -> (Checked<()>, Checked<Done>) {
    let dir = scratch(tag);
    if let Some(f) = field {
        let rows: String = f.iter().enumerate().map(|(n, t)| format!("{n},{t:?}\n")).collect();
        std::fs::write(dir.join("t.csv"), format!("node,temperature\n{rows}")).unwrap();
    }
    let (case, out) = (dir.join("case.toml"), dir.join("out"));
    std::fs::create_dir_all(&out).unwrap();
    let text = format!("{text}[output]\nvtu = \"r.vtu\"\nreport = \"r.json\"\n");
    std::fs::write(&case, &text).unwrap();
    let check = SolidCase::parse_toml_in(&text, &dir).and_then(|c| c.build().map(|_| ()));
    let read = |_| {
        let report = serde_json::from_str(&std::fs::read_to_string(out.join("r.json")).unwrap()).unwrap();
        let vtu = std::fs::read_to_string(out.join("r.vtu")).unwrap();
        let data = &vtu[vtu.find("<PointData>").unwrap()..vtu.find("</PointData>").unwrap()];
        let array = |e: &str| {
            let (head, rest) = e.split_once('>').unwrap();
            let name = head.split("Name=\"").nth(1).unwrap().split('"').next().unwrap();
            let values = rest.split("</DataArray>").next().unwrap().split_whitespace();
            (name.to_string(), values.map(|x| x.parse().unwrap()).collect())
        };
        let arrays = data.split("<DataArray").skip(1).map(array).collect();
        Done { report, arrays }
    };
    (check, run_solid_case_any(&case, Some(&out)).map(read))
}

/// What the check and the run both take.
fn taken(tag: &str, text: &str, field: Option<&[f64]>) -> Done {
    let (check, run) = both(tag, text, field);
    assert!(check.is_ok(), "{tag}, the check: {check:?}\n{text}");
    run.unwrap_or_else(|e| panic!("{tag}, the run: {e:?}\n{text}"))
}

fn number(v: &Value) -> f64 {
    v.as_f64().unwrap_or_else(|| panic!("not a number: {v}"))
}

fn largest(a: &[f64]) -> f64 {
    a.iter().fold(0.0, |m, x| m.max(x.abs()))
}

/// The largest difference of two lists.
fn far(got: &[f64], want: &[f64]) -> f64 {
    assert_eq!(got.len(), want.len());
    let far = got.iter().zip(want).map(|(a, b)| (a - b).abs());
    far.fold(0.0, |m, d| if d.is_nan() { f64::INFINITY } else { m.max(d) })
}

fn at_most(name: &str, value: f64, limit: f64) {
    println!("{name}: {value:e} (limit {limit:e})");
    assert!(value <= limit, "{name}: {value:e} above {limit:e}");
}

fn block(element: &str, divisions: [usize; 3]) -> String {
    format!("[mesh]\nelement = \"{element}\"\nlengths = [{L}, {W}, {W}]\ndivisions = {divisions:?}\n\n")
}

fn material(name: &str, set: &str, nu: f64) -> String {
    format!("[materials.{name}]\nelement_set = \"{set}\"\nyoungs_modulus = 2.0e11\npoisson_ratio = {nu:?}\n\n")
}

/// The planes `x`, `y` and `z` = 0 held across themselves.
fn planes() -> String {
    let one = |c| format!("[constraints.{c}]\nset = \"{c}min\"\ncomponents = [\"{c}\"]\n\n");
    ["x", "y", "z"].map(one).concat()
}

const FLAT: &str = "[flat_faces.cut]\nset = \"xmax\"\ndirection = [1.0, 0.0, 0.0]\nforce = 0.0\n\n";

fn push(set: &str) -> String {
    format!("[loads.push]\nkind = \"traction\"\nset = \"{set}\"\ntraction = [3.0e6, 0.0, 0.0]\n\n")
}

// ---------------------------------------------------------------------------- A: a free face between two held ones

#[test]
fn a_a_free_face_lies_between_two_held_ones() {
    for (element, divisions) in [("tet4", [6, 4, 4]), ("tet10", [4, 3, 3])] {
        let part = block(element, divisions)
            + &material("metal", "all", 0.3)
            + &planes()
            + "[loads.press]\nkind = \"traction\"\nset = \"zmax\"\ntraction = [0.0, 1.0e6, -8.0e6]\n\n\
               [temperature]\nreference = 300.0\n\n\
               [temperature.materials.metal]\ntemperatures = [300.0, 500.0, 900.0]\n\
               youngs_modulus = [2.0e11, 1.7e11, 0.9e11]\npoisson_ratio = [0.28, 0.3, 0.34]\n\
               expansion = [1.1e-5, 1.3e-5, 1.6e-5]\nconductivity = [45.0, 40.0, 30.0]\n\n\
               [temperature.boundaries.gas]\nsurface = \"zmax\"\nfilm_coefficient = 900.0\ngas_temperature = 1000.0\n\n\
               [temperature.boundaries.coolant]\nsurface = \"zmin\"\nfilm_coefficient = 1500.0\ngas_temperature = 350.0\n\n";
        let held = [0.0, 2.0e-3].map(|v| {
            let end = format!("[constraints.end]\nset = \"xmax\"\ncomponents = [\"x\"]\nvalue = {v:?}\n\n");
            taken(&format!("a_{element}_held_{v:?}"), &(part.clone() + &end), None)
        });
        let force = held.each_ref().map(|d| number(&d.report["reactions"]["end"][0]));
        let share = force[0] / (force[0] - force[1]);
        let between =
            |a: &[f64], b: &[f64]| -> Vec<f64> { a.iter().zip(b).map(|(a, b)| a + share * (b - a)).collect() };
        let want = between(held[0].array("displacement"), held[1].array("displacement"));
        let size = largest(&want);
        println!(
            "A {element}: held with {force:?} N, the free face at {:e} m",
            share * 2.0e-3
        );
        for (solver, keys) in SOLVERS {
            let name = format!("A {element} {solver}");
            let free = taken(&format!("a_{element}_{solver}"), &(part.clone() + FLAT + keys), None);
            let face = number(&free.report["flat_faces"]["cut"]["displacement"]);
            at_most(&format!("{name}, the face"), (face - share * 2.0e-3).abs() / size, 1e-6);
            at_most(
                &format!("{name}, every node"),
                far(free.array("displacement"), &want) / size,
                1e-6,
            );
            for h in &held {
                assert_eq!(
                    free.report["temperature"]["max"], h.report["temperature"]["max"],
                    "A2 {name}"
                );
            }
        }
    }
}

// ------------------------------------------------------------------------------------------- B: a bar in closed form

#[test]
fn b_a_bar_grows_by_its_heat_whatever_its_modulus() {
    let (cold, hot, a) = (350.0, 500.0, 1.2e-5);
    let start = block("tet10", [6, 2, 2]) + &material("metal", "all", 0.0);
    let start = start
        + "[node_sets.whole]\nbox_min = [-1.0, -1.0, -1.0]\nbox_max = [1.0, 1.0, 1.0]\n\n\
           [constraints.x]\nset = \"xmin\"\ncomponents = [\"x\"]\n\n\
           [constraints.across]\nset = \"whole\"\ncomponents = [\"y\", \"z\"]\n\n"
        + FLAT;
    for (name, last) in [("constant", 2.0e11), ("falling", 1.0e11)] {
        let text = format!(
            "{start}[temperature]\nreference = 300.0\n\n[temperature.materials.metal]\ntemperatures = [300.0, 500.0]\n\
             youngs_modulus = [2.0e11, {last:?}]\nexpansion = [{a:?}, {a:?}]\nconductivity = [40.0, 40.0]\n\n\
             [temperature.boundaries.a]\nsurface = \"xmin\"\ntemperature = {cold:?}\n\n\
             [temperature.boundaries.b]\nsurface = \"xmax\"\ntemperature = {hot:?}\n\n"
        );
        let case = SolidCase::parse_toml_in(&text, Path::new(".")).and_then(|c| c.build());
        let setup = case.unwrap_or_else(|e| panic!("{e:?}"));
        let at = |x: f64| a * ((cold - 300.0) * x + (hot - cold) * x * x / (2.0 * L));
        let nodes = setup.model.mesh().nodes();
        let want: Vec<f64> = nodes.iter().flat_map(|p| [at(p[0]), 0.0, 0.0]).collect();
        for (solver, keys) in SOLVERS {
            let limit = if solver == "direct" { 1e-9 } else { 1e-6 };
            let d = taken(&format!("b_{name}_{solver}"), &(text.clone() + keys), None);
            let u = far(d.array("displacement"), &want) / at(L);
            at_most(&format!("B {name} {solver}, every node"), u, limit);
            let face = number(&d.report["flat_faces"]["cut"]["displacement"]);
            at_most(
                &format!("B {name} {solver}, the face"),
                (face - at(L)).abs() / at(L),
                limit,
            );
        }
    }
}

// ----------------------------------------------------------------------------- C: every combination, check and run

fn body(name: &str, y: f64) -> String {
    format!(
        "[bodies.{name}]\nelement = \"tet10\"\norigin = [0.0, {y:?}, 0.0]\nlengths = [{L}, {:?}, {W}]\n\
         divisions = [3, 2, 2]\n\n",
        0.5 * W
    )
}

/// Two bodies above each other, the upper one from `y` on.
fn two(y: f64) -> String {
    let set = |(name, c, at): (&str, usize, f64)| {
        let (mut lo, mut hi) = ([-9.0; 3], [9.0; 3]);
        (lo[c], hi[c]) = (at - 1e-5, at + 1e-5);
        format!("[node_sets.{name}]\nbox_min = {lo:?}\nbox_max = {hi:?}\n\n")
    };
    let sets = [("xmin", 0, 0.0), ("xmax", 0, L), ("ymin", 1, 0.0), ("zmin", 2, 0.0)];
    body("low", 0.0)
        + &body("up", y)
        + &sets.map(set).concat()
        + &material("one", "low.all", 0.3)
        + &material("two", "up.all", 0.3)
        + &planes()
        + &push("low.xmax")
}

/// The equations of a case.
struct Row {
    name: &'static str,
    text: String,
    /// Whether `[solver]` applies.
    solver: bool,
    /// Tables only a static run or only one with states takes.
    only: Option<bool>,
}

fn rows() -> Vec<Row> {
    let one = || block("tet10", [3, 2, 2]) + &material("one", "all", 0.3) + &planes() + &push("xmax");
    let row = |name, text| Row {
        name,
        text,
        solver: true,
        only: None,
    };
    let own = |name, text| Row {
        solver: false,
        ..row(name, text)
    };
    let end = "[constraints.end]\nset = \"xmax\"\ncomponents = [\"x\"]\n\n";
    let ties = "[ties.t]\nmethod = \"node_to_surface\"\nsurfaces = [\"low.ymax\", \"up.ymin\"]\n\n";
    let preload = "[preloads.p]\nelement_set = \"low.all\"\norigin = [0.2, 0.0, 0.0]\nnormal = [1.0, 0.0, 0.0]\n\
                   force = 2.0e5\n\n";
    let apart = two(0.2) + "[constraints.up]\nset = \"up.ymin\"\ncomponents = [\"y\"]\n\n" + preload;
    let fit = |more: &str| {
        let pair = "[contacts.c]\nsurfaces = [\"low.ymax\", \"up.ymin\"]\ninterference = 1.0e-6\n";
        two(0.5 * W) + "[constraints.top]\nset = \"up.ymax\"\ncomponents = [\"y\"]\n\n" + pair + more + "\n"
    };
    let open = two(0.5 * W + 1e-4)
        + "[loads.down]\nkind = \"traction\"\nset = \"up.ymax\"\ntraction = [0.0, -1.0e6, 0.0]\n\n\
           [contacts.c]\nsurfaces = [\"low.ymax\", \"up.ymin\"]\n\n[contact_solver]\nopen_start = true\n\n";
    vec![
        row("none", one()),
        row("flat", one() + FLAT),
        row(
            "linear",
            one() + "[linear_constraints.k]\nset = \"ymax\"\ndirection = [0.0, 1.0, 1.0]\nvalue = 1.0e-5\n\n",
        ),
        row(
            "supports",
            one() + "[supports.s]\nset = \"xmax\"\ncomponent = \"x\"\nstiffness = 1.0e8\n\n",
        ),
        row(
            "rigid",
            one() + "[rigid_sets.r]\nset = \"xmax\"\nreference = [0.5, 0.0, 0.0]\n\n",
        ),
        row("ties", two(0.5 * W) + ties),
        row("flat_ties", two(0.5 * W) + ties + FLAT),
        row("flat_stress_error", one() + FLAT + "[stress_error]\n\n"),
        Row {
            only: Some(true),
            ..row("flat_damage", one() + FLAT)
        },
        Row {
            only: Some(false),
            ..row(
                "growth",
                one()
                    + end
                    + "[growth]\nsurface = \"ymax\"\nby = \"von_mises\"\ntarget = \"300 MPa\"\nrounds = 1\n\
                               stay = [\"xmin\", \"xmax\"]\n\n",
            )
        },
        own("preload", apart.clone() + end),
        own("flat_preload", apart + FLAT),
        own("contact", fit("")),
        own("flat_contact", fit("") + FLAT),
        own("contact_preload", fit("") + preload + end),
        own(
            "friction",
            fit("friction = 0.2\n") + "[contact_solver]\nsteps = 4\n#PATH\n\n",
        ),
        own("open_start", open),
    ]
}

#[derive(Clone, Copy, PartialEq)]
enum Field {
    Uniform,
    File,
    Solved,
}

/// `row` with a temperature and its materials, constant or as tables.
fn heated(row: &Row, field: Field, table: bool, states: bool) -> String {
    let double = row.text.contains("[bodies.low]");
    let (materials, parts): (&[&str], &[&str]) = if double {
        (&["one", "two"], &["low.", "up."])
    } else {
        (&["one"], &[""])
    };
    let mut s = row
        .text
        .replace("#PATH", if states { "state_path = \"separate\"" } else { "" });
    s += "[temperature]\nreference = 300.0\n";
    s += match field {
        Field::Uniform => "uniform = 400.0\n\n",
        Field::File => "file = \"t.csv\"\n\n",
        Field::Solved => "\n",
    };
    for m in materials {
        s += &format!("[temperature.materials.{m}]\n");
        s += match table {
            true => "temperatures = [300.0, 600.0]\nyoungs_modulus = [2.0e11, 1.4e11]\nexpansion = [1.2e-5, 1.5e-5]\n",
            false => "expansion = [1.2e-5]\n",
        };
        s += match (field == Field::Solved, table) {
            (false, _) => "\n",
            (true, true) => "conductivity = [40.0, 30.0]\n\n",
            (true, false) => "conductivity = [40.0]\n\n",
        };
    }
    if field == Field::Solved {
        for (k, p) in parts.iter().enumerate() {
            for (end, t) in [("xmin", 350.0), ("xmax", 500.0)] {
                s += &format!("[temperature.boundaries.{end}_{k}]\nsurface = \"{p}{end}\"\ntemperature = {t:?}\n\n");
            }
        }
    }
    if states {
        // what brings a body to touch acts in every state
        let down = if row.text.contains("[loads.down]") {
            "\"down\""
        } else {
            ""
        };
        s += &format!(
            "[fatigue]\nfrequency = 1.0\nfatigue_strength = 9.0e8\nfatigue_exponent = -0.09\nultimate_strength = 1.2e9\n\
             design_life = 1.0e6\n\n[fatigue.states]\nboth = [{down}]\nhot = [{down}]\nrest = [{down}]\n\n"
        );
        let comma = if down.is_empty() { "" } else { ", " };
        s = s.replace(
            &format!("both = [{down}"),
            &format!("both = [{down}{comma}\"push\", \"temperature\""),
        );
        s = s.replace(
            &format!("hot = [{down}"),
            &format!("hot = [{down}{comma}\"temperature\""),
        );
    }
    if row.name == "flat_damage" {
        s += "[damage]\nallowed_sum = 1.0\n\n[damage.blocks.hard]\nstates = [\"both\", \"rest\"]\ncycles = 2.0e3\n\
              factors = { push = 1.5 }\nuniform_temperature = 450.0\n\n[damage.blocks.soft]\nstates = [\"both\", \"hot\"]\n\
              cycles = 1.0e6\n\n";
    }
    s
}

/// The rows of `names`, or all others when `rest`.
fn combinations(rest: bool, names: &[&str]) {
    let (mut pairs, mut compared) = (0, 0);
    for row in rows().iter().filter(|r| names.contains(&r.name) != rest) {
        for states in [false, true].into_iter().filter(|s| row.only.is_none_or(|o| o == *s)) {
            for table in [false, true] {
                let kind = if states { "states" } else { "static" };
                let column = if table { "table" } else { "constant" };
                // the preconditioners all where the gap was, and the default one everywhere
                let n = if !row.solver {
                    1
                } else if table {
                    SOLVERS.len()
                } else {
                    2
                };
                for (solver, keys) in &SOLVERS[..n] {
                    let name = format!("{}_{kind}_{column}_{solver}", row.name);
                    let of = |field| heated(row, field, table, states) + keys;
                    taken(&format!("c_{name}_uniform"), &of(Field::Uniform), None);
                    let solved = taken(&format!("c_{name}_solved"), &of(Field::Solved), None);
                    pairs += 2;
                    if row.name == "growth" {
                        // its heat is solved anew on every shape, so no file holds the field
                        continue;
                    }
                    // the copies of the nodes at the section of a preload come after all others
                    let built = SolidCase::parse_toml_in(&of(Field::Solved), Path::new(".")).and_then(|c| c.build());
                    let nodes = built.expect("built above").model.mesh().nodes().len();
                    let field = &solved.array("temperature")[..nodes];
                    let file = taken(&format!("c_{name}_file"), &of(Field::File), Some(field));
                    pairs += 1;
                    let before = compared;
                    for (key, want) in file.arrays.iter().filter(|a| a.0.starts_with("displacement")) {
                        let d = far(solved.array(key), want) / largest(want).max(f64::MIN_POSITIVE);
                        at_most(&format!("C2 {name} {key}"), d, 1e-9);
                        compared += 1;
                    }
                    assert!(compared > before, "{name}: no displacement");
                }
            }
        }
    }
    println!("C: {pairs} cases taken by the check and the run, {compared} displacements compared");
}

const CONTACTS: [&str; 5] = ["contact", "flat_contact", "contact_preload", "friction", "open_start"];

#[test]
fn c_every_combination_without_contact() {
    combinations(true, &CONTACTS);
}

#[test]
fn c_every_combination_with_contact() {
    combinations(false, &CONTACTS);
}

// --------------------------------------------------------------------------------------- D: outside a table

#[test]
fn d_what_lies_outside_a_table_is_said_by_the_check() {
    for row in rows().iter().filter(|r| ["none", "flat", "contact"].contains(&r.name)) {
        for states in [false, true] {
            for (what, field, from, to) in [
                ("reference", Field::Uniform, "reference = 300.0", "reference = 250.0"),
                ("reference", Field::Solved, "reference = 300.0", "reference = 250.0"),
                ("uniform", Field::Uniform, "uniform = 400.0", "uniform = 601.0"),
            ] {
                let good = heated(row, field, true, states);
                assert!(good.contains(from));
                let tag = format!("d_{}_{what}_{states}_{}", row.name, field == Field::Solved);
                let (check, run) = both(&tag, &good.replace(from, to), None);
                for (who, e) in [("check", check.err()), ("run", run.err())] {
                    let e = e.unwrap_or_else(|| panic!("{tag}: the {who} takes it"));
                    println!("D {tag}, the {who}: {e:?}");
                    let said = |d: &Diagnostic| {
                        d.path == "temperature" && d.line.is_some() && d.message.contains("outside the table [300.0")
                    };
                    assert!(e.iter().all(said), "{tag}, the {who}: {e:?}");
                }
            }
        }
    }
}

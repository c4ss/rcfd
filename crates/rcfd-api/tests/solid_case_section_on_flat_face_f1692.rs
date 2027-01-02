//! F-1692 (ADR 1777): a section of a preload through the nodes of a flat face. Two plates and a bolt with a head, cut in half
//! by a plane that may grow: against the plane held near the growth found (A), condensed (B), the full bolt (C), ties in the
//! place of the contacts (D), states (E), a force on the plane (F), what stays refused (G) and the force beside a tie (H).
//! Every value is printed.

use rcfd_api::case::Diagnostic;
use rcfd_api::solid_case::{run_solid_case_any, CaseRun, SolidCase};
use rcfd_fem::preload::{self, CutModel, Preload, Section};
use rcfd_fem::solve::{solve_static_report, StaticOptions, StaticSolver};
use rcfd_fem::{Constraint, LinearTerm, SolidModel};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// The side of a cell, m; the half model is 4 x 4 x 5 cells.
const S: f64 = 5e-3;
/// The place of the free plane.
const PLANE: f64 = 4.0 * S;
const PRELOAD: f64 = 2e3;
const HOT: f64 = 450.0;

// ------------------------------------------------------------------------------------------------------------- the mesh

const PARTS: [&str; 3] = ["low", "bolt", "up"];
const SURFACES: [&str; 5] = ["low_top", "head_under", "up_bottom", "up_top", "up_side"];

/// A corner of the grid.
type Corner = [usize; 3];

/// The body of a cell of the half model: the lower plate, the bolt that grows out of it, or the upper plate.
fn part([i, j, k]: Corner) -> Option<&'static str> {
    match k {
        0 | 1 => Some("low"),
        2 | 3 if i == 0 && j == 3 => Some("bolt"),
        2 | 3 => (i > 1 || j < 2).then_some("up"),
        _ => (i < 3 && j > 0).then_some("bolt"),
    }
}

/// The surface that a face of `part` belongs to, by its corners.
fn surface(part: &str, face: &[Corner; 3]) -> Option<&'static str> {
    let on = |c: usize, at: usize| face.iter().all(|p| p[c] == at);
    // over the upper plate, and not over the hole, where a tie finds nothing
    let seat = || {
        let all = |f: fn(&Corner) -> bool| face.iter().all(f);
        all(|p| p[0] >= 2) || all(|p| p[1] <= 2) || all(|p| p[1] >= 6)
    };
    match part {
        "low" if on(2, 2) => Some("low_top"),
        "bolt" if on(2, 4) && seat() => Some("head_under"),
        "up" if on(2, 2) => Some("up_bottom"),
        "up" if on(2, 4) => Some("up_top"),
        "up" if on(0, 4) => Some("up_side"),
        _ => None,
    }
}

/// The tetrahedra of the half model, with their mirror image behind the plane if `full`.
fn tetrahedra(full: bool) -> Vec<(&'static str, [Corner; 4])> {
    // six around the diagonal of a cell, each a way along its edges; the last three are left-handed
    let ways = [[0, 1, 2], [1, 2, 0], [2, 0, 1], [0, 2, 1], [1, 0, 2], [2, 1, 0]];
    let mut out = Vec::new();
    for cell in 0..80 {
        let cell = [cell / 20, cell / 5 % 4, cell % 5];
        let Some(name) = part(cell) else { continue };
        for (n, axes) in ways.iter().enumerate() {
            let mut way = [cell; 4];
            for (m, axis) in axes.iter().enumerate() {
                way[m + 1] = way[m];
                way[m + 1][*axis] += 1;
            }
            if n > 2 {
                way.swap(2, 3);
            }
            out.push((name, way));
            if full {
                let mut other = way.map(|[x, y, z]| [x, 8 - y, z]);
                other.swap(2, 3);
                out.push((name, other));
            }
        }
    }
    out
}

/// Writes the model as Gmsh 2.2 text. The upper plate has nodes of its own; the lower plate and the bolt are one body.
fn write_msh(path: &Path, full: bool) {
    let mut nodes: BTreeMap<(bool, Corner), usize> = BTreeMap::new();
    let mut faces: BTreeMap<(bool, [Corner; 3]), Vec<&str>> = BTreeMap::new();
    let mut lines = Vec::new();
    for (name, tet) in tetrahedra(full) {
        let own = name == "up";
        let ids = tet.map(|p| {
            let next = nodes.len() + 1;
            *nodes.entry((own, p)).or_insert(next)
        });
        let tag = 1 + SURFACES.len() + PARTS.iter().position(|p| *p == name).unwrap();
        lines.push(format!("4 2 {tag} {tag} {} {} {} {}", ids[0], ids[1], ids[2], ids[3]));
        for out in 0..4 {
            let mut face = [1, 2, 3].map(|n| tet[(out + n) % 4]);
            face.sort_unstable();
            faces.entry((own, face)).or_default().push(name);
        }
    }
    for ((own, face), parts) in faces.iter().filter(|f| f.1.len() == 1) {
        let Some(name) = surface(parts[0], face) else {
            continue;
        };
        let tag = 1 + SURFACES.iter().position(|s| *s == name).unwrap();
        let ids = face.map(|p| nodes[&(*own, p)]);
        lines.push(format!("2 2 {tag} {tag} {} {} {}", ids[0], ids[1], ids[2]));
    }
    let mut s = "$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n8\n".to_string();
    for (n, name) in SURFACES.iter().chain(&PARTS).enumerate() {
        let dimension = if n < SURFACES.len() { 2 } else { 3 };
        writeln!(s, "{dimension} {} \"{name}\"", n + 1).unwrap();
    }
    let mut places: Vec<(usize, Corner)> = nodes.iter().map(|((_, p), id)| (*id, *p)).collect();
    places.sort_unstable();
    writeln!(s, "$EndPhysicalNames\n$Nodes\n{}", places.len()).unwrap();
    for (id, p) in places {
        let [x, y, z] = p.map(|c| c as f64 * S);
        writeln!(s, "{id} {x:?} {y:?} {z:?}").unwrap();
    }
    writeln!(s, "$EndNodes\n$Elements\n{}", lines.len()).unwrap();
    for (n, l) in lines.iter().enumerate() {
        writeln!(s, "{} {l}", n + 1).unwrap();
    }
    s += "$EndElements\n";
    std::fs::write(path, s).unwrap();
}

// ------------------------------------------------------------------------------------------------------------- the case

const CONTACTS: &str = "[contacts.joint]\nsurfaces = [\"up_bottom\", \"low_top\"]\ninterference = 1.0e-7\n\n\
                        [contacts.head]\nsurfaces = [\"head_under\", \"up_top\"]\ninterference = 1.0e-7\n\n";
const SOLVER: &str = "[contact_solver]\ntolerance = 1.0e-12\n\n";
const CONDENSED: &str = "[contact_solver]\ntolerance = 1.0e-12\ncondense = \"on\"\n\n";
const TIES: &str = "[ties.joint]\nmethod = \"node_to_surface\"\nsurfaces = [\"up_bottom\", \"low_top\"]\n\n\
                    [ties.head]\nmethod = \"node_to_surface\"\nsurfaces = [\"head_under\", \"up_top\"]\n\n";
const PUSH: &str = "[loads.push]\nkind = \"traction\"\nset = \"up_side\"\ntraction = [4.0e6, 0.0, -2.0e6]\n\n";
const FATIGUE: &str = "[fatigue]\nfrequency = 1.0\nfatigue_strength = 9.0e8\nfatigue_exponent = -0.09\n\
                       ultimate_strength = 1.2e9\ndesign_life = 1.0e6\nfields = true\n\n[fatigue.states]\n\
                       loaded = [\"push\", \"temperature\"]\nrest = []\n\n";
const ALONG: [f64; 3] = [0.0, 1.0, 0.0];

/// The nodes of the plane `at` across the axis `c`.
fn plane(name: &str, c: usize, at: f64) -> String {
    let (mut low, mut high) = ([-9.0; 3], [9.0; 3]);
    (low[c], high[c]) = (at - 1e-6, at + 1e-6);
    format!("[node_sets.{name}]\nbox_min = {low:?}\nbox_max = {high:?}\n\n")
}

fn held(name: &str, component: &str, value: f64) -> String {
    format!("[constraints.{name}]\nset = \"{name}\"\ncomponents = [\"{component}\"]\nvalue = {value:?}\n\n")
}

fn flat(set: &str, direction: [f64; 3], force: f64) -> String {
    format!("[flat_faces.cut]\nset = \"{set}\"\ndirection = {direction:?}\nforce = {force:?}\n\n")
}

fn free() -> String {
    flat("cut", ALONG, 0.0)
}

/// The mesh, three planes held, the plane `cut` at `end`, the materials with their tables, the bolt with `force`, and the
/// temperature `kelvin`.
fn case(end: f64, force: f64, kelvin: f64) -> String {
    let mut s = "[mesh]\nsource = \"file\"\nfile = \"bolt.msh\"\nquadratic = true\n\n".to_string();
    s += &(plane("x0", 0, 0.0) + &plane("y0", 1, 0.0) + &plane("z0", 2, 0.0) + &plane("cut", 1, end));
    s += &(held("x0", "x", 0.0) + &held("y0", "y", 0.0) + &held("z0", "z", 0.0));
    s += &format!("[temperature]\nreference = 300.0\nuniform = {kelvin:?}\n\n");
    for (name, e, growth) in [("low", 7e10, 2.3e-5), ("up", 7e10, 2.3e-5), ("bolt", 2e11, 1.2e-5)] {
        s += &format!(
            "[materials.{name}]\nelement_set = \"{name}\"\nyoungs_modulus = {e:?}\npoisson_ratio = 0.3\n\n\
             [temperature.materials.{name}]\ntemperatures = [300.0, 600.0]\nyoungs_modulus = [{e:?}, {:?}]\n\
             expansion = [{growth:?}, {:?}]\n\n",
            0.8 * e,
            1.1 * growth
        );
    }
    s + &format!(
        "[preloads.p]\nelement_set = \"bolt\"\norigin = [0.0, 0.0, {:?}]\nnormal = [0.0, 0.0, 1.0]\nforce = {force:?}\n\n",
        3.0 * S
    )
}

fn half() -> String {
    case(PLANE, PRELOAD, HOT)
}

fn scratch(tag: &str, full: bool) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1692").join(tag);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("out")).unwrap();
    write_msh(&dir.join("bolt.msh"), full);
    dir
}

struct Done {
    report: Value,
    arrays: BTreeMap<String, Vec<f64>>,
    nodes: Vec<[f64; 3]>,
}

fn run_in(dir: &Path, text: &str) -> Result<Done, Vec<Diagnostic>> {
    let (case, out) = (dir.join("case.toml"), dir.join("out"));
    std::fs::write(&case, format!("{text}[output]\nvtu = \"r.vtu\"\nreport = \"r.json\"\n")).unwrap();
    let (report, nodes) = match run_solid_case_any(&case, Some(&out))? {
        CaseRun::Solid(r) => (r.report.clone(), r.setup.model.mesh().nodes().to_vec()),
        CaseRun::Part2(r) => (r.report.clone(), r.setup.model.mesh().nodes().to_vec()),
        _ => panic!("another run"),
    };
    let vtu = std::fs::read_to_string(out.join("r.vtu")).unwrap();
    let block = &vtu[vtu.find("<PointData>").unwrap()..vtu.find("</PointData>").unwrap()];
    let array = |e: &str| {
        let (head, rest) = e.split_once('>').unwrap();
        let name = head.split("Name=\"").nth(1).unwrap().split('"').next().unwrap();
        let values = rest.split("</DataArray>").next().unwrap().split_whitespace();
        (name.to_string(), values.map(|x| x.parse().unwrap()).collect())
    };
    Ok(Done {
        report,
        arrays: block.split("<DataArray").skip(1).map(array).collect(),
        nodes,
    })
}

fn run(tag: &str, text: &str) -> Done {
    let d = run_in(&scratch(tag, false), text).unwrap_or_else(|d| panic!("{tag}: {d:?}\n{text}"));
    println!("{tag}: {} {}", d.report["flat_faces"], d.report["preloads"]);
    d
}

/// What the check and the run refuse of `text`.
fn both(tag: &str, text: &str) -> (Vec<Diagnostic>, Vec<Diagnostic>) {
    let dir = scratch(tag, false);
    let run = run_in(&dir, text).err().unwrap_or_else(|| panic!("{tag}: taken"));
    let text = std::fs::read_to_string(dir.join("case.toml")).unwrap();
    let check = SolidCase::parse_toml_in(&text, &dir).and_then(|c| c.build().map(|_| ()));
    (check.unwrap_err(), run)
}

fn number(v: &Value) -> f64 {
    v.as_f64().unwrap_or_else(|| panic!("not a number: {v}"))
}

fn at_most(name: &str, value: f64, limit: f64) {
    println!("{name}: {value:e} (limit {limit:e})");
    assert!(value <= limit, "{name}: {value:e} above {limit:e}");
}

fn largest(v: &[f64]) -> f64 {
    v.iter().fold(0.0, |a, x| a.max(x.abs()))
}

/// The largest difference over the largest value of `want`; infinite for what is no number.
fn off(got: &[f64], want: &[f64]) -> f64 {
    assert_eq!(got.len(), want.len());
    let far = got.iter().zip(want).map(|(a, b)| (a - b).abs());
    far.fold(0.0, |m, d| if d.is_nan() { f64::INFINITY } else { d.max(m) }) / largest(want)
}

fn relative(got: f64, want: f64) -> f64 {
    ((got - want) / want).abs()
}

impl Done {
    fn face(&self, key: &str) -> f64 {
        number(&self.report["flat_faces"]["cut"][key])
    }

    fn bolt(&self, key: &str) -> f64 {
        number(&self.report["preloads"]["p"][key])
    }

    /// The force that holds the plane `cut`.
    fn on_plane(&self) -> f64 {
        number(&self.report["reactions"]["cut"][1])
    }
}

/// The arrays `keys` of the free run against the interpolation to no force between two with the plane held at `ends`.
fn interpolated(name: &str, keys: &[&str], free: &Done, runs: [&Done; 2], ends: [f64; 2], limit: f64) {
    let [a, b] = runs.map(Done::on_plane);
    let share = -a / (b - a);
    let growth = ends[0] + share * (ends[1] - ends[0]);
    println!("{name}: forces {a} and {b} N at {ends:?} m, growth {growth:e} m");
    at_most(
        &format!("{name} growth"),
        relative(free.face("displacement"), growth),
        limit,
    );
    for &key in keys {
        let two = runs[0].arrays[key].iter().zip(&runs[1].arrays[key]);
        let want: Vec<f64> = two.map(|(x, y)| x + share * (y - x)).collect();
        at_most(&format!("{name} {key}"), off(&free.arrays[key], &want), limit);
    }
}

/// The preload with which a run whose plane is held shortens the bolt as much as `free` did. A held plane stays at 0 while
/// the bolt is tightened, a free one grows then too, so the same preload locks another length. `held` runs with a preload.
fn same_length(name: &str, free: &Done, held: impl Fn(f64) -> Done, limit: f64) -> f64 {
    let want = free.bolt("shortening");
    let [one, two] = [PRELOAD, 1.001 * PRELOAD].map(|f| (f, held(f).bolt("shortening")));
    let force = one.0 + (two.0 - one.0) * (want - one.1) / (two.1 - one.1);
    println!(
        "{name}: lengths {} and {}, that of the free run {want} at {force} N",
        one.1, two.1
    );
    at_most(
        &format!("{name} length"),
        relative(held(force).bolt("shortening"), want),
        limit,
    );
    force
}

/// The free run against one with the plane held at the growth found and the bolt locked at the same length.
fn held_there(name: &str, free: &Done, same: &Done, limit: f64) {
    at_most(
        &format!("{name} force on the plane"),
        same.on_plane().abs() / PRELOAD,
        limit,
    );
    at_most(
        &format!("{name} force of the bolt"),
        relative(same.bolt("force"), free.bolt("force")),
        limit,
    );
    for key in ["displacement", "stress"] {
        at_most(
            &format!("{name} {key}"),
            off(&same.arrays[key], &free.arrays[key]),
            limit,
        );
    }
}

// ------------------------------------------------------------------------------------------ A, B, C: the clamped plates

#[test]
fn a_b_the_free_plane_with_contact() {
    let start = half() + CONTACTS + PUSH;
    let found = run("a", &(start.clone() + SOLVER + &free()));
    at_most("A2 force on the plane", found.face("force").abs() / PRELOAD, 1e-6);
    at_most("A2 preload", relative(found.bolt("preload"), PRELOAD), 1e-6);
    let growth = found.face("displacement");
    let hold = |tag: &str, v: f64, force: f64| {
        let text = case(PLANE, force, HOT) + CONTACTS + PUSH + SOLVER + &held("cut", "y", v);
        run(tag, &text)
    };
    let force = same_length("A", &found, |f| hold("a_length", growth, f), 1e-7);
    held_there("A4", &found, &hold("a_same", growth, force), 1e-6);
    let ends = [0.99 * growth, 1.01 * growth];
    let runs = [hold("a_less", ends[0], force), hold("a_more", ends[1], force)];
    interpolated(
        "A",
        &["displacement", "stress"],
        &found,
        [&runs[0], &runs[1]],
        ends,
        1e-5,
    );
    let stiff = hold("a_held", 0.0, PRELOAD).on_plane().abs() / PRELOAD;
    println!("A3 the plane held at 0 takes {stiff} of the preload");
    assert!(stiff > 0.1);

    let other = run("b", &(start + CONDENSED + &free()));
    let key = "displacement";
    at_most("B displacement", off(&other.arrays[key], &found.arrays[key]), 1e-6);
    at_most(
        "B force of the bolt",
        relative(other.bolt("force"), found.bolt("force")),
        1e-6,
    );
    at_most("B force on the plane", other.face("force").abs() / PRELOAD, 1e-6);
}

#[test]
fn c_the_full_bolt() {
    let more = CONTACTS.to_string() + SOLVER + PUSH + &free();
    let one = run("c_half", &(half() + &more));
    let text = case(2.0 * PLANE, 2.0 * PRELOAD, HOT) + &more;
    let two = run_in(&scratch("c_full", true), &text).unwrap_or_else(|d| panic!("{d:?}"));
    // the displacements at a place: one, or those of two bodies or of the two sides of the section, the lower one first
    let by_place = |d: &Done| {
        let u = &d.arrays["displacement"];
        let mut out: BTreeMap<[i64; 3], Vec<[f64; 3]>> = BTreeMap::new();
        for (n, p) in d.nodes.iter().enumerate() {
            let place = p.map(|c| (c / S * 1e6).round() as i64);
            out.entry(place)
                .or_default()
                .push([u[3 * n], u[3 * n + 1], u[3 * n + 2]]);
        }
        out.values_mut()
            .for_each(|all| all.sort_by(|a, b| a[2].total_cmp(&b[2])));
        out
    };
    let (mine, all) = (by_place(&one), by_place(&two));
    let got: Vec<f64> = mine.values().flatten().flatten().copied().collect();
    let want: Vec<f64> = mine.keys().flat_map(|p| &all[p]).flatten().copied().collect();
    at_most("C displacement", off(&got, &want), 1e-6);
    at_most(
        "C force of the bolt",
        relative(one.bolt("force"), 0.5 * two.bolt("force")),
        1e-6,
    );
    let growth = 0.5 * two.face("displacement");
    at_most("C growth", relative(one.face("displacement"), growth), 1e-6);
}

// ----------------------------------------------------------------------------------------- D: ties, linear all the way

#[test]
fn d_the_free_plane_with_ties() {
    let start = half() + TIES + PUSH;
    let found = run("d", &(start.clone() + &free()));
    let ends = [0.0, 1e-4];
    let hold =
        |tag: &str, v: f64, force: f64| run(tag, &(case(PLANE, force, HOT) + TIES + PUSH + &held("cut", "y", v)));
    let force = same_length("D", &found, |f| hold("d_length", 0.0, f), 1e-9);
    let runs = [hold("d_0", ends[0], force), hold("d_1", ends[1], force)];
    interpolated("D", &["displacement"], &found, [&runs[0], &runs[1]], ends, 1e-9);
    // where two materials share a node the file has the stress of the one with more there, which is no straight line
    let growth = found.face("displacement");
    held_there("D4", &found, &hold("d_same", growth, force), 1e-9);
    let size = runs[0].on_plane().abs();
    at_most("D force on the plane", found.face("force").abs() / size, 1e-9);
    // D2: a preload has a factor of its own
    let (check, run) = both("d_cg", &(start + &free() + "[solver]\nmethod = \"cg\"\n\n"));
    println!("D2 {check:?}");
    assert_eq!(check[0], run[0]);
    assert!(check[0].message.contains("[solver]"), "{:?}", check[0]);
}

/// One row `d . u = value` for every node of `set`.
fn rows(model: &mut SolidModel, set: &str, d: [f64; 3], value: f64) {
    for n in model.mesh().node_set(set).unwrap().to_vec() {
        let own = (0..3).filter(|&c| d[c] != 0.0);
        let terms = own.map(|c| LinearTerm::new(n, c, d[c])).collect();
        model.add_constraint(Constraint::linear(terms, value)).unwrap();
    }
}

fn built(tag: &str, text: &str) -> SolidModel {
    let dir = scratch(tag, false);
    let case = SolidCase::parse_toml_in(text, &dir).unwrap_or_else(|d| panic!("{d:?}"));
    case.build().unwrap_or_else(|d| panic!("{d:?}")).model
}

fn section(model: &SolidModel) -> Section {
    Section::plane(model.mesh(), "bolt", [0.0, 0.0, 3.0 * S], [0.0, 0.0, 1.0]).unwrap()
}

/// The shared motion against rows with a given one, for a direction along the axis and an oblique one.
#[test]
fn d3_rows_with_the_displacement_found() {
    let start = half() + TIES + PUSH;
    let mut options = StaticOptions::default();
    options.solver = StaticSolver::SupernodalDirect;
    let solved = |model: &SolidModel| {
        let own = Preload {
            section: section(model),
            force: PRELOAD,
        };
        let run = |m: &SolidModel, f: &[_]| solve_static_report(m, &[], f, &options).map(|r| r.0);
        preload::solve(model, &[own], run, |r| r).unwrap()
    };
    let root = 0.5f64.sqrt();
    for (tag, d) in [("d3_axis", ALONG), ("d3_oblique", [root, root, 0.0])] {
        let shared = solved(&built(tag, &(start.clone() + &flat("cut", d, 0.0))));
        // each of the two solves against the same one with the motion found in it given; the set has the nodes of both sides
        let plain = built(tag, &start);
        let set = shared.model.mesh().node_set("cut").unwrap();
        for (step, found) in [("tightening", &shared.tightened), ("service", &shared.service)] {
            let along = |n: &usize| {
                let v = found.displacement(*n);
                d[0] * v[0] + d[1] * v[1] + d[2] * v[2]
            };
            let all: Vec<f64> = set.iter().map(along).collect();
            at_most(
                &format!("{tag} {step} one motion"),
                off(&all, &vec![all[0]; all.len()]),
                1e-9,
            );
            let mut model = plain.clone();
            rows(&mut model, "cut", d, all[0]);
            let cut = CutModel::new(&model, &[section(&model)]).unwrap();
            let (model, pull) = match step {
                "tightening" => (cut.tightening(), cut.pull(&[PRELOAD])),
                _ => (cut.locked(&[shared.sections[0].shortening]), Vec::new()),
            };
            let given = solve_static_report(&model, &[], &pull, &options).unwrap().0;
            let (got, want) = (found.displacement_values(), given.displacement_values());
            at_most(&format!("{tag} {step}"), off(got, want), 1e-9);
            let force = cut.forces(&given).unwrap()[0];
            let told = shared.sections[0];
            let told = if step == "tightening" {
                told.preload - PRELOAD
            } else {
                told.force
            };
            at_most(&format!("{tag} {step} force"), (force - told).abs() / PRELOAD, 1e-9);
        }
        at_most(
            &format!("{tag} preload"),
            relative(shared.sections[0].preload, PRELOAD),
            1e-9,
        );
    }
}

// ------------------------------------------------------------------------------------------ E, F: states and a force

#[test]
fn e_each_state_is_its_own_static_case() {
    let more = CONTACTS.to_string() + SOLVER + &free();
    let d = run("e", &(half() + &more + PUSH + FATIGUE));
    let alone = [
        ("loaded", half() + &more + PUSH),
        ("rest", case(PLANE, PRELOAD, 300.0) + &more),
    ];
    for (k, (name, text)) in alone.iter().enumerate() {
        let own = run(&format!("e_{name}"), text);
        let state = &d.report["states"][k];
        assert_eq!(state["name"], *name);
        let got = &d.arrays[&format!("displacement_{name}")];
        at_most(
            &format!("E {name} displacement"),
            off(got, &own.arrays["displacement"]),
            1e-6,
        );
        let force = number(&state["preloads"]["p"]["force"]);
        let apart = (force - own.bolt("force")).abs() / PRELOAD;
        at_most(&format!("E {name} force of the bolt"), apart, 1e-6);
        let on = number(&state["flat_faces"]["cut"]["force"]);
        at_most(&format!("E {name} force on the plane"), on.abs() / PRELOAD, 1e-6);
    }
}

#[test]
fn f_a_force_on_the_plane() {
    let force = -500.0;
    let text = half() + CONTACTS + SOLVER + PUSH + &flat("cut", ALONG, force);
    let d = run("f", &text);
    at_most("F force", relative(d.face("force"), force), 1e-6);
    at_most("F preload", relative(d.bolt("preload"), PRELOAD), 1e-6);
}

// ------------------------------------------------------------------------------------------------- G, H: what is said

#[test]
fn g_a_direction_that_opens_with_the_section() {
    // the nodes of the plane near the section, away from the held bottom
    let band = format!(
        "[node_sets.band]\nbox_min = [-1.0, {:?}, {:?}]\nbox_max = [1.0, {:?}, {:?}]\n\n",
        PLANE - 1e-6,
        2.9 * S,
        PLANE + 1e-6,
        3.1 * S
    );
    let start = half() + CONTACTS + &band;
    for (tag, d, angle) in [
        ("g_along", [0.0, 0.0, 1.0], "90.000 degrees"),
        ("g_oblique", [0.0, 1.0, 1.0], "45.000 degrees"),
    ] {
        let (check, run) = both(tag, &(start.clone() + &flat("band", d, 0.0)));
        println!("G {check:?}");
        assert_eq!(check[0], run[0], "the run says another");
        assert_eq!(check[0].path, "preloads.p");
        assert!(check[0].message.contains(angle), "{}", check[0].message);
        // the library, for a row of another origin
        let mut model = built(tag, &start);
        rows(&mut model, "band", d, 0.0);
        let own = section(&model);
        let said = CutModel::new(&model, &[own]).unwrap_err().to_string();
        assert!(said.contains(angle), "{said}");
    }
    // the same rows across the normal are taken
    let mut model = built("g_across", &start);
    rows(&mut model, "band", ALONG, 0.0);
    let own = section(&model);
    let on: BTreeSet<usize> = own.nodes().iter().copied().collect();
    let band = model.mesh().node_set("band").unwrap();
    assert!(
        band.iter().any(|n| on.contains(n)),
        "no node of the section in the band"
    );
    CutModel::new(&model, &[own]).unwrap();
}

/// Two tied blocks on one face, with cells that do not match: both end there, or the lower one goes on behind it.
#[test]
fn h_the_force_beside_a_tie_that_ends_at_the_face() {
    let body = |name: &str, y: f64, long: f64, n: [usize; 3]| {
        format!("[bodies.{name}]\norigin = [0.0, {y:?}, 0.0]\nlengths = [{long:?}, 0.1, 0.1]\ndivisions = {n:?}\n\n")
    };
    let (given, load) = (3e4, 2e6 * 0.01);
    let mut without = Vec::new();
    for (place, long) in [("both", 0.4), ("one", 0.5)] {
        let mut start = body("a", 0.0, long, [4, 2, 2]) + &body("b", 0.1, 0.4, [5, 2, 3]);
        start += &(plane("x0", 0, 0.0) + &plane("y0", 1, 0.0) + &plane("z0", 2, 0.0) + &plane("cut", 0, 0.4));
        start += &(held("x0", "x", 0.0) + &held("y0", "y", 0.0) + &held("z0", "z", 0.0));
        for (name, growth) in [("a", 1e-5), ("b", 2e-5)] {
            start += &format!(
                "[materials.{name}]\nelement_set = \"{name}.all\"\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\n\
                 expansion = {growth:?}\n\n"
            );
        }
        start += "[temperature]\nreference = 300.0\nuniform = 400.0\n\n[loads.pull]\nkind = \"traction\"\n\
                  set = \"b.xmax\"\ntraction = [2.0e6, 0.0, 0.0]\n\n";
        for method in ["mortar", "node_to_surface"] {
            let tie = format!("[ties.t]\nmethod = \"{method}\"\nsurfaces = [\"b.ymin\", \"a.ymax\"]\n\n");
            let tag = format!("h_{place}_{method}");
            let d = run(&tag, &(start.clone() + &tie + &flat("cut", [1.0, 0.0, 0.0], given)));
            let told = &d.report["flat_faces"]["cut"];
            let force = if told["force"].is_null() {
                assert!(told["force_why"].as_str().unwrap().contains("tie"), "{told}");
                without.push(tag.clone());
                &told["force_with_ties"]
            } else {
                assert!(told.get("force_why").is_none(), "{told}");
                &told["force"]
            };
            // the constraints of the ties and of the face add up to nothing over the whole body
            let balance = -load - number(&d.report["reactions"]["total"][0]);
            println!("H {tag}: {force} N, by the balance {balance} N");
            at_most(&format!("H {tag}"), (number(force) - balance).abs() / load, 1e-9);
        }
    }
    println!("H without a number of its own: {without:?}");
    for tag in ["h_both_mortar", "h_one_node_to_surface"] {
        assert!(without.iter().any(|w| w == tag), "{tag}");
    }
}

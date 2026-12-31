//! F-1679 (ADR 1763): what a run ends with before its first solve is said when the case is built. Boxes with one fault each,
//! in the check and in the run (E), several faults at once (D), a second surface larger than the first (F) and the default
//! tolerance written out (G), and flat faces of ten-node cells of two sizes whose edges miss each other (I). Every message is
//! printed.

use rcfd_api::case::Diagnostic;
use rcfd_api::solid_case::{run_solid_case_any, SolidCase};
use std::path::{Path, PathBuf};

const CONTACT: &str = "[contacts.c]\nsurfaces = [\"low.ymax\", \"up.ymin\"]\ninterference = 1.0e-6\n\n";
const PUSH: &str = "[loads.push]\nkind = \"traction\"\nset = \"low.xmax\"\ntraction = [3.0e6, 0.0, 0.0]\n\n";
const JOINT: &str = "[temperature.contacts.j]\nsurfaces = [\"low.ymax\", \"up.ymin\"]\nresistance = 1.0e-4\n";
const SCREW: &str = "[preloads.p]\nelement_set = \"low.all\"\norigin = [0.2, 0.0, 0.0]\nnormal = [1.0, 0.0, 0.0]\n\
                     force = 2.0e4\n\n[constraints.end]\nset = \"low.xmax\"\ncomponents = [\"x\"]\n\n";
const STATES: &str = "[fatigue]\nfrequency = 1.0\nfatigue_strength = 9.0e8\nfatigue_exponent = -0.09\n\
                      ultimate_strength = 1.2e9\ndesign_life = 1.0e6\n\n[fatigue.states]\nloaded = [\"push\"]\nrest = []\n\n";
/// Given temperatures of the two bodies.
const ENDS: [(&str, f64); 2] = [("low.xmin", 350.0), ("up.xmax", 380.0)];

fn body(name: &str, y: f64, length: f64) -> String {
    format!(
        "[bodies.{name}]\nelement = \"tet4\"\norigin = [0.0, {y:?}, 0.0]\nlengths = [{length:?}, 0.05, 0.1]\n\
         divisions = [6, 3, 4]\n\n"
    )
}

fn material(name: &str, set: &str) -> String {
    format!("[materials.{name}]\nelement_set = \"{set}\"\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\n\n")
}

/// Two boxes one over the other, `gap` apart, the upper one `length` long, held at three planes and at the top.
fn boxes(gap: f64, length: f64) -> String {
    let plane = |name: &str, axis: usize, at: f64| {
        let (mut low, mut high) = ([-9.0; 3], [9.0; 3]);
        (low[axis], high[axis]) = (at - 1e-5, at + 1e-5);
        let c = ["x", "y", "z"][axis];
        format!(
            "[node_sets.{name}]\nbox_min = {low:?}\nbox_max = {high:?}\n\n[constraints.{name}]\nset = \"{name}\"\n\
             components = [\"{c}\"]\n\n"
        )
    };
    body("low", 0.0, 0.4)
        + &body("up", 0.05 + gap, length)
        + &plane("left", 0, 0.0)
        + &plane("bottom", 1, 0.0)
        + &plane("side", 2, 0.0)
        + &plane("top", 1, 0.1 + gap)
        + &material("one", "low.all")
        + &material("two", "up.all")
}

/// The heat with the given temperatures `ends` and the tables `contacts`.
fn heat(ends: &[(&str, f64)], contacts: &str) -> String {
    let of = |m| format!("[temperature.materials.{m}]\nexpansion = [1.2e-5]\nconductivity = [40.0]\n\n");
    let given = ends.iter().enumerate().map(|(k, (surface, t))| {
        format!("[temperature.boundaries.b{k}]\nsurface = \"{surface}\"\ntemperature = {t:?}\n\n")
    });
    let given: String = given.collect();
    format!(
        "[temperature]\nreference = 300.0\n\n{}{}{given}{contacts}\n",
        of("one"),
        of("two")
    )
}

/// A third box over the two, tied to the upper one, also `back`: each node then depends on itself.
fn third(back: bool) -> String {
    let tie = |name, a, b| format!("[ties.{name}]\nsurfaces = [\"{a}\", \"{b}\"]\nmethod = \"node_to_surface\"\n\n");
    let second = if back {
        tie("b", "up.ymax", "far.ymin")
    } else {
        String::new()
    };
    body("far", 0.1, 0.4) + &tie("a", "far.ymin", "up.ymax") + &second
}

type Said<T> = Result<T, Vec<Diagnostic>>;

/// The check of `text` and its run, whose result file comes back.
fn both(tag: &str, text: &str) -> (Said<()>, Said<String>) {
    let dir: PathBuf = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1679").join(tag);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("out")).unwrap();
    let text = format!("{text}[output]\nvtu = \"r.vtu\"\nreport = \"r.json\"\n");
    let case = dir.join("case.toml");
    std::fs::write(&case, &text).unwrap();
    let check = SolidCase::parse_toml_in(&text, &dir).and_then(|c| c.build().map(|_| ()));
    let run = run_solid_case_any(&case, Some(&dir.join("out")));
    let read = |_| std::fs::read_to_string(dir.join("out").join("r.vtu")).unwrap();
    (check, run.map(read))
}

#[test]
fn e_what_the_run_refuses_the_check_refuses() {
    let far = boxes(2.5e-3, 0.4) + &CONTACT.replace("1.0e-6", "3.0e-3") + PUSH;
    let near = boxes(0.0, 0.4) + CONTACT + PUSH;
    let bare = boxes(0.0, 0.4) + PUSH;
    let shared = JOINT.replace(".j]", ".k]").replace("up.ymin", "low.xmax");
    let crossed = [ENDS[0], ENDS[1], ("low.zmin", 400.0)];
    let twice = material("three", "low.all");
    let value = "[constraints.other]\nset = \"left\"\ncomponents = [\"x\"]\nvalue = 1.0e-4\n\n";
    let good = heat(&ENDS, JOINT);
    let steel = material("four", "far.all");
    let rows: Vec<(&str, String, &str, &str)> = vec![
        ("apart", far + &good, "temperature.contacts.j", "is farther than"),
        (
            "shared",
            near.clone() + &heat(&ENDS, &format!("{JOINT}\n{shared}")),
            "temperature",
            "temperature.contacts.k: node",
        ),
        (
            "two_levels",
            near.clone() + &heat(&crossed, JOINT),
            "temperature",
            "temperature.boundaries.b2: node",
        ),
        (
            "no_level",
            near.clone() + &heat(&ENDS[..1], ""),
            "temperature",
            "its level is free",
        ),
        (
            "two_materials",
            near.clone() + &twice,
            "materials",
            "has a material from",
        ),
        (
            "no_material",
            bare.clone() + &third(false),
            "materials",
            "has no material",
        ),
        ("chain", bare.clone() + &third(true) + &steel, "ties", "closes a chain"),
        (
            "chain_and_contact",
            near + &third(true) + &steel,
            "contacts",
            "closes a chain",
        ),
        (
            "two_values",
            bare + &third(false) + &steel + value,
            "ties",
            "prescribed twice",
        ),
    ];
    let mut quiet = Vec::new();
    for (name, text, path, words) in rows {
        // the linear equations with the sections cut and locked are others
        for (kind, more) in [("static", ""), ("states", STATES), ("preload", SCREW)] {
            let tag = format!("{name}_{kind}");
            let warm = more.replace("[\"push\"]", "[\"push\", \"temperature\"]");
            let more = if text.contains("[temperature]") {
                warm.as_str()
            } else {
                more
            };
            let (check, run) = both(&tag, &format!("{text}{more}"));
            let (Err(check), Err(run)) = (check, run) else {
                quiet.push(tag);
                continue;
            };
            println!("E {tag}: {check:?}");
            let first = &check[0];
            assert!(first.path == path && first.message.contains(words), "{tag}: {first:?}");
            assert_eq!(*first, run[0], "{tag}: the run says another");
        }
    }
    assert!(quiet.is_empty(), "taken: {quiet:?}");
}

#[test]
fn d_all_faults_at_once() {
    let more = JOINT.replace(".j]", ".k]").replace("low.ymax", "low.ymin");
    let crossed = [ENDS[0], ENDS[1], ("low.zmin", 400.0)];
    let text = boxes(2.5e-3, 0.4)
        + &CONTACT.replace("1.0e-6", "3.0e-3")
        + PUSH
        + &material("three", "low.all")
        + &heat(&crossed, &format!("{JOINT}\n{more}")).replace(
            "[temperature.boundaries.b0]",
            "[temperature.materials.three]\nconductivity = [40.0]\n\n[temperature.boundaries.b0]",
        );
    let said = both("d", &text).0.unwrap_err();
    println!("D {said:?}");
    let paths: Vec<&str> = said.iter().map(|d| d.path.as_str()).collect();
    for path in [
        "materials",
        "temperature.contacts.j",
        "temperature.contacts.k",
        "temperature",
    ] {
        assert!(paths.contains(&path), "no {path} in {paths:?}");
    }
    let named = |d: &&Diagnostic| d.message.starts_with("temperature.boundaries.b2: ");
    assert!(said.iter().any(|d| named(&d)), "{said:?}");
}

#[test]
fn f_g_the_larger_second_surface_and_the_default() {
    let with = |joint: &str| boxes(0.0, 0.6) + CONTACT + PUSH + &heat(&ENDS, joint);
    let (check, run) = both("f", &with(JOINT));
    assert!(check.is_ok(), "{check:?}");
    let usual = run.unwrap();
    let turned = JOINT.replace("[\"low.ymax\", \"up.ymin\"]", "[\"up.ymin\", \"low.ymax\"]");
    let said = both("f_turned", &with(&turned)).0.unwrap_err();
    println!("F {said:?}");
    assert!(said[0].message.contains("give the smaller surface first"), "{said:?}");
    // the triangles of the larger surface: half of 0.1 by 0.025
    let own = 0.05 * (0.5f64 * 0.1 * 0.025).sqrt();
    let given = both("g", &with(&format!("{JOINT}tolerance = {own:?}\n"))).1.unwrap();
    assert!(usual == given, "G: the default written out gives another file");
    let bad = both("g_zero", &with(&format!("{JOINT}tolerance = 0.0\n")))
        .0
        .unwrap_err();
    assert!(bad[0].path == "temperature.contacts.j.tolerance", "{bad:?}");
}

#[test]
fn i_edges_that_miss_each_other() {
    let length = 0.394;
    // 6 mm of the lower face have nothing over them; its cells are a quarter as long as those of the upper one
    let start = boxes(0.0, length)
        .replace("tet4", "tet10")
        .replacen("[6, 3, 4]", "[24, 2, 4]", 1)
        .replacen("[6, 3, 4]", "[6, 2, 3]", 1);
    let with = |joint: &str| start.clone() + CONTACT + PUSH + &heat(&ENDS, joint);
    let (check, run) = both("i", &with(JOINT));
    let (check, run) = (check.unwrap_err(), run.unwrap_err());
    println!("I {check:?}");
    assert_eq!(check[0], run[0], "the run says another");
    assert_eq!(check[0].path, "temperature.contacts.j");
    let said = &check[0].message;
    assert!(said.contains("'low.ymax'") && said.contains("'up.ymin'") && said.contains("`tolerance`"));
    let between = |a: &str, b: &str| {
        said.split(a)
            .nth(1)
            .and_then(|s| s.split(b).next())
            .unwrap()
            .to_string()
    };
    let place = between("the worst is [", "]");
    let place: Vec<f64> = place.split(',').map(|x| x.trim().parse().unwrap()).collect();
    let distance: f64 = between("m from it, at ", " m").parse().unwrap();
    // the nearest point of the upper face is on its edge, straight in x
    println!("I at {place:?}, {distance:e} m");
    assert!(
        place[0] > length && place[0] < 0.4 && (place[1] - 0.05).abs() < 1e-12,
        "{place:?}"
    );
    assert!((distance - (place[0] - length)).abs() < 1e-11, "{distance:e}");
    let given = |t: f64| both("i_given", &with(&format!("{JOINT}tolerance = {t:?}\n")));
    assert!(given(0.999 * distance).0.is_err());
    let (check, run) = given(1.001 * distance);
    assert!(check.is_ok(), "{check:?}");
    run.unwrap();
}

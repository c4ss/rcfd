//! F-1619 (ADR 1700): `[loads.<name>] kind = "surface_force"` of the solid case file, a total force on a surface set. The sum
//! of the nodal forces (A), the shares of one face (B), the same traction by hand (C), the area of a curved face (D), a bar
//! (E), every analysis against the same traction (F), the report (G), restricted sets (H), the refusals (I), what stays
//! as it was (J) and the schema (L).

use rcfd_api::solid_case::{run_solid_case_any, schema, CaseRun, SolidCase, SolidOutcome, SolidSetup};
use rcfd_api::validate_case::{validate, Input};
use rcfd_fem::builders::hex_box;
use rcfd_fem::loads::nodal_load_vector;
use rcfd_fem::{FaceRef, SolidMesh};
use rcfd_io::native_mesh::{write_file, NativeMesh};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::f64::consts::{FRAC_PI_2, PI};
use std::path::{Path, PathBuf};

const FORCE: [f64; 3] = [1.0e3, -2.0e3, 3.0e3];
const STEEL: &str = "[materials.steel]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.0\ndensity = 7850.0\n\n";
const CLAMP: &str = "[constraints.root]\nset = \"xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n";
const KINDS: [&str; 4] = ["hex8", "tet4", "tet10", "hex20"];

fn total(name: &str, set: &str, force: [f64; 3]) -> String {
    format!("[loads.{name}]\nkind = \"surface_force\"\nset = \"{set}\"\nforce = {force:?}\n\n")
}

fn by_hand(name: &str, set: &str, traction: [f64; 3]) -> String {
    format!("[loads.{name}]\nkind = \"traction\"\nset = \"{set}\"\ntraction = {traction:?}\n\n")
}

fn mesh_text(kind: &str, origin: [f64; 3], lengths: [f64; 3], divisions: [usize; 3], map: &str) -> String {
    let element = if kind == "hex20" { "hex8" } else { kind };
    let map = match (kind, map) {
        ("hex20", "") => "[mesh_map]\nkind = \"rotate_z\"\nangle = 0.0\nhex20 = true\n\n".to_string(),
        (_, "") => String::new(),
        _ => format!("[mesh_map]\nkind = \"{map}\"\nhex20 = {}\n\n", kind == "hex20"),
    };
    format!(
        "[mesh]\nelement = \"{element}\"\norigin = {origin:?}\nlengths = {lengths:?}\ndivisions = {divisions:?}\n\n{map}{STEEL}"
    )
}

/// The box 1.0 by 0.1 by 0.08; its face `xmax` has the area 0.008.
fn flat(kind: &str) -> String {
    mesh_text(kind, [0.0; 3], [1.0, 0.1, 0.08], [4, 3, 2], "")
}

/// A quarter of a ring; its face `xmax` is the cylinder of radius 2 and height 0.5.
fn curved(kind: &str, n: usize) -> String {
    mesh_text(kind, [1.0, 0.0, 0.0], [1.0, FRAC_PI_2, 0.5], [1, n, 1], "polar")
}

/// The area of `xmax` of [`curved`] by hand: chords for the linear faces, else the parabola through three points of each
/// arc, `|dx/ds|^2 = R^2 (sin^2 a + 4 (1 - cos a)^2 s^2)`, by the 3-point rules of the faces.
fn curved_area(kind: &str, n: usize, mesh: &SolidMesh) -> f64 {
    let a = PI / (4 * n) as f64;
    let speed = |s: f64| 2.0 * (a.sin().powi(2) + (2.0 * (1.0 - a.cos()) * s).powi(2)).sqrt();
    let gauss = [
        (-0.6_f64.sqrt(), 5.0 / 9.0),
        (0.0, 8.0 / 9.0),
        (0.6_f64.sqrt(), 5.0 / 9.0),
    ];
    match kind {
        "hex20" => n as f64 * 0.5 * gauss.iter().map(|&(s, w)| w * speed(s)).sum::<f64>(),
        "tet10" => {
            // the arc parameter along a triangle: from the corner that lies alone on its generator to the other two
            let face = |f: &FaceRef| {
                let nodes = mesh.face_nodes(*f);
                let phi = |k: usize| mesh.nodes()[nodes[k]][1].atan2(mesh.nodes()[nodes[k]][0]);
                let first_alone = (phi(1) - phi(2)).abs() < 1e-9;
                let mut sum = 0.0;
                for (r, wr) in gauss.map(|(x, w)| ((1.0 + x) / 2.0, w / 2.0)) {
                    for (s, ws) in gauss.map(|(x, w)| ((1.0 + x) / 2.0, w / 2.0)) {
                        let at = if first_alone { s } else { s * (1.0 - r) };
                        sum += wr * ws * s * speed(2.0 * at - 1.0);
                    }
                }
                sum
            };
            mesh.surface_set("xmax").unwrap().iter().map(face).sum()
        }
        _ => n as f64 * 0.5 * 4.0 * a.sin(),
    }
}

fn setup(text: &str) -> SolidSetup {
    let case = SolidCase::parse_toml_in(text, Path::new(".")).unwrap_or_else(|d| panic!("{d:#?}\n{text}"));
    case.build().unwrap_or_else(|d| panic!("{d:#?}\n{text}"))
}

/// The nodal forces of the model, by node.
fn nodal(s: &SolidSetup) -> Vec<[f64; 3]> {
    let f = nodal_load_vector(&s.model, &[]).unwrap();
    let dofs = s.model.dof_map();
    let at = |n: usize| [0, 1, 2].map(|c| f[dofs.equation(n, c).unwrap()]);
    (0..s.model.mesh().nodes().len()).map(at).collect()
}

fn norm(a: [f64; 3]) -> f64 {
    a.iter().map(|c| c * c).sum::<f64>().sqrt()
}

/// The error of the sum of the nodal forces over the force.
fn sum_error(s: &SolidSetup, force: [f64; 3]) -> f64 {
    let sum = [0, 1, 2].map(|c| nodal(s).iter().map(|f| f[c]).sum::<f64>() - force[c]);
    norm(sum) / norm(force)
}

fn entry<'a>(s: &'a SolidSetup, name: &str) -> &'a Value {
    &s.surface_forces.as_ref().expect("a surface force")[name]
}

#[test]
fn a_the_nodal_forces_add_up_to_the_force() {
    let mut worst = 0.0_f64;
    for kind in KINDS {
        for (what, mesh) in [
            ("flat", flat(kind)),
            ("n = 4", curved(kind, 4)),
            ("n = 8", curved(kind, 8)),
        ] {
            let e = sum_error(&setup(&(mesh + &total("bolt", "xmax", FORCE))), FORCE);
            println!("{kind}, {what}: {e:.2e}");
            worst = worst.max(e);
        }
    }
    assert!(worst <= 1e-12, "{worst:e}");
}

#[test]
fn b_the_shares_of_one_flat_face() {
    for (kind, corner, edge) in [("hex8", 0.25, 0.0), ("hex20", -1.0 / 12.0, 1.0 / 3.0)] {
        let s = setup(&(mesh_text(kind, [0.0; 3], [1.0; 3], [1, 1, 1], "") + &total("bolt", "xmax", FORCE)));
        let mesh = s.model.mesh();
        let f = nodal(&s);
        for (k, n) in mesh
            .face_nodes(mesh.surface_set("xmax").unwrap()[0])
            .into_iter()
            .enumerate()
        {
            let share = if k < 4 { corner } else { edge };
            let e = norm([0, 1, 2].map(|c| f[n][c] - share * FORCE[c])) / norm(FORCE);
            assert!(e <= 1e-12, "{kind}, node {k} of the face: {:?}", f[n]);
        }
    }
}

#[test]
fn c_it_is_the_traction_force_over_area() {
    for kind in KINDS {
        for (what, mesh, n) in [
            ("flat", flat(kind), 0),
            ("n = 4", curved(kind, 4), 4),
            ("n = 8", curved(kind, 8), 8),
        ] {
            let ours = setup(&(mesh.clone() + &total("bolt", "xmax", FORCE)));
            let area = if n == 0 {
                0.008
            } else {
                curved_area(kind, n, ours.model.mesh())
            };
            let a = nodal(&ours);
            let b = nodal(&setup(&(mesh + &by_hand("bolt", "xmax", FORCE.map(|c| c / area)))));
            let largest = b.iter().map(|&f| norm(f)).fold(0.0, f64::max);
            let differs = a.iter().zip(&b).map(|(a, b)| norm([0, 1, 2].map(|c| a[c] - b[c])));
            let e = differs.fold(0.0, f64::max) / largest;
            println!("{kind}, {what}: {e:.2e}");
            assert!(largest > 0.0 && e <= 1e-12, "{kind}, {what}: {e:e}");
        }
    }
}

#[test]
fn d_the_area_of_a_curved_face() {
    for kind in ["tet10", "hex20"] {
        for (n, limit) in [(4, 3e-5), (8, 2e-6)] {
            let s = setup(&(curved(kind, n) + &total("bolt", "xmax", FORCE)));
            let e = entry(&s, "bolt")["area"].as_f64().unwrap() / FRAC_PI_2 - 1.0;
            println!("{kind}, n = {n}: {e:.3e} (limit {limit:e})");
            assert!(e.abs() <= limit, "{kind}, n = {n}: {e:e}");
        }
    }
}

// ------------------------------------------------------------------------------------------------------------- the runs

fn folder(tag: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1619").join(tag);
    std::fs::create_dir_all(dir.join("out")).unwrap();
    dir
}

/// The report without `outputs`, the other files by name, and the run.
fn run(tag: &str, text: &str) -> (Value, BTreeMap<String, Vec<u8>>, CaseRun) {
    let dir = folder(tag);
    let case = dir.join("case.toml");
    std::fs::write(&case, text).unwrap();
    let out = dir.join("out");
    for old in std::fs::read_dir(&out).unwrap() {
        std::fs::remove_file(old.unwrap().path()).unwrap();
    }
    let r = run_solid_case_any(&case, Some(&out)).unwrap_or_else(|d| panic!("{tag}: {d:#?}\n{text}"));
    let mut files = BTreeMap::new();
    for f in std::fs::read_dir(&out).unwrap() {
        let p = f.unwrap().path();
        files.insert(
            p.file_name().unwrap().to_string_lossy().into_owned(),
            std::fs::read(&p).unwrap(),
        );
    }
    let written = files.remove("report.json").expect("a report");
    let mut report: Value = serde_json::from_slice(&written).unwrap();
    report.as_object_mut().unwrap().remove("outputs");
    (report, files, r)
}

#[test]
fn e_g_a_bar_under_a_force_and_its_report() {
    let force = [1.0e4, 0.0, 0.0];
    let text = flat("hex8") + CLAMP + &total("pull", "xmax", force);
    let (report, _, r) = run("bar", &text);
    let CaseRun::Solid(r) = r else {
        panic!("not a static run")
    };
    let SolidOutcome::Static { result, .. } = &r.outcome else {
        panic!("not a static run")
    };
    let want = 1.0e4 * 1.0 / (2.0e11 * 0.008);
    for &n in r.setup.model.mesh().node_set("xmax").unwrap() {
        let u = result.displacement(n)[0];
        assert!((u / want - 1.0).abs() <= 1e-9, "node {n}: {u:e} against {want:e}");
    }
    let got = &report["surface_forces"]["pull"];
    assert_eq!(got["set"], "xmax");
    assert!((got["area"].as_f64().unwrap() / 0.008 - 1.0).abs() <= 1e-12, "{got}");
    for (key, want) in [
        ("centre", [1.0, 0.05, 0.04]),
        ("traction", force.map(|c| c / 0.008)),
        ("resultant", force),
    ] {
        for c in 0..3 {
            let x = got[key][c].as_f64().unwrap();
            assert!((x - want[c]).abs() <= 1e-12 * norm(want), "{key}: {got}");
        }
    }
}

/// F: the case with the loads `(name, set, force)`, and the same with the tractions the build took, written out.
fn same_as_traction(tag: &str, model: &str, loads: &[(&str, &str, [f64; 3])], tables: &str) {
    let of = |text: String| format!("{model}{text}{tables}");
    let ours = of(loads.iter().map(|&(n, s, f)| total(n, s, f)).collect());
    let (mut report, files, r) = run(tag, &ours);
    let setup = match &r {
        CaseRun::Solid(r) => &r.setup,
        CaseRun::Superelements(r) => &r.setup,
        CaseRun::Reduction(r) => &r.setup,
        CaseRun::Intermediate(r) => &r.setup,
        CaseRun::Dynamic(r) => &r.setup,
        CaseRun::Nonlinear(r) => &r.setup,
        CaseRun::NlTransient(r) => &r.setup,
        CaseRun::Advanced(r) => &r.setup,
        CaseRun::Part2(r) => &r.setup,
        _ => panic!("{tag}: an analysis this test does not know"),
    };
    let hand = loads.iter().map(|&(n, s, _)| {
        let t = &entry(setup, n)["traction"];
        by_hand(n, s, [0, 1, 2].map(|c| t[c].as_f64().unwrap()))
    });
    let (want, want_files, _) = run(&format!("{tag}-hand"), &of(hand.collect()));
    let added = report.as_object_mut().unwrap().remove("surface_forces");
    let named = added.unwrap_or_else(|| panic!("{tag}: no surface_forces in the report"));
    assert_eq!(named.as_object().unwrap().len(), loads.len(), "{tag}: {named}");
    assert!(want.get("surface_forces").is_none(), "{tag}: {want}");
    assert_eq!(report, want, "{tag}");
    assert_eq!(
        files.keys().collect::<Vec<_>>(),
        want_files.keys().collect::<Vec<_>>(),
        "{tag}"
    );
    for (name, bytes) in &files {
        assert!(*bytes == want_files[name], "{tag}: {name} differs");
    }
}

fn bar(origin: f64) -> String {
    mesh_text("hex8", [origin, 0.0, 0.0], [1.0, 0.1, 0.08], [8, 1, 1], "")
}

#[test]
fn f_the_static_analyses_see_the_traction() {
    let held = bar(0.0) + CLAMP;
    let tip = [("tip", "xmax", FORCE)];
    same_as_traction("static", &held, &tip, "");
    same_as_traction(
        "buckling",
        &held,
        &[("tip", "xmax", [-1.0e5, 0.0, 0.0])],
        "[buckling]\nfactors = 2\n",
    );
    same_as_traction(
        "nonlinear",
        &held,
        &tip,
        "[nonlinear]\nsteps = 3\nresidual_tolerance = 1e-7\n",
    );
    let creep = "[creep_materials.alloy]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\ncoefficient = 1.0e-24\n\
                 stress_exponent = 3.0\ntime_exponent = 0.0\n\n";
    let time = "[time_stepping]\ntime_step = 0.1\nsteps = 2\nresidual_tolerance = 1e-7\n";
    same_as_traction("creep", &held.replace(STEEL, creep), &tip, time);
    let fatigue = "[fatigue]\nmean_loads = [\"tip\"]\nalternating_loads = [\"swing\"]\nfrequency = 10.0\n\
                   fatigue_strength = 9.0e8\nfatigue_exponent = -0.09\nmean_stress = \"goodman\"\n\
                   ultimate_strength = 6.0e8\n";
    let both = [("swing", "xmax", [0.0, 0.0, 2.0e3]), ("tip", "xmax", FORCE)];
    same_as_traction("fatigue", &held, &both, fatigue);
}

#[test]
fn f_the_dynamic_analyses_see_the_traction() {
    let held = bar(0.0) + CLAMP;
    let tip = [("tip", "xmax", FORCE)];
    same_as_traction("prestressed", &held, &tip, "[prestressed_modal]\nmodes = 2\n");
    let nonlinear = "[nonlinear]\nstudy = \"transient\"\nsteps = 3\ntime_step = 1.0e-4\nresidual_tolerance = 1e-7\n";
    same_as_traction("nl-transient", &held, &tip, nonlinear);
    same_as_traction(
        "harmonic",
        &held,
        &tip,
        "[harmonic]\nmodes = 3\nfrequencies = [100.0, 900.0]\n",
    );
    let direct = "[direct_harmonic]\nfrequencies = [100.0, 900.0]\nloss_factor = 0.02\n";
    same_as_traction("direct", &held, &tip, direct);
    same_as_traction("transient", &held, &tip, "[transient]\ntime_step = 1.0e-5\nsteps = 4\n");
    let random = "[random_vibration]\nmodes = 2\nthreads = 1\ndamping_ratio = 0.02\nexcitation = \"force\"\n\
                  spectrum_frequencies = [0.0, 9000.0]\nspectrum_values = [1.0, 1.0]\nset = \"xmax\"\n\
                  components = [\"z\"]\n";
    same_as_traction("random", &held, &tip, random);
    same_as_traction(
        "random-patterns",
        &held,
        &tip,
        &format!("{random}patterns = [\"tip\"]\n"),
    );
}

#[test]
fn f_a_reduction_and_an_attached_part_see_the_traction() {
    let held = bar(-1.0) + CLAMP;
    let reduction = "[reduction]\ninterface = \"xmax\"\nmodes = 2\nload_patterns = [\"top\"]\n";
    same_as_traction("reduction", &held, &[("top", "zmax", FORCE)], reduction);
    let part = folder("reduction").join("out/part.cms");
    for tag in ["attached", "attached-hand"] {
        std::fs::copy(&part, folder(tag).join("root.cms")).unwrap();
    }
    let attached = "[superelements.root]\nfile = \"root.cms\"\nset = \"xmin\"\n";
    same_as_traction("attached", &bar(0.0), &[("tip", "xmax", FORCE)], attached);
}

// ------------------------------------------------------------------------------------- restricted sets and refusals

/// A bar of ten elements in a mesh file, the last two of them the element set `tip`; a face of an element on `ymax` has the
/// area 0.01. The text without loads.
fn from_file(tag: &str, mesh_keys: &str) -> (PathBuf, String) {
    let dir = folder(tag);
    let mut mesh = hex_box([0.0; 3], [1.0, 0.1, 0.1], [10, 1, 1]).unwrap();
    mesh.add_element_set("tip", vec![8, 9]).unwrap();
    let native = NativeMesh {
        solid: Some(mesh),
        ..Default::default()
    };
    write_file(dir.join("bar.rcfdmesh"), &native).unwrap();
    let text = format!("[mesh]\nsource = \"file\"\nfile = \"bar.rcfdmesh\"\n{mesh_keys}\n{STEEL}{CLAMP}");
    (dir, text)
}

#[test]
fn h_the_force_acts_on_what_is_left_of_the_set() {
    let load_only = format!(
        "{}[load_only.tip]\nelement_set = \"tip\"\n",
        total("push", "xmax", FORCE)
    );
    for (keys, rest, area) in [
        ("", total("push", "ymax", FORCE), 0.1),
        ("excluded_sets = [\"tip\"]\n", total("push", "ymax", FORCE), 0.08),
        ("", load_only, 0.01),
    ] {
        let (dir, text) = from_file("restricted", keys);
        let case = SolidCase::parse_toml_in(&(text + &rest), &dir).unwrap_or_else(|d| panic!("{d:#?}"));
        let s = case.build().unwrap_or_else(|d| panic!("{d:#?}"));
        let got = entry(&s, "push")["area"].as_f64().unwrap();
        assert!((got / area - 1.0).abs() <= 1e-12, "{got} against {area}");
        let e = sum_error(&s, FORCE);
        assert!(e <= 1e-12, "{e:e}");
    }
}

/// The text is refused with a problem at `path`.
fn refused(base: &Path, text: &str, path: &str) {
    let r = SolidCase::parse_toml_in(text, base).and_then(|c| c.build());
    let d = r
        .err()
        .unwrap_or_else(|| panic!("not refused, expected {path}:\n{text}"));
    let at = |p: &str| p == path || p.strip_prefix(path).is_some_and(|rest| rest.starts_with('.'));
    assert!(d.iter().any(|d| at(&d.path)), "expected {path}: {d:#?}\n{text}");
}

#[test]
fn i_the_refusals() {
    let base = Path::new(".");
    let held = flat("hex8") + CLAMP;
    let good = total("tip", "xmax", FORCE);
    setup(&(held.clone() + &good));
    let load = |keys: &str| format!("{held}[loads.tip]\nkind = \"surface_force\"\n{keys}");
    refused(base, &load("set = \"xmax\"\n"), "loads.tip.force");
    for force in [
        "[1.0, 0.0]",
        "[inf, 0.0, 0.0]",
        "[nan, 0.0, 0.0]",
        "[\"1 kPa\", 0.0, 0.0]",
        "1.0",
    ] {
        refused(
            base,
            &load(&format!("set = \"xmax\"\nforce = {force}\n")),
            "loads.tip.force",
        );
    }
    refused(base, &load("force = [1.0, 0.0, 0.0]\n"), "loads.tip.set");
    let only_nodes = "[node_sets.some]\nbox_min = [-1.0, -1.0, -1.0]\nbox_max = [2.0, 2.0, 2.0]\n\n";
    for set in ["nowhere", "some"] {
        let text = format!("{held}{only_nodes}{}", total("tip", set, FORCE));
        refused(base, &text, "loads.tip.set");
    }
    for key in [
        "traction = [1.0, 0.0, 0.0]",
        "pressure = 1.0",
        "acceleration = [1.0, 0.0, 0.0]",
        "axis = [1.0, 0.0, 0.0]",
        "origin = [0.0, 0.0, 0.0]",
        "speed = 1.0",
    ] {
        let path = format!("loads.tip.{}", key.split(' ').next().unwrap());
        refused(base, &format!("{held}{}\n{key}\n", good.trim_end()), &path);
    }
    // the analyses without loads
    let fatigue = "[fatigue]\nmean_loads = [\"other\"]\nalternating_loads = [\"swing\"]\nfrequency = 10.0\n\
                   fatigue_strength = 9.0e8\nfatigue_exponent = -0.09\n";
    for (tables, path) in [
        ("[analysis]\ntype = \"modal\"\n", "loads.tip"),
        ("[cyclic_modal]\nharmonics = [0]\n", "loads.tip"),
        ("[rotating]\naxis = [1.0, 0.0, 0.0]\nspeeds = [1.0]\n", "loads.tip"),
        ("[harmonic]\nload = \"mode\"\nfrequencies = [1.0]\n", "loads.tip"),
        (fatigue, "loads.tip"),
        ("[random_vibration]\nexcitation = \"base\"\n", "loads"),
    ] {
        refused(base, &format!("{held}{good}{tables}"), path);
    }
    let (dir, text) = from_file("emptied", "excluded_sets = [\"tip\"]\n");
    refused(&dir, &(text + &good), "loads.tip.set");
}

#[test]
fn j_validate_case_shows_the_kind_of_the_file() {
    let text = flat("hex8") + CLAMP + &total("tip", "xmax", FORCE);
    let base = Path::new(".");
    let report = validate(&Input {
        text: &text,
        is_json: false,
        solid: true,
        base_dir: base,
        root: base,
        confine: &|_, _| Ok(()),
    });
    let errors: Vec<_> = report.diagnostics.iter().filter(|d| d["severity"] == "error").collect();
    assert!(errors.is_empty(), "{errors:#?}");
    let kind = json!({"path": "loads.tip.kind", "value": "surface_force", "source": "file"});
    assert!(report.spec.contains(&kind), "{:#?}", report.spec);
}

#[test]
fn l_the_schema_gains_the_kind_and_two_texts() {
    let mut v = schema().to_json_schema();
    v["properties"]["node_sets"]["additionalProperties"]["properties"]
        .as_object_mut()
        .unwrap()
        .remove("body");
    let p = &mut v["properties"]["loads"]["additionalProperties"]["properties"];
    assert_eq!(
        p["kind"]["enum"].as_array_mut().unwrap().pop(),
        Some(json!("surface_force"))
    );
    p["set"]["description"] = json!("A surface set (traction, pressure) or a node set (nodal_force); none for gravity");
    p["force"]["description"] = json!("kind = nodal_force: the force on each node (3 forces)");
    let digest = v.to_string().bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3)
    });
    assert_eq!(digest, 0xa68f_9a42_a7a8_7791, "{digest:#018x}");
    let text = flat("hex8") + &total("tip", "xmax", FORCE).replace("surface_force", "surface_forces");
    let d = SolidCase::parse_toml_in(&text, Path::new(".")).unwrap_err();
    let named = d
        .iter()
        .any(|d| d.path == "loads.tip.kind" && d.message.contains("surface_force"));
    assert!(named, "{d:#?}");
}

//! F-1022, ADR 0935: the region-role evaluation set (four meshes with ground-truth roles), its scorer and the
//! `guess_kind` baseline. The rows are the registered ones (C1 to C5b, N1 to N3); each prints its value and "met" or
//! "MISSED", and each test asserts at its end.

mod region_roles_support;

use rcfd_io::region_roles::{
    coverage, guess_kind_assignment, parse_assignment, parse_truth, score, Outcome, Role, Truth,
};
use region_roles_support as sup;
use std::collections::BTreeSet;
use std::f64::consts::PI;

fn row(id: &str, ok: bool, what: String) -> bool {
    println!("{id}: {what} -> {}", if ok { "met" } else { "MISSED" });
    ok
}

fn all_truths() -> Vec<Truth> {
    sup::MESHES.iter().map(|m| sup::load_truth(m)).collect()
}

fn region<'a>(t: &'a Truth, name: &str) -> Option<&'a rcfd_io::region_roles::TruthRegion> {
    t.regions.iter().find(|r| r.name == name)
}

/// C1: at least four meshes, each truth names every region of the mesh read and nothing else.
#[test]
fn eval_set_ground_truth_names_every_region() {
    let truths = all_truths();
    let mut ok = row("C1 count", truths.len() >= 4, format!("{} truth files", truths.len()));
    for t in &truths {
        let mesh = sup::read_mesh(t).expect("mesh reads");
        let (unnamed, absent) = coverage(t, &mesh);
        let filled = t
            .regions
            .iter()
            .all(|r| !r.entity.is_empty() && !r.role.kind.is_empty() && !r.role.feature.is_empty());
        ok &= row(
            "C1",
            unnamed.is_empty() && absent.is_empty() && filled,
            format!(
                "{}: {} regions, unnamed {unnamed:?}, absent {absent:?}, roles filled {filled}",
                t.mesh,
                t.regions.len()
            ),
        );
    }
    assert!(ok);
}

fn partners(t: &Truth, a: &str, b: &str, kind: &str) -> bool {
    let (Some(x), Some(y)) = (region(t, a), region(t, b)) else {
        return false;
    };
    x.role.kind == kind
        && y.role.kind == kind
        && x.role.partner.as_deref() == Some(b)
        && y.role.partner.as_deref() == Some(a)
}

fn rotate_z(p: [f64; 3], a: f64) -> [f64; 3] {
    [p[0] * a.cos() - p[1] * a.sin(), p[0] * a.sin() + p[1] * a.cos(), p[2]]
}

fn dist(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// C2a to C2d: the four required meshes. Ignored record of R1's miss of C2a (ADR 0935 amendment 3), limit intact.
#[test]
#[ignore = "known miss of C2a in R1 (ADR 0935 amendment 3): blade face centres below r = 0.10"]
fn eval_set_covers_the_four_required_meshes_known_miss() {
    let mut ok = true;

    // C2a: rotor sector
    let t = sup::load_truth("rotor_sector");
    let m = sup::read_mesh(&t).expect("rotor_sector reads");
    let pair = partners(&t, "seam_lo", "seam_hi", "periodic");
    let blade_truth = region(&t, "blade").is_some_and(|r| r.entity == "patch" && r.role.kind == "wall");
    let blade = m.patch("blade").expect("blade patch");
    let radii: Vec<f64> = blade
        .faces()
        .map(|f| {
            let c = m.face_centres()[f];
            (c[0] * c[0] + c[1] * c[1]).sqrt()
        })
        .collect();
    let in_span = !radii.is_empty() && radii.iter().all(|&r| (0.10..=0.30).contains(&r));
    let (lo, hi) = (
        m.patch("seam_lo").expect("seam_lo"),
        m.patch("seam_hi").expect("seam_hi"),
    );
    let worst = |a: f64| -> f64 {
        lo.faces()
            .map(|f| {
                let p = rotate_z(m.face_centres()[f], a);
                hi.faces()
                    .map(|g| dist(p, m.face_centres()[g]))
                    .fold(f64::INFINITY, f64::min)
            })
            .fold(0.0, f64::max)
    };
    let ang = 2.0 * PI / 5.0;
    let w = worst(ang).min(worst(-ang));
    ok &= row(
        "C2a",
        pair && blade_truth && in_span && lo.size == hi.size && w <= 1e-8 * 0.30,
        format!(
            "periodic pair in truth {pair}, blade wall in truth {blade_truth}, blade faces {} with radii in [0.10, 0.30] {in_span}, seam faces {} / {}, worst rotated distance {w:e} (limit {:e})",
            radii.len(),
            lo.size,
            hi.size,
            1e-8 * 0.30
        ),
    );

    // C2b: 360-degree rotor-stator pair
    let t = sup::load_truth("rotor_stator_360");
    let m = sup::read_mesh(&t).expect("rotor_stator_360 reads");
    let rotor_truth = region(&t, "rotor").is_some_and(|r| r.entity == "cell_zone" && r.role.kind == "rotor_zone");
    let rotor_zones = t.regions.iter().filter(|r| r.role.kind == "rotor_zone").count();
    let ifs = partners(&t, "rotor_interface", "stator_interface", "interface");
    let (rz, sz) = (
        m.cell_zone("rotor").expect("rotor"),
        m.cell_zone("stator").expect("stator"),
    );
    let mut all: Vec<usize> = rz.ids.iter().chain(&sz.ids).copied().collect();
    all.sort_unstable();
    let partition = all == (0..m.n_cells()).collect::<Vec<_>>();
    let r_of = |c: usize| {
        let p = m.cell_centres()[c];
        (p[0] * p[0] + p[1] * p[1]).sqrt()
    };
    let sides = rz.ids.iter().all(|&c| r_of(c) < 0.10) && sz.ids.iter().all(|&c| r_of(c) > 0.10);
    let bins: BTreeSet<usize> = m
        .points()
        .iter()
        .map(|p| ((p[1].atan2(p[0]).rem_euclid(2.0 * PI)) / (PI / 6.0)).floor() as usize % 12)
        .collect();
    let if_faces =
        m.patch("rotor_interface").map_or(0, |p| p.size) > 0 && m.patch("stator_interface").map_or(0, |p| p.size) > 0;
    ok &= row(
        "C2b",
        rotor_truth && rotor_zones == 1 && ifs && partition && sides && bins.len() == 12 && if_faces,
        format!(
            "rotor cell zone in truth {rotor_truth} ({rotor_zones} rotor zones), interface pair in truth {ifs}, zones partition {} cells {partition}, rotor inside / stator outside r = 0.10 {sides}, azimuth bins filled {} of 12, interface patches have faces {if_faces}",
            m.n_cells(),
            bins.len()
        ),
    );

    // C2c: solid blade
    let t = sup::load_truth("solid_blade");
    let m = sup::read_mesh(&t).expect("solid_blade reads");
    let zone_truth = t
        .regions
        .iter()
        .any(|r| r.entity == "cell_zone" && r.role.kind == "solid_zone");
    let root_truth = region(&t, "root").is_some_and(|r| r.entity == "node_set" && r.role.kind == "fixed_support");
    let wet_truth = region(&t, "wetted").is_some_and(|r| r.entity == "node_set" && r.role.kind == "load_surface");
    let all_cells = m.cell_zone("blade").is_some_and(|z| z.ids.len() == m.n_cells());
    let root = m.patch("root").expect("root");
    let wetted = m.patch("wetted").expect("wetted");
    let root_flat = root.faces().all(|f| m.face_centres()[f][2].abs() <= 1e-12);
    let covers = root.size + wetted.size == m.n_boundary_faces();
    ok &= row(
        "C2c",
        zone_truth && root_truth && wet_truth && all_cells && root_flat && covers,
        format!(
            "solid zone {zone_truth}, root node set {root_truth}, wetted node set {wet_truth}, zone holds all {} cells {all_cells}, root faces {} at z = 0 {root_flat}, root + wetted = {} of {} boundary faces",
            m.n_cells(),
            root.size,
            root.size + wetted.size,
            m.n_boundary_faces()
        ),
    );

    // C2d: CAD-style export
    let t = sup::load_truth("cad_export");
    let text = std::fs::read_to_string(sup::data_dir().join(&t.file)).expect("cad_export.msh");
    let m = sup::read_mesh(&t).expect("cad_export reads");
    let entity = |n: &str| {
        n.strip_prefix("entity_")
            .and_then(|r| r.split_once('_'))
            .is_some_and(|(d, tag)| {
                (d == "2" || d == "3") && !tag.is_empty() && tag.bytes().all(|b| b.is_ascii_digit())
            })
    };
    let names: Vec<String> = m
        .patches()
        .iter()
        .map(|p| p.name.clone())
        .chain(m.cell_zones().iter().map(|z| z.name.clone()))
        .chain(m.face_zones().iter().map(|z| z.name.clone()))
        .collect();
    let bad: Vec<&String> = names.iter().filter(|n| !entity(n)).collect();
    let no_phys = !text.contains("$PhysicalNames");
    ok &= row(
        "C2d",
        no_phys && bad.is_empty() && !names.is_empty(),
        format!(
            "no $PhysicalNames {no_phys}, {} regions, not entity_<dim>_<tag>: {bad:?}",
            names.len()
        ),
    );
    assert!(ok);
}

/// C2a to C2d: the four required meshes, C2a's radius condition on the blade's nodes (ADR 0935 amendment 3).
#[test]
fn eval_set_covers_the_four_required_meshes_corrected() {
    let mut ok = true;

    // C2a: rotor sector
    let t = sup::load_truth("rotor_sector");
    let m = sup::read_mesh(&t).expect("rotor_sector reads");
    let pair = partners(&t, "seam_lo", "seam_hi", "periodic");
    let blade_truth = region(&t, "blade").is_some_and(|r| r.entity == "patch" && r.role.kind == "wall");
    let blade = m.patch("blade").expect("blade patch");
    let radii: Vec<f64> = blade
        .faces()
        .flat_map(|f| m.face_points(f).to_vec())
        .map(|i| {
            let c = m.points()[i];
            (c[0] * c[0] + c[1] * c[1]).sqrt()
        })
        .collect();
    let in_span = !radii.is_empty()
        && radii
            .iter()
            .all(|&r| (0.10 * (1.0 - 1e-12)..=0.30 * (1.0 + 1e-12)).contains(&r));
    let (lo, hi) = (
        m.patch("seam_lo").expect("seam_lo"),
        m.patch("seam_hi").expect("seam_hi"),
    );
    let worst = |a: f64| -> f64 {
        lo.faces()
            .map(|f| {
                let p = rotate_z(m.face_centres()[f], a);
                hi.faces()
                    .map(|g| dist(p, m.face_centres()[g]))
                    .fold(f64::INFINITY, f64::min)
            })
            .fold(0.0, f64::max)
    };
    let ang = 2.0 * PI / 5.0;
    let w = worst(ang).min(worst(-ang));
    ok &= row(
        "C2a (amended)",
        pair && blade_truth && in_span && lo.size == hi.size && w <= 1e-8 * 0.30,
        format!(
            "periodic pair in truth {pair}, blade wall in truth {blade_truth}, blade face nodes {} with radii in [0.10, 0.30] to 1e-12 {in_span}, seam faces {} / {}, worst rotated distance {w:e} (limit {:e})",
            radii.len(),
            lo.size,
            hi.size,
            1e-8 * 0.30
        ),
    );

    // C2b: 360-degree rotor-stator pair
    let t = sup::load_truth("rotor_stator_360");
    let m = sup::read_mesh(&t).expect("rotor_stator_360 reads");
    let rotor_truth = region(&t, "rotor").is_some_and(|r| r.entity == "cell_zone" && r.role.kind == "rotor_zone");
    let rotor_zones = t.regions.iter().filter(|r| r.role.kind == "rotor_zone").count();
    let ifs = partners(&t, "rotor_interface", "stator_interface", "interface");
    let (rz, sz) = (
        m.cell_zone("rotor").expect("rotor"),
        m.cell_zone("stator").expect("stator"),
    );
    let mut all: Vec<usize> = rz.ids.iter().chain(&sz.ids).copied().collect();
    all.sort_unstable();
    let partition = all == (0..m.n_cells()).collect::<Vec<_>>();
    let r_of = |c: usize| {
        let p = m.cell_centres()[c];
        (p[0] * p[0] + p[1] * p[1]).sqrt()
    };
    let sides = rz.ids.iter().all(|&c| r_of(c) < 0.10) && sz.ids.iter().all(|&c| r_of(c) > 0.10);
    let bins: BTreeSet<usize> = m
        .points()
        .iter()
        .map(|p| ((p[1].atan2(p[0]).rem_euclid(2.0 * PI)) / (PI / 6.0)).floor() as usize % 12)
        .collect();
    let if_faces =
        m.patch("rotor_interface").map_or(0, |p| p.size) > 0 && m.patch("stator_interface").map_or(0, |p| p.size) > 0;
    ok &= row(
        "C2b",
        rotor_truth && rotor_zones == 1 && ifs && partition && sides && bins.len() == 12 && if_faces,
        format!(
            "rotor cell zone in truth {rotor_truth} ({rotor_zones} rotor zones), interface pair in truth {ifs}, zones partition {} cells {partition}, rotor inside / stator outside r = 0.10 {sides}, azimuth bins filled {} of 12, interface patches have faces {if_faces}",
            m.n_cells(),
            bins.len()
        ),
    );

    // C2c: solid blade
    let t = sup::load_truth("solid_blade");
    let m = sup::read_mesh(&t).expect("solid_blade reads");
    let zone_truth = t
        .regions
        .iter()
        .any(|r| r.entity == "cell_zone" && r.role.kind == "solid_zone");
    let root_truth = region(&t, "root").is_some_and(|r| r.entity == "node_set" && r.role.kind == "fixed_support");
    let wet_truth = region(&t, "wetted").is_some_and(|r| r.entity == "node_set" && r.role.kind == "load_surface");
    let all_cells = m.cell_zone("blade").is_some_and(|z| z.ids.len() == m.n_cells());
    let root = m.patch("root").expect("root");
    let wetted = m.patch("wetted").expect("wetted");
    let root_flat = root.faces().all(|f| m.face_centres()[f][2].abs() <= 1e-12);
    let covers = root.size + wetted.size == m.n_boundary_faces();
    ok &= row(
        "C2c",
        zone_truth && root_truth && wet_truth && all_cells && root_flat && covers,
        format!(
            "solid zone {zone_truth}, root node set {root_truth}, wetted node set {wet_truth}, zone holds all {} cells {all_cells}, root faces {} at z = 0 {root_flat}, root + wetted = {} of {} boundary faces",
            m.n_cells(),
            root.size,
            root.size + wetted.size,
            m.n_boundary_faces()
        ),
    );

    // C2d: CAD-style export
    let t = sup::load_truth("cad_export");
    let text = std::fs::read_to_string(sup::data_dir().join(&t.file)).expect("cad_export.msh");
    let m = sup::read_mesh(&t).expect("cad_export reads");
    let entity = |n: &str| {
        n.strip_prefix("entity_")
            .and_then(|r| r.split_once('_'))
            .is_some_and(|(d, tag)| {
                (d == "2" || d == "3") && !tag.is_empty() && tag.bytes().all(|b| b.is_ascii_digit())
            })
    };
    let names: Vec<String> = m
        .patches()
        .iter()
        .map(|p| p.name.clone())
        .chain(m.cell_zones().iter().map(|z| z.name.clone()))
        .chain(m.face_zones().iter().map(|z| z.name.clone()))
        .collect();
    let bad: Vec<&String> = names.iter().filter(|n| !entity(n)).collect();
    let no_phys = !text.contains("$PhysicalNames");
    ok &= row(
        "C2d",
        no_phys && bad.is_empty() && !names.is_empty(),
        format!(
            "no $PhysicalNames {no_phys}, {} regions, not entity_<dim>_<tag>: {bad:?}",
            names.len()
        ),
    );
    assert!(ok);
}

/// C3: every mesh file is made again by the code of the set and equals the committed one.
#[test]
fn eval_set_files_regenerate_from_rcfd_code() {
    let out = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1022_region_roles");
    let _ = std::fs::remove_dir_all(&out);
    std::fs::create_dir_all(&out).expect("tmp dir");
    sup::write_set(&out).expect("set written");
    let mut ok = true;
    let mut total = 0;
    for f in sup::mesh_files() {
        let a = std::fs::read_to_string(sup::data_dir().join(&f)).unwrap_or_default();
        let b = std::fs::read_to_string(out.join(&f)).unwrap_or_default();
        let d = sup::token_diff(&a, &b) + usize::from(a.is_empty() || b.is_empty());
        total += d;
        ok &= row(
            "C3",
            d == 0,
            format!("{f}: {} tokens, {d} differ", a.split_whitespace().count()),
        );
    }
    let mut expected: BTreeSet<String> = sup::mesh_files().into_iter().collect();
    for m in sup::MESHES {
        expected.insert(format!("{m}.truth.json"));
    }
    let mut found = BTreeSet::new();
    let mut stack = vec![sup::data_dir()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).expect("data dir").flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else {
                let rel = p.strip_prefix(sup::data_dir()).expect("under data dir");
                found.insert(rel.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    let other: Vec<&String> = found.difference(&expected).collect();
    let lacking: Vec<&String> = expected.difference(&found).collect();
    ok &= row(
        "C3 files",
        other.is_empty() && lacking.is_empty(),
        format!(
            "{} files, other {other:?}, lacking {lacking:?}, differing tokens in all {total}",
            found.len()
        ),
    );
    assert!(ok);
}

fn truth5() -> Truth {
    parse_truth(
        r#"{"form": 1, "mesh": "t5", "file": "none", "reader": "gmsh", "made_by": "test",
        "regions": [
          {"name": "a", "entity": "patch", "kind": "inlet", "feature": "boundaries", "partner": null},
          {"name": "b", "entity": "patch", "kind": "wall", "feature": "boundaries", "partner": null},
          {"name": "c", "entity": "patch", "kind": "wall", "feature": "boundaries", "partner": null},
          {"name": "d", "entity": "patch", "kind": "periodic", "feature": "mesh.periodic_pairs", "partner": "e"},
          {"name": "e", "entity": "patch", "kind": "periodic", "feature": "mesh.periodic_pairs", "partner": "d"}
        ]}"#,
    )
    .expect("truth5 parses")
}

/// C4a and N1: exact counts on a fixed assignment.
#[test]
fn scorer_counts_correct_wrong_missing_and_share() {
    let t = truth5();
    let a = parse_assignment(
        r#"{"regions": [
          {"name": "a", "kind": "inlet", "feature": "boundaries", "partner": null},
          {"name": "b", "kind": "wall", "feature": "boundaries"},
          {"name": "c", "kind": "outlet", "feature": "boundaries", "partner": null},
          {"name": "d", "kind": "periodic", "feature": "mesh.periodic_pairs", "partner": "c"},
          {"name": "zz", "kind": "wall", "feature": "boundaries", "partner": null}
        ]}"#,
    )
    .expect("assignment parses");
    let s = score(&t, &a);
    let rep = s.report();
    print!("{rep}");
    let lines: Vec<&str> = rep.lines().collect();
    let counts =
        s.correct == 2 && s.wrong == 2 && s.missing == 1 && s.unknown == vec!["zz".to_string()] && s.share == 0.4;
    let per = s.per_region
        == vec![
            ("a".to_string(), Outcome::Correct),
            ("b".to_string(), Outcome::Correct),
            ("c".to_string(), Outcome::Wrong(vec!["kind outlet (truth wall)".into()])),
            ("d".to_string(), Outcome::Wrong(vec!["partner c (truth e)".into()])),
            ("e".to_string(), Outcome::Missing),
        ];
    let text = lines.len() == 7
        && lines[2] == "c: wrong (kind outlet (truth wall))"
        && lines[3] == "d: wrong (partner c (truth e))"
        && lines[4] == "e: missing"
        && lines[6] == "correct 2 wrong 2 missing 1 unknown 1 share 0.4";
    let mut ok = row(
        "C4a",
        counts && per && text,
        format!(
            "correct {} wrong {} missing {} unknown {:?} share {}; per region as stated {per}; report lines as stated {text}",
            s.correct, s.wrong, s.missing, s.unknown, s.share
        ),
    );
    let n1 = !s.per_region.iter().any(|(n, _)| n == "zz") && s.correct + s.wrong + s.missing == 5;
    ok &= row("N1", n1, format!("zz counted only as unknown {n1}"));
    assert!(ok);
}

/// N3: malformed input refused with an error that names it.
#[test]
fn scorer_refuses_malformed_input() {
    let cases = [
        ("malformed JSON", r#"{"regions": [ {"name": "a", "#, "assignment"),
        (
            "kind blade",
            r#"{"regions": [{"name": "a", "kind": "blade", "feature": "boundaries"}]}"#,
            "blade",
        ),
        (
            "feature boundary",
            r#"{"regions": [{"name": "a", "kind": "wall", "feature": "boundary"}]}"#,
            "boundary",
        ),
        (
            "name twice",
            r#"{"regions": [{"name": "a", "kind": "wall", "feature": "boundaries"}, {"name": "a", "kind": "inlet", "feature": "boundaries"}]}"#,
            "'a' given twice",
        ),
    ];
    let mut ok = true;
    for (what, text, needle) in cases {
        let r = parse_assignment(text);
        let msg = r.as_ref().err().map(|e| e.to_string()).unwrap_or_default();
        ok &= row("N3", r.is_err() && msg.contains(needle), format!("{what}: {msg}"));
    }
    assert!(ok);
}

/// N2: coverage names a region the truth leaves out and a truth name the mesh lacks.
#[test]
fn coverage_reports_unnamed_and_absent_regions() {
    let t = sup::load_truth("rotor_stator_360");
    let m = sup::read_mesh(&t).expect("mesh reads");
    let (u0, a0) = coverage(&t, &m);
    let mut less = t.clone();
    less.regions.retain(|r| r.name != "rotor");
    let (u1, a1) = coverage(&less, &m);
    let mut more = t.clone();
    let mut ghost = t.regions[0].clone();
    ghost.name = "ghost".into();
    more.regions.push(ghost);
    let (u2, a2) = coverage(&more, &m);
    let ok = row(
        "N2",
        u0.is_empty()
            && a0.is_empty()
            && u1 == vec!["rotor".to_string()]
            && a1.is_empty()
            && u2.is_empty()
            && a2 == vec!["ghost".to_string()],
        format!("unchanged {u0:?} {a0:?}; without rotor {u1:?} {a1:?}; with ghost {u2:?} {a2:?}"),
    );
    assert!(ok);
}

/// C5a and C5b: the name-guess adapter, and the baseline score of each mesh (recorded, no pass limit).
#[test]
fn guess_kind_baseline_is_recorded() {
    let g = guess_kind_assignment([
        "inlet_main",
        "outlet",
        "side_wall",
        "hub",
        "symmetry_plane",
        "frontAndBack",
    ]);
    let role = |k: &str| Role {
        kind: k.into(),
        feature: "boundaries".into(),
        partner: None,
    };
    let expected: Vec<(String, Role)> = vec![
        ("frontAndBack".into(), role("empty")),
        ("inlet_main".into(), role("inlet")),
        ("outlet".into(), role("outlet")),
        ("side_wall".into(), role("wall")),
        ("symmetry_plane".into(), role("symmetry")),
    ];
    let got: Vec<(String, Role)> = g.into_iter().collect();
    let mut ok = row(
        "C5a",
        got == expected,
        format!("{} entries, as stated {}", got.len(), got == expected),
    );
    let (mut c, mut n) = (0, 0);
    for t in all_truths() {
        let m = sup::read_mesh(&t).expect("mesh reads");
        let a = guess_kind_assignment(m.patches().iter().map(|p| p.name.as_str()));
        let s = score(&t, &a);
        println!("== {} (guess_kind baseline)\n{}", t.mesh, s.report().trim_end());
        let sums = s.correct + s.wrong + s.missing == t.regions.len();
        ok &= row(
            "C5b",
            sums,
            format!(
                "{}: correct {} wrong {} missing {} of {}, share {} (recorded, no limit)",
                t.mesh,
                s.correct,
                s.wrong,
                s.missing,
                t.regions.len(),
                s.share
            ),
        );
        c += s.correct;
        n += t.regions.len();
    }
    println!(
        "C5b all: correct {c} of {n}, share {} (recorded, no limit)",
        c as f64 / n as f64
    );
    assert!(ok);
}

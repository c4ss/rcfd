//! F-1767 (ADR 1823): two blocks pressed together by an interference, one corner triangle of the first surface made flatter.
//! K1, K2 and R1 call the solver as a program does, P1 to P6 run a case file. Every value is printed.

use rcfd_api::solid_case::{run_solid_case_any, CaseRun, SolidRun};
use rcfd_fem::builders::tet_box;
use rcfd_fem::contact::{solve, ContactOptions, ContactPair, ContactResult, QuadraticContactor, Target};
use rcfd_fem::nonlinear::NewtonOptions;
use rcfd_fem::solve::DirectFactor;
use rcfd_fem::tie::assemble_parts;
use rcfd_fem::{Constraint, Material, SolidMesh, SolidModel};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

const YOUNG: f64 = 7.0e10;
const INTERFERENCE: f64 = 1.0e-5;

/// The two blocks, the corner triangle of `a.zmax` with `share` of its area, and the node at its tip.
fn blocks(share: f64) -> (SolidMesh, usize) {
    let flat = tet_box([0.0; 3], [0.02, 0.02, 0.01], [4, 4, 2]).unwrap();
    let mut faces: BTreeMap<usize, Vec<Vec<usize>>> = BTreeMap::new();
    for &f in flat.surface_set("zmax").unwrap() {
        for &n in &flat.face_nodes(f) {
            faces.entry(n).or_default().push(flat.face_nodes(f));
        }
    }
    let (&tip, of) = faces
        .iter()
        .find(|x| x.1.len() == 1)
        .expect("a corner with one triangle");
    let others: Vec<usize> = of[0].iter().copied().filter(|n| *n != tip).collect();
    let x = flat.nodes();
    let middle = [0, 1].map(|k| 0.5 * (x[others[0]][k] + x[others[1]][k]));
    // the whole edge below the tip moves with it
    let moved = |p: &[f64; 3]| {
        if (0..2).all(|k| (p[k] - x[tip][k]).abs() < 1e-9) {
            let to = [0, 1].map(|k| middle[k] + share * (p[k] - middle[k]));
            return [to[0], to[1], p[2]];
        }
        *p
    };
    let mut first = SolidMesh::new(x.iter().map(moved).collect()).unwrap();
    for b in flat.blocks() {
        first.add_block(b.kind(), b.connectivity().to_vec()).unwrap();
    }
    first
        .add_element_set("all", flat.element_set("all").unwrap().to_vec())
        .unwrap();
    for set in flat.node_set_names() {
        first.add_node_set(set, flat.node_set(set).unwrap().to_vec()).unwrap();
    }
    for set in flat.surface_set_names() {
        first
            .add_surface_set(set, flat.surface_set(set).unwrap().to_vec())
            .unwrap();
    }
    let second = tet_box([-0.01, -0.01, 0.01], [0.04, 0.04, 0.01], [8, 8, 2]).unwrap();
    (assemble_parts(&[("a", &first), ("b", &second)]).unwrap(), tip)
}

/// The solve of the case file, called from a program: the penalty is `times` the default of the file.
fn called(share: f64, times: f64, tolerance: Option<f64>, usual: usize, more: usize) -> Result<ContactResult, String> {
    let (mesh, _) = blocks(share);
    let faces = mesh.surface_set("a.zmax").unwrap();
    let area: f64 = faces.iter().map(|&f| mesh.face_area(f)).sum();
    let size = (area / faces.len() as f64).sqrt();
    let mut model = SolidModel::new(mesh);
    for part in ["a.all", "b.all"] {
        model
            .add_material(part, Material::isotropic_elastic(YOUNG, 0.3, 1.0, 0.0).unwrap())
            .unwrap();
    }
    for (set, k) in ["a.zmin", "b.zmax"].iter().flat_map(|s| (0..3).map(move |k| (*s, k))) {
        model.add_constraint(Constraint::displacement(set, k, 0.0)).unwrap();
    }
    let penalty = times * 100.0 * YOUNG / size;
    let pair = ContactPair::new("a.zmax", Target::Surface("b.zmin".into()), penalty).offset(-INTERFERENCE);
    let options = ContactOptions::new(1, tolerance.unwrap_or(1e-6 * size))
        .newton(NewtonOptions::new(1).max_iterations(30))
        .factor(DirectFactor::SupernodalNestedDissection)
        .quadratic_contactor(QuadraticContactor::Mortar)
        .max_augmentations(usual)
        .more_augmentations(more);
    solve(&model, &[], &[], &[pair], &options).map_err(|e| e.to_string())
}

/// Writes `mesh` as Gmsh 2.2 text, the sets `a.zmax` as `a_zmax`, and the two bodies `a` and `b`.
fn write_msh(path: &Path, mesh: &SolidMesh) {
    let (mut names, mut lines, mut tag) = (String::new(), Vec::new(), 0);
    let add = |lines: &mut Vec<String>, kind: usize, tag: usize, nodes: &[usize]| {
        let ids: Vec<String> = nodes.iter().map(|n| (n + 1).to_string()).collect();
        lines.push(format!("{} {kind} 2 {tag} {tag} {}", lines.len() + 1, ids.join(" ")));
    };
    for set in ["a.zmin", "a.zmax", "b.zmin", "b.zmax"] {
        tag += 1;
        writeln!(names, "2 {tag} \"{}\"", set.replace('.', "_")).unwrap();
        for &f in mesh.surface_set(set).unwrap() {
            add(&mut lines, 2, tag, &mesh.face_nodes(f));
        }
    }
    for part in ["a", "b"] {
        tag += 1;
        writeln!(names, "3 {tag} \"{part}\"").unwrap();
        for &e in mesh.element_set(&format!("{part}.all")).unwrap() {
            add(&mut lines, 4, tag, mesh.element_nodes(e));
        }
    }
    let mut s = format!("$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n{tag}\n{names}$EndPhysicalNames\n");
    writeln!(s, "$Nodes\n{}", mesh.nodes().len()).unwrap();
    for (n, p) in mesh.nodes().iter().enumerate() {
        writeln!(s, "{} {:?} {:?} {:?}", n + 1, p[0], p[1], p[2]).unwrap();
    }
    writeln!(
        s,
        "$EndNodes\n$Elements\n{}\n{}\n$EndElements",
        lines.len(),
        lines.join("\n")
    )
    .unwrap();
    std::fs::write(path, s).unwrap();
}

/// The same as a case file; the error as text.
fn filed(name: &str, share: f64, tolerance: Option<f64>) -> Result<Box<SolidRun>, String> {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1767").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    write_msh(&dir.join("m.msh"), &blocks(share).0);
    let mut text = String::from("[mesh]\nsource = \"file\"\nfile = \"m.msh\"\n");
    for (part, held) in [("a", "a_zmin"), ("b", "b_zmax")] {
        write!(
            text,
            "[materials.{part}]\nelement_set = \"{part}\"\nyoungs_modulus = {YOUNG:?}\npoisson_ratio = 0.3\n\
             [constraints.{held}]\nset = \"{held}\"\ncomponents = [\"x\", \"y\", \"z\"]\n"
        )
        .unwrap();
    }
    write!(
        text,
        "[contacts.joint]\nsurfaces = [\"a_zmax\", \"b_zmin\"]\ninterference = {INTERFERENCE:?}\n"
    )
    .unwrap();
    if let Some(t) = tolerance {
        write!(text, "[contact_solver]\ntolerance = {t:?}\n").unwrap();
    }
    text += "[output]\nvtu = \"o.vtu\"\nreport = \"o.json\"\n";
    let file = dir.join("case.toml");
    std::fs::write(&file, text).unwrap();
    match run_solid_case_any(&file, None) {
        Ok(CaseRun::Solid(r)) => Ok(r),
        Ok(_) => panic!("not a plain run"),
        Err(d) => Err(format!("{d:?}")),
    }
}

/// The node of the tip of [`blocks`] in a run of the case file, whose mesh numbers the nodes in another way. `share` below 1,
/// since the whole triangle has a node of the second block at the same place.
fn tip_in(run: &SolidRun, share: f64) -> usize {
    let (mesh, tip) = blocks(share);
    let to = mesh.nodes()[tip];
    let near = |p: &[f64; 3]| (0..3).all(|k| (p[k] - to[k]).abs() < 1e-9);
    let all: Vec<usize> = (0..)
        .zip(run.setup.model.mesh().nodes())
        .filter(|n| near(n.1))
        .map(|n| n.0)
        .collect();
    assert_eq!(all.len(), 1, "one node at the tip: {all:?}");
    all[0]
}

fn passes(r: &Value) -> u64 {
    r["contact_steps"][0]["solves"].as_u64().expect("the solves") - 1
}

fn warnings(r: &Value) -> Vec<String> {
    let all = r["warnings"].as_array().into_iter().flatten();
    all.filter_map(|w| w.as_str().map(String::from)).collect()
}

#[test]
fn k1_without_more_passes_the_tip_does_not_settle() {
    let e = called(0.01, 1.0, None, 20, 0).expect_err("20 passes are too few");
    println!("K1 {e}");
    let tip = blocks(0.01).1;
    assert!(
        e.contains("not met after 20 augmentations") && e.contains(&format!("|gap|: [({tip}, ")),
        "{e}"
    );
}

#[test]
fn k2_the_gap_falls_by_the_penalty_times_the_area() {
    let odds = |times: f64| {
        let r = called(0.01, times, Some(1e-10), 400, 0).unwrap();
        let p: Vec<f64> = r.steps[0].solves.iter().map(|s| s.penetration).collect();
        let told: Vec<String> = p.iter().map(|p| format!("{p:.3e}")).collect();
        println!("K2 penalty x {times}: largest penetration by pass {}", told.join(" "));
        let ratio = (p[15] / p[10]).powf(0.2);
        println!("K2 penalty x {times}: a pass leaves {ratio:.4}");
        1.0 / ratio - 1.0
    };
    let found = odds(10.0) / odds(1.0);
    println!("K2 ten times the penalty: {found:.3} (limits 7, 13)");
    assert!((7.0..=13.0).contains(&found), "{found}");
}

#[test]
fn p1_p2_p4_it_settles_and_the_report_says_what_it_took() {
    for share in [1.0, 0.1, 0.01] {
        let r = filed(&format!("p1_{share}"), share, None).unwrap_or_else(|e| panic!("{share}: {e}"));
        let (n, said) = (passes(&r.report), warnings(&r.report));
        println!("P1 share {share}: {n} passes; {said:?}");
        assert!(n <= 100);
        let many: Vec<&String> = said.iter().filter(|w| w.contains("more than 20 passes")).collect();
        assert_eq!(many.len(), usize::from(n > 20), "P4 {share}: {said:?}");
        if share == 1.0 {
            assert!(many.is_empty(), "P4: {many:?}");
        }
        if share == 0.01 {
            let tip = tip_in(&r, share);
            assert!(
                many[0].contains(&format!("node {tip} at (")) && many[0].contains("contacts.joint"),
                "P4: {many:?}"
            );
            // the limit of 100 passes of a case file is too low for this tolerance, a call from a program has 400
            let fine = called(share, 1.0, Some(1e-10), 400, 0).unwrap();
            let exact: f64 = fine.nodes.iter().map(|n| n.force).sum();
            let ours = r.report["contacts"]["joint"]["normal_force"].as_f64().unwrap();
            let off = (ours / exact - 1.0).abs();
            let n = fine.steps[0].solves.len() - 1;
            println!("P2 normal force {ours:?} for {exact:?}, off by {off:.3e} (limit 1e-3), {n} passes");
            assert!(off <= 1e-3);
        }
    }
}

#[test]
fn p3_a_triangle_of_no_area_settles_or_is_named() {
    match filed("p3", 1e-4, None) {
        Ok(r) => {
            println!("P3 settled in {} passes; {:?}", passes(&r.report), warnings(&r.report));
            assert!(passes(&r.report) <= 100);
        }
        Err(e) => {
            println!("P3 {e}");
            let tip = tip_in(&filed("p3_number", 0.5, None).unwrap(), 0.5);
            assert!(
                e.contains(&format!("node {tip}, which has")) && e.contains("larger faces"),
                "{e}"
            );
        }
    }
}

#[test]
fn p5_passes_that_no_longer_help_end() {
    let e = filed("p5", 1.0, Some(1e-30))
        .map(|_| ())
        .expect_err("no gap is that small");
    println!("P5 {e}");
    let n = e.split("not met after ").nth(1).and_then(|t| t.split(' ').next());
    let n: usize = n.expect("the number of passes").parse().unwrap();
    assert!((20..100).contains(&n), "{n} passes");
}

#[test]
fn r1_a_solve_that_settles_keeps_its_bits() {
    let [off, on] = [0, 80].map(|more| called(1.0, 1.0, None, 20, more).unwrap());
    println!("R1 {} passes", off.steps[0].solves.len() - 1);
    let bits = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
    assert_eq!(
        bits(off.result.displacement_values()),
        bits(on.result.displacement_values())
    );
    assert_eq!(bits(&off.steps[0].reactions), bits(&on.steps[0].reactions));
    assert!(off == on, "the whole result");
}

#[test]
fn p6_a_flatter_triangle_settles_or_is_named_and_a_larger_tolerance_helps() {
    let tip = tip_in(&filed("p6_number", 0.5, None).unwrap(), 0.5);
    for share in [0.007, 0.005, 0.003, 0.001] {
        match filed(&format!("p6_{share}"), share, None) {
            Ok(r) => println!("P6 share {share}: settled in {} passes", passes(&r.report)),
            Err(e) => {
                println!("P6 share {share}: {e}");
                assert!(
                    e.contains(&format!("node {tip}, which has")) && e.contains("larger faces"),
                    "{e}"
                );
            }
        }
        let r = filed(&format!("p6_{share}_more"), share, Some(2e-8)).unwrap_or_else(|e| panic!("{share}: {e}"));
        println!(
            "P6 share {share}, tolerance 2e-8 m: settled in {} passes",
            passes(&r.report)
        );
    }
}

//! F-1256 (ADR 1333): a plain static solid case whose materials meet writes its report and `.vtu`, the nodal stress averaged
//! per material. A bar of two materials in series and in parallel against Hooke's law (W1, E1 to E3, A1 to A3, N1), and
//! the averages against `nodal_average` for one material (B1) and over each set of a distorted mesh (B3). Every value is
//! printed.

use rcfd_api::solid_case::{run_solid_case_any, CaseRun, SolidOutcome, SolidRun};
use rcfd_fem::builders::hex_box;
use rcfd_fem::recover::{nodal_average, nodal_average_per_material, IntegrationPointField};
use rcfd_fem::{Material, SolidMesh, SolidModel, SolidResult};
use rcfd_io::native_mesh::{write_file, NativeMesh};
use rcfd_post::solid_output::{solid_fields, SolidFields};
use std::path::Path;

/// Measured values against registered limits; every row is printed, the test fails at the end if any missed.
struct Checks(Vec<String>);

impl Checks {
    fn holds(&mut self, name: &str, ok: bool, detail: &str) {
        println!("{name}: {detail} {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(format!("{name}: {detail}"));
        }
    }
    fn at_most(&mut self, name: &str, value: f64, limit: f64) {
        self.holds(name, value <= limit, &format!("{value:.3e} (limit <= {limit:e})"));
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:?}", self.0);
    }
}

const E1: f64 = 2e11;
const E2: f64 = 7e10;
const TRACTION: f64 = 1e6;
const PULL: f64 = 1e-6;

/// The body 2 x 1 x 1, 4 x 2 x 2 Hex8, with the element sets `left` (x < 1) and `right`.
fn body() -> SolidMesh {
    let mut m = hex_box([0.0; 3], [2.0, 1.0, 1.0], [4, 2, 2]).unwrap();
    let middle = |m: &SolidMesh, e: usize| m.element_nodes(e).iter().map(|&a| m.nodes()[a][0]).sum::<f64>() / 8.0;
    let (left, right): (Vec<usize>, Vec<usize>) = (0..m.n_elements()).partition(|&e| middle(&m, e) < 1.0);
    m.add_element_set("left", left).unwrap();
    m.add_element_set("right", right).unwrap();
    m
}

/// The material tables, `names` those of the left and of the right material.
fn materials(names: [&str; 2]) -> String {
    let table = |name: &str, set: &str, e: f64| {
        format!("[materials.{name}]\nelement_set = \"{set}\"\nyoungs_modulus = {e:?}\npoisson_ratio = 0.0\ndensity = 7850.0\n\n")
    };
    table(names[0], "left", E1) + &table(names[1], "right", E2)
}

fn held(name: &str, set: &str, component: &str, value: f64) -> String {
    format!("[constraints.{name}]\nset = \"{set}\"\ncomponents = [\"{component}\"]\nvalue = {value:?}\n\n")
}

fn series() -> String {
    materials(["a", "b"])
        + "[constraints.root]\nset = \"xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n"
        + &format!("[loads.end]\nkind = \"traction\"\nset = \"xmax\"\ntraction = [{TRACTION:?}, 0.0, 0.0]\n")
}

fn parallel(names: [&str; 2]) -> String {
    materials(names)
        + &held("a", "xmin", "x", 0.0)
        + &held("b", "zmin", "z", 0.0)
        + &held("c", "ymin", "y", 0.0)
        + &held("d", "ymax", "y", PULL)
}

/// Runs the case on the body and checks that both files are there (W1).
fn run(c: &mut Checks, tag: &str, tables: &str) -> Box<SolidRun> {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1256").join(tag);
    let _ = std::fs::remove_dir_all(&dir);
    let out = dir.join("out");
    std::fs::create_dir_all(&out).unwrap();
    let native = NativeMesh {
        solid: Some(body()),
        ..Default::default()
    };
    write_file(dir.join("m.rcfdmesh"), &native).unwrap();
    let case = dir.join("case.toml");
    let text = format!("title = \"two materials\"\n\n[mesh]\nsource = \"file\"\nfile = \"m.rcfdmesh\"\n\n{tables}");
    std::fs::write(&case, text).unwrap();
    let r = match run_solid_case_any(&case, Some(&out)) {
        Ok(CaseRun::Solid(r)) => r,
        Ok(_) => panic!("{tag}: not a plain run"),
        Err(d) => panic!("{tag}: {d:?}"),
    };
    let ends = |x: &str| {
        r.written
            .iter()
            .any(|p| p.is_file() && p.extension().is_some_and(|e| e == x))
    };
    let ok = ends("json") && ends("vtu");
    c.holds(&format!("W1 {tag}"), ok, &format!("{} files written", r.written.len()));
    r
}

fn result(r: &SolidRun) -> &SolidResult {
    match &r.outcome {
        SolidOutcome::Static { result, .. } => result,
        _ => panic!("not static"),
    }
}

fn fields(r: &SolidRun) -> SolidFields {
    solid_fields(&r.setup.model, result(r)).unwrap()
}

/// The largest difference of `found` (6 per row) to the stress of one component `at`, `exact(row)`, over `scale`.
fn far(found: &[f64], at: usize, exact: impl Fn(usize) -> f64, scale: f64) -> f64 {
    found.chunks(6).enumerate().fold(0.0, |top, (row, s)| {
        s.iter().enumerate().fold(top, |m, (k, x)| {
            let want = if k == at { exact(row) } else { 0.0 };
            // a NaN is a miss
            m.max(if x.is_nan() {
                f64::INFINITY
            } else {
                (x - want).abs() / scale
            })
        })
    })
}

#[test]
fn w1_e1_e3_the_bar_in_series() {
    let mut c = Checks(Vec::new());
    let r = run(&mut c, "series", &series());
    let f = fields(&r);
    c.at_most("E1", far(&f.element_stress, 0, |_| TRACTION, TRACTION), 1e-9);
    let mesh = r.setup.model.mesh();
    let u = |x: f64| TRACTION * (x.min(1.0) / E1 + (x - 1.0).max(0.0) / E2);
    let d = mesh.nodes().iter().enumerate().fold(0.0f64, |m, (n, p)| {
        let v = result(&r).displacement(n);
        m.max((v[0] - u(p[0])).abs()).max(v[1].abs()).max(v[2].abs())
    });
    c.at_most("E3", d / u(2.0), 1e-9);
    c.finish();
}

#[test]
fn w1_e2_a1_a2_a3_n1_the_bar_in_parallel() {
    let mut c = Checks(Vec::new());
    let r = run(&mut c, "parallel", &parallel(["a", "b"]));
    let f = fields(&r);
    let model = &r.setup.model;
    let mesh = model.mesh();
    let (s1, s2) = (E1 * PULL, E2 * PULL);
    let left = mesh.element_set("left").unwrap();
    let of_element = |e: usize| if left.contains(&e) { s1 } else { s2 };
    c.at_most("E2", far(&f.element_stress, 1, of_element, s1), 1e-9);
    let x = |n: usize| mesh.nodes()[n][0];
    let shown = |n: usize| if x(n) <= 1.0 { s1 } else { s2 };
    c.at_most("A1 nodes", far(&f.stress, 1, shown, s1), 1e-9);
    let top = r.report["stress"]["von_mises_max"].as_f64().unwrap();
    c.at_most("A1 report", (top - s1).abs() / s1, 1e-9);

    let field = IntegrationPointField::from_result(model, result(&r)).unwrap();
    let per = nodal_average_per_material(model, &field, field.stress()).unwrap();
    let (mut worst, mut counts, mut meet, mut mixed) = (0.0f64, true, 0, f64::INFINITY);
    for (n, at) in per.iter().enumerate() {
        let want: Vec<f64> = match x(n) {
            v if v < 1.0 => vec![s1],
            v if v > 1.0 => vec![s2],
            _ => vec![s1, s2],
        };
        counts &= at.len() == want.len();
        for (v, w) in at.iter().zip(&want) {
            worst = worst.max(far(v, 1, |_| *w, s1));
        }
        if let [a, b] = at[..] {
            meet += 1;
            mixed = mixed.min((0.5 * (a[1] + b[1]) - s1).abs() / s1);
        }
    }
    c.holds(
        "A2 counts",
        counts && meet == 9,
        &format!("{meet} nodes with two materials"),
    );
    c.at_most("A2", worst, 1e-9);
    c.holds("N1", mixed >= 0.3, &format!("{mixed:.4} (limit >= 0.3)"));

    let g = fields(&run(&mut c, "parallel_exchanged", &parallel(["b", "a"])));
    let bits = |f: &SolidFields| -> Vec<u64> {
        [&f.stress, &f.von_mises, &f.principal_stress, &f.principal_directions]
            .into_iter()
            .flatten()
            .map(|v| v.to_bits())
            .collect()
    };
    c.holds(
        "A3",
        bits(&f) == bits(&g),
        &format!("{} values, equal bits", bits(&f).len()),
    );
    c.finish();
}

#[test]
fn b1_one_material_has_the_bits_of_the_plain_average() {
    let mut c = Checks(Vec::new());
    let steel = Material::isotropic_elastic(E1, 0.3, 7850.0, 0.0).unwrap();
    for (name, sets) in [("one table", vec!["both"]), ("two equal tables", vec!["left", "right"])] {
        let mut mesh = body();
        mesh.add_element_set("both", (0..mesh.n_elements()).collect()).unwrap();
        let mut model = SolidModel::new(mesh);
        for set in sets {
            model.add_material(set, steel.clone()).unwrap();
        }
        let u: Vec<f64> = model
            .mesh()
            .nodes()
            .iter()
            .flat_map(|p| {
                [
                    1e-6 * p[1] * p[2] + 3e-7 * p[0],
                    2e-6 * p[0] * p[1],
                    -1e-6 * p[2] * p[0],
                ]
            })
            .collect();
        let field = IntegrationPointField::compute(&model, &u).unwrap();
        let plain = nodal_average(&model, &field, field.stress(), None).unwrap();
        let per = nodal_average_per_material(&model, &field, field.stress()).unwrap();
        let same = plain.iter().zip(&per).filter(|(a, b)| {
            b.len() == 1 && a.is_some_and(|a| a.iter().zip(&b[0]).all(|(x, y)| x.to_bits() == y.to_bits()))
        });
        let same = same.count();
        c.holds(
            &format!("B1 {name}"),
            same == plain.len(),
            &format!("{same} of {} nodes", plain.len()),
        );
    }
    c.finish();
}

#[test]
fn b3_each_average_is_the_plain_one_over_its_set_on_a_distorted_mesh() {
    let mut c = Checks(Vec::new());
    let flat = body();
    let moved = |p: &[f64; 3]| {
        let w = 0.1 * p[0] * (2.0 - p[0]) * (p[1] + 0.5 * p[2]);
        [p[0] + w, p[1] * (1.0 + 0.2 * p[0]), p[2] * (1.0 + 0.1 * p[1] * p[1])]
    };
    let mut mesh = SolidMesh::new(flat.nodes().iter().map(moved).collect()).unwrap();
    for b in flat.blocks() {
        mesh.add_block(b.kind(), b.connectivity().to_vec()).unwrap();
    }
    for set in ["left", "right"] {
        mesh.add_element_set(set, flat.element_set(set).unwrap().to_vec())
            .unwrap();
    }
    let mut model = SolidModel::new(mesh);
    for (set, e) in [("left", E1), ("right", E2)] {
        let m = Material::isotropic_elastic(e, 0.3, 7850.0, 0.0).unwrap();
        model.add_material(set, m).unwrap();
    }
    let u: Vec<f64> = model
        .mesh()
        .nodes()
        .iter()
        .flat_map(|p| {
            [
                1e-6 * p[1] * p[2] + 3e-7 * p[0],
                2e-6 * p[0] * p[1],
                -1e-6 * p[2] * p[0],
            ]
        })
        .collect();
    let field = IntegrationPointField::compute(&model, &u).unwrap();
    let volumes: Vec<f64> = (0..field.n_elements()).map(|e| field.element_volume(e)).collect();
    let (lo, hi) = volumes
        .iter()
        .fold((f64::INFINITY, 0.0f64), |(a, b), &v| (a.min(v), b.max(v)));
    c.holds(
        "B3 volumes",
        hi / lo > 1.1,
        &format!("largest over smallest {:.3}", hi / lo),
    );
    let over = |set| nodal_average(&model, &field, field.stress(), Some(set)).unwrap();
    let (left, right) = (over("left"), over("right"));
    let per = nodal_average_per_material(&model, &field, field.stress()).unwrap();
    let bits = |v: &[f64; 6]| v.map(f64::to_bits);
    let same = per
        .iter()
        .enumerate()
        .filter(|&(n, at)| at.iter().map(bits).eq([left[n], right[n]].iter().flatten().map(bits)));
    let same = same.count();
    c.holds("B3", same == per.len(), &format!("{same} of {} nodes", per.len()));
    c.finish();
}

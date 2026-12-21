//! F-1011 (ADR 1011, landed by ADR 1256): the Cauchy stress and its von Mises value at the nodes and the elements in the
//! report and the `.vtu` of the solid case file's nonlinear static analysis. The uniaxial closed form of ADR 0867 C1 (K1 to
//! K6, NK1, on wedges W1, W2), the push-forward computed here for each formulation (P1 to P7, NK2, NK3), the keys of the report
//! (R1k), and the two case files with `[nonlinear]` whose bytes change only by the added fields (A1). Every row is printed
//! with its number; a test fails at its end if a row missed.

use rcfd_api::solid_case::{run_solid_case_any, CaseRun, NonlinearRun};
use rcfd_core::vec3::Vec3;
use rcfd_fem::element::{element_for, Element};
use rcfd_fem::material::PointContext;
use rcfd_fem::nl_incompatible::{modes_and_strains_with, point_gradients};
use rcfd_fem::nonlinear::{element_second_piola_kirchhoff, hex8_second_piola_kirchhoff};
use rcfd_fem::recover::{extrapolation_matrix, von_mises};
use rcfd_fem::SolidFormulation;
use serde_json::Value;
use std::path::{Path, PathBuf};

type Tensor = [[f64; 3]; 3];

struct Checks(Vec<String>);

impl Checks {
    fn new() -> Checks {
        Checks(Vec::new())
    }
    fn row(&mut self, name: &str, ok: bool, detail: &str) {
        println!("{name}: {detail} {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(format!("{name}: {detail}"));
        }
    }
    fn at_most(&mut self, name: &str, value: f64, limit: f64) {
        self.row(name, value <= limit, &format!("{value:.4e} (limit <= {limit:e})"));
    }
    fn above(&mut self, name: &str, value: f64, limit: f64) {
        self.row(
            name,
            value.is_finite() && value > limit,
            &format!("{value:.4e} (limit > {limit:e})"),
        );
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:#?}", self.0);
    }
}

// ============================================================================ the case files (ADR 0867, ADR 1256)

const NH: &str = "kind = \"hyperelastic\"\nmu = 1.0e6\nkappa = 3.0e6\ndensity = 1100.0\n";

fn mesh_text(element: &str, lengths: Vec3, div: [usize; 3]) -> String {
    format!("[mesh]\nelement = \"{element}\"\nlengths = {lengths:?}\ndivisions = {div:?}\n\n")
}

fn box_set(name: &str, lo: Vec3, hi: Vec3) -> String {
    let (lo, hi) = (lo.map(|x| x - 1e-9), hi.map(|x| x + 1e-9));
    format!("[node_sets.{name}]\nbox_min = {lo:?}\nbox_max = {hi:?}\n\n")
}

fn cantilever_support(zp: f64) -> String {
    format!(
        "{}{}[constraints.root_n0]\nset = \"root_n0\"\ncomponents = [\"y\", \"z\"]\n\n[constraints.root_n1]\nset = \
         \"root_n1\"\ncomponents = [\"z\"]\n\n[constraints.root_x]\nset = \"xmin\"\ncomponents = [\"x\"]\n\n",
        box_set("root_n0", [0.0, 0.0, zp], [0.0, 0.0, zp]),
        box_set("root_n1", [0.0, 0.1, zp], [0.0, 0.1, zp]),
    )
}

fn symmetry(prescribed: &str) -> String {
    format!(
        "[constraints.a_xmin]\nset = \"xmin\"\ncomponents = [\"x\"]\n\n[constraints.b_ymin]\nset = \"ymin\"\ncomponents = \
         [\"y\"]\n\n[constraints.c_zmin]\nset = \"zmin\"\ncomponents = [\"z\"]\n\n{prescribed}\n"
    )
}

const PULL: &str = "[constraints.d_xmax]\nset = \"xmax\"\ncomponents = [\"x\"]\nvalue = 0.2\n";

/// C1 of ADR 0867 with lines added to its material and its `[nonlinear]`.
fn c1_text(material: &str, nonlinear: &str) -> String {
    format!(
        "title = \"C1\"\n{}[materials.rubber]\n{NH}{material}\n{}[nonlinear]\nsteps = 4\n{nonlinear}",
        mesh_text("hex8", [1.0; 3], [2, 2, 2]),
        symmetry(PULL)
    )
}

fn fb1_text() -> String {
    format!(
        "title = \"FB1\"\n{}{}[materials.rubber]\n{NH}\n[loads.tip]\nkind = \"traction\"\nset = \"xmax\"\ntraction = [0.0, 0.0, \
         -100.0]\n\n[nonlinear]\nsteps = 4\nresidual_tolerance = 1e-9\nenergy_tolerance = 1e-12\nfactor = \"envelope\"\n",
        mesh_text("hex8", [2.0, 0.1, 0.1], [20, 2, 2]),
        cantilever_support(0.05)
    )
}

/// FB2 of ADR 0867 with the given material and compression.
fn bbar_block_text(material: &str, value: f64) -> String {
    format!(
        "title = \"FB2\"\n{}[materials.rubber]\n{material}density = 1100.0\nformulation = \"bbar\"\n\n{}[nonlinear]\nsteps = \
         5\nfactor = \"supernodal\"\n",
        mesh_text("hex8", [1.0; 3], [4, 4, 4]),
        symmetry(&format!(
            "[constraints.d_zmax]\nset = \"zmax\"\ncomponents = [\"z\"]\nvalue = {value:?}\n"
        ))
    )
}

fn fb3_text() -> String {
    format!(
        "title = \"FB3\"\n{}{}[materials.rubber]\n{NH}\n[loads.tip]\nkind = \"traction\"\nset = \"xmax\"\ntraction = [0.0, 0.0, \
         -100.0]\n\n[nonlinear]\nsteps = 3\nfactor = \"supernodal\"\nformulation = \"incompatible\"\nstabilisation = \
         \"linear_stress\"\n",
        mesh_text("hex8", [2.0, 0.1, 0.1], [10, 1, 1]),
        cantilever_support(0.0)
    )
}

fn fb4_text() -> String {
    format!(
        "title = \"FB4\"\n{}{}[materials.steel]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\ndensity = 7850.0\n\n[loads.a_tip]\n\
         kind = \"traction\"\nset = \"xmax\"\ntraction = [0.0, 0.0, -2.0e6]\n\n[loads.b_weight]\nkind = \"gravity\"\n\
         acceleration = [0.0, 0.0, -9.81]\n\n[nonlinear]\nsteps = 2\n",
        mesh_text("tet10", [2.0, 0.1, 0.1], [10, 2, 2]),
        cantilever_support(0.05)
    )
}

/// The unit cube of two 6-node prisms (Gmsh 2.2 ASCII, the square split by its diagonal, swept through z).
const TWO_PRISMS: &str = "$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n1\n3 1 \"solid\"\n$EndPhysicalNames\n\
    $Nodes\n8\n1 0.0 0.0 0.0\n2 1.0 0.0 0.0\n3 0.0 1.0 0.0\n4 1.0 1.0 0.0\n5 0.0 0.0 1.0\n6 1.0 0.0 1.0\n7 0.0 1.0 1.0\n\
    8 1.0 1.0 1.0\n$EndNodes\n$Elements\n2\n1 6 2 1 1 1 2 4 5 6 8\n2 6 2 1 1 1 4 3 5 8 7\n$EndElements\n";

fn wedge_text() -> String {
    format!(
        "title = \"C1 on wedges\"\n[mesh]\nsource = \"file\"\nfile = \"two_prisms.msh\"\nprisms = true\n\n{}{}{}{}\
         [materials.rubber]\nelement_set = \"all\"\n{NH}\n{}[nonlinear]\nsteps = 4\n",
        box_set("xmin", [0.0; 3], [0.0, 1.0, 1.0]),
        box_set("ymin", [0.0; 3], [1.0, 0.0, 1.0]),
        box_set("zmin", [0.0; 3], [1.0, 1.0, 0.0]),
        box_set("xmax", [1.0, 0.0, 0.0], [1.0; 3]),
        symmetry(PULL)
    )
}

// ============================================================================ runs

/// Runs the text as a file with a report and the named `.vtu` (none if empty); the run and the directory of its files.
fn file_run(tag: &str, text: &str, vtu: &str) -> (Box<NonlinearRun>, PathBuf) {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1011").join(tag);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("two_prisms.msh"), TWO_PRISMS).unwrap();
    let path = dir.join("case.toml");
    std::fs::write(
        &path,
        format!("{text}\n[output]\nvtu = \"{vtu}\"\nreport = \"run.json\"\n"),
    )
    .unwrap();
    match run_solid_case_any(&path, Some(&dir)) {
        Ok(CaseRun::Nonlinear(run)) => (run, dir),
        Ok(_) => panic!("{tag}: not a nonlinear static run"),
        Err(d) => panic!("{tag}: {d:?}"),
    }
}

/// The report as written.
fn report_of(dir: &Path) -> Value {
    serde_json::from_slice(&std::fs::read(dir.join("run.json")).unwrap()).unwrap()
}

/// A list of numbers, `null` read as NaN.
fn numbers(v: &Value) -> Vec<f64> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|x| x.as_f64().unwrap_or(f64::NAN))
        .collect()
}

fn tensors(v: &Value) -> Vec<[f64; 6]> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|t| numbers(t).try_into().unwrap())
        .collect()
}

/// `max |x - x_ref| / max |x_ref|`; NaN if a value is NaN or the lengths differ.
fn relative(x: &[f64], reference: &[f64]) -> f64 {
    if x.len() != reference.len() || x.iter().chain(reference).any(|v| v.is_nan()) {
        return f64::NAN;
    }
    let worst = x.iter().zip(reference).fold(0.0f64, |m, (a, b)| m.max((a - b).abs()));
    worst / reference.iter().fold(0.0f64, |m, b| m.max(b.abs()))
}

fn flat(v: &[[f64; 6]]) -> Vec<f64> {
    v.iter().flatten().copied().collect()
}

// ============================================================================ the closed form

/// `(sigma_11, S_11)` of uniaxial stress at the stretch `l1` (ADR 1011 arithmetic 2).
fn uniaxial(mu: f64, kappa: f64, l1: f64) -> (f64, f64) {
    let g = |l2: f64| {
        let j = l1 * l2 * l2;
        kappa * j * (j - 1.0) - mu / 3.0 * j.powf(-2.0 / 3.0) * (l1 * l1 - l2 * l2)
    };
    let (mut a, mut b) = (0.5, l1);
    assert!(g(a) < 0.0 && g(b) > 0.0);
    for _ in 0..200 {
        let m = 0.5 * (a + b);
        if g(m) < 0.0 {
            a = m;
        } else {
            b = m;
        }
    }
    let l2 = 0.5 * (a + b);
    let j = l1 * l2 * l2;
    let tau = mu * j.powf(-2.0 / 3.0) * (l1 * l1 - l2 * l2);
    (tau / j, tau / (l1 * l1))
}

/// K1, K3, K4 for one list of stresses and its von Mises values against `sigma_11`.
fn closed_form_rows(c: &mut Checks, id: &str, stress: &[[f64; 6]], vm: &[f64], sigma: f64) {
    let worst = |v: &mut dyn Iterator<Item = f64>| v.fold(0.0f64, |m, x| if x.is_nan() { x } else { m.max(x) });
    assert!(!stress.is_empty() && stress.len() == vm.len());
    c.at_most(
        &format!("{id} xx against tau_11 / J"),
        worst(&mut stress.iter().map(|s| (s[0] / sigma - 1.0).abs())),
        1e-8,
    );
    c.at_most(
        &format!("{id} other components / sigma_11"),
        worst(&mut stress.iter().flat_map(|s| &s[1..]).map(|x| (x / sigma).abs())),
        1e-8,
    );
    c.at_most(
        &format!("{id} von Mises against |sigma_11|"),
        worst(&mut vm.iter().map(|x| (x / sigma.abs() - 1.0).abs())),
        1e-8,
    );
}

fn c1_rows(c: &mut Checks, id: &str, report: &Value) {
    let (sigma, _) = uniaxial(1.0e6, 3.0e6, 1.2);
    let s = &report["cauchy_stress"];
    for (what, vm) in [("elements", "elements_von_mises"), ("nodes", "nodes_von_mises")] {
        closed_form_rows(c, &format!("{id} {what}"), &tensors(&s[what]), &numbers(&s[vm]), sigma);
    }
}

/// The numbers of the array `name` in the `<section>` of a `.vtu` text, with its number of components.
fn vtu_array(text: &str, section: &str, name: &str) -> Option<(usize, Vec<f64>)> {
    let body = text
        .split(&format!("<{section}>"))
        .nth(1)?
        .split(&format!("</{section}>"))
        .next()?;
    let element = body
        .split("<DataArray")
        .find(|a| a.contains(&format!("Name=\"{name}\"")))?;
    let (head, rest) = element.split_once('>')?;
    let components = head
        .split("NumberOfComponents=\"")
        .nth(1)
        .map_or(Some(1), |n| n.split('"').next()?.parse().ok())?;
    let values = rest
        .split("</DataArray>")
        .next()?
        .split_whitespace()
        .map(|x| x.parse().unwrap())
        .collect();
    Some((components, values))
}

/// K1 to K5 and NK1: C1 with the Full Hex8.
#[test]
fn c1_cauchy_closed_form() {
    let mut c = Checks::new();
    let (run, dir) = file_run("c1", &c1_text("", ""), "run.vtu");
    let report = report_of(&dir);
    let (sigma, pk2) = uniaxial(1.0e6, 3.0e6, 1.2);
    println!("C1: tau_11 / J = {sigma:e}, S_11 = {pk2:e}");
    c1_rows(&mut c, "K1-K4 C1", &report);
    // K5: the .vtu carries the report's numbers (of the run's own report: a JSON reader may round the last bit).
    let text = std::fs::read_to_string(dir.join("run.vtu")).unwrap();
    let s = &run.report["cauchy_stress"];
    let bits = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
    for (section, name, components, want) in [
        ("PointData", "cauchy_stress", 6, flat(&tensors(&s["nodes"]))),
        ("PointData", "cauchy_von_mises", 1, numbers(&s["nodes_von_mises"])),
        ("CellData", "cauchy_stress", 6, flat(&tensors(&s["elements"]))),
        ("CellData", "cauchy_von_mises", 1, numbers(&s["elements_von_mises"])),
    ] {
        let got = vtu_array(&text, section, name);
        let ok = got
            .as_ref()
            .is_some_and(|(n, v)| *n == components && bits(v) == bits(&want));
        c.row(
            &format!("K5 {section} {name}"),
            ok,
            &format!("{} numbers, bits of the report", want.len()),
        );
    }
    let displacement = vtu_array(&text, "PointData", "displacement");
    let ok = displacement.is_some_and(|(n, v)| n == 3 && v.len() == 3 * run.setup.model.mesh().nodes().len());
    c.row("K5 displacement", ok, "the point array displacement, 3 per node");
    // NK1: the second Piola-Kirchhoff stress of the driver is not the closed form.
    let model = &run.setup.model;
    let (coords, u) = element_fields(&run, 0);
    let material = &model.materials()[0].1;
    let element = element_for(model.mesh().element_kind(0));
    let s0 = element_second_piola_kirchhoff(element, &coords, material, &u, &run.result.states[0]).unwrap()[0][0];
    c.above(
        "NK1 S_11 of the driver against tau_11 / J",
        (s0 / sigma - 1.0).abs(),
        1e-2,
    );
    c.finish();
}

/// K6: C1 with the B-bar and the incompatible-mode Hex8.
#[test]
fn k6_closed_form_bbar_and_incompatible() {
    let mut c = Checks::new();
    let (_, dir) = file_run("c1_b", &c1_text("formulation = \"bbar\"\n", ""), "run.vtu");
    c1_rows(&mut c, "K6 C1-B", &report_of(&dir));
    let (_, dir) = file_run("c1_i", &c1_text("", "formulation = \"incompatible\"\n"), "run.vtu");
    c1_rows(&mut c, "K6 C1-I", &report_of(&dir));
    c.finish();
}

/// W1 and W2 (ADR 1256): C1 on two Wedge6; the elements have the stress, the nodes have none.
#[test]
fn w_wedges_have_element_values_only() {
    let mut c = Checks::new();
    let (run, dir) = file_run("wedges", &wedge_text(), "");
    let report = report_of(&dir);
    let s = &report["cauchy_stress"];
    let (sigma, _) = uniaxial(1.0e6, 3.0e6, 1.2);
    let elements = tensors(&s["elements"]);
    c.row(
        "W1 kind",
        run.setup.model.mesh().element_kind(0).name() == "Wedge6" && elements.len() == 2,
        "2 Wedge6",
    );
    closed_form_rows(&mut c, "W1", &elements, &numbers(&s["elements_von_mises"]), sigma);
    let null = |v: &Value| {
        v.as_array()
            .is_some_and(|a| a.len() == 8 && a.iter().all(Value::is_null))
    };
    let nodes = s["nodes"].as_array().unwrap();
    let ok = nodes.len() == 8
        && nodes.iter().all(|t| t.as_array().unwrap().iter().all(Value::is_null))
        && null(&s["nodes_von_mises"])
        && s["von_mises_max_node"].is_null();
    c.row("W2", ok, "nodes, nodes_von_mises and von_mises_max_node null");
    c.finish();
}

// ============================================================================ the push-forward by hand

/// The reference coordinates and the displacement of an element.
fn element_fields(run: &NonlinearRun, e: usize) -> (Vec<Vec3>, Vec<f64>) {
    let mesh = run.setup.model.mesh();
    let nodes = mesh.element_nodes(e);
    let coords = nodes.iter().map(|&n| mesh.nodes()[n]).collect();
    let u = nodes
        .iter()
        .flat_map(|&n| run.result.result.displacement(n).to_vec())
        .collect();
    (coords, u)
}

fn product(a: &Tensor, b: &Tensor) -> Tensor {
    std::array::from_fn(|i| std::array::from_fn(|j| (0..3).map(|k| a[i][k] * b[k][j]).sum()))
}

fn transpose(a: &Tensor) -> Tensor {
    std::array::from_fn(|i| std::array::from_fn(|j| a[j][i]))
}

/// The determinant as the triple product of the rows.
fn det(a: &Tensor) -> f64 {
    let [x, y, z] = a;
    let cross = [
        y[1] * z[2] - y[2] * z[1],
        y[2] * z[0] - y[0] * z[2],
        y[0] * z[1] - y[1] * z[0],
    ];
    x[0] * cross[0] + x[1] * cross[1] + x[2] * cross[2]
}

struct Hand {
    elements: Vec<[f64; 6]>,
    nodes: Vec<[f64; 6]>,
}

/// What the computation by hand gets wrong on purpose.
#[derive(Clone, Copy, PartialEq)]
enum Wrong {
    Nothing,
    /// `F^T S F` in place of `F S F^T` (NK2).
    Transposed,
    /// `F` in place of `F_bar` in a B-bar block (NK3).
    PlainGradient,
}

/// ADR 1011 D1 computed from the library's second Piola-Kirchhoff stress.
fn by_hand(run: &NonlinearRun, wrong: Wrong) -> Hand {
    let model = &run.setup.model;
    let mesh = model.mesh();
    let materials = model.material_indices().unwrap();
    let mut elements = Vec::new();
    let mut nodes = vec![([0.0; 6], 0.0); mesh.nodes().len()];
    for e in 0..mesh.n_elements() {
        let kind = mesh.element_kind(e);
        let element = element_for(kind);
        let (coords, u) = element_fields(run, e);
        let material = &model.materials()[materials[e]].1;
        let state = &run.result.states[e];
        let points = element.integration_points(&coords, element.stiffness_rule()).unwrap();
        let weights: Vec<f64> = points.iter().map(|p| p.weight).collect();
        let volume: f64 = weights.iter().sum();
        let mut f: Vec<Tensor> = points
            .iter()
            .map(|p| {
                std::array::from_fn(|i| {
                    std::array::from_fn(|j| {
                        let h: f64 = p
                            .geometry
                            .grad
                            .iter()
                            .enumerate()
                            .map(|(a, g)| u[3 * a + i] * g[j])
                            .sum();
                        h + f64::from(i == j)
                    })
                })
            })
            .collect();
        let form = mesh.blocks()[mesh.block_of(e)].formulation();
        let s: Vec<[f64; 6]> = match form {
            SolidFormulation::Full => element_second_piola_kirchhoff(element, &coords, material, &u, state).unwrap(),
            SolidFormulation::BBar => {
                let jbar = f.iter().zip(&weights).map(|(f, w)| w * det(f)).sum::<f64>() / volume;
                for f in &mut f {
                    let a = match wrong {
                        Wrong::PlainGradient => 1.0,
                        _ => (jbar / det(f)).powf(1.0 / 3.0),
                    };
                    *f = f.map(|r| r.map(|x| x * a));
                }
                hex8_second_piola_kirchhoff(form, &coords, material, &u, state).unwrap()
            }
            SolidFormulation::Incompatible => {
                let context = PointContext::default();
                let rule = model.incompatible_stabilisation_rule();
                let (modes, strains) = modes_and_strains_with(&coords, material, &u, state, &context, rule).unwrap();
                for (f, (hc, fm)) in f.iter_mut().zip(point_gradients(&coords, &u, &modes).unwrap()) {
                    *f = std::array::from_fn(|i| std::array::from_fn(|j| f64::from(i == j) + hc[i][j] + fm[i][j]));
                }
                assert_eq!(material.state_size(), 0);
                strains
                    .iter()
                    .map(|x| material.stress(x, &context, &[]).unwrap().0)
                    .collect()
            }
            other => panic!("formulation {}", other.name()),
        };
        let sigma: Vec<[f64; 6]> = f
            .iter()
            .zip(&s)
            .map(|(f, s)| {
                let s = [[s[0], s[3], s[5]], [s[3], s[1], s[4]], [s[5], s[4], s[2]]];
                let t = transpose(f);
                let k = if wrong == Wrong::Transposed {
                    product(&product(&t, &s), f)
                } else {
                    product(&product(f, &s), &t)
                };
                let j = det(f);
                [k[0][0], k[1][1], k[2][2], k[0][1], k[1][2], k[2][0]].map(|x| x / j)
            })
            .collect();
        elements.push(std::array::from_fn(|c| {
            sigma.iter().zip(&weights).map(|(s, w)| w * s[c]).sum::<f64>() / volume
        }));
        for (&n, row) in mesh.element_nodes(e).iter().zip(extrapolation_matrix(kind)) {
            for c in 0..6 {
                nodes[n].0[c] += volume * row.iter().zip(&sigma).map(|(x, s)| x * s[c]).sum::<f64>();
            }
            nodes[n].1 += volume;
        }
    }
    Hand {
        elements,
        nodes: nodes.into_iter().map(|(s, w)| s.map(|x| x / w)).collect(),
    }
}

fn hand_rows(c: &mut Checks, id: &str, report: &Value, hand: &Hand) {
    let s = &report["cauchy_stress"];
    for (what, want) in [("elements", &hand.elements), ("nodes", &hand.nodes)] {
        c.at_most(
            &format!("{id} {what}"),
            relative(&flat(&tensors(&s[what])), &flat(want)),
            1e-12,
        );
    }
}

fn largest(v: &[[f64; 6]]) -> (f64, u64) {
    let mut best = (f64::NEG_INFINITY, 0);
    for (i, s) in v.iter().enumerate() {
        let x = von_mises(s);
        if x > best.0 {
            best = (x, i as u64);
        }
    }
    best
}

/// P1 to P6, NK2, R1k: the report's values against the push-forward computed here.
#[test]
fn p_push_forward_by_hand() {
    let mut c = Checks::new();
    let (run, dir) = file_run("fb1", &fb1_text(), "run.vtu");
    let report = report_of(&dir);
    let hand = by_hand(&run, Wrong::Nothing);
    hand_rows(&mut c, "P1 FB1 (Full)", &report, &hand);
    // P4: the maxima and their indices are the largest of the lists; they agree with the test's own values to rounding (the
    // beam is symmetric in y, so the index of the test's largest may be that of the mirror image).
    let s = &run.report["cauchy_stress"];
    for (id, list, values, max, index) in [
        ("P4 nodes", "nodes", &hand.nodes, "von_mises_max", "von_mises_max_node"),
        (
            "P4 elements",
            "elements",
            &hand.elements,
            "element_von_mises_max",
            "element_von_mises_max_element",
        ),
    ] {
        let (own, own_at) = largest(&tensors(&s[list]));
        let (by_hand, by_hand_at) = largest(values);
        let there = von_mises(&values[own_at as usize]);
        let (got, at) = (s[max].as_f64().unwrap(), s[index].as_u64().unwrap());
        c.row(
            id,
            got.to_bits() == own.to_bits()
                && at == own_at
                && (got / by_hand - 1.0).abs() <= 1e-12
                && (there / by_hand - 1.0).abs() <= 1e-12,
            &format!("{got:e} at {at}; largest of the test's values {by_hand:e} at {by_hand_at}"),
        );
    }
    let wrong = by_hand(&run, Wrong::Transposed);
    let reported = flat(&tensors(&s["elements"]));
    c.above(
        "NK2 F^T S F, elements",
        relative(&reported, &flat(&wrong.elements)),
        1e-6,
    );
    let keys = [
        "format",
        "title",
        "mesh",
        "analysis",
        "unknowns",
        "displacement",
        "reactions",
        "solver",
        "increments",
        "outputs",
    ];
    let ok = keys.iter().all(|k| report.get(k).is_some()) && report.get("stress").is_none();
    c.row("R1k", ok, "every key of ADR 0867 D2 and no key stress");

    let mooney = "kind = \"hyperelastic\"\nenergy = \"mooney_rivlin\"\nc10 = 3.0e5\nc01 = 2.0e5\nkappa = 5.0e7\n";
    let (run, dir) = file_run("fb2", &bbar_block_text(mooney, -0.2), "run.vtu");
    hand_rows(
        &mut c,
        "P2 FB2 (BBar)",
        &report_of(&dir),
        &by_hand(&run, Wrong::Nothing),
    );
    let (run, dir) = file_run("fb3", &fb3_text(), "run.vtu");
    hand_rows(
        &mut c,
        "P3 FB3 (Incompatible)",
        &report_of(&dir),
        &by_hand(&run, Wrong::Nothing),
    );
    let (run, dir) = file_run("fb4", &fb4_text(), "run.vtu");
    hand_rows(
        &mut c,
        "P5 FB4 (Tet10)",
        &report_of(&dir),
        &by_hand(&run, Wrong::Nothing),
    );
    let elastic = "youngs_modulus = 3.0e6\npoisson_ratio = 0.49\n";
    let (run, dir) = file_run("fb2_elastic", &bbar_block_text(elastic, -0.05), "run.vtu");
    hand_rows(
        &mut c,
        "P6 elastic BBar",
        &report_of(&dir),
        &by_hand(&run, Wrong::Nothing),
    );
    c.finish();
}

/// P7 and NK3 (ADR 1256 amendment 1): a B-bar beam in bending, where `F_bar` is not `F` (the field of FB2 is uniform).
#[test]
fn p7_bbar_in_bending_by_hand() {
    let mut c = Checks::new();
    let text = fb1_text().replace(NH, &format!("{NH}formulation = \"bbar\"\n"));
    let (run, dir) = file_run("fb1_bbar", &text, "run.vtu");
    let report = report_of(&dir);
    let form = run.setup.model.mesh().blocks()[0].formulation();
    c.row("P7 formulation", form == SolidFormulation::BBar, form.name());
    hand_rows(&mut c, "P7 FB1 (BBar)", &report, &by_hand(&run, Wrong::Nothing));
    let plain = by_hand(&run, Wrong::PlainGradient);
    c.above(
        "NK3 F in place of F_bar, nodes",
        relative(&flat(&tensors(&report["cauchy_stress"]["nodes"])), &flat(&plain.nodes)),
        1e-6,
    );
    c.finish();
}

// ============================================================================ only the added fields change

fn fnv(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

/// The `.vtu` text without the four arrays of F-1011 (and the `<CellData>` block they alone fill).
fn without_the_new_arrays(text: &str) -> String {
    let mut out = String::new();
    let mut skip = false;
    for line in text.split_inclusive('\n') {
        let new = line.starts_with("<DataArray")
            && (line.contains("Name=\"cauchy_stress\"") || line.contains("Name=\"cauchy_von_mises\""));
        skip |= new;
        let cell_tag = line.trim_end() == "<CellData>" || line.trim_end() == "</CellData>";
        if !skip && !cell_tag {
            out.push_str(line);
        }
        if line.trim_end().ends_with("</DataArray>") {
            skip = false;
        }
    }
    out
}

/// A1 (ADR 1256): without the added fields the two case files with `[nonlinear]` have the digests recorded before F-1011
/// (ADR 0869 D1 and ADR 1002 R0).
#[test]
fn a_only_the_added_fields_change() {
    let mut c = Checks::new();
    for (name, report_before, vtu_before) in [
        ("nonlinear_block8", 0x00bbbf9a70c80ac8u64, 0x4cf53b8168cd7762u64),
        ("nonlinear_tolerances", 0xf3a5348d93d825cf, 0x7b06703f5af456ad),
    ] {
        let case = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("tests/solid_cases_si/{name}.toml"));
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1011").join(name);
        std::fs::create_dir_all(&dir).unwrap();
        let Ok(CaseRun::Nonlinear(run)) = run_solid_case_any(&case, Some(&dir)) else {
            panic!("{name}: not a nonlinear static run");
        };
        let mut report = run.report.clone();
        let map = report.as_object_mut().unwrap();
        map.remove("outputs");
        let had = map.remove("cauchy_stress").is_some();
        let r = fnv(serde_json::to_string(&report).unwrap().as_bytes());
        c.row(
            &format!("A1 {name} report"),
            had && r == report_before,
            &format!("{r:#018x} without cauchy_stress"),
        );
        let vtu = run
            .written
            .iter()
            .find(|p| p.extension().is_some_and(|e| e == "vtu"))
            .unwrap();
        let text = std::fs::read_to_string(vtu).unwrap();
        let old = without_the_new_arrays(&text);
        let v = fnv(old.as_bytes());
        c.row(
            &format!("A1 {name} vtu"),
            old.len() < text.len() && v == vtu_before,
            &format!("{v:#018x} without the four arrays"),
        );
    }
    c.finish();
}

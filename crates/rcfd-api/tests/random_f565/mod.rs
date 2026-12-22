//! F-565 (ADR 1278): what the test of the case file (`rcfd-api`) and that of the command (`rcfd-cli`) share: the texts of
//! the cantilever of ADR 0477, the library's route on the same model, and the numbers as written.

use rcfd_fem::builders::hex_box;
use rcfd_fem::harmonic::{HarmonicOptions, ModalBasis, ModalDamping};
use rcfd_fem::loads::nodal_load_vector;
use rcfd_fem::modal::{modal_analysis, ModalOptions};
use rcfd_fem::random::{Excitation, RandomRequest, RandomResponse, RandomSolver, Spectrum};
use rcfd_fem::{Constraint, Load, Material, SolidModel};
use rcfd_linalg::eigen::ResidualTest;
use std::path::Path;

/// The integration points: 64 elements of 8.
pub const POINTS: usize = 512;
/// The outputs: 9 nodes of 3 components.
pub const OUTPUTS: usize = 27;
/// The header of ADR 1278 D6.
pub const OUTPUT_HEADER: &str = "node,component,m0,rms,zero_crossing_rate";
/// The header of ADR 1278 D1.
pub const HEADER: &str = "point,x,y,z,rms_xx,rms_yy,rms_zz,rms_xy,rms_yz,rms_zx,rms_von_mises,von_mises_rate";
/// The patterns of the correlated case, not in name order.
pub const PATTERNS: [&str; 3] = ["c_axial", "a_tip", "b_side"];
/// Its correlation (determinant 0.56).
pub const RHO: [[f64; 3]; 3] = [[1.0, 0.5, -0.3], [0.5, 1.0, 0.2], [-0.3, 0.2, 1.0]];

const MODEL: &str = r#"title = "random cantilever"

[mesh]
element = "hex8"
lengths = [1.0, 0.1, 0.08]
divisions = [16, 2, 2]

[materials.steel]
youngs_modulus = 2.1e11
poisson_ratio = 0.3
density = 7850.0

[constraints.clamp]
set = "xmin"
components = ["x", "y", "z"]
"#;

const RANDOM: &str = r#"
[random_vibration]
modes = 8
tolerance = 1.0e-12
residual_test = "backward"
threads = 1
damping_ratio = 0.02
spectrum_frequencies = [5.0, 500.0, 2000.0]
spectrum_values = [1.0, 2.0, 0.5]
set = "xmax"
table = "random.csv"
stress = true
stress_table = "stress.csv"
"#;

fn load_text(name: &str) -> &'static str {
    match name {
        "a_tip" => "\n[loads.a_tip]\nkind = \"nodal_force\"\nset = \"xmax\"\nforce = [0.0, 1.0, 0.0]\n",
        "b_side" => "\n[loads.b_side]\nkind = \"traction\"\nset = \"zmax\"\ntraction = [0.0, 0.0, -100.0]\n",
        _ => "\n[loads.c_axial]\nkind = \"nodal_force\"\nset = \"xmax\"\nforce = [1.0, 0.0, 0.5]\n",
    }
}

fn load(name: &str) -> Load {
    match name {
        "a_tip" => Load::nodal_force("xmax", [0.0, 1.0, 0.0]),
        "b_side" => Load::traction("zmax", [0.0, 0.0, -100.0]),
        _ => Load::nodal_force("xmax", [1.0, 0.0, 0.5]),
    }
}

/// The case with these loads and further lines of `[random_vibration]`.
pub fn text_with(loads: &[&str], tail: &str) -> String {
    let loads: String = loads.iter().map(|n| load_text(n)).collect();
    format!("{MODEL}{loads}{RANDOM}{tail}")
}

/// A1: the three loads as one pattern, with `[analysis] type = "random"`.
pub fn force_text() -> String {
    text_with(
        &["a_tip", "b_side", "c_axial"],
        "excitation = \"force\"\n\n[analysis]\ntype = \"random\"\n",
    )
}

/// A2: the base acceleration along (0, 1, 1) under the log-log table.
pub fn base_text() -> String {
    text_with(
        &[],
        "excitation = \"base\"\ndirection = [0.0, 1.0, 1.0]\ninterpolation = \"log_log\"\n",
    )
}

/// A3 (with a matrix) and A4 (without): the three loads as patterns.
pub fn patterns_text(correlation: Option<&str>) -> String {
    let rho = correlation.map_or(String::new(), |c| format!("correlation = {c}\n"));
    text_with(
        &["a_tip", "b_side", "c_axial"],
        &format!("patterns = [\"c_axial\", \"a_tip\", \"b_side\"]\n{rho}"),
    )
}

/// The matrix of A3 as text.
pub fn rho_text() -> String {
    format!("{RHO:?}")
}

fn model(loads: &[&str]) -> SolidModel {
    let mut m = SolidModel::new(hex_box([0.0; 3], [1.0, 0.1, 0.08], [16, 2, 2]).unwrap());
    m.add_material("all", Material::isotropic_elastic(2.1e11, 0.3, 7850.0, 0.0).unwrap())
        .unwrap();
    for c in 0..3 {
        m.add_constraint(Constraint::displacement("xmin", c, 0.0)).unwrap();
    }
    for n in loads {
        m.add_load(load(n)).unwrap();
    }
    m
}

/// The random input of a library run.
pub enum Input {
    /// The loads as one pattern.
    One,
    /// A base acceleration along (0, 1, 1), log-log.
    Base,
    /// [`PATTERNS`] with a correlation.
    Several(Option<Vec<Vec<f64>>>),
}

/// The library call on a model built by library calls, and the node of each output.
pub fn library(input: Input) -> (RandomResponse, Vec<usize>) {
    let all = ["a_tip", "b_side", "c_axial"];
    let m = match input {
        Input::Base => model(&[]),
        _ => model(&all),
    };
    let modal = ModalOptions::new(8)
        .tolerance(1e-12)
        .residual_test(ResidualTest::Backward)
        .threads(1);
    let basis = ModalBasis::from_result(&modal_analysis(&m, &modal).unwrap()).unwrap();
    let options = HarmonicOptions::new(ModalDamping::Ratio(0.02))
        .static_correction(false)
        .threads(1);
    let solver = RandomSolver::new(&m, basis, &options).unwrap();
    let (f, g) = (vec![5.0, 500.0, 2000.0], vec![1.0, 2.0, 0.5]);
    let excitation = match input {
        Input::One => Excitation::force(nodal_load_vector(&m, &[]).unwrap(), Spectrum::new(f, g).unwrap()),
        Input::Base => Excitation::base([0.0, 1.0, 1.0], Spectrum::log_log(f, g).unwrap()).unwrap(),
        Input::Several(rho) => {
            let patterns = PATTERNS
                .iter()
                .map(|n| nodal_load_vector(&model(&[n]), &[]).unwrap())
                .collect();
            Excitation::forces(patterns, vec![Spectrum::new(f, g).unwrap(); 3], rho).unwrap()
        }
    };
    let dofs = m.dof_map();
    let outputs: Vec<(usize, usize)> = m
        .mesh()
        .node_set("xmax")
        .unwrap()
        .iter()
        .flat_map(|&n| (0..3).map(move |c| (n, c)))
        .collect();
    let equations = outputs.iter().map(|&(n, c)| dofs.equation(n, c).unwrap()).collect();
    let response = solver
        .response(&m, &excitation, &RandomRequest::new(equations).stress(true))
        .unwrap();
    (response, outputs.iter().map(|o| o.0).collect())
}

/// Numbers of a run: per output the node, `m0`, rms and zero-crossing rate; per integration point the position, the six rms stresses,
/// the rms von Mises stress and its rate (NaN: none).
pub struct Numbers {
    pub outputs: Vec<[f64; 4]>,
    pub points: Vec<[f64; 11]>,
}

/// The numbers of a library response.
pub fn of_library((r, nodes): &(RandomResponse, Vec<usize>)) -> Numbers {
    let s = r.stress.as_ref().unwrap();
    Numbers {
        outputs: r
            .moments
            .iter()
            .zip(nodes)
            .map(|(m, &n)| [n as f64, m.m0, m.rms(), m.zero_crossing_rate().unwrap()])
            .collect(),
        points: (0..s.covariance.len())
            .map(|p| {
                std::array::from_fn(|k| match k {
                    0..=2 => s.positions[p][k],
                    3..=8 => s.rms(p, k - 3),
                    9 => s.rms_von_mises(p),
                    _ => s.von_mises_rate(p).unwrap_or(f64::NAN),
                })
            })
            .collect(),
    }
}

/// The rows of a table: its header checked, the cells after the first `skip` read as numbers (NaN: an empty cell).
fn rows<const N: usize>(file: &Path, header: &str, skip: usize) -> Vec<(Vec<String>, [f64; N])> {
    let text = std::fs::read_to_string(file).unwrap();
    let mut lines = text.lines();
    assert_eq!(lines.next(), Some(header));
    lines
        .map(|l| {
            let cells: Vec<&str> = l.split(',').collect();
            assert_eq!(cells.len(), skip + N, "{l}");
            let number = |k: usize| match cells[skip + k] {
                "" => f64::NAN,
                x => x.parse().unwrap(),
            };
            let names = cells[..skip].iter().map(|c| c.to_string()).collect();
            (names, std::array::from_fn(number))
        })
        .collect()
}

/// The numbers written into `dir`; the points are in their order, and the outputs are the components 0, 1, 2 of each node.
pub fn of_files(dir: &Path) -> Numbers {
    let outputs = rows(&dir.join("random.csv"), OUTPUT_HEADER, 2);
    assert!(outputs
        .iter()
        .enumerate()
        .all(|(i, (n, _))| n[1] == (i % 3).to_string()));
    let points = rows(&dir.join("stress.csv"), HEADER, 1);
    assert!(points.iter().enumerate().all(|(p, (n, _))| n[0] == p.to_string()));
    Numbers {
        outputs: outputs
            .into_iter()
            .map(|(n, [m0, rms, rate])| [n[0].parse().unwrap(), m0, rms, rate])
            .collect(),
        points: points.into_iter().map(|r| r.1).collect(),
    }
}

/// `(numbers whose bits differ, numbers compared)`; a different count of rows counts every number.
pub fn differing(a: &Numbers, b: &Numbers) -> (usize, usize) {
    let flat = |n: &Numbers| -> Vec<u64> {
        let o = n.outputs.iter().flatten();
        o.chain(n.points.iter().flatten()).map(|x| x.to_bits()).collect()
    };
    let (x, y) = (flat(a), flat(b));
    if a.outputs.len() != b.outputs.len() || x.len() != y.len() {
        return (x.len().max(y.len()), y.len());
    }
    (x.iter().zip(&y).filter(|(p, q)| p != q).count(), y.len())
}

/// The three refusals of the acceptance (R1 to R3): the text, the key, the start of its line and the words of the message.
pub fn acceptance_refusals() -> [(String, &'static str, &'static str, Vec<&'static str>); 3] {
    let base = patterns_text(Some(&rho_text()));
    [
        (
            base.replace(
                "spectrum_values = [1.0, 2.0, 0.5]",
                "spectrum_values = [1.0, -2.0, 0.5]",
            ),
            "random_vibration.spectrum_values",
            "spectrum_values",
            vec!["index 1 is -2"],
        ),
        (
            base.replace("[5.0, 500.0, 2000.0]", "[5.0, 2000.0, 500.0]"),
            "random_vibration.spectrum_frequencies",
            "spectrum_frequencies",
            vec!["not increasing: index 2"],
        ),
        (
            patterns_text(Some("[[1.0, 0.9, -0.9], [0.9, 1.0, 0.9], [-0.9, 0.9, 1.0]]")),
            "random_vibration.correlation",
            "correlation",
            vec!["not positive semi-definite", "pivot 2"],
        ),
    ]
}

/// The one-based line that starts with `start`.
pub fn line_with(text: &str, start: &str) -> Option<usize> {
    text.lines().position(|l| l.starts_with(start)).map(|i| i + 1)
}

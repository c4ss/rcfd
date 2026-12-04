//! F-732 (ADR 0984): catchers for the mutations of the opt-in backtracking of the incompatible-mode update (ADR 0655 D1).
//! K1: the driver's line search with the backtracking on the punch block of ADR 0649 DB4 (`8^3`, `a = 0.25`, seed
//! `0xF719_0008`, rule L), with the line search alone as its control (K1n); K2: the backtracking alone on the plain element
//! (`Off`) on the `4^3` block at `a = 0.25` (seed `0xF719_0004`), with the default as its control (K2n). Each against the
//! F-bar Hex8 on the same mesh (K1f, K2f against ADR 0655's values), with ADR 0655's limits of c5. Through the library's
//! public API only; the helpers that build the set-up are copies of those of `si_eas_hg6.rs` (existing tests are not
//! edited). Every value is required finite before it is compared; a failed solve is a non-finite measure.

use rcfd_core::vec3::Vec3;
use rcfd_fem::builders::{hex_box, BOX_FACES};
use rcfd_fem::material::HyperelasticEnergy;
use rcfd_fem::nl_incompatible::IncompatibleStabilisation;
use rcfd_fem::nonlinear::{solve, tangent, NewtonOptions, NonlinearResult};
use rcfd_fem::{BlockProperty, Constraint, Material, SolidFormulation, SolidMesh, SolidModel};
use rcfd_linalg::eigen::{count_below, lowest_eigenpairs, SubspaceOptions};
use rcfd_linalg::skyline::SkylineOrdering;
use rcfd_linalg::CsrMatrix;
use std::collections::BTreeSet;

/// Measured values against their limits; every value is printed, the test fails at the end if any missed.
struct Checks(Vec<String>);

impl Checks {
    fn new() -> Checks {
        Checks(Vec::new())
    }
    fn at_most(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value.is_finite() && value <= limit;
        println!(
            "{name}: {value:.4e} (limit <= {limit:e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{name} = {value:e} > {limit:e}"));
        }
    }
    fn above(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value.is_finite() && value > limit;
        println!(
            "{name}: {value:.4e} (limit > {limit:e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{name} = {value:e} <= {limit:e}"));
        }
    }
    fn holds(&mut self, name: &str, ok: bool) {
        println!("{name}: {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(name.to_string());
        }
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:#?}", self.0);
    }
}

/// SplitMix64 from a seed.
struct Rng(u64);

impl Rng {
    fn uniform(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        (z >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
    }
}

fn rebuild(mesh: &SolidMesh, nodes: Vec<Vec3>) -> SolidMesh {
    let mut out = SolidMesh::new(nodes).unwrap();
    for b in mesh.blocks() {
        out.add_block(b.kind(), b.connectivity().to_vec()).unwrap();
    }
    for name in mesh.node_set_names() {
        out.add_node_set(name, mesh.node_set(name).unwrap().to_vec()).unwrap();
    }
    for name in mesh.element_set_names() {
        out.add_element_set(name, mesh.element_set(name).unwrap().to_vec())
            .unwrap();
    }
    for name in mesh.surface_set_names() {
        out.add_surface_set(name, mesh.surface_set(name).unwrap().to_vec())
            .unwrap();
    }
    out
}

/// The interior nodes moved by `amp h (2U - 1)` per component, three draws per interior node in node order (ADR 0649 D2).
fn distort(mesh: &SolidMesh, n: usize, amp: f64, seed: u64) -> SolidMesh {
    let mut boundary = BTreeSet::new();
    for f in BOX_FACES {
        boundary.extend(mesh.node_set(f).unwrap().iter().copied());
    }
    let mut rng = Rng(seed);
    let h = 1.0 / n as f64;
    let mut nodes = mesh.nodes().to_vec();
    for (i, p) in nodes.iter_mut().enumerate() {
        if !boundary.contains(&i) {
            for v in p.iter_mut() {
                *v += amp * h * (2.0 * rng.uniform() - 1.0);
            }
        }
    }
    rebuild(mesh, nodes)
}

fn nodes_where(mesh: &SolidMesh, set: &str, keep: impl Fn(&Vec3) -> bool) -> Vec<usize> {
    mesh.node_set(set)
        .unwrap()
        .iter()
        .copied()
        .filter(|&n| keep(&mesh.nodes()[n]))
        .collect()
}

/// The block of ADR 0636 reading c1 on `n^3` with the punch and corner sets, moved at `a = 0.25` (seeds of ADR 0649).
fn block_mesh(n: usize) -> SolidMesh {
    let mut mesh = hex_box([0.0; 3], [1.0, 1.0, 1.0], [n, n, n]).unwrap();
    let tol = 1e-9;
    let punch = nodes_where(&mesh, "zmax", |p| p[0] <= 0.5 + tol && p[1] <= 0.5 + tol);
    let corner = nodes_where(&mesh, "zmax", |p| (p[0] - 1.0).abs() < tol && (p[1] - 1.0).abs() < tol);
    mesh.add_node_set("punch", punch).unwrap();
    mesh.add_node_set("corner", corner).unwrap();
    let seed = match n {
        4 => 0xF719_0004,
        8 => 0xF719_0008,
        _ => unreachable!(),
    };
    distort(&mesh, n, 0.25, seed)
}

const MU: f64 = 1.0e6;
const NU: f64 = 0.49;
const DELTA: f64 = 0.1;

fn material() -> Material {
    let kappa = 2.0 * MU * (1.0 + NU) / (3.0 * (1.0 - 2.0 * NU));
    Material::hyperelastic(HyperelasticEnergy::neo_hookean(MU, kappa).unwrap(), 1000.0).unwrap()
}

/// A solve of the punch block: the element, its rule, the line search and the backtracking.
#[derive(Clone, Copy)]
struct Setup {
    formulation: SolidFormulation,
    rule: IncompatibleStabilisation,
    line_search: bool,
    backtracking: bool,
}

struct Run {
    model: SolidModel,
    prescribed: BTreeSet<usize>,
    result: Option<NonlinearResult>,
    r: f64,
    w: f64,
    error: String,
}

/// The confined punch of ADR 0649 DB4 at `DELTA`, `NewtonOptions::new(10).threads(4)`; `(R = -sum r_z / mu, w_c)`.
fn run_block(mesh: &SolidMesh, tag: &str, s: Setup) -> Run {
    let mut mesh = mesh.clone();
    if s.formulation != SolidFormulation::Full {
        mesh.set_block_property(0, BlockProperty::solid(s.formulation)).unwrap();
    }
    let mut m = SolidModel::new(mesh);
    m.set_incompatible_stabilisation(s.rule);
    m.add_material("all", material()).unwrap();
    m.set_incompatible_mode_backtracking(s.backtracking);
    let mut prescribed = BTreeSet::new();
    for (set, comp, value) in [
        ("xmin", 0, 0.0),
        ("xmax", 0, 0.0),
        ("ymin", 1, 0.0),
        ("ymax", 1, 0.0),
        ("zmin", 2, 0.0),
        ("punch", 2, -DELTA),
    ] {
        m.add_constraint(Constraint::displacement(set, comp, value)).unwrap();
        for &nd in m.mesh().node_set(set).unwrap() {
            prescribed.insert(m.dof_map().equation(nd, comp).unwrap());
        }
    }
    let options = NewtonOptions::new(10).threads(4).line_search(s.line_search);
    let (result, r, w, error) = match solve(&m, &[], &[], &options) {
        Ok(res) => {
            let punch = m.mesh().node_set("punch").unwrap().to_vec();
            let corner = m.mesh().node_set("corner").unwrap()[0];
            let re = res.result.reactions().unwrap();
            let dofs = res.result.dofs();
            let rz: f64 = punch.iter().map(|&n| re[dofs.equation(n, 2).unwrap()]).sum();
            let wc = res.result.displacement(corner)[2];
            println!(
                "{tag}: R/mu {:.8}, w_c {wc:+.8}, increments {}",
                -rz / MU,
                res.steps.len()
            );
            (Some(res), -rz / MU, wc, String::new())
        }
        Err(e) => {
            println!("{tag}: solve failed: {e}");
            (None, f64::NAN, f64::NAN, e.to_string())
        }
    };
    Run {
        model: m,
        prescribed,
        result,
        r,
        w,
        error,
    }
}

/// SL: `(negative eigenvalues of K_ff, lowest eigenvalue / largest diagonal)` at the converged state; NaN where a step fails.
fn stability(run: &Run) -> (f64, f64) {
    let Some(res) = run.result.as_ref() else {
        return (f64::NAN, f64::NAN);
    };
    let Ok(k) = tangent(&run.model, res.result.displacement_values(), &res.states, Some(4)) else {
        return (f64::NAN, f64::NAN);
    };
    let free: Vec<usize> = (0..k.n).filter(|e| !run.prescribed.contains(e)).collect();
    let mut pos = vec![usize::MAX; k.n];
    for (i, &e) in free.iter().enumerate() {
        pos[e] = i;
    }
    let mut t = Vec::new();
    for (row, &e) in free.iter().enumerate() {
        for p in k.row_ptr[e]..k.row_ptr[e + 1] {
            let c = pos[k.col[p]];
            if c != usize::MAX {
                t.push((row, c, k.val[p]));
            }
        }
    }
    let kff = CsrMatrix::from_triplets(free.len(), t);
    let n = kff.n;
    let dmax = kff.diag().iter().fold(0.0f64, |w, v| w.max(v.abs()));
    let id = CsrMatrix::from_triplets(n, (0..n).map(|i| (i, i, 1.0)).collect());
    let neg = count_below(&kff, &id, 0.0, &SkylineOrdering::Rcm)
        .map(|c| c as f64)
        .unwrap_or(f64::NAN);
    let low = lowest_eigenpairs(&kff, &id, 1, &SubspaceOptions::default())
        .map(|e| e.values[0] / dmax)
        .unwrap_or(f64::NAN);
    (neg, low)
}

fn rel(a: f64, b: f64) -> f64 {
    (a / b - 1.0).abs()
}

/// The rows of a remedy against F-bar (ADR 0655 c5): converged, `e_R`, `e_w`, and SL.
fn remedy_rows(ch: &mut Checks, id: &str, run: &Run, f: &Run) {
    ch.holds(&format!("{id}c converges"), run.result.is_some());
    ch.at_most(&format!("{id}r e_R = |R / R_Fbar - 1|"), rel(run.r, f.r), 0.10);
    ch.at_most(&format!("{id}w e_w = |w_c / w_Fbar - 1|"), rel(run.w, f.w), 0.10);
    let (neg, low) = stability(run);
    ch.at_most(&format!("{id}s negative eigenvalues of K_ff"), neg, 0.0);
    ch.above(&format!("{id}l lowest eigenvalue / max diagonal"), low, 0.0);
}

const FBAR: Setup = Setup {
    formulation: SolidFormulation::BBar,
    rule: IncompatibleStabilisation::Off,
    line_search: false,
    backtracking: false,
};

#[test]
/// K1 (ADR 0984): the line search with the backtracking on c1 (rule L, `8^3`), its control K1n and the reference K1f.
fn k1_line_search_with_backtracking_8_cubed_rule_l() {
    let mut ch = Checks::new();
    let mesh = block_mesh(8);
    let rule_l = Setup {
        formulation: SolidFormulation::Incompatible,
        rule: IncompatibleStabilisation::LinearStress,
        line_search: true,
        backtracking: false,
    };
    let f = run_block(&mesh, "K1 F-bar 8^3", FBAR);
    ch.at_most("K1f F-bar |R / 0.34220247 - 1|", rel(f.r, 0.34220247), 1e-6);
    ch.at_most("K1f F-bar |w_c / 0.06389947 - 1|", rel(f.w, 0.06389947), 1e-6);
    let ls = run_block(&mesh, "K1n line search alone 8^3 rule L", rule_l);
    ch.holds("K1n the line search alone fails", ls.result.is_none());
    ch.holds("K1n its error names element 476", ls.error.starts_with("element 476:"));
    let both = run_block(
        &mesh,
        "K1 line search + backtracking 8^3 rule L",
        Setup {
            backtracking: true,
            ..rule_l
        },
    );
    remedy_rows(&mut ch, "K1", &both, &f);
    ch.finish();
}

#[test]
/// K2 (ADR 0984): the backtracking alone on the plain element (`Off`, `4^3`), its control K2n and the reference K2f.
fn k2_backtracking_alone_plain_element_4_cubed() {
    let mut ch = Checks::new();
    let mesh = block_mesh(4);
    let plain = Setup {
        formulation: SolidFormulation::Incompatible,
        rule: IncompatibleStabilisation::Off,
        line_search: false,
        backtracking: false,
    };
    let f = run_block(&mesh, "K2 F-bar 4^3", FBAR);
    ch.at_most("K2f F-bar |R / 0.38316202 - 1|", rel(f.r, 0.38316202), 1e-6);
    ch.at_most("K2f F-bar |w_c / 0.07044819 - 1|", rel(f.w, 0.07044819), 1e-6);
    let d = run_block(&mesh, "K2n default 4^3 Off", plain);
    ch.holds("K2n the default fails", d.result.is_none());
    ch.holds("K2n its error names element 53", d.error.starts_with("element 53:"));
    let bt = run_block(
        &mesh,
        "K2 backtracking 4^3 Off",
        Setup {
            backtracking: true,
            ..plain
        },
    );
    remedy_rows(&mut ch, "K2", &bt, &f);
    ch.finish();
}

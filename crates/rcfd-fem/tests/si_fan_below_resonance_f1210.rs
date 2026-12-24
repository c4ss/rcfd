//! F-1210 (ADR 1510): the response of the demonstration blade of ADR 1118 at one tenth and one twentieth of its first
//! frequency against the modal amplification. The references are written here: the formula from the mode vectors, a solution
//! by conjugate gradients without any mode, and the complex mode sum. Checks B0 to B4, C1 and N1. Test code only; the
//! material is nominal and the damping assumed, nothing is validated against a measured blade.

use rcfd_fem::builders::computer_fan_blade_tet10;
use rcfd_fem::constraint::{prescribed_equations, reduce};
use rcfd_fem::harmonic::{HarmonicLoad, HarmonicOptions, HarmonicSolver, ModalBasis, ModalDamping};
use rcfd_fem::loads::nodal_load_vector;
use rcfd_fem::modal::ModalOptions;
use rcfd_fem::rotating::{RotatingOptions, RotatingPart, SpeedModes};
use rcfd_fem::{Constraint, Load, Material, SolidModel};
use rcfd_linalg::eigen::ResidualTest;
use rcfd_linalg::skyline::SkylineLdlt;
use rcfd_linalg::CsrMatrix;
use rcfd_mesh::fan_design::ComputerFan;
use std::f64::consts::PI;

const ZETA: f64 = 0.01;
/// `(omega / omega_1)^2` at one tenth and one twentieth of the first frequency.
const Q: [f64; 2] = [1.0 / 100.0, 1.0 / 400.0];

fn blade() -> SolidModel {
    let mut m = SolidModel::new(computer_fan_blade_tet10(&ComputerFan::default(), 0, [12, 2, 8]).unwrap());
    m.add_material("all", Material::isotropic_elastic(2.5e9, 0.38, 1300.0, 0.0).unwrap())
        .unwrap();
    for c in 0..3 {
        m.add_constraint(Constraint::displacement("hub", c, 0.0)).unwrap();
    }
    m
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

fn norm3(v: [f64; 3]) -> f64 {
    dot(&v, &v).sqrt()
}

/// `(a - w2 m) x` by the test's own loop; `a` and `m` have one pattern.
fn apply(a: &CsrMatrix, m: &CsrMatrix, w2: f64, x: &[f64]) -> Vec<f64> {
    (0..a.n)
        .map(|r| {
            (a.row_ptr[r]..a.row_ptr[r + 1])
                .map(|p| (a.val[p] - w2 * m.val[p]) * x[a.col[p]])
                .sum()
        })
        .collect()
}

/// Reference 2: `(k - w2 m) x = f` on the equations `free` by conjugate gradients with the diagonal as preconditioner.
fn conjugate_gradients(k: &CsrMatrix, m: &CsrMatrix, w2: f64, f: &[f64], free: &[bool]) -> Vec<f64> {
    let n = k.n;
    let mask = |v: Vec<f64>| -> Vec<f64> { v.iter().zip(free).map(|(x, &on)| if on { *x } else { 0.0 }).collect() };
    let mut diagonal = vec![1.0; n];
    for (r, d) in diagonal.iter_mut().enumerate() {
        for p in k.row_ptr[r]..k.row_ptr[r + 1] {
            if k.col[p] == r {
                *d = k.val[p] - w2 * m.val[p];
            }
        }
    }
    let precondition = |r: &[f64]| -> Vec<f64> { r.iter().zip(&diagonal).map(|(a, d)| a / d).collect() };
    let mut x = vec![0.0; n];
    let mut r = mask(f.to_vec());
    let target = 1e-13 * dot(&r, &r).sqrt();
    let mut z = precondition(&r);
    let mut p = z.clone();
    let mut rz = dot(&r, &z);
    for step in 0..200_000 {
        if dot(&r, &r).sqrt() <= target {
            println!("conjugate gradients, w2 {w2:.4e}: {step} steps");
            return x;
        }
        let ap = mask(apply(k, m, w2, &p));
        let curvature = dot(&p, &ap);
        assert!(curvature > 0.0, "the matrix is not positive definite");
        let alpha = rz / curvature;
        for i in 0..n {
            x[i] += alpha * p[i];
            r[i] -= alpha * ap[i];
        }
        z = precondition(&r);
        let next = dot(&r, &z);
        for i in 0..n {
            p[i] = z[i] + next / rz * p[i];
        }
        rz = next;
    }
    panic!("conjugate gradients did not converge");
}

/// The mean of `x` over the Tet10 faces of the set `tip` (weight `A/3` at each mid-edge node).
fn tip(model: &SolidModel, x: &[f64]) -> [f64; 3] {
    let mesh = model.mesh();
    let dofs = model.dof_map();
    let (mut sum, mut area) = ([0.0; 3], 0.0);
    for f in mesh.surface_set("tip").unwrap() {
        let n = mesh.face_nodes(*f);
        let at = |i: usize| mesh.nodes()[n[i]];
        let side = |i: usize| [0, 1, 2].map(|c| at(i)[c] - at(0)[c]);
        let (p, q) = (side(1), side(2));
        let a = 0.5
            * norm3([
                p[1] * q[2] - p[2] * q[1],
                p[2] * q[0] - p[0] * q[2],
                p[0] * q[1] - p[1] * q[0],
            ]);
        area += a;
        for &node in &n[3..6] {
            for (c, s) in sum.iter_mut().enumerate() {
                *s += a / 3.0 * x[dofs.equation(node, c).unwrap()];
            }
        }
    }
    sum.map(|s| s / area)
}

/// Every row; without `heavy` those of the conjugate gradients (B3, C1) are left out, and the static solution of the
/// references is the solver side's `x0`, which C1 showed to be the same within 2e-10.
fn check(heavy: bool) {
    let model = blade();
    let modal = ModalOptions::new(4)
        .tolerance(1e-12)
        .residual_test(ResidualTest::Backward);
    let options = RotatingOptions::new(4).modal(modal);
    let part = RotatingPart::new(&model, [0.0, 0.0, 1.0], [0.0; 3], &options).unwrap();
    let speeds: Vec<f64> = (0..=16).map(|j| 250.0 * f64::from(j) * 2.0 * PI / 60.0).collect();
    let table = part.campbell(&speeds).unwrap();
    let crossing = table.crossings(4).into_iter().find(|c| c.track == 0).unwrap().speed;
    let SpeedModes::Modes(mut modes) = part.modes(crossing).unwrap() else {
        panic!("loss of stiffness at the crossing")
    };
    let (k, m) = (part.operator(crossing), part.mass());
    let n = k.n;
    let form = |a: &CsrMatrix, x: &[f64]| dot(x, &apply(a, a, 0.0, x));
    for phi in &mut modes.modes {
        let s = form(m, phi).sqrt();
        phi.iter_mut().for_each(|x| *x /= s);
    }
    let mut loaded = model.clone();
    loaded.add_load(Load::pressure("pressure", 1.0)).unwrap();
    let load = nodal_load_vector(&loaded, &[]).unwrap();

    // The solver's side (ADR 1118 D4).
    let fixed = prescribed_equations(&model, &[]).unwrap();
    let reduced = reduce(&k, &vec![0.0; n], &fixed).unwrap();
    let rhs: Vec<f64> = reduced.free().iter().map(|&e| load[e]).collect();
    let mut x0 = vec![0.0; n];
    let solved = SkylineLdlt::factor(&reduced.matrix).unwrap().solve(&rhs);
    for (&e, v) in reduced.free().iter().zip(solved) {
        x0[e] = v;
    }
    let mut correction = x0.clone();
    for (phi, l) in modes.modes.iter().zip(&modes.eigenvalues) {
        let p = dot(phi, &load) / l;
        correction.iter_mut().zip(phi).for_each(|(c, f)| *c -= p * f);
    }
    let settings = HarmonicOptions::new(ModalDamping::Ratio(ZETA)).static_correction(false);
    let solver = HarmonicSolver::new(&model, ModalBasis::from_result(&modes).unwrap(), &settings).unwrap();
    let still = norm3(tip(&model, &x0));
    let force = HarmonicLoad::real(load.clone()).unwrap();
    let ratio = Q.map(|q| {
        let r = solver.response(&force, (q * modes.eigenvalues[0]).sqrt()).unwrap();
        let re: Vec<f64> = r.re.iter().zip(&correction).map(|(a, b)| a + b).collect();
        norm3(tip(&model, &re)).hypot(norm3(tip(&model, &r.im))) / still
    });

    // References 1 and 3: the mode sum written out, with Rayleigh quotients and the static solution of reference 2.
    let mut free = vec![true; n];
    for &node in model.mesh().node_set("hub").unwrap() {
        (0..3).for_each(|c| free[model.dof_map().equation(node, c).unwrap()] = false);
    }
    let static_field = if heavy {
        conjugate_gradients(&k, m, 0.0, &load, &free)
    } else {
        x0.clone()
    };
    let t = tip(&model, &static_field);
    let t2 = dot(&t, &t);
    let lambda: Vec<f64> = modes.modes.iter().map(|phi| form(&k, phi) / form(m, phi)).collect();
    let d: Vec<[f64; 3]> = modes
        .modes
        .iter()
        .zip(&lambda)
        .map(|(phi, l)| tip(&model, phi).map(|v| v * dot(phi, &load) / l))
        .collect();
    let share: Vec<f64> = d.iter().map(|v| dot(&t, v) / t2).collect();
    let share_rest = 1.0 - share.iter().sum::<f64>();
    let across = norm3([0, 1, 2].map(|c| d[0][c] - share[0] * t[c])) / t2.sqrt();
    println!(
        "crossing {crossing:.6} rad/s, frequencies {:.4?} Hz, shares {share:.6?}, correction {share_rest:.6}, mode 1 across {across:.3e}",
        lambda.iter().map(|l| l.sqrt() / (2.0 * PI)).collect::<Vec<_>>()
    );
    let formula = |q: f64| -> f64 {
        let modes: f64 = share
            .iter()
            .zip(&lambda)
            .map(|(s, l)| s / (1.0 - q * lambda[0] / l))
            .sum();
        modes + share_rest
    };
    let complex = |q: f64| -> f64 {
        let (mut re, mut im) = (t, [0.0; 3]);
        for (v, l) in d.iter().zip(&lambda) {
            let b2 = q * lambda[0] / l;
            let (x, y) = (1.0 - b2, 2.0 * ZETA * b2.sqrt());
            let size = x * x + y * y;
            for c in 0..3 {
                re[c] += v[c] * (x / size - 1.0);
                im[c] -= v[c] * y / size;
            }
        }
        norm3(re).hypot(norm3(im)) / t2.sqrt()
    };
    let direct = Q.map(|q| {
        if !heavy {
            return f64::NAN;
        }
        let x = conjugate_gradients(&k, m, q * lambda[0], &load, &free);
        norm3(tip(&model, &x)) / t2.sqrt()
    });

    let off = |a: f64, b: f64| (a / b - 1.0).abs();
    let mut missed = Vec::new();
    let mut row = |name: &str, value: f64, limit: f64, at_most: bool| {
        let ok = if at_most { value <= limit } else { value >= limit };
        let sign = if at_most { "<=" } else { ">=" };
        println!(
            "{name}: {value:.4e}, limit {sign} {limit:e} {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            missed.push(name.to_string());
        }
    };
    row("B0 crossing speed", (crossing - 313.965).abs(), 5e-4, true);
    for (i, q) in Q.into_iter().enumerate() {
        println!(
            "q {q}: solver {:.9}, formula {:.9}, direct {:.9}, complex sum {:.9}; excess over formula's {:.6}, over direct's {:.6}",
            ratio[i],
            formula(q),
            direct[i],
            complex(q),
            (ratio[i] - 1.0) / (formula(q) - 1.0),
            (ratio[i] - 1.0) / (direct[i] - 1.0)
        );
    }
    row("B1 formula at 1/10", off(ratio[0], formula(Q[0])), 1e-3, true);
    row("B2 static value at 1/20", (ratio[1] - 1.0).abs(), 5e-3, true);
    if heavy {
        row("B3 direct at 1/10", off(ratio[0], direct[0]), 1e-3, true);
        row("B3 direct at 1/20", off(ratio[1], direct[1]), 1e-3, true);
        row("C1 static tip", off(t2.sqrt(), still), 1e-8, true);
    }
    row("B4 complex sum at 1/10", off(ratio[0], complex(Q[0])), 1e-8, true);
    row("B4 complex sum at 1/20", off(ratio[1], complex(Q[1])), 1e-8, true);
    row("N1 no amplification", (ratio[0] - 1.0).abs(), 1e-3, false);
    assert!(missed.is_empty(), "missed: {missed:?}");
}

#[test]
fn the_blade_below_resonance_follows_the_modal_amplification() {
    check(false);
}

#[test]
#[ignore = "heavy (ADR 1510), about one minute: run once with --ignored; adds the solution without modes (B3, C1)"]
fn the_blade_below_resonance_against_a_solution_without_modes() {
    check(true);
}

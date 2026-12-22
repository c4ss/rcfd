//! F-1211 (ADR 1296): `prestress` of `[transient.speed_history]`, the stiffness of the centrifugal pre-stress and the Euler
//! term. The rod of ADR 1121 with a tip traction settles to the static result of F-396's `K_eff` (S1, S2, N1); a short rod
//! about an oblique axis against an integration written here (T1, N3); the refusals (E1); the cost record (K1, ignored).

use rcfd_api::case::Diagnostic;
use rcfd_api::solid_case::{
    dynamic_vtu_string, run_dynamic, speed_history_loads, DynamicOutcome, DynamicRun, SolidCase,
};
use rcfd_core::vec3::{cross, norm, sub, Vec3};
use rcfd_fem::assemble::stiffness;
use rcfd_fem::loads::nodal_load_vector;
use rcfd_fem::mass::consistent;
use rcfd_fem::rotating::{coriolis_matrix, spin_softening_mass, RotatingOptions, RotatingPart};
use rcfd_fem::transient::{Integrator, LoadHistory, LoadTable, Method, TransientOptions};
use rcfd_fem::{Load, SolidModel};
use rcfd_linalg::CsrMatrix;
use std::path::Path;
use std::time::Instant;

const STEEL_ROD: &str = "youngs_modulus = 2.0e11\npoisson_ratio = 0.0\ndensity = 7850.0\n";
const CLAMP: &str = "[constraints.hub]\nset = \"xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n";
const TIP: &str = "[loads.tip]\nkind = \"traction\"\nset = \"xmax\"\ntraction = [0.0, 1.0e6, 1.0e6]\n\n";

/// The rod with `tables` (constraints, loads and others) and the lines of `[transient]` and of its speed history.
fn rod(divisions: [usize; 3], tables: &str, transient: &str, history: &str) -> String {
    format!(
        "[mesh]\nelement = \"hex8\"\norigin = [0.5, -0.05, -0.05]\nlengths = [1.0, 0.1, 0.1]\ndivisions = {divisions:?}\n\n\
         [materials.steel]\n{STEEL_ROD}\n{tables}[transient]\nmethod = \"generalised_alpha\"\n{transient}\n\
         [transient.speed_history]\n{history}"
    )
}

fn parse(text: &str) -> Result<SolidCase, Vec<Diagnostic>> {
    SolidCase::parse_toml_in(text, Path::new(env!("CARGO_MANIFEST_DIR")))
}

fn run(text: &str) -> DynamicRun {
    let case = parse(text).unwrap_or_else(|d| panic!("{d:?}"));
    run_dynamic(case.build().unwrap_or_else(|d| panic!("{d:?}"))).unwrap_or_else(|d| panic!("{d:?}"))
}

/// The displacement and the velocity after the last step.
fn last(run: &DynamicRun) -> [&[f64]; 2] {
    match &run.outcome {
        DynamicOutcome::Transient(h) => [&h.displacement, &h.velocity],
        _ => panic!("not a transient run"),
    }
}

fn difference(got: &[f64], want: &[f64]) -> f64 {
    assert_eq!(got.len(), want.len());
    let size = want.iter().fold(0.0f64, |m, x| m.max(x.abs()));
    assert!(size > 0.0);
    got.iter().zip(want).fold(0.0f64, |m, (a, b)| m.max((a - b).abs())) / size
}

// ------------------------------------------------------------------------------------ dense matrices, written for the test

type Dense = Vec<Vec<f64>>;

fn dense(a: &CsrMatrix) -> Dense {
    let mut out = vec![vec![0.0; a.n]; a.n];
    for (r, row) in out.iter_mut().enumerate() {
        for p in a.row_ptr[r]..a.row_ptr[r + 1] {
            row[a.col[p]] += a.val[p];
        }
    }
    out
}

/// `sum_j c_j A_j`.
fn sum(terms: &[(f64, &Dense)]) -> Dense {
    let n = terms[0].1.len();
    let entry = |i: usize, j: usize| terms.iter().map(|(c, a)| c * a[i][j]).sum();
    (0..n).map(|i| (0..n).map(|j| entry(i, j)).collect()).collect()
}

fn product(a: &Dense, x: &[f64]) -> Vec<f64> {
    a.iter().map(|r| r.iter().zip(x).map(|(p, q)| p * q).sum()).collect()
}

/// Gauss elimination with row pivoting.
fn solve(mut a: Dense, mut b: Vec<f64>) -> Vec<f64> {
    let n = b.len();
    for k in 0..n {
        let p = (k..n).max_by(|&i, &j| a[i][k].abs().total_cmp(&a[j][k].abs())).unwrap();
        a.swap(k, p);
        b.swap(k, p);
        let pivot = a[k].clone();
        for i in k + 1..n {
            let f = a[i][k] / pivot[k];
            if f != 0.0 {
                for j in k..n {
                    a[i][j] -= f * pivot[j];
                }
                b[i] -= f * b[k];
            }
        }
    }
    for k in (0..n).rev() {
        let s: f64 = (k + 1..n).map(|j| a[k][j] * b[j]).sum();
        b[k] = (b[k] - s) / a[k][k];
    }
    b
}

/// The equations of the nodes off the hub (x > 0.5), in the order of the model.
fn free(model: &SolidModel) -> Vec<usize> {
    let dofs = model.dof_map();
    let mut out = Vec::new();
    for (node, x) in model.mesh().nodes().iter().enumerate() {
        if x[0] > 0.5 + 1e-9 {
            out.extend((0..3).map(|c| dofs.equation(node, c).unwrap()));
        }
    }
    out.sort_unstable();
    out
}

fn block(a: &Dense, free: &[usize]) -> Dense {
    free.iter().map(|&i| free.iter().map(|&j| a[i][j]).collect()).collect()
}

fn pick(x: &[f64], free: &[usize]) -> Vec<f64> {
    free.iter().map(|&i| x[i]).collect()
}

// --------------------------------------------------------------------------------------------- the settling to K_eff

const SPEED: f64 = 300.0;
const Z: Vec3 = [0.0, 0.0, 1.0];

/// The difference of the settled run with `keys` from the static solve of F-396's operator with `softening`.
fn settled(keys: &str, softening: bool) -> f64 {
    let history =
        format!("times = [0.0, 1.0, 2.0]\nspeeds = [0.0, {SPEED:?}, {SPEED:?}]\naxis = [0.0, 0.0, 1.0]\n{keys}");
    let tables = format!("{CLAMP}{TIP}");
    let r = run(&rod(
        [20, 1, 1],
        &tables,
        "time_step = 0.01\nsteps = 200\nrho_inf = 0.0\n",
        &history,
    ));
    let model = &r.setup.model;
    let options = RotatingOptions::new(1).spin_softening(softening);
    let k_eff = RotatingPart::new(model, Z, [0.0; 3], &options).unwrap().operator(SPEED);
    let mut loaded = model.clone();
    loaded.add_load(Load::centrifugal(Z, [0.0; 3], SPEED)).unwrap();
    let f = nodal_load_vector(&loaded, &[]).unwrap();
    let free = free(model);
    let want = solve(block(&dense(&k_eff), &free), pick(&f, &free));
    difference(&pick(last(&r)[0], &free), &want)
}

#[test]
fn s1_s2_n1_constant_speed_settles_to_the_static_result_of_k_eff() {
    let s1 = settled("coriolis = true\nspin_softening = true\nprestress = true\n", true);
    println!("S1 {s1:.3e} (limit <= 1e-8)");
    let s2 = settled("prestress = true\n", false);
    println!("S2 {s2:.3e} (limit <= 1e-8)");
    let n1 = settled("coriolis = true\nspin_softening = true\n", true);
    println!("N1 {n1:.3e} (limit >= 1e-2)");
    assert!(s1 <= 1e-8, "S1");
    assert!(s2 <= 1e-8, "S2");
    assert!(n1 >= 1e-2, "N1");
}

// ------------------------------------------------------------------------------------ the twin, integrated by the test

const TIMES: [f64; 3] = [0.0, 0.0975, 0.2];
const SPEEDS: [f64; 3] = [0.0, 300.0, 50.0];
const OBLIQUE: Vec3 = [1.0, 2.0, 2.0];
const ORIGIN: Vec3 = [0.1, -0.2, 0.05];

/// The segment of the table that holds `t`, from the right.
fn segment(t: f64) -> usize {
    usize::from(t >= TIMES[1])
}

fn slope(t: f64) -> f64 {
    let i = segment(t);
    (SPEEDS[i + 1] - SPEEDS[i]) / (TIMES[i + 1] - TIMES[i])
}

fn speed(t: f64) -> f64 {
    let i = segment(t);
    SPEEDS[i] + slope(t) * (t - TIMES[i])
}

/// The displacement and the velocity after 40 steps of 0.005 of the generalised-alpha method with `rho_inf = 0.5`, on the
/// free equations; the Euler term times `euler`.
fn twin(model: &SolidModel, euler: f64) -> [Vec<f64>; 2] {
    let free = free(model);
    let size = norm(OBLIQUE);
    let a = OBLIQUE.map(|x| x / size);
    let dofs = model.dof_map();
    let nodes = model.mesh().nodes();
    let m = dense(&consistent(model).unwrap());
    // From the scalar mass m_ab: E = m_ab [a x], M_perp = m_ab (I - a a^T).
    let n = m.len();
    let (mut e, mut p) = (vec![vec![0.0; n]; n], vec![vec![0.0; n]; n]);
    let unit = |j: usize| [0, 1, 2].map(|k| if k == j { 1.0 } else { 0.0 });
    for na in 0..nodes.len() {
        for nb in 0..nodes.len() {
            let mab = m[dofs.equation(na, 0).unwrap()][dofs.equation(nb, 0).unwrap()];
            for j in 0..3 {
                let turned = cross(a, unit(j));
                for i in 0..3 {
                    let (r, c) = (dofs.equation(na, i).unwrap(), dofs.equation(nb, j).unwrap());
                    e[r][c] = mab * turned[i];
                    p[r][c] = mab * (unit(j)[i] - a[i] * a[j]);
                }
            }
        }
    }
    // The loads of x - p: the matrices act on that linear field.
    let mut arm = vec![0.0; n];
    for (node, x) in nodes.iter().enumerate() {
        let d = sub(*x, ORIGIN);
        for c in 0..3 {
            arm[dofs.equation(node, c).unwrap()] = d[c];
        }
    }
    let centrifugal = pick(&product(&p, &arm), &free);
    let tangential = pick(&product(&e, &arm), &free);
    let own = pick(&nodal_load_vector(model, &[]).unwrap(), &free);
    let part = RotatingPart::new(model, OBLIQUE, ORIGIN, &RotatingOptions::new(1)).unwrap();
    let sigma = block(&dense(part.unit_geometric_stiffness()), &free);
    let k = block(&dense(&stiffness(model).unwrap()), &free);
    let (m, e, p) = (block(&m, &free), block(&e, &free), block(&p, &free));

    let rho = 0.5;
    let (am, af) = ((2.0 * rho - 1.0) / (rho + 1.0), rho / (rho + 1.0));
    let (gamma, beta) = (0.5 - am + af, (1.0 - am + af) * (1.0 - am + af) / 4.0);
    let dt = 0.005;
    let load = |t: f64| -> Vec<f64> {
        let (w, al) = (speed(t), slope(t));
        (0..free.len())
            .map(|i| own[i] + w * w * centrifugal[i] - al * tangential[i])
            .collect()
    };
    let len = free.len();
    let (mut u, mut v) = (vec![0.0; len], vec![0.0; len]);
    let mut acc = solve(m.clone(), load(0.0));
    for step in 0..40 {
        let (t0, t1) = (step as f64 * dt, (step + 1) as f64 * dt);
        let w = speed(t0 + (1.0 - af) * dt);
        let al = (1.0 - af) * slope(t1) + af * slope(t0);
        let stiff = sum(&[(1.0, &k), (w * w, &sigma), (-w * w, &p), (euler * al, &e)]);
        // The displacement and velocity of the step with a_{n+1} = 0, then the equation at the alpha points.
        let ut: Vec<f64> = (0..len)
            .map(|i| u[i] + dt * v[i] + dt * dt * (0.5 - beta) * acc[i])
            .collect();
        let vt: Vec<f64> = (0..len).map(|i| v[i] + dt * (1.0 - gamma) * acc[i]).collect();
        let mix = |x: &[f64], y: &[f64]| -> Vec<f64> { (0..len).map(|i| (1.0 - af) * x[i] + af * y[i]).collect() };
        let f = mix(&load(t1), &load(t0));
        let (ku, gv, ma) = (
            product(&stiff, &mix(&ut, &u)),
            product(&e, &mix(&vt, &v)),
            product(&m, &acc),
        );
        let rhs = (0..len).map(|i| f[i] - am * ma[i] - 2.0 * w * gv[i] - ku[i]).collect();
        let s = sum(&[
            (1.0 - am, &m),
            ((1.0 - af) * gamma * dt * 2.0 * w, &e),
            ((1.0 - af) * beta * dt * dt, &stiff),
        ]);
        acc = solve(s, rhs);
        u = (0..len).map(|i| ut[i] + beta * dt * dt * acc[i]).collect();
        v = (0..len).map(|i| vt[i] + gamma * dt * acc[i]).collect();
    }
    [u, v]
}

#[test]
fn t1_n3_the_case_equals_an_integration_written_in_the_test() {
    let history = format!(
        "times = {TIMES:?}\nspeeds = {SPEEDS:?}\naxis = {OBLIQUE:?}\norigin = {ORIGIN:?}\ncoriolis = true\n\
         spin_softening = true\nprestress = true\n"
    );
    let tables = format!("{CLAMP}{TIP}");
    let r = run(&rod(
        [4, 1, 1],
        &tables,
        "time_step = 0.005\nsteps = 40\nrho_inf = 0.5\n",
        &history,
    ));
    let model = &r.setup.model;
    let free = free(model);
    let got = last(&r).map(|x| pick(x, &free));
    let want = twin(model, 1.0);
    let t1 = [0, 1].map(|i| difference(&got[i], &want[i]));
    println!(
        "T1 displacement {:.3e}, velocity {:.3e} (limit <= 1e-8 each)",
        t1[0], t1[1]
    );
    let n3 = difference(&got[0], &twin(model, 0.0)[0]);
    println!("N3 {n3:.3e} (limit >= 1e-6)");
    assert!(t1.iter().all(|&x| x <= 1e-8), "T1");
    assert!(n3 >= 1e-6, "N3");
}

// ------------------------------------------------------------------------------------------------------- the refusals

#[test]
fn e1_what_the_key_does_not_take_is_refused_at_the_key() {
    let key = "transient.speed_history.prestress";
    let mut missed = Vec::new();
    let node = "[node_sets.corner]\nbox_min = [0.4, -0.06, -0.06]\nbox_max = [0.6, -0.04, -0.04]\n\n\
                [constraints.hub]\nset = \"corner\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n";
    let with = |table: &str| format!("{CLAMP}{table}\n");
    for (name, tables, value) in [
        (
            "a shell section",
            with("[shell_sections.s]\nelement_set = \"all\"\nthickness = 0.01\nmaterial = \"steel\"\n"),
            "true",
        ),
        (
            "a support",
            with("[supports.tip]\nset = \"xmax\"\ncomponent = \"x\"\nstiffness = 1.0e6\n"),
            "true",
        ),
        (
            "a linear constraint",
            with("[linear_constraints.tip]\nset = \"xmax\"\ndirection = [0.0, 1.0, 0.0]\n"),
            "true",
        ),
        (
            "a rigid set",
            with("[rigid_sets.tip]\nset = \"xmax\"\nreference = [1.5, 0.0, 0.0]\n"),
            "true",
        ),
        (
            "a load-only set",
            with("[load_only.tip]\nelement_set = \"all\"\n"),
            "true",
        ),
        (
            "a centrifugal load",
            with("[loads.own]\nkind = \"centrifugal\"\naxis = [0.0, 0.0, 1.0]\nspeed = 10.0\n"),
            "true",
        ),
        ("a rod held by a node", node.to_string(), "true"),
        ("[nonlinear]", with("[nonlinear]\nsteps = 2\n"), "true"),
        ("prestress = 1", CLAMP.to_string(), "1"),
    ] {
        let history = format!("times = [0.0, 1.0]\nspeeds = [0.0, 1.0]\naxis = [0.0, 0.0, 1.0]\nprestress = {value}\n");
        let problems = |history: &str| {
            let text = rod([4, 1, 1], &tables, "time_step = 0.01\nsteps = 2\n", history);
            let found = match parse(&text) {
                Err(d) => d,
                Ok(case) => case.build().err().unwrap_or_default(),
            };
            (text, found)
        };
        let (text, found) = problems(&history);
        let line = text.lines().position(|l| l.starts_with("prestress")).map(|i| i + 1);
        let hit = found.iter().find(|d| d.path == key && d.line == line && line.is_some());
        // Without the key nothing names it.
        let quiet = !problems(&history.replace(&format!("prestress = {value}\n"), ""))
            .1
            .iter()
            .any(|d| d.path == key);
        println!("E1 {name}: {:?}", hit.map(|d| &d.message));
        if hit.is_none() || !quiet {
            missed.push(format!("{name}: {found:?}"));
        }
    }
    assert!(missed.is_empty(), "E1 {missed:?}");
}

#[test]
fn b1_false_gives_the_bytes_of_a_case_without_the_key() {
    for older in ["", "coriolis = true\nspin_softening = true\n"] {
        let bytes = |key: &str| {
            let history = format!("times = [0.0, 0.5]\nspeeds = [0.0, 300.0]\naxis = [0.0, 0.0, 1.0]\n{older}{key}");
            let tables = format!("{CLAMP}{TIP}");
            let r = run(&rod(
                [20, 1, 1],
                &tables,
                "time_step = 0.01\nsteps = 50\nrho_inf = 0.5\n",
                &history,
            ));
            (r.report.to_string(), dynamic_vtu_string(&r).unwrap().unwrap())
        };
        let (without, off, on) = (bytes(""), bytes("prestress = false\n"), bytes("prestress = true\n"));
        println!("B1 false: equal {}, true: equal {}", without == off, without == on);
        assert!(without == off && without != on, "B1");
    }
}

// ---------------------------------------------------------------------------------------------------------- the cost

/// K1, a record without a limit: the rule of ADR 1296 D5 against a stiffness frozen until `omega^2` has changed by 1
/// percent of its maximum (a staircase speed in the integrator, the loads those of the ramp; the Euler term left out of
/// both runs that are compared, because a staircase has no slope).
#[test]
#[ignore = "a cost record of about a minute, not a check (ADR 1296 K1)"]
fn k1_cost_of_factoring_at_every_step() {
    let (dt, steps) = (0.01, 100u64);
    let history = "times = [0.0, 1.0]\nspeeds = [0.0, 300.0]\naxis = [0.0, 0.0, 1.0]\n";
    let tables = format!("{CLAMP}{TIP}");
    let case = parse(&rod(
        [40, 4, 4],
        &tables,
        "time_step = 0.01\nsteps = 100\nrho_inf = 0.0\n",
        history,
    ))
    .unwrap();
    let setup = case.build().unwrap();
    let model = &setup.model;
    let table = setup.speed_history.clone().unwrap();
    let mut loads = speed_history_loads(model, &table, dt, steps).unwrap();
    loads.push(LoadHistory::model_loads(model, LoadTable::constant(1.0, 0.0, 2.0).unwrap()).unwrap());
    let c = coriolis_matrix(model, Z, None).unwrap();
    let p = spin_softening_mass(model, Z, None).unwrap();
    let part = RotatingPart::new(model, Z, [0.0; 3], &RotatingOptions::new(1)).unwrap();
    let nothing = CsrMatrix::from_triplets(c.n, (0..c.n).map(|i| (i, i, 0.0)).collect());

    let ramp = table.omega_table().unwrap();
    let mut points = vec![(0.0, 0.0)];
    let mut frozen = 0.0f64;
    for n in 1..=steps {
        let w = ramp.value(n as f64 * dt).unwrap();
        if (w * w - frozen * frozen).abs() > 0.01 * SPEED * SPEED {
            let middle = (n as f64 - 0.5) * dt;
            points.push((middle - 1e-3 * dt, frozen));
            points.push((middle + 1e-3 * dt, w));
            frozen = w;
        }
    }
    points.push((1.0 + dt, frozen));
    let stairs = LoadTable::new(points).unwrap();

    let go = |name: &str, speed: &LoadTable, euler: &CsrMatrix| {
        let options = TransientOptions::new(dt).method(Method::GeneralisedAlpha { rho_inf: 0.0 });
        let mut it = Integrator::new(model, &loads, &options)
            .unwrap()
            .with_rotation(Some(&c), Some(&p), speed.clone())
            .unwrap()
            .with_prestress(part.unit_geometric_stiffness(), euler)
            .unwrap();
        it.start(0.0, &vec![0.0; c.n], &vec![0.0; c.n]).unwrap();
        let clock = Instant::now();
        it.run(steps).unwrap();
        let (time, count) = (clock.elapsed().as_secs_f64(), it.rotating_factorisations());
        println!(
            "K1 {name}: {} equations, {steps} steps, {count} factorisations, {time:.2} s",
            c.n
        );
        it.displacement().unwrap()
    };
    go("every change, with the Euler term", &ramp, &c);
    let exact = go("every change", &ramp, &nothing);
    let kept = go("1 percent of omega^2", &stairs, &nothing);
    println!(
        "K1 difference of the last displacements {:.3e}",
        difference(&kept, &exact)
    );
}

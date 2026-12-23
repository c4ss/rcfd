//! F-798 (ADR 1391): the hinged cylindrical roof of thickness 6.35 through both limit points and its snap-back against Table
//! 9d of Sze, Liu and Lo (2004), Finite Elem. Anal. Des. 40, 1551-1569 (`Pmax = 3000`, 24 x 24 S4R, Riks). Checks R0, U, L, D,
//! S, W, N, C, Q, H, F and the controls NC1, NC2. The quarter model is that of ADR 0522 D5 with another thickness (copied: a
//! test file cannot import another). Every value is printed.

use rcfd_fem::arclength::{trace, ArcLengthOptions, PathPoint};
use rcfd_fem::nonlinear::NewtonOptions;
use rcfd_fem::solve::{solve_static, StaticOptions};
use rcfd_fem::{BlockProperty, Constraint, ElementKind, Load, Material, SolidMesh, SolidModel};
use std::time::Instant;

/// Measured values against their limits; every value is printed, the test fails at the end if any missed (a NaN misses).
struct Checks(Vec<String>);

impl Checks {
    fn new() -> Checks {
        Checks(Vec::new())
    }
    fn at_most(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value <= limit;
        println!(
            "{name}: {value:.4e} (limit <= {limit:e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{name} = {value:e} > {limit:e}"));
        }
    }
    fn above(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value > limit;
        println!(
            "{name}: {value:.4e} (limit > {limit:e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{name} = {value:e} not > {limit:e}"));
        }
    }
    fn holds(&mut self, name: &str, ok: bool, detail: &str) {
        println!("{name}: {detail} {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(format!("{name}: {detail}"));
        }
    }
    fn record(&mut self, name: &str, value: f64) {
        println!("{name}: {value:.6e} (recorded)");
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:#?}", self.0);
    }
}

// ------------------------------------------------------------------------------------ the published reference (R0)

/// `Pmax` of Sze, Liu and Lo (2004), Figure 9a.
const P_MAX: f64 = 3000.0;
/// Table 9d, `(P/Pmax, -W_C)`, in the order of the path.
const TABLE_9D: [(f64, f64); 36] = [
    (0.0517, 1.846),
    (0.1182, 5.271),
    (0.1583, 8.257),
    (0.1837, 10.799),
    (0.1914, 11.904),
    (0.1953, 12.892),
    (0.1950, 13.752),
    (0.1901, 14.472),
    (0.1806, 15.050),
    (0.1671, 15.501),
    (0.1323, 16.145),
    (0.0923, 16.602),
    (0.0504, 16.915),
    (0.0083, 17.008),
    (-0.0312, 16.697),
    (-0.0622, 15.780),
    (-0.0739, 15.206),
    (-0.0861, 14.767),
    (-0.1001, 14.520),
    (-0.1142, 14.451),
    (-0.1247, 14.862),
    (-0.1288, 15.778),
    (-0.1271, 16.961),
    (-0.1196, 18.320),
    (-0.1055, 19.817),
    (-0.0825, 21.420),
    (-0.0484, 23.100),
    (-0.0006, 24.824),
    (0.0626, 26.565),
    (0.1427, 28.302),
    (0.2403, 30.023),
    (0.3559, 31.720),
    (0.4898, 33.388),
    (0.6417, 35.024),
    (0.8114, 36.626),
    (1.0313, 38.450),
];
/// The tabulated points of the rising branch below the upper limit (row D).
const RISING: usize = 5;

/// The extreme tabulated values: the upper and the lower limit load, the largest deflection before the snap-back and the
/// smallest after it.
struct Reference {
    upper: f64,
    lower: f64,
    w_1: f64,
    w_2: f64,
}

/// The indices of the upper limit, the first and the second turning point of the deflection and the lower limit in a path of
/// `(w, P)`, in this order of search (ADR 1391, "Extraction").
fn extremes(path: &[(f64, f64)]) -> Option<[usize; 4]> {
    let first = |from: usize, turns: &dyn Fn((f64, f64), (f64, f64)) -> bool| {
        (from..path.len().saturating_sub(1)).find(|&i| turns(path[i], path[i + 1]))
    };
    let upper = first(0, &|a, b| b.1 < a.1)?;
    let w_1 = first(upper, &|a, b| b.0 < a.0)?;
    let w_2 = first(w_1 + 1, &|a, b| b.0 > a.0)?;
    let lower = (upper..path.len()).min_by(|&i, &j| path[i].1.total_cmp(&path[j].1))?;
    Some([upper, w_1, w_2, lower])
}

fn reference() -> Reference {
    let path: Vec<(f64, f64)> = TABLE_9D.iter().map(|&(p, w)| (w, p * P_MAX)).collect();
    let [u, a, b, l] = extremes(&path).expect("the table has both limits and the snap-back");
    Reference {
        upper: path[u].1,
        lower: path[l].1,
        w_1: path[a].0,
        w_2: path[b].0,
    }
}

fn r0(ck: &mut Checks) {
    let r = reference();
    ck.holds(
        "R0 the extremes of Table 9d",
        (r.upper - 585.9).abs() < 1e-9 && (r.lower + 386.4).abs() < 1e-9 && r.w_1 == 17.008 && r.w_2 == 14.451,
        &format!("P_U {:.4}, P_L {:.4}, W_1 {}, W_2 {}", r.upper, r.lower, r.w_1, r.w_2),
    );
}

// ------------------------------------------------------------------------------------------ the roof (ADR 0522 D5)

const R_R: f64 = 2540.0;
const HALF_LENGTH: f64 = 254.0;
const THETA_0: f64 = 0.1;
const T_R: f64 = 6.35;
const E_R: f64 = 3102.75;
const NU_R: f64 = 0.3;
const P_QUARTER: f64 = 250.0;
const P_0: f64 = 1000.0;

fn grid_conn(ni: usize, nj: usize, tri: bool) -> Vec<usize> {
    let idx = |i: usize, j: usize| j * (ni + 1) + i;
    let mut conn = Vec::new();
    for j in 0..nj {
        for i in 0..ni {
            let (a, b, c, d) = (idx(i, j), idx(i + 1, j), idx(i + 1, j + 1), idx(i, j + 1));
            if tri {
                conn.extend_from_slice(&[a, b, c, a, c, d]);
            } else {
                conn.extend_from_slice(&[a, b, c, d]);
            }
        }
    }
    conn
}

/// The quarter roof of Shell4 (or Shell3) `n x n` with Young's modulus `e`; `clamped` also holds the hinge rotations
/// (NC2). Returns the model and the apex node.
fn roof_shell(n: usize, tri: bool, e: f64, clamped: bool) -> (SolidModel, usize) {
    roof_loaded(n, tri, e, clamped, 0)
}

/// The same roof with the quarter load on the crown (`patch = 0`), or spread evenly over the `patch x patch` elements at the
/// crown by the trapezoidal rule (ADR 1391 amendment 2).
fn roof_loaded(n: usize, tri: bool, e: f64, clamped: bool, patch: usize) -> (SolidModel, usize) {
    let mut nodes = Vec::new();
    for j in 0..=n {
        for i in 0..=n {
            let s = THETA_0 * i as f64 / n as f64;
            let y = HALF_LENGTH * j as f64 / n as f64;
            nodes.push([R_R * s.sin(), y, R_R * s.cos() - R_R]);
        }
    }
    let idx = |i: usize, j: usize| j * (n + 1) + i;
    let conn = grid_conn(n, n, tri);
    let ne = conn.len() / if tri { 3 } else { 4 };
    let kind = if tri { ElementKind::Shell3 } else { ElementKind::Shell4 };
    let mut mesh = SolidMesh::new(nodes).unwrap();
    mesh.add_block(kind, conn).unwrap();
    mesh.set_block_property(0, BlockProperty::shell(T_R).unwrap()).unwrap();
    mesh.add_element_set("all", (0..ne).collect()).unwrap();
    mesh.add_node_set("sym_x", (0..=n).map(|j| idx(0, j)).collect())
        .unwrap();
    mesh.add_node_set("sym_y", (0..=n).map(|i| idx(i, 0)).collect())
        .unwrap();
    mesh.add_node_set("hinge", (0..=n).map(|j| idx(n, j)).collect())
        .unwrap();
    mesh.add_node_set("apex", vec![idx(0, 0)]).unwrap();
    for j in 0..=patch {
        for i in 0..=patch {
            mesh.add_node_set(&format!("patch {i} {j}"), vec![idx(i, j)]).unwrap();
        }
    }
    let mut m = SolidModel::new(mesh);
    m.add_material("all", Material::isotropic_elastic(e, NU_R, 1.0, 0.0).unwrap())
        .unwrap();
    for c in [0, 4, 5] {
        m.add_constraint(Constraint::displacement("sym_x", c, 0.0)).unwrap();
    }
    for c in [1, 3, 5] {
        m.add_constraint(Constraint::displacement("sym_y", c, 0.0)).unwrap();
    }
    let held = if clamped { 6 } else { 3 };
    for c in 0..held {
        m.add_constraint(Constraint::displacement("hinge", c, 0.0)).unwrap();
    }
    if patch == 0 {
        m.add_load(Load::nodal_force("apex", [0.0, 0.0, -P_QUARTER])).unwrap();
    } else {
        let share = |i: usize| if i == 0 || i == patch { 0.5 } else { 1.0 } / patch as f64;
        for j in 0..=patch {
            for i in 0..=patch {
                let f = -P_QUARTER * share(i) * share(j);
                m.add_load(Load::nodal_force(&format!("patch {i} {j}"), [0.0, 0.0, f]))
                    .unwrap();
            }
        }
    }
    (m, idx(0, 0))
}

/// The vertex of the parabola through three points, if it is concave.
fn vertex(p: [(f64, f64); 3]) -> Option<(f64, f64)> {
    let [(x0, y0), (x1, y1), (x2, y2)] = p;
    let d01 = (y1 - y0) / (x1 - x0);
    let d12 = (y2 - y1) / (x2 - x1);
    let a = (d12 - d01) / (x2 - x0);
    if a.is_nan() || a >= 0.0 {
        return None;
    }
    let b = d01 - a * (x0 + x1);
    let xv = -b / (2.0 * a);
    let yv = y0 + d01 * (xv - x0) + a * (xv - x0) * (xv - x1);
    Some((xv, yv))
}

/// What one trace gives. The limits are NaN where the path does not have them.
struct Roof {
    upper: f64,
    lower: f64,
    w_1: f64,
    w_2: f64,
    at: Option<[usize; 4]>,
    stopped: bool,
    /// `(w, P)` of every point, `P` for the whole roof.
    path: Vec<(f64, f64)>,
    pivots: Vec<usize>,
}

fn swap(p: (f64, f64)) -> (f64, f64) {
    (p.1, p.0)
}

/// The extreme of the ordinate at point `i` by the parabola through it and its neighbours; `sign` is 1 for a maximum.
fn peak(path: &[(f64, f64)], i: usize, sign: f64) -> f64 {
    if i == 0 || i + 1 >= path.len() {
        return f64::NAN;
    }
    let p = [i - 1, i, i + 1].map(|k| (path[k].0, sign * path[k].1));
    sign * vertex(p).map_or(p[1].1, |v| v.1)
}

/// The trace of ADR 1391 with the arc length `step` times `0.03 sqrt(2 c)`.
fn follow(name: &str, model: &SolidModel, crown: usize, step: f64) -> Roof {
    let last = TABLE_9D[TABLE_9D.len() - 1].0 * P_MAX;
    follow_until(name, model, crown, step, &mut |p| p >= last)
}

/// The same trace, ended by `done` on the load of a converged point.
fn follow_until(name: &str, model: &SolidModel, crown: usize, step: f64, done: &mut dyn FnMut(f64) -> bool) -> Roof {
    let start = Instant::now();
    let lin = solve_static(model, &StaticOptions::default()).unwrap();
    let c: f64 = lin.displacement_values().iter().map(|x| x * x).sum();
    assert!(c > 0.0 && c.is_finite(), "{name}: load scale {c:e}");
    let options = ArcLengthOptions::new(step * 0.03 * (2.0 * c).sqrt())
        .load_scale(c)
        .max_points(1200)
        .newton(NewtonOptions::new(1));
    let mut stop = |p: &PathPoint| done(P_0 * p.load_factor);
    let trace = trace(model, &[], &[], &options, &[], &mut stop).unwrap();
    let qz = model.dof_map().equation(crown, 2).expect("crown u_z");
    let path: Vec<(f64, f64)> = trace
        .points
        .iter()
        .map(|p| (-p.displacement[qz], P_0 * p.load_factor))
        .collect();
    let turned: Vec<(f64, f64)> = path.iter().map(|&p| swap(p)).collect();
    let at = extremes(&path);
    let [upper, w_1, w_2, lower] = at.map_or([f64::NAN; 4], |[u, a, b, l]| {
        [
            peak(&path, u, 1.0),
            peak(&turned, a, 1.0),
            peak(&turned, b, -1.0),
            peak(&path, l, -1.0),
        ]
    });
    println!(
        "{name}: P_U {upper:.6e} P_L {lower:.6e} W_1 {w_1:.6e} W_2 {w_2:.6e} at {at:?}, {} points, {} halvings, stopped {}, \
         {:.1} s",
        path.len(),
        trace.points.iter().map(|p| p.halvings).sum::<usize>(),
        trace.stopped,
        start.elapsed().as_secs_f64()
    );
    let pivots: Vec<usize> = trace.points.iter().map(|p| p.negative_pivots).collect();
    for (i, (p, n)) in path.iter().zip(&pivots).enumerate() {
        println!("  {name} point {i}: w {:.6e} P {:.6e} negative pivots {n}", p.0, p.1);
    }
    Roof {
        upper,
        lower,
        w_1,
        w_2,
        at,
        stopped: trace.stopped,
        path,
        pivots,
    }
}

/// The same trace, ended when the load is positive again after the lower limit (ADR 1391 amendment 1).
fn follow_past_lower(name: &str, model: &SolidModel, crown: usize) -> Roof {
    let mut below = false;
    follow_until(name, model, crown, 1.0, &mut |p| {
        let done = below && p > 0.0;
        below |= p < 0.0;
        done
    })
}

/// The deflection at the load `p` of the rising branch: the root of the cubic through the four points around it.
fn w_at_load(path: &[(f64, f64)], p: f64) -> f64 {
    let Some(k) = (1..path.len()).find(|&k| path[k].1 >= p) else {
        return f64::NAN;
    };
    let from = k.saturating_sub(2).min(path.len() - 4);
    let near = &path[from..from + 4];
    let load = |w: f64| -> f64 {
        (0..4)
            .map(|i| {
                (0..4)
                    .filter(|&j| j != i)
                    .map(|j| (w - near[j].0) / (near[i].0 - near[j].0))
                    .product::<f64>()
                    * near[i].1
            })
            .sum()
    };
    let (mut a, mut b) = (path[k - 1].0, path[k].0);
    for _ in 0..60 {
        let m = 0.5 * (a + b);
        if load(m) < p {
            a = m;
        } else {
            b = m;
        }
    }
    0.5 * (a + b)
}

fn rel(value: f64, reference: f64) -> f64 {
    (value / reference - 1.0).abs()
}

/// The largest distance of the tabulated points from the traced polyline, in `(w/17.008, P/585.9)` (a record).
fn distance_of_table(path: &[(f64, f64)]) -> f64 {
    let r = reference();
    let scaled: Vec<(f64, f64)> = path.iter().map(|&(w, p)| (w / r.w_1, p / r.upper)).collect();
    TABLE_9D
        .iter()
        .map(|&(ratio, w)| {
            let q = (w / r.w_1, ratio * P_MAX / r.upper);
            scaled
                .windows(2)
                .map(|s| {
                    let (d, e) = ((s[1].0 - s[0].0, s[1].1 - s[0].1), (q.0 - s[0].0, q.1 - s[0].1));
                    let t = ((d.0 * e.0 + d.1 * e.1) / (d.0 * d.0 + d.1 * d.1)).clamp(0.0, 1.0);
                    (e.0 - t * d.0).hypot(e.1 - t * d.1)
                })
                .fold(f64::INFINITY, f64::min)
        })
        .fold(0.0, f64::max)
}

/// The rows U, L, D, S, W and N of one trace.
fn against_table(ck: &mut Checks, name: &str, f: &Roof) {
    let r = reference();
    ck.at_most(&format!("U {name}: upper limit load"), rel(f.upper, r.upper), 2e-2);
    ck.at_most(&format!("L {name}: lower limit load"), rel(f.lower, r.lower), 2e-2);
    let mut worst = 0.0_f64;
    for &(ratio, w) in &TABLE_9D[..RISING] {
        let e = w_at_load(&f.path, ratio * P_MAX) / w - 1.0;
        ck.record(&format!("{name}: deflection at P/Pmax {ratio} over {w}, less 1"), e);
        worst = if worst.is_nan() || e.is_nan() {
            f64::NAN
        } else {
            worst.max(e.abs())
        };
    }
    ck.at_most(&format!("D {name}: deflection of the rising branch"), worst, 2e-2);
    let ordered = f.at.is_some_and(|[u, a, b, l]| u < a && a < b && b < l);
    ck.holds(
        &format!("S {name}: upper limit, snap-back, lower limit in this order, stopped by the rule"),
        ordered && f.stopped,
        &format!("{:?}, stopped {}", f.at, f.stopped),
    );
    ck.at_most(&format!("W {name}: largest deflection W_1"), rel(f.w_1, r.w_1), 2e-2);
    ck.at_most(&format!("W {name}: smallest deflection W_2"), rel(f.w_2, r.w_2), 2e-2);
    if let Some([u, _, _, l]) = f.at {
        let inside = |v: &[usize], none: bool| v.iter().all(|&n| (n == 0) == none);
        let n = &f.pivots;
        ck.holds(
            &format!("N {name}: negative pivots none, some, none"),
            inside(&n[..u.saturating_sub(1)], true)
                && inside(&n[u + 2..l - 1], false)
                && inside(&n[(l + 2).min(n.len())..], true),
            &format!("largest {:?}", n.iter().max()),
        );
    }
    ck.record(&format!("{name}: P_U over 585.9, less 1"), f.upper / r.upper - 1.0);
    ck.record(&format!("{name}: P_L over -386.4, less 1"), f.lower / r.lower - 1.0);
    ck.record(
        &format!("{name}: P_U over the table's parabola 586.779, less 1"),
        f.upper / 586.779 - 1.0,
    );
    ck.record(
        &format!("{name}: P_L over the table's parabola -387.357, less 1"),
        f.lower / -387.357 - 1.0,
    );
    ck.record(
        &format!("{name}: largest distance of the table"),
        distance_of_table(&f.path),
    );
}

fn trace_of(name: &str, n: usize, tri: bool, step: f64) -> Roof {
    let (model, crown) = roof_shell(n, tri, E_R, false);
    follow(&format!("{name} {n} x {n}, step {step}"), &model, crown, step)
}

/// The rows of mesh 24 and the convergence over 12, 24, 48 (C, Q).
fn heavy(name: &str, tri: bool) {
    let mut ck = Checks::new();
    r0(&mut ck);
    let r = reference();
    let f = [12, 24, 48].map(|n| trace_of(name, n, tri, 1.0));
    against_table(&mut ck, &format!("{name} 24"), &f[1]);
    for (limit, p, reference) in [
        ("P_U", f.each_ref().map(|x| x.upper), r.upper),
        ("P_L", f.each_ref().map(|x| x.lower), r.lower),
    ] {
        let (d_1, d_2) = ((p[1] - p[0]).abs(), (p[2] - p[1]).abs());
        ck.holds(
            &format!("C {name} {limit}: the differences over 12, 24, 48 shrink"),
            d_2 < d_1,
            &format!("{d_1:.4e}, {d_2:.4e}"),
        );
        ck.at_most(&format!("Cb {name} {limit}: mesh 48 against 24"), rel(p[2], p[1]), 5e-3);
        ck.at_most(
            &format!("Q {name} {limit}: mesh 48 against the table"),
            rel(p[2], reference),
            2e-2,
        );
        ck.record(&format!("{name} {limit}: observed order"), (d_1 / d_2).log2());
        let richardson = p[2] + (p[2] - p[1]) / 3.0;
        ck.record(&format!("{name} {limit}: Richardson value with order 2"), richardson);
        ck.record(
            &format!("{name} {limit}: that over the table, less 1"),
            richardson / reference - 1.0,
        );
    }
    ck.finish();
}

#[test]
#[ignore = "ADR 1391 registered record (Shell4 on 12, 24, 48); run once with --ignored"]
fn heavy_shell4_meshes_12_24_48() {
    heavy("Shell4", false);
}

#[test]
#[ignore = "ADR 1391 known miss (Shell3 on 12, 24, 48): row C of the lower limit, differences 0.033 and 0.245"]
fn heavy_shell3_meshes_12_24_48_known_miss() {
    heavy("Shell3", true);
}

/// ADR 1391 amendment 1: the lower limit load of Shell3 on mesh 96 against the recorded values of meshes 24 and 48.
#[test]
#[ignore = "ADR 1391 known miss (Shell3 on 96, half an hour): differences 0.245 and 0.283 over meshes 24, 48, 96"]
fn c3d_shell3_mesh_96_lower_limit_known_miss() {
    const P_24: f64 = -385.2860;
    const P_48: f64 = -385.0407;
    let mut ck = Checks::new();
    let (m, crown) = roof_shell(96, true, E_R, false);
    let f = follow_past_lower("Shell3 96 x 96", &m, crown);
    let (d_1, d_2) = ((P_48 - P_24).abs(), (f.lower - P_48).abs());
    ck.holds(
        "C3d-1 the differences over 24, 48, 96 shrink",
        d_2 < d_1,
        &format!("{d_1:.4e}, {d_2:.4e}"),
    );
    ck.at_most("C3d-2 mesh 96 against 48", rel(f.lower, P_48), 5e-3);
    ck.record("Shell3 96: P_U over 585.9, less 1", f.upper / reference().upper - 1.0);
    ck.record("Shell3 96: P_L over -386.4, less 1", f.lower / reference().lower - 1.0);
    ck.finish();
}

/// The fast rows F4 and F3 on mesh 16.
#[test]
fn f4_shell4_16_against_table_9d() {
    let mut ck = Checks::new();
    r0(&mut ck);
    against_table(&mut ck, "Shell4 16", &trace_of("Shell4", 16, false, 1.0));
    ck.finish();
}

#[test]
fn f3_shell3_16_against_table_9d() {
    let mut ck = Checks::new();
    r0(&mut ck);
    against_table(&mut ck, "Shell3 16", &trace_of("Shell3", 16, true, 1.0));
    ck.finish();
}

/// Row H: the limit loads with twice and half the arc length.
#[test]
fn h_step_size_does_not_move_the_limits() {
    let mut ck = Checks::new();
    for (name, tri) in [("Shell4", false), ("Shell3", true)] {
        let base = trace_of(name, 12, tri, 1.0);
        for step in [2.0, 0.5] {
            let f = trace_of(name, 12, tri, step);
            ck.at_most(&format!("H {name} P_U, step {step}"), rel(f.upper, base.upper), 2e-3);
            ck.at_most(&format!("H {name} P_L, step {step}"), rel(f.lower, base.lower), 2e-3);
        }
    }
    ck.finish();
}

/// The negative controls: NC1 (Young's modulus times 1.05) and NC2 (clamped straight edges), Shell4 12 x 12.
#[test]
fn nc_controls_miss_the_table() {
    let mut ck = Checks::new();
    let r = reference();
    let base = trace_of("NC base Shell4", 12, false, 1.0);
    let (m, crown) = roof_shell(12, false, 1.05 * E_R, false);
    let stiff = follow("NC1 E x 1.05", &m, crown, 1.0);
    for (limit, p, q, reference) in [
        ("P_U", stiff.upper, base.upper, r.upper),
        ("P_L", stiff.lower, base.lower, r.lower),
    ] {
        ck.above(&format!("NC1 {limit} against the table"), rel(p, reference), 2e-2);
        ck.at_most(&format!("NC1 {limit} scales with E"), rel(p, 1.05 * q), 1e-3);
    }
    let (m, crown) = roof_shell(12, false, E_R, true);
    let clamped = follow("NC2 clamped", &m, crown, 1.0);
    ck.holds(
        "NC2 clamped edges: no upper limit, or one that misses the table",
        clamped.upper.is_nan() || rel(clamped.upper, r.upper) > 2e-2,
        &format!("P_U {:.4e}", clamped.upper),
    );
    ck.finish();
}

/// ADR 1391 amendment 2: the limit loads on `meshes`, the patch load 42.33 wide (`n / 6` elements) or the point load. The
/// signed steps and the drift `D = (4 s_2 - s_1) / 3` of the lower limit are records; no limit rests on them.
fn diagnose(name: &str, tri: bool, patch: bool, meshes: &[usize]) {
    let lower: Vec<f64> = meshes
        .iter()
        .map(|&n| {
            let (m, crown) = roof_loaded(n, tri, E_R, false, if patch { n / 6 } else { 0 });
            follow_past_lower(&format!("{name} {n} x {n}"), &m, crown).lower
        })
        .collect();
    let steps: Vec<f64> = lower.windows(2).map(|p| p[1] - p[0]).collect();
    println!("{name}: P_L {lower:.4?}, steps {steps:.4?}");
    if let [s_1, s_2] = steps[..] {
        println!("{name}: D {:.4}", (4.0 * s_2 - s_1) / 3.0);
    }
    assert!(
        lower.iter().all(|p| p.is_finite()),
        "{name}: a lower limit on every mesh"
    );
}

#[test]
#[ignore = "ADR 1391 amendment 2, record; the runs A0 and A2 are this test on a copy with another SHEAR_STABILISATION"]
fn diag_shell3_point_12_24_48() {
    diagnose("Shell3 point", true, false, &[12, 24, 48]);
}

#[test]
#[ignore = "ADR 1391 amendment 2, record L3; run once with --ignored"]
fn diag_shell3_patch_12_24_48() {
    diagnose("Shell3 patch", true, true, &[12, 24, 48]);
}

#[test]
#[ignore = "ADR 1391 amendment 2, record L4; run once with --ignored"]
fn diag_shell4_patch_12_24_48() {
    diagnose("Shell4 patch", false, true, &[12, 24, 48]);
}

#[test]
#[ignore = "ADR 1391 amendment 2, record on mesh 96 (up to an hour); run once with --ignored"]
fn diag_shell3_patch_96() {
    diagnose("Shell3 patch", true, true, &[96]);
}

#[test]
#[ignore = "ADR 1391 amendment 2, record K2 on mesh 96 (up to an hour); run once with --ignored"]
fn diag_shell4_point_96() {
    diagnose("Shell4 point", false, false, &[96]);
}

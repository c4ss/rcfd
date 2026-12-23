//! F-1289 (ADR 1356), check A: the error of a turning run with and without `[mesh.sliding] carry_interface_defect`, on the
//! annulus and the sector, Euler and BDF2, at four time steps, against a finer run without any interface (A0, AN, AT and the
//! measured A1), and against the frozen join (F). Limits, set-ups and the rule of the statement as registered in ADR 1356
//! before this file existed. The case texts are assembled, so `rules_w19c` E2 does not evaluate them.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_core::vec3::Vec3;
use std::f64::consts::TAU;

/// The turn by one cell of the rotor, 2.5 degrees, and the number of such turns.
const PITCH: f64 = TAU / 144.0;
const TURNS: usize = 6;
/// Cells around of the reference: 5 in a rotor cell, 6 in a stator cell.
const AROUND: usize = 720;
/// Steps per `PITCH`.
const STEPS: [usize; 4] = [4, 8, 16, 32];

const BASE: &str = r#"[mesh]
@MESH@
nz = 1
r_in = 1.0
r_out = 2.0
lz = 0.1
@SLIDING@
[physics]
nu = 0.01

[initial]
velocity_expression_x = "@UX@"
velocity_expression_y = "@UY@"

[boundaries.inner]
velocity = "fixed"

[boundaries.outer]
velocity = "fixed"

[boundaries.zmin]
velocity = "symmetry"

[boundaries.zmax]
velocity = "symmetry"

[solver]
@ALG@
convection = "central"
non_orthogonal_correctors = 6
momentum_rel_tol = 1e-10
pressure_rel_tol = 1e-10
pressure_abs_tol = 1e-14
momentum_max_iter = 5000
pressure_max_iter = 5000
dt = @DT@
end_time = 1000.0
"#;

fn met(id: &str, ok: bool, what: String) -> bool {
    println!("{id}: {what} -> {}", if ok { "met" } else { "MISSED" });
    ok
}

/// The case on `mesh`: the flow of the stream function `c (r^2 - 1)^2 (4 - r^2)^2 sin(m theta)` between walls at rest.
fn text(sector: bool, mesh: &str, sliding: &str, alg: &str, steps: usize) -> String {
    let (m, c) = if sector { (6.0, 0.05) } else { (3.0, 0.1) };
    let q = "((R^2 - 1) * (4 - R^2))";
    let (radial, around) = (
        format!("{:?} * {q}^2 / R * cos({m:?} * T)", c * m),
        format!("{:?} * {q} * R * (5 - 2 * R^2) * sin({m:?} * T)", -4.0 * c),
    );
    let place = |e: String| {
        e.replace('R', "sqrt((x / 1 [m])^2 + (y / 1 [m])^2)")
            .replace('T', "atan2(y / 1 [m], x / 1 [m])")
    };
    BASE.replace("@MESH@", mesh)
        .replace("@SLIDING@", sliding)
        .replace(
            "@UX@",
            &place(format!("1 [m/s] * ({radial} * cos(T) - ({around}) * sin(T))")),
        )
        .replace(
            "@UY@",
            &place(format!("1 [m/s] * ({radial} * sin(T) + ({around}) * cos(T))")),
        )
        .replace("@ALG@", alg)
        // the rotor turns at 1 rad/s
        .replace("@DT@", &format!("{:?}", PITCH / steps as f64))
}

/// One cell: radius, angle, volume, the radial, circumferential and axial velocity, the pressure.
#[derive(Clone, Copy)]
struct Cell {
    r: f64,
    angle: f64,
    volume: f64,
    u: Vec3,
    p: f64,
}

fn cells(s: &Simulation) -> Vec<Cell> {
    let f = s.pimple_solver().unwrap();
    let (x, v) = (f.geom.mesh.cell_centres(), f.geom.mesh.cell_volumes());
    (0..x.len())
        .map(|i| {
            let angle = x[i][1].atan2(x[i][0]);
            let (sin, cos) = angle.sin_cos();
            let u = f.u.values[i];
            Cell {
                r: x[i][0].hypot(x[i][1]),
                angle: angle.rem_euclid(TAU),
                volume: v[i],
                u: [cos * u[0] + sin * u[1], cos * u[1] - sin * u[0], u[2]],
                p: f.p.values[i],
            }
        })
        .collect()
}

/// The cells after each turn by `PITCH`, `steps` steps apart.
fn run(text: &str, steps: usize) -> Vec<Vec<Cell>> {
    let c = Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    let mut s = Simulation::new(&c).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    (0..TURNS)
        .map(|_| {
            for _ in 0..steps {
                s.step();
                assert!(s.failure().is_none(), "{:?}", s.failure());
            }
            cells(&s)
        })
        .collect()
}

/// The reference on one conformal block: `radial` cells across and `steps` steps per `PITCH`.
fn reference(sector: bool, radial: usize, steps: usize) -> Vec<Vec<Cell>> {
    let mesh = format!("generator = \"annulus_3d\"\nnx = {AROUND}\nny = {radial}");
    let alg = "algorithm = \"pimple\"\nn_outer = 2\nalpha_u = 1.0\nalpha_p = 1.0\ntime_scheme = \"bdf2\"";
    run(&text(sector, &mesh, "", alg, steps), steps)
}

/// The pair of ADR 1356 with its cells divided by `coarser` each way; the rotor turns, with or without the key, or the join is
/// frozen.
fn pair(sector: bool, coarser: usize, turns: Option<bool>, scheme: &str, steps: usize) -> Vec<Vec<Cell>> {
    let part = if sector { 6 } else { 1 };
    let kind = if sector {
        "annulus_3d_sector_cylindrical_interface\"\nsector_angle = 60.0"
    } else {
        "annulus_3d_cylindrical_interface\""
    };
    let across = 8 / coarser;
    let mesh = format!(
        "generator = \"{kind}\nr_interface = 1.5\nnx = {}\nnx_right = {}\nny = {across}\nny_right = {across}\nnz_right = 1",
        144 / part / coarser,
        120 / part / coarser
    );
    let table = turns.map_or_else(String::new, |carry| {
        let key = if carry { "carry_interface_defect = true\n" } else { "" };
        format!("\n[mesh.sliding]\nangular_velocity = 1.0\nrotor_walls = \"rest\"\n{key}")
    });
    let alg = format!("algorithm = \"piso\"\ntime_scheme = \"{scheme}\"");
    run(&text(sector, &mesh, &table, &alg, steps), steps)
}

/// The reference `fine` averaged over each cell of `coarse`, a cell of a pair coarsened by `coarser`.
fn averaged(fine: &[Cell], coarse: &[Cell], coarser: usize) -> Vec<Cell> {
    let radial = fine.len() / AROUND;
    let (dr, da) = (1.0 / radial as f64, TAU / AROUND as f64);
    let mut at = vec![usize::MAX; fine.len()];
    for (i, c) in fine.iter().enumerate() {
        let (j, k) = (((c.r - 1.0) / dr) as usize, (c.angle / da) as usize);
        assert_eq!(at[j * AROUND + k], usize::MAX, "two cells at one place");
        at[j * AROUND + k] = i;
    }
    let high = radial * coarser / 16;
    let mean = |c: &Cell| {
        let wide = coarser * if c.r < 1.5 { 5 } else { 6 };
        let first = c.angle / da - 0.5 * wide as f64;
        // beside the interface the centroid is up to 6e-3 off the middle angle (ADR 1356, amendment 4)
        assert!((first - first.round()).abs() < 0.05, "the cells do not nest: {first}");
        let first = first.round().rem_euclid(AROUND as f64) as usize;
        let low = ((c.r - 1.0) / (high as f64 * dr)) as usize * high;
        let mut m = Cell {
            u: [0.0; 3],
            p: 0.0,
            volume: 0.0,
            ..*c
        };
        for j in low..low + high {
            for k in first..first + wide {
                let f = &fine[at[j * AROUND + k % AROUND]];
                m.volume += f.volume;
                m.p += f.volume * f.p;
                (0..3).for_each(|a| m.u[a] += f.volume * f.u[a]);
            }
        }
        m.p /= m.volume;
        m.u = m.u.map(|x| x / m.volume);
        m
    };
    coarse.iter().map(mean).collect()
}

/// The cells of the frozen join `frozen` at the places of `turned`, one period further on or back on the sector.
fn matched(frozen: &[Cell], turned: &[Cell], sector: bool) -> Vec<Cell> {
    let period = if sector { TAU / 6.0 } else { TAU };
    let far = |a: &Cell, b: &Cell| {
        let d = (a.angle - b.angle).rem_euclid(period);
        (a.r - b.r).abs().max(d.min(period - d))
    };
    let nearest = |c: &Cell| {
        let f = frozen.iter().min_by(|a, b| far(a, c).total_cmp(&far(b, c))).unwrap();
        assert!(far(f, c) < 1e-9, "no frozen cell at r {}, angle {}", c.r, c.angle);
        *f
    };
    turned.iter().map(nearest).collect()
}

/// The measure of ADR 1356 at one time: the difference of velocity and of pressure (each less its mean) over the size of `b`,
/// by volume.
fn apart(a: &[Cell], b: &[Cell]) -> [f64; 2] {
    assert_eq!(a.len(), b.len());
    let total: f64 = a.iter().map(|c| c.volume).sum();
    let mean = |v: &[Cell]| a.iter().zip(v).map(|(w, c)| w.volume * c.p).sum::<f64>() / total;
    let (ma, mb) = (mean(a), mean(b));
    let (mut d, mut top) = ([0.0; 2], [0.0; 2]);
    for (x, y) in a.iter().zip(b) {
        for k in 0..3 {
            d[0] += x.volume * (x.u[k] - y.u[k]).powi(2);
            top[0] += x.volume * y.u[k].powi(2);
        }
        d[1] += x.volume * ((x.p - ma) - (y.p - mb)).powi(2);
        top[1] += x.volume * (y.p - mb).powi(2);
    }
    [0, 1].map(|i| (d[i] / top[i]).sqrt())
}

/// The root mean square over the times of `other`, which gives the cells to compare with at a time.
fn measure(a: &[Vec<Cell>], times: &[usize], other: impl Fn(usize) -> Vec<Cell>) -> [f64; 2] {
    let mut sum = [0.0; 2];
    for &t in times {
        let e = apart(&a[t], &other(t));
        (0..2).for_each(|i| sum[i] += e[i] * e[i]);
    }
    sum.map(|x| (x / times.len() as f64).sqrt())
}

/// The word of ADR 1356 for the ratios of one field.
fn word(ratios: &[f64]) -> &'static str {
    let (better, worse) = (ratios.iter().any(|r| *r <= 0.98), ratios.iter().any(|r| *r >= 1.02));
    assert!(ratios.iter().all(|r| r.is_finite()));
    if ratios.iter().all(|r| *r <= 0.98) {
        "helps"
    } else if better && worse {
        "mixed"
    } else if worse {
        "makes it worse"
    } else {
        "makes no difference that this mesh can show"
    }
}

const FIELDS: [&str; 2] = ["velocity", "pressure"];
const ALL: [usize; TURNS] = [0, 1, 2, 3, 4, 5];
/// The times at which the rotor of the pair with half the cells has turned by whole cells.
const EVEN: [usize; 3] = [1, 3, 5];

/// The word, or none when the reference cannot judge: A0 or AN missed (ADR 1356, amendment 2).
fn verdict(judged: bool, ratios: &[f64]) -> &'static str {
    if judged {
        word(ratios)
    } else {
        "not known"
    }
}

/// Prints every number of A on one pair and tells whether AN and AT are met, and whether A0 is.
fn accuracy(sector: bool) -> [bool; 2] {
    let name = if sector { "sector" } else { "annulus" };
    let (fine, near) = (reference(sector, 64, 16), reference(sector, 32, 8));
    let (mut ok, mut a0) = (true, true);
    let mut smallest = [f64::INFINITY; 2];
    // the ratios against the reference and against the frozen join, by field
    let mut ratios: [[Vec<f64>; 2]; 2] = Default::default();
    let mut cells_of_pair = Vec::new();
    for scheme in ["euler", "bdf2"] {
        for steps in STEPS {
            let [without, with] = [false, true].map(|carry| pair(sector, 1, Some(carry), scheme, steps));
            let frozen = pair(sector, 1, None, scheme, steps);
            let e = [&without, &with].map(|r| measure(r, &ALL, |t| averaged(&fine[t], &r[t], 1)));
            let f = [&without, &with].map(|r| measure(r, &ALL, |t| matched(&frozen[t], &r[t], sector)));
            let changed = measure(&with, &ALL, |t| without[t].clone());
            for (i, field) in FIELDS.iter().enumerate() {
                println!(
                    "A1 {name}, {scheme}, {steps} steps a cell, {field}: e0 {:.4e}, e1 {:.4e}, ratio {:.4}; F: {:.4e}, {:.4e}, ratio {:.4}",
                    e[0][i],
                    e[1][i],
                    e[1][i] / e[0][i],
                    f[0][i],
                    f[1][i],
                    f[1][i] / f[0][i]
                );
                ratios[0][i].push(e[1][i] / e[0][i]);
                ratios[1][i].push(f[1][i] / f[0][i]);
                smallest[i] = smallest[i].min(e[0][i]).min(e[1][i]);
                ok &= met(
                    "AT",
                    changed[i] >= 1e-6,
                    format!(
                        "{name}, {scheme}, {steps}, {field}: the key changes it by {:.2e} (at least 1e-6)",
                        changed[i]
                    ),
                );
            }
            if steps == 32 {
                let half = pair(sector, 2, Some(false), scheme, steps);
                let e0 = measure(&without, &EVEN, |t| averaged(&fine[t], &without[t], 1))[0];
                let r = measure(&half, &EVEN, |t| averaged(&fine[t], &half[t], 2))[0] / e0;
                ok &= met(
                    "AN",
                    r >= 2.0,
                    format!("{name}, {scheme}: half the cells, {r:.2} times the error (at least 2)"),
                );
            }
            cells_of_pair = without;
        }
    }
    // the two references over the cells of the pair, relative to the finer one
    let on_pair =
        |r: &[Vec<Cell>]| -> Vec<Vec<Cell>> { r.iter().zip(&cells_of_pair).map(|(r, c)| averaged(r, c, 1)).collect() };
    let (coarse_reference, fine_reference) = (on_pair(&near), on_pair(&fine));
    let own = measure(&coarse_reference, &ALL, |t| fine_reference[t].clone());
    for (i, field) in FIELDS.iter().enumerate() {
        let share = own[i] / 3.0 / smallest[i];
        a0 &= met(
            "A0",
            share <= 0.1,
            format!(
                "{name}, {field}: error of the reference {:.2e}, {share:.3} of the smallest it judges (0.1)",
                own[i] / 3.0
            ),
        );
    }
    for (i, field) in FIELDS.iter().enumerate() {
        for (against, r) in ["the reference", "the frozen join"].iter().zip(&ratios) {
            let (low, high) = r[i]
                .iter()
                .fold((f64::INFINITY, 0.0f64), |(l, h), x| (l.min(*x), h.max(*x)));
            println!(
                "A1 {name}, {field}, against {against}: {low:.4} to {high:.4}, {}",
                verdict(ok && a0, &r[i])
            );
        }
    }
    [ok, a0]
}

#[test]
#[ignore = "record of ADR 1356 A, long: run by name in release"]
fn a_the_error_of_a_turning_annulus() {
    assert!(accuracy(false)[0]);
}

#[test]
#[ignore = "record of ADR 1356 A, long: run by name in release"]
fn a_the_error_of_a_turning_sector() {
    assert!(accuracy(true)[0]);
}

#[test]
#[ignore = "known miss of ADR 1356 A0: the reference's own error is 0.27 and 0.35 of what it judges on the annulus, 0.21 and 0.21 on the sector (0.1)"]
fn a0_the_reference_judges_known_miss() {
    assert!([false, true].map(|sector| accuracy(sector)[1]) == [true; 2]);
}

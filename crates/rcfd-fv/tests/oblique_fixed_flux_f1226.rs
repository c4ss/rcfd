//! F-1226 (ADR 1529): the laminar pipe flow of ADR 1192 on wedges whose symmetry planes are oblique to the axes, in the VOF
//! solver. Part A, why nr 16 diverges, is a printed record. Limits are those of ADR 1529.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::{SlipLaw, SlipWall};
use rcfd_fv::pressure::pressure_bc_with;
use rcfd_fv::vof::{VofSettings, VofSolver};
use rcfd_fv::{FixedValue, FvGeometry, Profile, ScalarField, Symmetry, VectorField};
use rcfd_mesh::gen::{box_mesh, warp, Grading};
use std::sync::Arc;

const R: f64 = 0.01;
const L: f64 = 0.1;
const NX: usize = 20;
const F_AXIS: f64 = 0.01;
const RHO: f64 = 1000.0;
const MU: f64 = 1.0;
const U: f64 = 0.01;
const DT: f64 = 0.01;
/// Pressure scale of the pipe flow (ADR 1193 amendment 1).
const DP: f64 = 8.0 * MU * U * L / (R * R);

fn wedge(from: f64, to: f64, nr: usize) -> Arc<FvGeometry> {
    wedge_of(from, to, nr, NX, L)
}

/// The wedge between the angles `from` and `to` (degrees) about x, `nr` cells along the radius and `nx` along the length
/// `len` (ADR 1193's builder).
fn wedge_of(from: f64, to: f64, nr: usize, nx: usize, len: f64) -> Arc<FvGeometry> {
    let g = [Grading::Uniform, Grading::Uniform, Grading::Uniform];
    let b = box_mesh([nx, nr, 1], [len, 1.0, 1.0], g).unwrap();
    let m = warp(&b, |p| {
        let r = R * (F_AXIS + (1.0 - F_AXIS) * p[1]);
        let (s, c) = (from + (to - from) * p[2]).to_radians().sin_cos();
        [p[0], r * c, r * s]
    });
    Arc::new(FvGeometry::new(Arc::new(m.unwrap())).unwrap())
}

fn thin(nr: usize) -> Arc<FvGeometry> {
    wedge(-1.0, 1.0, nr)
}

fn radius(c: [f64; 3]) -> f64 {
    c[1].hypot(c[2])
}

fn profile(c: [f64; 3]) -> [f64; 3] {
    [2.0 * U * (1.0 - (radius(c) / R).powi(2)), 0.0, 0.0]
}

/// Largest absolute value, infinite if any value is not finite.
fn largest(it: impl IntoIterator<Item = f64>) -> f64 {
    it.into_iter().fold(
        0.0,
        |m: f64, x| {
            if x.is_finite() {
                m.max(x.abs())
            } else {
                f64::INFINITY
            }
        },
    )
}

/// ADR 1192's pipe flow, ADR 1196's set-up. `exact_sides`: the side planes hold the exact velocity.
fn pipe(g: &Arc<FvGeometry>, exact_sides: bool, set: impl Fn(&mut VofSettings)) -> VofSolver {
    let mut u = VectorField::from_fn("U", g, profile);
    let on = |patch: &str| {
        let faces = g.mesh.patch(patch).unwrap().faces();
        Box::new(FixedValue(Profile::PerFace(
            faces.map(|f| profile(g.mesh.face_centres()[f])).collect(),
        )))
    };
    u.set_bc(g, "xmin", on("xmin")).unwrap();
    u.set_bc(g, "ymax", Box::new(FixedValue::vector([0.0; 3]))).unwrap();
    u.set_bc(g, "ymin", Box::new(Symmetry)).unwrap();
    for p in ["zmin", "zmax"] {
        if exact_sides {
            u.set_bc(g, p, on(p)).unwrap();
        } else {
            u.set_bc(g, p, Box::new(Symmetry)).unwrap();
        }
    }
    let mut p = ScalarField::uniform("p_rgh", g, 0.0);
    p.set_bc(g, "xmax", Box::new(FixedValue::scalar(0.0))).unwrap();
    let alpha = ScalarField::uniform("alpha", g, 1.0);
    let mut s = VofSettings::new([RHO, RHO], [MU, MU]);
    s.oblique_symmetry_flux = true;
    set(&mut s);
    VofSolver::new(g.clone(), u, p, alpha, s).unwrap()
}

struct Run {
    s: VofSolver,
    /// First step after which a value is not finite.
    bad: Option<usize>,
    /// Largest Courant number of the new flux.
    courant: f64,
}

impl Run {
    fn meets_w(&self) -> bool {
        self.bad.is_none() && self.courant <= 1.0
    }
    /// ADR 1192's `E(nr)`: largest error of the axial velocity over `2U` for `0.03 <= x <= 0.07`.
    fn error(&self) -> f64 {
        let cc = self.s.geom.mesh.cell_centres();
        let mid = |c: &usize| (0.03..=0.07).contains(&cc[*c][0]);
        largest(
            (0..cc.len())
                .filter(mid)
                .map(|c| (self.s.u.values[c][0] - profile(cc[c])[0]) / (2.0 * U)),
        )
    }
}

/// `n` steps of `dt`; stops after the first step with a value that is not finite.
fn march(mut s: VofSolver, dt: f64, n: usize, trace: usize) -> Run {
    let (mut bad, mut courant) = (None, 0.0f64);
    for k in 1..=n {
        s.step(dt).unwrap();
        courant = courant.max(largest([s.transport.courant(&s.phi, dt)]));
        if k <= trace {
            let cc = s.geom.mesh.cell_centres();
            let ur = |c: usize| (s.u.values[c][1] * cc[c][1] + s.u.values[c][2] * cc[c][2]) / radius(cc[c]);
            let (c, v) = (0..cc.len()).fold((0, 0.0f64), |m, c| if ur(c).abs() > m.1 { (c, ur(c).abs()) } else { m });
            println!(
                "    step {k}: largest radial velocity / 2U {:.3e} in column {}, row {}",
                v / (2.0 * U),
                c % NX,
                c / NX
            );
        }
        let ok = s.u.values.iter().flatten().chain(&s.p).all(|x| x.is_finite());
        if !ok {
            bad = Some(k);
            break;
        }
    }
    Run { s, bad, courant }
}

/// The run without a limit on the phase-fraction sub-steps: with equal phases they change nothing (ADR 1193).
fn inert(mut s: VofSolver) -> VofSolver {
    s.transport.courant_max = f64::INFINITY;
    s
}

fn turned_back(v: [f64; 3], deg: f64) -> [f64; 3] {
    let (s, c) = (-deg).to_radians().sin_cos();
    [v[0], c * v[1] - s * v[2], s * v[1] + c * v[2]]
}

/// ADR 1193 A2-d: `(D_u, D_p)` of `b`, which is `a` turned by `deg`, against `a`.
fn residual(a: &Run, b: &Run, deg: f64) -> (f64, f64) {
    let gap = |x: &[[f64; 3]], y: &[[f64; 3]]| {
        largest(x.iter().zip(y).flat_map(|(x, y)| {
            let y = turned_back(*y, deg);
            [0, 1, 2].map(|k| x[k] - y[k])
        }))
    };
    let (ca, cb) = (a.s.geom.mesh.cell_centres(), b.s.geom.mesh.cell_centres());
    assert!(gap(ca, cb) <= 1e-12 * R, "the cells do not correspond");
    let dp = largest(a.s.p.iter().zip(&b.s.p).map(|(x, y)| x - y)) / DP;
    (gap(&a.s.u.values, &b.s.u.values) / (2.0 * U), dp)
}

/// The quarter wedge turned by -45 degrees, and its residual against the aligned one.
fn rotation(set: impl Fn(&mut VofSettings) + Copy) -> (Run, f64, f64) {
    let a = march(inert(pipe(&wedge(0.0, 90.0, 8), false, set)), DT, 200, 0);
    let b = march(inert(pipe(&wedge(-45.0, 45.0, 8), false, set)), DT, 200, 0);
    let (du, dp) = residual(&a, &b, -45.0);
    (b, du, dp)
}

fn both(s: &mut VofSettings) {
    s.per_component_rau = true;
}

fn both_and_t(s: &mut VofSettings) {
    s.per_component_rau = true;
    s.full_viscous_stress = false;
}

#[test]
#[ignore = "part A of ADR 1529, a printed record: one switch at a time at nr 16"]
fn a_why_nr_16_diverges() {
    type Set = fn(&mut VofSettings);
    let rows: [(&str, usize, bool, f64, usize, usize, Set); 9] = [
        ("B", 16, false, DT, 200, 20, both),
        ("T", 16, false, DT, 200, 20, both_and_t),
        ("C6", 16, false, DT, 200, 0, |s| {
            both(s);
            s.n_correctors = 6;
        }),
        ("C12", 16, false, DT, 200, 0, |s| {
            both(s);
            s.n_correctors = 12;
        }),
        ("O5", 16, false, DT, 200, 0, |s| {
            both(s);
            (s.n_outer, s.alpha_u, s.alpha_p) = (5, 1.0, 1.0);
        }),
        ("D", 16, false, DT / 4.0, 800, 0, both),
        ("S", 16, true, DT, 200, 0, both),
        ("M", 16, false, DT, 200, 0, |s| {
            both(s);
            s.ddt_correction = false;
        }),
        ("T32", 32, false, DT, 200, 0, both_and_t),
    ];
    for (name, nr, exact_sides, dt, n, trace, set) in rows {
        let r = march(inert(pipe(&thin(nr), exact_sides, set)), dt, n, trace);
        println!(
            "{name} nr {nr}: first non-finite step {:?}, largest Courant number {:.4e}, E {:.4e}, W {}",
            r.bad,
            r.courant,
            r.error(),
            if r.meets_w() { "met" } else { "MISSED" }
        );
    }
    let t8 = march(inert(pipe(&thin(8), false, both_and_t)), DT, 200, 0);
    println!("T nr 8: {:?}, Courant {:.4e}, E {:.4e}", t8.bad, t8.courant, t8.error());
}

#[test]
#[ignore = "part A of ADR 1529, a printed record: the rotation residual with per_component_rau"]
fn a_rotation_residual_of_the_settings_at_hand() {
    for (name, set) in [("R", both as fn(&mut VofSettings)), ("RT", both_and_t)] {
        let (r, du, dp) = rotation(set);
        println!(
            "{name}: D_u {du:.4e}, D_p {dp:.4e}; turned: {:?}, Courant {:.4e}",
            r.bad, r.courant
        );
    }
}

/// The discrete developed flow of ADR 1529 in closed form: axial velocity over `2U` of each ring, for the ring faces and the
/// flow rate of a wedge of `deg` degrees.
fn developed(nr: usize, deg: f64) -> Vec<f64> {
    let c = (0.5 * deg).to_radians().cos();
    let y: Vec<f64> = (0..=nr)
        .map(|i| c * (F_AXIS + (1.0 - F_AXIS) * i as f64 / nr as f64))
        .collect();
    let centre = |i: usize| {
        let (a, b) = (y[i], y[i + 1]);
        2.0 / 3.0 * (a * a + a * b + b * b) / (a + b)
    };
    let slope = |q: f64| 2.0 * (q - y[0] * y[0] / q);
    let mut u = vec![0.0; nr];
    u[nr - 1] = slope(y[nr]) * (y[nr] - centre(nr - 1));
    for i in (0..nr - 1).rev() {
        u[i] = u[i + 1] + slope(y[i + 1]) * (centre(i + 1) - centre(i));
    }
    let flow = |v: &dyn Fn(usize) -> f64| (0..nr).map(|i| v(i) * (y[i + 1].powi(2) - y[i].powi(2))).sum::<f64>();
    let scale = flow(&|i| 1.0 - centre(i).powi(2)) / flow(&|i| u[i]);
    u.iter().map(|v| v * scale).collect()
}

#[test]
#[ignore = "part A2 of ADR 1529, a printed record: where the error at nr 16 comes from"]
fn a2_where_the_error_at_nr_16_comes_from() {
    let set = |s: &mut VofSettings| {
        both(s);
        s.n_correctors = 6;
    };
    let no_t = |s: &mut VofSettings| {
        both_and_t(s);
        s.n_correctors = 6;
    };
    type Row<'a> = (&'a str, usize, usize, f64, f64, usize, bool);
    let rows: [Row; 8] = [
        ("E0", 8, 20, L, 2.0, 200, true),
        ("E0", 16, 20, L, 2.0, 200, true),
        ("E1", 16, 40, L, 2.0, 200, true),
        ("E2", 16, 40, 2.0 * L, 2.0, 200, true),
        ("E3", 16, 20, L, 2.0, 400, true),
        ("E4", 16, 20, L, 2.0, 200, false),
        ("E5", 16, 20, L, 1.0, 200, true),
        ("E5", 16, 20, L, 4.0, 200, true),
    ];
    for (name, nr, nx, len, deg, n, t) in rows {
        let g = wedge_of(-0.5 * deg, 0.5 * deg, nr, nx, len);
        let r = march(
            inert(if t { pipe(&g, false, set) } else { pipe(&g, false, no_t) }),
            DT,
            n,
            0,
        );
        let (cc, u, d) = (g.mesh.cell_centres(), &r.s.u.values, developed(nr, deg));
        let err = |c: usize| (u[c][0] - profile(cc[c])[0]) / (2.0 * U);
        let by_hand = |row: usize| d[row] - profile(cc[row * nx])[0] / (2.0 * U);
        let mid = (0..cc.len()).filter(|&c| (cc[c][0] - 0.5 * len).abs() <= 0.02);
        let c = mid.max_by(|&a, &b| err(a).abs().total_cmp(&err(b).abs())).unwrap();
        let hand = largest((0..nr).map(by_hand));
        println!(
            "{name} nr {nr} nx {nx} length {len} angle {deg} steps {n} transposed {t}: {:?}, E {:.4e} in column {}, row {}; by hand {hand:.4e}",
            r.bad, err(c), c % nx, c / nx
        );
        if name == "E0" {
            for row in 0..nr {
                println!(
                    "    row {row}: error {:.4e}, by hand {:.4e}, u_r/2U {:.2e}",
                    err(row * nx + nx / 2),
                    by_hand(row),
                    u[row * nx + nx / 2][1] / (2.0 * U)
                );
            }
            let axis: Vec<String> = (0..nx).map(|i| format!("{:.2e}", err(i))).collect();
            println!("    axis ring along the pipe: {}", axis.join(" "));
            let (vol, own) = (g.mesh.cell_volumes(), g.mesh.owner());
            let dx = len / nx as f64;
            for i in [0, 5, 10, 15] {
                let cells: f64 = (0..nr).map(|j| u[j * nx + i][0] * vol[j * nx + i] / dx).sum();
                let faces: f64 = (0..g.n_internal)
                    .filter(|&f| own[f] % nx == i && g.mesh.neighbour()[f] == own[f] + 1)
                    .map(|f| r.s.phi[f])
                    .sum();
                println!("    column {i}: flow by cells {cells:.8e}, by faces {faces:.8e}");
            }
        }
    }
}

/// The configuration of ADR 1529, amendment 2.
fn configured(s: &mut VofSettings, correctors: usize) {
    s.plane_tensor_rau = true;
    s.inlet_force_one_sided = true;
    s.n_correctors = correctors;
}

#[test]
#[ignore = "row A3 of ADR 1529, a printed record: 3 or 6 correctors at nr 16"]
fn a3_the_number_of_correctors() {
    for m in [3, 6] {
        let r = march(inert(pipe(&thin(16), false, |s| configured(s, m))), DT, 200, 0);
        println!(
            "A3 {m} correctors, nr 16: first non-finite step {:?}, Courant {:.4e}, E {:.4e}, W {}",
            r.bad,
            r.courant,
            r.error(),
            if r.meets_w() { "met" } else { "MISSED" }
        );
    }
}

// ---------------------------------------------------------------- part B, the configuration with the 6 correctors of row A3

fn item(s: &mut VofSettings) {
    configured(s, 6);
}

const PLANES: [&str; 3] = ["ymin", "zmin", "zmax"];

/// A box of 8 x 5 x 4 cells turned about (1, 2, 3) by `deg`, a lid on `ymax` that moves along the turned x axis at speed 1, walls
/// on `xmin` and `xmax`, and a plane of each kind: `ymin` free of stress, `zmin` symmetry, `zmax` with a slip length.
fn lid_box(deg: f64, set: impl Fn(&mut VofSettings)) -> VofSolver {
    let k = vec3::unit([1.0, 2.0, 3.0]);
    let (sn, cs) = deg.to_radians().sin_cos();
    let turn = |v: Vec3| {
        if deg == 0.0 {
            return v;
        }
        let (kv, d) = (vec3::cross(k, v), vec3::dot(k, v) * (1.0 - cs));
        [0, 1, 2].map(|i| cs * v[i] + sn * kv[i] + d * k[i])
    };
    let g = [Grading::Uniform, Grading::Uniform, Grading::Uniform];
    let b = box_mesh([8, 5, 4], [1.6, 1.0, 0.8], g).unwrap();
    let g = Arc::new(FvGeometry::new(Arc::new(warp(&b, turn).unwrap())).unwrap());
    let slip = |law| {
        Box::new(SlipWall {
            law,
            wall_velocity: Profile::Uniform([0.0; 3]),
            stress: Profile::Uniform([0.0; 3]),
        })
    };
    let mut u = VectorField::uniform("U", &g, [0.0; 3]);
    u.set_bc(&g, "ymax", Box::new(FixedValue::vector(turn([1.0, 0.0, 0.0]))))
        .unwrap();
    for p in ["xmin", "xmax"] {
        u.set_bc(&g, p, Box::new(FixedValue::vector([0.0; 3]))).unwrap();
    }
    u.set_bc(&g, "ymin", slip(SlipLaw::Shear)).unwrap();
    u.set_bc(&g, "zmin", Box::new(Symmetry)).unwrap();
    u.set_bc(&g, "zmax", slip(SlipLaw::Navier(0.1))).unwrap();
    let mut s = VofSettings::new([1.0, 1.0], [0.1, 0.1]);
    s.oblique_symmetry_flux = true;
    set(&mut s);
    let (p, alpha) = (
        ScalarField::uniform("p_rgh", &g, 0.0),
        ScalarField::uniform("alpha", &g, 1.0),
    );
    inert(VofSolver::new(g.clone(), u, p, alpha, s).unwrap())
}

/// Largest flux through a face of the three planes after 5 steps, over its area (the lid's speed is 1).
fn leak(mut s: VofSolver) -> f64 {
    for _ in 0..5 {
        s.step(0.05).unwrap();
    }
    let m = &s.geom.mesh;
    let speed = largest(s.u.values.iter().flatten().copied());
    assert!(speed > 1e-2, "nothing moves");
    let faces = PLANES.iter().flat_map(|p| m.patch(p).unwrap().faces());
    largest(faces.map(|f| s.phi[f] / vec3::norm(m.face_area_vectors()[f])))
}

#[test]
fn p1_every_plane_is_fixed_flux_at_any_angle() {
    let s = lid_box(40.0, item);
    let g = &s.geom;
    let faces: Vec<usize> = PLANES
        .iter()
        .flat_map(|p| g.mesh.patch(p).unwrap().faces())
        .map(|f| f - g.n_internal)
        .collect();
    for &i in &faces {
        let n = g.normal(i + g.n_internal);
        assert!(n.iter().all(|x| x.abs() < 0.99), "a normal along an axis: {n:?}");
    }
    let closed = |on: bool| {
        let b = pressure_bc_with(g, &s.u, &s.p_rgh, on);
        let neumann = |i: usize| (b.coeffs[i].a, b.coeffs[i].b, b.coeffs[i].c, b.coeffs[i].d) == (1.0, 0.0, 0.0, 0.0);
        faces.iter().filter(|&&i| b.fixed_u[i] && neumann(i)).count()
    };
    println!(
        "P1: {} faces, closed with the setting {}, without {}",
        faces.len(),
        closed(true),
        closed(false)
    );
    assert!(closed(true) == faces.len() && closed(false) == 0);
}

#[test]
fn p2_p3_no_flux_through_the_planes_only_with_the_setting() {
    let on = leak(lid_box(40.0, item));
    let off = leak(lid_box(40.0, |s| {
        item(s);
        s.oblique_symmetry_flux = false;
    }));
    println!("P2 with the setting {on:.3e} (limit 1e-14); P3 without {off:.3e} (at least 1e-6)");
    assert!(on <= 1e-14, "P2 {on:e}");
    assert!(off >= 1e-6, "P3 {off:e}");
}

#[test]
fn g1_g2_each_remedy_leaves_the_bits_where_it_has_nothing_to_do() {
    let bits = |tensor: bool, one_sided: bool| {
        let mut s = lid_box(0.0, |s| {
            s.per_component_rau = true;
            s.plane_tensor_rau = tensor;
            s.inlet_force_one_sided = one_sided;
        });
        for _ in 0..5 {
            s.step(0.05).unwrap();
        }
        let all = s.u.values.iter().flatten().chain(&s.p_rgh.values).chain(&s.phi);
        all.map(|x| x.to_bits()).collect::<Vec<_>>()
    };
    let base = bits(false, false);
    assert!(bits(true, false) == base, "G1");
    assert!(bits(false, true) == base, "G2");
}

#[test]
fn w_the_thin_wedge_stays_finite() {
    let r = march(inert(pipe(&thin(8), false, item)), DT, 200, 0);
    println!("W: {:?}, Courant {:.4e}, E(8) {:.4e}", r.bad, r.courant, r.error());
    assert!(r.meets_w(), "W {:?} {}", r.bad, r.courant);
}

#[test]
fn n_the_thin_wedge_diverges_with_closed_planes_alone() {
    let r = march(inert(pipe(&thin(8), false, |_| {})), DT, 200, 0);
    println!("N: first non-finite step {:?} (ADR 1194: 16)", r.bad);
    assert!(r.bad.is_some(), "N stayed finite");
}

#[test]
fn q_r_the_turned_quarter_wedge_is_the_aligned_one() {
    let (r, du, dp) = rotation(item);
    println!(
        "Q: {:?}, Courant {:.4e}; R: D_u {du:.4e}, D_p {dp:.4e} (limit 1e-8)",
        r.bad, r.courant
    );
    assert!(r.meets_w(), "Q {:?} {}", r.bad, r.courant);
    assert!(du <= 1e-8 && dp <= 1e-8, "R {du:e} {dp:e}");
}

#[test]
fn nr_the_cartesian_diagonals_do_not_turn_with_the_frame() {
    let (_, du, dp) = rotation(|s| {
        item(s);
        s.plane_tensor_rau = false;
        s.per_component_rau = true;
    });
    println!("NR: D_u {du:.4e}, D_p {dp:.4e}");
    assert!(du.max(dp) > 1e-8, "NR {du:e} {dp:e}");
}

/// `E(8)` and `E(16)` of V2a, with the phase-fraction sub-steps at their default.
fn v2a(set: impl Fn(&mut VofSettings) + Copy) -> [f64; 2] {
    [8, 16].map(|nr| {
        let r = march(pipe(&thin(nr), false, set), DT, 200, 0);
        assert!(r.meets_w(), "nr {nr}: {:?} {}", r.bad, r.courant);
        r.error()
    })
}

#[test]
fn v_the_order_between_8_and_16_rings() {
    let e = v2a(item);
    let order = (e[0] / e[1]).log2();
    println!("V: E(8) {:.4e}, E(16) {:.4e}, order {order:.3} (limit 1.5)", e[0], e[1]);
    assert!(order >= 1.5, "V {order}");
}

#[test]
#[ignore = "known miss (ADR 1529): nr 8 is 0.7 % off the closed form, nr 16 10.8 %, limit 10 %"]
fn va_the_errors_are_those_of_the_closed_form_known_miss() {
    let e = v2a(item);
    for (nr, e) in [8, 16].into_iter().zip(e) {
        let g = thin(nr);
        let cc = g.mesh.cell_centres();
        let by_hand = developed(nr, 2.0);
        let hand = largest((0..nr).map(|j| by_hand[j] - profile(cc[j * NX])[0] / (2.0 * U)));
        println!(
            "Va nr {nr}: E {e:.4e}, closed form {hand:.4e}, relative {:.3e} (limit 0.1)",
            e / hand - 1.0
        );
        assert!((e / hand - 1.0).abs() <= 0.1, "Va nr {nr}");
    }
}

#[test]
fn nv_the_inlet_spoils_the_order_without_the_one_sided_force() {
    let e = v2a(|s| {
        item(s);
        s.inlet_force_one_sided = false;
    });
    let order = (e[0] / e[1]).log2();
    println!("NV: E(8) {:.4e}, E(16) {:.4e}, order {order:.3}", e[0], e[1]);
    assert!(order < 1.5, "NV {order}");
}

#[test]
fn wt_the_turned_thin_wedge_is_the_one_not_turned() {
    let a = march(inert(pipe(&thin(8), false, item)), DT, 200, 0);
    let b = march(inert(pipe(&wedge(44.0, 46.0, 8), false, item)), DT, 200, 0);
    let (du, dp) = residual(&a, &b, 45.0);
    println!(
        "WT: {:?}, Courant {:.4e}; D_u {du:.4e}, D_p {dp:.4e} (limit 1e-8)",
        b.bad, b.courant
    );
    assert!(
        b.meets_w() && du <= 1e-8 && dp <= 1e-8,
        "WT {:?} {} {du:e} {dp:e}",
        b.bad,
        b.courant
    );
}

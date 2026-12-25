//! F-1411 (ADR 1544): the case key `solver.periodic_scheme`. K1: a case with it gives the bits of the two library settings; K2: at
//! its default it stays out of the hash and the text; K3, K4: a case that does not read it is refused at the key. B1 to B3: with
//! it and `solver.periodic_ddt_correction` a flow in a box does not show where the seam is; R1 to R3: nor does one on a rotational
//! pair, against the uncut mesh and against another cut (D1: but for a cell at the axis). The settings always come from a case text. Limits as in ADR 1544.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::FixedValue;
use rcfd_fv::pimple::{PimpleSettings, PimpleSolver};
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_mesh::gen::{annulus_sector, box_mesh, cylinder_ogrid, warp, Grading};
use rcfd_mesh::Mesh;
use std::f64::consts::{FRAC_PI_2, FRAC_PI_3, TAU};
use std::sync::Arc;

const KEY: &str = "solver.periodic_scheme";
const ON: &str = "periodic_scheme = \"internal\"\n";
const DDT: &str = "periodic_ddt_correction = true\n";
const SEEN: f64 = 1e-10;
const TIGHT: &str = "momentum_rel_tol = 1e-13\nmomentum_max_iter = 5000\npressure_rel_tol = 1e-13\npressure_abs_tol = 1e-16\npressure_max_iter = 5000\n";
const PISO: &str =
    "algorithm = \"piso\"\nconvection = \"linear_upwind\"\ntime_scheme = \"bdf2\"\ndt = 0.02\nend_time = 10.0\n";

/// A periodic channel of 16 x 12 cells between plates; the start flow crosses the seam unevenly.
fn channel(solver: &str, tables: &str) -> String {
    format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = 16\nny = 12\nperiodic_x = true\n[physics]\nnu = 1e-3\n\
         [initial]\nvelocity_expression_x = \"4.0 [1/m/s] * y * (1.0 [m] - y) * (1.0 + 0.5 * sin(6.283185307179586 [1/m] * x))\"\n\
         [boundaries.ymin]\nvelocity = \"fixed\"\n[boundaries.ymax]\nvelocity = \"fixed\"\n[solver]\n{solver}\n{tables}"
    )
}

fn parse(text: &str) -> Case {
    Case::parse_toml(text).unwrap_or_else(|d| panic!("{d:#?}"))
}

fn sim(text: &str) -> Simulation {
    Simulation::new(&parse(text)).unwrap_or_else(|d| panic!("{d:#?}"))
}

fn step(sim: &mut Simulation, n: usize) {
    for _ in 0..n {
        sim.step();
        assert!(sim.failure().is_none(), "{:?}", sim.failure());
    }
}

#[test]
fn k1_the_key_is_the_two_library_settings() {
    let run = |keys: &str, library: bool| {
        let mut sim = sim(&channel(&format!("{PISO}{keys}"), ""));
        if library {
            let s = &mut sim.pimple_solver_mut().unwrap().settings;
            s.coupled_non_orth = true;
            s.coupled_convection = true;
        }
        step(&mut sim, 20);
        let s = sim.pimple_solver().unwrap();
        (s.u.values.iter().flatten().chain(&s.p.values).chain(&s.phi))
            .map(|v| v.to_bits())
            .collect::<Vec<_>>()
    };
    for other in ["", DDT] {
        let key = run(&format!("{other}{ON}"), false);
        assert!(key == run(other, true), "the key is not the library settings");
        assert!(key != run(other, false), "the key changes nothing");
    }
}

#[test]
fn k2_the_default_stays_out_of_the_hash_and_the_text() {
    let of = |keys: &str| {
        let c = parse(&channel(&format!("{PISO}{keys}"), ""));
        (c.tree.content_hash(), c.to_toml())
    };
    let without = of("");
    assert!(!without.1.contains("periodic_scheme"));
    assert!(of("periodic_scheme = \"central\"\n") == without);
    let on = of(ON);
    assert!(on.0 != without.0);
    assert_eq!(parse(&on.1).tree.content_hash(), on.0);
}

/// The message at the key.
fn at(text: &str) -> Option<String> {
    let d = match Case::parse_toml(text) {
        Ok(c) => match Simulation::new(&c) {
            Ok(_) => return None,
            Err(d) => d,
        },
        Err(d) => d,
    };
    d.into_iter().find(|x| x.path == KEY).map(|x| x.message)
}

#[test]
fn k3_a_case_that_does_not_read_the_key_is_refused_at_it() {
    let with = |solver: &str, tables: &str| channel(&format!("{solver}\n{ON}"), tables);
    let piso = "algorithm = \"piso\"";
    let equations = |name: &str| format!("[solver.gradient_equations]\n{name} = true\n");
    for (what, says, text) in [
        ("simplec", "solver.algorithm", with("algorithm = \"simplec\"", "")),
        (
            "variable density",
            "fluid.density",
            with("algorithm = \"pimple\"", "[fluid]\ndensity = \"ideal_gas\"\n"),
        ),
        ("VOF", "multiphase", with(piso, "[multiphase]\nenabled = true\n")),
        (
            "fractional step",
            "fractional_step",
            with("algorithm = \"piso\"\ntime_advance = \"fractional_step\"", ""),
        ),
        (
            "prescribed flow",
            "frozen_flow",
            with("algorithm = \"piso\"\nfrozen_flow = true", ""),
        ),
        ("overset", "overset", with(piso, "[mesh.overset]\n")),
        (
            "gradient options, momentum",
            "gradient_equations",
            with(piso, &equations("momentum")),
        ),
        (
            "gradient options, pressure",
            "gradient_equations",
            with(piso, &equations("pressure")),
        ),
        (
            "upwind",
            "changes nothing",
            with("algorithm = \"piso\"\nconvection = \"upwind\"", ""),
        ),
        (
            "central",
            "changes nothing",
            with("algorithm = \"piso\"\nconvection = \"central\"", ""),
        ),
        (
            "blended",
            "changes nothing",
            with("algorithm = \"piso\"\nconvection = \"blended\"", ""),
        ),
        (
            "no periodic pair",
            "periodic pair",
            with(
                piso,
                "[boundaries.xmin]\nvelocity = \"fixed\"\n[boundaries.xmax]\nvelocity = \"fixed\"\n",
            )
            .replace("periodic_x = true\n", ""),
        ),
    ] {
        let m = at(&text).unwrap_or_else(|| panic!("{what}: nothing at {KEY}"));
        println!("K3 {what}: {m}");
        assert!(m.contains(says), "{what}: {m}");
    }
    for clean in [
        with(piso, ""),
        with("algorithm = \"pimple\"", ""),
        with(
            "algorithm = \"piso\"\nconvection = \"central\"\nnon_orthogonal_correctors = 1",
            "",
        ),
    ] {
        assert_eq!(at(&clean), None);
        step(&mut sim(&clean), 1);
    }
}

const ANNULUS: &str = include_str!("../../../bench/speed/c11_sliding_annulus.toml");
const SECTOR: &str = include_str!("../../../docs/investigations/f1311-linux-gate/rotor-sector-backwards.toml");

#[test]
fn k4_a_moving_mesh_is_refused_at_the_key() {
    let keyed = |t: &str| t.replace("[solver]", &format!("[solver]\n{ON}"));
    for (what, t) in [("annulus", ANNULUS), ("sector", SECTOR)] {
        let m = at(&keyed(t)).unwrap_or_else(|| panic!("sliding {what}: nothing at {KEY}"));
        println!("K4 sliding {what}: {m}");
        assert!(m.contains("mesh.sliding.sector_as_annulus"));
    }
    let moving = "[dynamic_mesh]\nenabled = true\nmoving_patches = [\"ymin\", \"ymax\"]\ndeformation = \"rigid\"\ndisplacement_expression_x = \"0.1 [m/s] * t\"\n";
    let m = at(&channel(&format!("{PISO}{ON}"), moving)).expect("dynamic mesh: nothing at the key");
    println!("K4 dynamic mesh: {m}");
    assert!(m.contains("dynamic_mesh"));

    // a k-omega SST run with the key that is to move its mesh as a laminar case without it does
    let text = |solver: &str, more: &str, wall: &str| {
        format!(
            "[mesh]\ngenerator = \"box_2d\"\nnx = 8\nny = 8\nperiodic_x = true\n[physics]\nnu = 1e-3\n\
             [initial]\nvelocity = [1.0, 0.0, 0.0]\n[boundaries.ymin]\nvelocity = \"fixed\"\n{wall}\
             [boundaries.ymax]\nvelocity = \"fixed\"\n{wall}[solver]\nalgorithm = \"pimple\"\ndt = 0.01\nend_time = 1.0\n{solver}{more}"
        )
    };
    let sst = "[turbulence]\nmodel = \"k_omega_sst\"\n";
    let mut run = sim(&text(ON, sst, "turbulence = \"wall\"\n"));
    let d = run
        .set_dynamic_mesh_of(&parse(&text("", moving, "")))
        .expect_err("the key and a moving mesh together");
    println!("K4 moved as a case: {} {}", d[0].path, d[0].message);
    assert!(d.iter().any(|x| x.path == KEY), "{d:?}");
}

fn worst(it: impl Iterator<Item = f64>) -> f64 {
    it.fold(0.0, |a: f64, b| if b.is_nan() { f64::INFINITY } else { a.max(b) })
}

fn speed(u: &[Vec3]) -> f64 {
    worst(u.iter().map(|v| vec3::norm(*v)))
}

/// Cells of the box each way, and its steps to t = 0.25.
const N: usize = 32;

/// The largest velocity difference between a flow and the same flow started half a box further, moved back, over the largest
/// speed at the start.
fn seam(run: impl Fn(usize) -> (f64, Vec<Vec3>)) -> f64 {
    let h = N / 2;
    let ((top, a), (_, b)) = (run(0), run(h));
    let moved = |c: usize| (c / N + h) % N * N + (c % N + h) % N;
    worst((0..N * N).map(|c| vec3::norm(vec3::sub(a[c], b[moved(c)])))) / top
}

/// The box of ADR 1505 S1 from a case file, started `shift` cells further.
fn boxed(solver: &str, shift: usize) -> (f64, Vec<Vec3>) {
    let k = "6.283185307179586 [1/m]";
    let at = |x: &str| format!("({k} * ({x} - {:?} [m]))", shift as f64 / N as f64);
    let (x, y) = (at("x"), at("y"));
    let mut sim = sim(&format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = {N}\nny = {N}\nperiodic_x = true\nperiodic_y = true\n[physics]\nnu = 1e-3\n[initial]\n\
         velocity_expression_x = \"1.0 [m/s] * (0.5 + sin{x} * cos{y} + 0.3 * (sin{x} + cos{x}))\"\n\
         velocity_expression_y = \"1.0 [m/s] * (0.25 - cos{x} * sin{y})\"\n\
         [solver]\nalgorithm = \"piso\"\ndt = {:?}\nend_time = 10.0\n{TIGHT}{solver}",
        0.25 / N as f64
    ));
    let top = speed(&sim.pimple_solver().unwrap().u.values);
    step(&mut sim, N);
    (top, sim.pimple_solver().unwrap().u.values.clone())
}

fn scheme(convection: &str, time: &str) -> String {
    format!("convection = \"{convection}\"\ntime_scheme = \"{time}\"\n")
}

#[test]
fn b1_the_seam_of_a_box_cannot_be_seen() {
    let mut ok = true;
    for time in ["euler", "bdf2"] {
        for convection in ["linear_upwind", "quick"] {
            let base = scheme(convection, time);
            let of = |keys: String| seam(|shift| boxed(&format!("{base}{keys}"), shift));
            let (off, on) = (of(DDT.into()), of(format!("{DDT}{ON}")));
            println!("B1 {convection}, {time}: time term alone {off:.2e} (>= 1e-3), both keys {on:.2e} (<= 1e-10)");
            ok &= off >= 1e-3 && on <= SEEN;
        }
    }
    assert!(ok);
}

#[test]
fn b2_the_new_key_alone_leaves_the_missing_time_term() {
    let d = seam(|shift| boxed(&format!("{}{ON}", scheme("linear_upwind", "bdf2")), shift));
    println!("B2 linear_upwind, bdf2, the new key alone: {d:.2e} (>= 1e-3)");
    assert!(d >= 1e-3);
}

/// The solver settings of a case with these lines.
fn settings(solver: &str) -> PimpleSettings {
    let s = sim(&channel(
        &format!("algorithm = \"piso\"\ntime_scheme = \"bdf2\"\nperiodic_partner = \"implicit\"\n{TIGHT}{solver}"),
        "",
    ));
    s.pimple_solver().unwrap().settings.clone()
}

/// A flow from `start`, at rest at `walls`.
fn flow(m: Mesh, walls: &[&str], set: &PimpleSettings, start: impl Fn(Vec3) -> Vec3) -> PimpleSolver {
    let g = Arc::new(FvGeometry::new(Arc::new(m)).unwrap());
    let mut u = VectorField::from_fn("U", &g, start);
    for w in walls {
        u.set_bc(&g, w, Box::new(FixedValue::vector(vec3::ZERO))).unwrap();
    }
    PimpleSolver::new(g.clone(), u, ScalarField::uniform("p", &g, 0.0), set.clone())
}

fn march(s: &mut PimpleSolver, steps: usize, dt: f64) {
    for _ in 0..steps {
        s.step(dt);
    }
    assert!(s.diverged.is_none());
}

const SHEAR: f64 = 0.3;

/// The box sheared by `x + SHEAR y`; the flow of a stream function that is periodic with it.
fn sheared(set: &PimpleSettings, shift: usize) -> (f64, Vec<Vec3>) {
    let mut m = box_mesh([N, N, 1], [1.0, 1.0, 0.1], [Grading::Uniform; 3]).unwrap();
    for (a, b) in [("xmin", "xmax"), ("ymin", "ymax")] {
        m.set_periodic(a, b).unwrap();
        m.set_periodic(b, a).unwrap();
    }
    let m = warp(&m, |x| [x[0] + SHEAR * x[1], x[1], x[2]]).unwrap();
    let s = shift as f64 / N as f64;
    // psi = (sin a sin b + 0.3 sin a) / (2 pi) in the coordinates a, b along the sheared box, and a uniform stream
    let mut f = flow(m, &[], set, |x| {
        let (sa, ca) = (TAU * (x[0] - SHEAR * x[1] - s)).sin_cos();
        let (sb, cb) = (TAU * (x[1] - s)).sin_cos();
        let (da, db) = (ca * sb + 0.3 * ca, sa * cb);
        [0.5 + db - SHEAR * da, 0.25 - da, 0.0]
    });
    let top = speed(&f.u.values);
    march(&mut f, N, 0.25 / N as f64);
    (top, f.u.values)
}

#[test]
fn b3_the_seam_of_a_sheared_box_cannot_be_seen() {
    let of = |keys: &str| {
        let set = settings(&format!("non_orthogonal_correctors = 2\n{DDT}{keys}"));
        seam(|shift| sheared(&set, shift))
    };
    let (off, on) = (of(""), of(ON));
    println!("B3 sheared box: time term alone {off:.2e} (>= 1e-3), both keys {on:.2e} (<= 1e-10)");
    assert!(off >= 1e-3 && on <= SEEN);
}

/// Turn about z.
fn turn(v: Vec3, a: f64) -> Vec3 {
    let (s, c) = a.sin_cos();
    [c * v[0] - s * v[1], s * v[0] + c * v[1], v[2]]
}

/// A swirl with six vortices of the stream function `8 q^2 cos(6 (theta - shift)) / 6`, `q = (r - 1)(1.5 - r)` (ADR 1505 R1).
fn swirl(x: Vec3, shift: f64) -> Vec3 {
    let (r, t) = (x[0].hypot(x[1]), x[1].atan2(x[0]));
    let (q, dq) = ((r - 1.0) * (1.5 - r), 2.5 - 2.0 * r);
    let (s, c) = (6.0 * (t - shift)).sin_cos();
    turn([-8.0 * q * q * s / r, 8.0 * q - 16.0 * q * dq * c / 6.0, 0.0], t)
}

/// `a` turned by `angle` against `b`; a cell that leaves the sector `b` of 60 degrees comes back by one pitch.
fn apart(a: &PimpleSolver, angle: f64, b: &PimpleSolver, sector: bool) -> f64 {
    let cb = b.geom.mesh.cell_centres();
    worst(a.geom.mesh.cell_centres().iter().zip(&a.u.values).map(|(c, v)| {
        let (mut x, mut v) = (turn(*c, angle), turn(*v, angle));
        if sector && x[1].atan2(x[0]) > FRAC_PI_3 {
            (x, v) = (turn(x, -FRAC_PI_3), turn(v, -FRAC_PI_3));
        }
        let i = (0..cb.len()).find(|&i| vec3::norm(vec3::sub(cb[i], x)) < 1e-9);
        vec3::norm(vec3::sub(v, b.u.values[i.expect("no such cell")]))
    }))
}

/// The sector of 24 x 12 cells against the annulus and against itself cut half a pitch further, over the start speed.
fn sector(set: &PimpleSettings) -> [f64; 2] {
    let cut = |shift: f64| {
        let m = annulus_sector(24, 12, 1.0, 1.5, FRAC_PI_3, Grading::Uniform, 0.1).unwrap();
        flow(m, &["inner", "outer"], set, |x| swirl(x, shift))
    };
    let (mut a, mut b) = (cut(0.0), cut(0.5 * FRAC_PI_3));
    let full = cylinder_ogrid(144, 12, 1.0, 1.5, Grading::Uniform, 0.1).unwrap();
    let mut f = flow(full, &["cylinder", "farfield"], set, |x| swirl(x, 0.0));
    let top = speed(&f.u.values);
    for s in [&mut a, &mut b, &mut f] {
        march(s, 100, 0.6 * FRAC_PI_3 / 24.0 / top);
    }
    [
        apart(&a, 0.0, &f, false) / top,
        apart(&a, 0.5 * FRAC_PI_3, &b, true) / top,
    ]
}

#[test]
fn r1_r2_the_seam_of_a_sector_cannot_be_seen() {
    let mut ok = true;
    for convection in ["linear_upwind", "quick"] {
        let of = |keys: &str| sector(&settings(&format!("convection = \"{convection}\"\n{DDT}{keys}")));
        let (off, on) = (of(""), of(ON));
        for (k, id) in ["R1 annulus", "R2 cut elsewhere"].into_iter().enumerate() {
            println!(
                "{id}, {convection}: time term alone {:.2e} (>= 1e-6), both keys {:.2e} (<= 1e-10)",
                off[k], on[k]
            );
            ok &= off[k] >= 1e-6 && on[k] <= SEEN;
        }
    }
    assert!(ok);
}

/// A swirl in the box of side 2 about the origin, at rest at its walls, that is the same after a quarter turn: the stream function
/// `(1 - x^2)^2 (1 - y^2)^2 (1 + 2 x y (x^2 - y^2))`.
fn quarter_swirl(p: Vec3) -> Vec3 {
    let [x, y, _] = p;
    let (a, b) = ((1.0 - x * x).powi(2), (1.0 - y * y).powi(2));
    let (da, db) = (-4.0 * x * (1.0 - x * x), -4.0 * y * (1.0 - y * y));
    let h = 1.0 + 2.0 * x * y * (x * x - y * y);
    let (hx, hy) = (6.0 * x * x * y - 2.0 * y.powi(3), 2.0 * x.powi(3) - 6.0 * x * y * y);
    [a * (db * h + b * hy), -b * (da * h + a * hx), 0.0]
}

/// A quarter of the box between a rotational pair, and the whole box.
fn quarter(set: &PimpleSettings) -> [PimpleSolver; 2] {
    let n = N / 2;
    let mut m = box_mesh([n, n, 1], [1.0, 1.0, 0.1], [Grading::Uniform; 3]).unwrap();
    // the plane y = 0 turned by 90 degrees about z is the plane x = 0
    m.set_periodic_rotation("ymin", "xmin", vec3::ZERO, [0.0, 0.0, 1.0], FRAC_PI_2)
        .unwrap();
    let q = flow(m, &["xmax", "ymax"], set, quarter_swirl);
    let m = box_mesh([N, N, 1], [2.0, 2.0, 0.1], [Grading::Uniform; 3]).unwrap();
    let m = warp(&m, |x| [x[0] - 1.0, x[1] - 1.0, x[2]]).unwrap();
    [q, flow(m, &["xmin", "xmax", "ymin", "ymax"], set, quarter_swirl)]
}

/// The difference of the part from the whole after `steps` at a Courant number of 0.6, over the start speed.
fn part_from_whole([mut q, mut f]: [PimpleSolver; 2], steps: usize) -> f64 {
    let top = speed(&f.u.values);
    for s in [&mut q, &mut f] {
        march(s, steps, 0.6 / (N / 2) as f64 / top);
    }
    apart(&q, 0.0, &f, false) / top
}

#[test]
#[ignore = "known miss, ADR 1544 R3: 1.52e-6 against 1e-10; the cell at the axis is its own partner and keeps the lagged velocity"]
fn r3_quarter_box_known_miss() {
    let of = |keys: &str| part_from_whole(quarter(&settings(&format!("{DDT}{keys}"))), 50);
    let (off, on) = (of(""), of(ON));
    println!("R3 quarter box: time term alone {off:.2e} (>= 1e-6), both keys {on:.2e} (<= 1e-10)");
    assert!(off >= 1e-6 && on <= SEEN);
}

/// Amendment 2: the miss of R3 comes from the cell at the axis and falls with the outer iterations.
#[test]
fn d1_the_miss_of_the_quarter_box_is_the_lag_of_the_cell_at_the_axis() {
    let set = |outer: usize| PimpleSettings {
        n_outer: outer,
        alpha_u: 1.0,
        alpha_p: 1.0,
        ..settings(&format!("{DDT}{ON}"))
    };
    let e = [1, 2, 4, 8].map(|outer| part_from_whole(quarter(&set(outer)), 50));
    let [mut q, mut f] = quarter(&set(1));
    let dt = 0.6 / (N / 2) as f64 / speed(&f.u.values);
    march(&mut q, 1, dt);
    march(&mut f, 1, dt);
    // the cell (i, j) of the quarter is the cell (i + n, j + n) of the whole
    let n = N / 2;
    let d = |c: usize| {
        let whole = (c / n + n) * N + c % n + n;
        vec3::norm(vec3::sub(q.u.values[c], f.u.values[whole]))
    };
    let far = (0..n * n).max_by(|a, b| d(*a).total_cmp(&d(*b))).unwrap();
    println!(
        "D1 1, 2, 4, 8 outer iterations: {}; after one step the largest is {:.2e} in cell {far} (0)",
        e.map(|x| format!("{x:.2e}")).join(" "),
        d(far)
    );
    assert!(far == 0 && e[3] <= 1e-2 * e[0]);
}

/// The circle of radius r about z to the square of half side r: a turn by 90 degrees before or after gives the same.
fn squared(x: Vec3) -> Vec3 {
    let k = x[0].hypot(x[1]) / x[0].abs().max(x[1].abs());
    [k * x[0], k * x[1], x[2]]
}

/// Amendment 2: a box with a square hole, a quarter of it cut where its cells are oblique, against the whole.
#[test]
fn r3b_the_seam_of_a_box_with_a_hole_cannot_be_seen() {
    let walls = ["cylinder", "farfield"];
    let of = |keys: &str| {
        let set = settings(&format!("non_orthogonal_correctors = 2\n{DDT}{keys}"));
        let m = annulus_sector(16, 8, 0.5, 1.0, FRAC_PI_2, Grading::Uniform, 0.1).unwrap();
        let m = warp(&m, |x| squared(turn(x, 3.0 * FRAC_PI_2 / 16.0))).unwrap();
        let q = flow(m, &["inner", "outer"], &set, quarter_swirl);
        let m = cylinder_ogrid(64, 8, 0.5, 1.0, Grading::Uniform, 0.1).unwrap();
        part_from_whole([q, flow(warp(&m, squared).unwrap(), &walls, &set, quarter_swirl)], 50)
    };
    let (off, on) = (of(""), of(ON));
    println!("R3b box with a hole: time term alone {off:.2e} (>= 1e-6), both keys {on:.2e} (<= 1e-10)");
    assert!(off >= 1e-6 && on <= SEEN);
}

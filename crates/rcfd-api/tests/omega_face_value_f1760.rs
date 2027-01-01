//! F-1760, ADR 1816: `turbulence.omega_face_value`. Rows W1, W1c, W4, W6 and W8 to W10 with the limits of the registration; W2, W3, W5 and
//! W7 are runs of the program, in the ADR. Every case text is a `format!` template, so `rules_w19c` E2 does not evaluate it.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::{FixedValue, Profile};
use rcfd_fv::convection::{ConvScheme, TvdLimiter};
use rcfd_fv::{FvGeometry, VectorField};
use rcfd_mesh::{BoundarySpec, Mesh, PatchKind};
use rcfd_turb::sst::SstVariant;
use rcfd_turb::KOmegaSst;
use std::sync::Arc;

const KEY: &str = "turbulence.omega_face_value";
const ON: &str = "omega_face_value = \"omega_times_distance\"\n";
const SCHEMES: [(&str, ConvScheme); 3] = [
    ("upwind", ConvScheme::Upwind),
    ("linear_upwind", ConvScheme::LinearUpwind),
    ("tvd_van_leer", ConvScheme::Tvd(TvdLimiter::VanLeer)),
];

fn data(name: &str) -> String {
    format!("{}/tests/data/{name}.msh", env!("CARGO_MANIFEST_DIR")).replace('\\', "/")
}

// ---- W1: the layer of the logarithmic law, held ----

const NU: f64 = 5e-4;
const KAPPA: f64 = 0.41;

fn from_wall(x: Vec3) -> f64 {
    x[1].min(1.0 - x[1])
}

/// The flux of the speed `ln(9 d / nu) / kappa` along x through every face, `d` the distance to the nearer wall. It is the line
/// integral round the face of a vector potential, so what enters a cell leaves it to the last digits.
fn flux(g: &FvGeometry) -> Vec<f64> {
    // the integral of the speed from the middle of the channel
    let whole = |d: f64| d * ((9.0 * d.max(1e-300) / NU).ln() - 1.0) / KAPPA;
    let psi = |y: f64| {
        let part = whole(0.5) - whole(y.min(1.0 - y));
        if y < 0.5 {
            -part
        } else {
            part
        }
    };
    let (points, areas) = (g.mesh.points(), g.mesh.face_area_vectors());
    let gauss = [
        (-0.6f64.sqrt(), 5.0 / 9.0),
        (0.0, 8.0 / 9.0),
        (0.6f64.sqrt(), 5.0 / 9.0),
    ];
    (0..g.mesh.n_faces())
        .map(|f| {
            let ring = g.mesh.face_points(f);
            let (mut round, mut area) = (0.0, vec3::ZERO);
            for (i, &a) in ring.iter().enumerate() {
                let (a, b) = (points[a], points[ring[(i + 1) % ring.len()]]);
                let mean: f64 = gauss
                    .iter()
                    .map(|(s, w)| 0.5 * w * psi(a[1] + 0.5 * (1.0 + s) * (b[1] - a[1])))
                    .sum();
                round += mean * (b[2] - a[2]);
                area = vec3::add(area, vec3::cross(a, b));
            }
            round * vec3::dot(area, areas[f]).signum()
        })
        .collect()
}

/// Geometric mean of omega over its exact value in the cells that touch a wall with an edge or a corner alone, and in those above
/// them up to 300 wall units. Speed and eddy viscosity of the layer are put back before every iteration.
fn held(file: &str, scheme: ConvScheme, on: bool) -> [f64; 2] {
    held_with(file, scheme, on, false)
}

fn held_with(file: &str, scheme: ConvScheme, on: bool, bounded: bool) -> [f64; 2] {
    let mut mesh = rcfd_io::gmsh::read_file(file).unwrap();
    if mesh.patches().iter().all(|p| p.kind != PatchKind::Cyclic) {
        mesh.set_periodic("xmin", "xmax").unwrap();
    }
    let mut g = FvGeometry::new(Arc::new(mesh)).unwrap();
    if scheme == ConvScheme::LinearUpwind {
        g = g.with_point_fit();
    }
    let g = Arc::new(g);
    let (own, cc) = (g.mesh.owner(), g.mesh.cell_centres());
    let exact: Vec<f64> = cc.iter().map(|x| 1.0 / (0.3 * KAPPA * from_wall(*x))).collect();
    let mut u = VectorField::uniform("u", &g, vec3::ZERO);
    for (v, x) in u.values.iter_mut().zip(cc) {
        v[0] = (9.0 * from_wall(*x) / NU).ln() / KAPPA;
    }
    for wall in ["ymin", "ymax"] {
        u.set_bc(&g, wall, Box::new(FixedValue(Profile::Uniform(vec3::ZERO))))
            .unwrap();
    }
    let phi = flux(&g);
    let mut net = vec![0.0; g.n_cells()];
    for (f, p) in phi.iter().enumerate() {
        net[own[f]] += p;
        if f < g.n_internal {
            net[g.mesh.neighbour()[f]] -= p;
        }
    }
    let leak = net.iter().fold(0.0, |s: f64, v| s.max(v.abs()));
    let most = phi.iter().fold(0.0, |s: f64, v| s.max(v.abs()));
    assert!(leak <= 1e-12 * most, "the flow does not hold together: {leak:.2e}");

    let mut m = KOmegaSst::new(g.clone(), NU, &["ymin", "ymax"], 1.0, 1.0).unwrap();
    m.variant = SstVariant::Bsl;
    m.convection = scheme;
    m.bounded_upstream = bounded;
    m.set_omega_times_distance(on).unwrap();
    m.omega.values.clone_from(&exact);
    let mut settled = false;
    for _ in 0..3000 {
        let old = m.omega.values.clone();
        for ((k, w), x) in m.k.values.iter_mut().zip(&old).zip(cc) {
            *k = KAPPA * from_wall(*x) * w;
        }
        m.update(&u, &phi);
        let change = m.omega.values.iter().zip(&old).map(|(a, b)| (a / b - 1.0).abs());
        settled = change.fold(0.0, f64::max) <= 1e-7;
        if settled {
            break;
        }
    }
    println!("LAYER {scheme:?} bounded {bounded} key {on}: settled {settled}, omega from {:.2e}", m.omega.values.iter().cloned().fold(f64::MAX, f64::min));

    let mut at_wall = vec![false; g.mesh.points().len()];
    let mut face = vec![false; g.n_cells()];
    for wall in ["ymin", "ymax"] {
        for f in g.mesh.patch(wall).unwrap().faces() {
            face[own[f]] = true;
            g.mesh.face_points(f).iter().for_each(|&p| at_wall[p] = true);
        }
    }
    let (mut sum, mut count) = ([0.0; 2], [0.0; 2]);
    for c in 0..g.n_cells() {
        let touches = g
            .mesh
            .cell_faces(c)
            .iter()
            .any(|&f| g.mesh.face_points(f).iter().any(|&p| at_wall[p]));
        let class = match (face[c], touches, from_wall(cc[c])) {
            (true, ..) => continue,
            (_, true, d) if d < 0.3 => 0,
            (_, false, d) if d < 0.15 => 1,
            _ => continue,
        };
        sum[class] += (m.omega.values[c] / exact[c]).ln();
        count[class] += 1.0;
    }
    assert!(count.iter().all(|n| *n > 0.0));
    [0, 1].map(|i| (sum[i] / count[i]).exp())
}

#[test]
fn w1_omega_of_the_logarithmic_law() {
    let mut missed = Vec::new();
    for name in ["free_tetrahedra", "split_bricks"] {
        for (scheme, s) in SCHEMES {
            let [[a, b], [c, d]] = [true, false].map(|on| held(&data(&format!("f1760_{name}")), s, on));
            println!("W1 {name} {scheme}: {a:.3} {b:.3} with the key, {c:.3} {d:.3} without");
            if [a, b].iter().any(|v| !(1.0 / 1.15..=1.15).contains(v)) {
                missed.push(format!("W1 {name} {scheme}"));
            }
            if name == "free_tetrahedra" && c.min(d) < 1.3 {
                missed.push(format!("W1c {scheme}"));
            }
        }
    }
    assert!(missed.is_empty(), "{missed:?}");
}

// ---- W6: omega that a stream carries away from an inlet ----

/// The rms error of omega over its value at the inlet; speed 1 along x through a box of free tetrahedra, the only wall 10 lengths below.
fn decay(scheme: ConvScheme, on: bool) -> f64 {
    let box_ = rcfd_io::gmsh::read_file(data("f1760_inlet_box")).unwrap();
    let mut points = box_.points().to_vec();
    let ring = |f: usize| box_.face_points(f).to_vec();
    let mut cells: Vec<Vec<Vec<usize>>> = (0..box_.n_cells())
        .map(|c| box_.cell_faces(c).iter().map(|&f| ring(f)).collect())
        .collect();
    let mut sides: Vec<BoundarySpec> = box_
        .patches()
        .iter()
        .map(|p| BoundarySpec {
            name: p.name.clone(),
            kind: PatchKind::Generic,
            faces: p.faces().map(ring).collect(),
        })
        .collect();
    let n = points.len();
    points.extend([
        [0.0, -10.0, 0.0],
        [1.0, -10.0, 0.0],
        [0.0, -11.0, 0.0],
        [0.0, -10.0, 1.0],
    ]);
    let far = [[0, 1, 2], [0, 1, 3], [0, 2, 3], [1, 2, 3]]
        .map(|t| t.map(|i| n + i).to_vec())
        .to_vec();
    cells.push(far.clone());
    sides.push(BoundarySpec {
        name: "wall".into(),
        kind: PatchKind::Wall,
        faces: far,
    });
    let mut g = FvGeometry::new(Arc::new(Mesh::from_cell_faces(points, &cells, &sides).unwrap())).unwrap();
    // with the gradient of four neighbours this scheme runs away here with and without the key (ADR 1816, amendment 7)
    if scheme == ConvScheme::LinearUpwind {
        g = g.with_point_fit();
    }
    let g = Arc::new(g);
    let real = g.n_cells() - 1;
    let (beta, k0, w0) = (0.0828, 1e-4, 10.0);
    let exact = |x: Vec3| w0 / (1.0 + beta * w0 * x[0]);
    let mut u = VectorField::uniform("u", &g, [1.0, 0.0, 0.0]);
    u.values[real] = vec3::ZERO;
    let mut phi: Vec<f64> = g.mesh.face_area_vectors().iter().map(|s| s[0]).collect();
    g.mesh.patch("wall").unwrap().faces().for_each(|f| phi[f] = 0.0);
    let mut m = KOmegaSst::new(g.clone(), 1e-7, &["wall"], k0, w0).unwrap();
    m.convection = scheme;
    m.set_omega_times_distance(on).unwrap();
    for (field, value) in [(&mut m.k, k0), (&mut m.omega, w0)] {
        field
            .set_bc(&g, "xmin", Box::new(FixedValue(Profile::scalar(value))))
            .unwrap();
    }
    let mut moved = vec![];
    for _ in 0..3000 {
        let old = m.omega.values.clone();
        m.update(&u, &phi);
        let change = m.omega.values[..real]
            .iter()
            .zip(&old)
            .map(|(a, b)| (a / b - 1.0).abs());
        moved.push(change.fold(0.0, f64::max));
        if moved.last() <= Some(&1e-8) {
            break;
        }
    }
    let at = |i: usize| moved[i.min(moved.len() - 1)];
    println!(
        "W6 {scheme:?}, key {on}: moved {:.1e} {:.1e} {:.1e} at 300, 1000, {}",
        at(299),
        at(999),
        at(2999),
        moved.len()
    );
    assert!(at(2999) <= 1e-6, "W6 {scheme:?}, key {on}: not settled");
    let (mut sum, mut volume) = (0.0, 0.0);
    for ((w, x), v) in m.omega.values[..real]
        .iter()
        .zip(g.mesh.cell_centres())
        .zip(g.mesh.cell_volumes())
    {
        sum += v * (w - exact(*x)).powi(2);
        volume += v;
    }
    (sum / volume).sqrt() / w0
}

#[test]
fn w6_omega_carried_from_an_inlet() {
    let mut missed = Vec::new();
    for (name, scheme) in SCHEMES {
        let [with, without] = [true, false].map(|on| decay(scheme, on));
        println!("W6 {name}: error {with:.3e} with the key, {without:.3e} without");
        if with > 1.5 * without {
            missed.push(name);
        }
    }
    assert!(missed.is_empty(), "W6 {missed:?}");
}

// ---- cases ----

fn parse(text: &str) -> Case {
    Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}\n{text}"))
}

fn solve(text: &str, iterations: usize) -> Simulation {
    let mut sim = Simulation::new(&parse(text)).unwrap_or_else(|e| panic!("{e:?}"));
    sim.run(iterations);
    assert!(sim.failure().is_none(), "{:?}\n{text}", sim.failure());
    sim
}

fn bits(text: &str) -> Vec<u64> {
    let sim = solve(text, 20);
    let all = ["ux", "p", "omega"].map(|f| sim.field(f).unwrap().iter().map(|v| v.to_bits()).collect::<Vec<_>>());
    all.concat()
}

/// A turbulent channel between y = 0 and 1 that a force drives; `more` goes into the turbulence table, `solver` into the solver table.
fn channel(mesh: &str, pair: &str, model: &str, more: &str, solver: &str) -> String {
    let first = match model {
        "k_epsilon" | "rsm" => "epsilon_initial = 10.0\n",
        _ => "omega_initial = 100.0\n",
    };
    format!(
        "[mesh]\nsource = \"file\"\nfile = \"{}\"\n{pair}[physics]\nnu = 5e-4\nrho = 1.0\nbody_force = [2.0, 0.0, 0.0]\n\
         [initial]\nvelocity = [18.0, 0.0, 0.0]\n\
         [boundaries.zmin]\nvelocity = \"symmetry\"\n[boundaries.zmax]\nvelocity = \"symmetry\"\n\
         [boundaries.ymin]\nvelocity = \"fixed\"\n[boundaries.ymax]\nvelocity = \"fixed\"\n\
         [solver]\nalgorithm = \"simplec\"\nmax_iterations = 6000\n{solver}\
         [turbulence]\nmodel = \"{model}\"\nk_initial = 1.0\n{first}{more}",
        data(mesh)
    )
}

fn free(more: &str) -> String {
    let solver = "convection = \"linear_upwind\"\nlinear_upwind_gradient = \"point_neighbours\"\n";
    channel("f1760_free_tetrahedra", "", "k_omega_sst", more, solver)
}

#[test]
fn w4_bricks_do_not_notice() {
    let pair =
        "[mesh.periodic_pairs.x]\na = \"xmin\"\nb = \"xmax\"\ntype = \"translational\"\noffset = [2.0, 0.0, 0.0]\n";
    for (scheme, _) in SCHEMES {
        let [with, without] = [ON, ""].map(|key| {
            let more = format!("convection = \"{scheme}\"\n{key}");
            let sim = solve(&channel("f1760_bricks", pair, "k_omega_sst", &more, ""), 1500);
            let cells = sim.velocity().values.iter().zip(sim.geom.mesh.cell_volumes());
            cells.map(|(u, v)| u[0] * v).sum::<f64>()
        });
        println!("W4 {scheme}: the mean speed changes by {:.2e}", with / without - 1.0);
        assert!((with / without - 1.0).abs() <= 1e-6, "W4 {scheme}: {with} {without}");
    }
}

#[test]
fn w8_no_run_ends_early() {
    for (scheme, _) in SCHEMES {
        let sim = solve(&free(&format!("convection = \"{scheme}\"\n{ON}")), 2000);
        let least = sim.field("omega").unwrap().iter().copied().fold(f64::MAX, f64::min);
        println!("W8 {scheme}: smallest omega {least:.3}");
        assert!(least > 0.0, "W8 {scheme}: {least}");
    }
}

#[test]
fn w9_the_default_written_out_changes_nothing() {
    let [plain, written, with] = ["", "omega_face_value = \"omega\"\n", ON].map(free);
    let [a, b, c] = [&plain, &written, &with].map(|t| parse(t));
    assert_eq!(a.tree.content_hash(), b.tree.content_hash());
    assert_eq!(a.to_toml(), b.to_toml());
    assert!(!a.to_toml().contains("omega_face_value"));
    assert_ne!(a.tree.content_hash(), c.tree.content_hash());
    assert!(c.to_toml().contains("omega_face_value"));
    assert_eq!(bits(&plain), bits(&written));
    assert_ne!(bits(&plain), bits(&with), "the key does nothing");
}

#[test]
fn w10_refused_where_it_was_not_tried() {
    let base = free(ON);
    let model = |name: &str| channel("f1760_free_tetrahedra", "", name, ON, "");
    let solver = |line: &str| base.replace("[solver]\n", &format!("[solver]\n{line}\n"));
    let algorithm = |name: &str| base.replace("\"simplec\"", &format!("\"{name}\""));
    let cases = [
        ("laminar", model("laminar")),
        ("k_epsilon", model("k_epsilon")),
        ("k_omega_wilcox", model("k_omega_wilcox")),
        ("spalart_allmaras", model("spalart_allmaras")),
        ("rsm", model("rsm")),
        ("coupled", algorithm("coupled")),
        ("piso", algorithm("piso")),
        ("pimple", algorithm("pimple")),
        ("compressible", algorithm("compressible")),
        ("periodic_scheme", solver("periodic_scheme = \"internal\"")),
        ("frozen_flow", solver("frozen_flow = true")),
        ("fluid.density", format!("{base}[fluid]\ndensity = \"ideal_gas\"\n")),
        ("multiphase.enabled", format!("{base}[multiphase]\nenabled = true\n")),
        ("mrf", format!("{base}[sources.turning]\ntype = \"mrf\"\n")),
    ];
    for (what, text) in cases {
        let found = Case::parse_toml(&text).expect_err(what);
        let mine: Vec<_> = found.iter().filter(|d| d.path == KEY).collect();
        assert_eq!(mine.len(), 1, "W10 {what}: {found:?}");
        assert!(mine[0].message.contains(what), "W10 {what}: {}", mine[0].message);
    }
    parse(&base);
}

#[test]
fn layer_with_the_bounded_value() {
    for file in ["f1760_free_tetrahedra", "f1760_split_bricks"] {
        for (_, scheme) in SCHEMES {
            for on in [false, true] {
                for bounded in [false, true] {
                    if bounded && !matches!(scheme, ConvScheme::Tvd(_)) {
                        continue;
                    }
                    let r = held_with(&data(file), scheme, on, bounded);
                    println!("RESULT {file} {scheme:?} omega_times_distance {on} bounded {bounded}: {:.3} {:.3}", r[0], r[1]);
                }
            }
        }
    }
}

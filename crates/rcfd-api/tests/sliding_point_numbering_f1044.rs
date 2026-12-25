//! ADR 1297, F-1044: a case with `[dynamic_mesh.wall_displacement]` does not depend on how the mesh numbers its points and where
//! the loops of its faces start (`DeformingRotorJoin::independent_of_numbering`: `EdgeCut::Mean` and
//! `PimpleSettings::rounded_symmetry`). Checks N1 (balance of every cell), N2 (closed form), N3 (renumbered mesh), N4 (default
//! bits), I (the imported mesh with an axial wave), K and K0 (keeping the interface flux, F-1251). The other rows of ADR 1294 are
//! in `sliding_deforming_case_f1044.rs`. The case texts are assembled, so `rules_w19c` E2 does not evaluate them.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::ale::{move_mesh_cut, set_follow_conditions};
use rcfd_fv::bc::{FixedValue, Symmetry, ZeroGradient};
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::motion_mesh::{step_explicit, DeformingRotorJoin, Prescribed, SlidingJoin, SlidingPair};
use rcfd_fv::pimple::{PimpleSettings, PimpleSolver};
use rcfd_fv::sliding_deforming::RotorDeformation;
use rcfd_fv::smoothing::SmoothingMethod;
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_linalg::SolveControl;
use rcfd_mesh::gen::{annulus_3d, box_mesh, Grading};
use rcfd_mesh::motion::{cell_swept_sum, moved_mesh, swept_volumes, swept_volumes_cut, EdgeCut};
use rcfd_mesh::sliding::SlidingInterface;
use rcfd_mesh::Mesh;
use std::f64::consts::PI;
use std::fmt::Write;
use std::sync::Arc;

const STEPS: usize = 25;
const DT: f64 = 0.02;
const AXIS: Vec3 = [0.0, 0.0, 1.0];

/// Prints `value` against `limit`.
fn met(what: &str, value: f64, limit: f64) -> bool {
    let ok = value <= limit;
    let said = if ok { "met" } else { "MISSED" };
    println!("{what}: {value:.3e} (limit {limit:.0e}) {said}");
    ok
}

/// The largest difference over the largest value of `b`; infinite with a NaN.
fn off(a: impl IntoIterator<Item = Vec3>, b: impl IntoIterator<Item = Vec3>) -> f64 {
    let (mut d, mut top) = (0.0f64, 0.0f64);
    let (mut a, mut b) = (a.into_iter(), b.into_iter());
    loop {
        match (a.next(), b.next()) {
            (Some(x), Some(y)) => {
                let e = vec3::norm(vec3::sub(x, y));
                d = if e.is_nan() { f64::INFINITY } else { d.max(e) };
                top = top.max(vec3::norm(y));
            }
            (None, None) => return d / top,
            _ => panic!("not the same number of values"),
        }
    }
}

fn scalars(a: &[f64]) -> impl Iterator<Item = Vec3> + '_ {
    a.iter().map(|x| [*x, 0.0, 0.0])
}

/// A linear congruential generator, numbers in 0 to 1.
struct Random(u64);

impl Random {
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// `mesh` with its points in another order and the loop of every face started at another corner.
fn renumbered(mesh: &Mesh, seed: u64) -> Mesh {
    let (n, mut r) = (mesh.n_points(), Random(seed));
    let mut to: Vec<usize> = (0..n).collect();
    for i in (1..n).rev() {
        to.swap(i, (r.next() * (i + 1) as f64) as usize);
    }
    let mut t = mesh.topology().clone();
    for (p, x) in mesh.points().iter().enumerate() {
        t.points[to[p]] = *x;
    }
    for p in &mut t.face_points {
        *p = to[*p];
    }
    for f in 0..mesh.n_faces() {
        let one = &mut t.face_points[t.face_offsets[f]..t.face_offsets[f + 1]];
        one.rotate_left((r.next() * one.len() as f64) as usize);
    }
    Mesh::from_topology(t).unwrap()
}

// ---------------------------------------------------------------- N1, N2, N4: the volumes

/// Steps of a graded box whose points all move by random amounts, up to 0.15 of a cell from their first place.
fn jolted(mut each: impl FnMut(&Mesh, &[Vec3], &Mesh)) {
    let g = Grading::Uniform;
    let first = box_mesh([5, 4, 3], [1.0, 0.8, 0.6], [g, g, g]).unwrap();
    let mut r = Random(7);
    let mut old = first.clone();
    for _ in 0..20 {
        let mut any = || 0.06 * (r.next() - 0.5);
        let to: Vec<Vec3> = first
            .points()
            .iter()
            .map(|x| vec3::add(*x, [any(), any(), any()]))
            .collect();
        let new = moved_mesh(&old, to.clone()).unwrap();
        each(&old, &to, &new);
        old = new;
    }
}

#[test]
fn n1_the_balance_of_every_cell() {
    let (mut worst, mut apart) = (0.0f64, 0.0f64);
    jolted(|old, to, new| {
        let mean = new.total_volume() / new.n_cells() as f64;
        let w = swept_volumes_cut(old, to, None, EdgeCut::Mean);
        for (c, s) in cell_swept_sum(old, &w).iter().enumerate() {
            worst = worst.max((new.cell_volumes()[c] - old.cell_volumes()[c] - s).abs() / mean);
        }
        for (a, b) in w.iter().zip(swept_volumes(old, to)) {
            apart = apart.max((a - b).abs() / mean);
        }
    });
    println!("N1: the two cuts differ by {apart:.2e} of a cell");
    assert!(apart > 1e-4, "the edges do not warp");
    assert!(met("N1 balance over the mean cell volume", worst, 1e-12));
}

/// The face x = 1 of the unit cube moves by `d` and one end of its lower edge rises by `h`: the edge sweeps
/// `z = h y (x - 1)/d`, and the face the volume `d (1 - h/4)`.
#[test]
fn n2_the_volume_swept_by_a_sheared_edge() {
    let (d, h) = (0.3, 0.2);
    let g = Grading::Uniform;
    let cube = box_mesh([1, 1, 1], [1.0; 3], [g, g, g]).unwrap();
    let exact = d * (1.0 - h / 4.0);
    let (mut worst, mut by_number) = (0.0f64, Vec::new());
    for seed in 0..12 {
        let m = if seed == 0 {
            cube.clone()
        } else {
            renumbered(&cube, seed)
        };
        let to: Vec<Vec3> = m
            .points()
            .iter()
            .map(|&[x, y, z]| [x + d * x, y, z + h * x * y * (1.0 - z)])
            .collect();
        let f = m.patch("xmax").unwrap().start;
        worst = worst.max((swept_volumes_cut(&m, &to, None, EdgeCut::Mean)[f] / exact - 1.0).abs());
        by_number.push(swept_volumes(&m, &to)[f] / d);
    }
    let end = |f: fn(f64, f64) -> f64| by_number.iter().copied().reduce(f).unwrap();
    let (lo, hi) = (end(f64::min), end(f64::max));
    println!("N2: by the numbers {lo:.6} or {hi:.6}, exact {:.6}", exact / d);
    assert!((lo - (1.0 - h / 3.0)).abs() < 1e-12 && (hi - (1.0 - h / 6.0)).abs() < 1e-12);
    assert!(met("N2 closed form", worst, 1e-12));
}

fn hash(x: impl IntoIterator<Item = f64>) -> u64 {
    let bytes = x.into_iter().flat_map(|v| v.to_bits().to_le_bytes());
    bytes.fold(0xcbf2_9ce4_8422_2325, |h: u64, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// Recorded at the fixed commit 1df674296.
const BY_NUMBER: u64 = 11878160980439727887;
/// The same for 25 steps of the library run; its sines are those of one machine.
const RUN_BY_NUMBER: u64 = 5505334519929567406;

#[test]
fn n4_the_default_volumes_keep_their_bits() {
    let mut all = Vec::new();
    jolted(|old, to, _| all.extend(swept_volumes(old, to)));
    let h = hash(all);
    println!("N4: {h}");
    assert_eq!(h, BY_NUMBER);
}

#[test]
#[ignore = "recorded on one machine: the bits depend on its sine"]
fn n4_the_default_run_keeps_its_bits() {
    let s = turning(blocks(), false);
    let h = hash(s.u.values.iter().flatten().chain(&s.p.values).chain(&s.phi).copied());
    println!("N4 run: {h}");
    assert_eq!(h, RUN_BY_NUMBER);
}

// ---------------------------------------------------------------- the library runs on P3

/// The blocks of ADR 1294's pair P3.
fn blocks() -> [Mesh; 2] {
    let block = |n: [usize; 3], a, b| annulus_3d(n[0], n[1], n[2], a, b, 0.4, 0.0, Grading::Uniform).unwrap();
    [block([48, 4, 2], 1.0, 1.5), block([40, 4, 3], 1.5, 2.0)]
}

/// ADR 1294's wavy wall with its axial part.
fn wavy([x, y, z]: Vec3, t: f64) -> Vec3 {
    let s = (4.0 * t).sin();
    let a = 0.1 * s * (1.0 + 0.5 * (3.0 * y.atan2(x)).cos());
    let w = 0.03 * s * (PI * z / 0.4).sin() * y.atan2(x).cos();
    [a * (x / x.hypot(y)), a * (y / x.hypot(y)), w]
}

fn control(tol_abs: f64, tol_rel: f64) -> SolveControl {
    SolveControl {
        tol_abs,
        tol_rel,
        max_iter: 5000,
    }
}

const SMOOTH: SmoothingMethod = SmoothingMethod::Laplacian;

fn names(n: &[&str]) -> Vec<String> {
    n.iter().map(|x| x.to_string()).collect()
}

fn pair([a, b]: [Mesh; 2]) -> SlidingInterface {
    SlidingInterface::cylindrical(a, "outer", b, "inner", vec3::ZERO, AXIS, 1e-8).unwrap()
}

/// The solver of ADR 1294's library run.
fn solver(mesh: &Mesh) -> PimpleSolver {
    let g = Arc::new(FvGeometry::new(Arc::new(mesh.clone())).unwrap());
    let mut u = VectorField::from_fn("U", &g, |x| [0.5 * x[0], -0.5 * x[1], 0.0]);
    let wall = Box::new(FixedValue::vector(vec3::ZERO));
    u.set_bc(&g, "inner", wall).unwrap();
    u.set_bc(&g, "outer", Box::new(ZeroGradient)).unwrap();
    for z in ["zmin", "zmax"] {
        u.set_bc(&g, z, Box::new(Symmetry)).unwrap();
    }
    let mut p = ScalarField::uniform("p", &g, 0.0);
    p.set_bc(&g, "outer", Box::new(FixedValue::scalar(0.0))).unwrap();
    let mut settings = PimpleSettings::piso(0.1);
    settings.convection = ConvScheme::Central;
    settings.non_orth_correctors = 6;
    settings.momentum_solver = control(1e-14, 1e-13);
    settings.pressure_solver = control(1e-16, 1e-13);
    PimpleSolver::new(g, u, p, settings)
}

/// The rotor turns at 1 rad/s and its wall waves, on `blocks`; `independent` as the case or by the library's default.
fn turning(blocks: [Mesh; 2], independent: bool) -> PimpleSolver {
    let iface = pair(blocks);
    let cur = iface.mesh_at(0.0).unwrap();
    let inner = names(&["inner"]);
    let join = SlidingJoin::new(SlidingPair::Annulus { iface, cur }, inner.clone(), false, 1.0, 0.1);
    let (slip, c) = (names(&["zmin", "zmax"]), control(1e-16, 1e-12));
    let mut join = DeformingRotorJoin::new(join, inner, Box::new(wavy), &slip, SMOOTH, c, 0.0).unwrap();
    if independent {
        join = join.independent_of_numbering();
    }
    let mut s = solver(join.mesh());
    let mut source = Prescribed::constant_speed(vec3::ZERO, AXIS, 1.0);
    for _ in 0..STEPS {
        step_explicit(&mut source, &mut join, &mut s, DT).unwrap();
    }
    s
}

/// N3: the points of both blocks in random orders, their face loops from random corners.
#[test]
fn n3_renumbered_points_give_the_same_run() {
    let first = turning(blocks(), true);
    let by_number = turning(blocks(), false);
    let mut ok = true;
    for seed in [1, 2] {
        let other = || blocks().map(|m| renumbered(&m, seed));
        let s = turning(other(), true);
        let d = |s: &PimpleSolver, to: &PimpleSolver| {
            let u = off(s.u.values.iter().copied(), to.u.values.iter().copied());
            [u, off(scalars(&s.p.values), scalars(&to.p.values))]
        };
        let [u, p] = d(&s, &first);
        ok &= met(&format!("N3 order {seed}: velocity"), u, 1e-12);
        ok &= met(&format!("N3 order {seed}: pressure"), p, 1e-12);
        let [u, _] = d(&turning(other(), false), &by_number);
        println!("N3 order {seed}: by the default the velocity changes by {u:.2e}");
        ok &= u > 1e-7;
    }
    assert!(ok);
}

// ---------------------------------------------------------------- I, K: the case

/// The case on `mesh` (its table and the more of `[mesh.sliding]`) at `omega`, in coordinates named `v`, the generator's
/// x, y and z.
fn case(mesh: &str, more: &str, omega: f64, v: [&str; 3]) -> Simulation {
    let [x, y, z] = v;
    let s = "sin(4 [1/s] * t)";
    let a = format!("0.1 [m] * {s} * (1 + 0.5 * cos(3 * atan2({y}, {x})))");
    let w = format!("0.03 [m] * {s} * sin(pi * {z} / 0.4 [m]) * cos(atan2({y}, {x}))");
    let radial = |c: &str| format!("{a} * ({c} / hypot({x}, {y}))");
    let keys = |list: [String; 3], name: &str| {
        let line = |(k, e): (&str, String)| format!("{name}{k} = \"{e}\"\n");
        v.into_iter().zip(list).map(line).collect::<String>()
    };
    let start = [format!("0.5 [1/s] * {x}"), format!("-0.5 [1/s] * {y}"), String::new()];
    let text = [
        mesh.to_string(),
        format!("\n[mesh.sliding]\nangular_velocity = {omega:?}\nrotor_walls = \"rotating\"\n{more}"),
        "\n[dynamic_mesh]\nenabled = true\ndeformation = \"smoothing\"\nmoving_patches = [\"inner\"]\n".into(),
        format!(
            "\n[dynamic_mesh.wall_displacement]\n{}",
            keys([radial(x), radial(y), w], "")
        ),
        format!(
            "\n[physics]\nnu = 0.1\n\n[initial]\n{}",
            keys(start, "velocity_expression_")
        ),
        "\n[boundaries.inner]\nvelocity = \"fixed\"\n\n[boundaries.outer]\nvelocity = \"zero_gradient\"\n".into(),
        "pressure = \"fixed\"\npressure_value = 0.0\n\n[boundaries.zmin]\nvelocity = \"symmetry\"\n".into(),
        "\n[boundaries.zmax]\nvelocity = \"symmetry\"\n\n[solver]\nalgorithm = \"piso\"\n".into(),
        "convection = \"central\"\nnon_orthogonal_correctors = 6\nmomentum_rel_tol = 1e-13\n".into(),
        "pressure_rel_tol = 1e-13\npressure_abs_tol = 1e-16\nmomentum_max_iter = 5000\n".into(),
        format!("pressure_max_iter = 5000\ndt = {DT:?}\nend_time = 10.0\n"),
    ]
    .concat();
    let c = Case::parse_toml(&text).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    Simulation::new(&c).unwrap_or_else(|e| panic!("{e:?}\n{text}"))
}

fn generated(omega: f64) -> Simulation {
    let mesh = format!(
        "[mesh]\ngenerator = \"{}\"\nnx = 48\nny = 4\nnz = 2\nnx_right = 40\nny_right = 4\nnz_right = 3\n{}",
        "annulus_3d_cylindrical_interface", "r_in = 1.0\nr_interface = 1.5\nr_out = 2.0\nlz = 0.4\n"
    );
    case(&mesh, "", omega, ["x", "y", "z"])
}

/// The nodes of a hexahedron of [`annulus_3d`] from its lower and its upper face.
fn hexahedron(m: &Mesh, c: usize) -> Vec<usize> {
    let p = m.points();
    let inside = |f: &usize| m.owner()[*f] == c || m.neighbour().get(*f) == Some(&c);
    let level = |f: &usize| m.face_points(*f).iter().all(|&i| p[i][2] == p[m.face_points(*f)[0]][2]);
    let mut flat: Vec<&[usize]> = (0..m.n_faces())
        .filter(inside)
        .filter(level)
        .map(|f| m.face_points(f))
        .collect();
    flat.sort_by(|a, b| p[a[0]][2].total_cmp(&p[b[0]][2]));
    let mut nodes = flat[0].to_vec();
    let turn = |i: usize| vec3::cross(p[nodes[i]], p[nodes[(i + 1) % 4]])[2];
    if (0..4).map(turn).sum::<f64>() < 0.0 {
        nodes.reverse();
    }
    for i in 0..4 {
        let x = p[nodes[i]];
        let above = flat[1].iter().find(|&&j| p[j][0] == x[0] && p[j][1] == x[1]);
        nodes.push(*above.unwrap());
    }
    nodes
}

/// The two blocks as a Gmsh 2.2 file, their points moved by `to`.
fn gmsh(blocks: &[Mesh; 2], to: fn(Vec3) -> Vec3) -> String {
    let tags = ["inner", "rotor_side", "stator_side", "outer", "zmin", "zmax"];
    let mut s = "$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n8\n".to_string();
    for (i, n) in tags.iter().enumerate() {
        writeln!(s, "2 {} \"{n}\"", i + 1).unwrap();
    }
    s += "3 100 \"rotor\"\n3 101 \"stator\"\n$EndPhysicalNames\n$Nodes\n";
    writeln!(s, "{}", blocks[0].n_points() + blocks[1].n_points()).unwrap();
    for (i, x) in blocks.iter().flat_map(|b| b.points()).enumerate() {
        let x = to(*x);
        writeln!(s, "{} {:?} {:?} {:?}", i + 1, x[0], x[1], x[2]).unwrap();
    }
    let mut elements: Vec<(usize, usize, Vec<usize>)> = Vec::new();
    for (k, b) in blocks.iter().enumerate() {
        let first = 1 + k * blocks[0].n_points();
        let mut add =
            |kind, tag, nodes: &[usize]| elements.push((kind, tag, nodes.iter().map(|i| i + first).collect()));
        for (patch, tag) in [("inner", 1 + 2 * k), ("outer", 2 + 2 * k), ("zmin", 5), ("zmax", 6)] {
            for f in b.patch(patch).unwrap().faces() {
                add(3, tag, b.face_points(f));
            }
        }
        for c in 0..b.n_cells() {
            add(5, 100 + k, &hexahedron(b, c));
        }
    }
    write!(s, "$EndNodes\n$Elements\n{}\n", elements.len()).unwrap();
    for (i, (kind, tag, nodes)) in elements.iter().enumerate() {
        let n: Vec<String> = nodes.iter().map(usize::to_string).collect();
        writeln!(s, "{} {kind} 2 {tag} {tag} {}", i + 1, n.join(" ")).unwrap();
    }
    s + "$EndElements\n"
}

fn step(s: &mut Simulation) {
    s.step();
    assert!(s.failure().is_none(), "{:?}", s.failure());
}

fn gcl(s: &Simulation) -> f64 {
    *s.monitors.get("sliding_gcl").unwrap().y.last().unwrap()
}

/// I: the wave with its axial part on the generator and on the file, the axis along z and along x.
#[test]
fn i_the_imported_mesh_with_an_axial_wave() {
    let dir = std::env::temp_dir().join(format!("rcfd_f1044_n_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut ok = true;
    let same: fn(Vec3) -> Vec3 = |x| x;
    let turned: fn(Vec3) -> Vec3 = |x| [x[2], x[0], x[1]];
    let back: fn(Vec3) -> Vec3 = |x| [x[1], x[2], x[0]];
    let frames = [("z", same, same, ["x", "y", "z"]), ("x", turned, back, ["y", "z", "x"])];
    for (axis, to, back, v) in frames {
        let path = dir.join(format!("{axis}.msh"));
        std::fs::write(&path, gmsh(&blocks(), to)).unwrap();
        let path = path.to_string_lossy().replace('\\', "/");
        let more = format!(
            "interface = \"stage\"\n\n[mesh.interfaces.stage]\nrotor_zone = \"rotor\"\nrotor_patch = \"rotor_side\"\nstator_patch = \"stator_side\"\norigin = [0.0, 0.0, 0.0]\naxis = {:?}\n",
            to(AXIS)
        );
        let mut a = case(
            &format!("[mesh]\nsource = \"file\"\nfile = \"{path}\"\n"),
            &more,
            1.0,
            v,
        );
        let mut b = generated(1.0);
        let mut w = [0.0f64; 4];
        for _ in 0..STEPS {
            step(&mut a);
            step(&mut b);
            let (ga, gb) = (&a.geom.mesh, &b.geom.mesh);
            let turned_back = |x: &[Vec3]| x.iter().map(|x| back(*x)).collect::<Vec<_>>();
            let e = [
                off(turned_back(ga.cell_centres()), gb.cell_centres().iter().copied()),
                off(turned_back(&a.velocity().values), b.velocity().values.iter().copied()),
                off(scalars(&a.pressure().values), scalars(&b.pressure().values)),
                gcl(&a).max(gcl(&b)),
            ];
            w = [0, 1, 2, 3].map(|i| w[i].max(e[i]));
        }
        for (what, w) in ["cell centres", "velocity", "pressure", "balance"].iter().zip(w) {
            ok &= met(&format!("I axis {axis}: {what}"), w, 1e-12);
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
    assert!(ok);
}

/// K: keeping the interface flux (F-1251) is accepted and changes nothing; at 0 rad/s the run is that on the frozen joined
/// mesh with the same wall displacement.
#[test]
fn k_keeping_the_interface_flux_changes_nothing() {
    let mut ok = true;
    let bits = |s: &Simulation| {
        let fields = s.velocity().values.iter().flatten().chain(&s.pressure().values);
        fields.chain(s.flux()).map(|x| x.to_bits()).collect::<Vec<u64>>()
    };
    let (iface, c) = (pair(blocks()), control(1e-16, 1e-12));
    let (inner, slip) = (names(&["inner"]), names(&["zmin", "zmax"]));
    let rotor = RotorDeformation::new(iface.clone(), &inner, &slip, SMOOTH, c).unwrap();
    let mut frozen = solver(&iface.mesh_at(0.0).unwrap().mesh);
    frozen.settings.rounded_symmetry = true;
    frozen.settings.component_diagonal = true; // the default of a case (ADR 1386)
    let mut w = [0.0f64; 2];
    for omega in [1.0, 0.0] {
        let (mut a, mut b) = (generated(omega), generated(omega));
        assert_eq!(b.set_sliding_keep_interface_flux(true), Ok(()));
        for _ in 0..STEPS {
            step(&mut a);
            step(&mut b);
            ok &= bits(&a) == bits(&b);
            if omega != 0.0 {
                continue;
            }
            let t = frozen.time + DT;
            let now = rotor.displaced(|x| wavy(x, t)).unwrap().unwrap();
            let to = now.mesh_at(0.0).unwrap().mesh.points().to_vec();
            let old = frozen.geom.mesh.clone();
            let st = move_mesh_cut(&frozen.geom, to, DT, EdgeCut::Mean).unwrap();
            let walls = set_follow_conditions(&mut frozen.u, &st, &old, &inner, DT).unwrap();
            frozen.step_ale_with_walls(DT, st.geom, st.mesh_flux, walls).unwrap();
            let u = off(b.velocity().values.iter().copied(), frozen.u.values.iter().copied());
            let p = off(scalars(&b.pressure().values), scalars(&frozen.p.values));
            w = [w[0].max(u), w[1].max(p)];
        }
        println!("K speed {omega}: equal bits so far: {ok}");
    }
    ok &= met("K0 the frozen joined mesh: velocity", w[0], 1e-12);
    ok &= met("K0 the frozen joined mesh: pressure", w[1], 1e-12);
    assert!(ok);
}

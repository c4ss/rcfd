//! F-1573 (ADR 1757): `[mesh.reshape]` in a flow case on a mesh file. Checks E1 to E5, W1, W2, T1 to T3, Z1, D1, D2, X1
//! and B1 of the registration. Every case text is a `format!` template, so `rules_w19c` E2 does not evaluate it.

use rcfd_api::case::{Case, Diagnostic};
use rcfd_api::sim::{build_mesh, Simulation};
use rcfd_api::study::{run_study, StudyOptions};
use rcfd_core::vec3::{add, dot, norm, scale, sub, unit, Vec3};
use rcfd_io::native_mesh::{write_file, NativeMesh};
use rcfd_mesh::boundary_layers::{tetrahedralize_with_layers, WallLayers};
use rcfd_mesh::mesh::BoundarySpec;
use rcfd_mesh::quality::check_mesh;
use rcfd_mesh::surface::{box_surface, icosphere, TriSurface};
use rcfd_mesh::tetmesh::TetOptions;
use rcfd_mesh::{Mesh, PatchKind};
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::PI;
use std::path::PathBuf;

/// The displacements of the eight control points of a lattice of 2 x 2 x 2 that stretch the box along x, y and z by a
/// number each, in the shares `by`.
fn stretch(name: &str, value: f64, by: Vec3) -> String {
    let (mut at, mut to) = (Vec::new(), Vec::new());
    for i in 0..8 {
        let p = [i & 1, i >> 1 & 1, i >> 2];
        let side = |d: usize| if p[d] == 0 { -by[d] } else { by[d] };
        at.push(format!("{p:?}"));
        to.push(format!("{:?}", [side(0), side(1), side(2)]));
    }
    let (at, to) = (at.join(", "), to.join(", "));
    format!("[mesh.reshape.numbers.{name}]\nvalue = {value:?}\nat = [{at}]\nmove = [{to}]\n")
}

/// A ball of radius 1 in the middle of a box, as patches `ball` and `room`.
fn ball(half: f64, level: usize, layers: Option<WallLayers>) -> Mesh {
    let room = box_surface([-half; 3], [half; 3], [6; 3]);
    let ball = icosphere(1.0, level);
    let k = room.points.len();
    let inward = ball.tris.iter().map(|t| [t[0] + k, t[2] + k, t[1] + k]);
    let surface = TriSurface {
        points: room.points.iter().chain(&ball.points).copied().collect(),
        tris: room.tris.iter().copied().chain(inward).collect(),
        tags: [vec![0; room.tris.len()], vec![1; ball.tris.len()]].concat(),
    };
    let names = BTreeMap::from([(0, "room".to_string()), (1, "ball".to_string())]);
    let regions = if layers.is_some() {
        BTreeSet::from([1])
    } else {
        BTreeSet::new()
    };
    let layers = layers.unwrap_or(WallLayers {
        first: 0.02,
        growth: 1.3,
        count: 4,
    });
    let made = tetrahedralize_with_layers(&surface, &regions, layers, &TetOptions::default(), &names);
    let mut mesh = made.unwrap().mesh;
    mesh.add_node_set("some", (0..20).collect()).unwrap();
    mesh.add_cell_zone("air", (0..mesh.n_cells()).collect()).unwrap();
    mesh
}

/// The mesh written as a file, and its path as a case names it.
fn file(tag: &str, mesh: &Mesh) -> (PathBuf, String) {
    let d = std::env::temp_dir().join(format!("rcfd_f1573_{}_{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let path = d.join("mesh.rcfdmesh");
    let native = NativeMesh {
        mesh: Some(mesh.clone()),
        ..Default::default()
    };
    write_file(&path, &native).unwrap();
    (d, path.to_string_lossy().replace('\\', "/"))
}

fn text(file: &str, rest: &str) -> String {
    format!("[mesh]\nsource = \"file\"\nfile = \"{file}\"\n{rest}")
}

fn parse(text: &str) -> Case {
    Case::parse_toml(text).unwrap_or_else(|d| panic!("{d:?}\n{text}"))
}

fn built(text: &str) -> Mesh {
    build_mesh(&parse(text)).unwrap_or_else(|d| panic!("{d:?}"))
}

/// The diagnostics of a case: those of parsing, else those of `build_mesh`.
fn diags(text: &str) -> Vec<Diagnostic> {
    match Case::parse_toml(text) {
        Err(d) => d,
        Ok(c) => build_mesh(&c).err().unwrap_or_default(),
    }
}

fn points_of(mesh: &Mesh, patch: &str) -> BTreeSet<usize> {
    let faces = mesh.patch(patch).unwrap().faces();
    faces.flat_map(|f| mesh.face_points(f).to_vec()).collect()
}

/// The volume inside a patch of triangles seen from the mesh, by the tetrahedra to the origin.
fn inside(mesh: &Mesh, patch: &str, at: &[Vec3]) -> f64 {
    let faces = mesh.patch(patch).unwrap().faces();
    let one = |f: usize| {
        let p = mesh.face_points(f);
        let (a, b, c) = (at[p[0]], at[p[1]], at[p[2]]);
        let n = rcfd_core::vec3::cross(b, c);
        -dot(a, n) / 6.0
    };
    faces.map(one).sum()
}

const BALL: &str = "[mesh.reshape]\nsurfaces = [\"ball\"]\n";

/// The ball as an ellipsoid of half axes 1.2, 1 and 0.8.
fn ellipsoid() -> String {
    let three = [
        stretch("long", 0.2, [1.0, 0.0, 0.0]),
        stretch("wide", 0.0, [0.0, 1.0, 0.0]),
        stretch("high", -0.2, [0.0, 0.0, 1.0]),
    ];
    format!("{BALL}{}", three.concat())
}

/// E1 to E5 and B1.
#[test]
fn e_a_ball_becomes_an_ellipsoid() {
    let mesh = ball(3.0, 4, None);
    let (d, f) = file("ellipsoid", &mesh);
    let case = text(&f, &ellipsoid());
    let new = built(&case);
    let to = |p: Vec3| [1.2 * p[0], p[1], 0.8 * p[2]];
    // E5
    let on_ball = points_of(&mesh, "ball");
    let off = |&i: &usize| norm(sub(new.points()[i], to(mesh.points()[i])));
    let most = on_ball.iter().map(off).fold(0.0, f64::max);
    println!("E5: the points of the ball are off by {most:e} of the radius");
    assert!(most <= 1e-12, "E5");
    // E1, E2
    let moved: Vec<Vec3> = mesh.points().iter().map(|p| to(*p)).collect();
    let left_out = inside(&mesh, "ball", &moved);
    let off = (new.total_volume() / (216.0 - left_out) - 1.0).abs();
    let exact = 4.0 / 3.0 * PI * 1.2 * 0.8;
    println!("E1: volume off by {off:e}; E2: left out {left_out}, the ellipsoid {exact}");
    assert!(off <= 1e-12, "E1");
    assert!(((216.0 - new.total_volume()) / exact - 1.0).abs() <= 0.01, "E2");
    // E3
    let q = check_mesh(&new);
    println!("E3: {} cells, largest angle {:.1}", q.n_cells, q.max_non_orthogonality);
    assert!(q.errors.is_empty(), "E3: {:?}", q.errors);
    // E4
    for i in points_of(&mesh, "room") {
        let bits = |m: &Mesh| m.points()[i].map(f64::to_bits);
        assert_eq!(bits(&mesh), bits(&new), "E4: point {i} of the room");
    }
    // B1
    assert_eq!(built(&case).content_hash(), new.content_hash(), "B1");
    std::fs::remove_dir_all(d).unwrap();
}

/// The height of the cell at each face of the ball, across the face, with the face's normal; only prisms.
fn first_heights(mesh: &Mesh) -> Vec<Option<f64>> {
    let one = |f: usize| {
        let c = mesh.owner()[f];
        let base = mesh.face_points(f);
        let all: BTreeSet<usize> = mesh
            .cell_faces(c)
            .iter()
            .flat_map(|&f| mesh.face_points(f).to_vec())
            .collect();
        let top: Vec<usize> = all.into_iter().filter(|p| !base.contains(p)).collect();
        if top.len() != 3 || mesh.cell_faces(c).len() != 5 {
            return None;
        }
        let sum = top.iter().fold([0.0; 3], |s, &p| add(s, mesh.points()[p]));
        let n = unit(mesh.face_area_vectors()[f]);
        Some(dot(n, sub(mesh.face_centres()[f], scale(sum, 1.0 / 3.0))))
    };
    mesh.patch("ball").unwrap().faces().map(one).collect()
}

/// W1 and W2: prisms at the ball keep their heights, and everything named lives through the move.
#[test]
fn w_the_layers_at_the_wall_live_through_it() {
    let layers = WallLayers {
        first: 0.01,
        growth: 1.3,
        count: 5,
    };
    let mesh = ball(3.0, 3, Some(layers));
    let (d, f) = file("layers", &mesh);
    let new = built(&text(&f, &ellipsoid()));
    let (before, after) = (first_heights(&mesh), first_heights(&new));
    let (mut most, mut seen) = (0.0f64, 0);
    for (i, f) in mesh.patch("ball").unwrap().faces().enumerate() {
        let n = unit(mesh.face_area_vectors()[f]);
        let along = 1.2 * n[0] * n[0] + n[1] * n[1] + 0.8 * n[2] * n[2];
        if let (Some(a), Some(b), true) = (before[i], after[i], (along - 1.0).abs() <= 0.01) {
            most = most.max((b / a - 1.0).abs());
            seen += 1;
        }
    }
    println!("W1: {seen} faces, the height of the first cell changes by at most {most:.4}");
    assert!(seen >= 20, "W1 needs faces to look at");
    assert!(most <= 0.05, "W1");
    // W2
    let (a, b) = (mesh.topology(), new.topology());
    assert_eq!((&a.face_offsets, &a.face_points), (&b.face_offsets, &b.face_points));
    assert_eq!((&a.owner, &a.neighbour), (&b.owner, &b.neighbour));
    assert_eq!(
        (&a.patches, &a.cell_zones, &a.face_zones),
        (&b.patches, &b.cell_zones, &b.face_zones)
    );
    assert_eq!(new.node_sets(), built(&text(&f, "")).node_sets());
    let prisms = |h: &[Option<f64>]| h.iter().flatten().filter(|h| **h > 0.0).count();
    assert_eq!(prisms(&before), prisms(&after));
    let q = check_mesh(&new);
    assert!(q.errors.is_empty(), "W2: {:?}", q.errors);
    std::fs::remove_dir_all(d).unwrap();
}

/// The number after `what` in a message.
fn number_after(message: &str, what: &str) -> f64 {
    let rest = &message[message.find(what).unwrap_or_else(|| panic!("no '{what}' in {message}")) + what.len()..];
    let end = rest.find([',', ' ', ')']).unwrap_or(rest.len());
    rest[..end].parse().unwrap_or_else(|_| panic!("{what}: {rest}"))
}

/// T1 to T3 on a narrow room.
#[test]
fn t_a_move_that_spoils_a_cell() {
    let mesh = ball(1.6, 3, None);
    let (d, f) = file("room", &mesh);
    let long = |by: f64| text(&f, &format!("{BALL}{}", stretch("long", by, [1.0, 0.0, 0.0])));
    // T1: the wall would come to 2 while the room ends at 1.6
    let e = diags(&long(1.0));
    assert_eq!(e.len(), 1);
    assert_eq!(e[0].path, "mesh.reshape.numbers", "{e:?}");
    let m = &e[0].message;
    println!("T1: {m}");
    let cell = number_after(m, "spoils cell ") as usize;
    let share = number_after(m, "still works is ");
    let place = mesh.cell_centres()[cell];
    assert!((number_after(m, " at (") - place[0]).abs() <= 1e-6, "{place:?}");
    let points: BTreeSet<usize> = mesh
        .cell_faces(cell)
        .iter()
        .flat_map(|&f| mesh.face_points(f).to_vec())
        .collect();
    let far = |a: &usize, b: &usize| norm(sub(mesh.points()[*a], mesh.points()[*b]));
    let size = points
        .iter()
        .flat_map(|a| points.iter().map(move |b| far(a, b)))
        .fold(0.0, f64::max);
    let gap = norm(place) - 1.0;
    println!("T1: the cell of size {size:.3} lies {gap:.3} from the ball");
    assert!(gap <= 2.0 * size, "T1");
    assert!(
        (number_after(m, "with long = ") - share).abs() <= 1e-12,
        "T1: the number at the share"
    );
    // T2
    assert!(share > 0.1 && share < 0.6, "T2: {share}");
    assert_eq!(diags(&long(0.999 * share)), vec![], "T2: 0.999 of the share works");
    let beyond = diags(&long(1.05 * share));
    assert!(
        beyond.len() == 1 && beyond[0].message.contains("spoils cell"),
        "T2: {beyond:?}"
    );
    // T3
    let grown = text(&f, &format!("{BALL}{}", stretch("size", 0.4, [1.0; 3])));
    let new = build_mesh(&parse(&grown)).unwrap_or_else(|d| panic!("T3: {d:?}"));
    let q = check_mesh(&new);
    println!("T3: largest angle {:.2}", q.max_non_orthogonality);
    assert!(q.errors.is_empty(), "T3: {:?}", q.errors);
    let first = first_share(&mesh, |p| scale(p, 0.4));
    println!("T3: without spreading {first:.3} of the move works");
    assert!(first < 0.999, "T3: the first try must fail, or the check shows nothing");
    std::fs::remove_dir_all(d).unwrap();
}

/// The share that works on the first try.
fn first_share(mesh: &Mesh, by: impl Fn(Vec3) -> Vec3) -> f64 {
    use rcfd_mesh::morph::{edges_of, settle, FlowCells};
    use rcfd_mesh::reshape::Hold;
    let mut hold = vec![Hold::Free; mesh.n_points()];
    points_of(mesh, "room").iter().for_each(|&p| hold[p] = Hold::Fixed);
    let given: Vec<(usize, Vec3)> = points_of(mesh, "ball")
        .iter()
        .map(|&p| (p, by(mesh.points()[p])))
        .collect();
    let r = settle(mesh.points(), &edges_of(mesh), &hold, &given, &FlowCells::new(mesh)).unwrap();
    r.unwrap().first_share
}

/// Points of a round or elliptical section: a square of 8 x 8 cells in the middle and 6 rings of 32 around it.
const CORE: usize = 8;
const RINGS: usize = 6;
const LONG: usize = 12;

/// A duct along z of half axes `a` and `b` and length 3; its inner block follows the axes by `core`.
fn duct(a: f64, b: f64, core: [f64; 2]) -> Mesh {
    let (n, around) = (CORE, 4 * CORE);
    let border = |k: usize| match (k / n, k % n) {
        (0, i) => [i, 0],
        (1, i) => [n, i],
        (2, i) => [n - i, n],
        (_, i) => [0, n - i],
    };
    let square = |[i, j]: [usize; 2]| -> [f64; 2] {
        let at = |i: usize| 2.0 * i as f64 / n as f64 - 1.0;
        // the block bulges, so that the corners of its cells do not flatten
        let (x, y) = (at(i), at(j));
        [
            core[0] * x * (1.0 + 0.2 * (1.0 - y * y)),
            core[1] * y * (1.0 + 0.2 * (1.0 - x * x)),
        ]
    };
    let mut section: Vec<[f64; 2]> = Vec::new();
    for j in 0..=n {
        for i in 0..=n {
            section.push(square([i, j]));
        }
    }
    let inner = section.len();
    for r in 1..=RINGS {
        for k in 0..around {
            let t = 2.0 * PI * k as f64 / around as f64 - 0.75 * PI;
            let (p, w) = (square(border(k)), r as f64 / RINGS as f64);
            let q = [a * t.cos(), b * t.sin()];
            section.push([p[0] + w * (q[0] - p[0]), p[1] + w * (q[1] - p[1])]);
        }
    }
    let ring = |r: usize, k: usize| match r {
        0 => {
            let [i, j] = border(k % around);
            i + (n + 1) * j
        }
        _ => inner + around * (r - 1) + k % around,
    };
    let mut quads: Vec<[usize; 4]> = Vec::new();
    for j in 0..n {
        for i in 0..n {
            let p = i + (n + 1) * j;
            quads.push([p, p + 1, p + n + 2, p + n + 1]);
        }
    }
    for r in 0..RINGS {
        for k in 0..around {
            quads.push([ring(r, k), ring(r + 1, k), ring(r + 1, k + 1), ring(r, k + 1)]);
        }
    }
    let m = section.len();
    let mut points = Vec::new();
    for l in 0..=LONG {
        points.extend(section.iter().map(|p| [p[0], p[1], 3.0 * l as f64 / LONG as f64]));
    }
    let mut cells = Vec::new();
    let (mut inlet, mut outlet, mut wall) = (Vec::new(), Vec::new(), Vec::new());
    for l in 0..LONG {
        for (c, q) in quads.iter().enumerate() {
            let (lower, upper) = (q.map(|p| p + l * m), q.map(|p| p + (l + 1) * m));
            let mut faces = vec![lower.to_vec(), upper.to_vec()];
            for i in 0..4 {
                let j = (i + 1) % 4;
                faces.push(vec![lower[i], lower[j], upper[j], upper[i]]);
            }
            if l == 0 {
                inlet.push(faces[0].clone());
            }
            if l + 1 == LONG {
                outlet.push(faces[1].clone());
            }
            if c >= n * n + (RINGS - 1) * around {
                // the side between the second and the third point of a cell of the last ring
                wall.push(faces[3].clone());
            }
            cells.push(faces);
        }
    }
    let spec = |name: &str, kind, faces| BoundarySpec {
        name: name.into(),
        kind,
        faces,
    };
    let sides = [
        spec("inlet", PatchKind::Inlet, inlet),
        spec("outlet", PatchKind::Outlet, outlet),
        spec("wall", PatchKind::Wall, wall),
    ];
    Mesh::from_cell_faces(points, &cells, &sides).unwrap()
}

/// Laminar flow at a mean speed of 1 with `inlet` as the boundary there; `dp` is the loss.
fn flow(inlet: &str) -> String {
    format!(
        "[physics]\nnu = 0.5\nrho = 1.0\n[boundaries.inlet]\n{inlet}\n[boundaries.outlet]\nvelocity = \"zero_gradient\"\n\
         pressure = \"fixed\"\npressure_value = 0.0\n[boundaries.wall]\nvelocity = \"fixed\"\n[solver]\n\
         algorithm = \"simplec\"\nmax_iterations = 2000\ntolerance_u = 1e-8\ntolerance_p = 1e-8\n[reports.dp]\n\
         type = \"area_average\"\npatch = \"inlet\"\nfield = \"p\"\n"
    )
}

const UNIFORM: &str = "velocity = \"fixed\"\nvelocity_value = [0.0, 0.0, 1.0]";

fn oval(value: f64) -> String {
    let table = "[mesh.reshape]\nsurfaces = [\"wall\"]\nslide = [\"inlet\", \"outlet\"]\n";
    format!("{table}{}", stretch("oval", value, [1.0, -0.8, 0.0]))
}

fn study(tag: &str, rest: &str, values: &str) -> Vec<f64> {
    let sweep = format!("[study]\noutputs = [\"dp\"]\nwrite_results = false\n[study.parameters.x]\npath = {values}\n");
    let out_dir = std::env::temp_dir().join(format!("rcfd_f1573_{}_{tag}_study", std::process::id()));
    let _ = std::fs::remove_dir_all(&out_dir);
    let opts = StudyOptions {
        out_dir: out_dir.clone(),
        parallel: Some(1),
        resume: false,
        max_new_points: None,
        no_fields: true,
    };
    let done = run_study(&parse(&format!("{rest}{sweep}")), &opts, &mut |_| {}).unwrap_or_else(|d| panic!("{d:?}"));
    let value = |r: &rcfd_api::study::Row| {
        assert_eq!(r.status, "ok", "{r:?}");
        assert_eq!(r.state, "converged", "{r:?}");
        r.reports[0].1.as_f64().unwrap()
    };
    let out = done.rows.iter().map(value).collect();
    std::fs::remove_dir_all(out_dir).unwrap();
    out
}

/// D1: a study over the number that makes a round duct oval, against the oval meshed directly.
#[test]
fn d1_a_study_over_the_shape() {
    let (d, round) = file("round", &duct(1.0, 1.0, [0.5; 2]));
    let base = text(&round, &format!("{}{}", oval(0.0), flow(UNIFORM)));
    let reshaped = study(
        "reshaped",
        &base,
        "\"mesh.reshape.numbers.oval.value\"\nvalues = [0.0, 0.25]",
    );
    // an inner block of other proportions than those a stretch gives
    let meshed = duct(1.25, 0.8, [0.56, 0.45]);
    let (e, own) = file("oval", &meshed);
    let direct = study("direct", &text(&own, &flow(UNIFORM)), "\"physics.rho\"\nvalues = [1.0]");
    let off = reshaped[1] / direct[0] - 1.0;
    println!(
        "D1: round {}, reshaped {}, meshed {}, off by {off:.5}",
        reshaped[0], reshaped[1], direct[0]
    );
    assert!(off.abs() <= 0.01, "D1");
    assert!(
        reshaped[1] > 1.03 * reshaped[0],
        "D1: the oval must cost more, or the number does nothing"
    );
    std::fs::remove_dir_all(d).unwrap();
    std::fs::remove_dir_all(e).unwrap();
}

/// D2: developed flow in the reshaped duct against the closed form.
#[test]
fn d2_the_loss_of_an_ellipse() {
    let (d, round) = file("developed", &duct(1.0, 1.0, [0.5; 2]));
    let loss = |value: f64| {
        let (a, b) = (1.0 + value, 1.0 - 0.8 * value);
        let inlet = format!(
            "velocity = \"fixed\"\nvelocity_expression_z = \"2 [m/s] * (1 - (x / {a:?} [m])^2 - (y / {b:?} [m])^2)\""
        );
        let mut table = oval(value);
        if value == 0.0 {
            table.clear();
        }
        study(
            "developed",
            &text(&round, &format!("{table}{}", flow(&inlet))),
            "\"physics.rho\"\nvalues = [1.0]",
        )[0]
    };
    let (circle, ellipse) = (loss(0.0), loss(0.25));
    let want = (1.25 * 1.25 + 0.8 * 0.8) / (2.0 * 1.25 * 0.8);
    let off = ellipse / circle / want - 1.0;
    // Hagen and Poiseuille: 8 nu U L / R^2 = 12
    println!("D2: circle {circle} (exact 12), ellipse {ellipse}, ratio off by {off:.5}");
    assert!(off.abs() <= 0.02, "D2");
    std::fs::remove_dir_all(d).unwrap();
}

/// Z1: with all numbers 0 the mesh and the run have the bits of the case without the table.
#[test]
fn z1_numbers_of_zero_change_nothing() {
    let (d, round) = file("zero", &duct(1.0, 1.0, [0.5; 2]));
    let plain = text(&round, &flow(UNIFORM));
    let zero = text(&round, &format!("{}{}", oval(0.0), flow(UNIFORM)));
    let bits = |m: &Mesh| m.points().iter().flatten().map(|x| x.to_bits()).collect::<Vec<_>>();
    assert_eq!(bits(&built(&plain)), bits(&built(&zero)));
    let run = |text: &str| {
        let mut sim = Simulation::new(&parse(text)).unwrap_or_else(|d| panic!("{d:?}"));
        for _ in 0..5 {
            sim.step();
        }
        let p: Vec<u64> = sim.pressure().values.iter().map(|x| x.to_bits()).collect();
        let u: Vec<u64> = sim.velocity().values.iter().flatten().map(|x| x.to_bits()).collect();
        (p, u)
    };
    assert_eq!(run(&plain), run(&zero));
    std::fs::remove_dir_all(d).unwrap();
}

/// X1: every refusal at its key.
#[test]
fn x1_the_refusals_name_their_keys() {
    let (d, f) = file("refusals", &duct(1.0, 1.0, [0.5; 2]));
    let number = stretch("oval", 0.1, [1.0, -0.8, 0.0]);
    let case = |table: &str| text(&f, &format!("[mesh.reshape]\n{table}\n"));
    let good = "surfaces = [\"wall\"]\nslide = [\"inlet\", \"outlet\"]\n";
    assert_eq!(diags(&case(&format!("{good}{number}"))), vec![]);
    let points = |radius: &str, at: &str| {
        format!("{good}method = \"points\"\n{radius}\n[mesh.reshape.numbers.n]\nvalue = 0.1\nat = [{at}]\nmove = [[1, 0, 0]]")
    };
    let rows = [
        (format!("slide = [\"inlet\"]\n{number}"), "surfaces", "required"),
        (good.to_string(), "numbers", "required"),
        (
            format!("surfaces = [\"wal\"]\n{number}"),
            "surfaces",
            "no patch or face zone named 'wal'",
        ),
        (
            format!("surfaces = [\"wall\"]\nslide = [\"wall\"]\n{number}"),
            "slide",
            "named twice",
        ),
        (
            format!("surfaces = [\"inlet\"]\nslide = [\"wall\"]\n{number}"),
            "slide",
            "is not flat",
        ),
        (
            format!("surfaces = [\"wall\"]\n{number}"),
            "slide",
            "the patch 'inlet', which stays",
        ),
        (
            format!("{good}counts = [2, 2]\n{number}"),
            "counts",
            "three whole numbers",
        ),
        (
            format!("{good}counts = [1, 2, 2]\n{number}"),
            "numbers.oval.at",
            "is no control point",
        ),
        (format!("{good}radius = 1.0\n{number}"), "radius", "belongs to method"),
        (
            format!("{good}box_min = [0, 0]\n{number}"),
            "box_min",
            "three finite numbers",
        ),
        (
            format!("{good}box_min = [0, -1, 0]\nbox_max = [1, 1, 3]\n{number}"),
            "box_min",
            "outside the box",
        ),
        (
            format!("{good}box_min = [2, 0, 0]\nbox_max = [1, 1, 3]\n{number}"),
            "box_max",
            "must not lie below",
        ),
        (points("", "[1, 0, 0]"), "radius", "required"),
        (
            points("radius = 1.0\ncounts = [2, 2, 2]", "[1, 0, 0]"),
            "counts",
            "belongs to method",
        ),
        (points("radius = 1.0", "[1, 0]"), "numbers.n.at", "entry 1 needs three"),
        (
            points("radius = 1.0", "[1, 0, 0], [0, 1, 0]"),
            "numbers.n.move",
            "one for each",
        ),
        (
            format!("{good}{number}[dynamic_mesh]\nenabled = true"),
            "",
            "is not available with dynamic_mesh.enabled",
        ),
    ];
    for (table, key, what) in rows {
        let e = diags(&case(&table));
        let path = if key.is_empty() {
            "mesh.reshape".to_string()
        } else {
            format!("mesh.reshape.{key}")
        };
        let there = e.iter().any(|d| d.path == path && d.message.contains(what));
        println!("X1: {path}: {what}: {}", if there { "met" } else { "MISSED" });
        assert!(there, "X1: {path}: {what}: {e:?}");
    }
    assert_eq!(
        diags(&case(&points("radius = 0.5", "[1, 0, 1.5]"))),
        vec![],
        "a bump by the points method"
    );
    std::fs::remove_dir_all(d).unwrap();
}

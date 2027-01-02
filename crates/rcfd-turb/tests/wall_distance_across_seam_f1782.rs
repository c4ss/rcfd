//! F-1782, ADR 1838: the distance to the nearest wall across periodic sides, against a search over all images written here on its own.
//! W1 and W2: a shift, a turn, two pairs at once, a wall that is nearest two and more periods away; the sides at two places. W3: every model
//! that uses the distance takes it with the option `wall_distance = across`, and without it has the distance inside the mesh.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::FvGeometry;
use rcfd_mesh::mesh::{BoundarySpec, Mesh};
use rcfd_mesh::PatchKind;
use rcfd_turb::kepsilon::{KEpsilonVariant, WallTreatment};
use rcfd_turb::les::WallInfo;
use rcfd_turb::model::{create_model, ModelContext};
use rcfd_turb::sa::{SLimiter, SaWallMode};
use rcfd_turb::zeroeq::MixingProfile;
use rcfd_turb::{wall_distance, wall_distance_across, KOmegaSst};
use std::f64::consts::{PI, TAU};
use std::sync::Arc;

const N: [usize; 3] = [8, 6, 5];

type Solid = fn(usize, usize, usize) -> bool;

/// Bricks periodic in i, and in j with `both`; those for which `solid` holds are left out and their faces are the wall. The sides lie
/// `first` cells further on. Also the place `(i, j, k)` of every cell in the pattern.
fn bricks(
    first: [usize; 2],
    both: bool,
    angle: Option<f64>,
    solid: Solid,
    at: impl Fn(Vec3) -> Vec3,
) -> (FvGeometry, Vec<[usize; 3]>) {
    let id = |i: usize, j: usize, k: usize| i + (N[0] + 1) * (j + (N[1] + 1) * k);
    let mut points = Vec::new();
    for k in 0..=N[2] {
        for j in 0..=N[1] {
            for i in 0..=N[0] {
                let part = |i: usize, n: usize| i as f64 / n as f64;
                points.push(at([part(i + first[0], N[0]), part(j + first[1], N[1]), part(k, N[2])]));
            }
        }
    }
    let place = |i: usize, j: usize, k: usize| [(i + first[0]) % N[0], (j + first[1]) % N[1], k];
    let full = |p: [usize; 3]| solid(p[0], p[1], p[2]);
    let (mut cells, mut places) = (Vec::new(), Vec::new());
    let mut sides: [Vec<Vec<usize>>; 5] = Default::default();
    for k in 0..N[2] {
        for j in 0..N[1] {
            for i in 0..N[0] {
                if full(place(i, j, k)) {
                    continue;
                }
                let p = |a: usize, b: usize, c: usize| id(i + a, j + b, k + c);
                let faces = vec![
                    vec![p(0, 0, 0), p(0, 0, 1), p(0, 1, 1), p(0, 1, 0)],
                    vec![p(1, 0, 0), p(1, 1, 0), p(1, 1, 1), p(1, 0, 1)],
                    vec![p(0, 0, 0), p(1, 0, 0), p(1, 0, 1), p(0, 0, 1)],
                    vec![p(0, 1, 0), p(0, 1, 1), p(1, 1, 1), p(1, 1, 0)],
                    vec![p(0, 0, 0), p(0, 1, 0), p(1, 1, 0), p(1, 0, 0)],
                    vec![p(0, 0, 1), p(1, 0, 1), p(1, 1, 1), p(0, 1, 1)],
                ];
                // the brick behind each face, across the sides too
                let behind = [
                    Some(place(i + N[0] - 1, j, k)),
                    Some(place(i + 1, j, k)),
                    (both || j > 0).then(|| place(i, j + N[1] - 1, k)),
                    (both || j + 1 < N[1]).then(|| place(i, j + 1, k)),
                    (k > 0).then(|| place(i, j, k.saturating_sub(1))),
                    (k + 1 < N[2]).then(|| place(i, j, k + 1)),
                ];
                let on_side = [
                    i == 0,
                    i + 1 == N[0],
                    both && j == 0,
                    both && j + 1 == N[1],
                    false,
                    false,
                ];
                for s in 0..6 {
                    if behind[s].is_some_and(full) {
                        sides[4].push(faces[s].clone());
                    } else if on_side[s] {
                        sides[s].push(faces[s].clone());
                    }
                }
                cells.push(faces);
                places.push([place(i, j, k)[0], place(i, j, k)[1], k]);
            }
        }
    }
    let names = ["xmin", "xmax", "ymin", "ymax", "body"];
    let specs: Vec<BoundarySpec> = (names.iter().zip(sides))
        .filter(|(_, faces)| !faces.is_empty())
        .map(|(name, faces)| BoundarySpec {
            name: name.to_string(),
            kind: PatchKind::Wall,
            faces,
        })
        .collect();
    let mut mesh = Mesh::from_cell_faces(points, &cells, &specs).unwrap();
    match angle {
        Some(a) => mesh
            .set_periodic_rotation("xmin", "xmax", [0.0; 3], [0.0, 0.0, 1.0], a)
            .unwrap(),
        None => {
            mesh.set_periodic("xmin", "xmax").unwrap();
            mesh.set_periodic("xmax", "xmin").unwrap();
        }
    }
    if both {
        mesh.set_periodic("ymin", "ymax").unwrap();
        mesh.set_periodic("ymax", "ymin").unwrap();
    }
    (FvGeometry::new(Arc::new(mesh)).unwrap(), places)
}

/// The distance of `p` from a triangle: to its plane if the foot lies inside, else to the nearest edge.
fn to_triangle(p: Vec3, t: &[Vec3; 3]) -> f64 {
    let n = vec3::cross(vec3::sub(t[1], t[0]), vec3::sub(t[2], t[0]));
    let mut inside = true;
    let mut best = f64::INFINITY;
    for i in 0..3 {
        let (a, b) = (t[i], t[(i + 1) % 3]);
        let (e, r) = (vec3::sub(b, a), vec3::sub(p, a));
        inside &= vec3::dot(vec3::cross(e, r), n) >= 0.0;
        let s = (vec3::dot(e, r) / vec3::dot(e, e)).clamp(0.0, 1.0);
        best = best.min(vec3::norm([0, 1, 2].map(|k| r[k] - s * e[k])));
    }
    if inside {
        best = best.min((vec3::dot(vec3::sub(p, t[0]), n) / vec3::norm(n)).abs());
    }
    best
}

/// By hand: every wall triangle in every image of `images`.
fn by_hand(g: &FvGeometry, images: &[Box<dyn Fn(Vec3) -> Vec3>]) -> Vec<f64> {
    let m = &g.mesh;
    let mut tris = Vec::new();
    for f in m.patch("body").unwrap().faces() {
        let ids = m.face_points(f);
        for i in 0..ids.len() {
            let t = [
                m.points()[ids[i]],
                m.points()[ids[(i + 1) % ids.len()]],
                m.face_centres()[f],
            ];
            tris.extend(images.iter().map(|im| t.map(im)));
        }
    }
    (m.cell_centres().iter())
        .map(|&p| tris.iter().map(|t| to_triangle(p, t)).fold(f64::INFINITY, f64::min))
        .collect()
}

fn shifts(x: Vec3, y: Option<Vec3>) -> Vec<Box<dyn Fn(Vec3) -> Vec3>> {
    let mut out: Vec<Box<dyn Fn(Vec3) -> Vec3>> = Vec::new();
    for a in -5..=5 {
        for b in if y.is_some() { -5..=5 } else { 0..=0 } {
            let y = y.unwrap_or([0.0; 3]);
            out.push(Box::new(move |p| {
                [0, 1, 2].map(|k| p[k] + f64::from(a) * x[k] + f64::from(b) * y[k])
            }));
        }
    }
    out
}

/// The distance across the sides against the one by hand, and how far the distance inside the mesh alone is off.
fn compare(name: &str, g: &FvGeometry, hand: &[f64]) -> (Vec<f64>, f64) {
    let d = wall_distance_across(g, &["body"]).unwrap();
    let inside = wall_distance(&g.mesh, &["body"]).unwrap();
    let far = |a: &[f64]| a.iter().zip(hand).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
    println!("W1 {name}: {:.2e}; without the sides {:.2e}", far(&d), far(&inside));
    assert!(far(&d) <= 1e-12, "{name}: {:.2e}", far(&d));
    (d, far(&inside))
}

/// The sides must matter at the place beside the body, or the row shows nothing. Halfway between two bodies and through the middle of
/// one they do not with straight cells.
fn sides_matter(name: &str, off: f64) {
    assert!(off > 1e-3, "{name}: the sides do not matter here");
}

/// W2: the same bricks in two meshes whose sides lie at different places.
fn same_cells(name: &str, a: (&[f64], &[[usize; 3]]), b: (&[f64], &[[usize; 3]])) {
    let mut far = 0.0f64;
    for (d, at) in a.0.iter().zip(a.1) {
        let j = b.1.iter().position(|x| x == at).unwrap();
        far = far.max((d - b.0[j]).abs());
    }
    println!("W2 {name}: {far:.2e} over {} cells", a.0.len());
    assert!(far <= 1e-12, "{name}: {far:.2e}");
}

fn block(i: usize, j: usize, k: usize) -> bool {
    (5..7).contains(&i) && (3..5).contains(&j) && k == 2
}

fn wavy(x: Vec3) -> Vec3 {
    let (s, c) = ((TAU * x[0]).sin(), (TAU * x[1]).cos());
    [
        x[0] + 0.04 * c + 0.2 * x[2],
        x[1] + 0.05 * s,
        x[2] + 0.03 * s * c * x[2] * (1.0 - x[2]),
    ]
}

#[test]
fn a_shift_straight_and_slanted_cells() {
    for (name, at) in [("straight", (|x| x) as fn(Vec3) -> Vec3), ("slanted", wavy)] {
        let hand = shifts([1.0, 0.0, 0.0], None);
        let run = |first: usize| {
            let (g, places) = bricks([first, 0], false, None, block, at);
            let (d, off) = compare(name, &g, &by_hand(&g, &hand));
            (d, places, off)
        };
        // beside the body, and through it
        let (a, b) = (run(4), run(6));
        sides_matter(name, a.2);
        same_cells(name, (&a.0, &a.1), (&b.0, &b.1));
    }
}

#[test]
fn two_pairs_at_once() {
    let hand = shifts([1.0, 0.0, 0.0], Some([0.0, 1.0, 0.0]));
    let run = |first: [usize; 2]| {
        let (g, places) = bricks(first, true, None, block, wavy);
        let (d, off) = compare("two pairs", &g, &by_hand(&g, &hand));
        (d, places, off)
    };
    let (a, b) = (run([0, 0]), run([6, 4]));
    sides_matter("two pairs", a.2);
    same_cells("two pairs", (&a.0, &a.1), (&b.0, &b.1));
}

#[test]
fn a_wall_several_periods_away() {
    // the period is a fifth of the height and the cells lean over by three periods
    let lean = |x: Vec3| [0.2 * x[0] + 0.6 * x[2], 0.5 * x[1], x[2]];
    fn top(i: usize, j: usize, k: usize) -> bool {
        k == 4 && i == 3 && j == 2
    }
    let hand = shifts([0.2, 0.0, 0.0], None);
    let run = |first: usize| {
        let (g, places) = bricks([first, 0], false, None, top, lean);
        let (d, off) = compare("leaning", &g, &by_hand(&g, &hand));
        sides_matter("leaning", off);
        let near = by_hand(&g, &shifts([0.2, 0.0, 0.0], None)[4..7]);
        let far = d.iter().zip(&near).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
        println!("one period to each side only: {far:.2e}");
        assert!(far > 1e-3, "one period would do here");
        (d, places)
    };
    let (a, b) = (run(0), run(4));
    same_cells("leaning", (&a.0, &a.1), (&b.0, &b.1));
}

#[test]
fn a_turn_straight_and_slanted_cells() {
    for (parts, lean) in [(4, 0.0), (4, 0.7), (7, 0.3)] {
        let angle = TAU / f64::from(parts);
        let at = move |x: Vec3| {
            let (r, t) = (0.4 + 0.6 * x[1], angle * x[0] + lean * x[2]);
            [r * t.cos(), r * t.sin(), 0.5 * x[2]]
        };
        let hand: Vec<Box<dyn Fn(Vec3) -> Vec3>> = (0..parts)
            .map(|m| {
                let (s, c) = (f64::from(m) * angle).sin_cos();
                Box::new(move |p: Vec3| [c * p[0] - s * p[1], s * p[0] + c * p[1], p[2]]) as Box<dyn Fn(Vec3) -> Vec3>
            })
            .collect();
        let name = format!("turn by {:.0} degrees, lean {lean}", angle * 180.0 / PI);
        let run = |first: usize| {
            let (g, places) = bricks([first, 0], false, Some(angle), block, at);
            let (d, off) = compare(&name, &g, &by_hand(&g, &hand));
            (d, places, off)
        };
        let (a, b) = (run(4), run(6));
        sides_matter(&name, a.2);
        same_cells(&name, (&a.0, &a.1), (&b.0, &b.1));
    }
}

#[test]
fn w5_without_periodic_sides_the_same_bits() {
    let mesh = rcfd_mesh::gen::box_mesh([5, 4, 3], [1.0, 0.7, 0.4], [rcfd_mesh::gen::Grading::Uniform; 3]).unwrap();
    let g = FvGeometry::new(Arc::new(mesh)).unwrap();
    let bits = |v: Vec<f64>| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
    let walls = ["xmin", "zmax"];
    assert_eq!(
        bits(wall_distance(&g.mesh, &walls).unwrap()),
        bits(wall_distance_across(&g, &walls).unwrap())
    );
}

fn context(geom: &Arc<FvGeometry>) -> ModelContext {
    ModelContext {
        geom: geom.clone(),
        nu: 0.01,
        walls: vec!["body".into()],
        k0: 0.01,
        eps0: 1.0,
        omega0: 5.0,
        nutilde0: 0.1,
        variant: KEpsilonVariant::Standard,
        wall_treatment: WallTreatment::Smooth,
        sa_wall_mode: SaWallMode::Auto,
        sa_limiter: SLimiter::Allmaras,
        sa_negative: true,
        kappa: 0.41,
        e_wall: 9.8,
        convection: ConvScheme::Upwind,
        relax_turb: 0.7,
        relax_nut: 0.5,
        wall_damping: true,
        length_scale: 0.5,
        mixing_profile: MixingProfile::Linear,
        time_accurate: false,
    }
}

#[test]
fn w3_every_model_takes_the_option() {
    let (g, _) = bricks([6, 0], false, None, block, wavy);
    let g = Arc::new(g);
    let bits = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
    let inside = bits(&wall_distance(&g.mesh, &["body"]).unwrap());
    let across = bits(&wall_distance_across(&g, &["body"]).unwrap());
    assert_ne!(inside, across);
    for key in [
        "k_epsilon",
        "k_omega_sst",
        "spalart_allmaras",
        "smagorinsky",
        "wale",
        "mixing_length",
    ] {
        let mut m = create_model(key, &context(&g)).unwrap();
        assert_eq!(bits(m.wall_distance()), inside, "{key}: the default");
        m.set_option("wall_distance", "across").unwrap();
        assert_eq!(bits(m.wall_distance()), across, "{key}");
        assert!(m.set_option("wall_distance", "sideways").is_err(), "{key}");
    }
}

#[test]
fn w3_the_nearest_face_of_the_algebraic_models() {
    let (g, _) = bricks([6, 0], false, None, block, wavy);
    let g = Arc::new(g);
    let mut w = WallInfo::new(&g, &["body"], 0.01).unwrap();
    let before = w.nearest.clone();
    w.set_option("the test", "wall_distance", "across").unwrap();
    let (x, f) = (g.mesh.cell_centres(), g.mesh.face_centres());
    let images = shifts([1.0, 0.0, 0.0], None);
    for (c, &near) in w.nearest.iter().enumerate() {
        let to = |i: usize| {
            (images.iter())
                .map(|im| vec3::norm(vec3::sub(x[c], im(f[w.faces[i]]))))
                .fold(f64::INFINITY, f64::min)
        };
        let least = (0..w.faces.len()).map(to).fold(f64::INFINITY, f64::min);
        assert!(to(near) <= least + 1e-12, "cell {c}");
    }
    assert_ne!(before, w.nearest);
}

/// W8: between a body and its image across the side a cell in the middle has two equally near walls, and `corner_wall = faster` takes
/// the one of greater shear wherever the sides lie, in whichever order the two options are set.
#[test]
fn w8_a_wall_across_the_side_counts_among_the_equally_near_ones() {
    let long: Solid = |i, j, k| (4..7).contains(&i) && (3..5).contains(&j) && k == 2;
    // y+ of every place in the pattern, sides `first` cells further on
    let run = |first: usize, options: &[&str]| {
        let (g, places) = bricks([first, 0], false, None, long, |x| x);
        let g = Arc::new(g);
        let mut w = WallInfo::new(&g, &["body"], 0.01).unwrap();
        for o in options {
            match *o {
                "faster" => w.set_faster_corner_wall(true),
                _ => w.set_option("the test", "wall_distance", "across").unwrap(),
            }
        }
        // the shear of a wall face by the way it looks
        w.u_tau = (w.faces.iter().map(|&f| g.normal(f)[0]))
            .map(|n| 1.0 + 0.5 * n.round())
            .collect();
        let mut y: Vec<_> = places.into_iter().zip(w.y_plus_cells()).collect();
        y.sort_by_key(|(at, _)| *at);
        y
    };
    let far = |a: &[([usize; 3], f64)], b: &[([usize; 3], f64)]| {
        let off = a.iter().zip(b).map(|(a, b)| (a.1 - b.1).abs());
        off.fold(0.0, f64::max)
    };
    // the middle cell (1, 3, 2) is 2.5 cells from both; the greater shear is 1.5
    let middle = |y: &[([usize; 3], f64)]| y.iter().find(|(at, _)| *at == [1, 3, 2]).unwrap().1;
    let want = 2.5 / 8.0 * 1.5 / 0.01;
    for order in [["faster", "across"], ["across", "faster"]] {
        let places = [0, 1, 2, 5].map(|first| run(first, &order));
        for y in &places {
            println!("W8 {order:?}: middle {}, off by {:.1e}", middle(y), far(y, &places[0]));
            assert!((middle(y) - want).abs() <= 1e-9 * want);
            assert!(far(y, &places[0]) <= 1e-9 * want);
        }
    }
    assert!(
        far(&run(0, &["faster"]), &run(2, &["faster"])) > 1e-3 * want,
        "the side does not matter here"
    );
}

/// W7.
#[test]
fn the_sliding_steps_keep_their_range_without_the_key() {
    let lean = |x: Vec3| [0.2 * x[0] + 0.6 * x[2], 0.5 * x[1], x[2]];
    let top: Solid = |i, j, k| k == 4 && i == 3 && j == 2;
    let (g, _) = bricks([0, 0], false, None, top, lean);
    let g = Arc::new(g);
    let bits = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
    let mut model = KOmegaSst::new(g.clone(), 0.01, &["body"], 0.01, 5.0).unwrap();
    let before = model.moved_wall_distance(&g).unwrap();
    assert_eq!(
        bits(&before),
        bits(&rcfd_turb::wall_distance_periodic(&g, &["body"]).unwrap())
    );
    let far = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
    let hand = far(&before, &by_hand(&g, &shifts([0.2, 0.0, 0.0], None)[4..7]));
    assert!(hand <= 1e-12, "one period to each side: {hand:.2e}");
    model.set_walls_across().unwrap();
    let after = model.moved_wall_distance(&g).unwrap();
    assert_eq!(bits(&after), bits(&wall_distance_across(&g, &["body"]).unwrap()));
    assert!(far(&before, &after) > 1e-3, "the range does not matter here");
}

//! F-1442 (ADR 1578): the nearest-wall search with a tree gives the bits of the loop over all triangles that it replaced.
//! Checks E1 (random sets), E2 (degenerate sets), N2 (its control, a plain nearest-first search; a known miss), E3 (SST on a
//! sliding annulus and a sliding sector) and N1 (how many triangles are looked at). The loop as it was before, with its
//! distance function, stands here as the reference.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::FvGeometry;
use rcfd_turb::wall::search::{Scratch, WallSearch};
use rcfd_turb::wall_distance_periodic;

type Triangle = [Vec3; 3];

// ---------------------------------------------------------------- the reference, as on main at bd3a90985

fn point_triangle_distance(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> f64 {
    let ab = vec3::sub(b, a);
    let ac = vec3::sub(c, a);
    let ap = vec3::sub(p, a);
    let d1 = vec3::dot(ab, ap);
    let d2 = vec3::dot(ac, ap);
    let closest = if d1 <= 0.0 && d2 <= 0.0 {
        a
    } else {
        let bp = vec3::sub(p, b);
        let d3 = vec3::dot(ab, bp);
        let d4 = vec3::dot(ac, bp);
        if d3 >= 0.0 && d4 <= d3 {
            b
        } else {
            let vc = d1 * d4 - d3 * d2;
            if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
                vec3::add(a, vec3::scale(ab, d1 / (d1 - d3)))
            } else {
                let cp = vec3::sub(p, c);
                let d5 = vec3::dot(ab, cp);
                let d6 = vec3::dot(ac, cp);
                if d6 >= 0.0 && d5 <= d6 {
                    c
                } else {
                    let vb = d5 * d2 - d1 * d6;
                    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
                        vec3::add(a, vec3::scale(ac, d2 / (d2 - d6)))
                    } else {
                        let va = d3 * d6 - d5 * d4;
                        if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
                            let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
                            vec3::add(b, vec3::scale(vec3::sub(c, b), w))
                        } else {
                            let denom = 1.0 / (va + vb + vc);
                            let v = vb * denom;
                            let w = vc * denom;
                            vec3::add(a, vec3::add(vec3::scale(ab, v), vec3::scale(ac, w)))
                        }
                    }
                }
            }
        }
    };
    vec3::norm(vec3::sub(p, closest))
}

fn bounds(t: &Triangle) -> (Vec3, Vec3) {
    let (mut lo, mut hi) = (t[0], t[0]);
    for p in t {
        for k in 0..3 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
    }
    (lo, hi)
}

fn box_d2(p: Vec3, (lo, hi): &(Vec3, Vec3)) -> f64 {
    let mut d2 = 0.0;
    for k in 0..3 {
        let e = (lo[k] - p[k]).max(p[k] - hi[k]).max(0.0);
        d2 += e * e;
    }
    d2
}

fn full_loop(p: Vec3, tris: &[Triangle], boxes: &[(Vec3, Vec3)]) -> f64 {
    let mut best = f64::INFINITY;
    for (t, b) in tris.iter().zip(boxes) {
        if box_d2(p, b) >= best * best {
            continue;
        }
        best = best.min(point_triangle_distance(p, t[0], t[1], t[2]));
    }
    best
}

/// The control N2: the nearest box first, as a plain tree search goes.
fn nearest_first(p: Vec3, tris: &[Triangle], boxes: &[(Vec3, Vec3)]) -> f64 {
    let mut order: Vec<(f64, usize)> = boxes.iter().enumerate().map(|(i, b)| (box_d2(p, b), i)).collect();
    order.sort_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1)));
    let mut best = f64::INFINITY;
    for (d2, i) in order {
        if d2 >= best * best {
            break;
        }
        let t = tris[i];
        best = best.min(point_triangle_distance(p, t[0], t[1], t[2]));
    }
    best
}

// ---------------------------------------------------------------- sets of triangles and points

struct Random(u64);

impl Random {
    /// In [0, 1).
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() * n as f64) as usize
    }
    fn point(&mut self, size: f64) -> Vec3 {
        [0; 3].map(|_| size * (2.0 * self.next() - 1.0))
    }
}

/// Triangles of edges up to `edge` anywhere in the box of half width 1.
fn soup(r: &mut Random, n: usize, edge: f64) -> Vec<Triangle> {
    (0..n)
        .map(|_| {
            let a = r.point(1.0);
            [a, vec3::add(a, r.point(edge)), vec3::add(a, r.point(edge))]
        })
        .collect()
}

/// The fans of four of the quadrilaterals of an `n` by `m` sheet, as the walls of a mesh give them; `bend` curves it.
fn sheet(n: usize, m: usize, bend: f64) -> Vec<Triangle> {
    let at = |i: f64, j: f64| {
        let (x, y) = (i / n as f64, j / m as f64);
        [x, y, bend * (x * x + 0.5 * y)]
    };
    let mut out = Vec::new();
    for i in 0..n {
        for j in 0..m {
            let (i, j) = (i as f64, j as f64);
            let q = [at(i, j), at(i + 1.0, j), at(i + 1.0, j + 1.0), at(i, j + 1.0)];
            let c = [0, 1, 2].map(|k| 0.25 * (q[0][k] + q[1][k] + q[2][k] + q[3][k]));
            out.extend((0..4).map(|k| [q[k], q[(k + 1) % 4], c]));
        }
    }
    out
}

fn moved(tris: &mut [Triangle], scale: f64, by: Vec3) {
    for v in tris.iter_mut().flatten() {
        *v = vec3::add(vec3::scale(*v, scale), by);
    }
}

/// `n` points: anywhere, on vertices, edges and faces of the set, and one unit in the last place beside them.
fn points(r: &mut Random, tris: &[Triangle], n: usize) -> Vec<Vec3> {
    let (lo, hi) = tris
        .iter()
        .map(bounds)
        .fold(([f64::MAX; 3], [f64::MIN; 3]), |(a, b), (lo, hi)| {
            ([0, 1, 2].map(|k| a[k].min(lo[k])), [0, 1, 2].map(|k| b[k].max(hi[k])))
        });
    (0..n)
        .map(|i| {
            let any = [0, 1, 2].map(|k| {
                let w = (hi[k] - lo[k]).max(1e-3 * hi[k].abs()).max(1e-9);
                lo[k] - 0.5 * w + 2.0 * w * r.next()
            });
            if i % 2 == 0 || tris.is_empty() {
                return if any.iter().all(|x| x.is_finite()) {
                    any
                } else {
                    r.point(1.0)
                };
            }
            let t = tris[r.below(tris.len())];
            let (v, w) = match r.below(4) {
                0 => (0.0, 0.0),
                1 => (0.5, 0.0),
                2 => (r.next(), 0.0),
                _ => (0.25, 0.25),
            };
            let mut q = [0, 1, 2].map(|k| t[0][k] + v * (t[1][k] - t[0][k]) + w * (t[2][k] - t[0][k]));
            if r.below(2) == 0 && q.iter().all(|x| x.is_finite()) {
                let k = r.below(3);
                q[k] *= if r.below(2) == 0 {
                    1.0 + f64::EPSILON
                } else {
                    1.0 - 0.5 * f64::EPSILON
                };
            }
            q
        })
        .collect()
}

/// Points whose distance differs in its bits, of the search and of the control, and the points compared.
#[derive(Default)]
struct Count {
    points: usize,
    search: usize,
    control: usize,
}

fn compare(r: &mut Random, tris: &[Triangle], n: usize, count: &mut Count) {
    let boxes: Vec<_> = tris.iter().map(bounds).collect();
    let (search, mut scratch) = (WallSearch::new(tris), Scratch::default());
    for p in points(r, tris, n) {
        let want = full_loop(p, tris, &boxes);
        count.points += 1;
        count.search += usize::from(search.distance(p, &mut scratch).to_bits() != want.to_bits());
        count.control += usize::from(nearest_first(p, tris, &boxes).to_bits() != want.to_bits());
    }
}

#[test]
fn e1_random_sets() {
    let mut r = Random(0x9e37_79b9_7f4a_7c15);
    let mut count = Count::default();
    for i in 0..200 {
        let n = 64 + r.below(1937);
        let mut tris = match i % 4 {
            0 => soup(&mut r, n, 0.05),
            1 => soup(&mut r, n, 1.0),
            2 => sheet(1 + n / 40, 10, 0.0),
            _ => sheet(1 + n / 40, 10, 0.3),
        };
        if tris.len() < 64 {
            tris = sheet(4, 10, 0.3);
        }
        if i % 8 >= 4 {
            moved(&mut tris, 1.0, [1e3, -2e3, 0.5e3]);
        }
        compare(&mut r, &tris, 200, &mut count);
    }
    println!("E1: {} of {} points differ (limit 0)", count.search, count.points);
    assert!(count.points == 40_000 && count.search == 0);
}

/// The sets of E2, by name.
fn degenerate(r: &mut Random) -> Vec<(&'static str, Vec<Triangle>)> {
    let base = || sheet(8, 8, 0.0);
    let mut out = vec![("flat sheet, many equal distances", base())];
    let mut twice = base();
    twice.extend(base());
    twice.extend(base().iter().map(|t| [t[2], t[0], t[1]]));
    out.push(("coincident triangles, turned and not", twice));
    for height in [1e-3, 1e-6, 1e-8, 1e-10, 1e-12, 1e-14, 0.0] {
        let mut t = soup(r, 150, 0.3);
        for (i, t) in t.iter_mut().enumerate() {
            if i % 3 == 0 {
                let along = 1.5 * r.next() - 0.25;
                let foot = [0, 1, 2].map(|k| t[0][k] + along * (t[1][k] - t[0][k]));
                t[2] = vec3::add(foot, r.point(height));
            }
        }
        out.push(("slivers and lines in a soup", t));
    }
    let mut thin = sheet(50, 4, 0.1);
    moved(&mut thin, 1.0, [0.0; 3]);
    thin.iter_mut().flatten().for_each(|v| v[1] *= 1e-5);
    out.push(("a sheet of thin faces", thin));
    let mut dots = soup(r, 100, 0.2);
    dots.iter_mut().step_by(4).for_each(|t| *t = [t[0]; 3]);
    out.push(("points among triangles", dots));
    out.push(("points alone", soup(r, 90, 0.0)));
    let mut far = base();
    moved(&mut far, 1e-6, [1.0, 1.0, 1.0]);
    out.push(("a small sheet far from the origin", far));
    for bad in [f64::NAN, f64::INFINITY] {
        let mut t = base();
        t[70][1][2] = bad;
        out.push(("one coordinate that is no finite number", t));
    }
    for n in [0, 1, 2, 7, 63, 64, 65] {
        out.push(("few triangles", soup(r, n, 0.5)));
    }
    out
}

/// Points of E2 whose distance differs from the full loop: by the search, and by the nearest-first control N2.
fn degenerate_sets_differ() -> (usize, usize) {
    let mut r = Random(0x2545_f491_4f6c_dd1d);
    let (mut bad, mut control) = (0, 0);
    for round in 0..10 {
        for (name, tris) in degenerate(&mut r) {
            let mut count = Count::default();
            compare(&mut r, &tris, 400, &mut count);
            if round == 0 || count.search > 0 {
                println!(
                    "E2 {name}, {} triangles: {} of {} points differ; nearest first {}",
                    tris.len(),
                    count.search,
                    count.points,
                    count.control
                );
            }
            bad += count.search;
            control += count.control;
        }
    }
    (bad, control)
}

#[test]
fn e2_degenerate_sets() {
    let (bad, _) = degenerate_sets_differ();
    println!("E2: {bad} points differ (limit 0)");
    assert!(bad == 0);
}

/// N2 as registered missed (ADR 1578, addendum 2): the plain nearest-first search differs on 0 of the points, so these sets
/// do not show that the order of the candidates matters.
#[test]
#[ignore = "known miss, ADR 1578 addendum 2: 0 points differ, limit at least 1"]
fn n2_nearest_first_differs_known_miss() {
    let (_, control) = degenerate_sets_differ();
    println!("N2: nearest first, {control} points differ (at least 1)");
    assert!(control >= 1);
}

#[test]
fn n1_few_triangles_are_looked_at() {
    let tris = sheet(125, 40, 0.2);
    assert_eq!(tris.len(), 20_000);
    let mut r = Random(88_172_645_463_325_252);
    let (search, mut scratch) = (WallSearch::new(&tris), Scratch::default());
    let n = 5000;
    for _ in 0..n {
        let p = [r.next(), r.next(), 0.3 * r.next()];
        assert!(search.distance(p, &mut scratch).is_finite());
    }
    let share = scratch.looked_at as f64 / (n * tris.len()) as f64;
    println!(
        "N1: {:.1} looked at for each point, {share:.2e} of all (limit 0.05)",
        share * 20_000.0
    );
    assert!(share <= 0.05);
}

// ---------------------------------------------------------------- E3: the walls of a sliding mesh

/// The triangles of the walls and of their images one period away, as `wall_distance_periodic` makes them.
fn wall_triangles(geom: &FvGeometry, walls: &[&str]) -> Vec<Triangle> {
    let mesh = &geom.mesh;
    let mut base: Vec<Triangle> = Vec::new();
    for name in walls {
        for f in mesh.patch(name).unwrap().faces() {
            let ids = mesh.face_points(f);
            let q = |i: usize| mesh.points()[ids[i % ids.len()]];
            base.extend((0..ids.len()).map(|i| [q(i), q(i + 1), mesh.face_centres()[f]]));
        }
    }
    let mut tris = base.clone();
    for (pi, p) in mesh.patches().iter().enumerate() {
        let (Some(map), Some(f)) = (&geom.periodic_partner[pi], p.faces().next()) else {
            continue;
        };
        let turn = |v: Vec3| match &geom.periodic_rot[pi] {
            Some(r) => [0, 1, 2].map(|i| vec3::dot(r[i], v)),
            None => v,
        };
        let t = vec3::sub(mesh.face_centres()[f], turn(mesh.face_centres()[map[0]]));
        let image: Vec<Triangle> = base.iter().map(|q| q.map(|v| vec3::add(turn(v), t))).collect();
        let known = tris.chunks(base.len()).any(|c| {
            c[0].iter()
                .zip(&image[0])
                .all(|(a, b)| vec3::norm(vec3::sub(*a, *b)) <= 1e-9 * vec3::norm(*a))
        });
        if !known {
            tris.extend(image);
        }
    }
    tris
}

fn sliding(generator: &str, cells: &str, scheme: &str) -> String {
    format!(
        "[mesh]\ngenerator = \"{generator}\"\n{cells}\nny = 8\nny_right = 8\nnz = 2\nnz_right = 2\nr_in = 1.0\nr_interface = 1.5\nr_out = 2.0\nlz = 0.2\n\n[mesh.sliding]\nangular_velocity = 1.0\n\n[physics]\nnu = 1e-3\n\n[initial]\nvelocity = [0.0, 0.0, 0.0]\n\n[turbulence]\nmodel = \"k_omega_sst\"\nk_initial = 0.01\nomega_initial = 5.0\n\n[boundaries.inner]\nvelocity = \"fixed\"\n\n[boundaries.outer]\nvelocity = \"fixed\"\n\n[boundaries.zmin]\nvelocity = \"fixed\"\n\n[boundaries.zmax]\nvelocity = \"symmetry\"\n\n[solver]\nalgorithm = \"pimple\"\nn_outer = 2\ntime_scheme = \"{scheme}\"\ndt = 0.1\nend_time = 1000.0\n"
    )
}

#[test]
fn e3_sst_on_sliding_meshes() {
    let annulus = ("annulus_3d_cylindrical_interface", "nx = 144\nnx_right = 120");
    let sector = (
        "annulus_3d_sector_cylindrical_interface",
        "nx = 24\nnx_right = 20\nsector_angle = 60.0",
    );
    let bits = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
    let mut ok = true;
    for ((generator, cells), scheme) in [(annulus, "euler"), (sector, "bdf2")] {
        let text = sliding(generator, cells, scheme);
        let case = Case::parse_toml(&text).unwrap_or_else(|d| panic!("{d:?}\n{text}"));
        let mut s = Simulation::new(&case).unwrap_or_else(|d| panic!("{d:?}"));
        let walls = ["inner", "outer", "zmin"];
        let (mut differ, mut images) = (0, 0);
        for _ in 0..12 {
            assert_eq!(s.run(1), 1, "{:?}", s.failure());
            let tris = wall_triangles(&s.geom, &walls);
            images = tris.len();
            let boxes: Vec<_> = tris.iter().map(bounds).collect();
            let want: Vec<f64> = s
                .geom
                .mesh
                .cell_centres()
                .iter()
                .map(|&p| full_loop(p, &tris, &boxes))
                .collect();
            let direct = wall_distance_periodic(&s.geom, &walls).unwrap();
            let model = s.field("wall_distance").unwrap();
            differ += usize::from(bits(&direct) != bits(&want)) + usize::from(bits(&model) != bits(&want));
        }
        println!("E3 {generator}, {scheme}: {images} triangles, {differ} of 24 fields differ (limit 0)");
        ok &= differ == 0;
    }
    assert!(ok);
}

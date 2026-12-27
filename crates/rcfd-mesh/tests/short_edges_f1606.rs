//! ADR 1691 (F-1606): a single short edge in a finished mesh. E1 to E3 the sentence of `check_mesh`, J1 to J4 the repair
//! `close_edges` against the body before a point of it was split, R1 its refusals (the library half), R4 the unit, C1 the
//! time of the check as an ignored record.

mod f1606;

use f1606::{at, body, body_at, fan, seam, seam_split, split, Tets, GAP};
use rcfd_core::vec3::{norm, scale, sub, Vec3};
use rcfd_mesh::quality::{check_mesh, check_mesh_with, Thresholds};
use rcfd_mesh::short_edges::{close_edges, ClosedEdges, ShortEdge};
use rcfd_mesh::{Mesh, PatchKind};
use std::collections::BTreeSet;

/// Limits that make nearly every cell a bad one, so that every edge is asked.
fn all_bad() -> Thresholds {
    Thresholds {
        non_orthogonality_error: 1.0,
        ..Thresholds::default()
    }
}

/// A row of a test: printed, and collected for its one assertion.
struct Rows(Vec<String>);

impl Rows {
    fn row(&mut self, met: bool, text: String) {
        println!("{} {text}", if met { "met" } else { "MISSED" });
        if !met {
            self.0.push(text);
        }
    }
    fn end(self) {
        assert!(self.0.is_empty(), "{:#?}", self.0);
    }
}

/// Every face as (points, cells, patch).
type Faces = BTreeSet<(Vec<usize>, usize, Option<usize>, Option<String>)>;

fn faces(m: &Mesh) -> Faces {
    (0..m.n_faces())
        .map(|f| {
            let mut ids = m.face_points(f).to_vec();
            ids.sort_unstable();
            let patch = m.patches().iter().find(|p| p.faces().contains(&f));
            (
                ids,
                m.owner()[f],
                m.neighbour().get(f).copied(),
                patch.map(|p| p.name.clone()),
            )
        })
        .collect()
}

fn same(rows: &mut Rows, id: &str, got: &Mesh, want: &Mesh) {
    rows.row(got.points() == want.points(), format!("{id}: points, equal bits"));
    rows.row(
        got.n_cells() == want.n_cells(),
        format!("{id}: cells {} against {}", got.n_cells(), want.n_cells()),
    );
    rows.row(faces(got) == faces(want), format!("{id}: faces with cells and patches"));
    rows.row(got.patches() == want.patches(), format!("{id}: patches"));
}

fn area(m: &Mesh) -> f64 {
    (m.n_internal_faces()..m.n_faces())
        .map(|f| norm(m.face_area_vectors()[f]))
        .sum()
}

fn close(a: f64, b: f64, relative: f64) -> bool {
    (a - b).abs() <= relative * b.abs()
}

#[test]
fn e1_the_report_names_the_edge_a_bad_cell_hangs_on() {
    let t = seam_split(&body());
    let m = t.mesh();
    let q = check_mesh(&m);
    let mut rows = Rows(vec![]);
    println!("errors {:#?}", q.errors);
    let e = q.short_edge.clone().expect("E1: a short edge");
    let (v, w) = (t.points[seam()], t.points[t.points.len() - 1]);
    rows.row((e.length - GAP).abs() <= 1e-12, format!("length {:e}", e.length));
    let off = norm(sub(e.centre, scale([v[0] + w[0], v[1] + w[1], v[2] + w[2]], 0.5)));
    rows.row(off <= 1e-12, format!("place off by {off:e}"));
    rows.row(e.patches == ["cylinder", "cone"], format!("patches {:?}", e.patches));
    rows.row(e.on_boundary && e.others == 0, format!("{e:?}"));
    let says = q
        .errors
        .iter()
        .filter(|x| x.starts_with("max non-orthogonality") && x.ends_with(&e.text()));
    rows.row(says.count() == 1, format!("the error ends with: {}", e.text()));
    let text = e.text();
    for part in [
        "4.000e-3",
        "'cylinder' and 'cone'",
        "finer cells do not help",
        "close_edges_below",
    ] {
        rows.row(text.contains(part), format!("the sentence has {part}"));
    }
    rows.end();
}

/// A block of hexahedra with its points at `at(i, j, k)`.
fn hexes([nx, ny, nz]: [usize; 3], at: impl Fn(usize, usize, usize) -> Vec3) -> Mesh {
    let id = |i: usize, j: usize, k: usize| i + (nx + 1) * (j + (ny + 1) * k);
    let mut points = Vec::new();
    for k in 0..=nz {
        for j in 0..=ny {
            points.extend((0..=nx).map(|i| at(i, j, k)));
        }
    }
    let mut cells = Vec::new();
    for k in 0..nz {
        for j in 0..ny {
            for i in 0..nx {
                let (a, b, c, d) = (id(i, j, k), id(i + 1, j, k), id(i + 1, j + 1, k), id(i, j + 1, k));
                let up = (nx + 1) * (ny + 1);
                cells.push(vec![
                    vec![a, d, c, b],
                    vec![a + up, b + up, c + up, d + up],
                    vec![a, b, b + up, a + up],
                    vec![b, c, c + up, b + up],
                    vec![c, d, d + up, c + up],
                    vec![d, a, a + up, d + up],
                ]);
            }
        }
    }
    Mesh::from_cell_faces(points, &cells, &[]).unwrap()
}

#[test]
fn e2_no_word_for_a_wall_layer_or_a_flat_cell() {
    let mut heights = vec![0.0, GAP];
    heights.extend((1..=f1606::LAYERS).map(|z| 0.4 * z as f64));
    let thin = |k: usize| [0.0, GAP, 1.0, 2.0][k];
    let flat = fan(
        &[
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.5, 0.001, 0.0],
            [0.5, -1.0, 0.0],
            [-1.0, 1.0, 0.0],
            [2.0, 1.0, 0.0],
        ],
        &[
            ("base", [0, 1, 2]),
            ("base", [0, 3, 1]),
            ("base", [4, 0, 2]),
            ("base", [4, 2, 5]),
            ("base", [5, 2, 1]),
        ],
        [0.5, 0.3, 1.0],
    );
    let mut rows = Rows(vec![]);
    for (name, m) in [
        ("the body", body().mesh()),
        ("the body with a layer, cut into tetrahedra", body_at(&heights).mesh()),
        (
            "a layer of hexahedra",
            hexes([3, 3, 3], |i, j, k| [i as f64, j as f64, thin(k)]),
        ),
        ("a flat cell without a short edge", flat.mesh()),
    ] {
        for (limits, q) in [
            ("default", check_mesh(&m)),
            ("1 degree", check_mesh_with(&m, &all_bad())),
        ] {
            rows.row(
                q.short_edge.is_none(),
                format!("{name}, limits {limits}: {:?}", q.short_edge),
            );
        }
    }
    rows.end();
}

/// Two points `gap` apart in a flat base, each 1 m from the two points beside them; every other edge is longer.
fn pair(gap: f64, patches: [&'static str; 6]) -> Tets {
    let (h, y) = (gap / 2.0, (1.0 - gap * gap / 4.0).sqrt());
    let faces = [[0, 1, 2], [1, 0, 3], [4, 0, 2], [5, 2, 1], [4, 3, 0], [5, 1, 3]];
    let base = [
        [0.0, 0.0, 0.0],
        [gap, 0.0, 0.0],
        [h, y, 0.0],
        [h, -y, 0.0],
        [-2.0, 0.0, 0.0],
        [2.0 + gap, 0.0, 0.0],
    ];
    let list: Vec<_> = patches.into_iter().zip(faces).collect();
    fan(&base, &list, [h, 0.0, 1.5])
}

/// Three points in a heap in the middle of a triangle.
fn heap() -> Tets {
    let faces = [
        [0, 1, 2],
        [3, 4, 1],
        [3, 1, 0],
        [4, 5, 2],
        [4, 2, 1],
        [5, 3, 0],
        [5, 0, 2],
    ];
    let base = [
        [0.0, 0.0, 0.0],
        [0.003, 0.0, 0.0],
        [0.0015, 0.0026, 0.0],
        [-2.0, -1.2, 0.0],
        [2.0, -1.2, 0.0],
        [0.0, 2.3, 0.0],
    ];
    fan(&base, &faces.map(|f| ("base", f)), [0.0, 0.0, 1.5])
}

#[test]
fn e3_the_limit_of_a_tenth_and_a_heap() {
    let told = |t: &Tets| -> Option<ShortEdge> { check_mesh_with(&t.mesh(), &all_bad()).short_edge };
    let mut rows = Rows(vec![]);
    let (below, above) = (told(&pair(0.099, ["base"; 6])), told(&pair(0.101, ["base"; 6])));
    rows.row(
        below.as_ref().is_some_and(|e| (e.ratio - 0.099).abs() < 1e-12),
        format!("0.099 told: {below:?}"),
    );
    rows.row(above.is_none(), format!("0.101 not told: {above:?}"));
    let h = told(&heap());
    rows.row(
        h.as_ref().is_some_and(|e| e.others == 0),
        format!("a heap of three told once: {h:?}"),
    );
    rows.end();
}

/// The body and the body with its seam point split, both with a cell zone, a face zone and a node set.
fn with_sets() -> (Mesh, Mesh, usize) {
    let (mut want, split) = (body().mesh(), seam_split(&body()));
    let last = split.points.len() - 1;
    let mut m = split.mesh();
    let (n, all) = (want.n_cells(), m.n_cells());
    m.add_cell_zone("part", (0..10).chain(n - 5..all).collect()).unwrap();
    want.add_cell_zone("part", (0..10).chain(n - 5..n).collect()).unwrap();
    for x in [&mut m, &mut want] {
        let cone = x.patch("cone").unwrap().faces().collect();
        x.add_face_zone("cone faces", cone).unwrap();
    }
    m.add_node_set("ends", vec![0, seam(), last]).unwrap();
    want.add_node_set("ends", vec![0, seam()]).unwrap();
    (want, m, all - n)
}

#[test]
fn j1_the_split_body_closed_is_the_body() {
    let (want, m, _) = with_sets();
    let (got, r) = close_edges(&m, 0.005, 1.0).unwrap();
    println!("{r:?}");
    let mut rows = Rows(vec![]);
    same(&mut rows, "J1", &got, &want);
    rows.row(got.cell_zones() == want.cell_zones(), "J1: cell zone".into());
    rows.row(got.face_zones() == want.face_zones(), "J1: face zone".into());
    rows.row(got.node_sets() == want.node_sets(), "J1: node set".into());
    rows.end();
}

#[test]
fn j2_what_was_done() {
    let (want, m, added) = with_sets();
    let (_, r) = close_edges(&m, 0.005, 1.0).unwrap();
    let mut rows = Rows(vec![]);
    rows.row(r.below == 0.005 && r.edges == 1, format!("edges {}", r.edges));
    rows.row(
        r.cells_removed == added,
        format!("cells {} of {added} added", r.cells_removed),
    );
    rows.row(
        (r.largest_movement - GAP).abs() <= 1e-12,
        format!("movement {:e}", r.largest_movement),
    );
    for (what, got, of) in [
        ("volume", r.volume, [m.total_volume(), want.total_volume()]),
        ("area", r.area, [area(&m), area(&want)]),
    ] {
        rows.row(
            close(got[0], of[0], 1e-12) && close(got[1], of[1], 1e-12),
            format!("{what} {got:?} against {of:?}"),
        );
    }
    rows.row(
        r.places == [body().points[seam()]],
        format!("the point on the seam stays: {:?}", r.places),
    );
    rows.end();
}

#[test]
fn j3_the_angle_before_and_after() {
    let m = seam_split(&body()).mesh();
    let before = check_mesh(&m);
    let after = check_mesh(&close_edges(&m, 0.005, 1.0).unwrap().0);
    let (a, b) = (before.max_non_orthogonality, after.max_non_orthogonality);
    println!("J3: {a:.2} (limit: above 85), {b:.2} (limit: below 70)");
    assert!(a > 85.0 && b < 70.0 && after.is_ok(), "{a} {b}");
}

/// Length of the edge times the area of the faces that hold one of its ends (J4).
fn bound(m: &Mesh, ends: [usize; 2], length: f64) -> f64 {
    let holds = |f: &usize| ends.iter().any(|p| m.face_points(*f).contains(p));
    let area: f64 = (0..m.n_faces())
        .filter(holds)
        .map(|f| norm(m.face_area_vectors()[f]))
        .sum();
    length * area
}

#[test]
fn j4_other_places_and_shapes() {
    let mut rows = Rows(vec![]);
    let b = body();
    let last = b.points.len();
    let wall = split(&b, at(2, 3, 4), [0.0, 0.05, 1.0], [0.0, 60.0], GAP, "cylinder");
    let inside = split(&b, at(5, 1, 3), [0.0, 0.05, 1.0], [0.0, 60.0], GAP, "");
    // the point on the wall stays there, and faces that become one are half inside and half on the boundary
    let (s, c) = (120f64.to_radians().sin(), 120f64.to_radians().cos());
    let into = split(&b, at(2, 3, 4), [-c, -s, 0.0], [0.0, 300.0], GAP, "");
    // two places in one mesh, the second a heap of three points
    let once = split(&seam_split(&b), at(7, 2, 6), [0.0, 0.05, 1.0], [0.0, 90.0], GAP, "");
    let heap = split(&once, at(7, 2, 6), [0.0, 0.05, 1.0], [0.0, 30.0], 0.0035, "");
    let mut volume = |name: &str, m: &Mesh, r: &ClosedEdges, ends: [usize; 2]| {
        let (d, limit) = ((r.volume[1] - r.volume[0]).abs(), bound(m, ends, GAP));
        rows.row(d < limit, format!("{name}: volume changed by {d:e}, limit {limit:e}"));
    };
    let mut done = Vec::new();
    for (name, t, edges, ends) in [
        ("on the cylinder alone", wall, 1, [at(2, 3, 4), last]),
        ("inside", inside, 1, [at(5, 1, 3), last]),
        ("one end inside", into, 1, [at(2, 3, 4), last]),
        ("two places, one a heap", heap, 3, [at(7, 2, 6), seam()]),
    ] {
        let m = t.mesh();
        let (got, r) = close_edges(&m, 0.005, 1.0).unwrap();
        volume(name, &m, &r, ends);
        done.push((name, got, r.edges, edges));
    }
    let block = hexes([3, 2, 2], |i, j, k| {
        let x = if (i, j, k) == (1, 1, 1) { 2.0 - GAP } else { i as f64 };
        [x, j as f64, k as f64]
    });
    let middle = 1 + 4 * (1 + 3);
    let (got, r) = close_edges(&block, 0.005, 1.0).unwrap();
    volume("hexahedra", &block, &r, [middle, middle + 1]);
    rows.row(
        r.edges == 1 && r.cells_removed == 0 && got.n_points() == block.n_points() - 1,
        format!("hexahedra: {r:?}"),
    );
    let want = b.mesh();
    for (name, got, n, edges) in &done {
        rows.row(n == edges, format!("{name}: {n} edges"));
        same(&mut rows, name, got, &want);
    }
    let three = self::heap();
    let (got, r) = close_edges(&three.mesh(), 0.004, 1.0).unwrap();
    rows.row(
        r.edges == 2 && got.n_cells() == 3 && got.n_points() == 5,
        format!("a flat heap: {r:?}"),
    );
    rows.end();
}

/// Two chains above and below the pair, each with a thin triangle that turns over when the one end moves to the other.
fn folding() -> Tets {
    let base = [
        [0.0, 0.0, 0.0],
        [0.004, 0.0, 0.0],
        [0.002, 0.5, 0.0],
        [0.002, 1.0, 0.0],
        [0.002, -0.5, 0.0],
        [0.002, -1.0, 0.0],
        [-2.0, 0.0, 0.0],
        [2.004, 0.0, 0.0],
    ];
    let faces = [
        [0, 1, 2],
        [1, 3, 2],
        [6, 0, 2],
        [6, 2, 3],
        [7, 3, 1],
        [1, 0, 4],
        [0, 5, 4],
        [7, 1, 4],
        [7, 4, 5],
        [6, 5, 0],
    ];
    fan(&base, &faces.map(|f| ("base", f)), [0.002, 0.0, 1.5])
}

/// Three points in a row 0.0039 and 0.0035 apart; the first lies on the line between two patches.
fn row() -> Tets {
    let base = [
        [0.0, 0.0, 0.0],
        [0.0039, 0.0, 0.0],
        [0.0074, 0.0, 0.0],
        [0.002, 1.0, 0.0],
        [0.002, -1.0, 0.0],
        [-2.0, 0.0, 0.0],
        [2.0, 0.0, 0.0],
    ];
    let faces = [
        ("left", [5, 0, 3]),
        ("left", [0, 5, 4]),
        ("right", [0, 1, 3]),
        ("right", [1, 2, 3]),
        ("right", [2, 6, 3]),
        ("right", [1, 0, 4]),
        ("right", [2, 1, 4]),
        ("right", [6, 2, 4]),
    ];
    fan(&base, &faces, [0.002, 0.0, 1.5])
}

/// A tetrahedron that stands out of the rest, bent at the short edge, with two of its faces on the patch `side`.
fn spike() -> Tets {
    let base = [
        [0.0, 0.0, 0.0],
        [0.004, 0.0, 0.0],
        [0.002, 1.0, -1.0],
        [0.002, -1.0, 0.0],
        [-2.0, 0.0, 0.0],
        [2.004, 0.0, 0.0],
    ];
    let faces = [[0, 1, 2], [4, 3, 0], [0, 3, 1], [1, 3, 5]];
    fan(&base, &faces.map(|f| ("base", f)), [0.002, -0.3, 1.0])
}

/// A lens whose two faces nearly touch in the middle: the short edge goes through the shape.
fn lens() -> Tets {
    let (points, ring) = (
        vec![
            [0.0, 0.0, 0.002],
            [0.0, 0.0, -0.002],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [-1.0, 0.0, 0.0],
            [0.0, -1.0, 0.0],
        ],
        [2, 3, 4, 5, 2],
    );
    let sides = || ring.windows(2).map(|w| (w[0], w[1]));
    Tets {
        points,
        cells: sides().map(|(a, b)| [0, 1, a, b]).collect(),
        patches: vec![
            ("upper", sides().map(|(a, b)| [0, a, b]).collect()),
            ("lower", sides().map(|(a, b)| [1, a, b]).collect()),
        ],
    }
}

#[test]
fn r1_what_cannot_be_closed_is_refused() {
    let mut heights = vec![0.0, GAP];
    heights.extend((1..=f1606::LAYERS).map(|z| 0.4 * z as f64));
    let slit = ["slit", "slit", "base", "base", "base", "base"];
    let one = ["slit", "base", "base", "base", "base", "base"];
    let periodic = pair(GAP, ["base"; 6]).mesh_with(Some(("base", PatchKind::Cyclic)));
    let mut rows = Rows(vec![]);
    for (name, m, below, parts) in [
        (
            "no edge below",
            body().mesh(),
            1e-3,
            ["no edge is shorter", "larger length"],
        ),
        (
            "a wall layer",
            body_at(&heights).mesh(),
            0.005,
            ["a wall layer", "at most 4.000e-3 m"],
        ),
        (
            "two lines",
            pair(GAP, slit).mesh(),
            0.005,
            ["would be torn", "move the shape"],
        ),
        (
            "too far",
            row().mesh(),
            0.004,
            ["would move 7.400e-3 m", "at least that"],
        ),
        (
            "a fold",
            folding().mesh(),
            0.005,
            ["a cell would fold", "move the shape"],
        ),
        (
            "an empty patch",
            pair(GAP, one).mesh(),
            0.005,
            ["'slit' would have no face left", "move the shape"],
        ),
        (
            "two boundary faces",
            spike().mesh(),
            0.005,
            ["two faces on the boundary", "move the shape"],
        ),
        (
            "a thin gap",
            lens().mesh(),
            0.005,
            ["would not be whole", "move the shape"],
        ),
        (
            "a periodic patch",
            periodic,
            0.005,
            ["periodic patch 'base'", "move the shape"],
        ),
    ] {
        let said = close_edges(&m, below, 1.0).err().unwrap_or_default();
        let met = parts.iter().all(|p| said.contains(p)) && said.contains(" m at (");
        rows.row(met, format!("{name}: {said}"));
    }
    for bad in [0.0, -1.0, f64::NAN] {
        let said = close_edges(&body().mesh(), bad, 1.0).err().unwrap_or_default();
        rows.row(said.contains("above 0"), format!("{bad}: {said}"));
    }
    rows.end();
}

#[test]
fn r4_a_file_in_millimetres() {
    let t = seam_split(&body());
    let (_, m) = close_edges(&t.mesh(), 0.005, 1.0).unwrap();
    let (mesh, mm) = close_edges(&t.scaled(1000.0).mesh(), 0.005, 0.001).unwrap();
    let mut rows = Rows(vec![]);
    rows.row(
        (mm.edges, mm.cells_removed) == (m.edges, m.cells_removed),
        format!("{} edge, {} cells", mm.edges, mm.cells_removed),
    );
    let pairs = [(mm.largest_movement, m.largest_movement)]
        .into_iter()
        .chain(mm.volume.into_iter().zip(m.volume))
        .chain(mm.area.into_iter().zip(m.area));
    for (a, b) in pairs {
        rows.row(close(a, b, 1e-9), format!("{a:e} against {b:e}"));
    }
    let high = mesh.points().iter().map(|p| p[2]).fold(0.0, f64::max);
    rows.row(high == 4000.0, format!("the mesh stays in millimetres: {high}"));
    rows.end();
}

/// C1 of ADR 1691, a record without a limit: `check_mesh` of 1e6 tetrahedra without a bad cell, and with every cell bad.
#[test]
#[ignore = "record of ADR 1691 C1: 1e6 cells"]
fn c1_time_of_the_check() {
    let n = 1_000_000 / (3 * 60);
    // one radius all the way up
    let heights: Vec<f64> = (0..=n).map(|z| 2.0 * z as f64 / n as f64).collect();
    let mut t = body_at(&heights);
    for p in &mut t.points {
        p[2] *= 0.2 * n as f64;
    }
    let m = t.mesh();
    for (name, limits) in [("default limits", Thresholds::default()), ("every cell bad", all_bad())] {
        let from = std::time::Instant::now();
        let q = check_mesh_with(&m, &limits);
        println!(
            "C1: {} cells, {name}: {:.2} s, {:?}",
            q.n_cells,
            from.elapsed().as_secs_f64(),
            q.short_edge
        );
    }
}

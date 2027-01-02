//! ADR 1902 (F-1846), part 2: fewer layers where there is less room, on a pipe with a groove, a step in a bore and closing walls.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_io::native_mesh;
use rcfd_mesh::layer_table::column;
use rcfd_mesh::quality::{check_mesh, compute_metrics};
use rcfd_mesh::Mesh;
use rcfd_workspace::Workspace;
use serde_json::{json, Value};
use std::path::Path;

#[allow(dead_code)]
mod sharp_shapes;
use sharp_shapes::*;

fn shapes() -> [(&'static str, Soup); 3] {
    let groove = [
        [0.0, 1.0],
        [1.925, 1.0],
        [1.925, 1.3],
        [2.075, 1.3],
        [2.075, 1.0],
        [4.0, 1.0],
    ];
    let step = [[0.0, 1.0], [2.0, 1.0], [2.0, 0.4], [4.0, 0.4]];
    [("groove", pipe(&groove)), ("step", pipe(&step)), ("closing", closing())]
}

fn params(name: &str, size: f64, first: f64, count: usize, narrow: Option<&str>) -> Value {
    let mut wall = json!({"first": first, "growth": 1.2, "count": count});
    if let Some(n) = narrow {
        wall["narrow"] = json!(n);
    }
    json!({"file": format!("{name}.stl"), "unit": "m", "size": size, "layers": {"wall": wall}})
}

fn build(root: &Path, ws: &Workspace, out: &str, params: Value) -> (Mesh, Value) {
    let r = ws.build_mesh(&json!({"name": out, "family": "surface", "params": params}));
    let r = r.unwrap_or_else(|e| panic!("{out}: {e:?}"));
    let m = native_mesh::read_file(root.join(format!("meshes/{out}.rcfdmesh"))).unwrap();
    (m.mesh.unwrap(), r["surface"]["layers"]["walls"][0]["reached"].clone())
}

/// The middle by area of the free cell over the last layer, at the wall behind x = 3.8.
fn narrow_step(m: &Mesh) -> f64 {
    let away = |f: usize, c: usize| {
        let s = m.face_area_vectors()[f];
        (dot(sub(m.face_centres()[f], m.cell_centres()[c]), s) / norm(s)).abs()
    };
    let faces = m
        .patch("wall")
        .unwrap()
        .faces()
        .filter(|&f| m.face_centres()[f][0] > 3.8);
    let mut all: Vec<(f64, f64)> = faces
        .filter_map(|f| {
            let (c, g) = *column(m, f).last()?;
            let next = m.owner()[g] + m.neighbour()[g] - c;
            Some((2.0 * away(g, next) / away(g, c), m.face_area(f)))
        })
        .collect();
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    let half = 0.5 * all.iter().map(|a| a.1).sum::<f64>();
    let mut sum = 0.0;
    let at = all.iter().find(|a| {
        sum += a.1;
        sum >= half
    });
    at.unwrap().0
}

/// The volume inside the surface file.
fn volume(s: &Soup) -> f64 {
    let all = s.0.iter().flat_map(|g| &g.1);
    all.map(|t| dot(t[0], cross(t[1], t[2])) / 6.0).sum()
}

#[test]
fn p1_p4_p7_the_three_shapes() {
    let (root, ws) = setup("place");
    let mut bad = Vec::new();
    for (name, soup) in shapes() {
        std::fs::write(root.join(format!("{name}.stl")), soup.stl()).unwrap();
        let of = |n: Option<&str>| {
            let out = format!("{name}-{}", n.unwrap_or("none"));
            build(&root, &ws, &out, params(name, 0.2, 0.005, 10, n))
        };
        let ((plain, reached), (growth, _), (count, fewer)) = (of(None), of(Some("growth")), of(Some("count")));
        println!("hash of {name}: {}", plain.content_hash());
        if plain.content_hash() != growth.content_hash() {
            bad.push(format!("P1 {name}"));
        }
        for (what, m, r) in [("growth", &growth, &reached), ("count", &count, &fewer)] {
            let angle = compute_metrics(m).non_orthogonality.iter().copied().fold(0.0, f64::max);
            // the surface that is filled is that of the file with new triangles, the same for both
            let (q, v) = (check_mesh(m), m.total_volume() / growth.total_volume() - 1.0);
            let file = m.total_volume() / volume(&soup) - 1.0;
            println!(
                "{name}, {what}: {} cells, {angle:.1} degrees, volume off by {v:.1e}, from that of the file by {file:.1e}, {r}",
                m.n_cells()
            );
            if what == "count" && (!q.is_ok() || angle > 85.0 || v.abs() > 1e-9) {
                bad.push(format!("P4 {name}: {angle:.1} degrees, volume {v:.1e}, {q:?}"));
            }
        }
        if name == "closing" {
            let (a, b) = (narrow_step(&growth), narrow_step(&count));
            println!(
                "P7: free cell over the last layer behind x = 3.8: growth {a:.2}, count {b:.2}, ratio {:.3}",
                b / a
            );
            if b > 0.7 * a {
                bad.push(format!("P7: {b:.2} over {a:.2}"));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn another_word_for_narrow_is_refused() {
    let (root, ws) = setup("place-refused");
    std::fs::write(root.join("closing.stl"), closing().stl()).unwrap();
    let mut p = params("closing", 0.2, 0.005, 10, Some("both"));
    for v in [json!("both"), json!(3), json!(null)] {
        p["layers"]["wall"]["narrow"] = v;
        let e = ws
            .build_mesh(&json!({"name": "m", "family": "surface", "params": p}))
            .unwrap_err();
        let e = format!("{e:?}");
        assert!(e.contains("/params/layers/wall") && e.contains("narrow"), "{e}");
    }
}

/// P8, reported only: a laminar flow through the closing walls.
#[test]
#[ignore = "minutes; run for ADR 1902"]
fn p8_the_flow() {
    let (root, ws) = setup("place-flow");
    std::fs::write(root.join("closing.stl"), closing().stl()).unwrap();
    for (size, first, layers) in [(0.2, 0.005, 10), (0.1, 0.0025, 20)] {
        for narrow in ["growth", "count"] {
            let name = format!("closing-{layers}-{narrow}");
            let (m, _) = build(&root, &ws, &name, params("closing", size, first, layers, Some(narrow)));
            let mut case = Case::parse_toml(&case(&name)).unwrap_or_else(|e| panic!("{e:?}"));
            case.base_dir = root.clone();
            let mut sim = Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}"));
            while !sim.is_done() {
                sim.step();
                assert!(sim.failure().is_none(), "{name}: {:?}", sim.failure());
            }
            let (mut push, mut area) = (0.0, 0.0);
            for f in m.patch("inlet").unwrap().faces() {
                push += sim.pressure().values[m.owner()[f]] * m.face_area(f);
                area += m.face_area(f);
            }
            // the friction along x where the gap is narrowest
            let mut drag = 0.0;
            for f in m
                .patch("wall")
                .unwrap()
                .faces()
                .filter(|&f| m.face_centres()[f][0] > 3.8)
            {
                let (a, c) = (m.face_area_vectors()[f], m.owner()[f]);
                let n = scale(a, 1.0 / norm(a));
                let u = sim.velocity().values[c];
                let y = dot(sub(m.face_centres()[f], m.cell_centres()[c]), n);
                drag += 0.1 * sub(u, scale(n, dot(u, n)))[0] / y * norm(a);
            }
            println!(
                "P8 {name}: {} cells, pressure loss {:.5}, friction behind 3.8 {drag:.5}, {} iterations, converged {}",
                m.n_cells(),
                push / area,
                sim.iteration(),
                sim.is_converged()
            );
        }
    }
}

fn case(mesh: &str) -> String {
    format!(
        r#"
[mesh]
source = "file"
file = "meshes/{mesh}.rcfdmesh"
[physics]
nu = 0.1
rho = 1.0
[boundaries.inlet]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]
pressure = "zero_gradient"
[boundaries.outlet]
velocity = "zero_gradient"
pressure = "fixed"
[boundaries.wall]
velocity = "fixed"
[boundaries.left]
velocity = "symmetry"
[boundaries.right]
velocity = "symmetry"
[initial]
velocity = [1.0, 0.0, 0.0]
[solver]
algorithm = "simplec"
convection = "linear_upwind"
linear_upwind_gradient = "point_neighbours"
velocity_correction = "face_flux"
max_iterations = 2000
tolerance_u = 1e-5
tolerance_p = 1e-5
"#
    )
}

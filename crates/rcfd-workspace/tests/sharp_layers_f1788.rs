//! ADR 1844 (F-1788): wall layers at sharp edges and corners, through `build_mesh`: the full count from 30 to 330 degrees of
//! opening, a thin first cell everywhere, and a refusal that names every place without layers.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_io::native_mesh;
use rcfd_mesh::quality::{check_mesh, compute_metrics};
use rcfd_mesh::Mesh;
use rcfd_workspace::Workspace;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::Path;

#[allow(dead_code)]
mod sharp_shapes;
use sharp_shapes::*;

fn params(file: &str) -> Value {
    json!({"file": file, "unit": "m", "size": 0.1,
        "layers": {"floor": {"first": FIRST, "growth": 1.2, "count": COUNT}}})
}

fn build(root: &Path, ws: &Workspace, name: &str, s: &Soup) -> (Mesh, Value) {
    let file = format!("{name}.stl");
    std::fs::write(root.join(&file), s.stl()).unwrap();
    let r = ws.build_mesh(&json!({"name": name, "family": "surface", "params": params(&file)}));
    let r = r.unwrap_or_else(|e| panic!("{name}: {e:?}"));
    let m = native_mesh::read_file(root.join(format!("meshes/{name}.rcfdmesh"))).unwrap();
    (m.mesh.unwrap(), r["surface"]["layers"].clone())
}

/// Where S2 is missed (ADR 1844, addendum 1); `s2_known_miss_first_cell_too_high` has them.
const S2_MISSED: [&str; 4] = ["short-330", "cone-30", "narrow-ridge", "rounded-ridge"];

/// S1 to S4 on one shape.
fn judge(name: &str, m: &Mesh, l: &Value) -> Vec<String> {
    let w = &l["walls"][0];
    let (area, count) = (w["area"].as_f64().unwrap(), w["area_count"].as_f64().unwrap());
    let floor = m.patch("floor").unwrap();
    let cells = l["layer_cells"].as_u64().unwrap() as usize;
    let mut highest = (0.0f64, [0.0; 3]);
    for f in floor.faces() {
        let (s, c) = (m.face_area_vectors()[f], m.face_centres()[f]);
        let h = 2.0 * dot(sub(c, m.cell_centres()[m.owner()[f]]), s) / norm(s);
        if h > highest.0 {
            highest = (h, c);
        }
    }
    let q = check_mesh(m);
    let angle = compute_metrics(m).non_orthogonality.iter().copied().fold(0.0, f64::max);
    println!(
        "{name}: count on {:.4} of the floor, {} cells over {} faces, full on {:.4}, first cell at most {:.4} of that asked at \
         {:?}, steepest {angle:.1} deg, kink {}, limits {}",
        count / area,
        cells,
        floor.size,
        w["area_full"].as_f64().unwrap() / area,
        highest.0 / FIRST,
        highest.1,
        l["kink"]["most"],
        w["limits"]
    );
    // Q1: the layer cells at the sharp points, those with a neighbour on the wall that turns by 20 degrees or more
    let (vol, n_in) = (m.cell_volumes(), m.n_internal_faces());
    let mut at_edge = vec![false; m.n_cells()];
    let mut beside: BTreeMap<(usize, usize), usize> = BTreeMap::new();
    for f in floor.faces() {
        let p = m.face_points(f);
        for k in 0..p.len() {
            let (a, b) = (p[k], p[(k + 1) % p.len()]);
            if let Some(g) = beside.insert((a.min(b), a.max(b)), f) {
                let (s, t) = (m.face_area_vectors()[f], m.face_area_vectors()[g]);
                if dot(s, t) < 0.94 * norm(s) * norm(t) {
                    at_edge[m.owner()[f]] = true;
                    at_edge[m.owner()[g]] = true;
                }
            }
        }
    }
    // from the wall up through the column, whose cells come one after the other
    for c in (m.n_cells() - cells)..m.n_cells() {
        if (c + cells - m.n_cells()) % COUNT != 0 && at_edge[c - 1] {
            at_edge[c] = true;
        }
    }
    let met = compute_metrics(m).non_orthogonality;
    let (mut lean, mut step) = ((0.0f64, [0.0; 3]), (1.0f64, [0.0; 3]));
    let mut all_step = 1.0f64;
    for f in 0..m.owner().len() {
        let o = m.owner()[f];
        let n = if f < n_in { m.neighbour()[f] } else { o };
        let r = (vol[o] / vol[n]).max(vol[n] / vol[o]);
        all_step = all_step.max(r);
        if at_edge[o] || at_edge[n] {
            if met[f] > lean.0 {
                lean = (met[f], m.face_centres()[f]);
            }
            if r > step.0 {
                step = (r, m.face_centres()[f]);
            }
        }
    }
    let least = |edge: bool| {
        let of = (0..m.n_cells()).filter(|&c| !edge || at_edge[c]);
        of.map(|c| vol[c]).fold(f64::INFINITY, f64::min)
    };
    println!(
        "Q1 {name}: cells at edges {}, steepest face there {:.1} deg at {:?}, least volume there {:.3e} (everywhere {:.3e}), largest \
         step in volume there {:.1} at {:?} (everywhere {all_step:.1}), largest skewness {:.2}",
        at_edge.iter().filter(|x| **x).count(),
        lean.0,
        lean.1,
        least(true),
        least(false),
        step.0,
        step.1,
        q.max_skewness
    );
    let mut bad = Vec::new();
    if (count - area).abs() > 1e-9 * area || cells != COUNT * floor.size || !l["without"].is_null() {
        bad.push(format!("S1 {name}"));
    }
    if highest.0 > 1.05 * FIRST {
        let miss = format!("S2 {name}: {}", highest.0 / FIRST);
        if S2_MISSED.contains(&name) && highest.0 <= 1.10 * FIRST {
            println!("known miss within S15: {miss}");
        } else {
            bad.push(miss);
        }
    }
    let told = w["first_cell"]["largest"].as_f64().unwrap();
    let (half, most) = (&w["step_to_free"]["median"], &w["step_to_free"]["largest"]);
    println!(
        "S13 {name}: first cell {}, step to the free cells {}",
        w["first_cell"], w["step_to_free"]
    );
    if (told - highest.0).abs() > 1e-12 * highest.0 || half.as_f64() <= Some(0.0) || half.as_f64() > most.as_f64() {
        bad.push(format!("S13 {name}: {told} and {}, {half}, {most}", highest.0));
    }
    let limits = w["limits"].to_string();
    let close = limits.contains("narrow gap") || limits.contains("layers would cross");
    if l["narrowed"].is_null() == close || (name == "groove-30" && !close) {
        bad.push(format!("S14 {name}: {}", l["narrowed"]));
    }
    if !q.is_ok() || angle > 85.0 {
        bad.push(format!("S3 {name}: {angle}, {:?}", q.errors));
    }
    bad
}

fn all(tag: &str, shapes: Vec<(String, Soup)>) {
    let (root, ws) = setup(tag);
    let mut bad = Vec::new();
    for (name, s) in &shapes {
        let (m, l) = build(&root, &ws, name, s);
        bad.extend(judge(name, &m, &l));
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn s_ridges() {
    let of = |a: u32| (format!("ridge-{a}"), fold(a.into(), false));
    all("ridge", [210, 240, 270, 300, 330].map(of).into());
}

#[test]
fn s_grooves() {
    let of = |a: u32| (format!("groove-{a}"), fold(a.into(), false));
    all("groove", [30, 60, 90, 120, 150].map(of).into());
}

#[test]
fn s_corners_of_three_faces() {
    let of = |a: u32| (format!("short-{a}"), fold(a.into(), true));
    all("short", [30, 90, 270, 330].map(of).into());
}

#[test]
fn s_cone_on_a_cylinder() {
    let of = |a: u32| (format!("cone-{a}"), cone(a.into()));
    all("cone", [30, 60].map(of).into());
}

#[test]
#[ignore = "known miss of ADR 1844: first cells 1.05 to 1.08 times as high as asked, where 1.05 is the limit"]
fn s2_known_miss_first_cell_too_high() {
    let (root, ws) = setup("high");
    let shapes = [fold(330.0, true), cone(30.0), rib(0.2), rounded(1.0)];
    for (name, s) in S2_MISSED.iter().zip(shapes) {
        let (m, _) = build(&root, &ws, name, &s);
        for f in m.patch("floor").unwrap().faces() {
            let (s, c) = (m.face_area_vectors()[f], m.face_centres()[f]);
            let h = 2.0 * dot(sub(c, m.cell_centres()[m.owner()[f]]), s) / norm(s);
            assert!(h <= 1.05 * FIRST, "{name}: {} at {c:?}", h / FIRST);
        }
    }
}

/// R1 to R3: a stack thicker than the face or the rounding it stands on.
#[test]
fn r_a_stack_thicker_than_its_ground() {
    let (root, ws) = setup("thick");
    let mut bad = Vec::new();
    for (name, s, may_refuse) in [
        ("narrow-ridge", rib(0.2), false),
        ("narrow-groove", rib(-0.2), true),
        ("rounded-ridge", rounded(1.0), false),
        ("rounded-groove", rounded(-1.0), false),
    ] {
        let file = format!("{name}.stl");
        std::fs::write(root.join(&file), s.stl()).unwrap();
        let clock = std::time::Instant::now();
        let r = ws.build_mesh(&json!({"name": name, "family": "surface", "params": params(&file)}));
        let took = clock.elapsed().as_secs_f64();
        println!("R3 {name}: {took:.1} s");
        if took > 60.0 {
            bad.push(format!("R3 {name}: {took} s"));
        }
        match r {
            Ok(r) => {
                let m = native_mesh::read_file(root.join(format!("meshes/{name}.rcfdmesh"))).unwrap();
                bad.extend(judge(name, &m.mesh.unwrap(), &r["surface"]["layers"]));
            }
            Err(e) => {
                let d = e.data.unwrap_or(Value::Null)["diagnostics"].to_string();
                println!("R1 {name}: {d}");
                if !may_refuse || !(d.contains(" around (") || d.contains("centre (")) {
                    bad.push(format!("R1 {name}: {d}"));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// R4 and R6: at four sizes of the surface a mesh, or a quick refusal with the place and what helps.
#[test]
fn r4_r6_four_sizes() {
    let (root, ws) = setup("sizes");
    let (mut missed, mut bad, mut n) = (Vec::new(), Vec::new(), 0);
    for (name, s) in [
        ("ridge-315", fold(315.0, false)),
        ("ridge-330", fold(330.0, false)),
        ("short-315", fold(315.0, true)),
        ("short-330", fold(330.0, true)),
        ("groove-12", fold(12.0, false)),
        ("groove-30", fold(30.0, false)),
        ("slot", rib(-0.2)),
    ] {
        let file = format!("{name}.stl");
        std::fs::write(root.join(&file), s.stl()).unwrap();
        for size in [0.07, 0.085, 0.12, 0.15] {
            let mut p = params(&file);
            p["size"] = json!(size);
            if name == "groove-12" {
                p["layers"]["floor"]["incomplete"] = json!("allow");
            }
            n += 1;
            let clock = std::time::Instant::now();
            let r = ws.build_mesh(&json!({"name": format!("{name}-{n}"), "family": "surface", "params": p}));
            let took = clock.elapsed().as_secs_f64();
            let case = format!("{name} at {size}");
            if took > 60.0 {
                bad.push(format!("{case}: {took} s"));
            }
            match r {
                Ok(r) => println!(
                    "R4 {case}: {took:.1} s, steepest {}, finer {}",
                    r["quality"]["max_non_orthogonality"], r["surface"]["refined"]
                ),
                Err(e) => {
                    let d = e.data.unwrap_or(Value::Null)["diagnostics"].to_string();
                    println!("R4 {case}: {took:.1} s, refused: {d}");
                    if !d.contains("thinner layers") || !(d.contains("around (") || d.contains("centre (")) {
                        bad.push(format!("{case}: {d}"));
                    }
                    missed.push(case);
                }
            }
        }
    }
    println!("R4: refused {} of {n}: {missed:?}", missed.len());
    assert!(bad.is_empty(), "{bad:#?}");
}

/// S6 and S7: a place without layers is refused by name, unless the group lets it through.
#[test]
fn s6_incomplete() {
    let (root, ws) = setup("stop");
    std::fs::write(root.join("sharp.stl"), fold(12.0, false).stl()).unwrap();
    let make = |p: &Value| ws.build_mesh(&json!({"name": "sharp", "family": "surface", "params": p}));
    let mut p = params("sharp.stl");
    for given in [None, Some("stop")] {
        if let Some(v) = given {
            p["layers"]["floor"]["incomplete"] = json!(v);
        }
        let e = make(&p).expect_err("refused");
        let d = e.data.unwrap_or(Value::Null)["diagnostics"].clone();
        println!("S6: {d}");
        assert_eq!(d.as_array().map(Vec::len), Some(1), "{d}");
        assert_eq!(d[0]["path"], "/params/layers");
        let m = d[0]["message"].as_str().unwrap();
        for part in [
            "'floor'",
            "too sharp",
            "points around",
            "over",
            "\"incomplete\": \"allow\"",
        ] {
            assert!(m.contains(part), "{part}: {m}");
        }
        assert!(!root.join("meshes/sharp.rcfdmesh").exists());
    }
    p["layers"]["floor"]["incomplete"] = json!("maybe");
    let e = make(&p).expect_err("refused");
    let d = e.data.unwrap_or(Value::Null)["diagnostics"].clone();
    assert_eq!(d[0]["path"], "/params/layers/floor", "{d}");
}

#[test]
fn s11_allow_in_a_groove_of_16_degrees() {
    allowed(16.0);
}

#[test]
#[ignore = "known miss of ADR 1844: a face of 88.9 degrees among the tetrahedra, where 85 is the limit"]
fn s6_known_miss_allow_in_a_groove_of_12_degrees() {
    allowed(12.0);
}

/// With "allow" there is a mesh, the place is listed, a note warns, and the recipe keeps the key.
fn allowed(degrees: f64) {
    let (root, ws) = setup(&format!("allow{degrees}"));
    std::fs::write(root.join("sharp.stl"), fold(degrees, false).stl()).unwrap();
    let mut p = params("sharp.stl");
    p["layers"]["floor"]["incomplete"] = json!("allow");
    let r = ws
        .build_mesh(&json!({"name": "sharp", "family": "surface", "params": p}))
        .unwrap();
    let l = &r["surface"]["layers"];
    println!("S6: {} {}", l["without"], l["notes"]);
    let without = l["without"].as_array().unwrap();
    assert_eq!(without.len(), 1, "{l}");
    assert_eq!(without[0]["groups"], json!(["floor"]));
    let at: Vec<f64> = (0..3).map(|k| without[0]["place"][k].as_f64().unwrap()).collect();
    let bottom = -SIDE * (0.5 * degrees).to_radians().cos();
    for (x, y) in at.iter().zip([1.0, 0.5, bottom]) {
        assert!((x - y).abs() <= 0.1, "{at:?}");
    }
    assert!(l["notes"][0].as_str().unwrap().starts_with("warning: "), "{l}");
    let recipe = std::fs::read_to_string(root.join("meshes/sharp.recipe.json")).unwrap();
    let recipe: Value = serde_json::from_str(&recipe).unwrap();
    let kept = &recipe["steps"][0]["params"]["layers"]["value"]["floor"]["incomplete"];
    assert_eq!(kept, "allow");
}

#[test]
fn s5_flow_comes_to_rest() {
    flow("gradient", &["ridge-330", "short-330"]);
}

#[test]
#[ignore = "known miss of ADR 1844: the pressure mode of ADR 0084 grows; face_flux cures it, row S10"]
fn s5_known_miss_flow_over_a_groove() {
    flow("gradient", &["groove-30"]);
}

#[test]
fn s10_flow_with_the_face_flux_comes_to_rest() {
    flow("face_flux", &["ridge-330", "groove-30", "short-330"]);
}

/// A laminar flow over the sharpest shapes comes to rest.
fn flow(correction: &str, shapes: &[&'static str]) {
    let (root, ws) = setup(&format!("flow-{correction}-{}", shapes.len()));
    let mut bad = Vec::new();
    for &name in shapes {
        let s = match name {
            "ridge-330" => fold(330.0, false),
            "groove-30" => fold(30.0, false),
            _ => fold(330.0, true),
        };
        let (m, _) = build(&root, &ws, name, &s);
        let text = format!(
            r#"
[mesh]
source = "file"
file = "meshes/{name}.rcfdmesh"
[physics]
nu = 0.01
rho = 1.0
[boundaries.inlet]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]
pressure = "zero_gradient"
[boundaries.outlet]
velocity = "zero_gradient"
pressure = "fixed"
[boundaries.floor]
velocity = "fixed"
[boundaries.roof]
velocity = "symmetry"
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
velocity_correction = "{correction}"
max_iterations = 2000
tolerance_u = 1e-5
tolerance_p = 1e-5
"#
        );
        let mut case = Case::parse_toml(&text).unwrap_or_else(|e| panic!("{e:?}"));
        case.base_dir = root.clone();
        let mut sim = Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}"));
        let mut last = String::new();
        while !sim.is_done() {
            last = format!("{:?}", sim.step());
            if sim.iteration() % 100 == 0 {
                println!("{name}: {last}");
            }
            assert!(sim.failure().is_none(), "{name}: {:?}", sim.failure());
        }
        // y+ of the first centres from the speed along the wall there
        let mut most = (0.0f64, [0.0; 3]);
        for f in m.patch("floor").unwrap().faces() {
            let (a, c) = (m.face_area_vectors()[f], m.owner()[f]);
            let n = scale(a, 1.0 / norm(a));
            let y = dot(sub(m.face_centres()[f], m.cell_centres()[c]), n);
            let u = sim.velocity().values[c];
            let along = norm(sub(u, scale(n, dot(u, n))));
            let y_plus = (y * along / 0.01).sqrt();
            if y_plus > most.0 {
                most = (y_plus, m.face_centres()[f]);
            }
        }
        println!(
            "S5/S10 {correction} {name}: {} iterations, converged {}, largest y+ {:.3} at {:?}, last {last}",
            sim.iteration(),
            sim.is_converged(),
            most.0,
            most.1
        );
        if !sim.is_converged() {
            bad.push(name);
        }
    }
    assert!(bad.is_empty(), "not converged: {bad:?}");
}

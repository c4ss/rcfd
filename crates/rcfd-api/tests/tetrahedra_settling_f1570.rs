//! F-1570, ADR 1670: which part of the steady solver keeps the flow around a body on tetrahedra from settling. One arm on one
//! mesh per call; an arm changes one thing against `base`, the settings of the run that showed the fault. Arms that use a
//! hook of the library (`vertex`, `node`, `lag_half`, `implicit`, `worst_cells`, `point_bounds`) are controls: no case file reaches
//! them. `point` is the key `solver.linear_upwind_gradient` (amendment 4); mesh B, a turbulent bend, has a set-up of its own.
//!
//! The meshes come from the three Gmsh scripts in `tetrahedra_f1570/` (`S1.msh`, `S2.msh`, `S3.msh`, `X.msh`, `B.msh`):
//! `F1570_MESHES=<dir> F1570_ARMS="S2:base" cargo test --release -p rcfd-api --test tetrahedra_settling_f1570 -- --ignored --nocapture`.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::gradient::{node_green_gauss, NodeStencil};
use rcfd_fv::simple::ConvGradientHook;
use rcfd_fv::FvGeometry;
use std::sync::Arc;
use std::time::Instant;

/// Iterations of an arm, and of `base`.
const CAP: usize = 1000;
const CAP_BASE: usize = 3000;
/// Projected area of the sphere times half the density times the speed squared.
const DYNAMIC_AREA: f64 = 0.125 * std::f64::consts::PI;

/// The lines of an arm: `[solver]`, the condition on the sides, the viscosity.
fn case_text(mesh: &str, arm: &str) -> String {
    let (mut alg, mut conv, mut nu, mut sides) = ("simplec", "linear_upwind", 0.01, "velocity = \"symmetry\"");
    let mut more: Vec<&str> = Vec::new();
    let mut turbulence = "upwind";
    for part in arm.split('+') {
        match part {
            "base" | "vertex" | "node" | "lag_half" | "worst_cells" => {}
            "point" => more.push("linear_upwind_gradient = \"point_neighbours\""),
            "point_bounds" => {
                more.push("linear_upwind_gradient = \"point_neighbours\"");
                more.push("linear_upwind_limiter = \"barth_jespersen\"");
            }
            "turb_lu" => turbulence = "linear_upwind",
            "upwind" => conv = "upwind",
            "van_leer" => conv = "tvd_van_leer",
            "limited" => more.push("linear_upwind_limiter = \"barth_jespersen\""),
            "face_flux" => more.push("velocity_correction = \"face_flux\""),
            "implicit" => more.push("non_orthogonal_correctors = 1"),
            "corrector" => {
                more.push("non_orthogonal_correctors = 1");
                more.push("simplec_non_orthogonal_compensation = true");
            }
            "alpha_u_07" => more.push("alpha_u = 0.7"),
            "alpha_p_07" => more.push("alpha_p = 0.7"),
            "simple" => {
                alg = "simple";
                more.push("alpha_u = 0.7");
                more.push("alpha_p = 0.3");
            }
            "coupled" => alg = "coupled",
            "sides" => sides = "velocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]",
            "outlet" => more.push("simplec_boundary_compensation = true"),
            "wall_offset" => more.push("wall_loads = { cell_offset = \"corrected\" }"),
            "tight" => more.push("momentum_rel_tol = 1e-6\npressure_rel_tol = 1e-6"),
            "re10" => nu = 0.1,
            "time" | "time_upwind" => {
                alg = "piso";
                more.push("dt = 0.02\nend_time = 30.0");
                if part == "time_upwind" {
                    conv = "upwind";
                }
            }
            other => panic!("unknown arm {other}"),
        }
    }
    if !arm.starts_with("time") {
        more.push("max_iterations = 100000\ntolerance_u = 1e-6\ntolerance_p = 1e-6");
    }
    if std::path::Path::new(mesh).file_stem().is_some_and(|m| m == "B") {
        return format!(
            "[mesh]\nsource = \"file\"\nfile = {mesh:?}\n[physics]\nnu = 2e-5\nrho = 1.0\n\
             [boundaries.inlet]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n\
             turbulence_intensity = 0.05\nturbulence_length = 0.07\n\
             [boundaries.outlet]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n\
             [boundaries.sides]\nvelocity = \"symmetry\"\n[boundaries.body]\nvelocity = \"fixed\"\n\
             [initial]\nvelocity = [1.0, 0.0, 0.0]\n[turbulence]\nmodel = \"k_omega_sst\"\nconvection = \"{turbulence}\"\n\
             [solver]\nalgorithm = \"{alg}\"\nconvection = \"{conv}\"\nalpha_u = 0.8\n{}\n\
             [reports.drag]\ntype = \"force\"\npatch = \"body\"\ndirection = [1.0, 0.0, 0.0]\n",
            more.join("\n")
        );
    }
    format!(
        "[mesh]\nsource = \"file\"\nfile = {mesh:?}\n[physics]\nnu = {nu:?}\nrho = 1.0\n\
         [boundaries.inlet]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n\
         [boundaries.outlet]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n\
         [boundaries.sides]\n{sides}\n[boundaries.body]\nvelocity = \"fixed\"\n\
         [initial]\nvelocity = [1.0, 0.0, 0.0]\n\
         [solver]\nalgorithm = \"{alg}\"\nconvection = \"{conv}\"\n{}\n\
         [reports.drag]\ntype = \"force\"\npatch = \"body\"\ndirection = [1.0, 0.0, 0.0]\n",
        more.join("\n")
    )
}

/// The steepest face of each cell: the angle in degrees between the face normal and the way across the face.
fn steepest(g: &FvGeometry) -> Vec<f64> {
    let mesh = &g.mesh;
    let mut worst = vec![0.0f64; mesh.n_cells()];
    for f in 0..g.n_internal {
        let (s, d) = (mesh.face_area_vectors()[f], g.delta[f]);
        let angle = vec3::norm(vec3::cross(d, s)).atan2(vec3::dot(d, s)).to_degrees();
        for c in [mesh.owner()[f], mesh.neighbour()[f]] {
            worst[c] = worst[c].max(angle);
        }
    }
    worst
}

/// The indices of `v`, the largest value first.
fn descending(v: &[f64]) -> Vec<usize> {
    let mut i: Vec<usize> = (0..v.len()).collect();
    i.sort_by(|a, b| v[*b].total_cmp(&v[*a]));
    i
}

/// The least-squares gradient of the kernel (weights `1/d^2`), fitted to every cell that shares a point with the cell and to
/// its own boundary faces: per cell the sources (cells, then boundary faces) and their coefficients.
fn vertex_fit(g: &FvGeometry) -> Vec<Vec<(usize, Vec3)>> {
    let mesh = &g.mesh;
    let nc = mesh.n_cells();
    let mut at_point: Vec<Vec<usize>> = vec![Vec::new(); mesh.n_points()];
    let mut points_of: Vec<Vec<usize>> = vec![Vec::new(); nc];
    for f in 0..mesh.n_faces() {
        let mut sides = vec![mesh.owner()[f]];
        if f < g.n_internal {
            sides.push(mesh.neighbour()[f]);
        }
        for c in sides {
            for &p in mesh.face_points(f) {
                at_point[p].push(c);
                points_of[c].push(p);
            }
        }
    }
    (0..nc)
        .map(|c| {
            let mut near: Vec<usize> = points_of[c].iter().flat_map(|&p| at_point[p].iter().copied()).collect();
            near.sort_unstable();
            near.dedup();
            let x = mesh.cell_centres()[c];
            let mut from: Vec<(usize, Vec3)> = (near.into_iter().filter(|&o| o != c))
                .map(|o| (o, vec3::sub(mesh.cell_centres()[o], x)))
                .collect();
            for &f in mesh.cell_faces(c) {
                if f >= g.n_internal && !g.empty[f] {
                    from.push((nc + f - g.n_internal, g.delta[f]));
                }
            }
            let mut m = [[0.0; 3]; 3];
            for (_, d) in &from {
                let w = 1.0 / vec3::dot(*d, *d);
                for i in 0..3 {
                    for j in 0..3 {
                        m[i][j] += w * d[i] * d[j];
                    }
                }
            }
            // the rows of the inverse of the symmetric matrix
            let (a, b, e) = (
                vec3::cross(m[1], m[2]),
                vec3::cross(m[2], m[0]),
                vec3::cross(m[0], m[1]),
            );
            let det = vec3::dot(m[0], a);
            (from.into_iter())
                .map(|(s, d)| {
                    let w = 1.0 / (vec3::dot(d, d) * det);
                    (s, [w * vec3::dot(a, d), w * vec3::dot(b, d), w * vec3::dot(e, d)])
                })
                .collect()
        })
        .collect()
}

fn vertex_gradient(fit: &[Vec<(usize, Vec3)>], cells: &[f64], bvals: &[f64], out: &mut [Vec3]) {
    let nc = cells.len();
    for (c, g) in out.iter_mut().enumerate() {
        *g = [0.0; 3];
        for &(s, w) in &fit[c] {
            let v = if s < nc { cells[s] } else { bvals[s - nc] };
            vec3::axpy(g, v - cells[c], w);
        }
    }
}

/// The hook of an arm on the gradient that the convection uses.
fn hook(part: &str, g: &Arc<FvGeometry>) -> Option<ConvGradientHook> {
    match part {
        "vertex" => {
            let fit = vertex_fit(g);
            Some(Box::new(move |_, cells, bvals, v| {
                vertex_gradient(&fit, cells, bvals, v)
            }))
        }
        // ADR 1670 amendment 4: the limiter with its bounds from the point neighbours, on the gradient of the key
        "point_bounds" => {
            let g = g.clone();
            Some(Box::new(move |_, cells, bvals, v| {
                let fit = g.point_fit.as_ref().unwrap();
                v.copy_from_slice(&fit.gradient(&g, cells, bvals, &[]));
                let mesh = &g.mesh;
                for (c, v) in v.iter_mut().enumerate() {
                    let near = fit.of(c).iter().map(|&o| cells[o as usize]);
                    let walls = mesh.cell_faces(c).iter().filter(|&&f| f >= g.n_internal);
                    let (lo, hi) = (near.chain(walls.map(|&f| bvals[f - g.n_internal])))
                        .fold((cells[c], cells[c]), |(l, h), x| (l.min(x), h.max(x)));
                    let bound = |&f: &usize| {
                        let d = vec3::dot(*v, vec3::sub(mesh.face_centres()[f], mesh.cell_centres()[c]));
                        let room = if d > 0.0 { hi - cells[c] } else { lo - cells[c] };
                        if d == 0.0 {
                            1.0
                        } else {
                            (room / d).min(1.0)
                        }
                    };
                    let psi = mesh.cell_faces(c).iter().map(bound).fold(1.0, f64::min);
                    *v = vec3::scale(*v, psi);
                }
            }))
        }
        "node" => {
            let (stencil, g) = (NodeStencil::new(g), g.clone());
            Some(Box::new(move |_, cells, bvals, v| {
                v.copy_from_slice(&node_green_gauss(&g, &stencil, cells, bvals));
            }))
        }
        "worst_cells" => {
            let mut worst = descending(&steepest(g));
            worst.truncate(worst.len() / 100);
            Some(Box::new(move |_, _, _, v| {
                for &c in &worst {
                    v[c] = [0.0; 3];
                }
            }))
        }
        _ => None,
    }
}

fn largest(v: &[f64]) -> f64 {
    v.iter().copied().fold(0.0, f64::max)
}

fn run(name: &str, budget: f64) {
    let (mesh, arm) = name.split_once(':').expect("<mesh>:<arm>");
    let dir = std::env::var("F1570_MESHES").expect("F1570_MESHES names the folder of the meshes");
    let file = std::path::Path::new(&dir).join(format!("{mesh}.msh"));
    let case = Case::parse_toml(&case_text(&file.to_string_lossy(), arm)).unwrap();
    let mut sim = Simulation::new(&case).unwrap_or_else(|e| panic!("{name}: {e:?}"));
    let g = sim.geom.clone();
    let steep = steepest(&g);
    for part in arm.split('+') {
        if let Some(h) = hook(part, &g) {
            sim.simple_solver_mut().unwrap().conv_gradient_hook = Some(h);
        }
        if part == "lag_half" {
            sim.simple_solver_mut()
                .unwrap()
                .deferred_correction_relaxation_test_only = Some(0.5);
        }
        if part == "implicit" {
            sim.simple_solver_mut().unwrap().implicit_non_orth_pressure = true;
        }
    }
    let n = g.mesh.n_cells();
    println!(
        "F1570 {name} start: {n} cells, steepest face {:.1} degrees, {} bytes of the fit per cell",
        largest(&steep),
        g.point_fit.as_ref().map_or(0, |f| f.bytes() / n)
    );
    let in_time = arm.starts_with("time");
    let cap = match arm {
        _ if std::env::var("F1570_CAP").is_ok() && !in_time => std::env::var("F1570_CAP").unwrap().parse().unwrap(),
        "base" => CAP_BASE,
        _ if in_time => usize::MAX,
        _ => CAP,
    };
    let clock = Instant::now();
    let (mut res, mut drag): (Vec<f64>, Vec<(f64, f64)>) = (Vec::new(), Vec::new());
    let mut change = vec![[0.0; 3]; n];
    let mut end = "cap";
    for it in 1..=cap {
        let before = sim.velocity().values.clone();
        let st = sim.step();
        let now: Vec<Vec3> = (sim.velocity().values.iter().zip(&before))
            .map(|(a, b)| vec3::sub(*a, *b))
            .collect();
        res.push(st.res_u.max(st.res_p));
        let d = sim.monitors.last("drag").unwrap_or(f64::NAN);
        drag.push((st.time, d));
        if it <= 10 || it % 50 == 0 || (it % 50 == 1 && it > 300) {
            let size: Vec<f64> = now.iter().map(|v| vec3::dot(*v, *v)).collect();
            let order = descending(&size);
            let share = order[..n / 100].iter().map(|&c| size[c]).sum::<f64>() / size.iter().sum::<f64>();
            let turned = now.iter().zip(&change).map(|(a, b)| vec3::dot(*a, *b)).sum::<f64>()
                / (size.iter().sum::<f64>() * change.iter().map(|v| vec3::dot(*v, *v)).sum::<f64>()).sqrt();
            let (c, x) = (order[0], g.mesh.cell_centres()[order[0]]);
            println!(
                "F1570 {name} it {it} t {:.2} res_u {:.3e} res_p {:.3e} cont {:.3e} cd {:.5} du {:.3e} cell {c} at ({:.3}, {:.3}, {:.3}) \
                 steepest {:.1} share1pct {share:.3} turn {turned:+.2} ({:.0} s)",
                st.time, st.res_u, st.res_p, st.continuity, d / DYNAMIC_AREA, size[c].sqrt(), x[0], x[1], x[2], steep[c],
                clock.elapsed().as_secs_f64()
            );
        }
        change = now;
        if !st.res_u.is_finite() || !st.continuity.is_finite() || sim.steady_divergence().is_some() || sim.diverged() {
            end = "diverged";
            break;
        }
        if st.converged || (in_time && st.done) {
            end = if in_time { "end time" } else { "converged" };
            break;
        }
        if clock.elapsed().as_secs_f64() > budget {
            end = "out of time";
            break;
        }
    }
    let k = res.len();
    let last = drag[k - 1];
    let reading = if in_time {
        let late: Vec<f64> = drag.iter().filter(|d| d.0 > last.0 - 5.0).map(|d| d.1).collect();
        let (lo, hi) = late
            .iter()
            .fold((f64::MAX, f64::MIN), |(l, h), &v| (l.min(v), h.max(v)));
        let mean = late.iter().sum::<f64>() / late.len() as f64;
        let moves = (hi - lo) / mean;
        let word = match end {
            "end time" if moves < 0.005 => "rests",
            "end time" => "moves",
            _ => "not readable",
        };
        format!("{word}: the drag moves by {:.4} percent over the last 5", 100.0 * moves)
    } else {
        // ADR 1670: the largest residual of the last 100 iterations against that of iterations 301 to 400
        let ratio = if k > 500 {
            largest(&res[k - 100..]) / largest(&res[300..400])
        } else {
            f64::NAN
        };
        let word = match end {
            "converged" => "settled",
            "diverged" => "not settling",
            _ if k <= 500 => "not readable",
            _ if ratio <= 0.1 => "falling",
            _ => "not settling",
        };
        format!("{word}: ratio {ratio:.3e}")
    };
    println!(
        "F1570 {name} RESULT {reading}; end {end} at {k}, t {:.2}, residual {:.3e}, cd {:.5}, {:.0} s",
        last.0,
        res[k - 1],
        last.1 / DYNAMIC_AREA,
        clock.elapsed().as_secs_f64()
    );
    // ADR 1670 amendment 5: does the scheme overshoot
    let range = |v: &[f64]| (v.iter()).fold((f64::MAX, f64::MIN), |(l, h), &x| (l.min(x), h.max(x)));
    let speeds: Vec<f64> = sim.velocity().values.iter().map(|v| vec3::norm(*v)).collect();
    let (slow, fast) = range(&speeds);
    let place = g.mesh.cell_centres()[descending(&speeds)[0]];
    let least = |field: &str| sim.field(field).map_or(f64::NAN, |v| range(&v).0);
    println!(
        "F1570 {name} RESULT range: speed {slow:.4e} to {fast:.5} at {place:.3?}, least k {:.4e}, least omega {:.4e}",
        least("k"),
        least("omega")
    );
}

#[test]
#[ignore = "ADR 1670: the study, one arm on one mesh (minutes each); needs the meshes of tetrahedra_f1570/"]
fn arms() {
    let budget = std::env::var("F1570_BUDGET").map_or(f64::INFINITY, |s| s.parse().unwrap());
    for name in std::env::var("F1570_ARMS")
        .expect("F1570_ARMS names the arms")
        .split_whitespace()
    {
        run(name, budget);
    }
}

/// The hand-made fit of the arm `vertex` gives the gradient of a linear field to rounding, on a small box, boundary values
/// included: a control that is wrong would say nothing.
#[test]
fn the_fit_of_the_control_is_exact_for_a_linear_field() {
    let mesh = rcfd_mesh::gen::box_mesh([4, 3, 3], [2.0, 1.0, 1.5], [rcfd_mesh::gen::Grading::Uniform; 3]).unwrap();
    let g = FvGeometry::new(Arc::new(mesh)).unwrap();
    let slope = [0.3, -1.7, 2.1];
    let at = |x: Vec3| 0.4 + vec3::dot(slope, x);
    let cells: Vec<f64> = g.mesh.cell_centres().iter().map(|&x| at(x)).collect();
    let bvals: Vec<f64> = g.mesh.face_centres()[g.n_internal..].iter().map(|&x| at(x)).collect();
    let mut out = vec![[0.0; 3]; cells.len()];
    vertex_gradient(&vertex_fit(&g), &cells, &bvals, &mut out);
    for v in out {
        assert!(vec3::norm(vec3::sub(v, slope)) < 1e-12, "{v:?}");
    }
}

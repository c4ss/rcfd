//! ADR 1541 (F-1420): the case key `turbulence.sa.wall_switch`. K1: at its default a case keeps its hash, its text and every bit
//! of its fields; `blend` reaches the model; a case whose model does not read it is refused at the key. A1 and A2, ignored: the
//! NACA 0012 at 15 degrees (SA-a15 of ADR 0760, with and without `destruction = "newton"`), which stalls with the default (ADR
//! 1530). They need the mesh of `python scripts/w49d_aoa_sweep_fixed.py mesh <rcfd> <work>`; `F1420_MESH_DIR` names the folder
//! that holds `M1w-far500`.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;

const KEY: &str = "turbulence.sa.wall_switch";

/// A steady channel with SA; `sa` is the text after `[turbulence]`.
fn channel_text(model: &str, sa: &str, iterations: usize) -> String {
    format!(
        r#"[mesh]
generator = "box_2d"
nx = 12
ny = 16
lx = 4.0
ly = 1.0
[physics]
nu = 1e-4
[initial]
velocity = [1.0, 0.0, 0.0]
[boundaries.xmin]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]
turbulence = "inlet"
[boundaries.xmax]
velocity = "zero_gradient"
pressure = "fixed"
[boundaries.ymin]
velocity = "fixed"
turbulence = "wall"
[boundaries.ymax]
velocity = "fixed"
turbulence = "wall"
[solver]
algorithm = "simplec"
max_iterations = {iterations}
tolerance_u = 1e-11
tolerance_p = 1e-11
[turbulence]
model = "{model}"
{sa}"#
    )
}

fn channel(model: &str, sa: &str, iterations: usize) -> Case {
    Case::parse_toml(&channel_text(model, sa, iterations)).unwrap_or_else(|e| panic!("{e:?}"))
}

/// The text of `[turbulence.sa]` with the switch `value` (none if empty) and `more`.
fn sa(value: &str, more: &str) -> String {
    let key = if value.is_empty() {
        String::new()
    } else {
        format!("wall_switch = \"{value}\"\n")
    };
    format!("[turbulence.sa]\n{key}{more}")
}

fn nutilda_bits(value: &str) -> Vec<u64> {
    let case = channel("spalart_allmaras", &sa(value, ""), 20);
    assert!(case.semantic_errors().is_empty(), "{:?}", case.semantic_errors());
    let mut s = Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}"));
    s.run(20);
    s.field("nuTilda").unwrap().iter().map(|x| x.to_bits()).collect()
}

#[test]
fn k1_hash_and_text_at_the_default() {
    let of = |v: &str| channel("spalart_allmaras", &sa(v, ""), 5);
    let (none, step, blend) = (of(""), of("step"), of("blend"));
    assert_eq!(none.tree.content_hash(), step.tree.content_hash());
    assert_eq!(none.to_toml(), step.to_toml());
    assert!(!none.to_toml().contains("wall_switch"));
    assert_ne!(none.tree.content_hash(), blend.tree.content_hash());
    let read = Case::parse_toml(&blend.to_toml()).unwrap();
    assert_eq!(read.tree.get(KEY).unwrap(), serde_json::json!("blend"));
}

#[test]
fn k1_the_key_reaches_the_model() {
    let none = nutilda_bits("");
    assert!(none == nutilda_bits("step"));
    assert!(none != nutilda_bits("blend"), "blend changes nothing");
}

#[test]
fn k1_a_case_that_does_not_read_it_is_refused() {
    let errors =
        |model: &str, value: &str, more: &str| match Case::parse_toml(&channel_text(model, &sa(value, more), 5)) {
            Ok(case) => format!("{:?}", case.semantic_errors()),
            Err(e) => format!("{e:?}"),
        };
    for (model, more) in [
        ("k_epsilon", ""),
        ("laminar", ""),
        ("spalart_allmaras", "wall_mode = \"resolved\"\n"),
        ("spalart_allmaras", "wall_mode = \"auto_sa_law\"\n"),
    ] {
        let (blend, step) = (errors(model, "blend", more), errors(model, "step", more));
        assert!(blend.contains(KEY), "{model} {more}: {blend}");
        assert!(!step.contains(KEY), "{model} {more}: {step}");
    }
    assert!(!errors("spalart_allmaras", "blend", "").contains(KEY));
}

/// The text of SA-a15 with `blend`, with or without `newton`; the mesh from `F1420_MESH_DIR`.
fn aerofoil_case(newton: bool, more: &str) -> Case {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/investigations/f1384-sa-destruction/cases/D-NW-a15.toml"
    );
    let dir = std::env::var("F1420_MESH_DIR")
        .expect("F1420_MESH_DIR")
        .replace('\\', "/");
    let key = "sa.destruction = \"newton\"";
    let text = std::fs::read_to_string(path).unwrap();
    assert!(text.contains(key));
    let own = if newton { key } else { "" };
    let text = text
        .replace("../meshes/M1w-far500", &format!("{dir}/M1w-far500"))
        .replace(key, &format!("{own}\nsa.wall_switch = \"blend\"\n{more}"));
    Case::parse_toml(&text).unwrap_or_else(|e| panic!("{e:?}"))
}

/// Runs at most 8000 iterations, a line every 1000; the effective lift coefficient at the end.
fn run(label: &str, s: &mut Simulation) -> f64 {
    for _ in 0..8 {
        s.run(1000);
        let last = |n: &str| s.monitors.get(n).and_then(|m| m.y.last().copied()).unwrap_or(f64::NAN);
        println!(
            "[{label}] iteration {}: res_u {:.2e} res_p {:.2e} res_nut {:.2e}, converged {}",
            s.iteration(),
            last("res_u"),
            last("res_p"),
            last("res_nut"),
            s.is_converged()
        );
        if s.is_converged() {
            break;
        }
    }
    let of = |n: &str| s.step_report_values().into_iter().find(|v| v.0 == n).unwrap().1;
    let cl = of("cl_eff");
    println!(
        "[{label}] cl_eff {cl:.9} ({:+.2e} on 1.4932), cd_eff {:.9}",
        cl - 1.4932,
        of("cd_eff")
    );
    cl
}

/// A1 and A2: the aerofoil at 15 degrees with `blend`, at most 8000 iterations.
fn aerofoil(label: &str, newton: bool) {
    let mut s = Simulation::new(&aerofoil_case(newton, "")).unwrap_or_else(|e| panic!("{e:?}"));
    let cl = run(label, &mut s);
    let y_plus = s.turbulence_model_mut().unwrap().y_plus_faces();
    let band = y_plus.iter().filter(|y| (5.0..30.0).contains(*y)).count();
    println!("[{label}] wall faces {}, with y+ in the band {band}", y_plus.len());
    assert!((cl - 1.4932).abs() <= 1e-3, "{label}: cl_eff {cl}");
    assert!(s.is_converged() && s.iteration() <= 8000, "{label}: not converged");
}

#[test]
#[ignore = "ADR 1541 A1 known miss: with destruction = lagged the nuTilde residual stays at 3.0e-3; newton converges (A2)"]
fn a1_aerofoil_at_15_degrees_known_miss() {
    aerofoil("A1", false);
}

#[test]
#[ignore = "heavy: 32768 cells, needs F1420_MESH_DIR (ADR 1541, A2)"]
fn a2_aerofoil_at_15_degrees_newton() {
    aerofoil("A2", true);
}

/// The cell with the largest change of the eddy viscosity over the next `n` iterations, printed.
fn watch(label: &str, s: &mut Simulation, n: usize) {
    let nu = 1.0 / 6e6;
    let owner: Vec<usize> = s.geom.mesh.owner().to_vec();
    let faces = s.turbulence_model_mut().unwrap().wall_faces();
    let mut count = std::collections::BTreeMap::<usize, usize>::new();
    let mut y_plus: Vec<Vec<f64>> = Vec::new();
    let mut changes = Vec::new();
    let mut old = s.turbulence_model_mut().unwrap().nut().to_vec();
    for _ in 0..n {
        s.step();
        let m = s.turbulence_model_mut().unwrap();
        let new = m.nut().to_vec();
        let (c, d) = (new.iter().zip(&old))
            .map(|(a, b)| (a - b).abs() / (b + nu))
            .enumerate()
            .fold((0, 0.0), |a, b| if b.1 > a.1 { b } else { a });
        *count.entry(c).or_default() += 1;
        changes.push(d);
        y_plus.push(m.y_plus_faces());
        old = new;
    }
    let (&cell, &k) = count.iter().max_by_key(|(_, k)| **k).unwrap();
    let last: Vec<String> = changes.iter().rev().take(8).rev().map(|d| format!("{d:.4e}")).collect();
    println!(
        "[{label}] cell {cell} at {:?}, share {:.3}, nut/nu {:.4}, last changes {}",
        s.geom.mesh.cell_centres()[cell],
        k as f64 / n as f64,
        old[cell] / nu,
        last.join(" ")
    );
    match faces.iter().position(|&f| owner[f] == cell) {
        None => println!("[{label}] not a wall cell"),
        Some(i) => {
            let r = (y_plus.iter()).fold((f64::MAX, f64::MIN), |r, y| (r.0.min(y[i]), r.1.max(y[i])));
            let w = rcfd_turb::sa_blend_weight(&Default::default(), r.0, 5.0);
            println!("[{label}] wall cell, y+ {:.6} to {:.6}, weight {w:.4}", r.0, r.1);
        }
    }
    let crossed =
        |y: f64| (0..faces.len()).any(|i| y_plus.iter().any(|v| v[i] > y) && y_plus.iter().any(|v| v[i] <= y));
    println!(
        "[{label}] a wall cell crosses y+ 5: {}, 30: {}",
        crossed(5.0),
        crossed(30.0)
    );
}

/// D1 to D3 (reported): why A1 does not converge.
#[test]
#[ignore = "heavy printed record of ADR 1541, amendment 3 (needs F1420_MESH_DIR)"]
fn d1_d2_d3_why_the_lagged_run_stalls() {
    std::thread::scope(|t| {
        t.spawn(|| {
            let mut s = Simulation::new(&aerofoil_case(false, "")).unwrap_or_else(|e| panic!("{e:?}"));
            s.run(2000);
            watch("D1", &mut s, 400);
        });
        t.spawn(|| {
            let case = aerofoil_case(false, "relax = 0.35");
            let mut s = Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}"));
            run("D2", &mut s);
        });
        t.spawn(|| {
            let mut s = Simulation::new(&aerofoil_case(true, "")).unwrap_or_else(|e| panic!("{e:?}"));
            run("D3 newton", &mut s);
            s.reconfigure_turbulence(&aerofoil_case(false, ""))
                .unwrap_or_else(|e| panic!("{e:?}"));
            watch("D3 lagged, first 1600", &mut s, 1600);
            watch("D3 lagged, last 400", &mut s, 400);
        });
    });
}

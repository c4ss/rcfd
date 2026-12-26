// ADR 1600: the record of this file, the primary ADR of its tests.
//! F-1436 (ADR 1600): a run that continues from a restart file has the bits of the uninterrupted one, also where the viscosity is
//! computed from the boundary values of the last iteration before the conditions are set anew.

mod f1317;

use f1317::{channel, rotating, simplec, NU, P_OUT, TOTAL, V_IN};
use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_core::hash::fnv64;
use rcfd_io::container::Container;
use rcfd_post::remap::RemapMethod;
use std::path::{Path, PathBuf};

const KE: &str = "[turbulence]\nmodel = \"k_epsilon\"\nwall_function = \"non_equilibrium\"\nk_initial = 0.01\nepsilon_initial = 0.01\n";
const SST: &str = "[turbulence]\nmodel = \"k_omega_sst\"\nk_initial = 0.01\nomega_initial = 10.0\n";
const KE_IN: &str = "turbulence_spec = \"values\"\nk_value = 0.01\nepsilon_value = 0.01";
const SST_IN: &str = "turbulence_spec = \"values\"\nk_value = 0.01\nomega_value = 10.0";
const LAW: &str = "[rheology]\nmodel = \"power_law\"\nconsistency_index = 0.1\npower_index = 0.6\nmax_viscosity = 100.0\nmin_viscosity = 1e-4\n";

/// A case, and the sections of its file that are new with ADR 1600.
type Row = (&'static str, String, &'static [&'static str]);

fn pressure_outlet(more: &str) -> String {
    format!("bc_kind = \"pressure_outlet\"\nbc_pressure = 0.0\n{more}")
}

/// A box with the conditions of its left, right, lower and upper side.
fn square(sides: [&str; 4]) -> String {
    let [a, b, c, d] = sides;
    format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = 12\nny = 12\nlx = 1.0\nly = 1.0\n[physics]\nrho = 1.0\nnu = 0.01\n[boundaries.xmin]\n{a}\n\
         [boundaries.xmax]\n{b}\n[boundaries.ymin]\n{c}\n[boundaries.ymax]\n{d}\n[solver]\n{}\n{SST}",
        simplec()
    )
}

fn e1() -> Vec<Row> {
    let nu = "nu = 1e-4";
    let vent = "bc_kind = \"vent\"\nloss_coefficient = 0.5";
    vec![
        (
            "E1 vent",
            channel(&format!("{V_IN}\n{KE_IN}"), vent, nu, &simplec(), KE),
            &[],
        ),
        (
            "E1 total pressure",
            channel(&format!("{TOTAL}\n{KE_IN}"), P_OUT, nu, &simplec(), KE),
            &[],
        ),
    ]
}

fn e2_e3() -> Vec<Row> {
    let nu = "nu = 1e-3";
    let out = "bc_kind = \"outflow\"";
    let inlet = format!("{V_IN}\n{SST_IN}");
    let drive = format!("{P_OUT}\npressure_value = -2.0");
    let back = format!("{}{SST_IN}", pressure_outlet("backflow_direction = \"normal\"\n"));
    let feed =
        format!("bc_kind = \"mass_flow\"\nmass_flow_source_patch = \"xmax\"\nmass_flow_fraction = 0.3\n{SST_IN}");
    let wall = "velocity = \"fixed\"";
    let lid = format!("velocity = \"fixed\"\nvelocity_value = [-3.0, 0.0, 0.0]\n{SST_IN}");
    let no_return = pressure_outlet("prevent_reverse_flow = true");
    vec![
        (
            "E2 outflow, sst",
            channel(&inlet, out, nu, &simplec(), SST),
            &["bc.outlet.u"],
        ),
        (
            "E2 outflow, power law",
            channel(V_IN, out, NU, &simplec(), LAW),
            &["bc.outlet.u"],
        ),
        (
            "E3 mass flow from a source",
            square([&inlet, P_OUT, wall, &feed]),
            &["bc.ymax.u"],
        ),
        (
            "E3 normal backflow",
            channel(&back, &drive, nu, &simplec(), SST),
            &["bc.inlet.mask"],
        ),
        (
            "E3 no reverse flow",
            square([&inlet, &no_return, wall, &lid]),
            &["bc.xmax.mask"],
        ),
    ]
}

fn e4() -> Vec<Row> {
    let nu = "nu = 1e-3";
    let inlet = format!("{V_IN}\n{KE_IN}");
    let drive = format!("{P_OUT}\npressure_value = -2.0");
    let total = format!("{}{KE_IN}", pressure_outlet("backflow_pressure = \"total\"\n"));
    let average = pressure_outlet("pressure_average = \"area\"");
    let axial = "velocity_value = [0.0, 0.0, 1.0]";
    let turning = rotating(&simplec(), KE).replace(axial, &format!("{axial}\n{KE_IN}"));
    vec![
        (
            "E4 area average",
            channel(&inlet, &average, nu, &simplec(), KE),
            &["bc.outlet.pb"],
        ),
        (
            "E4 total backflow",
            channel(&total, &drive, "nu = 1e-4", &simplec(), KE),
            &["bc.inlet.pb"],
        ),
        ("E4 rotating frame", turning, &["lagged.body_cells"]),
    ]
}

fn sim(t: &str) -> Simulation {
    let c = Case::parse_toml(t).unwrap_or_else(|e| panic!("{e:?}\n{t}"));
    Simulation::new(&c).unwrap_or_else(|e| panic!("{e:?}\n{t}"))
}

fn tmp(tag: &str) -> PathBuf {
    let tag: String = tag.chars().filter(char::is_ascii_alphanumeric).collect();
    let d = std::env::temp_dir().join(format!("rcfd_adr1600_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn steps(s: &mut Simulation, n: usize) {
    for _ in 0..n {
        s.step();
        assert!(s.failure().is_none(), "{:?}", s.failure());
    }
}

/// Velocity, pressure, turbulence and flux.
fn state(s: &Simulation) -> Vec<Vec<f64>> {
    let names = ["ux", "uy", "uz", "p", "k", "epsilon", "omega", "nut"];
    let fields = names.iter().filter_map(|n| s.field(n).ok());
    fields.chain([s.flux().to_vec()]).collect()
}

/// The largest difference of an array over its largest value, over all arrays; above 0 unless every bit is equal.
fn apart(a: &[Vec<f64>], b: &[Vec<f64>]) -> f64 {
    assert_eq!(a.len(), b.len());
    let of = |x: &Vec<f64>, y: &Vec<f64>| {
        assert_eq!(x.len(), y.len());
        if x.iter().zip(y).all(|(p, q)| p.to_bits() == q.to_bits()) {
            return 0.0;
        }
        let top = x.iter().fold(1e-300_f64, |m, v| m.max(v.abs()));
        let d = x.iter().zip(y).fold(0.0_f64, |m, (p, q)| m.max((p - q).abs()));
        (d / top).max(f64::MIN_POSITIVE)
    };
    a.iter().zip(b).map(|(x, y)| of(x, y)).fold(0.0, f64::max)
}

fn digest(s: &Simulation) -> u64 {
    let bytes: Vec<u8> = state(s)
        .iter()
        .flatten()
        .flat_map(|v| v.to_bits().to_le_bytes())
        .collect();
    fnv64(&bytes)
}

fn loaded(t: &str, file: &Path) -> Simulation {
    let mut s = sim(t);
    let r = s.restart_from(file, RemapMethod::Gradient, None).unwrap();
    assert_eq!(r["restart"], "exact", "{r}");
    s
}

/// Rows E and S: the continued run against the uninterrupted one after 1 and after 12 iterations.
fn equal_bits(rows: &[Row]) {
    let mut bad = Vec::new();
    for (id, t, new) in rows {
        let dir = tmp(id);
        let [file, again] = ["r", "again"].map(|n| dir.join(format!("{n}.rcfd")));
        let mut a = sim(t);
        steps(&mut a, 12);
        a.save_restart(&file).unwrap_or_else(|e| panic!("{id}: {e}"));
        let c = Container::read_file(&file).unwrap();
        let mut b = loaded(t, &file);
        b.save_restart(&again).unwrap();
        let same_file = std::fs::read(&file).unwrap() == std::fs::read(&again).unwrap();
        let d = [1, 11].map(|n| {
            steps(&mut a, n);
            steps(&mut b, n);
            apart(&state(&a), &state(&b))
        });
        println!("{id}: continued against uninterrupted after 1 iteration {:.3e}, after 12 {:.3e}; file saved again equal: {same_file}", d[0], d[1]);
        let held = new.iter().all(|n| c.get(n).is_some_and(|v| !v.is_empty()));
        if d != [0.0; 2] || !same_file || !held {
            bad.push(*id);
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }
    assert!(bad.is_empty(), "{bad:?}");
}

#[test]
fn e1_the_non_equilibrium_wall_function() {
    equal_bits(&e1());
}

#[test]
fn e2_e3_boundary_velocities_that_follow_the_flow() {
    equal_bits(&e2_e3());
}

#[test]
fn e4_the_other_values_that_the_wall_function_reads() {
    equal_bits(&e4());
}

/// Rows L and O. A file without the new sections, as an older rcfd writes it, is continued as before, with a warning.
#[test]
fn l_o_a_file_without_the_new_sections() {
    let mut bad = Vec::new();
    for (id, t, new) in e2_e3().iter().chain(&e4()) {
        let dir = tmp(&format!("old {id}"));
        let file = dir.join("r.rcfd");
        let mut a = sim(t);
        steps(&mut a, 12);
        a.save_restart(&file).unwrap();
        let c = Container::read_file(&file).unwrap();
        let mut old = Container::new();
        for n in c.names().into_iter().filter(|n| !new.contains(n)) {
            old.put(n, c.get(n).unwrap().to_vec());
        }
        old.write_file(&file).unwrap();
        let mut b = loaded(t, &file);
        let lacks = sim(t).restart_lacks(&file).unwrap();
        steps(&mut a, 1);
        steps(&mut b, 1);
        let (one, d1) = (apart(&state(&a), &state(&b)), digest(&b));
        steps(&mut b, 11);
        println!("O {id}: {d1:#018x} {:#018x}", digest(&b));
        println!("L {id}: {one:.3e}; lacks {lacks:?}");
        if one == 0.0 || lacks.len() != 1 {
            bad.push(*id);
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }
    assert!(bad.is_empty(), "{bad:?}");
}

//! F-1490 probe, not for the main branch. One case by the environment: F1490_CASE = "<ring|sector>-<pimple|piso>-<control>".
#[path = "f1452/mod.rs"]
mod f1452;
use f1452::{change, piso, text, SST};
use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;

const RATE: &str = "velocity = \"moving_wall\"\nwall_rotation_rate = 1.0\nwall_velocity_projection = \"tangential\"";

#[test]
fn probe() {
    let id = std::env::var("F1490_CASE").unwrap();
    let part: Vec<&str> = id.split('-').collect();
    let (sector, control) = (part[0] == "sector", part[2]);
    let mut t = text(sector) + SST;
    let (mut mesh, mut time) = (1usize, 1usize);
    let mut levels = Vec::new();
    // part[1]: pimple, piso (bdf2) or euler (pimple with Euler)
    if part[1] == "piso" {
        t = piso(&t);
    }
    if part[1] != "euler" {
        t = change(&t, "time_scheme = \"euler\"", "time_scheme = \"bdf2\"");
    }
    let rest = |t: &str, w: &str| {
        let a = format!("[boundaries.{w}]\nvelocity = \"fixed\"");
        change(t, &a, &format!("{a}\nturbulence = \"zero_gradient\""))
    };
    for one in control.split('+') {
        match one {
            c if c.starts_with("dt") => time = c[2..].parse().unwrap(),
            c if c.starts_with("mesh") => mesh = c[4..].parse().unwrap(),
            c if c.starts_with("both") => (mesh, time) = (c[4..].parse().unwrap(), c[4..].parse().unwrap()),
            "B1" => t = change(&t, "wall_omega = \"automatic\"", "wall_omega = \"low_re\""),
            "B2" | "B3" => {
                t = change(&t, "[mesh.sliding]\nangular_velocity = 1.0\n", "");
                t = change(
                    &t,
                    "[boundaries.inner]\nvelocity = \"fixed\"",
                    &format!("[boundaries.inner]\n{RATE}"),
                );
                if one == "B3" {
                    let a = if sector { "annulus_3d_sector" } else { "annulus_3d" };
                    t = change(&t, &format!("{a}_cylindrical_interface"), a);
                    t = change(&t, if sector { "nx_right = 7\n" } else { "nx_right = 40\n" }, "");
                    t = change(&t, "ny = 4\nny_right = 4", "ny = 8");
                    t = change(&t, "nz_right = 1\n", "");
                    t = change(&t, "r_interface = 1.5\n", "");
                }
            }
            "B4" => t = rest(&t, "outer"),
            "B4i" => t = rest(&t, "inner"),
            "O" => t = change(&t, "n_outer = 2", "n_outer = 10"),
            "one" => t = change(&t, "n_outer = 2", "n_outer = 1"),
            "N3" => t = change(&t, "time_scheme = \"bdf2\"", "time_scheme = \"bdf2_bounded\""),
            "base" => {}
            "eul" => t = change(&t, "time_scheme = \"bdf2\"", "time_scheme = \"euler\""),
            c if c.len() == 2 && (c.starts_with('w') || c.starts_with('k')) => levels.push(c),
            "key" => t += "wall_omega_production = \"bounded\"\n",
            "C1" | "C2" | "C3" | "C4" | "N1" | "N2" | "N4" => std::env::set_var("F1486_SWITCH", one),
            other => panic!("{other}"),
        }
    }
    if mesh > 1 {
        let n = if sector { 8 } else { 48 };
        if t.contains("nx_right") {
            let m = if sector { 7 } else { 40 };
            t = change(
                &t,
                &format!("nx = {n}\nnx_right = {m}"),
                &format!("nx = {}\nnx_right = {}", n * mesh, m * mesh),
            );
            t = change(
                &t,
                "ny = 4\nny_right = 4",
                &format!("ny = {0}\nny_right = {0}", 4 * mesh),
            );
        } else {
            t = change(
                &t,
                &format!("nx = {n}\nny = 8"),
                &format!("nx = {}\nny = {}", n * mesh, 8 * mesh),
            );
        }
    }
    t = change(&t, "dt = 0.1553", &format!("dt = {}", 0.1553 / time as f64));
    std::env::set_var("F1490", levels.join(","));
    let case = Case::parse_toml(&t).unwrap_or_else(|e| panic!("REFUSED {id}: {e:?}"));
    let mut s = Simulation::new(&case).unwrap_or_else(|e| panic!("REFUSED {id}: {e:?}"));
    println!("R {id} cells {}", s.geom.n_cells());
    for n in 1..=20 * time {
        s.step();
        if let Some(f) = s.failure() {
            println!("R {id} failed at step {n}: {f:?}");
            break;
        }
    }
    println!("R {id} watch: {:?}", s.turbulence_runaway().map(|r| r.message()));
}

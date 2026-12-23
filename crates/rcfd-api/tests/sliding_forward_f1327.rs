//! F-1327 (ADR 1398 amendments 4 and 6): sectors and the planar slider that only move forwards, F1 to F6 and B3. The file compiles on the
//! program before F-1327 too, where some of these runs stopped; each run prints one line with its end and the bits of its result, so
//! that the two programs can be compared.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_mesh::gen::{annulus_3d_sector, Grading};
use rcfd_mesh::sliding_periodic::PeriodicSlidingInterface;
use std::f64::consts::FRAC_PI_3;

const FLOW: &str = "convection = \"central\"\nnon_orthogonal_correctors = 2\ncomponent_diagonal = \"corrected\"\n";

fn sector(sliding: &str, solver: &str, dt: f64, steps: usize) -> String {
    let wall = |n: &str, v: &str| format!("[boundaries.{n}]\nvelocity = \"{v}\"\n");
    format!(
        "[mesh]\ngenerator = \"annulus_3d_sector_cylindrical_interface\"\nsector_angle = 60.0\nnx = 24\nnx_right = 20\nny = 8\nny_right = 8\nnz = 1\nnz_right = 1\nr_in = 1.0\nr_interface = 1.5\nr_out = 2.0\nlz = 0.1\n[mesh.sliding]\n{sliding}[physics]\nnu = 0.01\n{}{}{}{}[solver]\nalgorithm = \"pimple\"\nn_outer = 3\n{solver}{FLOW}dt = {dt:?}\nend_time = {:?}\n",
        wall("inner", "fixed"),
        wall("outer", "fixed"),
        wall("zmin", "symmetry"),
        wall("zmax", "symmetry"),
        dt * steps as f64
    )
}

fn slider(dt: f64, steps: usize) -> String {
    format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = 20\nny = 16\nlx = 1.0\nly = 1.0\nperiodic_x = true\n[mesh.sliding]\n[mesh.sliding.planar]\nslide_velocity = 1.0\n[physics]\nnu = 0.01\n[boundaries.ymin]\nvelocity = \"fixed\"\n[boundaries.ymax]\nvelocity = \"fixed\"\n[solver]\nalgorithm = \"pimple\"\nn_outer = 3\n{FLOW}dt = {dt:?}\nend_time = {:?}\n",
        dt * steps as f64
    )
}

/// Runs the case to its end; whether it got there after `images` image changes or more.
fn ends(id: &str, what: &str, text: &str, images: f64) -> bool {
    let case = Case::parse_toml(text).unwrap_or_else(|d| panic!("{d:#?}\n{text}"));
    let mut s = Simulation::new(&case).unwrap_or_else(|d| panic!("{d:#?}\n{text}"));
    let run = std::panic::AssertUnwindSafe(|| {
        while !s.is_done() && s.failure().is_none() {
            s.step();
        }
    });
    let panicked = std::panic::catch_unwind(run).is_err();
    let seen = s.monitors.last("sliding_image").unwrap_or(0.0);
    let steps = s.pimple_solver().unwrap().history.len();
    let end = if panicked {
        "stopped by an index error".to_string()
    } else {
        s.failure().map_or("done".to_string(), |e| format!("stopped: {e}"))
    };
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let p = &s.pimple_solver().unwrap().p.values;
    for x in s.velocity().values.iter().flatten().chain(p).chain(s.flux()) {
        for b in x.to_bits().to_le_bytes() {
            h = (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
        }
    }
    println!("ROW|{id}|{what}|{end}|{steps} steps|{seen} images|{h:016x}");
    end == "done" && seen >= images
}

const BDF2: &str = "time_scheme = \"bdf2\"\n";
const EULER: &str = "time_scheme = \"euler\"\n";

#[test]
fn f1_f2_bdf2_forwards_over_image_changes() {
    let mut ok = true;
    for dt in [0.02, 0.017, 0.015, 0.013, 0.011] {
        let steps = (3.4 * FRAC_PI_3 / 2.0 / dt) as usize;
        let text = sector("angular_velocity = 2.0\n", BDF2, dt, steps);
        ok &= ends("F1", &format!("2 rad/s, step {dt}"), &text, 3.0);
    }
    // 1 rad/s and 1 rad/s^2: 3.4 pitches after 1.85 s
    let solved = "motion = \"rotor\"\n[motions.rotor]\nregion = \"rotor\"\naxis = [0.0, 0.0, 1.0]\nkind = \"solved\"\ninertia = 1e6\ninitial = { angular_velocity = 1.0 }\n[connectors.drive]\ntype = \"constant\"\na = \"rotor.rotation\"\nvalue = 1e6\n";
    for dt in [0.02, 0.013] {
        let text = sector(solved, BDF2, dt, (1.85 / dt) as usize);
        ok &= ends("F1", &format!("speeding up, step {dt}"), &text, 3.0);
    }
    let speed = 1.05 * FRAC_PI_3 / 0.02;
    let text = sector(&format!("angular_velocity = {speed:?}\n"), BDF2, 0.02, 4);
    ok &= ends("F2", "1.05 pitches a step", &text, 4.0);
    assert!(ok);
}

#[test]
fn f3_steps_that_land_on_a_whole_pitch() {
    let mut ok = true;
    for n in [20, 30, 60] {
        let text = sector("angular_velocity = 1.0\n", EULER, FRAC_PI_3 / n as f64, 2 * n + 2);
        ok &= ends("F3", &format!("{n} steps to a pitch"), &text, 2.0);
    }
    for dt in [0.05, 0.02] {
        let text = sector(
            "angular_velocity = 1.047197551\n",
            EULER,
            dt,
            (2.0 / dt).round() as usize + 2,
        );
        ok &= ends("F3", &format!("1.047197551 rad/s, step {dt}"), &text, 2.0);
    }
    for dt in [0.1, 0.05, 0.01] {
        ok &= ends(
            "F3",
            &format!("the slider, step {dt}"),
            &slider(dt, (2.0 / dt).round() as usize + 2),
            2.0,
        );
    }
    assert!(ok);
}

/// Recorded, no limit.
#[test]
fn f4_how_often_a_forward_run_meets_either_mesh() {
    let block = |n, a, b| annulus_3d_sector(n, 2, 1, a, b, 0.1, FRAC_PI_3, Grading::Uniform).unwrap();
    let pair = PeriodicSlidingInterface::sector(
        block(24, 1.0, 1.5),
        "outer",
        block(20, 1.5, 2.0),
        "inner",
        [0.0; 3],
        [0.0, 0.0, 1.0],
        FRAC_PI_3,
        1e-8,
    )
    .unwrap();
    let wraps = |angle: f64| pair.mesh_turned(angle).unwrap().report.wrap_pairs.len();
    let (mut changes, mut longer) = (0, 0);
    for i in 0..200 {
        let step = 0.01 + 0.0002 * i as f64;
        for k in 1..=3 {
            // the first angle in the image k, after two steps in the image before
            let n = (k as f64 * FRAC_PI_3 / step).ceil();
            changes += 1;
            longer += usize::from(wraps((n - 2.0) * step) > wraps((n - 1.0) * step));
        }
    }
    println!("F4: the wall history is longer at {longer} of {changes} image changes (recorded)");
    let mut without = Vec::new();
    for n in 10..=200 {
        let dt = FRAC_PI_3 / n as f64;
        let mut t = 0.0;
        for step in 1..=3 * n {
            t += dt;
            if step % n == 0 && pair.mesh_turned(t).unwrap().report.join.interface_faces.is_empty() {
                without.push(n);
                break;
            }
        }
    }
    println!("F4: {} of 191 step counts to a pitch land on a mesh without direct faces within three pitches (recorded): {without:?}", without.len());
}

#[test]
fn f5_three_whole_pitches() {
    let mut ok = true;
    for n in [12, 20, 24, 30, 60] {
        let text = sector("angular_velocity = 1.0\n", EULER, FRAC_PI_3 / n as f64, 3 * n + 2);
        ok &= ends("F5", &format!("{n} steps to a pitch"), &text, 3.0);
    }
    for dt in [0.1, 0.05, 0.02] {
        let text = slider(dt, (3.0 / dt).round() as usize + 2);
        ok &= ends("F5", &format!("the slider, step {dt}"), &text, 3.0);
    }
    assert!(ok);
}

/// The wrap pairs of the joined mesh at `angle`, and the whole pitches in it.
fn wraps(pair: &PeriodicSlidingInterface, angle: f64) -> (usize, i64) {
    let m = pair.mesh_turned(angle).unwrap();
    (m.report.wrap_pairs.len(), m.image)
}

/// True if a run through `angle(t)` at steps `dt` meets the condition of D6 within three pitches: at a step that changes the
/// image, the mesh two levels back has more wrap pairs than the one a level back.
fn longer(pair: &PeriodicSlidingInterface, dt: f64, angle: &dyn Fn(f64) -> f64) -> bool {
    let (mut t, mut older, mut old) = (0.0, None, wraps(pair, 0.0));
    while old.1 < 3 {
        t += dt;
        let new = wraps(pair, angle(t));
        if new.1 != old.1 && older.is_some_and(|w: usize| w > old.0) {
            return true;
        }
        (older, old) = (Some(old.0), new);
    }
    false
}

#[test]
fn f6_bdf2_where_the_wall_history_is_longer() {
    let block = |n, a, b| annulus_3d_sector(n, 8, 1, a, b, 0.1, FRAC_PI_3, Grading::Uniform).unwrap();
    let (a, b) = (block(24, 1.0, 1.5), block(20, 1.5, 2.0));
    let axis = [0.0, 0.0, 1.0];
    let pair = PeriodicSlidingInterface::sector(a, "outer", b, "inner", [0.0; 3], axis, FRAC_PI_3, 1e-8).unwrap();
    let dt = 0.02;
    let (mut steps, mut found) = (0, Vec::new());
    for q in [40, 48, 60, 72, 80, 96, 100, 120, 144, 160, 180, 200, 240] {
        for p in 1..=q / 2 {
            let way = FRAC_PI_3 * p as f64 / q as f64;
            if 60 * p < q {
                continue;
            }
            steps += 1;
            if longer(&pair, dt, &|t| way / dt * t) {
                found.push((p, q));
            }
        }
    }
    println!(
        "F6: {} of {steps} steps p/q of a pitch meet the condition (recorded): {found:?}",
        found.len()
    );
    let mut ramps = Vec::new();
    for i in 0..200 {
        let speed = 1.0 + 0.01 * i as f64;
        if longer(&pair, dt, &|t| speed * t + 0.5 * t * t) {
            ramps.push(speed);
        }
    }
    println!(
        "F6: {} of 200 ramps meet the condition (recorded): {ramps:?}",
        ramps.len()
    );
    let mut ok = true;
    for (p, q) in found.iter().take(3) {
        let way = FRAC_PI_3 * *p as f64 / *q as f64;
        let n = (3.2 * *q as f64 / *p as f64).ceil() as usize + 1;
        let text = sector(&format!("angular_velocity = {:?}\n", way / dt), BDF2, dt, n);
        ok &= ends("F6", &format!("{p}/{q} of a pitch"), &text, 3.0);
    }
    for speed in ramps.iter().take(3) {
        // three pitches and a little: speed t + t^2 / 2 = 3.2 pitches
        let t = (speed * speed + 6.4 * FRAC_PI_3).sqrt() - speed;
        let solved = format!("motion = \"rotor\"\n[motions.rotor]\nregion = \"rotor\"\naxis = [0.0, 0.0, 1.0]\nkind = \"solved\"\ninertia = 1e12\ninitial = {{ angular_velocity = {speed:?} }}\n[connectors.drive]\ntype = \"constant\"\na = \"rotor.rotation\"\nvalue = 1e12\n");
        let text = sector(&solved, BDF2, dt, (t / dt).ceil() as usize + 1);
        ok &= ends("F6", &format!("a ramp from {speed} rad/s"), &text, 3.0);
    }
    assert!(ok);
}

// ADR 1909: the record of this file, the primary ADR of its tests.
//! F-1853 (ADR 1909): steady `simplec` with non-orthogonal correctors on slanted cells is told the key that it needs, by the set-up
//! rule SV341 (S1 to S3) and by the message at the divergence (M1 to M3).

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

const KEY: &str = "solver.simplec_non_orthogonal_compensation";
const ON: &str = "simplec_non_orthogonal_compensation = true\n";
const ONE: &str = "non_orthogonal_correctors = 1\n";
const SIMPLEC: &str = "algorithm = \"simplec\"\nalpha_u = 0.8\nmax_iterations = 1500\n";
const N: usize = 10;

fn sim(t: &str) -> Simulation {
    let c = Case::parse_toml(t).unwrap_or_else(|e| panic!("{e:?}\n{t}"));
    Simulation::new(&c).unwrap_or_else(|e| panic!("{e:?}\n{t}"))
}

/// 10 by 10 by 10 bricks in 0.6 x 0.5 x 0.6 that lean along x by `lean` degrees.
fn bricks(lean: f64) -> PathBuf {
    let id = |i: usize, j: usize, k: usize| 1 + i + (N + 1) * (j + (N + 1) * k);
    let mut nodes = String::new();
    for k in 0..=N {
        for j in 0..=N {
            for i in 0..=N {
                let at = |x: usize, l: f64| l * x as f64 / N as f64;
                let y = at(j, 0.5);
                let x = at(i, 0.6) + y * lean.to_radians().tan();
                nodes += &format!("{} {x:?} {y:?} {:?}\n", id(i, j, k), at(k, 0.6));
            }
        }
    }
    let mut cells = Vec::new();
    for a in 0..N {
        for b in 0..N {
            cells.push((
                3,
                1,
                vec![id(0, a, b), id(0, a, b + 1), id(0, a + 1, b + 1), id(0, a + 1, b)],
            ));
            cells.push((
                3,
                2,
                vec![id(N, a, b), id(N, a + 1, b), id(N, a + 1, b + 1), id(N, a, b + 1)],
            ));
            cells.push((
                3,
                3,
                vec![id(b, a, 0), id(b, a + 1, 0), id(b + 1, a + 1, 0), id(b + 1, a, 0)],
            ));
            cells.push((
                3,
                4,
                vec![id(b, a, N), id(b + 1, a, N), id(b + 1, a + 1, N), id(b, a + 1, N)],
            ));
            cells.push((
                3,
                5,
                vec![id(a, 0, b), id(a + 1, 0, b), id(a + 1, 0, b + 1), id(a, 0, b + 1)],
            ));
            cells.push((
                3,
                6,
                vec![id(a, N, b), id(a, N, b + 1), id(a + 1, N, b + 1), id(a + 1, N, b)],
            ));
        }
    }
    let ring = |i: usize, j: usize, k: usize| [id(i, j, k), id(i + 1, j, k), id(i + 1, j + 1, k), id(i, j + 1, k)];
    for k in 0..N {
        for j in 0..N {
            for i in 0..N {
                cells.push((5, 7, [ring(i, j, k), ring(i, j, k + 1)].concat()));
            }
        }
    }
    let mut text = String::from("$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n7\n");
    for (i, name) in ["xa", "xb", "za", "zb", "wall", "top", "fluid"].into_iter().enumerate() {
        text += &format!("{} {} \"{name}\"\n", if name == "fluid" { 3 } else { 2 }, i + 1);
    }
    text += &format!("$EndPhysicalNames\n$Nodes\n{}\n{nodes}$EndNodes\n", (N + 1).pow(3));
    text += &format!("$Elements\n{}\n", cells.len());
    for (i, (shape, tag, v)) in cells.iter().enumerate() {
        let v: Vec<String> = v.iter().map(usize::to_string).collect();
        text += &format!("{} {shape} 2 {tag} {tag} {}\n", i + 1, v.join(" "));
    }
    text += "$EndElements\n";
    let file = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("f1853-{}-{lean}.msh", std::process::id()));
    // the tests of this file share a process: write beside it, then rename
    let part = file.with_extension(format!("{:?}", std::thread::current().id()).replace(['(', ')'], ""));
    std::fs::write(&part, text).unwrap();
    std::fs::rename(&part, &file).unwrap();
    file
}

/// Half a laminar channel with joined ends and sides.
fn channel(lean: f64, solver: &str) -> String {
    format!(
        "[mesh]\nsource = \"file\"\nfile = '{}'\n\
         [mesh.periodic_pairs.x]\na = \"xa\"\nb = \"xb\"\ntype = \"translational\"\noffset = [0.6, 0.0, 0.0]\n\
         [mesh.periodic_pairs.z]\na = \"za\"\nb = \"zb\"\ntype = \"translational\"\noffset = [0.0, 0.0, 0.6]\n\
         [physics]\nnu = 0.005\nbody_force = [0.06, 0.0, 0.0]\n[initial]\nvelocity = [1.0, 0.0, 0.0]\n\
         [boundaries.wall]\nvelocity = \"fixed\"\n[boundaries.top]\nvelocity = \"symmetry\"\n\
         [solver]\nconvection = \"linear_upwind\"\ntolerance_u = 1e-12\ntolerance_p = 1e-12\n{solver}",
        bricks(lean).display()
    )
}

/// The pipe of ADR 0050, with up to 35 degrees between its core and its ring.
fn pipe(solver: &str) -> String {
    format!(
        "[mesh]\ngenerator = \"pipe_sweep\"\nnx = 17\nny = 12\nnz = 4\nr_out = 1.0\nlz = 1.0\nperiodic_z = true\n\
         [physics]\nnu = 0.1\nbody_force = [0.0, 0.0, 1.0]\n[boundaries.wall]\nvelocity = \"fixed\"\n\
         [solver]\nconvection = \"upwind\"\n{solver}"
    )
}

/// What SV341 says about the case `t`.
fn rule(t: &str) -> Option<Value> {
    let mut found = sim(t)
        .setup_slips()
        .into_iter()
        .filter(|d| d.id == "SV341")
        .map(|d| d.to_json());
    let first = found.next();
    assert!(found.next().is_none(), "said twice");
    first
}

/// S1 and S3.
#[test]
fn s1_s3_the_rule_names_the_key_and_the_key_is_the_cure() {
    for (what, t) in [
        ("bricks", channel(30.0, &format!("{SIMPLEC}{ONE}"))),
        ("pipe", pipe(&format!("{SIMPLEC}{ONE}"))),
    ] {
        let d = rule(&t).unwrap_or_else(|| panic!("S1 {what}"));
        println!("S1 {what}: {}", d["message"]);
        assert_eq!(d["severity"], "warning");
        assert_eq!(d["path"], KEY);
        assert_eq!(d["fix"], json!({"path": KEY, "value": true}));
        assert!(rule(&format!("{t}{ON}")).is_none(), "S3 {what}");
    }
}

/// S2.
#[test]
fn s2_what_is_silent() {
    for (what, t) in [
        ("no correctors", channel(30.0, SIMPLEC)),
        ("the key", channel(30.0, &format!("{SIMPLEC}{ONE}{ON}"))),
        ("simple", channel(30.0, &format!("algorithm = \"simple\"\n{ONE}"))),
        ("straight", channel(0.0, &format!("{SIMPLEC}{ONE}"))),
        ("10 degrees", channel(10.0, &format!("{SIMPLEC}{ONE}"))),
        (
            "pimple",
            pipe(&format!("algorithm = \"pimple\"\n{ONE}")).replace("body_force = [0.0, 0.0, 1.0]\n", ""),
        ),
    ] {
        assert_eq!(rule(&t), None, "S2 {what}");
    }
}

/// The message of a run that is meant to diverge; `None` if it does not.
fn end(t: &str) -> Option<String> {
    let mut s = sim(t);
    while !s.is_done() && s.failure().is_none() && s.steady_divergence_message().is_none() {
        s.step();
    }
    println!("{} iterations", s.iteration());
    s.steady_divergence_message()
}

/// M1, M2 and M3.
#[test]
fn m1_m2_m3_the_message_names_the_key_that_helps() {
    let t = channel(50.0, &format!("{SIMPLEC}{ONE}"));
    let message = end(&t).expect("M1: no divergence, no case");
    println!("{message}");
    let boundary = "; hint: this SIMPLEC case has a fixed-pressure or periodic boundary";
    let (mine, other) = (message.find(KEY).expect("M1"), message.find(boundary).expect("M3"));
    assert!(mine < other, "M1: the key that helps stands first");
    assert_eq!(message.matches("; hint: this SIMPLEC case").count(), 2, "{message}");
    assert!(end(&format!("{t}{ON}")).is_none(), "M2");
    // M3: the rest stands word for word, and a run that D1 does not concern says nothing of it
    let start = message
        .find("; hint: this SIMPLEC case has solver.non_orthogonal_correctors")
        .expect("M1");
    let rest = format!("{}{}", &message[..start], &message[other..]);
    assert!(
        rest.starts_with("steady divergence guard: ") && !rest.contains(KEY),
        "M3: {rest}"
    );
    assert!(
        rest.ends_with("solver.simplec_boundary_compensation = true (ADR 0102)"),
        "M3: {rest}"
    );
    let simple = "algorithm = \"simple\"\nalpha_u = 0.95\nalpha_p = 1.0\nmax_iterations = 1500\n";
    let other = end(&channel(50.0, &format!("{simple}{ONE}"))).expect("M3: no divergence, no case");
    assert!(!other.contains("hint: this SIMPLEC case"), "M3: {other}");
}

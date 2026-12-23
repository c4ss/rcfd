//! ADR 1344 (F-1285): the coarse pre-solve (`initial.method = "coarse"`) for `pipe_sweep`, on the generator path and on a
//! pipe `build_mesh` wrote. A1 to A4, N1 and N2 of the registration. The coarse counts and the refusal texts are written
//! out here, not taken from `rcfd_api::init`.

mod common;

use common::{call, project, server};
use rcfd_api::case::{Case, Diagnostic};
use rcfd_api::init::coarse_case;
use rcfd_api::sim::{build_mesh, Simulation};
use rcfd_mcp::policy::Policy;
use rcfd_mcp::McpServer;
use rcfd_post::interpolate::{InterpMode, Interpolator};
use rcfd_project::Project;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

fn met(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

const PERIODIC: &str = "[physics]\nnu = 0.1\nrho = 1.0\nbody_force = [0.0, 0.0, 1.0]\n[initial]\nvelocity = [0.0, 0.0, 0.0]\n[boundaries.wall]\nvelocity = \"fixed\"\n[solver]\nalgorithm = \"simplec\"\nconvection = \"upwind\"\n";

const OPEN: &str = "[physics]\nnu = 0.1\nrho = 1.0\n[initial]\nvelocity = [0.0, 0.0, 1.0]\n[boundaries.zmin]\nvelocity = \"fixed\"\nvelocity_value = [0.0, 0.0, 1.0]\n[boundaries.zmax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\npressure_value = 0.0\n[boundaries.wall]\nvelocity = \"fixed\"\n[solver]\nalgorithm = \"simplec\"\nconvection = \"upwind\"\n";

/// A set-up: the parameters, the rest of the case, the factor and the coarse counts.
struct Pipe {
    params: Value,
    rest: &'static str,
    factor: u64,
    coarse: [u64; 3],
}

/// P1 to P3.
fn pipes() -> [Pipe; 3] {
    [
        Pipe {
            params: json!({"nx": 4, "ny": 4, "nz": 4, "r_out": 0.5, "lz": 1.0, "core_fraction": 0.4, "grading": 1.5, "periodic_z": true}),
            rest: PERIODIC,
            factor: 2,
            coarse: [2, 2, 2],
        },
        Pipe {
            params: json!({"nx": 4, "ny": 4, "nz": 6, "r_out": 0.5, "lz": 1.0}),
            rest: OPEN,
            factor: 2,
            coarse: [2, 2, 3],
        },
        Pipe {
            params: json!({"nx": 6, "ny": 6, "nz": 6, "r_out": 0.5, "lz": 1.0}),
            rest: OPEN,
            factor: 3,
            coarse: [2, 2, 2],
        },
    ]
}

fn setup(name: &str) -> PathBuf {
    let dir = project(&format!("f1285{name}"));
    Project::open(&dir).unwrap().root().to_path_buf()
}

/// The file `build_mesh` writes for `family` with `params`.
fn build(s: &McpServer, root: &Path, name: &str, family: &str, params: &Value) -> PathBuf {
    let r = call(
        s,
        "build_mesh",
        json!({"family": family, "params": params, "name": name}),
    );
    assert_eq!(r["isError"], false, "{name}: {r}");
    root.join(format!("meshes/{name}.rcfdmesh"))
}

fn generator_table(family: &str, params: &Value) -> Value {
    let mut t = params.clone();
    t["source"] = json!("generator");
    t["generator"] = json!(family);
    t
}

fn file_table(file: &Path) -> Value {
    json!({"source": "file", "file": file.to_string_lossy()})
}

/// The case of `rest` on `mesh` (its table) with `initial.method = method`, the factor and 20 coarse iterations.
fn flow_case(mesh: Value, rest: &str, method: &str, factor: u64) -> Result<Case, Vec<Diagnostic>> {
    let mut v = Case::parse_toml(rest).expect("the physics read").tree.to_json();
    v["mesh"] = mesh;
    v["initial"]["method"] = json!(method);
    v["initial"]["coarse_factor"] = json!(factor);
    v["initial"]["coarse_iterations"] = json!(20);
    Case::from_json(&v)
}

/// FNV-1a, as `baseline_hashes.rs`.
fn fnv1a(b: &[u8]) -> u64 {
    b.iter().fold(0xcbf2_9ce4_8422_2325_u64, |h, x| {
        (h ^ u64::from(*x)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// The hashes of the velocity, the pressure and the flux at the start and after 5 iterations.
fn hashes(case: &Case) -> [u64; 2] {
    let mut sim = Simulation::new(case).expect("the case starts");
    let hash = |sim: &Simulation| {
        let mut b = Vec::new();
        for f in ["ux", "uy", "uz", "p"] {
            for x in sim.field(f).expect("a field") {
                b.extend_from_slice(&x.to_bits().to_le_bytes());
            }
        }
        for x in sim.flux() {
            b.extend_from_slice(&x.to_bits().to_le_bytes());
        }
        fnv1a(&b)
    };
    let start = hash(&sim);
    sim.run(5);
    [start, hash(&sim)]
}

/// A1, N2: the built pipe gives the generator path's bits, and the method does something.
#[test]
fn a1_the_built_pipe_gives_the_generator_bits() {
    let root = setup("a1");
    let s = server(&root, Policy::default());
    let (mut n, mut n2) = (0, 0);
    for (i, p) in pipes().iter().enumerate() {
        let i = i + 1;
        let file = build(&s, &root, &format!("p{i}"), "pipe_sweep", &p.params);
        let run = |mesh: Value, method: &str| flow_case(mesh, p.rest, method, p.factor).map(|c| hashes(&c));
        let g = run(generator_table("pipe_sweep", &p.params), "coarse");
        let f = run(file_table(&file), "coarse");
        let u = run(generator_table("pipe_sweep", &p.params), "uniform").expect("the uniform case reads");
        let (same, differs) = match (&g, &f) {
            (Ok(g), Ok(f)) => (g == f, u[0] != g[0] && u[1] != g[1]),
            _ => (false, false),
        };
        n += usize::from(same);
        n2 += usize::from(differs);
        println!(
            "A1 P{i}: generator {g:x?}, built file {f:x?}: {}; N2 uniform {u:x?}: {}",
            met(same),
            met(differs)
        );
    }
    println!("A1: {n} of 3: {}; N2: {n2} of 3: {}", met(n == 3), met(n2 == 3));
    assert_eq!((n, n2), (3, 3));
}

/// The leaves of a case tree by dotted path.
fn leaves(v: &Value, at: &str, out: &mut BTreeMap<String, Value>) {
    match v {
        Value::Object(m) => {
            for (k, x) in m {
                let path = if at.is_empty() { k.clone() } else { format!("{at}.{k}") };
                leaves(x, &path, out);
            }
        }
        _ => {
            out.insert(at.to_string(), v.clone());
        }
    }
}

/// A2: the three counts are divided and nothing else of the mesh changes.
#[test]
fn a2_the_three_counts_are_divided() {
    let mut n = 0;
    for (i, p) in pipes().iter().enumerate() {
        let i = i + 1;
        let fine = match flow_case(generator_table("pipe_sweep", &p.params), p.rest, "coarse", p.factor) {
            Ok(c) => c,
            Err(d) => {
                println!("A2 P{i}: refused {d:?}: MISSED");
                continue;
            }
        };
        let coarse = coarse_case(&fine).expect("a coarse case");
        let (mut a, mut b) = (BTreeMap::new(), BTreeMap::new());
        leaves(&fine.tree.to_json(), "", &mut a);
        leaves(&coarse.tree.to_json(), "", &mut b);
        let counts = ["mesh.nx", "mesh.ny", "mesh.nz"].map(|k| b.get(k).and_then(Value::as_u64).unwrap_or(0));
        let mut other: Vec<&String> = a.keys().chain(b.keys()).filter(|k| a.get(*k) != b.get(*k)).collect();
        other.sort();
        other.dedup();
        other.retain(|k| {
            ![
                "mesh.nx",
                "mesh.ny",
                "mesh.nz",
                "initial.method",
                "solver.max_iterations",
            ]
            .contains(&k.as_str())
        });
        let cells = |c: &Case| build_mesh(c).expect("a pipe").n_cells() as u64;
        let (cf, cc) = (cells(&fine), cells(&coarse));
        let good = counts == p.coarse && other.is_empty() && cf == cc * p.factor.pow(3);
        n += usize::from(good);
        println!(
            "A2 P{i}: counts {counts:?} (want {:?}), other keys changed {other:?}, cells {cf} and {cc}: {}",
            p.coarse,
            met(good)
        );
    }
    println!("A2: {n} of 3: {}", met(n == 3));
    assert_eq!(n, 3);
}

/// A3: the start is the solution on the pipe with the coarse counts, transferred here by hand.
#[test]
fn a3_the_start_is_the_transferred_coarse_solution() {
    let mut n = 0;
    for (i, p) in pipes().iter().enumerate() {
        let i = i + 1;
        let fine = match flow_case(generator_table("pipe_sweep", &p.params), p.rest, "coarse", p.factor) {
            Ok(c) => Simulation::new(&c).expect("the case starts"),
            Err(d) => {
                println!("A3 P{i}: refused {d:?}: MISSED");
                continue;
            }
        };
        let mut params = p.params.clone();
        for (k, c) in ["nx", "ny", "nz"].into_iter().zip(p.coarse) {
            params[k] = json!(c);
        }
        let case = flow_case(generator_table("pipe_sweep", &params), p.rest, "uniform", p.factor).expect("coarse pipe");
        let mut coarse = Simulation::new(&case).expect("the coarse pipe starts");
        coarse.run(20);
        let ip = Interpolator::new(&coarse.geom.mesh, &fine.geom.mesh).expect("a transfer");
        let mode = InterpMode::NonConservative;
        let u = ip.vector(&coarse.velocity().values, mode).expect("velocity");
        let q = ip.scalar(&coarse.pressure().values, mode).expect("pressure");
        let bits =
            |u: &[[f64; 3]], p: &[f64]| -> Vec<u64> { u.iter().flatten().chain(p).map(|x| x.to_bits()).collect() };
        let (got, want) = (bits(&fine.velocity().values, &fine.pressure().values), bits(&u, &q));
        let diff = got.iter().zip(&want).filter(|(a, b)| a != b).count() + got.len().abs_diff(want.len());
        n += usize::from(diff == 0);
        println!(
            "A3 P{i}: {diff} of {} values differ from the transfer by hand: {}",
            want.len(),
            met(diff == 0)
        );
    }
    println!("A3: {n} of 3: {}", met(n == 3));
    assert_eq!(n, 3);
}

/// A4: a count that the factor does not divide, on both paths.
#[test]
fn a4_a_count_that_does_not_divide_is_refused_at_the_factor() {
    let root = setup("a4");
    let s = server(&root, Policy::default());
    let mut n = 0;
    for (i, counts, want) in [
        (
            1,
            [5, 3, 4],
            vec![
                "mesh.nx = 5 cannot be divided by the factor 2 into at least 2 cells",
                "mesh.ny = 3 cannot be divided by the factor 2 into at least 2 cells",
            ],
        ),
        (
            2,
            [4, 4, 3],
            vec!["mesh.nz = 3 cannot be divided by the factor 2 into at least 2 cells"],
        ),
        (
            3,
            [2, 4, 4],
            vec!["mesh.nx = 2 cannot be divided by the factor 2 into at least 2 cells"],
        ),
    ] {
        let params = json!({"nx": counts[0], "ny": counts[1], "nz": counts[2], "r_out": 0.5, "lz": 1.0});
        let file = build(&s, &root, &format!("a{i}"), "pipe_sweep", &params);
        for (path, mesh) in [
            ("generator", generator_table("pipe_sweep", &params)),
            ("built file", file_table(&file)),
        ] {
            let d = flow_case(mesh, OPEN, "coarse", 2).err().unwrap_or_default();
            let good = d.iter().all(|x| x.path == "initial.coarse_factor")
                && d.iter().map(|x| x.message.as_str()).eq(want.iter().copied());
            n += usize::from(good);
            println!("A4 {counts:?} {path}: {d:?}: {}", met(good));
        }
    }
    println!("A4: {n} of 6: {}", met(n == 6));
    assert_eq!(n, 6);
}

/// N1: the other families that have no coarse method keep the texts of the base.
#[test]
fn n1_the_other_families_keep_their_refusal() {
    let root = setup("n1");
    let s = server(&root, Policy::default());
    let mut n = 0;
    let mut check = |what: &str, mesh: Value, want: String| {
        let d = flow_case(mesh, OPEN, "coarse", 2).err().unwrap_or_default();
        let at: Vec<&str> = d
            .iter()
            .filter(|x| x.path.starts_with("initial."))
            .map(|x| x.message.as_str())
            .collect();
        let good = at == [want.as_str()] && d.iter().any(|x| x.path == "initial.method");
        n += usize::from(good);
        println!("N1 {what}: {d:?}: {}", met(good));
    };
    for g in [
        "annulus_3d_stage",
        "annulus_3d_cylindrical_interface",
        "annulus_3d_sector_cylindrical_interface",
        "annulus_3d_sector",
        "axial_fan_sector",
        "box_3d",
    ] {
        check(
            g,
            json!({"source": "generator", "generator": g}),
            format!(
                "the coarse pre-solve divides the cell counts of a generated mesh; mesh.generator = \"{g}\" has none"
            ),
        );
    }
    for (family, params) in [
        (
            "annulus_3d_stage",
            json!({"nx": 16, "ny": 4, "nz": 2, "nx_right": 24, "ny_right": 4, "nz_right": 3, "r_in": 0.5, "r_out": 1.0, "lz": 0.5}),
        ),
        (
            "annulus_3d_sector",
            json!({"nx": 6, "ny": 4, "nz": 3, "r_in": 0.5, "r_out": 1.0, "lz": 0.5, "sector_angle": 40.0, "grading": 1.5}),
        ),
    ] {
        let file = build(&s, &root, family, family, &params);
        check(
            &format!("built {family}"),
            file_table(&file),
            format!("the coarse pre-solve divides the cell counts of a generated mesh; the build family \"{family}\" of mesh.file has none it divides"),
        );
    }
    println!("N1: {n} of 8: {}", met(n == 8));
    assert_eq!(n, 8);
}

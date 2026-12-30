//! ADR 1732, F-1651 (part 1): a solid case says when it leaves out nodes of its mesh file. W1 the warning with both counts and
//! the key; W2 `mesh.quadratic`; W3 `mesh.prisms` takes the nodes; W4 the mesh stays; W5 quiet on linear files; W6 the
//! report of every analysis.
//!
//! The files are those of F-1039 in `crates/rcfd-io/tests/data`; their counts were taken by a script of its own (ADR 1732).

use rcfd_api::solid_case::{run_solid_case_any, SolidCase, SolidSetup};
use rcfd_fem::SolidMesh;
use rcfd_io::gmsh_solid::{read_file_with_prisms, SolidImportOptions};
use std::path::{Path, PathBuf};

const STEEL: &str = "[materials.steel]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\ndensity = 7850.0\n\n";
const TIP: &str = "[node_sets.tip]\nbox_min = [1.999, -9.0, -9.0]\nbox_max = [2.001, 9.0, 9.0]\n\n";
const CLAMP: &str = "[constraints.clamp]\nset = \"xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n";
const PULL: &str = "[loads.pull]\nkind = \"nodal_force\"\nset = \"tip\"\nforce = [-1.0e3, 0.0, 50.0]\n\n";
const SAYS: &str = "nodes and only the";

fn data(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../rcfd-io/tests/data")
        .join(name)
}

/// A folder of the test with `name` of the data in it.
fn folder(tag: &str, name: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("f1651-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    std::fs::copy(data(name), d.join(name)).unwrap();
    d
}

/// The case on `file` with `keys` in `[mesh]`.
fn case(file: &str, keys: &str) -> String {
    format!("[mesh]\nsource = \"file\"\nfile = \"{file}\"\n{keys}\n{STEEL}{CLAMP}")
}

fn built(dir: &Path, text: &str) -> SolidSetup {
    let case = SolidCase::parse_toml_in(text, dir).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    case.build().unwrap_or_else(|e| panic!("{e:?}\n{text}"))
}

fn bits(m: &SolidMesh) -> Vec<[u64; 3]> {
    m.nodes().iter().map(|p| p.map(f64::to_bits)).collect()
}

fn cells(m: &SolidMesh) -> Vec<Vec<usize>> {
    (0..m.n_elements()).map(|e| m.element_nodes(e).to_vec()).collect()
}

/// A cube of one 27-node hexahedron: 8 corners, then the other points of the 3 x 3 x 3 grid.
fn hex27() -> String {
    let corners = [
        [0, 0, 0],
        [2, 0, 0],
        [2, 2, 0],
        [0, 2, 0],
        [0, 0, 2],
        [2, 0, 2],
        [2, 2, 2],
        [0, 2, 2],
    ];
    let mut points = corners.to_vec();
    for k in 0..27 {
        let p = [k % 3, k / 3 % 3, k / 9];
        if !corners.contains(&p) {
            points.push(p);
        }
    }
    let mut s = String::from(
        "$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n2\n2 2 \"xmin\"\n3 1 \"solid\"\n$EndPhysicalNames\n$Nodes\n27\n",
    );
    for (i, p) in points.iter().enumerate() {
        s += &format!("{} {:?} {:?} {:?}\n", i + 1, p[0] as f64, p[1] as f64, p[2] as f64);
    }
    let all: Vec<String> = (1..=27).map(|i: i32| i.to_string()).collect();
    s + &format!(
        "$EndNodes\n$Elements\n2\n1 3 2 2 2 1 4 8 5\n2 12 2 1 1 {}\n$EndElements\n",
        all.join(" ")
    )
}

/// (file, nodes of its cells, corners).
const FILES: [(&str, usize, usize); 6] = [
    ("gmsh_f1039_tet10_curved_v2.2.msh", 225, 45),
    ("gmsh_f1039_tet10_curved_v4.1.msh", 225, 45),
    ("gmsh_f1039_gmsh_tet10_v2.2.msh", 2128, 351),
    ("gmsh_f1039_gmsh_tet10_v4.1.msh", 2128, 351),
    ("gmsh_f1039_hex20_curved_v2.2.msh", 141, 45),
    ("gmsh_f1039_hex20_curved_v4.1.msh", 141, 45),
];

/// W1.
#[test]
fn w1_the_nodes_left_out_are_said_with_both_counts_and_the_key() {
    let mut bad = Vec::new();
    let mut look = |file: &str, dir: &Path, all: usize, used: usize, helps: bool| {
        let s = built(dir, &case(file, ""));
        let w = &s.mesh_warnings;
        println!("W1 {file}: {} nodes used, {w:?}", s.model.mesh().nodes().len());
        let ok = s.model.mesh().nodes().len() == used
            && w.len() == 1
            && w[0].path == "mesh.file"
            && w[0].line == Some(3)
            && w[0]
                .message
                .contains(&format!("have {all} nodes and only the {used} at"))
            && w[0].message.contains("mesh.element_order = \"file\"")
            && w[0].message.contains("no key takes them") != helps;
        if !ok {
            bad.push(file.to_string());
        }
    };
    for (i, (file, all, used)) in FILES.into_iter().enumerate() {
        look(file, &folder(&format!("w1-{i}"), file), all, used, true);
    }
    let dir = folder("w1-hex27", FILES[0].0);
    std::fs::write(dir.join("hex27.msh"), hex27()).unwrap();
    look("hex27.msh", &dir, 27, 8, false);
    assert!(bad.is_empty(), "W1: {bad:?}");
}

/// W2.
#[test]
fn w2_nodes_in_the_middle_of_straight_edges_are_no_loss() {
    let mut bad = Vec::new();
    for (i, (file, loss)) in [
        ("gmsh_f1039_tet10_curved_v4.1.msh", true),
        ("gmsh_f1039_tet10_straight_v4.1.msh", false),
        ("gmsh_f1039_gmsh_tet10_v4.1.msh", false),
    ]
    .into_iter()
    .enumerate()
    {
        let s = built(&folder(&format!("w2-{i}"), file), &case(file, "quadratic = true\n"));
        let w = &s.mesh_warnings;
        println!("W2 {file}: {w:?}");
        let ok = match &w[..] {
            [] => !loss,
            [w] => loss && w.path == "mesh.quadratic" && w.line == Some(4) && w.message.contains("3.38 percent"),
            _ => false,
        };
        if !ok {
            bad.push(file);
        }
    }
    assert!(bad.is_empty(), "W2: {bad:?}");
}

/// W3 (the key that the warning names: K1 in `solid_case_element_order_f1651.rs`).
#[test]
fn w3_prisms_takes_the_nodes_of_the_file() {
    for (i, (file, all, _)) in FILES.into_iter().enumerate() {
        let s = built(&folder(&format!("w3-{i}"), file), &case(file, "prisms = true\n"));
        let m = s.model.mesh();
        let (want, _) = read_file_with_prisms(data(file), &SolidImportOptions::default()).unwrap();
        println!("W3 {file}: {} nodes of {all}, {:?}", m.nodes().len(), s.mesh_warnings);
        assert!(s.mesh_warnings.is_empty(), "W3 {file}");
        assert_eq!(m.nodes().len(), all, "W3 {file}");
        assert_eq!(bits(m), bits(&want), "W3 {file}");
        // every node of the file by its bits, from the text of the file
        if file.ends_with("v2.2.msh") {
            let text = std::fs::read_to_string(data(file)).unwrap();
            let body = text.split("$Nodes").nth(1).unwrap().split("$EndNodes").next().unwrap();
            let mut in_file: Vec<[u64; 3]> = body
                .lines()
                .map(|l| {
                    l.split_whitespace()
                        .skip(1)
                        .map(|x| x.parse::<f64>().unwrap().to_bits())
                })
                .map(Iterator::collect::<Vec<u64>>)
                .filter_map(|p| p.try_into().ok())
                .collect();
            let mut in_model = bits(m);
            in_file.sort_unstable();
            in_model.sort_unstable();
            assert_eq!(in_model, in_file, "W3 {file}");
        }
    }
}

/// W4: the default is the mesh it was.
#[test]
fn w4_the_mesh_without_the_key_stays() {
    for (i, (file, ..)) in FILES.into_iter().enumerate() {
        let s = built(&folder(&format!("w4-{i}"), file), &case(file, ""));
        let want = rcfd_fem::convert::from_mesh(&rcfd_io::gmsh::read_file(data(file)).unwrap()).unwrap();
        let m = s.model.mesh();
        println!("W4 {file}: {} nodes, {} cells", m.nodes().len(), m.n_elements());
        assert_eq!(bits(m), bits(&want), "W4 {file}");
        assert_eq!(cells(m), cells(&want), "W4 {file}");
    }
}

/// A cube of side 2 of one 8-node hexahedron, and a line element to a ninth node that no cell has.
const WITH_A_LINE: &str = "$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n2\n2 2 \"xmin\"\n3 1 \"solid\"\n\
     $EndPhysicalNames\n$Nodes\n9\n1 0 0 0\n2 2 0 0\n3 2 2 0\n4 0 2 0\n5 0 0 2\n6 2 0 2\n7 2 2 2\n8 0 2 2\n9 5 5 5\n\
     $EndNodes\n$Elements\n3\n1 5 2 1 1 1 2 3 4 5 6 7 8\n2 3 2 2 2 1 5 8 4\n3 1 2 0 1 7 9\n$EndElements\n";

/// W5.
#[test]
fn w5_a_linear_mesh_gives_no_warning() {
    let generated = format!("[mesh]\nlengths = [2.0, 1.0, 1.0]\ndivisions = [4, 2, 2]\n\n{STEEL}{CLAMP}");
    let files = [
        "gmsh_f1039_tet4_v4.1.msh",
        "gmsh_f1039_hex8_v4.1.msh",
        "with_a_line.msh",
        "",
    ];
    for (i, file) in files.into_iter().enumerate() {
        let dir = folder(&format!("w5-{i}"), files[i.min(1)]);
        std::fs::write(dir.join("with_a_line.msh"), WITH_A_LINE).unwrap();
        let text = if file.is_empty() {
            generated.clone()
        } else {
            case(file, "")
        };
        let said = built(&dir, &text).mesh_warnings;
        std::fs::write(dir.join("case.toml"), text + TIP + PULL).unwrap();
        let run = run_solid_case_any(dir.join("case.toml"), None).unwrap();
        let (_, report) = run.analysis();
        println!("W5 '{file}': {said:?}, warnings {:?}", report.get("warnings"));
        assert!(said.is_empty() && report.get("warnings").is_none(), "W5 '{file}'");
    }
}

/// W6.
#[test]
fn w6_the_report_of_every_analysis_has_the_warning_once() {
    let file = FILES[1].0;
    let dir = folder("w6", file);
    let steel = [STEEL, TIP, CLAMP, PULL].concat();
    let creep = "[creep_materials.alloy]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\ndensity = 7850.0\n\
                 coefficient = 1.0e-21\nstress_exponent = 3.0\ntime_exponent = 0.0\n\n";
    let part = "[reduction]\ninterface = \"xmin\"\nmodes = 2\nfile = \"part.cms\"\n";
    let held = "[constraints.held]\nset = \"tip\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n";
    let host = "[loads.own]\nkind = \"gravity\"\nacceleration = [0.0, 0.0, -9.81]\n\n\
                [superelements.a]\nfile = \"part.cms\"\nset = \"xmin\"\n";
    let of = |table: &str| steel.clone() + table;
    let mut bad = Vec::new();
    for (name, rest) in [
        ("static", steel.clone()),
        ("modal", of("[analysis]\ntype = \"modal\"\nmodes = 2\n")),
        ("buckling", of("[buckling]\nfactors = 1\n")),
        ("prestressed modal", of("[prestressed_modal]\nmodes = 2\n")),
        (
            "rotating",
            [
                STEEL,
                TIP,
                CLAMP,
                "[rotating]\naxis = [0.0, 0.0, 1.0]\nspeeds = [0.0, 50.0]\nmodes = 2\n",
            ]
            .concat(),
        ),
        ("harmonic", of("[harmonic]\nmodes = 2\nfrequencies = [100.0]\n")),
        (
            "direct harmonic",
            of("[direct_harmonic]\nfrequencies = [100.0]\nloss_factor = 0.02\n"),
        ),
        ("transient", of("[transient]\ntime_step = 1.0e-5\nsteps = 2\n")),
        ("nonlinear", of("[nonlinear]\nsteps = 1\n")),
        (
            "nonlinear retry",
            of("[nonlinear]\nsteps = 1\nindefinite_retry = true\n"),
        ),
        (
            "nonlinear transient",
            of("[nonlinear]\nstudy = \"transient\"\nsteps = 1\ntime_step = 1.0e-5\n"),
        ),
        (
            "time stepping",
            [creep, TIP, CLAMP, PULL, "[time_stepping]\ntime_step = 0.1\nsteps = 1\n"].concat(),
        ),
        ("reduction", [STEEL, TIP, held, part].concat()),
        ("superelements", [STEEL, TIP, held, host].concat()),
    ] {
        let head = format!("[mesh]\nsource = \"file\"\nfile = \"{file}\"\n\n");
        std::fs::write(dir.join("case.toml"), head + &rest).unwrap();
        let run = match run_solid_case_any(dir.join("case.toml"), None) {
            Ok(r) => r,
            Err(e) => {
                println!("W6 {name}: {e:?}");
                bad.push(name);
                continue;
            }
        };
        let (kind, report) = run.analysis();
        let list = report["warnings"].as_array().cloned().unwrap_or_default();
        let n = list.iter().filter(|w| w.as_str().unwrap().contains(SAYS)).count();
        println!("W6 {name} ({kind}): {n} of {} warnings", list.len());
        if n != 1 {
            bad.push(name);
        }
    }
    assert!(bad.is_empty(), "W6: {bad:?}");
}

//! F-1270, ADR 1312: `validate_case` gives no MG002 for the two patches a periodic sliding join makes itself, empty at
//! offset 0, and reads a named sector pair on the mesh its run starts on; every other empty patch keeps MG002. J1 seven
//! sliding or joined cases that run give no error; J2 the reserved names in a mesh file no join made give MG002. J3, on a
//! joined mesh with a further empty patch and an empty zone, is a unit test of `validate_case.rs`. J4 and J5 (Amendment
//! 2): a particle case without the optional groups and the plugin `rsm` with piso give no VC240. Each test prints its
//! numbers and `met` or `MISSED` before its one assertion. The case texts are templates, so `rules_w19c` does not read them.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_api::validate_case::{validate, Input, Report};
use rcfd_io::native_mesh::{write_file, NativeMesh};
use rcfd_mesh::gen::{annulus_3d, annulus_3d_sector, box_2d, Grading};
use rcfd_mesh::sliding_periodic::{WRAP_A, WRAP_B};
use rcfd_mesh::{Mesh, PatchKind};
use std::path::{Path, PathBuf};

const REST: &str = r#"
[physics]
nu = 0.01

[boundaries.inner]
velocity = "fixed"

[boundaries.outer]
velocity = "fixed"

[boundaries.zmin]
velocity = "symmetry"

[boundaries.zmax]
velocity = "symmetry"

[solver]
algorithm = "piso"
convection = "central"
non_orthogonal_correctors = 6
dt = 0.005
end_time = 1.0
"#;
const PLANAR: &str = r#"[mesh]
generator = "box_2d"
nx = 20
ny = 16
lx = 1.0
ly = 1.0
periodic_x = true

[mesh.sliding]

[mesh.sliding.planar]
slide_velocity = 1.0
stator_nx = 16

[physics]
nu = 0.1

[boundaries.ymin]
velocity = "fixed"

[boundaries.ymax]
velocity = "fixed"

[solver]
algorithm = "piso"
convection = "central"
dt = 0.005
end_time = 1.0
"#;

fn verdict(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

/// A generator case of the family `annulus_3d_<kind>cylindrical_interface`, with or without `[mesh.sliding]`.
fn generated(kind: &str, sector: bool, slides: bool) -> String {
    let n = if sector { (24, 20) } else { (144, 120) };
    let angle = if sector { "sector_angle = 60.0\n" } else { "" };
    let sliding = if slides {
        "\n[mesh.sliding]\nangular_velocity = 1.0\n"
    } else {
        ""
    };
    format!(
        "[mesh]\ngenerator = \"annulus_3d_{kind}cylindrical_interface\"\nnx = {}\nnx_right = {}\n{angle}ny = 8\nnz = 1\nny_right = 8\nnz_right = 1\nr_in = 1.0\nr_interface = 1.5\nr_out = 2.0\nlz = 0.1\n{sliding}{REST}",
        n.0, n.1
    )
}

/// A case on the mesh file `file` that slides on its pair `stage`; `sector`: with the rotational pair of its seams.
fn named(file: &str, sector: bool) -> String {
    let seam = if sector {
        "\n[mesh.periodic_pairs.seam]\na = \"theta_min\"\nb = \"theta_max\"\ntype = \"rotational\"\norigin = [0.0, 0.0, 0.0]\naxis = [0.0, 0.0, 1.0]\nangle = 60.0\n"
    } else {
        ""
    };
    format!(
        "[mesh]\nsource = \"file\"\nfile = \"{file}\"\n\n[mesh.sliding]\nangular_velocity = 1.0\ninterface = \"stage\"\n{seam}\n[mesh.interfaces.stage]\nrotor_zone = \"rotor\"\nrotor_patch = \"rotor_side\"\nstator_patch = \"stator_side\"\norigin = [0.0, 0.0, 0.0]\naxis = [0.0, 0.0, 1.0]\n{REST}"
    )
}

/// The two annulus blocks side by side in one mesh, not joined, with the cell zone `rotor`.
fn blocks(sector: bool) -> Mesh {
    let make = |n: usize, r0: f64, r1: f64| {
        if sector {
            annulus_3d_sector(n, 8, 1, r0, r1, 0.1, 60.0_f64.to_radians(), Grading::Uniform).unwrap()
        } else {
            annulus_3d(6 * n, 8, 1, r0, r1, 0.1, 0.0, Grading::Uniform).unwrap()
        }
    };
    let (a, b) = (make(24, 1.0, 1.5), make(20, 1.5, 2.0));
    let parts = [(&a, 0, 0), (&b, a.n_points(), a.n_cells())];
    let mut points = a.points().to_vec();
    points.extend_from_slice(b.points());
    let (mut faces, mut owner, mut neighbour, mut patches) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for (m, dp, dc) in parts {
        for f in 0..m.n_internal_faces() {
            faces.push(m.face_points(f).iter().map(|q| q + dp).collect::<Vec<usize>>());
            owner.push(m.owner()[f] + dc);
            neighbour.push(m.neighbour()[f] + dc);
        }
    }
    // (name in the file, its patch in the rotor block, its patch in the stator block)
    let mut names = vec![
        ("inner", Some("inner"), None),
        ("rotor_side", Some("outer"), None),
        ("stator_side", None, Some("inner")),
        ("outer", None, Some("outer")),
        ("zmin", Some("zmin"), Some("zmin")),
        ("zmax", Some("zmax"), Some("zmax")),
    ];
    if sector {
        names.push(("theta_min", Some("theta_min"), Some("theta_min")));
        names.push(("theta_max", Some("theta_max"), Some("theta_max")));
    }
    for (name, pa, pb) in names {
        let mut size = 0;
        for ((m, dp, dc), p) in parts.into_iter().zip([pa, pb]) {
            for f in p.map_or(0..0, |p| m.patch(p).unwrap().faces()) {
                faces.push(m.face_points(f).iter().map(|q| q + dp).collect());
                owner.push(m.owner()[f] + dc);
                size += 1;
            }
        }
        patches.push((name.to_string(), PatchKind::Generic, size));
    }
    let mut out = Mesh::from_face_lists(points, faces, owner, neighbour, patches).unwrap();
    out.add_cell_zone("rotor", (0..a.n_cells()).collect()).unwrap();
    out
}

fn folder(tag: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("f1270_{}_{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn write(m: Mesh, path: &Path) {
    let file = NativeMesh {
        mesh: Some(m),
        ..Default::default()
    };
    write_file(path, &file).unwrap();
}

fn report(dir: &Path, text: &str) -> Report {
    validate(&Input {
        text,
        is_json: false,
        solid: false,
        base_dir: dir,
        root: dir,
        confine: &|_, _| Ok(()),
    })
}

/// The error-level diagnostics as `code path`.
fn errors(r: &Report) -> Vec<String> {
    r.diagnostics
        .iter()
        .filter(|d| d["severity"] == "error")
        .map(|d| format!("{} {}", d["code"], d["path"]).replace('"', ""))
        .collect()
}

#[test]
fn j1_a_case_that_runs_has_no_error() {
    let dir = folder("j1");
    write(blocks(true), &dir.join("sector.rcfdmesh"));
    write(blocks(false), &dir.join("full.rcfdmesh"));
    let cases = [
        ("sector, sliding", generated("sector_", true, true)),
        ("sector, frozen", generated("sector_", true, false)),
        ("annulus, sliding", generated("", false, true)),
        ("annulus, frozen", generated("", false, false)),
        ("planar, sliding", PLANAR.to_string()),
        ("named sector, sliding", named("sector.rcfdmesh", true)),
        ("named annulus, sliding", named("full.rcfdmesh", false)),
    ];
    let mut good = 0;
    for (name, text) in &cases {
        let mut sim = Simulation::new(&Case::parse_toml_in(text, &dir).unwrap()).unwrap_or_else(|d| panic!("{d:?}"));
        let runs = sim.run(3) == 3 && sim.failure().is_none();
        let e = errors(&report(&dir, text));
        let ok = runs && e.is_empty();
        println!("J1: {name}: 3 steps run: {runs}; errors {e:?}: {}", verdict(ok));
        good += ok as usize;
    }
    println!("J1: {good} of {}: {}", cases.len(), verdict(good == cases.len()));
    assert_eq!(good, cases.len());
}

#[test]
fn j2_the_reserved_names_that_no_join_made_keep_mg002() {
    let dir = folder("j2");
    let mut topo = box_2d(8, 8, 1.0, 1.0, false, false).unwrap().topology().clone();
    let end = topo.owner.len();
    for name in [WRAP_A, WRAP_B] {
        let mut p = topo.patches[0].clone();
        (p.name, p.start, p.size) = (name.to_string(), end, 0);
        topo.patches.push(p);
    }
    write(Mesh::from_topology(topo).unwrap(), &dir.join("box.rcfdmesh"));
    let text = PLANAR.replace("generator = \"box_2d\"", "source = \"file\"\nfile = \"box.rcfdmesh\"");
    let cut = text.find("nx = 20").unwrap()..text.find("[physics]").unwrap();
    let text = text.replace(&text[cut], "\n");
    let e = errors(&report(&dir, &text));
    let got: Vec<&String> = e.iter().filter(|x| x.starts_with("MG002")).collect();
    let want = [
        format!("MG002 boundaries.{WRAP_A}"),
        format!("MG002 boundaries.{WRAP_B}"),
    ];
    let ok = got == want.iter().collect::<Vec<_>>();
    println!("J2: errors {e:?}; limit exactly the 2 MG002 {want:?}: {}", verdict(ok));
    assert!(ok);
}

/// The box of ADR 0008's particle run, one-way, steady; `more` is put before the injection.
fn particles(more: &str) -> String {
    let walls: String = ["xmin", "xmax", "ymin"]
        .iter()
        .map(|p| format!("[boundaries.{p}]\nvelocity = \"fixed\"\n"))
        .collect();
    format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = 20\nny = 20\nlx = 1.0\nly = 1.0\n[physics]\nnu = 0.01\nrho = 1.0\n{walls}[boundaries.ymax]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n[solver]\nalgorithm = \"simple\"\nmax_iterations = 60\n[particles]\nenabled = true\ndensity = 1000.0\ngravity = false\nend_time = 0.3\ndt = 0.01\n{more}[particles.injection.p]\nkind = \"point\"\nposition = [0.3, 0.7, 0.0]\nrate = 50.0\nend_time = 0.2\nvelocity_mode = \"fluid\"\ndiameter = 1.0e-3\n"
    )
}

/// The conditions named by the VC240 diagnostics.
fn requirements(r: &Report) -> Vec<String> {
    let hit = r.diagnostics.iter().filter(|d| d["code"] == "VC240");
    hit.map(|d| d["condition"].as_str().unwrap_or("").to_string()).collect()
}

/// Does the case run 3 steps?
fn runs(text: &str) -> bool {
    let mut sim = Simulation::new(&Case::parse_toml(text).unwrap()).unwrap_or_else(|d| panic!("{d:?}"));
    sim.run(3) == 3 && sim.failure().is_none()
}

#[test]
fn j4_an_optional_group_that_is_not_there_is_off() {
    let dir = folder("j4");
    let text = particles("");
    let (ran, e) = (runs(&text), errors(&report(&dir, &text)));
    let mut ok = ran && e.is_empty();
    println!(
        "J4: none of the groups: 3 steps run: {ran}; errors {e:?}: {}",
        verdict(ok)
    );
    for (group, id) in [
        ("evaporation", "pa_evaporation"),
        ("breakup", "pa_breakup"),
        ("dispersion_from_model", "pa_dispersion"),
    ] {
        let got = requirements(&report(
            &dir,
            &particles(&format!("[particles.{group}]\nenabled = true\n")),
        ));
        let hit = got == [id];
        println!("J4: {group} enabled: VC240 of {got:?}: {}", verdict(hit));
        ok &= hit;
    }
    assert!(ok);
}

#[test]
fn j5_the_plugin_rsm_runs_with_piso() {
    let dir = folder("j5");
    let text = |key: &str| {
        format!(
            "[mesh]\ngenerator = \"box_2d\"\nnx = 4\nny = 4\nlx = 1.0\nly = 1.0\nperiodic_x = true\nperiodic_y = true\n[physics]\nnu = 0.001\n[solver]\nalgorithm = \"piso\"\nconvection = \"upwind\"\ndt = 0.0001\nend_time = 1.0\n[turbulence]\nmodel = \"plugin\"\nplugin = \"{key}\"\nk_initial = 1.0\nepsilon_initial = 1.0\n"
        )
    };
    let (ran, e) = (runs(&text("rsm")), errors(&report(&dir, &text("rsm"))));
    let other = requirements(&report(&dir, &text("k_omega_sst")));
    let ok = ran && e.is_empty() && other == ["tu_plugin"];
    println!(
        "J5: rsm: 3 steps run: {ran}; errors {e:?}; k_omega_sst: VC240 of {other:?}: {}",
        verdict(ok)
    );
    assert!(ok);
}

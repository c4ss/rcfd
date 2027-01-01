//! F-1764, ADR 1820, part A: on tetrahedra the limited schemes of `turbulence.convection` run away, so the rule SV309 and the
//! message of a runaway send a user to `upwind` there. Every case text is a `format!` template, so `rules_w19c` E2 does not
//! evaluate it.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_api::turbulence_range::RangeWatch;
use serde_json::json;

const UNLIMITED: [&str; 4] = ["central", "blended", "linear_upwind", "quick"];

/// The fix and the text of SV309.
fn rule(source: &str, scheme: &str) -> Option<(String, String)> {
    let mut case = Case::default();
    for (key, value) in [
        ("mesh.source", source),
        ("turbulence.model", "k_omega_sst"),
        ("turbulence.convection", scheme),
    ] {
        case.set(key, json!(value)).unwrap();
    }
    let all = rcfd_api::rules::check_case(&case, None);
    let found = all.into_iter().find(|d| d.id == "SV309")?;
    let fix = found.fix.expect("a fix");
    assert_eq!(fix["path"], "turbulence.convection");
    Some((fix["value"].as_str().unwrap().to_string(), found.message))
}

#[test]
fn a1_a_mesh_from_a_file_is_sent_to_upwind() {
    for scheme in UNLIMITED {
        let (fix, text) = rule("file", scheme).expect(scheme);
        assert_eq!(fix, "upwind", "A-1 {scheme}");
        assert!(
            text.contains("On a mesh with tetrahedra take \"upwind\""),
            "A-1 {scheme}: {text}"
        );
    }
    assert!(rule("file", "upwind").is_none(), "A-1: the fix silences the rule");
}

#[test]
fn a2_a_generated_mesh_keeps_its_fix() {
    for scheme in UNLIMITED {
        assert_eq!(
            rule("generator", scheme).expect(scheme).0,
            "tvd_van_leer",
            "A-2 {scheme}"
        );
    }
}

/// A stream of speed 1 everywhere over a wall that moves along, on a free mesh of tetrahedra.
fn stream(scheme: &str) -> Case {
    let file = format!("{}/tests/data/f1764_free_tetrahedra.msh", env!("CARGO_MANIFEST_DIR")).replace('\\', "/");
    let text = format!(
        "[mesh]\nsource = \"file\"\nfile = \"{file}\"\n[physics]\nnu = 1e-7\nrho = 1.0\n[initial]\nvelocity = [1.0, 0.0, 0.0]\n\
         [solver]\nalgorithm = \"simplec\"\nalpha_u = 0.8\nvelocity_correction = \"face_flux\"\nconvection = \"linear_upwind\"\n\
         linear_upwind_gradient = \"point_neighbours\"\nlinear_upwind_limiter = \"barth_jespersen\"\nmax_iterations = 20\n\
         [turbulence]\nmodel = \"k_omega_sst\"\nconvection = \"{scheme}\"\n\
         [boundaries.xmin]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\nturbulence = \"inlet\"\n\
         turbulence_spec = \"values\"\nk_value = 1e-4\nomega_value = 10.0\n\
         [boundaries.xmax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n\
         [boundaries.ymin]\nvelocity = \"moving_wall\"\nvelocity_value = [1.0, 0.0, 0.0]\n\
         [boundaries.ymax]\nvelocity = \"symmetry\"\n[boundaries.zmin]\nvelocity = \"symmetry\"\n\
         [boundaries.zmax]\nvelocity = \"symmetry\"\n"
    );
    Case::parse_toml(&text).unwrap_or_else(|e| panic!("{e:?}\n{text}"))
}

const TETRAHEDRA: &str = "on a mesh with tetrahedra take turbulence.convection = \"upwind\"";

#[test]
fn a3_the_runaway_on_tetrahedra_names_them() {
    let mut sim = Simulation::new(&stream("tvd_van_leer")).unwrap_or_else(|e| panic!("{e:?}"));
    sim.run(20);
    let found = sim.turbulence_runaway().expect("A-3: a runaway within 20 iterations");
    println!("A-3: {}", found.message());
    assert!(found.message().contains(TETRAHEDRA), "{}", found.message());
}

#[test]
fn a3_bricks_and_upwind_do_not_get_it() {
    use rcfd_fv::{FvGeometry, ScalarField, VectorField};
    let advised = |mesh: rcfd_mesh::mesh::Mesh, case: &Case| {
        let geom = FvGeometry::new(std::sync::Arc::new(mesh)).unwrap();
        let mut omega = ScalarField::uniform("omega", &geom, 1.0);
        let u = VectorField::uniform("U", &geom, [0.0; 3]);
        let mut watch = RangeWatch::default();
        watch.start(&geom, &[], &[("omega", &omega)]);
        omega.values[3] = 1e9;
        assert!(watch.observe(&geom, &u, &[("omega", &omega)], 1));
        watch.advise(case);
        watch.found().unwrap().message()
    };
    let tetrahedra = || {
        let sim = Simulation::new(&stream("upwind")).unwrap();
        (*sim.geom.mesh).clone()
    };
    let bricks = advised(rcfd_mesh::gen::cavity_2d(2, 1.0).unwrap(), &stream("tvd_van_leer"));
    assert!(!bricks.contains("tetrahedra"), "{bricks}");
    let upwind = advised(tetrahedra(), &stream("upwind"));
    assert!(!upwind.contains("tetrahedra"), "{upwind}");
    let limited = advised(tetrahedra(), &stream("tvd_van_leer"));
    assert!(limited.contains(TETRAHEDRA), "{limited}");
}

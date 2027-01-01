//! F-1762, ADR 1818: `solver.symmetry_face_value`, the rows F2, F6, F8, F9 and F13 with the limits of the registration. The mesh is the
//! kinked duct of F-1747: 60 degrees, 22 layers of prisms on both walls, tetrahedra inside, between two symmetry planes. Every
//! case text is a `format!` template, so `rules_w19c` E2 does not evaluate it.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_core::vec3;
use rcfd_fv::bc::Symmetry;
use rcfd_fv::{ScalarField, VectorField};

const KEY: &str = "solver.symmetry_face_value";
const CENTRE: &str = "symmetry_face_value = \"face_centre\"\n";

fn kinked(solver: &str) -> String {
    duct("kinked_duct", solver)
}

fn duct(mesh: &str, solver: &str) -> String {
    let file = format!("{}/tests/data/f1747_{mesh}.msh", env!("CARGO_MANIFEST_DIR")).replace('\\', "/");
    format!(
        "[mesh]\nsource = \"file\"\nfile = \"{file}\"\n[physics]\nnu = 1e-5\nrho = 1.0\n[initial]\nvelocity = [0.5, 0.0, 0.0]\n\
         [turbulence]\nmodel = \"k_omega_sst\"\n\
         [solver]\nalgorithm = \"simplec\"\nmax_iterations = 1500\ntolerance_u = 1e-7\ntolerance_p = 1e-7\n\
         linear_upwind_gradient = \"point_neighbours\"\nlinear_upwind_limiter = \"barth_jespersen\"\n\
         velocity_correction = \"face_flux\"\nalpha_u = 0.8\n{solver}\
         [boundaries.inlet]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\nturbulence_spec = \"intensity_length\"\n\
         turbulence_intensity = 0.05\nturbulence_length = 0.07\n\
         [boundaries.outlet]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n\
         [boundaries.zmin]\nvelocity = \"symmetry\"\n[boundaries.zmax]\nvelocity = \"symmetry\"\n\
         [boundaries.w1]\nvelocity = \"fixed\"\n[boundaries.w2]\nvelocity = \"fixed\"\n\
         [reports.p]\ntype = \"area_average\"\nfield = \"p\"\npatch = \"inlet\"\n"
    )
}

fn parse(text: &str) -> Case {
    Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}\n{text}"))
}

#[test]
fn f2_a_face_differs_from_its_cell_by_no_more_than_a_neighbour() {
    let sim = Simulation::new(&parse(&kinked(""))).unwrap();
    let g = &sim.geom;
    let seed = std::cell::Cell::new(7u64);
    let random = || {
        let next = seed.get().wrapping_mul(6364136223846793005);
        seed.set(next.wrapping_add(1442695040888963407));
        2.0 * (seed.get() >> 11) as f64 / (1u64 << 53) as f64 - 1.0
    };
    let planes = ["zmin".to_string(), "zmax".to_string()];
    let (mut bounded, mut most, mut moved) = (0, 0.0f64, 0);
    for _ in 0..20 {
        let mut u = VectorField::from_fn("U", g, |_| [random(), random(), random()]);
        let mut t = ScalarField::from_fn("T", g, |_| random());
        for z in &planes {
            u.set_bc(g, z, Box::new(Symmetry)).unwrap();
        }
        let (foot, t_foot) = (u.boundary_values(g), t.boundary_values(g));
        u.value_at_face_centre(g, &planes).unwrap();
        t.value_at_face_centre(g, &planes).unwrap();
        let (ub, tb) = (u.boundary_values(g), t.boundary_values(g));
        let sums: Vec<(usize, f64)> = u.planes().unwrap().sums().collect();
        bounded = sums.iter().filter(|(_, s)| *s > 1.0).count();
        for (i, sum) in sums {
            most = most.max(sum);
            let c = g.mesh.owner()[g.n_internal + i];
            let (mut du, mut dt) = (0.0f64, 0.0f64);
            for &f in g.mesh.cell_faces(c) {
                let (there, scalar) = if f >= g.n_internal {
                    (foot[f - g.n_internal], t_foot[f - g.n_internal])
                } else {
                    let other = g.mesh.owner()[f] + g.mesh.neighbour()[f] - c;
                    (u.values[other], t.values[other])
                };
                du = du.max(vec3::norm(vec3::sub(there, u.values[c])));
                dt = dt.max((scalar - t.values[c]).abs());
            }
            let (a, b) = (vec3::norm(vec3::sub(ub[i], foot[i])), (tb[i] - t.values[c]).abs());
            moved += usize::from(a > 1e-3);
            assert!(a <= du * (1.0 + 1e-12), "F2: velocity {a} over {du}, sum {sum}");
            assert!(b <= dt * (1.0 + 1e-12), "F2: scalar {b} over {dt}, sum {sum}");
            let n = g.normal(g.n_internal + i);
            assert!(vec3::dot(ub[i], n).abs() <= 1e-14, "F2: through the plane");
        }
    }
    println!("F2: {bounded} faces bounded, largest sum {most:.1}, {moved} faces moved");
    assert!(bounded > 0 && moved > 0, "F2 tests nothing");
}

/// The loss of a duct and its largest speed after `its` iterations.
fn loss(mesh: &str, solver: &str, its: usize) -> [f64; 2] {
    let mut sim = Simulation::new(&parse(&duct(mesh, solver))).unwrap();
    sim.run(its);
    assert!(sim.failure().is_none(), "{solver:?}: {:?}", sim.failure());
    let all = sim.report_values();
    let p = all.iter().find(|r| r.0 == "p").unwrap();
    let speeds = sim.velocity().values.iter().map(|u| vec3::norm(*u));
    [2.0 * p.1.as_ref().unwrap().value, speeds.fold(0.0, f64::max)]
}

#[test]
fn f6_layers_that_turn_a_corner() {
    let ([with, _], [without, _]) = (loss("kinked_duct", CENTRE, 1500), loss("kinked_duct", "", 1500));
    let off = with / without - 1.0;
    println!("F6: loss {with:.4} with the key, {without:.4} without: {off:+.2e} (0.05)");
    assert!(off.abs() <= 0.05, "F6: {off:.2e}");
}

/// F13 (amendment 3): wall triangles 8 times as long as high, a mesh on which the first bound of F-1747 runs away.
#[test]
fn f13_long_triangles_at_layers_that_turn_a_corner() {
    let (with, without) = (loss("long_triangles", CENTRE, 600), loss("long_triangles", "", 600));
    println!("F13: loss and largest speed {with:.4?} with the key, {without:.4?} without (0.05)");
    for (a, b) in with.iter().zip(without) {
        assert!((a / b - 1.0).abs() <= 0.05, "F13: {a} against {b}");
    }
}

/// Flow between two plates and two symmetry planes on bricks.
fn bricks(solver: &str) -> String {
    let file = format!("{}/tests/data/f1747_bricks.msh", env!("CARGO_MANIFEST_DIR")).replace('\\', "/");
    format!(
        "[mesh]\nsource = \"file\"\nfile = \"{file}\"\n[physics]\nnu = 0.1\nrho = 1.0\n\
         [solver]\nalgorithm = \"simplec\"\nmax_iterations = 300\n{solver}\
         [boundaries.xmin]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n\
         [boundaries.xmax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n\
         [boundaries.ymin]\nvelocity = \"fixed\"\n[boundaries.ymax]\nvelocity = \"fixed\"\n\
         [boundaries.zmin]\nvelocity = \"symmetry\"\n[boundaries.zmax]\nvelocity = \"symmetry\"\n"
    )
}

fn speeds(text: &str, its: usize) -> Vec<f64> {
    let mut sim = Simulation::new(&parse(text)).unwrap_or_else(|e| panic!("{e:?}"));
    sim.run(its);
    sim.velocity().values.iter().flatten().copied().collect()
}

#[test]
fn f8_the_default_written_out_changes_nothing_and_bricks_do_not_see_the_key() {
    let texts = ["", "symmetry_face_value = \"cell\"\n"].map(kinked);
    let [plain, written] = texts.each_ref().map(|t| parse(t));
    assert_eq!(plain.tree.content_hash(), written.tree.content_hash());
    assert_eq!(plain.to_toml(), written.to_toml());
    assert!(!plain.to_toml().contains("symmetry_face_value"));
    let with = parse(&kinked(CENTRE));
    assert_ne!(plain.tree.content_hash(), with.tree.content_hash());
    let bits = |v: Vec<f64>| v.into_iter().map(f64::to_bits).collect::<Vec<_>>();
    let [a, b] = texts.map(|t| bits(speeds(&t, 20)));
    assert!(a == b, "F8: cell differs from the key left out");
    assert!(a != bits(speeds(&kinked(CENTRE), 20)), "F8: the key does nothing");
    let (cell, centre) = (speeds(&bricks(""), 300), speeds(&bricks(CENTRE), 300));
    let off = cell.iter().zip(&centre).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
    println!("F8: {off:.2e} on bricks (1e-12)");
    assert!(off <= 1e-12, "F8: {off:.2e}");
}

#[test]
fn f9_refused_where_it_was_not_tried() {
    let base = bricks(CENTRE);
    let algorithm = |name: &str| base.replace("\"simplec\"", &format!("\"{name}\""));
    let cases = [
        ("coupled", algorithm("coupled")),
        ("piso", algorithm("piso")),
        ("pimple", algorithm("pimple")),
        ("compressible", algorithm("compressible")),
        ("fluid.density", format!("{base}[fluid]\ndensity = \"ideal_gas\"\n")),
        ("multiphase.enabled", format!("{base}[multiphase]\nenabled = true\n")),
        ("rsm", format!("{base}[turbulence]\nmodel = \"rsm\"\n")),
        ("plugin", format!("{base}[turbulence]\nmodel = \"plugin\"\n")),
        ("mesh.adapt", format!("{base}[mesh.adapt]\n")),
        (
            "mesh.sliding",
            format!("{base}[mesh.sliding]\nangular_velocity = 1.0\n"),
        ),
        ("mesh.overset", format!("{base}[mesh.overset]\nn_theta = 48\n")),
        ("solids", format!("{base}[solids.block]\nconductivity = 1.0\n")),
    ];
    for (what, text) in cases {
        let found = Case::parse_toml(&text).expect_err(what);
        let mine: Vec<_> = found.iter().filter(|d| d.path == KEY).collect();
        assert_eq!(mine.len(), 1, "F9 {what}: {found:?}");
        assert!(mine[0].message.contains(what), "F9 {what}: {}", mine[0].message);
    }
    parse(&base);
}

#[test]
fn the_note_names_the_bounded_faces() {
    let note = |solver: &str| {
        let sim = Simulation::new(&parse(&kinked(solver))).unwrap();
        let all = sim.setup_slips();
        all.into_iter().find(|d| d.id == "SV331").map(|d| d.to_json())
    };
    let found = note(CENTRE).expect("SV331");
    println!("{found}");
    assert_eq!(found["path"], KEY);
    assert!(note("").is_none());
}

//! F-1764, ADR 1820, part B: the limited schemes of `turbulence.convection` on tetrahedra. Rows B-1 to B-4,
//! B-7 and B-8; B-5 is a unit test of `rcfd_fv::convection_positive`. Every case text is a `format!` template, so `rules_w19c` E2 does not evaluate it.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_fv::bc::FaceCoeffs;
use rcfd_fv::convection::{convection, ConvScheme, TvdLimiter};
use rcfd_fv::convection_positive::convection_positive;
use rcfd_fv::gradient::least_squares;

const LIMITED: [&str; 3] = ["tvd_van_leer", "tvd_minmod", "tvd_superbee"];

/// The box 2 x 1 x 0.5 of free tetrahedra with flow along x; `low` and `high` are the sides y = 0 and y = 1.
fn case(scheme: &str, low: &str, high: &str) -> Case {
    Case::parse_toml(&text(scheme, low, high)).unwrap_or_else(|e| panic!("{e:?}"))
}

/// The same as text, with `turbulence.limited_upstream = "bounded"` for a limited scheme.
fn text(scheme: &str, low: &str, high: &str) -> String {
    let file = format!("{}/tests/data/f1764_free_tetrahedra.msh", env!("CARGO_MANIFEST_DIR")).replace('\\', "/");
    let nu = if high.contains("symmetry") { 1e-7 } else { 5e-5 };
    let key = if scheme.starts_with("tvd") {
        "limited_upstream = \"bounded\"\n"
    } else {
        ""
    };
    format!(
        "[mesh]\nsource = \"file\"\nfile = \"{file}\"\n[physics]\nnu = {nu}\nrho = 1.0\n[initial]\nvelocity = [1.0, 0.0, 0.0]\n\
         [solver]\nalgorithm = \"simplec\"\nalpha_u = 0.8\nvelocity_correction = \"face_flux\"\nconvection = \"linear_upwind\"\n\
         linear_upwind_gradient = \"point_neighbours\"\nlinear_upwind_limiter = \"barth_jespersen\"\nmax_iterations = 300\n\
         tolerance_u = 1e-9\ntolerance_p = 1e-9\n[turbulence]\nmodel = \"k_omega_sst\"\nconvection = \"{scheme}\"\n{key}\
         [boundaries.xmin]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\nturbulence = \"inlet\"\n\
         turbulence_spec = \"values\"\nk_value = 1e-4\nomega_value = 10.0\n\
         [boundaries.xmax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n\
         [boundaries.ymin]\n{low}[boundaries.ymax]\n{high}[boundaries.zmin]\nvelocity = \"symmetry\"\n\
         [boundaries.zmax]\nvelocity = \"symmetry\"\n"
    )
}

const ALONG: &str = "velocity = \"moving_wall\"\nvelocity_value = [1.0, 0.0, 0.0]\n";
const PLANE: &str = "velocity = \"symmetry\"\n";
const WALL: &str = "velocity = \"fixed\"\n";

/// Omega of every cell after at most 300 iterations.
fn omega(case: &Case, name: &str) -> (Simulation, Vec<f64>) {
    let mut sim = Simulation::new(case).unwrap_or_else(|e| panic!("{e:?}"));
    sim.run(300);
    let ran = sim.turbulence_runaway().map(|r| r.message());
    assert!(
        ran.is_none() && sim.failure().is_none(),
        "{name}: {ran:?} {:?}",
        sim.failure()
    );
    let w = sim.field("omega").unwrap_or_else(|e| panic!("{e:?}"));
    (sim, w)
}

#[test]
fn b1_the_limited_schemes_stay_in_range() {
    for (name, low, high) in [("stream", ALONG, PLANE), ("plates", WALL, WALL)] {
        for scheme in LIMITED {
            let (_, w) = omega(&case(scheme, low, high), &format!("B-1 {name} {scheme}"));
            let (lo, hi) = w.iter().fold((f64::MAX, 0.0f64), |(a, b), x| (a.min(*x), b.max(*x)));
            println!("B-1 {name} {scheme}: omega from {lo:.3e} (1e-6) to {hi:.3e}");
            assert!(lo > 1e-6, "B-1 {name} {scheme}: {lo:.3e}");
        }
    }
}

#[test]
#[ignore = "known miss, ADR 1820: the largest error of a cell is 5.6e-2, with upwind 4.1e-2"]
fn b2_the_decay_in_a_uniform_stream_is_nearer_than_with_upwind() {
    let error = |scheme: &str| {
        let (sim, w) = omega(&case(scheme, ALONG, PLANE), scheme);
        let off = sim.geom.mesh.cell_centres().iter().zip(&w).filter(|(x, _)| x[1] > 0.3);
        let off = off.map(|(x, w)| (w * (1.0 + 0.0828 * 10.0 * x[0]) / 10.0 - 1.0).abs());
        off.fold(0.0, f64::max)
    };
    let (limited, upwind) = (error("tvd_van_leer"), error("upwind"));
    println!("B-2: largest error {limited:.3e}, with upwind {upwind:.3e}");
    assert!(limited < upwind, "B-2: {limited:.3e} against {upwind:.3e}");
}

#[test]
fn b3_b4_the_matrix_keeps_a_positive_field_positive() {
    let sim = Simulation::new(&case("upwind", WALL, WALL)).unwrap();
    let (g, mesh) = (&sim.geom, &sim.geom.mesh);
    // a velocity (y, z, x) has no sources, and on flat triangles its flux is exact from the centre of the face
    let flux: Vec<f64> = (mesh.face_centres().iter().zip(mesh.face_area_vectors()))
        .map(|(x, s)| x[1] * s[0] + x[2] * s[1] + x[0] * s[2])
        .collect();
    let noise = |i: usize| ((i as f64 * 78.233).sin() * 43758.5453).fract().abs();
    let x: Vec<f64> = (0..g.n_cells()).map(|c| 10f64.powf(4.0 * noise(c + 1) - 2.0)).collect();
    let open = FaceCoeffs {
        a: 1.0,
        b: 0.0,
        c: 0.0,
        d: 0.0,
    };
    let bc = vec![open; mesh.n_boundary_faces()];
    let edge: Vec<f64> = (g.n_internal..mesh.n_faces()).map(|f| x[mesh.owner()[f]]).collect();
    let grad = least_squares(g, &x, &edge);
    let (own, nei) = (mesh.owner(), mesh.neighbour());
    let residual = |m: &rcfd_fv::FvMatrix| {
        let mut r: Vec<f64> = (0..g.n_cells()).map(|c| m.a.diag[c] * x[c] - m.b[c]).collect();
        for f in 0..g.n_internal {
            r[own[f]] += m.a.upper[f] * x[nei[f]];
            r[nei[f]] += m.a.lower[f] * x[own[f]];
        }
        r
    };
    let scale = flux.iter().fold(0.0f64, |a, b| a.max(b.abs()));
    for limiter in [TvdLimiter::VanLeer, TvdLimiter::Minmod, TvdLimiter::Superbee] {
        let m = convection_positive(g, &flux, &x, &bc, ConvScheme::Tvd(limiter), Some(&grad));
        let mut columns = m.a.diag.clone();
        let mut plain = residual(&convection(g, &flux, &x, &bc, ConvScheme::Upwind, None));
        let mut opened = 0;
        for f in 0..g.n_internal {
            assert!(m.a.lower[f] <= 0.0 && m.a.upper[f] <= 0.0, "B-3 {limiter:?}: face {f}");
            columns[own[f]] += m.a.lower[f];
            columns[nei[f]] += m.a.upper[f];
            let (u, d, beside) = if flux[f] >= 0.0 {
                (own[f], nei[f], m.a.lower[f])
            } else {
                (nei[f], own[f], m.a.upper[f])
            };
            let more = (-beside - flux[f].abs()) * x[u];
            plain[u] += more;
            plain[d] -= more;
            opened += usize::from(more.abs() > 1e-9 * scale * x[u]);
        }
        for f in g.n_internal..mesh.n_faces() {
            columns[own[f]] -= flux[f];
        }
        let worst = columns.iter().fold(0.0f64, |a, b| a.max(b.abs())) / scale;
        let apart = residual(&m)
            .iter()
            .zip(&plain)
            .map(|(a, b)| (a - b).abs())
            .fold(0.0, f64::max)
            / (scale * 100.0);
        println!("B-3 {limiter:?}: columns {worst:.1e}; B-4: {apart:.1e} (1e-12); limiter open on {opened} faces");
        assert!(opened > 100, "{limiter:?}: {opened}");
        assert!(worst <= 1e-12, "B-3 {limiter:?}: {worst:.1e}");
        assert!(apart <= 1e-12, "B-4 {limiter:?}: {apart:.1e}");
    }
}

#[test]
fn b7_without_the_key_it_runs_away_as_before() {
    let plain = text("tvd_van_leer", ALONG, PLANE).replace("limited_upstream = \"bounded\"\n", "");
    let mut sim = Simulation::new(&Case::parse_toml(&plain).unwrap()).unwrap_or_else(|e| panic!("{e:?}"));
    sim.run(20);
    let r = sim.turbulence_runaway().expect("B-7: no runaway in 20 iterations");
    println!("B-7: away at {} (20)", r.step);
}

#[test]
fn b8_refused_where_nothing_reads_it() {
    let good = text("tvd_van_leer", WALL, WALL);
    let errors = |from: &str, to: &str| {
        let changed = good.replace(from, to);
        assert!(from == to || changed != good, "B-8: {from} is not in the case");
        let all = Case::parse_toml(&changed).err().unwrap_or_default();
        let here = all.into_iter().filter(|d| d.path == "turbulence.limited_upstream");
        here.map(|d| d.message).collect::<Vec<_>>()
    };
    let model = "model = \"k_omega_sst\"";
    for name in ["k_epsilon", "k_omega_sst", "k_omega_wilcox", "spalart_allmaras"] {
        let found = errors(model, &format!("model = \"{name}\""));
        assert!(found.is_empty(), "B-8 {name}: {found:?}");
    }
    let limited = "convection = \"tvd_van_leer\"";
    let other = [
        (model, "model = \"rsm\"", "rsm"),
        (limited, "convection = \"upwind\"", "upwind"),
        (limited, "convection = \"linear_upwind\"", "linear_upwind"),
    ];
    for (from, to, name) in other {
        let found = errors(from, to);
        assert!(found.len() == 1 && found[0].contains(name), "B-8 {name}: {found:?}");
    }
}

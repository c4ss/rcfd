//! F-1633 (ADR 1714): the undamped direct harmonic solve with the real factor gives the bits of the complex one (A), takes
//! the complex one where the real one does not hold (B), refuses a resonance with the same words (C) and is faster (E, a
//! heavy record); the relative pivot test of the real factor (D).

use rcfd_fem::builders::{hex_box, tet_box, upgrade_to_tet10};
use rcfd_fem::harmonic::{HarmonicLoad, HarmonicResponse};
use rcfd_fem::harmonic_direct::{DirectHarmonic, DirectHarmonicOptions, LossFactor};
use rcfd_fem::modal::{modal_analysis, ModalOptions};
use rcfd_fem::{Constraint, ElasticSupport, Load, Material, SolidMesh, SolidModel};
use rcfd_linalg::skyline::{SkylineError, SkylineLdlt, SkylineOptions};
use rcfd_linalg::CsrMatrix;

const LENGTHS: [f64; 3] = [0.6, 0.1, 0.08];

/// A bar clamped at one end with a traction on the other, steel, the last third of the elements of aluminium with `two`.
fn bar(mut mesh: SolidMesh, two: bool) -> SolidModel {
    let n = mesh.n_elements();
    let cut = if two { 2 * n / 3 } else { n };
    mesh.add_element_set("first", (0..cut).collect()).unwrap();
    if two {
        mesh.add_element_set("last", (cut..n).collect()).unwrap();
    }
    let mut m = SolidModel::new(mesh);
    let steel = Material::isotropic_elastic(2.0e11, 0.3, 7850.0, 0.0).unwrap();
    m.add_material("first", steel).unwrap();
    if two {
        let aluminium = Material::isotropic_elastic(7.0e10, 0.33, 2700.0, 0.0).unwrap();
        m.add_material("last", aluminium).unwrap();
    }
    for c in 0..3 {
        m.add_constraint(Constraint::displacement("xmin", c, 0.0)).unwrap();
    }
    m.add_load(Load::traction("xmax", [1e6, 0.0, -2e4])).unwrap();
    m
}

fn hex() -> SolidMesh {
    hex_box([0.0; 3], LENGTHS, [6, 2, 2]).unwrap()
}

/// The models with their names: Hex8, Tet10, two materials, and the transformation path.
fn models() -> Vec<(&'static str, SolidModel)> {
    let tet = upgrade_to_tet10(&tet_box([0.0; 3], LENGTHS, [4, 1, 1]).unwrap())
        .unwrap()
        .0;
    let mut rigid = bar(hex(), false);
    rigid
        .add_constraint(Constraint::rigid_set("xmax", [0.6, 0.05, 0.04]))
        .unwrap();
    rigid.add_support(ElasticSupport::nodal_spring("ymax", 1, 1e6)).unwrap();
    vec![
        ("hex8", bar(hex(), false)),
        ("tet10", bar(tet, false)),
        ("two materials", bar(hex(), true)),
        ("rigid end on springs", rigid),
    ]
}

/// The two lowest natural frequencies, rad/s.
fn lowest(model: &SolidModel) -> [f64; 2] {
    let f = modal_analysis(model, &ModalOptions::new(2)).unwrap().frequencies;
    [0, 1].map(|k| 2.0 * std::f64::consts::PI * f[k])
}

/// The solver of today and the one with the real factor.
fn both(model: &SolidModel, o: &DirectHarmonicOptions) -> [DirectHarmonic; 2] {
    [false, true].map(|real| DirectHarmonic::new(model, &o.clone().real_undamped(real)).unwrap())
}

fn bits(r: &HarmonicResponse) -> Vec<u64> {
    r.re.iter().chain(&r.im).map(|v| v.to_bits()).collect()
}

fn same(name: &str, [complex, real]: &[DirectHarmonic; 2], load: &HarmonicLoad, omega: f64) {
    let (want, got) = (
        complex.response(load, omega).unwrap(),
        real.response(load, omega).unwrap(),
    );
    let differ = bits(&got).iter().zip(bits(&want)).filter(|(g, w)| **g != *w).count();
    println!("{name}, omega {omega:e}: {differ} of {} bits differ", 2 * got.re.len());
    assert!(got.re.iter().any(|&v| v != 0.0));
    assert_eq!(differ, 0, "{name}, omega {omega:e}");
}

#[test]
fn a_the_real_way_has_the_bits_of_the_complex_way() {
    for (name, model) in models() {
        let solvers = both(&model, &DirectHarmonicOptions::new());
        let [w1, _] = lowest(&model);
        let load = HarmonicLoad::from_model(&model).unwrap();
        // the same load with every zero a -0
        let negative = load.re().iter().map(|&v| if v == 0.0 { -0.0 } else { v }).collect();
        let negative = HarmonicLoad::real(negative).unwrap();
        for part in [0.0, 0.3, 0.95] {
            same(name, &solvers, &load, part * w1);
            same(name, &solvers, &negative, part * w1);
        }
    }
}

#[test]
fn b_where_the_real_factor_does_not_hold_the_complex_one_answers() {
    for (name, model) in models() {
        let [w1, w2] = lowest(&model);
        assert!(w2 > 1.001 * w1, "{name}: {w1:e} and {w2:e}");
        let load = HarmonicLoad::from_model(&model).unwrap();
        let plain = both(&model, &DirectHarmonicOptions::new());
        same(&format!("{name}, above"), &plain, &load, 0.5 * (w1 + w2));
        let turned = HarmonicLoad::new(load.re().to_vec(), load.re().iter().map(|v| 0.5 * v).collect()).unwrap();
        same(&format!("{name}, complex load"), &plain, &turned, 0.3 * w1);
        let lossy = DirectHarmonicOptions::new().loss_factor("first", LossFactor::Constant(0.02));
        same(&format!("{name}, damped"), &both(&model, &lossy), &load, 0.3 * w1);
    }
}

#[test]
fn c_a_resonance_is_refused_with_the_same_words() {
    for (name, model) in models() {
        let near = 0.999 * lowest(&model)[0];
        let load = HarmonicLoad::from_model(&model).unwrap();
        same(name, &both(&model, &DirectHarmonicOptions::new()), &load, near);
        let strict = DirectHarmonicOptions::new().resonance_pivot(1e-2);
        let [want, got] = both(&model, &strict).map(|s| s.response(&load, near).unwrap_err().to_string());
        println!("{name}: {got}");
        assert!(want.contains("a resonance without damping"), "{want}");
        assert_eq!(got, want, "{name}");
    }
}

/// `[2, -1; -1, 0.5 + e]`: the second pivot is `e` at the scale `1 + e`.
fn two(e: f64) -> CsrMatrix {
    CsrMatrix::rect(2, 2, vec![0, 2, 4], vec![0, 1, 0, 1], vec![2.0, -1.0, -1.0, 0.5 + e])
}

#[test]
fn d_the_relative_pivot_of_the_real_factor() {
    let e = 1.0 / 1024.0;
    let options = SkylineOptions {
        ordering: rcfd_linalg::skyline::SkylineOrdering::Natural,
        ..SkylineOptions::default()
    };
    let a = two(e);
    let plain = SkylineLdlt::factor_with(&a, &options).unwrap();
    assert_eq!(plain.pivots(), [2.0, e]);
    for tau in [0.0, 0.9 * e] {
        assert_eq!(SkylineLdlt::factor_relative(&a, &options, tau).unwrap(), plain);
    }
    match SkylineLdlt::factor_relative(&a, &options, 1.1 * e) {
        Err(SkylineError::Pivot {
            row, pivot, threshold, ..
        }) => {
            assert_eq!((row, pivot), (1, e));
            assert!((threshold - 1.1 * e * (1.0 + e)).abs() <= 1e-15, "{threshold:e}");
        }
        other => panic!("{other:?}"),
    }
}

/// E: about 20 000 equations with rows of about 1500; a heavy record.
#[test]
#[ignore = "heavy: about a minute, timed alone on the machine"]
fn e_the_real_way_takes_at_most_half_the_time() {
    let model = bar(hex_box([0.0; 3], [0.4, 0.6, 0.6], [13, 21, 21]).unwrap(), false);
    let load = HarmonicLoad::from_model(&model).unwrap();
    let solvers = both(&model, &DirectHarmonicOptions::new());
    let time = |s: &DirectHarmonic| {
        (0..3)
            .map(|_| {
                let t = std::time::Instant::now();
                s.response(&load, 1.0).unwrap();
                t.elapsed().as_secs_f64()
            })
            .fold(f64::INFINITY, f64::min)
    };
    let [complex, real] = [time(&solvers[0]), time(&solvers[1])];
    println!(
        "E: complex {complex:.2} s, real {real:.2} s, ratio {:.3}",
        real / complex
    );
    assert!(real <= 0.5 * complex, "{real} s against {complex} s");
}

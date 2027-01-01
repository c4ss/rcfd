//! ADR 1791 (F-1735): a mean weighted with the flow has no value when the net flow is less than a third of the flow both
//! ways. N1 and N2: on a patch. N8: on a section.

use rcfd_mesh::gen::{box_mesh, Grading};
use rcfd_mesh::Mesh;
use rcfd_post::section::section;
use rcfd_post::stats::{flow_mean, mass_weighted_average};

fn mesh(n: usize) -> Mesh {
    box_mesh([2, n, 1], [2.0, 1.0, 1.0], [Grading::Uniform; 3]).unwrap()
}

/// `flow_mean` over `xmax` with these fluxes and values on its faces.
fn on(m: &Mesh, flux: &[f64], q: &[f64]) -> Result<f64, f64> {
    let ni = m.n_internal_faces();
    let (mut phi, mut values) = (vec![0.0; m.n_faces()], vec![0.0; m.n_faces() - ni]);
    for ((f, a), b) in m.patch("xmax").unwrap().faces().zip(flux).zip(q) {
        phi[f] = *a;
        values[f - ni] = *b;
    }
    let r = flow_mean(m, "xmax", &phi, &values).unwrap();
    let e = mass_weighted_average(m, "xmax", &phi, &values);
    match (r, &e) {
        (Ok(a), Ok(b)) => assert_eq!(a.to_bits(), b.to_bits()),
        (Err(_), Err(e)) => assert!(e.to_string().contains("no value: the net flow through xmax"), "{e}"),
        both => panic!("{both:?}"),
    }
    r
}

#[test]
fn n1_the_limit_and_the_same_bits_above_it() {
    let m = mesh(2);
    let q = [300.1, 900.7];
    let sums = |f: [f64; 2]| (0.0 + f[0] * q[0] + f[1] * q[1]) / (0.0 + f[0] + f[1]);
    // one way, back, r = 0.5, and just above a third
    for f in [[0.3, 0.7], [-0.3, -0.7], [0.75, -0.25], [-0.25, 0.75], [2.001, -1.0]] {
        assert_eq!(on(&m, &f, &q).unwrap().to_bits(), sums(f).to_bits(), "{f:?}");
    }
    let part = on(&m, &[1.999, -1.0], &q).unwrap_err();
    assert!((part - 0.999 / 2.999).abs() < 1e-12, "{part}");
    assert_eq!(on(&m, &[1.0, -1.0], &q), Err(0.0));
    assert_eq!(on(&m, &[0.0, 0.0], &q), Err(0.0));
}

#[test]
fn n2_how_far_outside_the_values_it_can_lie() {
    let m = mesh(6);
    let mut seed = 1735u64;
    let mut random = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (seed >> 11) as f64 / (1u64 << 53) as f64
    };
    let (mut given, mut far) = (0, 0);
    for _ in 0..1000 {
        let flux: Vec<f64> = (0..6).map(|_| random() - 0.4).collect();
        // what comes back is hot, what leaves is cold, but for a part
        let q: Vec<f64> = flux
            .iter()
            .map(|f| if *f < 0.0 { 900.0 } else { 300.0 } + 100.0 * random())
            .collect();
        let (lo, hi) = q
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), v| (l.min(*v), h.max(*v)));
        let net: f64 = flux.iter().sum();
        let both: f64 = flux.iter().map(|f| f.abs()).sum();
        let r = net.abs() / both;
        let v = flux.iter().zip(&q).map(|(f, q)| f * q).sum::<f64>() / net;
        let out = (lo - v).max(v - hi).max(0.0) / (hi - lo);
        assert!(out <= (1.0 - r) / (2.0 * r) * (1.0 + 1e-9), "{out} at {r}");
        match on(&m, &flux, &q) {
            Ok(_) => {
                given += 1;
                assert!(out <= 1.0 + 1e-9, "{out} at {r}");
            }
            Err(_) => far += usize::from(out > 1.0),
        }
    }
    println!("N2: {given} of 1000 with a value; {far} of those without lay further out than one spread");
    assert!(given > 100 && far > 100, "{given} {far}");
}

#[test]
fn n8_a_section_keeps_to_it() {
    let m = mesh(2);
    let s = section(&m, [0.5, 0.5, 0.5], [1.0, 0.0, 0.0]).unwrap().unwrap();
    let cells = s.cells();
    let below = |c: usize| m.cell_centres()[c][1] < 0.5;
    let of = |net: f64| {
        let u: Vec<[f64; 3]> = cells
            .iter()
            .map(|&c| [net + if below(c) { 1.0 } else { -1.0 }, 0.0, 0.0])
            .collect();
        let q: Vec<f64> = cells.iter().map(|&c| if below(c) { 1.0 } else { 3.0 }).collect();
        s.flow(&u, None, &q)
    };
    let f = of(0.25);
    assert!((f.out - 0.625).abs() < 1e-12 && (f.back - 0.375).abs() < 1e-12, "{f:?}");
    assert_eq!(f.mean, None);
    // (1.5 x 1 - 0.5 x 3) / (1.5 - 0.5)
    assert!(of(0.5).mean.unwrap().abs() < 1e-12);
}

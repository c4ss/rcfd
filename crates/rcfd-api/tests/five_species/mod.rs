//! Five gases with the usual polynomials, for the checks of ADR 1693 and ADR 1766.

use rcfd_fv::varden::{GasSpecies, SpeciesDiffusion, ThermoRange};
use rcfd_reactor::mech::Mechanism;
use rcfd_reactor::toy;

/// Name, atoms, coefficients below and above 1000 K.
type Record = (&'static str, &'static [(&'static str, f64)], [f64; 7], [f64; 7]);

/// Coefficients of nitrogen, oxygen, water, carbon dioxide and hydrogen in the usual seven-term form.
const RECORDS: [Record; 5] = [
    (
        "N2",
        &[("N", 2.0)],
        [
            3.298677,
            1.4082404e-3,
            -3.963222e-6,
            5.641515e-9,
            -2.444854e-12,
            -1020.8999,
            3.950372,
        ],
        [
            2.92664,
            1.4879768e-3,
            -5.68476e-7,
            1.0097038e-10,
            -6.753351e-15,
            -922.7977,
            5.980528,
        ],
    ),
    (
        "O2",
        &[("O", 2.0)],
        [
            3.78245636,
            -2.99673416e-3,
            9.84730201e-6,
            -9.68129509e-9,
            3.24372837e-12,
            -1063.94356,
            3.65767573,
        ],
        [
            3.28253784,
            1.48308754e-3,
            -7.57966669e-7,
            2.09470555e-10,
            -2.16717794e-14,
            -1088.45772,
            5.45323129,
        ],
    ),
    (
        "H2O",
        &[("H", 2.0), ("O", 1.0)],
        [
            4.19864056,
            -2.0364341e-3,
            6.52040211e-6,
            -5.48797062e-9,
            1.77197817e-12,
            -30293.7267,
            -0.849032208,
        ],
        [
            3.03399249,
            2.17691804e-3,
            -1.64072518e-7,
            -9.7041987e-11,
            1.68200992e-14,
            -30004.2971,
            4.9667701,
        ],
    ),
    (
        "CO2",
        &[("C", 1.0), ("O", 2.0)],
        [
            2.35677352,
            8.98459677e-3,
            -7.12356269e-6,
            2.45919022e-9,
            -1.43699548e-13,
            -48371.9697,
            9.90105222,
        ],
        [
            3.85746029,
            4.41437026e-3,
            -2.21481404e-6,
            5.23490188e-10,
            -4.72084164e-14,
            -48759.166,
            2.27163806,
        ],
    ),
    (
        "H2",
        &[("H", 2.0)],
        [
            2.34433112,
            7.98052075e-3,
            -1.9478151e-5,
            2.01572094e-8,
            -7.37611761e-12,
            -917.935173,
            0.683010238,
        ],
        [
            3.3372792,
            -4.94024731e-5,
            4.99456778e-7,
            -1.79566394e-10,
            2.00255376e-14,
            -950.158922,
            -3.20502331,
        ],
    ),
];

/// The five species as `rcfd-reactor` reads them, valid from 200 to 6000 K.
pub fn five() -> Mechanism {
    let mut thermo = String::from("THERMO ALL\n   200.000  1000.000  6000.000\n");
    for (name, atoms, low, high) in &RECORDS {
        thermo += &toy::thermo_record(name, atoms, *low, *high);
    }
    thermo += "END\n";
    let text = "ELEMENTS H C N O END\nSPECIES N2 O2 H2O CO2 H2 END\n";
    Mechanism::from_chemkin(text, Some(&thermo)).unwrap()
}

/// Species `name` of a mechanism for the solver, with diffusivity `d`.
pub fn species_of(m: &Mechanism, name: &str, d: f64) -> GasSpecies {
    let s = &m.species[m.species_index(name).unwrap()];
    let range = |r: &rcfd_reactor::mech::Nasa9Range| ThermoRange {
        t_low: r.t_low,
        t_high: r.t_high,
        a: r.a,
        b: r.b[0],
    };
    GasSpecies {
        name: name.into(),
        w: s.w,
        ranges: s.to_nasa9().iter().map(range).collect(),
        diffusion: SpeciesDiffusion::Diffusivity(d),
        relax: 1.0,
    }
}

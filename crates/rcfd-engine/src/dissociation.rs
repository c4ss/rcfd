//! Burnt gas in chemical equilibrium: enthalpy and gas constant over temperature and pressure (ADR 1642).

use rcfd_reactor::equil::equilibrium_tp;
use rcfd_reactor::mech::{Mechanism, Nasa9Range, Species, R_GAS};

/// Atomic masses of C, H, O, N and Ar in g/mol, as in NASA/TP-2002-211556.
const ATOMIC_MASS: [f64; 5] = [12.0107, 1.00794, 15.9994, 14.0067, 39.948];

/// Heats of formation of CO2 and H2O at 298.15 K, J/mol.
const COMPLETE: [f64; 2] = [-393_510.0, -241_826.0];

/// Nodes in temperature: first, distance in K, number.
const T_NODES: (f64, f64, usize) = (600.0, 50.0, 61);
/// Nodes in the logarithm of the pressure: first and last pressure in Pa, number.
const P_NODES: (f64, f64, usize) = (2.0e4, 4.0e7, 31);

/// One species of NASA/TP-2002-211556.
struct Data {
    name: &'static str,
    /// Atoms of C, H, O, N, Ar.
    atoms: [f64; 5],
    /// The nine coefficients from 200 to 1000 K.
    low: [f64; 9],
    /// The nine coefficients from 1000 to 6000 K.
    high: [f64; 9],
}

/// Coefficients of NASA/TP-2002-211556, pp. 55, 84, 85, 126, 130, 131, 152, 155, 156, 164, 165, 166.
const SPECIES: [Data; 12] = [
    Data {
        name: "AR",
        atoms: [0.0, 0.0, 0.0, 0.0, 1.0],
        low: [0.0, 0.0, 2.5, 0.0, 0.0, 0.0, 0.0, -745.375, 4.37967491],
        high: [
            20.10538475,
            -0.0599266107,
            2.500069401,
            -3.99214116e-08,
            1.20527214e-11,
            -1.819015576e-15,
            1.078576636e-19,
            -744.993961,
            4.37918011,
        ],
    },
    Data {
        name: "CO",
        atoms: [1.0, 0.0, 1.0, 0.0, 0.0],
        low: [
            14890.45326,
            -292.2285939,
            5.72452717,
            -0.00817623503,
            1.456903469e-05,
            -1.087746302e-08,
            3.027941827e-12,
            -13031.31878,
            -7.85924135,
        ],
        high: [
            461919.725,
            -1944.704863,
            5.91671418,
            -0.000566428283,
            1.39881454e-07,
            -1.787680361e-11,
            9.62093557e-16,
            -2466.261084,
            -13.87413108,
        ],
    },
    Data {
        name: "CO2",
        atoms: [1.0, 0.0, 2.0, 0.0, 0.0],
        low: [
            49436.5054,
            -626.411601,
            5.30172524,
            0.002503813816,
            -2.127308728e-07,
            -7.68998878e-10,
            2.849677801e-13,
            -45281.9846,
            -7.04827944,
        ],
        high: [
            117696.2419,
            -1788.791477,
            8.29152319,
            -9.22315678e-05,
            4.86367688e-09,
            -1.891053312e-12,
            6.33003659e-16,
            -39083.5059,
            -26.52669281,
        ],
    },
    Data {
        name: "H",
        atoms: [0.0, 1.0, 0.0, 0.0, 0.0],
        low: [0.0, 0.0, 2.5, 0.0, 0.0, 0.0, 0.0, 25473.70801, -0.446682853],
        high: [
            60.7877425,
            -0.1819354417,
            2.500211817,
            -1.226512864e-07,
            3.73287633e-11,
            -5.68774456e-15,
            3.410210197e-19,
            25474.86398,
            -0.448191777,
        ],
    },
    Data {
        name: "H2",
        atoms: [0.0, 2.0, 0.0, 0.0, 0.0],
        low: [
            40783.2321,
            -800.918604,
            8.21470201,
            -0.01269714457,
            1.753605076e-05,
            -1.20286027e-08,
            3.36809349e-12,
            2682.484665,
            -30.43788844,
        ],
        high: [
            560812.801,
            -837.150474,
            2.975364532,
            0.001252249124,
            -3.74071619e-07,
            5.9366252e-11,
            -3.6069941e-15,
            5339.82441,
            -2.202774769,
        ],
    },
    Data {
        name: "H2O",
        atoms: [0.0, 2.0, 1.0, 0.0, 0.0],
        low: [
            -39479.6083,
            575.573102,
            0.931782653,
            0.00722271286,
            -7.34255737e-06,
            4.95504349e-09,
            -1.336933246e-12,
            -33039.7431,
            17.24205775,
        ],
        high: [
            1034972.096,
            -2412.698562,
            4.64611078,
            0.002291998307,
            -6.83683048e-07,
            9.42646893e-11,
            -4.82238053e-15,
            -13842.86509,
            -7.97814851,
        ],
    },
    Data {
        name: "N",
        atoms: [0.0, 0.0, 0.0, 1.0, 0.0],
        low: [0.0, 0.0, 2.5, 0.0, 0.0, 0.0, 0.0, 56104.6378, 4.193905036],
        high: [
            88765.0138,
            -107.12315,
            2.362188287,
            0.0002916720081,
            -1.7295151e-07,
            4.01265788e-11,
            -2.677227571e-15,
            56973.5133,
            4.865231506,
        ],
    },
    Data {
        name: "NO",
        atoms: [0.0, 0.0, 1.0, 1.0, 0.0],
        low: [
            -11439.16503,
            153.6467592,
            3.43146873,
            -0.002668592368,
            8.48139912e-06,
            -7.68511105e-09,
            2.386797655e-12,
            9098.21441,
            6.72872549,
        ],
        high: [
            223901.8716,
            -1289.651623,
            5.43393603,
            -0.00036560349,
            9.88096645e-08,
            -1.416076856e-11,
            9.38018462e-16,
            17503.17656,
            -8.50166909,
        ],
    },
    Data {
        name: "N2",
        atoms: [0.0, 0.0, 0.0, 2.0, 0.0],
        low: [
            22103.71497,
            -381.846182,
            6.08273836,
            -0.00853091441,
            1.384646189e-05,
            -9.62579362e-09,
            2.519705809e-12,
            710.846086,
            -10.76003744,
        ],
        high: [
            587712.406,
            -2239.249073,
            6.06694922,
            -0.00061396855,
            1.491806679e-07,
            -1.923105485e-11,
            1.061954386e-15,
            12832.10415,
            -15.86640027,
        ],
    },
    Data {
        name: "O",
        atoms: [0.0, 0.0, 1.0, 0.0, 0.0],
        low: [
            -7953.6113,
            160.7177787,
            1.966226438,
            0.00101367031,
            -1.110415423e-06,
            6.5175075e-10,
            -1.584779251e-13,
            28403.62437,
            8.40424182,
        ],
        high: [
            261902.0262,
            -729.872203,
            3.31717727,
            -0.000428133436,
            1.036104594e-07,
            -9.43830433e-12,
            2.725038297e-16,
            33924.2806,
            -0.667958535,
        ],
    },
    Data {
        name: "OH",
        atoms: [0.0, 1.0, 1.0, 0.0, 0.0],
        low: [
            -1998.85899,
            93.0013616,
            3.050854229,
            0.001529529288,
            -3.157890998e-06,
            3.31544618e-09,
            -1.138762683e-12,
            2991.214235,
            4.67411079,
        ],
        high: [
            1017393.379,
            -2509.957276,
            5.11654786,
            0.000130529993,
            -8.28432226e-08,
            2.006475941e-11,
            -1.556993656e-15,
            20196.40206,
            -11.01282337,
        ],
    },
    Data {
        name: "O2",
        atoms: [0.0, 0.0, 2.0, 0.0, 0.0],
        low: [
            -34255.6342,
            484.700097,
            1.119010961,
            0.00429388924,
            -6.83630052e-07,
            -2.0233727e-09,
            1.039040018e-12,
            -3391.45487,
            18.4969947,
        ],
        high: [
            -1037939.022,
            2344.830282,
            1.819732036,
            0.001267847582,
            -2.188067988e-07,
            2.053719572e-11,
            -8.19346705e-16,
            -16890.10929,
            17.38716506,
        ],
    },
];

/// Moles of C, H, O, N and Ar atoms in a gas, in any amount.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Atoms(pub [f64; 5]);

impl Atoms {
    fn check(&self) -> Result<(), String> {
        let [c, h, o, n, ar] = self.0;
        if ![c, h, o, n, ar].iter().all(|v| *v >= 0.0 && v.is_finite()) {
            return Err(format!("atoms must not be negative (got {:?})", self.0));
        }
        if !(o > 0.0 && o >= c) {
            return Err(format!("the gas needs as much oxygen as carbon (got O {o}, C {c})"));
        }
        Ok(())
    }

    /// Mass, kg.
    pub fn mass(&self) -> f64 {
        self.0.iter().zip(ATOMIC_MASS).map(|(n, w)| n * w * 1e-3).sum()
    }

    /// Enthalpy of the atoms as CO2, H2O, N2, O2 and Ar at 298.15 K above that of the elements, J.
    fn complete(&self) -> f64 {
        self.0[0] * COMPLETE[0] + self.0[1] / 2.0 * COMPLETE[1]
    }
}

/// The 12 species: Ar, CO, CO2, H, H2, H2O, N, NO, N2, O, OH, O2.
pub fn species() -> Mechanism {
    let range = |c: &[f64; 9], t_low: f64, t_high: f64| Nasa9Range {
        t_low,
        t_high,
        a: std::array::from_fn(|i| c[i]),
        // the solver's standard state is 1 atm, that of the data 1 bar
        b: [c[7], c[8] - 1.013_25_f64.ln()],
    };
    Mechanism {
        elements: ["C", "H", "O", "N", "AR"].map(String::from).to_vec(),
        species: SPECIES
            .iter()
            .map(|d| Species {
                name: d.name.into(),
                atoms: d.atoms.to_vec(),
                w: Atoms(d.atoms).mass(),
                t_low: 200.0,
                t_mid: 1000.0,
                t_high: 6000.0,
                low: [0.0; 7],
                high: [0.0; 7],
                nasa9: Some(vec![range(&d.low, 200.0, 1000.0), range(&d.high, 1000.0, 6000.0)]),
            })
            .collect(),
        reactions: vec![],
    }
}

/// A gas at one temperature and pressure.
#[derive(Clone, Debug, PartialEq)]
pub struct Mixture {
    /// Moles of each species of [`species`].
    pub moles: Vec<f64>,
    /// Enthalpy above that of CO2, H2O, N2, O2 and Ar at 298.15 K from the same atoms, J/kg.
    pub enthalpy: f64,
    /// Gas constant, J/(kg K).
    pub r: f64,
}

impl Mixture {
    fn new(gas: &Mechanism, atoms: &Atoms, moles: Vec<f64>, t: f64) -> Self {
        let sum = |f: &dyn Fn(&Species) -> f64| moles.iter().zip(&gas.species).map(|(n, s)| n * f(s)).sum::<f64>();
        let mass = sum(&|s| s.w);
        Self {
            enthalpy: (sum(&|s| s.h_rt(t)) * R_GAS * t - atoms.complete()) / mass,
            r: R_GAS * moles.iter().sum::<f64>() / mass,
            moles,
        }
    }
}

/// The gas of these atoms in chemical equilibrium at `t` in K and `p` in Pa; `gas` is what [`species`] gives.
pub fn equilibrium(gas: &Mechanism, atoms: &Atoms, t: f64, p: f64) -> Result<Mixture, String> {
    atoms.check()?;
    let [c, h, o, n, ar] = atoms.0;
    // any mixture with these atoms will do as a start
    let mut x = vec![0.0; gas.species.len()];
    for (name, v) in [("CO", c), ("O", o - c), ("H", h), ("N", n), ("AR", ar)] {
        x[gas.species_index(name).ok_or("species missing")?] = v;
    }
    let state = equilibrium_tp(gas, &x, t, p).map_err(|e| e.to_string())?;
    Ok(Mixture::new(gas, atoms, state.n, t))
}

/// What the cylinder needs to know of a gas at one temperature and pressure.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Props {
    /// Enthalpy, J/kg.
    pub h: f64,
    /// Its derivative by the temperature: heat capacity at constant pressure, J/(kg K).
    pub cp: f64,
    /// Its derivative by the pressure, m3/kg.
    pub h_p: f64,
    /// Gas constant, J/(kg K).
    pub r: f64,
    /// Its derivative by the temperature.
    pub r_t: f64,
    /// Its derivative by the pressure.
    pub r_p: f64,
}

/// What is known of the burnt zone beside its mass.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Given {
    /// Enthalpy, J/kg.
    Enthalpy(f64),
    /// Internal energy, J/kg.
    Energy(f64),
}

/// Value and derivatives of a quantity at a node, per distance of the nodes: `f`, `f_u`, `f_v`, `f_uv`.
type Node = [f64; 4];

/// Enthalpy and gas constant of a burnt gas over temperature and pressure, cubic between the nodes with no jump in the first
/// derivatives.
#[derive(Clone, Debug, PartialEq)]
pub struct BurntTable {
    /// Enthalpy and gas constant, the pressure running fastest.
    nodes: Vec<[Node; 2]>,
}

fn pressure_nodes() -> (f64, f64) {
    let (low, high, n) = P_NODES;
    (low.ln(), (high / low).ln() / (n - 1) as f64)
}

/// Values and slopes of the four cubics on `[0, 1]` that belong to the value and slope at 0 and at 1.
fn cubics(x: f64) -> [[f64; 2]; 4] {
    let y = 1.0 - x;
    [
        [y * y * (1.0 + 2.0 * x), -6.0 * x * y],
        [x * y * y, y * (1.0 - 3.0 * x)],
        [x * x * (3.0 - 2.0 * x), 6.0 * x * y],
        [-x * x * y, x * (3.0 * x - 2.0)],
    ]
}

impl BurntTable {
    /// The gas of these atoms in chemical equilibrium.
    pub fn dissociating(atoms: &Atoms) -> Result<Self, String> {
        let gas = species();
        Self::tabulate(|t, p| equilibrium(&gas, atoms, t, p).map(|m| (m.enthalpy, m.r)))
    }

    /// The products of complete combustion of these atoms, frozen.
    pub fn frozen(atoms: &Atoms) -> Result<Self, String> {
        atoms.check()?;
        let [c, h, o, n, ar] = atoms.0;
        let oxygen = o - 2.0 * c - h / 2.0;
        if !(oxygen >= -1e-12 * o) {
            return Err(format!(
                "a frozen burnt gas needs enough oxygen for CO2 and H2O ({} missing)",
                -oxygen
            ));
        }
        let gas = species();
        let mut moles = vec![0.0; gas.species.len()];
        for (name, v) in [
            ("CO2", c),
            ("H2O", h / 2.0),
            ("O2", oxygen.max(0.0) / 2.0),
            ("N2", n / 2.0),
            ("AR", ar),
        ] {
            moles[gas.species_index(name).ok_or("species missing")?] = v;
        }
        Self::tabulate(|t, _| {
            let m = Mixture::new(&gas, atoms, moles.clone(), t);
            Ok((m.enthalpy, m.r))
        })
    }

    /// A table of any gas from its enthalpy in J/kg and gas constant in J/(kg K) at a temperature and pressure.
    pub fn tabulate(gas: impl Fn(f64, f64) -> Result<(f64, f64), String>) -> Result<Self, String> {
        let ((t0, dt, nt), np) = (T_NODES, P_NODES.2);
        let (y0, dy) = pressure_nodes();
        // two more nodes on every side, for the slopes
        let wide = np + 4;
        let mut values = Vec::with_capacity((nt + 4) * wide);
        for i in 0..nt + 4 {
            for j in 0..wide {
                let t = t0 + dt * (i as f64 - 2.0);
                let p = (y0 + dy * (j as f64 - 2.0)).exp();
                let (h, r) = gas(t, p)?;
                values.push([h, r]);
            }
        }
        let slope = |f: &dyn Fn(usize) -> f64, i: usize| (f(i - 2) - 8.0 * f(i - 1) + 8.0 * f(i + 1) - f(i + 2)) / 12.0;
        let mut nodes = Vec::with_capacity(nt * np);
        for i in 2..nt + 2 {
            for j in 2..np + 2 {
                nodes.push([0, 1].map(|q| {
                    let f = |i: usize, j: usize| values[i * wide + j][q];
                    let by_p = |i: usize| slope(&|j| f(i, j), j);
                    [f(i, j), slope(&|i| f(i, j), i), by_p(i), slope(&by_p, i)]
                }));
            }
        }
        Ok(Self { nodes })
    }

    /// Whether a temperature in K and a pressure in Pa lie inside the table.
    pub fn covers(&self, t: f64, p: f64) -> bool {
        let (t0, dt, nt) = T_NODES;
        (t0..=t0 + dt * (nt - 1) as f64).contains(&t) && (P_NODES.0..=P_NODES.1).contains(&p)
    }

    /// The gas at a temperature in K and a pressure in Pa.
    pub fn at(&self, t: f64, p: f64) -> Props {
        let ((t0, dt, nt), np) = (T_NODES, P_NODES.2);
        let (y0, dy) = pressure_nodes();
        let cell = |x: f64, n: usize| {
            let i = x.clamp(0.0, (n - 2) as f64) as usize;
            (i, cubics(x - i as f64))
        };
        let (i, a) = cell((t - t0) / dt, nt);
        let (j, b) = cell((p.ln() - y0) / dy, np);
        // value, slope in T, slope in ln p
        let mut out = [[0.0; 3]; 2];
        for (m, n) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
            let node = &self.nodes[(i + m) * np + j + n];
            let (au, bu) = ([a[2 * m], a[2 * m + 1]], [b[2 * n], b[2 * n + 1]]);
            for (o, f) in out.iter_mut().zip(node) {
                let sum = |k: usize, l: usize| {
                    au[0][k] * (bu[0][l] * f[0] + bu[1][l] * f[2]) + au[1][k] * (bu[0][l] * f[1] + bu[1][l] * f[3])
                };
                o[0] += sum(0, 0);
                o[1] += sum(1, 0) / dt;
                o[2] += sum(0, 1) / dy;
            }
        }
        let [h, r] = out;
        Props {
            h: h[0],
            cp: h[1],
            h_p: h[2] / p,
            r: r[0],
            r_t: r[1],
            r_p: r[2] / p,
        }
    }

    /// Temperature and pressure of the mass `m` of this gas in the volume `v` it shares with a gas for which `p V = other`
    /// (ADR 1642, D4). Newton's method; the caller has to check that the result is inside the table.
    pub fn state(&self, m: f64, given: Given, v: f64, other: f64) -> (f64, f64) {
        let (low, high) = (T_NODES.0, T_NODES.0 + T_NODES.1 * (T_NODES.2 - 1) as f64);
        let mut t = 2000.0;
        let mut p = (other + m * self.at(t, 1e6).r * t) / v;
        for _ in 0..60 {
            let q = self.at(t, p);
            // m r t and its derivatives
            let (rt, rt_t, rt_p) = (q.r * t, q.r + t * q.r_t, t * q.r_p);
            let (f, f_t, f_p) = match given {
                Given::Enthalpy(h) => (q.h - h, q.cp, q.h_p),
                Given::Energy(e) => (q.h - rt - e, q.cp - rt_t, q.h_p - rt_p),
            };
            let (g, g_t, g_p) = (p * v - other - m * rt, -m * rt_t, v - m * rt_p);
            let det = f_t * g_p - f_p * g_t;
            let (dt, dp) = ((f * g_p - g * f_p) / det, (g * f_t - f * g_t) / det);
            // a little beyond the table, so that a zone outside it is seen there
            t = (t - dt).clamp(low - 50.0, high + 50.0);
            p = (p - dp).max(p / 4.0);
            if !(dt.abs() > 1e-13 * t || dp.abs() > 1e-13 * p) {
                break;
            }
        }
        (t, p)
    }
}

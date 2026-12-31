//! F-1054 (ADR 1581): stress and strain of a mode scaled to a stated amplitude, alone and beside a mean state.
//!
//! A mode shape has no size and no sign: the stress here is that of a free vibration in the one mode **if** it had the
//! amplitude the caller states ([`Amplitude`]). It is not a computed response to a load.
//!
//! * D1, D2: `u = a phi / sqrt(phi^H M phi)`, with the reference component of the displacement real and positive.
//! * D3, D4: the alternating von Mises stress is taken of the amplitudes of the stress components alone, the mean one of
//!   the static tensor alone; they are never added ([`von_mises_of`]).
//! * D8: the energies of the mode at that amplitude ([`ModeEnergy`]).

use crate::error::{FemError, Result, SetKind};
use crate::fatigue::harmonic_von_mises_amplitude;
use crate::geometric::{geometric_stiffness, Prestress};
use crate::mass::consistent_with;
use crate::model::SolidModel;
use crate::recover::{nodal_average_per_material, von_mises, IntegrationPointField};
use crate::rotating::RotatingPart;
use rcfd_linalg::CsrMatrix;

/// Two moduli within this share of each other count as equal for the reference component (D2).
const SAME_SIZE: f64 = 1e-9;

/// A mode `Re((re + i im) e^{i w t})` of a model, one value per equation.
#[derive(Debug, Clone, Copy)]
pub struct Mode<'a> {
    /// The real part.
    pub re: &'a [f64],
    /// The imaginary part; `None` for a real mode.
    pub im: Option<&'a [f64]>,
    /// `w^2`, rad^2/s^2.
    pub eigenvalue: f64,
}

/// The amplitude the stress is stated for (D1).
#[derive(Debug, Clone, PartialEq)]
pub enum Amplitude {
    /// The modal coordinate `a` of the mass-normalised mode, m sqrt(kg).
    ModalCoordinate(f64),
    /// The largest displacement amplitude over the nodes of a node set, m.
    LargestDisplacement {
        /// The node set.
        set: String,
        /// The displacement, m.
        value: f64,
    },
}

/// What the mode vibrates about.
#[derive(Clone, Copy)]
pub enum About<'a> {
    /// The unloaded model: no mean stress.
    Rest,
    /// The static state of the loads whose pre-stress the modes were computed with.
    Load(&'a Prestress),
    /// The part at a speed.
    Spin {
        /// The part the modes were computed with.
        part: &'a RotatingPart<'a>,
        /// The speed, rad/s.
        speed: f64,
        /// The centrifugal stress at 1 rad/s ([`RotatingPart::unit_prestress`] with stress stiffening).
        unit: &'a Prestress,
    },
}

/// The energies of the mode at its amplitude, J (D8). For a complex mode each is the sum over the two parts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ModeEnergy {
    /// `(1/2) integral sigma:epsilon dV`.
    pub strain: f64,
    /// Of the elastic supports.
    pub supports: f64,
    /// `u^T K_sigma u / 2`.
    pub prestress: f64,
    /// `-Omega^2 u^T M_perp u / 2`.
    pub spin: f64,
    /// `w Omega kappa a^2`, the Coriolis term of a complex mode.
    pub coriolis: f64,
    /// `w^2 a^2 / 2`.
    pub modal: f64,
}

impl ModeEnergy {
    /// `strain + supports + prestress + spin` against `modal + coriolis`, relative to `modal`.
    pub fn relative_difference(&self) -> f64 {
        let held = self.strain + self.supports + self.prestress + self.spin;
        (held - self.modal - self.coriolis).abs() / self.modal
    }
}

/// The strain and stress of a mode at a stated amplitude, at the integration points.
#[derive(Debug, Clone, PartialEq)]
pub struct ModeStress {
    /// The modal coordinate `a`, m sqrt(kg).
    pub modal_coordinate: f64,
    /// `phi^H M phi` of the mode as given (1 for a mass-normalised one).
    pub modal_mass: f64,
    /// The node and the component (0, 1, 2) of the reference displacement, which is real and positive (D2).
    pub reference: (usize, usize),
    /// The scaled displacement, one value per equation.
    pub re: Vec<f64>,
    /// Its imaginary part; `None` for a real mode.
    pub im: Option<Vec<f64>>,
    /// The strain and stress of `re`.
    pub field_re: IntegrationPointField,
    /// The strain and stress of `im`.
    pub field_im: Option<IntegrationPointField>,
    /// The mean stress; `None` about the unloaded model.
    pub mean: Option<Vec<[f64; 6]>>,
    /// The energies.
    pub energy: ModeEnergy,
}

/// The values of a mode at one node (D7).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NodalModeStress {
    /// The stress of the real part.
    pub stress_re: [f64; 6],
    /// The stress of the imaginary part (0 for a real mode).
    pub stress_im: [f64; 6],
    /// The strain of the real part (engineering shear).
    pub strain_re: [f64; 6],
    /// The strain of the imaginary part.
    pub strain_im: [f64; 6],
    /// The mean stress.
    pub mean: Option<[f64; 6]>,
    /// The von Mises stress of the amplitudes (D3).
    pub alternating_von_mises: f64,
    /// The von Mises stress of the mean (D4).
    pub mean_von_mises: Option<f64>,
}

/// The alternating von Mises stress of `Re((re + i im) e^{i w t})` and the von Mises stress of the mean (D3, D4): two
/// numbers of two tensors. The von Mises stress of the sum is neither, and is not formed.
pub fn von_mises_of(mean: Option<&[f64; 6]>, re: &[f64; 6], im: Option<&[f64; 6]>) -> (f64, Option<f64>) {
    let alternating = match im {
        Some(im) => harmonic_von_mises_amplitude(re, im),
        None => von_mises(re),
    };
    (alternating, mean.map(von_mises))
}

/// The displacement amplitude of `Re((re + i im) e^{i w t})`: the longest half axis of its ellipse (D1).
pub fn displacement_amplitude(re: &[f64; 3], im: &[f64; 3]) -> f64 {
    let dot = |a: &[f64; 3], b: &[f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let (rr, ii, ri) = (dot(re, re), dot(im, im), dot(re, im));
    (0.5 * (rr + ii) + (0.5 * (rr - ii)).hypot(ri)).sqrt()
}

/// The equivalent strain `sqrt(2/3 e:e)`, `e` the deviator of a Voigt strain with engineering shear (D6).
pub fn equivalent_strain(eps: &[f64; 6]) -> f64 {
    let m = (eps[0] + eps[1] + eps[2]) / 3.0;
    let d = [eps[0] - m, eps[1] - m, eps[2] - m];
    let shear = eps[3] * eps[3] + eps[4] * eps[4] + eps[5] * eps[5];
    ((d[0] * d[0] + d[1] * d[1] + d[2] * d[2] + 0.5 * shear) / 1.5).sqrt()
}

fn invalid(key: &'static str, reason: String) -> FemError {
    FemError::InvalidValue { key, reason }
}

fn product(a: &CsrMatrix, x: &[f64], z: &[f64]) -> f64 {
    let mut y = vec![0.0; a.n];
    a.matvec(z, &mut y);
    x.iter().zip(&y).map(|(p, q)| p * q).sum()
}

/// The translations of an equation vector at a node (0 where a component has no equation).
fn at_node(model: &SolidModel, v: &[f64]) -> Vec<[f64; 3]> {
    let dofs = model.dof_map();
    let nodes = model.mesh().nodes().len();
    (0..nodes)
        .map(|n| std::array::from_fn(|c| dofs.equation(n, c).map_or(0.0, |e| v[e])))
        .collect()
}

/// The stress of `mode` at `amplitude` about `about` (ADR 1581). Refuses a mode of another model (`"mode"`), an amplitude
/// that is not finite and positive or a mode that does not move the set (`"amplitude"`), an unknown node set, an eigenvalue
/// that is not positive (`"eigenvalue"`), a model with a temperature field (`"temperature"`) and one with structural
/// elements.
pub fn mode_stress(model: &SolidModel, mode: &Mode, amplitude: &Amplitude, about: &About) -> Result<ModeStress> {
    let n = model.dof_map().n_equations();
    let im = mode.im;
    if mode.re.len() != n || im.is_some_and(|v| v.len() != n) {
        return Err(invalid(
            "mode",
            format!("the mode does not have the model's {n} equations"),
        ));
    }
    if !(mode.eigenvalue.is_finite() && mode.eigenvalue > 0.0) {
        return Err(invalid(
            "eigenvalue",
            format!(
                "{:e} rad^2/s^2 is no vibration: a rigid motion has no stress",
                mode.eigenvalue
            ),
        ));
    }
    if crate::thermal::temperature_field(model)?.is_some() {
        return Err(invalid(
            "temperature",
            "the stress of a mode of a model with a temperature field is not offered (ADR 1581)".to_string(),
        ));
    }
    let given = match amplitude {
        Amplitude::ModalCoordinate(a) => *a,
        Amplitude::LargestDisplacement { value, .. } => *value,
    };
    if !(given.is_finite() && given > 0.0) {
        return Err(invalid(
            "amplitude",
            format!("{given:e} is not a finite amplitude above 0"),
        ));
    }
    let mass = match about {
        About::Spin { part, .. } => part.mass().clone(),
        _ => consistent_with(model, None)?,
    };
    let both =
        |a: &CsrMatrix, re: &[f64], im: Option<&[f64]>| product(a, re, re) + im.map_or(0.0, |v| product(a, v, v));
    let modal_mass = both(&mass, mode.re, im);
    if !(modal_mass.is_finite() && modal_mass > 0.0) {
        return Err(invalid("mode", format!("phi^H M phi = {modal_mass:e} is not positive")));
    }

    // D1: the scale
    let all: Vec<usize>;
    let nodes: &[usize] = match amplitude {
        Amplitude::ModalCoordinate(_) => {
            all = (0..model.mesh().nodes().len()).collect();
            &all
        }
        Amplitude::LargestDisplacement { set, .. } => {
            let found = model.mesh().node_set(set).ok_or_else(|| FemError::UnknownSet {
                kind: SetKind::Node,
                name: set.clone(),
            })?;
            all = {
                let mut v = found.to_vec();
                v.sort_unstable();
                v
            };
            &all
        }
    };
    let u_re = at_node(model, mode.re);
    let u_im = im.map(|v| at_node(model, v));
    let zero = [0.0; 3];
    let part_im = |k: usize| u_im.as_ref().map_or(&zero, |u| &u[k]);
    let largest = nodes
        .iter()
        .map(|&k| displacement_amplitude(&u_re[k], part_im(k)))
        .fold(0.0, f64::max);
    let scale = match amplitude {
        Amplitude::ModalCoordinate(a) => a / modal_mass.sqrt(),
        Amplitude::LargestDisplacement { set, value } => {
            if largest <= 0.0 {
                return Err(invalid(
                    "amplitude",
                    format!("the mode does not move the node set '{set}': no scale gives it {value:e} m"),
                ));
            }
            value / largest
        }
    };

    // D2: the sign and the phase
    let modulus = |k: usize, c: usize| u_re[k][c].hypot(part_im(k)[c]);
    let entries = || nodes.iter().flat_map(|&k| (0..3).map(move |c| (k, c)));
    let top = entries().map(|(k, c)| modulus(k, c)).fold(0.0, f64::max);
    let reference = entries()
        .find(|&(k, c)| modulus(k, c) >= (1.0 - SAME_SIZE) * top)
        .ok_or_else(|| invalid("amplitude", "the node set has no node".to_string()))?;
    let (r, i) = (u_re[reference.0][reference.1], part_im(reference.0)[reference.1]);
    let (re, im) = match im {
        None => {
            let s = if r < 0.0 { -scale } else { scale };
            (mode.re.iter().map(|x| s * x).collect::<Vec<f64>>(), None)
        }
        Some(v) => {
            // times (r - i j) / |r + i j|
            let (c, s) = if top > 0.0 { (r / top, i / top) } else { (1.0, 0.0) };
            let size = c.hypot(s);
            let (c, s) = (scale * c / size, scale * s / size);
            let re = mode.re.iter().zip(v).map(|(x, y)| c * x + s * y).collect::<Vec<f64>>();
            let im = mode.re.iter().zip(v).map(|(x, y)| c * y - s * x).collect::<Vec<f64>>();
            (re, Some(im))
        }
    };
    let field_re = IntegrationPointField::compute(model, &re)?;
    let field_im = im
        .as_ref()
        .map(|v| IntegrationPointField::compute(model, v))
        .transpose()?;

    // D8: the energies
    let modal_coordinate = scale * modal_mass.sqrt();
    let part = im.as_deref();
    let supports = if model.supports().is_empty() {
        0.0
    } else {
        let mut k = mass.clone();
        k.val.fill(0.0);
        crate::mpc::add_supports(&mut k, model)?;
        0.5 * both(&k, &re, part)
    };
    let omega = mode.eigenvalue.sqrt();
    let (prestress, spin, coriolis, mean) = match about {
        About::Rest => (0.0, 0.0, 0.0, None),
        About::Load(p) => {
            let kg = geometric_stiffness(model, p, None)?;
            (0.5 * both(&kg, &re, part), 0.0, 0.0, Some(p.stress().to_vec()))
        }
        About::Spin {
            part: rotor,
            speed,
            unit,
        } => {
            let w2 = speed * speed;
            let on = |x: bool| if x { 1.0 } else { 0.0 };
            let o = rotor.options();
            let prestress = 0.5 * w2 * on(o.stress_stiffening) * both(rotor.unit_geometric_stiffness(), &re, part);
            let spin = -0.5 * w2 * on(o.spin_softening) * both(rotor.spin_softening(), &re, part);
            let coriolis = match part {
                // w Omega kappa a^2 with kappa a^2 = 2 re^T C im
                Some(v) if o.coriolis => omega * speed * 2.0 * product(&rotor.coriolis()?, &re, v),
                _ => 0.0,
            };
            let mean = unit.stress().iter().map(|s| s.map(|x| w2 * x)).collect();
            (prestress, spin, coriolis, Some(mean))
        }
    };
    if mean
        .as_ref()
        .is_some_and(|m: &Vec<[f64; 6]>| m.len() != field_re.n_points())
    {
        return Err(invalid("prestress", "the mean state is of another model".to_string()));
    }
    let energy = ModeEnergy {
        strain: field_re.strain_energy() + field_im.as_ref().map_or(0.0, IntegrationPointField::strain_energy),
        supports,
        prestress,
        spin,
        coriolis,
        modal: 0.5 * mode.eigenvalue * modal_coordinate * modal_coordinate,
    };
    Ok(ModeStress {
        modal_coordinate,
        modal_mass,
        reference,
        re,
        im,
        field_re,
        field_im,
        mean,
        energy,
    })
}

impl ModeStress {
    /// The displacement amplitude at every node (D1).
    pub fn displacement_amplitudes(&self, model: &SolidModel) -> Vec<f64> {
        let re = at_node(model, &self.re);
        match &self.im {
            None => re.iter().map(|u| displacement_amplitude(u, &[0.0; 3])).collect(),
            Some(v) => {
                let im = at_node(model, v);
                re.iter().zip(&im).map(|(a, b)| displacement_amplitude(a, b)).collect()
            }
        }
    }

    /// The values at every node (D7), of the material with the largest alternating von Mises stress where several meet;
    /// `None` at a node of no element.
    pub fn nodal(&self, model: &SolidModel) -> Result<Vec<Option<NodalModeStress>>> {
        let larger = |a: NodalModeStress, b: NodalModeStress| {
            if b.alternating_von_mises > a.alternating_von_mises {
                b
            } else {
                a
            }
        };
        let all = self.nodal_per_material(model)?;
        Ok(all.into_iter().map(|at| at.into_iter().reduce(larger)).collect())
    }

    /// The values of each material at every node, in the order of [`nodal_average_per_material`] (F-1687, ADR 1771).
    pub fn nodal_per_material(&self, model: &SolidModel) -> Result<Vec<Vec<NodalModeStress>>> {
        let average = |v: &[[f64; 6]]| nodal_average_per_material(model, &self.field_re, v);
        let stress_re = average(self.field_re.stress())?;
        let strain_re = average(self.field_re.strain())?;
        let imaginary = match &self.field_im {
            Some(f) => Some((average(f.stress())?, average(f.strain())?)),
            None => None,
        };
        let mean = self.mean.as_deref().map(average).transpose()?;
        let at = |node: usize, k: usize| {
            let im = imaginary.as_ref().map(|(s, _)| &s[node][k]);
            let m = mean.as_ref().map(|m| &m[node][k]);
            let (alternating_von_mises, mean_von_mises) = von_mises_of(m, &stress_re[node][k], im);
            NodalModeStress {
                stress_re: stress_re[node][k],
                stress_im: im.copied().unwrap_or([0.0; 6]),
                strain_re: strain_re[node][k],
                strain_im: imaginary.as_ref().map_or([0.0; 6], |(_, e)| e[node][k]),
                mean: m.copied(),
                alternating_von_mises,
                mean_von_mises,
            }
        };
        Ok((0..stress_re.len())
            .map(|node| (0..stress_re[node].len()).map(|k| at(node, k)).collect())
            .collect())
    }
}

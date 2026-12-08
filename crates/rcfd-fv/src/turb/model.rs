//! Turbulence models: the enum of the built-in closures.
//!
//! [`TurbulenceModel`] is what the solver layer needs from a closure: one sweep per iteration on the current velocity and
//! flux, the effective face viscosity, the eddy viscosity, the transported scalars, the wall `y+`, and the list of
//! coefficients with their ranges so that they can be shown and edited in the settings tree. The built-in models are the
//! k-epsilon family, k-omega SST, Spalart-Allmaras, the LES and zero-equation closures and the Reynolds stress model
//! ([`ModelKind`]). A user closure implements [`PluginModel`], is registered with [`register_model`] and is selected with
//! `turbulence.model = "plugin"`, `turbulence.plugin = "<key>"` (F-044, ADR 0014).

use crate::convection::ConvScheme;
use crate::ddt::TimeScheme;
use crate::diffusion::GradientOptions;
use crate::turb::eddy::{patch_faces, SeamDiffusivity};
use crate::turb::kepsilon::{KEpsilon, KEpsilonVariant, WallFunction, WallNutLaw, WallTreatment};
use crate::turb::les::{sgs_infos, AlgebraicSgs, SgsKind, A_PLUS_SGS, CS_DEFAULT, CW_DEFAULT};
use crate::turb::rsm::ReynoldsStress;
use crate::turb::sa::{DesDelta, DesMode, SLimiter, SaCoefficients, SaWallMode, SpalartAllmaras};
use crate::turb::sst::{KOmegaSst, SstVariant, SstWallMode};
use crate::turb::wall::Roughness;
use crate::turb::zeroeq::{mixing_length_infos, MixingLengthModel, MixingProfile, A_PLUS_ML};
use crate::{FvGeometry, ScalarField, VectorField};
use rcfd_core::{Error, Result};
use std::sync::{Arc, Mutex, OnceLock};

/// A model coefficient as shown in the settings tree.
#[derive(Debug, Clone, PartialEq)]
pub struct CoefficientInfo {
    /// Name (the key under `turbulence.coefficients.<model>`).
    pub name: &'static str,
    /// Current value.
    pub value: f64,
    /// Default (published) value.
    pub default: f64,
    /// Smallest accepted value.
    pub min: f64,
    /// Largest accepted value.
    pub max: f64,
    /// One-line description.
    pub doc: &'static str,
}

/// What a model factory gets.
#[derive(Clone)]
pub struct ModelContext {
    /// Geometry.
    pub geom: Arc<FvGeometry>,
    /// Laminar kinematic viscosity.
    pub nu: f64,
    /// Wall patch names.
    pub walls: Vec<String>,
    /// Initial `k`.
    pub k0: f64,
    /// Initial epsilon (k-epsilon).
    pub eps0: f64,
    /// Initial omega (SST).
    pub omega0: f64,
    /// Initial `nuT` (Spalart-Allmaras).
    pub nutilde0: f64,
    /// k-epsilon variant.
    pub variant: KEpsilonVariant,
    /// k-epsilon wall-cell treatment.
    pub wall_treatment: WallTreatment,
    /// Spalart-Allmaras wall mode.
    pub sa_wall_mode: SaWallMode,
    /// Spalart-Allmaras `S~` limiter.
    pub sa_limiter: SLimiter,
    /// Spalart-Allmaras negative-`nuT` treatment.
    pub sa_negative: bool,
    /// Log-law constant.
    pub kappa: f64,
    /// Log-law roughness parameter.
    pub e_wall: f64,
    /// Convection scheme of the transported scalars.
    pub convection: ConvScheme,
    /// Implicit under-relaxation.
    pub relax_turb: f64,
    /// Eddy-viscosity under-relaxation.
    pub relax_nut: f64,
    /// Van Driest wall damping of the algebraic models (`turbulence.wall_damping`).
    pub wall_damping: bool,
    /// Length scale `R` of the mixing length [m] (`turbulence.length_scale`).
    pub length_scale: f64,
    /// Mixing-length profile (`turbulence.mixing_profile`).
    pub mixing_profile: MixingProfile,
    /// The run is time-accurate (transient algorithm): algebraic models evaluate explicitly, without relaxation.
    pub time_accurate: bool,
}

/// The near-wall options of a case: `turbulence.wall_function`, `roughness_height`,
/// `roughness_constant`, `wall_omega`, `sst_variant`. The settings-tree reading lives in `rcfd-api`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WallOptions {
    /// k-epsilon wall treatment.
    pub wall_function: WallFunction,
    /// Sand-grain roughness height (0: smooth).
    pub roughness_height: f64,
    /// Roughness constant `C_s` (0: derived from the smooth log law, the Nikuradse value).
    pub roughness_constant: f64,
    /// SST wall omega treatment.
    pub wall_omega: SstWallMode,
    /// Menter variant.
    pub sst_variant: SstVariant,
}

impl WallOptions {
    /// Roughness for a log law with the given constants.
    pub fn roughness(&self, kappa: f64, e: f64) -> Roughness {
        if self.roughness_height > 0.0 {
            if self.roughness_constant > 0.0 {
                Roughness {
                    ks: self.roughness_height,
                    cs: self.roughness_constant,
                }
            } else {
                Roughness::new(self.roughness_height, kappa, e)
            }
        } else {
            Roughness::SMOOTH
        }
    }
}

/// Put the options on a k-epsilon model (uses its own log-law constants for the derived roughness constant).
pub fn apply_kepsilon(o: &WallOptions, m: &mut KEpsilon) {
    m.wall_function = o.wall_function;
    m.roughness = o.roughness(m.wc.kappa, m.wc.e);
}

/// Put the options on a k-omega SST model.
pub fn apply_sst(o: &WallOptions, m: &mut KOmegaSst) -> Result<()> {
    m.variant = o.sst_variant;
    m.roughness = o.roughness(m.law.kappa, m.law.e);
    m.set_wall_mode(o.wall_omega)
}

/// A RANS turbulence closure.
/// The built-in turbulence models, by their case name (`turbulence.model`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelKind {
    /// k-epsilon family (standard, RNG, realizable) with wall functions.
    KEpsilon,
    /// k-omega SST (Menter 2003) with automatic wall treatment.
    KOmegaSst,
    /// Spalart-Allmaras one-equation model (SA-noft2, SA-neg).
    SpalartAllmaras,
    /// Smagorinsky subgrid-scale model (transient algorithms).
    Smagorinsky,
    /// WALE subgrid-scale model (transient algorithms).
    Wale,
    /// Reynolds stress transport model (transient algorithms, no walls).
    Rsm,
    /// Prandtl mixing-length zero-equation closure.
    MixingLength,
}

impl ModelKind {
    /// Every built-in model.
    pub const ALL: [ModelKind; 7] = [
        ModelKind::KEpsilon,
        ModelKind::KOmegaSst,
        ModelKind::SpalartAllmaras,
        ModelKind::Smagorinsky,
        ModelKind::Wale,
        ModelKind::Rsm,
        ModelKind::MixingLength,
    ];

    /// The case name.
    pub fn name(self) -> &'static str {
        match self {
            ModelKind::KEpsilon => "k_epsilon",
            ModelKind::KOmegaSst => "k_omega_sst",
            ModelKind::SpalartAllmaras => "spalart_allmaras",
            ModelKind::Smagorinsky => "smagorinsky",
            ModelKind::Wale => "wale",
            ModelKind::Rsm => "rsm",
            ModelKind::MixingLength => "mixing_length",
        }
    }

    /// One-line description (as listed by [`model_keys`]).
    pub fn doc(self) -> &'static str {
        match self {
            ModelKind::KEpsilon => "k-epsilon family (standard, RNG, realizable) with wall functions",
            ModelKind::KOmegaSst => "k-omega SST (Menter 2003) with automatic wall treatment",
            ModelKind::SpalartAllmaras => "Spalart-Allmaras one-equation model (SA-noft2, SA-neg)",
            ModelKind::Smagorinsky => "Smagorinsky subgrid-scale model for large-eddy simulation (transient algorithms)",
            ModelKind::Wale => "WALE subgrid-scale model for large-eddy simulation (transient algorithms)",
            ModelKind::Rsm => "Reynolds stress transport model (SSG or LRR-IP pressure-strain, epsilon equation; transient algorithms, no walls)",
            ModelKind::MixingLength => "Prandtl mixing-length zero-equation closure (linear or Nikuradse profile, optional van Driest damping)",
        }
    }

    /// A subgrid-scale (large-eddy) model, which is not defined for the steady algorithms.
    pub fn is_sgs(self) -> bool {
        matches!(self, ModelKind::Smagorinsky | ModelKind::Wale)
    }
}

/// Every out-of-range value of a coefficient list, `(name, reason)` in list order.
pub(crate) fn out_of_range(infos: &[CoefficientInfo]) -> Vec<(&'static str, String)> {
    infos
        .iter()
        .filter(|c| !c.value.is_finite() || c.value < c.min || c.value > c.max)
        .map(|c| {
            (
                c.name,
                format!("{} = {} is outside [{}, {}]", c.name, c.value, c.min, c.max),
            )
        })
        .collect()
}

/// The refused coefficients of a `set_coefficients`, `(name, reason)`.
pub type CoefficientErrors = Vec<(&'static str, String)>;

/// `Ok` without errors, else the errors.
pub(crate) fn errors_or_ok(errs: CoefficientErrors) -> std::result::Result<(), CoefficientErrors> {
    if errs.is_empty() {
        Ok(())
    } else {
        Err(errs)
    }
}

impl std::fmt::Display for ModelKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

// ---------------------------------------------------------------- k-epsilon

/// k-epsilon family with the wall faces of its `y+`.
pub struct KEpsilonModel {
    /// The model.
    pub m: KEpsilon,
    wall_faces: Vec<usize>,
}

fn ke_defaults(v: KEpsilonVariant) -> [f64; 5] {
    match v {
        KEpsilonVariant::Standard => [0.09, 1.44, 1.92, 1.0, 1.3],
        KEpsilonVariant::Rng => [0.0845, 1.42, 1.68, 0.7194, 0.7194],
        KEpsilonVariant::Realizable => [0.09, 1.44, 1.9, 1.0, 1.2],
    }
}

/// Coefficient overrides of the k-epsilon family; `None` keeps the variant's own value.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct KeCoefficients {
    /// `C_mu` (also the wall-function constant).
    pub c_mu: Option<f64>,
    /// `C1` (not for the realizable variant).
    pub c1: Option<f64>,
    /// `C2`.
    pub c2: Option<f64>,
    /// `sigma_k`.
    pub sigma_k: Option<f64>,
    /// `sigma_epsilon`.
    pub sigma_e: Option<f64>,
    /// Realizable `A0` (realizable variant only).
    pub a0: Option<f64>,
}

impl KEpsilonModel {
    /// Build from a context.
    pub fn new(ctx: &ModelContext) -> Result<Self> {
        let walls: Vec<&str> = ctx.walls.iter().map(String::as_str).collect();
        let mut m = KEpsilon::new(ctx.variant, ctx.geom.clone(), ctx.nu, &walls, ctx.k0, ctx.eps0)?;
        m.wc.kappa = ctx.kappa;
        m.wc.e = ctx.e_wall;
        m.wall_treatment = ctx.wall_treatment;
        m.relax_turb = ctx.relax_turb;
        m.relax_nut = ctx.relax_nut;
        m.convection = ctx.convection;
        let wall_faces = patch_faces(&ctx.geom, &walls);
        Ok(KEpsilonModel { m, wall_faces })
    }

    /// The law of the wall eddy viscosity of the standard wall function on a smooth wall (ADR 0225 D4, [`WallNutLaw`]);
    /// `Spalding` is refused with another wall function or a rough wall, where it would do nothing.
    pub fn set_wall_nut_law(&mut self, law: WallNutLaw) -> std::result::Result<(), String> {
        if law == WallNutLaw::Spalding
            && (self.m.wall_function != WallFunction::Standard || self.m.roughness.is_rough())
        {
            return Err(
                "wall_nut_law = spalding acts on the standard wall function on a smooth wall only (ADR 0225)".into(),
            );
        }
        self.m.wall_nut_law = law;
        Ok(())
    }

    /// Coefficients with current values, defaults and ranges.
    pub fn coefficients(&self) -> Vec<CoefficientInfo> {
        let d = ke_defaults(self.m.variant);
        let m = &self.m;
        let mk = |name, value, default, min, max, doc| CoefficientInfo {
            name,
            value,
            default,
            min,
            max,
            doc,
        };
        let mut v = vec![
            mk(
                "c_mu",
                m.c_mu,
                d[0],
                0.01,
                0.2,
                "eddy-viscosity constant Cmu (also the wall-function constant)",
            ),
            mk(
                "c1",
                m.c1,
                d[1],
                0.5,
                3.0,
                "epsilon production constant C1 (standard, rng; the realizable C1 is variable)",
            ),
            mk("c2", m.c2, d[2], 0.5, 4.0, "epsilon destruction constant C2"),
            mk("sigma_k", m.sigma_k, d[3], 0.1, 5.0, "turbulent Prandtl number of k"),
            mk(
                "sigma_e",
                m.sigma_e,
                d[4],
                0.1,
                5.0,
                "turbulent Prandtl number of epsilon",
            ),
        ];
        if m.variant == KEpsilonVariant::Realizable {
            v.push(mk(
                "a0",
                m.a0,
                crate::turb::kepsilon::REALIZABLE_A0_DEFAULT,
                3.0,
                5.0,
                "realizable Cmu constant A0 (default 4.04; the original report prints 4.0), ADR 0017",
            ));
        }
        v
    }

    /// Set the given coefficients. Every refused one is reported as `(name, reason)`, `a0` first, then in list order; with
    /// any refusal the model is unchanged.
    pub fn set_coefficients(&mut self, o: KeCoefficients) -> std::result::Result<(), CoefficientErrors> {
        let realizable = self.m.variant == KEpsilonVariant::Realizable;
        let infos = self.coefficients();
        let mut errs = Vec::new();
        for (name, v) in [
            ("a0", o.a0),
            ("c_mu", o.c_mu),
            ("c1", o.c1),
            ("c2", o.c2),
            ("sigma_k", o.sigma_k),
            ("sigma_e", o.sigma_e),
        ] {
            let Some(v) = v else { continue };
            let Some(c) = infos.iter().find(|c| c.name == name) else {
                errs.push((name, format!("unknown coefficient '{name}'")));
                continue;
            };
            if !v.is_finite() || v < c.min || v > c.max {
                errs.push((name, format!("{name} = {v} is outside [{}, {}]", c.min, c.max)));
            } else if name == "c1" && realizable {
                errs.push((
                    name,
                    "c1 does not apply to the realizable variant (its C1 = max(0.43, eta/(eta+5)) is variable)".into(),
                ));
            }
        }
        errors_or_ok(errs)?;
        let m = &mut self.m;
        if let Some(v) = o.a0 {
            m.a0 = v;
        }
        if let Some(v) = o.c_mu {
            m.c_mu = v;
            m.wc.cmu = v;
        }
        if let Some(v) = o.c1 {
            m.c1 = v;
        }
        if let Some(v) = o.c2 {
            m.c2 = v;
        }
        if let Some(v) = o.sigma_k {
            m.sigma_k = v;
        }
        if let Some(v) = o.sigma_e {
            m.sigma_e = v;
        }
        Ok(())
    }

    fn y_plus_faces(&self) -> Vec<f64> {
        let g = &self.m.geom;
        let c25 = self.m.c_mu.powf(0.25);
        self.wall_faces
            .iter()
            .map(|&f| {
                let c = g.mesh.owner()[f];
                c25 * self.m.k.values[c].max(0.0).sqrt() * g.dn[f - g.n_internal] / self.m.nu
            })
            .collect()
    }

    fn initialize_from_nut(&mut self, nut: &[f64]) {
        for (c, &v) in nut.iter().enumerate() {
            let k = self.m.k.values[c].max(1e-12);
            self.m.eps.values[c] = (self.m.c_mu * k * k / v.max(1e-30)).max(1e-10);
        }
        self.m.nut = nut.to_vec();
    }
}

// ---------------------------------------------------------------- SST

/// The k-omega SST coefficients. They are fixed at the Menter 2003 (TMR) values, the `const` items of `sst.rs`, which
/// [`Default`] gives; a value other than the default is refused.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SstCoefficients {
    /// beta*, k destruction and the k-epsilon Cmu.
    pub beta_star: f64,
    /// a1 of the shear-stress limiter.
    pub a1: f64,
    /// k diffusion constant, inner set.
    pub sigma_k1: f64,
    /// omega diffusion constant, inner set.
    pub sigma_w1: f64,
    /// omega destruction constant, inner set.
    pub beta1: f64,
    /// omega production constant, inner set.
    pub gamma1: f64,
    /// k diffusion constant, outer set.
    pub sigma_k2: f64,
    /// omega diffusion constant, outer set.
    pub sigma_w2: f64,
    /// omega destruction constant, outer set.
    pub beta2: f64,
    /// omega production constant, outer set.
    pub gamma2: f64,
    /// Production limiter factor.
    pub production_limiter: f64,
}

impl Default for SstCoefficients {
    fn default() -> Self {
        SstCoefficients {
            beta_star: 0.09,
            a1: 0.31,
            sigma_k1: 0.85,
            sigma_w1: 0.5,
            beta1: 0.075,
            gamma1: 5.0 / 9.0,
            sigma_k2: 1.0,
            sigma_w2: 0.856,
            beta2: 0.0828,
            gamma2: 0.44,
            production_limiter: 10.0,
        }
    }
}

/// Coefficient list of the SST model for the given values (defaults: the published values).
pub fn sst_infos(c: SstCoefficients) -> Vec<CoefficientInfo> {
    let d = SstCoefficients::default();
    let mk = |name, value, default, doc| CoefficientInfo {
        name,
        value,
        default,
        min: 0.0,
        max: 100.0,
        doc,
    };
    vec![
        mk(
            "beta_star",
            c.beta_star,
            d.beta_star,
            "beta*, k destruction and the k-epsilon Cmu",
        ),
        mk(
            "a1",
            c.a1,
            d.a1,
            "a1 of the shear-stress limiter nu_t = a1 k/max(a1 omega, S F2)",
        ),
        mk(
            "sigma_k1",
            c.sigma_k1,
            d.sigma_k1,
            "k diffusion constant, inner (k-omega) set",
        ),
        mk(
            "sigma_w1",
            c.sigma_w1,
            d.sigma_w1,
            "omega diffusion constant, inner set",
        ),
        mk("beta1", c.beta1, d.beta1, "omega destruction constant, inner set"),
        mk("gamma1", c.gamma1, d.gamma1, "omega production constant, inner set"),
        mk(
            "sigma_k2",
            c.sigma_k2,
            d.sigma_k2,
            "k diffusion constant, outer (k-epsilon) set",
        ),
        mk(
            "sigma_w2",
            c.sigma_w2,
            d.sigma_w2,
            "omega diffusion constant, outer set (also in the cross-diffusion term)",
        ),
        mk("beta2", c.beta2, d.beta2, "omega destruction constant, outer set"),
        mk("gamma2", c.gamma2, d.gamma2, "omega production constant, outer set"),
        mk(
            "production_limiter",
            c.production_limiter,
            d.production_limiter,
            "production limiter factor: P <= factor beta* k omega",
        ),
    ]
}

/// k-omega SST with the wall faces of its `y+`.
pub struct SstModel {
    /// The model.
    pub m: KOmegaSst,
    wall_faces: Vec<usize>,
}

impl SstModel {
    /// Build from a context.
    pub fn new(ctx: &ModelContext) -> Result<Self> {
        let walls: Vec<&str> = ctx.walls.iter().map(String::as_str).collect();
        let mut m = KOmegaSst::new(ctx.geom.clone(), ctx.nu, &walls, ctx.k0, ctx.omega0)?;
        m.law.kappa = ctx.kappa;
        m.law.e = ctx.e_wall;
        m.relax_turb = ctx.relax_turb;
        m.relax_nut = ctx.relax_nut;
        m.convection = ctx.convection;
        let wall_faces = patch_faces(&ctx.geom, &walls);
        Ok(SstModel { m, wall_faces })
    }

    /// Check the coefficients: each must be in range and equal to its published value. Every refused one is reported as
    /// `(name, reason)` in list order.
    pub fn set_coefficients(&mut self, c: SstCoefficients) -> std::result::Result<(), CoefficientErrors> {
        let errs = sst_infos(c)
            .into_iter()
            .filter_map(|i| {
                if !i.value.is_finite() || i.value < i.min || i.value > i.max {
                    Some((
                        i.name,
                        format!("{} = {} is outside [{}, {}]", i.name, i.value, i.min, i.max),
                    ))
                } else if i.value == i.default {
                    None
                } else {
                    Some((
                        i.name,
                        format!(
                            "the k-omega SST coefficients are fixed at their published (TMR, Menter 2003) values in this version; {} = {} differs from {}",
                            i.name, i.value, i.default
                        ),
                    ))
                }
            })
            .collect();
        errors_or_ok(errs)
    }
}

/// k-epsilon coefficient list for the settings schema: value and default 0 stand for "the variant's own value".
pub fn ke_coefficient_table() -> Vec<CoefficientInfo> {
    let mk = |name, min, max, doc| CoefficientInfo {
        name,
        value: 0.0,
        default: 0.0,
        min,
        max,
        doc,
    };
    vec![
        mk(
            "c_mu",
            0.01,
            0.2,
            "eddy-viscosity constant Cmu (0 = variant default: 0.09, RNG 0.0845)",
        ),
        mk(
            "c1",
            0.5,
            3.0,
            "epsilon production constant C1 (0 = variant default: 1.44, RNG 1.42; not for realizable)",
        ),
        mk(
            "c2",
            0.5,
            4.0,
            "epsilon destruction constant C2 (0 = variant default: standard 1.92, RNG 1.68, realizable 1.9)",
        ),
        mk(
            "sigma_k",
            0.1,
            5.0,
            "turbulent Prandtl number of k (0 = variant default: 1.0, RNG 0.7194)",
        ),
        mk(
            "sigma_e",
            0.1,
            5.0,
            "turbulent Prandtl number of epsilon (0 = variant default: standard 1.3, RNG 0.7194, realizable 1.2)",
        ),
    ]
}

/// Coefficient list of the SST model for the settings schema.
pub fn sst_coefficient_table() -> Vec<CoefficientInfo> {
    sst_infos(SstCoefficients::default())
}

// ---------------------------------------------------------------- SA

/// Coefficient list of the Spalart-Allmaras model for the given values (defaults are the TMR values).
pub fn sa_infos(c: SaCoefficients) -> Vec<CoefficientInfo> {
    let d = SaCoefficients::default();
    let mk = |name, value, default, min, max, doc| CoefficientInfo {
        name,
        value,
        default,
        min,
        max,
        doc,
    };
    vec![
        mk("sigma", c.sigma, d.sigma, 0.1, 5.0, "diffusion constant sigma (2/3)"),
        mk("cb1", c.cb1, d.cb1, 0.0, 1.0, "production constant cb1"),
        mk("cb2", c.cb2, d.cb2, 0.0, 5.0, "cb2 of the |grad nuT|^2 term"),
        mk(
            "kappa",
            c.kappa,
            d.kappa,
            0.2,
            0.6,
            "von Karman constant inside the model (cw1 follows from it)",
        ),
        mk("cw2", c.cw2, d.cw2, 0.0, 2.0, "cw2 of the fw function"),
        mk("cw3", c.cw3, d.cw3, 0.5, 10.0, "cw3 of the fw function"),
        mk("cv1", c.cv1, d.cv1, 1.0, 20.0, "cv1 of the viscous damping fv1"),
        mk(
            "cn1",
            c.cn1,
            d.cn1,
            1.0,
            100.0,
            "cn1 of the negative-nuT diffusion factor fn",
        ),
        mk(
            "c2",
            c.c2,
            d.c2,
            0.0,
            1.0,
            "c2 of the Allmaras-Johnson-Spalart S~ limiter",
        ),
        mk(
            "c3",
            c.c3,
            d.c3,
            0.0,
            1.5,
            "c3 of the Allmaras-Johnson-Spalart S~ limiter",
        ),
    ]
}

/// Build the Spalart-Allmaras model from a context.
pub fn new_spalart_allmaras(ctx: &ModelContext) -> Result<SpalartAllmaras> {
    let walls: Vec<&str> = ctx.walls.iter().map(String::as_str).collect();
    let mut m = SpalartAllmaras::new(ctx.geom.clone(), ctx.nu, &walls, ctx.nutilde0)?;
    m.law.kappa = ctx.kappa;
    m.law.e = ctx.e_wall;
    m.relax_turb = ctx.relax_turb;
    m.relax_nut = ctx.relax_nut;
    m.convection = ctx.convection;
    m.wall_mode = ctx.sa_wall_mode;
    m.limiter = ctx.sa_limiter;
    m.negative_nutilde = ctx.sa_negative;
    Ok(m)
}

impl SpalartAllmaras {
    /// Set the coefficients. Every out-of-range one is reported as `(name, reason)` in list order; with any refusal the model
    /// is unchanged.
    pub fn set_coefficients(&mut self, c: SaCoefficients) -> std::result::Result<(), CoefficientErrors> {
        errors_or_ok(out_of_range(&sa_infos(c)))?;
        self.coef = c;
        Ok(())
    }

    /// The hybrid RANS-LES length scale (ADR 0032): mode, filter width and `C_DES`, which must lie in `[0.1, 2]`.
    pub fn set_des(&mut self, des: DesMode, delta: DesDelta, c_des: f64) -> std::result::Result<(), String> {
        if !(0.1..=2.0).contains(&c_des) {
            return Err(format!("c_des = {c_des} is outside [0.1, 2]"));
        }
        self.des = des;
        self.des_delta = delta;
        self.c_des = c_des;
        self.delta_cache = None;
        Ok(())
    }
}

// ---------------------------------------------------------------- the models

/// A built-in turbulence closure: one sweep per iteration on the current velocity and flux, the effective face viscosity,
/// the eddy viscosity, the transported scalars, the wall `y+` and the coefficients with their ranges.
pub enum TurbulenceModel {
    /// k-epsilon family.
    KEpsilon(Box<KEpsilonModel>),
    /// k-omega SST.
    KOmegaSst(Box<SstModel>),
    /// Spalart-Allmaras.
    SpalartAllmaras(Box<SpalartAllmaras>),
    /// Smagorinsky or WALE.
    Sgs(Box<AlgebraicSgs>),
    /// Mixing length.
    MixingLength(Box<MixingLengthModel>),
    /// Reynolds stress transport.
    Rsm(Box<ReynoldsStress>),
    /// A user closure (F-044).
    Plugin(Box<dyn PluginModel>),
}

use TurbulenceModel as T;

impl TurbulenceModel {
    /// Build the model `kind` from a context.
    pub fn new(kind: ModelKind, ctx: &ModelContext) -> Result<Self> {
        Ok(match kind {
            ModelKind::KEpsilon => T::KEpsilon(Box::new(KEpsilonModel::new(ctx)?)),
            ModelKind::KOmegaSst => T::KOmegaSst(Box::new(SstModel::new(ctx)?)),
            ModelKind::SpalartAllmaras => T::SpalartAllmaras(Box::new(new_spalart_allmaras(ctx)?)),
            ModelKind::Smagorinsky => T::Sgs(Box::new(AlgebraicSgs::new(SgsKind::Smagorinsky, ctx)?)),
            ModelKind::Wale => T::Sgs(Box::new(AlgebraicSgs::new(SgsKind::Wale, ctx)?)),
            ModelKind::Rsm => T::Rsm(Box::new(crate::turb::rsm::new_rsm(ctx)?)),
            ModelKind::MixingLength => T::MixingLength(Box::new(MixingLengthModel::new(ctx)?)),
        })
    }

    /// Which built-in model this is; `None` for a plugin.
    pub fn kind(&self) -> Option<ModelKind> {
        Some(match self {
            T::Plugin(_) => return None,
            T::KEpsilon(_) => ModelKind::KEpsilon,
            T::KOmegaSst(_) => ModelKind::KOmegaSst,
            T::SpalartAllmaras(_) => ModelKind::SpalartAllmaras,
            T::Sgs(m) => match m.kind {
                SgsKind::Smagorinsky => ModelKind::Smagorinsky,
                SgsKind::Wale => ModelKind::Wale,
            },
            T::MixingLength(_) => ModelKind::MixingLength,
            T::Rsm(_) => ModelKind::Rsm,
        })
    }

    /// The case name of the model (`k_epsilon`, `k_omega_sst`, ...), or the plugin's registry key.
    pub fn key(&self) -> &str {
        if let T::Plugin(p) = self {
            return p.key();
        }
        self.kind().map_or("", ModelKind::name)
    }

    /// One sweep on the velocity `u` and flux `phi`; returns the largest relative change of the eddy viscosity.
    pub fn update(&mut self, u: &VectorField, phi: &[f64]) -> f64 {
        match self {
            T::KEpsilon(m) => m.m.update(u, phi),
            T::KOmegaSst(m) => m.m.update(u, phi),
            T::SpalartAllmaras(m) => m.update(u, phi),
            T::Sgs(m) => m.update(u),
            T::MixingLength(m) => m.update(u),
            T::Rsm(m) => m.update(u, phi),
            T::Plugin(p) => p.update(u, phi),
        }
    }

    /// Effective face viscosity `nu + nu_t` for the momentum equation.
    pub fn nu_face(&self) -> Vec<f64> {
        match self {
            T::KEpsilon(m) => m.m.nu_face(),
            T::KOmegaSst(m) => m.m.nu_face(),
            T::SpalartAllmaras(m) => m.nu_face(),
            T::Sgs(m) => m.nu_face(),
            T::MixingLength(m) => m.nu_face(),
            T::Rsm(m) => m.nu_face(),
            T::Plugin(p) => p.nu_face(),
        }
    }

    /// Eddy viscosity of the cells.
    pub fn nut(&self) -> &[f64] {
        match self {
            T::KEpsilon(m) => &m.m.nut,
            T::KOmegaSst(m) => &m.m.nut,
            T::SpalartAllmaras(m) => &m.nut,
            T::Sgs(m) => m.nut(),
            T::MixingLength(m) => m.nut(),
            T::Rsm(m) => m.nut(),
            T::Plugin(p) => p.nut(),
        }
    }

    /// Wall distance of the cells.
    pub fn wall_distance(&self) -> &[f64] {
        match self {
            T::KEpsilon(m) => m.m.wall_distance(),
            T::KOmegaSst(m) => m.m.wall_distance(),
            T::SpalartAllmaras(m) => m.wall_distance(),
            T::Sgs(m) => m.wall_distance(),
            T::MixingLength(m) => m.wall_distance(),
            T::Rsm(m) => m.wall_distance(),
            T::Plugin(p) => p.wall_distance(),
        }
    }

    /// Transported scalars `(field name, field)`.
    pub fn scalars(&self) -> Vec<(&'static str, &ScalarField)> {
        match self {
            T::KEpsilon(m) => vec![("k", &m.m.k), ("epsilon", &m.m.eps)],
            T::KOmegaSst(m) => vec![("k", &m.m.k), ("omega", &m.m.omega)],
            T::SpalartAllmaras(m) => vec![("nuTilda", &m.nutilde)],
            T::Sgs(_) | T::MixingLength(_) => Vec::new(),
            T::Rsm(m) => m.scalars(),
            T::Plugin(p) => p.scalars(),
        }
    }

    /// Mutable access to a transported scalar by name.
    pub fn scalar_mut(&mut self, name: &str) -> Option<&mut ScalarField> {
        match (self, name) {
            (T::KEpsilon(m), "k") => Some(&mut m.m.k),
            (T::KEpsilon(m), "epsilon") => Some(&mut m.m.eps),
            (T::KOmegaSst(m), "k") => Some(&mut m.m.k),
            (T::KOmegaSst(m), "omega") => Some(&mut m.m.omega),
            (T::SpalartAllmaras(m), "nuTilda") => Some(&mut m.nutilde),
            (T::Rsm(m), n) => m.scalar_mut(n),
            (T::Plugin(p), n) => p.scalar_mut(n),
            _ => None,
        }
    }

    /// Wall-face `y+` in the order of the wall patches' faces.
    pub fn y_plus_faces(&self) -> Vec<f64> {
        match self {
            T::KEpsilon(m) => m.y_plus_faces(),
            T::KOmegaSst(m) => m.m.y_plus().to_vec(),
            T::SpalartAllmaras(m) => m.y_plus().to_vec(),
            T::Sgs(m) => m.y_plus_faces(),
            T::MixingLength(m) => m.y_plus_faces(),
            T::Rsm(_) => Vec::new(),
            T::Plugin(p) => p.y_plus_faces(),
        }
    }

    /// Wall faces (global indices) matching [`TurbulenceModel::y_plus_faces`].
    pub fn wall_faces(&self) -> Vec<usize> {
        match self {
            T::KEpsilon(m) => m.wall_faces.clone(),
            T::KOmegaSst(m) => m.wall_faces.clone(),
            T::SpalartAllmaras(m) => m.wall_faces().to_vec(),
            T::Sgs(m) => m.wall_faces(),
            T::MixingLength(m) => m.wall_faces(),
            T::Rsm(_) => Vec::new(),
            T::Plugin(p) => p.wall_faces(),
        }
    }

    /// Coefficients with current values, defaults and ranges.
    pub fn coefficients(&self) -> Vec<CoefficientInfo> {
        match self {
            T::KEpsilon(m) => m.coefficients(),
            T::KOmegaSst(_) => sst_coefficient_table(),
            T::SpalartAllmaras(m) => sa_infos(m.coef),
            T::Sgs(m) => m.coefficients(),
            T::MixingLength(m) => m.coefficients(),
            T::Rsm(m) => crate::turb::rsm::rsm_infos(m.coef),
            T::Plugin(p) => p.coefficients(),
        }
    }

    /// Start from the eddy viscosity of another model.
    pub fn initialize_from_nut(&mut self, nut: &[f64]) {
        match self {
            T::KEpsilon(m) => m.initialize_from_nut(nut),
            T::KOmegaSst(m) => {
                for (c, &v) in nut.iter().enumerate() {
                    m.m.omega.values[c] = (m.m.k.values[c].max(1e-12) / v.max(1e-30)).max(1e-10);
                }
                m.m.nut = nut.to_vec();
            }
            T::SpalartAllmaras(m) => m.initialize_from_nut(nut),
            T::Sgs(m) => m.initialize_from_nut(nut),
            T::MixingLength(m) => m.initialize_from_nut(nut),
            T::Rsm(m) => m.initialize_from_nut(nut),
            T::Plugin(p) => p.initialize_from_nut(nut),
        }
    }

    /// Apply the near-wall options of the case (called once after construction); k-epsilon and SST take them, the other
    /// models have none.
    pub fn apply_wall_options(&mut self, o: &WallOptions) -> std::result::Result<(), String> {
        match self {
            T::KEpsilon(m) => {
                apply_kepsilon(o, &mut m.m);
                Ok(())
            }
            T::KOmegaSst(m) => apply_sst(o, &mut m.m).map_err(|e| e.to_string()),
            T::SpalartAllmaras(_) | T::Sgs(_) | T::MixingLength(_) | T::Rsm(_) => Ok(()),
            T::Plugin(p) => p.apply_wall_options(o),
        }
    }

    /// A transient step of size `dt` is about to start (called once per step before [`TurbulenceModel::update`] by the
    /// transient algorithms). Models with a time derivative store their old level here.
    pub fn begin_step(&mut self, dt: f64) {
        match self {
            T::KEpsilon(m) => m.m.begin_step(dt, TimeScheme::ImplicitEuler),
            T::KOmegaSst(m) => m.m.begin_step(dt, TimeScheme::ImplicitEuler),
            T::SpalartAllmaras(m) => m.begin_step(dt),
            T::Sgs(_) | T::MixingLength(_) => {}
            T::Rsm(m) => m.begin_step(dt),
            T::Plugin(p) => p.begin_step(dt),
        }
    }

    /// A transient step of size `dt` with the momentum's time scheme `scheme` is about to start: k-epsilon, SST and SA without
    /// DES take the scheme; SA-DES, SA-DDES and the other models start the step of [`TurbulenceModel::begin_step`].
    pub fn begin_time_step(&mut self, dt: f64, scheme: TimeScheme) {
        match self {
            T::KEpsilon(m) => m.m.begin_step(dt, scheme),
            T::KOmegaSst(m) => m.m.begin_step(dt, scheme),
            T::SpalartAllmaras(m) if m.des == DesMode::Off => m.begin_time_step(dt, scheme),
            T::SpalartAllmaras(_) | T::Sgs(_) | T::MixingLength(_) | T::Rsm(_) => self.begin_step(dt),
            T::Plugin(p) => p.begin_time_step(dt, scheme),
        }
    }

    /// Does the model make its transient sweep at the start of every outer iteration of `pimple`, with the momentum's time
    /// scheme? k-epsilon, SST and SA without DES do; the others sweep once per step before the flow step (ADR 0199 question 3).
    pub fn updates_in_outer_iterations(&self) -> bool {
        match self {
            T::KEpsilon(_) | T::KOmegaSst(_) => true,
            T::SpalartAllmaras(m) => m.des == DesMode::Off,
            T::Sgs(_) | T::MixingLength(_) | T::Rsm(_) => false,
            T::Plugin(p) => p.updates_in_outer_iterations(),
        }
    }

    /// One diffusivity per periodic seam pair (`Pair`) or each face its owner's value (`Owner`); an error of the pairing is
    /// returned and leaves the rule unchanged.
    pub fn set_periodic_diffusivity(&mut self, mode: SeamDiffusivity) -> std::result::Result<(), String> {
        match self {
            T::KEpsilon(m) => m.m.set_periodic_diffusivity(mode),
            T::KOmegaSst(m) => m.m.set_periodic_diffusivity(mode),
            T::SpalartAllmaras(m) => m.set_periodic_diffusivity(mode),
            T::Sgs(m) => m.set_periodic_diffusivity(mode),
            T::MixingLength(m) => m.set_periodic_diffusivity(mode),
            T::Rsm(m) => m.set_periodic_diffusivity(mode),
            T::Plugin(p) => {
                let v = if mode == SeamDiffusivity::Pair { "pair" } else { "owner" };
                return p.set_option("periodic_diffusivity", v);
            }
        }
        .map_err(|e| e.to_string())
    }

    /// Explicit momentum source (acceleration per cell) beyond the eddy viscosity: the divergence of the Reynolds stress of the
    /// stress-transport model; `None` for the eddy-viscosity models.
    pub fn momentum_source(&self, u: &VectorField) -> Option<Vec<[f64; 3]>> {
        match self {
            T::Rsm(m) => Some(m.momentum_source(u)),
            T::KEpsilon(_) | T::KOmegaSst(_) | T::SpalartAllmaras(_) | T::Sgs(_) | T::MixingLength(_) => None,
            T::Plugin(p) => p.momentum_source(u),
        }
    }

    /// Gradient options of the explicit non-orthogonal flux of the model's transport equations (case value
    /// `solver.gradient_equations.turbulence`). `None` changes nothing. A model without a transport equation whose diffusion
    /// term takes the options (the algebraic models, the Reynolds stress model) refuses `Some` with the reason.
    pub fn set_gradient_options(&mut self, opts: Option<GradientOptions>) -> std::result::Result<(), String> {
        match self {
            T::KEpsilon(m) => m.m.gradient = opts,
            T::KOmegaSst(m) => m.m.gradient = opts,
            T::SpalartAllmaras(m) => m.gradient = opts,
            T::Sgs(_) | T::MixingLength(_) | T::Rsm(_) if opts.is_some() => {
                return Err(format!(
                    "the turbulence model '{}' has no transport equation whose diffusion term takes the gradient options (they act on k_epsilon, k_omega_sst and spalart_allmaras)",
                    self.key()
                ))
            }
            T::Sgs(_) | T::MixingLength(_) | T::Rsm(_) => {}
            T::Plugin(p) => return p.set_gradient_options(opts),
        }
        Ok(())
    }
}

/// Coefficient list of the Smagorinsky model for the settings schema (defaults).
pub fn smagorinsky_coefficient_table() -> Vec<CoefficientInfo> {
    sgs_infos(SgsKind::Smagorinsky, CS_DEFAULT, CW_DEFAULT, A_PLUS_SGS)
}

/// Coefficient list of the WALE model for the settings schema (defaults).
pub fn wale_coefficient_table() -> Vec<CoefficientInfo> {
    sgs_infos(SgsKind::Wale, CS_DEFAULT, CW_DEFAULT, A_PLUS_SGS)
}

/// Coefficient list of the mixing-length model for the settings schema (defaults).
pub fn mixing_length_coefficient_table() -> Vec<CoefficientInfo> {
    mixing_length_infos(0.41, 0.09, A_PLUS_ML)
}

// ---------------------------------------------------------------- plugin models (F-044, ADR 0014)

/// A user turbulence closure: what the solver needs from a model that is not built in. It is registered with
/// [`register_model`] and selected with `turbulence.model = "plugin"`, `turbulence.plugin = "<key>"`; its coefficients are
/// set from `turbulence.plugin_coefficients.<name>.value`.
pub trait PluginModel: Send {
    /// Registry key.
    fn key(&self) -> &str;
    /// One sweep on the velocity `u` and flux `phi`; returns the largest relative change of the eddy viscosity.
    fn update(&mut self, u: &VectorField, phi: &[f64]) -> f64;
    /// Effective face viscosity `nu + nu_t` for the momentum equation.
    fn nu_face(&self) -> Vec<f64>;
    /// Eddy viscosity of the cells.
    fn nut(&self) -> &[f64];
    /// Wall distance of the cells.
    fn wall_distance(&self) -> &[f64];
    /// Transported scalars `(field name, field)`.
    fn scalars(&self) -> Vec<(&'static str, &ScalarField)>;
    /// Mutable access to a transported scalar by name.
    fn scalar_mut(&mut self, name: &str) -> Option<&mut ScalarField>;
    /// Wall-face `y+` in the order of the wall patches' faces.
    fn y_plus_faces(&self) -> Vec<f64>;
    /// Wall faces (global indices) matching [`PluginModel::y_plus_faces`].
    fn wall_faces(&self) -> Vec<usize>;
    /// Coefficients with current values, defaults and ranges.
    fn coefficients(&self) -> Vec<CoefficientInfo>;
    /// Set a coefficient; `Err` carries the reason (unknown name, out of range, not overridable).
    fn set_coefficient(&mut self, name: &str, value: f64) -> std::result::Result<(), String>;
    /// Start from the eddy viscosity of another model.
    fn initialize_from_nut(&mut self, nut: &[f64]);
    /// Apply the near-wall options of the case; the default accepts them without effect.
    fn apply_wall_options(&mut self, _o: &WallOptions) -> std::result::Result<(), String> {
        Ok(())
    }
    /// A transient step of size `dt` is about to start; the default does nothing.
    fn begin_step(&mut self, _dt: f64) {}
    /// A transient step of size `dt` with the momentum's time scheme; the default calls [`PluginModel::begin_step`].
    fn begin_time_step(&mut self, dt: f64, _scheme: TimeScheme) {
        self.begin_step(dt);
    }
    /// Does the model sweep at the start of every outer iteration of `pimple`? Default `false`.
    fn updates_in_outer_iterations(&self) -> bool {
        false
    }
    /// Set a string-valued model option; the default accepts none.
    fn set_option(&mut self, name: &str, _value: &str) -> std::result::Result<(), String> {
        Err(format!("the model '{}' has no option '{name}'", self.key()))
    }
    /// Explicit momentum source (acceleration per cell) beyond the eddy viscosity; `None` by default.
    fn momentum_source(&self, _u: &VectorField) -> Option<Vec<[f64; 3]>> {
        None
    }
    /// Gradient options of the model's transport equations; the default accepts `None` only.
    fn set_gradient_options(&mut self, opts: Option<GradientOptions>) -> std::result::Result<(), String> {
        match opts {
            None => Ok(()),
            Some(_) => Err(format!(
                "the turbulence model '{}' has no transport equation whose diffusion term takes the gradient options (they act on k_epsilon, k_omega_sst and spalart_allmaras)",
                self.key()
            )),
        }
    }
}

/// A model factory: a [`TurbulenceModel::Plugin`] for a user closure, or a built-in model set up as the user wants.
pub type ModelFactory = Arc<dyn Fn(&ModelContext) -> Result<TurbulenceModel> + Send + Sync>;

struct Entry {
    key: String,
    doc: String,
    factory: ModelFactory,
}

fn registry() -> std::sync::MutexGuard<'static, Vec<Entry>> {
    static REG: OnceLock<Mutex<Vec<Entry>>> = OnceLock::new();
    REG.get_or_init(Default::default)
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Register (or replace) a model under `key`; a built-in key is replaced too.
pub fn register_model(key: &str, doc: &str, factory: ModelFactory) {
    let mut r = registry();
    if let Some(e) = r.iter_mut().find(|e| e.key == key) {
        e.doc = doc.into();
        e.factory = factory;
    } else {
        r.push(Entry {
            key: key.into(),
            doc: doc.into(),
            factory,
        });
    }
}

/// Keys and descriptions of the built-in and the registered models.
pub fn model_keys() -> Vec<(String, String)> {
    let r = registry();
    let mut v: Vec<(String, String)> = ModelKind::ALL
        .iter()
        .filter(|k| !r.iter().any(|e| e.key == k.name()))
        .map(|k| (k.name().to_string(), k.doc().to_string()))
        .collect();
    v.extend(r.iter().map(|e| (e.key.clone(), e.doc.clone())));
    v
}

/// Is a model built in or registered under `key`?
pub fn is_registered(key: &str) -> bool {
    ModelKind::ALL.iter().any(|k| k.name() == key) || registry().iter().any(|e| e.key == key)
}

/// Build the model registered under `key`, else the built-in model of that name.
pub fn create_model(key: &str, ctx: &ModelContext) -> Result<TurbulenceModel> {
    let f = registry().iter().find(|e| e.key == key).map(|e| e.factory.clone());
    match (f, ModelKind::ALL.into_iter().find(|k| k.name() == key)) {
        (Some(f), _) => f(ctx),
        (None, Some(kind)) => TurbulenceModel::new(kind, ctx),
        (None, None) => Err(Error::InvalidValue {
            path: "turbulence.plugin".into(),
            reason: format!(
                "no turbulence model registered as '{key}' (registered: {})",
                model_keys().into_iter().map(|k| k.0).collect::<Vec<_>>().join(", ")
            ),
        }),
    }
}

/// Is the built-in model `key` usable with a transient algorithm of the case tree (`solver.algorithm = "piso"` or
/// `"pimple"`)? (F-300, ADR 0225 D1.) `k_epsilon`, `k_omega_sst` and `spalart_allmaras` run with `pimple` (refused with
/// `piso` unless SA-DES); `smagorinsky`, `wale` and `rsm` are transient only; `mixing_length` runs steady and transient. Any
/// other key (a plug-in's) answers `false`: the case tree refuses `turbulence.model = "plugin"` with the transient algorithms.
pub fn supports_transient(key: &str) -> bool {
    ModelKind::ALL.iter().any(|k| k.name() == key)
}

/// Is `key` a subgrid-scale (large-eddy) model, which is not defined for the steady algorithms?
pub fn is_sgs_key(key: &str) -> bool {
    ModelKind::ALL.iter().any(|k| k.name() == key && k.is_sgs())
}

//! The typed case: the settings tree read once into discriminated unions (algorithm, turbulence model, mesh, boundary
//! conditions). Every leaf is read through one lenient reader that keeps the defaults the stringly readers had (a missing
//! value is `""`, `0.0`, `0` or `false`), so a case builds exactly the simulation it built before.

use crate::case::Diagnostic;
use rcfd_core::settings::SettingsTree;
use rcfd_core::vec3::Vec3;
use serde_json::Value;
use std::collections::BTreeMap;

/// The lenient reader of a settings tree (missing or mistyped leaves read as `""`, `0.0`, `0`, `false`).
#[derive(Clone, Copy)]
pub(crate) struct Reader<'a>(pub(crate) &'a SettingsTree);

impl Reader<'_> {
    pub(crate) fn s(&self, path: &str) -> String {
        self.0
            .get(path)
            .ok()
            .and_then(|v| v.as_str().map(String::from))
            .unwrap_or_default()
    }
    pub(crate) fn f(&self, path: &str) -> f64 {
        self.0.get(path).ok().and_then(|v| v.as_f64()).unwrap_or(0.0)
    }
    pub(crate) fn i(&self, path: &str) -> i64 {
        self.0.get(path).ok().and_then(|v| v.as_i64()).unwrap_or(0)
    }
    pub(crate) fn b(&self, path: &str) -> bool {
        self.0.get(path).ok().and_then(|v| v.as_bool()).unwrap_or(false)
    }
    /// A 3-vector; anything but a list of three yields `default`.
    pub(crate) fn v(&self, path: &str, default: Vec3) -> Vec3 {
        match self.0.get(path).ok().as_ref().and_then(Value::as_array) {
            Some(a) if a.len() == 3 => [0, 1, 2].map(|k| a[k].as_f64().unwrap_or(0.0)),
            _ => default,
        }
    }
}

/// A unit enum read from a settings name, with the name back.
macro_rules! named {
    ($(#[$m:meta])* $name:ident { $($(#[$vm:meta])* $v:ident = $s:literal),+ $(,)? }) => {
        $(#[$m])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum $name { $($(#[$vm])* $v),+ }
        impl $name {
            /// The variant of a settings name.
            pub fn parse(name: &str) -> Option<Self> {
                match name { $($s => Some(Self::$v),)+ _ => None }
            }
            /// The settings name.
            pub fn name(self) -> &'static str {
                match self { $(Self::$v => $s),+ }
            }
        }
        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(self.name())
            }
        }
    };
}

named!(
    /// `solver.algorithm`.
    Algorithm {
        /// Steady SIMPLE.
        Simple = "simple",
        /// Steady SIMPLEC.
        Simplec = "simplec",
        /// Steady pressure-velocity coupled.
        Coupled = "coupled",
        /// Transient PISO.
        Piso = "piso",
        /// Transient PIMPLE.
        Pimple = "pimple",
        /// Density-based compressible.
        Compressible = "compressible",
    }
);

impl Algorithm {
    /// simple, simplec or coupled: no simulated time.
    pub fn is_steady(self) -> bool {
        matches!(self, Self::Simple | Self::Simplec | Self::Coupled)
    }
    /// The segregated steady kernels, simple and simplec.
    pub fn is_simple(self) -> bool {
        matches!(self, Self::Simple | Self::Simplec)
    }
    /// The constant-density transient kernels, piso and pimple.
    pub fn is_transient(self) -> bool {
        matches!(self, Self::Piso | Self::Pimple)
    }
}

named!(
    /// `turbulence.sa.des`.
    Des {
        /// Plain Spalart-Allmaras.
        Off = "off",
        /// Detached-eddy simulation.
        Des = "des",
        /// Delayed DES.
        Ddes = "ddes",
    }
);

named!(
    /// `turbulence.rsm.pressure_strain`.
    PressureStrain {
        /// Speziale, Sarkar and Gatski.
        Ssg = "ssg",
        /// Launder, Reece and Rodi, isotropisation of production.
        LrrIp = "lrr_ip",
    }
);

/// `turbulence.model` with the settings only its model reads.
#[derive(Debug, Clone, PartialEq)]
pub enum Turbulence {
    /// No model.
    Laminar,
    /// k-epsilon of `turbulence.variant`.
    KEpsilon(rcfd_fv::turb::KEpsilonVariant),
    /// k-omega SST.
    KOmegaSst,
    /// Spalart-Allmaras, with its hybrid RANS-LES length scale.
    SpalartAllmaras {
        /// `turbulence.sa.des`.
        des: Des,
    },
    /// Smagorinsky subgrid scale.
    Smagorinsky,
    /// WALE subgrid scale.
    Wale,
    /// Prandtl mixing length.
    MixingLength,
    /// Reynolds stress transport.
    Rsm(PressureStrain),
    /// A built-in model by its key `turbulence.plugin`, without the case's wall options and with the coefficients of
    /// `turbulence.plugin_coefficients`.
    Plugin(String),
}

impl std::fmt::Display for Turbulence {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

impl Turbulence {
    fn read(r: Reader) -> Option<Self> {
        Some(match r.s("turbulence.model").as_str() {
            "laminar" => Self::Laminar,
            "k_epsilon" => Self::KEpsilon(match r.s("turbulence.variant").as_str() {
                "rng" => rcfd_fv::turb::KEpsilonVariant::Rng,
                "realizable" => rcfd_fv::turb::KEpsilonVariant::Realizable,
                _ => rcfd_fv::turb::KEpsilonVariant::Standard,
            }),
            "k_omega_sst" => Self::KOmegaSst,
            "spalart_allmaras" => Self::SpalartAllmaras {
                des: Des::parse(&r.s("turbulence.sa.des")).unwrap_or(Des::Off),
            },
            "smagorinsky" => Self::Smagorinsky,
            "wale" => Self::Wale,
            "mixing_length" => Self::MixingLength,
            "rsm" => {
                Self::Rsm(PressureStrain::parse(&r.s("turbulence.rsm.pressure_strain")).unwrap_or(PressureStrain::Ssg))
            }
            "plugin" => Self::Plugin(r.s("turbulence.plugin")),
            _ => return None,
        })
    }
    /// The settings name of `turbulence.model`.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Laminar => "laminar",
            Self::KEpsilon(_) => "k_epsilon",
            Self::KOmegaSst => "k_omega_sst",
            Self::SpalartAllmaras { .. } => "spalart_allmaras",
            Self::Smagorinsky => "smagorinsky",
            Self::Wale => "wale",
            Self::MixingLength => "mixing_length",
            Self::Rsm(_) => "rsm",
            Self::Plugin(_) => "plugin",
        }
    }
    /// Any model but laminar.
    pub fn enabled(&self) -> bool {
        *self != Self::Laminar
    }
    /// The model key: the plugin key for a plugin, else the settings name.
    pub fn key(&self) -> &str {
        match self {
            Self::Plugin(k) => k,
            m => m.name(),
        }
    }
    /// The library model, `None` for laminar and for a plugin key that names no built-in model.
    pub fn kind(&self) -> Option<rcfd_fv::turb::ModelKind> {
        use rcfd_fv::turb::ModelKind as K;
        Some(match self {
            Self::Laminar => return None,
            Self::Plugin(k) => return K::ALL.into_iter().find(|m| m.name() == k),
            Self::KEpsilon(_) => K::KEpsilon,
            Self::KOmegaSst => K::KOmegaSst,
            Self::SpalartAllmaras { .. } => K::SpalartAllmaras,
            Self::Smagorinsky => K::Smagorinsky,
            Self::Wale => K::Wale,
            Self::MixingLength => K::MixingLength,
            Self::Rsm(_) => K::Rsm,
        })
    }
    /// The Reynolds stress model, by name or as the plugin key `rsm`.
    pub fn is_rsm(&self) -> bool {
        self.key() == "rsm"
    }
    /// A subgrid-scale model (smagorinsky, wale).
    pub fn is_sgs(&self) -> bool {
        matches!(self, Self::Smagorinsky | Self::Wale)
    }
    /// A model without transported scalars (subgrid scale, mixing length).
    pub fn is_algebraic(&self) -> bool {
        matches!(self, Self::Smagorinsky | Self::Wale | Self::MixingLength)
    }
}

named!(
    /// `mesh.generator`.
    Generator {
        /// Lid-driven cavity.
        Cavity2d = "cavity_2d",
        /// Box with optional grading, layers and periodic pairs.
        Box2d = "box_2d",
        /// Channel.
        Channel2d = "channel_2d",
        /// Two channel blocks joined non-conformally.
        Channel2dInterface = "channel_2d_interface",
        /// O-grid around a cylinder.
        CylinderOgrid = "cylinder_ogrid",
        /// Box with a ramp.
        Wedge2d = "wedge_2d",
        /// Converging-diverging duct.
        Nozzle2d = "nozzle_2d",
        /// Full annulus.
        Annulus3d = "annulus_3d",
        /// Two annulus blocks joined at mid height.
        Annulus3dInterface = "annulus_3d_interface",
        /// Two unconnected annulus blocks (mixing plane).
        Annulus3dStage = "annulus_3d_stage",
        /// Rotor and stator blocks joined on a cylinder.
        Annulus3dCylindricalInterface = "annulus_3d_cylindrical_interface",
        /// The cylindrical interface pair cut to a sector.
        Annulus3dSectorCylindricalInterface = "annulus_3d_sector_cylindrical_interface",
        /// Annulus sector.
        Annulus3dSector = "annulus_3d_sector",
        /// Swept all-hex pipe.
        PipeSweep = "pipe_sweep",
        /// Axial fan blade passage.
        AxialFanSector = "axial_fan_sector",
        /// Uniform 3D box.
        Box3d = "box_3d",
    }
);

/// Where the mesh comes from (`mesh.source`).
#[derive(Debug, Clone, PartialEq)]
pub enum Mesh {
    /// A built-in generator.
    Generator(Generator),
    /// A mesh file relative to the case directory, scaled by `mesh.scale`.
    File {
        /// `mesh.file`.
        path: String,
        /// `mesh.scale`.
        scale: f64,
    },
}

named!(
    /// The velocity of a wall that moves or slips (`velocity` of a boundary).
    WallMotion {
        /// Prescribed tangential wall velocity.
        MovingWall = "moving_wall",
        /// Prescribed shear stress.
        Shear = "shear",
        /// Navier slip.
        PartialSlip = "partial_slip",
        /// Thermocapillary stress.
        Marangoni = "marangoni",
    }
);

/// `boundaries.<n>.velocity`.
#[derive(Debug, Clone, PartialEq)]
pub enum VelocityBc {
    /// Fixed value, or per component expressions (`velocity_expression_x|y|z`).
    Fixed,
    /// Zero gradient.
    ZeroGradient,
    /// Symmetry plane.
    Symmetry,
    /// Fixed on inflow, zero gradient on outflow.
    Freestream,
    /// A moving or slipping wall.
    Wall(WallMotion),
}

named!(
    /// `boundaries.<n>.pressure`.
    PressureBc {
        /// Zero gradient.
        ZeroGradient = "zero_gradient",
        /// Fixed value.
        Fixed = "fixed",
        /// Fixed on outflow.
        Freestream = "freestream",
    }
);

named!(
    /// `boundaries.<n>.temperature`.
    TemperatureBc {
        /// Adiabatic.
        ZeroGradient = "zero_gradient",
        /// Fixed value, expression or user function.
        Fixed = "fixed",
        /// Prescribed heat flux.
        HeatFlux = "heat_flux",
        /// Convective (conjugate) wall.
        Convection = "convection",
    }
);

/// One entry of `boundaries`: the condition of each equation and the values more than one condition reads.
#[derive(Debug, Clone, PartialEq)]
pub struct Boundary {
    /// Velocity condition.
    pub velocity: VelocityBc,
    /// `velocity_value`: the fixed value, the free-stream value, the base of the expressions and the wall velocity.
    pub velocity_value: Vec3,
    /// `velocity_udf` (`""` = none).
    pub velocity_udf: String,
    /// Pressure condition.
    pub pressure: PressureBc,
    /// `pressure_value`.
    pub pressure_value: f64,
    /// Temperature condition.
    pub temperature: TemperatureBc,
}

impl Boundary {
    fn read(r: Reader, b: &str) -> Option<Self> {
        let at = |k: &str| format!("{b}.{k}");
        let kind = r.s(&at("velocity"));
        let velocity = match kind.as_str() {
            "fixed" => VelocityBc::Fixed,
            "zero_gradient" => VelocityBc::ZeroGradient,
            "symmetry" => VelocityBc::Symmetry,
            "freestream" => VelocityBc::Freestream,
            k => VelocityBc::Wall(WallMotion::parse(k)?),
        };
        Some(Boundary {
            velocity,
            velocity_value: r.v(&at("velocity_value"), [0.0; 3]),
            velocity_udf: r.s(&at("velocity_udf")),
            pressure: PressureBc::parse(&r.s(&at("pressure")))?,
            pressure_value: r.f(&at("pressure_value")),
            temperature: TemperatureBc::parse(&r.s(&at("temperature")))?,
        })
    }
}

/// The step of the transient kernel of a piso or pimple case: the fractional step with `solver.time_advance = "fractional_step"`
/// (refused with pimple by the case check), else PISO, or PIMPLE with its outer iterations and relaxation.
fn transient_algorithm(r: Reader, algorithm: Algorithm) -> rcfd_fv::pimple::Algorithm {
    use rcfd_fv::pimple::{fractional::FractionalSettings, Algorithm as Step};
    if r.s("solver.time_advance") == "fractional_step" {
        Step::Fractional(FractionalSettings {
            incremental: r.s("solver.fractional_form") != "chorin",
            kim_moin: r.s("solver.fractional_boundary") != "plain",
        })
    } else if algorithm == Algorithm::Pimple {
        Step::Pimple {
            n_outer: r.i("solver.n_outer") as usize,
            alpha_u: r.f("solver.alpha_u"),
            alpha_p: r.f("solver.alpha_p"),
        }
    } else {
        Step::Piso
    }
}

/// The typed case.
#[derive(Debug, Clone, PartialEq)]
pub struct CaseSpec {
    /// `solver.algorithm`.
    pub algorithm: Algorithm,
    /// The step of the transient kernel for piso and pimple (`solver.time_advance`, `solver.n_outer`, `solver.alpha_u`,
    /// `solver.alpha_p`, `solver.fractional_form`, `solver.fractional_boundary`); `None` for the other algorithms.
    pub transient: Option<rcfd_fv::pimple::Algorithm>,
    /// `turbulence`.
    pub turbulence: Turbulence,
    /// `mesh.source` with its generator or file.
    pub mesh: Mesh,
    /// `boundaries`, by patch name.
    pub boundaries: BTreeMap<String, Boundary>,
}

impl CaseSpec {
    /// The generator, `None` for a mesh file.
    pub fn generator(&self) -> Option<Generator> {
        match self.mesh {
            Mesh::Generator(g) => Some(g),
            Mesh::File { .. } => None,
        }
    }

    /// Read the typed case from a settings tree; a name no variant has is reported at its path.
    pub fn from_tree(tree: &SettingsTree) -> Result<CaseSpec, Vec<Diagnostic>> {
        let r = Reader(tree);
        let bad = |path: &str, what: &str| {
            vec![Diagnostic {
                path: path.into(),
                line: None,
                message: format!("unknown {what} '{}'", r.s(path)),
            }]
        };
        let algorithm =
            Algorithm::parse(&r.s("solver.algorithm")).ok_or_else(|| bad("solver.algorithm", "algorithm"))?;
        let transient = algorithm.is_transient().then(|| transient_algorithm(r, algorithm));
        let turbulence = Turbulence::read(r).ok_or_else(|| bad("turbulence.model", "turbulence model"))?;
        let mesh = if r.s("mesh.source") == "file" {
            Mesh::File {
                path: r.s("mesh.file"),
                scale: r.f("mesh.scale"),
            }
        } else {
            Mesh::Generator(Generator::parse(&r.s("mesh.generator")).ok_or_else(|| bad("mesh.generator", "generator"))?)
        };
        let mut boundaries = BTreeMap::new();
        for n in tree.names("boundaries").unwrap_or_default() {
            let b = format!("boundaries.{n}");
            let bc = Boundary::read(r, &b).ok_or_else(|| bad(&b, "boundary condition in"))?;
            boundaries.insert(n, bc);
        }
        Ok(CaseSpec {
            algorithm,
            transient,
            turbulence,
            mesh,
            boundaries,
        })
    }
}

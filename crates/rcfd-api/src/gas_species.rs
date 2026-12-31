//! A gas of several species in the variable-density solver (F-1555, ADR 1693): with `fluid.density = "ideal_gas"` the
//! `species.<name>` of a case make up the gas. Their molar masses and thermodynamic polynomials come from `fluid.thermo` (a
//! file) or `fluid.thermo_text`, read with `rcfd-reactor` and handed to `rcfd_fv::varden` as plain numbers.

use crate::case::{Case, Diagnostic};
use crate::exprs;
use crate::scalars::{balance_of, section_names};
use crate::sim::{conv_scheme, get_b, get_f, get_s};
use rcfd_core::Dimension;
use rcfd_fv::varden::{FlameSettings, GasMixture, GasSpecies, SpeciesDiffusion, ThermoRange};
use rcfd_fv::{FvGeometry, ScalarField};
use rcfd_reactor::mech::Mechanism;

/// The elements whose atomic weight the reader of the data knows.
const ELEMENTS: &str = "H D HE C N O F NE S CL AR BR";
/// Default of `fluid.species_convection`.
const SCHEME: &str = "tvd_van_leer";

fn diag(path: impl Into<String>, message: impl Into<String>) -> Diagnostic {
    Diagnostic {
        path: path.into(),
        line: None,
        message: message.into(),
    }
}

/// Is the gas of the case made of species?
pub fn enabled(case: &Case) -> bool {
    crate::vd::enabled(case) && !section_names(case, "species").is_empty()
}

fn has_expression(case: &Case, name: &str) -> bool {
    !get_s(case, &format!("species.{name}.initial_expression"))
        .trim()
        .is_empty()
}

/// Settings checks: the keys of this feature where nothing reads them, and what a gas of several species does not take.
pub(crate) fn check(case: &Case) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    let names = section_names(case, "species");
    if !crate::vd::enabled(case) {
        if !get_s(case, "initial.temperature_expression").trim().is_empty() {
            out.push(diag(
                "initial.temperature_expression",
                "an initial temperature over x, y, z needs the variable-density solver (fluid.density = \"ideal_gas\")",
            ));
        }
        for n in names.iter().filter(|n| has_expression(case, n)) {
            out.push(diag(
                format!("species.{n}.initial_expression"),
                "an initial mass fraction over x, y, z needs the variable-density solver (fluid.density = \"ideal_gas\")",
            ));
        }
    } else {
        let ctx = exprs::spatial_context(case);
        let compiled = exprs::compile_bc(case, "initial.temperature_expression", Dimension::TEMPERATURE, &ctx);
        out.extend(compiled.err().into_iter().flatten());
    }
    if !enabled(case) {
        let set = |path: &str, default: &str| get_s(case, path) != default;
        for (path, default) in [
            ("fluid.thermo", ""),
            ("fluid.thermo_text", ""),
            ("fluid.species_convection", SCHEME),
        ] {
            if set(path, default) {
                out.push(diag(
                    path,
                    "this setting needs fluid.density = \"ideal_gas\" and species.<name>: a gas of several species",
                ));
            }
        }
        return out;
    }
    out.extend(refusals(case, &names));
    match load(case, &names) {
        Err(e) => out.extend(e),
        // a burnt gas that cannot be found is said before the run
        Ok(species) if out.is_empty() && crate::flame::enabled(case) && crate::flame::check(case).is_empty() => {
            let made = data_of(case, &names).and_then(|m| crate::flame::build(case, names, &species, &m));
            out.extend(made.err().into_iter().flatten());
        }
        Ok(_) => {}
    }
    out
}

/// What is refused beside species, each at its key.
fn refusals(case: &Case, names: &[String]) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    let mut no = |on: bool, path: &str, why: &str| {
        if on {
            out.push(diag(path, format!("a gas of several species (species.<name>) {why}")));
        }
    };
    no(
        get_s(case, "solver.algorithm") != "pimple",
        "solver.algorithm",
        "runs in time only for now: set solver.algorithm = \"pimple\"",
    );
    no(
        get_s(case, "fluid.mode") == "low_mach",
        "fluid.mode",
        "needs the compressible mode: the low_mach mode solves for the temperature, not for the enthalpy of the species",
    );
    no(
        crate::vd::real_gas(case),
        "fluid.density",
        "is an ideal gas: set fluid.density = \"ideal_gas\"",
    );
    for (path, default) in [("fluid.gas_constant", 287.058), ("fluid.gamma", 1.4)] {
        no(
            (get_f(case, path) - default).abs() > 1e-300,
            path,
            "takes this value from its composition and would ignore the key; remove it",
        );
    }
    no(
        get_f(case, "fluid.conductivity") <= 0.0,
        "fluid.conductivity",
        "needs a conductivity [W/m/K]: 0 would take mu cp / Pr with the heat capacity of a gas that is not in the case",
    );
    no(
        !section_names(case, "scalars").is_empty(),
        "scalars",
        "does not carry passive scalars",
    );
    // by name here, and not only in the list of this solver: F-1503 takes that row away, and the heat and the species that eddies
    // carry are in neither equation of a mixture
    no(
        crate::turb::enabled(case),
        "turbulence.model",
        "takes no turbulence model yet: its energy and species equations have no eddy transport",
    );
    no(
        crate::chemistry::enabled(case),
        "chemistry.model",
        "does not react yet: set chemistry.model = \"off\"",
    );
    no(
        crate::particles::enabled(case),
        "particles.enabled",
        "does not carry particles yet",
    );
    no(
        crate::restart::requested(case),
        "restart.from",
        "cannot be continued from a file yet: the file would lack the mass fractions",
    );
    no(
        get_b(case, "limits.scalar.enabled"),
        "limits.scalar.enabled",
        "is not clipped: that would make mass",
    );
    no(
        get_b(case, "dynamic_mesh.enabled"),
        "dynamic_mesh.enabled",
        "needs a mesh at rest for now",
    );
    no(
        crate::sim::has_mesh_sliding(case),
        "mesh.sliding",
        "does not pass a sliding interface",
    );
    no(
        crate::sim::has_mesh_overset(case),
        "mesh.overset",
        "is not carried between overlapping meshes",
    );
    no(
        get_b(case, "mixing_plane.enabled"),
        "mixing_plane.enabled",
        "does not pass a mixing plane",
    );
    for f in ["mesh.periodic_x", "mesh.periodic_y"] {
        no(get_b(case, f), f, "has no periodic boundaries");
    }
    no(
        !section_names(case, crate::periodic_pairs::TABLE).is_empty(),
        crate::periodic_pairs::TABLE,
        "has no periodic boundaries",
    );
    for n in section_names(case, "boundaries") {
        let b = |f: &str| format!("boundaries.{n}.{f}");
        let is = |f: &str, v: &[&str]| v.contains(&get_s(case, &b(f)).as_str());
        let closed = "stays in a closed vessel for now: walls and symmetry planes only, no inlet and no outlet";
        no(is("inlet", &["stagnation", "mass_flow"]), &b("inlet"), closed);
        no(is("velocity", &["zero_gradient", "freestream"]), &b("velocity"), closed);
        no(is("pressure", &["fixed", "freestream"]), &b("pressure"), closed);
    }
    for r in section_names(case, "reports") {
        let path = format!("reports.{r}.type");
        no(
            get_s(case, &path) == "scalar_flux",
            &path,
            "has no flux through its walls to report; scalar_average works",
        );
    }
    let balance = balance_of(case);
    let ctx = exprs::spatial_context(case);
    let any_expression = names.iter().any(|n| has_expression(case, n));
    for n in names {
        let p = |f: &str| format!("species.{n}.{f}");
        no(
            get_f(case, &p("source")) != 0.0,
            &p("source"),
            "takes no source: it would make mass of a species from nothing",
        );
        for b in section_names(case, &p("boundaries")) {
            let key = p(&format!("boundaries.{b}.type"));
            no(
                get_s(case, &key) != "zero_gradient",
                &key,
                "takes zero_gradient only for now: nothing goes through a wall",
            );
        }
        if *n == balance {
            no(
                has_expression(case, n),
                &p("initial_expression"),
                "closes its balance species by difference: give the expression to the others",
            );
            no(
                any_expression && get_f(case, &p("initial")) != 0.0,
                &p("initial"),
                "closes its balance species by difference where another species starts from an expression; remove this value",
            );
        }
    }
    for n in names {
        if let Err(e) = exprs::compile_bc(case, &format!("species.{n}.initial_expression"), Dimension::NONE, &ctx) {
            out.extend(e);
        }
    }
    out
}

/// The species of the case with their molar masses and polynomials, in the order of `names`.
fn load(case: &Case, names: &[String]) -> Result<Vec<GasSpecies>, Vec<Diagnostic>> {
    let data = crate::chemistry::text_of(case, "fluid", "thermo", "thermo_text").map_err(|e| vec![e])?;
    let Some((key, thermo)) = data else {
        return Err(vec![diag(
            "fluid.thermo",
            "species with fluid.density = \"ideal_gas\" need thermodynamic data: fluid.thermo (a CHEMKIN file) or fluid.thermo_text",
        )]);
    };
    let (mut species, mut errs) = (Vec::new(), Vec::new());
    for n in names {
        let list = format!("ELEMENTS {ELEMENTS} END\nSPECIES {n} END\n");
        let s = match Mechanism::from_chemkin(&list, Some(&thermo)) {
            Ok(m) => m.species.into_iter().next(),
            // a line number belongs to the data, no matter which species is asked for
            Err(e) if e.line > 0 => return Err(vec![diag(key, format!("line {}: {}", e.line, e.msg))]),
            Err(e) => {
                errs.push(diag(format!("species.{n}"), format!("{} (data: {key})", e.msg)));
                continue;
            }
        };
        let Some(s) = s else { continue };
        let ranges = s
            .to_nasa9()
            .into_iter()
            .map(|r| ThermoRange {
                t_low: r.t_low,
                t_high: r.t_high,
                a: r.a,
                b: r.b[0],
            })
            .collect();
        let sc = get_f(case, &format!("species.{n}.schmidt"));
        species.push(GasSpecies {
            name: n.clone(),
            w: s.w,
            ranges,
            diffusion: if sc > 0.0 {
                SpeciesDiffusion::Schmidt(sc)
            } else {
                SpeciesDiffusion::Diffusivity(get_f(case, &format!("species.{n}.diffusivity")))
            },
            relax: get_f(case, &format!("species.{n}.relax")),
        });
    }
    if errs.is_empty() {
        Ok(species)
    } else {
        Err(errs)
    }
}

/// The data of all species of the case together, without reactions.
fn data_of(case: &Case, names: &[String]) -> Result<Mechanism, Vec<Diagnostic>> {
    let data = crate::chemistry::text_of(case, "fluid", "thermo", "thermo_text").map_err(|e| vec![e])?;
    let (key, thermo) = data.unwrap_or_default();
    let list = format!("ELEMENTS {ELEMENTS} END\nSPECIES {} END\n", names.join(" "));
    Mechanism::from_chemkin(&list, Some(&thermo)).map_err(|e| vec![diag(key, e.msg)])
}

/// The gas of a case, its mass fractions at the start, and its flame.
pub(crate) struct Gas {
    pub mixture: GasMixture,
    pub y: Vec<ScalarField>,
    pub flame: Option<(FlameSettings, crate::flame::Composition)>,
}

/// The gas of the case; `None` for a case without species.
pub(crate) fn build(case: &Case, geom: &FvGeometry) -> Result<Option<Gas>, Vec<Diagnostic>> {
    if !enabled(case) {
        return Ok(None);
    }
    let names = section_names(case, "species");
    let scheme = conv_scheme(&get_s(case, "fluid.species_convection"));
    if crate::flame::enabled(case) {
        let (species, mech) = (load(case, &names)?, data_of(case, &names)?);
        let (mut mixture, settings, parts) = crate::flame::build(case, names, &species, &mech)?;
        mixture.convection = scheme.unwrap_or(mixture.convection);
        let y = [0.0, 1.0].iter().zip(&mixture.species);
        return Ok(Some(Gas {
            y: y.map(|(v, s)| ScalarField::uniform(&s.name, geom, *v)).collect(),
            mixture,
            flame: Some((settings, parts)),
        }));
    }
    let mut mix = GasMixture::new(load(case, &names)?);
    let balance = balance_of(case);
    mix.balance = names.iter().position(|n| *n == balance).unwrap_or(names.len() - 1);
    if let Some(s) = scheme {
        mix.convection = s;
    }
    let ctx = exprs::spatial_context(case);
    let mut y = Vec::new();
    for n in &names {
        let mut f = ScalarField::uniform(n, geom, get_f(case, &format!("species.{n}.initial")));
        if let Some(ex) = exprs::compile_bc(case, &format!("species.{n}.initial_expression"), Dimension::NONE, &ctx)? {
            for (v, x) in f.values.iter_mut().zip(geom.mesh.cell_centres()) {
                *v = ex.eval(&[x[0], x[1], x[2], 0.0]);
            }
        }
        y.push(f);
    }
    Ok(Some(Gas {
        mixture: mix,
        y,
        flame: None,
    }))
}

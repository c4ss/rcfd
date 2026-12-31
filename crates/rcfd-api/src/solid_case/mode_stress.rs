//! F-1054 (ADR 1581): the table `[mode_stress]` of the solid case file: stress and strain of one mode at a stated amplitude,
//! alone and beside the mean state.
//!
//! The table is taken out of the parsed file before the others and checked by a schema of its own ([`mode_stress_schema`]).
//! `run_solid_case_any` then writes a second `.vtu` and the entry `mode_stress` of the report. A case without the table takes
//! every path it took before.
//!
//! A mode has no amplitude of its own. The amplitude is an input of the case, and the result is not the stress of a real
//! vibration: the report says so ([`MEANING`]).

use super::*;
use rcfd_fem::fatigue::harmonic_max_principal;
use rcfd_fem::gyro::SplitMode;
use rcfd_fem::mode_stress::{equivalent_strain, mode_stress, About, Amplitude, Mode, ModeStress, NodalModeStress};
use rcfd_fem::recover::principal;
use rcfd_io::vtk::FeArray;

/// What the report says of the numbers of `mode_stress`.
pub const MEANING: &str =
    "the stress of a free vibration in this one mode IF it had the stated amplitude; the amplitude is an \
input of the case and not a computed response, so these are not the stresses of a real vibration";

/// The growth of a mode over its angular frequency above which it has no amplitude (that of `rcfd_fem`'s stability flag).
const STEADY: f64 = 1e-8;

/// `[mode_stress]` of a built case.
#[derive(Debug, Clone, PartialEq)]
pub struct ModeStressSetup {
    /// The mode, from 1; with `[rotating]` the track.
    pub mode: usize,
    /// The speed, rad/s, with `[rotating]` only.
    pub speed: Option<f64>,
    /// The amplitude.
    pub amplitude: Amplitude,
    /// `mode_stress.vtu` as given; empty: not written.
    pub vtu: String,
}

/// The stress of a mode as the case file gives it: the library's result, the report's entry and the `.vtu` text.
#[derive(Debug, Clone)]
pub struct ModeStressOutput {
    /// The result.
    pub result: ModeStress,
    /// The entry `mode_stress` of the report.
    pub report: Value,
    /// The text of the `.vtu`.
    pub vtu: String,
}

/// The schema of `[mode_stress]`, as the table `mode_stress` of an object.
pub fn mode_stress_schema() -> Schema {
    let table = Schema::object()
        .doc("The stress and strain of one mode at a stated amplitude (F-1054, ADR 1581)")
        .field(
            "mode",
            Schema::int(1)
                .range(1.0, 1.0e4)
                .doc("The mode, from 1 (required); with [rotating] the track of the Campbell table"),
        )
        .field(
            "speed",
            Schema::float(0.0)
                .unit("rad/s")
                .doc("With [rotating] (required there): one of its speeds, a plain number in rad/s"),
        )
        .field(
            "modal_coordinate",
            Schema::float(0.0).doc("The amplitude as the coordinate of the mass-normalised mode, m sqrt(kg)"),
        )
        .field(
            "displacement",
            Schema::float(0.0)
                .dim(Dimension::LENGTH)
                .doc("The amplitude as the largest displacement on `set`"),
        )
        .field(
            "set",
            Schema::string("").doc("The node set of `displacement` (required with it)"),
        )
        .field(
            "vtu",
            Schema::string("mode_stress.vtu").doc("The file of the fields (empty: none)"),
        );
    Schema::object()
        .doc("The mode stress request of a solid case file (F-1054, ADR 1581)")
        .field("mode_stress", table)
}

/// The parsed file without `[mode_stress]` and that table alone (as `{"mode_stress": ...}`); `(None, None)` without it.
pub(super) fn split(raw: &Value) -> (Option<Value>, Option<Value>) {
    let Some(v) = raw.get("mode_stress") else {
        return (None, None);
    };
    let mut main = raw.clone();
    if let Some(m) = main.as_object_mut() {
        m.remove("mode_stress");
    }
    (Some(main), Some(json!({ "mode_stress": v })))
}

/// The tables whose modes are not taken, or that solve no mode.
const REFUSED_TABLES: [&str; 14] = [
    "buckling",
    "cyclic",
    "cyclic_modal",
    "direct_harmonic",
    "fatigue",
    "harmonic",
    "nonlinear",
    "radiated_sound",
    "random_vibration",
    "reduction",
    "shell_sections",
    "superelements",
    "time_stepping",
    "transient",
];

impl SolidCase {
    /// The refusals of the table (ADR 1581, "The key").
    pub(super) fn mode_stress_errors(&self) -> Vec<Diagnostic> {
        let Some(m) = &self.mode_stress else {
            return Vec::new();
        };
        let t = &self.text;
        let mut out = Vec::new();
        for k in REFUSED_TABLES.iter().filter(|k| self.given(k)) {
            out.push(diag(t, "mode_stress", format!("does not apply with [{k}]")));
        }
        let d = self.data();
        let rotating = self.given("rotating");
        let modes = if rotating || self.given("prestressed_modal") {
            let x = self.ext();
            x[if rotating { "rotating" } else { "prestressed_modal" }]["modes"].as_i64()
        } else if str_at(&d["analysis"], "type") == "modal" {
            d["analysis"]["modes"].as_i64()
        } else {
            if out.is_empty() {
                out.push(diag(
                    t,
                    "mode_stress",
                    "needs modes: [analysis] type = \"modal\", [prestressed_modal] or [rotating]",
                ));
            }
            return out;
        };
        let mode = m["mode"].as_i64().unwrap_or(1);
        if !self.given("mode_stress.mode") {
            out.push(diag(t, "mode_stress.mode", "required: the mode, from 1"));
        } else if modes.is_some_and(|n| mode > n) {
            let n = modes.unwrap_or(0);
            out.push(diag(
                t,
                "mode_stress.mode",
                format!("mode {mode} of {n} computed modes"),
            ));
        }
        let speeds = floats(&self.ext()["rotating"], "speeds");
        match (rotating, self.given("mode_stress.speed")) {
            (true, false) => out.push(diag(
                t,
                "mode_stress.speed",
                format!("required with [rotating]: one of its speeds {speeds:?} rad/s"),
            )),
            (false, true) => out.push(diag(t, "mode_stress.speed", "applies to [rotating] only")),
            (true, true) if !speeds.contains(&f64_at(m, "speed")) => out.push(diag(
                t,
                "mode_stress.speed",
                format!("{} rad/s is not one of rotating.speeds {speeds:?}", f64_at(m, "speed")),
            )),
            _ => {}
        }
        let given = ["displacement", "modal_coordinate"].map(|k| self.given(&format!("mode_stress.{k}")));
        match given {
            [false, false] => out.push(diag(
                t,
                "mode_stress",
                "a mode has no amplitude of its own: state one, `displacement` with `set`, or `modal_coordinate`",
            )),
            [true, true] => out.push(diag(
                t,
                "mode_stress.modal_coordinate",
                "one amplitude: `displacement` is given",
            )),
            [displacement, _] => {
                let k = if displacement {
                    "displacement"
                } else {
                    "modal_coordinate"
                };
                let a = f64_at(m, k);
                if !(a.is_finite() && a > 0.0) {
                    out.push(diag(
                        t,
                        &format!("mode_stress.{k}"),
                        format!("{a} is not a finite amplitude above 0"),
                    ));
                }
            }
        }
        match (given[0], self.given("mode_stress.set")) {
            (true, false) => out.push(diag(
                t,
                "mode_stress.set",
                "required with `displacement`: the node set that has it",
            )),
            (false, true) => out.push(diag(t, "mode_stress.set", "applies to `displacement` only")),
            _ => {}
        }
        // the files are written one after the other: a second one of the same name would replace the first
        let name = str_at(m, "vtu");
        let mass = self.mass_properties.as_ref().map_or("", |p| str_at(p, "file"));
        let ext = self.ext();
        let others = [
            ("output.vtu", if rotating { "" } else { str_at(&d["output"], "vtu") }),
            ("output.report", str_at(&d["output"], "report")),
            (
                "rotating.table",
                if rotating {
                    str_at(&ext["rotating"], "table")
                } else {
                    ""
                },
            ),
            ("mass_properties.file", mass),
        ];
        if let Some((k, _)) = others.iter().find(|(_, o)| !name.is_empty() && *o == name) {
            out.push(diag(t, "mode_stress.vtu", format!("'{name}' is the name of {k}")));
        }
        out
    }

    /// The table of the built case; an unknown node set is refused at its key.
    pub(super) fn mode_stress_setup(&self, model: &SolidModel) -> Result<Option<ModeStressSetup>, Vec<Diagnostic>> {
        let Some(m) = &self.mode_stress else {
            return Ok(None);
        };
        let amplitude = if self.given("mode_stress.displacement") {
            let set = str_at(m, "set").to_string();
            if model.mesh().node_set(&set).is_none() {
                let known: Vec<&str> = model.mesh().node_set_names().collect();
                let known = known.join(", ");
                return Err(vec![diag(
                    &self.text,
                    "mode_stress.set",
                    format!("node set '{set}' does not exist (node sets: {known})"),
                )]);
            }
            let value = f64_at(m, "displacement");
            Amplitude::LargestDisplacement { set, value }
        } else {
            Amplitude::ModalCoordinate(f64_at(m, "modal_coordinate"))
        };
        Ok(Some(ModeStressSetup {
            mode: m["mode"].as_u64().unwrap_or(1).max(1) as usize,
            speed: self.given("mode_stress.speed").then(|| f64_at(m, "speed")),
            amplitude,
            vtu: str_at(m, "vtu").to_string(),
        }))
    }
}

/// The modes a run hands over.
pub(super) enum Modes<'a> {
    /// Of `[analysis] type = "modal"` or `[prestressed_modal]`.
    Modal(&'a ModalResult),
    /// Of `[rotating]`.
    Tracks(&'a CampbellTable),
    /// Of `[rotating]` with `coriolis = true`.
    Split(&'a [SplitModes]),
}

/// The stress of the mode of `[mode_stress]`; `None` without the table.
pub(super) fn of_run(setup: &SolidSetup, modes: &Modes) -> Result<Option<ModeStressOutput>, Vec<Diagnostic>> {
    let Some(asked) = &setup.mode_stress else {
        return Ok(None);
    };
    let t = setup.text.as_str();
    let at = |key: &str, m: String| vec![diag(t, key, m)];
    let err = |e: FemError| at("mode_stress", e.to_string());
    let model = &setup.model;
    let k = asked.mode - 1;
    let speed = asked.speed.unwrap_or(0.0);
    let missing = |n: usize| at("mode_stress.mode", format!("mode {} of {n} modes", asked.mode));
    let mut whirl: Option<&SplitMode> = None;
    let mode = match modes {
        Modes::Modal(m) => Mode {
            re: m.modes.get(k).ok_or_else(|| missing(m.modes.len()))?,
            im: None,
            eigenvalue: m.eigenvalues[k],
        },
        Modes::Tracks(c) => {
            let track = c.tracks.get(k).ok_or_else(|| missing(c.tracks.len()))?;
            let j = c.speeds.iter().position(|&s| s == speed);
            let found = j.and_then(|j| Some((track.modes[j].as_ref()?, track.eigenvalues[j]?)));
            let (re, eigenvalue) = found.ok_or_else(|| {
                let m = format!(
                    "track {} has no mode at {speed} rad/s (a loss of stiffness)",
                    asked.mode
                );
                at("mode_stress.speed", m)
            })?;
            Mode {
                re,
                im: None,
                eigenvalue,
            }
        }
        Modes::Split(speeds) => {
            let of = speeds.iter().find(|s| s.speed == speed);
            let list = of.map_or(&[][..], |s| &s.modes);
            let m = list.get(k).ok_or_else(|| missing(list.len()))?;
            if m.growth.abs() > STEADY * m.omega.abs() {
                let m = format!("the mode grows by {:e} 1/s: it has no steady amplitude", m.growth);
                return Err(at("mode_stress.mode", m));
            }
            whirl = Some(m);
            Mode {
                re: &m.re,
                im: Some(&m.im),
                eigenvalue: m.eigenvalue,
            }
        }
    };

    // D5: the mean state, solved as the analysis solved it
    let spin = match (&setup.time_random, &setup.intermediate) {
        (
            Some(Part2Analysis::Coriolis {
                axis, origin, options, ..
            }),
            _,
        )
        | (
            None,
            Some(IntermediateAnalysis::Rotating {
                axis, origin, options, ..
            }),
        ) => Some((*axis, *origin, options)),
        _ => None,
    };
    let result = if let Some((axis, origin, options)) = spin {
        let part = RotatingPart::new(model, axis, origin, options).map_err(err)?;
        let unit = if options.stress_stiffening {
            part.unit_prestress().clone()
        } else {
            let stiff = options.clone().stress_stiffening(true);
            let part = RotatingPart::new(model, axis, origin, &stiff).map_err(err)?;
            part.unit_prestress().clone()
        };
        let about = About::Spin {
            part: &part,
            speed,
            unit: &unit,
        };
        mode_stress(model, &mode, &asked.amplitude, &about)
    } else if let Some(IntermediateAnalysis::PrestressedModal { static_options, .. }) = &setup.intermediate {
        let state = solve_static(model, static_options).map_err(err)?;
        let p = Prestress::from_static(model, &state).map_err(err)?;
        mode_stress(model, &mode, &asked.amplitude, &About::Load(&p))
    } else {
        mode_stress(model, &mode, &asked.amplitude, &About::Rest)
    }
    .map_err(err)?;

    let nodal = result.nodal(model).map_err(err)?;
    let vtu = vtu_string(model, &result, &nodal)
        .and_then(|text| with_labels(setup, text))
        .map_err(|e| at("mode_stress.vtu", e.to_string()))?;
    let mut report = report(model, asked, &mode, whirl, &result, &nodal);
    by_material::mode_stress(&mut report, setup, &result).map_err(err)?;
    Ok(Some(ModeStressOutput { result, report, vtu }))
}

/// Writes the `.vtu` of the mode and enters `mode_stress` and the path into the report of the run.
pub(super) fn write(
    setup: &SolidSetup,
    modes: &Modes,
    report: &mut Value,
    outputs: &mut Map<String, Value>,
    written: &mut Vec<PathBuf>,
    out: &mut Output,
) -> Result<(), Vec<Diagnostic>> {
    let (Some(asked), Some(found)) = (&setup.mode_stress, of_run(setup, modes)?) else {
        return Ok(());
    };
    if let Value::Object(r) = report {
        r.insert("mode_stress".into(), found.report);
    }
    if !asked.vtu.is_empty() {
        let p = out.path(&asked.vtu);
        out.write(&p, &found.vtu, &setup.text, "mode_stress.vtu")?;
        outputs.insert("mode_stress_vtu".into(), json!(p.to_string_lossy()));
        written.push(p);
    }
    Ok(())
}

/// The strain with tensor shear.
fn tensor_strain(e: &[f64; 6]) -> [f64; 6] {
    [e[0], e[1], e[2], 0.5 * e[3], 0.5 * e[4], 0.5 * e[5]]
}

/// The point arrays: a name, the number of components and the value at each node, NaN at a node of no element.
struct Arrays<'a> {
    nodal: &'a [Option<NodalModeStress>],
    list: Vec<(&'static str, usize, Vec<f64>)>,
}

impl Arrays<'_> {
    fn add<const N: usize>(&mut self, name: &'static str, f: impl Fn(&NodalModeStress) -> [f64; N]) {
        let values = self
            .nodal
            .iter()
            .flat_map(|n| n.as_ref().map_or([f64::NAN; N], &f))
            .collect();
        self.list.push((name, N, values));
    }
}

fn vtu_string(model: &SolidModel, result: &ModeStress, nodal: &[Option<NodalModeStress>]) -> rcfd_core::Result<String> {
    let amplitude = |re: &[f64; 6], im: &[f64; 6]| -> [f64; 6] { std::array::from_fn(|c| re[c].hypot(im[c])) };
    let phase = |re: &[f64; 6], im: &[f64; 6]| -> [f64; 6] { std::array::from_fn(|c| im[c].atan2(re[c]).to_degrees()) };
    let mut a = Arrays {
        nodal,
        list: Vec::new(),
    };
    match &result.im {
        None => {
            a.list.push(("displacement", 3, node_array(model, &result.re)));
            a.add("strain", |n| n.strain_re);
            a.add("stress", |n| n.stress_re);
            a.add("principal_strain", |n| principal(&tensor_strain(&n.strain_re)).values);
            a.add("principal_strain_direction_1", |n| {
                principal(&tensor_strain(&n.strain_re)).directions[0]
            });
            a.add("principal_strain_direction_2", |n| {
                principal(&tensor_strain(&n.strain_re)).directions[1]
            });
            a.add("principal_strain_direction_3", |n| {
                principal(&tensor_strain(&n.strain_re)).directions[2]
            });
            a.add("equivalent_strain", |n| [equivalent_strain(&n.strain_re)]);
            a.add("principal_stress", |n| principal(&n.stress_re).values);
            a.add("principal_direction_1", |n| principal(&n.stress_re).directions[0]);
            a.add("principal_direction_2", |n| principal(&n.stress_re).directions[1]);
            a.add("principal_direction_3", |n| principal(&n.stress_re).directions[2]);
        }
        Some(im) => {
            a.list.push(("displacement_re", 3, node_array(model, &result.re)));
            a.list.push(("displacement_im", 3, node_array(model, im)));
            a.add("strain_amplitude", |n| amplitude(&n.strain_re, &n.strain_im));
            a.add("strain_phase", |n| phase(&n.strain_re, &n.strain_im));
            a.add("stress_amplitude", |n| amplitude(&n.stress_re, &n.stress_im));
            a.add("stress_phase", |n| phase(&n.stress_re, &n.stress_im));
            a.add("principal_stress_amplitude", |n| {
                [harmonic_max_principal(&n.stress_re, &n.stress_im).0]
            });
            a.add("principal_direction", |n| {
                harmonic_max_principal(&n.stress_re, &n.stress_im).1
            });
        }
    }
    a.add("alternating_von_mises", |n| [n.alternating_von_mises]);
    if result.mean.is_some() {
        a.add("mean_stress", |n| n.mean.unwrap_or([f64::NAN; 6]));
        a.add("mean_von_mises", |n| [n.mean_von_mises.unwrap_or(f64::NAN)]);
    }
    let point: Vec<FeArray> = a
        .list
        .iter()
        .map(|(name, components, values)| FeArray {
            name,
            components: *components,
            values,
        })
        .collect();
    fe_arrays_vtu(model, &point, &[])
}

/// The largest of `f` over the nodes: its value, node and position.
fn largest(model: &SolidModel, nodal: &[Option<NodalModeStress>], f: impl Fn(&NodalModeStress) -> f64) -> Value {
    let (value, node) = max_by_index(nodal.iter().map(|n| n.as_ref().map_or(f64::NAN, &f)));
    json!({"value": value, "node": node, "position": node.map(|n| model.mesh().nodes()[n])})
}

fn report(
    model: &SolidModel,
    asked: &ModeStressSetup,
    mode: &Mode,
    whirl: Option<&SplitMode>,
    r: &ModeStress,
    nodal: &[Option<NodalModeStress>],
) -> Value {
    let top = |f: &dyn Fn(&NodalModeStress) -> f64| largest(model, nodal, f);
    let each = |f: &dyn Fn(&NodalModeStress, usize) -> f64| -> Vec<f64> {
        (0..6)
            .map(|c| max_by_index(nodal.iter().map(|n| n.as_ref().map_or(f64::NAN, |n| f(n, c)))).0)
            .collect()
    };
    let (node, component) = r.reference;
    let (moved, moved_node) = max_by_index(r.displacement_amplitudes(model).into_iter());
    let (given, value, set) = match &asked.amplitude {
        Amplitude::ModalCoordinate(a) => ("modal_coordinate", a, None),
        Amplitude::LargestDisplacement { set, value } => ("displacement", value, Some(set)),
    };
    let reference =
        json!({"node": node, "component": (["x", "y", "z"][component]), "position": model.mesh().nodes()[node]});
    let mut alternating = top(&|n| n.alternating_von_mises);
    let mean = r.mean.is_some().then(|| {
        let m = top(&|n| n.mean_von_mises.unwrap_or(f64::NAN));
        // each beside the other at the same node: two numbers, never their sum
        let at = |v: &Value| v["node"].as_u64().and_then(|k| nodal[k as usize]);
        alternating["mean_von_mises_there"] = json!(at(&alternating).and_then(|n| n.mean_von_mises));
        let there = at(&m).map(|n| n.alternating_von_mises);
        json!({"von_mises_max": m, "alternating_von_mises_there": there})
    });
    let principal_max = top(&|n| match r.im {
        None => {
            let p = principal(&n.stress_re).values;
            p[0].max(-p[2])
        }
        Some(_) => harmonic_max_principal(&n.stress_re, &n.stress_im).0,
    });
    let e = &r.energy;
    let mut out = json!({
        "meaning": MEANING,
        "mode": asked.mode,
        "speed": asked.speed,
        "frequency": rcfd_fem::modal::frequency(mode.eigenvalue),
        "kind": if r.im.is_some() { "complex" } else { "real" },
        "amplitude": {
            "given_as": given, "value": value, "set": set,
            "modal_coordinate": r.modal_coordinate, "modal_mass_of_the_shape": r.modal_mass,
            "largest_displacement": moved, "largest_displacement_node": moved_node,
            "positive_at": reference,
        },
        "alternating": {
            "von_mises_max": alternating,
            "principal_max": principal_max,
            "component_max": each(&|n, c| n.stress_re[c].hypot(n.stress_im[c])),
        },
        "strain": {
            "component_max": each(&|n, c| n.strain_re[c].hypot(n.strain_im[c])),
        },
        "mean": mean,
        "energy": {
            "strain": e.strain, "supports": e.supports, "prestress": e.prestress, "spin": e.spin,
            "coriolis": e.coriolis, "modal": e.modal, "relative_difference": e.relative_difference(),
        },
    });
    if r.im.is_none() {
        out["strain"]["equivalent_max"] = top(&|n| equivalent_strain(&n.strain_re));
    }
    if let Some(w) = whirl {
        out["whirl"] = json!({"number": w.whirl, "direction": w.direction.name()});
    }
    out
}

/// The stress of the mode of a finished run, computed again from its modes; `None` without `[mode_stress]` or for a run
/// without modes.
pub fn mode_stress_of(run: &CaseRun) -> Result<Option<ModeStressOutput>, Vec<Diagnostic>> {
    match run {
        CaseRun::Solid(r) => match &r.outcome {
            SolidOutcome::Modal(m) => of_run(&r.setup, &Modes::Modal(m)),
            SolidOutcome::Static { .. } => Ok(None),
        },
        CaseRun::Intermediate(r) => match &r.outcome {
            IntermediateOutcome::PrestressedModal(m) => of_run(&r.setup, &Modes::Modal(m)),
            IntermediateOutcome::Rotating(c) => of_run(&r.setup, &Modes::Tracks(c)),
            IntermediateOutcome::Buckling(_) => Ok(None),
        },
        CaseRun::Part2(r) => match &r.outcome {
            Part2Outcome::Coriolis { speeds, .. } => of_run(&r.setup, &Modes::Split(speeds)),
            _ => Ok(None),
        },
        _ => Ok(None),
    }
}

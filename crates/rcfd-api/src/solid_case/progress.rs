//! What a solid case says while it is solved (its contacts by F-1639, its conduction and `cg` by F-1632), and the last state of a contact solve that ended without a
//! solution (F-1639, ADR 1720 D4).

use super::*;
use rcfd_fem::contact::watch::{self, Change, Changed};
use rcfd_fem::progress::{watching as watching_solves, Said};
use rcfd_fem::FemError;
use std::cell::RefCell;
use std::rc::Rc;

/// One line of a solve, or one round of a layout.
#[derive(Debug, Clone, PartialEq)]
pub struct SolveLine {
    /// The line for a log.
    pub text: String,
    /// The same for a program: `note` for a line that is no iteration, else `stage` (with preloads or the states of a fatigue
    /// check), `load_step`, `load_steps`, `augmentation`, `iteration`, `residual` and `changed`, the number of points per
    /// contact. For a conduction and for `cg` see [`solves`].
    pub value: Value,
}

type Sink = Rc<RefCell<dyn FnMut(&SolveLine)>>;

thread_local! {
    static SINK: RefCell<Option<Sink>> = const { RefCell::new(None) };
    static LAST: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// Puts the sink before back, also when the work unwinds.
struct Before(Option<Sink>);

impl Drop for Before {
    fn drop(&mut self) {
        SINK.with(|s| *s.borrow_mut() = self.0.take());
    }
}

/// Does `work` and gives `sink` a line for each iteration of the contact solves in it on this thread, for each step of a
/// conduction and for what a solve by `cg` says (ADR 1713 D10).
pub fn watching<T>(sink: impl FnMut(&SolveLine) + 'static, work: impl FnOnce() -> T) -> T {
    let sink: Sink = Rc::new(RefCell::new(sink));
    let told = sink.clone();
    let _before = Before(SINK.with(|s| s.replace(Some(sink))));
    watching_solves(move |s| (told.borrow_mut())(&solves(s)), work)
}

/// The line of a conduction (`stage` = `conduction`: `step`, `change` in K, `unknowns`, `entries`, `bytes` of its factor)
/// or of `cg` (`stage` = `cg`: `unknowns` at the start; then `solver`, `entries` and `shift` of the preconditioner; then
/// `iteration`, `residual` and `converged`).
fn solves(said: &Said) -> SolveLine {
    let (text, value) = match said {
        Said::Conduction {
            step,
            change,
            unknowns,
            entries,
            bytes,
        } => (
            format!("conduction: step {step}, {unknowns} unknowns: largest change {change:.3e} K"),
            json!({"stage": "conduction", "step": step, "change": change, "unknowns": unknowns, "entries": entries,
                "bytes": bytes}),
        ),
        Said::Start { unknowns } => (
            format!("cg: {unknowns} unknowns, making the preconditioner"),
            json!({"stage": "cg", "unknowns": unknowns}),
        ),
        Said::Preconditioner { solver, entries, shift } => {
            let made = entries.map_or(String::new(), |n| format!(" with {n} entries"));
            (
                format!("cg: preconditioner made ({solver}){made}"),
                json!({"stage": "cg", "solver": solver, "entries": entries, "shift": shift}),
            )
        }
        Said::Iteration {
            iteration,
            residual,
            last,
        } => {
            let end = if *last { ", converged" } else { "" };
            (
                format!("cg: iteration {iteration}: relative residual {residual:.3e}{end}"),
                json!({"stage": "cg", "iteration": iteration, "residual": residual, "converged": last}),
            )
        }
    };
    SolveLine { text, value }
}

/// Gives a line to the sink of this thread, if there is one.
pub(super) fn say(text: String, value: Value) {
    if let Some(sink) = SINK.with(|s| s.borrow().clone()) {
        (sink.borrow_mut())(&SolveLine { text, value });
    }
}

/// A line of the run that belongs to no solve; nothing without a sink, or while the sink itself speaks.
pub(super) fn note(text: &str) {
    let sink = SINK.with(|s| s.borrow().clone());
    let Some(sink) = sink else { return };
    if let Ok(mut say) = sink.try_borrow_mut() {
        say(&SolveLine {
            text: text.to_string(),
            value: json!({ "note": text }),
        });
    };
}

/// `text` of the library with the `names` of the contacts in the place of their numbers.
pub(super) fn named(mut text: String, names: &[String]) -> String {
    for (k, name) in names.iter().enumerate() {
        for end in [":", ","] {
            text = text.replace(&format!("pair {k}{end}"), &format!("contact '{name}'{end}"));
        }
    }
    text
}

/// The last iteration of a solve: the displacement and what changed.
type State = (Vec<f64>, Vec<Change>);

/// A contact solve of `model` by `solve`: its iterations are told with the names of the contacts, and when it fails its last
/// state is kept for [`write_last_state`].
pub(super) fn told<T>(
    names: &[String],
    stage: Option<&str>,
    model: &SolidModel,
    solve: impl FnOnce() -> rcfd_fem::Result<T>,
) -> rcfd_fem::Result<T> {
    LAST.with(|l| *l.borrow_mut() = None);
    let last: Rc<RefCell<Option<State>>> = Rc::default();
    let kept = last.clone();
    let names = names.to_vec();
    let stage = stage.map(str::to_string);
    let (of_note, names_of_note) = (stage.clone(), names.clone());
    let sink = SINK.with(|s| s.borrow().clone());
    let watch = move |i: &watch::Iteration| {
        *kept.borrow_mut() = Some((i.displacement.to_vec(), i.changes.to_vec()));
        if let Some(sink) = &sink {
            (sink.borrow_mut())(&line(&names, stage.as_deref(), i));
        }
    };
    let sink = SINK.with(|s| s.borrow().clone());
    let note = move |text: &str| {
        if let Some(sink) = &sink {
            let of = of_note.as_ref().map_or(String::new(), |s| format!(", {s}"));
            let text = named(text.to_string(), &names_of_note);
            let mut value = json!({ "note": text });
            if let Some(s) = &of_note {
                value["stage"] = json!(s);
            }
            (sink.borrow_mut())(&SolveLine {
                text: format!("contact{of}: {text}"),
                value,
            });
        }
    };
    let solved = watch::watching(watch, || watch::noting(note, solve));
    if matches!(solved, Err(FemError::Solver { .. })) {
        if let Some(state) = last.take() {
            let text = vtu(model, &state).ok();
            LAST.with(|l| *l.borrow_mut() = text);
        }
    }
    solved
}

fn line(names: &[String], stage: Option<&str>, i: &watch::Iteration) -> SolveLine {
    let mut changed = Map::new();
    let mut said = Vec::new();
    for (k, name) in names.iter().enumerate() {
        let of = |w: Changed| i.changes.iter().filter(|c| c.pair == k && c.what == w).count();
        let (faces, closed, opened) = (of(Changed::Face), of(Changed::Closed), of(Changed::Opened));
        changed.insert(
            name.clone(),
            json!({"other_face": faces, "closed": closed, "opened": opened}),
        );
        said.push(format!("{name} {faces} other face, {closed} closed, {opened} opened"));
    }
    let (step, steps) = i.step;
    let text = format!(
        "contact{}: load step {step} of {steps}, augmentation {}, iteration {}: relative residual {:.3e}; points changed: {}",
        stage.map_or(String::new(), |s| format!(", {s}")),
        i.augmentation,
        i.iteration,
        i.residual,
        said.join("; ")
    );
    let mut value = json!({"load_step": step, "load_steps": steps, "augmentation": i.augmentation,
        "iteration": i.iteration, "residual": i.residual, "changed": changed});
    if let Some(s) = stage {
        value["stage"] = json!(s);
    }
    SolveLine { text, value }
}

/// The `.vtu` text of a state that is no solution: its arrays say so by their names.
fn vtu(model: &SolidModel, (u, changes): &State) -> rcfd_core::Result<String> {
    let dofs = model.dof_map();
    let n = model.mesh().nodes().len();
    let displacement = (0..n)
        .flat_map(|node| (0..3).map(move |c| (node, c)))
        .map(|(node, c)| dofs.equation(node, c).map_or(0.0, |e| u[e]))
        .collect();
    let mut changing = vec![0.0; n];
    for &node in changes.iter().flat_map(|c| &c.nodes) {
        changing[node] = 1.0;
    }
    point_arrays_scalars_vtu(
        model,
        &["not_a_solution_displacement".to_string()],
        &[displacement],
        &[("not_a_solution_changing", changing)],
    )
}

/// The name of the file of a state that is no solution, from the case's `output.vtu`.
fn file_name(vtu: &str) -> String {
    match vtu.strip_suffix(".vtu").unwrap_or(vtu) {
        "" => "not-a-solution.vtu".to_string(),
        stem => format!("{stem}.not-a-solution.vtu"),
    }
}

/// Gives the last state of the contact solve that failed last on this thread to `write`, with its file name made from the
/// case's `output.vtu`, and says in `failed` where it is. Nothing without such a state.
pub(super) fn keep_last_state(
    failed: &mut [Diagnostic],
    vtu: &str,
    write: impl FnOnce(&str, &str) -> Result<String, Vec<Diagnostic>>,
) {
    let Some(text) = LAST.with(|l| l.borrow_mut().take()) else {
        return;
    };
    let said = match write(&file_name(vtu), &text) {
        Ok(path) => format!("; the last state, which is NOT a solution, is in {path}"),
        Err(d) => format!(
            "; its last state could not be written: {}",
            d.first().map_or("", |d| d.message.as_str())
        ),
    };
    if let Some(d) = failed.first_mut() {
        d.message += &said;
    }
}

/// Writes the last state of a contact solve that failed in [`run`] on this thread into `dir` and names the file in `failed`;
/// `vtu` is the case's `output.vtu`. Nothing for another failure.
pub fn write_last_state(failed: &mut [Diagnostic], dir: &Path, vtu: &str) {
    keep_last_state(failed, vtu, |name, text| {
        let path = dir.join(name);
        write_whole(&path, text).map_err(|e| {
            vec![Diagnostic {
                path: String::new(),
                line: None,
                message: format!("{}: {e}", path.display()),
            }]
        })?;
        Ok(path.display().to_string())
    });
}

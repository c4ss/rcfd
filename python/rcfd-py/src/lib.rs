//! In-process Python bindings of `rcfd-api` (F-083, ADR 1171): load a case, set dotted settings, run, read fields as
//! numpy arrays; check a case, read the reports and monitors of a run and the settings by attribute (F-1216, ADR 1378). A
//! thin layer: every value comes from `rcfd_api` unchanged, and no setting is named here.

use numpy::{PyArray1, PyArrayMethods};
use pyo3::exceptions::{PyAttributeError, PyKeyError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyIterator, PyList};
use rcfd_api::case::Diagnostic;
use rcfd_api::runctl;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

fn diag_err(d: Vec<Diagnostic>) -> PyErr {
    PyValueError::new_err(d.iter().map(ToString::to_string).collect::<Vec<_>>().join("\n"))
}

fn err(e: impl ToString) -> PyErr {
    PyValueError::new_err(e.to_string())
}

/// A JSON value as a Python object; floats round-trip exactly.
fn to_py<'py>(py: Python<'py>, v: &Value) -> PyResult<Bound<'py, PyAny>> {
    py.import("json")?.call_method1("loads", (v.to_string(),))
}

/// Cell vectors as a float64 array of shape (n, 3).
fn vectors<'py>(py: Python<'py>, v: &[[f64; 3]]) -> PyResult<Bound<'py, PyAny>> {
    let flat: Vec<f64> = v.iter().flatten().copied().collect();
    Ok(PyArray1::from_vec(py, flat).reshape([v.len(), 3])?.into_any())
}

/// A case: settings validated against the schema of rcfd.
#[pyclass(unsendable)]
struct Case(rcfd_api::case::Case);

#[pymethods]
impl Case {
    /// Load a `.toml` or `.json` case file.
    #[staticmethod]
    fn load(path: &str) -> PyResult<Self> {
        rcfd_api::case::Case::load(path).map(Case).map_err(diag_err)
    }

    /// A case from its text; `format` is "toml" or "json", data files are found from `base_dir`.
    #[staticmethod]
    #[pyo3(signature = (text, format = "toml", base_dir = "."))]
    fn from_text(text: &str, format: &str, base_dir: &str) -> PyResult<Self> {
        let base = Path::new(base_dir);
        match format {
            "toml" => rcfd_api::case::Case::parse_toml_in(text, base),
            "json" => rcfd_api::case::Case::parse_json_in(text, base),
            _ => return Err(PyValueError::new_err("format is \"toml\" or \"json\"")),
        }
        .map(Case)
        .map_err(diag_err)
    }

    /// Set a setting by dotted path; the value is any JSON value (Python floats round-trip exactly).
    fn set(&mut self, py: Python<'_>, path: &str, value: Bound<'_, PyAny>) -> PyResult<()> {
        let kw = PyDict::new(py);
        kw.set_item("allow_nan", false)?;
        let text: String = py
            .import("json")?
            .call_method("dumps", (value,), Some(&kw))?
            .extract()?;
        let v: Value = serde_json::from_str(&text).map_err(err)?;
        self.0.set(path, v).map_err(err)
    }

    /// The value at a dotted path; a section as a dict.
    fn get<'py>(&self, py: Python<'py>, path: &str) -> PyResult<Bound<'py, PyAny>> {
        to_py(py, &self.0.get(path).map_err(err)?)
    }

    /// The settings by attribute: `case.settings.physics.nu`.
    #[getter]
    fn settings(slf: Py<Self>) -> Settings {
        Settings {
            case: slf,
            path: String::new(),
        }
    }
}

/// A section of a case's settings, or a collection of named objects, as attributes. The names are the schema's own, looked up
/// when they are read (ADR 1378 D1). It has no public method, so it hides no key; a name that is no Python name is an item:
/// `settings.restart["from"]`.
#[pyclass]
struct Settings {
    case: Py<Case>,
    path: String,
}

impl Settings {
    fn at(&self, name: &str) -> String {
        if self.path.is_empty() {
            name.to_string()
        } else {
            format!("{}.{name}", self.path)
        }
    }

    /// The section or the value `name`; the error is the message of `Case::get`.
    fn child<'py>(&self, py: Python<'py>, name: &str) -> PyResult<Result<Bound<'py, PyAny>, String>> {
        let path = self.at(name);
        let v = match self.case.borrow(py).0.get(&path) {
            Ok(v) => v,
            Err(e) => return Ok(Err(e.to_string())),
        };
        // no key of the schema holds an object as its value: an object is a section or a collection
        if v.is_object() {
            let case = self.case.clone_ref(py);
            return Ok(Ok(Bound::new(py, Settings { case, path })?.into_any()));
        }
        to_py(py, &v).map(Ok)
    }
}

#[pymethods]
impl Settings {
    fn __getattr__<'py>(&self, py: Python<'py>, name: &str) -> PyResult<Bound<'py, PyAny>> {
        self.child(py, name)?.map_err(PyAttributeError::new_err)
    }

    fn __getitem__<'py>(&self, py: Python<'py>, name: &str) -> PyResult<Bound<'py, PyAny>> {
        self.child(py, name)?.map_err(PyKeyError::new_err)
    }

    fn __setattr__(&self, py: Python<'_>, name: &str, value: Bound<'_, PyAny>) -> PyResult<()> {
        self.case.borrow_mut(py).set(py, &self.at(name), value)
    }

    fn __setitem__(&self, py: Python<'_>, name: &str, value: Bound<'_, PyAny>) -> PyResult<()> {
        self.__setattr__(py, name, value)
    }

    /// The names: the schema's fields of a section, the entries of a collection.
    fn __dir__(&self, py: Python<'_>) -> PyResult<Vec<String>> {
        self.case.borrow(py).0.tree.children(&self.path).map_err(err)
    }

    fn __iter__<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyIterator>> {
        PyList::new(py, self.__dir__(py)?)?.try_iter()
    }
}

/// What `rcfd check --json` prints, as a dict: `ok`, `exit_code`, `diagnostics`, `rules`, `mesh`, and after refusals
/// `more_may_follow`. `case` is a `Case` or the path
/// of a case file; a file that does not load gives its diagnostics here and raises nothing.
#[pyfunction]
fn check<'py>(case: &Bound<'py, PyAny>) -> PyResult<Bound<'py, PyAny>> {
    let loaded = match case.cast::<Case>() {
        Ok(c) => Ok(c.borrow().0.clone()),
        Err(_) => rcfd_api::case::Case::load(case.extract::<PathBuf>()?),
    };
    let ev = match loaded {
        Ok(c) => runctl::check_only(&c).1,
        Err(d) => {
            json!({"ok": false, "exit_code": runctl::exit::INVALID, "diagnostics": d, "rules": [], "mesh": null, "more_may_follow": true})
        }
    };
    let mut printed = json!({
        "ok": ev["ok"], "exit_code": ev["exit_code"], "diagnostics": ev["diagnostics"], "rules": ev["rules"], "mesh": ev["mesh"],
    });
    if ev["more_may_follow"] == true {
        printed["more_may_follow"] = json!(true);
    }
    to_py(case.py(), &printed)
}

/// A configured, runnable simulation of a case.
#[pyclass(unsendable)]
struct Simulation(rcfd_api::sim::Simulation);

#[pymethods]
impl Simulation {
    #[new]
    fn new(case: PyRef<'_, Case>) -> PyResult<Self> {
        rcfd_api::sim::Simulation::new(&case.0)
            .map(Simulation)
            .map_err(diag_err)
    }

    /// Step to the end (`steps=None`) or for at most `steps` steps; returns the steps taken.
    #[pyo3(signature = (steps = None))]
    fn run(&mut self, steps: Option<usize>) -> usize {
        self.0.run(steps.unwrap_or(usize::MAX))
    }

    /// "U" and the names of `rcfd_api::schema::FIELD_NAMES` this simulation can give.
    // shortcut: passive scalar and species fields are not listed (field(name) reads them); list them when asked.
    fn field_names(&self) -> Vec<String> {
        let n = self.0.geom.mesh.cell_centres().len();
        let given = |f: &&str| self.0.field(f).is_ok_and(|v| v.len() == n);
        std::iter::once("U")
            .chain(rcfd_api::schema::FIELD_NAMES.iter().copied().filter(given))
            .map(String::from)
            .collect()
    }

    /// Cell values of a field: "U" as an (n, 3) array, any other name as an (n,) array, float64.
    fn field<'py>(&self, py: Python<'py>, name: &str) -> PyResult<Bound<'py, PyAny>> {
        if name == "U" {
            return vectors(py, &self.0.velocity().values);
        }
        Ok(PyArray1::from_vec(py, self.0.field(name).map_err(err)?).into_any())
    }

    /// Cell centres as an (n, 3) float64 array.
    fn cell_centres<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        vectors(py, self.0.geom.mesh.cell_centres())
    }

    /// The document of the CLI's `monitors.json` as a dict: `["series"][name]` holds `unit`, `x` and `y`.
    fn monitors<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        to_py(py, &self.0.monitors.to_json())
    }

    /// The case's reports at the last step, `{name: value}`: the last samples of their monitors. A report that could not be
    /// evaluated at that step is left out.
    fn reports<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        let out = PyDict::new(py);
        for (name, value) in self.0.step_report_values() {
            out.set_item(name, value)?;
        }
        Ok(out)
    }
}

#[pymodule]
fn rcfd_py(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Case>()?;
    m.add_class::<Settings>()?;
    m.add_class::<Simulation>()?;
    m.add_function(wrap_pyfunction!(check, m)?)?;
    Ok(())
}

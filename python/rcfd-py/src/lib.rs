//! In-process Python bindings of `rcfd-api` (F-083, ADR 1171): load a case, set dotted settings, run, read fields as
//! numpy arrays. A thin layer: every value comes from `rcfd_api` unchanged.

use numpy::{PyArray1, PyArrayMethods};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyDict;
use rcfd_api::case::Diagnostic;
use std::path::Path;

fn diag_err(d: Vec<Diagnostic>) -> PyErr {
    PyValueError::new_err(d.iter().map(ToString::to_string).collect::<Vec<_>>().join("\n"))
}

fn err(e: impl ToString) -> PyErr {
    PyValueError::new_err(e.to_string())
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
        let v: serde_json::Value = serde_json::from_str(&text).map_err(err)?;
        self.0.set(path, v).map_err(err)
    }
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
}

#[pymodule]
fn rcfd_py(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Case>()?;
    m.add_class::<Simulation>()?;
    Ok(())
}

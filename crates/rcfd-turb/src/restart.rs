//! The state a two-equation model needs to continue a run with the same bits (F-1314, ADR 1383 D1): named arrays, written by
//! [`crate::TurbulenceModel::restart_state`] and checked in full before [`crate::TurbulenceModel::restore_state`] changes anything.

use rcfd_fv::ddt::{History, TimeScheme};

/// Named arrays of a model's state; flags are 0 and 1.
pub type RestartState = Vec<(String, Vec<f64>)>;

/// The old levels of a transient run: the step size, and the histories of the two transported fields.
pub(crate) struct Levels {
    pub dt: f64,
    pub fields: [History; 2],
}

impl Levels {
    /// The scheme of a restored step: every step sets its own before the first sweep reads it.
    pub const SCHEME: TimeScheme = TimeScheme::ImplicitEuler;
}

pub(crate) fn put(out: &mut RestartState, name: &str, v: Vec<f64>) {
    out.push((name.to_string(), v));
}

pub(crate) fn put_levels(out: &mut RestartState, dt: f64, names: [&str; 2], fields: [&History; 2]) {
    put(out, "dt", vec![dt]);
    for (name, h) in names.iter().zip(fields) {
        put(out, &format!("{name}.old"), h.old.clone());
        for (level, v) in [("older", &h.older), ("oldest", &h.oldest)] {
            if let Some(v) = v {
                put(out, &format!("{name}.{level}"), v.clone());
            }
        }
        let steps = [h.dt_old, h.dt_older].map(|d| d.unwrap_or(f64::NAN));
        put(out, &format!("{name}.steps"), steps.to_vec());
    }
}

/// Reads a [`RestartState`] by name with the lengths the model has.
pub(crate) struct Reader<'a>(pub &'a [(String, Vec<f64>)]);

impl Reader<'_> {
    fn find(&self, name: &str) -> Option<&Vec<f64>> {
        self.0.iter().find(|(n, _)| n == name).map(|(_, v)| v)
    }

    pub fn array(&self, name: &str, len: usize) -> Result<Vec<f64>, String> {
        let v = self
            .find(name)
            .ok_or_else(|| format!("the turbulence state has no '{name}'"))?;
        if v.len() != len {
            return Err(format!(
                "the turbulence state's '{name}' has {} values, not {len}",
                v.len()
            ));
        }
        Ok(v.clone())
    }

    pub fn flag(&self, name: &str) -> Result<bool, String> {
        Ok(self.array(name, 1)?[0] != 0.0)
    }

    /// The wall values of the faces `faces`; a model that has made no sweep yet has none.
    pub fn wall(&self, name: &str, faces: &[usize]) -> Result<Vec<(usize, f64)>, String> {
        if self.find(name).is_some_and(Vec::is_empty) {
            return Ok(Vec::new());
        }
        Ok(faces.iter().copied().zip(self.array(name, faces.len())?).collect())
    }

    /// The old levels, `None` for the state of a steady run.
    pub fn levels(&self, names: [&str; 2], n: usize) -> Result<Option<Levels>, String> {
        // each array of a transient state names the others that have to be there
        let parts = ["old", "older", "oldest", "steps"];
        let any = |f: &str| parts.iter().any(|p| self.find(&format!("{f}.{p}")).is_some());
        if self.find("dt").is_none() && !names.iter().any(|f| any(f)) {
            return Ok(None);
        }
        let history = |name: &str| -> Result<History, String> {
            let steps = self.array(&format!("{name}.steps"), 2)?;
            let step = |x: f64| (!x.is_nan()).then_some(x);
            // a level is there exactly when its step size is
            let level = |l: &str, dt: f64| -> Result<Option<Vec<f64>>, String> {
                let key = format!("{name}.{l}");
                match (step(dt), self.find(&key)) {
                    (None, None) => Ok(None),
                    (None, Some(_)) => Err(format!("the turbulence state has '{key}' without its step size")),
                    (Some(_), _) => self.array(&key, n).map(Some),
                }
            };
            Ok(History {
                old: self.array(&format!("{name}.old"), n)?,
                older: level("older", steps[0])?,
                dt_old: step(steps[0]),
                oldest: level("oldest", steps[1])?,
                dt_older: step(steps[1]),
            })
        };
        Ok(Some(Levels {
            dt: self.array("dt", 1)?[0],
            fields: [history(names[0])?, history(names[1])?],
        }))
    }
}

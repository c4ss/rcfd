//! F-1817 (ADR 1873): a cycle of load states between two passes, in the bytes of a file of its own form.

use super::super::condense::FactorOf;
use super::*;

/// The first bytes of such a file, with the number of its form.
pub(super) const FIRST: &[u8] = b"rcfd solid cycle checkpoint 2\n";
/// The same of any form.
pub(super) const ANY: &[u8] = b"rcfd solid cycle checkpoint ";

/// The name of a set, the number of the list of its nodes, and its change of each pass, as a share of the largest swing of the
/// whole model and of its own (ADR 1872 D12); `None` for a pass that did not look at it.
pub type WatchedSet = (String, u64, Vec<Option<[f64; 2]>>);

/// What the next pass reads of those before it (B3).
#[derive(Debug, Clone, PartialEq)]
pub struct Cycle {
    /// What the states depend on: a name for a refusal and a number for each part.
    pub about: Vec<(String, u64)>,
    /// The number of the last pass.
    pub pass: usize,
    /// The change of each pass from the second on.
    pub changes: Vec<f64>,
    /// Those of each named node set.
    pub sets: Vec<WatchedSet>,
    /// The end of the last state of the pass, from which the next one starts.
    pub end: ContactState,
    /// The stress of each state at each place.
    pub stress: Vec<Vec<[f64; 6]>>,
    /// What the last dense factor was made of, where the bodies are condensed (B5).
    pub factor: Option<FactorOf>,
}
stored!(ContactState {
    displacement,
    load,
    normal,
    tangential,
    faces
});
stored!(Cycle {
    about,
    pass,
    changes,
    sets,
    end,
    stress,
    factor
});

impl Cycle {
    /// The content of its file.
    pub fn bytes(&self) -> Vec<u8> {
        let mut body = Vec::new();
        self.put(&mut body);
        framed(FIRST, body)
    }

    /// The state in `bytes`, or why it can not be read.
    pub fn read(bytes: &[u8]) -> std::result::Result<Cycle, String> {
        let Some(rest) = bytes.strip_prefix(FIRST) else {
            return Err(if FIRST.starts_with(bytes) {
                "it is not whole".to_string()
            } else if bytes.starts_with(super::FIRST) || of_before(bytes) {
                "it is of a static case, and this case is a cycle of load states ([fatigue.states])".to_string()
            } else if bytes.starts_with(ANY) {
                "it is a checkpoint of a cycle of load states of an older or a newer program: go on with the program that wrote it, \
                 or start the case anew without it"
                    .to_string()
            } else {
                "it is no checkpoint of a cycle of load states that this version reads".to_string()
            });
        };
        let mut body = body_of(rest)?;
        Cycle::get(&mut body)
            .filter(|_| body.is_empty())
            .ok_or_else(|| "its content can not be read".to_string())
    }

    /// The first part of `about` that is another one here; `None` when the state fits.
    pub fn differs(&self, about: &[(String, u64)]) -> Option<String> {
        let other = |(k, a): (usize, &(String, u64))| (self.about.get(k) != Some(a)).then(|| a.0.clone());
        about.iter().enumerate().find_map(other)
    }
}

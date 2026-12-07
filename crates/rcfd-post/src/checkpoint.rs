//! Checkpoint / restart of steady SIMPLE runs (F-030).
//!
//! A checkpoint stores velocity, pressure and face flux bit-exactly in the
//! versioned, checksummed `rcfd-io` container together with the iteration
//! counter and a hash of the mesh. Because the solver is deterministic,
//! restarting from a checkpoint continues bit-identically.

#[cfg(test)]
mod tests {
    use super::*;
    use rcfd_fv::simple::{Coupling, SimpleSettings};
    use rcfd_fv::{FixedValue, FvGeometry, ScalarField, VectorField};
    use rcfd_mesh::gen::cavity_2d;
    use std::sync::Arc;

}

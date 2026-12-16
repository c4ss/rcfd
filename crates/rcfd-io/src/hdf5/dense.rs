//! Dense storage of a group's links and of an object's attributes in a fractal heap (HDF5 File Format Specification
//! 3.0, sections IV.A.2.c and IV.A.2.v): a stub of ADR 1211 that part C (ADR 1213) replaces.

use super::{err, Attribute, File, Link};
use rcfd_core::Result;

/// The links of a group whose link info message names a fractal heap; not supported yet.
pub(crate) fn links(_file: &File, _link_info: &[u8]) -> Result<Vec<Link>> {
    err("dense link storage is not supported yet (ADR 1213)", "IV.A.2.c")
}

/// The attributes of an object whose attribute info message names a fractal heap; not supported yet.
pub(crate) fn attributes(_file: &File, _attribute_info: &[u8]) -> Result<Vec<Attribute>> {
    err("dense attribute storage is not supported yet (ADR 1213)", "IV.A.2.v")
}

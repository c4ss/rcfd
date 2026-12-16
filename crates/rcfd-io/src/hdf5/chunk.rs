//! Chunked storage of a data set (HDF5 File Format Specification 3.0, section IV.A.2.i, layout class 2): a stub of
//! ADR 1211 that part B (ADR 1212) replaces.

use super::{err, ChunkedLayout, File};
use rcfd_core::Result;

/// The bytes of a chunked data set, in C order; not supported yet.
pub(crate) fn read(_file: &File, _layout: &ChunkedLayout) -> Result<Vec<u8>> {
    err("chunked storage is not supported yet (ADR 1212)", "IV.A.2.i")
}

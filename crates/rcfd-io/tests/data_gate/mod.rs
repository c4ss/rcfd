//! ADR 1162 (F-269): the switch that turns a data-gated test's skip into a failure. Shared by the tests that read
//! fetched data from `validation-data/data` (rcfd-io, and rcfd-reactor through `#[path]`).

/// True when the value of `RCFD_DATA_REQUIRE` is set, non-empty and not `0` (the rule of `RCFD_GPU_REQUIRE`).
pub fn required(v: Option<&str>) -> bool {
    v.is_some_and(|v| !v.is_empty() && v != "0")
}

/// Called where a fetched data set is missing: `None` (the test skips as before), or a panic with `RCFD_DATA_REQUIRE` on.
pub fn missing<T>(what: &str) -> Option<T> {
    if required(std::env::var("RCFD_DATA_REQUIRE").ok().as_deref()) {
        panic!("RCFD_DATA_REQUIRE is set but {what} is not fetched");
    }
    None
}

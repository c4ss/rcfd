//! The settings hash of a case that says nothing, against the recorded one (ADR 1704; found with F-1623 and F-1624). A key that is added to
//! the case schema moves the hash of every case there is, unless `Schema::hash_omit_default` keeps its default out of it. Two such
//! keys were caught only by the hash table of another key.
//!
//! When this test fails, do not record the new value: give the new key `.hash_omit_default()`, or `.hash_default_as(old)` where a
//! default has changed. A whole new table that is `.optional()` does not come here.

use rcfd_api::schema::case_schema;
use rcfd_core::settings::SettingsTree;
use serde_json::json;

#[test]
fn a_new_key_leaves_the_hash_of_every_case_alone() {
    let cases = [
        ("an empty case", json!({}), "d48b4f621e5c00e5"),
        (
            "one boundary, report and source",
            json!({"boundaries": {"a": {}}, "reports": {"a": {}}, "sources": {"a": {"type": "acceleration"}}}),
            "e59c4e50957c9917",
        ),
    ];
    let mut moved = Vec::new();
    for (what, data, want) in cases {
        let got = format!(
            "{:016x}",
            SettingsTree::from_json(case_schema(), &data).unwrap().content_hash()
        );
        println!("{what}: {got} (recorded {want})");
        if got != want {
            moved.push(what);
        }
    }
    assert!(
        moved.is_empty(),
        "the hash moved for {moved:?}: a new key of the case schema needs .hash_omit_default()"
    );
}

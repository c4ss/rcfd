//! The settings hash and the written text of a case that says nothing, against the recorded ones (ADR 1704; found with F-1623 and
//! F-1624). A key that is added to the case schema moves the hash and the text of every case there is, unless
//! `Schema::hash_omit_default` and `Schema::write_omit_default` keep its default out of them.
//!
//! When this test fails, do not record the new values: give the new key `.hash_omit_default().write_omit_default()`, or
//! `.hash_default_as(old)` where a default has changed. A whole new table that is `.optional()` does not come here.

use rcfd_api::schema::case_schema;
use rcfd_core::hash::fnv64;
use rcfd_core::settings::SettingsTree;
use serde_json::json;

#[test]
fn a_new_key_leaves_the_hash_of_every_case_alone() {
    let cases = [
        ("an empty case", json!({}), ["d48b4f621e5c00e5", "a530ce1de169f488"]),
        (
            "one boundary, report and source",
            json!({"boundaries": {"a": {}}, "reports": {"a": {}}, "sources": {"a": {"type": "acceleration"}}}),
            ["e59c4e50957c9917", "6823564adae01daa"],
        ),
    ];
    let mut moved = Vec::new();
    for (what, data, want) in cases {
        let tree = SettingsTree::from_json(case_schema(), &data).unwrap();
        let text = fnv64(tree.to_json().to_string().as_bytes());
        for ((part, got), want) in [("hash", tree.content_hash()), ("text", text)].into_iter().zip(want) {
            println!("{what}, {part}: {got:016x} (recorded {want})");
            if format!("{got:016x}") != want {
                moved.push(format!("{what}, {part}"));
            }
        }
    }
    assert!(
        moved.is_empty(),
        "moved: {moved:?}. A new key of the case schema needs .hash_omit_default().write_omit_default()"
    );
}

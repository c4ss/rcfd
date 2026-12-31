//! N6 of ADR 1791 (F-1735): a report without a value at the last step has none in `metrics.json`, whatever its last sample
//! in `monitors.json` is.

use rcfd_runner::runner::report_values;
use serde_json::json;

#[test]
fn n6_no_older_steps_value() {
    let dir = std::env::temp_dir().join(format!("rcfd-f1735-metrics-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("monitors.json");
    let one = |y: f64| json!({"unit": "", "x": [1.0], "y": [y]});
    let doc = json!({"format": "rcfd-monitors", "version": 1, "x_label": "time",
        "series": {"mixed": one(2.5), "plain": one(0.5)}});
    std::fs::write(&file, doc.to_string()).unwrap();
    let line = json!({"monitors": {"mixed": null, "plain": 0.25, "other": 3.0}});
    let got = report_values(&file, Some(&line));
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(got, json!({"mixed": null, "plain": 0.5, "other": 3.0}));
}

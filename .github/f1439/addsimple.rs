
/// Gate only (ADR 1579, amendment 3).
#[test]
#[ignore]
fn f1439_simple() {
    let env = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
    let dir = |k: &str| PathBuf::from(env(k).unwrap());
    let last = read(&dir("F1427_START").join("last.json"));
    let (r, p) = (list(&last["r"]), list(&last["held"]));
    let old = dir("F1427_START").join("exit-6.rcfd");
    let new = dir("F1427_OUT").join("key-again.rcfd");
    std::fs::create_dir_all(dir("F1427_OUT")).unwrap();
    into_room(&read(&dir("F1427_START").join("exit-6.json")));
    let key = json!({"simplec_boundary_compensation": true});
    let simple = |a: f64| json!({"algorithm": "simple", "alpha_u": 0.9, "alpha_p": a});
    for (tag, solver, again, from, most) in [
        ("key-again", key, None, &old, 7000),
        ("simple-old", simple(0.1), Some(simple(0.03)), &old, 10000),
        ("simple-key", simple(0.1), Some(simple(0.03)), &new, 6000),
        ("plain-key", json!({}), None, &new, 5000),
    ] {
        let s = Setup {
            start: dir("F1427_START"),
            out: dir("F1427_OUT"),
            end: Instant::now() + Duration::from_secs(5 * 3600),
            most: Some(most),
        };
        let run = |tag: &str, more: &Value| {
            let mut c = passage_case();
            for (k, v) in more.as_object().unwrap() {
                c["solver"][k] = v.clone();
            }
            s.steady(tag, c, Some(from), Some((&r, &p)))
        };
        let done = run(tag, &solver).or_else(|| again.and_then(|a| run(&format!("{tag}-slow"), &a)));
        if let Some(d) = done {
            into_room(&d);
        }
    }
}

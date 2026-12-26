
/// Gate only (ADR 1579, amendment 1): passages with the key, `F1439_KEY` = `name=run in F1427_START`, ...
#[test]
#[ignore]
fn f1439_key_long() {
    let env = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
    let s = Setup {
        start: PathBuf::from(env("F1427_START").unwrap()),
        out: PathBuf::from(env("F1427_OUT").unwrap()),
        end: Instant::now() + Duration::from_secs(5 * 3600),
        most: env("F1427_MOST").map(|v| v.parse().unwrap()),
    };
    std::fs::create_dir_all(&s.out).unwrap();
    for one in env("F1439_KEY").unwrap().split(',') {
        let (tag, old) = one.split_once('=').unwrap();
        let mut c = passage_case();
        c["solver"]["simplec_boundary_compensation"] = json!(true);
        let (name, held) = old.split_once('@').unwrap();
        let last = read(&s.start.join(format!("{held}.json")));
        let (r, p) = (list(&last["r"]), list(&last["held"]));
        let before = read(&s.start.join(format!("{name}.json")));
        if let Some(now) = s.steady(tag, c, Some(&s.start.join(format!("{name}.rcfd"))), Some((&r, &p))) {
            let (a, b) = (into_room(&before), into_room(&now));
            println!(
                "KEY {tag}: rise {:+.4} Pa, torque {:+.4} %, range of the rise {}",
                b[0] - a[0],
                100.0 * (b[1] / a[1] - 1.0),
                now["range"][1]
            );
        }
    }
}

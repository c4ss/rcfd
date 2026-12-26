
/// Gate only (ADR 1579): `plate/key`; `solver()` has the key here.
#[test]
#[ignore]
fn f1439_plate() {
    let env = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
    let start = PathBuf::from(env("F1356_START").unwrap());
    let s = Setup {
        out: PathBuf::from(env("F1356_OUT").unwrap()),
        end: Instant::now() + Duration::from_secs(4 * 3600),
        most: env("F1356_MOST").map(|v| v.parse().unwrap()),
    };
    std::fs::create_dir_all(&s.out).unwrap();
    let last = read(&start.join("last.json"));
    let old = jet_pressure(&from_json(&last["answer"]));
    let now = s.room("room-key", "room", &from_json(&last["profile"]), Some(&start.join("room-7.rcfd"))).unwrap();
    let new = jet_pressure(&from_json(&now["plane"]));
    println!("KEY plate: jet {:.4} -> {:.4} Pa, edge {:.4} -> {:.4} Pa, {}", old[0], new[0], old[1], new[1], now["verdict"]);
}

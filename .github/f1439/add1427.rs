
/// Gate only (ADR 1579): `steady/key` and `exit/key`.
#[test]
#[ignore]
fn f1439_key() {
    let env = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
    let s = Setup {
        start: PathBuf::from(env("F1427_START").unwrap()),
        out: PathBuf::from(env("F1427_OUT").unwrap()),
        end: Instant::now() + Duration::from_secs(4 * 3600),
        most: env("F1427_MOST").map(|v| v.parse().unwrap()),
    };
    std::fs::create_dir_all(&s.out).unwrap();
    let quiet = read(&s.start.join("exit-quiet-3.json"));
    let (mut c, factors) = room(&plane_of(&quiet), None, &s.out);
    println!("EXCHANGE steady-key: factors {factors:?} (E2)");
    c["solver"]["simplec_boundary_compensation"] = json!(true);
    if let Some(done) = s.steady("steady-key", c, Some(&s.start.join("body-s0.rcfd")), None) {
        println!("STEADY key {:.4} Pa, range {}, {}", jet_of(&done), done["range"], done["verdict"]);
    }
    let last = s.last();
    let mut c = passage_case();
    c["solver"]["simplec_boundary_compensation"] = json!(true);
    let (r, held) = (list(&last["r"]), list(&last["held"]));
    let old = read(&s.start.join("exit-6.json"));
    if let Some(now) = s.steady("exit-key", c, Some(&s.start.join("exit-6.rcfd")), Some((&r, &held))) {
        let (a, b) = (into_room(&old), into_room(&now));
        println!("KEY exit: rise {:+.4} Pa, torque {:+.4} %", b[0] - a[0], 100.0 * (b[1] / a[1] - 1.0));
    }
}

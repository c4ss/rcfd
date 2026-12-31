//! F-1632 (ADR 1713): the cost of a solid case before it runs. A: entries and bytes against the factors really made; B: the
//! list of every study; E: the time of the estimate itself; F: the warning; G: the free memory; J: the words for what is not
//! known; L1, L2: a part of 148 thousand equations.

use rcfd_api::solid_case::cost::{envelope_bytes, Cost, Factorisation, Kind, Time, TELL_BYTES};
use rcfd_api::solid_case::{SolidCase, SolidSetup};
use rcfd_fem::assemble::{pattern, stiffness};
use rcfd_fem::constraint::{prescribed_equations, reduce};
use rcfd_fem::mpc::{add_supports, transformation, uses_transformation};
use rcfd_linalg::cskyline::{ComplexCsr, ComplexSkylineLdlt};
use rcfd_linalg::skyline::SkylineLdlt;
use rcfd_linalg::sparse_chol::SupernodalLdlt;
use rcfd_linalg::CsrMatrix;
use std::path::{Path, PathBuf};
use std::time::Instant;

fn folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests")
}

fn setup(text: &str) -> SolidSetup {
    let dir = folder().join("solid_cases_si");
    let built = SolidCase::parse_toml_in(text, &dir).and_then(|c| c.build());
    built.unwrap_or_else(|d| panic!("{d:#?}\n{text}"))
}

fn case(file: &str) -> String {
    std::fs::read_to_string(folder().join(file)).unwrap()
}

/// A steel box held at `xmin` with a traction at `xmax`, and `tail`.
fn block(element: &str, divisions: [usize; 3], tail: &str) -> String {
    let [a, b, c] = divisions;
    format!(
        "[mesh]\nelement = \"{element}\"\nlengths = [{a}.0, {b}.0, {c}.0]\ndivisions = [{a}, {b}, {c}]\n\n\
         [materials.steel]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\ndensity = 7850.0\n\n\
         [constraints.root]\nset = \"xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n\
         [loads.tip]\nkind = \"traction\"\nset = \"xmax\"\ntraction = [0.0, 0.0, -1.0e5]\n\n{tail}"
    )
}

/// The matrix that the static solve of `s` factorises.
fn matrix(s: &SolidSetup) -> CsrMatrix {
    let mut k = stiffness(&s.model).unwrap();
    if uses_transformation(&s.model) {
        add_supports(&mut k, &s.model).unwrap();
        let t = transformation(&s.model, &[]).unwrap();
        return t.reduce(&k, &vec![0.0; t.n_unknowns()]).unwrap().0;
    }
    let fixed = prescribed_equations(&s.model, &[]).unwrap();
    reduce(&k, &vec![0.0; k.n], &fixed).unwrap().matrix
}

fn only(s: &SolidSetup) -> Factorisation {
    let c = Cost::of(s).unwrap();
    assert_eq!(c.factorisations.len(), 1, "{c:?}");
    assert!(!c.approximate && !c.iterative);
    c.factorisations[0].clone()
}

#[test]
fn a_the_plan_has_the_size_of_the_factor() {
    let sprung = case("solid_cases_si/rigid_end.toml").replace(
        "[constraints.root]\nset = \"xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n",
        "[supports.x]\nset = \"xmin\"\ncomponent = \"x\"\nstiffness = 1.0e8\n\n\
         [supports.y]\nset = \"xmin\"\ncomponent = \"y\"\nstiffness = 1.0e8\n\n\
         [supports.z]\nset = \"xmin\"\ncomponent = \"z\"\nstiffness = 1.0e8\n",
    );
    assert!(sprung.contains("[supports.z]") && !sprung.contains("[constraints.root]"));
    for (name, text) in [
        ("hex8", block("hex8", [8, 4, 3], "")),
        ("tet10", block("tet10", [6, 3, 2], "")),
        ("rigid set on springs", sprung),
        ("skew roller", case("solid_cases_si/skew_roller.toml")),
    ] {
        let s = setup(&text);
        let f = only(&s);
        let made = SkylineLdlt::factor(&matrix(&s)).unwrap();
        println!("{name}: {f:?}");
        assert_eq!(f.kind, Kind::Envelope, "{name}");
        assert_eq!((f.unknowns, f.entries), (made.n(), made.envelope_size()), "{name}");
        assert_eq!(f.bytes, made.storage_bytes() as u64, "{name}");
    }
    let harmonic = "[direct_harmonic]\nfrequencies = [10.0, 20.0]\nloss_factor = 0.02\n";
    let s = setup(&block("hex8", [8, 4, 3], harmonic));
    let f = only(&s);
    let made = ComplexSkylineLdlt::factor(&ComplexCsr::from_real(&matrix(&s))).unwrap();
    assert_eq!((f.kind, f.times), (Kind::ComplexEnvelope, Some(2)));
    assert_eq!((f.unknowns, f.entries), (made.n(), made.envelope_size()));
    // the values and pivots of 16 bytes, and the order, the first columns and the row pointers of 8
    let values = std::mem::size_of_val(made.envelope_values()) + std::mem::size_of_val(made.pivots());
    assert_eq!(f.bytes, (values + 8 * (3 * made.n() + 1)) as u64);

    let nonlinear = "[nonlinear]\nsteps = 2\nfactor = \"supernodal\"\n";
    for element in ["hex8", "tet10"] {
        let s = setup(&block(element, [6, 4, 3], nonlinear));
        let f = only(&s);
        let made = SupernodalLdlt::factor(&matrix(&s)).unwrap();
        assert_eq!((f.kind, f.times), (Kind::Supernodal, None));
        assert_eq!((f.unknowns, f.entries), (made.n(), made.factor_entries()), "{element}");
        let bytes = made.storage_bytes() + made.peak_front_bytes();
        assert_eq!(f.bytes, bytes as u64, "{element}");
    }
}

#[test]
fn b_the_factorisations_of_every_study() {
    use Kind::{ComplexEnvelope as Complex, Envelope as Real, Supernodal};
    let cg = "[solver]\nmethod = \"cg\"\n";
    let part = "[reduction]\ninterface = \"xmax\"\nmodes = 0\nfile = \"part.cms\"\n";
    let transient = "[nonlinear]\nstudy = \"transient\"\nstep = \"energy_momentum\"\nsteps = 3\ntime_step = 0.01\n";
    let si = |f: &str| case(&format!("solid_cases_si/{f}.toml"));
    let mean = "mean_loads = [\"mean\"]\nalternating_loads = [\"alternating\"]\n";
    let named = si("fatigue_cantilever").replace(mean, "states = { one = [\"mean\"], two = [\"alternating\"] }\n");
    type Want<'a> = &'a [(Kind, Option<usize>, usize)];
    let cases: Vec<(&str, String, Want<'_>, bool)> = vec![
        ("static", block("hex8", [3, 2, 2], ""), &[(Real, Some(1), 1)], false),
        ("cg", block("hex8", [3, 2, 2], cg), &[], true),
        (
            "reduction",
            block("hex8", [3, 2, 2], part),
            &[(Real, Some(1), 1)],
            false,
        ),
        ("modal", si("prestressed_beam_rest"), &[(Real, None, 2)], false),
        (
            "buckling",
            si("buckling_column"),
            &[(Real, Some(1), 1), (Real, None, 2)],
            false,
        ),
        (
            "prestressed",
            si("prestressed_beam_tension"),
            &[(Real, Some(1), 1), (Real, None, 2)],
            false,
        ),
        ("cyclic", si("cyclic_ring"), &[(Real, None, 2)], false),
        (
            "direct harmonic",
            si("direct_harmonic_bar"),
            &[(Complex, Some(3), 1)],
            false,
        ),
        (
            "transient",
            si("transient_bar"),
            &[(Real, None, 2), (Real, Some(2), 2)],
            false,
        ),
        ("nonlinear", si("nonlinear_block8"), &[(Supernodal, None, 1)], false),
        (
            "nonlinear transient",
            block("hex8", [3, 2, 2], transient),
            &[(Real, Some(1), 1), (Real, None, 1)],
            false,
        ),
        ("creep", si("creep_arrhenius_cube"), &[(Real, None, 1)], false),
        (
            "fatigue",
            si("fatigue_cantilever"),
            &[(Real, Some(1), 1), (Real, Some(1), 1)],
            false,
        ),
        ("fatigue states", named.clone(), &[(Real, Some(1), 1)], false),
        ("fatigue states cg", format!("{named}\n{cg}"), &[], true),
    ];
    for (name, text, want, iterative) in cases {
        let c = Cost::of(&setup(&text)).unwrap_or_else(|| panic!("{name}: no cost"));
        let got: Vec<_> = c.factorisations.iter().map(|f| (f.kind, f.times, f.held)).collect();
        println!(
            "{name}: {:?}",
            c.factorisations.iter().map(|f| f.what).collect::<Vec<_>>()
        );
        assert_eq!((got.as_slice(), c.iterative), (want, iterative), "{name}");
    }
    // these end with the modes; what goes before depends on their options
    for file in [
        "harmonic_bar_mode",
        "random_bar_force",
        "rotating_bar",
        "coriolis_block",
    ] {
        let c = Cost::of(&setup(&si(file))).unwrap();
        assert!(
            c.factorisations.iter().any(|f| f.times.is_none() && f.held == 2),
            "{file}"
        );
        assert!(c.factorisations.iter().all(|f| f.kind == Real), "{file}");
    }
}

/// Alone and in a release build it says something; a debug build prints only.
#[test]
fn e_the_estimate_is_quick() {
    let t0 = Instant::now();
    let s = setup(&block("hex8", [32, 32, 32], ""));
    let built = t0.elapsed().as_secs_f64();
    let t0 = Instant::now();
    let c = Cost::of(&s).unwrap();
    let v = c.reply().unwrap();
    let took = t0.elapsed().as_secs_f64();
    println!(
        "{} unknowns: built in {built:.2} s, estimated in {took:.2} s, {v}",
        c.factorisations[0].unknowns
    );
    assert!(c.factorisations[0].unknowns > 100_000);
    if !cfg!(debug_assertions) {
        assert!(took <= 10.0, "{took}");
    }
}

#[test]
fn f_the_warning() {
    let c = Cost::of(&setup(&block("hex8", [6, 4, 3], ""))).unwrap();
    let need = c.memory_bytes;
    let w = c.warning(Some(need - 1)).unwrap();
    println!("{w}");
    let unknowns = format!("{} unknowns", c.factorisations[0].unknowns);
    for part in [
        "this run needs about 0.1 GB",
        "0.1 GB are free",
        &unknowns,
        "\"cg\"",
        "coarser mesh",
    ] {
        assert!(w.contains(part), "{part}: {w}");
    }
    assert_eq!(w.lines().count(), 1);
    for free in [Some(need), Some(need + 1), None] {
        assert_eq!(c.warning(free), None);
        let v = c.to_json(free);
        assert!(v["warning"].is_null());
        assert_eq!(v["free_memory_bytes"].as_u64(), free);
    }
}

#[test]
fn g_the_free_memory_of_this_system() {
    let free = rcfd_api::solid_case::memory::free_memory();
    println!("free: {free:?}");
    if cfg!(target_os = "linux") {
        let text = std::fs::read_to_string("/proc/meminfo").unwrap();
        let total = text.lines().find(|l| l.starts_with("MemTotal:")).unwrap();
        let total: u64 = total.split_whitespace().nth(1).unwrap().parse().unwrap();
        assert!((1..=total * 1024).contains(&free.unwrap()));
    } else if cfg!(windows) {
        let ask = "(Get-CimInstance Win32_ComputerSystem).TotalPhysicalMemory";
        let o = std::process::Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", ask])
            .output()
            .unwrap();
        let total: u64 = String::from_utf8_lossy(&o.stdout).trim().parse().unwrap();
        assert!((1..=total).contains(&free.unwrap()));
    } else {
        assert_eq!(free, None);
    }
}

#[test]
fn j_what_is_not_known_is_said() {
    let cost = |text: &str| Cost::of(&setup(text)).unwrap();
    let c = cost(&block("hex8", [3, 2, 2], "[solver]\nmethod = \"cg\"\n"));
    let Time::Unknown(None, why) = c.time() else {
        panic!("{:?}", c.time())
    };
    assert!(why.contains("cg"), "{why}");
    assert!(c.to_json(None)["iterative"].as_str().unwrap().contains("no factor"));
    // one of several
    for file in ["prestressed_beam_rest", "nonlinear_block8"] {
        let c = cost(&case(&format!("solid_cases_si/{file}.toml")));
        let Time::Unknown(Some(one), why) = c.time() else {
            panic!("{file}")
        };
        assert!(one > 0.0 && why.contains("not known"), "{file}: {why}");
    }
    let c = cost(&case("solid_cases_si/cyclic_ring.toml"));
    assert_eq!(c.to_json(None)["approximate"] == true, c.approximate);
    let c = cost(&case("solid_cases_si/skew_roller.toml"));
    assert!(!c.approximate && matches!(c.time(), Time::Known(s) if s > 0.0));
    let c = cost(&case("solid_cases_si/fatigue_cantilever.toml"));
    assert!(c.to_json(None)["factorisations"][1]["note"]
        .as_str()
        .unwrap()
        .contains("complex"));
    assert!(matches!(c.time(), Time::Known(_)));
    // a small case says nothing of itself
    assert_eq!(c.reply(), None);
}

#[test]
fn l1_the_sizes_of_the_part_of_the_record() {
    let (n, entries) = (148_107, 436_997_892);
    for (complex, want) in [(false, 3.5e9), (true, 7.0e9)] {
        let bytes = envelope_bytes(n, entries, complex) as f64;
        println!("complex {complex}: {bytes:.4e}");
        assert!((bytes / want - 1.0).abs() <= 0.02);
    }
}

/// The entries below the diagonal in a reverse Cuthill-McKee order of the graph of the nodes, three equations a node:
/// written here from the description of the method, not from the solver's.
fn entries_of_nodes(ptr: &[usize], col: &[usize]) -> usize {
    let n = ptr.len() - 1;
    let near = |v: usize| &col[ptr[v]..ptr[v + 1]];
    let degree = |v: usize| near(v).len();
    let levels = |root: usize| {
        let mut seen = vec![false; n];
        let mut order = vec![root];
        seen[root] = true;
        let mut at = 0;
        while at < order.len() {
            let mut next: Vec<usize> = near(order[at]).iter().copied().filter(|&w| !seen[w]).collect();
            next.sort_by_key(|&w| (degree(w), w));
            next.iter().for_each(|&w| seen[w] = true);
            order.extend(next);
            at += 1;
        }
        order
    };
    // an end of the part: the last node seen from the last node seen
    let mut root = 0;
    for _ in 0..4 {
        root = *levels(root).last().unwrap();
    }
    let mut order = levels(root);
    assert_eq!(order.len(), n, "one piece");
    order.reverse();
    let mut place = vec![0; n];
    order.iter().enumerate().for_each(|(p, &v)| place[v] = p);
    let width = |v: usize| place[v] - near(v).iter().map(|&w| place[w]).min().unwrap().min(place[v]);
    (0..n).map(|v| 9 * width(v) + 3).sum()
}

#[test]
fn l2_a_part_of_that_size() {
    // without a constraint, so every node has its three equations
    let text = block("tet10", [46, 11, 11], "");
    let text = text.replace(
        "[constraints.root]\nset = \"xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n",
        "",
    );
    let s = setup(&text);
    let c = Cost::of(&s).unwrap();
    let f = &c.factorisations[0];
    assert_eq!(f.unknowns, 3 * 93 * 23 * 23);
    let k = pattern(s.model.mesh(), &s.model.dof_map());
    let (mut ptr, mut col) = (vec![0], Vec::new());
    for v in 0..k.n / 3 {
        let row = &k.col[k.row_ptr[3 * v]..k.row_ptr[3 * v + 1]];
        col.extend(row.iter().step_by(3).map(|&j| j / 3).filter(|&w| w != v));
        ptr.push(col.len());
    }
    let own = entries_of_nodes(&ptr, &col);
    println!(
        "entries {} of the plan, {own} of the nodes, {} bytes",
        f.entries, f.bytes
    );
    assert!((f.entries as f64 / own as f64 - 1.0).abs() <= 0.10);
    assert!(c.memory_bytes >= TELL_BYTES);
}

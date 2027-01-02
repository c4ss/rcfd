//! F-1794 (ADR 1850): the case key `turbulence.wall_omega_rows`. R3 at its default it changes no bit, no hash and no text; where
//! nothing reads it, it is refused by name; on a channel whose wall cells lie far above y+ 5 a settled run ends at the same flow.
use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;

const KEY: &str = "turbulence.wall_omega_rows";
const ON: &str = "wall_omega_rows = \"exact\"\n";
const DEFAULT: &str = "wall_omega_rows = \"penalty\"\n";
const STEADY: &str = "algorithm = \"simplec\"\nmax_iterations = 4000\ntolerance_u = 1e-9\ntolerance_p = 1e-9\n";
const IN_TIME: &str = "algorithm = \"pimple\"\nn_outer = 2\ntime_scheme = \"bdf2\"\ndt = 0.01\nend_time = 100.0\n";

fn channel(solver: &str, key: &str) -> String {
    format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = 12\nny = 12\nlx = 2.0\nly = 1.0\n[physics]\nnu = 1e-4\n\
         [initial]\nvelocity = [1.0, 0.0, 0.0]\n[boundaries.xmin]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n\
         turbulence_spec = \"values\"\nk_value = 4e-3\nomega_value = 5.0\n[boundaries.xmax]\nvelocity = \"zero_gradient\"\n\
         pressure = \"fixed\"\n[boundaries.ymin]\nvelocity = \"fixed\"\nturbulence = \"wall\"\n[boundaries.ymax]\n\
         velocity = \"fixed\"\nturbulence = \"wall\"\n[solver]\nconvection = \"upwind\"\n{solver}\
         [turbulence]\nmodel = \"k_omega_sst\"\nk_initial = 4e-3\nomega_initial = 5.0\n{key}"
    )
}

fn case(text: &str) -> Case {
    Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}\n{text}"))
}

fn after(text: &str, n: usize) -> Simulation {
    let mut s = Simulation::new(&case(text)).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    for _ in 0..n {
        s.step();
        assert!(s.failure().is_none(), "{:?}", s.failure());
    }
    s
}

fn bits(s: &Simulation) -> Vec<Vec<u64>> {
    let of = |q: &&str| s.field(q).unwrap().iter().map(|x| x.to_bits()).collect();
    ["k", "omega", "nut", "ux", "uy", "p"].iter().map(of).collect()
}

#[test]
fn r3_at_its_default_the_key_changes_nothing_and_exact_acts() {
    for solver in [STEADY, IN_TIME] {
        let [none, default, on] = ["", DEFAULT, ON].map(|k| channel(solver, k));
        let (a, b, c) = (case(&none), case(&default), case(&on));
        assert_eq!(a.tree.content_hash(), b.tree.content_hash());
        assert!(!b.to_toml().contains("wall_omega_rows"));
        assert_ne!(a.tree.content_hash(), c.tree.content_hash());
        assert!(c.to_toml().contains(ON.trim()));
        let start = bits(&after(&none, 5));
        assert_eq!(start, bits(&after(&default, 5)));
        assert_ne!(start, bits(&after(&on, 5)), "the key reaches the model");
    }
}

#[test]
fn r4_a_settled_channel_is_the_same_flow() {
    let [p, e] = ["", ON].map(|k| after(&channel(STEADY, k), 1500));
    for (q, scale) in [("ux", 1.0), ("omega", 0.0), ("k", 0.0)] {
        let (a, b) = (p.field(q).unwrap(), e.field(q).unwrap());
        let size = |x: f64| if scale > 0.0 { scale } else { x.abs() };
        let off = a
            .iter()
            .zip(&b)
            .map(|(x, y)| (x - y).abs() / size(*x))
            .fold(0.0, f64::max);
        println!("R4 {q}: largest difference {off:.2e}");
        assert!(off <= 1e-4, "R4 {q}: {off:e}");
    }
}

#[test]
fn the_key_is_refused_where_nothing_reads_it() {
    let sst = channel(STEADY, ON);
    let ke = sst
        .replace("k_omega_sst", "k_epsilon")
        .replace("omega_initial = 5.0", "epsilon_initial = 1.8e-3")
        .replace("omega_value = 5.0", "epsilon_value = 1.8e-3");
    let low = channel(STEADY, &format!("{ON}wall_omega = \"low_re\"\n"));
    for (text, why) in [
        (low, "needs turbulence.wall_omega = \"automatic\""),
        (ke, "applies to k_omega_sst only, not to k_epsilon"),
    ] {
        let d = match Case::parse_toml(&text) {
            Err(d) => d,
            Ok(c) => c.semantic_errors(),
        };
        let own: Vec<_> = d.iter().filter(|d| d.path == KEY).collect();
        assert_eq!(own.len(), 1, "{d:?}");
        assert!(own[0].message.contains(why), "{}", own[0].message);
    }
}

//! ADR 1203 (F-129): the flamelet table file, its writer and its reader. The limits are those registered in ADR 1203 before
//! any of these checks was run: A1 round trip, B1 the example of `docs/flamelet-table-format.md`, C1 located errors.

use rcfd_reactor::flamelet::*;
use rcfd_reactor::flamelet_file::{read, read_file, write};
use rcfd_reactor::mech::{Mechanism, P_STD, R_GAS};
use rcfd_reactor::mixfrac::*;
use rcfd_reactor::toy;
use std::path::PathBuf;

// ------------------------------------------------------------------------------------------------ tables of ADR 0053

const Q: f64 = 1.2e7;
const W_F: f64 = 0.024;
const W_O: f64 = 0.032;
const W_P: f64 = 0.028;

/// The Burke-Schumann toy of ADR 0053 (as in `combustion.rs`): FU, OX, PR, IN with constant mass `cp = 1000`.
fn bs_mech(rate_line: &str) -> Mechanism {
    let a1 = |w: f64| 1000.0 * w / R_GAS;
    let h0_p = -Q * W_F / (2.0 * R_GAS);
    let mech = format!("ELEMENTS X/12.0/ Y/16.0/ Z/14.0/ END\nSPECIES FU OX PR IN END\nREACTIONS\n{rate_line}\nEND\n");
    let e = vec![
        ("FU", vec![("X", 2.0)], a1(W_F), 0.0, 4.0),
        ("OX", vec![("Y", 2.0)], a1(W_O), 0.0, 4.0),
        ("PR", vec![("X", 1.0), ("Y", 1.0)], a1(W_P), h0_p, 4.0 + 15.0),
        ("IN", vec![("Z", 2.0)], a1(W_P), 0.0, 4.0),
    ];
    Mechanism::from_chemkin(&mech, Some(&toy::thermo_text(&e))).expect("BS toy mechanism")
}

/// The F4 continuation of ADR 0053: one-step Arrhenius, 401-point grid with `z_st`, 22 values `0.05 * 1.25^i`.
fn f4_table() -> FlameletTable {
    let m = bs_mech("FU + OX => 2PR  3.0E12 0.0 29807.0");
    let fuel = Stream::from_moles(&m, &[("FU", 1.0)], 300.0).unwrap();
    let ox = Stream::from_moles(&m, &[("OX", 0.25 / W_O), ("IN", 0.75 / W_P)], 300.0).unwrap();
    let zst = BurkeSchumann {
        s: W_O / W_F,
        yf1: 1.0,
        yo2: 0.25,
        cp: 1000.0,
        q: Q,
        t_o: 300.0,
        t_f: 300.0,
    }
    .z_st();
    let mut z: Vec<f64> = (0..=400).map(|i| i as f64 / 400.0).collect();
    if !z.iter().any(|v| (v - zst).abs() < 1e-14) {
        z.push(zst);
        z.sort_by(|a, b| a.partial_cmp(b).unwrap());
    }
    let eq = equilibrium_table(&m, &fuel, &ox, P_STD, &z).unwrap();
    let chis: Vec<f64> = (0..22).map(|i| 0.05 * 1.25_f64.powi(i)).collect();
    build_table(&m, P_STD, &fuel, &ox, &z, zst, &chis, &eq, &FlameletOptions::default())
        .unwrap()
        .0
}

/// The F6 analytic table of ADR 0053 (`T = 300 + 100 z + 10 ln chi`, `Y = (z, 1 - z)`), with an extinction value.
fn f6_table() -> FlameletTable {
    let z: Vec<f64> = (0..=10).map(|i| i as f64 / 10.0).collect();
    let chis = [0.1, 1.0, 10.0];
    let rows: Vec<FlameletSolution> = chis
        .iter()
        .map(|&c| FlameletSolution {
            z: z.clone(),
            t: z.iter().map(|&x| 300.0 + 100.0 * x + 10.0 * f64::ln(c)).collect(),
            y: z.iter().map(|&x| vec![x, 1.0 - x]).collect(),
            newton_iters: 0,
            transient_steps: 0,
            residual: 0.0,
        })
        .collect();
    let mut tab = FlameletTable::from_rows(z, chis.to_vec(), &rows).unwrap();
    tab.extinction_chi = Some(20.0);
    tab
}

fn names(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

fn bits(t: f64, y: &[f64]) -> Vec<u64> {
    std::iter::once(t).chain(y.iter().copied()).map(f64::to_bits).collect()
}

// ------------------------------------------------------------------------------------------------ A1

#[test]
fn a_round_trip_of_a_built_table_is_exact() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    for (label, tab, sp) in [
        ("F4", f4_table(), names(&["FU", "OX", "PR", "IN"])),
        ("F6", f6_table(), names(&["A", "B"])),
    ] {
        let text = write(&tab, &sp).unwrap();
        let path = dir.join(format!("f129_{label}.txt"));
        std::fs::write(&path, &text).unwrap();
        let (sp2, tab2) = read_file(&path).unwrap();
        let (n, m) = (tab.z.len(), tab.chi_st.len());
        let (c0, c1) = (tab.chi_st[0], tab.chi_st[m - 1]);
        let lookups = [
            (tab.z[n / 3], c0),
            (0.123, (c0 * c1).sqrt()),
            (0.77, 2.0 * c1),
            (0.5, 0.5 * c0),
        ];
        let means = [(0.3, 0.01, (c0 * c1).sqrt()), (0.6, 0.0, c1), (0.05, 0.04, c0)];
        let mut differ = 0;
        for &(zz, c) in &lookups {
            let (a, b) = (tab.lookup(zz, c), tab2.lookup(zz, c));
            differ += (bits(a.0, &a.1) != bits(b.0, &b.1)) as usize;
        }
        for &(zm, v, c) in &means {
            let (a, b) = (tab.mean(zm, v, c).unwrap(), tab2.mean(zm, v, c).unwrap());
            differ += (bits(a.0, &a.1) != bits(b.0, &b.1)) as usize;
        }
        let rewritten = write(&tab2, &sp2).unwrap() == text;
        println!(
            "A1 {label}: {m} flamelets, {n} points, {} species, extinction {:?}, {} bytes; table equal {}, names equal {}, \
             rewrite identical {rewritten}, lookups and means differing in bits {differ} of 7",
            sp.len(),
            tab.extinction_chi,
            text.len(),
            tab2 == tab,
            sp2 == sp
        );
        assert!(tab2 == tab, "A1 {label}: table read back differs");
        assert_eq!(sp2, sp, "A1 {label}");
        assert!(rewritten, "A1 {label}: rewrite differs");
        assert_eq!(differ, 0, "A1 {label}");
    }
}

// ------------------------------------------------------------------------------------------------ B1

fn code_spans(line: &str) -> Vec<&str> {
    line.split('`').skip(1).step_by(2).collect()
}

fn floats(s: &str) -> Vec<f64> {
    s.split_whitespace().map(|x| x.parse().unwrap()).collect()
}

#[test]
fn b_the_example_of_the_page_reads_to_its_stated_values() {
    let page =
        std::fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/flamelet-table-format.md"))
            .unwrap();
    let after = |head: &str| page.split_once(&format!("\n{head}\n")).expect(head).1;
    let example = after("## Example").split("```").nth(1).unwrap();
    let example = example.split_once('\n').unwrap().1; // drop the info string
    let (sp, tab) = read(example).unwrap();
    let values = after("## Values of the example");
    let stated = values
        .lines()
        .find(|l| l.starts_with("The example has species"))
        .unwrap();
    let s = code_spans(stated);
    let mut checked = 0;
    assert_eq!(sp, names(&s[0].split_whitespace().collect::<Vec<_>>()), "B1 species");
    assert!(tab.z == floats(s[1]) && tab.chi_st == floats(s[2]), "B1 grids");
    assert_eq!(tab.extinction_chi, Some(s[3].parse::<f64>().unwrap()), "B1 extinction");
    for row in values
        .lines()
        .filter(|l| l.starts_with("| lookup") || l.starts_with("| mean"))
    {
        let c: Vec<&str> = row.trim_matches('|').split('|').map(str::trim).collect();
        let x: f64 = c[1].parse().unwrap();
        let chi: f64 = c[3].parse().unwrap();
        let (t, y) = if c[0] == "lookup" {
            tab.lookup(x, chi)
        } else {
            tab.mean(x, c[2].parse().unwrap(), chi).unwrap()
        };
        let want = floats(&c[4..].join(" "));
        let got: Vec<f64> = std::iter::once(t).chain(y).collect();
        println!("B1 {row} -> {got:?}");
        assert_eq!(got, want, "B1 {row}");
        checked += 1;
    }
    println!("B1 rows checked: {checked}");
    assert_eq!(checked, 8, "B1: the page's table has 8 rows");
}

// ------------------------------------------------------------------------------------------------ C1

fn edit(text: &str, line: usize, f: impl Fn(&str) -> String) -> String {
    text.lines()
        .enumerate()
        .map(|(i, l)| if i + 1 == line { f(l) } else { l.to_string() })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n"
}

fn swap_first_two(l: &str) -> String {
    let mut t: Vec<&str> = l.split(' ').collect();
    t.swap(1, 2);
    t.join(" ")
}

#[test]
fn c_errors_name_the_line_and_the_field() {
    let base = write(&f6_table(), &names(&["A", "B"])).unwrap();
    assert!(read(&base).is_ok(), "C1 negative control: the base text reads");
    let lines: Vec<&str> = base.lines().collect();
    assert!(
        lines[7].starts_with("Y A ") && lines[8].starts_with("Y B "),
        "C1 layout of the base text"
    );
    let cut8 = lines[..8].join("\n") + "\n";
    let no_end = lines[..lines.len() - 1].join("\n") + "\n";
    let cases: Vec<(&str, String, usize, &str, &str)> = vec![
        (
            "e1",
            edit(&base, 1, |l| l.replace("rcfd-flamelet-table", "rcfd-flamelet-tabel")),
            1,
            "format",
            "format name",
        ),
        (
            "e2",
            edit(&base, 1, |l| l.replace("table 1", "table 2")),
            1,
            "format",
            "version",
        ),
        ("e3", edit(&base, 3, swap_first_two), 3, "z", "strictly increasing"),
        ("e4", edit(&base, 4, swap_first_two), 4, "chi_st", "strictly increasing"),
        (
            "e5",
            edit(&base, 7, |l| l.rsplit_once(' ').unwrap().0.to_string()),
            7,
            "T",
            "values",
        ),
        (
            "e6",
            edit(&base, 8, |l| l.replacen(" 1e-1", " NaN", 1)),
            8,
            "Y A",
            "non-finite",
        ),
        (
            "e7",
            edit(&base, 3, |l| l.replacen(" 1e-1", " inf", 1)),
            3,
            "z",
            "non-finite",
        ),
        (
            "e8",
            edit(&base, 9, |l| l.replace("Y B", "Y C")),
            9,
            "Y C",
            "unknown species",
        ),
        (
            "e9",
            edit(&base, 2, |_| "species A A".into()),
            2,
            "species",
            "duplicate species",
        ),
        (
            "e10",
            edit(&base, 9, |l| l.replace("Y B", "Y A")),
            9,
            "Y A",
            "duplicate species",
        ),
        ("e11", cut8, 9, "Y B", "end of file"),
        ("e12", no_end.clone(), no_end.lines().count() + 1, "end", "end of file"),
    ];
    let mut ok = 0;
    for (id, text, line, field, phrase) in &cases {
        let e = read(text).map(|_| ()).unwrap_err().0;
        let good = e.contains(&format!("line {line}, field {field}:")) && e.contains(phrase);
        println!(
            "C1 {id}: {e} | expected line {line}, field {field}, \"{phrase}\": {}",
            if good { "as stated" } else { "NOT as stated" }
        );
        ok += good as usize;
    }
    println!("C1 errors as stated: {ok} of {}", cases.len());
    assert_eq!(ok, 12);
}

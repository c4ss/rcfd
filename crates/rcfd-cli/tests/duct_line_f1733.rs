//! ADR 1789 (F-1733), checks I, J and N and the command of D1: `rcfd post <folder> --along` on laminar flows that rcfd
//! solves, and on two result files with known falls of the total pressure.

use rcfd_io::vtk::{write_vtu, VtkField, VtkValues};
use rcfd_mesh::gen::{backward_step, box_mesh, Grading, StepSpec};
use rcfd_mesh::Mesh;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn scratch(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rcfd-cli-f1733-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn rcfd(at: &Path, args: &[&str]) -> Output {
    let mut c = Command::new(env!("CARGO_BIN_EXE_rcfd"));
    c.current_dir(at).args(args).output().unwrap()
}

fn text(o: &Output) -> String {
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(o.status.success(), "{err}");
    String::from_utf8(o.stdout.clone()).unwrap()
}

/// The JSON answer of `rcfd post <args> --json`.
fn answer(at: &Path, args: &[&str]) -> Value {
    let mut all = vec!["post"];
    all.extend(args);
    all.push("--json");
    serde_json::from_str(&text(&rcfd(at, &all))).unwrap()
}

/// Exit code and message of a refusal.
fn refusal(at: &Path, args: &[&str]) -> (i32, String) {
    let mut all = vec!["post"];
    all.extend(args);
    let o = rcfd(at, &all);
    assert!(o.stdout.is_empty(), "{o:?}");
    (o.status.code().unwrap(), String::from_utf8(o.stderr).unwrap())
}

fn of(v: &Value, key: &str) -> Vec<f64> {
    let cuts = v.as_array().unwrap();
    cuts.iter()
        .map(|c| c[key].as_f64().unwrap_or_else(|| panic!("{key}: {c}")))
        .collect()
}

const RHO: f64 = 1.25;

/// A laminar case with the parabola of mean speed 1 m/s between y = `low` and y = 1 at the inlet.
fn laminar(mesh: &str, nu: f64, low: f64) -> String {
    let h = 1.0 - low;
    format!(
        r#"[mesh]
{mesh}
[physics]
nu = {nu:?}
rho = {RHO:?}
[boundaries.inlet]
velocity = "fixed"
velocity_expression_x = "6 [m/s] * (y / 1 [m] - {low:?}) * (1 - y / 1 [m]) / {:?}"
[boundaries.outlet]
velocity = "zero_gradient"
pressure = "fixed"
[boundaries.walls]
velocity = "fixed"
[solver]
algorithm = "simplec"
max_iterations = 4000
tolerance_u = 1e-10
tolerance_p = 1e-10
"#,
        h * h
    )
}

fn solve(at: &Path, case: &str) {
    std::fs::write(at.join("case.toml"), case).unwrap();
    text(&rcfd(at, &["run", "case.toml", "--out", "out"]));
}

#[test]
fn i_a_solved_channel_loses_what_poiseuille_says() {
    let d = scratch("i");
    let nu = 0.05;
    let mesh = "generator = \"channel_2d\"\nnx = 40\nny = 16\nlx = 4.0\nly = 1.0";
    solve(&d, &laminar(mesh, nu, 0.0));
    // the length runs across the outlet's own first cells, whose flow is developed as well
    let points = "[[0.5, 0.5, 0.05], [3.5, 0.5, 0.05]]";
    let v = answer(&d, &["out", "--along", points, "--cuts", "7", "--case", "case.toml"]);
    let spread = v["flow"]["spread"].as_f64().unwrap();
    let s = of(&v["cuts"], "s");
    let lost = of(&v["cuts"], "lost");
    let exact = 12.0 * RHO * nu * (s[6] - s[0]);
    let off = lost[6] / exact - 1.0;
    println!(
        "I spread of the flow {spread:.2e}, loss {:.6} against {exact:.6}: {off:.2e}",
        lost[6]
    );
    assert!(spread <= 1e-3, "{spread}");
    assert!(off.abs() <= 0.01, "{off}");
    assert_eq!(v["notes"].as_array().unwrap().len(), 0, "{}", v["notes"]);

    // the three forms say the same numbers
    let base = ["post", "out", "--along", points, "--cuts", "7", "--case", "case.toml"];
    let with = |more: &[&str]| rcfd(&d, &[&base[..], more].concat());
    let csv = text(&with(&["--format", "csv"]));
    let lines: Vec<&str> = csv.lines().collect();
    assert_eq!(lines.len(), 8);
    let column = lines[0].split(',').position(|c| c == "lost").unwrap();
    let last: f64 = lines[7].split(',').nth(column).unwrap().parse().unwrap();
    assert_eq!(last, lost[6]);
    let table = text(&with(&[]));
    assert!(
        table.contains(&format!("{:.5e}", lost[6])) && table.contains("spread"),
        "{table}"
    );
    let said = text(&with(&["--format", "csv", "--out", "cuts.csv"]));
    assert!(said.contains("wrote cuts.csv"));
    assert_eq!(std::fs::read_to_string(d.join("cuts.csv")).unwrap(), csv);
}

/// N, a report without a limit: the loss of a sudden enlargement from 0.5 to 1 m at a laminar flow, over the friction of
/// the two straight parts, beside Borda and Carnot's. The formula takes an even speed and no friction at the walls.
#[test]
fn n_a_sudden_enlargement() {
    let d = scratch("n");
    let spec = StepSpec {
        l_in: 1.0,
        l_out: 8.0,
        h_in: 0.5,
        step: 0.5,
        depth: 0.1,
        n: [16, 96, 12, 12],
    };
    rcfd_io::openfoam::write_dir(&backward_step(spec).unwrap(), d.join("mesh")).unwrap();
    let nu = 0.005;
    solve(&d, &laminar("source = \"file\"\nfile = \"mesh\"", nu, 0.5));
    let line = "[[0.1, 0.75, 0.05], [1.0, 0.75, 0.05], [2.5, 0.6, 0.05], [5.0, 0.5, 0.05], [8.9, 0.5, 0.05]]";
    let v = answer(&d, &["out", "--along", line, "--cuts", "25", "--case", "case.toml"]);
    let (s, lost) = (of(&v["cuts"], "s"), of(&v["cuts"], "lost"));
    let friction = 12.0 * RHO * nu * (0.9 / 0.25 + 0.5 * (s[24] - 0.9));
    let borda = 0.5 * RHO * 0.25;
    println!(
        "N lost {:.4} Pa, friction of the straight parts {friction:.4}, rest {:.4}, Borda and Carnot {borda:.4}",
        lost[24],
        lost[24] - friction
    );
    println!(
        "N flow {}, largest back_share {:.3}",
        v["flow"],
        of(&v["cuts"], "back_share").iter().fold(0.0, |a: f64, b| a.max(*b))
    );
    assert!(lost[24] > 0.0);
    // the flow goes back behind the step, and that is said
    assert!(v["notes"].to_string().contains("goes back"), "{}", v["notes"]);
}

/// A folder with a case of density `rho` and a result on 8 n x 2 n x 2 cells of 4 x 1 x 1 m, whose p falls by `fall` for each metre.
fn made(at: &Path, name: &str, n: usize, rho: f64, fall: f64) {
    let m = box_mesh([8 * n, 2 * n, 2], [4.0, 1.0, 1.0], [Grading::Uniform; 3]).unwrap();
    let p: Vec<f64> = m.cell_centres().iter().map(|c| 9.0 - fall * c[0]).collect();
    let u = vec![[2.0, 0.0, 0.0]; m.n_cells()];
    std::fs::create_dir_all(at.join(name)).unwrap();
    let fields = [("U", VtkValues::Vector(&u)), ("p", VtkValues::Scalar(&p))];
    let fields = fields.map(|(name, values)| VtkField { name, values });
    write_vtu(at.join(name).join("solution.vtu"), &m, &fields).unwrap();
    let case = format!("[mesh]\ngenerator = \"cavity_2d\"\n[physics]\nrho = {rho:?}\n");
    std::fs::write(at.join(format!("{name}.toml")), case).unwrap();
}

#[test]
fn j_the_difference_of_two_runs() {
    let d = scratch("j");
    made(&d, "a", 3, 1.25, 1.5);
    made(&d, "b", 5, 1.0, 1.0);
    std::fs::write(d.join("line.json"), "[[0, 0.5, 0.3], [4, 0.5, 0.3]]").unwrap();
    let two = [
        "a",
        "--along",
        "line.json",
        "--case",
        "a.toml",
        "--against",
        "b",
        "--against-case",
        "b.toml",
    ];
    let v = answer(&d, &two);
    assert_eq!(v["cuts"].as_array().unwrap().len(), 20);
    let s = of(&v["cuts"], "s");
    let (p, lost) = (of(&v["difference"], "p_total"), of(&v["difference"], "lost"));
    for i in 0..20 {
        let way = s[i] - s[0];
        let exact = (1.25 * 1.5 - 1.0) * way;
        assert!((lost[i] - exact).abs() <= 1e-3 * 1.875 * 4.0, "{} {exact}", lost[i]);
        let exact = 1.25 * (9.0 - 1.5 * s[i] + 2.0) - (9.0 - s[i] + 2.0);
        assert!((p[i] - exact).abs() <= 1e-3 * 1.875 * 4.0, "{} {exact}", p[i]);
    }
    assert!((v["cuts"][3]["mass_flow"].as_f64().unwrap() - 2.5).abs() < 1e-9);
    assert!((v["against"]["cuts"][3]["mass_flow"].as_f64().unwrap() - 2.0).abs() < 1e-9);
    assert!(v["notes"].to_string().contains("different density settings"));
    // a line that ends at the end of the mesh a little oblique to it: the last cut runs out of the mesh, and that is said
    let slant = "[[0.2, 0.45, 0.5], [4, 0.55, 0.5]]";
    let v = answer(&d, &["a", "--along", slant, "--case", "a.toml"]);
    let area = of(&v["cuts"], "area");
    assert!(area[19] < 0.6 * area[18], "{area:?}");
    let notes = v["notes"].to_string();
    assert!(
        notes.contains("the last cut has less area") && !notes.contains("the first cut"),
        "{notes}"
    );
    let csv = text(&rcfd(&d, &[&["post"], &two[..], &["--format", "csv"]].concat()));
    let head: Vec<&str> = csv.lines().next().unwrap().split(',').collect();
    assert!(head.contains(&"lost_difference"));
    assert!(csv.lines().all(|l| l.split(',').count() == head.len()), "{csv}");
    assert!(text(&rcfd(&d, &[&["post"], &two[..]].concat())).contains("d lost"));
}

/// Addendum 3, S: a line through a bar right across the channel, 5 x 3 x 1 cells without the middle one.
#[test]
fn s_a_bar_in_the_channel_is_said() {
    let d = scratch("bar");
    let point = |i: usize, j: usize, k: usize| i + 6 * (j + 4 * k);
    let points = (0..48).map(|v| [v % 6, v / 6 % 4, v / 24].map(|x| x as f64)).collect();
    let mut cells = Vec::new();
    for (i, j) in (0..15).map(|c| (c % 5, c / 5)).filter(|c| *c != (2, 1)) {
        let p = |v: usize| point(i + (v & 1), j + (v >> 1 & 1), v >> 2);
        let sides = [
            [0, 4, 6, 2],
            [1, 3, 7, 5],
            [0, 1, 5, 4],
            [2, 6, 7, 3],
            [0, 2, 3, 1],
            [4, 5, 7, 6],
        ];
        cells.push(sides.map(|s| s.map(p).to_vec()).to_vec());
    }
    let m = Mesh::from_cell_faces(points, &cells, &[]).unwrap();
    let (u, p) = (vec![[1.0, 0.0, 0.0]; m.n_cells()], vec![3.0; m.n_cells()]);
    let fields = [("U", VtkValues::Vector(&u)), ("p", VtkValues::Scalar(&p))];
    let fields = fields.map(|(name, values)| VtkField { name, values });
    std::fs::create_dir_all(d.join("out")).unwrap();
    write_vtu(d.join("out/solution.vtu"), &m, &fields).unwrap();
    std::fs::write(d.join("case.toml"), "[mesh]\ngenerator = \"cavity_2d\"\n").unwrap();
    let args = ["out", "--along", "[[0.4, 1.5, 0.5], [4.6, 1.5, 0.5]]", "--cuts", "3"];
    let args = [&args[..], &["--case", "case.toml"]].concat();
    let v = answer(&d, &args);
    assert_eq!(of(&v["cuts"], "taken"), [1.0, 2.0, 1.0]);
    assert_eq!(of(&v["cuts"], "parts"), [1.0, 2.0, 1.0]);
    let away = of(&v["cuts"], "away");
    assert!(away[0] == 0.0 && (away[1] - 0.5).abs() < 1e-9, "{away:?}");
    let table = text(&rcfd(&d, &[&["post"], &args[..]].concat()));
    for said in [
        "in 1 of 3 cuts the line runs through a solid part",
        "at most 5.000e-1 m",
        "in 1 of 3 cuts a solid part splits the duct",
    ] {
        assert!(v["notes"].to_string().contains(said) && table.contains(said), "{table}");
    }
    let csv = text(&rcfd(&d, &[&["post"], &args[..], &["--format", "csv"]].concat()));
    let head: Vec<&str> = csv.lines().next().unwrap().split(',').collect();
    let row: Vec<&str> = csv.lines().nth(2).unwrap().split(',').collect();
    let at = |name: &str| row[head.iter().position(|h| *h == name).unwrap()];
    assert_eq!((at("taken"), at("away").parse::<f64>().unwrap()), ("2", away[1]));
}

#[test]
fn what_the_command_refuses() {
    let d = scratch("no");
    made(&d, "a", 2, 1.0, 1.0);
    let line = "[[0, 0.5, 0.3], [4, 0.5, 0.3]]";
    let no = |code: i32, args: &[&str], part: &str| {
        let (c, m) = refusal(&d, args);
        assert!(c == code && m.contains(part), "{args:?}: {c} {m}");
    };
    no(1, &["a", "--along", line], "name it with --case");
    no(1, &["b", "--along", line, "--case", "a.toml"], "no solution.vtu there");
    no(
        1,
        &["a", "--along", line, "--case", "a.toml", "--cuts", "51"],
        "2 to 50 cuts",
    );
    no(
        2,
        &["a", "--along", "[[0, 0, 0]]", "--case", "a.toml"],
        "2 to 200 places",
    );
    no(2, &["a", "--along", "[[0, 0", "--case", "a.toml"], "not JSON");
    no(2, &["a", "--along", "none.json", "--case", "a.toml"], "none.json");
    no(2, &["a", "--along", line, "--format", "html"], "text, json and csv");
    no(
        2,
        &["a", "--along", line, "--against-case", "a.toml"],
        "goes with --against",
    );
    no(2, &["a", "--along", line, "--cut", "3"], "no option '--cut'");
    no(2, &["a", "--along"], "needs a value");
    // the file may lack a field
    let vtu = d.join("a/solution.vtu");
    let without = std::fs::read_to_string(&vtu)
        .unwrap()
        .replace("Name=\"U\"", "Name=\"V\"");
    std::fs::write(&vtu, without).unwrap();
    no(1, &["a", "--along", line, "--case", "a.toml"], "no 'U'");
}

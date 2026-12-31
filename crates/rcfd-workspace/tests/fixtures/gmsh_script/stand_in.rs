//! A stand-in for Gmsh (F-1572, ADR 1758). It writes the mesh of `duct.geo` for the numbers `s` and `top` that it is
//! given. Beside itself it adds each start to `calls` and may find `mode` and `version`.

use std::collections::BTreeMap;
use std::f64::consts::FRAC_PI_4;
use std::fmt::Write as _;
use std::io::Write as _;

const NC: usize = 6;
const NR: usize = 5;
const NZ: usize = 21;
const CORE: f64 = 0.5;

fn main() {
    let at = std::env::current_exe().unwrap().parent().unwrap().to_path_buf();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(at.join("calls"))
        .unwrap();
    f.write_all(format!("{}\n", args.join("\u{1f}")).as_bytes()).unwrap();
    let read = |name: &str, other: &str| std::fs::read_to_string(at.join(name)).unwrap_or(other.to_string());
    if args == ["-version"] {
        println!("{}", read("version", "4.15.2"));
        return;
    }
    assert!(std::fs::read_to_string("in.geo").unwrap().contains("DefineConstant"));
    let number = |name: &str, other: f64| {
        let at = args.windows(3).find(|w| w[0] == "-setnumber" && w[1] == name);
        at.map_or(other, |w| w[2].parse().unwrap())
    };
    let s = number("s", 1.0);
    if s > number("top", 10.0) {
        eprintln!("Error   : no shape for s = {s}");
        return;
    }
    std::fs::write("out.msh", duct(s, &read("mode", "good"))).unwrap();
}

/// Points of one section: the core by rows, then the rings.
fn section(s: f64) -> Vec<[f64; 2]> {
    let t = |i: usize| (FRAC_PI_4 * (2.0 * i as f64 / NC as f64 - 1.0)).tan();
    let mut p = Vec::new();
    for j in 0..=NC {
        for i in 0..=NC {
            let c = CORE * 0.5f64.sqrt();
            p.push([c * t(i) * s, c * t(j) / s]);
        }
    }
    for k in 1..=NR {
        let w = k as f64 / NR as f64;
        for &q in &around() {
            let on = p[q];
            let r = (on[0] / s).hypot(on[1] * s);
            let (x, y) = (on[0] / r, on[1] / r);
            p.push([on[0] + w * (x - on[0]), on[1] + w * (y - on[1])]);
        }
    }
    p
}

/// The points around the core, counter-clockwise.
fn around() -> Vec<usize> {
    let at = |i: usize, j: usize| j * (NC + 1) + i;
    (0..NC)
        .map(|i| at(i, 0))
        .chain((0..NC).map(|j| at(NC, j)))
        .chain((0..NC).map(|i| at(NC - i, NC)))
        .chain((0..NC).map(|j| at(0, NC - j)))
        .collect()
}

fn duct(s: f64, mode: &str) -> String {
    let flat = section(s);
    let (m, ring) = (flat.len(), around());
    let at = |k: usize, q: usize| match k {
        0 => ring[q % ring.len()],
        k => (NC + 1) * (NC + 1) + (k - 1) * ring.len() + q % ring.len(),
    };
    let mut quads: Vec<[usize; 4]> = Vec::new();
    for j in 0..NC {
        for i in 0..NC {
            let q = j * (NC + 1) + i;
            quads.push([q, q + 1, q + NC + 2, q + NC + 1]);
        }
    }
    for k in 0..NR {
        for q in 0..ring.len() {
            quads.push([at(k, q), at(k + 1, q), at(k + 1, q + 1), at(k, q + 1)]);
        }
    }
    let up = |q: [usize; 4], z: usize| q.map(|p| 1 + p + z * m);
    // elements by entity: the dimension, the tag, the type of Gmsh
    let mut blocks: BTreeMap<(usize, usize, usize), Vec<Vec<usize>>> = BTreeMap::new();
    for &q in &quads {
        blocks.entry((2, 1, 3)).or_default().push(up(q, 0).to_vec());
        blocks.entry((2, 2, 3)).or_default().push(up(q, NZ).to_vec());
    }
    for z in 0..NZ {
        for q in 0..ring.len() {
            let (a, b) = (1 + at(NR, q) + z * m, 1 + at(NR, q + 1) + z * m);
            blocks.entry((2, 3, 3)).or_default().push(vec![a, b, b + m, a + m]);
        }
        for &q in &quads {
            if mode != "no volume" {
                let hex = [up(q, z), up(q, z + 1)].concat();
                blocks.entry((3, 1, 5)).or_default().push(hex);
            }
        }
    }
    let mut o = String::from("$MeshFormat\n4.1 0 8\n$EndMeshFormat\n$PhysicalNames\n4\n");
    o += "2 1 \"inlet\"\n2 2 \"outlet\"\n2 3 \"wall\"\n3 4 \"fluid\"\n$EndPhysicalNames\n$Entities\n0 0 3 1\n";
    for tag in 1..=3 {
        match mode {
            "no name" if tag == 3 => writeln!(o, "{tag} -9 -9 -9 9 9 9 0 0").unwrap(),
            _ => writeln!(o, "{tag} -9 -9 -9 9 9 9 1 {tag} 0").unwrap(),
        }
    }
    o += "1 -9 -9 -9 9 9 9 1 4 3 1 2 3\n$EndEntities\n$Nodes\n";
    let n = m * (NZ + 1);
    writeln!(o, "1 {n} 1 {n}\n3 1 0 {n}").unwrap();
    for i in 1..=n {
        writeln!(o, "{i}").unwrap();
    }
    for z in 0..=NZ {
        for [x, y] in &flat {
            writeln!(o, "{x} {y} {}", 6.0 * z as f64 / NZ as f64).unwrap();
        }
    }
    let all: usize = blocks.values().map(Vec::len).sum();
    writeln!(o, "$EndNodes\n$Elements\n{} {all} 1 {all}", blocks.len()).unwrap();
    let mut e = 0;
    for ((dim, tag, kind), list) in &blocks {
        writeln!(o, "{dim} {tag} {kind} {}", list.len()).unwrap();
        for nodes in list {
            e += 1;
            let nodes: Vec<String> = nodes.iter().map(usize::to_string).collect();
            writeln!(o, "{e} {}", nodes.join(" ")).unwrap();
        }
    }
    o + "$EndElements\n"
}

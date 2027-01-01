//! The rings of this folder with 4-node tetrahedra.

use crate::curved_ring::msh;
use std::collections::BTreeMap;

/// The file `text` of 10-node tetrahedra with the corners of the cells alone.
pub fn corners(text: &str) -> String {
    let part = |from: &str, to: &str| -> Vec<&str> {
        let rest = text.split_once(from).unwrap().1.split_once(to).unwrap().0;
        rest.trim().lines().skip(1).collect()
    };
    let names: Vec<String> = (part("$PhysicalNames", "$End").iter()).map(|s| s.to_string()).collect();
    let all: Vec<[f64; 3]> = (part("$Nodes", "$End").iter())
        .map(|l| {
            let v: Vec<f64> = l.split_whitespace().skip(1).map(|x| x.parse().unwrap()).collect();
            [v[0], v[1], v[2]]
        })
        .collect();
    let (mut points, mut new) = (Vec::new(), BTreeMap::new());
    let elements: Vec<String> = (part("$Elements", "$End").iter())
        .map(|l| {
            let v: Vec<usize> = l.split_whitespace().skip(1).map(|x| x.parse().unwrap()).collect();
            let (kind, n) = if v[0] == 11 { (4, 4) } else { (2, 3) };
            let nodes = v[4..4 + n].iter().map(|old| {
                let tag = *new.entry(*old).or_insert_with(|| {
                    points.push(all[old - 1]);
                    points.len()
                });
                format!(" {tag}")
            });
            format!("{kind} 2 {} {}{}", v[2], v[3], nodes.collect::<String>())
        })
        .collect();
    msh(&names, &points, &elements)
}

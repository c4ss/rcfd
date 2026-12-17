//! Axisymmetric poppet valve in a pipe and cylinder, revolved into a sector (candidate E3 of ADR 1220, ADR 1223).
//!
//! The meridional half-plane is cut by the radii `r_axis < r_stem < r_port < r_valve < r_cyl` and the levels
//! `z = -l_cyl, -(lift + t_head), -lift, 0, l_in` into 4 x 4 blocks; the fluid blocks are meshed by uniform rectangles and
//! the base is revolved about the z axis by [`crate::sweep::sweep`]. The region `r < r_axis` below the head is left out (the
//! sweep refuses a base on the axis), its boundary is the patch `axis`. Patches: `inlet`, `outlet`, `valve`, `seat`,
//! `stem`, `walls`, `axis`, and for a sector `theta_min` / `theta_max`, a rotationally cyclic pair.

use crate::gen::Grading;
use crate::mesh::{Mesh, PatchKind};
use crate::sweep::{sweep, BaseMesh, EdgeGroup, Path, SweepSpec};
use rcfd_core::{Error, Result};
use std::collections::HashMap;

/// Inputs of [`valve_axisym`] (SI units).
#[derive(Debug, Clone, PartialEq)]
pub struct ValveAxisym {
    /// Radius of the core left out below the head.
    pub r_axis: f64,
    /// Stem radius.
    pub r_stem: f64,
    /// Inlet pipe radius (inner seat radius).
    pub r_port: f64,
    /// Valve head radius (outer seat radius).
    pub r_valve: f64,
    /// Cylinder radius.
    pub r_cyl: f64,
    /// Inlet pipe length above the head plane z = 0.
    pub l_in: f64,
    /// Valve head thickness.
    pub t_head: f64,
    /// Cylinder length below the head plane.
    pub l_cyl: f64,
    /// Valve lift (gap between the seat plane and the head top), `0 < lift < l_cyl - t_head`.
    pub lift: f64,
    /// Sector angle in radians, `0 < angle <= 2 pi` (`2 pi` closes the revolution, no cyclic pair).
    pub angle: f64,
    /// Cells around.
    pub n_theta: usize,
    /// Radial cells between successive radii.
    pub nr: [usize; 4],
    /// Axial cells: below the head, head thickness, gap, pipe.
    pub nz: [usize; 4],
}

fn bad<T>(msg: String) -> Result<T> {
    Err(Error::Mesh(format!("valve_axisym: {msg}")))
}

// fluid blocks [bz][br]: bz 0 below the head, 1 head, 2 gap, 3 pipe; br 0 axis..stem, 1 stem..port, 2 port..valve, 3 valve..cyl
const FLUID: [[bool; 4]; 4] = [
    [true, true, true, true],
    [false, false, false, true],
    [false, true, true, true],
    [false, true, false, false],
];

/// Build the revolved valve mesh (see the module documentation).
pub fn valve_axisym(v: &ValveAxisym) -> Result<Mesh> {
    let r = [v.r_axis, v.r_stem, v.r_port, v.r_valve, v.r_cyl];
    if !r.iter().all(|x| x.is_finite()) || !(r[0] > 0.0 && r.windows(2).all(|w| w[0] < w[1])) {
        return bad(format!(
            "radii must be finite with 0 < r_axis < r_stem < r_port < r_valve < r_cyl, got {r:?}"
        ));
    }
    for (name, x) in [("l_in", v.l_in), ("t_head", v.t_head), ("l_cyl", v.l_cyl)] {
        if !(x.is_finite() && x > 0.0) {
            return bad(format!("{name} must be finite and positive, got {x}"));
        }
    }
    let lift_max = v.l_cyl - v.t_head;
    if !(v.lift.is_finite() && v.lift > 0.0 && v.lift < lift_max) {
        return bad(format!(
            "lift {} is outside the valid range 0 < lift < l_cyl - t_head = {lift_max}",
            v.lift
        ));
    }
    let two_pi = 2.0 * std::f64::consts::PI;
    if !(v.angle > 0.0 && v.angle <= two_pi) {
        return bad(format!("angle {} must lie in (0, 2 pi]", v.angle));
    }
    if v.n_theta < 1 || v.nr.contains(&0) || v.nz.contains(&0) {
        return bad(format!(
            "n_theta, nr and nz must be >= 1, got n_theta {}, nr {:?}, nz {:?}",
            v.n_theta, v.nr, v.nz
        ));
    }
    let z = [-v.l_cyl, -(v.lift + v.t_head), -v.lift, 0.0, v.l_in];
    // grid lines of a uniform subdivision of each band, the band ends taken exactly
    let lines = |lv: &[f64; 5], n: &[usize; 4]| -> Vec<f64> {
        let mut out = vec![lv[0]];
        for b in 0..4 {
            for i in 1..=n[b] {
                out.push(if i == n[b] {
                    lv[b + 1]
                } else {
                    lv[b] + (lv[b + 1] - lv[b]) * i as f64 / n[b] as f64
                });
            }
        }
        out
    };
    let (rs, zs) = (lines(&r, &v.nr), lines(&z, &v.nz));
    let block = |n: &[usize; 4], i: usize| -> usize {
        let mut acc = 0;
        for (b, &k) in n.iter().enumerate() {
            acc += k;
            if i < acc {
                return b;
            }
        }
        unreachable!("cell index beyond the grid")
    };
    let (nri, nzi) = (rs.len() - 1, zs.len() - 1);
    let fluid = |i: isize, j: isize| -> Option<bool> {
        if i < 0 || j < 0 || i as usize >= nri || j as usize >= nzi {
            None
        } else {
            Some(FLUID[block(&v.nz, j as usize)][block(&v.nr, i as usize)])
        }
    };
    let mut id: HashMap<(usize, usize), usize> = HashMap::new();
    let mut points = Vec::new();
    let mut pid = |i: usize, j: usize| -> usize {
        *id.entry((i, j)).or_insert_with(|| {
            points.push([rs[i], 0.0, zs[j]]);
            points.len() - 1
        })
    };
    let names = ["inlet", "outlet", "valve", "seat", "stem", "walls", "axis"];
    let mut edges: Vec<Vec<[usize; 2]>> = vec![Vec::new(); names.len()];
    let gi = |n: &str| names.iter().position(|x| *x == n).expect("patch name");
    let mut quads = Vec::new();
    for j in 0..nzi {
        for i in 0..nri {
            if fluid(i as isize, j as isize) != Some(true) {
                continue;
            }
            let (bz, br) = (block(&v.nz, j), block(&v.nr, i));
            quads.push([pid(i, j), pid(i + 1, j), pid(i + 1, j + 1), pid(i, j + 1)]);
            // sides: bottom, right, top, left as (neighbour offset, edge)
            let sides = [
                ((0, -1), [pid(i, j), pid(i + 1, j)]),
                ((1, 0), [pid(i + 1, j), pid(i + 1, j + 1)]),
                ((0, 1), [pid(i, j + 1), pid(i + 1, j + 1)]),
                ((-1, 0), [pid(i, j), pid(i, j + 1)]),
            ];
            for ((di, dj), e) in sides {
                let name = match fluid(i as isize + di, j as isize + dj) {
                    Some(true) => continue,
                    None => match (di, dj) {
                        (0, 1) => "inlet",
                        (0, -1) => "outlet",
                        (-1, 0) => "axis",
                        _ => "walls",
                    },
                    Some(false) => {
                        let (nbz, nbr) = (
                            block(&v.nz, (j as isize + dj) as usize),
                            block(&v.nr, (i as isize + di) as usize),
                        );
                        if nbz == 1 {
                            "valve"
                        } else if nbr == 0 {
                            "stem"
                        } else if bz == 2 && br == 2 && dj == 1 {
                            "seat"
                        } else {
                            "walls"
                        }
                    }
                };
                edges[gi(name)].push(e);
            }
        }
    }
    let kind = |n: &str| match n {
        "inlet" => PatchKind::Inlet,
        "outlet" => PatchKind::Outlet,
        "axis" => PatchKind::Symmetry,
        _ => PatchKind::Wall,
    };
    let groups = names
        .iter()
        .zip(edges)
        .map(|(n, e)| EdgeGroup {
            name: (*n).into(),
            kind: kind(n),
            edges: e,
        })
        .collect();
    let base = BaseMesh { points, quads, groups };
    let mut m = sweep(
        &base,
        &SweepSpec {
            path: Path::Revolve {
                origin: [0.0; 3],
                axis: [0.0, 0.0, 1.0],
                angle: v.angle,
            },
            layers: v.n_theta,
            grading: Grading::Uniform,
            bottom: "theta_min".into(),
            top: "theta_max".into(),
        },
    )?;
    if v.angle < two_pi - 1e-12 {
        m.set_periodic_rotation("theta_min", "theta_max", [0.0; 3], [0.0, 0.0, 1.0], v.angle)?;
    }
    Ok(m)
}

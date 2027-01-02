//! F-1827 (ADR 1883): how the first side of a contact moved against the second: the movement at each contactor point against the
//! material that lies opposite in the undeformed model, and the rigid motion that is nearest to it.

use super::*;
use std::collections::BTreeSet;

/// Below this part of `(T/2)^3` the determinant of the matrix of the turn, whose trace is `T`, gives no turn (D4): a strip
/// about a thousand times longer than wide.
const NO_TURN: f64 = 1e-6;

/// The rigid motion nearest to a movement, by least squares over the area (D2).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct RigidMotion {
    /// The shift of [`Sides::centre`], m.
    pub shift: Vec3,
    /// The small turn about the centre, rad; `None` where the points do not determine it.
    pub turn: Option<Vec3>,
    /// The rms by area of the movement that the motion makes at the points, m.
    pub moved: f64,
    /// The rms by area of what it leaves, m.
    pub rest: f64,
}

/// A contactor point with a place opposite.
#[derive(Debug, Clone)]
struct Point {
    /// Its place among the entries of the pair.
    entry: usize,
    area: f64,
    /// Where it lies and where the place opposite does.
    at: [Vec3; 2],
    /// The first equation of each node that carries it, or the place opposite, with its share.
    carried: [Vec<(usize, f64)>; 2],
    /// The unit normal opposite.
    normal: Vec3,
    /// The node with the largest share of it.
    node: usize,
}

/// The two sides of a pair in the undeformed model.
#[derive(Debug, Clone)]
pub struct Sides {
    points: Vec<Point>,
    entries: usize,
    /// The number of unknowns.
    unknowns: usize,
    centre: Vec3,
    area: f64,
}

/// The mean of `of` by the weights of `w`, whose sum is `all`.
fn mean(w: impl Iterator<Item = (f64, Vec3)>, all: f64) -> Vec3 {
    let sum = w.fold([0.0; 3], |s, (w, x)| std::array::from_fn(|c| s[c] + w * x[c]));
    sum.map(|s| s / all)
}

/// The motion nearest to the movement `d` of the points with the weights and places `x`, whose centre is `centre`.
fn nearest(x: &[(f64, Vec3)], centre: Vec3, d: &[Vec3]) -> RigidMotion {
    let all: f64 = x.iter().map(|p| p.0).sum();
    if x.is_empty() || all <= 0.0 {
        return RigidMotion::default();
    }
    let arm = |p: &(f64, Vec3)| sub(p.1, centre);
    let shift = mean(x.iter().zip(d).map(|(p, d)| (p.0, *d)), all);
    let right = mean(x.iter().zip(d).map(|(p, d)| (p.0, cross(arm(p), sub(*d, shift)))), all);
    let row = |i: usize| {
        let of = |p: &(f64, Vec3)| {
            let r = arm(p);
            let square = dot(r, r);
            std::array::from_fn(|j| f64::from(u8::from(i == j)) * square - r[i] * r[j])
        };
        mean(x.iter().map(|p| (p.0, of(p))), all)
    };
    let m: [Vec3; 3] = std::array::from_fn(row);
    let others = [cross(m[1], m[2]), cross(m[2], m[0]), cross(m[0], m[1])];
    let (determinant, half) = (dot(m[0], others[0]), 0.5 * (m[0][0] + m[1][1] + m[2][2]));
    // a single point has nothing but rounding here
    let size = x.iter().map(|p| dot(p.1, p.1)).fold(0.0, f64::max);
    let known = half > 1e-20 * size && determinant > NO_TURN * half.powi(3);
    let turn: Option<Vec3> =
        known.then(|| std::array::from_fn(|c| (0..3).map(|i| right[i] * others[i][c]).sum::<f64>() / determinant));
    let (mut moved, mut rest) = (0.0, 0.0);
    for (p, d) in x.iter().zip(d) {
        let by = add(shift, turn.map_or([0.0; 3], |t| cross(t, arm(p))));
        let left = sub(*d, by);
        moved += p.0 * dot(by, by);
        rest += p.0 * dot(left, left);
    }
    RigidMotion {
        shift,
        turn,
        moved: (moved / all).sqrt(),
        rest: (rest / all).sqrt(),
    }
}

impl ContactSet {
    /// The sides of each pair, with the faces opposite of the undeformed model (D1).
    pub fn sides(&self) -> Result<Vec<Sides>> {
        let all = self.evaluate_all(&vec![0.0; self.dofs.n_equations()])?;
        Ok(self.pairs.iter().zip(&all).map(|(p, e)| self.sides_of(p, e)).collect())
    }

    fn sides_of(&self, pair: &PairData, states: &[Eval]) -> Sides {
        let own: BTreeSet<usize> = match &pair.points {
            Some(points) => points.iter().flat_map(|p| p.nodes.iter().copied()).collect(),
            None => pair.nodes.iter().copied().collect(),
        };
        let point = |(entry, state): (usize, &Eval)| {
            let kin = state.kin.as_ref()?;
            // the gradient of the gap is the normal times the share of each node, as in `along`
            let square = dot(kin.normal, kin.normal);
            let mut shares: [Vec<(usize, f64)>; 2] = [Vec::new(), Vec::new()];
            for (&v, g) in kin.nodes.iter().zip(kin.grad.chunks_exact(3)) {
                let share = dot([g[0], g[1], g[2]], kin.normal) / square;
                shares[usize::from(!own.contains(&v))].push((v, share));
            }
            for side in &mut shares {
                let sum: f64 = side.iter().map(|s| s.1).sum();
                side.iter_mut().for_each(|s| s.1 /= sum);
            }
            let node = shares[0].iter().max_by(|a, b| a.1.total_cmp(&b.1))?.0;
            let place = |side: &Vec<(usize, f64)>| mean(side.iter().map(|&(v, s)| (s, self.reference[v])), 1.0);
            let first = place(&shares[0]);
            let at = [first, if shares[1].is_empty() { first } else { place(&shares[1]) }];
            let equation = |(v, s): (usize, f64)| (self.dofs.equation(v, 0).expect("checked node"), s);
            Some(Point {
                entry,
                area: pair.areas[entry],
                at,
                carried: shares.map(|side| side.into_iter().map(equation).collect()),
                normal: kin.normal.map(|n| n / square.sqrt()),
                node,
            })
        };
        let points: Vec<Point> = states.iter().enumerate().filter_map(point).collect();
        let area: f64 = points.iter().map(|p| p.area).sum();
        let centre = if area > 0.0 {
            mean(points.iter().map(|p| (p.area, p.at[0])), area)
        } else {
            [0.0; 3]
        };
        Sides {
            points,
            entries: states.len(),
            unknowns: self.dofs.n_equations(),
            centre,
            area,
        }
    }
}

impl Sides {
    /// The centre of the points by area, about which the turn is.
    pub fn centre(&self) -> Vec3 {
        self.centre
    }

    /// The area of the points, m^2.
    pub fn area(&self) -> f64 {
        self.area
    }

    /// The points with a place opposite.
    pub fn points(&self) -> usize {
        self.points.len()
    }

    /// Those without one, which are left out.
    pub fn left_out(&self) -> usize {
        self.entries - self.points.len()
    }

    /// The movement of each point of the first side against the place opposite at the displacement `u`, less what the turn of
    /// the second side as a whole adds over the gap between them (D1).
    pub fn movement(&self, u: &[f64]) -> Result<Vec<Vec3>> {
        if u.len() != self.unknowns {
            return Err(FemError::FieldLength {
                key: "displacement",
                expected: self.unknowns,
                found: u.len(),
            });
        }
        let of = |side: &[(usize, f64)]| mean(side.iter().map(|&(e, s)| (s, [u[e], u[e + 1], u[e + 2]])), 1.0);
        let second: Vec<Vec3> = self.points.iter().map(|p| of(&p.carried[1])).collect();
        let places: Vec<(f64, Vec3)> = self.points.iter().map(|p| (p.area, p.at[1])).collect();
        let centre = mean(places.iter().copied(), if self.area > 0.0 { self.area } else { 1.0 });
        let turn = nearest(&places, centre, &second).turn.unwrap_or_default();
        let one = |(p, b): (&Point, &Vec3)| {
            let over = cross(turn, sub(p.at[0], p.at[1]));
            sub(sub(of(&p.carried[0]), *b), over)
        };
        Ok(self.points.iter().zip(&second).map(one).collect())
    }

    /// The rigid motion nearest to `movement`, or to the difference of two.
    pub fn motion(&self, movement: &[Vec3]) -> RigidMotion {
        let places: Vec<(f64, Vec3)> = self.points.iter().map(|p| (p.area, p.at[0])).collect();
        nearest(&places, self.centre, movement)
    }

    /// The largest part of `movement` along the surface at a point that is `closed`, with the node nearest to it (D7). `closed`
    /// has one value for each entry of the pair.
    pub fn slip(&self, movement: &[Vec3], closed: &[bool]) -> Option<(f64, usize)> {
        let along = |(p, d): (&Point, &Vec3)| {
            let across = dot(*d, p.normal);
            let slip = norm(std::array::from_fn(|c| d[c] - across * p.normal[c]));
            (slip, p.node)
        };
        let closed = self
            .points
            .iter()
            .zip(movement)
            .filter(|(p, _)| closed.get(p.entry) == Some(&true));
        closed.map(along).reduce(|a, b| if b.0 > a.0 { b } else { a })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::builders::hex_box;
    use crate::tie::assemble_parts;
    use crate::SolidMesh;
    use std::f64::consts::TAU;

    const SKEW: Vec3 = [0.6, -0.48, 0.64];

    /// A ring of `cells` cells round `arc` between two radii, one cell thick and two long, with the surface `fit` at the radius
    /// `at`.
    fn ring(cells: usize, arc: f64, radii: [f64; 2], at: f64) -> SolidMesh {
        let flat = hex_box([radii[0], 0.0, 0.3], [radii[1] - radii[0], arc, 0.5], [1, cells, 2]).unwrap();
        let bend = |x: &Vec3| [x[0] * x[1].cos(), x[0] * x[1].sin(), x[2]];
        let mut mesh = SolidMesh::new(flat.nodes().iter().map(bend).collect()).unwrap();
        for b in flat.blocks() {
            mesh.add_block(b.kind(), b.connectivity().to_vec()).unwrap();
        }
        let set = if at == radii[0] { "xmin" } else { "xmax" };
        mesh.add_surface_set("fit", flat.surface_set(set).unwrap().to_vec())
            .unwrap();
        mesh
    }

    /// A ring of the radius 1 in a hole that is wider by `gap`, with other cells; the mesh, whether a node is of the ring, and
    /// the sides.
    fn ring_in_hole(arc: f64, gap: f64) -> (SolidModel, usize, Sides) {
        let cells = |n: f64| (n * arc / TAU).round() as usize;
        let parts = [
            ("ring", ring(cells(36.0), arc, [0.8, 1.0], 1.0)),
            ("hole", ring(cells(28.0), arc, [1.0 + gap, 1.3], 1.0 + gap)),
        ];
        let own = parts[0].1.nodes().len();
        let parts: Vec<(&str, &SolidMesh)> = parts.iter().map(|(n, m)| (*n, m)).collect();
        let model = SolidModel::new(assemble_parts(&parts).unwrap());
        let pair = ContactPair::new("ring.fit", Target::Surface("hole.fit".into()), 1e12);
        let options = ContactOptions::new(1, 1e-9).search_distance(0.3);
        let sides = ContactSet::new(&model, &[pair], &options).unwrap().sides().unwrap();
        (model, own, sides.into_iter().next().unwrap())
    }

    fn rigid(shift: Vec3, turn: Vec3) -> impl Fn(Vec3) -> Vec3 {
        move |x| add(shift, cross(turn, x))
    }

    /// The displacement `first` of the nodes before `own` and `second` of the others.
    fn field(model: &SolidModel, own: usize, first: impl Fn(Vec3) -> Vec3, second: impl Fn(Vec3) -> Vec3) -> Vec<f64> {
        let nodes = model.mesh().nodes().iter().enumerate();
        nodes
            .flat_map(|(n, &x)| if n < own { first(x) } else { second(x) })
            .collect()
    }

    fn off(a: Vec3, b: Vec3) -> f64 {
        norm(sub(a, b))
    }

    /// Check A of ADR 1883: a ring in a hole that is shifted and turned by a known motion against the hole.
    #[test]
    fn a_a_ring_shifted_and_turned_in_its_hole() {
        let (model, own, sides) = ring_in_hole(TAU, 0.02);
        assert!(sides.points() > 0 && sides.left_out() == 0);
        let (shift, turn) = ([3e-5, -1e-5, 2e-5], SKEW.map(|c| 4e-5 * c));
        let (s2, t2) = ([-7e-5, 1e-5, 4e-5], [2e-5, 3e-5, -1e-5]);
        let u = field(&model, own, rigid(add(shift, s2), add(turn, t2)), rigid(s2, t2));
        let m = sides.motion(&sides.movement(&u).unwrap());
        let largest = u.iter().fold(0.0f64, |a, b| a.max(b.abs()));
        let at_centre = add(shift, cross(turn, sides.centre()));
        let errors = [off(m.shift, at_centre), off(m.turn.unwrap(), turn), m.rest];
        println!("A: {errors:?} against {largest:e} (limit 1e-10 of it)");
        assert!(errors.iter().all(|e| *e <= 1e-10 * largest), "A: {m:?}");
    }

    /// Check B: both bodies turn and shift together, with a gap between them.
    #[test]
    fn b_both_together_is_no_movement() {
        let (model, own, sides) = ring_in_hole(TAU, 0.1);
        let both = || rigid([1e-5, 2e-5, -3e-5], SKEW.map(|c| 5e-4 * c));
        let u = field(&model, own, both(), both());
        let m = sides.motion(&sides.movement(&u).unwrap());
        let largest = u.iter().fold(0.0f64, |a, b| a.max(b.abs()));
        println!("B: {m:?} against {largest:e} (limit 1e-10 of it)");
        for e in [norm(m.shift), norm(m.turn.unwrap()), m.rest] {
            assert!(e <= 1e-10 * largest, "B: {m:?}");
        }
    }

    /// Check C: a ring that swells does not move; a quarter of one seems to, along the middle of its arc.
    #[test]
    fn c_a_swelling_is_what_is_left() {
        let by = 1e-5;
        let swell = |x: Vec3| {
            let r = x[0].hypot(x[1]);
            [by * x[0] / r, by * x[1] / r, 0.0]
        };
        let (model, own, sides) = ring_in_hole(TAU, 0.02);
        let u = field(&model, own, swell, |_| [0.0; 3]);
        let m = sides.motion(&sides.movement(&u).unwrap());
        println!("C: {m:?}, swelling {by:e} (limit 1e-10 of it)");
        for e in [norm(m.shift), norm(m.turn.unwrap()), (m.rest - by).abs()] {
            assert!(e <= 1e-10 * by, "C: {m:?}");
        }
        let (model, own, sides) = ring_in_hole(0.25 * TAU, 0.02);
        let u = field(&model, own, swell, |_| [0.0; 3]);
        let m = sides.motion(&sides.movement(&u).unwrap());
        let share = norm(m.shift) / by;
        println!("C: a quarter seems to shift by {share} of the swelling (0.900, limit 2 %)");
        assert!((share / 0.9003 - 1.0).abs() <= 0.02);
        assert!((m.shift[0] - m.shift[1]).abs() <= 1e-10 * by);
    }

    /// The best motion of a box of 20-node cells on a rigid plane, whose cells have the edges `x` and the width `wide`.
    fn on_plane(x: &[f64], wide: f64, move_by: impl Fn(Vec3) -> Vec3) -> RigidMotion {
        let boxes: Vec<SolidMesh> = x
            .windows(2)
            .map(|e| hex_box([e[0], 0.0, 0.0], [e[1] - e[0], wide, 1.0], [1, 1, 1]).unwrap())
            .collect();
        let names: Vec<String> = (0..boxes.len()).map(|k| format!("b{k}")).collect();
        let parts: Vec<(&str, &SolidMesh)> = names.iter().map(String::as_str).zip(&boxes).collect();
        let eight = assemble_parts(&parts).unwrap();
        let mut mesh = crate::hex20::upgrade_to_hex20(&eight).unwrap().0;
        let faces = names
            .iter()
            .flat_map(|n| eight.surface_set(&format!("{n}.zmin")).unwrap().to_vec());
        mesh.add_surface_set("foot", faces.collect()).unwrap();
        let model = SolidModel::new(mesh);
        let plane = Target::RigidPlane {
            point: [0.0; 3],
            normal: [0.0, 0.0, 1.0],
        };
        let set = ContactSet::new(
            &model,
            &[ContactPair::new("foot", plane, 1e12)],
            &ContactOptions::new(1, 1e-9),
        );
        let sides = set.unwrap().sides().unwrap().remove(0);
        let u = field(&model, usize::MAX, move_by, |_| [0.0; 3]);
        sides.motion(&sides.movement(&u).unwrap())
    }

    /// Check D: cells of different size, and a movement by the square of x; the integrals over x from 0 to 2 are by hand.
    #[test]
    fn d_a_fine_patch_counts_by_its_area() {
        let edges = [0.0, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0, 2.0];
        let m = on_plane(&edges, 1.0, |x| [0.0, 0.0, x[0] * x[0]]);
        println!("D: {m:?} against the shift 4/3 and the turn -2 about y (limit 1e-10)");
        assert!(off(m.shift, [0.0, 0.0, 4.0 / 3.0]) <= 1e-10 * 4.0 / 3.0);
        assert!(off(m.turn.unwrap(), [0.0, -2.0, 0.0]) <= 1e-10 * 2.0);
    }

    /// Check E: points on a line and a narrow strip give no turn.
    #[test]
    fn e_a_line_gives_no_turn() {
        let by = |x: Vec3| [0.0, 0.0, 1.0 + x[0]];
        let (narrow, wide) = (on_plane(&[0.0, 2000.0], 1.0, by), on_plane(&[0.0, 100.0], 1.0, by));
        println!("E: {narrow:?}, {wide:?}");
        assert!(narrow.turn.is_none() && off(narrow.shift, [0.0, 0.0, 1001.0]) <= 1e-7);
        assert!(off(wide.turn.unwrap(), [0.0, -1.0, 0.0]) <= 1e-9);
        let line: Vec<(f64, Vec3)> = (0..5).map(|k| (1.0, [f64::from(k), 2.0, 3.0])).collect();
        let d: Vec<Vec3> = line.iter().map(|p| by(p.1)).collect();
        let m = nearest(&line, [2.0, 2.0, 3.0], &d);
        assert!(m.turn.is_none() && off(m.shift, [0.0, 0.0, 3.0]) <= 1e-12);
        let point = nearest(&line[1..2], line[1].1, &d[1..2]);
        assert!(point.turn.is_none() && point.rest == 0.0);
    }
}

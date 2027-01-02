//! The sharp shapes of ADR 1844 as surface files, for the tests of wall layers (F-1788, F-1833).

use rcfd_project::Project;
use rcfd_workspace::Workspace;
use std::path::PathBuf;

pub type Vec3 = [f64; 3];

pub fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub fn scale(a: Vec3, x: f64) -> Vec3 {
    a.map(|y| x * y)
}

pub fn dot(a: Vec3, b: Vec3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub fn norm(a: Vec3) -> f64 {
    dot(a, a).sqrt()
}

pub const FIRST: f64 = 0.004;
pub const COUNT: usize = 6;
/// Length of the sides of a fold.
pub const SIDE: f64 = 0.35;

pub fn setup(tag: &str) -> (PathBuf, Workspace) {
    let dir = std::env::temp_dir().join(format!("rcfd-f1788-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    Project::create(&dir, tag, "test").unwrap();
    let root = Project::open(&dir).unwrap().root().to_path_buf();
    let ws = Workspace::open(&root).unwrap();
    (root, ws)
}

/// Triangles by group.
pub struct Soup(pub Vec<(&'static str, Vec<[Vec3; 3]>)>);

impl Soup {
    pub fn new(groups: &[&'static str]) -> Soup {
        Soup(groups.iter().map(|g| (*g, Vec::new())).collect())
    }

    /// A triangle of `group` whose normal points to the side of `out`.
    pub fn tri(&mut self, group: &str, [a, b, c]: [Vec3; 3], out: Vec3) {
        let n = cross(sub(b, a), sub(c, a));
        if norm(n) < 1e-12 {
            return;
        }
        let t = if dot(n, out) > 0.0 { [a, b, c] } else { [a, c, b] };
        self.0.iter_mut().find(|g| g.0 == group).unwrap().1.push(t);
    }

    pub fn quad(&mut self, group: &str, [a, b, c, d]: [Vec3; 4], out: Vec3) {
        self.tri(group, [a, b, c], out);
        self.tri(group, [a, c, d], out);
    }

    pub fn stl(&self) -> String {
        let mut s = String::new();
        for (name, tris) in &self.0 {
            s += &format!("solid {name}\n");
            for t in tris {
                s += "facet normal 0 0 0\nouter loop\n";
                for [x, y, z] in t {
                    s += &format!("vertex {x:?} {y:?} {z:?}\n");
                }
                s += "endloop\nendfacet\n";
            }
            s += &format!("endsolid {name}\n");
        }
        s
    }
}

/// A duct of 2 x 1 x 1 whose floor has a fold at x = 1 with the opening `angle` on the side of the flow: a groove below 180
/// degrees, a ridge above. A short one reaches from 0.3 to 0.7 of the width and has upright ends.
pub fn fold(angle: f64, short: bool) -> Soup {
    let half = 0.5 * angle.to_radians();
    let (w, h) = (SIDE * half.sin(), -SIDE * half.cos());
    let mut s = Soup::new(&["inlet", "outlet", "floor", "roof", "left", "right"]);
    let xs = [0.0, 1.0 - w, 1.0, 1.0 + w, 2.0];
    let ys: &[f64] = if short { &[0.0, 0.3, 0.7, 1.0] } else { &[0.0, 1.0] };
    let fold = |j: usize| !short || j == 1;
    for (j, y) in ys.windows(2).enumerate() {
        let (a, b) = (y[0], y[1]);
        for i in 0..4 {
            let z = |i: usize| if i == 2 && fold(j) { h } else { 0.0 };
            let (p, q) = (xs[i], xs[i + 1]);
            let (zp, zq) = (z(i), z(i + 1));
            s.quad(
                "floor",
                [[p, a, zp], [q, a, zq], [q, b, zq], [p, b, zp]],
                [0.0, 0.0, -1.0],
            );
            s.quad(
                "roof",
                [[p, a, 1.0], [q, a, 1.0], [q, b, 1.0], [p, b, 1.0]],
                [0.0, 0.0, 1.0],
            );
        }
        for (x, g, out) in [(0.0, "inlet", -1.0), (2.0, "outlet", 1.0)] {
            s.quad(g, [[x, a, 0.0], [x, b, 0.0], [x, b, 1.0], [x, a, 1.0]], [out, 0.0, 0.0]);
        }
    }
    for i in 0..4 {
        let z = |i: usize| if i == 2 && !short { h } else { 0.0 };
        let (p, q) = (xs[i], xs[i + 1]);
        for (y, g, out) in [(0.0, "left", -1.0), (1.0, "right", 1.0)] {
            s.quad(
                g,
                [[p, y, z(i)], [q, y, z(i + 1)], [q, y, 1.0], [p, y, 1.0]],
                [0.0, out, 0.0],
            );
        }
    }
    if short {
        // the ends; the flow is beside a ridge and inside a groove
        let side = if h > 0.0 { 1.0 } else { -1.0 };
        for (y, out) in [(0.3, side), (0.7, -side)] {
            for x in [1.0 - w, 1.0 + w] {
                s.tri("floor", [[x, y, 0.0], [1.0, y, 0.0], [1.0, y, h]], [0.0, out, 0.0]);
            }
        }
    }
    s
}

/// A box of 2 x 2 x 1; on its floor a cylinder of radius 0.12 and on that a cone that widens to 0.3, with a flat top. Its rim
/// has the angle `body`.
pub fn cone(body: f64) -> Soup {
    const N: usize = 24;
    const TURN: f64 = std::f64::consts::TAU / N as f64;
    let top = 0.3 + 0.18 * body.to_radians().tan();
    let mut s = Soup::new(&["floor", "roof", "east", "north", "west", "south"]);
    let p = |r: f64, k: usize, z: f64| {
        let a = (k % N) as f64 * TURN;
        [r * a.cos(), r * a.sin(), z]
    };
    // on the sides of the box, in the same direction
    let far = |k: usize, z: f64| {
        let [x, y, _] = p(1.0, k, z);
        let m = x.abs().max(y.abs());
        let end = |v: f64| if v.abs() > m - 1e-9 { v.signum() } else { v / m };
        [end(x), end(y), z]
    };
    for k in 0..N {
        let a = (k as f64 + 0.5) * TURN;
        let (away, back) = ([a.cos(), a.sin(), 0.0], [-a.cos(), -a.sin(), 0.0]);
        let ring = |r: f64, z: f64, q: f64, y: f64| [p(r, k, z), p(r, k + 1, z), p(q, k + 1, y), p(q, k, y)];
        let (m, n) = (k, k + 1);
        s.quad("floor", ring(0.12, 0.0, 0.5, 0.0), [0.0, 0.0, -1.0]);
        s.quad(
            "floor",
            [p(0.5, m, 0.0), p(0.5, n, 0.0), far(n, 0.0), far(m, 0.0)],
            [0.0, 0.0, -1.0],
        );
        s.quad("floor", ring(0.12, 0.0, 0.12, 0.3), back);
        s.quad("floor", ring(0.12, 0.3, 0.3, top), [0.0, 0.0, 1.0]);
        s.tri(
            "floor",
            [p(0.3, m, top), p(0.3, n, top), [0.0, 0.0, top]],
            [0.0, 0.0, -1.0],
        );
        // a side from one corner of the box to the next is six steps
        let side = ["east", "north", "west", "south"][(k + 3) / 6 % 4];
        s.quad(side, [far(m, 0.0), far(n, 0.0), far(n, 1.0), far(m, 1.0)], away);
        s.tri("roof", [far(m, 1.0), far(n, 1.0), [0.0, 0.0, 1.0]], [0.0, 0.0, 1.0]);
    }
    s
}

/// The height of the whole stack.
pub const STACK: f64 = 0.0397;

/// A duct of 2 x 1 x 1 whose floor follows `line` in x and z across the whole width; parts of it may be upright.
pub fn profile(line: &[[f64; 2]]) -> Soup {
    let mut s = Soup::new(&["inlet", "outlet", "floor", "roof", "left", "right"]);
    for w in line.windows(2) {
        let ([p, zp], [q, zq]) = (w[0], w[1]);
        let out = [zq - zp, 0.0, p - q];
        s.quad("floor", [[p, 0.0, zp], [q, 0.0, zq], [q, 1.0, zq], [p, 1.0, zp]], out);
        if p == q {
            continue;
        }
        // above the floor of this column, with the points of the upright parts at its two sides
        let up = |x: f64, from: f64| {
            let at = line.iter().filter(|a| a[0] == x && a[1] >= from).map(|a| a[1]);
            let mut z: Vec<f64> = at.chain([1.0]).collect();
            z.sort_by(f64::total_cmp);
            z
        };
        let (l, r) = (up(p, zp), up(q, zq));
        for (y, g, out) in [(0.0, "left", -1.0), (1.0, "right", 1.0)] {
            let (mut i, mut j) = (0, 0);
            while i + 1 < l.len() || j + 1 < r.len() {
                let (a, b) = ([p, y, l[i]], [q, y, r[j]]);
                if j + 1 == r.len() || (i + 1 < l.len() && l[i + 1] <= r[j + 1]) {
                    i += 1;
                    s.tri(g, [a, b, [p, y, l[i]]], [0.0, out, 0.0]);
                } else {
                    j += 1;
                    s.tri(g, [a, b, [q, y, r[j]]], [0.0, out, 0.0]);
                }
            }
        }
        s.quad(
            "roof",
            [[p, 0.0, 1.0], [q, 0.0, 1.0], [q, 1.0, 1.0], [p, 1.0, 1.0]],
            [0.0, 0.0, 1.0],
        );
    }
    for (x, g, out) in [(0.0, "inlet", -1.0), (2.0, "outlet", 1.0)] {
        s.quad(
            g,
            [[x, 0.0, 0.0], [x, 1.0, 0.0], [x, 1.0, 1.0], [x, 0.0, 1.0]],
            [out, 0.0, 0.0],
        );
    }
    s
}

/// An upright rib of height `h`, a slot where that is negative, half a stack wide.
pub fn rib(h: f64) -> Soup {
    let (a, b) = (1.0 - 0.25 * STACK, 1.0 + 0.25 * STACK);
    profile(&[[0.0, 0.0], [a, 0.0], [a, h], [b, h], [b, 0.0], [2.0, 0.0]])
}

/// A fold of 90 degrees that reaches 0.2 up or down (`sign`), its edge rounded with half a stack in pieces of 15 degrees.
pub fn rounded(sign: f64) -> Soup {
    let r = 0.5 * STACK;
    let c = 2f64.sqrt() * r;
    // the height of the edge before the rounding
    let edge = 0.2 + c - r;
    let mut line = vec![[0.0, 0.0], [1.0 - edge, 0.0]];
    for k in -3i32..=3 {
        let t = f64::from(15 * k).to_radians();
        line.push([1.0 + r * t.sin(), sign * (edge - c + r * t.cos())]);
    }
    line.extend([[1.0 + edge, 0.0], [2.0, 0.0]]);
    profile(&line)
}

/// A pipe along x with 24 sides and the radius of `line`, [x, radius].
pub fn pipe(line: &[[f64; 2]]) -> Soup {
    const N: usize = 24;
    let turn = std::f64::consts::TAU / N as f64;
    let mut s = Soup::new(&["wall", "inlet", "outlet"]);
    let at = |[x, r]: [f64; 2], k: usize| {
        let a = (k % N) as f64 * turn;
        [x, r * a.cos(), r * a.sin()]
    };
    let (first, last) = (line[0], line[line.len() - 1]);
    for k in 0..N {
        let a = (k as f64 + 0.5) * turn;
        for w in line.windows(2) {
            let (dx, dr) = (w[1][0] - w[0][0], w[1][1] - w[0][1]);
            let ring = [at(w[0], k), at(w[1], k), at(w[1], k + 1), at(w[0], k + 1)];
            s.quad("wall", ring, [-dr, dx * a.cos(), dx * a.sin()]);
        }
        s.tri(
            "inlet",
            [[first[0], 0.0, 0.0], at(first, k), at(first, k + 1)],
            [-1.0, 0.0, 0.0],
        );
        s.tri(
            "outlet",
            [[last[0], 0.0, 0.0], at(last, k), at(last, k + 1)],
            [1.0, 0.0, 0.0],
        );
    }
    s
}

/// A channel 4 long and 1 wide whose height falls from 1 to 0.1.
pub fn closing() -> Soup {
    let mut s = Soup::new(&["wall", "inlet", "outlet", "left", "right"]);
    s.quad(
        "wall",
        [[0.0, 0.0, 0.0], [4.0, 0.0, 0.0], [4.0, 1.0, 0.0], [0.0, 1.0, 0.0]],
        [0.0, 0.0, -1.0],
    );
    s.quad(
        "wall",
        [[0.0, 0.0, 1.0], [4.0, 0.0, 0.1], [4.0, 1.0, 0.1], [0.0, 1.0, 1.0]],
        [0.0, 0.0, 1.0],
    );
    for (x, h, g, out) in [(0.0, 1.0, "inlet", -1.0), (4.0, 0.1, "outlet", 1.0)] {
        s.quad(
            g,
            [[x, 0.0, 0.0], [x, 1.0, 0.0], [x, 1.0, h], [x, 0.0, h]],
            [out, 0.0, 0.0],
        );
    }
    for (y, g, out) in [(0.0, "left", -1.0), (1.0, "right", 1.0)] {
        s.quad(
            g,
            [[0.0, y, 0.0], [4.0, y, 0.0], [4.0, y, 0.1], [0.0, y, 1.0]],
            [0.0, out, 0.0],
        );
    }
    s
}

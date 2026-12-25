//! F-1346 (ADR 1421, amendment 2): the estimate of ADR 1414 made on the cells around the steep faces only. In the suite: the part
//! that is the whole mesh gives the full estimate, and a part keeps the fluxes of its cells (E1a). The measurement is one ignored
//! test, `measure`, steered by the environment: `F1346_LIST` (lines `name<TAB>case file`), `F1346_N` and `F1346_SCORES` (sizes
//! and scores, separated by commas), `F1346_DIAG` (print where the full mode lies).

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_core::vec3;
use rcfd_fv::bc::{Bc, BcCtx, FaceCoeffs, FixedValue, ZeroGradient};
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::simple::{BodyForce, SimpleSettings, SimpleSolver};
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_linalg::eigen_general::general_eigen;
use rcfd_mesh::subset::remove_cells;
use std::sync::Arc;
use std::time::Instant;

/// Least angle of a steep face, degrees.
const STEEP: f64 = 45.0;
/// Rings of face neighbours around a seed.
const RINGS: usize = 2;
/// Vectors.
const M: usize = 28;
/// Name of the patch of the cut.
const CUT: &str = "f1346_cut";

/// One iteration of a solver with everything but velocity and pressure held fixed: an affine map of `(u, p)`.
struct Frozen<'a> {
    s: &'a mut SimpleSolver,
    phi: Vec<f64>,
    lagged: (Vec<f64>, Vec<f64>),
    /// `F(0)`.
    offset: Vec<f64>,
}

impl<'a> Frozen<'a> {
    fn new(s: &'a mut SimpleSolver) -> Self {
        s.settings.convection = ConvScheme::Upwind;
        s.linear_upwind_limiter = None;
        s.driver = None;
        s.pseudo_control = None;
        let (phi, lagged) = (s.phi.clone(), s.lagged_state());
        let mut f = Frozen {
            s,
            phi,
            lagged,
            offset: Vec::new(),
        };
        f.offset = f.iterate(&vec![0.0; 4 * f.s.geom.n_cells()]);
        f
    }

    fn iterate(&mut self, x: &[f64]) -> Vec<f64> {
        let n = self.s.geom.n_cells();
        for (c, u) in self.s.u.values.iter_mut().enumerate() {
            *u = [x[3 * c], x[3 * c + 1], x[3 * c + 2]];
        }
        self.s.p.values.copy_from_slice(&x[3 * n..]);
        self.s.phi.copy_from_slice(&self.phi);
        self.s.set_lagged_state(self.lagged.0.clone(), self.lagged.1.clone());
        self.s.iterate();
        self.s.history.clear();
        let mut y: Vec<f64> = self.s.u.values.iter().flatten().copied().collect();
        y.extend_from_slice(&self.s.p.values);
        y
    }

    /// `T v`.
    fn apply(&mut self, v: &[f64]) -> Vec<f64> {
        let mut y = self.iterate(v);
        y.iter_mut().zip(&self.offset).for_each(|(y, c)| *y -= c);
        y
    }
}

fn tighten(s: &mut SimpleSettings, tol: f64) {
    for c in [&mut s.momentum_solver, &mut s.pressure_solver] {
        c.tol_rel = tol;
        c.tol_abs = 0.0;
        c.max_iter = 20000;
    }
}

/// The growth factor of the period-two mode, its residual, the linearity defect, and the square of the mode's pressure per cell.
struct Estimate {
    g: f64,
    residual: f64,
    linearity: f64,
    mode: Vec<f64>,
}

/// Arnoldi's method on the frozen map with `m` vectors, as in ADR 1414.
fn estimate(s: &mut SimpleSolver, m: usize) -> Estimate {
    let geom = s.geom.clone();
    let (cc, vol) = (geom.mesh.cell_centres(), geom.mesh.cell_volumes());
    let n = geom.n_cells();
    let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for c in cc {
        for k in 0..3 {
            lo[k] = lo[k].min(c[k]);
            hi[k] = hi[k].max(c[k]);
        }
    }
    let mut seed = 0x9e37_79b9_7f4a_7c15_u64;
    let mut v = vec![0.0; 4 * n];
    for (c, x) in cc.iter().enumerate() {
        for k in 0..3 {
            let len = hi[k] - lo[k];
            if geom.active[k] && len > 0.0 {
                v[3 * n + c] += (std::f64::consts::PI * (k + 1) as f64 * (x[k] - lo[k]) / len).cos();
            }
        }
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        v[3 * n + c] += 0.1 * ((seed >> 11) as f64 / (1u64 << 53) as f64 - 0.5);
    }
    let mut t = Frozen::new(s);
    let first = t.apply(&v);
    let twice = t.apply(&v.iter().map(|x| 2.0 * x).collect::<Vec<_>>());
    let speed2 = |y: &[f64], c: usize| -> f64 { (0..3).map(|k| y[3 * c + k].powi(2)).sum() };
    let pp: f64 = (0..n).map(|c| vol[c] * first[3 * n + c].powi(2)).sum();
    let uu: f64 = (0..n).map(|c| vol[c] * speed2(&first, c)).sum();
    let scale2 = pp / uu.max(1e-300);
    let dot = |a: &[f64], b: &[f64]| -> f64 {
        (0..n)
            .map(|c| {
                vol[c]
                    * ((0..3).map(|k| a[3 * c + k] * b[3 * c + k]).sum::<f64>() + a[3 * n + c] * b[3 * n + c] / scale2)
            })
            .sum()
    };
    let gap: Vec<f64> = twice.iter().zip(&first).map(|(a, b)| a - 2.0 * b).collect();
    let linearity = (dot(&gap, &gap) / dot(&twice, &twice)).sqrt();
    let norm = dot(&v, &v).sqrt();
    let mut q = vec![v.iter().map(|x| x / norm).collect::<Vec<f64>>()];
    let mut h = vec![0.0; m * m];
    let mut last = 0.0;
    for j in 0..m {
        let mut w = t.apply(&q[j]);
        for _ in 0..2 {
            for (i, qi) in q.iter().enumerate() {
                let a = dot(&w, qi);
                h[i * m + j] += a;
                w.iter_mut().zip(qi).for_each(|(w, q)| *w -= a * q);
            }
        }
        last = dot(&w, &w).sqrt();
        w.iter_mut().for_each(|x| *x /= last);
        if j + 1 < m {
            h[(j + 1) * m + j] = last;
            q.push(w);
        }
    }
    let e = general_eigen(&h, m).unwrap();
    let mut out = Estimate {
        g: 0.0,
        residual: 0.0,
        linearity,
        mode: vec![0.0; n],
    };
    for (z, y) in e.values.iter().zip(&e.vectors) {
        let r = z.re.hypot(z.im);
        if z.re < 0.0 && z.im.abs() <= 0.2 * z.re.abs() && r > out.g {
            out.g = r;
            out.residual = last * y[m - 1].re.hypot(y[m - 1].im);
            for (c, x) in out.mode.iter_mut().enumerate() {
                let part = |im: bool| -> f64 {
                    q.iter()
                        .zip(y)
                        .map(|(q, y)| q[3 * n + c] * if im { y.im } else { y.re })
                        .sum()
                };
                *x = vol[c] * (part(false).powi(2) + part(true).powi(2));
            }
        }
    }
    // the solver gets back the flux it came with: a part may be cut out of it next
    let (phi, lagged) = (std::mem::take(&mut t.phi), std::mem::take(&mut t.lagged));
    s.phi = phi;
    s.set_lagged_state(lagged.0, lagged.1);
    out
}

/// A condition of the full mesh on some of the faces of its patch.
#[derive(Debug, Clone)]
struct Picked {
    bc: Box<dyn Bc>,
    /// Index in the old patch of every face.
    face: Arc<Vec<usize>>,
}

impl Bc for Picked {
    fn type_name(&self) -> &'static str {
        self.bc.type_name()
    }
    fn coeffs(&self, ctx: &BcCtx, comp: usize) -> FaceCoeffs {
        let ctx = BcCtx {
            local_face: self.face[ctx.local_face],
            ..*ctx
        };
        self.bc.coeffs(&ctx, comp)
    }
    fn is_empty(&self) -> bool {
        self.bc.is_empty()
    }
    fn is_coupled(&self) -> bool {
        self.bc.is_coupled()
    }
    fn clone_box(&self) -> Box<dyn Bc> {
        Box::new(self.clone())
    }
}

/// The seeds of the part, best first: the cells with an internal face of [`STEEP`] degrees or more, by the score of their worst
/// face (1: angle, 2: small Reynolds number, 3: `tan^2 / (1 + Re)`).
fn seeds(s: &SimpleSolver, speed: f64, score: usize) -> Vec<usize> {
    let mesh = &s.geom.mesh;
    let mut best = vec![f64::NEG_INFINITY; mesh.n_cells()];
    for f in 0..s.geom.n_internal {
        let (d, a) = (s.geom.delta[f], mesh.face_area_vectors()[f]);
        let cos = (vec3::dot(a, d) / (vec3::norm(a) * vec3::norm(d))).clamp(-1.0, 1.0);
        let angle = cos.acos();
        if angle.is_nan() || angle < STEEP.to_radians() {
            continue;
        }
        let re = speed * vec3::norm(d) / s.settings.nu;
        let x = match score {
            1 => angle,
            2 => -re,
            _ => angle.tan().powi(2) / (1.0 + re),
        };
        for c in [mesh.owner()[f], mesh.neighbour()[f]] {
            best[c] = best[c].max(x);
        }
    }
    let mut out: Vec<usize> = (0..best.len()).filter(|&c| best[c] > f64::NEG_INFINITY).collect();
    out.sort_by(|&a, &b| best[b].total_cmp(&best[a]).then(a.cmp(&b)));
    out
}

/// The cells of the part: the seeds in their order, each with [`RINGS`] rings, until there are `size` cells; whole seams.
/// Second: whether every seed is in.
fn cells_near(g: &FvGeometry, seeds: &[usize], size: usize) -> (Vec<bool>, bool) {
    let mesh = &g.mesh;
    let mut partner = vec![usize::MAX; mesh.n_boundary_faces()];
    for (p, map) in mesh.patches().iter().zip(&g.periodic_partner) {
        if let Some(map) = map {
            for (f, &h) in p.faces().zip(map) {
                partner[f - g.n_internal] = mesh.owner()[h];
            }
        }
    }
    let next = |c: usize, seam_only: bool| -> Vec<usize> {
        mesh.cell_faces(c)
            .iter()
            .filter_map(|&f| {
                if f >= g.n_internal {
                    Some(partner[f - g.n_internal]).filter(|&p| p != usize::MAX)
                } else if seam_only {
                    None
                } else {
                    Some(mesh.owner()[f] + mesh.neighbour()[f] - c)
                }
            })
            .collect()
    };
    let mut keep = vec![false; mesh.n_cells()];
    let mut count = 0;
    let mut all = true;
    for &s in seeds {
        if count >= size {
            all &= keep[s];
            continue;
        }
        let mut ring = vec![s];
        let mut near = vec![s];
        for _ in 0..RINGS {
            ring = ring
                .iter()
                .flat_map(|&c| next(c, false))
                .filter(|c| !near.contains(c))
                .collect();
            ring.sort_unstable();
            ring.dedup();
            near.extend(&ring);
        }
        while let Some(c) = near.pop() {
            if !keep[c] {
                keep[c] = true;
                count += 1;
                near.extend(next(c, true));
            }
        }
    }
    (keep, all)
}

/// The solver on the cells `keep` with the state, the flux and the options of `s`; on the cut the change of the pressure is zero.
fn part(s: &SimpleSolver, keep: &[bool]) -> SimpleSolver {
    let mesh = &s.geom.mesh;
    let n_int = s.geom.n_internal;
    let (own, nei) = (mesh.owner(), mesh.neighbour());
    let cells: Vec<usize> = (0..keep.len()).filter(|&c| keep[c]).collect();
    let gone: Vec<usize> = (0..keep.len()).filter(|&c| !keep[c]).collect();
    let small = remove_cells(mesh, &[(CUT, &gone)]).unwrap();
    // the faces of the part in its order, and whether they are turned round
    let mut faces: Vec<usize> = (0..n_int).filter(|&f| keep[own[f]] && keep[nei[f]]).collect();
    faces.extend((n_int..mesh.n_faces()).filter(|&f| keep[own[f]]));
    faces.extend((0..n_int).filter(|&f| keep[own[f]] != keep[nei[f]]));
    assert_eq!(faces.len(), small.n_faces());
    let geom = Arc::new(FvGeometry::new(Arc::new(small)).unwrap());
    let on_faces = |x: &[f64]| -> Vec<f64> { faces.iter().map(|&f| if keep[own[f]] { x[f] } else { -x[f] }).collect() };
    let on_cells = |x: &[f64]| -> Vec<f64> { cells.iter().map(|&c| x[c]).collect() };
    let on_boundary: Vec<usize> = faces[geom.n_internal..].to_vec();
    let mut u = VectorField::uniform("U", &geom, [0.0; 3]);
    let mut p = ScalarField::uniform("p", &geom, 0.0);
    u.values = cells.iter().map(|&c| s.u.values[c]).collect();
    p.values = on_cells(&s.p.values);
    for q in geom.mesh.patches() {
        if q.name == CUT {
            u.set_bc(&geom, CUT, Box::new(ZeroGradient)).unwrap();
            p.set_bc(&geom, CUT, Box::new(FixedValue::scalar(0.0))).unwrap();
            continue;
        }
        let i = mesh.patches().iter().position(|o| o.name == q.name).unwrap();
        let start = mesh.patches()[i].start;
        let face = Arc::new(q.faces().map(|f| faces[f] - start).collect::<Vec<_>>());
        for (bc, vector) in [(s.u.bc(i), true), (s.p.bc(i), false)] {
            let bc = Box::new(Picked {
                bc: bc.clone_box(),
                face: face.clone(),
            });
            if vector {
                u.set_bc(&geom, &q.name, bc).unwrap();
            } else {
                p.set_bc(&geom, &q.name, bc).unwrap();
            }
        }
    }
    let mut settings = s.settings.clone();
    settings.p_ref.0 = cells.binary_search(&settings.p_ref.0).unwrap_or(0);
    let mut out = SimpleSolver::new(geom.clone(), u, p, settings);
    out.phi = on_faces(&s.phi);
    // a viscosity has no direction
    out.nu_face = s.nu_face.as_ref().map(|x| faces.iter().map(|&f| x[f]).collect());
    out.conv_flux_offset = s.conv_flux_offset.as_ref().map(|x| on_faces(x));
    out.sink = s.sink.as_ref().map(|x| on_cells(x));
    out.body_force = s
        .body_force
        .as_ref()
        .map(|b| BodyForce::from_cells(&geom, cells.iter().map(|&c| b.cell[c]).collect()));
    out.impermeable = s
        .impermeable
        .as_ref()
        .map(|x| on_boundary.iter().map(|&f| f >= n_int && x[f - n_int]).collect());
    out.pseudo = s.pseudo;
    out.residual_norm = s.residual_norm;
    out.wall_pressure_trapezoid = s.wall_pressure_trapezoid;
    out.coupled_body_pair_mean = s.coupled_body_pair_mean;
    out.coupled_offdiag_in_h1 = s.coupled_offdiag_in_h1;
    out.component_diag_correction = s.component_diag_correction;
    out.periodic_gradient_partner = s.periodic_gradient_partner;
    out.reconstructed_correction = s.reconstructed_correction;
    out.simplec_boundary_compensation = s.simplec_boundary_compensation;
    out.pressure_interpolation = s.pressure_interpolation;
    out.gradient_momentum = s.gradient_momentum;
    out.gradient_pressure = s.gradient_pressure;
    assert!(s.immersed.is_none() && s.face_jump.is_none());
    let (wall, ratio) = s.lagged_state();
    let wall = if wall.is_empty() {
        wall
    } else {
        on_boundary
            .iter()
            .map(|&f| if f >= n_int { wall[f - n_int] } else { 0.0 })
            .collect()
    };
    out.set_lagged_state(wall, if ratio.is_empty() { ratio } else { on_cells(&ratio) });
    out
}

/// The largest speed of a cell or a boundary face, the speed of SV306 before the first iteration.
fn speed(s: &SimpleSolver) -> f64 {
    let walls = s.u.boundary_values(&s.geom);
    s.u.values
        .iter()
        .chain(&walls)
        .map(|v| vec3::norm(*v))
        .fold(0.0, f64::max)
}

/// The ramp of ADR 1414: `wedge_2d` with a fixed wall and the top at rest.
fn ramp(degrees: f64, nu: f64) -> Case {
    let ly = 2.0 * degrees.to_radians().tan() + 1.0;
    Case::parse_toml(&format!(
        "[mesh]\ngenerator = \"wedge_2d\"\nnx = 40\nny = 20\nlx = 4.0\nly = {ly:.2}\nramp_angle = {degrees:.1}\n\
         ramp_start = 2.0\n[physics]\nnu = {nu}\n[boundaries.xmin]\nvelocity = \"fixed\"\n\
         velocity_value = [1.0, 0.0, 0.0]\n[boundaries.xmax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n\
         [boundaries.ymin]\nvelocity = \"fixed\"\n[boundaries.ymax]\nvelocity = \"fixed\"\n\
         [solver]\nalgorithm = \"simplec\"\nconvection = \"upwind\"\n"
    ))
    .unwrap()
}

fn after_one_iteration(case: &Case) -> Simulation {
    let mut sim = Simulation::new(case).unwrap();
    sim.step();
    tighten(&mut sim.simple_solver_mut().unwrap().settings, 1e-9);
    sim
}

/// E1a: the part that is the whole mesh gives the estimate of the whole mesh, on two ramps.
#[test]
fn e1a_the_whole_mesh_as_a_part() {
    for (degrees, nu) in [(55.0, 0.5), (60.0, 0.5)] {
        let mut sim = after_one_iteration(&ramp(degrees, nu));
        let s = sim.simple_solver_mut().unwrap();
        // the full estimate comes first and must leave the flux of `s` as it was
        let b = estimate(s, M);
        let a = estimate(&mut part(s, &vec![true; s.geom.n_cells()]), M);
        println!("E1a {degrees} {nu}: {} {} linearity {:.1e}", a.g, b.g, a.linearity);
        assert!(b.g > 0.5 && (a.g - b.g).abs() <= 1e-6, "{} {}", a.g, b.g);
        assert!(a.linearity <= 1e-5);
    }
}

/// E1a, second half: in a part every cell keeps the sum of the fluxes of its faces, those of the cut included.
#[test]
fn e1a_a_part_keeps_the_fluxes_of_its_cells() {
    let mut sim = after_one_iteration(&ramp(55.0, 0.5));
    let s = sim.simple_solver_mut().unwrap();
    let keep: Vec<bool> = s
        .geom
        .mesh
        .cell_centres()
        .iter()
        .map(|c| c[0] > 1.0 && c[1] < 3.0)
        .collect();
    let small = part(s, &keep);
    let sums = |s: &SimpleSolver| -> Vec<f64> {
        let mut x = vec![0.0; s.geom.n_cells()];
        for (f, phi) in s.phi.iter().enumerate() {
            x[s.geom.mesh.owner()[f]] += phi;
            if f < s.geom.n_internal {
                x[s.geom.mesh.neighbour()[f]] -= phi;
            }
        }
        x
    };
    let full: Vec<f64> = sums(s)
        .into_iter()
        .zip(&keep)
        .filter(|(_, k)| **k)
        .map(|(x, _)| x)
        .collect();
    let cut = small.geom.mesh.patch(CUT).unwrap();
    let through: f64 = cut.faces().map(|f| small.phi[f].abs()).sum();
    assert!(full.len() < keep.len() && through > 0.1, "{through}");
    for (a, b) in sums(&small).iter().zip(&full) {
        assert!((a - b).abs() <= 1e-12, "{a} {b}");
    }
}

#[test]
#[ignore = "the measurement of ADR 1421, part 1, steered by the environment"]
fn measure() {
    let list = |k: &str| -> Vec<usize> {
        std::env::var(k)
            .unwrap()
            .split(',')
            .map(|x| x.parse().unwrap())
            .collect()
    };
    let (sizes, scores) = (list("F1346_N"), list("F1346_SCORES"));
    for line in std::fs::read_to_string(std::env::var("F1346_LIST").unwrap())
        .unwrap()
        .lines()
    {
        let (name, file) = line.split_once('\t').unwrap();
        let mut sim = Simulation::new(&Case::load(std::path::Path::new(file)).unwrap())
            .unwrap_or_else(|e| panic!("{name}: {e:?}"));
        let today = ["simplec", "simple"].map(|a| sim.steep_faces(a).is_some_and(|f| f.at_risk()));
        let today = format!(
            "today {}{}",
            if today[0] { "warned" } else { "silent" },
            if today[1] { " (simple: would)" } else { "" }
        );
        let t0 = Instant::now();
        let u = speed(sim.simple_solver_mut().unwrap());
        if seeds(sim.simple_solver_mut().unwrap(), u, 1).is_empty() {
            println!(
                "NEAR {name}\t{today}\tno steep face\t{:.1} s",
                t0.elapsed().as_secs_f64()
            );
            continue;
        }
        sim.step();
        let first = t0.elapsed().as_secs_f64();
        let s = sim.simple_solver_mut().unwrap();
        tighten(&mut s.settings, 1e-9);
        if s.reconstructed_correction {
            println!("(face_flux: today's rule and the product say nothing; estimated all the same)");
        }
        let n = s.geom.n_cells();
        if std::env::var("F1346_DIAG").is_ok() {
            let order: Vec<Vec<usize>> = (1..=3).map(|k| seeds(s, u, k)).collect();
            let e = estimate(s, M);
            let total: f64 = e.mode.iter().sum();
            let top = (0..n).max_by(|&a, &b| e.mode[a].total_cmp(&e.mode[b])).unwrap();
            print!("DIAG {name}\tcells {n}\tseeds {}\tg {:.4}", order[0].len(), e.g);
            print!("\tlargest in cell {top} at {:.3?}", s.geom.mesh.cell_centres()[top]);
            for (k, o) in order.iter().enumerate() {
                let mut sum = 0.0;
                let at = o.iter().position(|&c| {
                    sum += e.mode[c];
                    sum >= 0.9 * total
                });
                let held: Vec<String> = [5000, 10000, 20000, 40000]
                    .iter()
                    .map(|&m| format!("{:.2}", o.iter().take(m).map(|&c| e.mode[c]).sum::<f64>() / total))
                    .collect();
                print!("\tS{}: 90 % in {at:?}, held by 5, 10, 20, 40 thousand {held:?}", k + 1);
            }
            // where it lies then: the cells and the mode's share by the steepest internal face of the cell
            let mut worst = vec![0.0f64; n];
            let mut re = vec![f64::INFINITY; n];
            for f in 0..s.geom.n_internal {
                let (d, a) = (s.geom.delta[f], s.geom.mesh.face_area_vectors()[f]);
                let cos = (vec3::dot(a, d) / (vec3::norm(a) * vec3::norm(d))).clamp(-1.0, 1.0);
                for c in [s.geom.mesh.owner()[f], s.geom.mesh.neighbour()[f]] {
                    worst[c] = worst[c].max(cos.acos().to_degrees());
                    re[c] = re[c].min(u * vec3::norm(d) / s.settings.nu);
                }
            }
            print!("\tits cell: {:.1} degrees, Re {:.2}\tby angle", worst[top], re[top]);
            for lo in [0.0, 10.0, 20.0, 30.0, 40.0, 45.0] {
                let hi = if lo == 40.0 {
                    45.0
                } else if lo == 45.0 {
                    90.1
                } else {
                    lo + 10.0
                };
                let at: Vec<usize> = (0..n).filter(|&c| (lo..hi).contains(&worst[c])).collect();
                print!(
                    " {lo}: {} cells {:.3};",
                    at.len(),
                    at.iter().map(|&c| e.mode[c]).sum::<f64>() / total
                );
            }
            println!();
        }
        'sizes: for &size in &sizes {
            for &score in &scores {
                let t1 = Instant::now();
                let (keep, all) = cells_near(&s.geom, &seeds(s, u, score), size);
                let mut small = part(s, &keep);
                let e = estimate(&mut small, M);
                println!(
                    "NEAR {name}\t{today}\tS{score} N {size}\tpart {} of {n}{}\tg {:.4} ({:.1e})\tlin {:.1e}\t{:.1} s + {:.1} s",
                    small.geom.n_cells(),
                    if all { " all" } else { "" },
                    e.g,
                    e.residual,
                    e.linearity,
                    first,
                    t1.elapsed().as_secs_f64()
                );
                if all {
                    // another score or a larger size gives the same part
                    break 'sizes;
                }
            }
        }
    }
}

/// Writes the channel of 55 degrees of the held-out set to `F1346_MESH`, built as `write_channels` of ADR 1414 builds its own.
#[test]
#[ignore = "writes a mesh of ADR 1421"]
fn write_channel() {
    use rcfd_mesh::gen::{channel, warp, Grading};
    let t = 55.0_f64.to_radians().tan();
    let m = channel([40, 10, 1], [4.0, 1.0, 0.1], [Grading::Uniform; 3], true).unwrap();
    let m = warp(&m, |p| [p[0] + t * p[1], p[1], p[2]]).unwrap();
    rcfd_io::openfoam::write_dir(&m, std::path::PathBuf::from(std::env::var("F1346_MESH").unwrap())).unwrap();
}

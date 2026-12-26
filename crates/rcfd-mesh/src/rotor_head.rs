//! A bladed rotor head inside a stationary ring (F-1082, ADR 1489): the blade passage of [`crate::fan_mesh`] (ADR 0065) up
//! to the blade tip, with flat plate blades from tables of chord and twist, carried on to a cylindrical interface, copied
//! around the axis, and a stationary block outside. The two blocks share no point; the interface is joined by the case.
//!
//! The rotor turns about `+z`. A blade section is a plate in the unrolled plane `(z, s = r theta)` whose mid-chord line is
//! radial at `theta = 0`; its two ends are planes `z = const`. Twist is the angle of the chord from the axis, positive with
//! the trailing edge toward `-theta`.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use crate::fan::{AxialFan, FanError, SectionFamily, Station};
use crate::fan_mesh::{
    build_plate_sector_mesh, hex_faces, quality_summary, FirstCell, QualitySummary, SectorMesh, SectorSpec,
};
use crate::mesh::{BoundarySpec, Mesh, PatchKind};
use crate::surface::{diagnose, DiagOptions, TriSurface};
use rcfd_core::vec3::Vec3;
use std::f64::consts::TAU;
use std::ops::Range;

/// The chord fraction the passage mesher cuts off at each end of a section; a head's sections are longer by it.
const CUT: f64 = 0.2;
/// The non-orthogonality [deg] above which `validate_case` refuses a mesh, and so the build (ADR 1489 D9).
const MAX_NON_ORTHOGONALITY: f64 = 85.0;

/// The parameters of a head (ADR 1489 D2): lengths in m, angles in degrees.
#[derive(Debug, Clone, PartialEq)]
pub struct HeadSpec {
    /// Number of blades.
    pub n_blades: usize,
    /// Hub radius; the hub is a cylinder from inflow to outflow.
    pub r_hub: f64,
    /// Blade tip radius.
    pub r_tip: f64,
    /// Radius of the interface between the rotor block and the stationary block.
    pub r_interface: f64,
    /// Outer radius of the stationary block.
    pub r_outer: f64,
    /// Length of the domain along `z`, which starts at 0.
    pub axial_extent: f64,
    /// Axial position of the mid-chord line.
    pub z_blade: f64,
    /// Radii of the stations, from `r_hub` to `r_tip`; empty for those two.
    pub station_radius: Vec<f64>,
    /// Chord, one value or one per station.
    pub chord: Vec<f64>,
    /// Twist, one value or one per station.
    pub twist: Vec<f64>,
    /// Plate thickness, one value or one per station.
    pub thickness: Vec<f64>,
    /// One passage of `n_blades` instead of the full annulus.
    pub passage: bool,
    /// Axial cells before the blade.
    pub n_up: usize,
    /// Axial cells along the blade.
    pub n_chord: usize,
    /// Axial cells behind the blade.
    pub n_down: usize,
    /// Cells around from a blade side to the middle of the passage.
    pub n_side: usize,
    /// Cells around across the plate thickness.
    pub n_mid: usize,
    /// Radial cells from hub to tip.
    pub n_span: usize,
    /// Radial cells from the tip to the interface.
    pub n_gap: usize,
    /// Radial cells of the stationary block.
    pub n_outer: usize,
    /// Cells of the stationary block around one blade pitch; 0 for as many as the rotor block.
    pub n_theta_outer: usize,
    /// Wall layers of fixed growth.
    pub n_bl: usize,
    /// Growth of the wall layers.
    pub growth: f64,
    /// First cell height at the blade and the hub.
    pub first_cell_height: f64,
}

impl Default for HeadSpec {
    fn default() -> Self {
        Self {
            n_blades: 3,
            r_hub: 0.2,
            r_tip: 1.0,
            r_interface: 1.3,
            r_outer: 2.6,
            axial_extent: 3.0,
            z_blade: 1.2,
            station_radius: Vec::new(),
            chord: vec![0.3],
            twist: vec![0.0],
            thickness: vec![0.03],
            passage: false,
            n_up: 9,
            n_chord: 8,
            n_down: 10,
            n_side: 8,
            n_mid: 2,
            n_span: 12,
            n_gap: 5,
            n_outer: 6,
            n_theta_outer: 0,
            n_bl: 2,
            growth: 1.2,
            first_cell_height: 0.02,
        }
    }
}

/// A station of the plate: radius, chord, twist [rad], thickness.
type PlateStation = [f64; 4];

fn bad(path: &str, message: impl Into<String>) -> FanError {
    FanError::new(path, message)
}

impl HeadSpec {
    /// Cells around one blade pitch: the rotor block's and the stationary block's.
    fn around(&self) -> (usize, usize) {
        let rotor = self.n_side.saturating_mul(2).saturating_add(self.n_mid);
        (
            rotor,
            if self.n_theta_outer == 0 {
                rotor
            } else {
                self.n_theta_outer
            },
        )
    }

    /// The cells of the head, without building it.
    pub fn cells(&self) -> u64 {
        let [up, chord, down, mid, span, gap, outer] = [
            self.n_up,
            self.n_chord,
            self.n_down,
            self.n_mid,
            self.n_span,
            self.n_gap,
            self.n_outer,
        ]
        .map(|n| n as u64);
        let (rotor, stator) = self.around();
        let axial = up.saturating_add(chord).saturating_add(down);
        let one = axial
            .saturating_mul(rotor as u64)
            .saturating_mul(span.saturating_add(gap))
            .saturating_add(axial.saturating_mul(stator as u64).saturating_mul(outer));
        let solid = chord.saturating_mul(mid).saturating_mul(span);
        let blades = self.n_blades as u64;
        match (self.passage, blades) {
            (true, _) => one.saturating_sub(solid),
            // one blade: a half with it and a half without (ADR 1489 D6)
            (false, 1) => one.saturating_mul(2).saturating_sub(solid),
            (false, n) => one.saturating_sub(solid).saturating_mul(n),
        }
    }

    /// The parameters on their own, each problem at its name.
    fn check(&self) -> Vec<FanError> {
        let mut e = Vec::new();
        if self.n_blades < 1 {
            e.push(bad("n_blades", "needs at least 1 blade"));
        } else if self.passage && self.n_blades < 3 {
            e.push(bad(
                "n_blades",
                format!("one passage of {} blade(s) spans 180 degrees or more, which a sector pair cannot; build the full annulus (passage = false)", self.n_blades),
            ));
        }
        let radii = [
            ("r_hub", "0", 0.0, self.r_hub),
            ("r_tip", "r_hub", self.r_hub, self.r_tip),
            ("r_outer", "r_interface", self.r_interface, self.r_outer),
        ];
        for (name, than, low, r) in radii {
            if !(r.is_finite() && r > low) {
                e.push(bad(
                    name,
                    format!("must be finite and larger than {than} = {low} (got {r})"),
                ));
            }
        }
        if !(self.r_interface.is_finite() && self.r_tip < self.r_interface) {
            e.push(bad(
                "r_tip",
                format!(
                    "the blade tip r_tip = {} must lie inside the interface r_interface = {}",
                    self.r_tip, self.r_interface
                ),
            ));
        }
        for (name, n) in [("n_gap", self.n_gap), ("n_outer", self.n_outer)] {
            if n < 1 {
                e.push(bad(name, "needs at least one cell"));
            }
        }
        let stations = match self.station_radius.len() {
            0 => 2,
            n => n,
        };
        for (name, v) in [
            ("chord", &self.chord),
            ("twist", &self.twist),
            ("thickness", &self.thickness),
        ] {
            if v.len() != 1 && v.len() != stations {
                e.push(bad(
                    name,
                    format!(
                        "{} values for {stations} stations; give one, or one per station",
                        v.len()
                    ),
                ));
            } else if v.iter().any(|x| !x.is_finite()) {
                e.push(bad(name, "must be finite"));
            }
        }
        for (name, v) in [("chord", &self.chord), ("thickness", &self.thickness)] {
            if v.iter().any(|x| *x < 0.0) {
                e.push(bad(name, "must not be negative"));
            }
        }
        // with several cells the first must leave room for the others (`one_ratio`)
        if self.n_gap > 1 && self.first_cell_height >= self.r_interface - self.r_tip {
            e.push(bad(
                "first_cell_height",
                "must be smaller than the gap from r_tip to r_interface",
            ));
        }
        if self.twist.iter().any(|t| t.abs() >= 80.0) {
            e.push(bad("twist", "must lie between -80 and 80 degrees from the axis"));
        }
        e
    }

    /// The stations of the plate; [`HeadSpec::check`] has passed.
    fn stations(&self) -> Vec<PlateStation> {
        let ends = [self.r_hub, self.r_tip];
        let radii: &[f64] = match self.station_radius.is_empty() {
            true => &ends,
            false => &self.station_radius,
        };
        let at = |v: &[f64], i: usize| if v.len() == 1 { v[0] } else { v[i] };
        radii
            .iter()
            .enumerate()
            .map(|(i, &r)| {
                [
                    r,
                    at(&self.chord, i),
                    at(&self.twist, i).to_radians(),
                    at(&self.thickness, i),
                ]
            })
            .collect()
    }

    /// The plates as the passage mesher takes them (ADR 1489 D3); a head of one blade as half of a head of two (D6).
    fn fan(&self, stations: &[PlateStation]) -> AxialFan {
        AxialFan {
            n_blades: self.n_blades.max(2),
            r_hub: self.r_hub,
            r_tip: self.r_tip,
            // the layers above the tip are placed here, not there (D4): room for any wall layers
            tip_clearance: self.r_tip,
            axial_extent: self.axial_extent,
            z_le_root: self.z_blade,
            // without camber; the mesher takes the plate for the sections
            family: SectionFamily::CircularArc,
            stations: stations
                .iter()
                .map(|&[radius, chord, stagger, thickness]| {
                    let whole = chord / (1.0 - 2.0 * CUT);
                    Station {
                        radius,
                        chord: whole,
                        stagger,
                        camber: 0.0,
                        camber_pos: 0.5,
                        thickness: thickness / whole,
                        sweep: -0.5 * whole * stagger.cos(),
                        lean: 0.5 * whole * stagger.sin(),
                    }
                })
                .collect(),
        }
    }

    fn sector_spec(&self) -> SectorSpec {
        SectorSpec {
            n_up: self.n_up,
            n_chord: self.n_chord,
            n_down: self.n_down,
            n_side: self.n_side,
            n_mid: self.n_mid,
            n_span: self.n_span,
            n_gap: 2 * self.n_bl + 1,
            n_bl: self.n_bl,
            growth: self.growth,
            first_cell: FirstCell::Height(self.first_cell_height),
            trunc_le: CUT,
            trunc_te: CUT,
            include_blade: true,
        }
    }
}

/// The parameter a problem of the passage mesher belongs to.
fn parameter(path: &str) -> String {
    if let Some((_, field)) = path.strip_prefix("stations[").and_then(|p| p.split_once("].")) {
        return match field {
            "radius" => "station_radius",
            "stagger" => "twist",
            f => f,
        }
        .to_string();
    }
    match path.split([' ', '(']).next().unwrap_or_default() {
        "first_cell" => "first_cell_height",
        "z_le_root" => "z_blade",
        "layer" => "twist",
        "stations" => "station_radius",
        "mesh" => "",
        p => p,
    }
    .to_string()
}

/// The surface of one plate, triangulated from its stations: two sides, two ends, root and tip.
fn plate_surface(stations: &[PlateStation]) -> TriSurface {
    const ALONG: usize = 8;
    const PER_STATION: usize = 4;
    // the loop around a section: the side toward -theta downstream, the other one back
    let ring = |[r, c, g, t]: PlateStation| -> Vec<Vec3> {
        let point = |i: usize, side: f64| {
            let z = c * g.cos() * (i as f64 / ALONG as f64 - 0.5);
            let s = -z * g.tan() + side * 0.5 * t / g.cos();
            [r * (s / r).cos(), r * (s / r).sin(), z]
        };
        (0..=ALONG)
            .map(|i| point(i, -1.0))
            .chain((0..=ALONG).rev().map(|i| point(i, 1.0)))
            .collect()
    };
    let mut rings = Vec::new();
    for w in stations.windows(2) {
        for q in 0..PER_STATION {
            let f = q as f64 / PER_STATION as f64;
            rings.push(ring(std::array::from_fn(|m| w[0][m] + (w[1][m] - w[0][m]) * f)));
        }
    }
    rings.extend(stations.last().map(|s| ring(*s)));
    let mut soup = Vec::new();
    for w in rings.windows(2) {
        let n = w[0].len();
        for a in 0..n {
            let b = (a + 1) % n;
            soup.push([w[0][a], w[1][b], w[0][b]]);
            soup.push([w[0][a], w[1][a], w[1][b]]);
        }
    }
    for (ring, tip) in [(rings.first(), false), (rings.last(), true)] {
        let Some(p) = ring else { continue };
        let n = p.len();
        for i in 0..ALONG {
            let (a, b, c, d) = (p[i], p[i + 1], p[n - 2 - i], p[n - 1 - i]);
            for t in [[a, b, c], [a, c, d]] {
                soup.push(if tip { [t[0], t[2], t[1]] } else { t });
            }
        }
    }
    let size = stations.iter().fold(0.0f64, |m, s| m.max(s[0]));
    TriSurface::from_soup(&soup, 1e-9 * size)
}

/// Whether a blade surface encloses the blade; the diagnostic MG005 of the set-up checks otherwise (ADR 0941).
fn check_closed(s: &TriSurface) -> Result<(), String> {
    let d = diagnose(s, &DiagOptions::default());
    if d.is_closed_manifold() {
        return Ok(());
    }
    Err(format!(
        "MG005: the blade surface is not closed: {} free edges, {} edges with more than two faces, {} points where it only touches itself; a blade needs a thickness at every station",
        d.free_edges, d.nonmanifold_edges, d.multi_connected_vertices
    ))
}

/// `n + 1` offsets from 0 to `len`, the first cell `h`, each cell the one before times a fixed ratio.
fn one_ratio(len: f64, n: usize, h: f64) -> Vec<f64> {
    let sum = |q: f64| (0..n).map(|m| q.powi(m as i32)).sum::<f64>() * h;
    let (mut a, mut b) = (0.0, 1.0f64.max(len / h));
    for _ in 0..200 {
        let c = 0.5 * (a + b);
        if sum(c) > len {
            b = c;
        } else {
            a = c;
        }
    }
    let q = 0.5 * (a + b);
    let scale = len / sum(q);
    let mut x = vec![0.0; n + 1];
    for m in 0..n {
        x[m + 1] = x[m] + h * q.powi(m as i32) * scale;
    }
    x[n] = len;
    x
}

fn polar(r: f64, theta: f64, z: f64) -> Vec3 {
    [r * theta.cos(), r * theta.sin(), z]
}

/// `p` of the first copy at its place in copy `copy`.
fn turned(p: Vec3, copy: usize, pitch: f64) -> Vec3 {
    if copy == 0 {
        return p;
    }
    let (sin, cos) = (copy as f64 * pitch).sin_cos();
    [cos * p[0] - sin * p[1], sin * p[0] + cos * p[1], p[2]]
}

/// The nodes of one passage of the rotor block, node `i + (n_i + 1)(j + (n_j + 1) k)`, and the radii of its layers.
fn rotor_nodes(spec: &HeadSpec, s: &SectorMesh, pitch: f64) -> (Vec<Vec3>, Vec<f64>) {
    let layer = (s.n_i + 1) * (s.n_j + 1);
    let mut nodes = s.grid[..layer * (s.n_span + 1)].to_vec();
    let mut radii = s.radii[..=s.n_span].to_vec();
    let tip = layer * s.n_span;
    let gap = spec.r_interface - spec.r_tip;
    let offsets = one_ratio(gap, spec.n_gap, spec.first_cell_height);
    // the lines around at the interface: the spacing at the tip, taken over the length, between straight seams (ADR 1489
    // amendment 1)
    let theta = |i: usize, j: usize| {
        let p = nodes[tip + i + (s.n_i + 1) * j];
        p[1].atan2(p[0])
    };
    let straight: Vec<f64> = (0..=s.n_j)
        .map(|j| match j {
            0 => -0.5 * pitch,
            j if j == s.n_j => 0.5 * pitch,
            j => (0..=s.n_i).map(|i| theta(i, j) - theta(i, 0)).sum::<f64>() / (s.n_i + 1) as f64 - 0.5 * pitch,
        })
        .collect();
    for (m, x) in offsets.iter().enumerate().skip(1) {
        let last = m == spec.n_gap;
        let (r, w) = if last {
            (spec.r_interface, 1.0)
        } else {
            (spec.r_tip + x, x / gap)
        };
        for j in 0..=s.n_j {
            for i in 0..=s.n_i {
                let p = nodes[tip + i + (s.n_i + 1) * j];
                let theta = p[1].atan2(p[0]);
                nodes.push(polar(r, (1.0 - w) * theta + w * straight[j], p[2]));
            }
        }
        radii.push(r);
    }
    (nodes, radii)
}

/// A block of hexahedra around the axis: `copies` times the nodes of one pitch, closed on itself for a full annulus.
struct Block<'a> {
    nodes: &'a [Vec3],
    /// Cells along `z`, around one pitch, and in radius.
    n: [usize; 3],
    copies: usize,
    pitch: f64,
    closed: bool,
}

/// The patches of the file in their order, with the block sides that make them.
const PATCHES: [(&str, PatchKind); 9] = [
    ("inflow", PatchKind::Inlet),
    ("outflow", PatchKind::Outlet),
    ("hub", PatchKind::Wall),
    ("blade", PatchKind::Wall),
    ("rotor_side", PatchKind::Generic),
    ("stator_side", PatchKind::Generic),
    ("outer", PatchKind::Generic),
    ("theta_min", PatchKind::Generic),
    ("theta_max", PatchKind::Generic),
];
const BLADE: usize = 3;

/// The mesh in the making.
#[derive(Default)]
struct Parts {
    points: Vec<Vec3>,
    cells: Vec<Vec<Vec<usize>>>,
    faces: [Vec<Vec<usize>>; 9],
}

impl Parts {
    /// Add a block without its `solid(copy, i, j, k)` cells; `sides` are the patches of its inner and outer radius.
    fn add(&mut self, b: &Block, sides: [usize; 2], solid: impl Fn(usize, usize, usize, usize) -> bool) {
        let [ni, nj, nk] = b.n;
        let around = nj * b.copies;
        let columns = if b.closed { around } else { around + 1 };
        let node = |i: usize, j: usize, k: usize| i + (ni + 1) * ((j % columns) + columns * k);
        let is_solid = |i: usize, j: usize, k: usize| solid(j / nj, i, j % nj, k);
        let mut id = vec![usize::MAX; (ni + 1) * columns * (nk + 1)];
        for k in 0..nk {
            for j in 0..around {
                for i in 0..ni {
                    if is_solid(i, j, k) {
                        continue;
                    }
                    for c in 0..8 {
                        id[node(i + (c & 1), j + ((c >> 1) & 1), k + (c >> 2))] = 0;
                    }
                }
            }
        }
        for k in 0..=nk {
            for j in 0..columns {
                // the last column of a passage is the far seam of its last copy
                let copy = (j / nj).min(b.copies - 1);
                for i in 0..=ni {
                    let slot = &mut id[node(i, j, k)];
                    if *slot == 0 {
                        *slot = self.points.len();
                        let p = b.nodes[i + (ni + 1) * ((j - copy * nj) + (nj + 1) * k)];
                        self.points.push(turned(p, copy, b.pitch));
                    }
                }
            }
        }
        for k in 0..nk {
            for j in 0..around {
                for i in 0..ni {
                    if is_solid(i, j, k) {
                        continue;
                    }
                    let corner = std::array::from_fn(|c| id[node(i + (c & 1), j + ((c >> 1) & 1), k + (c >> 2))]);
                    let faces = hex_faces(corner);
                    // the neighbour of each face, or the patch where the block ends
                    let before = if j > 0 { j - 1 } else { around - 1 };
                    let ends = [
                        (i == 0, 0, (i.wrapping_sub(1), j, k)),
                        (i + 1 == ni, 1, (i + 1, j, k)),
                        (!b.closed && j == 0, 7, (i, before, k)),
                        (!b.closed && j + 1 == around, 8, (i, (j + 1) % around, k)),
                        (k == 0, sides[0], (i, j, k.wrapping_sub(1))),
                        (k + 1 == nk, sides[1], (i, j, k + 1)),
                    ];
                    for (face, (end, patch, (a, c, d))) in faces.iter().zip(ends) {
                        if end {
                            self.faces[patch].push(face.clone());
                        } else if is_solid(a, c, d) {
                            self.faces[BLADE].push(face.clone());
                        }
                    }
                    self.cells.push(faces);
                }
            }
        }
    }
}

/// The cells of one passage that are the blade: along `z` and around.
fn blade_cells(spec: &HeadSpec) -> (Range<usize>, Range<usize>) {
    (
        spec.n_up..spec.n_up + spec.n_chord,
        spec.n_side..spec.n_side + spec.n_mid,
    )
}

/// The passage of a head, whose parameters and blade surface are checked first.
fn passage(spec: &HeadSpec) -> Result<SectorMesh, Vec<FanError>> {
    let e = spec.check();
    if !e.is_empty() {
        return Err(e);
    }
    let stations = spec.stations();
    check_closed(&plate_surface(&stations)).map_err(|m| vec![bad("thickness", m)])?;
    build_plate_sector_mesh(&spec.fan(&stations), &spec.sector_spec()).map_err(|e| {
        e.into_iter()
            .map(|e| FanError::new(parameter(&e.path), e.message))
            .collect()
    })
}

/// The blades of a head as hexahedra (F-1083, ADR 1564): the cells [`build`] leaves out, on the same nodes.
#[derive(Debug, Clone, PartialEq)]
pub struct Blades {
    /// The nodes, blade after blade; within a blade node `i + (n_chord + 1)(j + (n_mid + 1) k)`.
    pub nodes: Vec<Vec3>,
    /// The number of blades.
    pub count: usize,
    /// Cells of one blade along `z`, around and in radius.
    pub n: [usize; 3],
}

impl Blades {
    /// The number of nodes of one blade.
    pub fn nodes_per_blade(&self) -> usize {
        self.n.iter().map(|n| n + 1).product()
    }

    /// Node `(i, j, k)` of blade `b`, both counted from 0.
    pub fn node(&self, b: usize, [i, j, k]: [usize; 3]) -> usize {
        b * self.nodes_per_blade() + i + (self.n[0] + 1) * (j + (self.n[1] + 1) * k)
    }
}

/// The blades of the head [`build`] makes from the same parameters, or every problem at the name of its parameter. The
/// limits on the flow mesh's quality are not applied.
pub fn blades(spec: &HeadSpec) -> Result<Blades, Vec<FanError>> {
    let sector = passage(spec)?;
    let (chord, band) = blade_cells(spec);
    let count = if spec.passage { 1 } else { spec.n_blades };
    let pitch = TAU / spec.n_blades.max(2) as f64;
    let mut nodes = Vec::new();
    for copy in 0..count {
        for k in 0..=spec.n_span {
            for j in band.start..=band.end {
                for i in chord.start..=chord.end {
                    let p = sector.grid[i + (sector.n_i + 1) * (j + (sector.n_j + 1) * k)];
                    nodes.push(turned(p, copy, pitch));
                }
            }
        }
    }
    Ok(Blades {
        nodes,
        count,
        n: [spec.n_chord, spec.n_mid, spec.n_span],
    })
}

/// The mesh of the head (ADR 1489 D7) and its quality, or every problem at the name of its parameter.
pub fn build(spec: &HeadSpec) -> Result<(Mesh, QualitySummary), Vec<FanError>> {
    let sector = passage(spec)?;
    let passages = spec.n_blades.max(2);
    let pitch = TAU / passages as f64;
    let copies = if spec.passage { 1 } else { passages };
    let (nodes, radii) = rotor_nodes(spec, &sector, pitch);

    let (n_i, n_j) = (sector.n_i, sector.n_j);
    let n_k = spec.n_span + spec.n_gap;
    let mut parts = Parts::default();
    let rotor = Block {
        nodes: &nodes,
        n: [n_i, n_j, n_k],
        copies,
        pitch,
        closed: !spec.passage,
    };
    let (chord, band) = blade_cells(spec);
    parts.add(&rotor, [2, 4], |copy, i, j, k| {
        copy < spec.n_blades && k < spec.n_span && chord.contains(&i) && band.contains(&j)
    });
    let n_rotor = parts.cells.len();

    // D5: the stationary block takes the axial columns of the interface
    let n_t = spec.around().1;
    let at_interface = (n_i + 1) * (n_j + 1) * n_k;
    let (width, last) = (spec.r_outer - spec.r_interface, radii[n_k] - radii[n_k - 1]);
    if spec.n_outer > 1 && last >= width {
        return Err(vec![bad(
            "n_outer",
            format!("{} cells do not fit between r_interface and r_outer: the rotor's cell at the interface is {last:e} m high, the block {width:e} m", spec.n_outer),
        )]);
    }
    let mut ring = Vec::with_capacity((n_i + 1) * (n_t + 1) * (spec.n_outer + 1));
    for x in one_ratio(width, spec.n_outer, last) {
        for j in 0..=n_t {
            let theta = pitch * (j as f64 / n_t as f64 - 0.5);
            ring.extend((0..=n_i).map(|i| polar(spec.r_interface + x, theta, nodes[at_interface + i][2])));
        }
    }
    let stator = Block {
        nodes: &ring,
        n: [n_i, n_t, spec.n_outer],
        copies,
        pitch,
        closed: !spec.passage,
    };
    parts.add(&stator, [5, 6], |_, _, _, _| false);

    let none = |m: String| vec![bad("", m)];
    let boundary: Vec<BoundarySpec> = PATCHES
        .iter()
        .zip(parts.faces)
        .filter(|(_, faces)| !faces.is_empty())
        .map(|((name, kind), faces)| BoundarySpec {
            name: (*name).into(),
            kind: kind.clone(),
            faces,
        })
        .collect();
    let n_cells = parts.cells.len();
    let mut mesh = Mesh::from_cell_faces(parts.points, &parts.cells, &boundary).map_err(|e| none(e.to_string()))?;
    for (zone, cells) in [("rotor", 0..n_rotor), ("stator", n_rotor..n_cells)] {
        mesh.add_cell_zone(zone, cells.collect())
            .map_err(|e| none(e.to_string()))?;
    }
    let quality = quality_summary(&mesh);
    if !(quality.min_volume > 0.0) {
        return Err(vec![bad(
            "twist",
            format!(
                "a cell has the volume {:e}: the blade is twisted too much for the cell counts",
                quality.min_volume
            ),
        )]);
    }
    if !(quality.max_non_orthogonality <= MAX_NON_ORTHOGONALITY) {
        return Err(vec![bad(
            "twist",
            format!(
                "the mesh is {:.1} degrees non-orthogonal, and a run is refused above {MAX_NON_ORTHOGONALITY}; use less twist, a wider gap to the interface or other cell counts",
                quality.max_non_orthogonality
            ),
        )]);
    }
    Ok((mesh, quality))
}

/// The angle of one passage of `n_blades` [deg].
pub fn passage_angle(n_blades: usize) -> f64 {
    360.0 / n_blades as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    /// M5 of ADR 1489: the closed plate passes, and a triangle taken out leaves three free edges.
    #[test]
    fn m5_an_open_blade_surface_is_refused() {
        let spec = HeadSpec {
            twist: vec![40.0, 20.0],
            ..HeadSpec::default()
        };
        let s = plate_surface(&spec.stations());
        // the plate has the volume chord x thickness x span
        let volume = 0.3 * 0.03 * 0.8;
        assert!(
            (s.enclosed_volume() / volume - 1.0).abs() < 0.02,
            "{}",
            s.enclosed_volume()
        );
        assert_eq!(check_closed(&s), Ok(()));
        let mut open = s.clone();
        open.tris.remove(10);
        let m = check_closed(&open).unwrap_err();
        println!("M5: {m}");
        assert!(m.starts_with("MG005") && m.contains(": 3 free edges"), "{m}");
    }

    #[test]
    fn the_cells_are_counted_before_the_build() {
        for (n_blades, passage) in [(1, false), (2, false), (3, true)] {
            let spec = HeadSpec {
                n_blades,
                passage,
                n_theta_outer: 7,
                ..HeadSpec::default()
            };
            let (mesh, _) = build(&spec).unwrap();
            assert_eq!(mesh.n_cells() as u64, spec.cells(), "{n_blades} {passage}");
        }
    }

    #[test]
    fn one_ratio_fills_the_length() {
        for (len, n, h) in [(0.3, 5, 0.02), (0.3, 3, 0.2), (1.0, 1, 0.1)] {
            let x = one_ratio(len, n, h);
            assert_eq!((x.len(), x[n]), (n + 1, len));
            assert!(x.windows(2).all(|w| w[1] > w[0]), "{x:?}");
            assert!(n == 1 || (x[1] / h - 1.0).abs() < 1e-9, "{x:?}");
        }
        assert!((passage_angle(3).to_radians() - TAU / 3.0).abs() < 1e-14);
    }
}

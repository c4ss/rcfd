//! F-1006 (ADR 1070, which carries ADR 1040 D1 to D4): the exported page draws the panel kinds `picture` and
//! `mesh_picture` of F-984 (ADR 0854) and a `field` panel that names a case (F-986, ADR 0859), which `export_view`
//! refused before. Each method returns one panel's output; `panel_html` dispatches to them.
//!
//! A picture is the engine's (`derive::derive`, the arguments built from the panel as the Studio's data port receives
//! them), read back from its GLB and drawn as inline SVG; its hooks carry the counts the Studio's own hooks show
//! (`glb.ts`: `isoOf`, `cutOf`, `linesOf`).

use super::*;
use rcfd_post::picture::{mesh_layers, read_primitives, store_surface, Attribute, Layers, Primitive, FRONT_SIGN};

/// Axis names, as a panel and the engine write them.
const AXES: [&str; 3] = ["x", "y", "z"];
/// Seeds of a streamline picture with no `seeds` (the Studio's `n ?? 15`, Canvas.tsx).
const SEEDS: u64 = 15;
/// The Studio's streamline steps (`maxSteps: 2000`, FieldViewport.tsx `streamArgs`).
const STREAM_STEPS: u64 = 2000;
/// Margin of a 3D picture's view box, as `projected`'s.
const PAD: f64 = 14.0;

/// An orthographic projection of a store's bounds onto the picture's view box: face-on along the thin axis of a 2D
/// store, the Studio's `(1, -1.6, 1.1)` direction for a 3D one.
struct Ortho {
    view: [f64; 3],
    right: [f64; 3],
    up: [f64; 3],
    umin: f64,
    vmax: f64,
    scale: f64,
    pad: f64,
    width: f64,
    height: f64,
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn unit(v: [f64; 3]) -> [f64; 3] {
    let m = dot(v, v).sqrt().max(1e-30);
    [v[0] / m, v[1] / m, v[2] / m]
}

impl Ortho {
    fn of(l: &Layers) -> Ortho {
        let (view, right, up, pad) = if l.two_d {
            let w = l.thin;
            let sign = FRONT_SIGN[w];
            let (mut a, mut b) = ((w + 1) % 3, (w + 2) % 3);
            if sign < 0.0 {
                std::mem::swap(&mut a, &mut b);
            }
            let (mut view, mut right, mut up) = ([0.0; 3], [0.0; 3], [0.0; 3]);
            view[w] = sign;
            right[a] = 1.0;
            up[b] = 1.0;
            (view, right, up, 0.0)
        } else {
            let view = unit([1.0, -1.6, 1.1]);
            let right = unit(cross([0.0, 0.0, 1.0], view));
            (view, right, cross(view, right), PAD)
        };
        let (mut umin, mut umax, mut vmin, mut vmax) =
            (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
        for k in 0..8 {
            let c = [0, 1, 2].map(|d| if (k >> d) & 1 == 0 { l.min[d] } else { l.max[d] });
            umin = umin.min(dot(c, right));
            umax = umax.max(dot(c, right));
            vmin = vmin.min(dot(c, up));
            vmax = vmax.max(dot(c, up));
        }
        let (ru, rv) = ((umax - umin).max(1e-30), (vmax - vmin).max(1e-30));
        let scale = ((PIC_W - 2.0 * pad) / ru).min((PIC_H - 2.0 * pad) / rv);
        Ortho {
            view,
            right,
            up,
            umin,
            vmax,
            scale,
            pad,
            width: ru * scale + 2.0 * pad,
            height: rv * scale + 2.0 * pad,
        }
    }

    fn at(&self, p: [f64; 3]) -> [f64; 2] {
        [
            self.pad + (dot(p, self.right) - self.umin) * self.scale,
            self.pad + (self.vmax - dot(p, self.up)) * self.scale,
        ]
    }

    fn depth(&self, p: &[[f64; 3]; 3]) -> f64 {
        (dot(p[0], self.view) + dot(p[1], self.view) + dot(p[2], self.view)) / 3.0
    }

    fn facing(&self, p: &[[f64; 3]; 3]) -> bool {
        let u = [p[1][0] - p[0][0], p[1][1] - p[0][1], p[1][2] - p[0][2]];
        let v = [p[2][0] - p[0][0], p[2][1] - p[0][1], p[2][2] - p[0][2]];
        dot(cross(u, v), self.view) > 0.0
    }
}

fn f32s(p: &Primitive, k: &str) -> Vec<f32> {
    match p.attributes.get(k) {
        Some(Attribute::F32(v, _)) => v.clone(),
        _ => Vec::new(),
    }
}

fn u32s(p: &Primitive, k: &str) -> Vec<u32> {
    match p.attributes.get(k) {
        Some(Attribute::U32(v)) => v.clone(),
        _ => Vec::new(),
    }
}

fn corner(pos: &[f32], v: usize) -> [f64; 3] {
    [0, 1, 2].map(|k| f64::from(pos.get(3 * v + k).copied().unwrap_or(f32::NAN)))
}

/// The vertex list of a triangle primitive (its indices, else 0, 1, 2, ...), as the Studio's `isoOf` reads it.
fn vertex_list(p: &Primitive) -> Vec<u32> {
    p.indices
        .clone()
        .unwrap_or_else(|| (0..(f32s(p, "POSITION").len() / 3) as u32).collect())
}

/// The Studio's first rake of a store (`derived.ts` `startRake`): the in-plane axis other than the longest (2D), else
/// the longest's next.
fn start_axis(l: &Layers) -> usize {
    let axes: Vec<usize> = (0..3).filter(|&k| !l.two_d || k != l.thin).collect();
    let ext = |k: usize| l.max[k] - l.min[k];
    let longest = axes
        .iter()
        .copied()
        .fold(axes[0], |b, k| if ext(k) > ext(b) { k } else { b });
    axes.iter().copied().find(|&k| k != longest).unwrap_or(longest)
}

/// The rake's ends (`derived.ts` `rakeEnds`): 2 % inside the box along `axis`, at the middle of the other two.
fn rake_ends(l: &Layers, axis: usize) -> ([f64; 3], [f64; 3]) {
    let mid = [0, 1, 2].map(|k| 0.5 * (l.min[k] + l.max[k]));
    let (mut p0, mut p1) = (mid, mid);
    let span = l.max[axis] - l.min[axis];
    p0[axis] = l.min[axis] + 0.02 * span;
    p1[axis] = l.max[axis] - 0.02 * span;
    (p0, p1)
}

fn axis_of(p: &Value) -> Option<usize> {
    p["axis"].as_str().and_then(|a| AXES.iter().position(|x| *x == a))
}

/// The `derive` arguments of a picture panel (ADR 1070 D2), as the Studio asks for its picture; `None` when the Studio
/// asks for none (a `cut_surface` with no cut and no arrows).
pub(super) fn derive_args(p: &Value, l: &Layers) -> Option<Value> {
    let field = p["field"].clone();
    match p["picture"].as_str().unwrap_or_default() {
        "iso" => Some(json!({"kind": "iso", "field": field, "level": p["level"]})),
        "slice" => Some(json!({
            "kind": "slice", "field": field, "axis": AXES[axis_of(p).unwrap_or(0)],
            "at": p["at"].as_f64().unwrap_or(0.0)
        })),
        "cut_surface" => {
            let vectors = p["vectors"] == json!(true);
            let mut a = json!({"kind": "cut_surface", "field": field});
            if let Some(k) = axis_of(p) {
                a["axis"] = json!(AXES[k]);
                a["at"] = json!(f64::from(p["at"].as_f64().unwrap_or(0.0) as f32));
                a["keep"] = json!(p["keep"].as_str().unwrap_or("below"));
            } else if !vectors {
                return None;
            }
            if vectors {
                a["vectors"] = json!(true);
            }
            Some(a)
        }
        _ => {
            let axis = axis_of(p).unwrap_or_else(|| start_axis(l));
            let (p0, p1) = rake_ends(l, axis);
            let n = p["seeds"].as_u64().unwrap_or(SEEDS);
            Some(json!({
                "kind": "streamlines", "field": field,
                "seeds": {"rake": {"p0": p0, "p1": p1, "n": n}},
                "direction": "both", "max_steps": STREAM_STEPS
            }))
        }
    }
}

impl Workspace {
    /// ADR 1070 D2: a `picture` panel, the engine's picture of the run's snapshot drawn over the store's surface.
    pub(super) fn picture_html(&self, p: &Value) -> Result<PanelOutput, RpcError> {
        let run = p["run"].as_str().unwrap_or_default().to_string();
        let field = p["field"].as_str().unwrap_or_default().to_string();
        let kind = p["picture"].as_str().unwrap_or_default().to_string();
        let rel = format!("runs/{run}/fields");
        let tserr = |x: &dyn std::fmt::Display| err(INTERNAL, format!("{rel}: {x}"));
        let mut r = rcfd_tsstore::Reader::open(&self.project.root().join(&rel)).map_err(|x| tserr(&x))?;
        let n = r.snapshots().len();
        let snap = p["snapshot"]
            .as_u64()
            .map(|x| x as usize)
            .unwrap_or(n.saturating_sub(1));
        let mesh = r.mesh_at(snap).map_err(|x| tserr(&x))?;
        let surf = store_surface(&mesh).map_err(|x| err(INTERNAL, x.to_string()))?;
        let layers = mesh_layers(&surf, mesh.n_cells());
        let values: Vec<f32> = r
            .read_field(snap, &field)
            .map_err(|x| tserr(&x))?
            .iter()
            .map(|&v| v as f32)
            .collect();
        let (mut lo, mut hi) = (f32::INFINITY, f32::NEG_INFINITY);
        for &v in values.iter().filter(|v| v.is_finite()) {
            lo = lo.min(v);
            hi = hi.max(v);
        }
        let args = derive_args(p, &layers);
        let prims = match &args {
            Some(a) => {
                let d = crate::derive::derive(&mut r, snap, a)?;
                read_primitives(&d.glb).map_err(|x| err(INTERNAL, x))?.1
            }
            None => Vec::new(),
        };
        let o = Ortho::of(&layers);
        let mut svg = format!(
            "<svg class=\"xv-picture\" viewBox=\"0 0 {:.1} {:.1}\" role=\"img\" aria-label=\"{} of {} of {} at snapshot {snap}\">",
            o.width,
            o.height,
            esc(&kind),
            esc(&field),
            esc(&run)
        );
        for t in 0..surf.n_triangles() {
            let c = [0, 1, 2].map(|k| surf.corner(t, k).map(f64::from));
            if o.facing(&c) {
                svg.push_str(&format!(
                    "<polygon class=\"xv-env-tri\" points=\"{}\"/>",
                    points(&c.map(|q| o.at(q)))
                ));
            }
        }
        let mut hooks = String::new();
        let tri = prims.iter().find(|q| q.mode == 4);
        if let Some(q) = tri {
            let pos = f32s(q, "POSITION");
            let cells = u32s(q, "_CELL");
            let idx = vertex_list(q);
            let mut tris: Vec<(f64, [[f64; 3]; 3], f32)> = idx
                .chunks_exact(3)
                .map(|v| {
                    let c = [0, 1, 2].map(|k| corner(&pos, v[k] as usize));
                    let value = cells
                        .get(v[0] as usize)
                        .and_then(|&cell| values.get(cell as usize))
                        .copied()
                        .unwrap_or(f32::NAN);
                    (o.depth(&c), c, value)
                })
                .collect();
            tris.sort_by(|x, y| x.0.total_cmp(&y.0));
            for (_, c, v) in &tris {
                svg.push_str(&format!(
                    "<polygon points=\"{}\" fill=\"{}\"/>",
                    points(&c.map(|q| o.at(q))),
                    lut_hex(lut_index(*v, lo, hi))
                ));
            }
            if kind == "iso" || kind == "slice" {
                hooks.push_str(&format!(" data-{kind}=\"{}\"", idx.len() / 3));
            }
        }
        for q in prims.iter().filter(|q| q.mode == 3) {
            let pos = f32s(q, "POSITION");
            let pts: Vec<String> = (0..pos.len() / 3)
                .map(|v| {
                    let [x, y] = o.at(corner(&pos, v));
                    format!("{x:.1},{y:.1}")
                })
                .collect();
            svg.push_str(&format!(
                "<polyline points=\"{}\" fill=\"none\" stroke=\"currentColor\"/>",
                pts.join(" ")
            ));
        }
        let segs = prims.iter().find(|q| q.mode == 1);
        if let Some(q) = segs {
            let pos = f32s(q, "POSITION");
            let mut d = String::new();
            for s in 0..pos.len() / 6 {
                let [x0, y0] = o.at(corner(&pos, 2 * s));
                let [x1, y1] = o.at(corner(&pos, 2 * s + 1));
                d.push_str(&format!("M{x0:.1} {y0:.1}L{x1:.1} {y1:.1}"));
            }
            svg.push_str(&format!("<path d=\"{d}\" fill=\"none\" stroke=\"currentColor\"/>"));
        }
        svg.push_str("</svg>");
        if let Some(a) = args.as_ref().filter(|_| kind == "cut_surface") {
            if let Some(k) = a["axis"].as_str().and_then(|x| AXES.iter().position(|y| *y == x)) {
                hooks.push_str(&format!(
                    " data-cut=\"{k} {} {}\"",
                    num(a["at"].as_f64().unwrap_or(f64::NAN)),
                    esc(a["keep"].as_str().unwrap_or_default())
                ));
            }
            if a["vectors"] == json!(true) {
                let arrows = segs.and_then(|q| q.extras["arrows"].as_u64()).unwrap_or(0);
                hooks.push_str(&format!(" data-arrows=\"{arrows}\""));
            }
        }
        if kind == "streamlines" {
            hooks.push_str(&format!(
                " data-streamlines=\"{}\"",
                prims.iter().filter(|q| q.mode == 3).count()
            ));
        }
        let args_text = args.as_ref().map(|a| a.to_string()).unwrap_or_else(|| "none".into());
        Ok(PanelOutput {
            glance: format!(
                "<div class=\"xv-derived\" data-picture=\"{}\" data-run=\"{}\" data-field=\"{}\" data-snapshot=\"{snap}\"{hooks}>{svg}</div>\n",
                esc(&kind),
                esc(&run),
                esc(&field)
            ),
            audit_facts: Some(format!(
                "The {} picture of {} of {} at snapshot {snap}, by derive with {}.",
                esc(&kind),
                esc(&field),
                esc(&run),
                esc(&args_text)
            )),
            sources: vec![format!("{rel}/store.rts")],
        })
    }

    /// ADR 1070 D3: a `mesh_picture` panel, the mesh of the case `{mesh: {source: "file", file}}` drawn as the `mesh`
    /// arm of a case draws it.
    pub(super) fn mesh_picture_html(&self, p: &Value) -> Result<PanelOutput, RpcError> {
        let m = p["mesh"].as_str().unwrap_or_default().replace('\\', "/");
        let case =
            Case::from_json_in(&json!({"mesh": {"source": "file", "file": m}}), self.project.root()).map_err(|d| {
                err(
                    INTERNAL,
                    format!("{m}: {}", d.first().map(|d| d.message.clone()).unwrap_or_default()),
                )
            })?;
        let (mesh, _) = self.build_case_mesh(&m, &case)?;
        let surf = store_surface(&mesh).map_err(|x| err(INTERNAL, x.to_string()))?;
        let proj = projected(&surf, &mesh);
        let mut svg = format!(
            "<svg class=\"xv-picture\" viewBox=\"0 0 {:.1} {:.1}\" role=\"img\" aria-label=\"the mesh {}\">",
            proj.width,
            proj.height,
            esc(&m)
        );
        for c in &proj.wire {
            svg.push_str(&format!("<polygon class=\"xv-env-tri\" points=\"{}\"/>", points(c)));
        }
        for ((t, c), shade) in proj.order.iter().zip(&proj.tris).zip(&proj.shades) {
            let cls = if *t == usize::MAX { "xv-hub-cap" } else { "xv-mesh-tri" };
            svg.push_str(&format!(
                "<polygon class=\"{cls}\" data-s=\"{shade:.2}\" points=\"{}\"/>",
                points(c)
            ));
        }
        svg.push_str("</svg>");
        Ok(PanelOutput {
            glance: format!(
                "<div class=\"xv-mesh\" data-mesh=\"{}\" data-triangles=\"{}\" data-cells=\"{}\">{svg}<div class=\"xv-keys\"><span class=\"xv-num\">{} cells</span></div></div>\n",
                esc(&m),
                surf.n_triangles(),
                mesh.n_cells(),
                mesh.n_cells()
            ),
            audit_facts: Some(format!(
                "The mesh {}: {} cells, {} surface triangles ({} facing the viewer drawn).",
                esc(&m),
                mesh.n_cells(),
                surf.n_triangles(),
                proj.tris.len()
            )),
            sources: vec![m],
        })
    }

    /// ADR 1070 D4: a `field` panel of a case, the `field` panel of the case's newest run, or "no run yet".
    pub(super) fn case_field_html(
        &self,
        p: &Value,
        i: usize,
        runs: &[Value],
        settings: &[Value],
    ) -> Result<PanelOutput, RpcError> {
        let kase = p["case"].as_str().unwrap_or_default().replace('\\', "/");
        match followed_run(runs, &kase) {
            Some(run) => {
                let inner =
                    self.panel_html(&json!({"kind": "field", "run": run, "field": p["field"]}), i, runs, settings)?;
                Ok(PanelOutput {
                    glance: format!(
                        "<div class=\"xv-follow\" data-case=\"{}\" data-follow-run=\"{}\">{}</div>\n",
                        esc(&kase),
                        esc(&run),
                        inner.glance
                    ),
                    audit_facts: inner.audit_facts,
                    sources: inner.sources,
                })
            }
            None => Ok(PanelOutput {
                glance: format!(
                    "<div class=\"xv-follow\" data-case=\"{}\" data-follow-run=\"\"><span class=\"xv-keys\">no run yet</span></div>\n",
                    esc(&kase)
                ),
                audit_facts: Some(format!("No run of {} yet.", esc(&kase))),
                sources: vec![kase],
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FAN: &str = "r-20261030T223519-0489";
    const RUN: &str = "r-20261028T152641-3900";
    const RE100: &str = "cases/cavity-re100.toml";
    const FAN_CASE: &str = "cases/fan01-passage-upwind.toml";

    fn repo() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    fn copy_dir(from: &Path, to: &Path) {
        std::fs::create_dir_all(to).unwrap();
        for e in std::fs::read_dir(from).unwrap().flatten() {
            let t = to.join(e.file_name());
            if e.file_type().unwrap().is_dir() {
                copy_dir(&e.path(), &t);
            } else {
                std::fs::copy(e.path(), t).unwrap();
            }
        }
    }

    /// ADR 1070: the f1006 project of the registered set.
    fn f1006_project(tag: &str) -> (PathBuf, Workspace) {
        let dir = std::env::temp_dir().join(format!("rcfd-f1006-unit-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        copy_dir(&repo().join("example-projects/quick-start"), &dir);
        let fan = repo().join("example-projects/axial-fan");
        std::fs::copy(fan.join(FAN_CASE), dir.join(FAN_CASE)).unwrap();
        copy_dir(&fan.join("runs").join(FAN), &dir.join("runs").join(FAN));
        std::fs::copy(
            repo().join("crates/rcfd-io/tests/data/hex_v2.2_ascii.msh"),
            dir.join("meshes/hex.msh"),
        )
        .unwrap();
        std::fs::copy(dir.join(RE100), dir.join("cases/norun.toml")).unwrap();
        let ws = Workspace::open(&dir).unwrap();
        (dir, ws)
    }

    /// ADR 1070: the view Y.
    fn view_y() -> Value {
        json!({"version": 1, "layout": {"columns": 2}, "panels": [
            {"kind": "picture", "run": FAN, "field": "p", "picture": "iso", "level": 0},
            {"kind": "picture", "run": FAN, "field": "p", "picture": "slice", "axis": "z", "at": 0.2},
            {"kind": "picture", "run": FAN, "field": "p", "picture": "cut_surface", "axis": "z", "at": 0.2, "keep": "below", "vectors": true},
            {"kind": "picture", "run": FAN, "field": "p", "picture": "streamlines", "seeds": 10},
            {"kind": "mesh_picture", "mesh": "meshes/hex.msh"},
            {"kind": "field", "case": RE100, "field": "p"},
            {"kind": "field", "case": FAN_CASE, "field": "p"},
            {"kind": "picture", "run": RUN, "field": "p", "picture": "cut_surface", "vectors": true}
        ]})
    }

    fn attr(glance: &str, k: &str) -> Option<String> {
        let at = glance.find(&format!(" {k}=\""))? + k.len() + 3;
        Some(glance[at..at + glance[at..].find('"')?].to_string())
    }

    fn layers_of(ws: &Workspace, run: &str) -> Layers {
        let mut r = rcfd_tsstore::Reader::open(&ws.project.root().join(format!("runs/{run}/fields"))).unwrap();
        let mesh = r.mesh().unwrap();
        mesh_layers(&store_surface(&mesh).unwrap(), mesh.n_cells())
    }

    /// U1: panels 0 to 3 and 7 of Y; each hook the engine's count of `derive_dir` with the same arguments.
    #[test]
    fn u1_f1006_picture_panels_are_drawn() {
        let (dir, ws) = f1006_project("u1");
        let y = view_y();
        let mut got = Vec::new();
        for i in [0usize, 1, 2, 3, 7] {
            let p = &y["panels"][i];
            let run = p["run"].as_str().unwrap();
            let out = ws.picture_html(p).unwrap();
            let mut a = derive_args(p, &layers_of(&ws, run)).unwrap();
            a["snapshot"] = json!(
                rcfd_tsstore::Reader::open(&dir.join(format!("runs/{run}/fields")))
                    .unwrap()
                    .snapshots()
                    .len()
                    - 1
            );
            let d = crate::derive::derive_dir(&dir.join(format!("runs/{run}/fields")), &a).unwrap();
            got.push((i, out.glance, d.summary));
        }
        let _ = std::fs::remove_dir_all(&dir);
        let mut drawn = 0;
        for (i, g, s) in &got {
            eprintln!(
                "U1 panel {i}: iso {:?} slice {:?} cut {:?} arrows {:?} streamlines {:?}; engine triangles {} arrows {} lines_drawn {}; svg {}",
                attr(g, "data-iso"),
                attr(g, "data-slice"),
                attr(g, "data-cut"),
                attr(g, "data-arrows"),
                attr(g, "data-streamlines"),
                s["triangles"],
                s["stats"]["vectors"]["arrows"],
                s["lines_drawn"],
                g.matches("<svg").count()
            );
            match i {
                0 => assert_eq!(attr(g, "data-iso"), Some(s["triangles"].to_string()), "U1 panel 0"),
                1 => assert_eq!(attr(g, "data-slice"), Some(s["triangles"].to_string()), "U1 panel 1"),
                2 | 7 => {
                    assert_eq!(
                        attr(g, "data-arrows"),
                        Some(s["stats"]["vectors"]["arrows"].to_string()),
                        "U1 panel {i}"
                    );
                }
                _ => assert_eq!(
                    attr(g, "data-streamlines"),
                    Some(s["lines_drawn"].to_string()),
                    "U1 panel 3"
                ),
            }
            if *i == 2 {
                assert_eq!(
                    attr(g, "data-cut"),
                    Some(format!("2 {} below", num(f64::from(0.2f32)))),
                    "U1 panel 2 data-cut"
                );
            }
            assert_eq!(g.matches("<svg").count(), 1, "U1 panel {i}: one svg");
            drawn += 1;
        }
        assert_eq!(drawn, 5);
    }

    /// U2: panel 4 of Y, the hex mesh of 64 cells.
    #[test]
    fn u2_f1006_a_mesh_picture_is_drawn() {
        let (dir, ws) = f1006_project("u2");
        // ADR 1113: the case's folder spelt as the project root is (canonical), which a runner's temp folder is not.
        let dir = rcfd_project::paths::canonicalize(&dir).unwrap();
        let out = ws.mesh_picture_html(&view_y()["panels"][4]).unwrap();
        let case = Case::from_json_in(&json!({"mesh": {"source": "file", "file": "meshes/hex.msh"}}), &dir).unwrap();
        let (mesh, _) = ws.build_case_mesh("meshes/hex.msh", &case).unwrap();
        let n = store_surface(&mesh).unwrap().n_triangles();
        let _ = std::fs::remove_dir_all(&dir);
        let g = &out.glance;
        let text = g[g.find("<span class=\"xv-num\">").unwrap() + 21..].to_string();
        eprintln!(
            "U2: data-cells {:?}, data-triangles {:?} (surface {n}), text {:?}",
            attr(g, "data-cells"),
            attr(g, "data-triangles"),
            &text[..text.find('<').unwrap()]
        );
        assert_eq!(attr(g, "data-cells").as_deref(), Some("64"));
        assert_eq!(attr(g, "data-triangles"), Some(n.to_string()));
        assert!(text.starts_with("64 cells"));
    }

    /// U3: panels 5 and 6 of Y, and a case with no run.
    #[test]
    fn u3_f1006_a_case_field_panel_is_the_newest_runs() {
        let (dir, ws) = f1006_project("u3");
        let runs = ws.run_entries().unwrap();
        let y = view_y();
        let mut got = Vec::new();
        for i in [5usize, 6] {
            let p = &y["panels"][i];
            let out = ws.case_field_html(p, i, &runs, &[]).unwrap();
            let want = followed_run(&runs, p["case"].as_str().unwrap()).unwrap();
            let inner = ws
                .panel_html(&json!({"kind": "field", "run": want, "field": "p"}), i, &runs, &[])
                .unwrap();
            got.push((i, out.glance, want, inner.glance));
        }
        let none = ws
            .case_field_html(
                &json!({"kind": "field", "case": "cases/norun.toml", "field": "p"}),
                8,
                &runs,
                &[],
            )
            .unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        for (i, g, want, inner) in &got {
            eprintln!(
                "U3 panel {i}: data-follow-run {:?} (followed_run {want}); inner {} bytes, equal {}",
                attr(g, "data-follow-run"),
                inner.len(),
                g.contains(inner.as_str())
            );
            assert_eq!(
                attr(g, "data-follow-run").as_deref(),
                Some(want.as_str()),
                "U3 panel {i}"
            );
            let head = format!(
                "<div class=\"xv-follow\" data-case=\"{}\" data-follow-run=\"{}\">",
                esc(y["panels"][*i]["case"].as_str().unwrap()),
                want
            );
            assert_eq!(
                *g,
                format!("{head}{inner}</div>\n"),
                "U3 panel {i}: the field arm's glance"
            );
        }
        eprintln!("U3 norun: {}", none.glance.trim());
        assert_eq!(attr(&none.glance, "data-follow-run").as_deref(), Some(""));
        assert!(!none.glance.contains("<svg"));
    }
}

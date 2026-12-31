// F-1421 (ADR 1533 D8, D9): the 3D picture of a scene: one three.js object per named object, each with its own colour
// range and opacity, and one camera (./camera.ts).
//
// It holds no renderer (ScenePage.tsx hands the group to the canvas of FieldCanvas.tsx), so camera and controls work in a
// window that cannot draw.
import * as THREE from 'three/webgpu';
import { attribute, vec3 } from 'three/tsl';
import { palette } from '../design/tokens.js';
import type { Vec3 } from '../field/camera.js';
import { colourRange } from '../field/colormap.js';
import { fieldMaterial, lutTexture, raw, type Material } from '../field/FieldCanvas.js';
import { SceneCamera } from './camera.js';
import type { Part } from './load.js';

/** The table of ./../field/colormap.ts, one texture for the window. */
let lut: THREE.DataTexture | null = null;

/** A plain body has no values: each triangle is shaded by its slope to this direction, so that its shape is seen. */
const LIGHT: Vec3 = [0.4, -0.6, 0.69];
export function shades(p: Float32Array): Float32Array<ArrayBuffer> {
  const out = new Float32Array(p.length / 3);
  for (let i = 0; i + 8 < p.length; i += 9) {
    const [ax, ay, az] = [p[i + 3]! - p[i]!, p[i + 4]! - p[i + 1]!, p[i + 5]! - p[i + 2]!];
    const [bx, by, bz] = [p[i + 6]! - p[i]!, p[i + 7]! - p[i + 1]!, p[i + 8]! - p[i + 2]!];
    const n = [ay * bz - az * by, az * bx - ax * bz, ax * by - ay * bx];
    const l = Math.hypot(n[0]!, n[1]!, n[2]!) || 1;
    out.fill(0.6 + 0.4 * Math.abs((n[0]! * LIGHT[0] + n[1]! * LIGHT[1] + n[2]! * LIGHT[2]) / l), i / 3, i / 3 + 3);
  }
  return out;
}

export interface Style {
  readonly range: readonly [number, number] | null;
  readonly opacity: number;
}

/** How much of its opacity an object keeps that lies before a reading, and the opacity of a surface that was read. */
const FAINT = 0.25;
const LIT = 0.35;
/** A place this near to an object, as a part of the way to it, lies on it. */
const NEAR = 1e-3;

interface Shown {
  readonly object: THREE.Mesh | THREE.LineSegments;
  readonly material: THREE.MeshBasicNodeMaterial | THREE.LineBasicNodeMaterial;
  /** The colour range's uniforms; null for a plain body. */
  readonly field: Material | null;
  /** F-1596: the sides of its cells, a child of the object, so that they come and go with it. */
  readonly edges: THREE.LineSegments<THREE.BufferGeometry, THREE.LineBasicNodeMaterial> | null;
}

/** The object with the sides of its cells; its own faces lie a little behind them. */
function withEdges(s: Omit<Shown, 'edges'>, at: Part['edges']): Shown {
  if (!at) return { ...s, edges: null };
  const g = new THREE.BufferGeometry();
  g.setAttribute('position', new THREE.BufferAttribute(at, 3));
  g.computeBoundingSphere();
  const m = new THREE.LineBasicNodeMaterial();
  const ink = raw(palette.ink);
  m.colorNode = vec3(ink.r, ink.g, ink.b);
  Object.assign(s.material, { polygonOffset: true, polygonOffsetFactor: 1, polygonOffsetUnits: 1 });
  const edges = new THREE.LineSegments(g, m);
  s.object.add(edges);
  return { ...s, edges };
}

function make(part: Part): Omit<Shown, 'edges'> {
  const g = new THREE.BufferGeometry();
  g.setAttribute('position', new THREE.BufferAttribute(part.positions, 3));
  g.setAttribute('scalar', new THREE.BufferAttribute(part.scalars ?? shades(part.positions), 1));
  g.computeBoundingSphere();
  if (!part.scalars) {
    const m = new THREE.MeshBasicNodeMaterial({ side: THREE.DoubleSide });
    const body = raw(palette.silver);
    m.colorNode = vec3(body.r, body.g, body.b).mul(attribute('scalar', 'float'));
    return { object: new THREE.Mesh(g, m), material: m, field: null };
  }
  const field = fieldMaterial((lut ??= lutTexture()));
  if (part.kind === 'triangles') return { object: new THREE.Mesh(g, field.material), material: field.material, field };
  const m = new THREE.LineBasicNodeMaterial();
  m.colorNode = field.material.colorNode;
  return { object: new THREE.LineSegments(g, m), material: m, field };
}

export class ScenePicture extends SceneCamera {
  readonly group = new THREE.Group();
  /** The canvas draws it (set while there is one). */
  onDraw: () => void = () => undefined;
  private readonly shown = new Map<string, Shown>();
  private readonly ray = new THREE.PerspectiveCamera();
  /** F-1597 (ADR 1682 D7): the objects that lie before a reading, and what was asked for each object. */
  private faint: ReadonlySet<string> = new Set();
  private readonly styles = new Map<string, Style>();
  private lit: THREE.Mesh<THREE.BufferGeometry, THREE.MeshBasicNodeMaterial> | null = null;

  put(name: string, part: Part, style: Style): void {
    this.drop(name);
    const s = withEdges(make(part), part.edges);
    s.object.name = name;
    this.shown.set(name, s);
    this.group.add(s.object);
    this.style(name, style);
  }

  style(name: string, asked: Style): void {
    const s = this.shown.get(name);
    if (!s) return;
    this.styles.set(name, asked);
    const { range } = asked;
    const opacity = asked.opacity * (this.faint.has(name) ? FAINT : 1);
    if (s.field && range) {
      const r = colourRange(range[0], range[1]);
      s.field.lo.value = r.loF32;
      s.field.inv.value = r.invF32;
    }
    const clear = opacity < 1;
    for (const m of s.edges ? [s.material, s.edges.material] : [s.material]) {
      if (m.transparent !== clear) m.needsUpdate = true;
      m.transparent = clear;
      m.depthWrite = !clear;
      m.opacity = opacity;
    }
    this.onChange();
  }

  drop(name: string): void {
    const s = this.shown.get(name);
    if (!s) return;
    this.shown.delete(name);
    this.styles.delete(name);
    this.group.remove(s.object);
    s.object.geometry.dispose();
    s.material.dispose();
    s.edges?.geometry.dispose();
    s.edges?.material.dispose();
    this.onChange();
  }

  /** The objects drawn faint, in place of those before. */
  fade(names: readonly string[]): void {
    const was = this.faint;
    this.faint = new Set(names);
    for (const [n, s] of [...this.styles]) if (was.has(n) !== this.faint.has(n)) this.style(n, s);
  }

  /** The names of the objects drawn faint. */
  get faded(): readonly string[] {
    return [...this.faint];
  }

  /** The surface that was read, laid lightly over the picture; null takes it away. */
  light(part: Part | null): void {
    if (this.lit) {
      this.group.remove(this.lit);
      this.lit.geometry.dispose();
      this.lit.material.dispose();
      this.lit = null;
    }
    if (part) {
      const g = new THREE.BufferGeometry();
      g.setAttribute('position', new THREE.BufferAttribute(part.positions, 3));
      const m = new THREE.MeshBasicNodeMaterial({ side: THREE.DoubleSide, transparent: true, opacity: LIT, depthWrite: false, polygonOffset: true, polygonOffsetFactor: -1, polygonOffsetUnits: -1 });
      const c = raw(palette.orange);
      m.colorNode = vec3(c.r, c.g, c.b);
      this.lit = new THREE.Mesh(g, m);
      this.group.add(this.lit);
    }
    this.onChange();
  }

  /** Whether a surface that was read is laid over the picture. */
  get isLit(): boolean {
    return this.lit !== null;
  }

  /** The objects between `eye` and one of `places`; one that a place lies on is not. */
  before(eye: Vec3, places: readonly Vec3[]): string[] {
    this.group.updateMatrixWorld();
    const rc = new THREE.Raycaster();
    const from = new THREE.Vector3(...eye);
    return [...this.shown].flatMap(([n, { object }]) =>
      object instanceof THREE.Mesh &&
      places.some((p) => {
        const way = new THREE.Vector3(...p).sub(from);
        rc.far = way.length() * (1 - NEAR);
        rc.set(from, way.normalize());
        return rc.intersectObject(object, false).length > 0;
      })
        ? [n]
        : [],
    );
  }

  /** The camera onto a three.js camera. */
  onto(c: THREE.PerspectiveCamera): void {
    const v = this.camera;
    c.position.set(...v.eye);
    c.quaternion.set(...v.rot);
    c.near = v.clip.near;
    c.far = v.clip.far;
    c.fov = v.fov;
    c.aspect = v.aspect;
    c.updateProjectionMatrix();
    c.updateMatrixWorld();
  }

  /** Where a point is in the view, from -1 to 1 each way; null behind the eye. */
  onto2d(p: readonly [number, number, number]): [number, number] | null {
    this.onto(this.ray);
    const v = new THREE.Vector3(...p).applyMatrix4(this.ray.matrixWorldInverse);
    if (v.z >= 0) return null;
    v.applyMatrix4(this.ray.projectionMatrix);
    return [v.x, v.y];
  }

  /** Where the points of a line are in the view; null when one is behind the eye. */
  allOnto2d(line: readonly Vec3[]): readonly (readonly [number, number])[] | null {
    this.onto(this.ray);
    const v = new THREE.Vector3();
    const out: [number, number][] = [];
    for (const p of line) {
      if (v.set(...p).applyMatrix4(this.ray.matrixWorldInverse).z >= 0) return null;
      v.applyMatrix4(this.ray.projectionMatrix);
      out.push([v.x, v.y]);
    }
    return out;
  }

  /** The point of the picture under a point of the view, or null. */
  hit(x: number, y: number): Vec3 | null {
    return this.hitOn(x, y)?.at ?? null;
  }

  /** That point with the object it is on. */
  hitOn(x: number, y: number): { readonly object: string; readonly at: Vec3 } | null {
    this.onto(this.ray);
    const rc = new THREE.Raycaster();
    rc.setFromCamera(new THREE.Vector2(x, y), this.ray);
    this.group.updateMatrixWorld();
    const h = rc.intersectObjects(this.group.children.filter((o) => o instanceof THREE.Mesh && o !== this.lit), false)[0];
    return h ? { object: h.object.name, at: [h.point.x, h.point.y, h.point.z] } : null;
  }
}

// Shapes from formulas, the page's half: `backend/src/geom.rs` is the same code for pictures made
// without a screen. `tests/golden.test.ts` holds both to one set of numbers.

export type V = [number, number, number];
/** Three rows. */
export type M = [V, V, V];

export const add = (a: V, b: V): V => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
export const sub = (a: V, b: V): V => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
export const mul = (a: V, k: number): V => [a[0] * k, a[1] * k, a[2] * k];
export const dot = (a: V, b: V): number => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
export const cross = (a: V, b: V): V => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
export const len = (a: V): number => Math.sqrt(dot(a, a));
export const norm = (a: V): V => {
  const l = len(a);
  return l < 1e-12 ? [0, 1, 0] : mul(a, 1 / l);
};
export const clamp = (x: number, low: number, high: number): number => Math.min(high, Math.max(low, x));
export const smoothstep = (a: number, b: number, x: number): number => {
  const t = clamp((x - a) / (b - a), 0, 1);
  return t * t * (3 - 2 * t);
};
export const rad = (deg: number): number => (deg * Math.PI) / 180;

export const apply = (m: M, p: V): V => [dot(m[0], p), dot(m[1], p), dot(m[2], p)];
export const compose = (a: M, b: M): M => {
  const col = (i: number): V => [b[0][i]!, b[1][i]!, b[2][i]!];
  return a.map((row) => [dot(row, col(0)), dot(row, col(1)), dot(row, col(2))]) as M;
};
/** Turn about x, then y, then z, in degrees. */
export const euler = (r: V): M => {
  const [x, y, z] = r.map(rad) as V;
  const [sx, cx, sy, cy, sz, cz] = [Math.sin(x), Math.cos(x), Math.sin(y), Math.cos(y), Math.sin(z), Math.cos(z)];
  return compose([[cz, -sz, 0], [sz, cz, 0], [0, 0, 1]], compose([[cy, 0, sy], [0, 1, 0], [-sy, 0, cy]], [[1, 0, 0], [0, cx, -sx], [0, sx, cx]]));
};
/** The shortest turn that takes +Y to `a`. */
export const yTo = (a: V): M => {
  const c = a[1];
  if (c < -0.9999) return [[1, 0, 0], [0, -1, 0], [0, 0, -1]];
  const [vx, vz] = [a[2], -a[0]];
  const k = 1 / (1 + c);
  return [[c + vx * vx * k, -vz, vx * vz * k], [vz, c, -vx], [vx * vz * k, vx, c + vz * vz * k]];
};

export class Mesh {
  pos: V[] = [];
  /** The direction a vertex had on the unit shape; the body's pattern is drawn from it. */
  dir: V[] = [];
  nor: V[] = [];
  tri: V[] = [];

  vertex(p: V, d: V): number {
    this.pos.push(p);
    this.dir.push(d);
    return this.pos.length - 1;
  }
  map(f: (p: V) => V): Mesh {
    const out = new Mesh();
    out.pos = this.pos.map(f);
    out.dir = this.dir;
    out.tri = this.tri;
    return out;
  }
  /** The other side: x mirrored, faces turned back out. */
  mirrored(): Mesh {
    const out = new Mesh();
    out.pos = this.pos.map(([x, y, z]) => [-x, y, z]);
    out.dir = this.dir.map(([x, y, z]) => [-x, y, z]);
    out.tri = this.tri.map(([a, b, c]) => [a, c, b]);
    return out;
  }
  normals(): void {
    const n: V[] = this.pos.map(() => [0, 0, 0]);
    for (const t of this.tri) {
      const [a, b, c] = [this.pos[t[0]]!, this.pos[t[1]]!, this.pos[t[2]]!];
      const face = cross(sub(b, a), sub(c, a));
      for (const i of t) {
        const to = n[i]!;
        to[0] += face[0];
        to[1] += face[1];
        to[2] += face[2];
      }
    }
    this.nor = n.map(norm);
  }
}

export interface BlobShape {
  n?: number; s?: V; taper?: number; belly?: number; flat?: number; hem?: number; hemN?: number;
  petals?: number; petal?: number; phase?: number; puff?: boolean; tip?: number; tipPow?: number; curl?: number; heart?: number;
}

/** One round shape and its knobs. */
export class Blob {
  n: number; s: V; taper: number; belly: number; flat: number; hem: number; hemN: number;
  petals: number; petal: number; phase: number; puff: boolean; tip: number; tipPow: number; curl: number; heart: number;

  constructor(v: BlobShape = {}) {
    this.n = v.n ?? 2;
    this.s = v.s ? [...v.s] : [1, 1, 1];
    this.taper = v.taper ?? 0;
    this.belly = v.belly ?? 0;
    this.flat = v.flat ?? 1;
    this.hem = v.hem ?? 0;
    this.hemN = v.hemN ?? 6;
    this.petals = v.petals ?? 0;
    this.petal = v.petal ?? 0;
    this.phase = rad(v.phase ?? 0);
    this.puff = v.puff === true;
    this.tip = v.tip ?? 0;
    this.tipPow = v.tipPow ?? 8;
    this.curl = v.curl ?? 0;
    this.heart = v.heart ?? 0;
  }

  /** The surface in the direction `d` (unit). */
  at(d: V): V {
    const r = (Math.abs(d[0]) ** this.n + Math.abs(d[1]) ** this.n + Math.abs(d[2]) ** this.n) ** (-1 / this.n);
    let [x, y, z] = mul(d, r);
    if (this.petals > 0) {
      const a = this.petals * (Math.atan2(y, x) - this.phase);
      const wave = this.puff ? 2 * Math.max(1e-6, Math.cos(a / 2) ** 2) ** 0.36 - 1 : Math.cos(a);
      const m = 1 + this.petal * wave * (1 - d[2] * d[2]);
      x *= m;
      y *= m;
    }
    if (this.heart > 0) y += this.heart * (Math.cbrt(x * x + 0.012) - 0.45);
    const t = clamp(y, -1, 1);
    const k = 1 - this.taper * t + this.belly * (1 - t * t);
    x *= k;
    z *= k;
    if (this.hem > 0) {
      const m = 1 + this.hem * Math.cos(this.hemN * Math.atan2(z, x)) * smoothstep(0, 1, -t);
      x *= m;
      z *= m;
    }
    if (this.flat < 1 && y < -this.flat) y = -this.flat + (y + this.flat) * 0.22;
    if (this.tip > 0) {
      const u = Math.max(0, d[1]) ** this.tipPow;
      y += this.tip * u;
      x += this.curl * u;
    }
    return [x * this.s[0], y * this.s[1], z * this.s[2]];
  }

  private tangents(d: V): [V, V] {
    const t1 = norm(cross(Math.abs(d[1]) < 0.9 ? [0, 1, 0] : [0, 0, 1], d));
    return [t1, cross(d, t1)];
  }

  /** Surface point and outward normal in the direction `d`. */
  frame(of: V): [V, V] {
    const d = norm(of);
    const [t1, t2] = this.tangents(d);
    const diff = (t: V) => sub(this.at(norm(add(d, mul(t, 1e-3)))), this.at(norm(sub(d, mul(t, 1e-3)))));
    return [this.at(d), norm(cross(diff(t1), diff(t2)))];
  }

  /** The point of the front at the picture position `x`, `y`: its direction, itself, its normal. */
  front(x: number, y: number): [V, V, V] {
    let u = x / this.s[0];
    let v = y / this.s[1];
    const dir = (a: number, b: number): V => norm([a, b, Math.sqrt(Math.max(0.02, 1 - a * a - b * b))]);
    const hold = () => {
      const l = Math.sqrt(u * u + v * v);
      if (l > 0.985) {
        u *= 0.985 / l;
        v *= 0.985 / l;
      }
    };
    for (let i = 0; i < 10; i++) {
      hold();
      const p = this.at(dir(u, v));
      u += ((x - p[0]) / this.s[0]) * 0.8;
      v += ((y - p[1]) / this.s[1]) * 0.8;
    }
    hold();
    const e = 1e-3;
    const du = sub(this.at(dir(u + e, v)), this.at(dir(u - e, v)));
    const dv = sub(this.at(dir(u, v + e)), this.at(dir(u, v - e)));
    const d = dir(u, v);
    return [d, this.at(d), norm(cross(du, dv))];
  }

  /** Where something with an opening of radius `fit` sits when it is pushed on from `d`. */
  seat(d: V, fit: number): number {
    const [t1, t2] = this.tangents(d);
    const ring = (a: number): [number, number] => {
      let [wide, high] = [0, 0];
      for (const t of [t1, mul(t1, -1), t2, mul(t2, -1)]) {
        const p = this.at(norm(add(mul(d, Math.cos(a)), mul(t, Math.sin(a)))));
        const h = dot(p, d);
        high += h / 4;
        wide += len(sub(p, mul(d, h))) / 4;
      }
      return [wide, high];
    };
    let [low, high] = [0.02, rad(65)];
    for (let i = 0; i < 24; i++) {
      const mid = (low + high) / 2;
      if (ring(mid)[0] < fit) low = mid;
      else high = mid;
    }
    return ring((low + high) / 2)[1];
  }
}

export function ball(shape: Blob, rows: number, cols: number): Mesh {
  const m = new Mesh();
  const top = m.vertex(shape.at([0, 1, 0]), [0, 1, 0]);
  for (let i = 1; i < rows; i++) {
    const a = (Math.PI * i) / rows;
    for (let j = 0; j < cols; j++) {
      const b = (2 * Math.PI * j) / cols;
      const d: V = [Math.sin(a) * Math.cos(b), Math.cos(a), Math.sin(a) * Math.sin(b)];
      m.vertex(shape.at(d), d);
    }
  }
  const bottom = m.vertex(shape.at([0, -1, 0]), [0, -1, 0]);
  const v = (i: number, j: number) => 1 + (i - 1) * cols + (j % cols);
  for (let j = 0; j < cols; j++) {
    m.tri.push([top, v(1, j + 1), v(1, j)]);
    for (let i = 1; i < rows - 1; i++) {
      m.tri.push([v(i, j), v(i, j + 1), v(i + 1, j)]);
      m.tri.push([v(i, j + 1), v(i + 1, j + 1), v(i + 1, j)]);
    }
    m.tri.push([bottom, v(rows - 1, j), v(rows - 1, j + 1)]);
  }
  return m;
}

/** Catmull-Rom through the points, `steps` per span. */
export function smooth(pts: number[][], steps: number, closed: boolean): number[][] {
  const n = pts.length;
  if (n < 3 && !closed) {
    const count = Math.max(2, steps);
    const last = pts[n - 1]!;
    return Array.from({ length: count + 1 }, (_, i) => pts[0]!.map((a, k) => a + (last[k]! - a) * (i / count)));
  }
  const at = (i: number) => pts[closed ? ((i % n) + n) % n : clamp(i, 0, n - 1)]!;
  const out: number[][] = [];
  for (let i = 0; i < (closed ? n : n - 1); i++) {
    const [a, b, c, d] = [at(i - 1), at(i), at(i + 1), at(i + 2)];
    for (let s = 0; s < steps; s++) {
      const t = s / steps;
      out.push(b.map((_, k) => 0.5 * (2 * b[k]! + (c[k]! - a[k]!) * t + (2 * a[k]! - 5 * b[k]! + 4 * c[k]! - d[k]!) * t * t + (3 * b[k]! - a[k]! - 3 * c[k]! + d[k]!) * t * t * t)));
    }
  }
  if (!closed) out.push([...pts[n - 1]!]);
  return out;
}

/** Corners of a profile become small arcs. */
function rounded(pts: number[][], radius: number): number[][] {
  const out = [pts[0]!];
  for (let i = 1; i < pts.length - 1; i++) {
    const b = pts[i]!;
    const toward = (p: number[]) => {
      const [x, y] = [p[0]! - b[0]!, p[1]! - b[1]!];
      const l = Math.max(1e-9, Math.sqrt(x * x + y * y));
      const cut = Math.min(radius, l / 2);
      return [b[0]! + (x / l) * cut, b[1]! + (y / l) * cut];
    };
    const [from, to] = [toward(pts[i - 1]!), toward(pts[i + 1]!)];
    for (let s = 0; s <= 4; s++) {
      const t = s / 4;
      out.push([0, 1].map((k) => (1 - t) * (1 - t) * from[k]! + 2 * t * (1 - t) * b[k]! + t * t * to[k]!));
    }
  }
  out.push(pts[pts.length - 1]!);
  return out;
}

/** A profile ([radius, height], bottom to top) turned about the y axis. */
export function lathe(pts: number[][], radius: number, soft: boolean, cols: number): Mesh {
  const profile = soft ? smooth(pts, 6, false) : rounded(pts, radius);
  const m = new Mesh();
  const rings = profile.map((p) => {
    const [r, y] = [Math.max(0, p[0]!), p[1]!];
    if (r < 1e-6) return [m.vertex([0, y, 0], [0, 1, 0])];
    return Array.from({ length: cols }, (_, j) => {
      const a = (2 * Math.PI * j) / cols;
      return m.vertex([r * Math.cos(a), y, r * Math.sin(a)], [Math.cos(a), 0, Math.sin(a)]);
    });
  });
  for (let i = 0; i + 1 < rings.length; i++) {
    const [low, high] = [rings[i]!, rings[i + 1]!];
    for (let j = 0; j < cols; j++) {
      const k = (j + 1) % cols;
      if (low.length > 1 && high.length > 1) {
        m.tri.push([low[j]!, high[j]!, low[k]!]);
        m.tri.push([high[j]!, high[k]!, low[k]!]);
      } else if (high.length > 1) m.tri.push([low[0]!, high[j]!, high[k]!]);
      else if (low.length > 1) m.tri.push([high[0]!, low[k]!, low[j]!]);
    }
  }
  return m;
}

/** One step of a tube: the place, which way its thin side looks, and how thick it is there. */
export interface Step { p: V; up: V; k: number }

const CAP = [65, 40, 18].map(rad);

/** A tube along `path`; `r` is half its thickness along `up`, `w` across. */
export function tube(path: Step[], r: number, w: number, closed: boolean, sides: number): Mesh {
  const n = path.length;
  const m = new Mesh();
  const rings: number[][] = [];
  const frame = (i: number): [V, V, V] => {
    const a = closed ? (i + n - 1) % n : Math.max(0, i - 1);
    const b = closed ? (i + 1) % n : Math.min(n - 1, i + 1);
    const t = norm(sub(path[b]!.p, path[a]!.p));
    const up = norm(sub(path[i]!.up, mul(t, dot(path[i]!.up, t))));
    return [t, up, cross(t, up)];
  };
  const ring = (c: V, up: V, side: V, k: number) => {
    rings.push(Array.from({ length: sides }, (_, j) => {
      const a = (2 * Math.PI * j) / sides;
      const o = add(mul(up, Math.cos(a) * r * k), mul(side, Math.sin(a) * w * k));
      return m.vertex(add(c, o), norm(o));
    }));
  };
  const round = Math.min(r, w);
  const [first, last] = [path[0]!, path[n - 1]!];
  if (!closed) {
    const [t, up, side] = frame(0);
    for (const a of CAP) ring(sub(first.p, mul(t, Math.sin(a) * round * first.k)), up, side, first.k * Math.cos(a));
  }
  path.forEach((step, i) => {
    const [, up, side] = frame(i);
    ring(step.p, up, side, step.k);
  });
  if (!closed) {
    const [t, up, side] = frame(n - 1);
    for (const a of [...CAP].reverse()) ring(add(last.p, mul(t, Math.sin(a) * round * last.k)), up, side, last.k * Math.cos(a));
  }
  const count = rings.length;
  for (let i = 0; i < (closed ? count : count - 1); i++) {
    const [a, b] = [rings[i]!, rings[(i + 1) % count]!];
    for (let j = 0; j < sides; j++) {
      const k = (j + 1) % sides;
      m.tri.push([a[j]!, a[k]!, b[j]!]);
      m.tri.push([a[k]!, b[k]!, b[j]!]);
    }
  }
  if (!closed) {
    const [from, to] = [rings[0]!, rings[count - 1]!];
    const [t0] = frame(0);
    const [t1] = frame(n - 1);
    const start = m.vertex(sub(first.p, mul(t0, round * first.k)), mul(t0, -1));
    const end = m.vertex(add(last.p, mul(t1, round * last.k)), t1);
    for (let j = 0; j < sides; j++) {
      const k = (j + 1) % sides;
      m.tri.push([start, from[k]!, from[j]!]);
      m.tri.push([end, to[j]!, to[k]!]);
    }
  }
  return m;
}

/** A free path's own up directions: carried along so that the tube does not twist. */
export function carried(pts: number[][], ks: number[]): Step[] {
  const p = pts.map((q) => [q[0]!, q[1]!, q[2]!] as V);
  let up: V = [0, 0, 1];
  return p.map((at, i) => {
    const t = norm(sub(p[Math.min(p.length - 1, i + 1)]!, p[Math.max(0, i - 1)]!));
    let next = sub(up, mul(t, dot(up, t)));
    if (len(next) < 1e-6) next = cross(t, [1, 0, 0]);
    up = norm(next);
    return { p: at, up, k: ks[i]! };
  });
}

/** The thickness along a path of `n` steps from a few given ones. */
export function widths(k: number[] | undefined, n: number): number[] {
  if (!k?.length) return Array<number>(n).fill(1);
  return Array.from({ length: n }, (_, i) => {
    const x = (i / Math.max(1, n - 1)) * (k.length - 1);
    const a = Math.min(k.length - 1, Math.floor(x));
    const b = Math.min(k.length - 1, a + 1);
    return k[a]! + (k[b]! - k[a]!) * (x - a);
  });
}

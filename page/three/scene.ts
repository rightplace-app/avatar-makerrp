// From a look to meshes, the page's half of `backend/src/scene.rs`.

import { KIT, vec3, type Look, type Prim } from "../lib/look.js";
import {
  add, apply, ball, Blob, carried, compose, euler, lathe, len, Mesh, mul, norm, rad, smooth, smoothstep, sub, tube, widths, yTo,
  type M, type Step, type V,
} from "./geom.js";

export type Rgb = V;

export function hex(text: string | undefined): Rgb | null {
  const m = /^#([0-9a-f]{3}|[0-9a-f]{6})$/i.exec(text ?? "");
  if (!m) return null;
  const h = m[1]!.length === 3 ? [...m[1]!].map((c) => c + c).join("") : m[1]!;
  return [0, 2, 4].map((i) => parseInt(h.slice(i, i + 2), 16) / 255) as Rgb;
}
const GREY: Rgb = [0.5, 0.5, 0.5];
export const mix = (a: Rgb, b: Rgb, t: number): Rgb => [0, 1, 2].map((i) => a[i]! + (b[i]! - a[i]!) * t) as Rgb;

export interface Piece {
  mesh: Mesh;
  /** How much light reaches a vertex past the other pieces, 0 to 1. */
  ao: number[];
  color: Rgb;
  finish: string;
  /** "body", "eyes", "mouth", "cheeks", "arms", "feet" or "object:<id>". */
  owner: string;
}

export interface Scene {
  pieces: Piece[];
  color2: Rgb;
  pattern: string;
  middle: number;
  radius: number;
  floor: number;
  foot: number;
  body: Blob;
}

interface Paint { owner: string; main: Rgb; second: Rgb; finish: string }
type Place = { mount: [V, M] } | { front: [number, number] } | "wear";

class Build {
  pieces: Piece[] = [];
  constructor(
    readonly body: Blob,
    readonly look: Look,
    readonly face: number[],
    readonly faceScale: number,
    readonly eyes: number[],
    readonly eyeY: number,
    readonly floor: number,
    /** How far apart the feet are, and how high they reach up to a pointed body. */
    readonly stance: number[],
  ) {}

  mouth(): [number, number] {
    return [this.face[0]!, this.eyeY - (this.eyes.length === 1 ? 0.44 : 0.29) * this.faceScale];
  }

  private color(token: string, paint: Paint): Rgb {
    const { look } = this;
    const body = hex(look.body.color) ?? GREY;
    switch (token) {
      case "main": return paint.main;
      case "second": return paint.second;
      case "body": return body;
      case "dark": return mix(body, [0.16, 0.12, 0.24], 0.2);
      case "ink": return hex(look.eyes.color) ?? GREY;
      case "iris": return hex(look.eyes.color2) ?? GREY;
      case "mouth": return hex(look.mouth.color) ?? GREY;
      case "blush": return mix(body, hex(look.cheeks.color) ?? GREY, 0.62);
      default: return hex(token) ?? GREY;
    }
  }

  private keep(mesh: Mesh, prim: Prim, paint: Paint) {
    mesh.normals();
    this.pieces.push({ mesh, ao: [], color: this.color(prim.c, paint), finish: prim.f ?? paint.finish, owner: paint.owner });
  }

  private put(mesh: Mesh, prim: Prim, paint: Paint) {
    if (prim.mirror) this.keep(mesh.mirrored(), prim, paint);
    this.keep(mesh, prim, paint);
  }

  /** Bend a flat piece onto the front of the body. */
  private ontoFront(mesh: Mesh, x: number, y: number): Mesh {
    return mesh.map((p) => {
      const [, at, n] = this.body.front(x + p[0], y + p[1]);
      return add(at, mul(n, p[2]));
    });
  }

  private frontPath(path: number[][], k: number[] | undefined, x: number, y: number, size: number, out: number): Step[] {
    const pts = smooth(path, 5, false);
    const ks = widths(k, pts.length);
    return pts.map((q, i) => {
      const [, at, n] = this.body.front(x + q[0]! * size, y + q[1]! * size);
      return { p: add(at, mul(n, out)), up: n, k: ks[i]! };
    });
  }

  private aroundPath(dirs: number[][], k: number[] | undefined, out: number, closed: boolean): Step[] {
    const pts = smooth(dirs, 6, closed);
    const ks = widths(k, pts.length);
    return pts.map((q, i) => {
      const [at, n] = this.body.frame([q[0]!, q[1]!, q[2]!]);
      return { p: add(at, mul(n, out)), up: n, k: ks[i]! };
    });
  }

  /** The prim in its own space, sized. */
  private own(prim: Prim, size: number): Mesh {
    let mesh: Mesh;
    if (prim.p === "lathe") mesh = lathe(prim.pts!, prim.round ?? 0.03, prim.smooth === true, 36);
    else if (prim.p === "torus") {
      const big = prim.R ?? 0.3;
      const steps = Array.from({ length: 40 }, (_, i): Step => {
        const a = (2 * Math.PI * i) / 40;
        return { p: [big * Math.cos(a), 0, big * Math.sin(a)], up: [Math.cos(a), 0, Math.sin(a)], k: 1 };
      });
      mesh = tube(steps, prim.r ?? 0.05, prim.r ?? 0.05, true, 14);
    } else if (prim.p === "tube") {
      const pts = smooth(prim.pts!, 6, false);
      const r = prim.r ?? 0.03;
      mesh = tube(carried(pts, widths(prim.k, pts.length)), r, prim.w ?? r, false, 14);
    } else {
      const shape = new Blob(prim.b);
      const fine = shape.petals > 0 || shape.heart > 0;
      mesh = ball(shape, fine ? 28 : 18, fine ? 56 : 28);
    }
    const s = vec3(prim.s, [1, 1, 1]);
    const turn = euler(vec3(prim.rot, [0, 0, 0]));
    const at = vec3(prim.at, [0, 0, 0]);
    return mesh.map((p) => mul(add(apply(turn, [p[0] * s[0], p[1] * s[1], p[2] * s[2]]), at), size));
  }

  private copies(prim: Prim, size: number): Mesh[] {
    const n = Math.max(1, prim.repeat ?? 1);
    const mesh = this.own(prim, size);
    return Array.from({ length: n }, (_, i) => {
      const turn = euler([0, (360 * i) / n, 0]);
      return mesh.map((p) => apply(turn, p));
    });
  }

  prim(prim: Prim, place: Place, size: number, paint: Paint) {
    const r = (prim.r ?? 0.03) * size;
    const w = (prim.w ?? prim.r ?? 0.03) * size;
    const out = (prim.out ?? 0) * size;
    if (place === "wear") return this.worn(prim, size, r, w, out, paint);
    if ("mount" in place) {
      const [origin, turn] = place.mount;
      const set = (p: V) => add(origin, apply(turn, p));
      for (const mesh of this.copies(prim, size)) {
        // A mirrored prim of a mount is mirrored in the mount's own space.
        if (prim.mirror) this.keep(mesh.mirrored().map(set), prim, paint);
        this.keep(mesh.map(set), prim, paint);
      }
      return;
    }
    const [x, y] = place.front;
    if (prim.face) return this.put(tube(this.frontPath(prim.face, prim.k, x, y, size, out), r, w, false, 12), prim, paint);
    const mesh = this.own(prim, size);
    if (prim.mirror) this.keep(this.ontoFront(mesh.mirrored(), x, y), prim, paint);
    this.keep(this.ontoFront(mesh, x, y), prim, paint);
  }

  private worn(prim: Prim, size: number, r: number, w: number, out: number, paint: Paint) {
    const scale = this.faceScale;
    const gap = Math.max(0, ...this.eyes.map((x) => x - this.face[0]!));
    if (prim.surf) {
      const closed = prim.closed === true;
      this.put(tube(this.aroundPath(prim.surf, prim.k, out, closed), r, w, closed, 14), prim, paint);
    } else if (prim.on) {
      const [at, n] = this.body.frame(vec3(prim.on, [0, 1, 0]));
      const turn = yTo(n);
      for (const mesh of this.copies(prim, size)) this.put(mesh.map((p) => add(at, apply(turn, p))), prim, paint);
    } else if (prim.ground) {
      const at: V = [prim.ground[0]! * this.body.s[0] * this.stance[0]!, this.floor + 0.03 + this.stance[1]!, prim.ground[1]! * this.body.s[2]];
      this.put(this.own(prim, size).map((p) => add(at, p)), prim, paint);
    } else if (prim.eyes) {
      for (const x of this.eyes) this.keep(this.ontoFront(this.own(prim, size * scale), x, this.eyeY), prim, paint);
    } else if (prim.mouth) {
      const [x, y] = this.mouth();
      this.put(tube(this.frontPath(prim.mouth, prim.k, x, y, size * scale, out), r * scale, w * scale, false, 14), prim, paint);
    } else if (prim.bridge !== undefined) {
      const reach = gap - prim.bridge * size * scale;
      if (reach > 0.01) this.put(tube(this.frontPath([[-reach, 0], [0, 0.03 * size], [reach, 0]], prim.k, this.face[0]!, this.eyeY, 1, out), r, w, false, 12), prim, paint);
    } else if (prim.temple !== undefined) {
      const [d] = this.body.front(this.face[0]! + gap + prim.temple * size * scale, this.eyeY);
      const start = Math.atan2(d[0], d[2]);
      const flat = Math.sqrt(1 - d[1] * d[1]);
      const dirs = Array.from({ length: 5 }, (_, i) => {
        const a = start + (Math.max(0, rad(100) - start) * i) / 4;
        return [flat * Math.sin(a), d[1], flat * Math.cos(a)];
      });
      this.put(tube(this.aroundPath(dirs, prim.k, out, false), r, w, false, 12), prim, paint);
    }
  }
}

/** Azimuth (0 is the front, 90 the picture's right) and height, in degrees. */
export const direction = (at: number[]): V => {
  const [a, e] = [rad(at[0]!), rad(at[1]!)];
  return [Math.sin(a) * Math.cos(e), Math.sin(e), Math.cos(a) * Math.cos(e)];
};

export function build(look: Look): Scene {
  const shape = KIT.bodies[look.body.shape]!;
  const { width, height } = look.body;
  const body = new Blob(shape.blob);
  body.s = [body.s[0] * width, body.s[1] * height, body.s[2] * width];

  const skin = ball(body, 72, 112);
  skin.normals();
  let [floor, foot] = [Infinity, 0];
  for (const p of skin.pos) {
    floor = Math.min(floor, p[1]);
    foot = Math.max(foot, Math.abs(p[0]));
  }

  const faceScale = shape.faceScale * Math.min(width, 1.15);
  const center = shape.face;
  const eyes = KIT.eyes[look.eyes.style]!;
  const gap = 0.29 * faceScale * look.eyes.gap;
  const eyeY = (center[1]! + (eyes.single ? 0.2 : 0.09) + 0.22 * look.eyes.height) * height;
  const places = eyes.single ? [center[0]!] : [center[0]! - gap, center[0]! + gap];

  const { finish } = look.body;
  const color = hex(look.body.color) ?? GREY;
  const b = new Build(body, look, center, faceScale, places, eyeY, floor, shape.stance ?? [1, 0]);
  b.pieces.push({ mesh: skin, ao: [], color, finish, owner: "body" });
  const plain = (owner: string): Paint => ({ owner, main: color, second: color, finish });

  places.forEach((x, i) => {
    for (const prim of (i === 0 ? eyes.left : eyes.right) ?? eyes.prims ?? []) b.prim(prim, { front: [x, eyeY] }, look.eyes.size * faceScale, plain("eyes"));
  });
  for (const prim of KIT.mouths[look.mouth.style]!.prims ?? []) b.prim(prim, { front: b.mouth() }, 1.2 * look.mouth.size * faceScale, plain("mouth"));
  for (const prim of KIT.cheeks[look.cheeks.style]!.prims ?? []) b.prim(prim, { front: [center[0]!, eyeY - 0.06] }, faceScale, { ...plain("cheeks"), finish: "clay" });
  for (const limb of ["arms", "feet"] as const) for (const prim of KIT[limb][look[limb]]!.prims ?? []) b.prim(prim, "wear", 1, plain(limb));

  for (const object of look.objects) {
    const part = KIT.objects[object.part];
    if (!part) continue;
    const own = (value: string) => (value === "body" ? color : (hex(value) ?? GREY));
    const paint: Paint = { owner: `object:${object.id}`, main: own(object.color), second: own(object.color2), finish: part.finish ?? finish };
    if (part.wear) {
      for (const prim of part.prims) b.prim(prim, "wear", object.size, paint);
      continue;
    }
    const d = direction(object.at);
    const seat = part.seat ?? 0;
    const [origin, out]: [V, V] = seat > 0 ? [mul(d, body.seat(d, seat * object.size)), d] : body.frame(d);
    const turn = compose(yTo(part.upright ? [0, 1, 0] : out), euler([0, object.spin, 0]));
    const first = b.pieces.length;
    for (const prim of part.prims) b.prim(prim, { mount: [origin, turn] }, object.size, paint);
    if (part.mirror) {
      for (const from of b.pieces.slice(first)) {
        const mesh = from.mesh.mirrored();
        mesh.normals();
        b.pieces.push({ ...from, mesh });
      }
    }
  }

  let [low, high] = [Infinity, -Infinity];
  for (const { mesh } of b.pieces) for (const p of mesh.pos) {
    low = Math.min(low, p[1]);
    high = Math.max(high, p[1]);
  }
  shade(b.pieces, low);
  const middle = (low + high) / 2;
  let radius = 0;
  for (const { mesh } of b.pieces) for (const p of mesh.pos) radius = Math.max(radius, len([p[0], p[1] - middle, p[2]]));
  return { pieces: b.pieces, color2: hex(look.body.color2) ?? [1, 1, 1], pattern: look.body.pattern, middle, radius, floor: low, foot, body };
}

/** Soft contact shade: every piece but the face's stands in the light of the others as a ball of its size. */
function shade(pieces: Piece[], floor: number) {
  const balls = pieces.map(({ owner, mesh }): [V, number] | null => {
    if (owner === "eyes" || owner === "mouth" || owner === "cheeks") return null;
    const low: V = [Infinity, Infinity, Infinity];
    const high: V = [-Infinity, -Infinity, -Infinity];
    for (const p of mesh.pos) for (let i = 0; i < 3; i++) {
      low[i] = Math.min(low[i]!, p[i]!);
      high[i] = Math.max(high[i]!, p[i]!);
    }
    const half = mul(sub(high, low), 0.5);
    return [mul(add(low, high), 0.5), Math.cbrt(half[0] * half[1] * half[2])];
  });
  // Plain numbers instead of vectors: this runs for every vertex while something is dragged.
  pieces.forEach((piece, i) => {
    const others = balls.filter((other, j): other is [V, number] => other !== null && i !== j && !(balls[i] === null && j === 0));
    piece.ao = piece.mesh.pos.map((p, v) => {
      const n = piece.mesh.nor[v]!;
      let open = 0.7 + 0.3 * smoothstep(0, 0.9, p[1] - floor);
      for (const [c, r] of others) {
        const x = c[0] - p[0];
        const y = c[1] - p[1];
        const z = c[2] - p[2];
        const toward = n[0] * x + n[1] * y + n[2] * z;
        if (toward <= 0) continue;
        const d2 = x * x + y * y + z * z;
        open *= 1 - 0.6 * Math.min(1, ((toward / Math.sqrt(d2)) * r * r) / Math.max(d2, r * r));
      }
      return open;
    });
  });
}

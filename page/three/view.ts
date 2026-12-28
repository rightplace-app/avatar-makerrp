// An avatar on a square canvas, drawn by three.js.

import { BufferAttribute, BufferGeometry, Mesh as ThreeMesh, NoBlending, OrthographicCamera, PlaneGeometry, Scene as ThreeScene, ShaderMaterial, Vector3, Vector4, WebGLRenderer } from "three";
import type { Look } from "../lib/look.js";
import { compose, cross, dot, euler, norm, rad, sub, type M, type V } from "./geom.js";
import { build, hex, type Piece, type Rgb, type Scene } from "./scene.js";
import { finish, FRAGMENT, GROUND_FRAGMENT, GROUND_VERTEX, PATTERNS, SPOTS, VERTEX } from "./shader.js";

const FOV = 26;
const MARGIN = 1.05;
const linear = (c: number) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4);
const vector = (c: Rgb) => new Vector3(...c);

export type ViewOf = Look["view"];
export interface Hit { owner: string; at: [number, number] }

export class AvatarView {
  private readonly renderer: WebGLRenderer;
  private readonly stage = new ThreeScene();
  private readonly camera = new OrthographicCamera();
  private readonly shared = {
    uRow0: { value: new Vector3() }, uRow1: { value: new Vector3() }, uRow2: { value: new Vector3() },
    uMiddle: { value: 0 }, uFar: { value: 5 }, uFocal: { value: 4 }, uRadius: { value: 1 },
    uTwo: { value: new Vector3() }, uSpots: { value: SPOTS.map((s) => new Vector4(...s)) },
  };
  private readonly ground: ThreeMesh<PlaneGeometry, ShaderMaterial>;
  private meshes: ThreeMesh<BufferGeometry, ShaderMaterial>[] = [];
  private scene: Scene | null = null;
  private turn: M = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];
  private mark: string | null = null;

  constructor(readonly canvas: HTMLCanvasElement) {
    this.renderer = new WebGLRenderer({ canvas, alpha: true, antialias: true, premultipliedAlpha: true, preserveDrawingBuffer: true });
    this.renderer.setClearColor(0, 0);
    const { uRow0, uRow1, uRow2, uFar, uFocal } = this.shared;
    this.ground = new ThreeMesh(new PlaneGeometry(2, 2), new ShaderMaterial({
      vertexShader: GROUND_VERTEX, fragmentShader: GROUND_FRAGMENT, blending: NoBlending, depthTest: false, depthWrite: false,
      uniforms: { uRow0, uRow1, uRow2, uFar, uFocal, uTop: { value: new Vector3() }, uBottom: { value: new Vector3() }, uFloor: { value: -1 }, uFoot: { value: 1 }, uTilt: { value: 0 }, uClear: { value: 1 } },
    }));
    this.ground.renderOrder = -1;
    this.ground.frustumCulled = false;
    this.stage.add(this.ground);
  }

  size(pixels: number) {
    this.renderer.setPixelRatio(1);
    this.renderer.setSize(pixels, pixels, false);
  }

  setLook(look: Look) {
    const scene = build(look);
    this.scene = scene;
    for (const mesh of this.meshes) {
      this.stage.remove(mesh);
      mesh.geometry.dispose();
      mesh.material.dispose();
    }
    this.meshes = scene.pieces.map((piece) => this.mesh(piece, scene));
    this.stage.add(...this.meshes);
    this.shared.uTwo.value.set(...(scene.color2.map(linear) as V));
    const ground = this.ground.material.uniforms;
    const { style, color, color2 } = look.background;
    const top = hex(color) ?? [1, 1, 1];
    ground.uClear!.value = style === "none" ? 1 : 0;
    ground.uTop!.value = vector(top);
    ground.uBottom!.value = vector(style === "fade" ? (hex(color2) ?? top) : top);
    ground.uFloor!.value = scene.floor - scene.middle;
    ground.uFoot!.value = scene.foot;
  }

  private mesh(piece: Piece, scene: Scene): ThreeMesh<BufferGeometry, ShaderMaterial> {
    const { mesh, ao, owner } = piece;
    const geometry = new BufferGeometry();
    const flat = (of: V[]) => {
      const out = new Float32Array(of.length * 3);
      of.forEach((v, i) => out.set(v, i * 3));
      return new BufferAttribute(out, 3);
    };
    geometry.setAttribute("position", flat(mesh.pos));
    geometry.setAttribute("normal", flat(mesh.nor));
    geometry.setAttribute("dir", flat(mesh.dir));
    geometry.setAttribute("ao", new BufferAttribute(Float32Array.from(ao), 1));
    geometry.setIndex(new BufferAttribute(Uint32Array.from(mesh.tri.flat()), 1));
    const f = finish(piece.finish);
    const material = new ShaderMaterial({
      vertexShader: VERTEX, fragmentShader: FRAGMENT, blending: NoBlending,
      uniforms: {
        ...this.shared,
        uBase: { value: vector(piece.color.map(linear) as V) },
        uPattern: { value: owner === "body" ? Math.max(0, PATTERNS.indexOf(scene.pattern)) : 0 },
        uKind: { value: f.kind }, uSpec: { value: f.spec }, uTight: { value: f.tight }, uRim: { value: f.rim },
        uMark: { value: owner === this.mark ? 1 : 0 },
      },
    });
    const out = new ThreeMesh(geometry, material);
    out.frustumCulled = false;
    out.name = owner;
    return out;
  }

  /** The piece drawn as picked, or none. */
  setMark(owner: string | null) {
    this.mark = owner;
    for (const mesh of this.meshes) mesh.material.uniforms.uMark!.value = mesh.name === owner ? 1 : 0;
  }

  draw(view: ViewOf) {
    const { scene, shared } = this;
    if (!scene) return;
    this.turn = compose(euler([view.tilt, 0, 0]), euler([0, view.turn, 0]));
    shared.uRow0.value.set(...this.turn[0]);
    shared.uRow1.value.set(...this.turn[1]);
    shared.uRow2.value.set(...this.turn[2]);
    shared.uMiddle.value = scene.middle;
    shared.uRadius.value = scene.radius;
    shared.uFar.value = (scene.radius * MARGIN) / Math.sin(rad(FOV) / 2);
    shared.uFocal.value = view.zoom / Math.tan(rad(FOV) / 2);
    this.ground.material.uniforms.uTilt!.value = view.tilt;
    this.renderer.render(this.stage, this.camera);
  }

  /** What is under a place of the picture (-1 to 1, up is positive), of the pieces `only` lets through. */
  pick(x: number, y: number, only: (owner: string) => boolean = () => true): Hit | null {
    const { scene, turn, shared } = this;
    if (!scene) return null;
    const back = (a: V): V => [0, 1, 2].map((i) => turn[0][i]! * a[0] + turn[1][i]! * a[1] + turn[2][i]! * a[2]) as V;
    const focal = shared.uFocal.value;
    const eye = back([0, 0, shared.uFar.value]);
    const from: V = [eye[0], eye[1] + scene.middle, eye[2]];
    const ray = norm(back([x / focal, y / focal, -1]));
    let near = Infinity;
    let hit: Hit | null = null;
    for (const { owner, mesh } of scene.pieces) {
      if (!only(owner)) continue;
      for (const t of mesh.tri) {
        const a = mesh.pos[t[0]]!;
        const [ab, ac] = [sub(mesh.pos[t[1]]!, a), sub(mesh.pos[t[2]]!, a)];
        const p = cross(ray, ac);
        const det = dot(ab, p);
        if (det < 1e-12) continue;
        const s = sub(from, a);
        const u = dot(s, p) / det;
        if (u < 0 || u > 1) continue;
        const q = cross(s, ab);
        const v = dot(ray, q) / det;
        if (v < 0 || u + v > 1) continue;
        const far = dot(ac, q) / det;
        if (far <= 0 || far >= near) continue;
        near = far;
        const d = norm([0, 1, 2].map((i) => mesh.dir[t[0]]![i]! * (1 - u - v) + mesh.dir[t[1]]![i]! * u + mesh.dir[t[2]]![i]! * v) as V);
        hit = { owner, at: [(Math.atan2(d[0], d[2]) * 180) / Math.PI, (Math.asin(Math.min(1, Math.max(-1, d[1]))) * 180) / Math.PI] };
      }
    }
    return hit;
  }

  dispose() {
    for (const mesh of [...this.meshes, this.ground]) {
      mesh.geometry.dispose();
      mesh.material.dispose();
    }
    this.renderer.dispose();
    this.renderer.forceContextLoss();
  }
}

let small: AvatarView | null = null;
const made = new Map<string, string>();

/** A little picture of a look, for tiles and the sidebar. One drawing surface serves them all. */
export function thumbnail(look: Look, pixels = 144): string {
  const key = `${pixels}${JSON.stringify(look)}`;
  const known = made.get(key);
  if (known) return known;
  small ??= new AvatarView(document.createElement("canvas"));
  small.size(pixels);
  small.setLook(look);
  small.draw(look.view);
  const url = small.canvas.toDataURL("image/png");
  if (made.size > 400) made.clear();
  made.set(key, url);
  return url;
}

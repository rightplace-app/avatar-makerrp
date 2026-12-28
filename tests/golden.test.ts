import { readFileSync } from "node:fs";
import { expect, test } from "vitest";
import type { Look } from "../page/lib/look.js";
import { build } from "../page/three/scene.js";
import { SPOTS } from "../page/three/shader.js";

const read = (path: string) => readFileSync(new URL(path, import.meta.url), "utf8");
type Numbers = number | number[];
interface Golden { look: Look; middle: number; radius: number; floor: number; foot: number; pieces: { owner: string; finish: string; color: number[]; vertices: number; triangles: number; pos: number[]; nor: number[]; ao: number }[] }

/** The two sides may differ in the last digits of a sine, not more. */
const same = (what: string, a: Numbers, b: Numbers) => [a].flat().forEach((x, i) => expect(Math.abs(x - [b].flat()[i]!), `${what}: ${a} is not ${b}`).toBeLessThan(2e-5));

test("the page makes the same shapes as the backend", () => {
  for (const [n, golden] of (JSON.parse(read("../backend/tests-data/golden.json")) as Golden[]).entries()) {
    const scene = build(golden.look);
    for (const key of ["middle", "radius", "floor", "foot"] as const) same(`${n} ${key}`, scene[key], golden[key]);
    expect(scene.pieces.map((p) => `${p.owner} ${p.finish} ${p.mesh.pos.length} ${p.mesh.tri.length}`)).toEqual(golden.pieces.map((p) => `${p.owner} ${p.finish} ${p.vertices} ${p.triangles}`));
    scene.pieces.forEach((piece, i) => {
      const other = golden.pieces[i]!;
      const sum = (of: number[][]) => [0, 1, 2].map((k) => of.reduce((s, v, j) => s + v[k]! * (1 + (j % 7)), 0) / of.length);
      same(`${n} ${i} ${piece.owner} colour`, piece.color, other.color);
      same(`${n} ${i} ${piece.owner} places`, sum(piece.mesh.pos), other.pos);
      same(`${n} ${i} ${piece.owner} normals`, sum(piece.mesh.nor), other.nor);
      same(`${n} ${i} ${piece.owner} shade`, piece.ao.reduce((s, x) => s + x, 0) / piece.ao.length, other.ao);
    });
  }
});

test("the spots are the backend's", () => {
  const rust = /SPOTS: \[\[f32; 4\]; 12\] = \[([\s\S]*?)\n\];/.exec(read("../backend/src/render.rs"))![1]!;
  expect([...rust.matchAll(/-?\d+(?:\.\d+)?/g)].map((m) => Number(m[0]))).toEqual(SPOTS.flat());
});

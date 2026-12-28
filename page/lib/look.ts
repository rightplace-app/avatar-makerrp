import parts from "../../backend/src/parts.json";
import type { BlobShape, V } from "../three/geom.js";

export interface Prim {
  p: "blob" | "lathe" | "torus" | "tube";
  b?: BlobShape;
  s?: number | number[];
  at?: number[];
  rot?: number[];
  c: string;
  f?: string;
  mirror?: boolean;
  repeat?: number;
  pts?: number[][];
  round?: number;
  smooth?: boolean;
  R?: number;
  r?: number;
  w?: number;
  k?: number[];
  out?: number;
  closed?: boolean;
  face?: number[][];
  surf?: number[][];
  mouth?: number[][];
  on?: number[];
  ground?: number[];
  eyes?: boolean;
  bridge?: number;
  temple?: number;
}

export interface FacePart { label: string; prims?: Prim[]; left?: Prim[]; right?: Prim[]; single?: boolean }
export interface BodyPart { label: string; blob: BlobShape; face: number[]; faceScale: number; stance?: number[] }
export interface ObjectPart {
  label: string; group: string; colors: string[]; prims: Prim[];
  at?: number[]; seat?: number; mirror?: boolean; wear?: boolean; upright?: boolean; finish?: string;
}
export interface Palette { body: string; body2: string; accent: string; accent2: string; sky: string; sky2: string }

/** Every part there is: the same file the backend draws from. */
export const KIT = parts as unknown as {
  bodies: Record<string, BodyPart>;
  patterns: Record<string, string>;
  finishes: Record<string, string>;
  backgrounds: Record<string, string>;
  eyes: Record<string, FacePart>;
  mouths: Record<string, FacePart>;
  cheeks: Record<string, FacePart>;
  arms: Record<string, FacePart>;
  feet: Record<string, FacePart>;
  objects: Record<string, ObjectPart>;
  groups: Record<string, string>;
  palettes: Palette[];
};

export interface WornObject { id: string; part: string; color: string; color2: string; size: number; spin: number; at: [number, number] }

/** What an avatar is made of. The backend checks it (`backend/src/look.rs`). */
export interface Look {
  body: { shape: string; color: string; color2: string; pattern: string; finish: string; width: number; height: number };
  eyes: { style: string; color: string; color2: string; size: number; gap: number; height: number };
  mouth: { style: string; color: string; size: number };
  cheeks: { style: string; color: string };
  arms: string;
  feet: string;
  objects: WornObject[];
  background: { style: string; color: string; color2: string };
  view: { turn: number; tilt: number; zoom: number };
}

export interface Avatar {
  id: string;
  name: string;
  createdAt: number;
  updatedAt: number;
  agent?: { connectionId: string } | null;
  look: Look;
}

export type AvatarRow = Avatar;

export function newObject(look: Look, part: string): WornObject {
  const kit = KIT.objects[part]!;
  let n = look.objects.length + 1;
  while (look.objects.some((o) => o.id === `o${n}`)) n++;
  const [turn, height] = kit.at ?? [0, 90];
  return { id: `o${n}`, part, color: kit.colors[0]!, color2: kit.colors[1]!, size: 1, spin: 0, at: [turn!, height!] };
}

export const vec3 = (v: number | number[] | undefined, other: V): V =>
  typeof v === "number" ? [v, v, v] : v ? [v[0] ?? 0, v[1] ?? 0, v[2] ?? 0] : other;

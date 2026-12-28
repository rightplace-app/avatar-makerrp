// The light, the patterns and the ground, one formula with `backend/src/render.rs`: what the page
// shows is what an exported picture and an agent's face look like.

export const VERTEX = /* glsl */ `
attribute vec3 dir;
attribute float ao;
uniform vec3 uRow0, uRow1, uRow2;
uniform float uMiddle, uFar, uFocal, uRadius;
varying vec3 vPos, vNormal, vDir;
varying float vAo;
vec3 turned(vec3 a) { return vec3(dot(uRow0, a), dot(uRow1, a), dot(uRow2, a)); }
void main() {
  vPos = turned(position - vec3(0.0, uMiddle, 0.0));
  vNormal = turned(normal);
  vDir = dir;
  vAo = ao;
  float w = uFar - vPos.z;
  float n = max(0.01, uFar - uRadius * 1.1), f = uFar + uRadius * 1.1;
  gl_Position = vec4(vPos.xy * uFocal, ((f + n) * w - 2.0 * f * n) / (f - n), w);
}`;

const COMMON = /* glsl */ `
precision highp float;
float stepped(float a, float b, float x) { float t = clamp((x - a) / (b - a), 0.0, 1.0); return t * t * (3.0 - 2.0 * t); }
`;

export const FRAGMENT = /* glsl */ `
${COMMON}
uniform vec3 uBase, uTwo;
uniform int uPattern, uKind;
uniform float uSpec, uTight, uRim, uFar, uMark;
uniform vec4 uSpots[12];
varying vec3 vPos, vNormal, vDir;
varying float vAo;
float pattern(vec3 d) {
  if (uPattern == 1) return stepped(-0.6, 0.75, -d.y);
  if (uPattern == 2) return (1.0 - stepped(0.95, 1.0, length(vec2(d.x / 0.6, (d.y + 0.5) / 0.52)))) * stepped(0.0, 0.05, d.z);
  if (uPattern == 3) {
    float m = 0.0;
    for (int i = 0; i < 12; i++) m = max(m, stepped(cos(uSpots[i].w) - 0.006, cos(uSpots[i].w) + 0.006, dot(d, normalize(uSpots[i].xyz))));
    return m;
  }
  if (uPattern == 4) return stepped(-0.06, 0.06, sin(d.y * 11.0 + 0.6) - 0.25);
  if (uPattern == 5) return stepped(-0.008, 0.008, d.x);
  return 0.0;
}
vec3 srgb(vec3 c) { c = clamp(c, 0.0, 1.0); return mix(c * 12.92, 1.055 * pow(c, vec3(1.0 / 2.4)) - 0.055, step(0.0031308, c)); }
void main() {
  vec3 n = normalize(vNormal);
  vec3 v = normalize(vec3(-vPos.xy, uFar - vPos.z));
  vec3 base = uPattern == 0 ? uBase : mix(uBase, uTwo, pattern(normalize(vDir)));
  vec3 key = normalize(vec3(-0.45, 0.78, 0.72));
  vec3 fill = normalize(vec3(0.85, 0.1, 0.5));
  float k = clamp((dot(n, key) + 0.35) / 1.35, 0.0, 1.0);
  k = k * k * (3.0 - 2.0 * k);
  float open = vAo;
  if (uKind == 3) { k = 0.25 + 0.75 * stepped(0.42, 0.46, k); open = 1.0; }
  float h = n.y * 0.5 + 0.5;
  float light = (0.36 + 0.2 * h + 0.6 * k + 0.1 * max(0.0, dot(n, fill))) * open;
  vec3 deep = base * (0.45 + 0.55 * base);
  vec3 c = mix(deep, base, clamp(light, 0.0, 1.0)) * light;
  float edge = pow(1.0 - max(0.0, dot(n, v)), 3.0);
  float glow = uRim * edge * (0.35 + 0.65 * h) * open;
  if (uKind == 2) {
    vec3 sheen = vec3(0.5 + 0.5 * n.x, 0.62, 0.85 - 0.5 * n.x);
    c = mix(c, c * 0.7 + sheen * 0.35, 0.35 + 0.4 * edge);
  }
  float b = max(0.0, dot(n, normalize(key + v)));
  float shine = uSpec * pow(b, uTight) * open;
  if (uKind == 1) shine += 0.12 * pow(b, 10.0) * open;
  c += glow * (0.5 + 0.5 * base) + shine;
  // Only on the screen: the object that is picked glows at its edge.
  c = mix(c, vec3(1.0), uMark * (0.12 + 0.75 * edge));
  gl_FragColor = vec4(srgb(c), 1.0);
}`;

export const GROUND_VERTEX = /* glsl */ `
varying vec2 vAt;
void main() { vAt = position.xy; gl_Position = vec4(position.xy, 0.9999, 1.0); }`;

export const GROUND_FRAGMENT = /* glsl */ `
${COMMON}
uniform vec3 uRow0, uRow1, uRow2, uTop, uBottom;
uniform float uFar, uFocal, uFloor, uFoot, uTilt;
uniform int uClear;
varying vec2 vAt;
vec3 back(vec3 a) { return uRow0 * a.x + uRow1 * a.y + uRow2 * a.z; }
void main() {
  float dark = 0.0;
  if (uTilt > 0.5) {
    vec3 from = back(vec3(0.0, 0.0, uFar));
    vec3 along = back(vec3(vAt / uFocal, -1.0));
    float t = (uFloor - from.y) / along.y;
    if (t > 0.0) dark = 0.34 * (1.0 - stepped(0.25, 1.0, length(from.xz + along.xz * t) / (uFoot * 1.25)));
  }
  vec3 night = vec3(0.13, 0.1, 0.2);
  gl_FragColor = uClear == 1 ? vec4(night * dark, dark) : vec4(mix(mix(uTop, uBottom, (1.0 - vAt.y) / 2.0), night, dark), 1.0);
}`;

export const PATTERNS = ["plain", "fade", "belly", "spots", "stripes", "split"];

/** Direction and opening angle of each spot: `SPOTS` in render.rs. */
export const SPOTS: [number, number, number, number][] = [
  [0.62, 0.7, 0.45, 0.2], [-0.3, 0.86, 0.5, 0.13], [-0.85, 0.45, 0.35, 0.17], [0.9, -0.05, 0.4, 0.14],
  [-0.75, -0.5, 0.5, 0.2], [0.55, -0.6, 0.65, 0.16], [0.1, 0.6, -0.8, 0.24], [-0.7, 0.2, -0.7, 0.18],
  [0.75, 0.1, -0.65, 0.2], [0.1, -0.4, -0.9, 0.17], [-0.05, -0.8, 0.62, 0.1], [0.2, 0.98, -0.1, 0.12],
];

export const finish = (name: string): { spec: number; tight: number; rim: number; kind: number } =>
  name === "gloss" ? { spec: 0.75, tight: 90, rim: 0.3, kind: 1 }
  : name === "pearl" ? { spec: 0.35, tight: 28, rim: 0.42, kind: 2 }
  : name === "toon" ? { spec: 0, tight: 1, rim: 0, kind: 3 }
  : { spec: 0.07, tight: 12, rim: 0.2, kind: 0 };

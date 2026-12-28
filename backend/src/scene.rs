//! From a look (the recipe) to meshes. `page/three/scene.ts` is the same code for the page.

use crate::geom::{self, add, apply, ball, dot, len, list, mul, norm, num, points, sub, vec3, y_to, Blob, Mesh, Step, V};
use serde_json::Value;
use std::sync::OnceLock;

pub fn parts() -> &'static Value {
    static PARTS: OnceLock<Value> = OnceLock::new();
    PARTS.get_or_init(|| serde_json::from_str(include_str!("parts.json")).expect("parts.json is JSON"))
}

/// An sRGB colour, 0 to 1.
pub type Rgb = [f64; 3];

pub fn hex(text: &str) -> Option<Rgb> {
    let h = text.strip_prefix('#')?;
    let full = match h.len() {
        3 => h.chars().flat_map(|c| [c, c]).collect::<String>(),
        6 => h.to_owned(),
        _ => return None,
    };
    let n = u32::from_str_radix(&full, 16).ok()?;
    Some([(n >> 16) & 255, (n >> 8) & 255, n & 255].map(|c| f64::from(c) / 255.0))
}

pub fn mix(a: Rgb, b: Rgb, t: f64) -> Rgb { [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t) }

pub struct Piece {
    pub mesh: Mesh,
    /// How much light reaches a vertex past the other pieces, 0 to 1.
    pub ao: Vec<f64>,
    pub color: Rgb,
    pub finish: String,
    /// "body", "eyes", "mouth", "cheeks", "arms", "feet" or "object:<id>".
    pub owner: String,
}

pub struct Scene {
    pub pieces: Vec<Piece>,
    pub color2: Rgb,
    pub pattern: String,
    /// Height of the middle, and the radius of the ball everything fits in.
    pub middle: f64,
    pub radius: f64,
    pub floor: f64,
    pub foot: f64,
}

struct Build<'a> {
    body: Blob,
    look: &'a Value,
    face: [f64; 2],
    face_scale: f64,
    /// Where the eyes are: one or two places across the face.
    eyes: Vec<f64>,
    eye_y: f64,
    floor: f64,
    /// How far apart the feet are, and how high they reach up to a pointed body.
    stance: [f64; 2],
    pieces: Vec<Piece>,
}

fn text<'a>(v: &'a Value, key: &str) -> &'a str { v[key].as_str().unwrap_or_default() }

/// How a prim is brought from its own space to the avatar.
enum Place {
    /// Origin and turn.
    Mount(V, geom::M),
    /// On the front, bent along it, around this point.
    Front(f64, f64),
    /// Its own coordinates say where.
    Wear,
}

struct Paint<'a> {
    owner: &'a str,
    main: Rgb,
    second: Rgb,
    finish: &'a str,
}

impl Build<'_> {
    fn color(&self, token: &str, paint: &Paint) -> Rgb {
        let look = self.look;
        let of = |section: &str, key: &str| hex(text(&look[section], key)).unwrap_or([0.5; 3]);
        let body = of("body", "color");
        match token {
            "main" => paint.main,
            "second" => paint.second,
            "body" => body,
            "dark" => mix(body, [0.16, 0.12, 0.24], 0.2),
            "ink" => of("eyes", "color"),
            "iris" => of("eyes", "color2"),
            "mouth" => of("mouth", "color"),
            "blush" => mix(body, of("cheeks", "color"), 0.62),
            other => hex(other).unwrap_or([0.5; 3]),
        }
    }

    fn keep(&mut self, mut mesh: Mesh, prim: &Value, paint: &Paint) {
        mesh.normals();
        let color = self.color(text(prim, "c"), paint);
        let finish = prim["f"].as_str().unwrap_or(paint.finish).to_owned();
        self.pieces.push(Piece { ao: vec![1.0; mesh.pos.len()], mesh, color, finish, owner: paint.owner.to_owned() });
    }

    fn put(&mut self, mesh: Mesh, prim: &Value, paint: &Paint) {
        if prim["mirror"] == true {
            self.keep(mesh.mirrored(), prim, paint);
        }
        self.keep(mesh, prim, paint);
    }

    /// Bend a flat piece onto the front of the body.
    fn onto_front(&self, mesh: Mesh, x: f64, y: f64) -> Mesh {
        mesh.map(|p| {
            let (_, at, n) = self.body.front(x + p[0], y + p[1]);
            add(at, mul(n, p[2]))
        })
    }

    fn front_path(&self, path: &[Vec<f64>], k: &[f64], x: f64, y: f64, size: f64, out: f64) -> Vec<Step> {
        let pts = geom::smooth(path, 5, false);
        let widths = geom::widths(k, pts.len());
        pts.iter()
            .zip(widths)
            .map(|(q, k)| {
                let (_, at, n) = self.body.front(x + q[0] * size, y + q[1] * size);
                Step { p: add(at, mul(n, out)), up: n, k }
            })
            .collect()
    }

    fn around_path(&self, dirs: &[Vec<f64>], k: &[f64], out: f64, closed: bool) -> Vec<Step> {
        let pts = geom::smooth(dirs, 6, closed);
        let widths = geom::widths(k, pts.len());
        pts.iter()
            .zip(widths)
            .map(|(q, k)| {
                let (at, n) = self.body.frame([q[0], q[1], q[2]]);
                Step { p: add(at, mul(n, out)), up: n, k }
            })
            .collect()
    }

    /// The prim in its own space, sized.
    fn own(&self, prim: &Value, size: f64) -> Mesh {
        let mesh = match text(prim, "p") {
            "lathe" => geom::lathe(&points(&prim["pts"]), num(prim, "round", 0.03), prim["smooth"] == true, 36),
            "torus" => {
                let big = num(prim, "R", 0.3);
                let steps: Vec<Step> = (0..40)
                    .map(|i| {
                        let (s, c) = (std::f64::consts::TAU * f64::from(i) / 40.0).sin_cos();
                        Step { p: [big * c, 0.0, big * s], up: [c, 0.0, s], k: 1.0 }
                    })
                    .collect();
                let r = num(prim, "r", 0.05);
                geom::tube(&steps, r, r, true, 14)
            }
            "tube" => {
                let pts = geom::smooth(&points(&prim["pts"]), 6, false);
                let widths = geom::widths(&list(&prim["k"]), pts.len());
                let r = num(prim, "r", 0.03);
                geom::tube(&geom::carried(&pts, &widths), r, num(prim, "w", r), false, 14)
            }
            _ => {
                let shape = Blob::read(&prim["b"]);
                let fine = shape.petals > 0.0 || shape.heart > 0.0;
                ball(&shape, if fine { 28 } else { 18 }, if fine { 56 } else { 28 })
            }
        };
        let s = vec3(&prim["s"], [1.0; 3]);
        let turn = geom::euler(vec3(&prim["rot"], [0.0; 3]));
        let at = vec3(&prim["at"], [0.0; 3]);
        mesh.map(|p| mul(add(apply(&turn, [p[0] * s[0], p[1] * s[1], p[2] * s[2]]), at), size))
    }

    fn copies(&self, prim: &Value, size: f64) -> Vec<Mesh> {
        let n = prim["repeat"].as_u64().unwrap_or(1).max(1);
        let mesh = self.own(prim, size);
        (0..n)
            .map(|i| {
                let turn = geom::euler([0.0, 360.0 * i as f64 / n as f64, 0.0]);
                mesh.clone().map(|p| apply(&turn, p))
            })
            .collect()
    }

    fn prim(&mut self, prim: &Value, place: &Place, size: f64, paint: &Paint) {
        let (r, out) = (num(prim, "r", 0.03) * size, num(prim, "out", 0.0) * size);
        let w = num(prim, "w", num(prim, "r", 0.03)) * size;
        let k = list(&prim["k"]);
        match place {
            Place::Mount(origin, turn) => {
                for mesh in self.copies(prim, size) {
                    // A mirrored prim of a mount is mirrored in the mount's own space.
                    if prim["mirror"] == true {
                        let other = mesh.mirrored().map(|p| add(*origin, apply(turn, p)));
                        self.keep(other, prim, paint);
                    }
                    self.keep(mesh.map(|p| add(*origin, apply(turn, p))), prim, paint);
                }
            }
            Place::Front(x, y) => {
                if prim["face"].is_array() {
                    let path = self.front_path(&points(&prim["face"]), &k, *x, *y, size, out);
                    self.put(geom::tube(&path, r, w, false, 12), prim, paint);
                } else {
                    let mesh = self.own(prim, size);
                    if prim["mirror"] == true {
                        let other = self.onto_front(mesh.mirrored(), *x, *y);
                        self.keep(other, prim, paint);
                    }
                    let mesh = self.onto_front(mesh, *x, *y);
                    self.keep(mesh, prim, paint);
                }
            }
            Place::Wear => self.worn(prim, size, r, w, out, &k, paint),
        }
    }

    fn worn(&mut self, prim: &Value, size: f64, r: f64, w: f64, out: f64, k: &[f64], paint: &Paint) {
        let gap = self.eyes.iter().fold(0.0f64, |a, x| a.max(x - self.face[0]));
        if prim["surf"].is_array() {
            let closed = prim["closed"] == true;
            let path = self.around_path(&points(&prim["surf"]), k, out, closed);
            self.put(geom::tube(&path, r, w, closed, 14), prim, paint);
        } else if prim["on"].is_array() {
            let (at, n) = self.body.frame(vec3(&prim["on"], [0.0, 1.0, 0.0]));
            let turn = y_to(n);
            for mesh in self.copies(prim, size) {
                self.put(mesh.map(|p| add(at, apply(&turn, p))), prim, paint);
            }
        } else if prim["ground"].is_array() {
            let g = list(&prim["ground"]);
            let at = [g[0] * self.body.s[0] * self.stance[0], self.floor + 0.03 + self.stance[1], g[1] * self.body.s[2]];
            let mesh = self.own(prim, size).map(|p| add(at, p));
            self.put(mesh, prim, paint);
        } else if prim["eyes"] == true {
            for x in self.eyes.clone() {
                let mesh = self.onto_front(self.own(prim, size * self.face_scale), x, self.eye_y);
                self.keep(mesh, prim, paint);
            }
        } else if prim["mouth"].is_array() {
            let (x, y) = self.mouth();
            let path = self.front_path(&points(&prim["mouth"]), k, x, y, size * self.face_scale, out);
            self.put(geom::tube(&path, r * self.face_scale, w * self.face_scale, false, 14), prim, paint);
        } else if prim["bridge"].is_number() {
            let reach = gap - num(prim, "bridge", 0.2) * size * self.face_scale;
            if reach > 0.01 {
                let pts = [[-reach, 0.0], [0.0, 0.03 * size], [reach, 0.0]].map(|p| p.to_vec());
                let path = self.front_path(&pts, k, self.face[0], self.eye_y, 1.0, out);
                self.put(geom::tube(&path, r, w, false, 12), prim, paint);
            }
        } else if prim["temple"].is_number() {
            let from = self.face[0] + gap + num(prim, "temple", 0.2) * size * self.face_scale;
            let (d, _, _) = self.body.front(from, self.eye_y);
            let (start, flat) = (d[0].atan2(d[2]), (1.0 - d[1] * d[1]).sqrt());
            let end = 100f64.to_radians();
            let dirs: Vec<Vec<f64>> = (0..5)
                .map(|i| {
                    let (s, c) = (start + (end - start).max(0.0) * f64::from(i) / 4.0).sin_cos();
                    vec![flat * s, d[1], flat * c]
                })
                .collect();
            let path = self.around_path(&dirs, k, out, false);
            self.put(geom::tube(&path, r, w, false, 12), prim, paint);
        }
    }

    fn mouth(&self) -> (f64, f64) { (self.face[0], self.eye_y - if self.eyes.len() == 1 { 0.44 } else { 0.29 } * self.face_scale) }
}

/// Azimuth (0 is the front, 90 the avatar's left, the picture's right) and height, in degrees.
pub fn direction(at: &[f64]) -> V {
    let (sa, ca) = at[0].to_radians().sin_cos();
    let (se, ce) = at[1].to_radians().sin_cos();
    [sa * ce, se, ca * ce]
}

pub fn build(look: &Value) -> Scene {
    let kit = parts();
    let shape = &kit["bodies"][text(&look["body"], "shape")];
    let mut body = Blob::read(&shape["blob"]);
    let (wide, high) = (num(&look["body"], "width", 1.0), num(&look["body"], "height", 1.0));
    body.s = [body.s[0] * wide, body.s[1] * high, body.s[2] * wide];

    let mut skin = ball(&body, 72, 112);
    skin.normals();
    let floor = skin.pos.iter().fold(f64::MAX, |a, p| a.min(p[1]));
    let foot = skin.pos.iter().fold(0.0f64, |a, p| a.max(p[0].abs()));

    let face_scale = num(shape, "faceScale", 1.0) * wide.min(1.15);
    let center = list(&shape["face"]);
    let eyes = &look["eyes"];
    let style = &kit["eyes"][text(eyes, "style")];
    let gap = 0.29 * face_scale * num(eyes, "gap", 1.0);
    let lift = if style["single"] == true { 0.2 } else { 0.09 };
    let eye_y = (center[1] + lift + 0.22 * num(eyes, "height", 0.0)) * high;
    let places = if style["single"] == true { vec![center[0]] } else { vec![center[0] - gap, center[0] + gap] };

    let stance = if shape["stance"].is_array() { [0, 1].map(|i| list(&shape["stance"])[i]) } else { [1.0, 0.0] };
    let finish = text(&look["body"], "finish").to_owned();
    let color = hex(text(&look["body"], "color")).unwrap_or([0.5; 3]);
    let mut b = Build { body, look, face: [center[0], center[1]], face_scale, eyes: places, eye_y, floor, stance, pieces: Vec::new() };
    b.pieces.push(Piece { ao: vec![1.0; skin.pos.len()], mesh: skin, color, finish: finish.clone(), owner: "body".into() });

    let plain = |owner| Paint { owner, main: color, second: color, finish: &finish };
    let empty = Vec::new();
    let prims = |v: &'static Value| v.as_array().unwrap_or(&empty);

    let paint = plain("eyes");
    let size = num(eyes, "size", 1.0) * face_scale;
    for (i, x) in b.eyes.clone().into_iter().enumerate() {
        let side = if i == 0 { "left" } else { "right" };
        for prim in style[side].as_array().or(style["prims"].as_array()).into_iter().flatten() {
            b.prim(prim, &Place::Front(x, eye_y), size, &paint);
        }
    }
    let paint = plain("mouth");
    let (x, y) = b.mouth();
    let size = 1.2 * num(&look["mouth"], "size", 1.0) * face_scale;
    for prim in prims(&kit["mouths"][text(&look["mouth"], "style")]["prims"]) {
        b.prim(prim, &Place::Front(x, y), size, &paint);
    }
    let paint = Paint { finish: "clay", ..plain("cheeks") };
    for prim in prims(&kit["cheeks"][text(&look["cheeks"], "style")]["prims"]) {
        b.prim(prim, &Place::Front(center[0], eye_y - 0.06), face_scale, &paint);
    }
    for limb in ["arms", "feet"] {
        let paint = plain(limb);
        for prim in prims(&kit[limb][text(look, limb)]["prims"]) {
            b.prim(prim, &Place::Wear, 1.0, &paint);
        }
    }

    for object in look["objects"].as_array().into_iter().flatten() {
        let part = &kit["objects"][text(object, "part")];
        let size = num(object, "size", 1.0);
        let own = |key: &str| {
            let value = text(object, key);
            if value == "body" { color } else { hex(value).unwrap_or([0.5; 3]) }
        };
        let owner = format!("object:{}", text(object, "id"));
        let paint = Paint { owner: &owner, main: own("color"), second: own("color2"), finish: part["finish"].as_str().unwrap_or(&finish) };
        if part["wear"] == true {
            for prim in prims(&part["prims"]) {
                b.prim(prim, &Place::Wear, size, &paint);
            }
            continue;
        }
        let at = list(&object["at"]);
        let d = direction(&at);
        let seat = num(part, "seat", 0.0);
        let (origin, axis) = if seat > 0.0 { (mul(d, b.body.seat(d, seat * size)), d) } else { b.body.frame(d) };
        let axis = if part["upright"] == true { [0.0, 1.0, 0.0] } else { axis };
        let turn = geom::compose(&y_to(axis), &geom::euler([0.0, num(object, "spin", 0.0), 0.0]));
        let first = b.pieces.len();
        for prim in prims(&part["prims"]) {
            b.prim(prim, &Place::Mount(origin, turn), size, &paint);
        }
        if part["mirror"] == true {
            for i in first..b.pieces.len() {
                let mut mesh = b.pieces[i].mesh.mirrored();
                mesh.normals();
                let from = &b.pieces[i];
                let copy = Piece { ao: from.ao.clone(), mesh, color: from.color, finish: from.finish.clone(), owner: from.owner.clone() };
                b.pieces.push(copy);
            }
        }
    }

    let mut pieces = b.pieces;
    let (low, high) = bounds(&pieces);
    shade(&mut pieces, low);
    let middle = (low + high) / 2.0;
    let radius = pieces.iter().flat_map(|p| &p.mesh.pos).fold(0.0f64, |a, p| a.max(len(sub(*p, [0.0, middle, 0.0]))));
    Scene {
        pieces,
        color2: hex(text(&look["body"], "color2")).unwrap_or([1.0; 3]),
        pattern: text(&look["body"], "pattern").to_owned(),
        middle,
        radius,
        floor: low,
        foot,
    }
}

fn bounds(pieces: &[Piece]) -> (f64, f64) {
    pieces.iter().flat_map(|p| &p.mesh.pos).fold((f64::MAX, f64::MIN), |(a, b), p| (a.min(p[1]), b.max(p[1])))
}

/// Soft contact shade: every piece but the face's stands in the light of the others as a ball of its size.
fn shade(pieces: &mut [Piece], floor: f64) {
    let balls: Vec<Option<(V, f64)>> = pieces
        .iter()
        .map(|piece| {
            if matches!(piece.owner.as_str(), "eyes" | "mouth" | "cheeks") {
                return None;
            }
            let (mut low, mut high) = ([f64::MAX; 3], [f64::MIN; 3]);
            for p in &piece.mesh.pos {
                for i in 0..3 {
                    low[i] = low[i].min(p[i]);
                    high[i] = high[i].max(p[i]);
                }
            }
            let half = mul(sub(high, low), 0.5);
            Some((mul(add(low, high), 0.5), (half[0] * half[1] * half[2]).cbrt()))
        })
        .collect();
    for (i, piece) in pieces.iter_mut().enumerate() {
        let face = balls[i].is_none();
        for (v, p) in piece.mesh.pos.iter().enumerate() {
            let n = piece.mesh.nor[v];
            let mut open = 0.7 + 0.3 * smoothstep_up(p[1] - floor);
            for (j, other) in balls.iter().enumerate() {
                let Some((c, r)) = other else { continue };
                if i == j || (face && j == 0) {
                    continue;
                }
                let to = sub(*c, *p);
                let d2 = dot(to, to).max(r * r);
                open *= 1.0 - 0.6 * (dot(n, norm(to)).max(0.0) * r * r / d2).min(1.0);
            }
            piece.ao[v] = open;
        }
    }
}

fn smoothstep_up(h: f64) -> f64 { geom::smoothstep(0.0, 0.9, h) }

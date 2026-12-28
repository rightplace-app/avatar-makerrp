//! Draws a scene to pixels without a screen, for agents and for export. The light is the page's:
//! `shade` here and `LIGHT` in `page/three/shader.ts` are one formula in two languages.

use crate::geom::{self, len, sub, V};
use crate::scene::{hex, mix, Rgb, Scene};
use rp_applet_guest::MethodError;
use serde_json::Value;

type F3 = [f32; 3];

/// The camera's opening, in degrees.
pub const FOV: f64 = 26.0;
/// Air around the avatar.
pub const MARGIN: f64 = 1.05;

pub struct View {
    pub turn: f64,
    pub tilt: f64,
    pub zoom: f64,
}

impl View {
    pub fn read(v: &Value) -> Self { Self { turn: geom::num(v, "turn", 0.0), tilt: geom::num(v, "tilt", 0.0), zoom: geom::num(v, "zoom", 1.0) } }
}

pub enum Ground {
    Clear,
    /// Top and bottom colour.
    Colors(Rgb, Rgb),
}

impl Ground {
    pub fn read(v: &Value) -> Self {
        let color = |key: &str| v[key].as_str().and_then(hex).unwrap_or([1.0; 3]);
        match v["style"].as_str() {
            Some("plain") => Self::Colors(color("color"), color("color")),
            Some("fade") => Self::Colors(color("color"), color("color2")),
            _ => Self::Clear,
        }
    }
}

fn linear(c: f64) -> f32 { (if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }) as f32 }
fn lin(c: Rgb) -> F3 { c.map(linear) }

fn dot(a: F3, b: F3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn unit(a: F3) -> F3 {
    let k = 1.0 / dot(a, a).sqrt().max(1e-9);
    a.map(|x| x * k)
}
fn blend(a: F3, b: F3, t: f32) -> F3 { [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t) }
fn step(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Where the body's second colour shows, 0 to 1, by the direction on the unit shape.
pub fn pattern(kind: &str, d: F3) -> f32 {
    match kind {
        "fade" => step(-0.6, 0.75, -d[1]),
        "belly" => {
            let e = ((d[0] / 0.6).powi(2) + ((d[1] + 0.5) / 0.52).powi(2)).sqrt();
            (1.0 - step(0.95, 1.0, e)) * step(0.0, 0.05, d[2])
        }
        "spots" => SPOTS.iter().fold(0.0f32, |m, s| {
            let near = dot(d, unit([s[0], s[1], s[2]]));
            m.max(step(s[3].cos() - 0.006, s[3].cos() + 0.006, near))
        }),
        "stripes" => step(-0.06, 0.06, (d[1] * 11.0 + 0.6).sin() - 0.25),
        "split" => step(-0.008, 0.008, d[0]),
        _ => 0.0,
    }
}

/// Direction and opening angle of each spot.
pub const SPOTS: [[f32; 4]; 12] = [
    [0.62, 0.7, 0.45, 0.2], [-0.3, 0.86, 0.5, 0.13], [-0.85, 0.45, 0.35, 0.17], [0.9, -0.05, 0.4, 0.14],
    [-0.75, -0.5, 0.5, 0.2], [0.55, -0.6, 0.65, 0.16], [0.1, 0.6, -0.8, 0.24], [-0.7, 0.2, -0.7, 0.18],
    [0.75, 0.1, -0.65, 0.2], [0.1, -0.4, -0.9, 0.17], [-0.05, -0.8, 0.62, 0.1], [0.2, 0.98, -0.1, 0.12],
];

struct Finish {
    spec: f32,
    tight: f32,
    rim: f32,
    kind: u8,
}

fn finish(name: &str) -> Finish {
    match name {
        "gloss" => Finish { spec: 0.75, tight: 90.0, rim: 0.3, kind: 1 },
        "pearl" => Finish { spec: 0.35, tight: 28.0, rim: 0.42, kind: 2 },
        "toon" => Finish { spec: 0.0, tight: 1.0, rim: 0.0, kind: 3 },
        _ => Finish { spec: 0.07, tight: 12.0, rim: 0.2, kind: 0 },
    }
}

/// Light at one point: base colour (linear), normal and view direction in camera space.
fn shade(base: F3, n: F3, v: F3, ao: f32, f: &Finish) -> F3 {
    let key = unit([-0.45, 0.78, 0.72]);
    let fill = unit([0.85, 0.1, 0.5]);
    let mut k = ((dot(n, key) + 0.35) / 1.35).clamp(0.0, 1.0);
    k = k * k * (3.0 - 2.0 * k);
    let mut open = ao;
    if f.kind == 3 {
        k = 0.25 + 0.75 * step(0.42, 0.46, k);
        open = 1.0;
    }
    let h = n[1] * 0.5 + 0.5;
    let light = (0.36 + 0.2 * h + 0.6 * k + 0.1 * dot(n, fill).max(0.0)) * open;
    // Shade keeps its colour: it goes toward the colour times itself, not toward grey.
    let deep = [0, 1, 2].map(|i| base[i] * (0.45 + 0.55 * base[i]));
    let mut c = blend(deep, base, light.clamp(0.0, 1.0)).map(|x| x * light);
    let edge = (1.0 - dot(n, v).max(0.0)).powi(3);
    let glow = f.rim * edge * (0.35 + 0.65 * h) * open;
    if f.kind == 2 {
        let sheen = [0.5 + 0.5 * n[0], 0.62, 0.5 - 0.5 * n[0] + 0.35];
        c = blend(c, [0, 1, 2].map(|i| c[i] * 0.7 + sheen[i] * 0.35), 0.35 + 0.4 * edge);
    }
    let half = unit([key[0] + v[0], key[1] + v[1], key[2] + v[2]]);
    let shine = f.spec * dot(n, half).max(0.0).powf(f.tight) * open + if f.kind == 1 { 0.12 * dot(n, half).max(0.0).powf(10.0) * open } else { 0.0 };
    [0, 1, 2].map(|i| c[i] + glow * (0.5 + 0.5 * base[i]) + shine)
}

/// Linear to sRGB bytes, by table.
fn curve() -> Vec<f32> {
    (0..=4096)
        .map(|i| {
            let c = i as f64 / 4096.0;
            (if c <= 0.0031308 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 }) as f32
        })
        .collect()
}

struct Corner {
    /// Screen place in samples, and 1 / distance.
    s: [f32; 3],
    p: F3,
    n: F3,
    d: F3,
    ao: f32,
}

/// RGBA, `size` by `size`, not multiplied by alpha.
pub fn draw(scene: &Scene, view: &View, ground: &Ground, size: usize) -> Vec<u8> {
    // Corners are smoothed by drawing larger: small pictures need it most.
    let fine = if size <= 256 { 4 } else { 2 };
    let wide = size * fine;
    let turn = geom::compose(&geom::euler([view.tilt, 0.0, 0.0]), &geom::euler([0.0, view.turn, 0.0]));
    let far = scene.radius * MARGIN / (FOV.to_radians() / 2.0).sin();
    let focal = view.zoom / (FOV.to_radians() / 2.0).tan();
    let middle = [0.0, scene.middle, 0.0];
    let half = wide as f64 / 2.0;
    let small = |a: V| a.map(|x| x as f32);

    let table = curve();
    let srgb = |c: F3| c.map(|x| table[(x.clamp(0.0, 1.0) * 4096.0) as usize]);
    let two = lin(scene.color2);

    let corners: Vec<Vec<Corner>> = scene
        .pieces
        .iter()
        .map(|piece| {
            (0..piece.mesh.pos.len())
                .map(|i| {
                    let p = geom::apply(&turn, sub(piece.mesh.pos[i], middle));
                    let away = (far - p[2]).max(1e-3);
                    let at = |x: f64| x * focal / away * half;
                    Corner {
                        s: [(half + at(p[0])) as f32, (half - at(p[1])) as f32, (1.0 / away) as f32],
                        p: small(p),
                        n: small(geom::apply(&turn, piece.mesh.nor[i])),
                        d: small(piece.mesh.dir[i]),
                        ao: piece.ao[i] as f32,
                    }
                })
                .collect()
        })
        .collect();

    let mut out = vec![0u8; size * size * 4];
    // A band of rows at a time, so that a large picture needs little memory.
    let rows = 64usize;
    let mut depth = vec![0f32; wide * rows * fine];
    let mut color = vec![[0f32; 4]; wide * rows * fine];
    let mut from = 0;
    while from < size {
        let count = rows.min(size - from);
        let (top, tall) = (from * fine, count * fine);
        depth.fill(0.0);
        for y in 0..tall {
            for x in 0..wide {
                color[y * wide + x] = behind(scene, view, ground, &turn, far, focal, (x as f64 + 0.5) / half - 1.0, 1.0 - ((y + top) as f64 + 0.5) / half);
            }
        }
        for (piece, corners) in scene.pieces.iter().zip(&corners) {
            let base = lin(piece.color);
            let look = finish(&piece.finish);
            let patterned = piece.owner == "body" && scene.pattern != "plain";
            for t in &piece.mesh.tri {
                let [a, b, c] = t.map(|i| &corners[i as usize]);
                // Counter-clockwise on a screen whose y goes down: a negative area faces the camera.
                let area = (b.s[0] - a.s[0]) * (c.s[1] - a.s[1]) - (b.s[1] - a.s[1]) * (c.s[0] - a.s[0]);
                if area >= 0.0 {
                    continue;
                }
                let low = |i: usize| a.s[i].min(b.s[i]).min(c.s[i]);
                let high = |i: usize| a.s[i].max(b.s[i]).max(c.s[i]);
                let (x0, x1) = ((low(0) - 0.5).ceil().max(0.0) as usize, (high(0) - 0.5).floor().min(wide as f32 - 1.0));
                let (y0, y1) = ((low(1) - 0.5).ceil().max(top as f32) as usize, (high(1) - 0.5).floor().min((top + tall) as f32 - 1.0));
                if x1 < 0.0 || y1 < top as f32 {
                    continue;
                }
                for y in y0..=y1 as usize {
                    for x in x0..=x1 as usize {
                        let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                        let wa = ((b.s[0] - px) * (c.s[1] - py) - (b.s[1] - py) * (c.s[0] - px)) / area;
                        let wb = ((c.s[0] - px) * (a.s[1] - py) - (c.s[1] - py) * (a.s[0] - px)) / area;
                        let wc = 1.0 - wa - wb;
                        if wa < 0.0 || wb < 0.0 || wc < 0.0 {
                            continue;
                        }
                        let near = wa * a.s[2] + wb * b.s[2] + wc * c.s[2];
                        let slot = (y - top) * wide + x;
                        if near <= depth[slot] {
                            continue;
                        }
                        depth[slot] = near;
                        let (wa, wb, wc) = (wa * a.s[2] / near, wb * b.s[2] / near, wc * c.s[2] / near);
                        let at = |f: fn(&Corner) -> &F3| [0, 1, 2].map(|i| wa * f(a)[i] + wb * f(b)[i] + wc * f(c)[i]);
                        let p = at(|c| &c.p);
                        let eye = unit([-p[0], -p[1], far as f32 - p[2]]);
                        let base = if patterned { blend(base, two, pattern(&scene.pattern, unit(at(|c| &c.d)))) } else { base };
                        let lit = srgb(shade(base, unit(at(|c| &c.n)), eye, wa * a.ao + wb * b.ao + wc * c.ao, &look));
                        color[slot] = [lit[0], lit[1], lit[2], 1.0];
                    }
                }
            }
        }
        for y in 0..count {
            for x in 0..size {
                let mut sum = [0f32; 4];
                for sy in 0..fine {
                    for sx in 0..fine {
                        let c = color[(y * fine + sy) * wide + x * fine + sx];
                        for i in 0..3 {
                            sum[i] += c[i] * c[3];
                        }
                        sum[3] += c[3];
                    }
                }
                let slot = ((from + y) * size + x) * 4;
                if sum[3] > 0.0 {
                    for i in 0..3 {
                        out[slot + i] = (sum[i] / sum[3] * 255.0 + 0.5).clamp(0.0, 255.0) as u8;
                    }
                    out[slot + 3] = (sum[3] / (fine * fine) as f32 * 255.0 + 0.5).clamp(0.0, 255.0) as u8;
                }
            }
        }
        from += count;
    }
    out
}

/// What is behind the avatar at a place of the picture (-1 to 1): the background and the shadow on the floor.
#[allow(clippy::too_many_arguments)]
fn behind(scene: &Scene, view: &View, ground: &Ground, turn: &geom::M, far: f64, focal: f64, x: f64, y: f64) -> [f32; 4] {
    let mut dark = 0.0;
    if view.tilt > 0.5 {
        // The ray in the avatar's own space: the turn's transpose undoes it.
        let back = |a: V| [0, 1, 2].map(|i| turn[0][i] * a[0] + turn[1][i] * a[1] + turn[2][i] * a[2]);
        let from = back([0.0, 0.0, far]);
        let along = back([x / focal, y / focal, -1.0]);
        let t = (scene.floor - scene.middle - from[1]) / along[1];
        if t > 0.0 {
            let (px, pz) = (from[0] + along[0] * t, from[2] + along[2] * t);
            dark = shadow(len([px, 0.0, pz]) / (scene.foot * 1.25));
        }
    }
    match ground {
        Ground::Clear => [0.13, 0.1, 0.2, dark as f32],
        Ground::Colors(top, bottom) => {
            let c = mix(mix(*top, *bottom, (1.0 - y) / 2.0), [0.13, 0.1, 0.2], dark);
            [c[0] as f32, c[1] as f32, c[2] as f32, 1.0]
        }
    }
}

/// Strength of the floor shadow at a distance from its middle (1 is its edge).
pub fn shadow(r: f64) -> f64 { 0.34 * (1.0 - geom::smoothstep(0.25, 1.0, r)) }

pub fn png(rgba: &[u8], size: usize) -> Result<Vec<u8>, MethodError> {
    use image::ImageEncoder;
    let mut out = Vec::new();
    image::codecs::png::PngEncoder::new_with_quality(&mut out, image::codecs::png::CompressionType::Default, image::codecs::png::FilterType::Adaptive)
        .write_image(rgba, size as u32, size as u32, image::ExtendedColorType::Rgba8)
        .map_err(|error| MethodError::new(format!("The picture could not be written: {error}")))?;
    Ok(out)
}

/// A JPEG has no see-through places: they become white.
pub fn jpeg(rgba: &[u8], size: usize, quality: u8) -> Result<Vec<u8>, MethodError> {
    let rgb: Vec<u8> = rgba
        .chunks_exact(4)
        .flat_map(|p| {
            let a = u32::from(p[3]);
            [p[0], p[1], p[2]].map(|c| ((u32::from(c) * a + 255 * (255 - a) + 127) / 255) as u8)
        })
        .collect();
    let mut out = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, quality)
        .encode(&rgb, size as u32, size as u32, image::ExtendedColorType::Rgb8)
        .map_err(|error| MethodError::new(format!("The picture could not be written: {error}")))?;
    Ok(out)
}

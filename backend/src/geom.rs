//! Shapes from formulas: every body and object is made here, no model files.
//! `page/three/geom.ts` is the same code for the page; `tests-data/golden.json` holds both to it.

use serde_json::Value;

pub type V = [f64; 3];

pub fn add(a: V, b: V) -> V { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
pub fn sub(a: V, b: V) -> V { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
pub fn mul(a: V, k: f64) -> V { [a[0] * k, a[1] * k, a[2] * k] }
pub fn dot(a: V, b: V) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
pub fn cross(a: V, b: V) -> V { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
pub fn len(a: V) -> f64 { dot(a, a).sqrt() }
pub fn norm(a: V) -> V {
    let l = len(a);
    if l < 1e-12 { [0.0, 1.0, 0.0] } else { mul(a, 1.0 / l) }
}
pub fn smoothstep(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A rotation as three rows.
pub type M = [V; 3];
pub fn apply(m: &M, p: V) -> V { [dot(m[0], p), dot(m[1], p), dot(m[2], p)] }
pub fn compose(a: &M, b: &M) -> M {
    let col = |i: usize| [b[0][i], b[1][i], b[2][i]];
    [0, 1, 2].map(|r| [dot(a[r], col(0)), dot(a[r], col(1)), dot(a[r], col(2))])
}
/// Turn about x, then y, then z, in degrees.
pub fn euler(r: V) -> M {
    let (sx, cx) = r[0].to_radians().sin_cos();
    let (sy, cy) = r[1].to_radians().sin_cos();
    let (sz, cz) = r[2].to_radians().sin_cos();
    let x = [[1.0, 0.0, 0.0], [0.0, cx, -sx], [0.0, sx, cx]];
    let y = [[cy, 0.0, sy], [0.0, 1.0, 0.0], [-sy, 0.0, cy]];
    let z = [[cz, -sz, 0.0], [sz, cz, 0.0], [0.0, 0.0, 1.0]];
    compose(&z, &compose(&y, &x))
}
/// The shortest turn that takes +Y to `a`.
pub fn y_to(a: V) -> M {
    let c = a[1];
    if c < -0.9999 {
        return [[1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, -1.0]];
    }
    let (vx, vz) = (a[2], -a[0]);
    let k = 1.0 / (1.0 + c);
    [[c + vx * vx * k, -vz, vx * vz * k], [vz, c, -vx], [vx * vz * k, vx, c + vz * vz * k]]
}

#[derive(Clone, Default)]
pub struct Mesh {
    pub pos: Vec<V>,
    /// The direction a vertex had on the unit shape; the body's pattern is drawn from it.
    pub dir: Vec<V>,
    pub nor: Vec<V>,
    pub tri: Vec<[u32; 3]>,
}

impl Mesh {
    fn vertex(&mut self, p: V, d: V) -> u32 {
        self.pos.push(p);
        self.dir.push(d);
        (self.pos.len() - 1) as u32
    }
    pub fn map(mut self, f: impl Fn(V) -> V) -> Self {
        for p in &mut self.pos {
            *p = f(*p);
        }
        self
    }
    /// The other side: x mirrored, faces turned back out.
    pub fn mirrored(&self) -> Self {
        let mut out = self.clone();
        for p in out.pos.iter_mut().chain(out.dir.iter_mut()) {
            p[0] = -p[0];
        }
        for t in &mut out.tri {
            t.swap(1, 2);
        }
        out
    }
    pub fn normals(&mut self) {
        let mut n = vec![[0.0; 3]; self.pos.len()];
        for t in &self.tri {
            let [a, b, c] = t.map(|i| self.pos[i as usize]);
            let face = cross(sub(b, a), sub(c, a));
            for i in t {
                n[*i as usize] = add(n[*i as usize], face);
            }
        }
        self.nor = n.into_iter().map(norm).collect();
    }
}

pub fn num(v: &Value, key: &str, default: f64) -> f64 { v[key].as_f64().unwrap_or(default) }
pub fn list(v: &Value) -> Vec<f64> { v.as_array().into_iter().flatten().map(|x| x.as_f64().unwrap_or(0.0)).collect() }
pub fn vec3(v: &Value, default: V) -> V {
    match v {
        Value::Number(n) => [n.as_f64().unwrap_or(1.0); 3],
        Value::Array(_) => {
            let l = list(v);
            [0, 1, 2].map(|i| l.get(i).copied().unwrap_or(0.0))
        }
        _ => default,
    }
}
pub fn points(v: &Value) -> Vec<Vec<f64>> { v.as_array().into_iter().flatten().map(list).collect() }

/// One round shape and its knobs.
#[derive(Clone)]
pub struct Blob {
    /// 2 is a ball; higher is squarer.
    pub n: f64,
    pub s: V,
    pub taper: f64,
    pub belly: f64,
    /// Below this height (of 1) the bottom is pressed flat.
    pub flat: f64,
    pub hem: f64,
    pub hem_n: f64,
    pub petals: f64,
    pub petal: f64,
    pub phase: f64,
    /// Petals round outside and narrow between, like a cloud's.
    pub puff: bool,
    pub tip: f64,
    pub tip_pow: f64,
    pub curl: f64,
    pub heart: f64,
}

impl Blob {
    pub fn read(v: &Value) -> Self {
        Self {
            n: num(v, "n", 2.0),
            s: vec3(&v["s"], [1.0; 3]),
            taper: num(v, "taper", 0.0),
            belly: num(v, "belly", 0.0),
            flat: num(v, "flat", 1.0),
            hem: num(v, "hem", 0.0),
            hem_n: num(v, "hemN", 6.0),
            petals: num(v, "petals", 0.0),
            petal: num(v, "petal", 0.0),
            phase: num(v, "phase", 0.0).to_radians(),
            puff: v["puff"] == true,
            tip: num(v, "tip", 0.0),
            tip_pow: num(v, "tipPow", 8.0),
            curl: num(v, "curl", 0.0),
            heart: num(v, "heart", 0.0),
        }
    }

    /// The surface in the direction `d` (unit).
    pub fn at(&self, d: V) -> V {
        let r = (d[0].abs().powf(self.n) + d[1].abs().powf(self.n) + d[2].abs().powf(self.n)).powf(-1.0 / self.n);
        let [mut x, mut y, mut z] = mul(d, r);
        if self.petals > 0.0 {
            let a = self.petals * (y.atan2(x) - self.phase);
            let wave = if self.puff { 2.0 * (a / 2.0).cos().powi(2).max(1e-6).powf(0.36) - 1.0 } else { a.cos() };
            let m = 1.0 + self.petal * wave * (1.0 - d[2] * d[2]);
            x *= m;
            y *= m;
        }
        if self.heart > 0.0 {
            y += self.heart * ((x * x + 0.012).cbrt() - 0.45);
        }
        let t = y.clamp(-1.0, 1.0);
        let k = 1.0 - self.taper * t + self.belly * (1.0 - t * t);
        x *= k;
        z *= k;
        if self.hem > 0.0 {
            let m = 1.0 + self.hem * (self.hem_n * z.atan2(x)).cos() * smoothstep(0.0, 1.0, -t);
            x *= m;
            z *= m;
        }
        if self.flat < 1.0 && y < -self.flat {
            y = -self.flat + (y + self.flat) * 0.22;
        }
        if self.tip > 0.0 {
            let u = d[1].max(0.0).powf(self.tip_pow);
            y += self.tip * u;
            x += self.curl * u;
        }
        [x * self.s[0], y * self.s[1], z * self.s[2]]
    }

    /// Surface point and outward normal in the direction `d`.
    pub fn frame(&self, d: V) -> (V, V) {
        let d = norm(d);
        let helper = if d[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [0.0, 0.0, 1.0] };
        let t1 = norm(cross(helper, d));
        let t2 = cross(d, t1);
        let e = 1e-3;
        let diff = |t: V| sub(self.at(norm(add(d, mul(t, e)))), self.at(norm(sub(d, mul(t, e)))));
        (self.at(d), norm(cross(diff(t1), diff(t2))))
    }

    /// The point of the front at the picture position `x`, `y`: its direction, itself, its normal.
    pub fn front(&self, x: f64, y: f64) -> (V, V, V) {
        let (mut u, mut v) = (x / self.s[0], y / self.s[1]);
        let dir = |u: f64, v: f64| norm([u, v, (1.0 - u * u - v * v).max(0.02).sqrt()]);
        for _ in 0..10 {
            let l = (u * u + v * v).sqrt();
            if l > 0.985 {
                u *= 0.985 / l;
                v *= 0.985 / l;
            }
            let p = self.at(dir(u, v));
            u += (x - p[0]) / self.s[0] * 0.8;
            v += (y - p[1]) / self.s[1] * 0.8;
        }
        let l = (u * u + v * v).sqrt();
        if l > 0.985 {
            u *= 0.985 / l;
            v *= 0.985 / l;
        }
        let e = 1e-3;
        let du = sub(self.at(dir(u + e, v)), self.at(dir(u - e, v)));
        let dv = sub(self.at(dir(u, v + e)), self.at(dir(u, v - e)));
        let d = dir(u, v);
        (d, self.at(d), norm(cross(du, dv)))
    }

    /// Where something with an opening of radius `fit` sits when it is pushed on from `d`.
    pub fn seat(&self, d: V, fit: f64) -> f64 {
        let helper = if d[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [0.0, 0.0, 1.0] };
        let t1 = norm(cross(helper, d));
        let t2 = cross(d, t1);
        let ring = |a: f64| {
            let (s, c) = a.sin_cos();
            let (mut wide, mut high) = (0.0, 0.0);
            for t in [t1, mul(t1, -1.0), t2, mul(t2, -1.0)] {
                let p = self.at(norm(add(mul(d, c), mul(t, s))));
                let h = dot(p, d);
                high += h / 4.0;
                wide += len(sub(p, mul(d, h))) / 4.0;
            }
            (wide, high)
        };
        let (mut low, mut high) = (0.02, 65f64.to_radians());
        for _ in 0..24 {
            let mid = (low + high) / 2.0;
            if ring(mid).0 < fit { low = mid } else { high = mid }
        }
        ring((low + high) / 2.0).1
    }
}

pub fn ball(shape: &Blob, rows: usize, cols: usize) -> Mesh {
    let mut m = Mesh::default();
    let top = m.vertex(shape.at([0.0, 1.0, 0.0]), [0.0, 1.0, 0.0]);
    for i in 1..rows {
        let (st, ct) = (std::f64::consts::PI * i as f64 / rows as f64).sin_cos();
        for j in 0..cols {
            let (sp, cp) = (std::f64::consts::TAU * j as f64 / cols as f64).sin_cos();
            let d = [st * cp, ct, st * sp];
            m.vertex(shape.at(d), d);
        }
    }
    let bottom = m.vertex(shape.at([0.0, -1.0, 0.0]), [0.0, -1.0, 0.0]);
    let v = |i: usize, j: usize| (1 + (i - 1) * cols + j % cols) as u32;
    for j in 0..cols {
        m.tri.push([top, v(1, j + 1), v(1, j)]);
        for i in 1..rows - 1 {
            m.tri.push([v(i, j), v(i, j + 1), v(i + 1, j)]);
            m.tri.push([v(i, j + 1), v(i + 1, j + 1), v(i + 1, j)]);
        }
        m.tri.push([bottom, v(rows - 1, j), v(rows - 1, j + 1)]);
    }
    m
}

/// Catmull-Rom through the points, `steps` per span.
pub fn smooth(pts: &[Vec<f64>], steps: usize, closed: bool) -> Vec<Vec<f64>> {
    let n = pts.len() as i64;
    if n < 3 && !closed {
        let steps = steps.max(2);
        return (0..=steps)
            .map(|i| {
                let t = i as f64 / steps as f64;
                pts[0].iter().zip(&pts[pts.len() - 1]).map(|(a, b)| a + (b - a) * t).collect()
            })
            .collect();
    }
    let at = |i: i64| -> &Vec<f64> { &pts[(if closed { i.rem_euclid(n) } else { i.clamp(0, n - 1) }) as usize] };
    let spans = if closed { n } else { n - 1 };
    let mut out = Vec::new();
    for i in 0..spans {
        for s in 0..steps {
            let t = s as f64 / steps as f64;
            let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
            out.push(
                (0..b.len())
                    .map(|k| 0.5 * (2.0 * b[k] + (c[k] - a[k]) * t + (2.0 * a[k] - 5.0 * b[k] + 4.0 * c[k] - d[k]) * t * t + (3.0 * b[k] - a[k] - 3.0 * c[k] + d[k]) * t * t * t))
                    .collect(),
            );
        }
    }
    if !closed {
        out.push(pts[pts.len() - 1].clone());
    }
    out
}

/// Corners of a profile become small arcs.
fn rounded(pts: &[Vec<f64>], radius: f64) -> Vec<Vec<f64>> {
    let mut out = vec![pts[0].clone()];
    for i in 1..pts.len() - 1 {
        let (a, b, c) = (&pts[i - 1], &pts[i], &pts[i + 1]);
        let toward = |p: &Vec<f64>| {
            let (x, y) = (p[0] - b[0], p[1] - b[1]);
            let l = (x * x + y * y).sqrt().max(1e-9);
            let cut = radius.min(l / 2.0);
            vec![b[0] + x / l * cut, b[1] + y / l * cut]
        };
        let (from, to) = (toward(a), toward(c));
        for s in 0..=4 {
            let t = s as f64 / 4.0;
            out.push((0..2).map(|k| (1.0 - t) * (1.0 - t) * from[k] + 2.0 * t * (1.0 - t) * b[k] + t * t * to[k]).collect());
        }
    }
    out.push(pts[pts.len() - 1].clone());
    out
}

/// A profile ([radius, height], bottom to top) turned about the y axis.
pub fn lathe(pts: &[Vec<f64>], radius: f64, soft: bool, cols: usize) -> Mesh {
    let profile = if soft { smooth(pts, 6, false) } else { rounded(pts, radius) };
    let mut m = Mesh::default();
    let mut rings: Vec<Vec<u32>> = Vec::new();
    for p in &profile {
        let (r, y) = (p[0].max(0.0), p[1]);
        if r < 1e-6 {
            rings.push(vec![m.vertex([0.0, y, 0.0], [0.0, 1.0, 0.0])]);
        } else {
            rings.push(
                (0..cols)
                    .map(|j| {
                        let (s, c) = (std::f64::consts::TAU * j as f64 / cols as f64).sin_cos();
                        m.vertex([r * c, y, r * s], [c, 0.0, s])
                    })
                    .collect(),
            );
        }
    }
    for pair in rings.windows(2) {
        let (low, high) = (&pair[0], &pair[1]);
        for j in 0..cols {
            let k = (j + 1) % cols;
            match (low.len() > 1, high.len() > 1) {
                (true, true) => {
                    m.tri.push([low[j], high[j], low[k]]);
                    m.tri.push([high[j], high[k], low[k]]);
                }
                (false, true) => m.tri.push([low[0], high[j], high[k]]),
                (true, false) => m.tri.push([high[0], low[k], low[j]]),
                (false, false) => {}
            }
        }
    }
    m
}

/// One step of a tube: the place, which way its thin side looks, and how thick it is there.
pub struct Step {
    pub p: V,
    pub up: V,
    pub k: f64,
}

/// A tube along `path`; `r` is half its thickness along `up`, `w` across.
pub fn tube(path: &[Step], r: f64, w: f64, closed: bool, sides: usize) -> Mesh {
    let n = path.len();
    let mut m = Mesh::default();
    let mut rings: Vec<Vec<u32>> = Vec::new();
    let frame = |i: usize| {
        let (a, b) = if closed { ((i + n - 1) % n, (i + 1) % n) } else { (i.saturating_sub(1), (i + 1).min(n - 1)) };
        let t = norm(sub(path[b].p, path[a].p));
        let up = norm(sub(path[i].up, mul(t, dot(path[i].up, t))));
        (t, up, cross(t, up))
    };
    let mut ring = |m: &mut Mesh, c: V, up: V, side: V, k: f64| {
        rings.push(
            (0..sides)
                .map(|j| {
                    let (s, co) = (std::f64::consts::TAU * j as f64 / sides as f64).sin_cos();
                    let o = add(mul(up, co * r * k), mul(side, s * w * k));
                    m.vertex(add(c, o), norm(o))
                })
                .collect(),
        );
    };
    let round = r.min(w);
    let cap = [65f64, 40.0, 18.0];
    if !closed {
        let (t, up, side) = frame(0);
        for a in cap {
            let (s, c) = a.to_radians().sin_cos();
            ring(&mut m, sub(path[0].p, mul(t, s * round * path[0].k)), up, side, path[0].k * c);
        }
    }
    for (i, step) in path.iter().enumerate() {
        let (_, up, side) = frame(i);
        ring(&mut m, step.p, up, side, step.k);
    }
    if !closed {
        let end = &path[n - 1];
        let (t, up, side) = frame(n - 1);
        for a in cap.iter().rev() {
            let (s, c) = a.to_radians().sin_cos();
            ring(&mut m, add(end.p, mul(t, s * round * end.k)), up, side, end.k * c);
        }
    }
    let count = rings.len();
    for i in 0..if closed { count } else { count - 1 } {
        let (a, b) = (&rings[i], &rings[(i + 1) % count]);
        for j in 0..sides {
            let k = (j + 1) % sides;
            m.tri.push([a[j], a[k], b[j]]);
            m.tri.push([a[k], b[k], b[j]]);
        }
    }
    if !closed {
        let (first, last) = (rings[0].clone(), rings[count - 1].clone());
        let (t0, _, _) = frame(0);
        let (t1, _, _) = frame(n - 1);
        let start = m.vertex(sub(path[0].p, mul(t0, round * path[0].k)), mul(t0, -1.0));
        let end = m.vertex(add(path[n - 1].p, mul(t1, round * path[n - 1].k)), t1);
        for j in 0..sides {
            let k = (j + 1) % sides;
            m.tri.push([start, first[k], first[j]]);
            m.tri.push([end, last[j], last[k]]);
        }
    }
    m
}

/// A free path's own up directions: carried along so that the tube does not twist.
pub fn carried(pts: &[Vec<f64>], widths: &[f64]) -> Vec<Step> {
    let p: Vec<V> = pts.iter().map(|q| [q[0], q[1], q[2]]).collect();
    let n = p.len();
    let mut up = [0.0, 0.0, 1.0];
    (0..n)
        .map(|i| {
            let t = norm(sub(p[(i + 1).min(n - 1)], p[i.saturating_sub(1)]));
            let mut next = sub(up, mul(t, dot(up, t)));
            if len(next) < 1e-6 {
                next = cross(t, [1.0, 0.0, 0.0]);
            }
            up = norm(next);
            Step { p: p[i], up, k: widths[i] }
        })
        .collect()
}

/// The thickness along a path of `n` steps from a few given ones.
pub fn widths(k: &[f64], n: usize) -> Vec<f64> {
    if k.is_empty() {
        return vec![1.0; n];
    }
    (0..n)
        .map(|i| {
            let x = i as f64 / (n - 1).max(1) as f64 * (k.len() - 1) as f64;
            let a = (x.floor() as usize).min(k.len() - 1);
            let b = (a + 1).min(k.len() - 1);
            k[a] + (k[b] - k[a]) * (x - a as f64)
        })
        .collect()
}

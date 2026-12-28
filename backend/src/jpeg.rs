//! A baseline JPEG writer (ITU T.81), full colour resolution, with the standard's example tables.
//! The crate set Core builds Applets with has PNG but no JPEG, and an agent's picture must be small.

const LUMA: [u8; 64] = [
    16, 11, 10, 16, 24, 40, 51, 61, 12, 12, 14, 19, 26, 58, 60, 55, 14, 13, 16, 24, 40, 57, 69, 56, 14, 17, 22, 29, 51, 87, 80, 62, 18, 22, 37, 56, 68, 109, 103, 77, 24, 35, 55, 64, 81, 104, 113,
    92, 49, 64, 78, 87, 103, 121, 120, 101, 72, 92, 95, 98, 112, 100, 103, 99,
];
const CHROMA: [u8; 64] = [
    17, 18, 24, 47, 99, 99, 99, 99, 18, 21, 26, 66, 99, 99, 99, 99, 24, 26, 56, 99, 99, 99, 99, 99, 47, 66, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99,
    99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99,
];
const ZIGZAG: [usize; 64] = [
    0, 1, 8, 16, 9, 2, 3, 10, 17, 24, 32, 25, 18, 11, 4, 5, 12, 19, 26, 33, 40, 48, 41, 34, 27, 20, 13, 6, 7, 14, 21, 28, 35, 42, 49, 56, 57, 50, 43, 36, 29, 22, 15, 23, 30, 37, 44, 51, 58, 59, 52, 45,
    38, 31, 39, 46, 53, 60, 61, 54, 47, 55, 62, 63,
];
const DC_BITS: [u8; 16] = [0, 1, 5, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0];
const DC: [u8; 12] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
const AC_BITS: [u8; 16] = [0, 2, 1, 3, 3, 2, 4, 3, 5, 5, 4, 4, 0, 0, 1, 125];
const AC: [u8; 162] = [
    0x01, 0x02, 0x03, 0x00, 0x04, 0x11, 0x05, 0x12, 0x21, 0x31, 0x41, 0x06, 0x13, 0x51, 0x61, 0x07, 0x22, 0x71, 0x14, 0x32, 0x81, 0x91, 0xa1, 0x08, 0x23, 0x42, 0xb1, 0xc1, 0x15, 0x52, 0xd1, 0xf0,
    0x24, 0x33, 0x62, 0x72, 0x82, 0x09, 0x0a, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x25, 0x26, 0x27, 0x28, 0x29, 0x2a, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0x3a, 0x43, 0x44, 0x45, 0x46, 0x47, 0x48, 0x49,
    0x4a, 0x53, 0x54, 0x55, 0x56, 0x57, 0x58, 0x59, 0x5a, 0x63, 0x64, 0x65, 0x66, 0x67, 0x68, 0x69, 0x6a, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7a, 0x83, 0x84, 0x85, 0x86, 0x87, 0x88, 0x89,
    0x8a, 0x92, 0x93, 0x94, 0x95, 0x96, 0x97, 0x98, 0x99, 0x9a, 0xa2, 0xa3, 0xa4, 0xa5, 0xa6, 0xa7, 0xa8, 0xa9, 0xaa, 0xb2, 0xb3, 0xb4, 0xb5, 0xb6, 0xb7, 0xb8, 0xb9, 0xba, 0xc2, 0xc3, 0xc4, 0xc5,
    0xc6, 0xc7, 0xc8, 0xc9, 0xca, 0xd2, 0xd3, 0xd4, 0xd5, 0xd6, 0xd7, 0xd8, 0xd9, 0xda, 0xe1, 0xe2, 0xe3, 0xe4, 0xe5, 0xe6, 0xe7, 0xe8, 0xe9, 0xea, 0xf1, 0xf2, 0xf3, 0xf4, 0xf5, 0xf6, 0xf7, 0xf8,
    0xf9, 0xfa,
];

/// Code and length of every symbol.
fn codes(bits: &[u8; 16], symbols: &[u8]) -> [(u16, u8); 256] {
    let mut out = [(0, 0); 256];
    let (mut code, mut next) = (0u16, 0);
    for (i, count) in bits.iter().enumerate() {
        for _ in 0..*count {
            out[usize::from(symbols[next])] = (code, i as u8 + 1);
            code += 1;
            next += 1;
        }
        code <<= 1;
    }
    out
}

struct Bits {
    out: Vec<u8>,
    held: u32,
    count: u8,
}

impl Bits {
    fn put(&mut self, value: u16, length: u8) {
        self.held = (self.held << length) | u32::from(value);
        self.count += length;
        while self.count >= 8 {
            self.count -= 8;
            let byte = (self.held >> self.count) as u8;
            self.out.push(byte);
            if byte == 0xff {
                self.out.push(0);
            }
        }
        self.held &= (1 << self.count) - 1;
    }
    /// A number as its size and its own bits.
    fn size(value: i32) -> (u8, u16) {
        let size = 32 - value.unsigned_abs().leading_zeros();
        let bits = if value < 0 { value + (1 << size) - 1 } else { value };
        (size as u8, bits as u16)
    }
}

fn table(base: &[u8; 64], quality: u8) -> [u8; 64] {
    let q = i32::from(quality.clamp(1, 100));
    let scale = if q < 50 { 5000 / q } else { 200 - 2 * q };
    base.map(|v| ((i32::from(v) * scale + 50) / 100).clamp(1, 255) as u8)
}

fn section(out: &mut Vec<u8>, marker: u8, body: &[u8]) {
    out.extend([0xff, marker]);
    out.extend((body.len() as u16 + 2).to_be_bytes());
    out.extend(body);
}

/// `rgb` is `size` by `size`, three bytes a pixel.
pub fn encode(rgb: &[u8], size: usize, quality: u8) -> Vec<u8> {
    let tables = [table(&LUMA, quality), table(&CHROMA, quality)];
    let mut out = vec![0xff, 0xd8];
    section(&mut out, 0xe0, b"JFIF\0\x01\x01\0\0\x01\0\x01\0\0");
    for (id, table) in tables.iter().enumerate() {
        let body: Vec<u8> = std::iter::once(id as u8).chain(ZIGZAG.iter().map(|&i| table[i])).collect();
        section(&mut out, 0xdb, &body);
    }
    let [high, low] = (size as u16).to_be_bytes();
    section(&mut out, 0xc0, &[8, high, low, high, low, 3, 1, 0x11, 0, 2, 0x11, 1, 3, 0x11, 1]);
    for (id, bits, symbols) in [(0x00, &DC_BITS, &DC[..]), (0x10, &AC_BITS, &AC[..])] {
        section(&mut out, 0xc4, &[&[id], &bits[..], symbols].concat());
    }
    section(&mut out, 0xda, &[3, 1, 0, 2, 0, 3, 0, 0, 63, 0]);

    let mut wave = [[0f32; 8]; 8];
    for (u, row) in wave.iter_mut().enumerate() {
        for (x, v) in row.iter_mut().enumerate() {
            let k = if u == 0 { std::f32::consts::FRAC_1_SQRT_2 } else { 1.0 };
            *v = 0.5 * k * ((2 * x + 1) as f32 * u as f32 * std::f32::consts::PI / 16.0).cos();
        }
    }
    let (dc, ac) = (codes(&DC_BITS, &DC), codes(&AC_BITS, &AC));
    let mut bits = Bits { out, held: 0, count: 0 };
    let mut last = [0i32; 3];
    for by in (0..size).step_by(8) {
        for bx in (0..size).step_by(8) {
            let mut planes = [[0f32; 64]; 3];
            for i in 0..64 {
                // Past the edge the last pixel goes on.
                let (x, y) = ((bx + i % 8).min(size - 1), (by + i / 8).min(size - 1));
                let [r, g, b] = [0, 1, 2].map(|c| f32::from(rgb[(y * size + x) * 3 + c]));
                planes[0][i] = 0.299 * r + 0.587 * g + 0.114 * b - 128.0;
                planes[1][i] = -0.168_736 * r - 0.331_264 * g + 0.5 * b;
                planes[2][i] = 0.5 * r - 0.418_688 * g - 0.081_312 * b;
            }
            for (c, plane) in planes.iter().enumerate() {
                let mut rows = [0f32; 64];
                for y in 0..8 {
                    for u in 0..8 {
                        rows[y * 8 + u] = (0..8).map(|x| wave[u][x] * plane[y * 8 + x]).sum();
                    }
                }
                let table = &tables[c.min(1)];
                let value = |i: usize| -> i32 {
                    let (u, v) = (i % 8, i / 8);
                    let sum: f32 = (0..8).map(|y| wave[v][y] * rows[y * 8 + u]).sum();
                    (sum / f32::from(table[i])).round() as i32
                };
                let first = value(0);
                let (size, own) = Bits::size(first - last[c]);
                last[c] = first;
                let (code, length) = dc[usize::from(size)];
                bits.put(code, length);
                bits.put(own, size);
                let mut zeros = 0u8;
                for &i in &ZIGZAG[1..] {
                    let v = value(i);
                    if v == 0 {
                        zeros += 1;
                        continue;
                    }
                    while zeros > 15 {
                        bits.put(ac[0xf0].0, ac[0xf0].1);
                        zeros -= 16;
                    }
                    let (size, own) = Bits::size(v);
                    let (code, length) = ac[usize::from(zeros << 4 | size)];
                    bits.put(code, length);
                    bits.put(own, size);
                    zeros = 0;
                }
                if zeros > 0 {
                    bits.put(ac[0].0, ac[0].1);
                }
            }
        }
    }
    bits.put(0x7f, 7);
    bits.out.extend([0xff, 0xd9]);
    bits.out
}

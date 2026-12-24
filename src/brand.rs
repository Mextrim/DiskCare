// Original DiskCare mark. Coordinates are normalized to a square canvas.
type Point = (f32, f32);
type Rgb = [f32; 3];

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}
fn rounded_distance(x: f32, y: f32) -> f32 {
    let qx = (x - 0.5).abs() - 0.29;
    let qy = (y - 0.5).abs() - 0.29;
    qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - 0.19
}
fn inside(p: Point, polygon: &[Point]) -> bool {
    let mut hit = false;
    let mut j = polygon.len() - 1;
    for i in 0..polygon.len() {
        let (xi, yi) = polygon[i];
        let (xj, yj) = polygon[j];
        if (yi > p.1) != (yj > p.1) && p.0 < (xj - xi) * (p.1 - yi) / (yj - yi) + xi {
            hit = !hit;
        }
        j = i;
    }
    hit
}
fn edge_distance(p: Point, polygon: &[Point]) -> f32 {
    let mut best = f32::MAX;
    for i in 0..polygon.len() {
        let a = polygon[i];
        let b = polygon[(i + 1) % polygon.len()];
        let dx = b.0 - a.0;
        let dy = b.1 - a.1;
        let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
        best = best.min((p.0 - a.0 - t * dx).hypot(p.1 - a.1 - t * dy));
    }
    best
}
fn face(p: Point, poly: &[Point], fill: Rgb, edge: Rgb, color: &mut Rgb) {
    if inside(p, poly) {
        *color = if edge_distance(p, poly) < 0.0065 {
            edge
        } else {
            fill
        };
    }
}
fn sample(x: f32, y: f32) -> Option<Rgb> {
    let distance = rounded_distance(x, y);
    if distance > 0.0 {
        return None;
    }
    let glow = (1.0 - (x - 0.32).hypot(y - 0.18) * 1.5).clamp(0.0, 1.0);
    let mut color = mix(
        mix([15.0, 25.0, 44.0], [27.0, 48.0, 72.0], 1.0 - y),
        [35.0, 94.0, 104.0],
        glow * 0.52,
    );
    if distance > -0.014 {
        color = mix([49.0, 81.0, 103.0], [102.0, 220.0, 208.0], (1.0 - y) * 0.65);
    }
    let p = (x, y);
    // Draw the lower plates first so the upper plate naturally overlaps them.
    for (offset, level) in [(0.20_f32, 0_u8), (0.10, 1), (0.0, 2)] {
        let top = (0.50, 0.20 + offset);
        let right = (0.81, 0.37 + offset);
        let bottom = (0.50, 0.54 + offset);
        let left = (0.19, 0.37 + offset);
        let t = 0.048;
        let low_right = (right.0, right.1 + t);
        let low_bottom = (bottom.0, bottom.1 + t);
        let low_left = (left.0, left.1 + t);
        let edge = if level == 2 {
            [139.0, 255.0, 226.0]
        } else {
            [70.0, 205.0, 195.0]
        };
        face(
            p,
            &[left, bottom, low_bottom, low_left],
            [20.0, 111.0 + level as f32 * 12.0, 125.0],
            edge,
            &mut color,
        );
        face(
            p,
            &[bottom, right, low_right, low_bottom],
            [16.0, 153.0 + level as f32 * 12.0, 147.0],
            edge,
            &mut color,
        );
        let fill = if level == 2 {
            mix([57.0, 224.0, 195.0], [67.0, 143.0, 242.0], x * 0.75)
        } else {
            mix([28.0, 112.0, 123.0], [43.0, 174.0, 162.0], x)
        };
        face(p, &[top, right, bottom, left], fill, edge, &mut color);
    }
    let hub = ((x - 0.50) / 0.071).hypot((y - 0.37) / 0.036);
    if hub < 1.0 {
        color = if hub > 0.72 {
            [166.0, 255.0, 232.0]
        } else {
            [19.0, 81.0, 100.0]
        };
    }
    if ((x - 0.50) / 0.022).hypot((y - 0.37) / 0.012) < 1.0 {
        color = [102.0, 232.0, 212.0];
    }
    Some(color)
}

pub fn rgba(size: u32) -> Vec<u8> {
    let ss = if size <= 64 { 4 } else { 2 };
    let mut out = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let mut sum = [0.0; 3];
            let mut covered = 0.0;
            for sy in 0..ss {
                for sx in 0..ss {
                    let px = (x as f32 + (sx as f32 + 0.5) / ss as f32) / size as f32;
                    let py = (y as f32 + (sy as f32 + 0.5) / ss as f32) / size as f32;
                    if let Some(c) = sample(px, py) {
                        for k in 0..3 {
                            sum[k] += c[k];
                        }
                        covered += 1.0;
                    }
                }
            }
            for v in sum {
                out.push(if covered > 0.0 {
                    (v / covered).round().clamp(0.0, 255.0) as u8
                } else {
                    0
                });
            }
            out.push((255.0 * covered / (ss * ss) as f32).round() as u8);
        }
    }
    out
}

fn dib(size: u32) -> Vec<u8> {
    let pixels = rgba(size);
    let mut out = Vec::new();
    let u16le = |v: u16| v.to_le_bytes();
    let u32le = |v: u32| v.to_le_bytes();
    out.extend(u32le(40));
    out.extend(u32le(size));
    out.extend(u32le(size * 2));
    out.extend(u16le(1));
    out.extend(u16le(32));
    out.extend(u32le(0));
    out.extend(u32le(size * size * 4));
    out.extend([0u8; 16]);
    for y in (0..size as usize).rev() {
        for x in 0..size as usize {
            let i = (y * size as usize + x) * 4;
            out.extend([pixels[i + 2], pixels[i + 1], pixels[i], pixels[i + 3]]);
        }
    }
    let stride = (size as usize).div_ceil(32) * 4;
    for y in (0..size as usize).rev() {
        let mut row = vec![0u8; stride];
        for x in 0..size as usize {
            if pixels[(y * size as usize + x) * 4 + 3] == 0 {
                row[x / 8] |= 0x80 >> (x % 8);
            }
        }
        out.extend(row);
    }
    out
}

pub fn ico() -> Vec<u8> {
    let sizes = [16u32, 24, 32, 48, 64, 128, 256];
    let images: Vec<_> = sizes.iter().map(|&s| dib(s)).collect();
    let mut out = vec![0, 0, 1, 0];
    out.extend((sizes.len() as u16).to_le_bytes());
    let mut offset = 6 + 16 * sizes.len() as u32;
    for (&size, image) in sizes.iter().zip(&images) {
        let dim = if size == 256 { 0 } else { size as u8 };
        out.extend([dim, dim, 0, 0]);
        out.extend(1u16.to_le_bytes());
        out.extend(32u16.to_le_bytes());
        out.extend((image.len() as u32).to_le_bytes());
        out.extend(offset.to_le_bytes());
        offset += image.len() as u32;
    }
    for image in images {
        out.extend(image);
    }
    out
}

//! The man himself, in pixels: steel plate, a green tunic, a hood, the mask, and a cloak of
//! real simulated cloth.

use crate::creatures::mul;
use crate::figure::{bend, Brush, Joints, Rgb, GLOW, P2};
use crate::noise::value_noise;
use crate::world::World;

type V3 = [f32; 3];
const COLS: usize = 11;
const ROWS: usize = 14;
/// Length of one link down the back.
const LINK: f32 = 1.13;

/// The cloak: a sheet of cloth hung round his shoulders, simulated in three dimensions.
pub struct Cloak {
    p: [[V3; COLS]; ROWS],
    q: [[V3; COLS]; ROWS],
    /// Which way he's turned: 0 is right, pi is left.
    turn: f32,
    live: bool,
}

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn len(a: V3) -> f32 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// What the cloth needs to know about whoever wears it.
pub struct Wearer {
    /// The point between the shoulders, and the hips, in the world.
    pub neck: P2,
    pub hip: P2,
    pub feet: f32,
    pub face: f32,
    pub grounded: bool,
    pub sitting: bool,
}

impl Cloak {
    pub fn new() -> Self {
        Cloak { p: [[[0.0; 3]; COLS]; ROWS], q: [[[0.0; 3]; COLS]; ROWS], turn: 0.0, live: false }
    }

    pub fn reset(&mut self) {
        self.live = false;
    }

    /// Width of the cloth at a row: gathered at the shoulders, full at the hem.
    fn gap(r: usize) -> f32 {
        0.72 * (1.0 + 1.25 * r as f32 / ROWS as f32)
    }

    fn anchor(&self, w: &Wearer, c: usize) -> V3 {
        let u = (c as f32 / (COLS - 1) as f32 * 2.0 - 1.0) * 1.5;
        let (lx, lz) = (0.5 - 1.7 * u.cos(), -3.0 * u.sin());
        // He never stands quite side-on.
        let yaw = 0.62 + self.turn / std::f32::consts::PI * (std::f32::consts::PI - 1.24);
        let (s, k) = yaw.sin_cos();
        [w.neck.0 + lx * k - lz * s, w.neck.1 + 0.5 * u.abs() - 0.35, lx * s + lz * k]
    }

    pub fn step(&mut self, w: &Wearer, world: &World, wind: f32, time: f32, dt: f32) {
        let goal = if w.face < 0.0 { std::f32::consts::PI } else { 0.0 };
        self.turn += (goal - self.turn) * (1.0 - (-dt * 13.0).exp());
        let far = (self.p[0][COLS / 2][0] - w.neck.0).hypot(self.p[0][COLS / 2][1] - w.neck.1) > 45.0;
        if !self.live || far {
            self.live = true;
            self.turn = goal;
            for r in 0..ROWS {
                for c in 0..COLS {
                    let a = self.anchor(w, c);
                    let k = r as f32 / ROWS as f32;
                    self.p[r][c] = [a[0] + (a[0] - w.neck.0) * k * 0.7, a[1] + r as f32 * LINK, a[2] * (1.0 + k * 0.6)];
                }
            }
            self.q = self.p;
        }
        let dt = dt.min(0.034);
        if dt <= 0.0 {
            return;
        }
        let n = 4;
        let h = dt / n as f32;
        let from: [V3; COLS] = self.p[0];
        for sub_step in 1..=n {
            let k = sub_step as f32 / n as f32;
            for c in 0..COLS {
                let a = self.anchor(w, c);
                self.p[0][c] = [from[c][0] + (a[0] - from[c][0]) * k, from[c][1] + (a[1] - from[c][1]) * k, from[c][2] + (a[2] - from[c][2]) * k];
                self.q[0][c] = self.p[0][c];
            }
            for r in 1..ROWS {
                for c in 0..COLS {
                    let p = self.p[r][c];
                    let mut v = sub(p, self.q[r][c]);
                    for q in &mut v {
                        *q /= h;
                    }
                    // The air pushes on cloth that faces it, and tumbles as it does.
                    let rel = [wind - v[0], -v[1], -v[2]];
                    let sp = len(rel);
                    let (a, b) = (value_noise(p[0] * 0.13 - time * 5.0, p[1] * 0.17 + r as f32 * 0.1, 71) - 0.5, value_noise(p[1] * 0.2 + time * 6.0, c as f32 * 0.5, 72) - 0.5);
                    let gust = sp * 1.5 + 9.0;
                    let drag = 2.3;
                    let acc = [rel[0] * drag + b * gust * 0.7, 215.0 + rel[1] * drag * 0.8 + a * gust * 1.5, rel[2] * drag * 1.6 + b * gust * 2.2];
                    self.q[r][c] = p;
                    for x in 0..3 {
                        self.p[r][c][x] = p[x] + (v[x] + acc[x] * h).clamp(-620.0, 620.0) * h;
                    }
                }
            }
            for _ in 0..5 {
                for r in 0..ROWS {
                    for c in 0..COLS {
                        if r + 1 < ROWS {
                            self.tie((r, c), (r + 1, c), LINK, 1.0);
                        }
                        if c + 1 < COLS && r > 0 {
                            self.tie((r, c), (r, c + 1), Self::gap(r), 0.8);
                        }
                        // Thick wool doesn't fold back on itself.
                        if r + 2 < ROWS {
                            self.tie((r, c), (r + 2, c), LINK * 2.0, 0.12);
                        }
                        if r + 1 < ROWS && c + 1 < COLS {
                            self.tie((r, c), (r + 1, c + 1), LINK.hypot(Self::gap(r)), 0.25);
                        }
                    }
                }
                self.collide(w, world);
            }
            // Never longer than it is, however fast he's going.
            for r in 1..ROWS {
                for c in 0..COLS {
                    let (a, b) = (self.p[r - 1][c], self.p[r][c]);
                    let d = sub(b, a);
                    let l = len(d);
                    if l > LINK * 1.06 {
                        for x in 0..3 {
                            self.p[r][c][x] = a[x] + d[x] / l * LINK * 1.06;
                        }
                    }
                }
            }
        }
    }

    fn tie(&mut self, a: (usize, usize), b: (usize, usize), rest: f32, stiff: f32) {
        let d = sub(self.p[b.0][b.1], self.p[a.0][a.1]);
        let l = len(d).max(0.001);
        let k = (l - rest) / l * stiff;
        let (ka, kb) = if a.0 == 0 { (0.0, 1.0) } else { (0.5, 0.5) };
        for x in 0..3 {
            self.p[a.0][a.1][x] += d[x] * k * ka;
            if b.0 != 0 {
                self.p[b.0][b.1][x] -= d[x] * k * kb;
            }
        }
    }

    fn collide(&mut self, w: &Wearer, world: &World) {
        let floor = w.feet - 0.25;
        for r in 1..ROWS {
            for c in 0..COLS {
                let p = &mut self.p[r][c];
                // His body is a pillar between neck and feet.
                let t = ((p[1] - w.neck.1) / (w.hip.1 - w.neck.1).max(1.0)).clamp(0.0, 2.0);
                let cx = if t < 1.0 { w.neck.0 + (w.hip.0 - w.neck.0) * t } else { w.hip.0 };
                let (dx, dz) = (p[0] - cx, p[2]);
                let d = dx.hypot(dz);
                let rad = 2.3 - t * 0.2;
                if d < rad && p[1] < w.feet && !w.sitting {
                    let k = rad / d.max(0.05);
                    (p[0], p[2]) = (cx + dx * k, dz * k);
                }
                if w.grounded && p[1] > floor {
                    p[1] = floor;
                    let q = self.q[r][c];
                    p[0] = q[0] + (p[0] - q[0]) * 0.5;
                } else if world.mat(p[0].floor() as i32, p[1].floor() as i32).solid() {
                    let q = self.q[r][c];
                    if !world.mat(q[0].floor() as i32, q[1].floor() as i32).solid() {
                        *p = [q[0], q[1], p[2]];
                    }
                }
            }
        }
    }

    /// Paint the cloth that lies behind him, or in front.
    fn paint(&self, b: &mut Brush, at: P2, front: bool, green: Rgb, lining: Rgb, trim: Rgb) {
        let mut norm = [[[0.0f32; 3]; COLS]; ROWS];
        for r in 0..ROWS {
            for c in 0..COLS {
                let dn = sub(self.p[(r + 1).min(ROWS - 1)][c], self.p[r.saturating_sub(1)][c]);
                let ac = sub(self.p[r][(c + 1).min(COLS - 1)], self.p[r][c.saturating_sub(1)]);
                let n = cross(ac, dn);
                let l = len(n).max(0.001);
                norm[r][c] = [n[0] / l, n[1] / l, n[2] / l];
            }
        }
        let mut quads: Vec<(f32, usize, usize)> = Vec::with_capacity(ROWS * COLS);
        for r in 0..ROWS - 1 {
            for c in 0..COLS - 1 {
                let z = (self.p[r][c][2] + self.p[r + 1][c][2] + self.p[r][c + 1][2] + self.p[r + 1][c + 1][2]) * 0.25;
                if (z > 1.9) == front {
                    quads.push((z, r, c));
                }
            }
        }
        quads.sort_by(|a, b| a.0.total_cmp(&b.0));
        let px = |p: V3, b: &Brush| (b.o.0 + (p[0] - at.0) * b.s, b.o.1 + (p[1] - at.1) * b.s);
        for (_, r, c) in quads {
            let id = [(r, c), (r, c + 1), (r + 1, c + 1), (r + 1, c)];
            let v: Vec<P2> = id.iter().map(|q| px(self.p[q.0][q.1], b)).collect();
            for t in [[0usize, 1, 2], [0, 2, 3]] {
                let (p0, p1, p2) = (v[t[0]], v[t[1]], v[t[2]]);
                let area = (p1.0 - p0.0) * (p2.1 - p0.1) - (p2.0 - p0.0) * (p1.1 - p0.1);
                if area.abs() < 0.01 {
                    continue;
                }
                let (x0, x1) = (p0.0.min(p1.0).min(p2.0).floor() as i32, p0.0.max(p1.0).max(p2.0).ceil() as i32);
                let (y0, y1) = (p0.1.min(p1.1).min(p2.1).floor() as i32, p0.1.max(p1.1).max(p2.1).ceil() as i32);
                for y in y0.max(0)..=y1.min(b.h - 1) {
                    for x in x0.max(0)..=x1.min(b.w - 1) {
                        let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
                        let w1 = ((fx - p0.0) * (p2.1 - p0.1) - (p2.0 - p0.0) * (fy - p0.1)) / area;
                        let w2 = ((p1.0 - p0.0) * (fy - p0.1) - (fx - p0.0) * (p1.1 - p0.1)) / area;
                        let w0 = 1.0 - w1 - w2;
                        if w0 < -0.04 || w1 < -0.04 || w2 < -0.04 {
                            continue;
                        }
                        let ws = [w0, w1, w2];
                        let mut n = [0.0f32; 3];
                        let (mut u, mut d) = (0.0, 0.0);
                        for k in 0..3 {
                            let (rr, cc) = id[t[k]];
                            for q in 0..3 {
                                n[q] += norm[rr][cc][q] * ws[k];
                            }
                            u += cc as f32 * ws[k];
                            d += rr as f32 * ws[k];
                        }
                        // Outside of the cloak, or its lining?
                        let outer = n[2] < 0.0;
                        let s = if n[2] < 0.0 { -1.0 } else { 1.0 };
                        let l = (n[0] * s * -0.42 + n[1] * s * -0.5 + n[2].abs() * 0.72).max(0.0);
                        let mut k = 0.34 + 0.86 * l * l;
                        let hem = d > ROWS as f32 - 1.9;
                        let c = if hem { trim } else if outer { green } else { lining };
                        // Heavy folds in three flat tones.
                        let fold = ((u * 0.62 + d * 0.05).fract() - 0.5).abs();
                        k = if k > 0.86 && fold > 0.16 { 1.22 } else if k > 0.52 && fold > 0.1 { 0.95 } else { 0.62 };
                        b.set(x, y, mul(c, k), 255);
                    }
                }
            }
        }
    }
}

pub struct Style {
    /// White and gold instead of green and steel.
    pub holy: bool,
    /// How brightly the runes on his armour burn.
    pub rune: f32,
    pub time: f32,
}

/// Paint Doom around (0, 0) at his feet; `at` is where that is in the world.
pub fn doom(b: &mut Brush, j: &Joints, cloak: Option<(&Cloak, P2)>, st: &Style) {
    let (green, lining, trim, steel, dark, gold, glow): (Rgb, Rgb, Rgb, Rgb, Rgb, Rgb, Rgb) = if st.holy {
        ([236, 230, 212], [158, 146, 122], [240, 196, 96], [228, 188, 98], [128, 96, 48], [255, 226, 140], [255, 244, 190])
    } else {
        ([34, 112, 58], [14, 50, 30], [24, 82, 44], [112, 124, 142], [54, 62, 78], [226, 174, 70], [120, 255, 165])
    };
    const LEATHER: Rgb = [84, 54, 36];
    let lit = st.rune > 0.3;
    if let Some((c, at)) = cloak {
        c.paint(b, at, false, green, lining, trim);
    }
    b.turn(j.rot, j.hip);
    let arm = |b: &mut Brush, i: usize| {
        let (s, k) = (j.shoulder(i), if i == 0 { 0.66 } else { 1.0 });
        let h = j.hand[i];
        let e = bend(s, h, 3.3, 3.2, if h.1 < s.1 - 1.5 { -1.0 } else { 1.0 });
        b.seg(s, e, 2, mul(dark, k * 1.1));
        b.seg(e, h, 2, mul(steel, k));
        // Fist, with a rune that wakes when he works.
        b.art(h, 1, 1, &["LL.", "SSL", "DSS"], |c| {
            Some(match c {
                b'L' => (mul(steel, k * 1.32), 255),
                b'S' => (mul(steel, k), 255),
                b'D' => (mul(dark, k), 255),
                _ => return None,
            })
        });
        if lit {
            b.px(((e.0 + h.0) * 0.5, (e.1 + h.1) * 0.5), 0, 0, glow, GLOW);
        }
        // Pauldron.
        b.art(s, 2, 2, &[".LL.", "SSSL", "SSSS", "DDDD"], |c| {
            Some(match c {
                b'L' => (mul(steel, k * 1.32), 255),
                b'S' => (mul(steel, k), 255),
                b'D' => (mul(dark, k), 255),
                _ => return None,
            })
        });
    };
    arm(b, 0);
    for (i, x) in [(0, 1.1), (1, -1.1)] {
        let k = if i == 0 { 0.64 } else { 1.0 };
        let h = (j.hip.0 + x, j.hip.1);
        let f = j.foot[i];
        let a = (f.0, f.1 - 0.9);
        let knee = bend(h, (a.0, a.1 - 0.3), 4.6, 4.5, 1.0);
        b.seg(h, knee, 2, mul(dark, k * 1.1));
        b.seg(knee, a, 2, mul(steel, k));
        b.px(knee, 0, 0, mul(steel, k * 1.32), 255);
        b.px(knee, 1, 0, mul(steel, k * 1.2), 255);
        for (n, t) in [(-1, 0.7), (0, 1.0), (1, 1.0), (2, 1.3)] {
            b.px(a, n, 0, mul(steel, k * t * 0.85), 255);
        }
    }
    // The skirt of his tunic, swinging with his stride.
    if !(j.foot[1].0 > 3.0 && j.hip.1 > -6.0) {
        let (a, z) = ((j.foot[0].0.min(j.foot[1].0) * 0.55).max(-3.0), (j.foot[0].0.max(j.foot[1].0) * 0.55).min(3.0));
        let y = (j.hip.1 + 4.6).min(-0.8);
        b.poly(&[(j.hip.0 - 2.4, j.hip.1 - 1.0), (j.hip.0 + 2.4, j.hip.1 - 1.0), (j.hip.0 + z + 1.8, y), (j.hip.0 + 0.4, y - 1.6), (j.hip.0 + a - 1.8, y)], green, |u, _| if u < 0.3 { 0.62 } else if u > 0.72 { 1.16 } else { 0.9 });
    }
    // Chest and belt.
    let (c, h) = (j.chest, j.hip);
    b.seg((c.0 + 0.2, c.1 - 1.4), (c.0 + 0.2, c.1 + 1.8), 6, green);
    b.seg((c.0 + 0.2, c.1 + 1.8), (h.0 + 0.2, h.1 - 0.6), 5, green);
    let w = (h.0 + 0.2, h.1 - 1.4);
    for x in -2..=2 {
        b.px(w, x, 0, if x == 1 { gold } else { LEATHER }, 255);
        b.px(w, x, 1, if x == 1 { mul(gold, 0.7) } else { mul(LEATHER, 0.7) }, 255);
    }
    // Steel at the collarbone.
    b.px(c, 1, 0, steel, 255);
    b.px(c, 1, 1, mul(steel, 0.8), 255);
    b.px(c, 0, 1, mul(green, 0.6), 255);
    if lit {
        b.px(c, 1, 1, glow, GLOW);
    }
    if let Some((c, at)) = cloak {
        c.paint(b, at, true, green, lining, trim);
        b.turn(j.rot, j.hip);
    }
    arm(b, 1);
    // Mantle, and the two gold clasps that hold it.
    b.art(c, 3, 3, &[".gggggg.", "ggGGGGgg", "gGG..GGg"], |q| match q {
        b'g' => Some((mul(green, 0.78), 255)),
        b'G' => Some((mul(green, 1.12), 255)),
        _ => None,
    });
    for x in [-1, 3] {
        b.px(c, x, -1, mul(gold, 1.15), 255);
        b.px(c, x, 0, mul(gold, 0.7), 255);
    }
    // Hood and mask, every pixel by hand: hard brow, sunken eyes, grille for a mouth.
    let blink = (st.time * 0.31).fract() < 0.018;
    let eye = if blink { (mul(dark, 0.4), 255) } else if st.rune > 0.2 || st.holy { (glow, GLOW) } else { ([232, 240, 222], 255) };
    const HEAD: [&str; 10] = [
        "...HHH...", //
        ".gHHGGG..",
        ".gGGGGGG.",
        "gGGkkkkGG",
        "gGkLLLLLG",
        "gGkDDSDDG",
        "gGkDeSDeG",
        "gGkSSLSSG",
        "ggGSdddSg",
        ".ggGSSSg.",
    ];
    b.art(j.head, 4, 6, &HEAD, |q| {
        Some(match q {
            b'H' => (mul(green, 1.3), 255),
            b'G' => (green, 255),
            b'g' => (mul(green, 0.62), 255),
            b'k' => (mul(lining, 0.45), 255),
            b'L' => (mul(steel, 1.3), 255),
            b'S' => (steel, 255),
            b'D' => (mul(dark, 0.6), 255),
            b'd' => (mul(dark, 0.42), 255),
            b'e' => eye,
            _ => return None,
        })
    });
}

/// His face, large, for the menus: the same pixels, only bigger.
pub fn bust(px: f32, time: f32) -> Brush {
    let mut b = Brush::new(7.0, 25.0, -9.0, 1.0, 1.0);
    doom(&mut b, &Joints::default(), None, &Style { holy: false, rune: 0.25, time });
    b.enlarge(px.round().max(1.0) as i32)
}

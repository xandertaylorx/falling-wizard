//! Characters as pixel art: jointed bodies posed by numbers, then painted one pixel per
//! world cell in a few flat tones, with heads placed pixel by pixel.

use crate::creatures::mul;
use crate::noise::hash3;
use crate::render::lerp3;

pub type P2 = (f32, f32);
pub type Rgb = [u8; 3];

/// Character pixels per world cell: one, so everyone is made of the same squares as the world.
pub const FINE: i32 = 1;

/// The layer itself, covering just what's on screen. Alpha 255 is lit by the world,
/// alpha 150 glows by itself.
#[derive(Default)]
pub struct Fine {
    pub px: Vec<u8>,
    pub w: i32,
    pub h: i32,
    pub x0: i32,
    pub y0: i32,
}

pub const GLOW: u8 = 150;

impl Fine {
    pub fn begin(&mut self, x0: i32, y0: i32, cw: usize, ch: usize) {
        (self.x0, self.y0) = (x0, y0);
        let (w, h) = (cw as i32 * FINE, ch as i32 * FINE);
        if (w, h) != (self.w, self.h) {
            (self.w, self.h) = (w, h);
            self.px = vec![0; (w * h * 4) as usize];
        } else {
            self.px.fill(0);
        }
    }

    /// A fine pixel, counted from the world's origin.
    #[inline]
    pub fn put(&mut self, x: i32, y: i32, c: Rgb, a: u8) {
        let (x, y) = (x - self.x0 * FINE, y - self.y0 * FINE);
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            let o = ((y * self.w + x) * 4) as usize;
            self.px[o..o + 4].copy_from_slice(&[c[0], c[1], c[2], a]);
        }
    }
}

/// Where every joint is, in a body twenty units tall: x forwards, y down, feet at the origin.
#[derive(Clone, Copy)]
pub struct Joints {
    pub hip: P2,
    pub chest: P2,
    pub head: P2,
    /// Far, then near.
    pub hand: [P2; 2],
    pub foot: [P2; 2],
    /// Turn of the whole body around the hips.
    pub rot: f32,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Act {
    Stand,
    Walk(f32),
    Run(f32),
    Kneel,
    Salute,
    Cheer(f32),
    Panic(f32),
    Bound,
    Aim(P2),
    Both(P2),
    Sky,
    Raise(f32),
    Catch,
    Tear(f32),
    Fold,
    Sit,
    /// Speed forwards and downwards, -1 to 1.
    Fly(f32, f32),
    /// Which blow of the chain, and how far through it.
    Punch(u8, f32),
    Grab(f32),
    Tumble(f32),
    Dangle(f32),
    Crouch(P2),
    Talk(f32),
    /// Beaten, on both knees.
    Broken,
    Landed,
    Fall,
    Work(f32),
}

fn lerp(a: P2, b: P2, k: f32) -> P2 {
    (a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k)
}

impl Default for Joints {
    fn default() -> Self {
        Joints { hip: (0.0, -9.6), chest: (0.1, -14.8), head: (0.5, -17.9), hand: [(2.4, -8.9), (-2.4, -8.7)], foot: [(1.1, 0.0), (-1.1, 0.0)], rot: 0.0 }
    }
}

impl Joints {
    pub fn toward(&mut self, t: &Joints, k: f32) {
        self.hip = lerp(self.hip, t.hip, k);
        self.chest = lerp(self.chest, t.chest, k);
        self.head = lerp(self.head, t.head, k);
        for i in 0..2 {
            self.hand[i] = lerp(self.hand[i], t.hand[i], k);
            self.foot[i] = lerp(self.foot[i], t.foot[i], k);
        }
        self.rot += (t.rot - self.rot) * k;
    }

    fn sink(mut self, by: f32) -> Self {
        let [a, b] = &mut self.hand;
        for p in [&mut self.hip, &mut self.chest, &mut self.head, a, b] {
            p.1 += by;
        }
        self
    }

    fn lean(mut self, by: f32) -> Self {
        self.chest.0 += by;
        self.head.0 += by * 1.6;
        self.head.1 += by.abs() * 0.12;
        self.hand[0].0 += by;
        self.hand[1].0 += by;
        self
    }

    /// Reach from a shoulder along a direction.
    fn reach(&self, i: usize, u: P2, d: f32) -> P2 {
        let s = self.shoulder(i);
        let l = u.0.hypot(u.1).max(0.01);
        (s.0 + u.0 / l * d, s.1 + u.1 / l * d)
    }

    pub fn shoulder(&self, i: usize) -> P2 {
        (self.chest.0 + if i == 0 { 1.7 } else { -1.7 }, self.chest.1 + 0.3)
    }

    pub fn of(act: Act, t: f32) -> Joints {
        let mut j = Joints::default();
        let breath = (t * 1.7).sin() * 0.14;
        match act {
            Act::Stand => {
                j.chest.1 += breath;
                j.head.1 += breath * 1.3;
                j.hand[0].1 += breath;
                j.hand[1].1 += breath;
            }
            Act::Walk(p) | Act::Run(p) => {
                let run = matches!(act, Act::Run(_));
                let (s, c) = p.sin_cos();
                let (len, lift) = if run { (4.2, 3.2) } else { (2.7, 1.3) };
                for (i, k) in [(0, 1.0), (1, -1.0f32)] {
                    j.foot[i] = (s * k * len + if run { -0.6 } else { 0.0 }, -(c * k).max(0.0) * lift);
                    let b = Joints::default().hand[i];
                    j.hand[i] = if run { (b.0 * 0.5 - s * k * 3.2 + 1.0, -11.4 - s * k * 1.2) } else { (b.0 - s * k * 2.1, b.1 - (s * k).abs() * 0.4) };
                }
                j = j.sink((c.abs() - 0.6) * -0.5 + 0.1).lean(if run { 1.4 } else { 0.35 });
            }
            Act::Kneel => {
                j = j.sink(4.6).lean(1.3);
                j.head = (j.head.0 + 0.9, j.head.1 + 1.0);
                j.foot = [(2.4, 0.0), (-3.4, -0.4)];
                j.hand = [(3.0, -5.4), (-0.4, -3.6)];
            }
            Act::Salute => j.hand[0] = (2.0, -18.2),
            Act::Cheer(p) => {
                j.hand = [(3.0, -20.6 + (p * 9.0).sin() * 1.3), (-2.8, -20.6 - (p * 9.0).sin() * 1.3)];
                j = j.sink(-(p * 9.0).sin().abs() * 0.4);
            }
            Act::Panic(p) => {
                j = Joints::of(Act::Run(p), t);
                j.hand = [(2.6, -19.0 + p.sin()), (-1.6, -19.2 - p.sin())];
            }
            Act::Bound => {
                j = j.lean(0.8);
                j.head.1 += 0.7;
                j.hand = [(1.8, -9.4), (1.0, -9.2)];
            }
            Act::Aim(u) => {
                j = j.lean(0.4);
                j.hand[0] = j.reach(0, u, 6.0);
                j.foot = [(2.0, 0.0), (-2.2, 0.0)];
            }
            Act::Both(u) => {
                j = j.lean(0.9).sink(0.5);
                j.hand[0] = j.reach(0, u, 6.0);
                j.hand[1] = j.reach(1, u, 6.0);
                j.foot = [(2.7, 0.0), (-3.0, 0.0)];
            }
            Act::Sky => {
                j = j.lean(-0.5);
                j.head.1 -= 0.2;
                j.hand[0] = (2.6, -21.0);
                j.hand[1] = (-3.8, -10.2);
                j.foot = [(1.8, 0.0), (-2.0, 0.0)];
            }
            Act::Raise(k) => {
                let y = -9.0 - (k * 2.0).min(1.0) * 6.5;
                j.hand = [(6.6, y), (-6.4, y)];
                j = j.lean(-0.4);
                j.foot = [(1.9, 0.0), (-1.9, 0.0)];
            }
            Act::Catch => {
                j = j.lean(-0.3);
                j.hand[0] = (7.4, -15.8);
                j.hand[1] = (-2.6, -8.8);
            }
            Act::Tear(k) => {
                let o = ((k - 0.4) / 0.35).clamp(0.0, 1.0);
                let shake = if k < 0.42 { (t * 55.0).sin() * 0.3 } else { 0.0 };
                j.hand = [(6.2 - o * 0.6, -14.6 - o * 5.0 + shake), (5.8 - o * 11.0, -14.0 + o * 2.0 - shake)];
                j = j.lean(1.0 - o * 1.8);
                j.foot = [(2.8, 0.0), (-2.9, 0.0)];
            }
            Act::Fold => {
                j.hand = [(0.2, -12.6), (1.9, -12.2)];
                j.chest.1 += breath;
                j.head.1 += breath - 0.15;
            }
            Act::Sit => {
                j.foot = [(4.4, 0.0), (3.6, 0.0)];
                j = j.sink(4.4).lean(-0.6);
                j.hand = [(4.2, -7.6), (2.6, -7.4)];
            }
            Act::Fly(vx, vy) => {
                j.rot = (vx * 1.12).clamp(-0.5, 1.2) + if vx > 0.2 { vy * 0.6 } else { 0.0 };
                let bob = (t * 2.6).sin() * 0.25;
                j.foot = [(0.5, -0.5 + bob), (-1.5, -1.7 - bob)];
                j.hand = if vx > 0.75 { [(1.8, -21.0), (-2.5, -9.0)] } else { [(3.3, -8.9 + bob), (-3.4, -8.9 - bob)] };
                j.head.0 += vx * 0.3;
            }
            Act::Punch(n, k) => {
                // Wind up, snap out, recover.
                let snap = if k < 0.22 { -(k / 0.22) * 0.5 } else { (1.0 - ((k - 0.42).abs() / 0.58)).clamp(0.0, 1.0) };
                j.foot = [(3.2, 0.0), (-3.4, 0.0)];
                j = j.sink(0.8).lean(0.6 + snap * 2.2);
                let guard = |j: &Joints| (j.chest.0 + 1.8, j.chest.1 + 0.6);
                match n {
                    0 => {
                        j.hand[1] = guard(&j);
                        j.hand[0] = j.reach(0, (1.0, -0.05), 2.0 + snap.max(0.0) * 4.2);
                    }
                    1 => {
                        j.hand[0] = guard(&j);
                        j.hand[1] = j.reach(1, (1.0, -0.02), 2.0 + snap.max(0.0) * 4.2);
                        j.chest.0 += snap;
                    }
                    2 => {
                        // The uppercut.
                        let a = 1.3 - snap * 2.7;
                        j.hand[1] = guard(&j);
                        j.hand[0] = j.reach(0, (a.cos(), a.sin()), 5.6);
                        j = j.sink(0.8 - snap * 1.8);
                    }
                    3 => {
                        // Both fists, straight down.
                        let y = -20.5 + (snap.max(0.0)) * 13.0;
                        j.hand = [(3.0 + snap * 3.0, y), (1.6 + snap * 3.4, y + 0.4)];
                        j = j.sink(snap.max(0.0) * 1.8);
                    }
                    _ => {
                        // A kick that ends arguments.
                        j.foot = [(2.4 + snap.max(0.0) * 6.0, -4.0 - snap.max(0.0) * 6.0), (-1.4, 0.0)];
                        j = j.lean(-1.6 - snap);
                        j.hand = [(1.0, -13.0), (-4.0, -12.0)];
                    }
                }
            }
            Act::Grab(k) => {
                j.hand[0] = (6.4, -15.6 - k * 1.2);
                j.hand[1] = (-2.8, -8.6);
                j.foot = [(1.9, 0.0), (-2.1, 0.0)];
                j = j.lean(0.2);
            }
            Act::Tumble(p) => {
                j.rot = p;
                let q = (p * 1.7).sin();
                j.hand = [(4.4, -17.0 + q), (-4.4, -14.0 - q)];
                j.foot = [(2.8 + q, -1.6), (-2.6 - q, -0.9)];
            }
            Act::Dangle(p) => {
                let q = (p * 13.0).sin();
                j.hand = [(1.8, -16.2), (0.4, -16.0)];
                j.foot = [(1.0 + q * 1.7, -0.4), (-0.8 - q * 1.7, -0.6)];
                j.head.1 -= 0.4;
                j.head.0 -= 0.5;
            }
            Act::Crouch(u) => {
                j = j.sink(4.0).lean(0.9);
                j.foot = [(2.6, 0.0), (-3.2, -0.2)];
                j.hand[0] = j.reach(0, u, 5.4);
                j.hand[1] = j.reach(1, u, 4.6);
            }
            Act::Talk(p) => {
                j.hand[0] = (3.6 + (p * 3.1).sin(), -12.4 + (p * 4.3).sin() * 1.4);
                j.head.1 += (p * 5.0).sin() * 0.12;
            }
            Act::Broken => {
                j = j.sink(4.9).lean(1.5);
                j.head = (j.head.0 + 1.0, j.head.1 + 1.6 + breath);
                j.foot = [(-2.4, -0.2), (-3.4, -0.2)];
                j.hand = [(3.6, -1.6), (1.4, -2.2)];
            }
            Act::Landed => {
                j = j.sink(4.4).lean(2.2);
                j.foot = [(3.4, 0.0), (-3.6, -0.3)];
                j.hand = [(3.4, -0.6), (-5.8, -12.4)];
            }
            Act::Fall => {
                j.hand = [(4.4, -16.0), (-4.6, -15.2)];
                j.foot = [(1.4, -0.9), (-1.9, -0.2)];
            }
            Act::Work(p) => {
                let a = (p * 5.0).sin();
                j = j.lean(1.1 + a * 0.4).sink(0.5);
                j.hand = [(4.6, -11.0 - a * 3.6), (3.6, -10.4 - a * 3.0)];
                j.foot = [(2.0, 0.0), (-2.0, 0.0)];
            }
        }
        j
    }
}

/// The joint between `a` and `b`, bent towards `side` (1 is forwards).
pub fn bend(a: P2, b: P2, l1: f32, l2: f32, side: f32) -> P2 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let d = dx.hypot(dy).clamp(0.01, l1 + l2 - 0.01);
    let x = (d * d + l1 * l1 - l2 * l2) / (2.0 * d);
    let h = (l1 * l1 - x * x).max(0.0).sqrt();
    let r = dx.hypot(dy).max(0.01);
    let (ux, uy) = (dx / r, dy / r);
    (a.0 + ux * x + uy * h * side, a.1 + uy * x - ux * h * side)
}

pub struct Brush {
    pub w: i32,
    pub h: i32,
    /// Pixels per unit.
    pub s: f32,
    pub o: P2,
    f: f32,
    rot: (f32, f32),
    piv: P2,
    pub px: Vec<[u8; 4]>,
}

impl Brush {
    /// Room for `half` units to either side, `up` above the feet and `down` below.
    pub fn new(half: f32, up: f32, down: f32, s: f32, face: f32) -> Brush {
        let (w, h) = ((half * 2.0 * s) as i32, ((up + down) * s) as i32);
        Brush { w, h, s, o: (half * s, up * s), f: if face < 0.0 { -1.0 } else { 1.0 }, rot: (0.0, 1.0), piv: (0.0, 0.0), px: vec![[0; 4]; (w * h) as usize] }
    }

    pub fn turn(&mut self, a: f32, piv: P2) {
        self.rot = a.sin_cos();
        self.piv = piv;
    }

    /// Body space to brush pixels.
    pub fn to(&self, p: P2) -> P2 {
        let (dx, dy) = (p.0 - self.piv.0, p.1 - self.piv.1);
        let (x, y) = (dx * self.rot.1 - dy * self.rot.0 + self.piv.0, dx * self.rot.0 + dy * self.rot.1 + self.piv.1);
        (self.o.0 + x * self.f * self.s, self.o.1 + y * self.s)
    }

    #[inline]
    pub fn set(&mut self, x: i32, y: i32, c: Rgb, a: u8) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            self.px[(y * self.w + x) as usize] = [c[0], c[1], c[2], a];
        }
    }

    /// Colour for a surface facing (nx, ny) on screen.
    fn lit(&self, c: Rgb, nx: f32, ny: f32, metal: f32) -> Rgb {
        let nz = (1.0 - nx * nx - ny * ny).max(0.0).sqrt();
        let d = (nx * 0.34 * self.f - ny * 0.74 + nz * 0.58).max(0.0);
        // Three tones and no more; polished steel gets a fourth.
        mul(c, if d > 0.93 && metal > 0.6 { 1.45 } else if d > 0.74 { 1.16 } else if d > 0.36 { 0.92 } else { 0.62 })
    }

    /// One pixel, `dx` forwards and `dy` down from a point on the body.
    pub fn px(&mut self, p: P2, dx: i32, dy: i32, c: Rgb, a: u8) {
        let q = self.to(p);
        self.set(q.0.floor() as i32 + dx * self.f as i32, q.1.floor() as i32 + dy, c, a);
    }

    /// A limb of exact width: dark at the back, light at the front.
    pub fn seg(&mut self, a: P2, b: P2, w: i32, c: Rgb) {
        let (a, b) = (self.to(a), self.to(b));
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let n = dx.abs().max(dy.abs()).round().max(1.0) as i32;
        let flat = dx.abs() > dy.abs();
        for k in 0..=n {
            let t = k as f32 / n as f32;
            let (x, y) = ((a.0 + dx * t).floor() as i32, (a.1 + dy * t).floor() as i32);
            for q in 0..w {
                let tone = if w == 1 { 1.0 } else if q == 0 { 0.7 } else if q == w - 1 { 1.18 } else { 0.96 };
                if flat {
                    self.set(x, y + w / 2 - q, mul(c, tone), 255);
                } else {
                    self.set(x + (q - w / 2) * self.f as i32, y, mul(c, tone), 255);
                }
            }
        }
    }

    /// Pixels placed by hand, facing right, with column `ax` and row `ay` landing on `p`.
    pub fn art(&mut self, p: P2, ax: i32, ay: i32, rows: &[&str], ink: impl Fn(u8) -> Option<(Rgb, u8)>) {
        for (y, r) in rows.iter().enumerate() {
            for (x, ch) in r.bytes().enumerate() {
                if let Some((c, a)) = ink(ch) {
                    self.px(p, x as i32 - ax, y as i32 - ay, c, a);
                }
            }
        }
    }

    /// The same picture with every pixel `k` times the size.
    pub fn enlarge(&self, k: i32) -> Brush {
        let (w, h) = (self.w * k, self.h * k);
        let px = (0..w * h).map(|i| self.px[((i / w / k) * self.w + i % w / k) as usize]).collect();
        Brush { w, h, s: self.s * k as f32, o: (self.o.0 * k as f32, self.o.1 * k as f32), f: self.f, rot: self.rot, piv: self.piv, px }
    }

    /// A tapered, rounded limb.
    pub fn limb(&mut self, a: P2, b: P2, r0: f32, r1: f32, c: Rgb, metal: f32) {
        let (a, b) = (self.to(a), self.to(b));
        let (r0, r1) = (r0 * self.s, r1 * self.s);
        let m = r0.max(r1) + 1.0;
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let l2 = (dx * dx + dy * dy).max(0.0001);
        for y in (a.1.min(b.1) - m).floor() as i32..=(a.1.max(b.1) + m) as i32 {
            for x in (a.0.min(b.0) - m).floor() as i32..=(a.0.max(b.0) + m) as i32 {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                let t = (((px - a.0) * dx + (py - a.1) * dy) / l2).clamp(0.0, 1.0);
                let r = r0 + (r1 - r0) * t;
                let (nx, ny) = ((px - a.0 - dx * t) / r, (py - a.1 - dy * t) / r);
                if nx * nx + ny * ny <= 1.0 {
                    let q = self.lit(c, nx, ny, metal);
                    self.set(x, y, q, 255);
                }
            }
        }
    }

    pub fn ball(&mut self, c: P2, rx: f32, ry: f32, col: Rgb, metal: f32) {
        let p = self.to(c);
        let (rx, ry) = (rx * self.s, ry * self.s);
        let (sn, cs) = (self.rot.0 * self.f, self.rot.1);
        let m = rx.max(ry) + 1.0;
        for y in (p.1 - m).floor() as i32..=(p.1 + m) as i32 {
            for x in (p.0 - m).floor() as i32..=(p.0 + m) as i32 {
                let (dx, dy) = (x as f32 + 0.5 - p.0, y as f32 + 0.5 - p.1);
                let (ux, uy) = ((dx * cs + dy * sn) / rx, (dy * cs - dx * sn) / ry);
                if ux * ux + uy * uy <= 1.0 {
                    let q = self.lit(col, dx / m, dy / m, metal);
                    self.set(x, y, q, 255);
                }
            }
        }
    }

    /// A flat shape; `shade` gets how far across (0 back, 1 front) and down (0 top, 1 bottom).
    pub fn poly(&mut self, pts: &[P2], c: Rgb, shade: impl Fn(f32, f32) -> f32) {
        let q: Vec<P2> = pts.iter().map(|p| self.to(*p)).collect();
        let (x0, x1) = q.iter().fold((f32::MAX, f32::MIN), |a, p| (a.0.min(p.0), a.1.max(p.0)));
        let (y0, y1) = q.iter().fold((f32::MAX, f32::MIN), |a, p| (a.0.min(p.1), a.1.max(p.1)));
        for y in y0.floor() as i32..=y1 as i32 {
            for x in x0.floor() as i32..=x1 as i32 {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                let mut inside = false;
                let mut k = q.len() - 1;
                for i in 0..q.len() {
                    if (q[i].1 > py) != (q[k].1 > py) && px < (q[k].0 - q[i].0) * (py - q[i].1) / (q[k].1 - q[i].1) + q[i].0 {
                        inside = !inside;
                    }
                    k = i;
                }
                if inside {
                    let u = (px - x0) / (x1 - x0).max(1.0);
                    let u = if self.f > 0.0 { u } else { 1.0 - u };
                    let c = mul(c, shade(u, (py - y0) / (y1 - y0).max(1.0)));
                    self.set(x, y, c, 255);
                }
            }
        }
    }

    /// A thin line, `w` units wide.
    pub fn line(&mut self, a: P2, b: P2, w: f32, c: Rgb, alpha: u8) {
        // Anything much thinner than a pixel is noise.
        if w * self.s < 0.38 {
            return;
        }
        let (a, b) = (self.to(a), self.to(b));
        let n = ((b.0 - a.0).abs().max((b.1 - a.1).abs()) * 1.5).ceil().max(1.0) as i32;
        let r = (w * self.s * 0.5).max(0.5);
        for k in 0..=n {
            let t = k as f32 / n as f32;
            let (x, y) = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
            for yy in (y - r + 0.5).floor() as i32..(y + r + 0.5).floor() as i32 {
                for xx in (x - r + 0.5).floor() as i32..(x + r + 0.5).floor() as i32 {
                    self.set(xx, yy, c, alpha);
                }
            }
        }
    }

    pub fn dot(&mut self, p: P2, r: f32, c: Rgb, alpha: u8) {
        self.line(p, p, r, c, alpha);
    }

    /// Put it in the world, feet at (x, y), with a dark outline. `floor` hides whatever's
    /// below that line; `wash` tints it.
    pub fn stamp(&self, to: &mut Fine, x: f32, y: f32, floor: f32, wash: Option<(Rgb, f32)>) {
        let k = FINE as f32;
        let (ox, oy) = ((x * k - self.o.0).round() as i32, (y * k - self.o.1).round() as i32);
        let clip = (floor * k) as i32;
        if ox + self.w < to.x0 * FINE || ox > to.x0 * FINE + to.w || oy + self.h < to.y0 * FINE || oy > to.y0 * FINE + to.h {
            return;
        }
        for py in 0..self.h {
            if oy + py >= clip {
                break;
            }
            // They stand on the ground, not in it.
            if py >= self.o.1 as i32 && self.rot.0 == 0.0 {
                break;
            }
            for px in 0..self.w {
                let c = self.px[(py * self.w + px) as usize];
                if c[3] > 0 {
                    let mut q = [c[0], c[1], c[2]];
                    if let Some((w, a)) = wash {
                        q = lerp3(q, w, a);
                    }
                    to.put(ox + px, oy + py, q, c[3]);
                } else {
                    // The outline is a dark shade of whatever it borders.
                    let near = |dx: i32, dy: i32| {
                        let (a, b) = (px + dx, py + dy);
                        let q = if a >= 0 && b >= 0 && a < self.w && b < self.h { self.px[(b * self.w + a) as usize] } else { [0; 4] };
                        (q[3] == 255).then_some([q[0], q[1], q[2]])
                    };
                    if let Some(q) = near(1, 0).or(near(-1, 0)).or(near(0, 1)).or(near(0, -1)) {
                        to.put(ox + px, oy + py, lerp3(mul(q, 0.24), [10, 12, 20], 0.4), 255);
                    }
                }
            }
        }
    }
}

// ---------- ordinary people ----------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Job {
    Farmer,
    Baker,
    Smith,
    Merchant,
    Noble,
    Priest,
    Elder,
    Child,
    Worker,
    Student,
    Scientist,
    Soldier,
    Rebel,
    Invader,
    /// Lives in another realm.
    Native(u8),
}

impl Job {
    pub fn pick(seed: u32) -> Job {
        use Job::*;
        [Farmer, Worker, Merchant, Baker, Child, Noble, Smith, Student, Worker, Elder, Priest, Merchant, Child, Farmer, Student, Noble][(hash3(seed as i32, 9, 77) % 16) as usize]
    }
    pub fn height(self) -> f32 {
        match self {
            Job::Child => 10.0,
            Job::Elder => 13.6,
            Job::Smith | Job::Soldier | Job::Invader => 15.4,
            _ => 14.8,
        }
    }
}

struct Look {
    skin: Rgb,
    hair: Rgb,
    top: Rgb,
    legs: Rgb,
    trim: Rgb,
    dress: bool,
}

const SKIN: [Rgb; 6] = [[240, 200, 168], [226, 180, 142], [198, 148, 108], [156, 108, 76], [114, 78, 56], [84, 58, 44]];
const HAIR: [Rgb; 7] = [[62, 42, 30], [30, 26, 28], [150, 96, 46], [204, 168, 96], [122, 48, 30], [92, 62, 40], [150, 146, 142]];
const CLOTH: [Rgb; 10] = [[142, 62, 54], [62, 88, 132], [122, 100, 60], [98, 70, 116], [62, 108, 86], [164, 126, 70], [84, 84, 98], [150, 142, 124], [108, 52, 72], [58, 98, 116]];

/// Draw a person `h` cells tall. `shine` is the colour of what they're holding, if it glows.
pub fn person(b: &mut Brush, j: &Joints, job: Job, seed: u32, armed: bool, t: f32) {
    let q = |k: u32| hash3(seed as i32, k as i32, 77) as usize;
    let mut l = Look { skin: SKIN[q(1) % 6], hair: HAIR[q(2) % 7], top: CLOTH[q(3) % 10], legs: [[58, 50, 54], [76, 58, 44], [46, 54, 70], [66, 64, 62]][q(4) % 4], trim: CLOTH[(q(3) + 4) % 10], dress: q(5) % 2 == 0 };
    let fem = l.dress;
    match job {
        Job::Scientist => (l.top, l.dress) = ([226, 232, 236], false),
        Job::Soldier => (l.top, l.legs, l.trim, l.dress) = ([58, 82, 68], [40, 48, 50], [196, 152, 66], false),
        Job::Rebel => (l.top, l.legs, l.trim, l.dress) = ([92, 68, 52], [58, 50, 48], [206, 52, 44], false),
        Job::Invader => (l.top, l.legs, l.trim, l.dress) = ([64, 84, 150], [46, 54, 92], [214, 220, 232], false),
        Job::Smith | Job::Worker => l.dress = false,
        Job::Priest => (l.top, l.trim, l.dress) = ([48, 42, 52], [214, 184, 110], true),
        Job::Noble => l.trim = [220, 182, 92],
        Job::Elder => l.hair = [206, 204, 200],
        Job::Native(r) => {
            let i = (r as usize).min(5);
            l.skin = [SKIN[1], [150, 60, 44], [168, 196, 220], [132, 168, 104], [176, 140, 116], [150, 124, 196]][i];
            l.top = [CLOTH[1], [82, 34, 28], [214, 222, 230], [92, 120, 58], [112, 104, 98], [62, 44, 98]][i];
            l.trim = [CLOTH[2], [240, 130, 50], [104, 150, 196], [230, 130, 190], [96, 136, 190], [184, 120, 250]][i];
            l.hair = [HAIR[0], [36, 20, 20], [240, 246, 250], [208, 96, 150], [80, 72, 70], [222, 200, 250]][i];
        }
        _ => {}
    }
    let guard = matches!(job, Job::Soldier | Job::Invader);
    b.turn(j.rot, j.hip);
    let boot = if guard { [34, 36, 42] } else { mul(l.legs, 0.5) };
    let plate: Rgb = if job == Job::Invader { [122, 142, 200] } else { [120, 132, 140] };
    if matches!(job, Job::Noble | Job::Native(_)) && q(7) % 2 == 0 {
        let sw = (t * 2.0 + seed as f32).sin() * 0.7;
        b.poly(&[(j.chest.0 - 2.6, j.chest.1 - 0.6), (j.chest.0 + 0.8, j.chest.1 - 0.4), (j.hip.0 - 0.6, -2.6), (j.hip.0 - 4.4 + sw, -2.2)], l.trim, |u, _| if u < 0.4 { 0.55 } else { 0.78 });
    }
    let sleeve = if job == Job::Smith { l.skin } else { l.top };
    let arm = |b: &mut Brush, i: usize| {
        let s = j.shoulder(i);
        let e = bend(s, j.hand[i], 3.1, 3.2, if j.hand[i].1 < s.1 - 1.0 { -1.0 } else { 1.0 });
        let k = if i == 0 { 0.66 } else { 0.84 };
        b.seg(s, e, 1, mul(sleeve, k));
        b.seg(e, j.hand[i], 1, mul(sleeve, k));
        if guard {
            b.px(s, 0, 0, mul(plate, k * 1.3), 255);
        }
        b.px(j.hand[i], 0, 0, mul(l.skin, if i == 0 { 0.8 } else { 1.0 }), 255);
    };
    arm(b, 0);
    for (i, x) in [(0, 0.8), (1, -0.8)] {
        let k = if i == 0 { 0.7 } else { 1.0 };
        let h = (j.hip.0 + x, j.hip.1);
        let knee = bend(h, j.foot[i], 4.9, 4.9, 1.0);
        let ankle = (j.foot[i].0, j.foot[i].1 - 0.7);
        b.seg(h, knee, 2, mul(l.legs, k));
        b.seg(knee, ankle, 2, mul(if guard { boot } else { l.legs }, k));
        b.px(ankle, -1, 0, mul(boot, k), 255);
        b.px(ankle, 0, 0, mul(boot, k), 255);
        b.px(ankle, 1, 0, mul(boot, k * 1.2), 255);
    }
    let long = l.dress || job == Job::Scientist;
    if long {
        let y = if job == Job::Scientist { -4.4f32 } else { -1.8 }.max(j.hip.1 + 2.0).min(-0.6);
        let (a, z) = (j.foot[0].0.min(j.foot[1].0).min(j.hip.0 - 1.6), j.foot[0].0.max(j.foot[1].0).max(j.hip.0 + 1.6));
        b.poly(&[(j.hip.0 - 2.2, j.hip.1 - 2.0), (j.hip.0 + 2.2, j.hip.1 - 2.0), (z + 1.2, y), (a - 1.2, y)], l.top, |u, _| if u < 0.3 { 0.68 } else if u > 0.8 { 1.12 } else { 0.92 });
    }
    // Shoulders to belt.
    let wide = if fem || job == Job::Child { 3 } else { 4 };
    let body = if guard { plate } else { l.top };
    b.seg((j.chest.0 + 0.3, j.chest.1 - 0.9), (j.hip.0 + 0.3, j.hip.1), wide, body);
    for x in -(wide / 2)..wide - wide / 2 {
        b.px((j.hip.0 + 0.3, j.hip.1 - 1.4), x, 0, if guard { l.trim } else { mul(l.trim, 0.6) }, 255);
    }
    match job {
        Job::Baker | Job::Smith | Job::Farmer => {
            let c = if job == Job::Smith { [96, 66, 46] } else { [222, 216, 202] };
            b.seg((j.chest.0 + 1.2, j.chest.1 + 1.4), (j.hip.0 + 1.4, j.hip.1 + 2.4), 2, c);
        }
        Job::Soldier => b.px(j.chest, 1, 1, [110, 255, 160], GLOW),
        Job::Invader => b.px(j.chest, 1, 1, [255, 180, 90], GLOW),
        Job::Merchant | Job::Noble | Job::Scientist => {
            let c = if job == Job::Scientist { [84, 124, 140] } else { l.trim };
            b.seg((j.chest.0 + 1.0, j.chest.1 - 0.6), (j.hip.0 + 1.0, j.hip.1 - 2.4), 1, c);
        }
        Job::Rebel | Job::Student => {
            for x in -1..=1 {
                b.px((j.chest.0, j.chest.1 - 1.2), x, 0, l.trim, 255);
            }
        }
        Job::Priest => b.px(j.chest, 1, 2, l.trim, 255),
        _ => {}
    }
    // Heads, four pixels across: hair, face, one good eye.
    let bald = !fem && q(8) % 5 == 0;
    let beard = !fem && q(10) % 4 == 0 || job == Job::Elder;
    let hat: (Rgb, Rgb) = match job {
        Job::Farmer => ([222, 190, 112], [178, 142, 78]),
        Job::Baker => ([244, 242, 236], [206, 200, 192]),
        Job::Noble => ([48, 42, 56], l.trim),
        Job::Worker | Job::Rebel => (mul(l.trim, 0.8), mul(l.trim, 0.5)),
        Job::Priest => (l.top, mul(l.top, 0.7)),
        Job::Native(1) => ([232, 218, 190], [180, 160, 130]),
        Job::Native(3) => (l.trim, mul(l.trim, 1.2)),
        _ => (plate, mul(plate, 0.6)),
    };
    let ink = |ch: u8| -> Option<(Rgb, u8)> {
        Some((
            match ch {
                b'h' => if bald { l.skin } else { l.hair },
                b'H' => if bald { mul(l.skin, 1.12) } else { mul(l.hair, 1.35) },
                b'l' => if fem { l.hair } else { return None },
                b's' => mul(l.skin, 0.8),
                b'S' => l.skin,
                b'e' => [26, 22, 30],
                b'b' => if beard { l.hair } else { mul(l.skin, 0.9) },
                b'A' => hat.0,
                b'a' => hat.1,
                b'v' => return Some(([120, 240, 230], GLOW)),
                _ => return None,
            },
            255,
        ))
    };
    let face: &[&str] = match job {
        Job::Child => &[".hHHh", ".hhSS", ".hSeS", ".lSSS"],
        Job::Soldier | Job::Invader => &[".AAA.", "aAAAA", "aaaaa", "aSSeS", ".sSSS"],
        Job::Farmer => &["..AAA.", "..AAA.", "aaaaaaa", ".hSSS.", ".hSeS.", ".lbbb."],
        Job::Baker => &[".AAAA", ".AAAA", ".aAAa", ".hSSS", ".hSeS", ".lbbb"],
        Job::Noble if !fem => &["..AAA.", "..AAA.", "..aaa.", ".AAAAA", "..hSeS", "..sbbb"],
        Job::Worker | Job::Rebel => &[".AAA..", ".AAAaa", ".hSSS.", ".hSeS.", ".lbbb."],
        Job::Priest => &[".AAA.", "aAAAA", "aASSS", "aASeS", "aAbbb"],
        Job::Scientist => &[".hHHh", ".hhSS", ".hSvv", ".lSSS"],
        Job::Native(1) => &[".A..A", ".AhhA", ".hSSS", ".hSeS", ".sSSS"],
        Job::Native(3) => &[".aAaA", ".hhhh", ".hSSS", ".hSeS", ".lSSS"],
        _ => &[".hHHh", ".hhhh", ".hSSS", ".hSeS", ".lbbb"],
    };
    b.art(j.head, 2 + (job == Job::Farmer || job == Job::Noble && !fem) as i32, face.len() as i32 - 2, face, ink);
    if fem && !guard && q(9) % 2 == 0 {
        b.px(j.head, -2, 2, l.hair, 255);
        b.px(j.head, -2, 3, mul(l.hair, 0.8), 255);
    }
    if job == Job::Elder {
        b.px(j.head, 0, 2, l.hair, 255);
        b.px(j.head, 0, 3, l.hair, 255);
    }
    arm(b, 1);
    // What they carry.
    if armed {
        let (a, z) = (j.hand[1], j.hand[0]);
        let d = (z.0 - a.0, z.1 - a.1);
        let n = d.0.hypot(d.1);
        let u = if n > 2.2 { (d.0 / n, d.1 / n) } else { (0.75, 0.65) };
        b.seg((z.0 - u.0 * 4.0, z.1 - u.1 * 4.0), z, 1, if job == Job::Rebel { [124, 86, 54] } else { [74, 78, 92] });
        b.seg(z, (z.0 + u.0 * 4.6, z.1 + u.1 * 4.6), 1, [46, 48, 56]);
        b.px(z, 0, 0, l.skin, 255);
    } else if !matches!(job, Job::Scientist | Job::Soldier | Job::Rebel | Job::Invader) && j.rot == 0.0 {
        let z = j.hand[1];
        match (job, q(11) % 3) {
            (Job::Farmer, 0) => b.seg((z.0 + 1.0, z.1 - 8.0), (z.0 + 1.0, -0.8), 1, [138, 98, 58]),
            (Job::Elder, _) => b.seg((z.0 + 1.0, z.1 - 2.0), (z.0 + 1.0, -0.8), 1, [120, 84, 50]),
            (Job::Smith, _) => {
                let z = j.hand[0];
                b.seg(z, (z.0 + 1.2, z.1 - 3.0), 1, [130, 92, 56]);
                b.art((z.0 + 1.2, z.1 - 3.2), 1, 1, &["iii", "iii"], |c| (c == b'i').then_some(([134, 142, 154], 255)));
            }
            (Job::Merchant | Job::Baker, 0 | 1) => {
                let top: Rgb = if job == Job::Baker { [226, 178, 102] } else { [214, 66, 54] };
                b.art(z, 1, -1, &["ttt", "www", "www"], |c| match c {
                    b't' => Some((top, 255)),
                    b'w' => Some(([150, 108, 58], 255)),
                    _ => None,
                });
            }
            _ => {}
        }
    }
}

/// A Doombot: its master's shape without his face.
pub fn doombot(b: &mut Brush, j: &Joints, seed: u32, t: f32) {
    const S: Rgb = [124, 134, 146];
    const D: Rgb = [70, 78, 90];
    const G: Rgb = [28, 92, 50];
    b.turn(j.rot, j.hip);
    let sw = (t * 2.4 + seed as f32).sin() * 0.5;
    b.poly(&[(j.chest.0 - 2.0, j.chest.1 - 0.9), (j.chest.0 + 1.6, j.chest.1 - 0.9), (j.hip.0 + 0.6, -3.2), (j.hip.0 - 4.4 + sw, -2.6)], G, |u, v| (0.45 + u * 0.35) * if (u * 5.0 + v).fract() < 0.3 { 0.8 } else { 1.0 });
    let arm = |b: &mut Brush, i: usize| {
        let (s, k) = (j.shoulder(i), if i == 0 { 0.75 } else { 1.0 });
        let e = bend(s, j.hand[i], 3.2, 3.2, if j.hand[i].1 < s.1 - 1.0 { -1.0 } else { 1.0 });
        b.limb(s, e, 0.75, 0.6, mul(D, k), 0.6);
        b.limb(e, j.hand[i], 0.9, 1.15, mul(S, k), 1.0);
        b.ball(e, 0.8, 0.8, mul(D, k), 0.6);
        b.ball(s, 1.6, 1.4, mul(S, k), 1.0);
    };
    arm(b, 0);
    for (i, x) in [(0, 0.9), (1, -0.9)] {
        let k = if i == 0 { 0.7 } else { 1.0 };
        let h = (j.hip.0 + x, j.hip.1);
        let knee = bend(h, j.foot[i], 4.9, 4.9, 1.0);
        let a = (j.foot[i].0, j.foot[i].1 - 0.9);
        b.limb(h, knee, 1.0, 0.8, mul(D, k), 0.6);
        b.limb(knee, a, 1.1, 0.95, mul(S, k), 1.0);
        b.ball(knee, 0.95, 0.95, mul(S, k), 1.0);
        b.limb((a.0 - 0.5, a.1 + 0.3), (a.0 + 1.5, a.1 + 0.45), 0.8, 0.6, mul(D, k), 0.6);
    }
    b.limb(j.hip, (j.hip.0, j.hip.1 - 2.6), 1.6, 1.0, D, 0.5);
    b.limb((j.chest.0, j.chest.1 + 1.6), j.chest, 1.9, 2.3, S, 1.0);
    b.line((j.hip.0 - 1.5, j.hip.1), (j.hip.0 + 1.6, j.hip.1), 0.7, [176, 134, 60], 255);
    b.dot((j.chest.0 + 0.8, j.chest.1 + 0.7), 1.0, [120, 255, 170], GLOW);
    b.art(j.head, 2, 3, &[".GGG.", "GggGG", "GSSSS", "GDeDe", "GSSSS", ".DSD."], |c| {
        Some(match c {
            b'G' => (G, 255),
            b'g' => (mul(G, 1.4), 255),
            b'S' => (S, 255),
            b'D' => ([34, 40, 48], 255),
            b'e' => ([130, 255, 170], GLOW),
            _ => return None,
        })
    });
    arm(b, 1);
}

/// A warrior of another realm, horned and burning with whatever it's made of.
pub fn fiend(b: &mut Brush, j: &Joints, hide: [Rgb; 3], col: Rgb, realm: usize, seed: u32, t: f32) {
    let [d, m, l] = hide;
    b.turn(j.rot, j.hip);
    let sw = (t * 5.0 + seed as f32).sin() * 0.7;
    b.poly(&[(j.chest.0 - 2.0, j.chest.1 - 0.8), (j.chest.0 + 0.6, j.chest.1), (j.hip.0 - 1.0, -4.0), (j.hip.0 - 2.4 + sw, -5.0), (j.hip.0 - 3.2 + sw, -2.6), (j.hip.0 - 4.6 + sw, -4.6)], mul(d, 0.8), |u, _| 0.6 + u * 0.5);
    let arm = |b: &mut Brush, i: usize| {
        let (s, k) = (j.shoulder(i), if i == 0 { 0.66 } else { 1.0 });
        let e = bend(s, j.hand[i], 3.2, 3.2, if j.hand[i].1 < s.1 - 1.0 { -1.0 } else { 1.0 });
        b.seg(s, e, 2, mul(m, k));
        b.seg(e, j.hand[i], 2, mul(l, k * 0.9));
        b.art(s, 1, 2, &[".n.", "LL.", "LLL"], |c| match c {
            b'n' => Some((mul([224, 210, 182], k), 255)),
            b'L' => Some((mul(l, k), 255)),
            _ => None,
        });
    };
    arm(b, 0);
    for (i, x) in [(0, 0.9), (1, -0.9)] {
        let k = if i == 0 { 0.64 } else { 0.95 };
        let h = (j.hip.0 + x, j.hip.1);
        let a = (j.foot[i].0, j.foot[i].1 - 0.8);
        let knee = bend(h, a, 4.9, 4.9, 1.0);
        b.seg(h, knee, 2, mul(m, k));
        b.seg(knee, a, 2, mul(d, k * 1.2));
        b.px(a, 1, 0, mul(l, k), 255);
    }
    b.seg((j.chest.0, j.chest.1 - 1.0), (j.chest.0, j.chest.1 + 2.0), 5, m);
    b.seg((j.chest.0, j.chest.1 + 2.0), j.hip, 4, mul(m, 0.85));
    // Cracks, and what's inside.
    for k in 0..3 {
        let h = hash3(seed as i32, k, 31);
        b.px(j.chest, (h % 4) as i32 - 2, k * 2 - (h >> 6 & 1) as i32, col, GLOW);
    }
    b.art(j.head, 3, 5, &["n....n.", "n....n.", ".nmmnn.", ".mmmmm.", ".dvmvm.", ".dmmmm.", "..dtdt."], |c| {
        Some(match c {
            b'n' => ([228, 214, 186], 255),
            b'm' => (l, 255),
            b'd' => (mul(d, 0.9), 255),
            b't' => ([240, 232, 212], 255),
            b'v' => (col, GLOW),
            _ => return None,
        })
    });
    // Blade.
    let z = j.hand[0];
    let up = if z.1 < j.chest.1 + 3.0 { (0.8, -0.6) } else { (0.75, 0.55) };
    b.line((z.0 - up.0, z.1 - up.1), z, 0.6, d, 255);
    for k in 0..12 {
        let q = k as f32 * 0.65;
        let c = if (k + realm) % 3 == 0 { [255, 250, 236] } else { mul(col, 1.1) };
        b.line((z.0 + up.0 * q, z.1 + up.1 * q), (z.0 + up.0 * (q + 0.6), z.1 + up.1 * (q + 0.6)), 1.0 - k as f32 * 0.055, c, GLOW);
    }
    arm(b, 1);
}

/// The walking tank Karsk sends when soldiers aren't enough.
pub fn mech(b: &mut Brush, walk: f32, recoil: f32, t: f32) {
    const A: Rgb = [84, 98, 134];
    const D: Rgb = [48, 54, 76];
    let s = (walk * 0.5).sin();
    let c = (walk * 0.5).cos();
    let bob = (t * 2.0).sin() * 0.2;
    let hip = (0.0, -13.0 + bob);
    for (x, k, q, lift) in [(3.0, 0.7, s, c), (-2.4, 1.0, -s, -c)] {
        let foot = (x + q * 4.0, -lift.max(0.0) * 2.4);
        let h = (hip.0 + x * 0.5, hip.1);
        let knee = bend(h, (foot.0, foot.1 - 1.6), 7.4, 7.4, -1.0);
        b.limb(h, knee, 2.2, 1.7, mul(A, k), 0.6);
        b.limb(knee, (foot.0, foot.1 - 1.4), 1.6, 2.0, mul(D, k), 0.7);
        b.ball(knee, 1.9, 1.9, mul([138, 150, 182], k), 0.9);
        b.limb((foot.0 - 2.2, foot.1 - 1.1), (foot.0 + 3.0, foot.1 - 1.1), 1.2, 1.0, mul(D, k), 0.5);
    }
    let y = hip.1 - 6.5;
    b.limb((-3.6, y + 1.0), (2.4, y + 0.6), 5.2, 4.6, A, 0.7);
    b.limb((-7.4, y - 1.0), (-7.0, y + 4.0), 1.6, 1.4, D, 0.6);
    b.poly(&[(1.0, y - 3.2), (6.2, y - 1.8), (6.4, y + 1.0), (1.4, y + 0.4)], [255, 120, 70], |u, v| 0.7 + u * 0.5 - v * 0.3);
    b.line((1.0, y - 1.4), (6.4, y - 0.4), 0.4, D, 255);
    b.limb((-1.0, y + 4.2), (3.6 - recoil, y + 4.2), 1.9, 1.6, D, 0.6);
    b.limb((3.0 - recoil, y + 4.2), (11.0 - recoil, y + 4.2), 1.1, 0.95, [62, 66, 82], 1.0);
    b.limb((10.4 - recoil, y + 4.2), (11.6 - recoil, y + 4.2), 1.4, 1.4, [40, 42, 54], 0.8);
    b.limb((-4.0, y - 5.0), (0.6, y - 5.2), 1.5, 1.3, [120, 134, 168], 0.8);
    for k in 0..3 {
        b.dot((-4.0 + k as f32 * 1.8, y - 5.2), 1.0, [30, 32, 42], 255);
    }
    b.line((-6.0, y - 5.0), (-6.4, y - 10.0), 0.3, [150, 156, 170], 255);
    b.dot((-6.4, y - 10.0), 0.9, if (t * 2.0).fract() < 0.5 { [255, 70, 60] } else { [110, 30, 30] }, GLOW);
    b.dot((-3.4, y + 1.4), 1.6, [226, 228, 236], 255);
    b.dot((-3.4, y + 1.4), 0.8, [200, 50, 50], 255);
}

pub fn drone(b: &mut Brush, tilt: f32, t: f32) {
    let y = -3.0;
    b.turn(tilt, (0.0, y));
    b.limb((-4.6, y - 0.8), (4.6, y - 0.8), 0.5, 0.5, [70, 78, 96], 0.6);
    b.limb((-1.8, y), (1.8, y), 1.7, 1.5, [96, 108, 134], 0.9);
    b.limb((0.0, y + 1.4), (3.4, y + 1.8), 0.6, 0.45, [48, 52, 66], 0.8);
    b.dot((2.6, y + 0.1), 1.0, [255, 80, 64], GLOW);
    for x in [-4.6, 4.6f32] {
        b.line((x, y - 0.8), (x, y - 2.0), 0.4, [60, 66, 82], 255);
        let w = ((t * 47.0).sin()).abs() * 2.2 + 0.7;
        b.line((x - w, y - 2.2), (x + w, y - 2.2), 0.3, [196, 206, 220], 255);
    }
}

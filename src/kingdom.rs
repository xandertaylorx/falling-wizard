//! The capital of Morvenia, for Doom mode. The whole city is painted once into two
//! layers (solid things, and the walk-through backdrop of facades and interiors) and
//! world generation copies it into chunks. The street is at y = 0 and runs under every
//! building: facades sit behind you, while roofs, floors and battlements are solid.

use crate::materials::Material as M;
use crate::noise::hash3;

pub const X0: i32 = -1260;
pub const X1: i32 = 1260;
pub const Y0: i32 = -270;
pub const Y1: i32 = 110;
/// The city walls; natural land takes over outside them.
pub const WEST: i32 = -1060;
pub const EAST: i32 = 1100;

/// What a place is built of.
#[derive(Clone, Copy)]
pub struct Palette {
    pub wall: M,
    pub frame: M,
    pub stone: M,
    pub roofs: [M; 2],
    pub road: M,
    pub flat: bool,
}

pub const GRAUWICK: Palette = Palette { wall: M::Plaster, frame: M::Wood, stone: M::CastleStone, roofs: [M::RoofTile, M::Slate], road: M::Cobble, flat: false };
/// No solid override here: natural terrain shows.
const KEEP: u8 = 255;

/// Floors of the castle the lifts stop at: (x, feet y, name).
pub const LIFTS: [(f32, f32, &str); 4] = [(38.0, 0.0, "THE STREET"), (44.0, -40.0, "THRONE ROOM"), (52.0, 72.0, "LABORATORY"), (0.0, -118.0, "HIGH SPIRE")];
pub const THRONE: (f32, f32) = (-34.0, -43.0);
pub const BALCONY: (f32, f32) = (104.0, -40.0);
pub const TIME_PAD: (f32, f32) = (0.0, 72.0);
pub const SQUARE: f32 = 262.0;
pub const STATUE: i32 = 262;
pub const FOUNDRY: f32 = -540.0;
pub const TRAM: (i32, i32, i32) = (668, 1030, -52);

pub struct City {
    fore: Vec<u8>,
    back: Vec<u8>,
    /// Chimneys that smoke, for ambience.
    pub smoke: Vec<(i32, i32)>,
    /// Front doors, where people live, work and hide.
    pub doors: Vec<i32>,
    seed: u32,
    x0: i32,
    y0: i32,
    w: i32,
    h: i32,
    pal: Palette,
}

/// How far the land is levelled for the city: 1 inside, 0 far outside.
pub fn level(x: i32) -> f32 {
    let d = if x < 0 { WEST - 60 - x } else { x - EAST - 60 } as f32;
    let t = (1.0 - d / 260.0).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn district(x: f32, y: f32) -> &'static str {
    match x as i32 {
        _ if y < -300.0 => "THE SKY",
        -90..=90 if y > 16.0 => "ROYAL LABORATORY",
        -62..=62 if (-80.0..-20.0).contains(&y) => "THRONE ROOM",
        -150..=150 => "THE CITADEL",
        151..=390 => "SOVEREIGN SQUARE",
        391..=640 => "OLD GRAUWICK",
        641..=1040 => "THE SPIRES",
        1041..=1160 => "EAST GATE",
        -420..=-151 => "THE BARRACKS",
        -680..=-421 => "THE FOUNDRY",
        -1030..=-681 => "LOWER GRAUWICK",
        -1120..=-1031 => "WEST GATE",
        _ => "THE OUTLANDS",
    }
}

/// Where `/tp <name>` goes in the capital: centre x, and a point above the floor.
pub fn place(name: &str) -> Option<(f32, f32)> {
    Some(match name {
        "castle" | "citadel" => (BALCONY.0, BALCONY.1 - 6.0),
        "throne" => (THRONE.0 + 26.0, -46.0),
        "lab" | "laboratory" => (24.0, 66.0),
        "square" | "statue" => (SQUARE, -6.0),
        "town" | "grauwick" => (500.0, -6.0),
        "spires" | "reactor" => (820.0, -6.0),
        "foundry" => (FOUNDRY, -6.0),
        "barracks" => (-240.0, -6.0),
        "gate" => (EAST as f32 - 50.0, -6.0),
        _ => return None,
    })
}

/// Mortar lines, timber grain, tiles: a fixed shade for each cell of a city material.
pub fn texture(m: M, x: i32, y: i32) -> u8 {
    let n = (hash3(x, y, 9) % 46) as i32;
    let v = match m {
        M::CastleStone | M::Marble => {
            let row = y.div_euclid(5);
            let bx = x + (row & 1) * 5;
            if y.rem_euclid(5) == 0 || bx.rem_euclid(10) == 0 { 30 } else { 120 + (hash3(bx.div_euclid(10), row, 3) % 80) as i32 + n / 2 }
        }
        M::RoofTile | M::Slate => {
            let row = y.div_euclid(3);
            if y.rem_euclid(3) == 2 { 40 } else if (x + (row & 1) * 2).rem_euclid(4) == 0 { 80 } else { 140 + (hash3((x + (row & 1) * 2).div_euclid(4), row, 5) % 90) as i32 }
        }
        M::Steel => {
            if x.rem_euclid(12) == 0 || y.rem_euclid(14) == 0 { 40 } else if x.rem_euclid(12) == 1 || y.rem_euclid(14) == 1 { 215 } else { 130 + n / 2 }
        }
        M::Cobble => {
            let row = y.div_euclid(2);
            if (x + (row & 1) * 2).rem_euclid(4) == 0 { 50 } else { 110 + (hash3((x + (row & 1) * 2).div_euclid(4), row, 5) % 110) as i32 }
        }
        M::Pane => if y.rem_euclid(3) == 0 { 90 } else { 140 + n },
        M::Banner => 110 + ((x as f32 * 1.1).sin() * 60.0) as i32 + n / 2,
        M::Neon | M::Lamp => 150,
        _ => 110 + n,
    };
    v.clamp(0, 255) as u8
}

/// The tyrant in marble, used for the statue (o gilt, e eyes).
const STATUE_ART: [&str; 17] = [
    "....###....", "...#####...", "..##...##..", "..#.e.e.#..", "..#.....#..", "..##...##..", ".#o#####o#.", "###########", "##.#####.##", "##.#####.##", "##.ooooo.##", "#..#####..#", "#..##.##..#", "#..##.##..#", "...##.##...", "...##.##...", "..###.###..",
];

/// The sovereign's crest: a stern faceplate.
const CREST: [&str; 11] = [
    ".#######.", "#########", "#########", "#..###..#", "#...#...#", "####.####", "####.####", ".#######.", ".#.#.#.#.", ".#######.", "..#####..",
];

impl City {
    pub fn new(seed: u32) -> City {
        let mut c = City::blank(seed, X0, X1, Y0, Y1, GRAUWICK);
        c.build();
        c
    }

    fn blank(seed: u32, x0: i32, x1: i32, y0: i32, y1: i32, pal: Palette) -> City {
        let (w, h) = (x1 - x0, y1 - y0);
        let n = (w * h) as usize;
        City { fore: vec![KEEP; n], back: vec![0; n], smoke: Vec::new(), doors: Vec::new(), seed, x0, y0, w, h, pal }
    }

    fn idx(&self, x: i32, y: i32) -> Option<usize> {
        let (x, y) = (x - self.x0, y - self.y0);
        (x >= 0 && x < self.w && y >= 0 && y < self.h).then(|| (y * self.w + x) as usize)
    }

    /// A small town, `half` cells to either side of its square, with its street at y = 0.
    pub fn town(seed: u32, half: i32, pal: Palette, realm: usize) -> City {
        let mut c = City::blank(seed, -half - 34, half + 34, -118, 14, pal);
        for x in -half - 6..=half + 6 {
            c.fr(x, -118, x, -1, M::Empty);
            c.fr(x, 0, x, 1, pal.road);
            c.fr(x, 2, x, 9, pal.stone);
        }
        // The square: a well or a statue, stalls, and somewhere to gather.
        c.lamp(-30);
        c.lamp(30);
        if c.h(1, 1) % 2 == 0 {
            c.br(-6, -5, 6, -1, pal.stone);
            c.br(-4, -4, 4, -4, M::Water);
            c.br(-6, -15, -5, -6, pal.frame);
            c.br(5, -15, 6, -6, pal.frame);
            for k in 0..6 {
                c.br(-9 + k, -16 - k, 9 - k, -16 - k, pal.roofs[0]);
            }
            c.br(0, -15, 0, -9, M::Steel);
        } else {
            c.br(-7, -4, 7, -1, pal.stone);
            c.br(-4, -9, 4, -5, M::Marble);
            c.br(-2, -24, 2, -10, M::Marble);
            c.br(-1, -28, 1, -25, M::Gilt);
        }
        for (k, x) in [-20, 18].into_iter().enumerate() {
            if c.h(k as i32, 6) % 4 > 0 {
                c.stall(x, k as i32);
            }
        }
        // Buildings out to the edges, tallest near the middle.
        for side in [-1, 1] {
            let mut x = 40;
            let mut k = if side < 0 { 100 } else { 200 };
            let grand = 1 + c.h(k, 8) % 2;
            while x < half - 20 {
                k += 1;
                let far = x as f32 / half as f32;
                let q = c.h(k, 9) % 100;
                let w = if k % 100 == grand { 44 } else { 24 + c.h(k, 10) % 18 };
                if x + w > half {
                    break;
                }
                let left = if side < 0 { -x - w } else { x };
                if k % 100 == grand {
                    if side < 0 { c.hall(left, w, k) } else { c.chapel(left, w, realm) }
                } else if q < 9 && far > 0.45 && !pal.flat {
                    c.windmill(left + w / 2, k);
                } else if q < 17 && far > 0.3 {
                    c.garden(left, w, k);
                } else {
                    let storeys = if far < 0.45 && q % 2 == 0 { 2 } else { 1 + (q % 5 == 0) as i32 };
                    c.house(left, w, storeys, k);
                }
                x += w + 5 + c.h(k, 11) % 10;
                if c.h(k, 12) % 3 == 0 {
                    c.lamp(if side < 0 { -x + 3 } else { x - 4 });
                }
            }
            // A gate where the road leaves.
            let g = side * (half - 4);
            c.br(g - 8, -34, g - 5, -1, pal.stone);
            c.br(g + 5, -34, g + 8, -1, pal.stone);
            c.br(g - 9, -38, g + 9, -33, pal.stone);
            c.br(g - 8, -40, g - 6, -39, M::Lamp);
            c.br(g + 6, -40, g + 8, -39, M::Lamp);
            c.br(g - 2, -37, g + 2, -34, M::Gilt);
        }
        c
    }

    fn stall(&mut self, x: i32, k: i32) {
        self.br(x - 7, -17, x - 7, -1, self.pal.frame);
        self.br(x + 7, -17, x + 7, -1, self.pal.frame);
        self.br(x - 7, -7, x + 7, -5, self.pal.frame);
        for d in -9..=9i32 {
            let m = if d.div_euclid(3) % 2 == 0 { M::Banner } else { M::Plaster };
            self.br(x + d, -21 + d.abs() / 5, x + d, -18 + d.abs() / 5, m);
        }
        for d in -6..=6i32 {
            let m = [M::Flower, M::Gilt, M::Mushroom, M::Blossom][(self.h(k * 9 + d.div_euclid(3), 14) % 4) as usize];
            self.br(x + d, -8 - (d & 1), x + d, -8, m);
        }
    }

    /// Town hall: wide steps, tall windows, a clock.
    fn hall(&mut self, x: i32, w: i32, k: i32) {
        let p = self.pal;
        let (x1, cx) = (x + w - 1, x + w / 2);
        self.br(x, -40, x1, -1, p.stone);
        self.br(x, -4, x1, -1, M::CastleStone);
        for d in 0..5 {
            self.br(x + 3 + d * (w - 7) / 4, -38, x + 4 + d * (w - 7) / 4, -5, M::Marble);
        }
        for d in [-13, 13] {
            self.window(cx + d, 3, -32, -14, M::Marble);
        }
        self.arch(cx, 6, -21, -1, M::Marble);
        self.arch(cx, 4, -18, -1, p.frame);
        self.br(cx - 16, -30, cx - 15, -25, M::Lamp);
        self.br(cx + 15, -30, cx + 16, -25, M::Lamp);
        self.br(x - 2, -43, x1 + 2, -41, M::Marble);
        if p.flat {
            self.battlement(x, x1, -45);
        } else {
            for d in 0..14 {
                self.fr(x - 3 + d, -44 - d, x1 + 3 - d, -44 - d, p.roofs[(self.h(k, 1) % 2) as usize]);
            }
        }
        self.br(cx - 6, -78, cx + 6, -44, p.stone);
        self.fr(cx - 6, -57, cx + 6, -44, M::Empty);
        for dy in -4..=4i32 {
            for dx in -4..=4i32 {
                if dx * dx + dy * dy <= 17 {
                    self.b(cx + dx, -68 + dy, if dx * dx + dy * dy > 11 { M::Gilt } else if dx == 0 && dy <= 0 || dy == 0 && dx > 0 { M::Obsidian } else { M::Lamp });
                }
            }
        }
        self.cone(cx, 8, -79, 1.7, p.roofs[1]);
        self.doors.push(cx);
    }

    /// Chapel, shrine or temple, whatever it is they pray to.
    fn chapel(&mut self, x: i32, w: i32, realm: usize) {
        let p = self.pal;
        let (x1, tx) = (x + w - 1, x + 9);
        self.br(x + 12, -26, x1, -1, p.stone);
        for d in 0..3 {
            self.window(x + 20 + d * 8, 2, -19, -8, M::Marble);
        }
        for d in 0..16 {
            self.fr(x + 11 + d * 2 / 3, -27 - d, x1 + 2 - d * 2 / 3, -27 - d, p.roofs[1]);
        }
        self.br(tx - 9, -58, tx + 9, -1, p.stone);
        self.arch(tx, 5, -17, -1, M::Marble);
        self.arch(tx, 3, -14, -1, p.frame);
        self.window(tx, 3, -46, -32, M::Marble);
        let glow = if realm == 0 { M::Pane } else { M::Neon };
        for d in -3..=3i32 {
            self.br(tx + d, -26 + d.abs(), tx + d, -20 - d.abs(), glow);
        }
        self.cone(tx, 11, -59, 2.6, p.roofs[1]);
        self.doors.push(tx);
    }

    fn windmill(&mut self, cx: i32, k: i32) {
        let p = self.pal;
        for y in 0..44 {
            let r = 11 - y / 9;
            self.br(cx - r, -1 - y, cx + r, -1 - y, if y < 5 { p.stone } else { p.wall });
        }
        self.arch(cx, 3, -14, -1, p.frame);
        self.br(cx - 2, -32, cx + 2, -26, M::Pane);
        self.cone(cx, 8, -45, 1.1, p.roofs[0]);
        let turn = (self.h(k, 2) % 90) as f32 * 0.0174;
        for q in 0..4 {
            let a = turn + q as f32 * 1.5708;
            for d in 2..32 {
                for e in 0..if d > 6 { 5 } else { 1 } {
                    let (x, y) = (cx as f32 + a.cos() * d as f32 - a.sin() * e as f32, -44.0 + a.sin() * d as f32 + a.cos() * e as f32);
                    self.b(x as i32, y as i32, if e == 0 || d % 6 == 0 { p.frame } else { M::Plaster });
                }
            }
        }
        self.doors.push(cx);
    }

    fn garden(&mut self, x: i32, w: i32, k: i32) {
        let f = self.pal.frame;
        for d in 0..w {
            let g = self.h(k * 40 + d, 5);
            if d % 5 == 0 {
                self.br(x + d, -7, x + d, -1, f);
            } else if d % 5 < 4 && d % 2 == 0 {
                self.br(x + d, -3 - g % 5, x + d, -2, M::Plant);
                self.b(x + d, -4 - g % 5, if g % 3 == 0 { M::Flower } else { M::Plant });
            }
        }
        self.br(x, -5, x + w - 1, -5, f);
        self.br(x, -2, x + w - 1, -2, f);
    }

    /// Solid layer (None leaves the land as it is) and backdrop at a cell.
    pub fn at(&self, x: i32, y: i32) -> (Option<M>, M) {
        match self.idx(x, y) {
            Some(i) => ((self.fore[i] != KEEP).then(|| crate::materials::from_id(self.fore[i])), crate::materials::from_id(self.back[i])),
            None => (None, M::Empty),
        }
    }

    fn f(&mut self, x: i32, y: i32, m: M) {
        if let Some(i) = self.idx(x, y) {
            self.fore[i] = m as u8;
        }
    }
    fn b(&mut self, x: i32, y: i32, m: M) {
        if let Some(i) = self.idx(x, y) {
            self.back[i] = m as u8;
        }
    }
    fn fr(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, m: M) {
        for y in y0..=y1 {
            for x in x0..=x1 {
                self.f(x, y, m);
            }
        }
    }
    fn br(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, m: M) {
        for y in y0..=y1 {
            for x in x0..=x1 {
                self.b(x, y, m);
            }
        }
    }
    fn h(&self, a: i32, b: i32) -> i32 {
        (hash3(a, b, self.seed ^ 0xD00) & 0xffff) as i32
    }

    /// A pointed arch opening in the backdrop.
    fn arch(&mut self, cx: i32, half: i32, y0: i32, y1: i32, m: M) {
        for x in cx - half..=cx + half {
            let t = (x - cx).abs() as f32 / (half as f32 + 0.5);
            let top = y0 + (t.powf(1.7) * half as f32 * 1.4) as i32;
            self.br(x, top, x, y1, m);
        }
    }
    fn window(&mut self, cx: i32, half: i32, y0: i32, y1: i32, frame: M) {
        self.arch(cx, half + 1, y0 - 2, y1 + 1, frame);
        self.arch(cx, half, y0, y1, M::Pane);
        if half >= 2 {
            self.br(cx, y0, cx, y1, frame);
        }
    }
    fn banner(&mut self, cx: i32, half: i32, y0: i32, y1: i32) {
        for x in cx - half..=cx + half {
            let e = y1 - (x - cx).abs();
            self.br(x, y0, x, e, M::Banner);
        }
        self.br(cx - half, y0, cx + half, y0, M::Gilt);
        for x in cx - half..=cx + half {
            self.b(x, y1 - (x - cx).abs(), M::Gilt);
        }
        if half >= 5 && y1 - y0 > 20 {
            let (ox, oy) = (cx - 4, y0 + 5);
            for (j, row) in CREST.iter().enumerate() {
                for (i, ch) in row.bytes().enumerate() {
                    if ch == b'#' {
                        self.b(ox + i as i32, oy + j as i32, M::Gilt);
                    }
                }
            }
        }
    }
    fn lamp(&mut self, x: i32) {
        self.br(x, -23, x, -1, M::Steel);
        self.br(x - 1, -2, x + 1, -1, M::Steel);
        self.br(x - 1, -28, x + 1, -24, M::Lamp);
        self.br(x - 2, -29, x + 2, -29, M::Steel);
        self.b(x, -30, M::Gilt);
    }
    fn battlement(&mut self, x0: i32, x1: i32, y: i32) {
        self.fr(x0 - 2, y, x1 + 2, y + 2, M::CastleStone);
        for x in x0 - 2..=x1 + 2 {
            if (x - x0 + 2).rem_euclid(6) < 4 {
                self.fr(x, y - 3, x, y - 1, M::CastleStone);
            }
        }
    }
    /// A solid cone or gable; `steep` is rows per column of slope.
    fn cone(&mut self, cx: i32, half: i32, base: i32, steep: f32, m: M) {
        let h = (half as f32 * steep) as i32;
        for k in 0..=h {
            let t = 1.0 - k as f32 / h.max(1) as f32;
            let r = (half as f32 * t.powf(0.88)) as i32;
            self.fr(cx - r, base - k, cx + r, base - k, m);
        }
        self.fr(cx, base - h - 7, cx, base - h, M::Gilt);
        self.fr(cx - 1, base - h - 4, cx + 1, base - h - 4, M::Gilt);
    }
    fn tower(&mut self, cx: i32, half: i32, top: i32, bottom: i32, steep: f32) {
        self.br(cx - half, top, cx + half, bottom, M::CastleStone);
        for y in (top + 12..bottom - 18).step_by(24) {
            self.window(cx, (half / 5).clamp(1, 3), y, y + 9, M::Marble);
        }
        for y in (top + 28..bottom - 4).step_by(48) {
            self.br(cx - half - 1, y, cx + half + 1, y + 1, M::Marble);
        }
        self.battlement(cx - half, cx + half, top);
        self.br(cx - half + 2, top - 8, cx + half - 2, top - 1, M::CastleStone);
        self.cone(cx, half + 1, top - 9, steep, M::Slate);
    }
    fn chimney(&mut self, x: i32, top: i32, bottom: i32, half: i32, m: M) {
        self.fr(x - half, top, x + half, bottom, m);
        self.fr(x - half - 1, top - 1, x + half + 1, top, M::CastleStone);
        self.smoke.push((x, top - 2));
    }

    fn house(&mut self, x: i32, w: i32, storeys: i32, k: i32) {
        const S: i32 = 19;
        let pal = self.pal;
        let (x1, top) = (x + w - 1, -storeys * S - 3);
        let roof = pal.roofs[(self.h(k, 1) % 2) as usize];
        self.br(x, top, x1, -1, pal.wall);
        self.br(x, -4, x1, -1, pal.stone);
        // Timber frame.
        for px in [x, x + 1, x1 - 1, x1] {
            self.br(px, top, px, -1, pal.frame);
        }
        for s in 0..=storeys {
            let y = if s == 0 { -4 } else { -s * S - 3 };
            self.br(x, y, x1, y + 1, pal.frame);
            if s > 0 && s < storeys {
                // Each storey juts out a little over the one below.
                self.br(x - 1, y - 1, x1 + 1, y, pal.frame);
            }
        }
        let bays = (w / 11).max(1);
        let bw = w / bays;
        for s in 0..storeys {
            let yb = -s * S - if s == 0 { 5 } else { 4 };
            for b in 0..bays {
                let cx = x + bw / 2 + b * bw;
                if b > 0 {
                    self.br(cx - bw / 2, yb - 14, cx - bw / 2, yb + 1, pal.frame);
                }
                if s == 0 && b == (self.h(k, 2) % bays) {
                    self.br(cx - 4, -17, cx + 4, -1, pal.stone);
                    self.br(cx - 3, -16, cx + 3, -1, pal.frame);
                    self.b(cx + 2, -8, M::Gilt);
                    self.br(cx + 6, -14, cx + 6, -12, M::Lamp);
                    self.doors.push(cx);
                } else if self.h(k * 7 + s, b) % 5 == 0 && s > 0 {
                    for d in 0..12 {
                        self.b(cx - 5 + d, yb - d, pal.frame);
                        self.b(cx + 6 - d, yb - d, pal.frame);
                    }
                } else {
                    self.br(cx - 3, yb - 11, cx + 3, yb - 1, pal.frame);
                    self.br(cx - 2, yb - 10, cx + 2, yb - 2, M::Pane);
                    self.br(cx, yb - 10, cx, yb - 2, pal.frame);
                    if self.h(k + s, b + 9) % 2 == 0 {
                        for d in -3..=3 {
                            self.b(cx + d, yb, if d % 2 == 0 { M::Flower } else { M::Plant });
                        }
                    }
                }
            }
        }
        // Shops get a striped awning.
        if self.h(k, 3) % 3 == 0 {
            for ax in x - 1..=x1 + 1 {
                let stripe = if ax.div_euclid(3) % 2 == 0 { M::Banner } else { M::Plaster };
                self.br(ax, -21, ax, -18, stripe);
            }
        }
        if pal.flat {
            self.battlement(x, x1, top - 2);
            self.chimney(x1 - 5, top - 9, top - 3, 1, pal.stone);
        } else if self.h(k, 4) % 2 == 0 {
            // Gable end to the street.
            let half = w / 2 + 3;
            let cx = x + w / 2;
            let h = (half as f32 * 1.15) as i32;
            for d in 0..=h {
                let r = half - (d as f32 / 1.15) as i32;
                self.br(cx - r, top - 1 - d, cx + r, top - 1 - d, pal.wall);
                for t in 0..3 {
                    self.f(cx - r - t, top - d, roof);
                    self.f(cx + r + t, top - d, roof);
                }
            }
            self.br(cx, top - h + 3, cx, top, pal.frame);
            self.br(cx - half + 6, top - 6, cx + half - 6, top - 6, pal.frame);
            self.window(cx, 2, top - h / 2 - 4, top - h / 2 + 2, pal.frame);
            self.fr(cx - 2, top - h - 1, cx + 2, top - h, roof);
            self.chimney(x + w / 4, top - h + 1, top - h / 2 + 3, 1, M::Brick);
        } else {
            let h = 12 + self.h(k, 5) % 6;
            for d in 0..=h {
                self.fr(x - 3 + d * 2 / 3, top - d, x1 + 3 - d * 2 / 3, top - d, roof);
            }
            let dx = x + w / 2;
            self.fr(dx - 4, top - h + 2, dx + 4, top - 2, M::Empty);
            self.br(dx - 4, top - h + 2, dx + 4, top - 2, M::Plaster);
            self.br(dx - 2, top - h + 4, dx + 2, top - 4, M::Pane);
            self.fr(dx - 5, top - h, dx + 5, top - h + 1, roof);
            self.chimney(x1 - 5, top - h - 6, top - h + 1, 1, M::Brick);
        }
    }

    fn skyscraper(&mut self, x: i32, w: i32, h: i32, style: i32) {
        let (x1, cx) = (x + w - 1, x + w / 2);
        self.br(x, -h, x1, -1, M::Steel);
        // Lobby.
        self.br(x + 3, -17, x1 - 3, -1, M::Pane);
        for px in (x + 3..=x1 - 3).step_by(7) {
            self.br(px, -17, px, -1, M::Steel);
        }
        self.br(x, -20, x1, -19, M::Neon);
        match style {
            0 => {
                // Ribbon windows.
                for y in (-h + 6..-26).step_by(7) {
                    self.br(x + 3, y, x1 - 3, y + 3, M::Pane);
                }
                self.br(cx, -h, cx, -21, M::Neon);
            }
            1 => {
                // Window grid between fins.
                for y in (-h + 5..-25).step_by(6) {
                    for wx in (x + 3..x1 - 3).step_by(5) {
                        self.br(wx, y, wx + 2, y + 3, M::Pane);
                    }
                }
                for px in [x, x1] {
                    self.br(px, -h, px, -21, M::Neon);
                }
            }
            _ => {
                // A tapering spire with a lit core.
                for y in -h..-20 {
                    let t = (y + h) as f32 / (h - 20) as f32;
                    let r = (w as f32 * 0.5 * (0.35 + 0.65 * t.sqrt())) as i32;
                    self.br(x, y, cx - r, y, M::Empty);
                    self.br(cx + r, y, x1, y, M::Empty);
                    if y.rem_euclid(6) > 1 {
                        self.br(cx - r + 3, y, cx + r - 3, y, M::Pane);
                    }
                }
                self.br(cx - 1, -h, cx + 1, -21, M::Neon);
            }
        }
        let r = if style > 1 { (w as f32 * 0.2) as i32 } else { w / 2 };
        self.fr(cx - r - 2, -h - 2, cx + r + 2, -h, M::Steel);
        if style != 1 {
            self.fr(cx, -h - 26, cx, -h - 3, M::Steel);
            self.fr(cx - 1, -h - 28, cx + 1, -h - 26, M::Neon);
        } else {
            self.br(x + 4, -h - 9, x1 - 4, -h - 3, M::Steel);
            for (j, row) in CREST.iter().enumerate() {
                for (i, ch) in row.bytes().enumerate() {
                    if ch == b'#' {
                        self.b(cx - 4 + i as i32, -h - 15 + j as i32, M::Neon);
                    }
                }
            }
        }
    }

    fn citadel(&mut self) {
        // Outer towers first, so the keep stands in front.
        for (cx, half, top) in [(-128, 11, -96), (128, 11, -96), (-84, 14, -148), (84, 14, -148)] {
            self.tower(cx, half, top, -1, 2.6);
        }
        // Curtain walls between them.
        self.br(-128, -58, 128, -1, M::CastleStone);
        for x in (-122..=122).step_by(22) {
            self.window(x, 2, -36, -24, M::Marble);
        }
        // The keep.
        self.br(-66, -112, 66, -1, M::CastleStone);
        for x in [-66, -44, 44, 66] {
            self.br(x - 3, -112, x + 3, -1, M::Marble);
        }
        self.battlement(-68, 68, -112);
        for cx in [-56, 56] {
            self.tower(cx, 8, -138, -112, 3.0);
        }
        // Great central spire with the crest burning on it.
        self.tower(0, 19, -178, -112, 3.2);
        self.br(-9, -168, 9, -140, M::Slate);
        for (j, row) in CREST.iter().enumerate() {
            for (i, ch) in row.bytes().enumerate() {
                if ch == b'#' {
                    let (px, py) = (-9 + i as i32 * 2, -167 + j as i32 * 2);
                    self.br(px, py, px + 1, py + 1, M::Neon);
                }
            }
        }
        self.fr(-19, -114, 19, -112, M::CastleStone);

        // Rose window over the hall.
        for y in -106..=-84 {
            for x in -11..=11 {
                let d = ((x * x + (y + 95) * (y + 95)) as f32).sqrt();
                if d < 11.5 {
                    let spoke = x == 0 || y == -95 || x == y + 95 || x == -(y + 95);
                    self.b(x, y, if d > 9.8 || (spoke && d > 3.0) { M::Gilt } else if d < 3.0 { M::Neon } else { M::Pane });
                }
            }
        }

        // Gate passage at street level.
        for cx in [-46, 0, 46] {
            self.arch(cx, 15, -24, -1, M::Marble);
            self.arch(cx, 13, -22, -1, M::Obsidian);
            self.br(cx - 9, -12, cx - 8, -9, M::Lamp);
            self.br(cx + 8, -12, cx + 9, -9, M::Lamp);
        }

        // The throne room: solid floor, ceiling and end walls with doorways.
        self.br(-62, -76, 62, -41, M::CastleStone);
        self.fr(-136, -40, 136, -37, M::CastleStone);
        self.fr(-136, -40, 136, -40, M::Marble);
        self.fr(-66, -80, 66, -77, M::CastleStone);
        for s in [-1, 1] {
            let x = s * 64;
            self.fr(x - 2, -77, x + 2, -57, M::CastleStone);
            self.br(x - 2, -56, x + 2, -41, M::Obsidian);
            // Balustrades out on the balconies.
            for x in (68..=134).step_by(4) {
                self.br(s * x, -45, s * x, -41, M::Marble);
            }
            for x in 68..=136 {
                self.b(s * x, -46, M::Marble);
            }
            self.br(s * 136 - 1, -52, s * 136 + 1, -41, M::Marble);
            self.br(s * 136 - 1, -55, s * 136 + 1, -53, M::Lamp);
        }
        for x in [-54, -14, 6, 26, 56] {
            self.window(x, 3, -70, -50, M::Gilt);
        }
        for x in [-44, -24, -4, 16, 36] {
            self.br(x - 1, -76, x + 1, -41, M::Marble);
            self.br(x - 2, -76, x + 2, -74, M::Gilt);
            self.br(x - 2, -42, x + 2, -41, M::Gilt);
            self.br(x, -58, x, -56, M::Lamp);
        }
        // The dais and the throne.
        for k in 0..3 {
            self.fr(-46 + k * 2, -41 - k, -22 - k * 2, -41 - k, M::Marble);
        }
        self.br(-43, -76, -25, -44, M::Obsidian);
        for x in [-40, -28] {
            self.banner(x, 2, -75, -48);
        }
        self.br(-39, -60, -29, -44, M::Steel);
        for (dx, t) in [(-5i32, 8), (-3, 12), (0, 16), (3, 12), (5, 8)] {
            for k in 0..t {
                self.b(-34 + dx + if k > t / 2 { dx.signum() } else { 0 }, -60 - k, if k + 2 > t { M::Gilt } else { M::Steel });
            }
        }
        self.br(-37, -58, -31, -47, M::Banner);
        self.br(-38, -60, -38, -44, M::Neon);
        self.br(-30, -60, -30, -44, M::Neon);
        self.br(-40, -49, -38, -44, M::Gilt);
        self.br(-30, -49, -28, -44, M::Gilt);
        // Carpet out to the balcony.
        self.fr(-21, -40, 118, -40, M::Banner);

        for x in [-104, 104] {
            self.banner(x, 7, -100, -60);
        }
        for x in [-23, 23] {
            self.banner(x, 6, -35, -4);
        }
        // Lifts.
        for (x, y) in [(38, 0), (44, -40), (52, 72), (0, -118)] {
            self.br(x - 5, y - 17, x + 5, y - 1, M::Gilt);
            self.br(x - 4, y - 16, x + 4, y - 1, M::Steel);
            self.br(x, y - 16, x, y - 1, M::Obsidian);
            self.br(x - 1, y - 19, x + 1, y - 18, M::Neon);
        }
        self.fr(-20, -118, 20, -116, M::Marble);

        // The laboratory below.
        self.fr(-92, 18, 92, 80, M::Steel);
        self.fr(-88, 22, 88, 71, M::Empty);
        self.br(-88, 22, 88, 71, M::Steel);
        self.br(-88, 27, 88, 27, M::Neon);
        self.br(-88, 66, 88, 66, M::Neon);
        for x in (-84..=84).step_by(12) {
            self.br(x, 22, x + 1, 71, M::CastleStone);
            self.br(x + 5, 23, x + 7, 23, M::Lamp);
        }
        // Specimen tanks of glowing acid behind real glass.
        for x in [-76, -58, -40] {
            self.fr(x - 6, 44, x + 6, 71, M::Steel);
            self.fr(x - 5, 47, x + 5, 68, M::Glass);
            self.fr(x - 4, 47, x + 4, 67, M::Empty);
            self.fr(x - 4, 50, x + 4, 67, M::Acid);
        }
        // The time platform.
        self.fr(-15, 72, 15, 73, M::Neon);
        self.br(-15, 24, 15, 24, M::Gilt);
        for k in 0..5 {
            self.br(-13 + k, 34 + k * 7, -13 + k, 40 + k * 7, M::Neon);
            self.br(13 - k, 34 + k * 7, 13 - k, 40 + k * 7, M::Neon);
        }
        // Screens and consoles.
        for x in [28, 68] {
            self.br(x - 8, 38, x + 8, 52, M::Obsidian);
            self.br(x - 7, 39, x + 7, 51, M::Pane);
            for k in 0..5 {
                let w = 3 + self.h(x, k) % 10;
                self.br(x - 6, 41 + k * 2, x - 6 + w, 41 + k * 2, M::Neon);
            }
            self.br(x - 9, 63, x + 9, 71, M::CastleStone);
            self.br(x - 8, 61, x + 8, 62, M::Neon);
        }
    }

    fn square(&mut self) {
        // Statue of the sovereign, four cells to a pixel.
        let cx = STATUE;
        self.br(cx - 24, -5, cx + 24, -1, M::Marble);
        self.br(cx - 18, -22, cx + 18, -6, M::Marble);
        self.br(cx - 20, -24, cx + 20, -22, M::Gilt);
        self.br(cx - 9, -17, cx + 9, -11, M::Obsidian);
        for k in 0..4 {
            self.br(cx - 7 + k * 4, -15, cx - 5 + k * 4, -13, M::Gilt);
        }
        for (j, row) in STATUE_ART.iter().enumerate() {
            for (i, ch) in row.bytes().enumerate() {
                let m = match ch {
                    b'#' => M::Marble,
                    b'o' => M::Gilt,
                    b'e' => M::Neon,
                    _ if (2..=5).contains(&j) && (3..=7).contains(&i) => M::Steel,
                    _ => continue,
                };
                let (px, py) = (cx - 22 + i as i32 * 4, -92 + j as i32 * 4);
                self.br(px, py, px + 3, py + 3, m);
            }
        }
        // Market stalls and flags.
        for (k, x) in [176, 200, 312, 338].iter().enumerate() {
            for ax in x - 9..=x + 9 {
                self.br(ax, -17, ax, -14, if ax.div_euclid(3) % 2 == 0 { if k % 2 == 0 { M::Banner } else { M::RoofTile } } else { M::Plaster });
            }
            self.br(x - 8, -13, x - 8, -1, M::Wood);
            self.br(x + 8, -13, x + 8, -1, M::Wood);
            self.br(x - 8, -6, x + 8, -1, M::Wood);
            for ax in x - 7..=x + 7 {
                self.b(ax, -7, [M::Flower, M::Gilt, M::Blossom, M::Plant][(ax.div_euclid(3) + k as i32).rem_euclid(4) as usize]);
            }
        }
        for x in [158, 222, 302, 356] {
            self.br(x, -52, x, -1, M::Steel);
            self.br(x - 1, -54, x + 1, -53, M::Gilt);
            self.br(x + 1, -51, x + 13, -50, M::Gilt);
            self.banner(x + 7, 5, -49, -26);
        }
        // The clock tower.
        let c = 380;
        self.br(c - 13, -118, c + 13, -1, M::CastleStone);
        for y in [-96, -62, -34] {
            self.br(c - 14, y, c + 14, y + 1, M::Marble);
        }
        for dy in -10i32..=10 {
            for dx in -10i32..=10 {
                let d = ((dx * dx + dy * dy) as f32).sqrt();
                if d < 10.5 {
                    let hand = (dx == 0 && (-7..=0).contains(&dy)) || (dy == 0 && (0..=5).contains(&dx));
                    self.b(c + dx, -82 + dy, if d > 9.0 { M::Gilt } else if hand { M::Obsidian } else { M::Lamp });
                }
            }
        }
        self.window(c, 3, -116, -102, M::Marble);
        self.window(c, 3, -56, -40, M::Marble);
        self.arch(c, 7, -20, -1, M::Obsidian);
        self.battlement(c - 13, c + 13, -119);
        self.cone(c, 14, -120, 2.4, M::Slate);
    }

    fn west(&mut self) {
        // Barracks.
        self.br(-318, -44, -166, -1, M::CastleStone);
        self.battlement(-318, -166, -46);
        for x in (-306..-170).step_by(17) {
            self.window(x, 2, -38, -30, M::Steel);
            self.arch(x, 5, -17, -1, M::Obsidian);
            self.br(x - 1, -22, x + 1, -20, M::Lamp);
        }
        for x in [-318, -242, -166] {
            self.tower(x, 9, -76, -1, 1.9);
        }
        self.banner(-280, 6, -44, -20);
        self.banner(-204, 6, -44, -20);
        // Parade ground: flags and target dummies.
        for x in [-410, -376, -342] {
            self.br(x, -40, x, -1, M::Steel);
            self.banner(x + 6, 5, -39, -20);
        }
        for x in [-396, -388] {
            self.br(x, -9, x, -1, M::Wood);
            self.br(x - 2, -8, x + 2, -5, M::Plaster);
        }
        // The foundry: brick halls, a saw-tooth roof, stacks and a crucible of real lava.
        self.br(-656, -52, -430, -1, M::Brick);
        for x in (-656..=-430).step_by(20) {
            self.br(x, -52, x + 2, -1, M::Steel);
            if x < -440 {
                self.br(x + 5, -44, x + 17, -26, M::Steel);
                self.br(x + 6, -43, x + 16, -27, M::Pane);
                self.br(x + 11, -43, x + 11, -27, M::Steel);
            }
        }
        for t in 0..11 {
            let x = -656 + t * 21;
            for k in 0..=16 {
                self.fr(x, -53 - k, x + (16 - k) * 21 / 16, -53 - k, if k < 2 { M::Steel } else { M::Slate });
            }
        }
        for x in [-632, -590, -470] {
            self.chimney(x, -128, -56, 4, M::Brick);
            self.fr(x - 5, -112, x + 5, -111, M::Steel);
            self.fr(x - 5, -84, x + 5, -83, M::Steel);
        }
        self.fr(-572, -30, -508, -28, M::Steel);
        self.fr(-572, -44, -570, -31, M::Steel);
        self.fr(-510, -44, -508, -31, M::Steel);
        self.fr(-569, -40, -511, -31, M::Lava);
        self.br(-566, -27, -564, -1, M::Steel);
        self.br(-516, -27, -514, -1, M::Steel);
        // Half-built machines on the line.
        for x in (-560..-520).step_by(13) {
            self.br(x, -14, x + 6, -1, M::Steel);
            self.br(x + 1, -12, x + 5, -10, M::Obsidian);
            self.b(x + 2, -11, M::Neon);
            self.b(x + 4, -11, M::Neon);
            self.br(x + 2, -7, x + 4, -5, M::Neon);
        }
        // The lower town, then a windmill among wheat.
        let mut x = -1010;
        let mut k = 40;
        while x < -700 {
            let w = 26 + self.h(k, 0) % 14;
            if !(-880..=-800).contains(&(x + w / 2)) {
                self.house(x, w, 1 + self.h(k, 6) % 2, k);
            }
            x += w + 10 + self.h(k, 7) % 8;
            k += 1;
        }
        let c = -840;
        for y in -46..0 {
            let r = 8 + (y + 46) / 9;
            self.br(c - r, y, c + r, y, M::Plaster);
        }
        self.cone(c, 11, -47, 1.0, M::RoofTile);
        self.window(c, 2, -34, -28, M::Wood);
        self.br(c - 2, -9, c + 2, -1, M::Wood);
        for x in -882..-798 {
            if (x - c).abs() > 15 {
                for y in 1..=3 + self.h(x, 1) % 4 {
                    self.b(x, -y, if y > 4 { M::Gilt } else { M::Plant });
                }
            }
        }
    }

    fn east(&mut self) {
        let mut x = 408;
        let mut k = 0;
        while x < 622 {
            let w = 26 + self.h(k, 0) % 16;
            let s = 2 + self.h(k, 6) % 3;
            self.house(x, w, s, k);
            x += w + 7;
            k += 1;
        }
        for (x, w, h, style) in [(662, 40, 128, 1), (712, 34, 176, 2), (756, 44, 104, 0), (810, 38, 206, 2), (858, 46, 146, 1), (914, 34, 116, 0)] {
            self.skyscraper(x, w, h, style);
        }
        // The elevated tram.
        let (a, b, y) = TRAM;
        self.fr(a, y, b, y + 1, M::Steel);
        self.br(a, y + 2, b, y + 2, M::Neon);
        for x in (a..=b).step_by(46) {
            self.br(x, y + 2, x + 2, -1, M::Steel);
        }
        // The reactor.
        let c = 996;
        for dy in -34..=0i32 {
            let r = ((34 * 34 - dy * dy) as f32).sqrt() as i32;
            self.br(c - r, dy - 1, c + r, dy - 1, M::Steel);
            for t in 0..2 {
                if dy < -14 {
                    self.f(c - r + t, dy - 1, M::Steel);
                    self.f(c + r - t, dy - 1, M::Steel);
                }
            }
            let r2 = ((400 - (dy + 16) * (dy + 16)).max(0) as f32).sqrt() as i32 / 2;
            if r2 > 0 {
                self.br(c - r2, dy - 1, c + r2, dy - 1, if r2 > 7 { M::Neon } else { M::Pane });
            }
        }
        self.fr(c - 3, -37, c + 3, -35, M::Steel);
        for s in [-1, 1] {
            self.br(c + s * 26 - 1, -62, c + s * 26 + 1, -1, M::Steel);
            self.br(c + s * 26 - 2, -66, c + s * 26 + 2, -62, M::Neon);
        }
    }

    fn walls(&mut self) {
        for x in [WEST, EAST] {
            self.br(x - 24, -58, x + 24, -1, M::CastleStone);
            self.fr(x - 24, -58, x + 24, -30, M::CastleStone);
            self.battlement(x - 24, x + 24, -60);
            self.arch(x, 14, -27, -1, M::Obsidian);
            self.br(x - 20, -14, x - 19, -11, M::Lamp);
            self.br(x + 19, -14, x + 20, -11, M::Lamp);
            for s in [-1, 1] {
                self.fr(x + s * 17 - 3, -70, x + s * 17 + 3, -63, M::Steel);
                self.fr(x + s * 17 - 1, -73, x + s * 17 + 1, -71, M::Neon);
            }
        }
    }

    fn build(&mut self) {
        // Clear the air, then lay the street: cobbles over packed stone.
        for x in X0..X1 {
            if level(x) >= 1.0 {
                self.fr(x, Y0, x, -1, M::Empty);
                self.fr(x, 0, x, 2, M::Cobble);
                self.fr(x, 3, x, 13, M::CastleStone);
            }
        }
        for x in (WEST + 40..EAST - 30).step_by(38) {
            if !(-150..=150).contains(&x) && !(-660..=-425).contains(&x) && !(-885..=-795).contains(&x) {
                self.lamp(x);
            }
        }
        self.west();
        self.east();
        self.square();
        self.citadel();
        self.walls();
    }
}

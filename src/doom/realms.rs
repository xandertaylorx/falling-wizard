//! The realms beyond Morvenia: what they look like, who holds them, and how Doom
//! tears his way between them.

use super::*;
use crate::creatures::mul;
use crate::noise::{fbm, hash3, value_noise};
use crate::planets::{Flora, Kind, Planet};
use crate::render::lerp3;

pub struct Realm {
    pub name: &'static str,
    pub line: &'static str,
    /// The colour of its magic.
    pub col: Rgb,
    /// Its warriors' armour: dark, middle, light.
    pub hide: [Rgb; 3],
    pub champion: &'static str,
    taunt: &'static str,
}

pub static REALMS: [Realm; 6] = [
    Realm { name: "MORVENIA", line: "HOME. THE THRONE WAITS.", col: GREEN, hide: [[54, 60, 72], [104, 112, 124], [158, 168, 178]], champion: "", taunt: "" },
    Realm { name: "THE ASHEN HELL", line: "WHERE THE DAMNED BURN AND ANSWER TO NO ONE. YET.", col: [255, 120, 40], hide: [[48, 16, 16], [106, 34, 26], [178, 74, 40]], champion: "MALGRATH, LORD OF EMBERS", taunt: "THIS IS MY HELL!" },
    Realm { name: "THE FROZEN CROWN", line: "A KINGDOM OF ICE THAT HAS NEVER KNELT.", col: [130, 210, 255], hide: [[40, 58, 88], [96, 130, 170], [196, 222, 240]], champion: "HRIMVALD, THE COLD KING", taunt: "YOU WILL FREEZE HERE" },
    Realm { name: "THE DROWNED GARDEN", line: "EVERYTHING GROWS. EVERYTHING IS HUNGRY.", col: [240, 120, 200], hide: [[30, 48, 34], [66, 104, 58], [150, 170, 84]], champion: "MOTHER THORN", taunt: "FEED THE ROOTS" },
    Realm { name: "THE BROKEN EARTH", line: "TWO WORLDS COLLIDED. THIS IS WHAT WAS LEFT.", col: [110, 170, 255], hide: [[44, 42, 50], [104, 96, 92], [186, 170, 146]], champion: "THE LAST DEFENDER", taunt: "NOT THIS WORLD TOO" },
    Realm { name: "THE NULL", line: "THE SPACE BETWEEN. SOMETHING HERE IS AWAKE.", col: [190, 110, 255], hide: [[30, 18, 52], [78, 48, 124], [164, 130, 220]], champion: "THE WATCHER BELOW", taunt: "WE SEE YOU, LITTLE KING" },
];

/// Galaxy row where the realms live, far from any planet the wizard can reach.
const GATE: i32 = 9000;
/// Where each realm's temple stands.
const TEMPLE: i32 = 300;

pub fn index(p: &Planet) -> usize {
    at_cell(p.gx, p.gy).unwrap_or(0)
}

/// A realm by the start of any word in its name, or by number (1 is Morvenia).
pub fn find(s: &str) -> Option<usize> {
    if let Ok(n) = s.parse::<usize>() {
        return (1..=REALMS.len()).contains(&n).then(|| n - 1);
    }
    let s = s.to_uppercase();
    if s.len() < 3 {
        return None;
    }
    REALMS.iter().position(|r| r.name.split(' ').any(|w| w != "THE" && w.starts_with(&s)))
}

/// The realm at a galaxy cell, if it is one.
pub fn at_cell(gx: i32, gy: i32) -> Option<usize> {
    (gy == GATE && (GATE + 1..GATE + 6).contains(&gx)).then(|| (gx - GATE) as usize)
}

pub fn planet(i: usize) -> Planet {
    let mut p = Planet::earth();
    if i == 0 {
        return p;
    }
    p.gx = GATE + i as i32;
    p.gy = GATE;
    p.name = REALMS[i].name.into();
    p.sea_level = 26;
    match i {
        1 => {
            (p.kind, p.top, p.soil, p.rock, p.sea, p.flora) = (Kind::Lava, M::Basalt, M::Basalt, M::Basalt, Some(M::Lava), Flora::None);
            (p.sky_top, p.sky_horizon, p.tint, p.hue, p.weather) = ([46, 10, 16], [196, 74, 34], [0.95, 0.62, 0.58], 0.04, false);
            p.peaks = 1.5;
        }
        2 => {
            (p.kind, p.top, p.soil, p.rock, p.flora) = (Kind::Ice, M::Snow, M::Ice, M::Stone, Flora::Pines);
            (p.sky_top, p.sky_horizon, p.tint, p.hue) = ([36, 62, 112], [150, 196, 224], [0.8, 0.95, 1.2], 0.55);
            p.peaks = 1.7;
        }
        3 => {
            (p.kind, p.top, p.flora) = (Kind::Jungle, M::AlienGrass, Flora::Shrooms);
            (p.sky_top, p.sky_horizon, p.tint, p.hue) = ([44, 92, 112], [236, 176, 186], [0.85, 1.1, 0.95], 0.9);
        }
        4 => {
            (p.kind, p.top, p.soil, p.rock, p.sea, p.flora) = (Kind::Dune, M::Ash, M::Rubble, M::Stone, None, Flora::None);
            (p.sky_top, p.sky_horizon, p.tint, p.hue, p.weather) = ([42, 44, 70], [206, 150, 120], [1.0, 0.92, 0.88], 0.6, false);
        }
        _ => {
            (p.kind, p.top, p.soil, p.rock, p.sea, p.flora) = (Kind::Crystal, M::MoonRock, M::MoonRock, M::MoonRock, None, Flora::Crystals);
            (p.sky_top, p.sky_horizon, p.tint, p.hue, p.weather) = ([14, 6, 34], [92, 44, 140], [0.72, 0.6, 1.1], 0.77, false);
            p.gravity = 0.7;
        }
    }
    p
}

/// How level the ground is at x: every realm has a field to fight on.
pub fn level(x: i32) -> f32 {
    (1.0 - (x.abs() as f32 - 380.0) / 90.0).clamp(0.0, 1.0)
}

/// Ruins standing on the field: (solid cell, backdrop cell).
pub fn structure(realm: usize, x: i32, y: i32) -> (M, M) {
    let u = -y - 1;
    if u < 0 || x.abs() > 370 {
        return (M::Empty, M::Empty);
    }
    let rock = [M::Marble, M::Basalt, M::Ice, M::CastleStone, M::Brick, M::Crystal][realm];
    // The temple where the realm keeps its heart: broad steps and a ringed gate.
    let d = (x - TEMPLE).abs();
    if d < 48 && u < ((48 - d) / 5) * 2 {
        return (if realm == 5 { M::MoonRock } else { rock }, M::Empty);
    }
    if d <= 24 {
        let ring = ((d * d + (u - 52) * (u - 52)) as f32).sqrt();
        if (18.0..24.0).contains(&ring) {
            return (M::Empty, if (ring - 21.0).abs() < 1.0 { M::Gilt } else { rock });
        }
        if d > 17 && u < 52 {
            return (M::Empty, rock);
        }
    }
    if d < 60 {
        return (M::Empty, M::Empty);
    }
    let n = |a: i32, k: u32| hash3(a, realm as i32, 400 + k);
    let back = match realm {
        1 => {
            // The ribs of something that died here.
            let c = x.div_euclid(150) * 150 + 75;
            let (dx, h) = ((x - c).abs() as f32, u as f32);
            let near = |lift: f32| {
                let k = (h + lift) / 78.0;
                k < 1.0 && (dx - 34.0 * (1.0 - k * k).max(0.0).sqrt()).abs() < 2.6 - k * 1.4
            };
            if near(0.0) || (dx - 48.0 * (1.0 - (h / 56.0).powi(2)).max(0.0).sqrt()).abs() < 1.8 && u < 56 { M::Bone } else { M::Empty }
        }
        2 => {
            let g = x.div_euclid(44);
            let (h, c) = (24 + (n(g, 0) % 74) as i32, g * 44 + 8 + (n(g, 1) % 28) as i32);
            let half = (h - u) as f32 * 0.13;
            if u < h && ((x - c).abs() as f32) < half { if (x - c) > 0 { M::Ice } else { M::Crystal } } else { M::Empty }
        }
        3 => {
            let g = x.div_euclid(120);
            let c = g * 120 + 40 + (n(g, 0) % 40) as i32 + ((u as f32 * 0.07).sin() * 5.0) as i32;
            let (dx, top) = ((x - c) as f32, 78.0 + (n(g, 1) % 30) as f32);
            let crown = (dx / 46.0).powi(2) + ((u as f32 - top) / 20.0).powi(2) + value_noise(x as f32 * 0.16, u as f32 * 0.16, 41) * 0.7;
            if crown < 1.15 {
                M::Blossom
            } else if dx.abs() < 4.0 + (14.0 - u as f32).max(0.0) * 0.6 && (u as f32) < top {
                M::Wood
            } else {
                M::Empty
            }
        }
        4 => {
            // A city, once.
            let g = x.div_euclid(58);
            let lean = if n(g, 2) % 3 == 0 { u / 7 } else { 0 };
            let lx = x - g * 58 - 7 - lean;
            let h = 34 + (n(g, 0) % 96) as i32 - (hash3(x.div_euclid(4), g, 9) % 16) as i32;
            let bite = value_noise(x as f32 * 0.07, u as f32 * 0.07, 77) > 0.74;
            if !(0..42).contains(&lx) || u >= h || bite {
                M::Empty
            } else if lx % 10 == 0 || u % 11 == 0 || lx == 41 {
                M::Steel
            } else if u % 11 > 3 && lx % 10 > 2 {
                M::Pane
            } else {
                M::Brick
            }
        }
        _ => {
            // Rings of cold light, and stones that never learned to fall.
            for k in 0..5 {
                let (c, h, r) = (k * 140 - 330, 62 + (n(k, 0) % 40) as i32, 22 + (n(k, 1) % 30) as i32);
                let q = (((x - c).pow(2) + (u - h).pow(2)) as f32).sqrt() - r as f32;
                if q.abs() < 1.1 {
                    return (M::Empty, M::Rune);
                }
                if c.abs() > 60 && (x - c).abs() < 15 && u > h - 6 - (15 - (x - c).abs()) / 3 && u < h - 3 {
                    return (M::MoonRock, M::Empty);
                }
            }
            M::Empty
        }
    };
    // Broken columns between them.
    if back == M::Empty {
        let g = x.div_euclid(47);
        let (dx, h) = ((x - g * 47 - 23).abs(), 10 + (n(g, 5) % 38) as i32 - (hash3(x, g, 6) % 4) as i32);
        if u < h && (dx <= 3 || dx <= 5 && u < 3) {
            return (M::Empty, rock);
        }
    }
    (M::Empty, back)
}

/// What hangs in each realm's sky. `dx`, `dy` are in radii. Returns colour and opacity.
pub fn loom(realm: usize, dx: f32, dy: f32, time: f32) -> Option<(Rgb, f32)> {
    let d = dx.hypot(dy);
    if d > 1.7 {
        return None;
    }
    let a = dy.atan2(dx);
    let lit = (0.75 - (dx + dy) * 0.35).clamp(0.25, 1.1);
    match realm {
        // A dead sun, still burning at the edge.
        1 => {
            let lick = value_noise(a * 3.0 + 20.0, time * 0.8 - d * 3.0, 12);
            if d < 0.82 {
                Some(([10, 2, 4], 1.0))
            } else if d < 0.93 {
                Some(([255, 214, 130], 1.0))
            } else {
                Some(([255, 96, 24], ((1.0 - (d - 0.93) / 0.7) * (0.35 + lick * 0.8)).clamp(0.0, 0.9)))
            }
        }
        // A shattered moon.
        2 => {
            let split = (dx * 0.8 + dy + value_noise(dx * 5.0, dy * 5.0, 5) * 0.4 - 0.1).abs() < 0.07;
            let far = if dx * 0.8 + dy > 0.1 { 0.12 } else { 0.0 };
            if (dx - far).hypot(dy - far) < 0.85 && !split {
                Some((mul([206, 226, 242], lit * if value_noise(dx * 4.0, dy * 4.0, 8) > 0.6 { 0.82 } else { 1.0 }), 0.92))
            } else if (dy - dx * 0.25).abs() < 0.05 && hash3((dx * 40.0) as i32, (dy * 40.0) as i32, 4) % 3 == 0 {
                Some(([220, 236, 250], 0.8))
            } else {
                None
            }
        }
        // A ringed giant in blossom pink.
        3 => {
            let ring = (dx * dx * 0.36 + (dy + dx * 0.22).powi(2) * 9.0).sqrt();
            if d < 0.8 && !(ring > 0.72 && ring < 0.95 && dy + dx * 0.22 > 0.0) {
                let band = ((dy * 9.0 + value_noise(dx * 2.0, dy * 6.0, 4) * 2.0).sin() * 0.5 + 0.5) * 0.5;
                Some((mul(lerp3([236, 142, 170], [255, 214, 190], band * 2.0), lit), 0.85))
            } else if ring > 0.72 && ring < 0.95 {
                Some(([255, 226, 220], 0.7))
            } else {
                None
            }
        }
        // The other Earth, far too close, coming apart.
        4 => {
            if d < 1.0 {
                let land = value_noise(dx * 3.0 + 7.0, dy * 3.0, 15) > 0.54;
                let crack = (fbm(dx * 3.2, dy * 3.2, 3, 61) - 0.5).abs() < 0.022;
                let base = if land { [84, 128, 74] } else { [42, 88, 158] };
                let cloud = value_noise(dx * 3.0 + time * 0.02, dy * 8.0, 19) > 0.66;
                Some(if crack { ([255, 172, 84], 1.0) } else { (mul(if cloud { [226, 230, 236] } else { base }, lit), 0.95) })
            } else if d < 1.12 {
                Some(([140, 190, 255], (1.12 - d) * 5.0))
            } else {
                None
            }
        }
        // An eye.
        5 => {
            let blink = if (time * 0.11).fract() > 0.97 { 0.08 } else { 0.62 };
            let lid = (1.0 - (dx / 1.5).powi(2)).max(0.0) * blink;
            if dy.abs() > lid {
                return if dy.abs() < lid + 0.07 { Some(([210, 130, 255], 0.8)) } else { None };
            }
            let look = ((time * 0.3).sin() * 0.25, 0.0);
            let r = (dx - look.0).hypot(dy - look.1);
            Some(if (dx - look.0).abs() < 0.07 * (1.0 - r).max(0.0) + 0.02 && r < 0.5 {
                ([4, 0, 10], 1.0)
            } else if r < 0.52 {
                (lerp3([150, 255, 190], [96, 30, 170], r / 0.52 + (value_noise((dy.atan2(dx - look.0)) * 6.0, r * 2.0, 3) - 0.5) * 0.5), 1.0)
            } else {
                ([36, 16, 60], 0.9)
            })
        }
        _ => None,
    }
}

/// Size of the thing in the sky, in cells.
pub fn loom_size(realm: usize) -> f32 {
    [0.0, 34.0, 27.0, 32.0, 66.0, 44.0][realm]
}

/// A glimpse of a realm, for looking at through a tear. `u`, `v` run from -1 to 1.
pub fn vista(realm: usize, u: f32, v: f32, time: f32) -> Rgb {
    let p = [([34, 62, 76], [168, 178, 142], [52, 60, 66]), ([46, 10, 16], [206, 80, 34], [40, 18, 20]), ([36, 62, 112], [160, 204, 230], [206, 224, 238]), ([44, 92, 112], [240, 180, 190], [58, 116, 74]), ([42, 44, 70], [206, 150, 120], [88, 78, 78]), ([14, 6, 34], [110, 52, 160], [54, 38, 84])][realm];
    let mut c = lerp3(p.0, p.1, (v + 1.0) * 0.62);
    if let Some((l, a)) = loom(realm, (u - 0.2) / 0.42, (v + 0.32) / 0.42, time) {
        c = lerp3(c, l, a);
    }
    let ridge = |k: f32, s: u32| 1.0 - (value_noise(u * k + 9.0, 1.0, s) * 2.0 - 1.0).abs();
    if v > 0.42 - ridge(3.2, 7 + realm as u32) * 0.5 {
        c = lerp3(c, mul(p.2, 0.75), 0.6);
    }
    if realm == 0 {
        // The citadel on its rock.
        for (x, w, h) in [(-0.05, 0.2, 0.42), (-0.3, 0.07, 0.62), (0.2, 0.07, 0.62), (-0.05, 0.05, 0.95)] {
            let roof = (0.62 - h - v).max(0.0) * 0.4;
            if (u - x as f32).abs() < w - roof && v > 0.62 - h - w * 1.6 {
                let lamp = hash3((u * 34.0) as i32, (v * 26.0) as i32, 3) % 5 == 0;
                c = if lamp { [255, 206, 120] } else { [44, 48, 66] };
            }
        }
    }
    let ground = 0.6 - ridge(5.0, 21) * 0.1;
    if v > ground {
        c = mul(p.2, 1.0 - (v - ground) * 0.9);
        if realm == 1 && value_noise(u * 6.0, v * 14.0 - time * 0.3, 3) > 0.66 {
            c = [255, 130, 36];
        }
    }
    c
}

/// A ragged opening in the world, black at the lips and green where it burns.
pub fn draw_tear(cv: &mut Canvas, x: f32, y: f32, hw: f32, hh: f32, to: usize, time: f32) {
    let (ex, ey) = ((hw * 1.9) as i32 + 5, (hh * 1.2) as i32 + 3);
    let flat = hw > hh;
    let scale = hw.max(hh);
    for dy in -ey..=ey {
        for dx in -ex..=ex {
            let (fx, fy) = (dx as f32, dy as f32);
            let (along, across, long, wide) = if flat { (fx, fy, hw, hh) } else { (fy, fx, hh, hw) };
            let v = (along / long).abs();
            let fray = (value_noise(along * 0.22, time * 2.6 + across.signum() * 9.0, 31) - 0.5) * 0.7 + (value_noise(along * 0.7, time * 6.0, 32) - 0.5) * 0.3;
            let w = wide * (1.0 - v.powf(2.2)).max(0.0) * (1.0 + fray);
            let d = across.abs() - w;
            let (px, py) = ((x + fx) as i32, (y + fy) as i32);
            if v > 1.0 {
                continue;
            }
            if d < -2.2 {
                cv.put(px, py, vista(to, fx / scale * 1.25, fy / scale * 1.05, time));
            } else if d < -0.8 {
                cv.put(px, py, [4, 12, 8]);
            } else if d < 0.9 {
                cv.put(px, py, if fray > 0.1 { [236, 255, 242] } else { [104, 255, 158] });
            } else if d < 7.0 {
                let smoke = value_noise(fx * 0.3 + time * 1.5, fy * 0.2 - time * 3.0, 33);
                let k = 1.0 - d / 7.0;
                cv.blend(px, py, if smoke > 0.5 { [8, 40, 22] } else { [70, 220, 120] }, k * k * smoke * 1.1);
            }
        }
    }
}

pub struct Tear {
    pub x: f32,
    pub y: f32,
    pub to: usize,
    pub t: f32,
}

/// How long Doom needs to pull it open, and how long it holds.
const OPENING: f32 = 1.5;
const HOLDS: f32 = 16.0;

impl Tear {
    fn size(&self) -> (f32, f32) {
        let ease = |k: f32| {
            let k = k.clamp(0.0, 1.0);
            k * k * (3.0 - 2.0 * k)
        };
        let shut = ease((HOLDS - self.t) / 0.5);
        (0.5 + 11.5 * ease((self.t - 0.6) / 0.8) * shut, 25.0 * ease(self.t / 0.45) * shut.max(0.05))
    }
}

/// The passage between realms.
pub struct Cross {
    pub to: usize,
    pub t: f32,
}

pub const CROSSING: f32 = 5.0;

struct Heart {
    x: f32,
    y: f32,
    t: f32,
}

#[derive(Default)]
pub struct Journey {
    pub here: usize,
    /// One bit for each realm whose heart you've taken.
    pub conquered: u8,
    pub menu: bool,
    pub tear: Option<Tear>,
    pub cross: Option<Cross>,
    /// Defenders still to beat before the champion shows himself.
    pub left: i32,
    pub total: i32,
    pause: f32,
    heart: Option<Heart>,
    retinue: Vec<Folk>,
}

impl Journey {
    pub fn hearts(&self) -> u32 {
        self.conquered.count_ones()
    }
    pub fn taken(&self, i: usize) -> bool {
        self.conquered >> i & 1 == 1
    }
    /// Set the defenders for a fresh arrival.
    pub fn begin(&mut self, i: usize) {
        self.here = i;
        self.total = 10 + self.hearts() as i32 * 3;
        self.left = self.total;
        self.pause = 2.5;
        self.heart = None;
        self.tear = None;
        self.cross = None;
    }
}

impl Reign {
    pub fn choose_realm(&mut self, g: &mut Game, i: usize) {
        if i >= REALMS.len() {
            return;
        }
        if i == self.journey.here {
            g.toast("YOU ALREADY STAND THERE", PALE);
            return;
        }
        self.journey.menu = false;
        self.sitting = false;
        self.petition = None;
        self.speech = 0.0;
        let c = g.player.center();
        let f = g.player.facing;
        self.journey.tear = Some(Tear { x: c.0 + f * 25.0, y: g.player.y + g.player.h - 20.0, to: i, t: 0.0 });
        self.strike_pose(Pose::Tear, OPENING);
        self.sigil((c.0, g.player.y + g.player.h - 1.0), 26.0, (0.0, 1.0), GREEN, OPENING + 0.6);
        self.speak(if i == 0 { "HOME." } else { "OPEN." });
        g.sounds.push(Sfx::Thunder);
        g.sounds.push(Sfx::Whoosh);
    }

    /// True while Doom's hands are busy pulling the world apart.
    pub fn opening(&self) -> bool {
        self.journey.tear.as_ref().is_some_and(|t| t.t < OPENING)
    }

    pub(super) fn step_tear(&mut self, g: &mut Game, dt: f32) {
        let Some(mut tear) = self.journey.tear.take() else { return };
        let before = tear.t;
        tear.t += dt;
        let (hw, hh) = tear.size();
        let c = g.player.center();
        if tear.t < OPENING {
            // The air strains, stone lifts, and lightning crawls along the seam.
            g.fx.shake = g.fx.shake.max(1.0 + tear.t * 3.0);
            if self.rng.chance(dt * 26.0) {
                let y = tear.y + self.rng.rangef(-hh, hh);
                let far = (tear.x + self.rng.rangef(-46.0, 46.0), y + self.rng.rangef(-26.0, 26.0));
                self.arc((tear.x, y), far, [130, 255, 180]);
                g.sounds.push(Sfx::Zap);
            }
            for _ in 0..3 {
                let (a, r) = (self.rng.rangef(0.0, std::f32::consts::TAU), self.rng.rangef(30.0, 70.0));
                let (x, y) = (tear.x + a.cos() * r, tear.y + a.sin() * r);
                g.fx.mote(x, y, -a.cos() * r * 2.2, -a.sin() * r * 2.2, 0.42, GREEN, 1.5, 0.0, 0.0);
            }
        }
        if before < 0.6 && tear.t >= 0.6 {
            g.fx.flash = g.fx.flash.max(0.45);
            g.fx.shake = 12.0;
            g.sounds.push(Sfx::Slam);
            g.sounds.push(Sfx::Thunder);
            self.rings.push((tear.x, tear.y, 0.0, 130.0));
            self.scare((tear.x, tear.y), 110.0);
        }
        if tear.t > 0.8 && self.rng.chance(dt * 40.0) {
            let s = self.rng.sign() as f32;
            let y = tear.y + self.rng.rangef(-hh, hh) * 0.8;
            let (vx, vy) = (s * self.rng.rangef(8.0, 34.0), self.rng.rangef(-30.0, 10.0));
            let col = if self.rng.chance(0.4) { REALMS[tear.to].col } else { GREEN };
            g.fx.mote(tear.x + s * hw, y, vx, vy, 0.9, col, 1.3, 0.0, 3.0);
        }
        if tear.t >= OPENING && tear.t < HOLDS - 0.5 {
            if (c.0 - tear.x).abs() < 6.0 && (c.1 - tear.y).abs() < 28.0 {
                // Whoever is sworn to follow, follows.
                let (keep, go): (Vec<Folk>, Vec<Folk>) = std::mem::take(&mut self.folk).into_iter().partition(|f| !f.follow || (f.x - c.0).abs() > 170.0);
                self.folk = keep;
                self.journey.retinue = go;
                self.journey.cross = Some(Cross { to: tear.to, t: 0.0 });
                self.ascend = self.ascend.min(0.01);
                self.pose_t = 0.0;
                g.player.broom = true;
                g.player.facing = 1.0;
                self.cape = [(0.0, 0.0); 11];
                return;
            }
            if g.prompt.is_none() {
                g.prompt = Some(format!("STEP THROUGH TO {}", REALMS[tear.to].name));
            }
        }
        if tear.t < HOLDS {
            self.journey.tear = Some(tear);
        } else {
            g.fx.burst(tear.x, tear.y, 40, 130.0, GREEN);
            g.sounds.push(Sfx::Pop);
        }
    }

    /// While falling between worlds: only the cape moves, in a wind from nowhere.
    pub fn step_cross(&mut self, g: &mut Game, dt: f32) {
        (g.player.vx, g.player.vy) = (330.0, (g.time * 2.0).sin() * 30.0);
        g.time += dt;
        self.move_cape(g, dt);
        if let Some(c) = &mut self.journey.cross {
            c.t += dt;
        }
    }

    /// He comes down out of the sky and the ground knows it.
    pub fn arrive(&mut self, g: &mut Game, i: usize) {
        self.reset();
        self.journey.begin(i);
        self.slamming = true;
        self.calm = 0.0;
        g.player.broom = false;
        (g.player.vx, g.player.vy) = (0.0, 420.0);
        let c = g.player.center();
        for (k, mut f) in std::mem::take(&mut self.journey.retinue).into_iter().enumerate() {
            f.x = c.0 + (k as f32 + 2.0) * 8.0 * if k % 2 == 0 { 1.0 } else { -1.0 };
            f.y = c.1 - 14.0;
            (f.vx, f.vy, f.thrown, f.post) = (0.0, 240.0, 3.0, None);
            f.hp = f.hp.max(f.role.max_hp() * 0.7);
            self.folk.push(f);
        }
        if i != 0 {
            let r = &REALMS[i];
            g.toast(if self.journey.taken(i) { "THIS REALM IS ALREADY YOURS".to_string() } else { "BREAK ITS DEFENDERS. TAKE ITS HEART.".to_string() }, r.col);
        } else {
            self.speak("DOOM HAS RETURNED.");
        }
    }

    /// Who you meet away from home.
    pub(super) fn populate_realm(&mut self, g: &mut Game, dt: f32) {
        let i = self.journey.here;
        let (px, _) = g.player.center();
        self.folk.retain(|f| (f.x - px).abs() < 306.0 && g.world.in_window(f.x as i32, f.y as i32 + 2) && g.world.in_window(f.x as i32, f.y as i32 - 24));
        self.step_heart(g, dt);
        let ground = |g: &Game, x: f32| g.world.surface_at(x as i32) as f32 - 1.0;
        if self.journey.taken(i) {
            // Your garrison holds what you took.
            for x in [-70.0f32, 70.0, 236.0, 364.0] {
                if (x - px).abs() < 290.0 && !self.folk.iter().any(|f| f.post == Some(x)) && self.rng.chance(dt) {
                    let mut f = Folk::new(Role::Bot, x, ground(g, x), self.rng.next_u32());
                    f.post = Some(x);
                    f.rise = f.role.rise_time();
                    self.folk.push(f);
                }
            }
            return;
        }
        if self.slamming || self.journey.heart.is_some() {
            return;
        }
        self.journey.pause -= dt;
        if self.journey.pause > 0.0 {
            return;
        }
        let foes = self.folk.iter().filter(|f| f.role.hostile()).count() as i32;
        if g.options.creatures == 0 {
            self.journey.left = 0;
        }
        if self.journey.left > 0 {
            if foes < self.journey.left.min(7) && self.rng.chance(dt * 2.4) {
                let x = px + self.rng.sign() as f32 * self.rng.rangef(80.0, 220.0);
                self.raise(g, Role::Fiend(i as u8), x);
            }
        } else if !self.folk.iter().any(|f| matches!(f.role, Role::Champion(_))) {
            let side = if px < TEMPLE as f32 { 1.0 } else { -1.0 };
            self.raise(g, Role::Champion(i as u8), px + side * 95.0);
            let r = &REALMS[i];
            if let Some(f) = self.folk.last_mut() {
                f.say = Some((r.taunt, 5.0));
                f.face = -side;
            }
            g.toast(r.champion, r.col);
            g.sounds.push(Sfx::Thunder);
            g.sounds.push(Sfx::Slam);
            g.fx.shake = 14.0;
        }
    }

    /// Bring someone up out of the earth.
    pub(super) fn raise(&mut self, g: &mut Game, role: Role, x: f32) {
        let y = g.world.surface_at(x as i32) as f32 - 1.0;
        let mut f = Folk::new(role, x, y, self.rng.next_u32());
        f.rise = role.rise_time();
        if !g.world.in_window(x as i32, y as i32 + 2) || !g.world.in_window(x as i32, y as i32 - 24) {
            return;
        }
        self.folk.push(f);
    }

    pub(super) fn champion_fell(&mut self, g: &mut Game, x: f32, y: f32) {
        self.journey.heart = Some(Heart { x, y, t: 0.0 });
        g.fx.hitstop = 0.12;
        g.fx.flash = 0.7;
        g.fx.shake = 14.0;
        g.sounds.push(Sfx::Thunder);
        for f in self.folk.iter_mut().filter(|f| f.role.hostile()) {
            f.hp = f.hp.min(1.0);
        }
    }

    fn step_heart(&mut self, g: &mut Game, dt: f32) {
        let i = self.journey.here;
        let Some(mut h) = self.journey.heart.take() else { return };
        h.t += dt;
        let c = g.player.center();
        if h.t < 1.6 {
            h.y -= 14.0 * dt;
        } else {
            let to = (c.0, g.player.y - 7.0);
            let k = (dt * (h.t - 1.4) * 4.0).min(1.0);
            h.x += (to.0 - h.x) * k;
            h.y += (to.1 - h.y) * k;
            self.strike_pose(Pose::Sky, 0.3);
        }
        for _ in 0..2 {
            let a = self.rng.rangef(0.0, std::f32::consts::TAU);
            g.fx.mote(h.x + a.cos() * 14.0, h.y + a.sin() * 14.0, -a.cos() * 40.0, -a.sin() * 40.0, 0.35, REALMS[i].col, 1.6, 0.0, 0.0);
        }
        if h.t < 3.6 {
            self.journey.heart = Some(h);
            return;
        }
        self.journey.conquered |= 1 << i;
        self.shift([8, 4, -8, 600, 4]);
        self.ascend_cd = 0.0;
        self.rings.push((c.0, c.1, 0.0, 240.0));
        self.sigil(c, 40.0, (1.0, 0.0), REALMS[i].col, 2.0);
        g.fx.burst(h.x, h.y, 90, 220.0, REALMS[i].col);
        g.fx.flash = 0.8;
        g.sounds.push(Sfx::Thunder);
        g.sounds.push(Sfx::Chime);
        g.toast(format!("{} IS YOURS", REALMS[i].name), REALMS[i].col);
        g.toast("+600 GOLD   ALL POWERS +15%", GOLD);
        self.speak(if self.journey.hearts() >= 5 { "EVERY WORLD. EVERY THRONE. DOOM." } else { "ANOTHER WORLD KNEELS." });
    }

    pub(super) fn draw_journey(&self, cv: &mut Canvas, time: f32) {
        if let Some(t) = &self.journey.tear {
            let (hw, hh) = t.size();
            draw_tear(cv, t.x, t.y, hw, hh, t.to, time);
        }
        if let Some(h) = &self.journey.heart {
            let col = REALMS[self.journey.here].col;
            let beat = 1.0 + ((time * 7.0).sin().max(0.0)).powi(3) * 0.35;
            for dy in -9..=9i32 {
                for dx in -9..=9i32 {
                    let (x, y) = (dx as f32 / (5.0 * beat), -dy as f32 / (5.0 * beat));
                    let q = (x * x + y * y - 1.0).powi(3) - x * x * y * y * y;
                    let (gx, gy) = (h.x as i32 + dx, h.y as i32 + dy);
                    if q < 0.0 {
                        cv.put(gx, gy, if q < -0.6 { [255, 250, 240] } else { col });
                    } else {
                        cv.blend(gx, gy, col, (0.5 - (dx as f32).hypot(dy as f32) * 0.05).max(0.0));
                    }
                }
            }
        }
    }

    pub(super) fn journey_lights(&self, add: &mut impl FnMut(f32, f32, [f32; 3])) {
        if let Some(t) = &self.journey.tear {
            let (hw, hh) = t.size();
            let c = REALMS[t.to].col;
            for k in -8..=8 {
                let v = k as f32 / 8.0;
                let w = hw * (1.0 - v.abs().powf(2.2));
                for s in [-1.0, 1.0] {
                    add(t.x + s * w, t.y + v * hh, [0.8, 3.6, 1.7]);
                }
                add(t.x, t.y + v * hh, [c[0] as f32 / 120.0, c[1] as f32 / 120.0, c[2] as f32 / 120.0]);
            }
        }
        if let Some(h) = &self.journey.heart {
            let c = REALMS[self.journey.here].col;
            add(h.x, h.y, [c[0] as f32 / 20.0, c[1] as f32 / 20.0, c[2] as f32 / 20.0]);
        }
    }

    /// Between worlds: a shaft walled with panes of other realities, breaking as he
    /// passes, until the one he chose opens beneath him.
    pub fn paint_crossing(&self, px: &mut [u8], w: usize, h: usize, p: &Player, time: f32) {
        let Some(cross) = &self.journey.cross else { return };
        let t = cross.t;
        let travel = t * 0.9 + t * t * 0.42;
        let (mx, my) = (w as f32 * 0.5 + (t * 1.7).sin() * 9.0, h as f32 * 0.5 + (t * 1.3).cos() * 6.0);
        let inv = 2.0 / h as f32;
        let open = ((t - 3.3) / 1.5).clamp(0.0, 1.0);
        let gate = open.powi(3) * 2.6;
        let col = REALMS[cross.to].col;
        for y in 0..h {
            for x in 0..w {
                let (dx, dy) = ((x as f32 - mx) * inv, (y as f32 - my) * inv);
                let r = dx.hypot(dy).max(0.015);
                let mut c;
                if r < gate - 0.05 {
                    let s = 0.35 + open * 1.35;
                    c = vista(cross.to, dx / s, dy / s, time);
                } else if r < gate + 0.05 && gate > 0.02 {
                    c = [240, 255, 246];
                } else {
                    let a = dy.atan2(dx) / std::f32::consts::TAU + 0.5;
                    let z = 0.62 / r + travel * 2.0;
                    let seg = (a + z * 0.018 + t * 0.03).rem_euclid(1.0) * 9.0;
                    let i = seg as i32;
                    let row = z * 0.55 + (i % 2) as f32 * 0.5;
                    let (fu, fv) = (seg.fract(), row.fract());
                    let id = hash3(i, row as i32, 5);
                    let edge = fu.min(1.0 - fu).min(fv.min(1.0 - fv)) + (value_noise(seg * 6.0, row * 6.0, 8) - 0.5) * 0.09;
                    let near = (r * 1.05).min(1.0);
                    if edge < 0.045 {
                        let hot = hash3(i, row as i32, (time * 9.0) as u32) % 4 == 0;
                        c = mul(if hot { [130, 255, 180] } else { [40, 190, 96] }, 0.35 + near * 0.8);
                    } else if edge < 0.1 {
                        c = [2, 9, 6];
                    } else {
                        c = mul(vista((id % 6) as usize, fu * 2.0 - 1.0, fv * 2.0 - 1.0, time), 0.2 + near * 0.75);
                        // Some worlds have already gone dark.
                        if id % 5 == 0 {
                            c = mul(c, 0.35);
                        }
                    }
                    let core = (1.0 - r * 2.6).clamp(0.0, 1.0);
                    c = lerp3(c, lerp3([0, 5, 3], col, (t * 0.28).min(0.85)), core * core);
                }
                // In through white, out through green.
                let flash = (1.0 - t * 2.2).max(0.0).max(((t - CROSSING + 0.28) / 0.28).max(0.0));
                c = lerp3(c, [214, 255, 230], flash);
                let o = (y * w + x) * 4;
                px[o..o + 3].copy_from_slice(&c);
                px[o + 3] = 255;
            }
        }
        // Speed lines.
        for k in 0..46 {
            let q = hash3(k, 3, 11);
            let a = (q % 1000) as f32 * 0.00628;
            let z = ((q >> 12) as f32 % 97.0 / 97.0 + t * 1.3).fract();
            let (r0, len) = (z * z * h as f32 * 0.9 + 14.0, z * 16.0);
            for s in 0..len as i32 {
                let r = r0 + s as f32;
                let (x, y) = ((mx + a.cos() * r) as i32, (my + a.sin() * r) as i32);
                let mut cv = Canvas { px, w, h, x0: 0, y0: 0 };
                cv.blend(x, y, if k % 3 == 0 { [255, 255, 255] } else { GREEN }, z * 0.7);
            }
        }
        // The man himself, drawn small and enlarged so he fills the shaft.
        const SW: usize = 84;
        const SH: usize = 56;
        const KEY: Rgb = [255, 0, 255];
        let mut small = vec![0u8; SW * SH * 4];
        for q in small.chunks_exact_mut(4) {
            q[..3].copy_from_slice(&KEY);
        }
        let c = p.center();
        let mut cv = Canvas { px: &mut small, w: SW, h: SH, x0: c.0 as i32 - 50, y0: c.1 as i32 - 28 };
        self.draw_doom(&mut cv, p, (c.0 + 60.0, c.1 - 6.0), time);
        let k = (2.6 - open * 1.9) * (t * 2.0).min(1.0);
        let (ox, oy) = (mx - 50.0 * k + (t * 2.1).sin() * 7.0, my - 26.0 * k + (t * 1.6).sin() * 5.0);
        if k > 0.2 && t < CROSSING - 0.25 {
            for y in 0..(SH as f32 * k) as i32 {
                for x in 0..(SW as f32 * k) as i32 {
                    let o = ((y as f32 / k) as usize).min(SH - 1) * SW + ((x as f32 / k) as usize).min(SW - 1);
                    let q = &small[o * 4..o * 4 + 3];
                    let (sx, sy) = (ox as i32 + x, oy as i32 + y);
                    if q != KEY && sx >= 0 && sy >= 0 && (sx as usize) < w && (sy as usize) < h {
                        let d = (sy as usize * w + sx as usize) * 4;
                        let m = lerp3([q[0], q[1], q[2]], col, 0.12);
                        px[d..d + 3].copy_from_slice(&m);
                    }
                }
            }
        }
    }
}

// ---------- those who live there ----------

fn slab(p: &mut impl FnMut(i32, i32, Rgb), (x0, x1): (i32, i32), (y0, y1): (i32, i32), c: Rgb) {
    for y in y0..=y1 {
        for x in x0..=x1 {
            let mut k = 0.74 + 0.4 * (x - x0) as f32 / (x1 - x0).max(1) as f32;
            if y == y0 {
                k += 0.24;
            } else if y == y1 || (y - y0) % 7 == 6 {
                k -= 0.2;
            }
            if x == x0 {
                k -= 0.2;
            }
            p(x, y, mul(c, k));
        }
    }
}

/// A horned warrior in its realm's colours.
pub fn draw_fiend(p: &mut impl FnMut(i32, i32, Rgb), realm: usize, walk: f32, fighting: bool, seed: u32, time: f32) {
    let r = &REALMS[realm.min(5)];
    let [d, m, l] = r.hide;
    let step = (walk.sin() * 1.8).round() as i32;
    for dy in -4..0 {
        let s = if dy > -3 { step } else { 0 };
        p(-1 - s, dy, d);
        p(1 + s, dy, m);
    }
    for dy in -9..=-5 {
        for dx in -2..=2 {
            p(dx, dy, if dx == -2 { d } else if dx == 2 || dy == -9 { l } else { m });
        }
    }
    p(0, -7, r.col);
    p(1, -6, r.col);
    p(-3, -9, m);
    p(3, -9, l);
    // Ragged cloak.
    for dy in -8..=-2 {
        p(-3 - ((time * 6.0 + dy as f32 + seed as f32).sin() * 0.7).round() as i32, dy, mul(d, 0.8));
    }
    for dx in -1..=2 {
        p(dx, -12, m);
        p(dx, -11, if dx > 0 { l } else { m });
        p(dx, -10, d);
    }
    p(1, -11, r.col);
    p(2, -11, r.col);
    let bone = [220, 206, 178];
    for (x, y) in [(-2, -13), (-3, -14), (2, -13), (3, -14), (3, -15)] {
        p(x, y, bone);
    }
    // A blade that burns with whatever the realm is made of.
    let up = if fighting { -1 } else { 1 };
    for k in 0..7 {
        p(3 + k * 2 / 3, -7 + k * up, if k < 2 { d } else if k % 2 == 0 { r.col } else { mul(r.col, 1.4) });
    }
}

/// A champion: a hunched giant, cracked open by the power inside it.
pub fn draw_champion(p: &mut impl FnMut(i32, i32, Rgb), realm: usize, walk: f32, recoil: f32, time: f32) {
    let r = &REALMS[realm.min(5)];
    let [d, m, l] = r.hide;
    let s = ((walk * 0.3).sin() * 4.0) as i32;
    let breath = ((time * 1.8).sin() * 1.2) as i32;
    let glow = mul(r.col, 0.8 + (time * 4.0).sin() * 0.3);
    slab(p, (-9 + s, -4 + s), (-14, -1), d);
    slab(p, (-10 + s, -2 + s), (-3, -1), mul(d, 0.8));
    // Spines along the back.
    for k in 0..6 {
        for q in 0..5 - k / 2 {
            p(-11 - q + k / 2, -18 - k * 4 - q + breath, l);
        }
    }
    slab(p, (-15, -11), (-34 + breath, -14 + breath), d);
    slab(p, (3 - s, 9 - s), (-14, -1), m);
    slab(p, (2 - s, 11 - s), (-3, -1), d);
    slab(p, (-8, 7), (-22 + breath, -13), mul(m, 0.85));
    slab(p, (-11, 10), (-38 + breath, -22 + breath), m);
    // Light leaks through the armour.
    for k in 0..26 {
        let h = hash3(k, realm as i32, 88);
        let (x, y) = (-7 + (h % 15) as i32, -36 + (h >> 8) as i32 % 20);
        p(x, y + breath, glow);
        p(x + (h >> 14) as i32 % 2, y + 1 + breath, mul(glow, 0.7));
    }
    slab(p, (-17, -9), (-42 + breath, -36 + breath), l);
    slab(p, (8, 16), (-42 + breath, -36 + breath), l);
    // Head, thrust forward.
    slab(p, (-1, 9), (-49 + breath, -39 + breath), m);
    for x in 2..=3 {
        p(x, -45 + breath, [255, 255, 255]);
        p(x + 4, -45 + breath, [255, 255, 255]);
        p(x, -44 + breath, r.col);
        p(x + 4, -44 + breath, r.col);
    }
    for x in 1..=8 {
        p(x, -41 + breath, if x % 2 == 0 { [236, 226, 200] } else { [16, 8, 10] });
    }
    for k in 0..10 {
        let c = mul([224, 208, 176], 0.6 + k as f32 * 0.05);
        for q in 0..2 {
            p(-2 - (k as f32 * 0.9 - (k * k) as f32 * 0.06) as i32 + q, -49 - k + breath, c);
            p(9 + (k as f32 * 0.9 - (k * k) as f32 * 0.06) as i32 - q, -49 - k + breath, c);
        }
    }
    // The great blade, swung down as it strikes.
    slab(p, (12, 16), (-36 + breath, -20 + breath), m);
    let a = if recoil > 0.0 { 0.5 - recoil } else { -1.15 + (time * 1.4).sin() * 0.06 };
    for k in 0..34 {
        let w = if k < 5 { 1 } else { 3 - k / 14 };
        for q in -w..=w {
            let (x, y) = (14.0 + a.cos() * k as f32 - a.sin() * q as f32, -20.0 + a.sin() * k as f32 + a.cos() * q as f32);
            p(x as i32, y as i32 + breath, if k < 5 { d } else if q == 0 { [255, 250, 236] } else { glow });
        }
    }
}

/// Doom's own giant: a Doombot the height of a townhouse.
pub fn draw_colossus(p: &mut impl FnMut(i32, i32, Rgb), walk: f32, recoil: f32, time: f32) {
    let (s1, s2, g) = ([112, 122, 136], [74, 82, 96], [30, 96, 50]);
    let s = ((walk * 0.25).sin() * 5.0) as i32;
    for y in -42..=-5 {
        let k = (y + 42) as f32 / 37.0;
        let sway = ((time * 1.6 + y as f32 * 0.14).sin() * 2.0 * k) as i32;
        for x in -(12.0 + k * 6.0) as i32 - sway..=-6 {
            p(x, y, mul(g, if (x + sway).rem_euclid(5) < 2 { 0.65 } else { 0.95 }));
        }
    }
    slab(p, (-8 + s, -3 + s), (-18, -1), s2);
    slab(p, (-9 + s, -1 + s), (-3, -1), s2);
    slab(p, (-14, -10), (-36, -18), s2);
    slab(p, (2 - s, 8 - s), (-18, -1), s1);
    slab(p, (1 - s, 11 - s), (-3, -1), s1);
    slab(p, (-7, 7), (-26, -16), g);
    slab(p, (-7, 7), (-21, -18), [196, 148, 58]);
    slab(p, (-1, 3), (-22, -17), [250, 212, 120]);
    slab(p, (-9, 9), (-39, -25), s1);
    let pulse = 0.75 + (time * 5.0).sin() * 0.25;
    for y in -3..=3i32 {
        for x in -3..=3i32 {
            if x * x + y * y < 11 {
                p(1 + x, -32 + y, if x * x + y * y < 4 { [230, 255, 238] } else { mul([70, 230, 120], pulse) });
            }
        }
    }
    slab(p, (-16, -8), (-43, -36), [136, 146, 160]);
    slab(p, (8, 16), (-43, -36), [150, 160, 174]);
    if recoil > 0.0 {
        slab(p, (12, 25), (-37, -32), s1);
        slab(p, (23, 28), (-38, -31), [160, 170, 182]);
    } else {
        slab(p, (11, 15), (-36, -20), s1);
        slab(p, (10, 16), (-20, -14), [150, 160, 174]);
    }
    for y in -55..=-40i32 {
        let half = if y < -53 { 4 } else if y < -51 { 6 } else { 7 };
        for x in -half..=half {
            p(x, y, mul(g, if x < -3 { 0.6 } else if x == half || y == -55 { 1.4 } else { 1.0 }));
        }
    }
    slab(p, (-2, 6), (-51, -41), [164, 174, 184]);
    let eye = if recoil > 0.0 { [240, 255, 246] } else { [96, 255, 140] };
    for x in [0, 1, 4, 5] {
        p(x, -47, eye);
        p(x, -48, [20, 26, 30]);
    }
    for x in -1..=5 {
        p(x, -43, if x % 2 == 0 { [20, 26, 30] } else { [120, 130, 142] });
    }
    p(2, -45, [90, 98, 110]);
    p(3, -45, [90, 98, 110]);
}

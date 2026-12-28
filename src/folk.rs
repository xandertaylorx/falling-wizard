//! The people of Morvenia, their guards, and those who would see the crown fall.

use crate::materials::Material as M;
use crate::render::Canvas;
use crate::world::World;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Role {
    Citizen,
    /// Lab staff: citizens in white coats who stay below the castle.
    Scientist,
    Soldier,
    Bot,
    Rebel,
    Invader,
    Drone,
    Mech,
    /// A warrior of another realm (its index).
    Fiend(u8),
    /// The one who rules that realm, for now.
    Champion(u8),
    /// Doom's own giant.
    Colossus,
}

impl Role {
    pub fn hostile(self) -> bool {
        matches!(self, Role::Rebel | Role::Invader | Role::Drone | Role::Mech | Role::Fiend(_) | Role::Champion(_))
    }
    pub fn guard(self) -> bool {
        matches!(self, Role::Soldier | Role::Bot | Role::Colossus)
    }
    pub fn civilian(self) -> bool {
        matches!(self, Role::Citizen | Role::Scientist)
    }
    pub fn machine(self) -> bool {
        matches!(self, Role::Bot | Role::Drone | Role::Mech | Role::Colossus)
    }
    /// Tall as a house, and moves like one.
    pub fn titan(self) -> bool {
        matches!(self, Role::Champion(_) | Role::Colossus)
    }
    /// Too heavy to throw about.
    pub fn heavy(self) -> bool {
        self.titan() || self == Role::Mech
    }
    /// How long it takes to climb out of the ground.
    pub fn rise_time(self) -> f32 {
        if self.titan() { 2.4 } else { 0.8 }
    }
    /// Width and height in cells.
    pub fn size(self) -> (f32, f32) {
        match self {
            Role::Bot => (4.0, 11.0),
            Role::Drone => (9.0, 5.0),
            Role::Mech => (13.0, 19.0),
            Role::Fiend(_) => (4.0, 12.0),
            Role::Champion(_) => (16.0, 48.0),
            Role::Colossus => (16.0, 52.0),
            _ => (3.0, 9.0),
        }
    }
    pub fn max_hp(self) -> f32 {
        match self {
            Role::Citizen | Role::Scientist => 25.0,
            Role::Soldier => 70.0,
            Role::Bot => 130.0,
            Role::Rebel => 40.0,
            Role::Invader => 55.0,
            Role::Drone => 45.0,
            Role::Mech => 480.0,
            Role::Fiend(_) => 85.0,
            Role::Champion(_) => 3200.0,
            Role::Colossus => 2600.0,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mood {
    Stroll,
    Kneel,
    Salute,
    Cheer,
    Flee,
    Fight,
    /// In irons, walking to the dungeon.
    Arrested,
}

pub struct Folk {
    pub role: Role,
    /// Centre x and the y of the ground under their feet.
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub hp: f32,
    pub face: f32,
    pub walk: f32,
    pub mood: Mood,
    pub t: f32,
    pub seed: u32,
    /// Where a guard stands when not following.
    pub post: Option<f32>,
    pub follow: bool,
    pub fire_t: f32,
    pub say: Option<(&'static str, f32)>,
    /// Gripped by telekinesis, or thrown and not yet landed.
    pub held: bool,
    pub thrown: f32,
    pub ground: bool,
    pub hurt: f32,
    /// Seconds left climbing out of the ground.
    pub rise: f32,
}

fn blocked(world: &World, x: f32, y: f32, (w, h): (f32, f32)) -> bool {
    let (x0, x1) = ((x - w * 0.5).floor() as i32, (x + w * 0.5 - 0.01).floor() as i32);
    let (y0, y1) = ((y - h).floor() as i32, (y - 0.01).floor() as i32);
    (y0..=y1).any(|cy| (x0..=x1).any(|cx| world.mat(cx, cy).solid()))
}

impl Folk {
    pub fn new(role: Role, x: f32, y: f32, seed: u32) -> Self {
        Self {
            role,
            x,
            y,
            vx: 0.0,
            vy: 0.0,
            hp: role.max_hp(),
            face: if seed & 1 == 0 { 1.0 } else { -1.0 },
            walk: 0.0,
            mood: if role.hostile() { Mood::Fight } else { Mood::Stroll },
            t: 0.0,
            seed,
            post: None,
            follow: false,
            fire_t: 0.4 + (seed % 100) as f32 * 0.012,
            say: None,
            held: false,
            thrown: 0.0,
            ground: false,
            hurt: 0.0,
            rise: 0.0,
        }
    }

    pub fn center(&self) -> (f32, f32) {
        (self.x, self.y - self.role.size().1 * 0.5)
    }

    pub fn hit(&self, x: f32, y: f32, pad: f32) -> bool {
        let (w, h) = self.role.size();
        (x - self.x).abs() < w * 0.5 + pad && y > self.y - h - pad && y < self.y + pad
    }

    /// Walk, fall and climb kerbs. `want` is the horizontal speed they're after.
    /// Returns how hard they hit something, for thrown bodies.
    pub fn motion(&mut self, world: &World, want: f32, fly_to: Option<f32>, dt: f32) -> f32 {
        let size = self.role.size();
        let mut impact = 0.0f32;
        if self.held {
            // Telekinesis sets the velocity directly.
        } else if let Some(ty) = fly_to {
            self.vx += (want - self.vx) * (dt * 3.0).min(1.0);
            self.vy += (((ty - self.y) * 2.0).clamp(-130.0, 130.0) - self.vy) * (dt * 4.0).min(1.0);
        } else {
            self.vy = (self.vy + 260.0 * dt).min(260.0);
            if self.thrown <= 0.0 {
                self.vx += (want - self.vx).clamp(-400.0 * dt, 400.0 * dt);
            }
        }
        if self.thrown > 0.0 {
            self.thrown -= dt;
        }
        if want.abs() > 1.0 && self.thrown <= 0.0 && !self.held {
            self.face = want.signum();
        }
        // Shaken loose from inside a wall.
        if blocked(world, self.x, self.y, size) {
            self.y -= 1.0;
        }
        let total = self.vx * dt;
        let n = total.abs().ceil().max(1.0) as i32;
        for _ in 0..n {
            let nx = self.x + total / n as f32;
            if !blocked(world, nx, self.y, size) {
                self.x = nx;
            } else if let Some(k) = (1..=if self.role.titan() { 12 } else { 3 }).find(|k| !blocked(world, nx, self.y - *k as f32, size)) {
                self.x = nx;
                self.y -= k as f32;
            } else {
                impact = impact.max(self.vx.abs());
                self.vx *= -0.3;
                break;
            }
        }
        let total = self.vy * dt;
        let n = total.abs().ceil().max(1.0) as i32;
        self.ground = false;
        for _ in 0..n {
            let ny = self.y + total / n as f32;
            if !blocked(world, self.x, ny, size) {
                self.y = ny;
            } else {
                if self.vy > 0.0 {
                    self.ground = true;
                    self.y = ny.floor().max(self.y);
                    if blocked(world, self.x, self.y, size) {
                        self.y = self.y.floor();
                    }
                    if self.thrown > 0.0 && self.vy > 60.0 {
                        self.vx *= 0.5;
                    }
                }
                impact = impact.max(self.vy.abs());
                self.vy = 0.0;
                break;
            }
        }
        if self.ground {
            self.walk += self.vx.abs() * dt * 0.28;
        }
        impact
    }

    /// Everyone is drawn from a few blocks of colour picked by their seed.
    pub fn draw(&self, cv: &mut Canvas, time: f32) {
        let (cx, fy) = (self.x.floor() as i32, self.y.round() as i32);
        let f = if self.face >= 0.0 { 1 } else { -1 };
        let flash = self.hurt > 0.0 && (!self.role.titan() || (time * 24.0) as i32 % 6 == 0);
        let (ground, sunk) = (fy, (self.rise.max(0.0) / self.role.rise_time() * self.role.size().1 * 1.15) as i32);
        let fy = fy + sunk;
        let mut p = |dx: i32, dy: i32, c: [u8; 3]| {
            if sunk == 0 || fy + dy < ground {
                cv.put(cx + dx * f, fy + dy, if flash { [255, 255, 255] } else { c });
            }
        };
        match self.role {
            Role::Fiend(r) => return crate::doom::realms::draw_fiend(&mut p, r as usize, self.walk, self.mood == Mood::Fight && self.fire_t > 0.3, self.seed, time),
            Role::Champion(r) => return crate::doom::realms::draw_champion(&mut p, r as usize, self.walk, self.fire_t - 1.0, time),
            Role::Colossus => return crate::doom::realms::draw_colossus(&mut p, self.walk, self.fire_t - 0.7, time),
            Role::Drone => {
                let tilt = (self.vx * 0.02).clamp(-1.0, 1.0);
                for dx in -4..=4i32 {
                    let y = -3 + (dx as f32 * f as f32 * tilt * 0.4) as i32;
                    p(dx, y, [74, 82, 104]);
                    if dx.abs() < 3 {
                        p(dx, y + 1, [48, 54, 72]);
                        p(dx, y - 1, [108, 118, 140]);
                    }
                }
                let spin = (time * 40.0) as i32 % 2 == 0;
                for s in [-4, 4] {
                    for k in -1..=1 {
                        if spin || k == 0 {
                            p(s + k, -5, [190, 200, 214]);
                        }
                    }
                }
                p(2, -2, [255, 70, 60]);
                return;
            }
            Role::Mech => {
                let step = (self.walk * 0.5).sin();
                let (a, b) = ((step * 2.0) as i32, (-step * 2.0) as i32);
                for (off, c) in [(-3 + a, [54, 60, 82]), (3 + b, [72, 80, 106])] {
                    for dy in -8..0 {
                        for dx in 0..3 {
                            p(off + dx - 1, dy, if dx == 0 { [40, 44, 62] } else { c });
                        }
                    }
                    for dx in -2..=3 {
                        p(off + dx, -1, [38, 42, 58]);
                    }
                }
                for dy in -18..-7 {
                    let half = if dy < -16 || dy > -10 { 4 } else { 6 };
                    for dx in -half..=half {
                        let c = if dx == -half { [48, 54, 76] } else if dy == -18 || dx == half { [142, 154, 182] } else { [86, 96, 126] };
                        p(dx, dy, c);
                    }
                }
                for dx in 1..=5 {
                    p(dx, -15, [255, 96, 60]);
                    p(dx, -14, [150, 40, 34]);
                }
                for dx in 4..=10 {
                    p(dx, -11, [52, 56, 74]);
                    p(dx, -10, [36, 40, 54]);
                }
                p(-2, -12, [220, 220, 230]);
                p(-2, -11, [200, 50, 50]);
                return;
            }
            Role::Bot => {
                let s = [128, 138, 150];
                let (l, d) = ([204, 212, 220], [74, 82, 94]);
                let g = [32, 104, 54];
                let step = (self.walk.sin() * 1.6) as i32;
                let air = !self.ground;
                for dy in -4..0 {
                    p(-1 + if dy > -3 { step } else { 0 }, dy, d);
                    p(1 - if dy > -3 { step } else { 0 }, dy, s);
                }
                if air {
                    for k in 0..3 {
                        p(-1, k, [150 - k as u8 * 40, 255, 190]);
                        p(1, k, [150 - k as u8 * 40, 255, 190]);
                    }
                }
                for dy in -8..=-4 {
                    for dx in -2..=2 {
                        p(dx, dy, if dy == -4 { d } else if dx == 2 { l } else { s });
                    }
                }
                p(1, -7, [120, 255, 160]);
                for dy in -8..=-2 {
                    p(-3, dy, g);
                }
                // A copy of its master's mask.
                for dx in -1..=2 {
                    p(dx, -11, s);
                    p(dx, -10, if dx == 0 || dx == 2 { [130, 255, 160] } else { l });
                    p(dx, -9, if dx == -1 { s } else { d });
                }
                match self.mood {
                    Mood::Kneel | Mood::Salute => {
                        p(3, -8, s);
                        p(3, -9, s);
                        p(3, -10, l);
                    }
                    Mood::Fight => {
                        for dx in 2..=5 {
                            p(dx, -7, l);
                        }
                    }
                    _ => {
                        p(3, -7, d);
                        p(3, -6, d);
                        p(3, -5, d);
                    }
                }
                return;
            }
            _ => {}
        }
        let h = |k: u32| crate::noise::hash3(self.seed as i32, k as i32, 77);
        let skin = [[236, 196, 160], [214, 168, 130], [160, 112, 80], [110, 76, 56]][(h(1) % 4) as usize];
        let hair = [[60, 42, 32], [30, 26, 30], [150, 96, 48], [196, 190, 184], [120, 48, 32]][(h(2) % 5) as usize];
        let coat = match self.role {
            Role::Scientist => [222, 228, 232],
            Role::Soldier => [70, 86, 78],
            Role::Rebel => [84, 60, 48],
            Role::Invader => [62, 78, 138],
            _ => [[132, 60, 56], [62, 84, 124], [110, 92, 58], [92, 66, 110], [60, 104, 84], [150, 118, 70], [78, 78, 90]][(h(3) % 7) as usize],
        };
        let dark = [coat[0] / 3 * 2, coat[1] / 3 * 2, coat[2] / 3 * 2];
        let legs = if self.role == Role::Soldier { [44, 50, 52] } else { [[52, 46, 52], [70, 54, 42], [42, 50, 66]][(h(4) % 3) as usize] };
        let skirt = self.role == Role::Citizen && h(5) % 2 == 0;
        let tumbling = self.held || self.thrown > 0.0;
        // How far down the body has sunk.
        let sink = match self.mood {
            Mood::Kneel if !tumbling => 3,
            _ => 0,
        };
        if tumbling {
            let k = (time * 20.0 + self.seed as f32).sin();
            p(-2, -2 + k as i32, legs);
            p(2, -2 - k as i32, legs);
            p(-1, -3, legs);
            p(1, -3, legs);
        } else if sink > 0 {
            for dx in -2..=1 {
                p(dx, -1, legs);
            }
            p(1, -2, legs);
        } else {
            let step = if self.vx.abs() > 2.0 { (self.walk.sin() * 1.5).round() as i32 } else { 0 };
            for dy in -3..0 {
                let s = if dy > -3 { step } else { 0 };
                if skirt && dy < -1 {
                    for dx in -1..=1 {
                        p(dx, dy, if dx < 0 { dark } else { coat });
                    }
                } else {
                    p(-1 + s, dy, legs);
                    p(1 - s, dy, legs);
                }
            }
        }
        let lean = if sink > 0 { 1 } else { 0 };
        for dy in -6..=-4 {
            for dx in -1..=1 {
                p(dx + lean, dy + sink, if dx < 0 { dark } else { coat });
            }
        }
        // Arms.
        let wave = (time * 12.0 + self.seed as f32).sin() > 0.0;
        match self.mood {
            Mood::Cheer => {
                for k in 0..3 {
                    p(2, -7 - k + wave as i32, if k == 2 { skin } else { coat });
                    p(-2, -7 - k + !wave as i32, if k == 2 { skin } else { coat });
                }
            }
            Mood::Flee if !tumbling => {
                p(2, -7, skin);
                p(-2, -7, skin);
            }
            Mood::Salute => {
                p(2, -6, coat);
                p(3, -7, coat);
                p(2, -8, skin);
            }
            Mood::Arrested => {
                p(2, -5, [180, 186, 196]);
                p(2, -4, [180, 186, 196]);
            }
            Mood::Fight | Mood::Stroll if self.role.guard() || self.role.hostile() => {
                let drop = if self.mood == Mood::Fight { 0 } else { 1 };
                for dx in 0..=4 {
                    p(dx, -5 + if dx < 3 { drop } else { 0 }, [40, 42, 48]);
                }
                p(1, -5, skin);
            }
            _ => {
                p(-2 + lean, -5 + sink, dark);
                p(2 + lean, -5 + sink, coat);
                p(2 + lean, -4 + sink, skin);
            }
        }
        // Head, bowed when kneeling.
        let (hx, hy) = (if sink > 0 { 2 } else { 0 }, sink + if sink > 0 { 1 } else { 0 });
        for dx in -1..=1 {
            p(dx + hx, -8 + hy, if dx < 0 { hair } else { skin });
            p(dx + hx, -7 + hy, if dx < 0 && skirt { hair } else { skin });
            p(dx + hx, -9 + hy, hair);
        }
        if sink == 0 {
            p(1, -8, [40, 30, 34]);
        }
        match self.role {
            Role::Soldier => {
                for dx in -1..=1 {
                    p(dx + hx, -9 + hy, [46, 74, 56]);
                }
                p(2 + hx, -9 + hy, [40, 60, 48]);
                p(hx, -10 + hy, [46, 74, 56]);
            }
            Role::Invader => {
                for dx in -1..=1 {
                    p(dx + hx, -9 + hy, [96, 116, 184]);
                }
                p(1, -8, [255, 170, 90]);
            }
            Role::Rebel => {
                for dx in -1..=1 {
                    p(dx, -7, [206, 50, 44]);
                }
                p(-2, -6, [206, 50, 44]);
            }
            Role::Citizen if h(6) % 3 == 0 => {
                for dx in -2..=2 {
                    p(dx + hx, -9 + hy, dark);
                }
                for dx in -1..=1 {
                    p(dx + hx, -10 + hy, dark);
                }
            }
            _ => {}
        }
    }

    pub fn gib(&self) -> M {
        if self.role.machine() { M::Metal } else { M::Blood }
    }
}

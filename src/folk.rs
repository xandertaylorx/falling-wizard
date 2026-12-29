//! The people of Morvenia, their guards, and those who would see the crown fall.

use crate::figure::{Act, Brush, Fine, Job, Joints, FINE};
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
    /// One of the Vanguard (their index).
    Hero(u8),
}

impl Role {
    pub fn hostile(self) -> bool {
        matches!(self, Role::Rebel | Role::Invader | Role::Drone | Role::Mech | Role::Fiend(_) | Role::Champion(_) | Role::Hero(_))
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
        self.titan() || matches!(self, Role::Mech | Role::Hero(1))
    }
    /// How long it takes to climb out of the ground.
    pub fn rise_time(self) -> f32 {
        if self.titan() { 2.4 } else { 0.8 }
    }
    /// Width and height in cells.
    pub fn size(self) -> (f32, f32) {
        match self {
            Role::Bot => (4.0, 16.0),
            Role::Drone => (9.0, 5.0),
            Role::Mech => (13.0, 24.0),
            Role::Fiend(_) => (4.0, 16.0),
            Role::Hero(1) => (9.0, 25.0),
            Role::Hero(_) => (4.0, 16.0),
            Role::Champion(_) => (16.0, 48.0),
            Role::Colossus => (16.0, 52.0),
            _ => (3.0, 14.0),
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
            Role::Hero(1) => 1500.0,
            Role::Hero(_) => 950.0,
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
    /// Beaten, and knows it.
    Broken,
    /// Deep in conversation.
    Talk,
    /// Busy with their trade.
    Work,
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
    pub job: Job,
    pub j: Joints,
    pub max: f32,
    /// Fights for Doom whatever they were born as; and for how much longer, if it wears off.
    pub turned: bool,
    pub turn_t: f32,
    /// What they really think of him, -1 to 1.
    pub heart: f32,
    /// Where they've decided to go.
    pub goal: Option<f32>,
    /// Behind a closed door for this long.
    pub inside: f32,
    /// Turned to marble.
    pub stone: f32,
    /// Something they're in the middle of: a blow, a throw. (what, seconds left, length)
    pub act: Option<(Act, f32, f32)>,
    /// Already struck from the enemy's roll.
    pub counted: bool,
    /// Scared stiff, or just knocked silly.
    pub stun: f32,
    /// Out-thinking: next time they'll change their mind.
    pub think: f32,
    pub side: f32,
    pub shots: u32,
    /// How far they fly from the ground, for heroes who do.
    pub air: bool,
    /// Bound to him for a while, then back where it came from.
    pub pact: bool,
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
            job: match role {
                Role::Scientist => Job::Scientist,
                Role::Soldier => Job::Soldier,
                Role::Rebel => Job::Rebel,
                Role::Invader => Job::Invader,
                _ => Job::pick(seed),
            },
            j: Joints::default(),
            max: role.max_hp(),
            turned: false,
            turn_t: 0.0,
            heart: (seed >> 9 & 255) as f32 / 128.0 - 1.0,
            goal: None,
            inside: 0.0,
            stone: 0.0,
            act: None,
            counted: false,
            stun: 0.0,
            think: 0.0,
            side: if seed & 4 == 0 { 1.0 } else { -1.0 },
            shots: seed % 3,
            air: false,
            pact: false,
        }
    }

    pub fn hostile(&self) -> bool {
        self.role.hostile() && !self.turned && self.mood != Mood::Broken
    }
    pub fn guard(&self) -> bool {
        self.role.guard() || self.turned && self.role.hostile()
    }
    /// Nobody can see or touch them.
    pub fn gone(&self) -> bool {
        self.inside > 0.0
    }
    pub fn play(&mut self, a: Act, secs: f32) {
        self.act = Some((a, secs, secs));
    }

    pub fn center(&self) -> (f32, f32) {
        (self.x, self.y - self.role.size().1 * 0.5)
    }

    pub fn hit(&self, x: f32, y: f32, pad: f32) -> bool {
        if self.gone() {
            return false;
        }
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
                if want != 0.0 && self.ground && self.thrown <= 0.0 && !self.role.titan() {
                    // Over it, then.
                    self.vy = -105.0;
                }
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

    /// How tall they're drawn, in cells.
    pub fn tall(&self) -> f32 {
        match self.role {
            Role::Bot => 17.0,
            Role::Fiend(_) => 17.5,
            Role::Hero(1) => 27.0,
            Role::Hero(_) => 17.5,
            _ => self.job.height(),
        }
    }

    /// Ease the body towards whatever it's doing.
    pub fn animate(&mut self, time: f32, aim: Option<(f32, f32)>, dt: f32) {
        if let Some((_, t, _)) = &mut self.act {
            *t -= dt;
            if *t <= 0.0 {
                self.act = None;
            }
        }
        let t = time + (self.seed % 100) as f32;
        let p = self.walk * 1.5;
        let mut k = 13.0;
        let act = if self.held {
            Act::Dangle(t)
        } else if self.thrown > 0.0 && !self.ground {
            k = 30.0;
            Act::Tumble(self.vx.signum() * self.face * (t * 9.0) % 6.283)
        } else if let Some((a, left, len)) = self.act {
            k = 32.0;
            let q = 1.0 - left / len.max(0.01);
            match a {
                Act::Punch(n, _) => Act::Punch(n, q),
                Act::Raise(_) => Act::Raise(q),
                a => a,
            }
        } else if self.stun > 0.0 {
            Act::Landed
        } else if !self.ground && !self.air && self.vy.abs() > 40.0 {
            Act::Fall
        } else if self.air {
            Act::Fly((self.vx.abs() / 150.0).min(1.0), (self.vy / 200.0).clamp(-0.6, 0.6))
        } else {
            let fast = self.vx.abs();
            match self.mood {
                Mood::Broken => Act::Broken,
                Mood::Kneel => Act::Kneel,
                Mood::Flee => Act::Panic(p),
                Mood::Arrested if fast < 2.0 => Act::Bound,
                Mood::Cheer => Act::Cheer(t),
                _ if fast > 40.0 => Act::Run(p),
                Mood::Fight if fast < 6.0 => match aim {
                    Some(u) if self.seed % 3 == 0 && self.role != Role::Bot => Act::Crouch(u),
                    Some(u) if matches!(self.role, Role::Bot | Role::Hero(_)) => Act::Aim(u),
                    Some(u) => Act::Both(u),
                    None => Act::Stand,
                },
                _ if fast > 2.0 => Act::Walk(p),
                Mood::Salute => Act::Salute,
                Mood::Talk => Act::Talk(t),
                Mood::Work => Act::Work(t),
                _ => Act::Stand,
            }
        };
        let mut j = Joints::of(act, t);
        if let (Mood::Fight, Some(u), true) = (self.mood, aim, self.act.is_none() && !self.air) {
            // Keep the weapon on them while moving.
            if matches!(act, Act::Walk(_) | Act::Run(_)) {
                let s = j.shoulder(0);
                let l = u.0.hypot(u.1).max(0.1);
                j.hand[0] = (s.0 + u.0 / l * 5.4, s.1 + u.1 / l * 5.4);
                j.hand[1] = (s.0 + u.0 / l * 2.2, s.1 + 1.0 + u.1 / l * 2.0);
            }
        }
        if (j.rot - self.j.rot).abs() > 3.5 {
            self.j.rot = j.rot;
        }
        self.j.toward(&j, 1.0 - (-dt * k).exp());
    }

    /// Titans are drawn in whole cells; everyone else in fine ones.
    pub fn draw(&self, cv: &mut Canvas, fine: &mut Fine, time: f32) {
        if self.gone() {
            return;
        }
        let f = if self.face >= 0.0 { 1 } else { -1 };
        let flash = self.hurt > 0.0 && (!self.role.titan() || (time * 24.0) as i32 % 6 == 0);
        let sunk = self.rise.max(0.0) / self.role.rise_time() * self.role.size().1 * 1.15;
        if self.role.titan() {
            let (cx, ground) = (self.x.floor() as i32, self.y.round() as i32);
            let fy = ground + sunk as i32;
            let mut p = |dx: i32, dy: i32, c: [u8; 3]| {
                if sunk == 0.0 || fy + dy < ground {
                    cv.put(cx + dx * f, fy + dy, if flash { [255, 255, 255] } else { c });
                }
            };
            return match self.role {
                Role::Champion(r) => crate::doom::realms::draw_champion(&mut p, r as usize, self.walk, self.fire_t - 1.0, time),
                _ => crate::doom::realms::draw_colossus(&mut p, self.walk, self.fire_t - 0.7, time),
            };
        }
        let h = self.tall();
        let s = FINE as f32 * h / 20.0;
        let face = self.face;
        let mut b = match self.role {
            Role::Mech => Brush::new(15.0, 32.0, 2.0, FINE as f32 * 0.9, face),
            Role::Drone => Brush::new(8.0, 9.0, 4.0, FINE as f32, face),
            Role::Hero(_) => Brush::new(17.0, 28.0, 8.0, s, face),
            _ => Brush::new(12.5, 25.0, 6.0, s, face),
        };
        match self.role {
            Role::Mech => crate::figure::mech(&mut b, self.walk, (self.fire_t - 1.6).max(0.0) * 9.0, time),
            Role::Drone => crate::figure::drone(&mut b, (self.vx * 0.006).clamp(-0.5, 0.5) * face, time),
            Role::Bot => crate::figure::doombot(&mut b, &self.j, self.seed, time),
            Role::Hero(i) => crate::doom::heroes::paint(&mut b, &self.j, i as usize, time, self),
            Role::Fiend(r) => {
                let q = &crate::doom::realms::REALMS[(r as usize).min(5)];
                crate::figure::fiend(&mut b, &self.j, q.hide, q.col, r as usize, self.seed, time);
            }
            _ => crate::figure::person(&mut b, &self.j, self.job, self.seed, matches!(self.role, Role::Soldier | Role::Rebel | Role::Invader) && self.mood != Mood::Broken, time),
        }
        let wash = if flash {
            Some(([255, 236, 220], 0.3))
        } else if self.stone > 0.0 {
            Some(([168, 166, 164], 0.66))
        } else if self.turned {
            Some(([90, 255, 150], 0.12 + (time * 5.0).sin().abs() * 0.1))
        } else {
            None
        };
        let floor = if sunk > 0.0 { self.y } else { 1.0e8 };
        b.stamp(fine, self.x, self.y + sunk, floor, wash);
    }

    pub fn gib(&self) -> M {
        if self.stone > 0.0 {
            M::Marble
        } else if self.role.machine() {
            M::Metal
        } else {
            M::Blood
        }
    }
}

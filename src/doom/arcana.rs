//! Doom's greater workings: the damned, the colossus, chains, falling worlds and
//! ascension, with the poses and spell circles that go with them.

use super::realms::{draw_tear, REALMS};
use super::*;
use crate::creatures::mul;
use crate::noise::value_noise;
use std::f32::consts::TAU;

/// What Doom's arms are doing.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum Pose {
    #[default]
    None,
    /// One gauntlet levelled.
    Aim,
    /// Both gauntlets together, for the beams.
    Both,
    /// Hand to the heavens.
    Sky,
    /// Arms low and open, lifting something out of the ground.
    Raise,
    /// Two fingers. That's all it takes.
    Catch,
    /// Pulling a seam in the world apart.
    Tear,
}

/// A spell circle: seen edge-on along `axis` unless that's horizontal unity.
pub struct Sigil {
    at: P2,
    r: f32,
    axis: P2,
    col: Rgb,
    t: f32,
    life: f32,
}

pub struct Soul {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    t: f32,
    bite: f32,
    cruel: bool,
    tail: [P2; 9],
}

pub struct Chain {
    /// The victim, by seed.
    who: u32,
    from: P2,
    to: P2,
    t: f32,
    slammed: bool,
}

pub struct Falling {
    aim: P2,
    from: P2,
    realm: usize,
    t: f32,
    at: P2,
}

/// A titan's eye beam, fading.
pub struct Beam {
    pub a: P2,
    pub b: P2,
    pub t: f32,
    pub col: Rgb,
}

/// A blow struck by a titan: where, how hard, how wide, and whether it's an enemy's.
pub struct Blow {
    pub at: P2,
    pub dmg: f32,
    pub r: f32,
    pub foe: bool,
}

const FALL: f32 = 0.75;
const HANG: f32 = 1.0;

impl Reign {
    pub fn strike_pose(&mut self, p: Pose, secs: f32) {
        self.pose = p;
        self.pose_t = secs;
        self.pose_len = secs;
    }

    pub fn sigil(&mut self, at: P2, r: f32, axis: P2, col: Rgb, life: f32) {
        self.sigils.push(Sigil { at, r, axis, col, t: 0.0, life });
    }

    /// How much harder he hits for every heart he's taken, and while ascended.
    pub fn might(&self) -> f32 {
        (1.0 + self.journey.hearts() as f32 * 0.15 + if self.van.stole(4) { 0.25 } else { 0.0 }) * if self.ascend > 0.0 { 2.0 } else { 1.0 }
    }

    pub fn toggle_ascend(&mut self, g: &mut Game) {
        if self.ascend > 0.0 {
            return;
        }
        if self.ascend_cd > 0.0 {
            g.toast(format!("ASCENSION RETURNS IN {}", self.ascend_cd.ceil() as i32), PALE);
            g.sounds.push(Sfx::Tick);
            return;
        }
        self.ascend = 15.0 + self.journey.hearts() as f32 * 4.0;
        self.ascend_cd = 45.0;
        self.strike_pose(Pose::Raise, 1.4);
        let c = g.player.center();
        self.sigil((c.0, g.player.y + g.player.h - 1.0), 44.0, (0.0, 1.0), GOLD, 2.4);
        self.sigil(c, 26.0, (1.0, 0.0), GOLD, 1.8);
        self.speak("I AM DOOM. KNEEL, OR BREAK.");
        self.shockwave(g, c, 150.0, 60.0);
        for f in self.folk.iter_mut().filter(|f| !f.role.machine() && !f.hostile()) {
            f.mood = Mood::Kneel;
            f.t = 8.0;
        }
        g.player.vy = -90.0;
        g.fx.flash = 0.9;
        g.sounds.push(Sfx::Thunder);
        g.sounds.push(Sfx::Chime);
    }

    /// Everything thrown at him stops dead in the air, then goes back where it came from.
    pub fn catch_fire(&mut self, g: &mut Game) {
        let c = g.player.center();
        let mut n = 0;
        for b in self.bolts.iter_mut().filter(|b| b.side == Side::Foe && (b.x - c.0).hypot(b.y - c.1) < 120.0) {
            b.hang = 0.75;
            b.side = Side::Doom;
            b.life = 2.5;
            n += 1;
            g.fx.burst(b.x, b.y, 4, 30.0, [230, 255, 240]);
        }
        for f in self.folk.iter_mut().filter(|f| f.hostile() && !f.role.heavy()) {
            let (dx, dy) = (f.center().0 - c.0, f.center().1 - c.1);
            if dx.hypot(dy) < 34.0 {
                (f.vx, f.vy, f.thrown) = (dx.signum() * 230.0, -110.0, 1.2);
            }
        }
        self.strike_pose(Pose::Catch, if n > 0 { 0.8 } else { 0.35 });
        let u = (g.player.facing, 0.0);
        self.sigil((c.0 + u.0 * 13.0, c.1 - 2.0), 13.0, u, GREEN, if n > 0 { 0.9 } else { 0.45 });
        if n > 0 {
            g.fx.hitstop = 0.06;
            g.sounds.push(Sfx::Slam);
            if n > 2 {
                self.speak("IS THAT ALL?");
            }
        }
    }

    pub(super) fn cast_souls(&mut self, g: &mut Game, cruel: bool) {
        let c = g.player.center();
        let feet = g.player.y + g.player.h;
        self.strike_pose(Pose::Raise, 1.1);
        self.sigil((c.0, feet - 1.0), 34.0, (0.0, 1.0), GREEN, 1.6);
        for k in 0..16 {
            let x = c.0 + (k as f32 - 7.5) * 6.0 + self.rng.rangef(-3.0, 3.0);
            let p = (x, feet + self.rng.rangef(2.0, 12.0));
            let (vx, vy) = (self.rng.rangef(-24.0, 24.0), -self.rng.rangef(70.0, 150.0));
            self.souls.push(Soul { x: p.0, y: p.1, vx, vy, t: 0.0, bite: 0.0, cruel, tail: [p; 9] });
            g.fx.burst(x, feet - 1.0, 4, 50.0, GREEN);
        }
        g.fx.shake = 7.0;
        g.sounds.push(Sfx::Whoosh);
        g.sounds.push(Sfx::Thunder);
        self.speak("HELL ANSWERS TO ME.");
        self.scare(c, 150.0);
    }

    pub(super) fn cast_chains(&mut self, g: &mut Game, aim: P2, cruel: bool) -> bool {
        let mut list: Vec<(f32, u32, P2, f32)> = self
            .folk
            .iter()
            .filter(|f| (f.hostile() || (cruel && f.role.civilian())) && f.rise <= 0.0)
            .map(|f| ((f.x - aim.0).hypot(f.center().1 - aim.1), f.seed, f.center(), f.y))
            .filter(|q| q.0 < 130.0)
            .collect();
        list.sort_by(|a, b| a.0.total_cmp(&b.0));
        list.truncate(7);
        if list.is_empty() {
            return false;
        }
        for (_, who, at, feet) in list {
            let side = self.rng.sign() as f32;
            for from in [(at.0 - 16.0 * side, feet), (at.0 + 20.0 * side, feet)] {
                self.chains.push(Chain { who, from, to: at, t: 0.0, slammed: false });
                self.sigil(from, 8.0, (0.0, 1.0), [255, 150, 70], 2.1);
            }
        }
        self.strike_pose(Pose::Raise, 1.5);
        g.sounds.push(Sfx::Throw);
        g.sounds.push(Sfx::Slam);
        self.speak("BE STILL.");
        true
    }

    pub(super) fn cast_incursion(&mut self, g: &mut Game, aim: P2) {
        let from = (aim.0 - 60.0 * g.player.facing, (g.cam.1 - 62.0).min(aim.1 - 50.0));
        // Any world but this one.
        let mut realm = self.rng.range(1, 6) as usize;
        if realm == self.journey.here {
            realm = realm % 5 + 1;
        }
        self.falling.push(Falling { aim, from, realm, t: 0.0, at: from });
        self.strike_pose(Pose::Sky, HANG + FALL);
        let c = g.player.center();
        self.sigil((c.0, g.player.y - 10.0), 20.0, (0.0, 1.0), REALMS[realm].col, 1.6);
        self.speak("LET THE WORLDS COLLIDE.");
        g.sounds.push(Sfx::Thunder);
        g.sounds.push(Sfx::Whoosh);
        self.scare(aim, 170.0);
    }

    pub(super) fn step_arcana(&mut self, g: &mut Game, dt: f32) {
        let c = g.player.center();
        self.pose_t = (self.pose_t - dt).max(0.0);
        self.land_t = (self.land_t - dt).max(0.0);
        self.still = if self.aiming > 0.0 || self.pose_t > 0.0 || g.player.vx.abs() > 4.0 || !g.player.on_ground { 0.0 } else { self.still + dt };
        if self.aiming <= 0.0 {
            self.beam_t = 0.0;
        }
        for s in &mut self.sigils {
            s.t += dt;
        }
        self.sigils.retain(|s| s.t < s.life);
        for b in &mut self.beams {
            b.t -= dt;
        }
        self.beams.retain(|b| b.t > 0.0);

        // Ascended: he burns with it, and the ground can't quite hold him.
        if self.ascend > 0.0 {
            self.ascend -= dt;
            g.player.mana = crate::player::MAX_MANA;
            g.player.hp = (g.player.hp + 14.0 * dt).min(crate::player::MAX_HP);
            for _ in 0..2 {
                let (x, y) = (c.0 + self.rng.rangef(-9.0, 9.0), g.player.y + g.player.h);
                let up = self.rng.rangef(30.0, 95.0);
                g.fx.mote(x, y, 0.0, -up, 0.6, if self.rng.chance(0.4) { [255, 255, 240] } else { GOLD }, 1.6, 0.0, 2.0);
            }
            if self.ascend <= 0.0 {
                self.rings.push((c.0, c.1, 0.0, 70.0));
                g.sounds.push(Sfx::Freeze);
            }
        } else {
            self.ascend_cd = (self.ascend_cd - dt).max(0.0);
        }

        self.step_souls(g, dt);
        self.step_chains(g, dt);
        self.step_falling(g, dt);

        for b in std::mem::take(&mut self.blows) {
            for f in &mut self.folk {
                if f.hostile() == b.foe || (!b.foe && f.role.civilian()) {
                    continue;
                }
                let p = f.center();
                let d = (p.0 - b.at.0).hypot(p.1 - b.at.1);
                if d < b.r + f.role.size().1 * 0.4 {
                    f.hp -= b.dmg * if b.foe { 0.5 } else { 1.0 };
                    f.hurt = 0.08;
                    if !f.role.heavy() {
                        (f.vx, f.vy, f.thrown) = ((p.0 - b.at.0).signum() * 150.0, -90.0, 1.0);
                    }
                }
            }
            if b.foe {
                let d = (c.0 - b.at.0).hypot(c.1 - b.at.1);
                if d < b.r {
                    if self.shield {
                        self.shield_hit = 1.0;
                    } else {
                        g.player.hurt(b.dmg);
                        g.player.vx = (c.0 - b.at.0).signum() * 120.0;
                        g.player.vy = -110.0;
                    }
                }
            } else {
                g.mobs.damage_area(b.at.0, b.at.1, b.r, b.dmg, Dmg::Blast, &mut g.fx);
            }
            g.fx.burst(b.at.0, b.at.1, 26, 130.0, if b.foe { REALMS[self.journey.here].col } else { GREEN });
        }
    }

    fn step_souls(&mut self, g: &mut Game, dt: f32) {
        let c = g.player.center();
        let might = self.might();
        let mut souls = std::mem::take(&mut self.souls);
        let mut born: Vec<P2> = Vec::new();
        for (k, s) in souls.iter_mut().enumerate() {
            s.t += dt;
            s.bite -= dt;
            let prey = if s.t < 0.55 {
                None
            } else {
                self.folk
                    .iter_mut()
                    .filter(|f| f.hostile() || (s.cruel && f.role.civilian()))
                    .map(|f| ((f.center().0 - s.x).hypot(f.center().1 - s.y), f))
                    .filter(|q| q.0 < 230.0)
                    .min_by(|a, b| a.0.total_cmp(&b.0))
            };
            let phase = g.time * 4.0 + k as f32 * 1.7;
            // With nobody to hunt they circle their master.
            let mut goal = (c.0 + (phase * 0.5).cos() * 34.0, c.1 - 14.0 + (phase * 0.5).sin() * 16.0);
            if let Some((d, f)) = prey {
                goal = f.center();
                if d < 5.0 + f.role.size().1 * 0.4 && s.bite <= 0.0 {
                    s.bite = 0.3;
                    let alive = f.hp > 0.0;
                    f.hp -= 15.0 * might;
                    f.hurt = 0.06;
                    g.fx.burst(s.x, s.y, 4, 60.0, GREEN);
                    // Straight through, and round again.
                    if alive && f.hp <= 0.0 && !f.role.machine() {
                        born.push(f.center());
                    }
                }
            } else if s.t > 0.55 {
                if let Some(m) = g.mobs.nearest(s.x, s.y, 170.0) {
                    goal = m;
                    if (m.0 - s.x).hypot(m.1 - s.y) < 6.0 && s.bite <= 0.0 {
                        s.bite = 0.3;
                        g.mobs.damage_area(s.x, s.y, 6.0, 14.0 * might, Dmg::Blast, &mut g.fx);
                    }
                }
            }
            if s.t > 0.55 {
                let (dx, dy) = (goal.0 - s.x, goal.1 - s.y);
                let d = dx.hypot(dy).max(1.0);
                let turn = if s.bite > 0.0 { 0.4 } else { 5.0 };
                s.vx += (dx / d * 215.0 - s.vx) * (dt * turn).min(1.0);
                s.vy += (dy / d * 215.0 + phase.sin() * 60.0 - s.vy) * (dt * turn).min(1.0);
            }
            s.x += s.vx * dt;
            s.y += s.vy * dt;
            s.tail.rotate_right(1);
            s.tail[0] = (s.x, s.y);
        }
        souls.retain(|s| s.t < 8.0);
        for p in born {
            if souls.len() < 40 {
                souls.push(Soul { x: p.0, y: p.1, vx: 0.0, vy: -110.0, t: 0.0, bite: 0.0, cruel: false, tail: [p; 9] });
            }
        }
        self.souls = souls;
    }

    fn step_chains(&mut self, g: &mut Game, dt: f32) {
        let might = self.might();
        let mut chains = std::mem::take(&mut self.chains);
        for ch in &mut chains {
            ch.t += dt;
            let Some(f) = self.folk.iter_mut().find(|f| f.seed == ch.who) else {
                ch.t = 9.0;
                continue;
            };
            ch.to = f.center();
            if ch.t < 0.18 {
                continue;
            }
            f.hurt = if ch.t < 0.24 { 0.05 } else { f.hurt };
            if f.role.heavy() {
                // Too big to lift, but not to hold.
                f.vx = 0.0;
                f.fire_t = f.fire_t.max(0.4);
                if ch.t > 1.35 && !ch.slammed {
                    ch.slammed = true;
                    f.hp -= 110.0 * might;
                    f.hurt = 0.1;
                    g.fx.shake = 9.0;
                    g.sounds.push(Sfx::Slam);
                }
            } else if ch.t < 1.3 {
                f.held = true;
                f.vx = (g.time * 9.0 + f.seed as f32).sin() * 12.0;
                f.vy = (ch.from.1 - 52.0 - f.y) * 5.0;
            } else if !ch.slammed {
                ch.slammed = true;
                f.held = false;
                f.thrown = 1.5;
                (f.vx, f.vy) = (0.0, 260.0);
                f.hp -= 38.0 * might;
                g.sounds.push(Sfx::Dash);
                self.calm = 0.0;
            }
        }
        chains.retain(|c| c.t < 1.75);
        self.chains = chains;
    }

    fn step_falling(&mut self, g: &mut Game, dt: f32) {
        let might = self.might();
        let mut list = std::mem::take(&mut self.falling);
        list.retain_mut(|m| {
            m.t += dt;
            if m.t < HANG {
                g.fx.shake = g.fx.shake.max(m.t * 5.0);
                return true;
            }
            let k = ((m.t - HANG) / FALL).min(1.0);
            m.at = (m.from.0 + (m.aim.0 - m.from.0) * k, m.from.1 + (m.aim.1 - m.from.1) * k * k);
            if k < 1.0 {
                for _ in 0..7 {
                    let (vx, vy) = (self.rng.rangef(-50.0, 50.0), self.rng.rangef(-120.0, -20.0));
                    let (ox, oy) = (self.rng.rangef(-10.0, 10.0), self.rng.rangef(-10.0, 4.0));
                    let col = if self.rng.chance(0.4) { REALMS[m.realm].col } else { [255, 190, 100] };
                    g.fx.mote(m.at.0 + ox, m.at.1 + oy, vx, vy, 0.7, col, 1.7, -20.0, 0.0);
                }
            }
            // Nothing overhead slows it; near the end it lands on whatever it meets.
            let solid = k > 0.7 && g.world.mat(m.at.0 as i32, m.at.1 as i32 + 9).solid();
            if k < 1.0 && !solid {
                return true;
            }
            let (x, y) = m.at;
            g.fx.explode(&mut g.world, x, y + 6.0, 21, 0.25);
            self.rings.push((x, y, 0.0, 230.0));
            self.rings.push((x, y, -60.0, 190.0));
            for f in &mut self.folk {
                let p = f.center();
                let d = (p.0 - x).hypot(p.1 - y).max(1.0);
                if d < 105.0 && !f.guard() {
                    let s = 1.0 - d / 130.0;
                    f.hp -= if f.hostile() { 260.0 * might * s } else { 20.0 * s };
                    f.hurt = 0.12;
                    if !f.role.heavy() {
                        (f.vx, f.vy, f.thrown) = ((p.0 - x) / d * 320.0 * s, -230.0 * s, 1.6);
                    }
                }
            }
            // Pieces of the other world stay behind.
            let left = [M::Marble, M::Obsidian, M::Ice, M::Wood, M::Brick, M::Crystal][m.realm];
            for _ in 0..90 {
                let (vx, vy) = (self.rng.rangef(-190.0, 190.0), -self.rng.rangef(60.0, 300.0));
                let sh = self.rng.next_u32() as u8;
                g.fx.debris(x, y - 4.0, vx, vy, if sh % 3 == 0 { left } else { M::Rubble }, sh);
            }
            g.fx.flash = 1.0;
            g.fx.shake = 14.0;
            g.fx.hitstop = 0.1;
            g.sounds.push(Sfx::Boom);
            g.sounds.push(Sfx::Thunder);
            self.calm = 0.0;
            self.scare((x, y), 220.0);
            false
        });
        list.append(&mut self.falling);
        self.falling = list;
    }

    /// Giants, on either side. Returns how fast they want to walk.
    pub(super) fn titan(&mut self, g: &mut Game, f: &mut Folk, foes: &[(P2, f32)], doom: P2) -> f32 {
        let (w, h) = f.role.size();
        let feet = (f.x, f.y);
        f.mood = Mood::Fight;
        if f.role == Role::Colossus {
            let near = foes.iter().map(|q| (q.0, (q.0 .0 - f.x).hypot(q.0 .1 - (f.y - h * 0.5)))).min_by(|a, b| a.1.total_cmp(&b.1)).filter(|q| q.1 < 260.0);
            let Some((p, d)) = near else {
                let dx = doom.0 - 46.0 * g.player.facing - f.x;
                return if f.follow && dx.abs() > 14.0 { dx.signum() * dx.abs().min(46.0) } else { 0.0 };
            };
            f.face = (p.0 - f.x).signum();
            if f.fire_t <= 0.0 {
                if d < 42.0 {
                    f.fire_t = 1.1;
                    self.blows.push(Blow { at: (f.x + f.face * 14.0, f.y - 4.0), dmg: 80.0, r: 44.0, foe: false });
                    self.rings.push((feet.0, feet.1, 0.0, 60.0));
                    g.fx.shake = g.fx.shake.max(8.0);
                    g.sounds.push(Sfx::Slam);
                } else {
                    f.fire_t = 1.2;
                    let eye = (f.x + f.face * 5.0, f.y - 47.0);
                    self.beams.push(Beam { a: eye, b: p, t: 0.4, col: GREEN });
                    self.blows.push(Blow { at: p, dmg: 95.0, r: 15.0, foe: false });
                    g.fx.shake = g.fx.shake.max(4.0);
                    g.sounds.push(Sfx::Laser);
                    g.sounds.push(Sfx::Pop);
                }
            }
            return if d > 60.0 { f.face * 34.0 } else { 0.0 };
        }
        // A champion only has eyes for Doom.
        let (dx, dy) = (doom.0 - f.x, doom.1 - (f.y - h * 0.5));
        f.face = if dx >= 0.0 { 1.0 } else { -1.0 };
        let col = REALMS[self.journey.here].col;
        let rage = f.hp < f.role.max_hp() * 0.45;
        if f.fire_t <= 0.0 && !g.player.dead() {
            let head = (f.x + f.face * 7.0, f.y - 44.0);
            let roll = self.rng.f32();
            if dx.abs() < 46.0 && dy.abs() < 44.0 {
                f.fire_t = 1.5;
                self.blows.push(Blow { at: (f.x + f.face * 24.0, f.y - 5.0), dmg: 34.0, r: 36.0, foe: true });
                self.rings.push((f.x + f.face * 24.0, f.y, 0.0, 80.0));
                g.fx.shake = 11.0;
                g.sounds.push(Sfx::Slam);
                g.sounds.push(Sfx::Boom);
            } else if roll < 0.4 {
                f.fire_t = 1.9;
                for _ in 0..5 {
                    self.shoot(head, (doom.0, doom.1 - 12.0), Side::Foe, BoltKind::Rocket, 0.24);
                }
                g.sounds.push(Sfx::Fireball);
            } else if roll < 0.75 {
                // A ring of fire in every direction.
                f.fire_t = 2.1;
                for k in 0..18 {
                    let a = k as f32 / 18.0 * TAU;
                    self.shoot((f.x, f.y - 28.0), (f.x + a.cos() * 50.0, f.y - 28.0 + a.sin() * 50.0), Side::Foe, BoltKind::Rifle, 0.0);
                }
                self.sigil((f.x, f.y - 28.0), 22.0, (1.0, 0.0), col, 0.7);
                g.sounds.push(Sfx::Zap);
            } else {
                f.fire_t = 2.4;
                self.beams.push(Beam { a: head, b: doom, t: 0.45, col });
                self.blows.push(Blow { at: doom, dmg: 24.0, r: 10.0, foe: true });
                g.sounds.push(Sfx::Laser);
                g.sounds.push(Sfx::Thunder);
            }
            if rage {
                f.fire_t *= 0.6;
            }
        }
        if dx.abs() > 30.0 + w * 0.5 { f.face * if rage { 38.0 } else { 24.0 } } else { 0.0 }
    }

    // ---------- drawing ----------

    pub(super) fn draw_under(&self, cv: &mut Canvas, time: f32) {
        for s in &self.sigils {
            draw_sigil(cv, s, time);
        }
        for m in &self.falling {
            let open = (m.t / 0.6).min(1.0) * ((HANG + FALL - m.t) / 0.25).clamp(0.0, 1.0);
            draw_tear(cv, m.from.0, m.from.1, 46.0 * open, 13.0 * open, m.realm, time);
        }
    }

    pub(super) fn draw_over(&self, cv: &mut Canvas, time: f32) {
        for ch in &self.chains {
            let k = (ch.t / 0.18).min(1.0);
            let to = (ch.from.0 + (ch.to.0 - ch.from.0) * k, ch.from.1 + (ch.to.1 - ch.from.1) * k);
            let l = (to.0 - ch.from.0).hypot(to.1 - ch.from.1).max(1.0);
            let sag = if ch.t > 1.3 { 6.0 } else { 1.5 };
            for q in 0..(l * 1.3) as i32 {
                let t = q as f32 / (l * 1.3);
                let (x, y) = (ch.from.0 + (to.0 - ch.from.0) * t, ch.from.1 + (to.1 - ch.from.1) * t + (t * 3.14).sin() * sag);
                let link = q % 5;
                let hot = [[255, 226, 150], [255, 150, 60], [190, 84, 40]][(link / 2).min(2) as usize];
                cv.put(x as i32, y as i32, hot);
                if link < 3 {
                    cv.put(x as i32 + 1, y as i32, mul(hot, 0.7));
                }
            }
        }
        for s in &self.souls {
            let a = (s.t * 3.0).min(1.0) * ((8.0 - s.t) * 1.5).clamp(0.0, 1.0);
            for w in (0..8).rev() {
                let (p, q) = (s.tail[w], s.tail[w + 1]);
                let k = 1.0 - w as f32 / 8.0;
                line(cv, p, q, if w < 3 { [170, 255, 200] } else { [50, 190, 100] }, a * k * 0.75);
                line(cv, (p.0, p.1 + 1.0), (q.0, q.1 + 1.0), [30, 150, 76], a * k * 0.6);
            }
            // A skull, jaw open.
            let f = if s.vx >= 0.0 { 1 } else { -1 };
            let (x, y) = (s.x as i32, s.y as i32);
            for (dy, row) in ["-###-", "#####", "#o#o#", "-###-", "-#-#-"].iter().enumerate() {
                for (dx, c) in row.bytes().enumerate() {
                    if c != b'-' {
                        cv.blend(x + (dx as i32 - 2) * f, y + dy as i32 - 2, if c == b'o' { [6, 40, 20] } else { [222, 255, 232] }, a * 0.95);
                    }
                }
            }
        }
        for b in &self.beams {
            let k = b.t / 0.45;
            for w in -2..=2i32 {
                let c = if w.abs() < 1 { [255, 255, 250] } else { b.col };
                line(cv, (b.a.0, b.a.1 + w as f32), (b.b.0, b.b.1 + w as f32), c, k * if w.abs() < 2 { 0.95 } else { 0.45 });
            }
        }
        for m in self.falling.iter().filter(|m| m.t > 0.35) {
            let r = &REALMS[m.realm];
            let grow = ((m.t - 0.35) / (HANG - 0.35)).min(1.0) * 13.0;
            for dy in -14..=14i32 {
                for dx in -14..=14i32 {
                    let n = value_noise(dx as f32 * 0.3 + 9.0, dy as f32 * 0.3, 21);
                    let d = (dx as f32).hypot(dy as f32) + n * 3.0;
                    if d < grow {
                        let lit = 0.6 + (-(dx + dy) as f32) * 0.02 + n * 0.5;
                        let crack = (value_noise(dx as f32 * 0.25 + time, dy as f32 * 0.25, 22) - 0.5).abs() < 0.05;
                        let c = if crack || d > grow - 1.2 { mul(r.col, 1.2) } else { mul(r.hide[1], lit * 1.2) };
                        cv.put(m.at.0 as i32 + dx, m.at.1 as i32 + dy, c);
                    }
                }
            }
        }
        for b in self.bolts.iter().filter(|b| b.hang > 0.0) {
            // Held in the air, trembling.
            for k in 0..10 {
                let a = k as f32 * 0.628 + time * 7.0;
                cv.blend((b.x + a.cos() * 3.5) as i32, (b.y + a.sin() * 3.5) as i32, [190, 255, 214], 0.8);
            }
        }
    }

    pub(super) fn arcana_lights(&self, p: &Player, add: &mut impl FnMut(f32, f32, [f32; 3])) {
        for s in &self.sigils {
            let k = fade(s) * 1.6;
            let c = [s.col[0] as f32 / 255.0 * k, s.col[1] as f32 / 255.0 * k, s.col[2] as f32 / 255.0 * k];
            for q in 0..12 {
                let (x, y) = on_sigil(s, q as f32 / 12.0 * TAU, s.r);
                add(x, y, c);
            }
        }
        for s in &self.souls {
            add(s.x, s.y, [0.7, 2.6, 1.3]);
        }
        for c in &self.chains {
            add(c.from.0, c.from.1, [2.4, 1.1, 0.4]);
            add((c.from.0 + c.to.0) * 0.5, (c.from.1 + c.to.1) * 0.5, [1.6, 0.8, 0.3]);
        }
        for b in &self.beams {
            for k in 0..=20 {
                let t = k as f32 / 20.0;
                let q = b.t * 9.0 / 255.0;
                add(b.a.0 + (b.b.0 - b.a.0) * t, b.a.1 + (b.b.1 - b.a.1) * t, [b.col[0] as f32 * q, b.col[1] as f32 * q, b.col[2] as f32 * q]);
            }
        }
        for m in &self.falling {
            add(m.at.0, m.at.1, [9.0, 5.0, 2.4]);
            add(m.from.0, m.from.1, [1.0, 4.0, 2.0]);
        }
        if self.ascend > 0.0 && !p.dead() {
            let c = p.center();
            add(c.0, c.1 - 4.0, [3.2, 2.5, 1.1]);
        }
    }
}

fn fade(s: &Sigil) -> f32 {
    (s.t * 6.0).min(1.0) * ((s.life - s.t) * 3.0).clamp(0.0, 1.0)
}

fn on_sigil(s: &Sigil, a: f32, r: f32) -> P2 {
    // Edge-on circles are squashed along the axis; (1, 0) is only squashed a little
    // for the big ones that hang behind him like a halo.
    let squash = if s.axis == (1.0, 0.0) && s.r > 18.0 { 1.0 } else { 0.28 };
    let r = r * (0.6 + 0.4 * (s.t * 5.0).min(1.0));
    let (u, n) = (s.axis, (-s.axis.1, s.axis.0));
    (s.at.0 + u.0 * a.cos() * r * squash + n.0 * a.sin() * r, s.at.1 + u.1 * a.cos() * r * squash + n.1 * a.sin() * r)
}

fn draw_sigil(cv: &mut Canvas, s: &Sigil, time: f32) {
    let al = fade(s);
    let turn = time * 1.4;
    let hot = mul(s.col, 1.5);
    for (r, w) in [(s.r, 0.95), (s.r * 0.8, 0.6), (s.r * 0.36, 0.7)] {
        let n = (r * 7.0).max(12.0) as i32;
        for k in 0..n {
            let p = on_sigil(s, k as f32 / n as f32 * TAU, r);
            cv.blend(p.0.floor() as i32, p.1.floor() as i32, s.col, al * w);
        }
    }
    // Two triangles turning against each other.
    for (dir, base) in [(1.0, 0.0), (-1.0, 0.5)] {
        for k in 0..3 {
            let a = base + dir * turn + k as f32 / 3.0 * TAU;
            line(cv, on_sigil(s, a, s.r * 0.8), on_sigil(s, a + TAU / 3.0, s.r * 0.8), s.col, al * 0.6);
        }
    }
    // Runes round the rim.
    let n = (s.r * 0.9).max(8.0) as i32;
    for k in 0..n {
        let a = k as f32 / n as f32 * TAU - turn * 0.5;
        let h = crate::noise::hash3(k, 3, 5);
        for q in 0..3 {
            if h >> q & 1 == 1 {
                let p = on_sigil(s, a, s.r * (0.85 + q as f32 * 0.05));
                cv.blend(p.0.floor() as i32, p.1.floor() as i32, hot, al);
            }
        }
    }
}

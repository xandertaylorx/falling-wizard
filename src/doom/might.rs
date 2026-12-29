//! Fists, and the twelve greater powers: minds, time, stone, storms and the hand of a god.

use super::*;
use crate::creatures::mul;
use crate::figure::{Act, Brush, Fine, Joints, FINE};
use crate::noise::value_noise;
use std::f32::consts::TAU;

/// A hole to somewhere worse.
pub struct Pit {
    pub x: f32,
    pub y: f32,
    pub t: f32,
    pub life: f32,
    pub r: f32,
    /// Swallows enemies, rather than just showing off.
    pub eat: bool,
}

/// A Doom that isn't there.
pub struct Mirror {
    pub x: f32,
    pub y: f32,
    pub t: f32,
    face: f32,
    fire_t: f32,
}

/// The hand of a god, about to come down.
pub struct Hand {
    x: f32,
    y: f32,
    t: f32,
    hit: bool,
}

/// A blow in progress: which, how long ago it began, and whether it's landed.
pub struct Swing {
    n: u8,
    t: f32,
    hit: bool,
    dir: f32,
}

const SWING: f32 = 0.27;
const NOVA: f32 = 1.15;

impl Reign {

    // ---------- hand to hand ----------

    /// His fists are busy, so he faces who he's hitting rather than the cursor.
    pub fn brawling(&self) -> bool {
        self.swing.is_some() || self.grabbed.is_some()
    }

    fn prey(&self, g: &Game, reach: f32) -> Option<usize> {
        let c = g.player.center();
        let toward = (g.aim.0 - c.0).signum();
        self.folk
            .iter()
            .enumerate()
            .filter(|(_, f)| f.rise <= 0.0 && !f.gone() && (f.hostile() || f.role.civilian() && f.hit(g.aim.0, g.aim.1, 3.0)))
            .map(|(k, f)| {
                let p = f.center();
                (k, (p.0 - c.0).hypot(p.1 - c.1) - f.role.size().0 * 0.4 + if (p.0 - c.0) * toward < -5.0 { 18.0 } else { 0.0 })
            })
            .filter(|q| q.1 < reach)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|q| q.0)
    }

    pub(super) fn melee(&mut self, g: &mut Game, ctl: &Controls, punch: bool, grab: bool) {
        let c = g.player.center();
        if self.grabbed.is_some() {
            if punch || grab {
                self.finish(g, ctl.input.up, ctl.input.down);
            }
            return;
        }
        if grab || (punch && ctl.input.down) {
            let k = self.prey(g, 34.0).filter(|k| {
                let f = &self.folk[*k];
                !f.role.heavy() && !(matches!(f.role, Role::Hero(_)) && f.hp > f.max * 0.6)
            });
            if let Some(k) = k {
                let f = &mut self.folk[k];
                self.grabbed = Some(f.seed);
                self.grab_t = 0.0;
                f.say = Some((["PUT ME DOWN!", "CAN'T... BREATHE...", "PLEASE!", "GHHK--"][(f.seed % 4) as usize], 2.0));
                g.player.facing = if f.x >= c.0 { 1.0 } else { -1.0 };
                g.fx.hitstop = 0.05;
                g.sounds.push(Sfx::Hit);
                let n = self.rng.range(0, 4) as usize;
                self.speak(["PATHETIC.", "LOOK AT ME.", "YOU DARED?", "INSECT."][n]);
                self.calm = 0.0;
                self.scare(c, 70.0);
                return;
            }
            if grab {
                g.sounds.push(Sfx::Tick);
                return;
            }
        }
        if !punch || self.swing.as_ref().is_some_and(|s| s.t < 0.13) {
            return;
        }
        // Jab, cross, kick, and both fists down.
        let n = if ctl.input.up { 2 } else { [0u8, 1, 4, 3][(self.combo % 4) as usize] };
        self.combo += 1;
        self.combo_t = 0.75;
        let mut dir = if g.aim.0 >= c.0 { 1.0 } else { -1.0 };
        if let Some(k) = self.prey(g, 74.0) {
            // He closes the distance himself.
            let p = self.folk[k].center();
            let (dx, dy) = (p.0 - c.0, p.1 - c.1);
            dir = if dx >= 0.0 { 1.0 } else { -1.0 };
            let gap = (dx.abs() - 8.0).max(0.0);
            g.player.vx = dir * (gap * 9.0).min(420.0);
            if !g.player.on_ground {
                g.player.vy = (dy * 7.0).clamp(-300.0, 300.0);
            }
        }
        g.player.facing = dir;
        self.swing = Some(Swing { n, t: 0.0, hit: false, dir });
        g.sounds.push(Sfx::Whoosh);
    }

    /// End it, for whoever is in his grip.
    fn finish(&mut self, g: &mut Game, up: bool, down: bool) {
        let Some(k) = self.grabbed.take().and_then(|s| self.folk.iter().position(|f| f.seed == s)) else { return };
        let c = g.player.center();
        let (dx, dy) = (g.aim.0 - c.0, g.aim.1 - c.1);
        let d = dx.hypot(dy).max(1.0);
        let might = self.might();
        let f = &mut self.folk[k];
        let v = if up { (g.player.facing * 40.0, -430.0) } else if down { (g.player.facing * 60.0, 430.0) } else { (dx / d * 440.0, dy / d * 440.0 - 25.0) };
        (f.vx, f.vy) = v;
        (f.held, f.thrown) = (false, 1.8);
        f.hp -= 42.0 * might;
        f.hurt = 0.12;
        let at = f.center();
        self.swing = Some(Swing { n: if up { 2 } else if down { 3 } else { 0 }, t: 0.05, hit: true, dir: g.player.facing });
        self.slow = 0.28;
        self.hits += 1;
        self.hits_t = 2.4;
        self.rings.push((at.0, at.1, 0.0, 44.0));
        g.fx.burst(at.0, at.1, 44, 220.0, GREEN);
        g.fx.shake = g.fx.shake.max(8.0);
        g.sounds.push(Sfx::Slam);
        g.sounds.push(Sfx::Laser);
        self.calm = 0.0;
        self.scare(at, 110.0);
    }

    pub(super) fn step_melee(&mut self, g: &mut Game, dt: f32) {
        self.combo_t -= dt;
        if self.combo_t <= 0.0 {
            self.combo = 0;
        }
        self.hits_t -= dt;
        if self.hits_t <= 0.0 {
            self.hits = 0;
        }
        self.slow = (self.slow - dt / 0.3).max(0.0);
        let c = g.player.center();
        let feet = g.player.y + g.player.h;
        let might = self.might();
        if let Some(s) = self.grabbed {
            self.grab_t += dt;
            let face = g.player.facing;
            match self.folk.iter_mut().find(|f| f.seed == s) {
                Some(f) if self.grab_t < 7.0 && f.hp > 0.0 && !g.player.dead() => {
                    f.held = true;
                    (f.x, f.y) = (c.0 + face * 6.6, feet - 1.4);
                    (f.vx, f.vy) = (g.player.vx, g.player.vy);
                    f.face = -face;
                }
                Some(f) => {
                    f.held = false;
                    self.grabbed = None;
                }
                None => self.grabbed = None,
            }
        }
        if let Some(mut s) = self.swing.take() {
            s.t += dt;
            if s.t >= 0.07 && !s.hit {
                s.hit = true;
                let at = (c.0 + s.dir * 9.0, c.1 - 1.0);
                let dmg = [30.0, 32.0, 44.0, 74.0, 50.0][s.n as usize] * might;
                let mut landed = 0;
                let mut finisher = false;
                for f in &mut self.folk {
                    let p = f.center();
                    let (w, h) = f.role.size();
                    let near = (p.0 - at.0).abs() < 11.0 + w * 0.5 && (p.1 - at.1).abs() < 9.0 + h * 0.5;
                    if !near || f.rise > 0.0 || f.gone() || !(f.hostile() || f.role.civilian() && f.hit(g.aim.0, g.aim.1, 4.0)) {
                        continue;
                    }
                    f.hp -= dmg;
                    f.hurt = 0.09;
                    f.stun = f.stun.max(0.3);
                    landed += 1;
                    let last = f.hp <= 0.0 || s.n == 3 && f.hp < f.max * 0.3;
                    if !f.role.titan() {
                        let k = if f.role.heavy() { 0.35 } else { 1.0 };
                        let v = match s.n {
                            2 => (s.dir * 40.0, -290.0),
                            3 => (s.dir * 250.0, 190.0),
                            4 => (s.dir * 390.0, -70.0),
                            _ => (s.dir * 60.0, -20.0),
                        };
                        (f.vx, f.vy) = (v.0 * k * if last { 1.4 } else { 1.0 }, v.1 * k);
                        f.thrown = if s.n >= 2 || last { 1.2 } else { 0.16 };
                    }
                    finisher |= last && (s.n >= 2 || f.max > 150.0);
                    for q in 0..16 {
                        let a = (q as f32 - 8.0) * 0.12;
                        let sp = 120.0 + (q * 37 % 90) as f32;
                        g.fx.mote(p.0, p.1, s.dir * a.cos() * sp, a.sin() * sp, 0.25, if q % 3 == 0 { [255, 255, 255] } else { GREEN }, 1.8, 0.0, 1.0);
                    }
                    if self.shock_t > 0.0 {
                        f.hp -= 30.0 * might;
                    }
                }
                g.mobs.damage_area(at.0, at.1, 12.0, dmg, Dmg::Blast, &mut g.fx);
                if landed > 0 {
                    self.hits += landed;
                    self.hits_t = 2.4;
                    self.calm = 0.0;
                    g.fx.hitstop = if finisher { 0.09 } else if s.n >= 3 { 0.06 } else { 0.035 };
                    g.fx.shake = g.fx.shake.max(if s.n >= 2 { 8.0 } else { 3.5 });
                    g.sounds.push(if s.n >= 2 { Sfx::Slam } else { Sfx::Hit });
                    if s.n >= 2 {
                        self.rings.push((at.0, at.1, 0.0, 34.0));
                    }
                    if finisher {
                        self.slow = self.slow.max(0.45);
                    }
                } else if g.world.mat(at.0 as i32, at.1 as i32).solid() {
                    // Walls don't hit back.
                    g.fx.dissolve(&mut g.world, at.0, at.1, if s.n >= 3 { 8 } else { 5 }, 0.85);
                    g.fx.shake = g.fx.shake.max(4.0);
                    g.sounds.push(Sfx::Boom);
                }
                if s.n == 3 && g.player.on_ground {
                    self.shockwave(g, (at.0, feet - 3.0), 40.0, 16.0);
                }
            }
            if s.t < SWING {
                self.swing = Some(s);
            }
        }
        // Whoever he throws takes their friends with them.
        let flying: Vec<(u32, P2, P2)> = self.folk.iter().filter(|f| f.thrown > 0.0 && !f.held && f.vx.hypot(f.vy) > 190.0).map(|f| (f.seed, f.center(), (f.vx, f.vy))).collect();
        for (seed, p, v) in flying {
            for f in self.folk.iter_mut().filter(|f| f.seed != seed && f.hostile() && f.thrown <= 0.0 && !f.role.heavy()) {
                if (f.x - p.0).abs() < 6.0 && (f.center().1 - p.1).abs() < 12.0 {
                    f.hp -= 24.0 * might;
                    f.hurt = 0.09;
                    (f.vx, f.vy, f.thrown) = (v.0 * 0.6, v.1 * 0.4 - 90.0, 1.0);
                    self.hits += 1;
                    self.hits_t = 2.4;
                    g.sounds.push(Sfx::Hit);
                }
            }
        }
    }

    // ---------- the greater powers ----------

    pub(super) fn cast_might(&mut self, g: &mut Game, i: usize, aim: P2, cruel: bool, dt: f32) {
        let c = g.player.center();
        let feet = g.player.y + g.player.h;
        let refund = |g: &mut Game, why: &str| {
            g.toast(why, PALE);
            g.player.mana += POWERS[i].cost;
            g.cooldown = 0.5;
        };
        match i {
            12 => {
                // Into their mind, and out through their eyes.
                let k = self.folk.iter().enumerate().filter(|(_, f)| f.rise <= 0.0 && !f.gone() && !f.turned && !f.role.guard()).map(|(k, f)| (k, (f.x - aim.0).hypot(f.center().1 - aim.1))).filter(|q| q.1 < 32.0).min_by(|a, b| a.1.total_cmp(&b.1)).map(|q| q.0);
                let Some(k) = k else { return refund(g, "NO MIND THERE TO TAKE") };
                if self.folk[k].role.titan() || matches!(self.folk[k].role, Role::Hero(_)) && self.folk[k].hp > self.folk[k].max * 0.5 {
                    return refund(g, "ITS WILL IS TOO STRONG. WEAKEN IT FIRST");
                }
                let mut f = self.folk.remove(k);
                if !matches!(f.role, Role::Hero(_)) {
                    self.count_down(&mut f);
                }
                let at = f.center();
                (f.turned, f.follow, f.turn_t, f.stun) = (true, true, 35.0, 0.6);
                f.say = Some(("I AM... DOOM'S", 2.6));
                if f.role.civilian() {
                    // An ordinary body with a king inside: it fights.
                    let (x, y, seed, job) = (f.x, f.y, f.seed, f.job);
                    f = Folk::new(Role::Rebel, x, y, seed);
                    (f.job, f.turned, f.follow, f.turn_t, f.counted) = (job, true, true, 35.0, true);
                    f.say = Some(("I AM... DOOM'S", 2.6));
                }
                self.folk.push(f);
                self.strike_pose(Pose::Aim, 0.8);
                self.beams.push(Beam { a: (c.0, g.player.y), b: at, t: 0.45, col: GREEN });
                self.sigil((at.0, at.1 - 12.0), 9.0, (0.0, 1.0), GREEN, 1.4);
                self.speak("YOUR BODY IS MINE.");
                g.sounds.push(Sfx::Chime);
                g.sounds.push(Sfx::Freeze);
            }
            13 => {
                let Some(&(x, y, hp)) = self.history.front() else { return };
                for (n, q) in self.history.iter().enumerate() {
                    if n % 4 == 0 {
                        self.ghosts.push((q.0, q.1, g.player.facing, 0.3 + n as f32 * 0.02));
                    }
                }
                (g.player.x, g.player.y, g.player.vx, g.player.vy) = (x, y, 0.0, 0.0);
                g.player.hp = (g.player.hp.max(hp) + 35.0).min(crate::player::MAX_HP);
                self.history.clear();
                self.bolts.retain(|b| b.side != Side::Foe);
                for f in self.folk.iter_mut().filter(|f| f.hostile()) {
                    f.stun = 1.4;
                    f.fire_t = f.fire_t.max(1.6);
                }
                self.cloak.reset();
                self.sigil(g.player.center(), 34.0, (1.0, 0.0), GOLD, 1.4);
                self.sigil(c, 24.0, (1.0, 0.0), GOLD, 0.9);
                self.speak("THAT DID NOT HAPPEN.");
                g.fx.flash = 0.6;
                g.sounds.push(Sfx::Freeze);
                g.sounds.push(Sfx::Whoosh);
            }
            14 => {
                self.strike_pose(Pose::Catch, 0.12);
                let mut n = 0;
                let might = self.might();
                for f in self.folk.iter_mut().filter(|f| (f.hostile() || cruel && f.role.civilian()) && f.rise <= 0.0) {
                    let p = f.center();
                    if n >= 5 || (p.0 - aim.0).hypot(p.1 - aim.1) > 46.0 || (p.0 - c.0).hypot(p.1 - c.1) > 190.0 {
                        continue;
                    }
                    n += 1;
                    f.hp -= 62.0 * might * dt;
                    f.vx *= 0.9;
                    f.fire_t = f.fire_t.max(0.2);
                    let (ox, oy) = (self.rng.rangef(-4.0, 4.0), self.rng.rangef(-7.0, 7.0));
                    let col = if self.rng.chance(0.4) { [255, 255, 240] } else { [150, 255, 120] };
                    g.fx.mote(p.0 + ox, p.1 + oy, (c.0 - p.0) * 2.6, (c.1 - 3.0 - p.1) * 2.6, 0.38, col, 1.9, 0.0, 6.0);
                }
                if n > 0 {
                    g.player.hp = (g.player.hp + 9.0 * n as f32 * dt).min(crate::player::MAX_HP);
                    g.player.mana = (g.player.mana + 16.0 * n as f32 * dt).min(crate::player::MAX_MANA);
                    self.tick -= dt;
                    if self.tick <= 0.0 {
                        self.tick = 0.14;
                        g.sounds.push(Sfx::Zap);
                    }
                }
            }
            15 => {
                self.nova = NOVA;
                self.strike_pose(Pose::Raise, NOVA);
                self.sigil((c.0, feet - 1.0), 40.0, (0.0, 1.0), [190, 220, 255], NOVA + 0.3);
                self.sigil(c, 30.0, (1.0, 0.0), [190, 220, 255], NOVA);
                self.speak("THE POWER COSMIC IS MINE.");
                g.sounds.push(Sfx::Thunder);
            }
            16 => {
                let mut n = 0;
                for f in &mut self.folk {
                    let p = f.center();
                    if (p.0 - aim.0).hypot(p.1 - aim.1) < 62.0 && f.rise <= 0.0 && (f.hostile() || cruel && f.role.civilian()) {
                        f.stone = if f.role.titan() || matches!(f.role, Role::Hero(_)) { 3.0 } else { 9.0 };
                        (f.hurt, f.vx, f.act) = (0.0, 0.0, None);
                        n += 1;
                        for _ in 0..14 {
                            let (vx, vy) = (self.rng.rangef(-30.0, 30.0), self.rng.rangef(-50.0, 10.0));
                            g.fx.mote(p.0, p.1, vx, vy, 0.8, [226, 224, 216], 0.4, 60.0, 0.0);
                        }
                    }
                }
                if n == 0 {
                    return refund(g, "NOTHING THERE TO TURN TO STONE");
                }
                self.strike_pose(Pose::Aim, 0.9);
                self.sigil(aim, 40.0, (1.0, 0.0), [226, 224, 210], 1.0);
                self.speak("BECOME YOUR OWN MONUMENT.");
                g.sounds.push(Sfx::Freeze);
                g.sounds.push(Sfx::Dig);
            }
            17 => {
                self.mirrors.clear();
                self.unseen = 6.5;
                for k in [-62.0, -30.0, 30.0, 62.0f32] {
                    let x = c.0 + k;
                    let mut y = feet;
                    while y > feet - 40.0 && g.world.mat(x as i32, y as i32 - 2).solid() {
                        y -= 1.0;
                    }
                    self.mirrors.push(Mirror { x, y, t: 0.0, face: k.signum(), fire_t: 0.4 + k.abs() * 0.004 });
                    g.fx.burst(x, y - 9.0, 26, 80.0, GREEN);
                }
                self.speak("WHICH OF ME WILL YOU FACE?");
                g.sounds.push(Sfx::Whoosh);
                g.sounds.push(Sfx::Chime);
            }
            18 => {
                self.folk.iter_mut().filter(|f| f.pact).for_each(|f| f.turn_t = f.turn_t.min(0.1));
                for k in 0..5 {
                    let x = aim.0 + (k as f32 - 2.0) * 13.0;
                    let n = self.folk.len();
                    self.raise(g, Role::Fiend(1), x);
                    if self.folk.len() > n {
                        let f = self.folk.last_mut().unwrap();
                        (f.turned, f.follow, f.pact, f.counted, f.turn_t) = (true, true, true, true, 26.0);
                        let y = f.y;
                        self.pits.push(Pit { x, y, t: 0.0, life: 1.1, r: 7.0, eat: false });
                    }
                }
                self.strike_pose(Pose::Raise, 1.3);
                self.speak("COLLECT WHAT YOU OWE ME.");
                g.fx.shake = 8.0;
                g.sounds.push(Sfx::Thunder);
                g.sounds.push(Sfx::Fireball);
            }
            19 => {
                let y = g.world.surface_at(aim.0 as i32) as f32;
                let y = if (y - aim.1).abs() < 70.0 { y } else { aim.1 + 6.0 };
                self.pits.push(Pit { x: aim.0, y, t: 0.0, life: 3.0, r: 30.0, eat: true });
                self.strike_pose(Pose::Aim, 1.0);
                self.speak("BEGONE.");
                g.sounds.push(Sfx::Thunder);
                g.sounds.push(Sfx::Whoosh);
                self.scare((aim.0, y), 120.0);
            }
            20 => {
                self.shock_t = 14.0;
                self.sigil(c, 18.0, (1.0, 0.0), [130, 210, 255], 0.8);
                self.speak("TOUCH ME AND BURN.");
                g.sounds.push(Sfx::Zap);
                g.sounds.push(Sfx::Thunder);
            }
            21 => {
                self.storm_t = 9.0;
                self.strike_pose(Pose::Sky, 1.6);
                self.sigil((c.0, g.player.y - 16.0), 34.0, (0.0, 1.0), [190, 170, 255], 2.4);
                self.speak("THE SKY IS MY WEAPON.");
                g.sounds.push(Sfx::Thunder);
            }
            22 => {
                self.magnet = Some((aim, 0.0));
                self.strike_pose(Pose::Raise, 1.5);
                self.speak("IRON OBEYS.");
                g.sounds.push(Sfx::Freeze);
                g.sounds.push(Sfx::Dash);
            }
            _ => {
                let y = g.world.surface_at(aim.0 as i32) as f32;
                self.hands.push(Hand { x: aim.0, y: if (y - aim.1).abs() < 90.0 { y } else { aim.1 + 8.0 }, t: 0.0, hit: false });
                self.strike_pose(Pose::Sky, 1.1);
                self.speak("I AM YOUR GOD NOW.");
                g.sounds.push(Sfx::Thunder);
                self.scare(aim, 170.0);
            }
        }
    }

    pub(super) fn step_might(&mut self, g: &mut Game, dt: f32) {
        let c = g.player.center();
        let feet = g.player.y + g.player.h;
        let might = self.might();
        self.unseen = (self.unseen - dt).max(0.0);
        if self.calm < 0.5 {
            self.recent = 30.0;
        }
        self.recent -= dt;
        for s in &mut self.shouts {
            s.3 -= dt;
        }
        self.shouts.retain(|s| s.3 > 0.0);
        for s in &mut self.trails {
            s.3 -= dt;
        }
        self.trails.retain(|s| s.3 > 0.0);
        if let Some((_, t)) = &mut self.intro_card {
            *t += dt;
            if *t > 3.2 {
                self.intro_card = None;
            }
        }
        // Four seconds of the past, always within reach.
        self.hist_t -= dt;
        if self.hist_t <= 0.0 && !g.player.dead() {
            self.hist_t = 0.1;
            self.history.push_back((g.player.x, g.player.y, g.player.hp));
            if self.history.len() > 40 {
                self.history.pop_front();
            }
        }
        // What he took from the heroes.
        if self.van.stole(1) {
            g.player.hp = (g.player.hp + 4.0 * dt).min(crate::player::MAX_HP);
        }
        // Marble shatters at the first knock.
        for f in self.folk.iter_mut().filter(|f| f.stone > 0.0 && f.hurt > 0.0) {
            f.stone = if f.role.heavy() || matches!(f.role, Role::Hero(_)) { 0.0 } else { f.stone };
            f.hp -= if f.stone > 0.0 { 9999.0 } else { 220.0 * might };
            let p = f.center();
            g.fx.burst(p.0, p.1, 26, 140.0, [226, 224, 216]);
            g.sounds.push(Sfx::Dig);
        }

        if self.shock_t > 0.0 {
            self.shock_t -= dt;
            self.shock_tick -= dt;
            if self.shock_tick <= 0.0 {
                self.shock_tick = 0.16;
                let near: Vec<usize> = (0..self.folk.len()).filter(|k| self.folk[*k].hostile() && (self.folk[*k].center().0 - c.0).hypot(self.folk[*k].center().1 - c.1) < 48.0).take(3).collect();
                for k in &near {
                    let p = self.folk[*k].center();
                    self.arc(c, p, [140, 214, 255]);
                    let f = &mut self.folk[*k];
                    f.hp -= 17.0 * might;
                    f.hurt = 0.06;
                    f.stun = f.stun.max(0.12);
                }
                if near.is_empty() {
                    let a = self.rng.rangef(0.0, TAU);
                    self.arc((c.0 + a.cos() * 4.0, c.1 + a.sin() * 8.0), (c.0 + a.cos() * 13.0, c.1 + a.sin() * 15.0), [140, 214, 255]);
                } else {
                    g.sounds.push(Sfx::Zap);
                }
            }
        }

        if self.storm_t > 0.0 {
            self.storm_t -= dt;
            self.storm_tick -= dt;
            if self.storm_tick <= 0.0 {
                self.storm_tick = self.rng.rangef(0.16, 0.34);
                let foes: Vec<P2> = self.folk.iter().filter(|f| f.hostile() && f.rise <= 0.0 && (f.x - c.0).abs() < 175.0).map(|f| f.center()).collect();
                let at = if foes.is_empty() || self.rng.chance(0.15) {
                    let x = c.0 + self.rng.rangef(-150.0, 150.0);
                    (x, g.world.surface_at(x as i32) as f32)
                } else {
                    foes[self.rng.range(0, foes.len() as i32) as usize]
                };
                let top = (at.0 + self.rng.rangef(-40.0, 40.0), g.cam.1 - 110.0);
                self.arc(top, at, [214, 196, 255]);
                self.arc(top, at, [150, 130, 255]);
                for f in &mut self.folk {
                    let p = f.center();
                    if f.hostile() && (p.0 - at.0).hypot(p.1 - at.1) < 15.0 {
                        f.hp -= 62.0 * might;
                        f.hurt = 0.1;
                        f.stun = f.stun.max(0.4);
                    }
                }
                g.mobs.damage_area(at.0, at.1, 14.0, 50.0, Dmg::Lightning, &mut g.fx);
                g.fx.burst(at.0, at.1, 22, 150.0, [214, 200, 255]);
                g.fx.flash = g.fx.flash.max(0.12);
                g.fx.shake = g.fx.shake.max(4.0);
                g.sounds.push(Sfx::Thunder);
                self.calm = 0.0;
            }
        }

        if self.nova > 0.0 {
            let before = self.nova;
            self.nova -= dt;
            let k = 1.0 - self.nova / NOVA;
            for _ in 0..5 {
                let (a, r) = (self.rng.rangef(0.0, TAU), self.rng.rangef(40.0, 95.0));
                let col = if self.rng.chance(0.5) { [255, 255, 255] } else { [150, 190, 255] };
                g.fx.mote(c.0 + a.cos() * r, c.1 + a.sin() * r, -a.cos() * r * 2.4, -a.sin() * r * 2.4, 0.4, col, 2.0, 0.0, 0.0);
            }
            (g.player.vx, g.player.vy) = (g.player.vx * 0.8, -14.0);
            g.fx.shake = g.fx.shake.max(k * 7.0);
            if before > 0.0 && self.nova <= 0.0 {
                self.shockwave(g, c, 240.0, 190.0 * might);
                for r in [200.0, 160.0, 120.0] {
                    self.rings.push((c.0, c.1, r * 0.1 - 20.0, r));
                }
                // Everything standing near him simply stops being there.
                for k in 0..14 {
                    let a = k as f32 / 14.0 * TAU;
                    let p = (c.0 + a.cos() * 52.0, c.1 + a.sin() * 44.0);
                    if p.1 < feet - 4.0 {
                        g.fx.dissolve(&mut g.world, p.0, p.1, 13, 0.9);
                    }
                    for q in 0..7 {
                        let s = 120.0 + q as f32 * 46.0;
                        g.fx.mote(c.0, c.1, a.cos() * s, a.sin() * s, 0.8, if q % 2 == 0 { [255, 255, 255] } else { [160, 200, 255] }, 2.4, 0.0, 0.0);
                    }
                }
                g.fx.flash = 1.0;
                g.fx.shake = 14.0;
                g.fx.hitstop = 0.1;
                self.slow = 0.6;
                g.sounds.push(Sfx::Boom);
                g.sounds.push(Sfx::Thunder);
            }
        }

        if let Some((at, t)) = &mut self.magnet {
            *t += dt;
            let (at, t) = (*at, *t);
            let hold = t < 1.35;
            for f in self.folk.iter_mut().filter(|f| f.hostile() && !f.role.titan() && f.rise <= 0.0) {
                let p = f.center();
                let d = (p.0 - at.0).hypot(p.1 - at.1);
                if d > 125.0 {
                    continue;
                }
                if hold {
                    f.held = true;
                    let a = f.seed as f32 + g.time * 5.0;
                    let goal = (at.0 + a.cos() * 9.0, at.1 - 12.0 + a.sin() * 7.0 + f.role.size().1 * 0.5);
                    (f.vx, f.vy) = (((goal.0 - f.x) * 5.0).clamp(-330.0, 330.0), ((goal.1 - f.y) * 5.0).clamp(-330.0, 330.0));
                } else {
                    f.held = false;
                    f.hp -= might * if f.role.machine() { 260.0 } else { 80.0 };
                    f.hurt = 0.12;
                    let d = d.max(1.0);
                    (f.vx, f.vy, f.thrown) = ((p.0 - at.0) / d * 330.0, (p.1 - at.1) / d * 220.0 - 140.0, 1.5);
                }
            }
            if hold {
                // Railings, lamps and gutters come too.
                for _ in 0..9 {
                    let (a, r) = (self.rng.rangef(0.0, TAU), self.rng.rangef(14.0, 85.0));
                    let (x, y) = (at.0 + a.cos() * r, at.1 + a.sin() * r);
                    g.fx.mote(x, y, -a.cos() * r * 2.4, -a.sin() * r * 2.4, 0.4, if self.rng.chance(0.3) { GREEN } else { [156, 164, 178] }, 0.9, 0.0, 0.0);
                    if g.world.back(x as i32, y as i32) == M::Steel {
                        g.world.set_back(x as i32, y as i32, M::Empty);
                    }
                }
                g.fx.shake = g.fx.shake.max(t * 4.0);
            } else {
                self.magnet = None;
                self.rings.push((at.0, at.1 - 12.0, 0.0, 120.0));
                for k in 0..50 {
                    let a = k as f32 * 0.1257;
                    let s = self.rng.rangef(120.0, 280.0);
                    g.fx.debris(at.0, at.1 - 12.0, a.cos() * s, a.sin() * s - 60.0, M::Metal, (k * 5) as u8);
                }
                g.fx.shake = 11.0;
                g.fx.flash = g.fx.flash.max(0.3);
                g.sounds.push(Sfx::Slam);
                g.sounds.push(Sfx::Boom);
            }
        }

        // Holes in the world.
        let mut pits = std::mem::take(&mut self.pits);
        for p in &mut pits {
            p.t += dt;
            if !p.eat {
                continue;
            }
            let mut list = std::mem::take(&mut self.folk);
            for f in list.iter_mut().filter(|f| !f.guard() && f.rise <= 0.0 && !f.gone()) {
                let (dx, dy) = (p.x - f.x, p.y - f.y);
                if dx.abs() > p.r * 1.8 || dy.abs() > 70.0 || p.t < 0.3 || p.t > p.life - 0.3 {
                    continue;
                }
                if f.role.titan() {
                    f.hp -= 90.0 * might * dt;
                    continue;
                }
                if f.hostile() || dx.abs() < p.r * 0.8 {
                    f.vx = dx * 5.0;
                    f.thrown = f.thrown.max(0.2);
                    f.vy += 200.0 * dt;
                }
                if dx.abs() < p.r * 0.45 && dy.abs() < 9.0 {
                    if matches!(f.role, Role::Hero(_)) {
                        f.hp -= 190.0;
                        (f.vx, f.vy, f.thrown) = (0.0, -330.0, 1.4);
                    } else {
                        if f.hostile() {
                            self.count_down(f);
                            self.kills += 1;
                        }
                        g.fx.burst(f.x, p.y - 2.0, 20, 90.0, [190, 110, 255]);
                        self.shouts.push((f.x, p.y - 16.0, "AAAAAAAH!", 0.9));
                        (f.hp, f.mood) = (-999.0, Mood::Arrested);
                        g.sounds.push(Sfx::Pop);
                    }
                }
            }
            list.append(&mut self.folk);
            self.folk = list;
        }
        pits.retain(|p| p.t < p.life);
        pits.append(&mut self.pits);
        self.pits = pits;

        // Copies shoot like the real thing.
        let mut mirrors = std::mem::take(&mut self.mirrors);
        for m in &mut mirrors {
            m.t += dt;
            m.fire_t -= dt;
            let at = (m.x, m.y - 12.0);
            if let Some(p) = self.folk.iter().filter(|f| f.hostile()).map(|f| f.center()).min_by(|a, b| (a.0 - at.0).hypot(a.1 - at.1).total_cmp(&(b.0 - at.0).hypot(b.1 - at.1))).filter(|p| (p.0 - at.0).abs() < 200.0) {
                m.face = if p.0 >= m.x { 1.0 } else { -1.0 };
                if m.fire_t <= 0.0 {
                    m.fire_t = 0.34;
                    self.shoot(at, p, Side::Doom, BoltKind::Blast, 0.04);
                    g.sounds.push(Sfx::Laser);
                }
            }
        }
        mirrors.retain(|m| m.t < 7.0);
        self.mirrors = mirrors;

        let mut hands = std::mem::take(&mut self.hands);
        for h in &mut hands {
            h.t += dt;
            if h.t >= 0.62 && !h.hit {
                h.hit = true;
                let at = (h.x, h.y - 6.0);
                g.fx.explode(&mut g.world, h.x, h.y - 2.0, 15, 0.0);
                for f in &mut self.folk {
                    let p = f.center();
                    let d = (p.0 - at.0).abs();
                    if d < 48.0 && (p.1 - at.1).abs() < 70.0 && !f.guard() {
                        f.hp -= if f.hostile() { 340.0 * might * (1.0 - d / 90.0) } else { 25.0 };
                        f.hurt = 0.14;
                        if !f.role.titan() {
                            (f.vx, f.vy, f.thrown) = ((p.0 - at.0).signum() * 210.0, -210.0, 1.4);
                        }
                    }
                }
                self.rings.push((at.0, at.1, 0.0, 190.0));
                self.rings.push((at.0, at.1, -40.0, 150.0));
                g.fx.flash = 0.6;
                g.fx.shake = 14.0;
                g.fx.hitstop = 0.09;
                self.slow = self.slow.max(0.35);
                self.calm = 0.0;
                g.sounds.push(Sfx::Boom);
                g.sounds.push(Sfx::Slam);
            }
        }
        hands.retain(|h| h.t < 1.6);
        self.hands = hands;
    }

    /// Settle Doom's own limbs into whatever he's doing.
    pub(super) fn pose_body(&mut self, g: &Game, dt: f32) {
        let p = &g.player;
        let c = p.center();
        let aim = ((g.aim.0 - c.0) * p.facing, g.aim.1 - (c.1 - 6.0));
        let posing = self.pose_t > 0.0;
        let k = 1.0 - self.pose_t / self.pose_len.max(0.01);
        let crossing = self.journey.cross.is_some();
        let flying = crossing || p.broom || p.boosting;
        let base = if self.slamming && !p.on_ground {
            Act::Landed
        } else if flying {
            let (vx, vy) = (p.vx * p.facing, p.vy);
            Act::Fly(if p.boosting || crossing { (vx / 340.0).clamp(-0.4, 1.0) } else { (vx / 160.0 * 0.42).clamp(-0.4, 0.5) }, (vy / 300.0).clamp(-0.8, 0.8))
        } else if !p.on_ground {
            Act::Fall
        } else if p.vx.abs() > 85.0 {
            Act::Run(p.walk_t * 0.75)
        } else if p.vx.abs() > 4.0 {
            Act::Walk(p.walk_t * 0.75)
        } else if self.still > 3.5 {
            Act::Fold
        } else {
            Act::Stand
        };
        let mut speed = 15.0;
        let act = if self.sitting {
            Act::Sit
        } else if let Some(s) = &self.swing {
            speed = 45.0;
            Act::Punch(s.n, (s.t / SWING).min(1.0))
        } else if self.grabbed.is_some() {
            Act::Grab((self.grab_t * 4.0).min(1.0))
        } else if self.land_t > 0.0 && p.on_ground {
            speed = 40.0;
            Act::Landed
        } else if posing && !flying {
            speed = 24.0;
            match self.pose {
                Pose::Aim => Act::Aim(aim),
                Pose::Both => Act::Both(aim),
                Pose::Sky => Act::Sky,
                Pose::Raise => Act::Raise(k),
                Pose::Catch => Act::Catch,
                Pose::Tear => Act::Tear(k),
                Pose::None => base,
            }
        } else {
            base
        };
        let mut j = Joints::of(act, g.time);
        let arms = posing || self.aiming > 0.0;
        if arms && !self.sitting && self.swing.is_none() && self.grabbed.is_none() && (flying || !posing) {
            // Legs keep doing what they were; the arm follows the cursor.
            let (s, co) = j.rot.sin_cos();
            let turned = |u: P2| (u.0 * co + u.1 * s, u.1 * co - u.0 * s);
            let l = aim.0.hypot(aim.1).max(0.1);
            let u = turned((aim.0 / l, aim.1 / l));
            let hold = |j: &Joints, i: usize, u: P2, d: f32| {
                let q = j.shoulder(i);
                (q.0 + u.0 * d, q.1 + u.1 * d)
            };
            match if posing { self.pose } else { Pose::Aim } {
                Pose::Sky => j.hand[0] = hold(&j, 0, turned((0.15, -1.0)), 6.2),
                Pose::Raise => {
                    j.hand[0] = hold(&j, 0, turned((0.8, 0.1)), 6.2);
                    j.hand[1] = hold(&j, 1, turned((-0.8, 0.1)), 6.2);
                }
                Pose::Both => {
                    j.hand[0] = hold(&j, 0, u, 6.2);
                    j.hand[1] = hold(&j, 1, u, 6.2);
                }
                _ => {
                    // The gauntlet kicks with every shot.
                    let kick = (g.cooldown * 12.0).clamp(0.0, 1.0) * 1.4;
                    j.hand[0] = hold(&j, 0, u, 6.2 - kick);
                }
            }
        }
        if dt > 0.0 {
            self.j.toward(&j, 1.0 - (-dt * speed).exp());
        }
        let (cx, feet) = self.stand(p, g.time);
        let (s, co) = self.j.rot.sin_cos();
        let h = self.j.hip;
        let (dx, dy) = (self.j.chest.0 - h.0, self.j.chest.1 - 0.6 - h.1);
        let neck = (h.0 + dx * co - dy * s, h.1 + dx * s + dy * co);
        let w = look::Wearer { neck: (cx + neck.0 * p.facing, feet + neck.1), hip: (cx + h.0 * p.facing, feet + h.1), feet, face: p.facing, grounded: p.on_ground && !crossing, sitting: self.sitting };
        let wind = if crossing { -260.0 } else { g.weather.wind_now() * 1.3 };
        self.cloak.step(&w, &g.world, wind, g.time, dt);
    }

    /// Where his feet are drawn: great workings lift him off the ground.
    pub(super) fn stand(&self, p: &Player, time: f32) -> P2 {
        let k = 1.0 - self.pose_t / self.pose_len.max(0.01);
        let lift = if self.pose_t > 0.0 && matches!(self.pose, Pose::Raise | Pose::Tear | Pose::Sky) && p.on_ground { (k * 6.0).min(1.0) * (self.pose_t * 4.0).min(1.0) * (3.5 + (time * 4.0).sin()) } else { 0.0 };
        (p.x + p.w * 0.5, p.y + p.h - lift + if self.sitting { 1.0 } else { 0.0 })
    }

    pub(super) fn style(&self, time: f32) -> look::Style {
        let busy = self.aiming > 0.0 || self.pose_t > 0.0 || self.swing.is_some() || self.shock_t > 0.0;
        look::Style { holy: self.ascend > 0.0 && (self.ascend > 2.0 || (time * 12.0) as i32 % 2 == 0), rune: if busy { 1.0 } else { 0.16 }, time }
    }

    pub(super) fn draw_doom(&self, fine: &mut Fine, p: &Player, time: f32) {
        let at = self.stand(p, time);
        let mut b = Brush::new(24.0, 36.0, 22.0, FINE as f32, p.facing);
        look::doom(&mut b, &self.j, Some((&self.cloak, at)), &self.style(time));
        let wash = if p.hurt_flash > 0.0 {
            Some(([255, 90, 80], 0.45))
        } else if self.unseen > 0.0 {
            Some(([20, 60, 40], 0.6))
        } else {
            None
        };
        b.stamp(fine, at.0, at.1, 1.0e8, wash);
    }

    /// Beneath everyone's feet, and in the sky behind them.
    pub(super) fn draw_might(&self, cv: &mut Canvas, fine: &mut Fine, p: &Player, time: f32) {
        for q in &self.pits {
            let k = (q.t * 5.0).min(1.0) * ((q.life - q.t) * 4.0).clamp(0.0, 1.0);
            let (rx, ry) = (q.r * k, (q.r * 0.24 * k).max(1.0));
            for dy in -(ry as i32) - 3..=ry as i32 + 3 {
                for dx in -(rx as i32) - 3..=rx as i32 + 3 {
                    let d = (dx as f32 / rx.max(1.0)).hypot(dy as f32 / ry);
                    let (x, y) = ((q.x + dx as f32) as i32, (q.y + dy as f32) as i32);
                    let sw = value_noise(dx as f32 * 0.16 + time * 4.0, dy as f32 * 0.5 - time * 2.0, 88);
                    if d < 0.72 {
                        cv.put(x, y, if sw > 0.72 { [96, 40, 150] } else { [8, 2, 16] });
                    } else if d < 1.0 {
                        cv.put(x, y, if sw > 0.5 { [236, 190, 255] } else { [170, 80, 240] });
                    } else if d < 1.25 {
                        cv.blend(x, y, [150, 70, 220], (1.25 - d) * 2.0);
                    }
                }
            }
            // Arms, reaching up.
            if q.eat {
                for n in 0..7 {
                    let a = n as f32 * 0.9 + time * 0.8;
                    let x = q.x + a.sin() * rx * 0.7;
                    let l = (8.0 + (time * 5.0 + n as f32 * 2.0).sin() * 6.0) * k;
                    let bend = (time * 3.0 + n as f32).sin() * 4.0;
                    line(cv, (x, q.y), (x + bend, q.y - l), [70, 24, 110], 0.9);
                    line(cv, (x + bend, q.y - l), (x + bend * 1.6 + 2.0, q.y - l - 3.0), [190, 110, 255], 0.8);
                }
            }
        }
        if self.nova > 0.0 {
            let c = p.center();
            let k = 1.0 - self.nova / NOVA;
            let r = 8.0 + k * 26.0;
            for dy in -36..=36i32 {
                for dx in -36..=36i32 {
                    let d = (dx as f32).hypot(dy as f32);
                    if d < r {
                        let n = value_noise(dx as f32 * 0.15 + time * 3.0, dy as f32 * 0.15 - time * 2.0, 90);
                        let star = crate::noise::hash3(dx + (time * 3.0) as i32, dy, 91) % 46 == 0;
                        let c2 = if star { [255, 255, 255] } else { crate::render::lerp3([40, 20, 110], [140, 190, 255], n) };
                        cv.blend(c.0 as i32 + dx, c.1 as i32 + dy, c2, (0.25 + (d / r).powi(3) * 0.75) * (0.4 + k * 0.6));
                    }
                }
            }
        }
        if let Some((at, t)) = &self.magnet {
            for n in 0..5 {
                let r = ((1.0 - (t * 0.9 + n as f32 * 0.2).fract()) * 95.0).max(2.0);
                for q in 0..(r * 3.0) as i32 {
                    let a = q as f32 / (r * 3.0) * TAU;
                    cv.blend((at.0 + a.cos() * r) as i32, (at.1 - 12.0 + a.sin() * r * 0.7) as i32, [150, 220, 190], 0.45 * (1.0 - r / 110.0));
                }
            }
        }
        for &(x, y, face, life, hero) in &self.trails {
            let col = heroes::HEROES[hero].col;
            for dy in 0..16 {
                for dx in -2..=2 {
                    if (dy + dx) % 2 == 0 {
                        cv.blend((x + dx as f32 - face * (16 - dy) as f32 * 0.12) as i32, (y as i32) - dy, col, life * 1.6);
                    }
                }
            }
        }
        for m in &self.mirrors {
            let gone = m.t > 6.5 && (time * 30.0) as i32 % 2 == 0;
            if gone {
                continue;
            }
            let mut b = Brush::new(12.0, 25.0, 4.0, FINE as f32, m.face);
            look::doom(&mut b, &Joints::of(Act::Aim((1.0, 0.0)), time + m.x), None, &look::Style { holy: false, rune: 1.0, time });
            b.stamp(fine, m.x, m.y, 1.0e8, Some(([90, 255, 150], 0.3 + (time * 7.0 + m.x).sin() * 0.1)));
        }
        for h in &self.hands {
            // A gauntlet the size of a house, made of his will.
            let k = if h.t < 0.62 { (h.t / 0.62).powi(3) } else { 1.0 - ((h.t - 0.85) / 0.75).clamp(0.0, 1.0) * 0.5 };
            let fade = if h.t > 1.0 { 1.0 - (h.t - 1.0) / 0.6 } else { (h.t * 5.0).min(1.0) };
            let y = h.y - (1.0 - k) * 170.0;
            let mut b = Brush::new(42.0, 120.0, 4.0, 1.0, 1.0);
            let (g0, g1) = ([70, 190, 116], [46, 140, 84]);
            b.limb((0.0, -120.0), (0.0, -48.0), 15.0, 13.0, g1, 0.6);
            b.limb((-9.0, -52.0), (9.0, -52.0), 9.0, 9.0, g0, 0.9);
            b.limb((-8.0, -38.0), (8.0, -38.0), 15.0, 15.0, g0, 0.6);
            for (n, x) in [-18.0, -7.0, 5.0, 16.0f32].iter().enumerate() {
                let drop = [3.0, 0.0, 1.0, 4.0][n];
                b.limb((*x, -28.0), (x * 1.15, -14.0 - drop), 6.2, 5.6, g0, 0.8);
                b.limb((x * 1.15, -14.0 - drop), (x * 0.95, -4.0 - drop), 5.4, 4.0, g1, 0.8);
                b.ball((x * 1.1, -20.0), 6.4, 4.4, g0, 1.0);
            }
            b.limb((22.0, -40.0), (29.0, -22.0), 6.0, 4.6, g1, 0.8);
            for v in 0..b.h {
                for u in 0..b.w {
                    let q = b.px[(v * b.w + u) as usize];
                    if q[3] > 0 {
                        let rune = value_noise(u as f32 * 0.13, v as f32 * 0.13 - time * 2.0, 93);
                        let c = if (rune - 0.5).abs() < 0.03 { [236, 255, 242] } else { [q[0], q[1], q[2]] };
                        cv.blend((h.x - b.o.0) as i32 + u, (y - b.o.1) as i32 + v, c, fade * 0.86);
                    }
                }
            }
        }
        if self.shock_t > 0.0 {
            let c = p.center();
            for n in 0..3 {
                let a = time * (9.0 + n as f32 * 2.0) + n as f32 * 2.1;
                for q in 0..9 {
                    let s = a + q as f32 * 0.12;
                    cv.blend((c.0 + s.cos() * 11.0) as i32, (c.1 + s.sin() * 13.0) as i32, mul([170, 226, 255], 1.0 - q as f32 * 0.07), 0.9 - q as f32 * 0.09);
                }
            }
        }
    }

    pub(super) fn might_lights(&self, p: &Player, add: &mut impl FnMut(f32, f32, [f32; 3])) {
        let c = p.center();
        for q in &self.pits {
            for k in -2..=2 {
                add(q.x + k as f32 * q.r * 0.35, q.y - 2.0, [2.0, 0.9, 3.2]);
            }
        }
        if self.nova > 0.0 {
            let k = (1.0 - self.nova / NOVA) * 9.0;
            add(c.0, c.1, [2.0 + k, 2.6 + k, 4.0 + k]);
        }
        if self.shock_t > 0.0 {
            add(c.0, c.1, [0.6, 1.4, 2.4]);
        }
        for m in &self.mirrors {
            add(m.x, m.y - 10.0, [0.3, 1.3, 0.6]);
        }
        for h in &self.hands {
            let k = (h.t / 0.62).min(1.0).powi(3);
            for q in 0..5 {
                add(h.x - 16.0 + q as f32 * 8.0, h.y - (1.0 - k) * 170.0 - 20.0, [1.0, 4.2, 2.0]);
            }
        }
        if let Some((at, _)) = &self.magnet {
            add(at.0, at.1 - 12.0, [1.0, 3.0, 2.0]);
        }
        for f in &self.folk {
            if let Role::Hero(i) = f.role {
                let c = heroes::HEROES[i as usize].col;
                let k = if i == 0 { 80.0 } else { 220.0 };
                add(f.x, f.center().1, [c[0] as f32 / k, c[1] as f32 / k, c[2] as f32 / k]);
            }
        }
    }
}

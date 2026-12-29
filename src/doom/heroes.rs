//! The Vanguard: five heroes who think Morvenia would be better off without its king.
//! They hunt him, run when they're losing, and come back stronger.

use super::*;
use crate::creatures::mul;
use crate::figure::{bend, Act, Brush, Joints, GLOW};

pub struct Hero {
    pub name: &'static str,
    pub title: &'static str,
    pub col: Rgb,
    arrive: [&'static str; 3],
    taunts: [&'static str; 4],
    escape: &'static str,
    beaten: &'static str,
    serve: &'static str,
    /// What Doom gains by taking it from them.
    pub gift: &'static str,
}

pub static HEROES: [Hero; 5] = [
    Hero {
        name: "EMBERWING",
        title: "THE LIVING FLAME",
        col: [255, 150, 50],
        arrive: ["NICE CASTLE. BE A SHAME IF IT CAUGHT FIRE", "MISS ME, TIN MAN?", "I'VE BEEN SAVING THIS HEAT FOR YOU"],
        taunts: ["TOO SLOW!", "FEEL THAT?", "BURN, YOUR MAJESTY!", "IS THAT CAPE FIREPROOF?"],
        escape: "OKAY... OW. ROUND TWO SOON!",
        beaten: "CAN'T... FEEL THE FIRE...",
        serve: "I BURN FOR DOOM",
        gift: "HELLFIRE BURNS TWICE AS HOT",
    },
    Hero {
        name: "GRANITE JACK",
        title: "THE WALKING QUARRY",
        col: [214, 160, 100],
        arrive: ["TIME SOMEBODY KNOCKED YOU DOWN A PEG", "BACK FOR MORE, BUCKETHEAD", "I'M GONNA FOLD YA LIKE A LAWN CHAIR"],
        taunts: ["HOLD STILL!", "THAT TICKLED", "HERE COMES THE BIG ONE", "THAT ALL YOU GOT?"],
        escape: "THIS AIN'T OVER, TIN PANTS",
        beaten: "GO ON THEN. FINISH IT",
        serve: "WHATEVER YOU SAY, BOSS",
        gift: "YOUR ARMOUR MENDS ITSELF",
    },
    Hero {
        name: "VOLTLINE",
        title: "FASTER THAN THUNDER",
        col: [110, 220, 255],
        arrive: ["BLINK AND YOU'LL LOSE", "I RAN ROUND THE WORLD TO WARM UP", "THIS TIME I'M NOT HOLDING BACK"],
        taunts: ["BEHIND YOU!", "YAWN", "TAG!", "TRY TO KEEP UP"],
        escape: "GOTTA RUN!",
        beaten: "MY LEGS... I CAN'T...",
        serve: "ALREADY DONE, MY LORD",
        gift: "EVERY POWER READIES FASTER",
    },
    Hero {
        name: "MIRELLE THE GREY",
        title: "THE RIVAL SORCERESS",
        col: [220, 110, 255],
        arrive: ["YOU STOLE THAT MAGIC FROM MY ORDER", "I SAW THIS NIGHT IN THE GLASS", "YOUR SPELLS ARE BORROWED. MINE ARE NOT"],
        taunts: ["CRUDE.", "YOU NEVER DID LISTEN", "ANOTHER STOLEN TRICK", "BE UNMADE!"],
        escape: "THE GLASS SHOWS ANOTHER DAY",
        beaten: "SO THIS WAS THE NIGHT I SAW",
        serve: "THE ORDER SERVES DOOM NOW",
        gift: "EVERY POWER COSTS A THIRD LESS",
    },
    Hero {
        name: "MERIDIAN",
        title: "LEADER OF THE VANGUARD",
        col: [255, 226, 130],
        arrive: ["YOUR REIGN ENDS TODAY, DOOM", "THESE PEOPLE DESERVE BETTER THAN YOU", "NO MORE RUNNING. NOT FOR EITHER OF US"],
        taunts: ["FOR MORVENIA!", "YIELD!", "I WON'T STOP", "THEY'RE NOT AFRAID ANY MORE"],
        escape: "FALL BACK! WE REGROUP",
        beaten: "THEY'LL SEND SOMEONE ELSE",
        serve: "MY SPEAR IS YOURS",
        gift: "ALL POWERS HIT A QUARTER HARDER",
    },
];

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum Fate {
    #[default]
    Free,
    Dead,
    Jailed,
    Serving,
    Stolen,
}

#[derive(Clone, Copy, Default)]
pub struct Rival {
    /// How many times they've been driven off.
    pub level: u8,
    pub fate: Fate,
    /// Health they left the screen with.
    hp: f32,
    away: f32,
}

#[derive(Default)]
pub struct Vanguard {
    pub list: [Rival; 5],
    pub hunting: Vec<u8>,
    pub next: f32,
    pub team: bool,
}

const FATES: [Fate; 5] = [Fate::Free, Fate::Dead, Fate::Jailed, Fate::Serving, Fate::Stolen];

impl Vanguard {
    pub fn save(&self) -> String {
        self.list.iter().map(|r| format!("{}:{}", r.level, FATES.iter().position(|f| *f == r.fate).unwrap_or(0))).collect::<Vec<_>>().join("/")
    }

    pub fn restore(&mut self, s: &str) {
        for (r, q) in self.list.iter_mut().zip(s.split('/')) {
            if let Some((a, b)) = q.split_once(':') {
                r.level = a.parse().unwrap_or(0);
                r.fate = FATES[b.parse::<usize>().unwrap_or(0).min(4)];
            }
        }
    }

    pub fn stole(&self, i: usize) -> bool {
        self.list[i].fate == Fate::Stolen
    }
}

impl Reign {
    /// Send a hero after him; None picks whoever's ready.
    pub fn send_hero(&mut self, g: &mut Game, who: Option<usize>) {
        let free: Vec<u8> = (0..5u8).filter(|i| self.van.list[*i as usize].fate == Fate::Free && !self.van.hunting.contains(i)).collect();
        if let Some(w) = who {
            if self.van.list[w].fate != Fate::Free {
                // They got out, or someone took up the name.
                self.van.list[w] = Rival::default();
            }
            if !self.van.hunting.contains(&(w as u8)) {
                self.van.hunting.push(w as u8);
            }
        } else if free.is_empty() {
            return;
        } else {
            // Once they've each had a beating, they stop coming alone.
            self.van.team = free.len() >= 2 && free.iter().all(|i| self.van.list[*i as usize].level > 0) && self.rng.chance(0.6);
            let n = if self.van.team { free.len().min(3) } else { 1 };
            let start = self.rng.range(0, free.len() as i32) as usize;
            for k in 0..n {
                self.van.hunting.push(free[(start + k) % free.len()]);
            }
        }
        let first = *self.van.hunting.last().unwrap() as usize;
        g.toast(if self.van.team { "THE VANGUARD COMES FOR YOU TOGETHER".to_string() } else { format!("{} HAS COME FOR YOU", HEROES[first].name) }, HEROES[first].col);
        g.sounds.push(Sfx::Thunder);
        g.sounds.push(Sfx::Chime);
    }

    /// Doom's verdict on a beaten hero at his feet.
    pub fn kneeling_hero(&self, c: P2) -> Option<usize> {
        self.folk.iter().filter(|f| f.mood == Mood::Broken && !f.turned && (f.x - c.0).hypot(f.center().1 - c.1) < 60.0).find_map(|f| if let Role::Hero(i) = f.role { Some(i as usize) } else { None })
    }

    pub fn verdict(&mut self, g: &mut Game, i: usize, pick: usize) {
        let Some(k) = self.folk.iter().position(|f| f.role == Role::Hero(i as u8) && f.mood == Mood::Broken) else { return };
        let h = &HEROES[i];
        let at = self.folk[k].center();
        self.van.hunting.retain(|q| *q != i as u8);
        self.van.list[i].level = 0;
        self.sigil((at.0, self.folk[k].y - 1.0), 22.0, (0.0, 1.0), h.col, 1.6);
        match pick {
            0 => {
                self.van.list[i].fate = Fate::Dead;
                let c = g.player.center();
                self.beams.push(Beam { a: c, b: at, t: 0.45, col: GREEN });
                self.folk.remove(k);
                g.fx.burst(at.0, at.1, 120, 260.0, h.col);
                self.rings.push((at.0, at.1, 0.0, 160.0));
                self.slow = 0.7;
                self.shift([16, -8, 4, 0, 0]);
                self.speak("SO ENDS EVERY HERO.");
                g.toast("EXECUTED   FEAR +16   LOYALTY -8", h.col);
                g.sounds.push(Sfx::Boom);
            }
            1 => {
                self.van.list[i].fate = Fate::Jailed;
                self.folk.remove(k);
                self.pits.push(Pit { x: at.0, y: at.1 + 8.0, t: 0.0, life: 1.2, r: 14.0, eat: false });
                self.shift([7, 5, -14, 250, 0]);
                self.speak("THE DUNGEON HAS ROOM.");
                g.toast("IMPRISONED   UNREST -14   +250 RANSOM", h.col);
                g.sounds.push(Sfx::Slam);
            }
            2 => {
                self.van.list[i].fate = Fate::Serving;
                let f = &mut self.folk[k];
                (f.turned, f.follow, f.mood) = (true, true, Mood::Fight);
                (f.hp, f.say) = (f.max, Some((h.serve, 4.0)));
                self.shift([5, 6, -4, 0, 0]);
                self.speak("RISE. AND SERVE.");
                g.toast(format!("{} FIGHTS FOR DOOM", h.name), GREEN);
                g.sounds.push(Sfx::Chime);
            }
            _ => {
                self.van.list[i].fate = Fate::Stolen;
                self.folk.remove(k);
                self.strike_pose(Pose::Catch, 1.6);
                for n in 0..70 {
                    let a = n as f32 * 0.09;
                    let c = g.player.center();
                    let (dx, dy) = (c.0 - at.0, c.1 - at.1);
                    g.fx.mote(at.0 + a.cos() * 9.0, at.1 + a.sin() * 9.0, dx * 1.6 + a.sin() * 30.0, dy * 1.6 + a.cos() * 30.0, 0.65, h.col, 2.0, 0.0, 0.0);
                }
                self.shift([10, -2, -2, 0, 0]);
                self.speak("YOUR POWER IS WASTED ON YOU.");
                g.toast(format!("POWER TAKEN: {}", h.gift), h.col);
                g.sounds.push(Sfx::Thunder);
            }
        }
        g.fx.shake = g.fx.shake.max(7.0);
        if self.van.hunting.is_empty() {
            self.van.next = self.rng.rangef(110.0, 170.0);
            self.van.team = false;
        }
    }

    pub(super) fn step_heroes(&mut self, g: &mut Game, dt: f32, idle: bool) {
        // Anyone who's had enough leaves; anyone truly beaten kneels.
        for k in 0..self.folk.len() {
            let Role::Hero(i) = self.folk[k].role else { continue };
            let i = i as usize;
            let (x, y) = self.folk[k].center();
            let f = &mut self.folk[k];
            if f.turned || f.mood == Mood::Broken {
                if f.mood == Mood::Broken && f.hp > -900.0 {
                    f.hp = f.hp.max(1.0);
                }
                continue;
            }
            let level = self.van.list[i].level;
            if level == 0 && f.hp < f.max * 0.3 {
                self.van.list[i].level = 1;
                self.van.list[i].hp = 0.0;
                self.van.hunting.retain(|q| *q != i as u8);
                (f.hp, f.mood) = (-999.0, Mood::Arrested);
                self.shouts.push((x, y - 12.0, HEROES[i].escape, 2.8));
                self.beams.push(Beam { a: (x, y), b: (x + f.face * -90.0, y - 210.0), t: 0.45, col: HEROES[i].col });
                g.fx.burst(x, y, 70, 200.0, HEROES[i].col);
                self.rings.push((x, y, 0.0, 90.0));
                g.toast(format!("{} ESCAPES. THEY'LL BE STRONGER NEXT TIME", HEROES[i].name), HEROES[i].col);
                g.sounds.push(Sfx::Whoosh);
                self.shift([5, 3, -5, 90, 0]);
                self.slow = 0.4;
                self.van.next = self.rng.rangef(80.0, 130.0);
            } else if f.hp <= 1.0 {
                (f.hp, f.mood, f.t) = (1.0, Mood::Broken, 30.0);
                f.say = Some((HEROES[i].beaten, 5.0));
                (f.held, f.thrown, f.stone) = (false, 0.0, 0.0);
                self.slow = 1.1;
                g.fx.flash = 0.6;
                g.fx.shake = 12.0;
                self.rings.push((x, y, 0.0, 140.0));
                g.sounds.push(Sfx::Slam);
                g.sounds.push(Sfx::Thunder);
                self.speak("KNEEL.");
            }
        }
        if idle || self.journey.here != 0 {
            return;
        }
        if self.van.hunting.is_empty() && g.options.creatures > 0 {
            self.van.next -= dt * g.options.creatures as f32;
            if self.van.next <= 0.0 && self.event.is_none() {
                self.van.next = 60.0;
                self.send_hero(g, None);
            }
        }
        let (px, py) = g.player.center();
        let sworn: Vec<u8> = (0..5u8).filter(|i| self.van.list[*i as usize].fate == Fate::Serving).collect();
        for (i, ours) in self.van.hunting.clone().into_iter().map(|i| (i, false)).chain(sworn.into_iter().map(|i| (i, true))) {
            let r = &mut self.van.list[i as usize];
            if let Some(f) = self.folk.iter().find(|f| f.role == Role::Hero(i)) {
                r.hp = f.hp;
                r.away = 0.0;
                continue;
            }
            r.away += dt;
            if r.away < if ours { 14.0 } else { 2.4 } {
                continue;
            }
            // In from the edge of the screen, at speed.
            let side = self.rng.sign() as f32;
            let x = px + side * 170.0;
            let y = (g.world.surface_at(x as i32) as f32 - 70.0).min(py - 30.0);
            if !g.world.in_window(x as i32, y as i32 - 24) || g.world.mat(x as i32, y as i32 - 8).solid() {
                continue;
            }
            let mut f = Folk::new(Role::Hero(i), x, y, 9000 + i as u32);
            let level = self.van.list[i as usize].level as f32;
            f.max *= 1.0 + level * 0.45 + self.journey.hearts() as f32 * 0.2;
            let left = self.van.list[i as usize].hp;
            f.hp = if left > 1.0 && !ours { left.min(f.max) } else { f.max };
            (f.turned, f.follow) = (ours, ours);
            (f.vx, f.vy, f.thrown) = (-side * 160.0, 40.0, 0.4);
            f.face = -side;
            let h = &HEROES[i as usize];
            f.say = Some((if ours { h.serve } else { h.arrive[(level as usize).min(2)] }, 3.8));
            f.fire_t = 1.6;
            g.fx.burst(x, y, 40, 150.0, h.col);
            g.sounds.push(Sfx::Whoosh);
            if !ours && self.van.list[i as usize].hp <= 1.0 {
                self.intro_card = Some((i as usize, 0.0));
            }
            self.folk.push(f);
        }
    }

    /// How each of them fights. Returns their pace, and the height they want to fly at.
    pub(super) fn hero_mind(&mut self, g: &mut Game, f: &mut Folk, foes: &[(P2, f32)], doom: P2, dt: f32) -> (f32, Option<f32>) {
        let Role::Hero(i) = f.role else { return (0.0, None) };
        let i = i as usize;
        let h = &HEROES[i];
        let c = f.center();
        let ours = f.turned;
        let side = if ours { Side::Guard } else { Side::Foe };
        f.mood = Mood::Fight;
        // Who they're after: him, or his enemies once they've been turned.
        let mark = if ours {
            foes.iter().map(|q| q.0).filter(|q| (q.0 - c.0).abs() < 260.0).min_by(|a, b| (a.0 - c.0).hypot(a.1 - c.1).total_cmp(&(b.0 - c.0).hypot(b.1 - c.1)))
        } else if self.unseen > 0.0 {
            self.mirrors.first().map(|m| (m.x, m.y - 9.0))
        } else {
            Some(doom)
        };
        let flies = matches!(i, 0 | 3);
        let Some(p) = mark else {
            // Nothing to fight: keep to his shoulder.
            f.mood = Mood::Stroll;
            let dx = doom.0 - (30.0 + i as f32 * 9.0) * g.player.facing - f.x;
            let far = (doom.1 - c.1).abs() > 40.0;
            return (if dx.abs() > 8.0 { dx.clamp(-120.0, 120.0) } else { 0.0 }, (flies || far).then_some(doom.1 + if flies { -14.0 } else { 6.0 }));
        };
        let (dx, dy) = (p.0 - c.0, p.1 - c.1);
        let d = dx.hypot(dy).max(1.0);
        let dir = if dx >= 0.0 { 1.0 } else { -1.0 };
        let level = if ours { 1.0 } else { 1.0 + self.van.list[i].level as f32 * 0.35 };
        let rage = f.hp < f.max * 0.5;
        if f.act.is_none() {
            f.face = dir;
        }
        if f.say.is_none() && self.rng.chance(dt * 0.13) {
            f.say = Some((h.taunts[self.rng.range(0, 4) as usize], 2.2));
        }
        let ready = f.fire_t <= 0.0 && !(g.player.dead() && !ours);
        let pace = if rage { 0.65 } else { 1.0 } / level.sqrt();
        match i {
            0 => {
                // Swoops past, setting fire to everything underneath.
                let _ = g.fx.spark(c.0 - f.vx * 0.02, c.1 + 6.0, -f.vx * 0.2, 40.0, 0.3, [255, 170, 60]);
                let sway = (g.time * 0.8 + 1.0).sin();
                let tx = p.0 + sway * 105.0;
                if ready && d < 220.0 {
                    f.shots += 1;
                    if f.shots % 5 == 0 {
                        f.fire_t = 2.0 * pace;
                        f.play(Act::Sky, 0.6);
                        for k in -3..=3 {
                            self.shoot(c, (p.0 + k as f32 * 22.0, p.1), side, BoltKind::Rocket, 0.0);
                        }
                        self.sigil(c, 14.0, (1.0, 0.0), h.col, 0.6);
                        g.sounds.push(Sfx::Fireball);
                    } else {
                        f.fire_t = 0.5 * pace;
                        f.play(Act::Aim((dx * f.face, dy)), 0.3);
                        self.shoot(c, p, side, BoltKind::Rocket, 0.07);
                        g.sounds.push(Sfx::Throw);
                    }
                }
                (((tx - f.x) * 2.4).clamp(-190.0, 190.0), Some(p.1 - 34.0 + (g.time * 1.9).sin() * 14.0))
            }
            1 => {
                // Walks through whatever's in front of him, then lands on it.
                if f.ground && f.think > 5.0 {
                    f.think = 1.0;
                    self.blows.push(Blow { at: (f.x, f.y - 4.0), dmg: 30.0 * level, r: 34.0, foe: !ours });
                    self.rings.push((f.x, f.y, 0.0, 80.0));
                    for _ in 0..26 {
                        let (vx, vy) = (self.rng.rangef(-130.0, 130.0), -self.rng.rangef(40.0, 170.0));
                        g.fx.debris(f.x, f.y - 2.0, vx, vy, M::Rubble, 120);
                    }
                    g.fx.shake = 11.0;
                    g.sounds.push(Sfx::Slam);
                }
                if ready && f.ground {
                    if d < 32.0 {
                        f.fire_t = 1.1 * pace;
                        f.play(Act::Punch(if f.shots % 2 == 0 { 3 } else { 0 }, 0.0), 0.5);
                        f.shots += 1;
                        self.blows.push(Blow { at: (f.x + dir * 13.0, c.1), dmg: 26.0 * level, r: 21.0, foe: !ours });
                        g.sounds.push(Sfx::Slam);
                        g.fx.shake = g.fx.shake.max(5.0);
                    } else if d < 170.0 && self.rng.chance(0.5) {
                        // Up and over.
                        f.fire_t = 2.6 * pace;
                        f.think = 9.0;
                        (f.vy, f.vx) = (-190.0, dx.clamp(-150.0, 150.0) * 0.95);
                        f.thrown = 0.5;
                        g.sounds.push(Sfx::Dash);
                    } else {
                        f.fire_t = 1.5 * pace;
                        f.play(Act::Punch(3, 0.0), 0.5);
                        self.shoot((c.0, c.1 - 14.0), (p.0, p.1 - d * 0.18), side, BoltKind::Boulder, 0.03);
                        g.sounds.push(Sfx::Throw);
                    }
                }
                // Buildings are a suggestion to him too.
                if f.vx.abs() < 5.0 && d > 40.0 && f.ground && self.rng.chance(dt * 2.0) {
                    g.fx.dissolve(&mut g.world, f.x + dir * 9.0, c.1, 11, 0.9);
                    g.sounds.push(Sfx::Boom);
                }
                (if d > 24.0 { dir * if rage { 64.0 } else { 46.0 } } else { 0.0 }, None)
            }
            2 => {
                // In, hit, gone.
                if f.vx.abs() > 90.0 {
                    self.trails.push((f.x, f.y, f.face, 0.28, i));
                }
                if ready {
                    if d < 20.0 {
                        f.shots += 1;
                        f.fire_t = if f.shots % 4 == 0 { 1.3 * pace } else { 0.16 };
                        f.play(Act::Punch((f.shots % 3) as u8, 0.0), 0.15);
                        self.blows.push(Blow { at: (c.0 + dir * 6.0, c.1), dmg: 9.0 * level, r: 13.0, foe: !ours });
                        if f.shots % 4 == 0 {
                            f.think = 1.0;
                        }
                        g.sounds.push(Sfx::Hit);
                    } else if d > 80.0 && self.rng.chance(dt * 1.5) {
                        f.fire_t = 0.9;
                        self.arc(c, p, h.col);
                        self.blows.push(Blow { at: p, dmg: 11.0 * level, r: 9.0, foe: !ours });
                        g.sounds.push(Sfx::Zap);
                    }
                }
                if f.ground && dy < -26.0 && self.rng.chance(dt * 4.0) {
                    f.vy = -(170.0 + (-dy).min(90.0));
                }
                let away = f.think > 0.0 && f.think <= 1.0;
                (if away { -dir * 230.0 } else if d > 12.0 { dir * 270.0 } else { 0.0 }, None)
            }
            3 => {
                // Never where you left her.
                if (d < 38.0 || f.hurt > 0.05) && f.think <= 0.0 {
                    f.think = 1.7 * pace;
                    g.fx.burst(c.0, c.1, 36, 120.0, h.col);
                    let nx = p.0 + self.rng.sign() as f32 * self.rng.rangef(70.0, 120.0);
                    let ny = p.1 - self.rng.rangef(4.0, 50.0);
                    if g.world.in_window(nx as i32, ny as i32 - 20) && !g.world.mat(nx as i32, ny as i32 - 6).solid() {
                        (f.x, f.y, f.vx, f.vy) = (nx, ny, 0.0, 0.0);
                        g.fx.burst(nx, ny - 8.0, 36, 120.0, h.col);
                        g.sounds.push(Sfx::Freeze);
                    }
                }
                if ready && d < 230.0 {
                    f.shots += 1;
                    match f.shots % 4 {
                        0 => {
                            f.fire_t = 1.8 * pace;
                            f.play(Act::Raise(0.0), 0.8);
                            for k in 0..14 {
                                let a = k as f32 / 14.0 * std::f32::consts::TAU;
                                self.shoot(c, (c.0 + a.cos() * 40.0, c.1 + a.sin() * 40.0), side, BoltKind::Hex, 0.0);
                            }
                            self.sigil(c, 24.0, (1.0, 0.0), h.col, 1.0);
                            g.sounds.push(Sfx::Thunder);
                        }
                        1 => {
                            f.fire_t = 1.5 * pace;
                            f.play(Act::Both((dx * f.face, dy)), 0.6);
                            self.beams.push(Beam { a: (c.0 + dir * 7.0, c.1 - 4.0), b: p, t: 0.4, col: h.col });
                            self.blows.push(Blow { at: p, dmg: 15.0 * level, r: 9.0, foe: !ours });
                            g.sounds.push(Sfx::Laser);
                        }
                        _ => {
                            f.fire_t = 0.7 * pace;
                            f.play(Act::Aim((dx * f.face, dy)), 0.4);
                            for k in [-0.22, 0.0, 0.22f32] {
                                let a = dy.atan2(dx) + k;
                                self.shoot(c, (c.0 + a.cos() * 60.0, c.1 + a.sin() * 60.0), side, BoltKind::Hex, 0.0);
                            }
                            g.sounds.push(Sfx::Zap);
                        }
                    }
                }
                ((dx - dir * 92.0).clamp(-90.0, 90.0), Some(p.1 - 6.0 + (g.time * 1.3).sin() * 18.0))
            }
            _ => {
                // By the book: shield up, spear out, never alone if she can help it.
                if ready {
                    if d < 25.0 {
                        f.shots += 1;
                        f.fire_t = if f.shots % 3 == 0 { 1.0 } else { 0.3 } * pace;
                        f.play(Act::Punch((f.shots % 3) as u8, 0.0), 0.28);
                        self.blows.push(Blow { at: (c.0 + dir * 9.0, c.1), dmg: 15.0 * level, r: 15.0, foe: !ours });
                        g.sounds.push(Sfx::Whoosh);
                    } else if d < 220.0 {
                        f.fire_t = 1.2 * pace;
                        f.play(Act::Punch(0, 0.0), 0.4);
                        for k in if rage { -1..=1 } else { 0..=0 } {
                            self.shoot((c.0, c.1 - 3.0), (p.0, p.1 + k as f32 * 16.0), side, BoltKind::Spear, 0.015);
                        }
                        g.sounds.push(Sfx::Throw);
                    }
                }
                if f.ground && (dy < -28.0 || d > 90.0) && self.rng.chance(dt * 1.4) {
                    f.vy = -(140.0 + (-dy).clamp(0.0, 90.0));
                    f.vx = dir * 170.0;
                    g.fx.burst(f.x, f.y, 14, 90.0, h.col);
                }
                (if d > 17.0 { dir * 88.0 } else { 0.0 }, None)
            }
        }
    }
}

/// A hero in costume.
pub fn paint(b: &mut Brush, j: &Joints, i: usize, t: f32, f: &Folk) {
    if i == 1 {
        return granite(b, j, t);
    }
    // Suit, dark, trim, hair, skin.
    let (suit, dark, trim, hair, skin): (Rgb, Rgb, Rgb, Rgb, Rgb) = match i {
        0 => ([255, 128, 36], [196, 52, 24], [255, 232, 130], [255, 214, 90], [255, 186, 96]),
        2 => ([36, 92, 210], [20, 38, 104], [240, 250, 255], [28, 30, 44], [156, 108, 76]),
        3 => ([104, 92, 128], [54, 44, 74], [214, 196, 236], [226, 222, 232], [232, 206, 190]),
        _ => ([236, 238, 244], [44, 78, 156], [240, 196, 84], [116, 62, 34], [212, 160, 118]),
    };
    let glow = HEROES[i].col;
    let fire = i == 0;
    b.turn(j.rot, j.hip);
    let (c, h) = (j.chest, j.hip);
    // Cape or coat tails.
    if matches!(i, 3 | 4) {
        let sw = (t * 3.0).sin() * 0.8 - (f.vx.abs() * 0.03).min(4.5);
        let col = if i == 3 { dark } else { [186, 42, 48] };
        b.poly(&[(c.0 - 2.2, c.1 - 1.0), (c.0 + 1.4, c.1 - 0.8), (h.0 - 0.4, -4.0), (h.0 - 2.2 + sw * 0.5, -1.6), (h.0 - 5.0 + sw, -1.0), (h.0 - 4.4 + sw * 0.6, h.1)], col, |u, v| (0.5 + u * 0.45) * if (u * 4.0 + v * 0.6).fract() < 0.26 { 0.78 } else { 1.0 });
    }
    if fire {
        // Wings of flame.
        for k in 0..9 {
            let q = k as f32 / 8.0;
            let fl = (t * 13.0 + q * 5.0).sin() * 1.3;
            let tip = (c.0 - 3.0 - q * 7.0, c.1 - 7.0 + q * 11.0 + fl);
            b.limb((c.0 - 1.2, c.1), tip, 0.9, 0.2, if k % 2 == 0 { [255, 196, 70] } else { [255, 104, 30] }, 0.0);
            b.line((c.0 - 1.4, c.1), (tip.0 * 0.8, tip.1 * 0.98), 0.3, [255, 236, 150], GLOW);
        }
    }
    let arm = |b: &mut Brush, q: usize| {
        let (s, k) = (j.shoulder(q), if q == 0 { 0.76 } else { 1.0 });
        let e = bend(s, j.hand[q], 3.2, 3.2, if j.hand[q].1 < s.1 - 1.0 { -1.0 } else { 1.0 });
        b.seg(s, e, 2, mul(suit, k));
        b.seg(e, j.hand[q], 2, mul(dark, k * 1.2));
        b.px(j.hand[q], 0, 0, mul(if fire { trim } else { skin }, k), 255);
        for x in -1..=1 {
            b.px(s, x, 0, mul(if i == 4 { trim } else { suit }, k * 1.2), 255);
        }
        if fire || i == 3 {
            b.dot(j.hand[q], 0.9, glow, GLOW);
        }
        if i == 2 {
            b.line(e, j.hand[q], 0.35, glow, GLOW);
        }
    };
    arm(b, 0);
    if i == 4 {
        // The spear of light runs through her leading hand.
        let z = j.hand[0];
        b.line((z.0 - 7.0, z.1 + 2.0), (z.0 + 9.5, z.1 - 2.4), 0.55, trim, 255);
        b.line((z.0 + 7.0, z.1 - 1.8), (z.0 + 12.0, z.1 - 3.2), 0.9, [255, 250, 220], GLOW);
    }
    for (q, x) in [(0, 0.95), (1, -0.95)] {
        let k = if q == 0 { 0.72 } else { 1.0 };
        let hip = (h.0 + x, h.1);
        let a = (j.foot[q].0, j.foot[q].1 - 0.9);
        let knee = bend(hip, a, 4.8, 4.7, 1.0);
        b.seg(hip, knee, 2, mul(suit, k));
        b.seg(knee, a, 2, mul(dark, k * 1.2));
        b.px(a, 1, 0, mul(dark, k * 1.3), 255);
        if i == 2 {
            b.line(knee, a, 0.35, glow, GLOW);
        }
    }
    let waist = (h.0 * 0.6 + c.0 * 0.4, h.1 * 0.6 + c.1 * 0.4);
    if i == 3 {
        let (a, z) = (j.foot[0].0.min(j.foot[1].0) - 1.6, j.foot[0].0.max(j.foot[1].0) + 1.2);
        b.poly(&[(waist.0 - 1.8, waist.1), (waist.0 + 1.8, waist.1), (z, -1.0), (a, -0.6)], suit, |u, v| (0.55 + u * 0.5) * if (u * 5.0 + v * 0.7).fract() < 0.24 { 0.76 } else { 1.0 });
    }
    b.seg((c.0 + 0.2, c.1 - 1.2), (c.0 + 0.2, c.1 + 2.0), if i == 3 { 4 } else { 5 }, suit);
    b.seg((c.0 + 0.2, c.1 + 2.0), h, 4, suit);
    b.line((waist.0 - 1.7, waist.1 + 0.8), (waist.0 + 1.8, waist.1 + 0.8), 0.6, trim, 255);
    match i {
        2 => {
            // A bolt across the chest.
            b.line((c.0 + 1.6, c.1 - 1.2), (c.0 + 0.2, c.1 + 0.9), 0.55, glow, GLOW);
            b.line((c.0 + 0.2, c.1 + 0.9), (c.0 + 1.4, c.1 + 0.8), 0.45, glow, GLOW);
            b.line((c.0 + 1.4, c.1 + 0.8), (c.0 - 0.1, c.1 + 3.0), 0.55, glow, GLOW);
        }
        4 => {
            b.dot((c.0 + 0.7, c.1 + 0.6), 1.3, trim, 255);
            b.dot((c.0 + 0.7, c.1 + 0.6), 0.7, glow, GLOW);
        }
        3 => b.dot((c.0 + 0.8, c.1 - 0.2), 0.8, glow, GLOW),
        _ => b.dot((c.0 + 0.6, c.1 + 0.6), 1.5, trim, GLOW),
    }
    // Head.
    let q = j.head;
    if i == 3 {
        // Long white hair, streaming.
        let sw = (t * 2.2).sin() * 0.9;
        for k in 0..4 {
            let y = k as f32;
            b.seg((q.0 - 1.3, q.1 - 1.0 + y), (q.0 - 4.4 + sw, q.1 + 1.6 + y), 1, mul(hair, 1.0 - k as f32 * 0.1));
        }
    }
    let lick = (t * 14.0) as i32 % 2 == 0;
    let face: &[&str] = match i {
        0 if lick => &["..f..f.", ".ff.ff.", ".fFFFf.", "fFFSSS.", ".FSeSe.", ".fSSSS.", "..sSS.."],
        0 => &[".f..f..", ".ff.fff", "ffFFFf.", ".FFSSS.", ".FSeSe.", "ffSSSS.", "..sSS.."],
        2 => &["..CCC..", ".CCCCC.", ".CCCCCC", ".Cggggg", ".CSSSS.", "..sSS.."],
        3 => &["..hhh..", ".hhHhh.", ".htttt.", ".hSeSe.", ".hSSSS.", "..sSS.."],
        _ => &["..hhh..", ".hhHhh.", ".ttttt.", "hhSeSe.", "hhSSSS.", "h.sSS.."],
    };
    b.art(q, 3, face.len() as i32 - 3, face, |c| {
        Some(match c {
            b'f' => ([255, 130, 40], GLOW),
            b'F' => ([255, 214, 100], GLOW),
            b'C' => (suit, 255),
            b'g' | b'e' if i != 4 => (glow, GLOW),
            b'e' => ([40, 34, 44], 255),
            b'h' => (mul(hair, 0.85), 255),
            b'H' => (mul(hair, 1.25), 255),
            b't' => (trim, 255),
            b'S' => (skin, 255),
            b's' => (mul(skin, 0.75), 255),
            _ => return None,
        })
    });
    arm(b, 1);
    if i == 4 {
        // A shield of hard light on the near arm.
        let z = j.hand[1];
        b.ball((z.0 + 0.4, z.1 - 0.4), 2.5, 3.1, dark, 0.9);
        b.ball((z.0 + 0.4, z.1 - 0.4), 1.9, 2.4, trim, 0.9);
        b.dot((z.0 + 0.4, z.1 - 0.4), 1.4, glow, GLOW);
    }
}

/// Eight feet of rock in a pair of blue trousers.
fn granite(b: &mut Brush, j: &Joints, t: f32) {
    const R: Rgb = [196, 132, 78];
    const D: Rgb = [138, 86, 52];
    let _ = t;
    b.turn(j.rot, j.hip);
    let (c, h) = (j.chest, (j.hip.0, j.hip.1 + 0.6));
    let plates = |b: &mut Brush, a: P2, z: P2, w: f32, k: f32| {
        // Cracks between the stones.
        for q in 1..4 {
            let u = q as f32 / 4.0;
            let p = (a.0 + (z.0 - a.0) * u, a.1 + (z.1 - a.1) * u);
            b.line((p.0 - w * 0.7, p.1 + 0.3), (p.0 + w * 0.6, p.1 - 0.4), 0.45, mul(D, 0.8 * k), 255);
        }
    };
    let arm = |b: &mut Brush, i: usize| {
        let k = if i == 0 { 0.74 } else { 1.0 };
        let s = (c.0 + if i == 0 { 2.6 } else { -2.8 }, c.1 + 0.2);
        let hand = (j.hand[i].0 * 1.15, j.hand[i].1 + 0.4);
        let e = bend(s, hand, 3.6, 3.6, if hand.1 < s.1 - 1.0 { -1.0 } else { 1.0 });
        b.limb(s, e, 2.2, 1.8, mul(R, k), 0.0);
        b.limb(e, hand, 1.9, 2.2, mul(R, k), 0.0);
        b.ball(hand, 2.3, 2.1, mul(R, k * 1.05), 0.0);
        plates(b, s, e, 1.9, k);
        plates(b, e, hand, 1.9, k);
    };
    arm(b, 0);
    for (i, x) in [(0, 1.5), (1, -1.5)] {
        let k = if i == 0 { 0.72 } else { 1.0 };
        let a = (j.foot[i].0, j.foot[i].1 - 1.2);
        let knee = bend((h.0 + x, h.1), a, 4.4, 4.2, 1.0);
        b.limb((h.0 + x, h.1), knee, 2.2, 1.8, mul([44, 70, 140], k), 0.0);
        b.limb(knee, a, 1.8, 1.7, mul(R, k), 0.0);
        plates(b, knee, a, 1.6, k);
        b.limb((a.0 - 0.6, a.1 + 0.3), (a.0 + 1.8, a.1 + 0.4), 1.1, 0.9, mul(R, k * 0.9), 0.0);
    }
    b.limb(h, (h.0, h.1 - 1.6), 2.9, 3.0, [44, 70, 140], 0.0);
    b.limb((h.0, h.1 - 2.6), c, 3.1, 4.1, R, 0.0);
    b.line((h.0 - 3.0, h.1 - 1.8), (h.0 + 3.0, h.1 - 1.8), 0.8, [226, 220, 206], 255);
    for (x, y, l) in [(-2.4, 0.6, 2.2), (0.6, 1.6, 2.4), (-1.2, 3.2, 2.0), (1.2, -0.6, 1.6)] {
        b.line((c.0 + x, c.1 + y), (c.0 + x + l, c.1 + y - 0.5), 0.3, mul(D, 0.7), 255);
        b.line((c.0 + x + l, c.1 + y - 0.5), (c.0 + x + l - 0.5, c.1 + y + 1.3), 0.3, mul(D, 0.7), 255);
    }
    b.art((j.head.0 + 0.5, j.head.1 + 0.7), 3, 4, &[".LLLLL.", "RRRRRR.", "RDDDDDD", "RReRReR", "RRRRRRR", ".RDDDD.", "..RRR.."], |c| {
        Some(match c {
            b'L' => (mul(R, 1.25), 255),
            b'R' => (R, 255),
            b'D' => (mul(D, 0.7), 255),
            b'e' => ([90, 200, 255], GLOW),
            _ => return None,
        })
    });
    arm(b, 1);
}

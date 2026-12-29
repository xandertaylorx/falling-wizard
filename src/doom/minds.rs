//! How people think: what citizens do all day, what soldiers do in a fight, and how
//! enemies try to win one.

use super::*;
use crate::figure::{Act, Job};
use crate::world::World;

const SMALL: [&str; 8] = ["COLD TODAY", "HAVE YOU EATEN?", "MY FEET ACHE", "BREAD'S GONE UP", "NICE HAT", "SLEEP WELL?", "THE TRAM WAS LATE", "SMELLS LIKE RAIN"];
const LOYAL: [&str; 6] = ["HE KEEPS US SAFE", "NO ONE STARVES HERE", "I SAW HIM FLY!", "KARSK WOULDN'T DARE", "HE FIXED THE LIGHTS", "I'D DIE FOR HIM"];
const BITTER: [&str; 6] = ["NOT SO LOUD", "MY BROTHER WAS TAKEN", "ONE DAY...", "THE BOTS ARE LISTENING", "HE'S NOT A GOD", "THE HEROES WILL COME"];
const FIGHT: [&str; 5] = ["DID YOU SEE IT?", "THE WHOLE STREET SHOOK", "I HID IN THE CELLAR", "HE TORE THEM APART", "IS IT OVER?"];
const HATE: [&str; 5] = ["TYRANT!", "MURDERER!", "I WON'T KNEEL", "FOR MY BROTHER!", "GO TO HELL!"];
const YIELD: [&str; 5] = ["I YIELD! I YIELD!", "PLEASE, I HAVE A FAMILY", "NO MORE...", "WE CAN'T WIN THIS", "SPARE ME!"];
const NATIVE: [&str; 6] = ["WHO IS THAT?", "ANOTHER CONQUEROR", "STAY BEHIND ME", "HE FELL FROM THE SKY", "DON'T MEET HIS EYES", "THE OLD KING IS DEAD"];

/// Anything solid between two points?
pub fn clear(world: &World, a: P2, b: P2) -> bool {
    let d = (b.0 - a.0).hypot(b.1 - a.1);
    let n = (d / 3.0).ceil().max(1.0) as i32;
    (1..n).all(|k| {
        let t = k as f32 / n as f32;
        !world.mat((a.0 + (b.0 - a.0) * t) as i32, (a.1 + (b.1 - a.1) * t) as i32).solid()
    })
}

/// Is there ground to step on that way?
fn footing(world: &World, x: f32, y: f32) -> bool {
    (-14..16).any(|k| world.mat(x as i32, y as i32 + k).solid())
}

struct Mark {
    at: P2,
    tall: f32,
    d: f32,
    doom: bool,
}

impl Reign {
    fn pick(&mut self, list: &[&'static str]) -> &'static str {
        list[self.rng.range(0, list.len() as i32) as usize]
    }

    pub(super) fn step_folk(&mut self, g: &mut Game, dt: f32) {
        let doom = g.player.center();
        let (px, feet) = (doom.0, g.player.y + g.player.h);
        let flying = !g.player.on_ground;
        let hidden = self.unseen > 0.0;
        self.terror = (self.terror - dt * 5.0).max(0.0);
        self.alarm_t -= dt;
        let mut list = std::mem::take(&mut self.folk);
        let foes: Vec<(P2, f32)> = list.iter().filter(|f| f.hostile() && f.rise <= 0.0).map(|f| (f.center(), f.role.size().1)).collect();
        let loyal: Vec<(P2, f32)> = list.iter().filter(|f| !f.hostile() && !f.held && !f.gone() && f.mood != Mood::Broken).map(|f| (f.center(), if f.guard() { 0.0 } else { 60.0 })).collect();
        // Everyone's position, so nobody stands inside anybody else.
        let crowd: Vec<(u32, f32, f32, bool)> = list.iter().map(|f| (f.seed, f.x, f.y, f.mood == Mood::Stroll && f.t <= 0.0 && f.role.civilian() && !f.gone())).collect();
        if let (Some(f), true) = (foes.first(), self.alarm_t <= 0.0) {
            (self.alarm, self.alarm_t) = (f.0 .0, 3.0);
        }
        let town = g.world.gen.town_at(px as i32);
        let doors: Vec<f32> = match (&town, &g.world.gen.city) {
            (Some(t), _) => t.plan.doors.iter().map(|d| (d + t.x) as f32).collect(),
            (_, Some(c)) => c.doors.iter().map(|d| *d as f32).filter(|d| (d - px).abs() < 330.0).collect(),
            _ => Vec::new(),
        };
        let night = g.weather.night();
        let mut rank = 0;
        let mut chats: Vec<(u32, u32)> = Vec::new();
        for f in &mut list {
            f.hurt = (f.hurt - dt).max(0.0);
            f.t -= dt;
            f.fire_t -= dt;
            f.think -= dt;
            if let Some((_, t)) = &mut f.say {
                *t -= dt;
                if *t <= 0.0 {
                    f.say = None;
                }
            }
            if f.inside > 0.0 {
                f.inside -= dt;
                (f.vx, f.vy) = (0.0, 0.0);
                if f.inside <= 0.0 && (self.alarm_t > 0.0 && !foes.is_empty() || night && f.role == Role::Citizen && self.rng.chance(0.8)) {
                    f.inside = 6.0;
                }
                continue;
            }
            if f.turn_t > 0.0 {
                f.turn_t -= dt;
                if f.turn_t <= 0.0 {
                    f.turned = false;
                    f.follow = false;
                    f.stun = 0.8;
                    if f.pact {
                        g.fx.burst(f.x, f.y - 8.0, 30, 100.0, [255, 130, 60]);
                        (f.hp, f.mood) = (-999.0, Mood::Arrested);
                    }
                }
            }
            if f.stone > 0.0 {
                // Marble doesn't do much.
                f.stone -= dt;
                f.motion(&g.world, 0.0, None, dt);
                continue;
            }
            let c = f.center();
            let to_doom = if hidden { 999.0 } else { (doom.0 - c.0).hypot(doom.1 - c.1) };
            let mut want = 0.0;
            let mut fly = None;
            let mut aim = None;
            if f.rise > 0.0 {
                // Clawing up through the street in a fountain of stone.
                f.rise -= dt;
                let big = f.role.titan();
                for _ in 0..if big { 5 } else { 1 } {
                    let w = f.role.size().0;
                    let (ox, vx, vy) = (self.rng.rangef(-w, w), self.rng.rangef(-50.0, 50.0), -self.rng.rangef(20.0, if big { 150.0 } else { 70.0 }));
                    g.fx.mote(f.x + ox, f.y, vx, vy, 0.6, if self.rng.chance(0.5) { [120, 114, 108] } else { [74, 70, 70] }, 0.0, 190.0, 0.0);
                }
                if big {
                    g.fx.shake = g.fx.shake.max(4.0);
                    if f.rise <= 0.0 {
                        self.rings.push((f.x, f.y, 0.0, 110.0));
                        g.fx.shake = 12.0;
                        g.sounds.push(Sfx::Slam);
                        g.sounds.push(Sfx::Boom);
                    }
                }
                continue;
            }
            f.stun = (f.stun - dt).max(0.0);

            if f.mood == Mood::Broken {
                // On their knees until he's gone, then they run for it.
                if f.t <= 0.0 && to_doom > 120.0 {
                    want = (f.x - px).signum() * 60.0;
                    if to_doom > 230.0 {
                        f.hp = -999.0;
                        f.mood = Mood::Arrested;
                    }
                }
            } else if f.stun > 0.0 || f.held {
            } else {
                match f.role {
                    Role::Champion(_) | Role::Colossus => want = self.titan(g, f, &foes, doom),
                    Role::Hero(_) => (want, fly) = self.hero_mind(g, f, &foes, doom, dt),
                    Role::Citizen | Role::Scientist => want = self.live(g, f, &doors, &crowd, &mut chats, to_doom, px, flying, night, town.is_some(), dt),
                    _ => {
                        let ours = f.guard();
                        // Who to fight: whoever is nearest, weighted towards the dangerous.
                        let mut best: Option<Mark> = None;
                        let mut offer = |at: P2, tall: f32, bias: f32, is: bool| {
                            let d = (at.0 - c.0).hypot(at.1 - c.1);
                            if best.as_ref().is_none_or(|m| d + bias < m.d) {
                                best = Some(Mark { at, tall, d: d + bias, doom: is });
                            }
                        };
                        if ours {
                            for (p, h) in &foes {
                                if (p.0 - c.0).abs() < 230.0 {
                                    offer(*p, *h, 0.0, false);
                                }
                            }
                        } else {
                            for (p, bias) in &loyal {
                                offer(*p, 14.0, *bias, false);
                            }
                            if !hidden && !g.player.dead() {
                                offer(doom, 18.0, -30.0, true);
                            }
                            for m in &self.mirrors {
                                offer((m.x, m.y - 9.0), 18.0, -34.0, false);
                            }
                        }
                        if ours && f.mood == Mood::Kneel && f.t > 0.0 {
                            // Holding the pose.
                        } else if !ours && f.mood == Mood::Kneel {
                            if f.t <= 0.0 {
                                f.mood = Mood::Fight;
                            }
                        } else if let Some(m) = best {
                            f.mood = Mood::Fight;
                            (want, fly) = self.battle(g, f, &m, ours, to_doom, &crowd, dt);
                            aim = Some(((m.at.0 - c.0) * f.face, m.at.1 - c.1));
                        } else if ours {
                            (want, fly) = self.duty(g, f, &mut rank, px, feet, flying, to_doom, dt);
                        } else {
                            want = -f.x.signum() * 27.0;
                        }
                    }
                }
            }
            // Room to breathe.
            if f.ground && !f.role.titan() && f.mood != Mood::Kneel {
                if let Some(o) = crowd.iter().find(|o| o.0 != f.seed && (o.2 - f.y).abs() < 6.0 && (o.1 - f.x).abs() < 4.0) {
                    let push = if o.1 == f.x { f.side } else { (f.x - o.1).signum() };
                    if want.abs() < 4.0 {
                        f.x += if crate::doom::minds::footing(&g.world, f.x + push, f.y) { push * dt * 5.0 } else { 0.0 };
                    }
                }
            }
            let falling = f.thrown > 0.0;
            let fast = f.vx.hypot(f.vy);
            let dir = (f.vx, f.vy);
            f.air = fly.is_some() && f.role != Role::Drone;
            let impact = f.motion(&g.world, want, if falling { None } else { fly }, dt);
            if falling && impact > 130.0 {
                let own = f.role == Role::Bot && f.follow && !f.turned;
                if !own {
                    f.hp -= (impact - 110.0) * if matches!(f.role, Role::Hero(_)) { 0.12 } else { 0.32 };
                    f.hurt = 0.1;
                    f.stun = f.stun.max(0.7);
                } else {
                    f.thrown = 0.0;
                }
                if impact > 210.0 && !own {
                    // Straight through the wall and out the other side.
                    let u = (dir.0 / fast.max(1.0), dir.1 / fast.max(1.0));
                    for k in 1..4 {
                        g.fx.dissolve(&mut g.world, c.0 + u.0 * k as f32 * 4.0, c.1 + u.1 * k as f32 * 4.0, 7, 0.85);
                    }
                    if u.0.abs() > 0.5 {
                        (f.vx, f.vy) = (dir.0 * 0.72, dir.1 * 0.6);
                    }
                    for _ in 0..12 {
                        let (vx, vy) = (dir.0 * 0.4 + self.rng.rangef(-70.0, 70.0), self.rng.rangef(-110.0, 20.0));
                        g.fx.debris(c.0, c.1, vx, vy, M::Rubble, 120);
                    }
                    g.fx.shake = g.fx.shake.max(6.0);
                }
                g.fx.burst(f.x, f.y, 10, 60.0, [170, 160, 150]);
                g.fx.shake = g.fx.shake.max(3.0);
                g.sounds.push(if own { Sfx::Slam } else { Sfx::Hit });
                self.rings.push((f.x, f.y, 0.0, 18.0));
            }
            f.animate(g.time, aim, dt);
            // Standing in fire, acid or lava.
            match g.world.mat(f.x as i32, f.y as i32 - 2) {
                M::Fire if !f.role.machine() => {
                    f.hp -= 24.0 * dt;
                    if f.ground && f.mood != Mood::Flee && f.role.civilian() {
                        (f.mood, f.t, f.face) = (Mood::Flee, 3.0, -f.face);
                    }
                }
                M::Lava | M::Acid if !matches!(f.role, Role::Fiend(1) | Role::Champion(1)) => f.hp -= 80.0 * dt,
                _ => {}
            }
        }
        // Two people stop to talk.
        for (a, b) in chats {
            let secs = self.rng.rangef(5.0, 9.0);
            let (xa, xb) = match (list.iter().find(|f| f.seed == a), list.iter().find(|f| f.seed == b)) {
                (Some(p), Some(q)) => (p.x, q.x),
                _ => continue,
            };
            for f in list.iter_mut().filter(|f| f.seed == a || f.seed == b) {
                f.mood = Mood::Talk;
                f.t = secs;
                f.face = if f.seed == a { (xb - xa).signum() } else { (xa - xb).signum() };
                f.think = if f.seed == a { 0.3 } else { 2.0 };
            }
        }
        self.folk.append(&mut list);
    }

    /// An ordinary day, with a tyrant in it.
    #[allow(clippy::too_many_arguments)]
    fn live(&mut self, g: &mut Game, f: &mut Folk, doors: &[f32], crowd: &[(u32, f32, f32, bool)], chats: &mut Vec<(u32, u32)>, to_doom: f32, px: f32, flying: bool, night: bool, village: bool, dt: f32) -> f32 {
        let pace = match f.job {
            Job::Child => 17.0,
            Job::Elder => 6.5,
            _ => 10.0,
        } + (f.seed % 7) as f32;
        let hates = f.heart + (self.loyalty - 50.0) * 0.012 < -0.78 && f.job != Job::Child;
        let mut want = 0.0;
        match f.mood {
            Mood::Flee => {
                // Make for the nearest door that isn't back the way they came.
                let door = doors.iter().copied().filter(|d| (d - f.x) * f.face > -6.0 && (d - f.x).abs() < 110.0).min_by(|a, b| (a - f.x).abs().total_cmp(&(b - f.x).abs()));
                want = f.face * (46.0 + (f.seed % 14) as f32);
                if let Some(d) = door {
                    if (d - f.x).abs() < 2.5 && f.ground && f.role == Role::Citizen {
                        f.inside = self.rng.rangef(7.0, 16.0);
                        (f.mood, f.say) = (Mood::Stroll, None);
                        return 0.0;
                    }
                }
                if !footing(&g.world, f.x + f.face * 6.0, f.y) {
                    f.face = -f.face;
                }
                if f.t <= 0.0 {
                    f.mood = Mood::Stroll;
                    f.goal = None;
                }
            }
            Mood::Arrested => {
                want = -(f.x.signum()) * 26.0;
                if f.x.abs() < 8.0 || village && to_doom > 200.0 {
                    f.hp = -999.0; // into the dungeon
                }
            }
            Mood::Kneel | Mood::Cheer => {
                f.face = (px - f.x).signum();
                if f.mood == Mood::Cheer && f.ground && self.rng.chance(dt * 1.6) {
                    f.vy = -55.0;
                }
                if f.t <= 0.0 && (f.mood == Mood::Cheer || to_doom > 74.0) {
                    f.mood = Mood::Stroll;
                    f.face = f.side;
                    f.t = 5.0;
                }
            }
            Mood::Talk => {
                if f.think <= 0.0 {
                    f.think = 3.4;
                    let line = if village && self.journey.here != 0 {
                        self.pick(&NATIVE)
                    } else if self.recent > 0.0 {
                        self.pick(&FIGHT)
                    } else if self.rng.chance(0.4) {
                        self.pick(&SMALL)
                    } else if f.heart > 0.0 {
                        self.pick(&LOYAL)
                    } else {
                        self.pick(&BITTER)
                    };
                    f.say = Some((line, 2.4));
                }
                // The conversation dies when he walks past.
                if f.t <= 0.0 || to_doom < 46.0 {
                    (f.mood, f.t) = (Mood::Stroll, if to_doom < 46.0 { 0.0 } else { 7.0 });
                    f.goal = None;
                }
            }
            _ => {
                let sees = to_doom < if flying { 90.0 } else { 54.0 };
                if self.speech > 0.0 && (f.x - BALCONY.0).abs() < 230.0 {
                    f.mood = if self.speech < 3.0 || f.seed % 3 == 0 { Mood::Cheer } else { Mood::Kneel };
                    f.t = 3.0;
                    return 0.0;
                }
                if sees && f.t <= 0.0 && self.calm > 1.0 {
                    if hates && self.unrest > 30.0 {
                        // Some won't.
                        f.face = (px - f.x).signum();
                        if f.fire_t <= 0.0 && to_doom > 14.0 {
                            f.fire_t = 4.0;
                            f.say = Some((self.pick(&HATE), 2.0));
                            f.play(Act::Punch(0, 0.0), 0.4);
                            let c = f.center();
                            self.bolts.push(Bolt { x: c.0, y: c.1 - 5.0, vx: f.face * 130.0, vy: -46.0 - to_doom * 0.3, life: 2.0, side: Side::Foe, kind: BoltKind::Stone, cruel: false, hang: 0.0 });
                        }
                        f.mood = Mood::Stroll;
                        if to_doom < 26.0 {
                            want = -f.face * 34.0;
                        }
                        return want;
                    }
                    if f.job == Job::Child && f.heart > 0.2 {
                        f.mood = Mood::Cheer;
                        f.t = 2.0;
                    } else {
                        f.mood = Mood::Kneel;
                        f.t = 1.5;
                    }
                    if self.rng.chance(0.16) {
                        let list = if f.heart + (self.loyalty - self.fear) * 0.02 > 0.0 { &PRAISE } else { &DREAD };
                        f.say = Some((list[(f.seed % 6) as usize], 2.2));
                    }
                    return 0.0;
                }
                if let Some(x) = f.post {
                    if (x - f.x).abs() > 3.0 {
                        want = (x - f.x).signum() * 24.0;
                        f.mood = Mood::Stroll;
                    } else if x == -14.0 && f.role == Role::Citizen {
                        f.mood = Mood::Kneel;
                        f.t = 30.0;
                    } else if f.role == Role::Scientist {
                        f.mood = Mood::Work;
                    }
                    return want;
                }
                // Somewhere to be.
                match f.goal {
                    None if f.think <= 0.0 => {
                        let roll = self.rng.f32();
                        let near: Vec<f32> = doors.iter().copied().filter(|d| (d - f.x).abs() < 240.0).collect();
                        let door = (!near.is_empty()).then(|| near[self.rng.range(0, near.len() as i32) as usize]);
                        f.goal = match door {
                            Some(d) if night || roll < 0.45 => Some(d),
                            Some(d) if roll < 0.6 => Some(d + 9.0 * f.side),
                            _ => Some(f.x + f.side * self.rng.rangef(60.0, 200.0)),
                        };
                        if self.rng.chance(0.3) {
                            f.side = -f.side;
                        }
                    }
                    Some(x) => {
                        f.mood = Mood::Stroll;
                        let d = x - f.x;
                        if d.abs() > 2.5 {
                            want = d.signum() * pace;
                            let ahead = f.x + d.signum() * 6.0;
                            let edge = !village && self.journey.here == 0 && (ahead < WEST as f32 + 46.0 || ahead > EAST as f32 - 46.0);
                            if edge || !footing(&g.world, ahead, f.y) {
                                (f.goal, f.side, want) = (None, -d.signum(), 0.0);
                                f.think = 0.5;
                            }
                        } else {
                            f.goal = None;
                            let door = doors.iter().any(|q| (q - x).abs() < 1.0);
                            if door && f.role == Role::Citizen {
                                f.inside = self.rng.rangef(4.0, 14.0);
                            } else {
                                f.think = self.rng.rangef(2.0, 7.0);
                                if matches!(f.job, Job::Smith | Job::Farmer | Job::Worker | Job::Baker) {
                                    f.mood = Mood::Work;
                                }
                            }
                        }
                        // Bumped into someone they know.
                        if f.t <= 0.0 && self.calm > 4.0 && self.rng.chance(dt * 0.5) {
                            if let Some(o) = crowd.iter().find(|o| o.0 != f.seed && o.3 && (o.1 - f.x).abs() < 11.0 && (o.1 - f.x).abs() > 3.0 && (o.2 - f.y).abs() < 4.0) {
                                if !chats.iter().any(|c| c.0 == o.0 || c.1 == o.0 || c.0 == f.seed || c.1 == f.seed) {
                                    chats.push((f.seed, o.0));
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        want
    }

    /// Guards with nobody to fight: follow, patrol, salute, or run towards trouble.
    #[allow(clippy::too_many_arguments)]
    fn duty(&mut self, g: &Game, f: &mut Folk, rank: &mut i32, px: f32, feet: f32, flying: bool, to_doom: f32, dt: f32) -> (f32, Option<f32>) {
        if f.follow {
            *rank += 1;
            // A wedge behind him, not a queue.
            let side = if *rank % 2 == 0 { 1.0 } else { -1.0 };
            let gap = 12.0 + (*rank / 2) as f32 * 9.0;
            let tx = if *rank <= 2 { px + side * gap } else { px - g.player.facing * (gap + 4.0 * side) };
            let d = tx - f.x;
            f.mood = Mood::Stroll;
            let mut want = 0.0;
            if d.abs() > 5.0 {
                want = d.signum() * (d.abs() * 2.0).clamp(20.0, 100.0);
            } else {
                f.face = g.player.facing;
            }
            if f.role == Role::Bot && (flying || (feet - f.y).abs() > 20.0) {
                return ((d * 2.0).clamp(-260.0, 260.0), Some(feet - 4.0 - (*rank % 3) as f32 * 8.0));
            }
            return (want, None);
        }
        let post = f.post.unwrap_or(f.x);
        if self.alarm_t > 0.0 && (self.alarm - f.x).abs() < 300.0 && (self.alarm - f.x).abs() > 90.0 && f.y > -20.0 {
            f.mood = Mood::Stroll;
            return ((self.alarm - f.x).signum() * 62.0, None);
        }
        if to_doom < 60.0 {
            f.mood = Mood::Salute;
            f.face = (px - f.x).signum();
            return (0.0, None);
        }
        f.mood = Mood::Stroll;
        // A beat to walk, for those who have one.
        let beat = if f.seed % 3 == 0 && f.y > -20.0 { (g.time * 0.05 + f.seed as f32).sin() * 34.0 } else { 0.0 };
        let d = post + beat - f.x;
        if d.abs() > 4.0 {
            return (d.signum() * if d.abs() > 60.0 { 46.0 } else { 14.0 }, None);
        }
        if self.rng.chance(dt * 0.3) {
            f.face = -f.face;
        }
        (0.0, None)
    }

    /// A fight, from the point of view of someone who'd like to survive it.
    #[allow(clippy::too_many_arguments)]
    fn battle(&mut self, g: &mut Game, f: &mut Folk, m: &Mark, ours: bool, to_doom: f32, crowd: &[(u32, f32, f32, bool)], _dt: f32) -> (f32, Option<f32>) {
        let c = f.center();
        let p = m.at;
        let d = (p.0 - c.0).hypot(p.1 - c.1);
        let dir = if p.0 >= f.x { 1.0 } else { -1.0 };
        let nerve = (f.seed >> 3) % 100;
        f.face = dir;
        let side = if ours { Side::Guard } else { Side::Foe };

        if !ours && !matches!(f.role, Role::Drone | Role::Mech | Role::Fiend(_)) {
            // Watching friends die around him breaks a man.
            if self.terror > 26.0 + nerve as f32 && f.hp < f.max * 0.8 && f.ground {
                f.mood = Mood::Broken;
                f.t = 6.0;
                f.say = Some((self.pick(&YIELD), 3.0));
                self.count_down(f);
                return (0.0, None);
            }
            // Get out from under his aim.
            let a = g.aim;
            if m.doom && self.aiming > 0.0 && f.ground && f.think <= 0.0 && (a.0 - c.0).hypot(a.1 - c.1) < 16.0 {
                f.think = 1.1 + nerve as f32 * 0.02;
                if nerve < 60 {
                    f.vy = -self.rng.rangef(70.0, 120.0);
                    f.vx = f.side * 120.0;
                    f.side = -f.side;
                }
            }
        }
        let see = clear(&g.world, (c.0, c.1 - 3.0), p);
        let (near, far, speed) = match f.role {
            Role::Mech => (60.0, 130.0, 15.0),
            Role::Drone => (30.0, 90.0, 80.0),
            Role::Fiend(_) => (if nerve < 65 { 0.0 } else { 40.0 }, if nerve < 65 { 8.0 } else { 100.0 }, 54.0),
            Role::Rebel if nerve < 45 => (0.0, 8.0, 50.0),
            Role::Bot => (24.0, 80.0, 48.0),
            _ => (34.0 + (nerve % 30) as f32, 90.0 + (nerve % 40) as f32, 34.0 + (nerve % 12) as f32),
        };
        if f.role == Role::Drone {
            let sway = (g.time * 0.9 + f.seed as f32).sin() * 56.0;
            let high = p.1 - 42.0 - (f.seed % 30) as f32 + (g.time * 1.7 + f.seed as f32).cos() * 9.0;
            if d < 170.0 && f.fire_t <= 0.0 && see {
                f.fire_t = if f.think > 0.0 { 0.12 } else { 1.5 };
                if f.fire_t > 1.0 {
                    f.think = 0.5;
                }
                self.shoot(c, p, side, BoltKind::Rifle, 0.07);
            }
            return (((p.0 + sway - f.x) * 2.0).clamp(-speed, speed), Some(high));
        }
        // Badly hurt: fall back behind the big man, or just away.
        let weak = f.hp < f.max * 0.3 && !f.role.machine() && nerve > 30;
        let mut want = 0.0;
        if weak && d < 110.0 {
            want = -dir * speed;
            f.face = dir;
        } else if d > far || !see {
            want = dir * speed;
        } else if d < near {
            want = -dir * speed * 0.8;
        } else if near > 0.0 {
            // Shift about; a still target is a dead one.
            let sway = (g.time * 0.8 + f.seed as f32).sin();
            if sway.abs() > 0.6 && f.seed % 3 != 0 {
                want = sway.signum() * speed * 0.6;
            }
            // Don't bunch up.
            if crowd.iter().filter(|o| o.0 != f.seed && (o.1 - f.x).abs() < 9.0 && (o.2 - f.y).abs() < 8.0).count() > 2 {
                want = f.side * speed * 0.8;
            }
        }
        if want != 0.0 && !footing(&g.world, f.x + want.signum() * 7.0, f.y) && near > 0.0 {
            want = 0.0;
        }
        // The brave try to get above him.
        if f.ground && p.1 < c.1 - 24.0 && d < 60.0 && near == 0.0 && f.fire_t <= 0.0 {
            f.vy = -130.0;
        }
        if f.fire_t > 0.0 || f.thrown > 0.0 {
            return (want, if f.role == Role::Bot && f.follow && (p.1 - c.1).abs() > 30.0 { Some(p.1 + 12.0) } else { None });
        }
        if near == 0.0 {
            // Hand to hand.
            if d < 13.0 + m.tall * 0.2 {
                f.fire_t = 0.9 + self.rng.f32() * 0.5;
                f.play(Act::Punch(if nerve % 2 == 0 { 0 } else { 3 }, 0.0), 0.36);
                let dmg = if matches!(f.role, Role::Fiend(_)) { 13.0 } else { 7.0 };
                self.blows.push(Blow { at: (c.0 + dir * 7.0, c.1 - 2.0), dmg, r: 11.0, foe: !ours });
                g.sounds.push(Sfx::Whoosh);
            } else if matches!(f.role, Role::Fiend(_)) && d < 70.0 && f.ground && self.rng.chance(0.03) {
                (f.vx, f.vy) = (dir * 150.0, -95.0);
                f.thrown = 0.45;
            }
        } else if d < 210.0 && see {
            match f.role {
                Role::Mech => {
                    f.fire_t = 1.9;
                    for _ in 0..3 {
                        self.shoot((c.0 + dir * 11.0, c.1 - 1.0), p, side, BoltKind::Rocket, 0.16);
                    }
                    g.sounds.push(Sfx::Fireball);
                }
                Role::Bot => {
                    f.fire_t = 0.32 + self.rng.f32() * 0.3;
                    self.shoot((c.0, c.1 - 3.0), p, side, BoltKind::Blast, 0.05);
                }
                _ if nerve % 5 == 0 && !ours && self.rng.chance(0.3) => {
                    // Lobbed over the heads of the front rank.
                    f.fire_t = 2.2;
                    f.play(Act::Punch(3, 0.0), 0.4);
                    self.shoot((c.0, c.1 - 5.0), (p.0, p.1 - d * 0.35), side, BoltKind::Rocket, 0.06);
                }
                _ => {
                    // Three rounds, then a breath. They lead a moving target.
                    f.shots += 1;
                    f.fire_t = if f.shots % 3 == 0 { 1.0 + self.rng.f32() * 0.7 } else { 0.13 };
                    let lead = if m.doom { d / 260.0 * 0.7 } else { 0.0 };
                    let q = (p.0 + g.player.vx * lead, p.1 + g.player.vy.clamp(-200.0, 200.0) * lead * 0.6);
                    self.shoot((c.0, c.1 - 3.0), q, side, BoltKind::Rifle, 0.06);
                }
            }
            if to_doom < 200.0 && ours {
                g.sounds.push(Sfx::Laser);
            }
        }
        (want, if f.role == Role::Bot && (f.follow && (p.1 - c.1).abs() > 30.0) { Some(p.1 + 12.0) } else { None })
    }

    /// Strike an enemy from the roll, once.
    pub(super) fn count_down(&mut self, f: &mut Folk) {
        if std::mem::replace(&mut f.counted, true) {
            return;
        }
        match f.role {
            Role::Fiend(r) if self.journey.here == r as usize => self.journey.left -= 1,
            Role::Fiend(_) | Role::Champion(_) | Role::Hero(_) => {}
            _ => {
                if let Some(e) = &mut self.event {
                    e.left -= 1;
                }
            }
        }
    }
}

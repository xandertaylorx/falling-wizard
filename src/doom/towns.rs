//! Life outside the capital: towns that haven't sworn to him yet, and the ones that have.

use super::*;
use crate::figure::Job;
use crate::worldgen::Town;

fn key(realm: usize, id: i32) -> i32 {
    realm as i32 * 1000 + id.clamp(-499, 499) + 500
}

/// What to call the ground he's standing on.
pub fn whereabouts(g: &Game, k: &Reign, x: f32, y: f32) -> String {
    let here = k.journey.here;
    match g.world.gen.town_at(x as i32).filter(|t| (y - t.base as f32).abs() < 160.0) {
        Some(t) => t.name.clone(),
        None if here == 0 => kingdom::district(x, y).to_string(),
        None => realms::REALMS[here].name.to_string(),
    }
}

impl Reign {
    pub(super) fn swear(&mut self, g: &mut Game, k: i32, name: &str) {
        if self.sworn.contains(&k) {
            return;
        }
        self.sworn.push(k);
        self.shift([3, 5, -4, 80, 2]);
        g.toast(format!("{name} SWEARS TO DOOM"), GREEN);
        g.toast(format!("+80 GOLD   TOWNS PAYING TRIBUTE: {}", self.sworn.len()), GOLD);
        g.sounds.push(Sfx::Chime);
        g.sounds.push(Sfx::Thunder);
        let c = g.player.center();
        self.rings.push((c.0, c.1, 0.0, 200.0));
        for f in self.folk.iter_mut().filter(|f| f.role.civilian()) {
            f.mood = if f.heart > 0.1 { Mood::Cheer } else { Mood::Kneel };
            f.t = 8.0;
        }
        for _ in 0..4 {
            self.firework(g, c);
        }
    }

    /// Whoever lives in the town around him, and what he can do about them.
    pub(super) fn step_town(&mut self, g: &mut Game, dt: f32) {
        let (px, py) = g.player.center();
        let here = self.journey.here;
        let Some(t) = g.world.gen.town_at(px as i32).filter(|t| (py - t.base as f32).abs() < 230.0) else {
            self.town = None;
            return;
        };
        let k = key(here, t.id);
        let first = self.town != Some(k);
        if first {
            self.town = Some(k);
            self.title = Some((t.name.clone(), if self.sworn.contains(&k) { "SWORN TO DOOM" } else { "SWORN TO NO ONE" }, 0.0));
        }
        self.settle(g, &t, first, dt);
    }

    fn settle(&mut self, g: &mut Game, t: &Town, first: bool, dt: f32) {
        let (px, py) = g.player.center();
        let here = self.journey.here;
        let k = key(here, t.id);
        let sworn = self.sworn.contains(&k);
        let ground = t.base as f32;
        if !g.world.in_window(t.x.clamp(px as i32 - 200, px as i32 + 200), t.base - 24) || !g.world.in_window(px as i32, t.base + 4) {
            return;
        }
        let n = self.folk.iter().filter(|f| f.role == Role::Citizen).count() as i32;
        let want = if g.weather.night() { 12 } else { 14 + t.half / 14 };
        for _ in 0..if first { want } else { 1 } {
            if n >= want {
                break;
            }
            // They come out of their own front doors.
            let d = &t.plan.doors;
            let (x, home) = if !first && !d.is_empty() && self.rng.chance(dt * 2.0) {
                ((t.x + d[self.rng.range(0, d.len() as i32) as usize]) as f32, true)
            } else if first {
                (t.x as f32 + self.rng.rangef(-t.half as f32 + 12.0, t.half as f32 - 12.0), false)
            } else {
                break;
            };
            if (x - px).abs() > 296.0 || (home && (x - px).abs() < 14.0) || !g.world.in_window(x as i32, t.base - 24) {
                continue;
            }
            let mut f = Folk::new(Role::Citizen, x, ground, self.rng.next_u32());
            if here > 0 {
                f.job = Job::Native(here as u8);
            } else if self.rng.chance(0.3) {
                f.job = Job::Farmer;
            }
            self.folk.push(f);
        }
        // The elder waits in the square.
        let post = t.x as f32 + 11.0;
        if !self.folk.iter().any(|f| f.post == Some(post)) && (post - px).abs() < 290.0 && (first || self.rng.chance(dt)) {
            let mut f = Folk::new(Role::Citizen, post, ground, t.id.unsigned_abs() * 31 + 5);
            (f.job, f.post) = (Job::Elder, Some(post));
            self.folk.push(f);
        }
        if sworn {
            for x in [t.x as f32 - 26.0, t.x as f32 + 26.0, (t.x - t.half + 16) as f32, (t.x + t.half - 16) as f32] {
                if (x - px).abs() < 290.0 && !self.folk.iter().any(|f| f.post == Some(x)) && (first || self.rng.chance(dt * 0.4)) {
                    let mut f = Folk::new(if x < t.x as f32 { Role::Soldier } else { Role::Bot }, x, ground, self.rng.next_u32());
                    f.post = Some(x);
                    self.folk.push(f);
                }
            }
        }
        let _ = py;
    }

    /// Standing in the square: demand their oath. True if E means something here.
    pub(super) fn oath(&mut self, g: &mut Game, pressed: bool) -> bool {
        let (px, _) = g.player.center();
        let feet = g.player.y + g.player.h;
        let Some(t) = g.world.gen.town_at(px as i32).filter(|t| (px - t.x as f32).abs() < 24.0 && (feet - t.base as f32).abs() < 12.0) else { return false };
        let k = key(self.journey.here, t.id);
        if self.sworn.contains(&k) || self.event.is_some() || self.folk.iter().any(|f| f.hostile()) {
            return false;
        }
        g.prompt = Some(format!("E  DEMAND THE OATH OF {}", t.name));
        if pressed {
            // The bitter ones fight, and the odds follow how he rules.
            let nerve = 58.0 - self.fear * 0.35 - self.loyalty * 0.25 - self.journey.hearts() as f32 * 4.0;
            let roll = (t.plan.doors.len() * 37 % 100) as f32 * 0.5 + self.rng.f32() * 50.0;
            if self.journey.here == 0 && roll < nerve {
                let n = 6 + t.half / 45;
                self.event = Some(Event { title: "TOWN IN REVOLT", roles: [Role::Rebel, Role::Rebel], x: t.x as f32, left: n, total: n, age: 0.0, town: Some((k, t.name.clone())) });
                self.speak("THEN I WILL TAKE IT.");
                g.toast(format!("{} DEFIES YOU", t.name), RED);
                g.sounds.push(Sfx::Thunder);
                self.scare((px, feet), 260.0);
            } else {
                self.speak("KNEEL, AND BE SPARED.");
                let name = t.name.clone();
                self.swear(g, k, &name);
            }
        }
        true
    }

    /// A sworn town in Morvenia, for raiders to choose from.
    pub(super) fn raid_target(&mut self, g: &Game) -> Option<(f32, String)> {
        let list: Vec<i32> = self.sworn.iter().copied().filter(|k| *k < 1000).collect();
        if list.is_empty() {
            return None;
        }
        let id = list[self.rng.range(0, list.len() as i32) as usize] - 500;
        g.world.gen.town(id).map(|t| (t.x as f32, t.name.clone()))
    }
}

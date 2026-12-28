//! Doom mode: the armoured sovereign of Morvenia, his powers, and the running of his realm.

pub mod arcana;
pub mod realms;

use arcana::{Beam, Blow, Chain, Falling, Pose, Sigil, Soul};
use realms::Journey;

use crate::audio::Sfx;
use crate::cell::Cell;
use crate::folk::{Folk, Mood, Role};
use crate::game::{Controls, Game};
use crate::kingdom::{self, BALCONY, EAST, LIFTS, SQUARE, THRONE, TIME_PAD, TRAM, WEST};
use crate::materials::Material as M;
use crate::mobs::Dmg;
use crate::noise::Rng;
use crate::player::Player;
use crate::render::Canvas;
use crate::spells::Card;

type P2 = (f32, f32);
type Rgb = [u8; 3];

pub const GREEN: Rgb = [110, 255, 160];
const GOLD: Rgb = [255, 206, 100];
const RED: Rgb = [255, 104, 88];
const PALE: Rgb = [214, 226, 216];

pub struct Power {
    pub name: &'static str,
    pub desc: &'static str,
    cost: f32,
    delay: f32,
    /// Fires for as long as the button is held; `cost` is per second.
    held: bool,
    pub icon: [&'static str; 7],
    pub main: Rgb,
    pub accent: Rgb,
}

pub const POWERS: [Power; 12] = [
    Power { name: "GAUNTLET BLAST", desc: "RAPID BOLTS, EVERY SIXTH ONE A CANNON", cost: 3.0, delay: 0.11, held: false, icon: [".......", "##...+.", "###.+++", "####+++", "###.+++", "##...+.", "......."], main: [150, 160, 172], accent: GREEN },
    Power { name: "DOOM RAY", desc: "HOLD: A BEAM THAT GROWS UNTIL NOTHING STANDS", cost: 24.0, delay: 0.0, held: true, icon: [".......", "##.....", "###....", "###++++", "###....", "##.....", "......."], main: [150, 160, 172], accent: GREEN },
    Power { name: "SORCERY", desc: "HOLD: LIGHTNING THAT LEAPS BETWEEN ENEMIES", cost: 24.0, delay: 0.0, held: true, icon: ["...+#..", "..+#...", ".+###..", "...+#..", "..+#...", ".+#....", ".+....."], main: [180, 140, 255], accent: [230, 214, 255] },
    Power { name: "WRIST ROCKETS", desc: "FIVE MISSILES THAT FIND THEIR OWN WAY", cost: 20.0, delay: 0.55, held: false, icon: [".....++", "....##+", "...###.", "#.###..", ".###...", "..##...", ".#..#.."], main: [170, 178, 190], accent: [255, 120, 80] },
    Power { name: "HELLFIRE", desc: "HOLD: A TORRENT OF BURNING SORCERY", cost: 26.0, delay: 0.0, held: true, icon: ["...#...", "..##.#.", ".###.##", ".##++##", "##+++##", "##+++#.", ".##+#.."], main: [255, 110, 40], accent: [255, 224, 120] },
    Power { name: "ORBITAL STRIKE", desc: "YOUR SATELLITE BURNS WHATEVER YOU POINT AT", cost: 50.0, delay: 2.2, held: false, icon: ["..###..", "...#...", "...+...", "...+...", "...+...", "..+++..", ".#+++#."], main: [160, 172, 184], accent: GREEN },
    Power { name: "DOOMBOTS", desc: "CALL DOWN MECHANICAL GUARDS THAT FOLLOW YOU", cost: 30.0, delay: 0.5, held: false, icon: [".#####.", "#######", "#+###+#", "###.###", "#.....#", "##.#.##", ".#####."], main: [160, 170, 180], accent: GREEN },
    Power { name: "TIME STOP", desc: "FREEZE EVERYONE BUT YOU FOR FIVE SECONDS", cost: 60.0, delay: 1.0, held: false, icon: [".#####.", "#..+..#", "#..+..#", "#..+++#", "#.....#", "#.....#", ".#####."], main: [230, 186, 90], accent: [170, 226, 255] },
    Power { name: "SOULS OF THE DAMNED", desc: "SIXTEEN SCREAMING DEAD RISE AND HUNT YOUR ENEMIES", cost: 45.0, delay: 1.2, held: false, icon: [".####..", "######.", "#++#++#", "#######", ".##+##.", ".#.#.#.", "#..#..#"], main: [150, 255, 190], accent: [10, 60, 32] },
    Power { name: "COLOSSUS", desc: "RAISE A FIFTY FOOT DOOMBOT OUT OF THE EARTH", cost: 70.0, delay: 1.5, held: false, icon: ["..###..", "..#+#..", "#######", "#.#+#.#", "#.###.#", "..#.#..", ".##.##."], main: [160, 172, 186], accent: GREEN },
    Power { name: "HELL CHAINS", desc: "BIND EVERYONE NEAR THE CURSOR, LIFT THEM, BREAK THEM", cost: 40.0, delay: 1.9, held: false, icon: ["##.....", "#+#....", ".#+##..", "..##+#.", "...#+##", "....##+", ".....##"], main: [255, 150, 70], accent: [255, 226, 150] },
    Power { name: "INCURSION", desc: "TEAR THE SKY AND DROP A PIECE OF ANOTHER WORLD", cost: 80.0, delay: 2.6, held: false, icon: ["+.+....", ".+###..", "+##+##.", ".#+####", ".####+#", "..##+#.", "...##.."], main: [176, 110, 80], accent: [255, 200, 110] },
];

/// Keys that only mean something in Doom mode.
#[derive(Default, Clone, Copy)]
pub struct Keys {
    pub shield: bool,
    pub shock: bool,
    pub slam: bool,
    pub blink: bool,
    pub vision: bool,
    pub decrees: bool,
    pub kneel: bool,
    /// Open the choice of realms.
    pub realms: bool,
    pub ascend: bool,
    /// Number key pressed (0-9, then - and =).
    pub num: Option<usize>,
}

const DECREES: [(&str, &str); 10] = [
    ("KNEEL", "EVERYONE NEAR YOU, NOW  (K)"),
    ("FOLLOW ME", "NEARBY GUARDS FORM UP"),
    ("HOLD HERE", "GUARDS STAND THEIR GROUND"),
    ("ATTACK THERE", "SEND GUARDS WHERE YOU'RE POINTING"),
    ("ARREST", "THE CITIZEN UNDER YOUR CURSOR"),
    ("MARTIAL LAW", "MORE FEAR, LESS UNREST, LESS LOVE"),
    ("HOLD A FEAST", "-200 GOLD, LOYALTY UP"),
    ("RAISE A TAX", "+250 GOLD, LOYALTY DOWN"),
    ("RECRUIT GUARDS", "-150 GOLD, FOUR MORE SOLDIERS"),
    ("REBUILD THE CITY", "-100 GOLD, EVERY STONE PUT BACK"),
];

/// Fear, loyalty, unrest, gold, soldiers.
type Effect = [i32; 5];
struct Petition {
    who: &'static str,
    ask: &'static str,
    a: (&'static str, Effect),
    b: (&'static str, Effect),
}

const PETITIONS: [Petition; 9] = [
    Petition { who: "A BAKER", ask: "THE HARVEST FAILED, SIRE. OPEN THE ROYAL STORES?", a: ("FEED THEM", [0, 9, -6, -120, 0]), b: ("LET THEM EARN IT", [6, -6, 5, 0, 0]) },
    Petition { who: "THE GENERAL", ask: "KARSK MASSES ON OUR BORDER. GIVE ME MORE MEN.", a: ("ARM THEM", [2, 0, -2, -180, 6]), b: ("I AM ENOUGH", [8, 2, 0, 0, 0]) },
    Petition { who: "A SPYMASTER", ask: "WE CAUGHT A REBEL PRINTER. WHAT SHALL WE DO?", a: ("THE DUNGEON", [9, -5, -8, 0, 0]), b: ("LET THEM PRINT", [-5, 8, 3, 0, 0]) },
    Petition { who: "AN ENGINEER", ask: "THE REACTOR COULD LIGHT EVERY HOME IN GRAUWICK.", a: ("LIGHT THE CITY", [0, 12, -8, -220, 0]), b: ("POWER THE FOUNDRY", [5, -3, 2, 160, 0]) },
    Petition { who: "A FOREIGN ENVOY", ask: "MY KING OFFERS GOLD IF YOU'LL SIGN HIS TREATY.", a: ("TAKE THE GOLD", [-6, -2, 0, 300, 0]), b: ("SEND HIM HOME", [6, 6, -2, 0, 0]) },
    Petition { who: "A MOTHER", ask: "MY SON STOLE BREAD AND SITS IN YOUR CELLS.", a: ("FREE HIM", [-4, 9, -3, 0, 0]), b: ("THE LAW IS THE LAW", [7, -6, 3, 0, 0]) },
    Petition { who: "THE GUILD MASTER", ask: "THE MERCHANTS WILL PAY TO TRADE AFTER CURFEW.", a: ("ALLOW IT", [-3, 4, 2, 180, 0]), b: ("CURFEW STANDS", [5, -4, -5, 0, 0]) },
    Petition { who: "A SCULPTOR", ask: "I WISH TO CARVE YOU A GREATER STATUE, SIRE.", a: ("CARVE IT", [5, 5, 0, -150, 0]), b: ("CARVE THE HEROES", [-2, 9, -4, -80, 0]) },
    Petition { who: "A DESERTER", ask: "I RAN FROM THE BORDER. I BEG FOR MERCY.", a: ("SERVE AGAIN", [-3, 7, 0, 0, 1]), b: ("MAKE AN EXAMPLE", [11, -7, 2, 0, 0]) },
];

const SPEECH: [&str; 5] = ["PEOPLE OF MORVENIA.", "THE WORLD BEYOND OUR WALLS IS BURNING.", "HERE THERE IS ORDER. HERE THERE IS BREAD.", "NO ARMY, NO GOD, NO HERO WILL TOUCH YOU.", "BECAUSE YOU HAVE DOOM."];

const PRAISE: [&str; 6] = ["HAIL DOOM!", "LONG MAY HE REIGN!", "THE SOVEREIGN!", "BLESS YOU, SIRE", "HE WALKS AMONG US", "MY LORD!"];
const DREAD: [&str; 6] = ["DON'T LOOK UP", "FORGIVE ME, LORD", "KEEP YOUR HEAD DOWN", "IT'S HIM...", "PLEASE, NO", "YES, MY LORD"];
const PANIC: [&str; 5] = ["RUN!", "HELP!", "GUARDS!", "GET INSIDE!", "MERCY!"];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    Doom,
    Guard,
    Foe,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum BoltKind {
    Blast,
    Rifle,
    Missile,
    Rocket,
    /// Every sixth gauntlet bolt.
    Heavy,
}

struct Bolt {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    life: f32,
    side: Side,
    kind: BoltKind,
    /// Doom was pointing at a civilian or a guard, so it won't spare them.
    cruel: bool,
    /// Caught in mid-air, seconds until it flies back.
    hang: f32,
}

struct Event {
    title: &'static str,
    roles: [Role; 2],
    x: f32,
    left: i32,
    total: i32,
    age: f32,
}

struct Strike {
    x: f32,
    /// What it's burning.
    y: i32,
    t: f32,
}

struct Arc {
    pts: Vec<P2>,
    life: f32,
    col: Rgb,
}

pub struct Reign {
    pub fear: f32,
    pub loyalty: f32,
    pub unrest: f32,
    pub gold: f32,
    pub troops: i32,
    pub martial: bool,
    pub wave: i32,

    pub folk: Vec<Folk>,
    bolts: Vec<Bolt>,
    /// Explosions the game saw this frame.
    pub blasts: Vec<(f32, f32, i32)>,
    event: Option<Event>,
    next_event: f32,
    strikes: Vec<Strike>,
    arcs: Vec<Arc>,
    rings: Vec<(f32, f32, f32, f32)>,
    ghosts: Vec<(f32, f32, f32, f32)>,
    ray: Option<(P2, P2)>,

    pub shield: bool,
    shield_hit: f32,
    pub vision: bool,
    pub menu: bool,
    pub sitting: bool,
    petition: Option<usize>,
    petition_t: f32,
    speech: f32,
    speech_cd: f32,
    say: Option<(String, f32)>,
    pub frozen: f32,
    slamming: bool,
    shock_cd: f32,
    slam_cd: f32,
    blink_cd: f32,
    tick: f32,
    arm: bool,
    aiming: f32,
    grip: bool,
    aim_prev: P2,
    aim_vel: P2,
    /// Seconds since Doom last did something violent.
    calm: f32,
    income_t: f32,
    crowd_t: f32,
    cape: [P2; 11],
    cape_v: [P2; 11],
    pub intro: f32,
    tram: f32,
    rng: Rng,
    kills: u32,

    pub journey: Journey,
    pose: Pose,
    pose_t: f32,
    pose_len: f32,
    /// Seconds stood doing nothing: he folds his arms.
    still: f32,
    /// Seconds left on one knee after a landing.
    land_t: f32,
    /// How long the Doom Ray has been burning.
    beam_t: f32,
    shots: u32,
    pub ascend: f32,
    pub ascend_cd: f32,
    sigils: Vec<Sigil>,
    souls: Vec<Soul>,
    chains: Vec<Chain>,
    falling: Vec<Falling>,
    beams: Vec<Beam>,
    blows: Vec<Blow>,
}

impl Reign {
    pub fn new(seed: u64) -> Self {
        Self {
            fear: 45.0,
            loyalty: 50.0,
            unrest: 20.0,
            gold: 600.0,
            troops: 16,
            martial: false,
            wave: 0,
            folk: Vec::new(),
            bolts: Vec::new(),
            blasts: Vec::new(),
            event: None,
            next_event: 50.0,
            strikes: Vec::new(),
            arcs: Vec::new(),
            rings: Vec::new(),
            ghosts: Vec::new(),
            ray: None,
            shield: false,
            shield_hit: 0.0,
            vision: false,
            menu: false,
            sitting: false,
            petition: None,
            petition_t: 0.0,
            speech: 0.0,
            speech_cd: 0.0,
            say: None,
            frozen: 0.0,
            slamming: false,
            shock_cd: 0.0,
            slam_cd: 0.0,
            blink_cd: 0.0,
            tick: 0.0,
            arm: false,
            aiming: 0.0,
            grip: false,
            aim_prev: (0.0, 0.0),
            aim_vel: (0.0, 0.0),
            calm: 99.0,
            income_t: 0.0,
            crowd_t: 0.0,
            cape: [(0.0, 0.0); 11],
            cape_v: [(0.0, 0.0); 11],
            intro: 0.0,
            tram: 0.0,
            rng: Rng::new(seed ^ 0xD00D),
            kills: 0,
            journey: Journey::default(),
            pose: Pose::None,
            pose_t: 0.0,
            pose_len: 1.0,
            still: 0.0,
            land_t: 0.0,
            beam_t: 0.0,
            shots: 0,
            ascend: 0.0,
            ascend_cd: 0.0,
            sigils: Vec::new(),
            souls: Vec::new(),
            chains: Vec::new(),
            falling: Vec::new(),
            beams: Vec::new(),
            blows: Vec::new(),
        }
    }

    pub fn save(&self) -> String {
        format!("{},{},{},{},{},{},{},{},{}", self.fear, self.loyalty, self.unrest, self.gold, self.troops, self.martial as i32, self.wave, self.kills, self.journey.conquered)
    }

    pub fn restore(&mut self, s: &str) {
        let n: Vec<f32> = s.split(',').filter_map(|v| v.parse().ok()).collect();
        if let Some(c) = n.get(8) {
            self.journey.conquered = *c as u8;
        }
        if n.len() >= 8 {
            (self.fear, self.loyalty, self.unrest, self.gold) = (n[0], n[1], n[2], n[3]);
            (self.troops, self.martial, self.wave, self.kills) = (n[4] as i32, n[5] > 0.5, n[6] as i32, n[7] as u32);
        }
    }

    /// After dying or jumping somewhere else entirely.
    pub fn reset(&mut self) {
        self.folk.clear();
        self.bolts.clear();
        self.crowd_t = 0.0;
        self.sitting = false;
        self.menu = false;
        self.slamming = false;
        self.grip = false;
        self.shield = false;
        self.cape = [(0.0, 0.0); 11];
        self.speech = 0.0;
        self.petition = None;
        self.strikes.clear();
        self.souls.clear();
        self.chains.clear();
        self.falling.clear();
        self.journey.menu = false;
        self.journey.tear = None;
    }

    fn shift(&mut self, [f, l, u, g, t]: Effect) {
        self.fear = (self.fear + f as f32).clamp(0.0, 100.0);
        self.loyalty = (self.loyalty + l as f32).clamp(0.0, 100.0);
        self.unrest = (self.unrest + u as f32).clamp(0.0, 100.0);
        self.gold = (self.gold + g as f32).max(0.0);
        self.troops = (self.troops + t).max(0);
    }

    fn speak(&mut self, s: impl Into<String>) {
        self.say = Some((s.into(), 2.6));
    }

    fn pay(&mut self, g: &mut Game, cost: f32) -> bool {
        if self.gold >= cost {
            self.gold -= cost;
            true
        } else {
            g.toast("THE TREASURY IS EMPTY", RED);
            g.sounds.push(Sfx::Tick);
            false
        }
    }

    // ---------- what the player does ----------

    pub fn act(&mut self, g: &mut Game, ctl: &Controls, dt: f32) {
        let keys = ctl.doom;
        let aim = ctl.aim;
        let c = g.player.center();
        let inst = ((aim.0 - self.aim_prev.0) / dt.max(0.001), (aim.1 - self.aim_prev.1) / dt.max(0.001));
        self.aim_prev = aim;
        let k = (dt * 12.0).min(1.0);
        self.aim_vel.0 += (inst.0 - self.aim_vel.0) * k;
        self.aim_vel.1 += (inst.1 - self.aim_vel.1) * k;
        if g.options.creative {
            g.player.mana = crate::player::MAX_MANA;
        }
        self.shock_cd -= dt;
        self.slam_cd -= dt;
        self.blink_cd -= dt;
        // Both hands are full while he's tearing a way through.
        if self.opening() {
            (g.player.vx, g.player.vy) = (0.0, -6.0);
            return;
        }
        if keys.realms {
            self.journey.menu = !self.journey.menu;
            self.menu = false;
            g.sounds.push(Sfx::Click);
        }
        if keys.ascend {
            self.toggle_ascend(g);
        }

        if keys.decrees {
            self.menu = !self.menu;
            self.journey.menu = false;
            g.sounds.push(Sfx::Click);
        }
        if let Some(n) = keys.num {
            if self.journey.menu {
                if (1..=6).contains(&n) {
                    self.choose_realm(g, n - 1);
                    return;
                }
            } else if self.petition.is_some() && (n == 1 || n == 2) {
                self.judge(g, n - 1);
            } else if self.menu {
                if n < 10 {
                    self.decree(g, if n == 0 { 9 } else { n - 1 });
                }
            } else {
                g.spell = match n {
                    0 => 9,
                    10 | 11 => n,
                    _ => n - 1,
                };
            }
        }
        if keys.kneel {
            self.decree(g, 0);
        }
        if keys.vision {
            self.vision = !self.vision;
            g.sounds.push(Sfx::Chime);
        }
        if keys.shield {
            self.shield = !self.shield;
            g.sounds.push(if self.shield { Sfx::Freeze } else { Sfx::Pop });
            if self.shield {
                self.catch_fire(g);
            }
        }
        if self.shield {
            g.player.mana -= if g.options.creative { 0.0 } else { 30.0 * dt };
            if g.player.mana <= 0.0 {
                self.shield = false;
            }
        }
        if self.sitting && (ctl.input.left || ctl.input.right || ctl.input.up || ctl.input.broom) {
            self.sitting = false;
            self.petition = None;
        }
        if self.sitting {
            return;
        }
        if keys.shock && self.shock_cd <= 0.0 && self.spend(g, 20.0) {
            self.shock_cd = 0.9;
            self.shockwave(g, c, 95.0, 42.0);
        }
        if keys.slam && self.slam_cd <= 0.0 && self.spend(g, 15.0) {
            self.slam_cd = 0.8;
            self.slamming = true;
            g.player.broom = false;
            g.player.vy = if g.player.on_ground { -120.0 } else { 420.0 };
        }
        if keys.blink && self.blink_cd <= 0.0 && self.spend(g, 12.0) {
            self.blink(g, aim);
        }

        // Telekinesis on the right button: matter, creatures and people alike.
        if ctl.secondary && !self.menu && !self.journey.menu {
            self.aiming = 0.4;
            self.grip = true;
            let person = self.folk.iter().any(|f| f.held);
            for f in &mut self.folk {
                let (fx, fy) = f.center();
                let near = (fx - aim.0).powi(2) + (fy - aim.1).powi(2) < 13.0 * 13.0;
                if (f.held || near) && !f.role.titan() && f.rise <= 0.0 {
                    f.held = true;
                    f.vx = (aim.0 - fx) * 9.0;
                    f.vy = (aim.1 - fy) * 9.0;
                    f.thrown = 1.5;
                    if f.role.civilian() && f.say.is_none() {
                        f.say = Some(("MERCY!", 1.2));
                    }
                }
            }
            if !person {
                let tip = g.player.staff_tip(aim.0, aim.1);
                g.spells.beam_tick(Card::GravityGun, tip, aim, dt, &mut g.world, &mut g.fx, &mut g.mobs);
                self.tear_facade(g, aim);
            }
            self.scare(aim, 40.0);
        } else if self.grip {
            self.grip = false;
            let mut v = (self.aim_vel.0 * 1.1, self.aim_vel.1 * 1.1);
            let sp = v.0.hypot(v.1);
            if sp < 70.0 {
                let (dx, dy) = (aim.0 - c.0, aim.1 - c.1);
                let d = dx.hypot(dy).max(1.0);
                v = (dx / d * 240.0, dy / d * 240.0 - 40.0);
            } else if sp > 460.0 {
                v = (v.0 * 460.0 / sp, v.1 * 460.0 / sp);
            }
            for f in self.folk.iter_mut().filter(|f| f.held) {
                f.held = false;
                f.thrown = 2.5;
                (f.vx, f.vy) = v;
                self.calm = 0.0;
            }
            g.spells.release_grab(v, &mut g.fx, &mut g.mobs);
        }

        self.ray = None;
        self.aiming = (self.aiming - dt).max(0.0);
        if ctl.primary && !self.menu && !self.journey.menu {
            self.aiming = 0.5;
            self.fire(g, aim, dt);
        }
        self.use_things(g, ctl.interact);
        self.smash_through(g, ctl);
    }

    fn spend(&mut self, g: &mut Game, cost: f32) -> bool {
        if g.player.mana >= cost {
            g.player.mana -= cost;
            true
        } else {
            if g.fizzle <= 0.0 {
                g.sounds.push(Sfx::Tick);
            }
            g.fizzle = 0.3;
            false
        }
    }

    fn cruel(&self, aim: P2) -> bool {
        self.folk.iter().any(|f| !f.role.hostile() && f.hit(aim.0, aim.1, 3.0))
    }

    fn fire(&mut self, g: &mut Game, aim: P2, dt: f32) {
        let i = g.spell.min(POWERS.len() - 1);
        let p = &POWERS[i];
        if p.held {
            if !self.spend(g, p.cost * dt) {
                return;
            }
        } else if g.cooldown > 0.0 {
            return;
        } else if !self.spend(g, p.cost) {
            g.cooldown = 0.25;
            return;
        } else {
            g.cooldown = p.delay;
        }
        let tip = g.player.staff_tip(aim.0, aim.1);
        let (dx, dy) = (aim.0 - tip.0, aim.1 - tip.1);
        let d = dx.hypot(dy).max(0.01);
        let u = (dx / d, dy / d);
        let cruel = self.cruel(aim);
        match i {
            0 => {
                self.arm = !self.arm;
                let s = self.rng.rangef(-0.025, 0.025);
                let off = if self.arm { 1.2 } else { -1.2 };
                self.shots += 1;
                let heavy = self.shots % 6 == 0;
                let kind = if heavy { BoltKind::Heavy } else { BoltKind::Blast };
                if heavy {
                    self.sigil((tip.0 + u.0 * 3.0, tip.1 + u.1 * 3.0), 8.0, u, GREEN, 0.4);
                    g.fx.shake = g.fx.shake.max(3.0);
                    g.sounds.push(Sfx::Pop);
                }
                self.bolts.push(Bolt { x: tip.0 - u.1 * off, y: tip.1 + u.0 * off, vx: (u.0 - u.1 * s) * 430.0, vy: (u.1 + u.0 * s) * 430.0, life: 1.1, side: Side::Doom, kind, cruel, hang: 0.0 });
                g.fx.burst(tip.0, tip.1, 3, 50.0, GREEN);
                g.sounds.push(Sfx::Laser);
            }
            1 => {
                // The longer it burns, the wider it gets.
                if self.beam_t == 0.0 {
                    self.sigil((tip.0 + u.0 * 2.0, tip.1 + u.1 * 2.0), 10.0, u, GREEN, 0.6);
                }
                self.beam_t += dt;
                self.strike_pose(Pose::Both, 0.12);
                let grown = (self.beam_t / 1.6).min(1.0) * if self.ascend > 0.0 { 1.6 } else { 1.0 };
                let might = self.might() * (1.0 + grown);
                // March to the first thing in the way.
                let (mut x, mut y) = tip;
                let mut hit = false;
                for _ in 0..560 {
                    x += u.0 * 0.5;
                    y += u.1 * 0.5;
                    if !g.world.mat(x.floor() as i32, y.floor() as i32).passable() {
                        hit = true;
                        break;
                    }
                }
                self.ray = Some((tip, (x, y)));
                let len = (x - tip.0).hypot(y - tip.1);
                for f in &mut self.folk {
                    let (fx, fy) = f.center();
                    let along = (fx - tip.0) * u.0 + (fy - tip.1) * u.1;
                    let side = ((fx - tip.0) * -u.1 + (fy - tip.1) * u.0).abs();
                    let (w, h) = f.role.size();
                    if along > 0.0 && along < len + 3.0 && side < (w + h) * 0.3 + 2.0 + grown * 3.0 && (f.role.hostile() || cruel) {
                        f.hp -= 240.0 * might * dt;
                        f.hurt = 0.05;
                        f.vx += u.0 * 300.0 * dt;
                    }
                }
                g.mobs.damage_area(x, y, 6.0, 160.0 * dt, Dmg::Fire, &mut g.fx);
                self.tick -= dt;
                if self.tick <= 0.0 {
                    self.tick = 0.05;
                    g.sounds.push(Sfx::Zap);
                    if hit {
                        g.fx.dissolve(&mut g.world, x, y, 3 + (grown * 4.0) as i32, 0.75);
                        g.fx.burst(x, y, 6 + (grown * 8.0) as usize, 90.0 + grown * 60.0, GREEN);
                        g.world.ignite_at(x as i32, y as i32);
                        self.scare((x, y), 80.0);
                    }
                }
                g.fx.shake = g.fx.shake.max(1.2 + grown * 1.8);
            }
            2 => {
                self.tick -= dt;
                if self.tick <= 0.0 {
                    self.tick = 0.06;
                    let mut from = tip;
                    let mut hit: Vec<usize> = Vec::new();
                    for hop in 0..5 {
                        let probe = if hop == 0 { aim } else { from };
                        let reach = if hop == 0 { 34.0 } else { 60.0 };
                        let best = self
                            .folk
                            .iter()
                            .enumerate()
                            .filter(|(i, f)| !hit.contains(i) && (f.role.hostile() || (cruel && hop == 0)))
                            .map(|(i, f)| (i, (f.center().0 - probe.0).hypot(f.center().1 - probe.1)))
                            .filter(|(_, d)| *d < reach)
                            .min_by(|a, b| a.1.total_cmp(&b.1));
                        let Some((i, _)) = best else { break };
                        let to = self.folk[i].center();
                        self.arc(from, to, [206, 160, 255]);
                        self.folk[i].hp -= 13.0 * self.might();
                        self.folk[i].hurt = 0.06;
                        g.fx.burst(to.0, to.1, 3, 70.0, [220, 190, 255]);
                        hit.push(i);
                        from = to;
                    }
                    if hit.is_empty() {
                        let l = d.min(150.0);
                        let to = (tip.0 + u.0 * l, tip.1 + u.1 * l);
                        self.arc(tip, to, [206, 160, 255]);
                        from = to;
                    }
                    g.mobs.damage_area(from.0, from.1, 12.0, 14.0, Dmg::Lightning, &mut g.fx);
                    if self.rng.chance(0.2) {
                        g.spells.zaps.push(from);
                    }
                    g.sounds.push(Sfx::Zap);
                    self.scare(from, 60.0);
                }
            }
            3 => {
                for k in 0..5 {
                    let a = u.1.atan2(u.0) + (k as f32 - 2.0) * 0.34;
                    self.bolts.push(Bolt { x: tip.0, y: tip.1, vx: a.cos() * 150.0, vy: a.sin() * 150.0 - 40.0, life: 2.6, side: Side::Doom, kind: BoltKind::Missile, cruel, hang: 0.0 });
                }
                g.sounds.push(Sfx::Throw);
                g.sounds.push(Sfx::Fireball);
            }
            4 => {
                self.strike_pose(Pose::Both, 0.12);
                g.spells.beam_tick(Card::Fireball, tip, aim, dt, &mut g.world, &mut g.fx, &mut g.mobs);
                for f in &mut self.folk {
                    let (fx, fy) = f.center();
                    let along = (fx - tip.0) * u.0 + (fy - tip.1) * u.1;
                    let side = ((fx - tip.0) * -u.1 + (fy - tip.1) * u.0).abs();
                    if along > 0.0 && along < 110.0 && side < 7.0 && (f.role.hostile() || cruel) {
                        f.hp -= 110.0 * dt;
                        f.hurt = 0.04;
                    }
                }
                self.scare(aim, 70.0);
            }
            5 => {
                self.strikes.push(Strike { x: aim.0, y: 0, t: 0.0 });
                self.strike_pose(Pose::Sky, 1.0);
                self.sigil((aim.0, g.world.surface_at(aim.0 as i32) as f32 - 1.0), 20.0, (0.0, 1.0), GREEN, 1.2);
                self.speak("BURN.");
                g.sounds.push(Sfx::Chime);
            }
            6 => {
                if self.folk.iter().filter(|f| f.role == Role::Bot && f.follow).count() >= 8 {
                    g.toast("EIGHT DOOMBOTS ALREADY FOLLOW YOU", PALE);
                } else {
                    // They arrive like shells.
                    for k in 0..2 {
                        let mut b = Folk::new(Role::Bot, aim.0 + k as f32 * 12.0 - 6.0, g.cam.1 - 110.0, self.rng.next_u32());
                        while g.world.mat(b.x as i32, b.y as i32).solid() && b.y > g.cam.1 - 190.0 {
                            b.y -= 12.0;
                        }
                        b.follow = true;
                        b.thrown = 3.0;
                        b.vy = 260.0;
                        self.folk.push(b);
                    }
                    g.sounds.push(Sfx::Whoosh);
                }
            }
            8 => self.cast_souls(g, cruel),
            9 => {
                if self.folk.iter().any(|f| f.role == Role::Colossus) {
                    g.toast("YOUR COLOSSUS ALREADY WALKS", PALE);
                } else {
                    let side = (aim.0 - g.player.center().0).signum();
                    let x = g.player.center().0 + side * 44.0;
                    self.raise(g, Role::Colossus, x);
                    if let Some(f) = self.folk.last_mut().filter(|f| f.role == Role::Colossus) {
                        f.follow = true;
                        f.face = side;
                    }
                    self.strike_pose(Pose::Raise, 2.2);
                    self.sigil((x, g.world.surface_at(x as i32) as f32 - 1.0), 30.0, (0.0, 1.0), GREEN, 2.8);
                    g.sounds.push(Sfx::Thunder);
                    g.sounds.push(Sfx::Slam);
                    self.speak("RISE, COLOSSUS.");
                }
            }
            10 => {
                if !self.cast_chains(g, aim, cruel) {
                    g.toast("NO ONE THERE TO BIND", PALE);
                    g.player.mana += p.cost;
                    g.cooldown = 1.0;
                }
            }
            11 => self.cast_incursion(g, aim),
            _ => {
                self.frozen = 5.0;
                self.strike_pose(Pose::Catch, 1.2);
                self.sigil(g.player.center(), 52.0, (1.0, 0.0), [170, 226, 255], 1.8);
                for k in 0..g.mobs.list.len() {
                    g.mobs.freeze(k, 5.0);
                }
                self.rings.push((aim.0, aim.1, 0.0, 260.0));
                g.fx.flash = 0.5;
                g.sounds.push(Sfx::Freeze);
                g.sounds.push(Sfx::Thunder);
                self.speak("TIME ITSELF OBEYS.");
            }
        }
        if !matches!(i, 6 | 7 | 9) {
            self.calm = 0.0;
        }
    }

    fn arc(&mut self, a: P2, b: P2, col: Rgb) {
        let n = ((a.0 - b.0).hypot(a.1 - b.1) / 6.0).ceil().max(2.0) as i32;
        let mut pts = vec![a];
        for k in 1..n {
            let t = k as f32 / n as f32;
            let w = 4.0;
            pts.push((a.0 + (b.0 - a.0) * t + self.rng.rangef(-w, w), a.1 + (b.1 - a.1) * t + self.rng.rangef(-w, w)));
        }
        pts.push(b);
        self.arcs.push(Arc { pts, life: 0.12, col });
    }

    /// Telekinesis rips chunks out of the buildings behind you.
    fn tear_facade(&mut self, g: &mut Game, aim: P2) {
        if g.spells.held.len() > 260 {
            return;
        }
        for _ in 0..14 {
            let a = self.rng.rangef(0.0, std::f32::consts::TAU);
            let r = self.rng.f32().sqrt() * 8.0;
            let (x, y) = ((aim.0 + a.cos() * r) as i32, (aim.1 + a.sin() * r) as i32);
            if g.world.back(x, y).city() && g.world.mat(x, y) == M::Empty {
                g.world.set_back(x, y, M::Empty);
                g.spells.held.push((M::Rubble, self.rng.next_u32() as u8));
            }
        }
    }

    fn shockwave(&mut self, g: &mut Game, (x, y): P2, reach: f32, dmg: f32) {
        self.rings.push((x, y, 0.0, reach));
        for f in &mut self.folk {
            let (fx, fy) = f.center();
            let (dx, dy) = (fx - x, fy - y);
            let d = dx.hypot(dy).max(1.0);
            if d > reach || f.role.guard() {
                continue;
            }
            let k = 1.0 - d / reach * 0.7;
            if !f.role.titan() {
                f.vx = dx / d * 300.0 * k;
                f.vy = dy / d * 160.0 * k - 130.0 * k;
                f.thrown = 1.2;
            }
            f.hp -= if f.role.hostile() { dmg * k } else { 4.0 };
            f.hurt = 0.1;
        }
        g.mobs.damage_area(x, y, reach, dmg, Dmg::Blast, &mut g.fx);
        // Loose matter in the street goes flying too.
        for _ in 0..500 {
            let a = self.rng.rangef(0.0, std::f32::consts::TAU);
            let r = self.rng.f32() * reach * 0.8;
            let (px, py) = ((x + a.cos() * r) as i32, (y + a.sin() * r) as i32);
            if let Some(c) = g.world.get(px, py) {
                if c.mat.kind() == crate::materials::Kind::Powder {
                    g.world.set(px, py, Cell::EMPTY);
                    g.fx.debris(px as f32, py as f32, a.cos() * 200.0, a.sin() * 120.0 - 100.0, c.mat, c.shade);
                }
            }
        }
        for b in &mut self.bolts {
            if b.side == Side::Foe && (b.x - x).hypot(b.y - y) < reach {
                b.side = Side::Doom;
                (b.vx, b.vy) = (-b.vx * 1.3, -b.vy * 1.3);
            }
        }
        for k in 0..48 {
            let a = k as f32 / 48.0 * std::f32::consts::TAU;
            g.fx.mote(x, y, a.cos() * 260.0, a.sin() * 260.0, 0.35, GREEN, 1.4, 0.0, 0.0);
        }
        g.fx.shake = (g.fx.shake + 7.0).min(14.0);
        g.fx.flash = g.fx.flash.max(0.12);
        g.sounds.push(Sfx::Slam);
        self.calm = 0.0;
        self.scare((x, y), 130.0);
    }

    fn blink(&mut self, g: &mut Game, aim: P2) {
        self.blink_cd = 0.25;
        let c = g.player.center();
        let (dx, dy) = (aim.0 - c.0, aim.1 - c.1);
        let d = dx.hypot(dy).max(1.0);
        let l = d.min(190.0);
        self.ghosts.push((g.player.x, g.player.y, g.player.facing, 0.5));
        for p in [c, (c.0 + dx / d * l, c.1 + dy / d * l)] {
            for k in 0..40 {
                let a = k as f32 * 0.157;
                let s = self.rng.rangef(20.0, 120.0);
                g.fx.mote(p.0, p.1, a.cos() * s, a.sin() * s, 0.5, if k % 3 == 0 { [235, 255, 240] } else { GREEN }, 1.4, 0.0, 0.0);
            }
        }
        g.player.teleport(c.0 + dx / d * l, c.1 + dy / d * l + 7.0, &g.world);
        g.fx.flash = g.fx.flash.max(0.15);
        g.sounds.push(Sfx::Whoosh);
        g.sounds.push(Sfx::Freeze);
        self.cape = [(0.0, 0.0); 11];
    }

    /// At supersonic speed walls are a suggestion.
    fn smash_through(&mut self, g: &mut Game, ctl: &Controls) {
        // Where he's pushing, so a wall that stops him dead still gives way.
        let i = ctl.input;
        let (vx, vy) = ((i.right as i32 - i.left as i32) as f32, (i.down as i32 - i.up as i32) as f32);
        let sp = vx.hypot(vy);
        if !g.player.boosting || sp < 0.5 {
            return;
        }
        let c = g.player.center();
        for k in [3.5f32, 6.0, 9.0, 13.0] {
            let (x, y) = (c.0 + vx / sp * k, c.1 + vy / sp * k);
            // Anything across his whole height or width, except the ground itself.
            let hit = (-3..=3).any(|i| {
                let (px, py) = ((x + vy / sp * i as f32) as i32, (y + vx / sp * i as f32 * 2.2) as i32);
                (py as f32) < g.world.surface_at(px) as f32 - 2.0 && g.world.mat(px, py).solid()
            });
            if hit {
                g.fx.explode(&mut g.world, x, y, 11, 0.0);
                g.fx.hitstop = 0.0;
                self.calm = 0.0;
                return;
            }
        }
    }

    /// The throne, the lifts, the balcony and the laboratory.
    fn use_things(&mut self, g: &mut Game, pressed: bool) {
        if self.journey.here != 0 {
            return;
        }
        let feet = (g.player.x + g.player.w * 0.5, g.player.y + g.player.h);
        let near = |x: f32, y: f32, r: f32| (feet.0 - x).abs() < r && (feet.1 - y).abs() < 8.0;
        let mut prompt = None;
        if near(THRONE.0, THRONE.1, 9.0) {
            prompt = Some("E  SIT ON THE THRONE".to_string());
            if pressed {
                self.sitting = true;
                self.petition_t = 1.2;
                g.player.broom = false;
                self.speak("BRING THEM IN.");
                g.sounds.push(Sfx::Slam);
            }
        } else if near(BALCONY.0 + 20.0, BALCONY.1, 16.0) && self.speech <= 0.0 {
            prompt = Some(if self.speech_cd > 0.0 { "THE CROWD STILL ECHOES YOUR LAST SPEECH".into() } else { "E  ADDRESS YOUR PEOPLE".into() });
            if pressed && self.speech_cd <= 0.0 {
                self.speech = 14.0;
                self.speech_cd = 90.0;
                g.sounds.push(Sfx::Chime);
                for k in 0..26 {
                    let x = 150.0 + self.rng.rangef(0.0, 130.0);
                    self.folk.push(Folk::new(Role::Citizen, x, -1.0, k * 7919 + 13));
                }
            }
        } else if near(TIME_PAD.0, TIME_PAD.1, 13.0) {
            prompt = Some("E  TIME PLATFORM: TURN THE HOUR".into());
            if pressed {
                g.weather.time = (g.weather.time + 0.125).fract();
                g.fx.flash = 0.6;
                self.rings.push((TIME_PAD.0, TIME_PAD.1 - 20.0, 0.0, 120.0));
                g.sounds.push(Sfx::Thunder);
                g.sounds.push(Sfx::Freeze);
            }
        } else if near(68.0, 72.0, 9.0) {
            prompt = Some("E  BUILD A DOOMBOT  (80 GOLD)".into());
            if pressed && self.pay(g, 80.0) {
                let mut b = Folk::new(Role::Bot, 80.0, 71.0, self.rng.next_u32());
                b.follow = true;
                self.folk.push(b);
                g.fx.burst(80.0, 66.0, 40, 90.0, GREEN);
                g.sounds.push(Sfx::Zap);
                self.speak("RISE.");
            }
        } else if let Some(i) = LIFTS.iter().position(|l| near(l.0, l.1, 6.0)) {
            let to = LIFTS[(i + 1) % LIFTS.len()];
            prompt = Some(format!("E  LIFT TO {}", to.2));
            if pressed {
                g.world.recenter(to.0, to.1);
                g.player.teleport(to.0, to.1 - 1.0, &g.world);
                g.cam = g.player.center();
                g.fx.flash = 0.2;
                g.sounds.push(Sfx::Chime);
                self.cape = [(0.0, 0.0); 11];
                self.crowd_t = 0.0;
            }
        }
        if prompt.is_some() {
            g.prompt = prompt;
        }
    }

    fn judge(&mut self, g: &mut Game, pick: usize) {
        let Some(i) = self.petition.take() else { return };
        let p = &PETITIONS[i];
        let (name, e) = if pick == 0 { p.a } else { p.b };
        if e[3] < 0 && self.gold < -e[3] as f32 {
            self.petition = Some(i);
            g.toast("THE TREASURY CAN'T COVER THAT", RED);
            return;
        }
        self.shift(e);
        self.petition_t = 3.0;
        self.speak(format!("{name}."));
        let parts: Vec<String> = ["FEAR", "LOYALTY", "UNREST", "GOLD", "SOLDIERS"].iter().zip(e).filter(|(_, v)| *v != 0).map(|(n, v)| format!("{n} {v:+}")).collect();
        g.toast(parts.join("   "), GOLD);
        g.sounds.push(Sfx::Slam);
        for f in &mut self.folk {
            if f.post == Some(-14.0) && f.role == Role::Citizen {
                f.post = None;
                f.mood = Mood::Stroll;
            }
        }
    }

    pub fn decree(&mut self, g: &mut Game, i: usize) {
        let c = g.player.center();
        let aim = g.aim;
        match i {
            0 => {
                self.speak("KNEEL.");
                g.sounds.push(Sfx::Slam);
                g.fx.shake = g.fx.shake.max(3.0);
                self.rings.push((c.0, c.1, 0.0, 150.0));
                for f in &mut self.folk {
                    let d = (f.x - c.0).hypot(f.y - c.1);
                    if d < 190.0 && !f.role.machine() {
                        f.mood = Mood::Kneel;
                        f.face = (c.0 - f.x).signum();
                        // Even enemies' knees buckle, briefly.
                        f.t = if f.role.hostile() { 1.6 } else { 7.0 };
                    }
                }
                self.fear = (self.fear + 0.6).min(100.0);
            }
            1 | 2 => {
                let mut n = 0;
                for f in self.folk.iter_mut().filter(|f| f.role.guard() && (f.x - c.0).abs() < 260.0) {
                    f.follow = i == 1;
                    f.post = if i == 2 { Some(f.x) } else { None };
                    n += 1;
                }
                self.speak(if i == 1 { "WITH ME." } else { "HOLD THIS GROUND." });
                g.toast(format!("{n} GUARDS {}", if i == 1 { "FOLLOW YOU" } else { "STAND FAST" }), PALE);
            }
            3 => {
                for (k, f) in self.folk.iter_mut().filter(|f| f.role.guard()).enumerate() {
                    f.follow = false;
                    f.post = Some(aim.0 + (k as f32 - 4.0) * 6.0);
                }
                self.speak("DESTROY THEM.");
                self.rings.push((aim.0, aim.1, 0.0, 30.0));
            }
            4 => {
                let who = self
                    .folk
                    .iter()
                    .enumerate()
                    .filter(|(_, f)| f.role.civilian() && f.mood != Mood::Arrested)
                    .map(|(i, f)| (i, (f.x - aim.0).hypot(f.center().1 - aim.1)))
                    .filter(|(_, d)| *d < 24.0)
                    .min_by(|a, b| a.1.total_cmp(&b.1));
                if let Some((k, _)) = who {
                    self.folk[k].mood = Mood::Arrested;
                    self.folk[k].say = Some(("I'VE DONE NOTHING!", 2.5));
                    self.speak("TAKE THEM AWAY.");
                    if self.folk[k].seed % 4 == 0 {
                        self.shift([4, 1, -12, 60, 0]);
                        g.toast("A REBEL SPY!  UNREST -12", GREEN);
                    } else {
                        self.shift([5, -4, 2, 0, 0]);
                        g.toast("AN INNOCENT.  FEAR +5  LOYALTY -4", RED);
                    }
                } else {
                    g.toast("POINT AT A CITIZEN TO ARREST THEM", PALE);
                }
            }
            5 => {
                self.martial = !self.martial;
                self.speak(if self.martial { "NO ONE LEAVES THEIR HOME." } else { "LET THEM BREATHE." });
                g.toast(if self.martial { "MARTIAL LAW DECLARED" } else { "MARTIAL LAW LIFTED" }, if self.martial { RED } else { GREEN });
                g.sounds.push(Sfx::Slam);
            }
            6 => {
                if self.pay(g, 200.0) {
                    self.shift([-3, 14, -10, 0, 0]);
                    self.speak("TONIGHT, MORVENIA FEASTS.");
                    for f in self.folk.iter_mut().filter(|f| f.role.civilian()) {
                        f.mood = Mood::Cheer;
                        f.t = 9.0;
                        f.say = Some(("A FEAST!", 2.0));
                    }
                    for _ in 0..7 {
                        self.firework(g, c);
                    }
                }
            }
            7 => {
                self.shift([3, -9, 7, 250, 0]);
                self.speak("GREATNESS HAS A PRICE.");
                g.toast("+250 GOLD   LOYALTY -9   UNREST +7", GOLD);
                g.sounds.push(Sfx::Chime);
            }
            8 => {
                if self.pay(g, 150.0) {
                    self.troops += 4;
                    for k in 0..4 {
                        let mut s = Folk::new(Role::Soldier, c.0 - 14.0 + k as f32 * 9.0, g.player.y + g.player.h, self.rng.next_u32());
                        s.follow = true;
                        self.folk.push(s);
                    }
                    self.speak("SERVE WELL.");
                }
            }
            _ if self.journey.here != 0 => g.toast("THERE IS NOTHING HERE WORTH REBUILDING", PALE),
            _ => {
                if self.pay(g, 100.0) {
                    g.world = crate::world::World::with_gen(crate::worldgen::Generator::doom(g.seed), g.seed, g.cam.0, g.cam.1);
                    g.fx.flash = 0.7;
                    g.sounds.push(Sfx::Thunder);
                    self.speak("AS IT WAS. AS I WILL IT.");
                }
            }
        }
        if i != 0 {
            self.menu = false;
        }
    }

    fn firework(&mut self, g: &mut Game, c: P2) {
        let (x, y) = (c.0 + self.rng.rangef(-130.0, 130.0), (c.1 - self.rng.rangef(40.0, 90.0)).max(g.cam.1 - 85.0));
        let col = [GREEN, GOLD, [255, 120, 160], [140, 200, 255]][self.rng.range(0, 4) as usize];
        for k in 0..46 {
            let a = k as f32 * 0.1366;
            let s = self.rng.rangef(30.0, 95.0);
            let life = self.rng.rangef(0.7, 1.7);
            g.fx.mote(x, y, a.cos() * s, a.sin() * s, life, col, 1.8, 34.0, 0.0);
        }
        g.sounds.push(Sfx::Pop);
    }

    fn scare(&mut self, (x, y): P2, r: f32) {
        for f in &mut self.folk {
            if f.role.civilian() && !matches!(f.mood, Mood::Arrested) && (f.x - x).hypot(f.y - y) < r {
                if f.mood != Mood::Flee && self.rng.chance(0.3) {
                    f.say = Some((PANIC[self.rng.range(0, PANIC.len() as i32) as usize], 1.5));
                }
                f.mood = Mood::Flee;
                f.t = 4.0 + (f.seed % 30) as f32 * 0.1;
                f.face = if f.x < x { -1.0 } else { 1.0 };
            }
        }
    }

    // ---------- the realm, every frame ----------

    pub fn step(&mut self, g: &mut Game, dt: f32, idle: bool) {
        self.intro += dt;
        self.calm += dt;
        self.speech_cd -= dt;
        self.shield_hit = (self.shield_hit - dt * 3.0).max(0.0);
        self.frozen = (self.frozen - dt).max(0.0);
        self.tram += dt * 34.0;
        if let Some((_, t)) = &mut self.say {
            *t -= dt;
            if *t <= 0.0 {
                self.say = None;
            }
        }
        for a in &mut self.arcs {
            a.life -= dt;
        }
        self.arcs.retain(|a| a.life > 0.0);
        for r in &mut self.rings {
            r.2 += dt * 420.0;
        }
        self.rings.retain(|r| r.2 < r.3);
        for s in &mut self.ghosts {
            s.3 -= dt;
        }
        self.ghosts.retain(|s| s.3 > 0.0);

        if self.sitting {
            g.player.x = THRONE.0 - g.player.w * 0.5;
            g.player.y = THRONE.1 - g.player.h;
            (g.player.vx, g.player.vy) = (0.0, 0.0);
            g.player.facing = 1.0;
        }
        self.step_tear(g, dt);
        self.landing(g);
        self.step_arcana(g, dt);
        self.jets(g);
        self.move_cape(g, dt);
        if !idle {
            self.govern(g, dt);
        }
        self.populate(g, dt);
        self.blast_damage();
        self.step_strikes(g, dt);
        if self.frozen <= 0.0 {
            self.step_folk(g, dt);
        }
        self.step_bolts(g, dt);
        self.bury(g);

        // Chimneys smoke.
        if self.rng.chance(dt * 14.0) {
            let list = g.world.gen.city.as_ref().map(|c| c.smoke.clone()).unwrap_or_default();
            if !list.is_empty() {
                let (x, y) = list[self.rng.range(0, list.len() as i32) as usize];
                if g.world.in_window(x, y) && g.world.mat(x, y) == M::Empty {
                    let c = Cell::gas(M::Smoke, &mut g.world.rng, 70, 150);
                    g.world.set(x, y, c);
                }
            }
        }
    }

    fn landing(&mut self, g: &mut Game) {
        if !self.slamming {
            return;
        }
        if !g.player.on_ground {
            if g.player.vy > -10.0 {
                g.player.vy = 420.0;
            }
            let c = g.player.center();
            self.cape_v[10].1 -= 60.0;
            g.fx.spark(c.0, c.1 - 8.0, 0.0, -60.0, 0.3, GREEN);
        } else {
            self.slamming = false;
            self.land_t = 0.55;
            let (x, y) = (g.player.center().0, g.player.y + g.player.h);
            self.shockwave(g, (x, y - 3.0), 120.0, 70.0);
            for k in 0..60 {
                let s = if k % 2 == 0 { 1.0 } else { -1.0 };
                let (vx, vy) = (s * self.rng.rangef(60.0, 260.0), -self.rng.rangef(10.0, 90.0));
                g.fx.mote(x + s * 3.0, y - 1.0, vx, vy, 0.7, [150, 146, 140], 0.0, 160.0, 0.0);
            }
            for dx in -7..=7i32 {
                if self.rng.chance(0.6) && g.world.mat(x as i32 + dx, y as i32).city() {
                    g.world.set(x as i32 + dx, y as i32, Cell::EMPTY);
                    let (vx, vy) = (dx as f32 * 14.0, -self.rng.rangef(80.0, 190.0));
                    g.fx.debris(x + dx as f32, y - 2.0, vx, vy, M::Rubble, 120);
                }
            }
            g.fx.shake = 13.0;
            g.fx.hitstop = 0.07;
            g.sounds.push(Sfx::Boom);
        }
    }

    fn jets(&mut self, g: &mut Game) {
        let p = &g.player;
        let climbing = !p.on_ground && p.vy < -15.0 && !p.broom;
        if !(p.broom || climbing) || self.sitting {
            return;
        }
        let (x, y) = (p.x + p.w * 0.5, p.y + p.h);
        let (vx, vy) = (p.vx, p.vy);
        let n = if p.boosting { 7 } else { 3 };
        for k in 0..n {
            let t = k as f32 / n as f32;
            let (jx, jy) = (x - vx * 0.016 * t - p.facing * 1.0, y - vy * 0.016 * t);
            let col = if self.rng.chance(0.3) { [230, 255, 240] } else { GREEN };
            let (a, b) = (self.rng.rangef(-14.0, 14.0) - vx * 0.25, self.rng.rangef(40.0, 90.0) - vy * 0.2);
            g.fx.mote(jx, jy, a, b, 0.28, col, 1.5, 0.0, 0.0);
        }
        if p.boosting && self.rng.chance(0.12) {
            self.rings.push((x, y - 8.0, 0.0, 26.0));
        }
    }

    fn move_cape(&mut self, g: &Game, dt: f32) {
        let p = &g.player;
        let f = p.facing;
        let anchor = (p.x + p.w * 0.5 - f * 2.0, p.y + 3.5);
        if self.cape[0] == (0.0, 0.0) || (self.cape[0].0 - anchor.0).hypot(self.cape[0].1 - anchor.1) > 60.0 {
            for (k, c) in self.cape.iter_mut().enumerate() {
                *c = (anchor.0 - f * k as f32 * 0.2, anchor.1 + k as f32 * 1.35);
            }
            self.cape_v = [(0.0, 0.0); 11];
        }
        let wind = g.weather.wind_now() * 0.8 - p.vx * 0.5;
        self.cape[0] = anchor;
        let n = self.cape.len();
        for k in 1..n {
            let t = k as f32 / n as f32;
            let flap = (g.time * 5.0 - k as f32 * 0.75).sin() * (10.0 + wind.abs() * 0.7) * t;
            let v = &mut self.cape_v[k];
            v.0 += (wind * 5.0 - f * 26.0 * t + flap * 5.0) * dt;
            v.1 += (190.0 - p.vy.clamp(-200.0, 400.0) * 1.1 + flap * 4.0) * dt;
            let damp = (1.0 - 5.0 * dt).max(0.0);
            (v.0, v.1) = (v.0 * damp, v.1 * damp);
            let old = self.cape[k];
            let mut q = (old.0 + v.0 * dt, old.1 + v.1 * dt);
            let a = self.cape[k - 1];
            let (dx, dy) = (q.0 - a.0, q.1 - a.1);
            let d = dx.hypot(dy).max(0.01);
            q = (a.0 + dx / d * 1.35, a.1 + dy / d * 1.35);
            // Never sweeps through the floor.
            let floor = p.y + p.h - 0.5;
            if p.on_ground && q.1 > floor {
                q.1 = floor;
            }
            if dt > 0.0 {
                self.cape_v[k] = ((q.0 - old.0) / dt, (q.1 - old.1) / dt);
                self.cape_v[k].0 = self.cape_v[k].0.clamp(-500.0, 500.0);
                self.cape_v[k].1 = self.cape_v[k].1.clamp(-500.0, 500.0);
            }
            self.cape[k] = q;
        }
    }

    fn govern(&mut self, g: &mut Game, dt: f32) {
        // Unrest settles towards what your rule deserves.
        let want = (78.0 - self.loyalty * 0.55 - self.fear * 0.4 - if self.martial { 18.0 } else { 0.0 }).clamp(0.0, 100.0);
        self.unrest += (want - self.unrest) * dt * 0.012;
        if self.martial {
            self.fear = (self.fear + dt * 0.12).min(100.0);
            self.loyalty = (self.loyalty - dt * 0.1).max(0.0);
        } else {
            self.fear += (35.0 - self.fear) * dt * 0.002;
        }
        self.income_t += dt;
        if self.income_t > 10.0 {
            self.income_t = 0.0;
            self.gold += 6.0 + (self.loyalty + self.fear) * 0.09 - self.troops as f32 * 0.25;
            self.gold = self.gold.max(0.0);
        }

        if self.journey.here != 0 {
            return;
        }

        // An audience.
        if self.sitting && self.petition.is_none() {
            self.petition_t -= dt;
            if self.petition_t <= 0.0 {
                self.petition = Some(self.rng.range(0, PETITIONS.len() as i32) as usize);
                let mut f = Folk::new(Role::Citizen, 30.0, -41.0, self.rng.next_u32());
                f.post = Some(-14.0);
                self.folk.push(f);
            }
        }

        // The speech.
        if self.speech > 0.0 {
            let before = self.speech;
            self.speech -= dt;
            for (k, line) in SPEECH.iter().enumerate() {
                let at = 13.8 - k as f32 * 2.7;
                if before > at && self.speech <= at {
                    self.say = Some((line.to_string(), 2.6));
                    g.sounds.push(Sfx::Hit);
                }
            }
            if self.speech < 3.0 && self.rng.chance(dt * 5.0) {
                self.firework(g, (190.0, -50.0));
            }
            if self.speech <= 0.0 {
                self.shift([5, 11, -9, 0, 0]);
                g.toast("THE CROWD ROARS   LOYALTY +11   FEAR +5", GOLD);
                g.sounds.push(Sfx::Thunder);
            }
        }

        // Trouble.
        if let Some(e) = &mut self.event {
            e.age += dt;
            if e.left <= 0 {
                let e = self.event.take().unwrap();
                let pay = 60 + e.total * 14;
                self.shift([6, 9, -14, pay, 0]);
                self.wave += 1;
                self.next_event = self.rng.rangef(55.0, 95.0);
                g.toast(format!("{} CRUSHED", e.title), GREEN);
                g.toast(format!("+{pay} GOLD   LOYALTY +9"), GOLD);
                g.sounds.push(Sfx::Chime);
                self.speak("NONE STAND AGAINST DOOM.");
                for f in self.folk.iter_mut().filter(|f| f.role.civilian()) {
                    f.mood = Mood::Cheer;
                    f.t = 6.0;
                }
            } else if e.age > 150.0 {
                let e = self.event.take().unwrap();
                self.shift([-6, -8, 12, -120, -(self.troops / 5)]);
                self.next_event = 60.0;
                g.toast(format!("{}: THE CITY PAID FOR YOUR ABSENCE", e.title), RED);
            }
        } else if g.options.creatures > 0 {
            self.next_event -= dt * if g.options.creatures > 1 { 2.0 } else { 1.0 };
            if self.next_event <= 0.0 {
                self.start_event(g);
            }
        }
    }

    pub fn start_event(&mut self, g: &mut Game) {
        if self.journey.here != 0 {
            return;
        }
        let size = 6 + self.wave.min(9) * 2;
        let side = if self.rng.chance(0.5) { WEST as f32 + 40.0 } else { EAST as f32 - 40.0 };
        let roll = self.rng.f32() * 100.0;
        let (title, roles, x) = if roll < 20.0 + self.unrest * 0.6 {
            let x = [SQUARE, 500.0, -600.0, -950.0][self.rng.range(0, 4) as usize];
            ("UPRISING", [Role::Rebel, Role::Rebel], x)
        } else if roll < 72.0 {
            ("KARSK INVASION", [Role::Invader, Role::Drone], side)
        } else {
            ("AIR RAID", [Role::Drone, Role::Drone], [250.0, 760.0, -240.0][self.rng.range(0, 3) as usize])
        };
        self.event = Some(Event { title, roles, x, left: size, total: size, age: 0.0 });
        g.toast(format!("{title} AT {}", kingdom::district(x, 0.0)), RED);
        g.sounds.push(Sfx::Thunder);
        g.sounds.push(Sfx::Chime);
    }

    /// Keep the streets full around the player, and guards at their posts.
    fn populate(&mut self, g: &mut Game, dt: f32) {
        if self.journey.here != 0 {
            return self.populate_realm(g, dt);
        }
        let (px, py) = g.player.center();
        let first = self.crowd_t <= 0.0;
        self.crowd_t += dt;
        let far = 306.0;
        self.folk.retain(|f| (f.x - px).abs() < far && g.world.in_window(f.x as i32, f.y as i32 + 2) && g.world.in_window(f.x as i32, f.y as i32 - 24));
        if !g.world.in_window(px as i32, 4) || !g.world.in_window(px as i32, -24) {
            return;
        }
        let citizens = self.folk.iter().filter(|f| f.role == Role::Citizen).count();
        let want = if self.martial { 10 } else if g.weather.night() { 24 } else { 46 };
        for _ in 0..if first { want } else { 1 } {
            if citizens >= want {
                break;
            }
            let side = self.rng.sign() as f32;
            let x = if first { px + self.rng.rangef(-290.0, 290.0) } else { px + side * self.rng.rangef(230.0, 295.0) };
            if x < WEST as f32 + 40.0 || x > EAST as f32 - 40.0 {
                continue;
            }
            // The foundry and the barracks aren't for strolling.
            if (-660.0..-160.0).contains(&x) && self.rng.chance(0.7) {
                continue;
            }
            let mut f = Folk::new(Role::Citizen, x, -1.0, self.rng.next_u32());
            f.face = if x < px { 1.0 } else { -1.0 };
            self.folk.push(f);
        }
        // Sentries: (x, feet, role).
        const POSTS: [(f32, f32, Role); 26] = [
            (-56.0, -41.0, Role::Bot),
            (-14.0, -41.0, Role::Bot),
            (2.0, -41.0, Role::Soldier),
            (28.0, -41.0, Role::Soldier),
            (58.0, -41.0, Role::Bot),
            (92.0, -41.0, Role::Bot),
            (-100.0, -41.0, Role::Soldier),
            (-24.0, -1.0, Role::Soldier),
            (24.0, -1.0, Role::Soldier),
            (-70.0, -1.0, Role::Soldier),
            (70.0, -1.0, Role::Soldier),
            (150.0, -1.0, Role::Bot),
            (228.0, -1.0, Role::Soldier),
            (296.0, -1.0, Role::Soldier),
            (-182.0, -1.0, Role::Soldier),
            (-214.0, -1.0, Role::Soldier),
            (-250.0, -1.0, Role::Soldier),
            (-284.0, -1.0, Role::Soldier),
            (-438.0, -1.0, Role::Bot),
            (-500.0, -1.0, Role::Bot),
            (-1020.0, -1.0, Role::Soldier),
            (-1034.0, -1.0, Role::Bot),
            (1052.0, -1.0, Role::Soldier),
            (1066.0, -1.0, Role::Bot),
            (700.0, -1.0, Role::Bot),
            (930.0, -1.0, Role::Soldier),
        ];
        if first || self.rng.chance(dt * 1.5) {
            let guards = self.folk.iter().filter(|f| f.role.guard()).count() as i32;
            for (n, &(x, y, role)) in POSTS.iter().enumerate() {
                if (x - px).abs() > far - 8.0 || guards + n as i32 / 4 > self.troops + 12 {
                    continue;
                }
                let taken = self.folk.iter().any(|f| f.post == Some(x));
                let hidden = first || (x - px).abs() > 200.0 || (y - py).abs() > 110.0;
                if !taken && hidden && !g.world.mat(x as i32, y as i32 - 3).solid() {
                    let mut f = Folk::new(role, x, y, self.rng.next_u32());
                    f.post = Some(x);
                    self.folk.push(f);
                }
            }
            for x in [22.0, 34.0, -26.0, -50.0] {
                let gone = !self.folk.iter().any(|f| f.role == Role::Scientist && f.post == Some(x));
                if gone && (first || py < 0.0) && (x - px).abs() < far && g.world.in_window(0, 74) {
                    let mut f = Folk::new(Role::Scientist, x, 71.0, self.rng.next_u32());
                    f.post = Some(x);
                    self.folk.push(f);
                }
            }
        }
        // Enemies appear once you're close enough to see them.
        if let Some(e) = &self.event {
            let here = self.folk.iter().filter(|f| f.role.hostile()).count() as i32;
            if (e.x - px).abs() < 270.0 && here < e.left.min(9) && self.rng.chance(dt * 3.0) {
                let boss = e.title == "KARSK INVASION" && e.left <= 2 + self.wave / 3;
                let role = if boss { Role::Mech } else { e.roles[(self.rng.range(0, 3) / 2) as usize] };
                let off = self.rng.rangef(-50.0, 50.0);
                let x = (e.x + off).clamp(px - far + 10.0, px + far - 10.0);
                let y = if role == Role::Drone { -90.0 - self.rng.rangef(0.0, 60.0) } else { -1.0 };
                let mut f = Folk::new(role, x, y, self.rng.next_u32());
                if role == Role::Rebel {
                    f.say = Some(("DOWN WITH DOOM!", 2.2));
                }
                self.folk.push(f);
            }
        }
    }

    fn blast_damage(&mut self) {
        for (x, y, r) in std::mem::take(&mut self.blasts) {
            let reach = r as f32 * 2.2 + 4.0;
            for f in &mut self.folk {
                let (fx, fy) = f.center();
                let (dx, dy) = (fx - x, fy - y);
                let d = dx.hypot(dy).max(1.0);
                if d < reach {
                    let k = 1.0 - d / reach * 0.7;
                    let spare = if f.role.hostile() { 1.0 } else { 0.3 };
                    f.hp -= r as f32 * 6.0 * k * spare;
                    f.hurt = 0.08;
                    if !f.role.heavy() && r >= 4 {
                        f.vx += dx / d * 28.0 * r as f32 * k;
                        f.vy -= 18.0 * r as f32 * k;
                        f.thrown = f.thrown.max(0.8);
                    }
                }
            }
            if r >= 3 {
                self.scare((x, y), 60.0 + r as f32 * 4.0);
            }
        }
    }

    fn step_strikes(&mut self, g: &mut Game, dt: f32) {
        let might = self.might();
        let mut strikes = std::mem::take(&mut self.strikes);
        strikes.retain_mut(|s| {
            let before = s.t;
            s.t += dt;
            if s.t < 0.9 {
                return true;
            }
            // Find what it's burning.
            let top = (g.cam.1 - 140.0) as i32;
            let mut y = top;
            // It scorches a crater, not a mineshaft.
            let deepest = g.world.surface_at(s.x as i32) + 9;
            while y < (top + 330).min(deepest) && !g.world.mat(s.x as i32, y).solid() {
                y += 1;
            }
            s.y = y + 4;
            if before < 0.9 {
                g.fx.flash = 0.7;
                g.fx.shake = 14.0;
                g.sounds.push(Sfx::Thunder);
                g.sounds.push(Sfx::Boom);
            }
            let ticks = ((s.t - 0.9) / 0.1) as i32 - ((before.max(0.9) - 0.9) / 0.1) as i32;
            if ticks > 0 {
                g.fx.explode(&mut g.world, s.x, y as f32, 9, 0.35);
                g.fx.hitstop = 0.0;
                for f in &mut self.folk {
                    if (f.x - s.x).abs() < 14.0 && f.y <= y as f32 + 8.0 {
                        f.hp -= 60.0 * if f.role.hostile() { might } else { 1.0 };
                        f.hurt = 0.1;
                    }
                }
            }
            s.t < 2.0
        });
        self.strikes = strikes;
    }

    fn step_folk(&mut self, g: &mut Game, dt: f32) {
        let doom = g.player.center();
        let (px, feet) = (g.player.center().0, g.player.y + g.player.h);
        let flying = !g.player.on_ground;
        let mut list = std::mem::take(&mut self.folk);
        let foes: Vec<(P2, f32)> = list.iter().filter(|f| f.role.hostile()).map(|f| (f.center(), f.role.size().1)).collect();
        let loyal: Vec<P2> = list.iter().filter(|f| !f.role.hostile() && !f.held).map(|f| f.center()).collect();
        let mut rank = 0;
        for f in &mut list {
            f.hurt = (f.hurt - dt).max(0.0);
            f.t -= dt;
            f.fire_t -= dt;
            if let Some((_, t)) = &mut f.say {
                *t -= dt;
                if *t <= 0.0 {
                    f.say = None;
                }
            }
            let c = f.center();
            let to_doom = (doom.0 - c.0).hypot(doom.1 - c.1);
            let mut want = 0.0;
            let mut fly = None;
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

            match f.role {
                Role::Champion(_) | Role::Colossus => want = self.titan(g, f, &foes, doom),
                Role::Citizen | Role::Scientist => {
                    let pace = 11.0 + (f.seed % 9) as f32;
                    match f.mood {
                        Mood::Flee => {
                            want = f.face * (44.0 + (f.seed % 14) as f32);
                            if f.t <= 0.0 {
                                f.mood = Mood::Stroll;
                            }
                        }
                        Mood::Arrested => {
                            want = -(f.x.signum()) * 26.0;
                            if f.x.abs() < 8.0 {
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
                                f.face = if f.seed & 2 == 0 { 1.0 } else { -1.0 };
                                f.t = 5.0;
                            }
                        }
                        _ => {
                            // Doom draws near: down on one knee.
                            let sees = to_doom < if flying { 90.0 } else { 52.0 };
                            if self.speech > 0.0 && (f.x - BALCONY.0).abs() < 230.0 {
                                f.mood = if self.speech < 3.0 || f.seed % 3 == 0 { Mood::Cheer } else { Mood::Kneel };
                                f.t = 3.0;
                            } else if sees && f.t <= 0.0 && self.calm > 1.0 {
                                f.mood = Mood::Kneel;
                                f.t = 1.5;
                                if self.rng.chance(0.14) {
                                    let list = if self.loyalty >= self.fear { &PRAISE } else { &DREAD };
                                    f.say = Some((list[(f.seed % 6) as usize], 2.2));
                                }
                            } else if let Some(x) = f.post {
                                if (x - f.x).abs() > 3.0 {
                                    want = (x - f.x).signum() * 24.0;
                                } else if x == -14.0 && f.role == Role::Citizen {
                                    f.mood = Mood::Kneel;
                                    f.t = 30.0;
                                }
                            } else {
                                // Stop now and then to look around.
                                let cyc = (g.time * 0.13 + (f.seed % 97) as f32).fract();
                                want = if cyc < 0.25 { 0.0 } else { f.face * pace };
                                if (f.x < WEST as f32 + 46.0 && f.face < 0.0) || (f.x > EAST as f32 - 46.0 && f.face > 0.0) {
                                    f.face = -f.face;
                                }
                            }
                        }
                    }
                }
                Role::Soldier | Role::Bot => {
                    let foe = foes
                        .iter()
                        .map(|&(p, h)| (p, h, (p.0 - c.0).hypot(p.1 - c.1)))
                        .filter(|t| t.2 < 170.0)
                        .min_by(|a, b| a.2.total_cmp(&b.2));
                    if f.mood == Mood::Kneel && f.t > 0.0 {
                        // Holding the pose.
                    } else if let Some((p, _, d)) = foe {
                        f.mood = Mood::Fight;
                        f.face = (p.0 - f.x).signum();
                        if d > 80.0 {
                            want = f.face * 40.0;
                        }
                        if f.fire_t <= 0.0 && f.thrown <= 0.0 {
                            let bot = f.role == Role::Bot;
                            f.fire_t = if bot { 0.32 } else { 0.6 } + self.rng.f32() * 0.3;
                            self.shoot(c, p, Side::Guard, if bot { BoltKind::Blast } else { BoltKind::Rifle }, 0.05);
                            if to_doom < 200.0 {
                                g.sounds.push(Sfx::Laser);
                            }
                        }
                    } else if f.follow {
                        rank += 1;
                        let gap = 10.0 + rank as f32 * 7.0;
                        let tx = px - g.player.facing * gap;
                        let d = tx - f.x;
                        f.mood = Mood::Stroll;
                        if d.abs() > 5.0 {
                            want = d.signum() * (d.abs() * 2.0).clamp(24.0, 90.0);
                        } else {
                            f.face = g.player.facing;
                        }
                        if f.role == Role::Bot && (flying || (feet - f.y).abs() > 20.0) {
                            want = (d * 2.0).clamp(-220.0, 220.0);
                            fly = Some(feet - 4.0 - (rank % 3) as f32 * 8.0);
                        }
                    } else {
                        let post = f.post.unwrap_or(f.x);
                        if (post - f.x).abs() > 4.0 {
                            want = (post - f.x).signum() * 34.0;
                            f.mood = Mood::Stroll;
                        } else if to_doom < 60.0 {
                            f.mood = Mood::Salute;
                            f.face = (px - f.x).signum();
                        } else {
                            f.mood = Mood::Stroll;
                        }
                    }
                }
                _ => {
                    // Everyone else is here to kill him.
                    if f.mood == Mood::Kneel {
                        if f.t <= 0.0 {
                            f.mood = Mood::Fight;
                        }
                    } else {
                        let near = loyal.iter().map(|p| (*p, (p.0 - c.0).hypot(p.1 - c.1))).min_by(|a, b| a.1.total_cmp(&b.1));
                        let mark = if to_doom < 150.0 || near.is_none() { Some((doom, to_doom)) } else { near };
                        let (range, gap) = match f.role {
                            Role::Mech => (190.0, 60.0),
                            Role::Drone => (150.0, 30.0),
                            _ => (130.0, 44.0),
                        };
                        let speed = match f.role {
                            Role::Mech => 15.0,
                            Role::Drone => 70.0,
                            _ => 27.0 + (f.seed % 12) as f32,
                        };
                        if let Some((p, d)) = mark {
                            let dir = (p.0 - f.x).signum();
                            f.face = dir;
                            if f.role == Role::Drone {
                                let sway = (g.time * 0.9 + f.seed as f32).sin() * 46.0;
                                want = ((p.0 + sway - f.x) * 2.0).clamp(-speed, speed);
                                fly = Some(p.1 - 44.0 - (f.seed % 26) as f32);
                            } else if (p.0 - f.x).abs() > gap {
                                want = dir * speed;
                            }
                            if d < range && f.fire_t <= 0.0 && f.thrown <= 0.0 {
                                match f.role {
                                    Role::Mech => {
                                        f.fire_t = 1.9;
                                        for _ in 0..3 {
                                            self.shoot((c.0 + dir * 9.0, c.1 - 1.0), p, Side::Foe, BoltKind::Rocket, 0.16);
                                        }
                                        g.sounds.push(Sfx::Fireball);
                                    }
                                    Role::Rebel if self.rng.chance(0.25) => {
                                        f.fire_t = 1.8;
                                        self.shoot(c, (p.0, p.1 - d * 0.3), Side::Foe, BoltKind::Rocket, 0.1);
                                    }
                                    _ => {
                                        f.fire_t = 0.7 + self.rng.f32() * 0.7;
                                        self.shoot(c, p, Side::Foe, BoltKind::Rifle, 0.08);
                                    }
                                }
                            }
                        } else {
                            want = -f.x.signum() * speed;
                        }
                    }
                }
            }
            if f.held {
                want = 0.0;
            }
            let falling = f.thrown > 0.0;
            let impact = f.motion(&g.world, want, if falling { None } else { fly }, dt);
            if falling && impact > 130.0 {
                let own = f.role == Role::Bot && f.follow;
                if !own {
                    f.hp -= (impact - 110.0) * 0.32;
                    f.hurt = 0.1;
                } else {
                    f.thrown = 0.0;
                }
                g.fx.burst(f.x, f.y, 10, 60.0, [170, 160, 150]);
                g.fx.shake = g.fx.shake.max(3.0);
                g.sounds.push(if own { Sfx::Slam } else { Sfx::Hit });
                self.rings.push((f.x, f.y, 0.0, 18.0));
            }
            // Standing in fire, acid or lava.
            match g.world.mat(f.x as i32, f.y as i32 - 2) {
                M::Fire if f.role != Role::Bot => f.hp -= 24.0 * dt,
                M::Lava | M::Acid => f.hp -= 80.0 * dt,
                _ => {}
            }
        }
        self.folk.append(&mut list);
    }

    fn shoot(&mut self, from: P2, to: P2, side: Side, kind: BoltKind, spread: f32) {
        let a = (to.1 - from.1).atan2(to.0 - from.0) + self.rng.rangef(-spread, spread);
        let sp = match kind {
            BoltKind::Rocket => 150.0,
            BoltKind::Rifle => 260.0,
            _ => 330.0,
        };
        self.bolts.push(Bolt { x: from.0 + a.cos() * 6.0, y: from.1 + a.sin() * 6.0, vx: a.cos() * sp, vy: a.sin() * sp, life: 1.6, side, kind, cruel: false, hang: 0.0 });
    }

    fn step_bolts(&mut self, g: &mut Game, dt: f32) {
        let c = g.player.center();
        let might = self.might();
        let mut bolts = std::mem::take(&mut self.bolts);
        bolts.retain_mut(|b| {
            if self.frozen > 0.0 && b.side == Side::Foe {
                return true;
            }
            if b.hang > 0.0 {
                b.hang -= dt;
                if b.hang <= 0.0 {
                    // Back to whoever's closest.
                    let goal = self
                        .folk
                        .iter()
                        .filter(|f| f.role.hostile())
                        .map(|f| f.center())
                        .min_by(|p, q| (p.0 - b.x).hypot(p.1 - b.y).total_cmp(&(q.0 - b.x).hypot(q.1 - b.y)))
                        .unwrap_or((b.x - b.vx, b.y - b.vy));
                    let (dx, dy) = (goal.0 - b.x, goal.1 - b.y);
                    let d = dx.hypot(dy).max(1.0);
                    (b.vx, b.vy) = (dx / d * 460.0, dy / d * 460.0);
                    b.kind = BoltKind::Heavy;
                    g.sounds.push(Sfx::Laser);
                }
                return true;
            }
            b.life -= dt;
            if b.kind == BoltKind::Missile {
                // Curve towards the nearest enemy, or where you're pointing.
                let goal = self
                    .folk
                    .iter()
                    .filter(|f| f.role.hostile() || (b.cruel && f.hit(g.aim.0, g.aim.1, 6.0)))
                    .map(|f| f.center())
                    .map(|p| (p, (p.0 - b.x).hypot(p.1 - b.y)))
                    .filter(|p| p.1 < 190.0)
                    .min_by(|a, b| a.1.total_cmp(&b.1))
                    .map(|p| p.0)
                    .or_else(|| g.mobs.nearest(b.x, b.y, 120.0))
                    .unwrap_or(g.aim);
                let (dx, dy) = (goal.0 - b.x, goal.1 - b.y);
                let d = dx.hypot(dy).max(1.0);
                let k = (dt * 6.5).min(1.0);
                b.vx += (dx / d * 270.0 - b.vx) * k;
                b.vy += (dy / d * 270.0 - b.vy) * k;
                g.fx.mote(b.x, b.y, 0.0, 0.0, 0.35, [150, 150, 150], 0.1, -12.0, 0.0);
                g.fx.spark(b.x, b.y, -b.vx * 0.2, -b.vy * 0.2, 0.12, [255, 180, 90]);
            } else if b.kind == BoltKind::Rocket {
                b.vy += 40.0 * dt;
                g.fx.mote(b.x, b.y, 0.0, 0.0, 0.3, [130, 126, 126], 0.1, -12.0, 0.0);
            }
            let steps = ((b.vx.hypot(b.vy) * dt) / 1.5).ceil().max(1.0) as i32;
            for _ in 0..steps {
                b.x += b.vx * dt / steps as f32;
                b.y += b.vy * dt / steps as f32;
                // The force field throws enemy fire back.
                if b.side == Side::Foe {
                    let d = (b.x - c.0).hypot(b.y - c.1);
                    if self.shield && d < 17.0 {
                        let (nx, ny) = ((b.x - c.0) / d.max(0.1), (b.y - c.1) / d.max(0.1));
                        let dot = b.vx * nx + b.vy * ny;
                        if dot < 0.0 {
                            b.vx -= 2.0 * dot * nx;
                            b.vy -= 2.0 * dot * ny;
                            b.side = Side::Doom;
                            b.life = 1.2;
                            self.shield_hit = 1.0;
                            g.fx.burst(b.x, b.y, 5, 60.0, GREEN);
                            g.sounds.push(Sfx::Tick);
                        }
                    } else if (b.x - c.0).abs() < 4.0 && (b.y - c.1).abs() < 9.0 {
                        g.player.hurt(if b.kind == BoltKind::Rocket { 22.0 } else { 7.0 });
                        self.burst(g, b);
                        return false;
                    }
                }
                let hit = self.folk.iter_mut().find(|f| {
                    let fair = match b.side {
                        Side::Foe => !f.role.hostile(),
                        Side::Guard => f.role.hostile(),
                        Side::Doom => f.role.hostile() || b.cruel,
                    };
                    fair && f.rise <= 0.0 && f.hit(b.x, b.y, 1.0)
                });
                if let Some(f) = hit {
                    f.hp -= match b.kind {
                        BoltKind::Blast => 24.0,
                        BoltKind::Rifle => 11.0,
                        BoltKind::Missile => 44.0,
                        BoltKind::Rocket => 26.0,
                        BoltKind::Heavy => 85.0,
                    } * if b.side == Side::Doom { might } else { 1.0 };
                    f.hurt = 0.08;
                    if !f.role.heavy() {
                        f.vx += b.vx * 0.2;
                    }
                    self.burst(g, b);
                    return false;
                }
                if b.side != Side::Foe && g.mobs.hit_test(b.x, b.y, 1.0).is_some() {
                    g.mobs.damage_area(b.x, b.y, 4.0, 26.0, Dmg::Blast, &mut g.fx);
                    self.burst(g, b);
                    return false;
                }
                if !g.world.mat(b.x.floor() as i32, b.y.floor() as i32).passable() {
                    self.burst(g, b);
                    return false;
                }
            }
            if b.life <= 0.0 && b.kind == BoltKind::Missile {
                self.burst(g, b);
            }
            b.life > 0.0
        });
        bolts.append(&mut self.bolts);
        self.bolts = bolts;
    }

    fn burst(&mut self, g: &mut Game, b: &Bolt) {
        let col = if b.side == Side::Foe { [255, 150, 90] } else { GREEN };
        match b.kind {
            BoltKind::Missile => g.fx.explode(&mut g.world, b.x, b.y, 6, 0.3),
            BoltKind::Rocket => g.fx.explode(&mut g.world, b.x, b.y, 5, 0.4),
            BoltKind::Heavy => {
                g.fx.dissolve(&mut g.world, b.x, b.y, 5, 0.7);
                g.fx.burst(b.x, b.y, 34, 170.0, col);
                self.rings.push((b.x, b.y, 0.0, 22.0));
                g.fx.shake = g.fx.shake.max(4.0);
                g.sounds.push(Sfx::Pop);
                self.scare((b.x, b.y), 60.0);
            }
            BoltKind::Blast if b.side == Side::Doom => {
                g.fx.dissolve(&mut g.world, b.x, b.y, 2, 0.6);
                g.fx.burst(b.x, b.y, 12, 100.0, col);
                g.fx.shake = g.fx.shake.max(1.0);
                self.scare((b.x, b.y), 46.0);
            }
            _ => g.fx.burst(b.x, b.y, 5, 60.0, col),
        }
    }

    /// Clear away the dead and count the cost.
    fn bury(&mut self, g: &mut Game) {
        let mut list = std::mem::take(&mut self.folk);
        list.retain(|f| {
            if f.hp > 0.0 {
                return true;
            }
            if f.mood == Mood::Arrested && f.hp < -900.0 {
                return false;
            }
            let (x, y) = f.center();
            let n = if f.role.heavy() { 60 } else if f.role.machine() { 14 } else { 7 };
            for _ in 0..n {
                let (vx, vy) = (self.rng.rangef(-80.0, 80.0) + f.vx * 0.3, self.rng.rangef(-130.0, 10.0));
                let sh = self.rng.next_u32() as u8;
                g.fx.debris(x, y, vx, vy, f.gib(), sh);
            }
            if f.role.machine() {
                g.fx.burst(x, y, 24, 120.0, [255, 190, 110]);
                g.fx.explode(&mut g.world, x, y, if f.role.heavy() { 12 } else { 3 }, 0.3);
            }
            g.sounds.push(Sfx::Hit);
            if f.role.hostile() {
                self.kills += 1;
                match f.role {
                    Role::Champion(_) => self.champion_fell(g, x, y),
                    Role::Fiend(_) => self.journey.left -= 1,
                    _ => {
                        if let Some(e) = &mut self.event {
                            e.left -= 1;
                        }
                    }
                }
            } else if f.role == Role::Colossus {
                // The foundry can build another.
            } else if f.role.guard() {
                if !f.follow || f.role == Role::Soldier {
                    self.troops = (self.troops - 1).max(0);
                }
            } else if self.calm < 2.5 {
                self.shift([3, -4, 3, 0, 0]);
            } else {
                self.shift([0, -1, 1, 0, 0]);
            }
            false
        });
        list.append(&mut self.folk);
        self.folk = list;
    }

    // ---------- drawing ----------

    pub fn is_aiming(&self) -> bool {
        self.aiming > 0.0
    }

    pub fn draw(&self, cv: &mut Canvas, p: &Player, aim: P2, time: f32, night: f32) {
        if self.journey.here == 0 {
            self.scenery(cv, time, night);
        }
        self.draw_journey(cv, time);
        self.draw_under(cv, time);
        for f in self.folk.iter().filter(|f| f.role.titan()) {
            f.draw(cv, time);
        }
        for f in self.folk.iter().filter(|f| !f.role.titan()) {
            f.draw(cv, time);
        }
        for r in &self.rings {
            let a = 1.0 - r.2 / r.3;
            let n = (r.2 * 5.0).max(12.0) as i32;
            for k in 0..n {
                let t = k as f32 / n as f32 * std::f32::consts::TAU;
                for (d, w) in [(0.0, 0.8), (2.0, 0.4), (4.0, 0.2)] {
                    let rr = (r.2 - d).max(0.0);
                    cv.blend((r.0 + t.cos() * rr) as i32, (r.1 + t.sin() * rr) as i32, [190, 255, 214], a * w);
                }
            }
        }
        for &(x, y, f, life) in &self.ghosts {
            for dy in 0..18 {
                for dx in -4..=3 {
                    if (dx + dy) % 2 == 0 {
                        cv.blend((x + 2.5 + dx as f32 * f) as i32, y as i32 - 2 + dy, GREEN, life);
                    }
                }
            }
        }
        if !p.dead() {
            self.draw_doom(cv, p, aim, time);
        }
        self.draw_over(cv, time);
        if self.shield {
            let c = p.center();
            for dy in -18..=18i32 {
                for dx in -18..=18i32 {
                    let d = ((dx * dx + dy * dy) as f32).sqrt();
                    if d < 17.5 {
                        let (x, y) = (c.0 as i32 + dx, c.1 as i32 + dy);
                        let hex = (dx + dy * 2).rem_euclid(9) == 0 || (dx - dy * 2).rem_euclid(9) == 0 && dy % 2 == 0;
                        let rim = (d / 17.5).powi(5);
                        let wave = ((time * 5.0 - dy as f32 * 0.35).sin() * 0.5 + 0.5) * 0.12;
                        let a = rim * 0.7 + if hex { 0.13 + wave } else { 0.05 } + self.shield_hit * 0.35;
                        cv.blend(x, y, [130, 255, 180], a.min(0.9));
                    }
                }
            }
        }
        if let Some((a, b)) = self.ray {
            let l = (b.0 - a.0).hypot(b.1 - a.1).max(1.0);
            let u = ((b.0 - a.0) / l, (b.1 - a.1) / l);
            let grown = (self.beam_t / 1.6).min(1.0) * if self.ascend > 0.0 { 1.6 } else { 1.0 };
            for k in 0..(l * 1.5) as i32 {
                let t = k as f32 / 1.5;
                let pulse = 2.0 + grown * 2.6 + (t * 0.25 - time * 40.0).sin() * 0.8;
                // Two strands of black sorcery wind round it.
                for (ph, c) in [(0.0f32, [120, 255, 170]), (std::f32::consts::PI, [6, 46, 24])] {
                    let q = (t * 0.22 - time * 26.0 + ph).sin() * (4.0 + grown * 4.0) * (t / 14.0).min(1.0);
                    cv.blend((a.0 + u.0 * t - u.1 * q) as i32, (a.1 + u.1 * t + u.0 * q) as i32, c, 0.85);
                }
                for s in -7..=7i32 {
                    let s2 = s as f32;
                    if s2.abs() <= pulse {
                        let core = s2.abs() <= 1.0 + grown * 1.4;
                        let col = if core { [236, 255, 242] } else { [90, 240, 140] };
                        cv.blend((a.0 + u.0 * t - u.1 * s2) as i32, (a.1 + u.1 * t + u.0 * s2) as i32, col, if core { 0.95 } else { 0.55 });
                    }
                }
            }
        }
        for a in &self.arcs {
            for w in a.pts.windows(2) {
                line(cv, w[0], w[1], a.col, 0.8);
                line(cv, (w[0].0, w[0].1 + 1.0), (w[1].0, w[1].1 + 1.0), [250, 244, 255], 0.5);
            }
        }
        for b in &self.bolts {
            let sp = b.vx.hypot(b.vy).max(1.0);
            let u = (b.vx / sp, b.vy / sp);
            let (len, core, halo) = match (b.kind, b.side) {
                (BoltKind::Missile, _) => (4, [235, 235, 240], [255, 130, 70]),
                (BoltKind::Rocket, _) => (3, [90, 90, 96], [255, 140, 60]),
                (_, Side::Foe) => (5, [255, 236, 200], [255, 90, 60]),
                (BoltKind::Heavy, _) => (12, [255, 255, 255], [130, 255, 180]),
                (BoltKind::Blast, _) => (7, [240, 255, 244], GREEN),
                _ => (4, [230, 255, 236], [90, 220, 130]),
            };
            for k in 0..len {
                let (x, y) = ((b.x - u.0 * k as f32) as i32, (b.y - u.1 * k as f32) as i32);
                cv.put(x, y, if k < 2 { core } else { halo });
                if b.kind == BoltKind::Heavy && k < 7 {
                    for q in [-2, -1, 1, 2] {
                        cv.blend(x, y + q, halo, if q.abs() == 1 { 0.9 } else { 0.5 });
                        cv.blend(x + q, y, halo, 0.5);
                    }
                }
                if b.kind == BoltKind::Blast && k < 4 {
                    cv.blend(x, y - 1, halo, 0.6);
                    cv.blend(x, y + 1, halo, 0.6);
                }
            }
        }
        for s in &self.strikes {
            let half = if s.t < 0.9 { 0.0 } else { 7.0 * (1.0 - ((s.t - 0.9) / 1.1 - 0.35).abs().min(1.0)) + 2.0 };
            for y in cv.y0..cv.y0 + cv.h as i32 {
                if s.t < 0.9 {
                    if (y + (time * 60.0) as i32) % 6 < 3 {
                        cv.blend(s.x as i32, y, [150, 255, 190], 0.6);
                    }
                    continue;
                }
                if y > s.y {
                    break;
                }
                let h = half + (y as f32 * 0.4 + time * 50.0).sin() * 1.2;
                for dx in -(h as i32)..=h as i32 {
                    let k = 1.0 - dx.abs() as f32 / (h + 1.0);
                    cv.blend(s.x as i32 + dx, y, if k > 0.45 { [240, 255, 246] } else { [110, 255, 160] }, 0.35 + k * 0.6);
                }
            }
        }
    }

    /// Searchlights, the royal airship and the tram.
    fn scenery(&self, cv: &mut Canvas, time: f32, night: f32) {
        if night > 0.1 {
            for (k, x) in [-128.0f32, 128.0].iter().enumerate() {
                let a = -1.571 + (time * 0.23 + k as f32 * 2.0).sin() * 0.7;
                for s in 0..230 {
                    let w = 1.0 + s as f32 * 0.07;
                    let c = (x + a.cos() * s as f32, -100.0 + a.sin() * s as f32);
                    let fade = 0.17 * night * (1.0 - s as f32 / 230.0);
                    for d in -(w as i32)..=w as i32 {
                        cv.blend(c.0 as i32 + d, c.1 as i32, [170, 255, 200], fade);
                    }
                }
            }
        }
        let ax = (time * 9.0 + 1100.0) % 3000.0 - 1500.0;
        let ay = -205.0 + (time * 0.4).sin() * 4.0;
        for dy in -13..=13i32 {
            for dx in -52..=52i32 {
                let d = (dx as f32 / 52.0).powi(2) + (dy as f32 / 13.0).powi(2);
                if d < 1.0 {
                    let rib = dx.rem_euclid(13) == 0;
                    let l = 0.75 - dy as f32 * 0.03 - if rib { 0.2 } else { 0.0 };
                    let base = if (-2..=1).contains(&dy) { [44, 150, 84] } else { [86, 98, 104] };
                    cv.put((ax + dx as f32) as i32, (ay + dy as f32) as i32, crate::creatures::mul(base, l));
                }
            }
        }
        for (x0, x1, y0, y1, c) in [(-14, 12, 13, 17, [60, 66, 74]), (-12, 10, 14, 15, [255, 214, 130]), (-60, -48, -9, -7, [36, 120, 66]), (-60, -48, 7, 9, [36, 120, 66]), (-58, -50, -1, 1, [36, 120, 66])] {
            for y in y0..=y1 {
                for x in x0..=x1 {
                    cv.put((ax + x as f32) as i32, (ay + y as f32) as i32, c);
                }
            }
        }
        let span = (TRAM.1 - TRAM.0 - 44) as f32;
        let t = self.tram.rem_euclid(span * 2.0);
        let tx = TRAM.0 as f32 + if t > span { span * 2.0 - t } else { t };
        for dy in -11..0i32 {
            for dx in 0..42i32 {
                if (dx == 0 || dx == 41) && dy < -9 {
                    continue;
                }
                let c = if dy == -11 { [150, 160, 172] } else if (-8..=-5).contains(&dy) && dx % 6 > 1 { [255, 226, 160] } else if dy == -3 { [110, 255, 160] } else { [64, 76, 88] };
                cv.put(tx as i32 + dx, TRAM.2 + dy, c);
            }
        }
    }

    #[allow(non_snake_case)]
    fn draw_doom(&self, cv: &mut Canvas, p: &Player, aim: P2, time: f32) {
        // Ascended, the green burns away to white.
        let holy = self.ascend > 0.0 && (self.ascend > 2.0 || (time * 12.0) as i32 % 2 == 0);
        let (G, GL, GD): (Rgb, Rgb, Rgb) = if holy { ([204, 200, 186], [246, 242, 226], [138, 130, 116]) } else { ([28, 92, 46], [48, 132, 66], [11, 44, 25]) };
        let (S, SL, SD): (Rgb, Rgb, Rgb) = if holy { ([186, 150, 78], [246, 214, 130], [110, 82, 44]) } else { ([104, 112, 124], [158, 168, 178], [54, 60, 72]) };
        let posing = self.pose_t > 0.0;
        let pose = if posing { self.pose } else if self.aiming > 0.0 { Pose::Aim } else { Pose::None };
        let k_pose = 1.0 - self.pose_t / self.pose_len.max(0.01);
        let folded = pose == Pose::None && self.still > 3.5 && !self.sitting;
        // Down on one knee where he landed.
        let drop = if self.land_t > 0.0 && p.on_ground { ((self.land_t * 9.0).min(4.0)) as i32 } else { 0 };
        const K: Rgb = [24, 28, 32];
        const O: Rgb = [206, 154, 58];
        const B: Rgb = [92, 60, 38];
        let f = if p.facing >= 0.0 { 1 } else { -1 };
        let hurt = p.hurt_flash > 0.0;
        let cx = (p.x + p.w * 0.5).floor() as i32;
        let walking = p.on_ground && p.vx.abs() > 4.0;
        let stride = if walking { (p.walk_t * 0.75).sin() } else { 0.0 };
        let bob = if walking && stride.abs() < 0.4 { 1 } else { 0 };
        let lift = if posing && matches!(self.pose, Pose::Raise | Pose::Tear | Pose::Sky) && p.on_ground { -((k_pose * 6.0).min(1.0) * 3.0 + (time * 4.0).sin()) as i32 } else if p.broom { ((time * 3.0).sin() * 0.8) as i32 } else { 0 };
        let fy = (p.y + p.h).round() as i32 + lift;
        let sit = self.sitting;
        // The body leans into flight.
        let lean = if p.broom { (p.vx / 420.0 * 5.0).clamp(-5.0, 5.0) } else { 0.0 };

        // Cape: a strip along the simulated spine, widening to the hem.
        let n = self.cape.len();
        if !sit {
            for k in 0..n - 1 {
                let (a, b) = (self.cape[k], self.cape[k + 1]);
                let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                let d = dx.hypot(dy).max(0.01);
                let (nx, ny) = (-dy / d, dx / d);
                let w = 2.4 + k as f32 * 0.32;
                for q in 0..3 {
                    let t = q as f32 / 3.0;
                    let (x, y) = (a.0 + dx * t, a.1 + dy * t + lift as f32);
                    let mut s = -w;
                    while s <= w {
                        let fold = ((s * 1.5 + k as f32 * 0.35).sin() * 0.5 + 0.5) * 0.8 + 0.2 * (1.0 - k as f32 / n as f32);
                        let c = if fold > 0.72 { GL } else if fold > 0.34 { G } else { GD };
                        let c = if k + 2 >= n && q == 2 { GD } else { c };
                        cv.put((x + nx * s + lean * 0.4) as i32, (y + ny * s) as i32, c);
                        s += 0.6;
                    }
                }
            }
        }

        let mut put = |dx: i32, dy: i32, c: Rgb| {
            let slope = if lean == 0.0 { 0 } else { (lean * (-dy) as f32 / 18.0).round() as i32 };
            cv.put(cx + dx * f + slope, fy + (dy + if dy < -5 { bob } else { 0 } + drop).min(if dy < 0 { -1 } else { 9 }), if hurt { [255, 120, 100] } else { c });
        };

        // Legs: plated greaves and heavy boots.
        if sit {
            for dy in -5..=-3 {
                for dx in 0..=4 {
                    put(dx, dy, if dy == -5 { SL } else { S });
                }
            }
            for dy in -3..0 {
                put(4, dy + 3, S);
                put(5, dy + 3, SL);
                put(3, dy + 3, SD);
            }
        } else {
            let air = !p.on_ground;
            let swing = (stride * 2.4).round() as i32;
            for (side, dir) in [(-2, -1), (1, 1)] {
                let back = side < 0;
                for dy in -5..0 {
                    let t = (dy + 5) as f32 / 4.0;
                    let mut off = (swing * dir) as f32 * t;
                    if air {
                        off = if back { -1.5 * t } else { -0.5 * t };
                    }
                    let x = side + off.round() as i32;
                    let up = if walking && dir * swing > 1 && dy == -1 { -1 } else { 0 };
                    put(x, dy + up, if back { SD } else { S });
                    put(x + 1, dy + up, if back { S } else { SL });
                    if dy == -3 {
                        put(x + 1, dy, if back { S } else { [190, 198, 206] });
                    }
                    if dy == -1 {
                        put(x + 2, dy + up, if back { SD } else { S });
                    }
                }
            }
        }
        // Back arm, fist closed.
        if matches!(pose, Pose::None) && !folded && drop == 0 || self.grip {
            for (dx, dy, c) in [(-4, -10, SD), (-4, -9, SD), (-5, -8, S), (-5, -7, SD), (-4, -6, S)] {
                put(dx, dy, c);
            }
        }
        // Tunic over the breastplate, its skirt split at the thigh.
        for dy in -12..=-6 {
            let half = match dy {
                -12 => 4,
                -8 | -7 => 3,
                _ => 3,
            };
            for dx in -half..=half {
                let c = if dx <= -2 { GD } else if dx == 2 || (dx + dy) % 5 == 0 { GL } else { G };
                put(dx, dy, c);
            }
        }
        for dx in [-3, -2, 0, 2, 3] {
            put(dx, -5, if dx < 0 { GD } else { G });
        }
        // The great belt.
        for dx in -3..=3 {
            put(dx, -8, B);
            put(dx, -7, if dx % 2 == 0 { [66, 42, 28] } else { B });
        }
        for (dx, dy, c) in [(0, -8, O), (1, -8, [255, 226, 140]), (0, -7, O), (1, -7, O), (2, -8, O), (2, -7, [190, 140, 54])] {
            put(dx, dy, c);
        }
        // Pauldrons.
        for (dx, dy, c) in [(-5, -12, S), (-4, -12, SL), (-5, -11, SD), (-4, -11, S), (4, -12, SL), (5, -12, SL), (4, -11, S), (5, -11, SL), (5, -10, S), (4, -10, SD)] {
            put(dx, dy, c);
        }
        // Hood.
        let nod = 0;
        for (row, (l, r)) in [(-1, 2), (-2, 3), (-3, 4), (-4, 4), (-4, 4), (-4, 4), (-4, 3)].iter().enumerate() {
            let dy = -19 + row as i32 + nod;
            for dx in *l..=*r {
                let c = if dx <= l + 1 { GD } else if row == 0 || dx == *r { GL } else { G };
                put(dx, dy, c);
            }
        }
        // The mask: riveted steel, slit eyes, a grille for a mouth.
        let eye = if (time * 0.37).fract() < 0.02 { SD } else if holy { [255, 250, 200] } else { [96, 255, 140] };
        for (dy, row) in [
            (-17, [GD, SD, SD, SD, SD]),
            (-16, [SD, S, SL, SL, SL]),
            (-15, [SD, eye, K, eye, S]),
            (-14, [SD, S, SL, K, SL]),
            (-13, [SD, K, S, K, S]),
        ] {
            for (i, c) in row.iter().enumerate() {
                put(i as i32 - 1, dy, *c);
            }
        }
        for dx in 0..=2 {
            put(dx, -12, S);
        }
        // Gold clasps hold the cloak.
        put(-3, -12, O);
        put(3, -12, O);
        put(3, -11, [190, 140, 54]);

        // Arms: at his side, folded, or doing something terrible.
        if folded {
            for dx in -4..=5 {
                put(dx, -10, if dx % 3 == 0 { SD } else { SL });
                put(dx, -9, if !(-2..=3).contains(&dx) { SL } else { S });
            }
            return;
        }
        if pose == Pose::None && drop == 0 && !sit {
            let sway = (-stride * 1.4).round() as i32;
            for (dx, dy, c) in [(4, -9, G), (5, -9, S), (4 + sway, -8, S), (5 + sway, -8, SL), (4 + sway, -7, SD), (5 + sway, -7, S), (4 + sway, -6, SL), (5 + sway, -6, SL)] {
                put(dx, dy, c);
            }
            return;
        }
        let ff = f as f32;
        let shoulder = |back: bool| (cx as f32 + ff * if back { -2.0 } else { 3.0 }, fy as f32 - 11.0 + drop as f32);
        let toward = |h: P2, t: P2| {
            let (dx, dy) = (t.0 - h.0, t.1 - h.1);
            let d = dx.hypot(dy).max(0.01);
            (dx / d, dy / d)
        };
        let norm = |x: f32, y: f32| toward((0.0, 0.0), (x, y));
        let charge = if holy { GOLD } else { GREEN };
        let mut arm = |back: bool, u: P2, len: i32, glow: bool| {
            let (hx, hy) = shoulder(back);
            for k in 0..len {
                let (x, y) = ((hx + u.0 * k as f32).round() as i32, (hy + u.1 * k as f32).round() as i32);
                let c = if k < 2 { G } else if k == 4 || back { SD } else { S };
                cv.put(x, y, if k >= len - 2 { SL } else { c });
                cv.put(x, y + 1, if k < 2 { GD } else { SD });
            }
            if glow {
                let (x, y) = ((hx + u.0 * len as f32).round() as i32, (hy + u.1 * len as f32).round() as i32);
                cv.put(x, y, [230, 255, 240]);
                for (a, b) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    cv.blend(x + a, y + b, charge, 0.8);
                }
                for (a, b) in [(1, 1), (-1, 1), (1, -1), (-1, -1), (2, 0), (-2, 0), (0, 2), (0, -2)] {
                    cv.blend(x + a, y + b, charge, 0.35);
                }
            }
        };
        match pose {
            _ if drop > 0 => {
                // One fist in the ground.
                arm(true, norm(-ff * 0.9, -0.5), 7, false);
                arm(false, norm(ff * 0.35, 1.0), 6, true);
            }
            _ if sit => arm(false, norm(ff * 9.0, 6.0), 8, false),
            Pose::Aim => arm(false, toward(shoulder(false), aim), 8, true),
            Pose::Both => {
                arm(true, toward(shoulder(true), aim), 11, false);
                arm(false, toward(shoulder(false), aim), 8, true);
            }
            Pose::Sky => {
                arm(true, norm(-ff * 0.7, 0.9), 7, false);
                arm(false, norm(ff * 0.25, -1.0), 10, true);
            }
            Pose::Raise => {
                let y = 0.7 - (k_pose * 2.0).min(1.0) * 1.1;
                arm(true, norm(-ff, y), 9, true);
                arm(false, norm(ff, y), 9, true);
            }
            Pose::Catch => {
                let h = shoulder(false);
                arm(false, norm(ff, -0.18), 8, false);
                for q in 0..3 {
                    let x = (h.0 + ff * (8 + q) as f32) as i32;
                    cv.put(x, h.1 as i32 - 2 - q / 2, [226, 234, 240]);
                    cv.put(x, h.1 as i32 - (q + 1) / 2, [226, 234, 240]);
                }
            }
            Pose::Tear => {
                // Hands meet at the seam, strain, then haul it open.
                let k = ((k_pose - 0.4) / 0.35).clamp(0.0, 1.0);
                let strain = if k_pose < 0.42 { (time * 55.0).sin() * 0.12 } else { 0.0 };
                arm(true, norm(ff * (1.0 - k * 1.9), 0.05 + k * 0.35 + strain), 10, true);
                arm(false, norm(ff, -0.05 - k * 0.85 + strain), 10, true);
            }
            Pose::None => {}
        }
    }

    pub fn lights(&self, p: &Player, add: &mut impl FnMut(f32, f32, [f32; 3])) {
        self.journey_lights(add);
        self.arcana_lights(p, add);
        let c = p.center();
        if !p.dead() {
            add(c.0 + p.facing * 2.0, p.y + 1.0, [0.1, 0.4, 0.2]);
        }
        if p.broom || p.boosting {
            add(c.0, p.y + p.h + 1.0, [0.5, 2.2, 1.1]);
        }
        if self.aiming > 0.0 {
            add(c.0 + p.facing * 9.0, p.y + 5.0, [0.3, 1.3, 0.6]);
        }
        if self.shield {
            for k in 0..14 {
                let a = k as f32 * 0.449;
                add(c.0 + a.cos() * 17.0, c.1 + a.sin() * 17.0, [0.3, 1.2 + self.shield_hit * 3.0, 0.6]);
            }
        }
        if let Some((a, b)) = self.ray {
            for k in 0..=24 {
                let t = k as f32 / 24.0;
                add(a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t, [1.0, 4.5, 2.0]);
            }
            add(b.0, b.1, [4.0, 14.0, 7.0]);
        }
        for a in &self.arcs {
            for q in &a.pts {
                add(q.0, q.1, [2.4, 1.6, 4.0]);
            }
        }
        for b in &self.bolts {
            add(b.x, b.y, if b.side == Side::Foe { [4.0, 1.3, 0.6] } else if b.kind == BoltKind::Missile { [4.0, 2.0, 0.8] } else { [1.0, 4.5, 2.0] });
        }
        for f in &self.folk {
            if let (Role::Fiend(r) | Role::Champion(r), true) = (f.role, f.rise <= 0.0) {
                let c = realms::REALMS[(r as usize).min(5)].col;
                let k = if f.role.titan() { 90.0 } else { 260.0 };
                let y = f.y - f.role.size().1 * if f.role.titan() { 0.6 } else { 0.9 };
                add(f.x, y, [c[0] as f32 / k, c[1] as f32 / k, c[2] as f32 / k]);
            } else if f.role == Role::Colossus && f.rise <= 0.0 {
                add(f.x, f.y - 32.0, [0.8, 3.4, 1.7]);
                add(f.x + f.face * 5.0, f.y - 47.0, [0.6, 2.4, 1.2]);
            } else if f.role == Role::Bot {
                add(f.x + f.face, f.y - 10.0, [0.2, 0.9, 0.4]);
            } else if f.role == Role::Mech {
                add(f.x + f.face * 3.0, f.y - 15.0, [2.4, 0.7, 0.3]);
            } else if f.role == Role::Drone {
                add(f.x + f.face * 2.0, f.y - 2.0, [1.6, 0.3, 0.2]);
            }
        }
        for s in self.strikes.iter().filter(|s| s.t >= 0.9) {
            for k in 0..60 {
                add(s.x, -230.0 + k as f32 * 4.0, [3.0, 9.0, 5.0]);
            }
        }
    }
}

fn line(cv: &mut Canvas, a: P2, b: P2, col: Rgb, alpha: f32) {
    let n = (b.0 - a.0).abs().max((b.1 - a.1).abs()).ceil().max(1.0) as i32;
    for k in 0..=n {
        let t = k as f32 / n as f32;
        cv.blend((a.0 + (b.0 - a.0) * t).floor() as i32, (a.1 + (b.1 - a.1) * t).floor() as i32, col, alpha);
    }
}

// ---------- interface ----------

/// The sovereign himself, large, for the Create World screen.
pub fn portrait(cx: f32, cy: f32, r: f32, time: f32) {
    use macroquad::prelude::{draw_rectangle, Color};
    const ART: [&str; 25] = [
        "........ddgggggd........", "......ddggGGGGGggd......", ".....dggGGLLLLGGGgd.....", "....dggGLLGGGGLLGGgd....", "....dgGLGkkkkkkGLGgd....",
        "...dggGkksssssskkGggd...", "...dgGkssllllllsskGgd...", "...dgGkslllLLlllskGgd...", "...dgGksllllllllskGgd...", "...dgGkskkkssKKKskGgd...",
        "...dgGkskeeksKeeKkGgd...", "...dgGkskkkslKKKskGgd...", "...dgGkslllskslllkGgd...", "...dgGksrllkkllrskGgd...", "...dgGkssllllllsskGgd...",
        "...dgGkskkkkkkkkskGgd...", "...dgGkslklklklkskGgd...", "...dggGksskkkksskGggd...", "..dgggGGkssllsskGGgggd..", ".dggoogGGkkssdkGGgoogd..",
        "dggooOoGGGGkkGGGGoOoogd.", "SssoOOogggGGGGggoOOosSs.", "SlLsoogggGgGGgGggoosLlSs", "SlLLsgGggGggggGggGsLLlSs", "SssllsgGgGgGGgGgGslllsSs",
    ];
    let s = (r * 2.3 / 25.0).floor().max(2.0);
    let (x0, y0) = (cx - s * 12.0, cy - s * 12.5);
    for (j, row) in ART.iter().enumerate() {
        for (i, ch) in row.bytes().enumerate() {
            let c: Rgb = match ch {
                b'd' => [14, 54, 30],
                b'g' => [26, 88, 46],
                b'G' => [44, 128, 66],
                b'L' if j > 4 => [236, 242, 246],
                b'L' => [84, 186, 100],
                b's' | b'S' => [110, 120, 134],
                b'l' => [172, 182, 192],
                b'k' | b'K' => [22, 26, 32],
                b'e' => [120, 255, 170],
                b'r' => [214, 222, 228],
                b'o' => [216, 164, 62],
                b'O' => [255, 220, 130],
                _ => continue,
            };
            let glow = if ch == b'e' { 0.8 + (time * 2.0).sin() * 0.2 } else { 1.0 };
            draw_rectangle(x0 + i as f32 * s, y0 + j as f32 * s, s, s, Color::new(c[0] as f32 / 255.0 * glow, c[1] as f32 / 255.0 * glow, c[2] as f32 / 255.0 * glow, 1.0));
        }
    }
}

impl Reign {
    pub fn click(&mut self, g: &mut Game, c: Click) {
        match c {
            Click::Power(i) => g.spell = i,
            Click::Decree(i) => self.decree(g, i),
            Click::Judge(i) => self.judge(g, i),
            Click::Realm(i) => self.choose_realm(g, i),
        }
    }

    /// Whether the cursor is on the power bar (so a click there doesn't fire).
    pub fn over_ui(&self, mx: f32, my: f32) -> bool {
        use macroquad::prelude::{screen_height, screen_width};
        (my > screen_height() - 66.0 && (mx - screen_width() * 0.5).abs() < 300.0) || self.menu || self.journey.menu || self.petition.is_some()
    }
}

mod hud {
    use super::*;
    use crate::render::View;
    use crate::ui::{Ui, DANGER, LINE, MUTED, PANEL, TEXT};
    use macroquad::prelude::{draw_circle_lines, draw_line, draw_rectangle, draw_rectangle_lines, is_mouse_button_pressed, mouse_position, screen_height, screen_width, Color, MouseButton};

    const JADE: Color = Color::new(0.43, 1.0, 0.63, 1.0);

    fn rgb(c: Rgb, a: f32) -> Color {
        Color::new(c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0, a)
    }

    pub const CONTROLS: [(&str, &str); 19] = [
        ("A D  /  W OR SPACE", "WALK  /  JUMP, HOLD FOR JETS"),
        ("F", "ARMOURED FLIGHT"),
        ("SHIFT (FLYING)", "SUPERSONIC, THROUGH WALLS"),
        ("LEFT MOUSE", "USE POWER"),
        ("1 - 9 0 - =  /  WHEEL", "CHOOSE POWER"),
        ("RIGHT MOUSE", "TELEKINESIS: GRAB, FLICK, THROW"),
        ("Z", "TEAR A WAY TO ANOTHER REALM"),
        ("H", "ASCEND: DOUBLE POWER"),
        ("Q", "CATCH SHOTS MID-AIR, FORCE FIELD"),
        ("R", "SHOCKWAVE"),
        ("G", "GROUND SLAM"),
        ("X", "BLINK TO CURSOR"),
        ("V", "SOVEREIGN VISION"),
        ("K", "KNEEL!"),
        ("C", "DECREES: ARMY, ARRESTS, TAXES"),
        ("E", "THRONE, BALCONY, LIFTS, LAB"),
        ("T  /  /", "CHAT  /  COMMANDS  (/HELP)"),
        ("B", "SANDBOX BRUSH"),
        ("ESC  /  F11", "PAUSE  /  FULLSCREEN"),
    ];

    /// What a click on the interface asks for.
    pub enum Click {
        Power(usize),
        Decree(usize),
        Judge(usize),
        Realm(usize),
    }

    pub fn draw(ui: &Ui, k: &Reign, game: &Game, view: &View, fps: Option<f32>) -> Option<Click> {
        let (sw, sh) = (screen_width(), screen_height());
        let (mx, my) = mouse_position();
        let press = is_mouse_button_pressed(MouseButton::Left);
        let over = |x: f32, y: f32, w: f32, h: f32| mx >= x && mx < x + w && my >= y && my < y + h;
        let mut click = None;
        let p = &game.player;

        if let Some(c) = &k.journey.cross {
            let bar = sh * 0.1 * (c.t * 3.0).min(1.0);
            draw_rectangle(0.0, 0.0, sw, bar, Color::new(0.0, 0.0, 0.0, 1.0));
            draw_rectangle(0.0, sh - bar, sw, bar, Color::new(0.0, 0.0, 0.0, 1.0));
            let r = &realms::REALMS[c.to];
            let a = ((c.t - 1.6) * 1.5).clamp(0.0, 1.0) * ((realms::CROSSING - c.t) * 3.0).clamp(0.0, 1.0);
            ui.text_center(r.name, sw * 0.5, sh * 0.74, 5.0, rgb(r.col, a));
            ui.text_center(r.line, sw * 0.5, sh * 0.74 + 50.0, 1.5, Color::new(0.9, 0.95, 0.92, a));
            return None;
        }
        if k.frozen > 0.0 {
            draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.35, 0.6, 0.9, 0.16 * k.frozen.min(1.0)));
            ui.text_center(&format!("TIME STOPPED  {:.1}", k.frozen), sw * 0.5, sh * 0.13, 2.0, Color::new(0.75, 0.92, 1.0, 1.0));
        }
        if k.vision {
            draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.0, 0.12, 0.06, 0.34));
            for f in &k.folk {
                let (w, h) = f.role.size();
                let (x, y) = view.to_screen(f.x - w * 0.5 - 1.0, f.y - h - 1.0);
                let c = if f.role.hostile() { DANGER } else if f.role.guard() { JADE } else if f.seed % 4 == 0 { Color::new(1.0, 0.7, 0.3, 1.0) } else { Color::new(0.7, 0.8, 0.9, 0.55) };
                draw_rectangle_lines(x, y, (w + 2.0) * view.scale, (h + 2.0) * view.scale, 2.0, c);
                if f.role.civilian() && f.seed % 4 == 0 {
                    ui.text_center("SUSPECT", x + (w + 2.0) * view.scale * 0.5, y - 11.0, 1.0, c);
                }
            }
        }

        // Voices, one at a time where a crowd is packed together.
        let mut spoken: Vec<(f32, f32, f32)> = Vec::new();
        for f in &k.folk {
            if let Some((s, t)) = f.say {
                let (x, y) = view.to_screen(f.x, f.y - f.role.size().1 - 5.0);
                if x > 0.0 && x < sw {
                    let a = t.min(0.4) / 0.4;
                    let w = s.len() as f32 * 6.0 + 8.0;
                    if spoken.iter().any(|q| (q.0 - x).abs() < (q.2 + w) * 0.5 + 4.0 && (q.1 - y).abs() < 15.0) {
                        continue;
                    }
                    spoken.push((x, y, w));
                    draw_rectangle(x - w * 0.5, y - 4.0, w, 14.0, Color::new(0.03, 0.05, 0.05, 0.6 * a));
                    ui.text_center(s, x, y, 1.0, if f.role.hostile() { Color::new(1.0, 0.55, 0.48, a) } else { Color::new(0.9, 0.92, 0.88, a) });
                }
            }
        }
        if let Some((s, t)) = &k.say {
            let (x, y) = view.to_screen(p.center().0, p.y - 12.0);
            let a = t.min(0.4) / 0.4;
            let w = s.len() as f32 * 12.0 + 20.0;
            let x = x.clamp(w * 0.5 + 6.0, sw - w * 0.5 - 6.0);
            draw_rectangle(x - w * 0.5, y - 8.0, w, 30.0, Color::new(0.02, 0.07, 0.04, 0.82 * a));
            draw_rectangle(x - w * 0.5, y + 20.0, w, 2.0, Color::new(JADE.r, JADE.g, JADE.b, a));
            ui.text_center(s, x, y, 2.0, Color::new(0.88, 1.0, 0.92, a));
        }

        // Armour and power.
        let mut y = 20.0;
        let mut bar = |label: &str, v: f32, c: Color, big: bool| {
            let (w, h) = if big { (190.0, 7.0) } else { (110.0, 4.0) };
            ui.text(label, 20.0, y - 1.0, 1.0, MUTED);
            draw_rectangle(82.0, y, w, h, Color::new(0.0, 0.0, 0.0, 0.55));
            draw_rectangle(82.0, y, w * v.clamp(0.0, 1.0), h, c);
            y += if big { 14.0 } else { 12.0 };
        };
        if !game.options.creative {
            bar("ARMOUR", p.hp / crate::player::MAX_HP, Color::new(0.8, 0.86, 0.9, 1.0), true);
            bar("POWER", p.mana / crate::player::MAX_MANA, if game.fizzle > 0.0 { DANGER } else { JADE }, true);
        }
        bar("FEAR", k.fear / 100.0, Color::new(0.76, 0.5, 1.0, 1.0), false);
        bar("LOYALTY", k.loyalty / 100.0, Color::new(0.45, 0.8, 1.0, 1.0), false);
        bar("UNREST", k.unrest / 100.0, Color::new(1.0, 0.45, 0.35, 1.0), false);
        ui.text(&format!("TREASURY {}   SOLDIERS {}", k.gold as i32, k.troops), 20.0, y + 2.0, 1.0, rgb(GOLD, 1.0));
        if k.ascend > 0.0 {
            ui.text(&format!("ASCENDED  {:.0}", k.ascend.ceil()), 20.0, y + 16.0, 2.0, rgb(GOLD, 1.0));
        } else if k.ascend_cd > 0.0 {
            ui.text(&format!("H ASCEND IN {:.0}   Z REALMS   HEARTS {}/5", k.ascend_cd.ceil(), k.journey.hearts()), 20.0, y + 16.0, 1.0, MUTED);
        } else {
            ui.text(&format!("H ASCEND   Z REALMS   HEARTS {}/5", k.journey.hearts()), 20.0, y + 16.0, 1.0, JADE);
        }
        if k.martial {
            ui.text("MARTIAL LAW", 20.0, y + 32.0, 1.0, DANGER);
        }

        // Where and when.
        let (px, py) = p.center();
        let here = &realms::REALMS[k.journey.here];
        ui.text_right(if k.journey.here == 0 { kingdom::district(px, py) } else { here.name }, sw - 20.0, 20.0, 2.0, TEXT);
        ui.text_right(&format!("{}  -  {}", game.weather.clock_text(), game.weather.label()), sw - 20.0, 40.0, 1.0, MUTED);
        if let Some(f) = fps {
            ui.text_right(&format!("{} FPS  SIM {:.1}MS", f.round() as i32, game.sim_ms), sw - 20.0, 54.0, 1.0, MUTED);
        }

        // The current emergency.
        if let Some(e) = &k.event {
            let d = e.x - px;
            let s = format!("{}  -  {}  -  {} LEFT", e.title, kingdom::district(e.x, 0.0), e.left);
            ui.text_center(&s, sw * 0.5, 22.0, 2.0, DANGER);
            let done = 1.0 - e.left as f32 / e.total.max(1) as f32;
            draw_rectangle(sw * 0.5 - 120.0, 42.0, 240.0, 3.0, Color::new(0.0, 0.0, 0.0, 0.6));
            draw_rectangle(sw * 0.5 - 120.0, 42.0, 240.0 * done, 3.0, DANGER);
            if d.abs() > 130.0 {
                let arrow = if d > 0.0 { format!("{} M  >>", (d / 4.0) as i32) } else { format!("<<  {} M", (-d / 4.0) as i32) };
                ui.text_center(&arrow, if d > 0.0 { sw - 90.0 } else { 90.0 }, sh * 0.5, 2.0, DANGER);
            }
            for f in k.folk.iter().filter(|f| f.role.hostile()) {
                let (x, y) = view.to_screen(f.x, f.y - f.role.size().1 - 3.0);
                draw_line(x - 4.0, y - 5.0, x, y, 2.0, DANGER);
                draw_line(x + 4.0, y - 5.0, x, y, 2.0, DANGER);
                if f.role == Role::Mech {
                    draw_rectangle(x - 24.0, y - 12.0, 48.0, 4.0, Color::new(0.0, 0.0, 0.0, 0.6));
                    draw_rectangle(x - 24.0, y - 12.0, 48.0 * (f.hp / f.role.max_hp()).clamp(0.0, 1.0), 4.0, DANGER);
                }
            }
        }

        // Taking a realm.
        if k.journey.here != 0 {
            if let Some(f) = k.folk.iter().find(|f| matches!(f.role, Role::Champion(_))) {
                let w = (sw * 0.42).min(560.0);
                ui.text_center(here.champion, sw * 0.5, 20.0, 2.0, rgb(here.col, 1.0));
                draw_rectangle((sw - w) * 0.5, 42.0, w, 9.0, Color::new(0.0, 0.0, 0.0, 0.7));
                draw_rectangle((sw - w) * 0.5, 42.0, w * (f.hp / f.role.max_hp()).clamp(0.0, 1.0), 9.0, rgb(here.col, 1.0));
                let d = f.x - px;
                if d.abs() > 130.0 {
                    ui.text_center(if d > 0.0 { ">>" } else { "<<" }, if d > 0.0 { sw - 50.0 } else { 50.0 }, sh * 0.5, 3.0, DANGER);
                }
            } else if k.journey.taken(k.journey.here) {
                ui.text_center("YOUR DOMINION", sw * 0.5, 22.0, 2.0, JADE);
            } else if k.journey.left > 0 {
                ui.text_center(&format!("DEFENDERS LEFT  {}", k.journey.left), sw * 0.5, 22.0, 2.0, DANGER);
                draw_rectangle(sw * 0.5 - 120.0, 42.0, 240.0, 3.0, Color::new(0.0, 0.0, 0.0, 0.6));
                draw_rectangle(sw * 0.5 - 120.0, 42.0, 240.0 * (1.0 - k.journey.left as f32 / k.journey.total.max(1) as f32), 3.0, DANGER);
            }
        }

        for (i, t) in game.toasts.iter().enumerate() {
            let a = (1.0 - (t.t - 2.2).max(0.0) / 0.8).clamp(0.0, 1.0);
            ui.text_center(&t.text, sw * 0.5, sh * 0.2 + i as f32 * 22.0, 2.0, rgb(t.color, a));
        }
        if let (Some(s), None) = (&game.prompt, k.petition) {
            ui.text_center(s, sw * 0.5, sh * 0.68, 2.0, TEXT);
        }
        for pop in &game.mobs.popups {
            let (x, y) = view.to_screen(pop.x, pop.y);
            ui.text_center(&pop.text, x, y, 1.0, rgb(pop.color, (1.0 - pop.t).clamp(0.0, 1.0)));
        }

        // Powers.
        if !game.sandbox {
            let (size, gap) = (44.0, 5.0);
            let total = POWERS.len() as f32 * (size + gap) - gap;
            let (x0, y) = ((sw - total) * 0.5, sh - size - 16.0);
            for (i, pw) in POWERS.iter().enumerate() {
                let x = x0 + i as f32 * (size + gap);
                let sel = i == game.spell;
                let hot = over(x, y, size, size);
                draw_rectangle(x, y, size, size, if sel { Color::new(0.03, 0.17, 0.09, 0.92) } else { PANEL });
                draw_rectangle_lines(x, y, size, size, if sel { 3.0 } else { 1.0 }, if sel { JADE } else if hot { TEXT } else { LINE });
                ui.icon(&pw.icon, pw.main, pw.accent, x + 8.0, y + 9.0, 4.0, if game.player.mana >= pw.cost * if pw.held { 0.1 } else { 1.0 } { 1.0 } else { 0.35 });
                ui.text(["1", "2", "3", "4", "5", "6", "7", "8", "9", "0", "-", "="][i], x + 3.0, y + 3.0, 1.0, if sel { JADE } else { MUTED });
                if hot && press {
                    click = Some(Click::Power(i));
                }
                if hot || sel {
                    if sel {
                        ui.text_center(pw.name, sw * 0.5, y - 18.0, 1.5, TEXT);
                    }
                    if hot {
                        ui.text_center(pw.desc, sw * 0.5, y - 32.0, 1.0, MUTED);
                    }
                }
            }
        }

        // Decrees.
        if k.menu {
            let (w, row) = (430.0, 27.0);
            let (x, y) = (20.0, (sh - 10.0 * row - 50.0) * 0.55);
            draw_rectangle(x, y, w, 10.0 * row + 46.0, Color::new(0.02, 0.06, 0.04, 0.9));
            draw_rectangle(x, y, 3.0, 10.0 * row + 46.0, JADE);
            ui.text("DECREE", x + 16.0, y + 12.0, 2.0, JADE);
            ui.text_right("PRESS A NUMBER, OR C TO CLOSE", x + w - 12.0, y + 16.0, 1.0, MUTED);
            for (i, (name, what)) in DECREES.iter().enumerate() {
                let ry = y + 38.0 + i as f32 * row;
                let hot = over(x, ry, w, row);
                if hot {
                    draw_rectangle(x + 3.0, ry, w - 3.0, row - 2.0, Color::new(0.43, 1.0, 0.63, 0.14));
                    if press {
                        click = Some(Click::Decree(i));
                    }
                }
                let on = i == 5 && k.martial;
                ui.text(&((i + 1) % 10).to_string(), x + 16.0, ry + 6.0, 2.0, JADE);
                ui.text(name, x + 38.0, ry + 6.0, 2.0, if on { DANGER } else { TEXT });
                ui.text_right(what, x + w - 12.0, ry + 9.0, 1.0, MUTED);
            }
        }

        // Where to?
        if k.journey.menu {
            let gap = 10.0;
            let cw = ((sw - 40.0 - gap * 5.0) / 6.0).min(190.0);
            let ch = cw * 1.02;
            let (x0, y) = ((sw - cw * 6.0 - gap * 5.0) * 0.5, sh * 0.5 - ch * 0.5);
            draw_rectangle(0.0, y - 62.0, sw, ch + 112.0, Color::new(0.0, 0.02, 0.01, 0.86));
            draw_rectangle(0.0, y - 62.0, sw, 2.0, JADE);
            draw_rectangle(0.0, y + ch + 48.0, sw, 2.0, JADE);
            ui.text_center("WHICH WORLD WILL KNEEL?", sw * 0.5, y - 40.0, 3.0, JADE);
            let mut line = "PRESS A NUMBER, OR Z TO CLOSE";
            for (i, r) in realms::REALMS.iter().enumerate() {
                let x = x0 + i as f32 * (cw + gap);
                let hot = over(x, y, cw, ch);
                let q = cw / 38.0;
                for v in 0..28 {
                    for u in 0..38 {
                        let c = realms::vista(i, u as f32 / 19.0 - 1.0, v as f32 / 14.0 - 1.0, game.time);
                        let m = if hot { 1.0 } else { 0.72 };
                        draw_rectangle(x + u as f32 * q, y + v as f32 * q, q + 0.5, q + 0.5, Color::new(c[0] as f32 / 255.0 * m, c[1] as f32 / 255.0 * m, c[2] as f32 / 255.0 * m, 1.0));
                    }
                }
                draw_rectangle(x, y + 28.0 * q, cw, ch - 28.0 * q, PANEL);
                draw_rectangle_lines(x, y, cw, ch, if hot { 4.0 } else { 2.0 }, if hot { rgb(r.col, 1.0) } else { LINE });
                ui.text(&(i + 1).to_string(), x + 7.0, y + 7.0, 2.0, TEXT);
                ui.text_center(r.name, x + cw * 0.5, y + 28.0 * q + 8.0, 1.0, rgb(r.col, 1.0));
                let (s, c) = if i == k.journey.here { ("YOU ARE HERE", TEXT) } else if i == 0 { ("HOME", JADE) } else if k.journey.taken(i) { ("CONQUERED", JADE) } else { ("UNCONQUERED", DANGER) };
                ui.text_center(s, x + cw * 0.5, y + 28.0 * q + 22.0, 1.0, c);
                if hot {
                    line = r.line;
                    if press {
                        click = Some(Click::Realm(i));
                    }
                }
            }
            ui.text_center(line, sw * 0.5, y + ch + 18.0, 1.5, TEXT);
        }

        // An audience at the throne.
        if let Some(i) = k.petition {
            let pt = &PETITIONS[i];
            let (w, h) = (640.0f32.min(sw - 40.0), 150.0);
            let (x, y) = ((sw - w) * 0.5, sh - h - 92.0);
            draw_rectangle(x, y, w, h, Color::new(0.02, 0.06, 0.04, 0.92));
            draw_rectangle(x, y, w, 3.0, JADE);
            ui.text_center(pt.who, sw * 0.5, y + 16.0, 2.0, rgb(GOLD, 1.0));
            ui.text_center(pt.ask, sw * 0.5, y + 46.0, 1.5, TEXT);
            for (n, (name, e)) in [pt.a, pt.b].iter().enumerate() {
                let bw = w * 0.5 - 24.0;
                let bx = x + 16.0 + n as f32 * (bw + 16.0);
                let by = y + 78.0;
                let hot = over(bx, by, bw, 56.0);
                draw_rectangle(bx, by, bw, 56.0, if hot { Color::new(0.43, 1.0, 0.63, 0.2) } else { Color::new(1.0, 1.0, 1.0, 0.05) });
                draw_rectangle_lines(bx, by, bw, 56.0, 1.0, if hot { JADE } else { LINE });
                ui.text_center(&format!("{}  {}", n + 1, name), bx + bw * 0.5, by + 10.0, 2.0, TEXT);
                let parts: Vec<String> = ["FEAR", "LOYALTY", "UNREST", "GOLD", "MEN"].iter().zip(e.iter()).filter(|(_, v)| **v != 0).map(|(l, v)| format!("{l} {v:+}")).collect();
                ui.text_center(&parts.join("  "), bx + bw * 0.5, by + 36.0, 1.0, MUTED);
                if hot && press {
                    click = Some(Click::Judge(n));
                }
            }
        } else if k.sitting {
            ui.text_center("MOVE TO STAND", sw * 0.5, sh * 0.68, 1.0, MUTED);
        }

        // Opening title.
        if k.intro < 6.0 {
            let a = (k.intro.min(1.0) * (6.0 - k.intro).min(1.0)).clamp(0.0, 1.0);
            draw_rectangle(0.0, 0.0, sw, sh * 0.1 * a, Color::new(0.0, 0.0, 0.0, 1.0));
            draw_rectangle(0.0, sh - sh * 0.1 * a, sw, sh * 0.1 * a, Color::new(0.0, 0.0, 0.0, 1.0));
            ui.text_center("MORVENIA", sw * 0.5, sh * 0.27, 8.0, Color::new(0.8, 1.0, 0.88, a));
            ui.text_center("ONE KINGDOM.  ONE WILL.  YOURS.", sw * 0.5, sh * 0.27 + 74.0, 2.0, Color::new(1.0, 0.8, 0.4, a));
            ui.text_center("F FLY    LMB POWERS    RMB TELEKINESIS    Z REALMS    H ASCEND    C DECREES", sw * 0.5, sh * 0.27 + 104.0, 1.0, Color::new(0.8, 0.8, 0.8, a));
        }
        if k.grip {
            draw_circle_lines(mx, my, 13.0 * view.scale, 1.0, Color::new(0.43, 1.0, 0.63, 0.4));
        }
        click
    }
}
pub use hud::{draw as draw_hud, Click, CONTROLS};

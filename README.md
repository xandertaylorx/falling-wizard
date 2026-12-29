<div align="center">

<img src="assets/icon.png" width="160" alt="Falling Wizard icon">

# Falling Wizard

**A falling-sand wizard game where every grain is alive.**<br>
An infinite world, sixteen spells, twenty-four creatures, and a galaxy of planets to warp to.

[**Website**](https://fw.crooli.com) &nbsp;·&nbsp; [Install](#install) &nbsp;·&nbsp; [Spells](#spells) &nbsp;·&nbsp; [Commands](#commands) &nbsp;·&nbsp; [Controls](#controls)

![macOS](https://img.shields.io/badge/macOS-11%2B-111?style=flat-square&logo=apple) ![Rust](https://img.shields.io/badge/made%20with-Rust-b7410e?style=flat-square&logo=rust) ![Licence](https://img.shields.io/badge/licence-all%20rights%20reserved-555?style=flat-square)

<br>

<img src="web/img/hero.jpg" alt="A forest at dawn with an ancient portal and a geyser erupting" width="100%">

</div>

<br>

## Install

Paste this into Terminal on a Mac:

```bash
curl -fsSL https://fw.crooli.com/install.sh | bash
```

It builds the game on your machine (a couple of minutes the first time), adds **Falling Wizard** to your Applications, and gives you a `falling-wizard` command. After that the game keeps itself up to date: when a new version is out, the main menu shows an **Update available** button, then a progress bar while it rebuilds.

<details>
<summary><b>Build it yourself</b></summary>

<br>

```bash
git clone https://github.com/xandertaylorx/falling-wizard
cd falling-wizard
cargo run --release
```

Needs Rust (from [rustup.rs](https://rustup.rs)) and Apple's command line tools.

</details>

<br>

## Creative or survival

Every new world starts on a **Create World** screen: name it, pick a seed, and choose a mode.

- **Creative:** you can't be hurt, you fly forever, creatures leave you alone, and commands are on.
- **Survival:** health and a flight meter, real danger, and commands off (unless you switch them on).

Then set the creature level (peaceful, normal or hordes), whether the weather changes, and whether you start on Earth or a random planet.

Worlds save automatically (every minute, when you warp, and when you leave), including every block you've changed on every planet you've visited. **Play** on the main menu lists your worlds, with an **Open worlds folder** button. They live in `~/Library/Application Support/Falling Wizard/worlds`.

<br>

## Doom mode

Press **Doom Mode** on the main menu to put down the staff and rule **Morvenia** as its masked, armoured sovereign. The wizard's portals and planets don't exist here. Doom crosses worlds his own way.

- **Your capital:** a citadel with a throne room, balcony and laboratory, then Sovereign Square, the old town, neon spires with a tram, the barracks, the foundry and the border gates. All of it can be smashed, burned and rebuilt.
- **Your people:** farmers, bakers, nobles, priests and children go about their day, gossip about what you did last, kneel as you pass and run when it kicks off. Soldiers salute and Doombots stand guard. Sit on the throne to judge petitions, or address the crowd from the balcony.
- **Towns:** beyond the capital the land is dotted with generated towns, each with its own name, square, houses, stalls and townsfolk, and the other realms have towns of their own. Stand in the square and demand their oath. Some swear, some fight. Sworn towns pay tribute and need defending from raiders.
- **Heroes:** Emberwing, Granite Jack, Voltline, Mirelle the Grey and Meridian come looking for you. Beat one and they escape, then come back stronger. Beat them again and they kneel: execute them, imprison them, make them serve, or take their power.
- **Your fists:** `E` chains punches and kicks, `W`+`E` launches, `S`+`E` lifts someone by the throat. Throw them at their friends, or through a wall.
- **Other realms:** press `Z` and he tears the air open with his hands, falls through a shaft of broken realities and lands in one of five worlds: a burning hell, a frozen kingdom, a drowned garden, a ruined Earth and the Null. Break the defenders, beat the champion and take the realm's heart. Every heart makes all your powers 15% stronger.
- **Your powers:** gauntlet blasts, the Doom Ray, sorcery, wrist rockets, hellfire, an orbital strike, summoned Doombots, stopped time, the Souls of the Damned, a fifty-foot Colossus, Hell Chains and Incursion, which drops a piece of another world on your target. `Tab` brings up twelve more: Mind Transfer, Rewind, Power Siphon, Cosmic Nova, Transmute, Mirror Dooms, Demon Pact, Banish, Shock Armour, Storm Call, Magnetic Crush and the Hand of Doom. `H` ascends for double power, and raising the force field stops shots in mid-air and throws them back. Also telekinesis, a force field, a shockwave, a ground slam and supersonic flight through walls.
- **Your rule:** fear, loyalty, unrest and the treasury answer to what you do. Issue decrees with `C`, and put down uprisings, air raids and invasions.

| Key | Action |
| --- | --- |
| `F`, then hold `Shift` | Armoured flight, supersonic |
| Left mouse, `1`-`9` `0` `-` `=` or wheel | Use a power, choose one |
| `Tab` | Swap to the other twelve powers |
| `E`, `W`+`E`, `S`+`E` | Punch, uppercut, grab by the throat (then `E` to throw) |
| Right mouse | Telekinesis |
| `Z` | Tear a way to another realm |
| `H` | Ascend |
| `Q` `R` `G` `X` | Force field, shockwave, ground slam, blink |
| `V` `K` `C` `E` | Sovereign vision, kneel, decrees, use (at a prompt) |

`/tp castle`, `throne`, `lab`, `square`, `town`, `spires`, `foundry`, `barracks` or `gate` gets you around, `/tp west` and `/tp east` visit the next town, `/event` starts trouble, `/hero` (or `/hero voltline`) sends a rival, and `/realm ashen` (or `frozen`, `drowned`, `broken`, `null`, `morvenia`) crosses worlds.

<br>

## A world made of pixels

<table>
<tr>
<td width="50%"><img src="web/img/caves.jpg" alt="Lava caverns"><br><sub><b>Ray-traced light.</b> Lava lights up caverns, sunlight pours into cave mouths, terrain casts real shadows.</sub></td>
<td width="50%"><img src="web/img/jungle.jpg" alt="Jungle meeting desert"><br><sub><b>An endless Earth.</b> Oceans, beaches, plains, forests, jungles, deserts and tundra, with caves and ruins below.</sub></td>
</tr>
<tr>
<td width="50%"><img src="web/img/creatures.jpg" alt="Creatures around a volcano"><br><sub><b>Creatures.</b> Lions pounce, demon eyes stare, dragons breathe fire, and everything dies the way you killed it.</sub></td>
<td width="50%"><img src="web/img/toxic.jpg" alt="A toxic planet"><br><sub><b>Other worlds.</b> Open a portal and warp to a procedurally generated planet.</sub></td>
</tr>
</table>

Every grain of sand, drop of water and lick of flame is simulated:

- **Sand** piles into dunes, **water** finds its level, **oil** floats, burns, and explodes when it's pooled deep enough.
- **Acid** eats through almost anything (except glass), **lava** boils water into steam and cools into basalt, lightning fuses sand into glass.
- **Gunpowder** chain-reacts, cave **gas** flashes into fire, gravel ceilings collapse, quicksand swallows you.
- **Trees and plants** stand in a background layer: you, water and sand pass through them, but they still catch fire.
- **Electricity:** lightning that hits water, acid, blood, goo, gold or lava runs through everything connected, shocking whatever's in it and setting off any gunpowder or oil it touches.
- **Weather** drifts between clear, cloudy, rain, thunderstorms, fog and wind, through a full day and night. Snow settles in the tundra, sandstorms sweep the desert, and lightning hunts for trees.
- **Up:** cloud platforms, sky isles, then the edge of the atmosphere (with aurora at night), low gravity, and floating astral islands among the stars.
- **Down:** caves that widen with depth, ruins with chests and altars, volcanoes and geysers, and basalt caverns over lakes of lava.

<br>

## Spells

Every spell has its own key, or use the mouse wheel.

| Key | Spell | | Key | Spell |
|:-:|---|---|:-:|---|
| `1` | **Spark Bolt**: quick bolt, small blast | | `9` | **Teleport**: blink to where it lands |
| `2` | **Fireball**: arcs and sets everything alight | | `0` | **Digging Beam**: bores through rock |
| `3` | **Bomb**: bounces, ticks, levels the area | | `-` | **Oil Spray**: lay down fuel, add a spark |
| `4` | **Lightning**: forks, chains, scorches | | `=` | **Black Hole**: bends light, swallows everything |
| `5` | **Frost**: freezes water, turns lava to stone | | `Q` | **Wind**: hold to blow a gale |
| `6` | **Acid Ball**: splashes corrosive acid | | `R` | **Hurricane**: flings the ground into the sky |
| `7` | **Torrent**: a spray of water | | `G` | **Tornado**: a twister that rips up the land |
| `8` | **Seeds of Life**: grow plants, tame creatures | | `P` | **Portal Wand**: open gates to other planets |

<br>

## Creatures

Zombies, skeletons, slimes, demon eyes, bats, fire imps, lions, tigers, scorpions, snow wolves, yetis, golems, salamanders, the Devourer, dragons, ghosts, mushlings, fish and sharks on Earth, plus star jellies, moon hoppers, void eyes, wisps and cloud sprites up in the sky and out in space. They spawn by biome, depth, altitude, time of day and planet.

Every creature is drawn and animated piece by piece: legs that walk, tails that sway, wings that flap, and eyes that follow you. Each one behaves like what it is. Lions creep up low and pounce, and nap in the midday sun. Tigers lie in wait, then charge. Wolves circle and dart in one at a time, and howl at night. Skeletons keep their distance and shoot. Bats roost on cave ceilings. Fish school and scatter. Sharks circle, then lunge. Zombies and skeletons burn in daylight. Wounded animals run, and nothing walks into fire, off a cliff or into water on purpose. In creative they all leave you alone.

They die the way they're killed. Fire turns them to ash, lightning X-rays their skeleton, frost shatters them, acid melts them into goo, explosions and wind send them tumbling, and black holes spaghettify them. Cast **Seeds of Life** straight at one to make it your pet (up to three).

<br>

## The galaxy

<table>
<tr>
<td width="50%"><img src="web/img/galaxy.jpg" alt="Planet selector"></td>
<td width="50%"><img src="web/img/warp.jpg" alt="Lightspeed warp"></td>
</tr>
</table>

Earth sits at the centre of an endless galaxy of generated planets: dune worlds, ice worlds, lava worlds, jungle and toxic worlds with giant glowing mushrooms, crystal worlds, ocean worlds and barren moons. Each has its own ground, seas, plants, sky, gravity and creatures.

1. **Tune.** Hold the **Portal Wand** and right-click to spin the planet selector. Pick one of the thirty nearest worlds. Earth is always there.
2. **Open.** Shoot a portal structure: stone arches, crystal rings, basalt monoliths and brick temples stand all over every world.
3. **Warp.** Walk in and cross the galaxy at lightspeed. A portal home is waiting when you land.

### Rifts

Cast two **Black Holes** close together and they get caught in each other's pull. They orbit faster and faster, the ground shakes, and they merge in a flash that **tears a rift in the world**. The rift stays open for half an hour and shows a whole galaxy inside, which shifts as you move like a window into another sky. Walk in and you fall through a black hole: past the event horizon, down a twisting tunnel where you stretch like spaghetti, into the singularity, and out of a white hole. You could land anywhere: hundreds of planets past the portal range, or somewhere far across Earth. `/rift` opens one where you're aiming.

Shoot a rift with the **Portal Wand** and it zips shut from both ends, stitched with light, until it snaps closed. But let another **Black Hole** drift into one and the rift cracks, shatters and explodes, and the **void** spreads out from the blast for hundreds of blocks in every direction: ground turns to violet void rock, ash and glowing crystal spires, chunks float in the crater, gravity weakens, and the sky above opens onto starry space. It's permanent.

Careful with explosives: a blast right next to an open portal **shatters** it, and you'll need to open it again. With commands on, `/tp earth` or `/tp <planet name>` warps you straight there.

<br>

## Controls

| Input | Action |
|---|---|
| `A` `D` | Move |
| `W` / `Space` | Jump, wall-jump, hold to fly |
| `S` | Glide |
| `Shift` | Dash |
| `F` | Grappling vine |
| Left mouse | Cast the selected spell |
| Right mouse | Dig (or open the planet selector with the Portal Wand) |
| `E` | Open chests, use altars |
| `B` | Sandbox brush: paint any material |
| `T` / `/` | Chat / commands |
| `Esc` / `F11` | Pause / fullscreen |

<br>

## Commands

Press `T` to chat or `/` for commands. Suggestions pop up as you type: `↑` `↓` pick one and `Tab` completes it. Commands work in creative worlds, and in survival worlds created with commands on.

| Command | |
|---|---|
| `/tp volcano` | Also `portal`, `ruin`, `altar`, `island`, `space`, `caves`, `lava`, `ocean`, `beach`, `jungle`, `desert`, `tundra`, `spawn`, or `/tp <x> <y>` |
| `/tp earth` | Warp to Earth, or to any nearby planet by name |
| `/time set night` | `day`, `noon`, `evening`, `night`, `midnight` or `0`–`1` |
| `/weather storm` | `clear`, `cloudy`, `rain`, `storm`, `fog`, `windy` |
| `/summon dragon 3` | Any creature, any number |
| `/rift` | Tear open a rift to anywhere |
| `/fly` · `/god` | Infinite flight · can't be hurt |
| `/kill` · `/heal` · `/gold 500` | Clear creatures · restore yourself · pocket money |
| `/help` | Everything else |

<br>

## Under the hood

Written in Rust with [macroquad](https://github.com/not-fl3/macroquad), with **no asset files**. Every pixel is simulated or drawn in code, the font is hand-made in code, every sound is synthesised when the game starts, and even the app icon is drawn by a script.

- **The world** is generated chunk by chunk from a seed. Only the area around you is simulated, and anything that has settled sleeps, so busy scenes stay smooth.
- **The simulation** steps at a fixed rate, independent of your display. The game draws at whatever your screen refreshes at, so it's not capped at 60.
- **Lighting** is ray-marched on the GPU every frame, then blurred, tone-mapped and bloomed.

<details>
<summary><b>Project layout</b></summary>

<br>

| File | |
|---|---|
| `world.rs` | Streaming chunk window, sleeping sim chunks, all material rules |
| `worldgen.rs` | Biomes, terrain layers, caves, ruins, portals, sky islands, alien planets |
| `planets.rs` | The procedural galaxy |
| `materials.rs` · `cell.rs` | Material properties, per-cell state |
| `player.rs` | Wizard movement and health |
| `spells.rs` | Spells, projectiles, black holes, tornadoes |
| `mobs.rs` | Creatures, behaviours, spawning, deaths |
| `weather.rs` | Day, night and weather |
| `fx.rs` | Particles and explosions |
| `render.rs` | Sky, lighting shaders, compositing |
| `ui.rs` | Pixel font, HUD, planet selector, chat |
| `audio.rs` | Synthesised sound |
| `saves.rs` | World saves on disk |
| `updater.rs` | Self-updates |
| `game.rs` · `main.rs` | Game state, commands, screens |
| `tools/make_icon.py` | Draws the app icon |
| `web/` | The website at [fw.crooli.com](https://fw.crooli.com) (deployed by Vercel on every push) |

</details>

<details>
<summary><b>Developer flags</b></summary>

<br>

| Flag | |
|---|---|
| `--bench` | Headless benchmark plus material behaviour checks |
| `--autotest 22 <dir>` | Scripted, muted tour that prints frame stats and saves screenshots |
| `--photos <dir>` | HUD-free tour that saves the screenshots used on the website |
| `--update` · `--version` | Update now · print the build's commit |
| `--mute` | Start without sound |

</details>

<br>

## Licence

© 2026 Falling Wizard. **All rights reserved.** The source is public to read, but it isn't open source: see [LICENSE](LICENSE). You're very welcome to install and play the game.

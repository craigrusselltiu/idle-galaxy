# Idle Galaxy

A single-player real-time strategy game. You start on one Terran world in a cluster of about
thirty star systems, build it up, raise troops and ships, trade with the friendly, raid and
take the worlds of the hostile, and win by taking every hostile capital. Colonies keep
working while the game is closed, salvage falls from the sky for whoever is watching, and a
cluster won earns stars that make the next one go faster.

## The cluster

- One seed makes the whole map: the home system and the charted systems within 120 light
  years of it, each with its planets. The home world is always Terran.
- Three factions hold a capital each and the systems around it: Vorn Hegemony and Nyx
  Syndicate are hostile, Aurel Combine is not. Drifters (hostile) hold scattered camps, Free
  Ports (friendly) hold scattered ports. The rest is unclaimed.
- A hostile faction is marked with a red skull wherever it is named, a friendly one with a
  green trade mark. Hostile factions raid you. Friendly ones trade, until you attack one:
  then it turns hostile for good.
- Nine kinds of world: Terran, Ocean, Desert, Frozen, Lava, Toxic, Barren, Gas giant, Ice
  giant. A kind sets how well a world yields each resource, what ground its buildings need,
  and which special building and unit it has.

## Resources

Ore, food and energy, in one bank shared by all your colonies. Storage is limited (Depots
raise it); production stops at the limit. Windfalls (loot, goal rewards, salvage, what was
made while away) are banked whole, over the limit if need be, and nothing more is made
until the bank is back under it. Command gives a small income of everything on any world,
so no start can stall.

## Buildings

One colony a world, one building of each kind, raised a level at a time. A colony builds one
thing at a time. Command's level caps every other building, and a building is not shown at
all until Command is high enough to raise it.

A new building goes wherever on the world you put it: drag its tile onto the globe and let
go. There is no pad and there are no set spots. The ground under it is checked against what
that kind of world needs (the table below) and it must keep clear of its neighbours; the
ring under it is green where it can stand and red where it cannot, and the clouds part
while you carry it. It lands with a bounce and builds where it stands. Upgrades are a click
on the tile. Rivals' buildings, and yours if you click the tile and then the ground, follow
the same rules. The Bastion alone has no ground: it hangs over the Command.

| Building | Command | Does |
|---|---|---|
| Command | | Unlocks buildings and levels, small income |
| Mine, Farm, Reactor | 1 | Ore, food, energy (scaled by the world's yields) |
| Barracks | 1 | Trains troops; its level unlocks them |
| Depot | 2 | Storage, and with it room for more while you are away |
| Market | 2 | Opens trade routes; its level raises what a run brings |
| Shipyard | 2 | Builds ships; its level unlocks them |
| Turret | 2 | Shoots troops |
| Battery | 3 | Shoots ships |
| Shield | 3 | Soaks damage before anything else, recharges |
| Arc Tower | 3 | Zaps every squad of a landing party at once |
| Special | 3 | One per kind of world, below |
| Bastion | 4 | Orbital gun platform |
| Railgun | 4 | Cracks armor on the ground and big ships in orbit |
| Frost Tower | 4 | Weakens the attackers' fire |
| Repair Bay | 4 | Mends the garrison and the towers during a fight |

| World | Builds on | Special | Gives | Unit |
|---|---|---|---|---|
| Terran | Dry land | Academy | Troops train 40% faster | Ranger |
| Ocean | Open water | Tidal Works | +60% food | Leviathan |
| Desert | Firm ground | Sun Spire | +80% energy | Strider |
| Frozen | The ice sheet | Cryo Vault | +4000 storage | Frost Guard |
| Lava | Solid crust | Deep Forge | +60% ore | Titan |
| Toxic | Anywhere | Brood Vat | +50% food | Reaver |
| Barren | Level ground | Mass Driver | Ships build 40% faster | Sentinel |
| Gas giant | Anywhere | Sky Harbor | +70% energy | Stormwing |
| Ice giant | Anywhere | Phase Lab | Fleets fly 50% faster | Phantom |

A building that makes a resource the world does not yield is not offered there.

## Units

A unit is not shown until its Barracks or Shipyard level (and, for a world's own unit, its
special building) is there. Each has health, damage and a class it does extra damage to.
Barracks and Shipyard each keep a queue.

| Troop | Does | Ship | Does |
|---|---|---|---|
| Trooper | Cheap and steady | Dart | Fighter |
| Lancer | Cracks armor | Hauler | Carries 12 troops, trades |
| Medic | Heals troops in battle | Corvette | Hunts fighters |
| Mortar | Hits every squad at once | Bomber | Bombs towers from orbit |
| Sapper | Tears down shields | Carrier | Carries 24, mends ships |
| Walker | Mows down infantry | Jammer | Halves tower fire |
| Breaker | Levels towers | Cruiser | Ship of the line |
| | | Dreadnought | Flagship, carries 40 |
| | | Seeder | Founds a colony |

Plus each world's own unit: Ranger (turrets can't reach it), Leviathan (walking fortress),
Strider (hauls triple loot), Frost Guard (draws enemy fire), Titan (siege mech), Reaver
(cheap swarm), Sentinel (drone, needs no food), Stormwing (fast heavy bomber), Phantom
(unseen at first).

## Fleets and battles

- A fleet needs at least one ship, and room aboard for its troops. Missions: Raid (win,
  load up and come home), Invade (win and keep the world), Colonize, Trade, Reinforce (move
  units to a world of yours).
- Colonize: a Seeder founds a colony on an unclaimed world. Its Command sets down on good
  ground and the rest is yours to place.
- Trade: cargo ships from a world with a Market fly to a friendly world, load goods and come
  home, then go again until recalled. A longer run and a higher Market bring more. Troops
  stay home.
- A battle is fought in orbit first (ships, Batteries, Bastion, Railgun, Shield), then on
  the ground (troops, Turrets, Arc Towers, Railgun). Bombers also hit ground defenses from
  orbit. The attacker can retreat.
- A raid carries off three quarters of the stock, as much as the fleet has cargo space for.
  An invasion that wins takes the colony, its buildings and all its stock. Defenses knocked
  out in a fight take time to repair, and a defender who wins salvages part of the wreckage.
- Hostile factions raid you, more heavily as time passes and as your defenses grow. A
  warning comes when a raid launches.

## Goals and tutorial

Fifteen goals in order, each paying resources, from "Build a Mine" through the first raid,
the first trade run and the second world to "Take every hostile capital", which wins the
game. You can carry on after, or leave for a new cluster with your stars.

The first eleven goals are the tutorial. A new game opens with a welcome card (Show me how,
or Skip). While the tutorial runs, a pulsing marker and one short line under the goal point
at the control to use next. Skip turns the markers off; the goals stay.

## Away

While the game is closed (or its browser tab hidden) for a minute or more, your colonies go
on building and training and make resources at half pace, for up to a day. What they make
is put by, up to ten times what your stores hold of each resource, so Depots make room for
more. On return a card shows how long you were away and what was made; Collect banks it.
Fleets, battles, raiders, salvage and surges wait for you. The game saves itself.

## Salvage

Every minute or three, while you are looking at a world of yours, salvage comes down near
where you are looking: a capsule under a pillar of light, with a ring that runs down over 45
seconds. A click opens it; left alone it is gone. It holds one of:

- Goods (most often): one to two minutes of everything you make.
- A surge: all you make is doubled for a minute. The bank shows `x2` and the time left.
- A rush: whatever that colony was building is finished at once.

## Stars

A cluster earns stars: two for each capital taken, one for every three worlds held beyond
the first. New cluster (top right, click twice, or on the victory card) leaves for a new
cluster with every star you carry and have won. Each star adds 25% to all you make and 15%
to your rivals' garrisons. The stars you carry, and those won here, show beside the bank
once there are any. There is no tutorial in a cluster started with stars.

## View

- Four scales, one wheel: galaxy, cluster map, star system, planet. Zooming past the end of
  one scale carries on into the next. Systems are drawn as orreries (planets large and close
  to their star) so a whole system reads at a glance.
- Planets are painted toys: a few flat colours in clean bands (deep sea, shallows, foam,
  sand, grass, forest, meadow, rock, snow), rounded coasts, round white clouds that cast
  shadow, one soft shine on the sea, a dusk-blue night side and town lights on a settled
  world. Deserts are stepped sand and terracotta, frozen worlds blue-cracked ice, lava
  worlds a chocolate crust split by orange rivers, barren worlds grey with ringed craters,
  toxic worlds lime blotted with purple, and giants candy-striped with banded rings.
- A colony is its buildings, each on its own round plot wherever on the globe it was put,
  the garrison mustered round the Barracks and ships circling over the Command. A colony
  with a Shield has a faint bubble over every building; one without has none. Buildings are
  small against their world: a plot is about a thirtieth of the globe across. Zooming in
  lands at the Command; a click on the ground turns the camera to land there instead. From
  far off there is only the world and its owner's colour on the orbit.
- Coming down to a colony, the clouds part, the camera swings toward the horizon and the
  world's own sky fills the view behind the buildings: its colour by day, paler at the
  horizon, red at dusk, and stars at night or where there is no air. The picture's focus
  narrows to a band across the middle (tilt-shift), so the colony looks like a model.
- A colony looks like a toy village. Each building stands on a turf terrace walled in stone
  with small lamps in its owner's colour; Command is a round keep under a tiled witch-hat
  roof, the Mine a timber headframe beside a cottage, the Farm a glass garden with a
  windmill, the Reactor a copper kiln, the Depot a red barn, the Market stalls round a
  landing green, the Barracks a lodge with tents and a campfire. Roofs are tiled in the
  owner's colour. Models have working parts (turning sails, clock hands, winding wheels,
  sweeping cranes and guns), glass, and lights that glow, blink and run, brighter at dusk.
  Surfaces are plain colour, like painted toys: nothing is textured, metal has a soft shine,
  and a tiled roof shows only its courses. What the camera looks at casts real shadows from
  its sun, and bright lights bloom.
- A working colony shows it: smoke from chimneys, embers off fires, glints over Mines, Farms
  and Reactors, and something adrift in the air that suits the world (petals by day and
  fireflies by night on a Terran world, spray, dust, snow, embers, spores). A building
  finished, salvage opened, a goal met or a world taken is marked with confetti, hearts and
  fireworks. Stars twinkle and now and then one falls.
- Battles are staged where they happen: drop pods, beams, blasts, lightning from Arc Towers,
  falling units and buildings, camera shake.
- The cluster map marks each system with its holder's colour and its skull or trade mark,
  capitals with a star, battles with a pulse, fleets in flight with their time to arrive,
  and range rings round home.

## Interface

Only what can be used now is shown. Top left: where you are (click to go back up), the
worlds of the system in view, the current goal. Top centre: the bank; income is in each
figure's tip. Top right: home, map, new game, fullscreen, sound. Left: your worlds (when you
have more than one), fleets that concern you, and on the map who holds how much. Right: the
world in view, with Trade, Raid, Invade, Colonize or Reinforce as they apply. Bottom: the
command deck (Build, and Troops and Ships once there is a Barracks and a Shipyard) or the
fleet planner. Battles of yours show under the bank with Retreat.

Panels are rounded, the colour of cocoa, with a shadow under each and stitching inside the
larger ones. Buttons are keys that rise under the pointer and sink when pressed. Text is in
one round face (Fredoka), written in ordinary case. Icons are solid, rounded pictures in
shades of one colour, each with a shadow under it. Sparkles follow a building being carried
and loot on its way to the bank, and burst where something is built, queued or collected.

| Input | Action |
|---|---|
| Left drag | Orbit |
| Wheel | Zoom, through every scale |
| Click | Go to a system, world or fleet target; on the world in focus, look at that spot; open salvage |
| Drag a building tile | Carry a new building onto the world; let go to build it there |
| Click a tile | Upgrade, pick a new building up (click the ground to set it down), or queue one unit (`Shift`: five) |
| Right click | Put a carried building back |
| Right click a unit tile | Take one off the queue |
| `1` `2` `3` | Build, Troops, Ships |
| `H` | Home |
| `Tab` | Next world of yours |
| `M` | Cluster map |
| `Esc` | Put a carried building back or close the planner, else back out a level |
| `P` | Photo mode |
| `F11` | Fullscreen |

## Saving

One game, saved on change and every ten seconds: `%APPDATA%\IdleGalaxy\save.json` on the
desktop, `localStorage` (`idle-galaxy.save.json`) in a browser. New cluster (top right,
click twice) starts over in a new cluster and keeps your stars.

## Environment

| Variable | Effect |
|---|---|
| `GALAXY_DATA` | Folder for the save instead of `%APPDATA%\IdleGalaxy` |
| `GALAXY_SEED` | Seed for a new game |
| `GALAXY_FRESH` | Ignore the save and start a new game |
| `GALAXY_MUTE` | No sound |
| `GALAXY_STAGE`, `GALAXY_GOTO`, `GALAXY_CAM`, `GALAXY_PHOTO`, `GALAXY_GALLERY`, `GALAXY_AWAY`, `GALAXY_SALVAGE`, `GALAXY_SURGE`, `GALAXY_STARS` | Set a scene up for captures (`src/lib.rs`) |

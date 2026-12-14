# Idle Galaxy

A single-player real-time strategy game. You start on one Terran world in a cluster of about
thirty star systems, build it up, raise troops and ships, raid and take the worlds around you,
and win by taking the three rival capitals. Colonies keep producing while the game is closed.

## The cluster

- One seed makes the whole map: the home system and the charted systems within 120 light
  years of it, each with its planets. The home world is always Terran.
- Three factions (Vorn Hegemony, Aurel Combine, Nyx Syndicate) hold a capital each and the
  systems around it. Drifters hold scattered camps. The rest is unclaimed.
- Nine kinds of world: Terran, Ocean, Desert, Frozen, Lava, Toxic, Barren, Gas giant, Ice
  giant. A kind sets how well a world yields each resource and which special building and
  unit it has.

## Resources

Ore, biomass, helium-3 and energy, in one bank shared by all your colonies. Storage is
limited (Depots raise it); production stops at the limit. Command gives a small income of
everything on any world, so no start can stall.

## Buildings

One colony a world, one building of each kind, raised a level at a time. A colony builds one
thing at a time. Command's level caps every other building.

| Building | Does |
|---|---|
| Command | Raises every level cap, small income |
| Mine, Biodome, Skimmer, Reactor | Ore, biomass, helium-3, energy (scaled by the world's yields) |
| Depot | Storage |
| Barracks | Trains troops; its level unlocks them |
| Shipyard | Builds ships; its level unlocks them |
| Turret | Fires on troops |
| Battery | Fires on ships |
| Shield | Soaks damage before anything else, recharges |
| Bastion | Orbital gun platform |
| Special | One per kind of world, below |

| World | Special | Gives | Unit |
|---|---|---|---|
| Terran | Academy | Troops train 40% faster | Ranger |
| Ocean | Tidal Works | +60% biomass | Leviathan |
| Desert | Sun Spire | +80% energy | Strider |
| Frozen | Cryo Vault | +4000 storage | Frost Guard |
| Lava | Deep Forge | +60% ore | Titan |
| Toxic | Brood Vat | +40% biomass, +30% helium | Reaver |
| Barren | Mass Driver | Ships build 40% faster | Sentinel |
| Gas giant | Sky Harbor | +70% helium | Stormwing |
| Ice giant | Phase Lab | Fleets fly 50% faster | Phantom |

Gas and ice giants have no Mine or Biodome; Lava and Barren worlds have no Biodome.

## Units

Troops: Trooper, Lancer (cracks armor), Walker (mows down infantry), Breaker (levels
defenses), plus the world units above. Ships: Dart (fighter), Hauler (carries 12 troops),
Corvette (fighter killer), Bomber (hits defenses from orbit), Cruiser, Dreadnought (carries
40), Seeder (founds a colony), plus Stormwing and Phantom. Each unit has health, damage and
a class it does extra damage to. Barracks and Shipyard each keep a queue.

## Fleets and battles

- A fleet needs at least one ship, and room aboard for its troops. Missions: Raid (win,
  load up and come home), Invade (win and keep the world), Colonize (a Seeder founds a
  colony on an unclaimed world), Reinforce (move units to a world of yours).
- A battle is fought in orbit first (ships, Batteries, Bastion, Shield), then on the ground
  (troops, Turrets). Bombers also hit ground defenses from orbit. The attacker can retreat.
- A raid carries off three quarters of the stock, as much as the fleet has cargo space for.
  An invasion that wins takes the colony, its buildings and all its stock. Defenses knocked
  out in a fight take time to repair, and a defender who wins salvages part of the wreckage.
- Rivals raid you, more heavily as time passes and as your defenses grow. A warning comes
  when a raid launches.

## Goals

Fourteen goals in order, each paying resources, from "Raise a Mine" through the first raid
and second world to "Take all three capitals", which wins the game. You can carry on after.

## Away

On return the game credits production (up to storage) and finishes building and training for
the time away. Fleets, battles and raiders wait for you. The game saves itself.

## View

- Four scales, one wheel: galaxy, cluster map, star system, planet. Zooming past the end of
  one scale carries on into the next. Systems are drawn as orreries (planets large and close
  to their star) so a whole system reads at a glance.
- Zooming into a planet lands on its colony: the pad, every building at its level, the
  garrison on parade, ships in orbit, the shield dome. Detail falls away with distance:
  buildings, then the pad, then nothing but the world and its owner's colour on the orbit.
- Battles are staged where they happen: drop pods, beams, blasts, falling units and
  buildings, camera shake.
- The cluster map marks each system with its holder's colour, capitals with a star, battles
  with a pulse, fleets in flight with their time to arrive, and range rings round home.

## Interface

Top left: where you are (click to go back up), the worlds of the system in view, the current
goal. Top centre: the bank and income. Top right: home, map, new game, fullscreen, sound.
Left: your worlds, fleets that concern you, and on the map who holds how much. Right: the
world in view, with Raid, Invade, Colonize or Reinforce. Bottom: the command deck (Build,
Troops, Ships) or the fleet planner. Battles of yours show under the bank with Retreat.

| Input | Action |
|---|---|
| Left drag | Orbit |
| Wheel | Zoom, through every scale |
| Click | Go to a system, world or fleet target |
| Click a tile | Build, or queue one unit (`Shift`: five) |
| Right click a unit tile | Take one off the queue |
| `1` `2` `3` | Build, Troops, Ships |
| `H` | Home |
| `Tab` | Next world of yours |
| `M` | Cluster map |
| `Esc` | Close the planner, else back out a level |
| `P` | Photo mode |
| `F11` | Fullscreen |

## Saving

One game, saved on change and every ten seconds: `%APPDATA%\IdleGalaxy\save.json` on the
desktop, `localStorage` (`idle-galaxy.save.json`) in a browser. New Game (top right, click
twice) starts over in a new cluster.

## Environment

| Variable | Effect |
|---|---|
| `GALAXY_DATA` | Folder for the save instead of `%APPDATA%\IdleGalaxy` |
| `GALAXY_SEED` | Seed for a new game |
| `GALAXY_FRESH` | Ignore the save and start a new game |
| `GALAXY_MUTE` | No sound |
| `GALAXY_STAGE`, `GALAXY_GOTO`, `GALAXY_CAM`, `GALAXY_PHOTO` | Set a scene up for captures (`src/lib.rs`) |

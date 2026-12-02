# Component Reference

[Home](../../index.md) › Component Reference

All of Hydro's components, by category. The basic components are described here; each behavior has its own reference page.

## General

### Transform

Every object has one, and cannot lose it.

| Setting | Meaning |
| --- | --- |
| Position | Position of the object in meters, relative to its parent |
| Rotation | Angles in degrees around X, Y and Z |
| Scale | Size, in multiples of the original size |

**Actions**, which any object can be asked through a [link](../gameplay/links.md):

- **Deactivate** hides the object and everything under it, and lets things pass through them: an open door, a bridge that breaks. They stay in the scene.
- **Activate** shows them again and makes them solid. What the scene itself made inactive under the object stays inactive.

The behaviors of a deactivated object are not stopped: a Timer keeps counting.

## Rendering

### Mesh Renderer

Makes the object visible.

| Setting | Meaning |
| --- | --- |
| Mesh | A simple shape (Cube, Sphere, Plane, Capsule, Cylinder) or a 3D model from the project |
| Color | The color of a simple shape. Grayed out for a model, which keeps its own materials |

### Camera

The point of view from which the game is drawn. The game does not start without an active camera.

| Setting | Meaning |
| --- | --- |
| Field of View | Vertical view angle, in degrees (45 by default) |
| Near, Far | Distances, in meters, between which objects are drawn |

### Directional Light

A light that comes from one direction, like the sun. Rotate it to change the time of day.

| Setting | Meaning |
| --- | --- |
| Color | The color of the light |
| Illuminance | Its strength, in lux (10,000: an overcast day; 100,000: full sun) |
| Shadows | Objects cast shadows |

## Physics

### Collider

The solid shape of the object: what other objects touch.

| Setting | Meaning |
| --- | --- |
| Shape | Box (Size), Sphere (Radius) or Capsule (Radius, Height), in meters |
| Sensor | The volume blocks nothing: it only detects what enters it |
| Layer | Default, Player or Enemy: the kind of thing it is. Zones, checkpoints and collectible objects can react to one kind only |

An object with a Collider and no Rigid Body is solid scenery that does not move: a wall, a floor.

### Rigid Body

Lets physics move the object. Requires a Collider.

| Body Type | Meaning |
| --- | --- |
| Dynamic | Falls, rolls, gets pushed |
| Static | Never moves |
| Kinematic | Moves only when you move it; pushes dynamic objects |

## Movement

| Component | Role |
| --- | --- |
| [First Person Controller](../../behaviors/first-person-controller.md) | A complete first-person character, set up by the Modern preset |
| [Character Motor](../../behaviors/character-motor.md) | Moves a character: ground, slopes, steps, walls, jump |
| [Player Input](../../behaviors/player-input.md) | The player's keyboard drives the Character Motor |
| [Follow Target](../../behaviors/follow-target.md) | Makes a character walk toward a target or toward the player |
| [Aim Controller](../../behaviors/aim-controller.md) | Turns the object toward where it aims |

## Camera

| Component | Role |
| --- | --- |
| [First Person Camera](../../behaviors/first-person-camera.md) | The camera at a target's eyes, turned with the mouse |
| [Third Person Camera](../../behaviors/third-person-camera.md) | The camera orbiting behind a target |
| [Top Down Camera](../../behaviors/top-down-camera.md) | The camera above a target |

## Combat

| Component | Role |
| --- | --- |
| [Health](../../behaviors/health.md) | Health points; the object dies once it reaches zero |
| [Weapon](../../behaviors/weapon.md) | An instant straight-line shot, with fire rate and magazine |
| [Contact Damage](../../behaviors/contact-damage.md) | A volume that hurts whatever stays in it: spikes, lava |
| [Death Action](../../behaviors/death-action.md) | What happens on death: disabled, destroyed or respawned |

## Gameplay

| Component | Role |
| --- | --- |
| [Score](../../behaviors/score.md) | A whole number that counts: points, coins |
| [Collectible](../../behaviors/collectible.md) | An object picked up by touching it |
| [Timer](../../behaviors/timer.md) | Counts time and announces when it ends |
| [Interactable](../../behaviors/interactable.md) | An object the player uses with E |
| [Game Flow](../../behaviors/game-flow.md) | Ends the game and restarts it |

## Interface

| Component | Role |
| --- | --- |
| [UI Text](../../behaviors/ui-text.md) | A text on screen, which can show a game value |
| [Crosshair](../../behaviors/crosshair.md) | The crosshair at the center of the screen |

## World

| Component | Role |
| --- | --- |
| [Kill Zone](../../behaviors/kill-zone.md) | A volume that sends back to the last checkpoint, or kills |
| [Checkpoint](../../behaviors/checkpoint.md) | A respawn point, taken by entering it |
| [Mover](../../behaviors/mover.md) | Moves an object by an offset and back, smoothly: a sliding door, a bridge |
| [Purchasable](../../behaviors/purchasable.md) | Bought with points: a door, a weapon, ammo |
| [Spawner](../../behaviors/spawner.md) | Creates copies of a prefab around its object when asked: enemies, waves |
| [Wave Director](../../behaviors/wave-director.md) | Sends waves of enemies through the Spawners, then announces the victory |
| [Animator](../../behaviors/animator.md) | Plays the animations of a model: idle, walk, run, attack, hit, death |

Links between behaviors are described in [Links: When This Happens, Do That](../gameplay/links.md) and in the [links reference page](../../behaviors/links.md).

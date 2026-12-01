# First Person Controller

Identifiant : `hydro.first_person_controller`, version 1. Catégorie : Movement.

Un personnage en vue subjective complet sur un seul objet : il lit le clavier et la souris, déplace l'objet avec sa propre capsule et pilote la caméra qu'on lui donne. On part d'un preset, puis on règle.

Spécification d'origine : `docs/FPS_CONTROLLER_PRESETS.md`. Cette fiche décrit ce qui est réellement fait.

Il apporte sa capsule, son moteur et ses entrées : il ne peut pas cohabiter avec Collider, Rigid Body, Character Motor, Player Input, Kill Zone ni Checkpoint sur le même objet. Les composants Character Motor, Player Input et First Person Camera existent toujours et marchent comme avant ; ils servent aux personnages qui ne sont pas en vue subjective.

## Presets

Tactical, Modern, Arena, Realistic, Retro, et Custom. Modern est la valeur par défaut. Les cinq presets tournent sur le même contrôleur : ce sont seulement des valeurs.

**Depuis le 2026-12-01, seul Modern peut être choisi.** Tactical, Arena, Realistic et Retro sont listés dans le menu avec la mention « Coming Soon » et grisés ; le moteur refuse aussi la commande qui les choisirait, avec la raison. Leurs valeurs restent dans la table : une scène enregistrée avec l'un d'eux s'ouvre, joue et se modifie comme avant, mais **Reset to** ne peut pas y revenir. Custom reste ce qu'il est : l'état après un changement à la main.

- Choisir un preset écrit toutes ses valeurs en une seule étape d'annulation.
- Changer une de ces valeurs à la main passe le menu sur Custom ; les autres valeurs ne bougent pas.
- Le menu « … » du composant propose **Reset to** suivi du nom du preset de départ.
- Un preset ne touche ni à la caméra choisie, ni à la sensibilité, ni à la limite de regard, ni à la case d'activation.
- Les valeurs des presets sont écrites une seule fois, dans `crates/engine-core/src/first_person.rs`.

Ce sont des points de départ à affiner en jouant, pas des mesures des jeux cités.

## Propriétés

Hors section : **Preset**, et **Camera** (obligatoire : l'objet caméra qui montre ce que voit le personnage).

### Movement

| Propriété | Clé | Tactical | Modern | Arena | Realistic | Retro |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Walk Speed (m/s) | `movement.walkSpeed` | 4,5 | 5 | 8 | 2,5 | 8 |
| Sprint | `movement.sprint` | non | oui | non | oui | oui |
| Sprint Speed (m/s) | `movement.sprintSpeed` | 6,75 | 7,5 | 12 | 5,5 | 12 |
| Crouch | `movement.crouch` | oui | oui | oui | oui | non |
| Crouch Speed (m/s) | `movement.crouchSpeed` | 1,8 | 2 | 3 | 1,2 | 3,2 |
| Strafe Multiplier | `movement.strafeMultiplier` | 1 | 0,9 | 1 | 0,75 | 1 |
| Backward Multiplier | `movement.backwardMultiplier` | 1 | 0,8 | 1 | 0,65 | 1 |
| Ground Acceleration (m/s²) | `movement.groundAcceleration` | 45 | 35 | 80 | 15 | 100 |
| Ground Deceleration (m/s²) | `movement.groundDeceleration` | 60 | 45 | 60 | 20 | 100 |
| Air Acceleration (m/s²) | `movement.airAcceleration` | 5 | 8 | 20 | 1 | 0 |

Une fonction éteinte garde une valeur utilisable, pour le jour où on l'allume : c'est le cas des vitesses de sprint de Tactical et d'Arena et de la vitesse accroupie de Retro. Ces valeurs-là ne viennent pas de la spécification.

### Jump & Gravity

| Propriété | Clé | Tactical | Modern | Arena | Realistic | Retro |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Jump | `jump.enabled` | oui | oui | oui | oui | non |
| Gravity (m/s²) | `jump.gravity` | 22 | 20 | 20 | 9,81 | 20 |
| Jump Velocity (m/s) | `jump.velocity` | 5 | 5,5 | 7 | 3 | 5,5 |
| Max Fall Speed (m/s) | `jump.maxFallSpeed` | 50 | 50 | 60 | 55 | 50 |
| Coyote Time (s) | `jump.coyoteTime` | 0 | 0,08 | 0,1 | 0 | 0 |
| Jump Buffer (s) | `jump.buffer` | 0,05 | 0,1 | 0,15 | 0 | 0 |

**Jump Height** et **Jump Duration** sont affichées en lecture seule : `velocity² / (2 × gravity)` et `2 × velocity / gravity`. Modern : 0,76 m et 0,55 s. La gravité s'applique même quand le saut est éteint.

### Camera

| Propriété | Clé | Tactical | Modern | Arena | Realistic | Retro |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Vertical FOV | `view.fovY` | 60° | 65° | 80° | 60° | 75° |
| FOV Effects | `view.fovEffects` | non | oui | non | oui | non |
| Sprint FOV Boost | `view.sprintFovBoost` | 0° | 8° | 0° | 3° | 0° |
| Camera Height (m) | `view.eyeHeight` | 1,65 | 1,65 | 1,65 | 1,65 | 1,65 |
| Head Bob | `view.headBob` | oui | oui | non | oui | oui |
| Head Bob Amplitude (m) | `view.headBobAmplitude` | 0,01 | 0,025 | 0 | 0,035 | 0,04 |
| Head Bob Frequency (Hz) | `view.headBobFrequency` | 1,8 | 2 | 0 | 1,6 | 2,5 |
| Camera Tilt | `view.tilt` | non | oui | oui | oui | non |
| Tilt Angle | `view.tiltAngle` | 0° | 1,5° | 2° | 0,5° | 0° |
| Landing Dip (m) | `view.landingDip` | 0,02 | 0,05 | 0 | 0,06 | 0 |
| Sensitivity | `sensitivity` | 1 | | | | |
| Pitch Limit | `pitchLimit` | 85° | | | | |

Le FOV est vertical. Pendant le jeu il remplace celui du composant Camera de l'objet caméra. Sensitivity et Pitch Limit ne font pas partie des presets.

### Collision

| Propriété | Clé | Tactical | Modern | Arena | Realistic | Retro |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Player Height (m) | `collision.height` | 1,8 | 1,8 | 1,8 | 1,8 | 1,8 |
| Capsule Radius (m) | `collision.radius` | 0,3 | 0,3 | 0,3 | 0,3 | 0,3 |
| Crouch Height (m) | `collision.crouchHeight` | 1,2 | 1,1 | 1,1 | 1,2 | 1,1 |
| Step Height (m) | `collision.stepHeight` | 0,3 | 0,35 | 0,4 | 0,25 | 0,4 |
| Max Slope Angle | `collision.slopeLimit` | 45° | 45° | 50° | 35° | 45° |

Player Height est la hauteur totale de la capsule, calottes comprises.

### Advanced

| Propriété | Clé | Défaut |
| --- | --- | --- |
| Movement Model | `movement.model` | Arena pour le preset Arena, Standard pour les autres |
| Air Speed Limit (m/s) | `movement.airSpeedLimit` | deux fois Walk Speed ; ne sert qu'au modèle Arena |
| Auto Bunny Hop | `jump.autoBunnyHop` | oui pour Arena |

## Dans le jeu

**Touches.** W A S D ou les flèches, Espace pour sauter, Maj pour sprinter, C ou Contrôle pour s'accroupir. Elles sont lues par position physique : Z Q S D sur un clavier français.

**Vitesses.** La direction demandée est ramenée à une longueur de 1, puis sa part latérale et sa part arrière sont multipliées. Elle n'est pas rallongée ensuite : une diagonale n'est jamais plus rapide que la marche avant.

**Modèle Standard.** La vitesse va vers la vitesse demandée : à l'accélération au sol quand elle augmente, à la décélération quand elle diminue ou s'inverse, à l'accélération aérienne en l'air. Avec 0 en l'air (Retro), la vitesse horizontale est conservée telle quelle jusqu'au sol.

**Modèle Arena.** Au sol, le frottement retire ce qui ne va pas dans la direction demandée, puis de la vitesse est ajoutée le long de cette direction. En l'air rien ne ralentit le personnage, et de la vitesse n'est ajoutée que pour la part de la direction demandée qu'il n'a pas déjà : tourner en se déplaçant de côté fait gagner de la vitesse, jusqu'à Air Speed Limit. Une vitesse déjà au-dessus de la limite est gardée. Le pas d'un saut compte comme « en l'air » : un bunny hop ne perd pas de vitesse à l'atterrissage.

**Saut.** Un appui est gardé jusqu'à ce qu'un pas de simulation l'ait regardé, puis pendant la durée du buffer, et il ne sert qu'une fois. Le coyote time ne sert pas après un saut : pas de double saut. Avec Auto Bunny Hop, garder Espace enfoncé ressaute à chaque atterrissage.

**Gravité.** Appliquée une fois par pas. La hauteur parcourue pendant un pas est la moyenne de la vitesse avant et après : avec une gravité constante c'est exact, donc un saut monte à la hauteur théorique quel que soit le pas. Écart mesuré à 60 Hz : moins de 1 cm sur la hauteur, au plus deux pas (0,033 s) sur la durée, parce que le sol est vu un pas après avoir été touché.

**Accroupi.** La capsule devient plus basse et ses pieds restent où ils sont : l'objet ne bouge pas. Pour se relever il faut de la place au-dessus de la tête ; sinon le personnage reste accroupi et se relève de lui-même dès qu'il y en a. Les yeux descendent d'autant que la tête.

**Effets caméra.** Élargissement du champ en sprint, balancement de la marche, inclinaison en déplacement latéral, creux à l'atterrissage. Ils sont seulement dessinés : la capsule ne bouge jamais avec eux, et avec les mêmes touches le personnage finit exactement au même endroit, effets allumés ou éteints.

**Cadence.** La simulation tourne à 60 Hz quel que soit l'écran. Vitesses, hauteur et durée de saut sont les mêmes à 30, 60, 120 et 144 images par seconde.

Pendant Play, l'inspecteur affiche « On Ground », la vitesse réellement atteinte et « Crouched ».

## Ce qui n'est pas fait

- **Stamina, Slide, Fall Damage.** Aucun des trois n'existe. La spécification les prévoit comme comportements séparés.
- **Mouse Smoothing.** « Non » pour tous les presets dans la spécification : pas de réglage.
- **Physics Tick Rate.** 60 Hz pour tout le moteur. Ce n'est pas un réglage du composant.
- **Prefabs.** Le moteur n'en a pas encore.
- **Manette, touches réglables.** Clavier et souris seulement, table des touches fixe.
- **Migration.** Aucune : un projet existant garde son Character Motor, qui marche comme avant.
- Le maillage du corps ne rétrécit pas quand le personnage s'accroupit ; en vue subjective cela ne se voit que dans son ombre.

## Choix faits là où la spécification ne tranche pas

- **Step Height de Modern :** 0,35 m, comme dans le tableau de la spécification.
- **Hauteur des yeux accroupi :** elle baisse de la différence entre Player Height et Crouch Height.
- **Air Speed Limit d'Arena :** 16 m/s, deux fois la vitesse de marche. La spécification demande une limite sans la chiffrer.
- **Frottement d'Arena :** la décélération au sol sert de frottement, en m/s², et ne s'oppose pas à l'accélération dans la direction demandée. Sinon 80 m/s² d'accélération contre 60 de frottement n'en laisseraient que 20.
- **Coyote Time et Jump Buffer** sont en secondes, comme tout le moteur, et non en millisecondes.
- **Creux d'atterrissage :** entier pour une chute à la vitesse d'un saut, proportionnel en dessous, joué en 0,25 s.

## Limites

- Placez l'objet à l'échelle 1 et mettez le maillage sur un objet enfant.
- L'origine de l'objet est le centre de la capsule debout, pas ses pieds.
- La limite des marches n'est pas nette : entre la hauteur réglée et environ 10 cm de plus, le bas arrondi de la capsule peut encore passer.
- Un fichier de scène écrit à la main avec seulement `"preset": "arena"` ne reçoit pas les valeurs d'Arena : ce sont les valeurs écrites qui comptent. Le menu de l'inspecteur, lui, les écrit toutes.
- Aucune action ni événement déclaré.

## Tests

`crates/engine-runtime/src/behaviors/controller_tests.rs` joue chaque preset dans un vrai monde physique, par des messages clavier : vitesses de marche, de sprint et accroupi, multiplicateurs et diagonale, accélérations, hauteur et durée de saut, saut éteint, coyote time, buffer, appui entre deux pas à 30, 60, 120 et 144 images par seconde, bunny hop, élan d'Arena, vitesse de chute maximale, accroupi sous un plafond bas, marches, pentes, plafond, caméra et effets. `motor.rs` teste les deux modèles de mouvement à part. Les presets, l'annulation et le passage à Custom sont testés dans `engine-core` et, par la vraie bibliothèque, dans les tests Swift.

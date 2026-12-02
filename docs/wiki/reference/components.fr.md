# Référence des composants

[Accueil](../../index.md) › Référence des composants

Tous les composants de Hydro, par catégorie. Les composants de base sont décrits ici ; chaque comportement a sa fiche détaillée.

## General

### Transform

Tout objet en a un, et ne peut pas le perdre.

| Réglage | Sens |
| --- | --- |
| Position | Place de l'objet en mètres, par rapport à son parent |
| Rotation | Angles en degrés autour de X, Y et Z |
| Scale | Taille, en multiples de la taille de départ |

**Actions**, qu'on peut demander à n'importe quel objet par une [liaison](../gameplay/links.md) :

- **Deactivate** cache l'objet et tout ce qui est rangé dessous, et laisse tout passer au travers : une porte ouverte, un pont qui s'effondre. Ils restent dans la scène.
- **Activate** les montre à nouveau et les rend solides. Ce que la scène elle-même a rendu inactif sous l'objet reste inactif.

Les comportements d'un objet désactivé ne s'arrêtent pas : un Timer continue de compter.

## Rendering

### Mesh Renderer

Rend l'objet visible.

| Réglage | Sens |
| --- | --- |
| Mesh | Une forme simple (Cube, Sphere, Plane, Capsule, Cylinder) ou un modèle 3D du projet |
| Color | La couleur d'une forme simple. Grisé pour un modèle, qui garde ses matières |

### Camera

Le point de vue d'où le jeu est dessiné. Le jeu ne démarre pas sans une caméra active.

| Réglage | Sens |
| --- | --- |
| Field of View | Angle de vue vertical, en degrés (45 par défaut) |
| Near, Far | Distances, en mètres, entre lesquelles les objets sont dessinés |

### Directional Light

Une lumière venue d'une direction, comme le soleil. On la tourne pour changer l'heure.

| Réglage | Sens |
| --- | --- |
| Color | La couleur de la lumière |
| Illuminance | Sa force, en lux (10 000 : un jour couvert ; 100 000 : plein soleil) |
| Shadows | Les objets projettent des ombres |

## Physics

### Collider

La forme solide de l'objet : ce que les autres touchent.

| Réglage | Sens |
| --- | --- |
| Shape | Box (Size), Sphere (Radius) ou Capsule (Radius, Height), en mètres |
| Sensor | Le volume ne bloque rien : il détecte seulement ce qui y entre |
| Layer | Default, Player ou Enemy : le genre de chose que c'est. Les zones, checkpoints et objets à ramasser peuvent ne réagir qu'à un genre |

Un objet avec un Collider et sans Rigid Body est un décor solide qui ne bouge pas : un mur, un sol.

### Rigid Body

Laisse la physique déplacer l'objet. Demande un Collider.

| Body Type | Sens |
| --- | --- |
| Dynamic | Tombe, roule, se fait pousser |
| Static | Ne bouge jamais |
| Kinematic | Ne bouge que si on le déplace ; pousse les objets dynamiques |

## Movement

| Composant | Rôle |
| --- | --- |
| [First Person Controller](../../behaviors/first-person-controller.md) | Un personnage complet en vue subjective, réglé par le preset Modern |
| [Character Motor](../../behaviors/character-motor.md) | Déplace un personnage : sol, pentes, marches, murs, saut |
| [Player Input](../../behaviors/player-input.md) | Le clavier du joueur pilote le Character Motor |
| [Follow Target](../../behaviors/follow-target.md) | Fait marcher un personnage vers une cible ou vers le joueur |
| [Aim Controller](../../behaviors/aim-controller.md) | Tourne l'objet vers où il vise |

## Camera

| Composant | Rôle |
| --- | --- |
| [First Person Camera](../../behaviors/first-person-camera.md) | La caméra aux yeux d'une cible, tournée à la souris |
| [Third Person Camera](../../behaviors/third-person-camera.md) | La caméra en orbite derrière une cible |
| [Top Down Camera](../../behaviors/top-down-camera.md) | La caméra au-dessus d'une cible |

## Combat

| Composant | Rôle |
| --- | --- |
| [Health](../../behaviors/health.md) | Des points de vie ; l'objet meurt une fois à zéro |
| [Weapon](../../behaviors/weapon.md) | Un tir instantané en ligne droite, avec cadence et chargeur |
| [Contact Damage](../../behaviors/contact-damage.md) | Un volume qui blesse ce qui y reste : pics, lave |
| [Death Action](../../behaviors/death-action.md) | Ce qui arrive à la mort : désactivé, détruit ou réapparu |

## Gameplay

| Composant | Rôle |
| --- | --- |
| [Score](../../behaviors/score.md) | Un nombre entier qui compte : points, pièces |
| [Collectible](../../behaviors/collectible.md) | Un objet ramassé en le touchant |
| [Timer](../../behaviors/timer.md) | Compte le temps et annonce sa fin |
| [Interactable](../../behaviors/interactable.md) | Un objet que le joueur utilise avec E |
| [Game Flow](../../behaviors/game-flow.md) | Termine la partie et la relance |

## Interface

| Composant | Rôle |
| --- | --- |
| [UI Text](../../behaviors/ui-text.md) | Un texte à l'écran, qui peut montrer une valeur du jeu |
| [Crosshair](../../behaviors/crosshair.md) | Le viseur au centre de l'écran |

## World

| Composant | Rôle |
| --- | --- |
| [Kill Zone](../../behaviors/kill-zone.md) | Un volume qui renvoie au dernier checkpoint, ou qui tue |
| [Checkpoint](../../behaviors/checkpoint.md) | Un point de réapparition, pris en y entrant |
| [Mover](../../behaviors/mover.md) | Déplace un objet et le ramène, en douceur : une porte qui coulisse, un pont |
| [Purchasable](../../behaviors/purchasable.md) | S'achète avec des points : une porte, une arme, des munitions |
| [Spawner](../../behaviors/spawner.md) | Crée des copies d'un prefab autour de son objet quand on le lui demande : ennemis, vagues |
| [Wave Director](../../behaviors/wave-director.md) | Envoie des vagues d'ennemis par les Spawners, puis annonce la victoire |
| [Animator](../../behaviors/animator.md) | Joue les animations d'un modèle : repos, marche, course, attaque, coup reçu, mort |

Les liaisons entre comportements sont décrites dans [Les liaisons](../gameplay/links.md) et dans la [fiche technique des liaisons](../../behaviors/links.md).

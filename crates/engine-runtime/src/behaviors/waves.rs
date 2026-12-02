//! Wave Director: sends waves of enemies through the active Spawners of the
//! scene, each bigger than the last, with a break between them, then
//! announces the victory.
//!
//! It only counts the enemies it asked for: a copy a link made a Spawner
//! create is not part of a wave. An enemy leaves its wave when it dies
//! (its Health, or the Health of one of its parents, reaches zero) or when
//! it is gone from the game.

use std::collections::BTreeMap;

use bevy::prelude::*;
use engine_core::components::{ComponentData as _, WaveDirectorData};

use super::bindings::{ActionRequest, BehaviorEvent};
use super::gameplay::is_hidden;
use super::health::Died;
use super::spawner::{Spawned, Spawner};

/// Where the director is.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Phase {
    /// Waiting for its Start action.
    Idle,
    /// Counting down to the next wave.
    Waiting { left: f32 },
    /// A wave is running.
    Wave,
    /// The last wave was cleared.
    Victory,
}

/// Runtime state of the `WaveDirector` component.
#[derive(Component, Debug, Clone, PartialEq)]
pub struct WaveDirector {
    data: WaveDirectorData,
    phase: Phase,
    /// The current wave, from 1; 0 before the first.
    wave: u32,
    /// Enemies of this wave not asked for yet.
    to_spawn: u32,
    /// Enemies asked of each spawner and not created yet.
    awaiting: BTreeMap<Entity, u32>,
    /// Roots of the enemies of this wave that are in the game.
    alive: Vec<Entity>,
    /// Seconds until the next enemy may be asked for.
    clock: f32,
    /// The spawner asked last, to take turns.
    turn: usize,
    /// Said once that there is no spawner to use.
    warned: bool,
}

impl WaveDirector {
    pub fn new(data: &WaveDirectorData) -> Self {
        Self {
            data: *data,
            phase: if data.auto_start {
                Phase::Waiting {
                    left: data.start_delay,
                }
            } else {
                Phase::Idle
            },
            wave: 0,
            to_spawn: 0,
            awaiting: BTreeMap::new(),
            alive: Vec::new(),
            clock: 0.0,
            turn: 0,
            warned: false,
        }
    }

    /// The current wave, from 1; 0 before the first.
    pub fn wave(&self) -> u32 {
        self.wave
    }

    /// Enemies of the wave in the game, or asked for and about to be.
    pub fn alive(&self) -> u32 {
        self.alive.len() as u32 + self.awaiting.values().sum::<u32>()
    }

    /// Enemies of the wave not dead yet, created or not.
    pub fn remaining(&self) -> u32 {
        if self.phase == Phase::Wave {
            self.to_spawn + self.alive()
        } else {
            0
        }
    }

    /// Seconds until the next wave, while waiting for it.
    pub fn next_wave_in(&self) -> Option<f32> {
        match self.phase {
            Phase::Waiting { left } => Some(left.max(0.0)),
            _ => None,
        }
    }

    pub fn is_won(&self) -> bool {
        self.phase == Phase::Victory
    }

    /// Enemies of wave `wave`.
    fn quota(&self, wave: u32) -> u32 {
        self.data
            .first_wave
            .saturating_add(self.data.per_wave.saturating_mul(wave.saturating_sub(1)))
    }
}

pub struct WavesPlugin;

impl Plugin for WavesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedUpdate,
            (run_director_actions, follow_enemies, run_waves)
                .chain()
                .before(super::spawner::SpawnerSet),
        );
    }
}

fn run_director_actions(
    mut requests: MessageReader<ActionRequest>,
    mut directors: Query<&mut WaveDirector>,
) {
    for request in requests.read() {
        if request.component != WaveDirectorData::NAME || request.action != "start" {
            continue;
        }
        if let Ok(mut director) = directors.get_mut(request.target)
            && director.phase == Phase::Idle
        {
            director.phase = Phase::Waiting {
                left: director.data.start_delay,
            };
        }
    }
}

/// Takes in the enemies just created, and lets go of the dead and the gone.
fn follow_enemies(
    mut spawned: MessageReader<Spawned>,
    mut died: MessageReader<Died>,
    mut directors: Query<(Entity, &mut WaveDirector)>,
    parents: Query<&ChildOf>,
    exists: Query<()>,
    mut events: MessageWriter<BehaviorEvent>,
) {
    let spawned: Vec<Spawned> = spawned.read().copied().collect();
    let died: Vec<Entity> = died.read().map(|death| death.entity).collect();
    for (entity, mut director) in &mut directors {
        for copy in &spawned {
            if let Some(count) = director.awaiting.get_mut(&copy.spawner)
                && *count > 0
            {
                *count -= 1;
                director.alive.push(copy.root);
            }
        }
        director.awaiting.retain(|_, count| *count > 0);
        for &dead in &died {
            // The Health may be on the root or below it.
            let root =
                std::iter::successors(Some(dead), |e| parents.get(*e).ok().map(ChildOf::parent))
                    .find(|e| director.alive.contains(e));
            if let Some(root) = root {
                director.alive.retain(|alive| *alive != root);
                events.write(BehaviorEvent {
                    source: entity,
                    component: WaveDirectorData::NAME,
                    event: "enemyKilled",
                });
            }
        }
        director.alive.retain(|alive| exists.contains(*alive));
    }
}

fn run_waves(
    time: Res<Time>,
    mut directors: Query<(Entity, &mut WaveDirector)>,
    mut spawners: Query<(Entity, &mut Spawner)>,
    shown: Query<(&Visibility, Option<&ChildOf>)>,
    mut events: MessageWriter<BehaviorEvent>,
) {
    let step = time.delta_secs();
    let say = |events: &mut MessageWriter<BehaviorEvent>, source, event| {
        events.write(BehaviorEvent {
            source,
            component: WaveDirectorData::NAME,
            event,
        });
    };
    for (entity, mut director) in &mut directors {
        match director.phase {
            Phase::Idle | Phase::Victory => continue,
            Phase::Waiting { left } => {
                let left = left - step;
                if left > 0.0 {
                    director.phase = Phase::Waiting { left };
                    continue;
                }
                director.wave += 1;
                director.to_spawn = director.quota(director.wave);
                director.clock = 0.0;
                director.phase = Phase::Wave;
                say(&mut events, entity, "waveStarted");
            }
            Phase::Wave => {}
        }

        // Asks for enemies, one per interval, taking turns among the
        // active spawners, never more alive than allowed.
        director.clock -= step;
        while director.clock <= 0.0
            && director.to_spawn > 0
            && director.alive() < director.data.max_alive
        {
            let mut usable: Vec<Entity> = spawners
                .iter()
                .filter(|(spawner, state)| state.has_prefab() && !is_hidden(*spawner, &shown))
                .map(|(spawner, _)| spawner)
                .collect();
            usable.sort();
            if usable.is_empty() {
                if !director.warned {
                    warn!("Wave Director: no active Spawner with a prefab, the wave waits");
                    director.warned = true;
                }
                break;
            }
            let chosen = usable[director.turn % usable.len()];
            director.turn = director.turn.wrapping_add(1);
            if let Ok((_, mut spawner)) = spawners.get_mut(chosen) {
                spawner.request(1);
            }
            *director.awaiting.entry(chosen).or_insert(0) += 1;
            director.to_spawn -= 1;
            director.clock += director.data.spawn_interval;
        }
        director.clock = director.clock.max(0.0);

        if director.to_spawn == 0 && director.alive() == 0 {
            say(&mut events, entity, "waveCleared");
            let last = director.data.waves > 0 && director.wave >= director.data.waves;
            if last {
                director.phase = Phase::Victory;
                say(&mut events, entity, "victory");
            } else {
                director.phase = Phase::Waiting {
                    left: director.data.break_time,
                };
            }
        }
    }
}

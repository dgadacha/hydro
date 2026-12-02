//! The console of a running game: what its behaviors announce, and the
//! warnings and errors of the engine, in order, with the game time.
//!
//! The editor shows it while the game runs. Engine messages come from any
//! thread through a logging layer ([`console_layer`]); a world that has
//! [`ConsolePlugin`] takes them in at each frame.

use std::collections::VecDeque;
use std::sync::Mutex;

use bevy::log::BoxedLayer;
use bevy::log::tracing::{Event, Level, Subscriber, field::Field, field::Visit};
use bevy::log::tracing_subscriber::Layer;
use bevy::log::tracing_subscriber::layer::Context;
use bevy::prelude::*;

use crate::behaviors::BehaviorEvent;

/// Entries kept: the oldest go first.
pub const CONSOLE_CAPACITY: usize = 1000;

/// What an entry is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConsoleLevel {
    /// An event of a behavior: "Game › Wave Director › On Wave Started".
    Event,
    Warning,
    Error,
}

impl ConsoleLevel {
    pub fn key(self) -> &'static str {
        match self {
            Self::Event => "event",
            Self::Warning => "warning",
            Self::Error => "error",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ConsoleEntry {
    /// Grows by one for each entry, from 1.
    pub number: u64,
    /// Seconds of game time.
    pub time: f32,
    pub level: ConsoleLevel,
    pub text: String,
}

/// The entries of the game, newest last.
#[derive(Resource, Debug, Default)]
pub struct GameConsole {
    entries: VecDeque<ConsoleEntry>,
    last: u64,
}

impl GameConsole {
    pub fn push(&mut self, time: f32, level: ConsoleLevel, text: impl Into<String>) {
        self.last += 1;
        if self.entries.len() == CONSOLE_CAPACITY {
            self.entries.pop_front();
        }
        self.entries.push_back(ConsoleEntry {
            number: self.last,
            time,
            level,
            text: text.into(),
        });
    }

    /// The entries after number `after`, oldest first.
    pub fn after(&self, after: u64) -> impl Iterator<Item = &ConsoleEntry> {
        self.entries
            .iter()
            .filter(move |entry| entry.number > after)
    }
}

/// Warnings and errors logged anywhere, waiting for a world to take them.
static ENGINE_MESSAGES: Mutex<VecDeque<(ConsoleLevel, String)>> = Mutex::new(VecDeque::new());

/// A logging layer that keeps warnings and errors for the console. Given to
/// Bevy's `LogPlugin` as its `custom_layer`.
pub fn console_layer(_: &mut App) -> Option<BoxedLayer> {
    Some(Box::new(ConsoleLayer))
}

struct ConsoleLayer;

impl<S: Subscriber> Layer<S> for ConsoleLayer {
    fn on_event(&self, event: &Event<'_>, _: Context<'_, S>) {
        let level = match *event.metadata().level() {
            Level::ERROR => ConsoleLevel::Error,
            Level::WARN => ConsoleLevel::Warning,
            _ => return,
        };
        let mut message = MessageText::default();
        event.record(&mut message);
        if let Ok(mut messages) = ENGINE_MESSAGES.lock() {
            if messages.len() == CONSOLE_CAPACITY {
                messages.pop_front();
            }
            messages.push_back((level, message.0));
        }
    }
}

/// The text of a log event: its message, then its other fields.
#[derive(Default)]
struct MessageText(String);

impl Visit for MessageText {
    fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
        if !self.0.is_empty() {
            self.0.push(' ');
        }
        if field.name() == "message" {
            self.0.push_str(&format!("{value:?}"));
        } else {
            self.0.push_str(&format!("{}={value:?}", field.name()));
        }
    }
}

pub struct ConsolePlugin;

impl Plugin for ConsolePlugin {
    fn build(&self, app: &mut App) {
        // What was logged before this game is not about it.
        if let Ok(mut messages) = ENGINE_MESSAGES.lock() {
            messages.clear();
        }
        app.init_resource::<GameConsole>()
            .add_systems(Last, (take_engine_messages, note_events));
    }
}

fn take_engine_messages(time: Res<Time>, mut console: ResMut<GameConsole>) {
    let taken: Vec<(ConsoleLevel, String)> = match ENGINE_MESSAGES.lock() {
        Ok(mut messages) => messages.drain(..).collect(),
        Err(_) => return,
    };
    for (level, text) in taken {
        console.push(time.elapsed_secs(), level, text);
    }
}

/// "Game › Wave Director › On Wave Started", with the titles of the catalog.
fn note_events(
    time: Res<Time>,
    mut events: MessageReader<BehaviorEvent>,
    names: Query<&Name>,
    mut console: ResMut<GameConsole>,
) {
    for event in events.read() {
        let object = names
            .get(event.source)
            .map_or("An object that is gone", Name::as_str);
        let info = engine_core::catalog::component(event.component);
        let component = info.map_or(event.component, |info| info.title);
        let title = info
            .and_then(|info| info.events.iter().find(|e| e.id == event.event))
            .map_or(event.event, |e| e.label);
        console.push(
            time.elapsed_secs(),
            ConsoleLevel::Event,
            format!("{object} › {component} › {title}"),
        );
    }
}

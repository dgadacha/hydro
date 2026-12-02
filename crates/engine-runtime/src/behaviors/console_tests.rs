//! The console of a running game: events named with the catalog's words,
//! in order, with the game time.

use bevy::prelude::*;

use super::health::DamageRequest;
use super::tests::{player, run, world};
use crate::console::{CONSOLE_CAPACITY, ConsoleLevel, ConsolePlugin, GameConsole};

#[test]
fn events_are_written_with_the_object_and_the_words_of_the_catalog() {
    let mut app = world(60.0, r#"{},"Health":{"max":10}"#, &[]);
    app.add_plugins(ConsolePlugin);
    let target = player(&app);
    for amount in [4.0, 20.0] {
        app.world_mut().write_message(DamageRequest {
            target,
            amount,
            source: None,
            kind: Default::default(),
        });
        run(&mut app, 0.1, 60.0);
    }
    let console = app.world().resource::<GameConsole>();
    let texts: Vec<&str> = console.after(0).map(|entry| entry.text.as_str()).collect();
    assert_eq!(
        texts,
        [
            "Player › Health › On Damaged",
            "Player › Health › On Damaged",
            "Player › Health › On Died"
        ]
    );
    let entries: Vec<_> = console.after(0).collect();
    assert!(
        entries
            .iter()
            .all(|entry| entry.level == ConsoleLevel::Event)
    );
    assert!(entries[0].time < entries[1].time, "game time grows");
    // Only what came after an entry.
    assert_eq!(console.after(entries[1].number).count(), 1);
}

#[test]
fn the_oldest_entries_go_first() {
    let mut console = GameConsole::default();
    for n in 0..CONSOLE_CAPACITY + 5 {
        console.push(n as f32, ConsoleLevel::Warning, format!("{n}"));
    }
    let kept: Vec<_> = console.after(0).collect();
    assert_eq!(kept.len(), CONSOLE_CAPACITY);
    assert_eq!(kept[0].text, "5");
    assert_eq!(kept.last().unwrap().number, (CONSOLE_CAPACITY + 5) as u64);
}

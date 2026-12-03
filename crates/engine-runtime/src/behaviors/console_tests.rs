//! The console of a running game: events named with the catalog's words,
//! in order, with the game time.

use bevy::prelude::*;

use super::tests::{id, object, run, world};
use super::*;
use crate::console::{CONSOLE_CAPACITY, ConsoleLevel, ConsolePlugin, GameConsole};
use crate::scene::ObjectIndex;

#[test]
fn events_are_written_with_the_object_and_the_words_of_the_catalog() {
    let game = object(60, "Game", [0.0, 0.0, 0.0], r#","Score":{}"#);
    let clock = object(
        61,
        "Clock",
        [0.0, 0.0, 0.0],
        r#","Timer":{"duration":1,"autoStart":true}"#,
    );
    let mut app = world(60.0, "{}", &[game, clock]);
    app.add_plugins(ConsolePlugin);
    let score = app.world().resource::<ObjectIndex>().get(id(60)).unwrap();
    for _ in 0..2 {
        app.world_mut().write_message(ActionRequest {
            target: score,
            component: "Score".into(),
            action: "add".into(),
            parameters: [("amount".to_owned(), 1.0)].into_iter().collect(),
        });
        run(&mut app, 0.1, 60.0);
    }
    // The clock started with the world, half a second before: it ends now.
    run(&mut app, 0.6, 60.0);
    let console = app.world().resource::<GameConsole>();
    let texts: Vec<&str> = console.after(0).map(|entry| entry.text.as_str()).collect();
    assert_eq!(
        texts,
        [
            "Game › Score › On Changed",
            "Game › Score › On Changed",
            "Clock › Timer › On Finished"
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

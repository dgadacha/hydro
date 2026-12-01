//! The game interface in a running world: a text follows a value of
//! another object, Show and Hide change it, and its nodes go away with it.

use bevy::prelude::*;

use super::tests::{PLAYER, id, object, player, run, world};
use super::*;
use crate::scene::ObjectIndex;

const HUD: u128 = 40;
const SIGHT: u128 = 41;

fn entity(app: &App, n: u128) -> Entity {
    app.world().resource::<ObjectIndex>().get(id(n)).unwrap()
}

fn ask(app: &mut App, target: Entity, component: &str, action: &str, amount: Option<f32>) {
    app.world_mut().write_message(ActionRequest {
        target,
        component: component.into(),
        action: action.into(),
        parameters: amount
            .map(|amount| ("amount".to_owned(), amount))
            .into_iter()
            .collect(),
    });
}

/// The root node and the text node of the UI Text of `n`.
fn nodes(app: &mut App, n: u128) -> (Entity, Entity) {
    let hud = entity(app, n);
    let mut roots = app
        .world_mut()
        .query_filtered::<(Entity, &Children), (With<Node>, Without<ChildOf>)>();
    let found: Vec<_> = roots
        .iter(app.world())
        .filter(|(_, children)| {
            children
                .iter()
                .any(|child| app.world().get::<Text>(child).is_some())
        })
        .map(|(root, children)| (root, children[0]))
        .collect();
    assert_eq!(found.len(), 1, "one text root for {hud:?}");
    found[0]
}

#[test]
fn a_text_follows_the_health_of_another_object() {
    let hud = object(
        HUD,
        "Health Display",
        [0.0, 0.0, 0.0],
        &format!(
            r#","UIText":{{"text":"HP {{value}}","source":"{}","value":"Health.current","anchor":"bottomLeft"}}"#,
            id(PLAYER)
        ),
    );
    let mut app = world(60.0, r#"{},"Health":{"max":100}"#, &[hud]);
    run(&mut app, 0.1, 60.0);
    let (root, label) = nodes(&mut app, HUD);
    let text = |app: &App| app.world().get::<Text>(label).unwrap().0.clone();
    assert_eq!(text(&app), "HP 100");
    let target = player(&app);
    ask(&mut app, target, "Health", "damage", Some(25.0));
    run(&mut app, 0.1, 60.0);
    assert_eq!(text(&app), "HP 75");
    // The inspector sees what is drawn.
    let live = live_values(app.world_mut());
    assert_eq!(live[id(HUD).to_string()]["UIText"]["text"], "HP 75");

    let hud = entity(&app, HUD);
    ask(&mut app, hud, "UIText", "hide", None);
    run(&mut app, 0.1, 60.0);
    assert_eq!(
        app.world().get::<Visibility>(root),
        Some(&Visibility::Hidden)
    );
    ask(&mut app, hud, "UIText", "show", None);
    run(&mut app, 0.1, 60.0);
    assert_eq!(
        app.world().get::<Visibility>(root),
        Some(&Visibility::Inherited)
    );

    // A destroyed object takes its text away.
    app.world_mut().entity_mut(hud).despawn();
    run(&mut app, 0.1, 60.0);
    assert!(app.world().get_entity(root).is_err());
    assert!(app.world().get_entity(label).is_err());
}

#[test]
fn a_text_without_value_or_with_a_missing_one() {
    let plain = object(
        HUD,
        "Title",
        [0.0, 0.0, 0.0],
        r#","UIText":{"text":"INFERNO","visible":false}"#,
    );
    let missing = object(
        SIGHT,
        "Ammo",
        [0.0, 0.0, 0.0],
        r#","UIText":{"text":"Ammo {value}","value":"Weapon.ammo"}"#,
    );
    let mut app = world(60.0, "{}", &[plain, missing]);
    run(&mut app, 0.1, 60.0);
    let title = app.world().get::<UiText>(entity(&app, HUD)).unwrap();
    assert_eq!(title.shown(), "INFERNO");
    assert!(!title.is_visible());
    // No Weapon on that object: a dash, not a crash.
    let ammo = app.world().get::<UiText>(entity(&app, SIGHT)).unwrap();
    assert_eq!(ammo.shown(), "Ammo -");
}

#[test]
fn a_crosshair_draws_four_bars_and_goes_away_with_its_object() {
    let sight = object(SIGHT, "Crosshair", [0.0, 0.0, 0.0], r#","Crosshair":{}"#);
    let mut app = world(60.0, "{}", &[sight]);
    run(&mut app, 0.1, 60.0);
    let mut bars = app
        .world_mut()
        .query_filtered::<Entity, (With<Node>, With<BackgroundColor>, With<ChildOf>)>();
    assert_eq!(bars.iter(app.world()).count(), 4);
    let sight = entity(&app, SIGHT);
    app.world_mut().entity_mut(sight).despawn();
    run(&mut app, 0.1, 60.0);
    assert_eq!(bars.iter(app.world()).count(), 0);
}

#[test]
fn an_inactive_object_draws_no_interface() {
    let hidden = object(
        HUD,
        "Hidden",
        [0.0, 0.0, 0.0],
        r#","UIText":{"text":"NO"},"Crosshair":{}"#,
    )
    .replace(r#""active":true"#, r#""active":false"#);
    let mut app = world(60.0, "{}", &[hidden]);
    run(&mut app, 0.1, 60.0);
    let mut nodes = app.world_mut().query_filtered::<Entity, With<Node>>();
    assert_eq!(nodes.iter(app.world()).count(), 0);
}

#[test]
fn a_text_fills_several_values_of_its_source() {
    let live: serde_json::Map<String, serde_json::Value> = serde_json::from_str(
        r#"{"Weapon":{"ammo":12,"reserve":24},"Health":{"current":75.5,"dead":false}}"#,
    )
    .unwrap();
    let fill = |text: &str, followed: Option<(&str, &str)>, decimals: u32| {
        let followed = followed.map(|(c, k)| (c.to_owned(), k.to_owned()));
        super::interface::fill_text(text, &live, followed.as_ref(), decimals)
    };
    assert_eq!(
        fill("AMMO {Weapon.ammo} / {Weapon.reserve}", None, 0),
        "AMMO 12 / 24"
    );
    // {value} still works, next to other values; Decimals applies to all.
    assert_eq!(
        fill("{value} HP {Health.current}", Some(("Weapon", "ammo")), 1),
        "12.0 HP 75.5"
    );
    // A value that does not exist is a dash.
    assert_eq!(fill("{Weapon.range} {Score.value}", None, 0), "- -");
    // Other braces stay as written, and so does {value} with no Value set.
    assert_eq!(
        fill("{value} {name} {} {a b.c} {open", None, 0),
        "{value} {name} {} {a b.c} {open"
    );
    assert_eq!(fill("{Health.dead}", None, 0), "No");
}

#[test]
fn a_text_shows_two_live_values_on_one_line() {
    let hud = object(
        HUD,
        "Health Display",
        [0.0, 0.0, 0.0],
        &format!(
            r#","UIText":{{"text":"HP {{Health.current}} DEAD {{Health.dead}}","source":"{}"}}"#,
            id(PLAYER)
        ),
    );
    let mut app = world(60.0, r#"{},"Health":{"max":100}"#, &[hud]);
    run(&mut app, 0.1, 60.0);
    let target = player(&app);
    ask(&mut app, target, "Health", "damage", Some(25.0));
    run(&mut app, 0.1, 60.0);
    let text = app.world().get::<UiText>(entity(&app, HUD)).unwrap();
    assert_eq!(text.shown(), "HP 75 DEAD No");
}

/// The root node of the UI Text of `n` is drawn.
fn drawn(app: &App, n: u128) -> bool {
    let (root, _) = app
        .world()
        .get::<UiText>(entity(app, n))
        .unwrap()
        .nodes
        .unwrap();
    app.world().get::<Visibility>(root) != Some(&Visibility::Hidden)
}

#[test]
fn the_editor_previews_the_interface_with_its_switch_and_selection() {
    let hp = object(
        HUD,
        "Health Text",
        [0.0, 0.0, 0.0],
        &format!(
            r#","UIText":{{"text":"HP {{Health.current}}","source":"{}"}}"#,
            id(PLAYER)
        ),
    );
    let over = object(
        SIGHT,
        "Game Over",
        [0.0, 0.0, 0.0],
        r#","UIText":{"text":"GAME OVER","visible":false},"Crosshair":{}"#,
    );
    let mut app = world(60.0, r#"{},"Health":{"max":100}"#, &[hp, over]);
    app.insert_resource(InterfacePreview::default());
    run(&mut app, 0.1, 60.0);
    let text = app.world().get::<UiText>(entity(&app, HUD)).unwrap();
    assert_eq!(text.shown(), "HP 100");
    assert!(drawn(&app, HUD));
    // Hidden at start: hidden in the preview too, until selected.
    assert!(!drawn(&app, SIGHT));
    app.world_mut().resource_mut::<InterfacePreview>().revealed = vec![id(SIGHT)];
    run(&mut app, 0.1, 60.0);
    assert!(drawn(&app, SIGHT));

    // The switch hides texts and crosshairs.
    app.world_mut().resource_mut::<InterfacePreview>().hidden = true;
    run(&mut app, 0.1, 60.0);
    assert!(!drawn(&app, HUD) && !drawn(&app, SIGHT));
    let crosshair = app
        .world()
        .get::<Crosshair>(entity(&app, SIGHT))
        .unwrap()
        .root
        .unwrap();
    assert_eq!(
        app.world().get::<Visibility>(crosshair),
        Some(&Visibility::Hidden)
    );
}

//! Purchasable and the Enable and Disable of an Interactable: points spent
//! in one step, a refusal that takes nothing, a door bought once.

use bevy::prelude::*;

use super::interface::InteractionPrompt;
use super::tests::{id, object, run, world};
use super::*;
use crate::scene::ObjectIndex;

const WALLET: u128 = 80;
const DOOR: u128 = 81;
const SHOP: u128 = 82;

fn entity(app: &App, n: u128) -> Entity {
    app.world().resource::<ObjectIndex>().get(id(n)).unwrap()
}

fn ask(app: &mut App, n: u128, component: &str, action: &str) {
    let target = entity(app, n);
    app.world_mut().write_message(ActionRequest {
        target,
        component: component.into(),
        action: action.into(),
        parameters: Default::default(),
    });
}

/// What the purchasables announced, in order.
#[derive(Resource, Default)]
struct Heard(Vec<(u128, &'static str)>);

fn listen(
    mut events: MessageReader<BehaviorEvent>,
    ids: Query<&crate::scene::ObjectId>,
    mut heard: ResMut<Heard>,
) {
    for event in events.read() {
        if event.component == "Purchasable"
            && let Ok(object) = ids.get(event.source)
        {
            heard.0.push((object.0.as_u128() & 0xFFFF, event.event));
        }
    }
}

fn game(points: i32, items: &[(u128, u32, bool)]) -> App {
    let mut objects = vec![object(
        WALLET,
        "Points",
        [0.0, 0.0, 0.0],
        &format!(r#","Score":{{"initial":{points}}}"#),
    )];
    for (n, price, once) in items {
        objects.push(object(
            *n,
            "Item",
            [0.0, 1.0, -5.0],
            &format!(
                r#","Purchasable":{{"price":{price},"wallet":"{}","once":{once}}}"#,
                id(WALLET)
            ),
        ));
    }
    let mut app = world(60.0, "{}", &objects);
    app.init_resource::<Heard>().add_systems(PostUpdate, listen);
    app
}

fn points(app: &App) -> i64 {
    app.world()
        .get::<Score>(entity(app, WALLET))
        .unwrap()
        .value()
}

fn heard(app: &App) -> Vec<(u128, &'static str)> {
    app.world().resource::<Heard>().0.clone()
}

#[test]
fn a_door_is_bought_once_and_its_price_taken_once() {
    let mut app = game(1500, &[(DOOR, 1000, true)]);
    ask(&mut app, DOOR, "Purchasable", "buy");
    run(&mut app, 0.1, 60.0);
    assert_eq!(points(&app), 500);
    assert_eq!(heard(&app), [(DOOR, "purchased")]);
    // Asked again: already bought, nothing more.
    ask(&mut app, DOOR, "Purchasable", "buy");
    run(&mut app, 0.1, 60.0);
    assert_eq!(points(&app), 500);
    assert_eq!(heard(&app).len(), 1);
    let live = live_values(app.world_mut());
    assert_eq!(live[id(DOOR).to_string()]["Purchasable"]["bought"], true);
}

#[test]
fn without_enough_points_nothing_is_taken() {
    let mut app = game(500, &[(DOOR, 1000, true)]);
    ask(&mut app, DOOR, "Purchasable", "buy");
    run(&mut app, 0.1, 60.0);
    assert_eq!(points(&app), 500);
    assert_eq!(heard(&app), [(DOOR, "refused")]);
    // Refused, it can still be bought later.
    let wallet = entity(&app, WALLET);
    app.world_mut().write_message(ActionRequest {
        target: wallet,
        component: "Score".into(),
        action: "add".into(),
        parameters: [("amount".to_owned(), 600.0)].into_iter().collect(),
    });
    run(&mut app, 0.1, 60.0);
    ask(&mut app, DOOR, "Purchasable", "buy");
    run(&mut app, 0.1, 60.0);
    assert_eq!(points(&app), 100);
    assert_eq!(heard(&app).last(), Some(&(DOOR, "purchased")));
}

#[test]
fn two_purchases_at_once_cannot_spend_the_same_points() {
    let mut app = game(1500, &[(DOOR, 1000, true), (SHOP, 1000, true)]);
    ask(&mut app, DOOR, "Purchasable", "buy");
    ask(&mut app, SHOP, "Purchasable", "buy");
    run(&mut app, 0.1, 60.0);
    assert_eq!(points(&app), 500);
    let mut said: Vec<&str> = heard(&app).iter().map(|(_, event)| *event).collect();
    said.sort();
    assert_eq!(said, ["purchased", "refused"]);
}

#[test]
fn ammo_is_bought_again_and_again() {
    let mut app = game(1000, &[(SHOP, 250, false)]);
    for _ in 0..5 {
        ask(&mut app, SHOP, "Purchasable", "buy");
        run(&mut app, 0.1, 60.0);
    }
    assert_eq!(points(&app), 0);
    let said: Vec<&str> = heard(&app).iter().map(|(_, event)| *event).collect();
    assert_eq!(
        said,
        [
            "purchased",
            "purchased",
            "purchased",
            "purchased",
            "refused"
        ]
    );
}

#[test]
fn a_disabled_interactable_shows_no_prompt_until_enabled() {
    let door = object(
        DOOR,
        "Door",
        [0.0, 1.0, -1.5],
        r#","Interactable":{"prompt":"E  OPEN DOOR"}"#,
    );
    let mut app = world(60.0, "{}", &[door]);
    run(&mut app, 0.1, 60.0);
    assert_eq!(
        app.world().resource::<InteractionPrompt>().shown(),
        Some("E  OPEN DOOR")
    );
    ask(&mut app, DOOR, "Interactable", "disable");
    run(&mut app, 0.1, 60.0);
    assert_eq!(app.world().resource::<InteractionPrompt>().shown(), None);
    ask(&mut app, DOOR, "Interactable", "enable");
    run(&mut app, 0.1, 60.0);
    assert_eq!(
        app.world().resource::<InteractionPrompt>().shown(),
        Some("E  OPEN DOOR")
    );
}

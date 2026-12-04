//! Bindings: when a behavior of an object announces an event, ask an action
//! of a behavior of another object. "When this coin is collected, add 1 to
//! the score."
//!
//! The links of an object live in its `Bindings` component, a list in the
//! order they run. A link names everything by stable identifiers, so a
//! link whose target was deleted, or whose action this engine does not
//! know, is kept and shown as invalid: it is never thrown away.

use std::collections::{BTreeMap, HashSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use crate::catalog;
use crate::components::{ComponentData, is_enabled};
use crate::{SceneFile, SceneObject};

/// One link: `component.event` of this object asks `target.targetComponent.action`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BindingData {
    /// The behavior of this object that announces the event.
    pub component: String,
    /// Identifier of the event, as the catalog declares it.
    pub event: String,
    /// The object asked to act. `None` until one is chosen.
    #[serde(default)]
    pub target: Option<Uuid>,
    /// The behavior of the target that acts.
    pub target_component: String,
    /// Identifier of the action, as the catalog declares it.
    pub action: String,
    /// What the action is given, by parameter name.
    #[serde(default)]
    pub parameters: BTreeMap<String, Value>,
}

/// The links of an object, in the order they run.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BindingsData {
    pub links: Vec<BindingData>,
}

impl ComponentData for BindingsData {
    const NAME: &'static str = "Bindings";

    /// Only the shape is checked here. A link that points at nothing is a
    /// state the scene may be in: see [`problems`].
    fn validate(&self) -> Result<(), String> {
        for (index, link) in self.links.iter().enumerate() {
            for (label, text) in [
                ("component", &link.component),
                ("event", &link.event),
                ("targetComponent", &link.target_component),
                ("action", &link.action),
            ] {
                if text.trim().is_empty() {
                    return Err(format!("link {}: {label} is empty", index + 1));
                }
            }
            // A parameter is read by the type its action declares. One this
            // build does not know is kept untouched (ADR 0007).
            for (name, value) in &link.parameters {
                if let Some(kind) =
                    catalog::parameter_type(&link.target_component, &link.action, name)
                {
                    kind.check(value).map_err(|message| {
                        format!("link {}: the parameter {name}: {message}", index + 1)
                    })?;
                }
            }
        }
        Ok(())
    }
}

/// Something wrong with a link, for the user: nothing here stops the game,
/// the link is skipped when it runs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BindingProblem {
    /// The object that holds the link.
    pub object: Uuid,
    /// Position of the link in the list of the object.
    pub index: usize,
    pub message: String,
}

fn title(component: &str) -> String {
    catalog::component(component).map_or(component.to_owned(), |info| info.title.to_owned())
}

/// What is wrong with one link of `object`, in words, or `None`.
fn problem_of(scene: &SceneFile, object: &SceneObject, link: &BindingData) -> Option<String> {
    let Some(source) = object.components.get(&link.component) else {
        return Some(format!(
            "“{}” has no {} anymore.",
            object.name,
            title(&link.component)
        ));
    };
    let declared = catalog::component(&link.component)
        .is_some_and(|info| info.events.iter().any(|event| event.id == link.event));
    if !declared {
        return Some(format!(
            "{} has no event named “{}”.",
            title(&link.component),
            link.event
        ));
    }
    let Some(target) = link.target else {
        return Some("Choose the object that acts.".into());
    };
    let Some(target) = scene.object(target) else {
        return Some("The object that acts was deleted. Choose another one.".into());
    };
    if !target.components.contains_key(&link.target_component) {
        return Some(format!(
            "“{}” has no {}.",
            target.name,
            title(&link.target_component)
        ));
    }
    let Some(action) = catalog::component(&link.target_component)
        .and_then(|info| info.actions.iter().find(|action| action.id == link.action))
    else {
        return Some(format!(
            "{} has no action named “{}”.",
            title(&link.target_component),
            link.action
        ));
    };
    for parameter in &action.parameters {
        if !link.parameters.contains_key(parameter.name) {
            return Some(format!("{} needs its {}.", action.label, parameter.label));
        }
    }
    if let Some(extra) = link
        .parameters
        .keys()
        .find(|name| !action.parameters.iter().any(|p| p.name == name.as_str()))
    {
        return Some(format!("{} takes no “{extra}”.", action.label));
    }
    if !is_enabled(source) {
        return Some(format!(
            "{} of “{}” is switched off: it announces nothing.",
            title(&link.component),
            object.name
        ));
    }
    None
}

/// An event of a behavior of an object: (object, component, event).
type Signal<'a> = (Uuid, &'a str, &'a str);

/// Every link of the scene that will not run as written, and every loop of
/// links: an event whose actions end up announcing the same event again.
pub fn problems(scene: &SceneFile) -> Vec<BindingProblem> {
    let mut found = Vec::new();
    // (object, component, event) -> (object, component, event) it leads to.
    let mut edges: Vec<(Signal, Signal, usize)> = Vec::new();
    for object in &scene.objects {
        let Some(bindings) = object.component::<BindingsData>() else {
            continue;
        };
        for (index, link) in bindings.links.iter().enumerate() {
            if let Some(message) = problem_of(scene, object, link) {
                found.push(BindingProblem {
                    object: object.id,
                    index,
                    message,
                });
                continue;
            }
            let (Some(target), Some(info)) =
                (link.target, catalog::component(&link.target_component))
            else {
                continue;
            };
            let (Some(source), Some(action)) = (
                catalog::component(&link.component),
                info.actions.iter().find(|action| action.id == link.action),
            ) else {
                continue;
            };
            let Some(event) = source.events.iter().find(|event| event.id == link.event) else {
                continue;
            };
            for caused in &action.causes {
                edges.push((
                    (object.id, source.name, event.id),
                    (target, info.name, caused),
                    index,
                ));
            }
        }
    }
    // A loop: following the edges from an event comes back to it.
    for (from, _, index) in &edges {
        let mut seen = HashSet::new();
        let mut frontier = vec![*from];
        let mut loops = false;
        while let Some(node) = frontier.pop() {
            for (start, end, _) in &edges {
                if *start == node {
                    if end == from {
                        loops = true;
                    } else if seen.insert(*end) {
                        frontier.push(*end);
                    }
                }
            }
        }
        if loops
            && !found
                .iter()
                .any(|p| p.object == from.0 && p.index == *index)
        {
            found.push(BindingProblem {
                object: from.0,
                index: *index,
                message: "This link is part of a loop: its action ends up announcing the same event again. The game keeps running, one round per frame.".into(),
            });
        }
    }
    found.sort_by_key(|problem| {
        (
            scene
                .objects
                .iter()
                .position(|object| object.id == problem.object),
            problem.index,
        )
    });
    found
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::{SceneCommand, SceneEditor};

    fn id(n: u128) -> Uuid {
        Uuid::from_u128(n)
    }

    /// Pit(1) with a Kill Zone, Coin(2) with an Interactable, Player(3) and
    /// Game(4) with a Score each, and Group(5) > Lamp(6) with a Timer.
    fn scene() -> SceneFile {
        let object = |n: u128, name: &str, parent: Option<u128>, components: Value| json!({"id": id(n), "name": name, "parent": parent.map(id), "active": true, "components": components});
        let zone = json!({"shape": {"box": {"size": [1, 1, 1]}}});
        SceneFile::from_json(
            &json!({"schemaVersion": 1, "id": "scene-test", "name": "Test", "objects": [
                object(1, "Pit", None, json!({"Collider": zone, "KillZone": {}})),
                object(2, "Coin", None, json!({"Collider": zone, "Interactable": {}})),
                object(3, "Player", None, json!({"Score": {}})),
                object(4, "Game", None, json!({"Score": {}})),
                object(5, "Group", None, json!({})),
                object(6, "Lamp", Some(5), json!({"Timer": {}})),
            ]})
            .to_string(),
        )
        .unwrap()
    }

    fn link(
        component: &str,
        event: &str,
        target: u128,
        to: &str,
        action: &str,
        parameters: Value,
    ) -> BindingData {
        serde_json::from_value(json!({
            "component": component, "event": event, "target": id(target),
            "targetComponent": to, "action": action, "parameters": parameters,
        }))
        .unwrap()
    }

    fn add(object: u128, binding: BindingData) -> SceneCommand {
        SceneCommand::AddBinding {
            id: id(object),
            binding,
        }
    }

    fn links(scene: &SceneFile, object: u128) -> Vec<BindingData> {
        scene
            .object(id(object))
            .unwrap()
            .component::<BindingsData>()
            .map(|bindings| bindings.links)
            .unwrap_or_default()
    }

    fn messages(scene: &SceneFile) -> Vec<String> {
        problems(scene).into_iter().map(|p| p.message).collect()
    }

    #[test]
    fn links_are_added_in_order_removed_by_position_and_undone() {
        let mut editor = SceneEditor::new(scene());
        let coin = link(
            "Interactable",
            "interacted",
            4,
            "Score",
            "add",
            json!({"amount": 1}),
        );
        let bonus = link(
            "Interactable",
            "interacted",
            3,
            "Score",
            "add",
            json!({"amount": 10}),
        );
        editor.transact("Link", &[add(2, coin.clone())]).unwrap();
        editor.transact("Link", &[add(2, bonus.clone())]).unwrap();
        assert_eq!(links(editor.scene(), 2), [coin.clone(), bonus.clone()]);
        assert_eq!(problems(editor.scene()), []);

        // Stored the way the specification says: ids of the source event,
        // of the target and of its action, and typed parameters.
        let stored = &editor.scene().object(id(2)).unwrap().components["Bindings"]["links"][0];
        assert_eq!(
            *stored,
            json!({"component": "Interactable", "event": "interacted", "target": id(4),
                   "targetComponent": "Score", "action": "add", "parameters": {"amount": 1}})
        );

        editor
            .transact(
                "Unlink",
                &[SceneCommand::RemoveBinding {
                    id: id(2),
                    index: 0,
                }],
            )
            .unwrap();
        assert_eq!(links(editor.scene(), 2), std::slice::from_ref(&bonus));
        editor.undo();
        assert_eq!(links(editor.scene(), 2), [coin, bonus]);

        // An object without links has no Bindings component at all.
        editor
            .transact(
                "Unlink",
                &[
                    SceneCommand::RemoveBinding {
                        id: id(2),
                        index: 1,
                    },
                    SceneCommand::RemoveBinding {
                        id: id(2),
                        index: 0,
                    },
                ],
            )
            .unwrap();
        assert!(
            !editor
                .scene()
                .object(id(2))
                .unwrap()
                .components
                .contains_key("Bindings")
        );
        assert!(
            editor
                .transact(
                    "Unlink",
                    &[SceneCommand::RemoveBinding {
                        id: id(2),
                        index: 0
                    }]
                )
                .is_err()
        );
        // A link from a behavior the object does not have is refused.
        let wrong = link("Timer", "finished", 4, "Score", "reset", json!({}));
        assert!(editor.transact("Link", &[add(2, wrong)]).is_err());
    }

    #[test]
    fn a_parameter_is_edited_like_any_property() {
        let mut editor = SceneEditor::new(scene());
        let coin = link(
            "Interactable",
            "interacted",
            4,
            "Score",
            "add",
            json!({"amount": 1}),
        );
        editor.transact("Link", &[add(2, coin)]).unwrap();
        let set = |value: Value| SceneCommand::SetProperty {
            id: id(2),
            component: "Bindings".into(),
            path: ["links", "0", "parameters", "amount"]
                .map(String::from)
                .to_vec(),
            value,
        };
        editor.transact("Amount", &[set(json!(5))]).unwrap();
        assert_eq!(links(editor.scene(), 2)[0].parameters["amount"], 5.0);
        assert!(editor.transact("Amount", &[set(json!("many"))]).is_err());
    }

    #[test]
    fn a_parameter_is_read_by_the_type_its_action_declares() {
        let mut editor = SceneEditor::new(scene());
        // Score › Add declares `amount` as a float: a whole number is one.
        let coin = link(
            "Interactable",
            "interacted",
            4,
            "Score",
            "add",
            json!({"amount": 1}),
        );
        editor.transact("Link", &[add(2, coin)]).unwrap();
        let wrong = link(
            "Interactable",
            "interacted",
            4,
            "Score",
            "add",
            json!({"amount": "1"}),
        );
        let message = editor.transact("Link", &[add(2, wrong)]).unwrap_err();
        assert!(
            message.contains("amount")
                && message.contains("expected a number, found the text \"1\""),
            "{message}"
        );
        // What this build does not declare is kept as it is, never refused.
        let unknown = link(
            "Interactable",
            "interacted",
            4,
            "Score",
            "add",
            json!({"amount": 2, "bonus": {"kind": "gold"}}),
        );
        editor.transact("Link", &[add(2, unknown.clone())]).unwrap();
        assert_eq!(links(editor.scene(), 2)[1], unknown);
    }

    #[test]
    fn a_deleted_target_leaves_the_link_visible_and_undo_makes_it_valid_again() {
        let mut editor = SceneEditor::new(scene());
        let hurt = link(
            "KillZone",
            "entered",
            3,
            "Score",
            "add",
            json!({"amount": 25}),
        );
        editor.transact("Link", &[add(1, hurt.clone())]).unwrap();
        assert_eq!(problems(editor.scene()), []);

        // Deleting the target is allowed: the link stays and says what is wrong.
        editor
            .transact(
                "Delete",
                &[SceneCommand::DeleteObjects { ids: vec![id(3)] }],
            )
            .unwrap();
        assert_eq!(links(editor.scene(), 1), [hurt]);
        let found = problems(editor.scene());
        assert_eq!(found.len(), 1);
        assert_eq!((found[0].object, found[0].index), (id(1), 0));
        assert!(
            found[0].message.contains("was deleted"),
            "{}",
            found[0].message
        );
        // It never stops Play: it is not a broken reference of a behavior.
        assert_eq!(
            catalog::broken_references(editor.scene()),
            Vec::<String>::new()
        );

        editor.undo();
        assert_eq!(problems(editor.scene()), []);
    }

    #[test]
    fn every_way_a_link_can_be_wrong_is_said_in_words() {
        let s = scene();
        let with = |binding: BindingData| s.transact(&[add(1, binding)]).unwrap().0;
        let said = |binding: BindingData| messages(&with(binding)).join(" ");

        let no_score = link(
            "KillZone",
            "entered",
            6,
            "Score",
            "add",
            json!({"amount": 1}),
        );
        assert!(said(no_score).contains("“Lamp” has no Score"));
        let no_event = link(
            "KillZone",
            "exploded",
            3,
            "Score",
            "add",
            json!({"amount": 1}),
        );
        assert!(said(no_event).contains("no event named “exploded”"));
        let no_action = link("KillZone", "entered", 3, "Score", "vanish", json!({}));
        assert!(said(no_action).contains("no action named “vanish”"));
        let no_amount = link("KillZone", "entered", 3, "Score", "add", json!({}));
        assert!(said(no_amount).contains("Add needs its Amount"));
        let extra = link(
            "KillZone",
            "entered",
            3,
            "Score",
            "reset",
            json!({"amount": 1}),
        );
        assert!(said(extra).contains("Reset takes no “amount”"));
        let mut unset = link("KillZone", "entered", 3, "Score", "reset", json!({}));
        unset.target = None;
        assert!(said(unset).contains("Choose the object"));

        // The source switched off, then removed: its links go with it.
        let good = with(link("KillZone", "entered", 3, "Score", "reset", json!({})));
        let off = good
            .transact(&[SceneCommand::SetProperty {
                id: id(1),
                component: "KillZone".into(),
                path: vec!["enabled".into()],
                value: json!(false),
            }])
            .unwrap()
            .0;
        assert!(messages(&off).join(" ").contains("switched off"));
        let removed = good
            .transact(&[SceneCommand::RemoveComponent {
                id: id(1),
                component: "KillZone".into(),
            }])
            .unwrap()
            .0;
        assert!(links(&removed, 1).is_empty());
        assert_eq!(problems(&removed), []);
    }

    #[test]
    fn identifiers_this_engine_does_not_know_are_kept_through_a_save() {
        let s = scene();
        let odd = link(
            "Mystery",
            "sparked",
            3,
            "Gizmo",
            "whirl",
            json!({"speed": 2}),
        );
        let mut object = s.clone();
        object
            .objects
            .iter_mut()
            .find(|o| o.id == id(1))
            .unwrap()
            .set_component(&BindingsData {
                links: vec![odd.clone()],
            });
        object.validate().unwrap();
        let reloaded = SceneFile::from_json(&object.to_json()).unwrap();
        assert_eq!(links(&reloaded, 1), [odd]);
        assert_eq!(problems(&reloaded).len(), 1);
        // A link without a name for its event is not a shape we store.
        let empty = json!({"links": [{"component": "KillZone", "event": " ", "targetComponent": "Score", "action": "reset"}]});
        assert!(crate::components::validate_component("Bindings", &empty).is_err());
    }

    #[test]
    fn duplicating_follows_targets_inside_the_copy_and_keeps_the_ones_outside() {
        let s = scene();
        // Lamp(6), inside Group(5), starts again on its own and adds to the
        // score of Game(4).
        let (linked, _) = s
            .transact(&[
                add(6, link("Timer", "finished", 6, "Timer", "reset", json!({}))),
                add(
                    6,
                    link("Timer", "finished", 4, "Score", "add", json!({"amount": 1})),
                ),
            ])
            .unwrap();
        let (copied, outcome) = linked
            .transact(&[SceneCommand::DuplicateObjects { ids: vec![id(5)] }])
            .unwrap();
        let group = outcome.created[0];
        let lamp = copied
            .objects
            .iter()
            .find(|object| object.parent == Some(group))
            .unwrap();
        let copy = lamp.component::<BindingsData>().unwrap().links;
        assert_eq!(
            copy[0].target,
            Some(lamp.id),
            "inside the copy: the new lamp"
        );
        assert_eq!(copy[1].target, Some(id(4)), "outside: still the one score");
        assert_eq!(
            links(&copied, 6)[0].target,
            Some(id(6)),
            "the original is untouched"
        );
    }

    #[test]
    fn a_loop_of_links_is_reported_and_not_refused() {
        let s = scene();
        // Each score that changes adds to the other: around and around.
        let (looped, _) = s
            .transact(&[
                add(
                    3,
                    link("Score", "changed", 4, "Score", "add", json!({"amount": 1})),
                ),
                add(
                    4,
                    link("Score", "changed", 3, "Score", "add", json!({"amount": 1})),
                ),
            ])
            .unwrap();
        looped.validate().unwrap();
        let found = messages(&looped);
        assert_eq!(found.len(), 2, "{found:?}");
        assert!(
            found
                .iter()
                .all(|message| message.contains("part of a loop"))
        );
        // A chain that ends is not a loop.
        let (chain, _) = s
            .transact(&[
                add(
                    1,
                    link(
                        "KillZone",
                        "entered",
                        3,
                        "Score",
                        "add",
                        json!({"amount": 1}),
                    ),
                ),
                add(3, link("Score", "changed", 6, "Timer", "start", json!({}))),
            ])
            .unwrap();
        assert_eq!(problems(&chain), []);
    }

    #[test]
    fn the_container_of_links_is_not_a_component_the_user_adds() {
        assert!(catalog::component("Bindings").is_none());
        let value: Value = serde_json::from_str(&catalog::to_json()).unwrap();
        assert_eq!(value["bindingsComponent"], "Bindings");
        // Every action says which events of its own behavior it can cause.
        for info in catalog::components() {
            for action in &info.actions {
                for caused in &action.causes {
                    assert!(
                        info.events.iter().any(|event| event.id == *caused),
                        "{} {} causes {caused}",
                        info.name,
                        action.id
                    );
                }
            }
            for event in &info.events {
                assert!(event.causes.is_empty());
            }
        }
    }
}

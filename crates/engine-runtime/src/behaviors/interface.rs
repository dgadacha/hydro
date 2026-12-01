//! The game interface: UI Text and Crosshair.
//!
//! Each one draws with its own bevy_ui nodes, spawned at the top of the UI
//! tree and not under its scene object: a UI node only lays out under other
//! UI nodes. The nodes go away with the component, so they never outlive
//! the object. The game runs all of it; the editor's view only draws it,
//! as it looks when the game starts, through [`InterfaceDrawingPlugin`]
//! and [`InterfacePreview`].

use bevy::prelude::*;
use bevy::text::{FontSize, Justify, TextLayout};
use bevy::ui::{PositionType, Val};
use engine_core::Uuid;
use engine_core::components::{ComponentData as _, CrosshairData, UiAnchor, UiTextData};
use serde_json::{Map, Value};

use super::bindings::ActionRequest;
use super::flow::GameFlowState;
use super::gameplay::{Interactable, is_hidden, usable_from};
use super::input::PlayerInput;
use crate::scene::{ObjectId, ObjectIndex};
use bevy_rapier3d::prelude::ColliderDisabled;

/// What a UI Text shows while the game runs.
#[derive(Component, Debug, Clone)]
pub struct UiText {
    data: UiTextData,
    /// Component and key of the value followed, split once.
    followed: Option<(String, String)>,
    /// The text names live values (`{value}` or `{Component.key}`).
    reads_values: bool,
    visible: bool,
    /// The text as last drawn.
    shown: String,
    /// The root node, then its text node.
    pub(crate) nodes: Option<(Entity, Entity)>,
}

impl UiText {
    pub fn new(data: &UiTextData) -> Self {
        let followed = data
            .value
            .split_once('.')
            .map(|(component, key)| (component.to_owned(), key.to_owned()));
        let reads_values = (followed.is_some() && data.text.contains("{value}"))
            || placeholders(&data.text).any(|name| name.contains('.'));
        Self {
            visible: data.visible,
            data: data.clone(),
            followed,
            reads_values,
            shown: String::new(),
            nodes: None,
        }
    }

    /// The text as last drawn, its values filled in.
    pub fn shown(&self) -> &str {
        &self.shown
    }

    pub fn is_visible(&self) -> bool {
        self.visible
    }
}

/// The aiming mark at the center of the screen.
#[derive(Component, Debug, Clone)]
pub struct Crosshair {
    data: CrosshairData,
    pub(crate) root: Option<Entity>,
}

impl Crosshair {
    pub fn new(data: &CrosshairData) -> Self {
        Self {
            data: *data,
            root: None,
        }
    }
}

pub struct InterfacePlugin;

impl Plugin for InterfacePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(InterfaceDrawingPlugin)
            .add_systems(FixedUpdate, run_ui_text_actions)
            .init_resource::<InteractionPrompt>()
            .add_systems(Update, show_interaction_prompt.after(InterfaceDrawing));
    }
}

/// Draws the UI Texts and Crosshairs of the world, nothing else: no
/// actions, no interaction prompt. The editor's view runs only this.
pub struct InterfaceDrawingPlugin;

/// The systems of [`InterfaceDrawingPlugin`].
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct InterfaceDrawing;

impl Plugin for InterfaceDrawingPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                spawn_ui_text_nodes,
                spawn_crosshair_nodes,
                refresh_ui_texts,
                preview_crosshairs,
            )
                .chain()
                .in_set(InterfaceDrawing),
        )
        .add_observer(remove_ui_text_nodes)
        .add_observer(remove_crosshair_nodes);
    }
}

/// How the editor's view shows the interface. The game never has it.
#[derive(Resource, Debug, Clone, Default, PartialEq)]
pub struct InterfacePreview {
    /// Nothing of the interface is drawn.
    pub hidden: bool,
    /// Objects whose UI Text is drawn even when it starts hidden, so that
    /// it can be placed: the selection.
    pub revealed: Vec<Uuid>,
}

impl InterfacePreview {
    /// Whether a text that is `visible` or not is drawn for `object`.
    fn shows(&self, object: Option<Uuid>, visible: bool) -> bool {
        !self.hidden && (visible || object.is_some_and(|id| self.revealed.contains(&id)))
    }
}

fn color(rgba: [f32; 4]) -> Color {
    Color::srgba(rgba[0], rgba[1], rgba[2], rgba[3])
}

/// A full screen node that keeps its child at `anchor`.
fn screen_root(anchor: UiAnchor) -> Node {
    use UiAnchor::*;
    let horizontal = match anchor {
        TopLeft | Left | BottomLeft => JustifyContent::FlexStart,
        Top | Center | Bottom => JustifyContent::Center,
        TopRight | Right | BottomRight => JustifyContent::FlexEnd,
    };
    let vertical = match anchor {
        TopLeft | Top | TopRight => AlignItems::FlexStart,
        Left | Center | Right => AlignItems::Center,
        BottomLeft | Bottom | BottomRight => AlignItems::FlexEnd,
    };
    Node {
        position_type: PositionType::Absolute,
        width: Val::Percent(100.0),
        height: Val::Percent(100.0),
        justify_content: horizontal,
        align_items: vertical,
        ..default()
    }
}

/// How far the text moves from its anchor, in points: toward the inside of
/// the screen, or right and down from the center.
fn shift(anchor: UiAnchor, x: f32, y: f32) -> (f32, f32) {
    use UiAnchor::*;
    let x = match anchor {
        TopRight | Right | BottomRight => -x,
        _ => x,
    };
    let y = match anchor {
        BottomLeft | Bottom | BottomRight => -y,
        _ => y,
    };
    (x, y)
}

fn justify(anchor: UiAnchor) -> Justify {
    use UiAnchor::*;
    match anchor {
        TopLeft | Left | BottomLeft => Justify::Left,
        Top | Center | Bottom => Justify::Center,
        TopRight | Right | BottomRight => Justify::Right,
    }
}

fn visibility(visible: bool) -> Visibility {
    if visible {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    }
}

fn spawn_ui_text_nodes(mut commands: Commands, mut texts: Query<&mut UiText, Added<UiText>>) {
    for mut text in &mut texts {
        let data = &text.data;
        let (x, y) = shift(data.anchor, data.offset_x, data.offset_y);
        let label = commands
            .spawn((
                Text::new(String::new()),
                TextFont {
                    font_size: FontSize::Px(data.size),
                    ..default()
                },
                TextColor(color(data.color)),
                TextLayout {
                    justify: justify(data.anchor),
                    ..default()
                },
                Node {
                    position_type: PositionType::Relative,
                    left: Val::Px(x),
                    top: Val::Px(y),
                    ..default()
                },
            ))
            .id();
        let root = commands
            .spawn((
                Name::new("UI Text"),
                screen_root(data.anchor),
                visibility(text.visible),
            ))
            .add_child(label)
            .id();
        text.nodes = Some((root, label));
    }
}

fn remove_ui_text_nodes(
    removed: On<Remove<UiText>>,
    texts: Query<&UiText>,
    mut commands: Commands,
) {
    if let Some((root, _)) = texts.get(removed.entity).ok().and_then(|text| text.nodes) {
        commands.entity(root).try_despawn();
    }
}

fn spawn_crosshair_nodes(
    mut commands: Commands,
    mut crosshairs: Query<&mut Crosshair, Added<Crosshair>>,
) {
    for mut crosshair in &mut crosshairs {
        let CrosshairData {
            size,
            thickness,
            gap,
            color: rgba,
        } = crosshair.data;
        let half = thickness / 2.0;
        // Each bar starts at the center of the screen and is moved by its
        // margins: (left, top, width, height).
        let bars = [
            (-half, -(gap + size), thickness, size),
            (-half, gap, thickness, size),
            (-(gap + size), -half, size, thickness),
            (gap, -half, size, thickness),
        ];
        let root = commands
            .spawn((
                Name::new("Crosshair"),
                Visibility::Inherited,
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    ..default()
                },
            ))
            .with_children(|parent| {
                for (left, top, width, height) in bars {
                    parent.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Percent(50.0),
                            top: Val::Percent(50.0),
                            width: Val::Px(width),
                            height: Val::Px(height),
                            margin: UiRect {
                                left: Val::Px(left),
                                top: Val::Px(top),
                                ..default()
                            },
                            ..default()
                        },
                        BackgroundColor(color(rgba)),
                    ));
                }
            })
            .id();
        crosshair.root = Some(root);
    }
}

/// In the editor's view, crosshairs follow the switch of the interface.
fn preview_crosshairs(
    preview: Option<Res<InterfacePreview>>,
    crosshairs: Query<&Crosshair>,
    mut roots: Query<&mut Visibility>,
) {
    let Some(preview) = preview else {
        return;
    };
    let wanted = visibility(!preview.hidden);
    for root in crosshairs.iter().filter_map(|crosshair| crosshair.root) {
        if let Ok(mut current) = roots.get_mut(root)
            && *current != wanted
        {
            *current = wanted;
        }
    }
}

fn remove_crosshair_nodes(
    removed: On<Remove<Crosshair>>,
    crosshairs: Query<&Crosshair>,
    mut commands: Commands,
) {
    if let Some(root) = crosshairs
        .get(removed.entity)
        .ok()
        .and_then(|cross| cross.root)
    {
        commands.entity(root).try_despawn();
    }
}

/// Show and Hide.
fn run_ui_text_actions(mut requests: MessageReader<ActionRequest>, mut texts: Query<&mut UiText>) {
    for request in requests.read() {
        if request.component != UiTextData::NAME {
            continue;
        }
        let Ok(mut text) = texts.get_mut(request.target) else {
            continue;
        };
        match request.action.as_str() {
            "show" => text.visible = true,
            "hide" => text.visible = false,
            _ => {}
        }
    }
}

/// Writes the value followed into each text, and applies Show and Hide.
/// Exclusive: it reads the live values of any object.
fn refresh_ui_texts(world: &mut World, mut texts: Local<Option<QueryState<(Entity, &UiText)>>>) {
    let query = texts.get_or_insert_with(|| world.query::<(Entity, &UiText)>());
    let mut changes = Vec::new();
    for (entity, text) in query.iter(world) {
        let Some((root, label)) = text.nodes else {
            continue;
        };
        let shown = if text.reads_values {
            let source = match text.data.source {
                None => Some(entity),
                Some(id) => object_entity(world, id),
            };
            let live = source
                .map(|source| super::object_live(world, source))
                .unwrap_or_default();
            fill_text(
                &text.data.text,
                &live,
                text.followed.as_ref(),
                text.data.decimals,
            )
        } else {
            text.data.text.clone()
        };
        let visible = match world.get_resource::<InterfacePreview>() {
            None => text.visible,
            Some(preview) => {
                preview.shows(world.get::<ObjectId>(entity).map(|id| id.0), text.visible)
            }
        };
        let shown = (shown != text.shown).then_some(shown);
        changes.push((entity, label, shown, root, visible));
    }
    for (entity, label, shown, root, visible) in changes {
        if let Some(shown) = shown {
            if let Some(mut node) = world.get_mut::<Text>(label) {
                node.0.clone_from(&shown);
            }
            if let Some(mut text) = world.get_mut::<UiText>(entity) {
                text.shown = shown;
            }
        }
        let wanted = visibility(visible);
        if let Some(mut current) = world.get_mut::<Visibility>(root)
            && *current != wanted
        {
            *current = wanted;
        }
    }
}

fn object_entity(world: &World, id: Uuid) -> Option<Entity> {
    world.get_resource::<ObjectIndex>()?.get(id)
}

/// A live value as text: a number with `decimals` digits, a list of
/// numbers separated by commas. A missing value is a dash.
/// The names between braces in a text, in order: `{value}` gives `value`.
fn placeholders(text: &str) -> impl Iterator<Item = &str> {
    text.split('{')
        .skip(1)
        .filter_map(|part| part.split_once('}').map(|(name, _)| name))
}

/// The text with its values filled in from the live values of the source:
/// `{value}` is the value followed, `{Component.key}` any other one. A value
/// that does not exist is shown as a dash; any other brace is kept as written.
pub fn fill_text(
    text: &str,
    live: &Map<String, Value>,
    followed: Option<&(String, String)>,
    decimals: u32,
) -> String {
    let lookup = |component: &str, key: &str| {
        let value = live.get(component).and_then(|values| values.get(key));
        format_value(value, decimals)
    };
    let mut filled = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('{') {
        filled.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        let Some(end) = after.find('}') else {
            filled.push_str(&rest[start..]);
            rest = "";
            break;
        };
        let name = &after[..end];
        let value = match (name, followed) {
            ("value", Some((component, key))) => Some(lookup(component, key)),
            _ => name
                .split_once('.')
                .filter(|(component, key)| {
                    !component.is_empty() && !key.is_empty() && !name.contains(char::is_whitespace)
                })
                .map(|(component, key)| lookup(component, key)),
        };
        match value {
            Some(value) => filled.push_str(&value),
            None => {
                filled.push('{');
                filled.push_str(name);
                filled.push('}');
            }
        }
        rest = &after[end + 1..];
    }
    filled.push_str(rest);
    filled
}

pub fn format_value(value: Option<&Value>, decimals: u32) -> String {
    let number = |value: f64| format!("{value:.*}", decimals as usize);
    match value {
        None | Some(Value::Null) => "-".into(),
        Some(Value::Number(value)) => value.as_f64().map_or_else(|| "-".into(), number),
        Some(Value::Bool(true)) => "Yes".into(),
        Some(Value::Bool(false)) => "No".into(),
        Some(Value::String(text)) => text.clone(),
        Some(Value::Array(items)) => items
            .iter()
            .map(|item| format_value(Some(item), decimals))
            .collect::<Vec<_>>()
            .join(", "),
        Some(Value::Object(_)) => "-".into(),
    }
}

/// The prompt of the Interactable the player can use, at the bottom of the
/// screen: "E  OPEN". Its nodes are made the first time one is shown.
#[derive(Resource, Debug, Default)]
pub struct InteractionPrompt {
    nodes: Option<(Entity, Entity)>,
    shown: Option<String>,
}

impl InteractionPrompt {
    /// The prompt on screen now, if any.
    pub fn shown(&self) -> Option<&str> {
        self.shown.as_deref()
    }
}

#[allow(clippy::type_complexity)]
fn show_interaction_prompt(
    mut prompt: ResMut<InteractionPrompt>,
    players: Query<&GlobalTransform, With<PlayerInput>>,
    interactables: Query<(
        Entity,
        &GlobalTransform,
        &Interactable,
        Has<ColliderDisabled>,
    )>,
    // Reading every visibility, then writing the prompt's own.
    mut visibilities: ParamSet<(
        Query<(&Visibility, Option<&ChildOf>)>,
        Query<&mut Visibility>,
    )>,
    flow: Option<Res<GameFlowState>>,
    mut texts: Query<&mut Text>,
    mut commands: Commands,
) {
    let ended = flow.is_some_and(|flow| flow.is_ended());
    let wanted = {
        let shown = visibilities.p0();
        players
            .iter()
            .find_map(|place| {
                usable_from(place.translation(), interactables.iter(), |entity| {
                    is_hidden(entity, &shown)
                })
            })
            .map(|(_, item)| item.prompt.clone())
            .filter(|text| !text.is_empty() && !ended)
    };
    if wanted == prompt.shown {
        return;
    }
    let (root, label) = *prompt.nodes.get_or_insert_with(|| {
        let label = commands
            .spawn((
                Text::new(String::new()),
                TextFont {
                    font_size: FontSize::Px(22.0),
                    ..default()
                },
                TextColor(Color::WHITE),
                Node {
                    padding: UiRect::axes(Val::Px(12.0), Val::Px(6.0)),
                    margin: UiRect::bottom(Val::Px(110.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.55)),
            ))
            .id();
        let root = commands
            .spawn((
                Name::new("Interaction Prompt"),
                screen_root(UiAnchor::Bottom),
                Visibility::Hidden,
            ))
            .add_child(label)
            .id();
        (root, label)
    });
    match &wanted {
        Some(text) => {
            if let Ok(mut node) = texts.get_mut(label) {
                node.0.clone_from(text);
            } else {
                commands.entity(label).insert(Text::new(text.clone()));
            }
            if let Ok(mut visibility) = visibilities.p1().get_mut(root) {
                *visibility = Visibility::Inherited;
            } else {
                commands.entity(root).insert(Visibility::Inherited);
            }
        }
        None => {
            if let Ok(mut visibility) = visibilities.p1().get_mut(root) {
                *visibility = Visibility::Hidden;
            }
        }
    }
    prompt.shown = wanted;
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn values_are_written_with_their_decimals() {
        assert_eq!(format_value(Some(&json!(80.0)), 0), "80");
        assert_eq!(format_value(Some(&json!(7.26)), 1), "7.3");
        assert_eq!(format_value(Some(&json!(12)), 2), "12.00");
        assert_eq!(format_value(Some(&json!(true)), 0), "Yes");
        assert_eq!(format_value(Some(&json!([1.0, 2.5])), 1), "1.0, 2.5");
        assert_eq!(format_value(None, 0), "-");
    }

    #[test]
    fn offsets_point_inside_the_screen() {
        assert_eq!(shift(UiAnchor::TopLeft, 10.0, 20.0), (10.0, 20.0));
        assert_eq!(shift(UiAnchor::BottomRight, 10.0, 20.0), (-10.0, -20.0));
        assert_eq!(shift(UiAnchor::Center, 10.0, 20.0), (10.0, 20.0));
    }
}

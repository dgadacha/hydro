//! Values: one set of types for every field and parameter (ADR 0007).

use engine_core::prefab::instance_id;
use engine_core::{PrefabFile, SceneFile, Uuid, ValueType, io};
use serde_json::{Value, json};

use crate::model::{Ctx, Stop, TestDef};

pub fn tests() -> Vec<TestDef> {
    vec![
        TestDef {
            id: "HECT-ID-001",
            suite: "identity",
            title: "Every value type round-trips through a save",
            timeout_s: 30,
            control: false,
            run: every_type_round_trips,
        },
        TestDef {
            id: "HECT-ID-002",
            suite: "identity",
            title: "A value of the wrong type is refused with a message",
            timeout_s: 30,
            control: false,
            run: wrong_type_is_refused,
        },
        TestDef {
            id: "HECT-ID-003",
            suite: "identity",
            title: "An object of a prefab copy gets an ID derived from the copy, the same after a reload",
            timeout_s: 30,
            control: false,
            run: instance_ids_are_derived,
        },
    ]
}

fn error(what: impl std::fmt::Display) -> Stop {
    Stop::Error(what.to_string())
}

/// One written value per type, at the edges where it matters.
fn samples() -> Vec<(ValueType, Value)> {
    vec![
        (ValueType::Bool, json!(false)),
        (ValueType::Int, json!(9_007_199_254_740_991_i64)),
        (ValueType::Int, json!(-9_007_199_254_740_991_i64)),
        (ValueType::Float, json!(0.1)),
        (ValueType::Float, json!(1.0e-300)),
        (ValueType::Text, json!("Vague 3 — 10 « monstres »")),
        (ValueType::Vector2, json!([0.5, -1.25])),
        (ValueType::Vector3, json!([0.1, 0.2, 0.3])),
        (
            ValueType::Rotation,
            json!([
                0.0,
                std::f64::consts::FRAC_1_SQRT_2,
                0.0,
                std::f64::consts::FRAC_1_SQRT_2
            ]),
        ),
        (ValueType::Color, json!([0.2, 0.4, 0.6])),
        (ValueType::Color, json!([0.2, 0.4, 0.6, 0.5])),
        (ValueType::Choice, json!("sprint")),
        (
            ValueType::Object,
            json!("2f1c5d0e-7a1b-4c3d-9e8f-0a1b2c3d4e5f"),
        ),
        (ValueType::Object, json!(null)),
        (ValueType::Asset, json!("models/gem.glb")),
        (
            ValueType::Asset,
            json!({"asset": "7d3e9a10-5b2c-4f1e-8a7b-6c5d4e3f2a1b", "path": "models/gem.glb"}),
        ),
        (ValueType::Variant, json!({"sphere": {"radius": 0.5}})),
    ]
}

fn every_type_round_trips(ctx: &mut Ctx) -> Result<(), Stop> {
    let samples = samples();
    let covered: std::collections::BTreeSet<_> =
        samples.iter().map(|(kind, _)| kind.name()).collect();
    ctx.check(
        "a sample for every value type",
        covered.len() == ValueType::ALL.len(),
        ValueType::ALL.len(),
        covered.len(),
    );

    // Each value goes into a component this build does not know, which a
    // save must keep as it is, then through the file and back.
    let mut scene = SceneFile::new("Values");
    let mut probe = engine_core::SceneObject::new("Probe");
    let mut fields = serde_json::Map::new();
    for (index, (kind, value)) in samples.iter().enumerate() {
        let typed = kind
            .parse(value)
            .map_err(|e| error(format!("{} {value}: {e}", kind.name())))?;
        fields.insert(format!("{index:02}-{}", kind.name()), typed.to_json());
    }
    probe
        .components
        .insert("ValueProbe".into(), Value::Object(fields));
    scene.objects.push(probe);
    let file = ctx.evidence_dir.join(format!("{}.scene.json", ctx.id));
    io::save_scene(&file, &scene).map_err(|e| error(engine_core::scene::describe(&e)))?;
    let loaded = io::load_scene(&file).map_err(|e| error(engine_core::scene::describe(&e)))?;
    let read = loaded
        .objects
        .first()
        .and_then(|object| object.components.get("ValueProbe"))
        .cloned();
    for (index, (kind, value)) in samples.iter().enumerate() {
        let key = format!("{index:02}-{}", kind.name());
        let again = read
            .as_ref()
            .and_then(|fields| fields.get(&key))
            .cloned()
            .unwrap_or(Value::Null);
        let same = again == *value && kind.parse(&again).ok() == kind.parse(value).ok();
        ctx.check(&format!("{key} comes back the same"), same, value, &again);
    }
    Ok(())
}

fn wrong_type_is_refused(ctx: &mut Ctx) -> Result<(), Stop> {
    for (kind, value, words) in [
        (
            ValueType::Bool,
            json!(1),
            "expected true or false, found the number 1",
        ),
        (ValueType::Int, json!(2.5), "expected a whole number"),
        (
            ValueType::Int,
            json!(9_007_199_254_740_992_i64),
            "out of range",
        ),
        (
            ValueType::Float,
            json!("3"),
            "expected a number, found the text \"3\"",
        ),
        (ValueType::Vector3, json!([1, 2]), "expected three numbers"),
        (
            ValueType::Color,
            json!([2, 0, 0]),
            "a color goes from 0 to 1",
        ),
        (
            ValueType::Object,
            json!("not an id"),
            "expected an object of the scene",
        ),
        (
            ValueType::Variant,
            json!({"box": {}, "sphere": {}}),
            "expected one shape",
        ),
    ] {
        let result = kind.check(&value);
        let refused = matches!(&result, Err(message) if message.contains(words));
        ctx.check(
            &format!("{} refuses {value}", kind.name()),
            refused,
            words,
            format!("{result:?}"),
        );
    }

    // In a scene: a link parameter is read by the type its action declares,
    // and the file is refused with the place and the reason.
    let file = ctx.evidence_dir.join(format!("{}.scene.json", ctx.id));
    let scene = json!({"schemaVersion": 2, "id": "scene-values", "name": "Values", "objects": [
        {"id": "00000000-0000-4000-8000-000000000001", "name": "Coin", "parent": null, "active": true,
         "components": {"Interactable": {}, "Bindings": {"links": [{
            "component": "Interactable", "event": "interacted",
            "target": "00000000-0000-4000-8000-000000000002",
            "targetComponent": "Score", "action": "add", "parameters": {"amount": "1"}}]}}},
        {"id": "00000000-0000-4000-8000-000000000002", "name": "Game", "parent": null, "active": true,
         "components": {"Score": {}}},
    ]});
    std::fs::write(&file, serde_json::to_string_pretty(&scene).map_err(error)?).map_err(error)?;
    let message = match io::load_scene(&file) {
        Ok(_) => String::from("loaded"),
        Err(errors) => engine_core::scene::describe(&errors),
    };
    let named =
        message.contains("amount") && message.contains("expected a number, found the text \"1\"");
    ctx.check(
        "a scene with a wrong link parameter is refused, naming it",
        named,
        "the parameter amount: expected a number",
        message,
    );
    Ok(())
}

fn instance_ids_are_derived(ctx: &mut Ctx) -> Result<(), Stop> {
    // A turret: a root and a barrel whose link targets the root.
    let prefab = PrefabFile::from_json(
        &json!({"schemaVersion": 2, "objects": [
            {"id": "00000000-0000-4000-8000-000000000001", "name": "Turret", "parent": null, "active": true,
             "components": {"Transform": {}, "Score": {}}},
            {"id": "00000000-0000-4000-8000-000000000002", "name": "Barrel",
             "parent": "00000000-0000-4000-8000-000000000001", "active": true,
             "components": {"Transform": {}, "Interactable": {}, "Bindings": {"links": [{
                "component": "Interactable", "event": "interacted",
                "target": "00000000-0000-4000-8000-000000000001",
                "targetComponent": "Score", "action": "add", "parameters": {"amount": 1}}]}}},
        ]})
        .to_string(),
    )
    .map_err(error)?;
    let root = Uuid::parse_str("00000000-0000-4000-8000-0000000000a1").map_err(error)?;
    let copy = prefab.instantiate_as(root, None, [0.0, 0.0, 0.0]);
    let barrel = copy.get(1).map(|object| object.id).unwrap_or_default();
    // UUIDv5 of the copy's root and the prefab object's ID as text, computed
    // outside Hydro (Python's uuid.uuid5).
    let expected = "fc80e4c8-056e-5975-aca7-69aa3012d474";
    ctx.check(
        "the barrel's ID is UUIDv5(root, prefab ID)",
        barrel.to_string() == expected,
        expected,
        barrel,
    );
    let target = copy
        .get(1)
        .map(|object| object.components["Bindings"]["links"][0]["target"].clone());
    ctx.check(
        "the barrel's link follows its copy's root",
        target == Some(json!(root.to_string())),
        root,
        format!("{target:?}"),
    );

    // Two copies in a scene, saved and read back.
    let other = prefab.instantiate(None, [4.0, 0.0, 0.0]);
    let mut scene = SceneFile::new("Copies");
    scene.objects.extend(copy.iter().cloned());
    scene.objects.extend(other.iter().cloned());
    let file = ctx.evidence_dir.join(format!("{}.scene.json", ctx.id));
    io::save_scene(&file, &scene).map_err(|e| error(engine_core::scene::describe(&e)))?;
    let loaded = io::load_scene(&file).map_err(|e| error(engine_core::scene::describe(&e)))?;
    for (name, placed) in [("first", &copy), ("second", &other)] {
        let root = placed[0].id;
        let again: Vec<Uuid> = prefab
            .instantiate_as(root, None, [0.0; 3])
            .iter()
            .map(|object| object.id)
            .collect();
        let in_file: Vec<Uuid> = loaded
            .objects
            .iter()
            .filter(|object| object.id == root || object.parent == Some(root))
            .map(|object| object.id)
            .collect();
        ctx.check(
            &format!("the {name} copy is derived again from its root after a reload"),
            again == in_file,
            format!("{again:?}"),
            format!("{in_file:?}"),
        );
    }
    let child_of = |placed: &[engine_core::SceneObject]| placed.get(1).map(|object| object.id);
    ctx.check(
        "two copies of one prefab have different IDs",
        child_of(&copy) != child_of(&other)
            && instance_id(other[0].id, prefab.objects[1].id) == other[1].id,
        "different, each derived from its own root",
        format!("{:?} / {:?}", child_of(&copy), child_of(&other)),
    );
    Ok(())
}

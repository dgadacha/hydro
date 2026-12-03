//! Runtime loop, scenes and hierarchy.

use bevy::prelude::*;
use engine_runtime::{
    ObjectId, ObjectIndex, SceneDocument, SceneState, SimulationStats, respawn_scene,
};

use crate::harness::{Lab, fixture_id};
use crate::model::{Ctx, Stop, TestDef};

const PIVOT: u128 = 5;
const ARM: u128 = 6;
const CRATE: u128 = 4;

pub fn tests() -> Vec<TestDef> {
    vec![
        TestDef {
            id: "HECT-CORE-001",
            suite: "core",
            title: "The main scene of a project loads once, with every object of its file",
            timeout_s: 60,
            control: false,
            run: main_scene_loads_once,
        },
        TestDef {
            id: "HECT-CORE-002",
            suite: "scenes",
            title: "Objects keep their names, IDs and parents; a child's world place combines its parent's",
            timeout_s: 60,
            control: false,
            run: hierarchy,
        },
        TestDef {
            id: "HECT-SCN-003",
            suite: "scenes",
            title: "Respawning a scene replaces every object and leaves none behind",
            timeout_s: 60,
            control: false,
            run: respawn_leaves_nothing,
        },
        TestDef {
            id: "HECT-SCN-004",
            suite: "scenes",
            title: "Despawning a parent removes its children, and the index forgets both",
            timeout_s: 60,
            control: false,
            run: despawn_forgets,
        },
        TestDef {
            id: "HECT-TIM-001",
            suite: "core",
            title: "The simulation runs 60 fixed steps per second at 30, 60 and 144 frames per second",
            timeout_s: 60,
            control: false,
            run: fixed_steps_per_second,
        },
        TestDef {
            id: "HECT-TIM-002",
            suite: "core",
            title: "A slow frame runs at most 4 fixed steps and is counted as an overrun",
            timeout_s: 60,
            control: false,
            run: slow_frames_are_capped,
        },
    ]
}

fn object_count(lab: &mut Lab) -> usize {
    let world = lab.app.world_mut();
    world
        .query_filtered::<(), With<ObjectId>>()
        .iter(world)
        .count()
}

fn objects_in_file(ctx: &Ctx, fixture: &str) -> Result<usize, Stop> {
    let path = ctx.fixture(fixture)?.join("scenes/Main.scene.json");
    engine_core::io::load_scene(&path)
        .map(|scene| scene.objects.len())
        .map_err(|errors| Stop::Error(format!("{}: {errors:?}", path.display())))
}

fn main_scene_loads_once(ctx: &mut Ctx) -> Result<(), Stop> {
    let expected = objects_in_file(ctx, "scene-basics")?;
    let mut lab = Lab::open(ctx, "scene-basics", 60.0)?;
    let state = lab.app.world().resource::<SceneState>().clone();
    let loaded = matches!(&state, SceneState::Loaded { name, objects } if name == "Main" && *objects == expected);
    ctx.check(
        "scene state after the first frame",
        loaded,
        format!("Loaded Main with {expected} objects"),
        format!("{state:?}"),
    );
    lab.run(1.0);
    let count = object_count(&mut lab);
    ctx.check(
        "scene objects in the world after 1 s (no second load)",
        count == expected,
        expected,
        count,
    );
    let indexed = lab.app.world().resource::<ObjectIndex>().len();
    ctx.check(
        "objects in the ID index",
        indexed == expected,
        expected,
        indexed,
    );
    Ok(())
}

fn hierarchy(ctx: &mut Ctx) -> Result<(), Stop> {
    let mut lab = Lab::open(ctx, "scene-basics", 60.0)?;
    lab.run(0.1);
    let pivot = lab.entity(PIVOT)?;
    let arm = lab.entity(ARM)?;
    let id = lab.get::<ObjectId>(ARM)?.0;
    ctx.check(
        "ID of the child",
        id == fixture_id(ARM),
        fixture_id(ARM),
        id,
    );
    let name = lab.get::<Name>(ARM)?.as_str().to_owned();
    ctx.check("name of the child", name == "Arm", "Arm", &name);
    let parent = lab.app.world().get::<ChildOf>(arm).map(ChildOf::parent);
    ctx.check(
        "parent of the child",
        parent == Some(pivot),
        format!("{pivot:?}"),
        format!("{parent:?}"),
    );
    // Pivot at (-3, 1, 0) turned 90° around Y; Arm 1 m along the pivot's X.
    let place = lab.world_position(ARM)?;
    for (axis, observed, expected) in [
        ("x", place.x, -3.0),
        ("y", place.y, 1.0),
        ("z", place.z, -1.0),
    ] {
        ctx.near(
            &format!("world {axis} of the child"),
            f64::from(observed),
            expected,
            1e-4,
        );
    }
    let local = lab.position(ARM)?;
    ctx.check(
        "local place of the child is kept",
        local.distance(Vec3::X) < 1e-5,
        "(1, 0, 0)",
        format!("{local:?}"),
    );
    Ok(())
}

fn respawn_leaves_nothing(ctx: &mut Ctx) -> Result<(), Stop> {
    let expected = objects_in_file(ctx, "scene-basics")?;
    let mut lab = Lab::open(ctx, "scene-basics", 60.0)?;
    lab.run(1.0);
    let old_crate = lab.entity(CRATE)?;
    let fallen = lab.position(CRATE)?.y;
    ctx.check(
        "the crate fell before the respawn",
        fallen < 3.0,
        "below 3 m",
        fallen,
    );
    let scene = lab
        .app
        .world()
        .get_resource::<SceneDocument>()
        .ok_or_else(|| Stop::Error("no SceneDocument after loading".into()))?
        .scene
        .clone();
    let spawned = respawn_scene(lab.app.world_mut(), &scene);
    lab.app.update();
    ctx.check(
        "objects spawned by the respawn",
        spawned.len() == expected,
        expected,
        spawned.len(),
    );
    let count = object_count(&mut lab);
    ctx.check(
        "scene objects in the world after the respawn",
        count == expected,
        expected,
        count,
    );
    let gone = lab.app.world().get_entity(old_crate).is_err();
    ctx.check("the old crate entity is gone", gone, true, gone);
    let back = lab.position(CRATE)?.y;
    ctx.near(
        "the crate is back at its height",
        f64::from(back),
        4.0,
        0.05,
    );
    Ok(())
}

fn despawn_forgets(ctx: &mut Ctx) -> Result<(), Stop> {
    let expected = objects_in_file(ctx, "scene-basics")?;
    let mut lab = Lab::open(ctx, "scene-basics", 60.0)?;
    let pivot = lab.entity(PIVOT)?;
    lab.app.world_mut().entity_mut(pivot).despawn();
    lab.app.update();
    let index = lab.app.world().resource::<ObjectIndex>();
    let (pivot_known, arm_known) = (
        index.get(fixture_id(PIVOT)).is_some(),
        index.get(fixture_id(ARM)).is_some(),
    );
    ctx.check(
        "the index forgets the parent",
        !pivot_known,
        false,
        pivot_known,
    );
    ctx.check("the index forgets the child", !arm_known, false, arm_known);
    let count = object_count(&mut lab);
    ctx.check(
        "scene objects left in the world",
        count == expected - 2,
        expected - 2,
        count,
    );
    Ok(())
}

fn fixed_steps_per_second(ctx: &mut Ctx) -> Result<(), Stop> {
    for frame_hz in [30.0, 60.0, 144.0] {
        let mut lab = Lab::open(ctx, "scene-basics", frame_hz)?;
        let before = lab.app.world().resource::<SimulationStats>().fixed_ticks;
        lab.run(2.0);
        let ran = lab.app.world().resource::<SimulationStats>().fixed_ticks - before;
        ctx.near(
            &format!("fixed steps in 2 s at {frame_hz} frames per second"),
            ran as f64,
            120.0,
            1.0,
        );
    }
    Ok(())
}

fn slow_frames_are_capped(ctx: &mut Ctx) -> Result<(), Stop> {
    // One frame a second: each frame owes 60 steps.
    let mut lab = Lab::open(ctx, "scene-basics", 1.0)?;
    let mut previous = *lab.app.world().resource::<SimulationStats>();
    for frame in 1..=5 {
        lab.app.update();
        let now = *lab.app.world().resource::<SimulationStats>();
        let ran = now.fixed_ticks - previous.fixed_ticks;
        ctx.check(
            &format!("fixed steps in slow frame {frame}"),
            (3..=u64::from(engine_runtime::MAX_CATCH_UP_TICKS)).contains(&ran),
            format!("3 to {}", engine_runtime::MAX_CATCH_UP_TICKS),
            ran,
        );
        ctx.check(
            &format!("overrun counted for slow frame {frame}"),
            now.overruns > previous.overruns,
            format!("more than {}", previous.overruns),
            now.overruns,
        );
        previous = now;
    }
    Ok(())
}

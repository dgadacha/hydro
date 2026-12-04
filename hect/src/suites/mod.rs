//! Every conformance test, by suite.

pub mod assets;
pub mod build;
pub mod controls;
pub mod core;
pub mod identity;
pub mod logic;
pub mod play;
pub mod time;
pub mod world;

use crate::model::TestDef;

/// Every registered test, controls included, in a stable order.
pub fn registry() -> Vec<TestDef> {
    let mut tests = Vec::new();
    tests.extend(core::tests());
    tests.extend(time::tests());
    tests.extend(play::tests());
    tests.extend(world::tests());
    tests.extend(identity::tests());
    tests.extend(logic::tests());
    tests.extend(assets::tests());
    tests.extend(build::tests());
    tests.extend(controls::tests());
    tests
}

pub fn find(id: &str) -> Option<TestDef> {
    registry().into_iter().find(|test| test.id == id)
}

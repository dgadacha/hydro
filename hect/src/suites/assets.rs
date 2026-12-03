//! Asset files: what happens with a broken one.

use crate::model::{Ctx, Stop, TestDef};

pub fn tests() -> Vec<TestDef> {
    vec![TestDef {
        id: "HECT-AST-002",
        suite: "assets",
        title: "The model reader reports a broken or truncated model file as an error, without crashing",
        timeout_s: 30,
        control: false,
        run: broken_models_are_reported,
    }]
}

fn broken_models_are_reported(ctx: &mut Ctx) -> Result<(), Stop> {
    let folder = ctx.fixture("broken-models")?;
    for file in ["garbage.glb", "truncated.glb"] {
        let path = folder.join(file);
        let bytes = std::fs::read(&path)
            .map_err(|error| Stop::Error(format!("{}: {error}", path.display())))?;
        let result = engine_core::model::animation_names(&bytes);
        let reported = matches!(&result, Err(message) if !message.is_empty());
        ctx.check(
            &format!("{file} is reported as an error"),
            reported,
            "Err(message)",
            format!("{result:?}"),
        );
    }
    Ok(())
}

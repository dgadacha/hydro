//! The screen an exported game opens on: "POWERED BY" above the Hydro
//! Engine logo, on a dark screen, fully shown for two seconds between a
//! fade in and a fade out. It cannot be skipped.
//!
//! The scene loads behind it while the game time is held, so that nothing
//! happens before the player sees the game. A project can turn it off
//! (`madeWithHydro`).

use bevy::asset::RenderAssetUsages;
use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
use bevy::prelude::*;
use bevy::ui::Val;

/// The logo, white letters on a transparent background.
const LOGO: &[u8] = include_bytes!("../../../docs/assets/brand/hydro-engine-on-dark.png");
/// Its size in pixels, for its proportions on screen.
const LOGO_SIZE: Vec2 = Vec2::new(1639.0, 419.0);
/// "POWERED BY", lettered like "ENGINE" in the logo, at the same scale
/// (`tools/gen_brand.py`).
const POWERED_BY: &[u8] = include_bytes!("../../../docs/assets/brand/hydro-powered-by.png");
const POWERED_BY_SIZE: Vec2 = Vec2::new(1158.0, 48.0);
const BACKGROUND: Color = Color::BLACK;

/// Seconds of each part of the screen.
const FADE_IN: f32 = 0.4;
/// Fully shown, at least.
const HOLD: f32 = 2.0;
const FADE_OUT: f32 = 0.4;

pub struct SplashPlugin;

impl Plugin for SplashPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, show_splash)
            .add_systems(Update, run_splash);
    }
}

/// The screen while it is shown.
#[derive(Component)]
struct Splash {
    /// Seconds since it appeared, in real time.
    age: f32,
    /// Seconds left of the fade out, once started.
    leaving: Option<f32>,
}

/// Everything of the screen that fades: "POWERED BY" and the logo.
#[derive(Component)]
struct Fades;

fn show_splash(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut time: ResMut<Time<Virtual>>,
) {
    // Nothing moves behind the screen.
    time.pause();
    let mut load = |bytes: &[u8]| {
        Image::from_buffer(
            bytes,
            ImageType::Extension("png"),
            CompressedImageFormats::NONE,
            true,
            ImageSampler::linear(),
            RenderAssetUsages::RENDER_WORLD,
        )
        .ok()
        .map(|image| images.add(image))
    };
    let logo = load(LOGO);
    let powered_by = load(POWERED_BY);
    // Points per pixel of the logo; "POWERED BY" uses the same, so that its
    // letters are exactly as big as those of "ENGINE".
    let scale = 520.0 / LOGO_SIZE.x;
    let image = |handle: Handle<Image>, size: Vec2| {
        (
            Fades,
            ImageNode {
                image: handle,
                color: Color::WHITE.with_alpha(0.0),
                ..default()
            },
            Node {
                width: Val::Px(size.x * scale),
                height: Val::Px(size.y * scale),
                ..default()
            },
        )
    };
    commands
        .spawn((
            Name::new("Powered by Hydro"),
            Splash {
                age: 0.0,
                leaving: None,
            },
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: Val::Px(28.0),
                ..default()
            },
            BackgroundColor(BACKGROUND),
            // Over the game's own interface.
            GlobalZIndex(i32::MAX),
        ))
        .with_children(|screen| {
            if let Some(powered_by) = powered_by {
                screen.spawn(image(powered_by, POWERED_BY_SIZE));
            }
            if let Some(logo) = logo {
                screen.spawn(image(logo, LOGO_SIZE));
            }
        });
}

fn run_splash(
    mut commands: Commands,
    real: Res<Time<Real>>,
    mut time: ResMut<Time<Virtual>>,
    mut screens: Query<(Entity, &mut Splash, &mut BackgroundColor)>,
    mut images: Query<&mut ImageNode, With<Fades>>,
) {
    let Ok((entity, mut splash, mut background)) = screens.single_mut() else {
        return;
    };
    let step = real.delta_secs().min(0.1);
    splash.age += step;
    if splash.leaving.is_none() && splash.age >= FADE_IN + HOLD {
        splash.leaving = Some(FADE_OUT);
        // The game starts as the screen fades: it is seen arriving.
        time.unpause();
    }
    let (content, screen) = match splash.leaving.as_mut() {
        None => ((splash.age / FADE_IN).min(1.0), 1.0),
        Some(left) => {
            *left -= step;
            if *left <= 0.0 {
                commands.entity(entity).despawn();
                return;
            }
            let shown = *left / FADE_OUT;
            (shown, shown)
        }
    };
    background.0 = BACKGROUND.with_alpha(screen);
    for mut image in &mut images {
        image.color = Color::WHITE.with_alpha(content);
    }
}

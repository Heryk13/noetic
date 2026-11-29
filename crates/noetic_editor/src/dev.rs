//! Tools for working on the editor, built only with the `dev` feature: with
//! `NOETIC_SCREENSHOT=<file.png>` set, the editor saves a picture of its window and
//! quits, so a change to the UI can be looked at without someone at the screen.
use std::path::PathBuf;

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};

// ==== Config =================================================================

/// The environment variable that names the screenshot file.
const SCREENSHOT_ENV: &str = "NOETIC_SCREENSHOT";
/// Frames to wait before the picture, so the layout has settled and the fonts loaded.
const SCREENSHOT_AFTER_FRAMES: u32 = 30;
/// Frames to wait for the file before giving up and quitting anyway.
const GIVE_UP_AFTER_FRAMES: u32 = 300;

// ==== Plugin =================================================================

/// Takes the screenshot when the environment asks for one.
pub(super) fn plugin(app: &mut App) {
    let Some(path) = std::env::var_os(SCREENSHOT_ENV).map(PathBuf::from) else {
        return;
    };
    // an old picture at the path would end the run before the new one is taken
    let _ = std::fs::remove_file(&path);
    app.insert_resource(ScreenshotTo { path, frames: 0 })
        .add_systems(Last, take_screenshot);
}

// ==== Resources ==============================================================

/// Where the screenshot goes and how many frames have passed.
#[derive(Resource)]
struct ScreenshotTo {
    path: PathBuf,
    frames: u32,
}

// ==== Systems ================================================================

/// Asks for the picture once the editor has drawn a few frames, then quits once the
/// file is on disk.
fn take_screenshot(
    mut commands: Commands,
    mut shot: ResMut<ScreenshotTo>,
    mut exit: MessageWriter<AppExit>,
) {
    shot.frames += 1;
    if shot.frames == SCREENSHOT_AFTER_FRAMES {
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(shot.path.clone()));
    }
    if shot.path.exists() || shot.frames > GIVE_UP_AFTER_FRAMES {
        exit.write(AppExit::Success);
    }
}

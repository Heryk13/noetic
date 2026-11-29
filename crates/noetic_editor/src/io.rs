//! MOD-038 Species files (FIO-01): the Export dialog (DLG-02) shows the
//! `.noetic.ron` of a species, copies it to the clipboard or saves it where the user
//! picks.
use std::path::Path;

use bevy::clipboard::Clipboard;
use bevy::feathers::theme::{ThemeBackgroundColor, ThemeBorderColor};
use bevy::feathers::tokens;
use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use noetic::noetic_core::io::{export_species, file_name};

use crate::i18n::tr;
use crate::project::Project;
use crate::shell::{CloseDialog, DialogRequest, DialogRoot, ToastRequest};
use crate::theme::{DIALOG_Z, Tooltip, UiItem, button, readout, text_dim, tool_button};

// ==== Config =================================================================

/// The width of a dialog, the space inside it and between its parts, and its line.
const DIALOG_W_PX: f32 = 560.0;
const PAD_PX: f32 = 16.0;
const GAP_PX: f32 = 10.0;
const LINE_PX: f32 = 1.0;
/// How tall the preview of a file may grow before it is cut.
const PREVIEW_H_PX: f32 = 360.0;
/// How dark the window behind a dialog goes.
const BACKDROP: Color = Color::srgba(0.0, 0.0, 0.0, 0.5);

// ==== Plugin =================================================================

/// Builds the file dialogs the editor asks for.
pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, open_export_dialog)
        .add_observer(export_on_click);
}

// ==== Components =============================================================

/// The species file the Export dialog shows: its file name and its text.
#[derive(Component, Debug, Clone, PartialEq, Eq, Default)]
struct ExportedFile {
    name: String,
    text: String,
}

/// What a button of the Export dialog does.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
enum ExportAction {
    /// DLG-02-03 Copies the file to the clipboard.
    #[default]
    Copy,
    /// DLG-02-04 Saves the file where the user picks.
    Save,
}

// ==== Systems ================================================================

/// API-APP-003, API-IO-001 Opens the Export dialog asked for, in place of any dialog
/// shown: the species written as its file, ready to copy or save.
fn open_export_dialog(
    mut commands: Commands,
    mut requests: MessageReader<DialogRequest>,
    project: Res<Project>,
    shown: Query<Entity, With<DialogRoot>>,
    mut toasts: MessageWriter<ToastRequest>,
) {
    for request in requests.read() {
        let DialogRequest::Export(name) = request else {
            continue;
        };
        let Some(species) = project.species.get(name) else {
            continue;
        };
        let text = match export_species(species) {
            Ok(text) => text,
            Err(error) => {
                error!("the species {name} does not export: {error}");
                toasts.write(ToastRequest {
                    words: tr("MSG-026")
                        .replace("{file}", &file_name(name))
                        .replace("{reason}", &error.to_string()),
                    undo: None,
                });
                continue;
            }
        };
        for dialog in &shown {
            commands.entity(dialog).despawn();
        }
        let file = ExportedFile {
            name: file_name(name),
            text,
        };
        commands
            .spawn_scene(export_dialog(file.name.clone(), file.text.clone()))
            .insert(file);
    }
}

/// API-IO-006, API-IO-007 A button of the Export dialog was clicked: the file goes
/// to the clipboard, or to where the user picks in the Save dialog of the system.
fn export_on_click(
    activate: On<Activate>,
    actions: Query<&ExportAction>,
    files: Query<&ExportedFile>,
    mut clipboard: ResMut<Clipboard>,
    mut toasts: MessageWriter<ToastRequest>,
) {
    let (Ok(action), Some(file)) = (actions.get(activate.entity), files.iter().next()) else {
        return;
    };
    let words = match action {
        ExportAction::Copy => match clipboard.set_text(file.text.clone()) {
            Ok(()) => tr("MSG-017").to_string(),
            Err(error) => {
                warn!("the clipboard took nothing: {error:?}");
                tr("MSG-028").to_string()
            }
        },
        ExportAction::Save => {
            // ponytail: the Save dialog of the system blocks the editor while it is
            // open; rfd's AsyncFileDialog if a frozen frame ever matters
            let picked = rfd::FileDialog::new()
                .set_file_name(&file.name)
                .add_filter(tr("DLG-02.filter"), &["ron"])
                .save_file();
            let Some(path) = picked else {
                return;
            };
            match save_whole(&path, &file.text) {
                Ok(()) => tr("DLG-02.saved").replace("{file}", &path.display().to_string()),
                Err(error) => tr("MSG-026")
                    .replace("{file}", &path.display().to_string())
                    .replace("{reason}", &error.to_string()),
            }
        }
    };
    toasts.write(ToastRequest { words, undo: None });
}

// ==== Helpers ================================================================

/// API-IO-007 step 1 Writes `text` to `path` whole or not at all: to a file beside it
/// first, then renamed over it, so a failed write never leaves half a file.
fn save_whole(path: &Path, text: &str) -> std::io::Result<()> {
    let mut beside = path.as_os_str().to_owned();
    beside.push(".part");
    std::fs::write(&beside, text)?;
    std::fs::rename(&beside, path)
}

// ---- scenes -----------------------------------------------------------------

/// DLG-02 The Export dialog over a dimmed window: the file name, its text, and the
/// Copy and Save buttons.
fn export_dialog(name: String, text: String) -> impl Scene {
    bsn! {
        DialogRoot
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
        }
        BackgroundColor(BACKDROP)
        GlobalZIndex(DIALOG_Z)
        Children [
            Node {
                width: px(DIALOG_W_PX),
                flex_direction: FlexDirection::Column,
                row_gap: px(GAP_PX),
                padding: UiRect::all(px(PAD_PX)),
                border: UiRect::all(px(LINE_PX)),
            }
            ThemeBackgroundColor(tokens::DIALOG_BG)
            ThemeBorderColor(tokens::DIALOG_BORDER)
            Children [
                Node { align_items: AlignItems::Center }
                Children [
                    @text_dim("DLG-02.title")
                    Node { flex_grow: 1.0 }
                    --
                    @tool_button("DLG-02.close")
                    #btnCloseExport
                    UiItem("DLG-02-05")
                    Tooltip
                    CloseDialog
                ]
                --
                @readout()
                #lblFileName
                UiItem("DLG-02-01")
                Text(name)
                --
                Node {
                    max_height: px(PREVIEW_H_PX),
                    overflow: Overflow::clip(),
                    padding: UiRect::all(px(GAP_PX)),
                }
                ThemeBackgroundColor(tokens::TEXT_INPUT_BG)
                Children [
                    @readout()
                    #txtRonPreview
                    UiItem("DLG-02-02")
                    Text(text)
                ]
                --
                Node {
                    column_gap: px(GAP_PX),
                    justify_content: JustifyContent::End,
                }
                Children [
                    @button("DLG-02-04.label", false)
                    #btnSaveRon
                    UiItem("DLG-02-04")
                    Tooltip
                    ExportAction::Save
                    --
                    @button("DLG-02-03.label", true)
                    #btnCopyRon
                    UiItem("DLG-02-03")
                    Tooltip
                    ExportAction::Copy
                ]
            ]
        ]
    }
}

// ==== Tests ==================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::testing::assert_controls_explained;

    /// UT-034 The buttons of the Export dialog carry their External Design item and a
    /// tooltip, with their words in the table.
    #[test]
    fn every_export_control_has_an_item_and_a_tooltip() {
        assert_controls_explained(export_dialog(String::new(), String::new()));
    }

    // ---- save_whole ---------------------------------------------------------

    /// UT-142 A saved file holds the whole text and nothing is left beside it.
    #[test]
    fn a_saved_file_is_whole_and_leaves_nothing_beside() {
        let dir = std::env::temp_dir().join("noetic_ut_142");
        let _ = std::fs::remove_dir_all(&dir);
        if let Err(error) = std::fs::create_dir_all(&dir) {
            panic!("the test folder is made: {error}");
        }
        let path = dir.join("rabbit.noetic.ron");
        let saved = save_whole(&path, "first").and_then(|()| save_whole(&path, "second"));
        assert!(saved.is_ok(), "{saved:?}");
        assert_eq!(
            std::fs::read_to_string(&path).ok().as_deref(),
            Some("second")
        );
        let files = std::fs::read_dir(&dir).map(Iterator::count).ok();
        assert_eq!(files, Some(1));
    }
}

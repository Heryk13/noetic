//! Every word the editor shows, looked up by key (RES-11). A key names one place in the
//! UI: the External Design item and what part of it (`SCR-01-16.label`), so a language
//! may word two places apart even where English repeats itself. English is the UI
//! language; another language adds a table beside it.

// ==== Text ===================================================================

/// The words for `key`, or the key itself when the table lacks it, so a missing entry
/// shows up on screen instead of crashing the editor.
pub(crate) fn tr(key: &str) -> &str {
    english(key).unwrap_or(key)
}

// ==== English ================================================================

/// The English table. A key written twice is an unreachable pattern, which
/// `just check` fails on.
fn english(key: &str) -> Option<&'static str> {
    Some(match key {
        // ---- SCR-01 main window ---------------------------------------------
        "SCR-01-02.label" => "noetic · Living fauna",
        "SCR-01-07.label" => "Project",
        "SCR-01-07.title" => "Project panel",
        "SCR-01-07.what" => "Shows or hides the species and activities list on the left.",
        "SCR-01-07.effect" => "Shortcut: Ctrl + B",
        "SCR-01-08.label" => "Details",
        "SCR-01-08.title" => "Details",
        "SCR-01-08.what" => "Shows or hides the right panel, with details of what is selected.",
        "SCR-01-08.effect" => "Shortcut: Ctrl + I",
        "SCR-01-12.label" => "Brain",
        "SCR-01-12.title" => "Brain",
        "SCR-01-12.what" => {
            "Build the species behavior by connecting blocks: danger, reactions and activities."
        }
        "SCR-01-12.effect" => "Every animal of this species, live.",
        "SCR-01-13.label" => "World",
        "SCR-01-13.title" => "World",
        "SCR-01-13.what" => {
            "Top-down 2D playground where the animals live with the current behavior."
        }
        "SCR-01-13.effect" => "Nothing is saved here; it is for testing.",
        "SCR-01-16.label" => "Project",
        "SCR-01-17.label" => "‹",
        "SCR-01-17.title" => "Collapse panel",
        "SCR-01-17.what" => "Hides the project panel.",
        "SCR-01-17.effect" => "Shortcut: Ctrl + B",
        "SCR-01-19.label" => "Details",
        "SCR-01-20.label" => "›",
        "SCR-01-20.title" => "Collapse panel",
        "SCR-01-20.what" => "Hides the details panel.",
        "SCR-01-20.effect" => "Shortcut: Ctrl + I",
        // ---- screens --------------------------------------------------------
        "SCR-02.name" => "Brain",
        "SCR-05.name" => "World",
        _ => return None,
    })
}

// ==== Tests ==================================================================

#[cfg(test)]
mod tests {
    use super::*;

    // ---- tr -----------------------------------------------------------------

    /// UT-104 A key the table has reads as its words, and one it lacks reads as the
    /// key itself.
    #[test]
    fn a_missing_key_reads_as_itself() {
        assert_eq!(tr("SCR-01-16.label"), "Project");
        assert_eq!(tr("SCR-99-99.label"), "SCR-99-99.label");
    }
}

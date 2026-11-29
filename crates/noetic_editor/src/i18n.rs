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

/// The words for `key` with `{n}` replaced by `n`, such as "4 animals".
pub(crate) fn tr_n(key: &str, n: usize) -> String {
    tr(key).replace("{n}", &n.to_string())
}

// ==== English ================================================================

/// The English table. A key written twice is an unreachable pattern, which
/// `just check` fails on.
fn english(key: &str) -> Option<&'static str> {
    Some(match key {
        // ---- SCR-01 main window ---------------------------------------------
        "SCR-01-02.label" => "noetic · Living fauna",
        "SCR-01-03.pause" => "Pause",
        "SCR-01-03.run" => "Run",
        "SCR-01-03.title" => "Run / Pause",
        "SCR-01-03.what" => "Freezes or releases world time and all animals.",
        "SCR-01-03.effect" => "While paused you can still select and inspect. Shortcut: Space",
        "SCR-01-04.label" => "Step",
        "SCR-01-04.title" => "Step",
        "SCR-01-04.what" => "Pauses and advances 1/10 of a second.",
        "SCR-01-04.effect" => "Good for watching a decision happen, frame by frame.",
        "SCR-01-05.half" => "½×",
        "SCR-01-05.one" => "1×",
        "SCR-01-05.four" => "4×",
        "SCR-01-05.sixteen" => "16×",
        "SCR-01-05.title" => "Speed",
        "SCR-01-05.what" => "Speeds up the day and the animals together.",
        "SCR-01-05.effect" => "Use 4× or 16× to watch needs rise and the daily routine.",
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
        "SCR-01-21.running" => "Running",
        "SCR-01-21.paused" => "Paused",
        "SCR-01-21.animals" => "{n} animals",
        "SCR-01-21.species" => "{n} species",
        // ---- SCR-05 world ---------------------------------------------------
        "SCR-05-01.label" => "Select",
        "SCR-05-01.title" => "Select tool",
        "SCR-05-01.what" => "Click an animal to inspect it; drag the background to pan.",
        "SCR-05-01.effect" => "A click on nothing clears the selection.",
        "SCR-05-02.label" => "Player",
        "SCR-05-02.title" => "Test player tool",
        "SCR-05-02.what" => "Places a test player the animals can see and fear.",
        "SCR-05-02.effect" => "Drag it to make it walk or run; in tall grass it hides.",
        "SCR-05-04.label" => "Food",
        "SCR-05-04.title" => "Food tool",
        "SCR-05-04.what" => "Click to drop food.",
        "SCR-05-04.effect" => "Hungry animals go and eat it.",
        "SCR-05-05.label" => "Animal",
        "SCR-05-05.title" => "Add animal tool",
        "SCR-05-05.what" => "Click to add an animal of the species.",
        "SCR-05-05.effect" => "It is born with its own personality.",
        "SCR-05-09.select" => "Click an animal · drag to pan",
        "SCR-05-09.player" => "Click or drag to move the test player",
        "SCR-05-09.food" => "Click to drop food",
        "SCR-05-09.animal" => "Click to add an animal",
        "SCR-05-09.place" => "Click the map to place it · Ctrl+Z takes it back",
        "SCR-05-09.erase" => "Click an item to delete it",
        "SCR-05-13.out" => "−",
        "SCR-05-13.in" => "+",
        "SCR-05-13.title" => "Zoom in / out",
        "SCR-05-13.what" => "Zooms the world view.",
        "SCR-05-13.effect" => "The mouse wheel zooms too; drag the background to pan.",
        "SCR-05-14.label" => "Fit",
        "SCR-05-07.label" => "Edit world",
        "SCR-05-07.title" => "Edit world",
        "SCR-05-07.what" => "Switches to world edit mode.",
        "SCR-05-07.effect" => "The animals keep living while you change the terrain.",
        "SCR-05-14.title" => "View whole world",
        "SCR-05-14.what" => "Fits the whole map in the view.",
        "SCR-05-14.effect" => "Undoes every zoom and pan.",
        "SCR-05-15.label" => "Day",
        "SCR-05-15.morning" => "Morning",
        "SCR-05-15.noon" => "Noon",
        "SCR-05-15.afternoon" => "Afternoon",
        "SCR-05-15.night" => "Night",
        "SCR-05-15.title" => "Time shortcuts",
        "SCR-05-15.what" => "Jumps the clock to morning, noon, afternoon or night.",
        "SCR-05-15.effect" => "Changes the light and who is active.",
        "SCR-05-16.label" => "Minutes per day",
        "SCR-05-16.m5" => "5",
        "SCR-05-16.m10" => "10",
        "SCR-05-16.m20" => "20",
        "SCR-05-16.m40" => "40",
        "SCR-05-16.title" => "Day length",
        "SCR-05-16.what" => "How much real time a full day in the world lasts.",
        "SCR-05-16.effect" => "Short days show the routine faster. Activities keep the same speed.",
        "SCR-05-19.label" => "Animals",
        "SCR-05-19.row" => "…",
        "SCR-05-19.title" => "Animals of the species",
        "SCR-05-19.what" => "Every animal with what it is doing.",
        "SCR-05-19.effect" => "Click a row to select the animal.",
        // ---- SCR-06 animal inspector ---------------------------------------
        "SCR-06-02.label" => "Show on map",
        "SCR-06-02.title" => "Show on map",
        "SCR-06-02.what" => "Centers the camera on the animal.",
        "SCR-06-02.effect" => "Zooms in if the map is far out.",
        "SCR-06-03.label" => "×",
        "SCR-06-03.title" => "Deselect",
        "SCR-06-03.what" => "Clears the selection.",
        "SCR-06-03.effect" => "The inspector closes.",
        "SCR-06-05.choosing" => "Choosing what to do",
        "SCR-06-07.label" => "Needs",
        "SCR-06-07.hunger" => "Hunger",
        "SCR-06-07.thirst" => "Thirst",
        "SCR-06-07.fatigue" => "Fatigue",
        "SCR-06-07.fear" => "Fear",
        "SCR-06-07.safety" => "Safety",
        // ---- SCR-07 world edit mode -----------------------------------------
        "SCR-07-02.tree" => "Tree",
        "SCR-07-02.bush" => "Bush",
        "SCR-07-02.burrow" => "Burrow",
        "SCR-07-02.water" => "Pond",
        "SCR-07-02.mud" => "Mud",
        "SCR-07-02.cover" => "Tall grass",
        "SCR-07-02.food" => "Clover",
        "SCR-07-02.title" => "Place brushes",
        "SCR-07-02.what" => "Picks what a click on the map places.",
        "SCR-07-02.effect" => "Ctrl+Z takes the last one back.",
        "SCR-07-03.label" => "Erase",
        "SCR-07-03.title" => "Delete",
        "SCR-07-03.what" => "Click an item to delete it.",
        "SCR-07-03.effect" => "Undo with Ctrl+Z.",
        "SCR-07-04.label" => "Done",
        "SCR-07-04.title" => "Done",
        "SCR-07-04.what" => "Leaves edit mode.",
        "SCR-07-04.effect" => "Back to the test tools.",
        "SCR-07-06.label" => "Restore",
        "SCR-07-06.title" => "Restore default world",
        "SCR-07-06.what" => "Rebuilds the default map.",
        "SCR-07-06.effect" => "Undo available.",
        "SCR-07-07.label" => "Clear",
        "SCR-07-07.title" => "Clear terrain",
        "SCR-07-07.what" => "Removes every terrain item.",
        "SCR-07-07.effect" => "Undo available.",
        // ---- messages -------------------------------------------------------
        "MSG-001" => "That connection would create a loop.",
        "MSG-004" => "This block is fixed. Disconnect it if you do not want to use it.",
        "MSG-008" => "Now there are {item} (sum 100).",
        "MSG-009" => "{item} deleted.",
        "MSG-009.water" => "Pond",
        "MSG-009.food" => "Clover",
        "MSG-009.burrow" => "Burrow",
        "MSG-009.bush" => "Bush",
        "MSG-009.tree" => "Tree",
        "MSG-009.mud" => "Mud",
        "MSG-009.cover" => "Tall grass",
        "MSG-018.restored" => "World restored.",
        "MSG-018.cleared" => "Terrain cleared.",
        "MSG-022.label" => "Undo",
        "MSG-022.title" => "Undo",
        "MSG-022.what" => "Takes back what the message says was done.",
        "MSG-022.effect" => "Ctrl+Z does the same.",
        "MSG-023" => "{from} cannot connect to {to}.",
        "MSG-024" => "These blocks are already connected.",
        // ---- SCR-02 brain graph ---------------------------------------------
        "SCR-02-10.ok" => "All connected",
        "SCR-02-10.loose" => "{n} loose",
        "SCR-02-10.title" => "Graph status",
        "SCR-02-10.what" => "A check mark when every block is connected.",
        "SCR-02-10.effect" => "Loose blocks are left out of the exported brain.",
        "SCR-02-12.label" => "−",
        "SCR-02-12.title" => "Zoom out",
        "SCR-02-12.what" => "Zooms the graph out.",
        "SCR-02-12.effect" => "The mouse wheel zooms too; drag the background to pan.",
        "SCR-02-13.label" => "+",
        "SCR-02-13.title" => "Zoom in",
        "SCR-02-13.what" => "Zooms the graph in.",
        "SCR-02-13.effect" => "The mouse wheel zooms too; drag the background to pan.",
        "SCR-02-14.label" => "Fit",
        "SCR-02-14.title" => "Fit",
        "SCR-02-14.what" => "Fits all blocks in view.",
        "SCR-02-14.effect" => "Undoes every zoom and pan.",
        "SCR-02-15.label" => "Test in world",
        "SCR-02-15.title" => "Test in world",
        "SCR-02-15.what" => "Goes to the World area with this species.",
        "SCR-02-15.effect" => "The animals there run this brain.",
        "SCR-02-17.label" => "{item} · brain start",
        "SCR-02-17.title" => "Root block",
        "SCR-02-17.what" => "Start of the brain.",
        "SCR-02-17.effect" => "Always present, cannot be deleted.",
        "SCR-02-18.label" => "Threat > {n}",
        "SCR-02-18.title" => "Threat block",
        "SCR-02-18.what" => "Runs when fear passes the threshold.",
        "SCR-02-18.effect" => "Its outputs are the first reactions.",
        "SCR-02-19.label" => "Choose activity",
        "SCR-02-19.title" => "Choose activity block",
        "SCR-02-19.what" => "Scores every connected activity and runs the best one.",
        "SCR-02-19.effect" => "A little random variation keeps animals out of step.",
        "SCR-02-20.label" => "{item} · reaction",
        "SCR-02-20.title" => "Reaction block",
        "SCR-02-20.what" => "One reaction step.",
        "SCR-02-20.effect" => "Can branch to several next reactions with chances.",
        "SCR-02-21.label" => "{item} · {need} · {n} steps",
        "SCR-02-21.one" => "{item} · {need} · 1 step",
        "SCR-02-21.title" => "Activity block",
        "SCR-02-21.what" => "An activity with its driving need and its steps.",
        "SCR-02-21.effect" => "Choose runs it when its score is the best.",
        "SCR-02-23.label" => "{n}%",
        "SCR-02-23.title" => "Branch chance",
        "SCR-02-23.what" => "Chance of following this connection.",
        "SCR-02-23.effect" => "Shown only when a block has 2+ outputs.",
        "SCR-02-24.title" => "Output port",
        "SCR-02-24.what" => "Drag from here to an input port to connect.",
        "SCR-02-24.effect" => "Invalid connections are refused with a message.",
        "SCR-02-25.title" => "Input port",
        "SCR-02-25.what" => "Target of a connection.",
        "SCR-02-25.effect" => "Drag a connected end away to disconnect.",
        // ---- SCR-03 block details -------------------------------------------
        "SCR-03.less" => "−",
        "SCR-03.more" => "+",
        "SCR-03-02.label" => "Fear threshold",
        "SCR-03-02.title" => "Fear threshold",
        "SCR-03-02.what" => "Fear value (0–100) above which the threat branch runs.",
        "SCR-03-02.effect" => "Same value as Species › Mind; applies at once.",
        "SCR-03-03.label" => "First reaction",
        "SCR-03-03.title" => "Branch chances",
        "SCR-03-03.what" => "The chance of each first reaction.",
        "SCR-03-03.effect" => "Changing one re-balances the others so the total is always 100 %.",
        "SCR-03-05.label" => "Reaction type",
        "SCR-03-05.freeze" => "Freeze",
        "SCR-03-05.thump" => "Thump",
        "SCR-03-05.tail" => "Raise tail",
        "SCR-03-05.call" => "Alarm call",
        "SCR-03-05.flee" => "Flee",
        "SCR-03-05.hide" => "Hide",
        "SCR-03-05.sniff" => "Sniff hard",
        "SCR-03-05.charge" => "Face / charge",
        "SCR-03-05.takeoff" => "Take off",
        "SCR-03-05.title" => "Reaction type",
        "SCR-03-05.what" => "What the animal does at this step.",
        "SCR-03-05.effect" => "Replaces the reaction, keeping its connections.",
        "SCR-03-06.label" => "Then",
        "SCR-03-06.title" => "Next-reaction chances",
        "SCR-03-06.what" => "The chances of the next reactions.",
        "SCR-03-06.effect" => "Changing one re-balances the others so the total is always 100 %.",
        "SCR-03-07.label" => "Delete reaction",
        "SCR-03-07.title" => "Delete reaction",
        "SCR-03-07.what" => "Removes the block and its connections.",
        "SCR-03-07.effect" => "Undo available (toast).",
        "SCR-03-08.label" => "Random variation",
        "SCR-03-08.title" => "Random variation",
        "SCR-03-08.what" => "Adds noise to activity scores so animals are less predictable.",
        "SCR-03-08.effect" => "From 0 to 40 %.",
        "SCR-03-16.label" => "How it works",
        "SCR-03-16.body" => {
            "Drag from an output port to an input port to connect two blocks.
Drag a connected input away to disconnect it.
Click a block to see and change it here; Delete removes it.
Ctrl+Z undoes any change."
        }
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

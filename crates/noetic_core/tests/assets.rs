//! The built-in species files of `assets/` read and validate cleanly, so a game that
//! loads them never sees a warning.
use noetic_core::io::read_species;
use noetic_core::model::{GroupKind, LocomotionKind};

// ==== Tests ==================================================================

/// UT-095 The built-in rabbit reads with no error and no warning.
#[test]
fn the_built_in_rabbit_reads_cleanly() {
    let text = include_str!("../../../assets/rabbit.noetic.ron");
    let read = read_species(text);
    assert!(
        matches!(&read, Ok((species, warnings)) if species.species == "rabbit" && warnings.is_empty()),
        "{read:?}"
    );
}

/// UT-158 The built-in deer reads with no error and no warning, as a herd that follows
/// its leader.
#[test]
fn the_built_in_deer_reads_cleanly_as_a_herd() {
    let text = include_str!("../../../assets/deer.noetic.ron");
    let read = read_species(text);
    assert!(
        matches!(&read, Ok((species, warnings)) if species.species == "deer"
            && species.group == GroupKind::Group { leader: true }
            && warnings.is_empty()),
        "{read:?}"
    );
}

/// UT-164 The built-in bird reads with no error and no warning, as a flock that flies.
#[test]
fn the_built_in_bird_reads_cleanly_as_a_flock() {
    let text = include_str!("../../../assets/bird.noetic.ron");
    let read = read_species(text);
    assert!(
        matches!(&read, Ok((species, warnings)) if species.species == "bird"
            && species.group == GroupKind::Flock
            && species.locomotion.kind == LocomotionKind::Bird
            && warnings.is_empty()),
        "{read:?}"
    );
}

/// UT-173 The built-in boar reads with no error and no warning, as a band that follows
/// its leader and can fight.
#[test]
fn the_built_in_boar_reads_cleanly_as_a_fighting_band() {
    let text = include_str!("../../../assets/boar.noetic.ron");
    let read = read_species(text);
    assert!(
        matches!(&read, Ok((species, warnings)) if species.species == "boar"
            && species.group == GroupKind::Group { leader: true }
            && species.activities.contains_key("fight")
            && warnings.is_empty()),
        "{read:?}"
    );
}

//! The personality each animal is born with, drawn from its seed around the mean of
//! its species (ALG-09).
use crate::agent::TraitMap;
use crate::model::{PersonalityBase, Trait};
use crate::rng::Rng;

// ==== Config =================================================================

/// The mean of a trait the species leaves out (ALG-09).
const DEFAULT_TRAIT_MEAN: u8 = 50;
/// The highest value of a trait.
const TRAIT_MAX: f32 = 100.0;
/// The most quirks one animal is born with.
const MAX_QUIRKS: u32 = 2;

// ==== Systems ================================================================

/// API-IND-001 The traits of an animal born from `seed` (ALG-09): each trait in a
/// fixed order, its species mean plus up to its variation either way, rounded and
/// kept within 0–100; then one or two quirks from the species pool, none twice and
/// none from an empty pool. The same seed always gives the same animal.
pub fn generate_personality(
    personality: &PersonalityBase,
    quirk_pool: &[String],
    seed: u64,
) -> (TraitMap, Vec<String>) {
    let mut rng = Rng::seed(seed);
    let mut traits = TraitMap::default();
    for t in Trait::ALL {
        let mean = personality
            .base
            .get(&t)
            .copied()
            .unwrap_or(DEFAULT_TRAIT_MEAN);
        let spread = personality.variation.get(&t).copied().unwrap_or(0);
        let value = f32::from(mean) + f32::from(spread) * (2.0 * rng.unit() - 1.0);
        // within 0–100 after the clamp, so the cast never truncates
        traits[t] = value.round().clamp(0.0, TRAIT_MAX) as u8;
    }
    let mut pool: Vec<&String> = quirk_pool.iter().collect();
    let count = if pool.is_empty() {
        0
    } else {
        1 + rng.below(MAX_QUIRKS)
    };
    let mut quirks = Vec::new();
    for _ in 0..count {
        if pool.is_empty() {
            break;
        }
        let len = u32::try_from(pool.len()).unwrap_or(u32::MAX);
        let index = rng.below(len) as usize;
        quirks.push(pool.remove(index.min(pool.len() - 1)).clone());
    }
    (traits, quirks)
}

// ==== Tests ==================================================================

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

    /// A personality of `mean` ± `spread` on every trait.
    fn even(mean: u8, spread: u8) -> PersonalityBase {
        PersonalityBase {
            base: Trait::ALL.iter().map(|&t| (t, mean)).collect(),
            variation: Trait::ALL.iter().map(|&t| (t, spread)).collect(),
        }
    }

    // ---- generate_personality -----------------------------------------------

    /// UT-019 The same seed gives the same animal twice.
    #[test]
    fn the_same_seed_gives_the_same_animal() {
        let quirks = vec!["a".to_string(), "b".to_string(), "c".to_string()];
        let first = generate_personality(&even(50, 30), &quirks, 7);
        assert_eq!(first, generate_personality(&even(50, 30), &quirks, 7));
        assert!((1..=2).contains(&first.1.len()));
    }

    /// UT-020 A mean near the top with a wide spread never passes 100.
    #[test]
    fn traits_never_pass_100() {
        for seed in 0..200 {
            let (traits, _) = generate_personality(&even(95, 20), &[], seed);
            assert!(traits.values().all(|&v| v <= 100), "seed {seed}");
        }
    }

    /// UT-096 A trait the species leaves out is born at 50, and an empty pool gives
    /// no quirk.
    #[test]
    fn a_missing_trait_is_average_and_no_pool_no_quirk() {
        let personality = PersonalityBase {
            base: BTreeMap::new(),
            variation: BTreeMap::new(),
        };
        let (traits, quirks) = generate_personality(&personality, &[], 1);
        assert!(traits.values().all(|&v| v == DEFAULT_TRAIT_MEAN));
        assert!(quirks.is_empty());
    }
}

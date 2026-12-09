//! Canonical base settlement recipe catalog (`validation.md` §2).

use super::RecipeDef;

/// All 8 canonical fixture recipes (`validation.md` §2). Mods can register additional recipes.
#[must_use]
pub fn canonical_recipes() -> Vec<RecipeDef> {
    let r = |d: &str,
             st: &str,
             inp: &[(&str, u32)],
             out: &[(&str, u32)],
             w: u32,
             p: u64,
             req: Option<&str>| RecipeDef {
        definition: format!("noumena.base:{d}"),
        station_def: format!("noumena.base:{st}"),
        inputs: inp
            .iter()
            .map(|(k, v)| (format!("noumena.base:{k}"), *v))
            .collect(),
        outputs: out
            .iter()
            .map(|(k, v)| (format!("noumena.base:{k}"), *v))
            .collect(),
        work_units: w,
        operating_watts: p,
        required_research: req.map(|s| format!("noumena.base:{s}")),
    };
    vec![
        r(
            "stone_tool",
            "workbench",
            &[("stone", 2), ("timber", 1)],
            &[("stone_tool", 1)],
            60,
            0,
            None,
        ),
        r(
            "planks",
            "sawbench",
            &[("timber", 2)],
            &[("planks", 2)],
            60,
            0,
            None,
        ),
        r(
            "cooked_meal",
            "kitchen",
            &[("raw_grain", 1), ("raw_beans", 1)],
            &[("cooked_meal", 1)],
            120,
            0,
            None,
        ),
        r(
            "preserved_food",
            "kitchen",
            &[("raw_grain", 2)],
            &[("preserved_food", 1)],
            180,
            0,
            None,
        ),
        r(
            "ingot",
            "furnace",
            &[("ore", 2), ("fuel", 1)],
            &[("ingot", 1), ("slag", 1)],
            240,
            200,
            Some("metallurgy"),
        ),
        r(
            "metal_tool",
            "workbench",
            &[("ingot", 1), ("planks", 1)],
            &[("metal_tool", 1)],
            180,
            0,
            Some("metallurgy"),
        ),
        r(
            "cloth",
            "loom",
            &[("fiber", 2)],
            &[("cloth", 1)],
            120,
            0,
            None,
        ),
        r(
            "clothing",
            "tailoring_bench",
            &[("cloth", 2)],
            &[("clothing", 1)],
            240,
            0,
            None,
        ),
    ]
}

//! Typed IconId catalog, drop-in asset path manifest, and SDK item/structure mappings.

use noumena_mod_sdk::schema::{ItemKind, StructureKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum IconCategory {
    Item,
    Placeable,
    Interactable,
    Action,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IconMeta {
    pub id: IconId,
    pub key: &'static str,
    pub asset_path: &'static str,
    pub category: IconCategory,
}

macro_rules! define_icons {
    ($($variant:ident => ($cat:ident, $key:literal, $path:literal)),+ $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum IconId { $($variant),+ }
        pub const ICON_TABLE: &[IconMeta] = &[
            $(IconMeta {
                id: IconId::$variant,
                key: $key,
                asset_path: $path,
                category: IconCategory::$cat,
            }),+
        ];
    };
}

define_icons! {
    Stone => (Item, "noumena.base:item/stone", "icons/items/stone.png"),
    Ore => (Item, "noumena.base:item/ore", "icons/items/ore.png"),
    Timber => (Item, "noumena.base:item/timber", "icons/items/timber.png"),
    CutStone => (Item, "noumena.base:item/cut_stone", "icons/items/cut_stone.png"),
    Planks => (Item, "noumena.base:item/planks", "icons/items/planks.png"),
    Rations => (Item, "noumena.base:item/rations", "icons/items/rations.png"),
    Tool => (Item, "noumena.base:item/tool", "icons/items/tool.png"),
    Wall => (Placeable, "noumena.base:placeable/wall", "icons/placeables/wall.png"),
    Floor => (Placeable, "noumena.base:placeable/floor", "icons/placeables/floor.png"),
    Track => (Placeable, "noumena.base:placeable/track", "icons/placeables/track.png"),
    Door => (Placeable, "noumena.base:placeable/door", "icons/placeables/door.png"),
    StairUp => (Placeable, "noumena.base:placeable/stair_up", "icons/placeables/stair_up.png"),
    StairDown => (Placeable, "noumena.base:placeable/stair_down", "icons/placeables/stair_down.png"),
    Cot => (Placeable, "noumena.base:placeable/cot", "icons/placeables/cot.png"),
    Lantern => (Placeable, "noumena.base:placeable/lantern", "icons/placeables/lantern.png"),
    Workbench => (Interactable, "noumena.base:interactable/workbench", "icons/interactables/workbench.png"),
    Hearth => (Interactable, "noumena.base:interactable/hearth", "icons/interactables/hearth.png"),
    Chest => (Interactable, "noumena.base:interactable/chest", "icons/interactables/chest.png"),
    StockpileZone => (Interactable, "noumena.base:interactable/stockpile", "icons/interactables/stockpile.png"),
    GrowZone => (Interactable, "noumena.base:interactable/grow_plot", "icons/interactables/grow_plot.png"),
    HomeZone => (Interactable, "noumena.base:interactable/home_area", "icons/interactables/home_area.png"),
    RallyBanner => (Interactable, "noumena.base:interactable/rally", "icons/interactables/rally.png"),
    Pickaxe => (Action, "noumena.base:action/pickaxe", "icons/actions/pickaxe.png"),
    Axe => (Action, "noumena.base:action/axe", "icons/actions/axe.png"),
    Inspect => (Action, "noumena.base:action/inspect", "icons/actions/inspect.png"),
    Move => (Action, "noumena.base:action/move", "icons/actions/move.png"),
    Stop => (Action, "noumena.base:action/stop", "icons/actions/stop.png"),
    Hold => (Action, "noumena.base:action/hold", "icons/actions/hold.png"),
    Attack => (Action, "noumena.base:action/attack", "icons/actions/attack.png"),
    Patrol => (Action, "noumena.base:action/patrol", "icons/actions/patrol.png"),
    Gather => (Action, "noumena.base:action/gather", "icons/actions/gather.png"),
    Build => (Action, "noumena.base:action/build", "icons/actions/build.png"),
    Ability => (Action, "noumena.base:action/ability", "icons/actions/ability.png"),
    Mine => (Action, "noumena.base:action/mine", "icons/actions/mine.png"),
    Harvest => (Action, "noumena.base:action/harvest", "icons/actions/harvest.png"),
    Cancel => (Action, "noumena.base:action/cancel", "icons/actions/cancel.png"),
    Craft => (Action, "noumena.base:action/craft", "icons/actions/craft.png"),
    Pack => (Action, "noumena.base:action/pack", "icons/actions/pack.png"),
    FocusColony => (Action, "noumena.base:action/focus", "icons/actions/focus.png"),
}

impl IconId {
    #[must_use]
    pub const fn meta(self) -> IconMeta {
        ICON_TABLE[self as usize]
    }

    #[must_use]
    pub const fn from_item(item: ItemKind) -> Self {
        match item {
            ItemKind::Stone => Self::Stone,
            ItemKind::Ore => Self::Ore,
            ItemKind::Timber => Self::Timber,
            ItemKind::CutStone => Self::CutStone,
            ItemKind::Planks => Self::Planks,
            ItemKind::Rations => Self::Rations,
            ItemKind::Tool => Self::Tool,
        }
    }

    #[must_use]
    pub const fn from_structure(structure: StructureKind) -> Self {
        match structure {
            StructureKind::Wall => Self::Wall,
            StructureKind::Floor => Self::Floor,
            StructureKind::StairUp => Self::StairUp,
            StructureKind::StairDown => Self::StairDown,
            StructureKind::Cot => Self::Cot,
            StructureKind::Workbench => Self::Workbench,
            StructureKind::Lantern => Self::Lantern,
            StructureKind::Track => Self::Track,
            StructureKind::Chest => Self::Chest,
            StructureKind::Hearth => Self::Hearth,
            StructureKind::Door => Self::Door,
        }
    }
}

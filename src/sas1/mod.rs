//! Salt and Sanctuary save, catalog, skill tree, cosmetic and sprite formats.
pub mod catalog;
pub mod charclass;
pub mod char_def;
pub mod cosmetics;
pub mod dialog;
pub mod loot_names;
pub mod map;
pub mod names;
pub mod progression;
pub mod save_data;
pub mod skilltree;
pub mod skilltree_ext;
pub mod sprite;
pub mod texture_sheet;

pub use catalog::{
    LootCatalog, LootCategory, LootDef, MonsterCatalog, MonsterDef, MonsterDrop, UpgradePath,
};
pub use char_def::Sas1CharDef;
pub use dialog::{DialogCatalog, DialogNode, DialogOption, NpcDialog};
pub use progression::{
    ITEM_CLASS_NAMES, STARTING_CLASSES, StartingClass, class_for_unlocks, item_class_name,
};
pub use save_data::{
    Beast, Cosmetics, Equipment, EquippedLoot, INVENTORY_SLOTS, Item, LEGACY_INVENTORY_SLOTS,
    MonsterTier, RandSegment, RandomizerExt, SAVE_MAGIC, SaltOwner, SaltStatue, Sanctuary,
    SaveData, SaveSlot, Stats,
};
pub use skilltree::{SkillImg, SkillNode, SkillTreeCatalog};
pub use skilltree_ext::{
    SKILLTREE_EXT_FILE, SKILLTREE_SCHEMA_VERSION, SkillAffixExt, SkillNodeExt, SkillTreeExtFile,
    effective_max_level, extension_for_node, extension_key, parse_extension_key,
};
pub use texture_sheet::{SpriteCell, TextureSheet, TextureSheetCatalog};

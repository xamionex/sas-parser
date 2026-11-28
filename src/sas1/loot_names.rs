//! Human-readable names for Salt and Sanctuary loot categories, subtypes and raw value slots.
//! The tables mirror the constants and string switches in the game's `LootEdit.LootDef`.

pub const CATEGORY_NAMES: [&str; 8] = [
    "Weapon",
    "Shield",
    "Armor",
    "Ring",
    "Consumable",
    "Magic",
    "Key",
    "Material",
];

pub const CATEGORY_WEAPON: i32 = 0;
pub const CATEGORY_SHIELD: i32 = 1;
pub const CATEGORY_ARMOR: i32 = 2;
pub const CATEGORY_RING: i32 = 3;
pub const CATEGORY_CONSUMABLE: i32 = 4;
pub const CATEGORY_MAGIC: i32 = 5;
pub const CATEGORY_KEY: i32 = 6;
pub const CATEGORY_MATERIAL: i32 = 7;

pub fn category_name(category: i32) -> &'static str {
    CATEGORY_NAMES
        .get(category.max(0) as usize)
        .copied()
        .unwrap_or("Unknown")
}

const WEAPON_TYPES: [&str; 22] = [
    "Dagger",
    "Sword",
    "Hammer",
    "Axe",
    "Spear",
    "Halberd",
    "Greatsword",
    "Greathammer",
    "Bow",
    "Crossbow",
    "Staff",
    "Whip",
    "Greataxe",
    "Poleaxe",
    "Flintlock",
    "Torch (Light)",
    "Wand",
    "Greatscissor",
    "Gunblade",
    "Whipsword",
    "Longsword",
    "Chain Whip",
];

const SHIELD_TYPES: [&str; 6] = ["Buckler", "Heater", "Kite", "Tower", "1h Hack", "Round"];

const ARMOR_TYPES: [&str; 4] = ["Helm", "Chest", "Gloves", "Boots"];

/// The armor `loot_type` values, which double as the equipment slot an armor piece fits.
pub const ARMOR_TYPE_HELM: i32 = 0;
pub const ARMOR_TYPE_CHEST: i32 = 1;
pub const ARMOR_TYPE_GLOVES: i32 = 2;
pub const ARMOR_TYPE_BOOTS: i32 = 3;

/// Subtype name for weapons, shields and armor. Other categories have no subtype.
pub fn subtype_name(category: i32, loot_type: i32) -> &'static str {
    let table: &[&str] = match category {
        CATEGORY_WEAPON => &WEAPON_TYPES,
        CATEGORY_SHIELD => &SHIELD_TYPES,
        CATEGORY_ARMOR => &ARMOR_TYPES,
        _ => return "",
    };
    table.get(loot_type.max(0) as usize).copied().unwrap_or("")
}

/// Grouping label such as "Weapon - Sword", or just "Ring" when the category has no subtype.
pub fn type_label(category: i32, loot_type: i32) -> String {
    let category_label = category_name(category);
    match subtype_name(category, loot_type) {
        "" => category_label.to_string(),
        sub => format!("{category_label} - {sub}"),
    }
}

pub fn weapon_flag_name(flag: i32) -> &'static str {
    match flag {
        0 => "None",
        1 => "Fire",
        2 => "Lit",
        3 => "Poison",
        4 => "Frost",
        5 => "Holy",
        6 => "Arcane",
        7 => "HP Leech",
        8 => "MP Leech",
        9 => "Poise",
        10 => "Charm Move (Hack)",
        11 => "Charm Move2 (Hack)",
        12 => "Extra Salt",
        13 => "Extra Gold",
        14 => "Match All Buffs",
        15 => "Extra Reach",
        16 => "Piercing Bolts",
        17 => "HP Leech (Magic)",
        18 => "MP Leech (Magic)",
        19 => "Lesser Defilement",
        20 => "Fast Hitter (Magic)",
        21 => "Mana Cost++",
        _ => "",
    }
}

pub fn weapon_special_name(special: i32) -> &'static str {
    match special {
        0 => "None",
        1 => "Healing",
        2 => "Chain whip [Depr]",
        3 => "Extra blunt",
        4 => "Extra blades",
        5 => "Slow Hitter",
        6 => "Fast Hitter",
        7 => "Slide",
        8 => "Charm Move (hack)",
        9 => "Wood Staff",
        10 => "Chain whip / Extra Blunt [Depr]",
        11 => "Full Blunt",
        12 => "Full Blades",
        13 => "Faster Hitter",
        14 => "Slower Hitter",
        _ => "",
    }
}

pub fn armor_flag_name(flag: i32) -> &'static str {
    match flag {
        0 => "None",
        1 => "Robes",
        2 => "Mask helm",
        3 => "Fem2",
        4 => "Beard cover helm",
        5 => "Cape",
        6 => "Cape Fem2",
        7 => "Scarf",
        8 => "Scarf Fem2",
        9 => "Coat",
        10 => "Coat Fem2",
        11 => "Hat",
        12 => "Coat surcoat",
        13 => "Coat surcoat Fem2",
        14 => "Cape surcoat",
        15 => "Cape surcoat Fem2",
        16 => "Robes Fem2",
        _ => "",
    }
}

/// The `flags` field means something different per category, so the name depends on it.
pub fn flags_name(category: i32, flags: i32) -> &'static str {
    match category {
        CATEGORY_WEAPON | CATEGORY_MAGIC => weapon_flag_name(flags),
        CATEGORY_ARMOR => armor_flag_name(flags),
        _ => "",
    }
}

pub fn upgrade_material_name(upgrade: i32) -> &'static str {
    match upgrade {
        0 => "Normal",
        1 => "Kraekan",
        2 => "Red carbon",
        3 => "None",
        4 => "Blue drowned",
        5 => "Beastly",
        _ => "",
    }
}

const WEAPON_VALUES: [&str; 25] = [
    "Attack",
    "Strength scaling",
    "Dexterity scaling",
    "Wisdom scaling",
    "Magic scaling",
    "Primary requirement",
    "Secondary requirement",
    "Elemental percent",
    "Unused",
    "Special scaling",
    "Swoosh 1 red",
    "Swoosh 1 green",
    "Swoosh 1 blue",
    "Swoosh 1 alpha",
    "Swoosh 1 size",
    "Swoosh 2 red",
    "Swoosh 2 green",
    "Swoosh 2 blue",
    "Swoosh 2 alpha",
    "Swoosh 2 size",
    "Swoosh 3 red",
    "Swoosh 3 green",
    "Swoosh 3 blue",
    "Swoosh 3 alpha",
    "Swoosh 3 size",
];

const SHIELD_VALUES: [&str; 13] = [
    "Damage reduction",
    "Deflect",
    "Strike",
    "Fire",
    "Lightning",
    "Bladed",
    "Poison",
    "Holy",
    "Dark",
    "Primary requirement",
    "Secondary requirement",
    "Unused",
    "Unused",
];

const ARMOR_VALUES: [&str; 12] = [
    "Strike defense",
    "Fire defense",
    "Lightning defense",
    "Bladed defense",
    "Poison defense",
    "Holy defense",
    "Dark defense",
    "Poise",
    "Primary requirement",
    "Secondary requirement",
    "Unused",
    "Unused",
];

/// Label for one entry of a loot definition's `values` array, falling back to the index.
pub fn value_label(category: i32, index: usize) -> String {
    let named: Option<&str> = match category {
        CATEGORY_WEAPON => WEAPON_VALUES.get(index).copied(),
        CATEGORY_SHIELD => SHIELD_VALUES.get(index).copied(),
        CATEGORY_ARMOR => ARMOR_VALUES.get(index).copied(),
        CATEGORY_RING => ["Image", "Unused"].get(index).copied(),
        CATEGORY_CONSUMABLE => ["Use icon"].get(index).copied(),
        CATEGORY_MAGIC => ["Primary requirement", "Secondary requirement", "Mana cost"]
            .get(index)
            .copied(),
        CATEGORY_KEY | CATEGORY_MATERIAL => ["Unused"].get(index).copied(),
        _ => None,
    };
    named
        .map(str::to_string)
        .unwrap_or_else(|| format!("Value {index}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sas1::catalog::value_count;

    #[test]
    fn every_value_slot_has_a_name() {
        for category in 0..8 {
            for index in 0..value_count(category) {
                assert!(
                    !value_label(category, index).starts_with("Value "),
                    "category {category} slot {index} has no label"
                );
            }
        }
    }

    #[test]
    fn type_labels_group_by_subtype() {
        assert_eq!(type_label(CATEGORY_WEAPON, 1), "Weapon - Sword");
        assert_eq!(
            type_label(CATEGORY_ARMOR, ARMOR_TYPE_BOOTS),
            "Armor - Boots"
        );
        assert_eq!(type_label(CATEGORY_RING, 0), "Ring");
    }
}

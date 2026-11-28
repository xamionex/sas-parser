//! Starting classes and skill category ranks for Salt and Sanctuary.

/// One starting class from `ClassCatalog.PortableClass`.
/// The game stores only the two class skill unlocks in the save. The gear and base stats are applied once at character creation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StartingClass {
    pub name: &'static str,
    pub helm: &'static str,
    pub armor: &'static str,
    pub gloves: &'static str,
    pub boots: &'static str,
    /// Two loadout rows of three slots.
    pub loadout: [[&'static str; 3]; 2],
    pub consumables: [&'static str; 5],
    pub incantations: [&'static str; 5],
    pub rings: [&'static str; 2],
    pub starting_skills: [i32; 2],
    pub starting_level: i32,
}

const EMPTY_CONSUMABLES: [&str; 5] = ["", "", "", "", ""];
const EMPTY_INCANTATIONS: [&str; 5] = ["", "", "", "", ""];

pub const STARTING_CLASSES: [StartingClass; 8] = [
    StartingClass {
        name: "Knight",
        helm: "",
        armor: "stag_armor",
        gloves: "stag_gloves",
        boots: "stag_boots",
        loadout: [["sword", "shield_banner", ""], ["sword", "", ""]],
        consumables: EMPTY_CONSUMABLES,
        incantations: EMPTY_INCANTATIONS,
        rings: ["", ""],
        starting_skills: [0, 50],
        starting_level: 3,
    },
    StartingClass {
        name: "Mage",
        helm: "",
        armor: "mage_armor",
        gloves: "mage_gloves",
        boots: "mage_boots",
        loadout: [["shortsword", "wand_wood", "fire"], ["shortsword", "", ""]],
        consumables: EMPTY_CONSUMABLES,
        incantations: EMPTY_INCANTATIONS,
        rings: ["ring_mag_balance", ""],
        starting_skills: [42, 262],
        starting_level: 3,
    },
    StartingClass {
        name: "Paladin",
        helm: "paladin_helm",
        armor: "paladin_armor",
        gloves: "paladin_gloves",
        boots: "paladin_boots",
        loadout: [["mace", "shield_paladin", ""], ["mace", "", ""]],
        consumables: ["waterpot/5", "", "", "", ""],
        incantations: EMPTY_INCANTATIONS,
        rings: ["ring_hp", ""],
        starting_skills: [3, 50],
        starting_level: 3,
    },
    StartingClass {
        name: "Thief",
        helm: "thief_helm",
        armor: "thief_armor",
        gloves: "thief_gloves",
        boots: "thief_boots",
        loadout: [["dagger", "shield_wood", ""], ["dagger", "shield_1h", ""]],
        consumables: ["grenado/8", "throw_p_dagger/20", "", "", ""],
        incantations: EMPTY_INCANTATIONS,
        rings: ["", ""],
        starting_skills: [4, -1],
        starting_level: 2,
    },
    StartingClass {
        name: "Chef",
        helm: "chef_helm",
        armor: "chef_armor",
        gloves: "",
        boots: "chef_boots",
        loadout: [["mace_pot", "", ""], ["mace_pot", "shield_1h", ""]],
        consumables: ["throw_potato/14", "", "", "", ""],
        incantations: EMPTY_INCANTATIONS,
        rings: ["", ""],
        starting_skills: [-1, -1],
        starting_level: 1,
    },
    StartingClass {
        name: "Cleric",
        helm: "",
        armor: "cleric_armor",
        gloves: "",
        boots: "cleric_boots",
        loadout: [["dagger", "shield_cleric", ""], ["mace_flanged", "", ""]],
        consumables: ["buff_holy/3", "", "", "", ""],
        incantations: ["heal", "", "", "", ""],
        rings: ["ring_mp_moat", ""],
        starting_skills: [6, 36],
        starting_level: 3,
    },
    StartingClass {
        name: "Pauper",
        helm: "",
        armor: "tunic_armor",
        gloves: "rags_gloves",
        boots: "tunic_boots",
        loadout: [["axe", "shield_wood", ""], ["spear_pitchfork", "", ""]],
        consumables: ["firepot/3", "", "", "", ""],
        incantations: EMPTY_INCANTATIONS,
        rings: ["", ""],
        starting_skills: [-1, -1],
        starting_level: 1,
    },
    StartingClass {
        name: "Hunter",
        helm: "hunter_helm",
        armor: "hunter_armor",
        gloves: "hunter_gloves",
        boots: "hunter_boots",
        loadout: [["whip", "crossbow", "bolt/30"], ["shortsword", "", ""]],
        consumables: EMPTY_CONSUMABLES,
        incantations: EMPTY_INCANTATIONS,
        rings: ["", ""],
        starting_skills: [8, 13],
        starting_level: 3,
    },
];

/// Match the two class unlock node IDs against the starting classes.
/// Returns the index and class. Chef and Pauper both store `[-1, -1]`, so they are ambiguous and return `None`.
pub fn class_for_unlocks(unlocks: &[i32]) -> Option<(usize, &'static StartingClass)> {
    let first = unlocks.first().copied().unwrap_or(-1);
    let second = unlocks.get(1).copied().unwrap_or(-1);
    if first < 0 && second < 0 {
        return None;
    }
    STARTING_CLASSES.iter().enumerate().find(|(_, class)| {
        let [a, b] = class.starting_skills;
        (a == first && b == second) || (a == second && b == first)
    })
}

/// Names for the 30 `PlayerStats.itemClass` ranks.
/// The ranks are derived from the skill tree: each node raises its `type` rank.
pub const ITEM_CLASS_NAMES: [&str; 30] = [
    "Swordfighter",
    "Unused",
    "Berzerker",
    "Assassin",
    "Unused",
    "Defender",
    "Heavy Swordfighter",
    "Heavy Berzerker",
    "Heavy Macefighter",
    "Hunter",
    "Channeler",
    "Archer",
    "Marksman",
    "Gunner",
    "Pikeman",
    "Reaper",
    "Heavy Armor",
    "Fortified Strength",
    "Bolstered Dexterity",
    "Enhanced Magic",
    "Aged Wisdom",
    "Augmented Endurance",
    "Renewed Will",
    "Poultice Pouch",
    "Phial Sleeve",
    "Cleric",
    "Magic User",
    "Magus",
    "Light Armor",
    "Unused",
];

pub fn item_class_name(index: usize) -> &'static str {
    ITEM_CLASS_NAMES.get(index).copied().unwrap_or("Unknown")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mage_unlocks_match_mage() {
        let (index, class) = class_for_unlocks(&[42, 262]).unwrap();
        assert_eq!(index, 1);
        assert_eq!(class.name, "Mage");
    }

    #[test]
    fn knight_unlocks_match_knight() {
        let (_, class) = class_for_unlocks(&[0, 50]).unwrap();
        assert_eq!(class.name, "Knight");
    }

    #[test]
    fn empty_unlocks_are_ambiguous() {
        assert!(class_for_unlocks(&[-1, -1]).is_none());
        assert!(class_for_unlocks(&[]).is_none());
    }

    #[test]
    fn item_class_names_cover_all_ranks() {
        assert_eq!(item_class_name(0), "Swordfighter");
        assert_eq!(item_class_name(26), "Magic User");
        assert_eq!(item_class_name(29), "Unused");
        assert_eq!(item_class_name(30), "Unknown");
    }
}

//! Salt and Sacrifice character class sidecar (`rules/charclass.json`).
//!
//! The game builds its eight `CosmeticClass` entries in `ClassCatalog.Init`. This sidecar can
//! override those entries and append custom classes after them, keeping the same file name and
//! stable class keys used by the Salt and Sanctuary sidecar.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const SAS2_CHARCLASS_SCHEMA_VERSION: u32 = 1;
pub const SAS2_CHARCLASS_FILE: &str = "rules/charclass.json";
pub const SAS2_CHARCLASS_TITLE_COUNT: usize = 13;
pub const SAS2_CONSUMABLE_SLOTS: usize = 5;
pub const SAS2_STAT_COUNT: usize = 9;
pub const SAS2_STARTING_SKILL_SLOTS: usize = 3;

pub const SAS2_CHARCLASS_KEYS: [&str; 8] = [
    "assassin", "cleric", "fighter", "duelist", "highblade", "paladin", "ranger", "sage",
];

fn default_schema_version() -> u32 {
    SAS2_CHARCLASS_SCHEMA_VERSION
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Sas2ClassDef {
    /// 13 localized titles. Empty slots keep the game's vanilla localized name.
    #[serde(default)]
    pub titles: Vec<String>,
    #[serde(default)]
    pub helm: String,
    #[serde(default)]
    pub armor: String,
    #[serde(default)]
    pub gloves: String,
    #[serde(default)]
    pub boots: String,
    #[serde(default)]
    pub weapon: String,
    #[serde(default)]
    pub ranged: String,
    #[serde(default)]
    pub ammunition: String,
    #[serde(default)]
    pub ring1: String,
    #[serde(default)]
    pub ring2: String,
    #[serde(default)]
    pub amulet: String,
    #[serde(default)]
    pub dagger: String,
    /// Five quick-use consumable slots.
    #[serde(default)]
    pub consumables: Vec<String>,
    /// Starting stats: str, dex, vit, will, end, arcana, conviction, resolve, luck.
    #[serde(default)]
    pub stats: Vec<i32>,
    /// Three class skill unlock node ids. `-1` means the slot is empty.
    #[serde(default)]
    pub starting_skills: Vec<i32>,
}

impl Sas2ClassDef {
    pub fn is_empty(&self) -> bool {
        self.titles.iter().all(String::is_empty)
            && self.helm.is_empty()
            && self.armor.is_empty()
            && self.gloves.is_empty()
            && self.boots.is_empty()
            && self.weapon.is_empty()
            && self.ranged.is_empty()
            && self.ammunition.is_empty()
            && self.ring1.is_empty()
            && self.ring2.is_empty()
            && self.amulet.is_empty()
            && self.dagger.is_empty()
            && self.consumables.iter().all(String::is_empty)
            && self.stats.is_empty()
            && self.starting_skills.is_empty()
    }

    pub fn normalized(mut self) -> Self {
        self.titles.resize(SAS2_CHARCLASS_TITLE_COUNT, String::new());
        self.titles.truncate(SAS2_CHARCLASS_TITLE_COUNT);
        self.consumables.resize(SAS2_CONSUMABLE_SLOTS, String::new());
        self.consumables.truncate(SAS2_CONSUMABLE_SLOTS);
        self.stats.resize(SAS2_STAT_COUNT, 5);
        self.stats.truncate(SAS2_STAT_COUNT);
        self.starting_skills
            .resize(SAS2_STARTING_SKILL_SLOTS, -1);
        self.starting_skills
            .truncate(SAS2_STARTING_SKILL_SLOTS);
        self
    }

    /// Names of all 16 class loot slots in game `lootIdx` order.
    pub fn loot_names(&self) -> [String; 16] {
        [
            self.helm.clone(),
            self.armor.clone(),
            self.gloves.clone(),
            self.boots.clone(),
            self.weapon.clone(),
            self.ranged.clone(),
            self.ammunition.clone(),
            self.ring1.clone(),
            self.ring2.clone(),
            self.amulet.clone(),
            self.dagger.clone(),
            self.consumables.first().cloned().unwrap_or_default(),
            self.consumables.get(1).cloned().unwrap_or_default(),
            self.consumables.get(2).cloned().unwrap_or_default(),
            self.consumables.get(3).cloned().unwrap_or_default(),
            self.consumables.get(4).cloned().unwrap_or_default(),
        ]
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct NamedSas2ClassDef {
    #[serde(default)]
    pub key: String,
    #[serde(flatten)]
    pub class: Sas2ClassDef,
}

impl NamedSas2ClassDef {
    pub fn is_empty(&self) -> bool {
        self.key.trim().is_empty() || self.class.is_empty()
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Sas2CharacterClassesFile {
    #[serde(default = "default_schema_version")]
    pub schema_version: u32,
    /// Only vanilla classes different from the built-in table are stored, keyed by `SAS2_CHARCLASS_KEYS`.
    #[serde(default)]
    pub classes: BTreeMap<String, Sas2ClassDef>,
    /// New classes appended after the eight vanilla classes, in list order.
    #[serde(default)]
    pub custom_classes: Vec<NamedSas2ClassDef>,
}

impl Default for Sas2CharacterClassesFile {
    fn default() -> Self {
        Self {
            schema_version: SAS2_CHARCLASS_SCHEMA_VERSION,
            classes: BTreeMap::new(),
            custom_classes: Vec::new(),
        }
    }
}

impl Sas2CharacterClassesFile {
    pub fn parse(data: &[u8]) -> Result<Self, String> {
        if data.iter().all(|b| b.is_ascii_whitespace()) {
            return Ok(Self::default());
        }
        let mut file: Self = serde_json::from_slice(data)
            .map_err(|error| format!("{}: {error}", SAS2_CHARCLASS_FILE))?;
        if file.schema_version == 0 {
            file.schema_version = SAS2_CHARCLASS_SCHEMA_VERSION;
        }
        if file.schema_version > SAS2_CHARCLASS_SCHEMA_VERSION {
            return Err(format!(
                "{} schema_version {} is newer than supported version {}",
                SAS2_CHARCLASS_FILE, file.schema_version, SAS2_CHARCLASS_SCHEMA_VERSION
            ));
        }
        Ok(file)
    }

    pub fn prune_empty(&mut self) {
        self.classes.retain(|_, class| !class.is_empty());
        self.custom_classes.retain(|entry| !entry.is_empty());
        let mut seen = std::collections::HashSet::new();
        self.custom_classes
            .retain(|entry| seen.insert(entry.key.clone()));
    }

    pub fn to_json_bytes(&self) -> Result<Vec<u8>, String> {
        let mut clean = self.clone();
        clean.prune_empty();
        serde_json::to_vec_pretty(&clean)
            .map_err(|error| format!("Failed to serialize {}: {error}", SAS2_CHARCLASS_FILE))
    }
}

pub fn merge_sas2_charclasses(
    base: &mut Sas2CharacterClassesFile,
    overlay: &Sas2CharacterClassesFile,
) {
    for (key, class) in &overlay.classes {
        if class.is_empty() {
            base.classes.remove(key);
        } else {
            base.classes
                .insert(key.clone(), class.clone().normalized());
        }
    }
    for entry in &overlay.custom_classes {
        let key = entry.key.trim();
        if key.is_empty() {
            continue;
        }
        if entry.class.is_empty() {
            base.custom_classes.retain(|existing| existing.key != key);
            continue;
        }
        let mut entry = entry.clone();
        entry.key = key.to_string();
        entry.class = entry.class.normalized();
        if let Some(existing) = base.custom_classes.iter_mut().find(|item| item.key == key) {
            *existing = entry;
        } else {
            base.custom_classes.push(entry);
        }
    }
}

pub fn sas2_class_key(index: usize) -> Option<&'static str> {
    SAS2_CHARCLASS_KEYS.get(index).copied()
}

pub fn sas2_class_index(key: &str) -> Option<usize> {
    SAS2_CHARCLASS_KEYS
        .iter()
        .position(|candidate| candidate.eq_ignore_ascii_case(key))
}

fn class_def(
    name: &str,
    gear: [&str; 11],
    consumables: [&str; 5],
    stats: [i32; 9],
    starting_skills: [i32; 3],
) -> Sas2ClassDef {
    let mut titles = vec![String::new(); SAS2_CHARCLASS_TITLE_COUNT];
    titles[0] = name.to_string();
    Sas2ClassDef {
        titles,
        helm: gear[0].to_string(),
        armor: gear[1].to_string(),
        gloves: gear[2].to_string(),
        boots: gear[3].to_string(),
        weapon: gear[4].to_string(),
        ranged: gear[5].to_string(),
        ammunition: gear[6].to_string(),
        ring1: gear[7].to_string(),
        ring2: gear[8].to_string(),
        amulet: gear[9].to_string(),
        dagger: gear[10].to_string(),
        consumables: consumables.iter().map(|s| s.to_string()).collect(),
        stats: stats.to_vec(),
        starting_skills: starting_skills.to_vec(),
    }
    .normalized()
}

/// Vanilla Salt and Sacrifice class table, in `ClassCatalog.cosmeticClass` index order.
/// Index 2 is Fighter and index 3 is Duelist in the actual game data even though the decompiled
/// constants for those two indices are swapped.
pub fn default_class(index: usize) -> Sas2ClassDef {
    use class_values as V;
    match index {
        0 => class_def("Assassin", V::ASSASSIN_GEAR, V::EMPTY_CONSUMABLES, [5, 14, 7, 11, 9, 5, 5, 5, 9], [0, 18, 31]),
        1 => class_def("Cleric", V::CLERIC_GEAR, V::FOCUS_CONSUMABLE, [7, 6, 8, 6, 7, 5, 13, 10, 8], [17, 308, 48]),
        2 => class_def("Fighter", V::FIGHTER_GEAR, V::EMPTY_CONSUMABLES, [12, 6, 12, 6, 12, 5, 5, 5, 7], [12, 2, 215]),
        3 => class_def("Duelist", V::DUELIST_GEAR, V::EMPTY_CONSUMABLES, [6, 13, 9, 11, 6, 5, 5, 5, 10], [0, 21, 33]),
        4 => class_def("Highblade", V::HIGHBLADE_GEAR, V::EMPTY_CONSUMABLES, [6, 12, 12, 10, 8, 5, 5, 5, 7], [47, 20, 10]),
        5 => class_def("Paladin", V::PALADIN_GEAR, V::EMPTY_CONSUMABLES, [10, 5, 9, 6, 10, 5, 10, 10, 5], [10, 215, 308]),
        6 => class_def("Ranger", V::RANGER_GEAR, V::EMPTY_CONSUMABLES, [9, 12, 9, 10, 9, 5, 5, 5, 6], [24, 23, 28]),
        7 => class_def("Sage", V::SAGE_GEAR, V::FOCUS_CONSUMABLE, [6, 8, 7, 7, 8, 13, 5, 10, 6], [321, 26, 30]),
        _ => default_class(0),
    }
}

mod class_values {
    pub const EMPTY_CONSUMABLES: [&str; 5] = ["", "", "", "", ""];
    pub const FOCUS_CONSUMABLE: [&str; 5] = ["focus_potion", "", "", "", ""];
    pub const ASSASSIN_GEAR: [&str; 11] = [
        "assassin_helm", "assassin_armor", "assassin_gloves", "assassin_boots",
        "daggers_hunter", "throwing_dagger", "arrow", "", "", "", "dagger_base",
    ];
    pub const CLERIC_GEAR: [&str; 11] = [
        "cleric_helm", "cleric_armor", "cleric_gloves", "cleric_boots",
        "mace_simple", "crossbow_simple", "arrow", "", "", "", "dagger_base",
    ];
    pub const FIGHTER_GEAR: [&str; 11] = [
        "heavy_helm", "heavy_armor", "heavy_gloves", "heavy_boots",
        "vanguard_battleaxe", "throwing_axe", "arrow", "", "", "", "dagger_base",
    ];
    pub const DUELIST_GEAR: [&str; 11] = [
        "fencer_helm", "fencer_armor", "fencer_gloves", "fencer_boots",
        "rapier_steel", "crossbow_wood", "arrow", "", "", "", "dagger_base",
    ];
    pub const HIGHBLADE_GEAR: [&str; 11] = [
        "swordsman_helm", "swordsman_armor", "swordsman_gloves", "swordsman_boots",
        "katana_steel", "bow_simple", "arrow", "", "", "", "dagger_base",
    ];
    pub const PALADIN_GEAR: [&str; 11] = [
        "paladin_helm", "paladin_armor", "paladin_gloves", "paladin_boots",
        "vanguard_paladin", "throwing_axe", "arrow", "", "", "", "dagger_base",
    ];
    pub const RANGER_GEAR: [&str; 11] = [
        "thief_helm", "thief_armor", "thief_gloves", "thief_boots",
        "spear_wood", "bow_wood", "arrow", "", "", "", "dagger_base",
    ];
    pub const SAGE_GEAR: [&str; 11] = [
        "sage_helm", "sage_armor", "sage_gloves", "sage_boots",
        "stave_iron", "channeler_sage", "arrow", "", "", "", "dagger_base",
    ];
}

pub fn blank_custom_class() -> Sas2ClassDef {
    let mut class = Sas2ClassDef::default().normalized();
    class.titles[0] = "New Class".to_string();
    class.stats = vec![5; SAS2_STAT_COUNT];
    class.starting_skills = vec![-1; SAS2_STARTING_SKILL_SLOTS];
    class
}

pub fn effective_class(file: &Sas2CharacterClassesFile, index: usize) -> Sas2ClassDef {
    let Some(key) = sas2_class_key(index) else {
        return default_class(0);
    };
    file.classes
        .get(key)
        .cloned()
        .map(Sas2ClassDef::normalized)
        .unwrap_or_else(|| default_class(index))
}

/// All effective classes: the eight vanilla entries followed by custom classes in file order.
pub fn effective_classes(file: &Sas2CharacterClassesFile) -> Vec<Sas2ClassDef> {
    let mut out: Vec<Sas2ClassDef> = (0..SAS2_CHARCLASS_KEYS.len())
        .map(|index| effective_class(file, index))
        .collect();
    out.extend(
        file.custom_classes
            .iter()
            .filter(|entry| !entry.is_empty())
            .map(|entry| entry.class.clone().normalized()),
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_game_class_table() {
        let assassin = default_class(0);
        assert_eq!(assassin.titles[0], "Assassin");
        assert_eq!(assassin.armor, "assassin_armor");
        assert_eq!(assassin.weapon, "daggers_hunter");
        assert_eq!(assassin.ammunition, "arrow");
        assert_eq!(assassin.dagger, "dagger_base");
        assert_eq!(assassin.stats, vec![5, 14, 7, 11, 9, 5, 5, 5, 9]);
        assert_eq!(assassin.starting_skills, vec![0, 18, 31]);
        assert_eq!(default_class(2).titles[0], "Fighter");
        assert_eq!(default_class(3).titles[0], "Duelist");
        assert_eq!(default_class(7).consumables[0], "focus_potion");
        assert_eq!(sas2_class_index("Sage"), Some(7));
    }

    #[test]
    fn file_round_trips_and_merges_custom_and_removals() {
        let mut file = Sas2CharacterClassesFile::default();
        let mut assassin = default_class(0);
        assassin.armor = "hero_armor".to_string();
        file.classes.insert("assassin".to_string(), assassin.clone());
        let custom = NamedSas2ClassDef {
            key: "hero".to_string(),
            class: blank_custom_class(),
        };
        file.custom_classes.push(custom.clone());
        let bytes = file.to_json_bytes().unwrap();
        assert_eq!(Sas2CharacterClassesFile::parse(&bytes).unwrap(), file);

        let mut base = Sas2CharacterClassesFile::default();
        base.custom_classes.push(NamedSas2ClassDef {
            key: "old".to_string(),
            class: blank_custom_class(),
        });
        let mut overlay = Sas2CharacterClassesFile::default();
        overlay
            .classes
            .insert("assassin".to_string(), assassin.clone());
        overlay
            .classes
            .insert("cleric".to_string(), Sas2ClassDef::default());
        overlay.custom_classes.push(custom.clone());
        overlay.custom_classes.push(NamedSas2ClassDef {
            key: "old".to_string(),
            class: Sas2ClassDef::default(),
        });
        merge_sas2_charclasses(&mut base, &overlay);
        assert_eq!(base.classes["assassin"], assassin);
        assert!(!base.classes.contains_key("cleric"));
        assert_eq!(base.custom_classes, vec![custom]);
    }

    #[test]
    fn effective_classes_append_custom() {
        let mut file = Sas2CharacterClassesFile::default();
        let mut custom = blank_custom_class();
        custom.titles[0] = "Hero".to_string();
        file.custom_classes.push(NamedSas2ClassDef {
            key: "hero".to_string(),
            class: custom,
        });
        let classes = effective_classes(&file);
        assert_eq!(classes.len(), 9);
        assert_eq!(classes[8].titles[0], "Hero");
        assert_eq!(classes[4].titles[0], "Highblade");
    }
}

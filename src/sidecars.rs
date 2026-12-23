//! Shared sidecar contract models used by Resalinated, the loaders and the save editor.
//! Every file has a schema_version, deterministic BTreeMap ordering and defaults so older
//! fixtures load without missing-field errors.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

pub const SIDECAR_SCHEMA_VERSION: u32 = 1;

fn schema() -> u32 {
    SIDECAR_SCHEMA_VERSION
}

/// Affix and rule value expression AST. The text parser/validator lives in the app/loader.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ValueExpr {
    Number {
        value: f64,
    },
    Bool {
        value: bool,
    },
    Str {
        value: String,
    },
    Ident {
        name: String,
    },
    Unary {
        op: String,
        expr: Box<ValueExpr>,
    },
    Binary {
        op: String,
        left: Box<ValueExpr>,
        right: Box<ValueExpr>,
    },
    Ternary {
        cond: Box<ValueExpr>,
        then_expr: Box<ValueExpr>,
        else_expr: Box<ValueExpr>,
    },
    Call {
        name: String,
        #[serde(default)]
        args: Vec<ValueExpr>,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SpellDefsFile {
    #[serde(default = "schema")]
    pub schema_version: u32,
    #[serde(default)]
    pub spells: BTreeMap<String, Value>,
}

impl Default for SpellDefsFile {
    fn default() -> Self {
        Self { schema_version: SIDECAR_SCHEMA_VERSION, spells: BTreeMap::new() }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SpellScriptsFile {
    #[serde(default = "schema")]
    pub schema_version: u32,
    #[serde(default)]
    pub scripts: BTreeMap<String, Value>,
}

impl Default for SpellScriptsFile {
    fn default() -> Self {
        Self { schema_version: SIDECAR_SCHEMA_VERSION, scripts: BTreeMap::new() }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SpellAssetsFile {
    #[serde(default = "schema")]
    pub schema_version: u32,
    #[serde(default)]
    pub sheets: BTreeMap<String, SpellSheet>,
}

impl Default for SpellAssetsFile {
    fn default() -> Self {
        Self { schema_version: SIDECAR_SCHEMA_VERSION, sheets: BTreeMap::new() }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SpellSheet {
    #[serde(default)]
    pub texture: String,
    #[serde(default = "default_fps")]
    pub fps: f32,
    #[serde(default)]
    pub looping: bool,
    #[serde(default)]
    pub cells: Vec<SpellSheetCell>,
}

impl Default for SpellSheet {
    fn default() -> Self {
        Self { texture: String::new(), fps: 12.0, looping: false, cells: Vec::new() }
    }
}

fn default_fps() -> f32 {
    12.0
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SpellSheetCell {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub x: i32,
    #[serde(default)]
    pub y: i32,
    #[serde(default)]
    pub width: i32,
    #[serde(default)]
    pub height: i32,
    #[serde(default)]
    pub origin_x: f32,
    #[serde(default)]
    pub origin_y: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TextureListFile {
    #[serde(default = "schema")]
    pub schema_version: u32,
    #[serde(default)]
    pub textures: BTreeMap<String, TextureEntry>,
}

impl Default for TextureListFile {
    fn default() -> Self {
        Self { schema_version: SIDECAR_SCHEMA_VERSION, textures: BTreeMap::new() }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TextureEntry {
    #[serde(default)]
    pub file: String,
    #[serde(default)]
    pub description: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub sprite_reference: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ItemExtFile {
    #[serde(default = "schema")]
    pub schema_version: u32,
    #[serde(default)]
    pub items: BTreeMap<String, ItemExt>,
}

impl Default for ItemExtFile {
    fn default() -> Self {
        Self { schema_version: SIDECAR_SCHEMA_VERSION, items: BTreeMap::new() }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ItemExt {
    #[serde(default)]
    pub fields: BTreeMap<String, Value>,
    #[serde(default)]
    pub affixes: Vec<AffixDef>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AffixDef {
    #[serde(default)]
    pub eid: String,
    #[serde(default)]
    pub value: String,
    #[serde(default)]
    pub duration: String,
    #[serde(default)]
    pub property: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CharacterSheetFile {
    #[serde(default = "schema")]
    pub schema_version: u32,
    #[serde(default)]
    pub groups: BTreeMap<String, Value>,
}

impl Default for CharacterSheetFile {
    fn default() -> Self {
        Self { schema_version: SIDECAR_SCHEMA_VERSION, groups: BTreeMap::new() }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GlobalsFile {
    #[serde(default = "schema")]
    pub schema_version: u32,
    #[serde(default)]
    pub groups: BTreeMap<String, Value>,
}

impl Default for GlobalsFile {
    fn default() -> Self {
        Self { schema_version: SIDECAR_SCHEMA_VERSION, groups: BTreeMap::new() }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HitTableFile {
    #[serde(default = "schema")]
    pub schema_version: u32,
    #[serde(default)]
    pub triggers: BTreeMap<String, HitRow>,
}

impl Default for HitTableFile {
    fn default() -> Self {
        Self { schema_version: SIDECAR_SCHEMA_VERSION, triggers: BTreeMap::new() }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HitRow {
    pub damage_percent: f32,
    pub stagger_add: f32,
    pub stamina_cost: f32,
    pub stamina_cost_one_hand: f32,
    pub stamina_regen_freeze: f32,
}

impl Default for HitRow {
    fn default() -> Self {
        Self {
            damage_percent: 100.0,
            stagger_add: 0.0,
            stamina_cost: 0.0,
            stamina_cost_one_hand: 0.0,
            stamina_regen_freeze: 0.0,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CreedItemsFile {
    #[serde(default = "schema")]
    pub schema_version: u32,
    #[serde(default)]
    pub creeds: BTreeMap<String, CreedItem>,
}

impl Default for CreedItemsFile {
    fn default() -> Self {
        Self { schema_version: SIDECAR_SCHEMA_VERSION, creeds: BTreeMap::new() }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CreedItem {
    #[serde(default)]
    pub id: i32,
    #[serde(default)]
    pub alt_monster_str: String,
    #[serde(default)]
    pub consumables: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LetterScalingFile {
    #[serde(default = "schema")]
    pub schema_version: u32,
    #[serde(default)]
    pub entries: BTreeMap<String, f32>,
}

impl Default for LetterScalingFile {
    fn default() -> Self {
        Self { schema_version: SIDECAR_SCHEMA_VERSION, entries: BTreeMap::new() }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LootUpgradesFile {
    #[serde(default = "schema")]
    pub schema_version: u32,
    #[serde(default)]
    pub groups: BTreeMap<String, LootUpgradeGroup>,
}

impl Default for LootUpgradesFile {
    fn default() -> Self {
        Self { schema_version: SIDECAR_SCHEMA_VERSION, groups: BTreeMap::new() }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LootUpgradeGroup {
    #[serde(default)]
    pub materials: Vec<LootUpgradeMaterial>,
    #[serde(default)]
    pub items: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LootUpgradeMaterial {
    #[serde(default)]
    pub name: String,
    #[serde(default = "default_req_count", alias = "reqCount")]
    pub req_count: i32,
    #[serde(default, alias = "saltCost")]
    pub salt_cost: i32,
}

fn default_req_count() -> i32 {
    1
}

impl Default for LootUpgradeMaterial {
    fn default() -> Self {
        Self { name: String::new(), req_count: default_req_count(), salt_cost: 0 }
    }
}

/// SaS2 per subtype overrides. A missing field keeps the game's value.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct WeaponClass {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stamina_cost: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poise_damage: Option<f32>,
}

/// `weapons` is keyed by weapon subtype number or "unarmed", `ranged` by ranged subtype number.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WeaponClassesFile {
    #[serde(default = "schema")]
    pub schema_version: u32,
    #[serde(default)]
    pub weapons: BTreeMap<String, WeaponClass>,
    #[serde(default)]
    pub ranged: BTreeMap<String, WeaponClass>,
}

impl Default for WeaponClassesFile {
    fn default() -> Self {
        Self {
            schema_version: SIDECAR_SCHEMA_VERSION,
            weapons: BTreeMap::new(),
            ranged: BTreeMap::new(),
        }
    }
}

/// One mage slot of a SaS2 mission. A missing field keeps the game's value.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MageSlot {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mage: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tier: Option<i32>,
    /// The slot spawns nothing. Ignored for the mage a hunt needs.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub off: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub objective: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ambush_summon: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ambush_rage: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eye_seeker: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heart_seeker: Option<bool>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MageMission {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Keyed by the position of the mage in the mission.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub targets: BTreeMap<usize, MageSlot>,
}

/// Change to one of the mages the SaS2 gauntlet draws from.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GauntletMage {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mage: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub off: bool,
    /// In the pool without its named hunt.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub always: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MageGauntlet {
    /// Keyed by the vanilla mage.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub pool: BTreeMap<String, GauntletMage>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extra: Vec<String>,
    /// Start tier to the fixed mages of its rounds, both counted from 0.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub tiers: BTreeMap<i32, BTreeMap<usize, String>>,
}

impl MageGauntlet {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

/// SaS2 mage replacements. `missions` is keyed by mission name, `minions_from` maps a mage to the mage whose minions it summons.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MageSpawnsFile {
    #[serde(default = "schema")]
    pub schema_version: u32,
    #[serde(default)]
    pub missions: BTreeMap<String, MageMission>,
    #[serde(default)]
    pub minions_from: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "MageGauntlet::is_empty")]
    pub gauntlet: MageGauntlet,
}

impl Default for MageSpawnsFile {
    fn default() -> Self {
        Self {
            schema_version: SIDECAR_SCHEMA_VERSION,
            missions: BTreeMap::new(),
            minions_from: BTreeMap::new(),
            gauntlet: MageGauntlet::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RandomizerFile {
    #[serde(default = "schema")]
    pub schema_version: u32,
    #[serde(default)]
    pub seed: Option<i64>,
    #[serde(default)]
    pub settings: BTreeMap<String, Value>,
}

impl Default for RandomizerFile {
    fn default() -> Self {
        Self { schema_version: SIDECAR_SCHEMA_VERSION, seed: None, settings: BTreeMap::new() }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MapSidecarFile {
    #[serde(default = "schema")]
    pub schema_version: u32,
    #[serde(default)]
    pub maps: BTreeMap<String, String>,
}

impl Default for MapSidecarFile {
    fn default() -> Self {
        Self { schema_version: SIDECAR_SCHEMA_VERSION, maps: BTreeMap::new() }
    }
}

/// Merge a map sidecar: later entries replace earlier ones and empty values remove them.
pub fn merge_map<T: Clone>(
    base: &mut BTreeMap<String, T>,
    overlay: &BTreeMap<String, T>,
    empty: impl Fn(&T) -> bool,
) {
    for (key, value) in overlay {
        if empty(value) {
            base.remove(key);
        } else {
            base.insert(key.clone(), value.clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn value_expr_round_trips_nested_ast() {
        let expr = ValueExpr::Binary {
            op: "add".into(),
            left: Box::new(ValueExpr::Ident { name: "lvl".into() }),
            right: Box::new(ValueExpr::Ternary {
                cond: Box::new(ValueExpr::Binary {
                    op: "gt".into(),
                    left: Box::new(ValueExpr::Call { name: "str".into(), args: vec![] }),
                    right: Box::new(ValueExpr::Number { value: 10.0 }),
                }),
                then_expr: Box::new(ValueExpr::Number { value: 1.0 }),
                else_expr: Box::new(ValueExpr::Call {
                    name: "clamp".into(),
                    args: vec![ValueExpr::Number { value: 0.0 }],
                }),
            }),
        };
        let json = serde_json::to_string(&expr).unwrap();
        assert_eq!(serde_json::from_str::<ValueExpr>(&json).unwrap(), expr);
    }

    #[test]
    fn all_sidecars_round_trip_with_defaults() {
        macro_rules! round_trip {
            ($ty:ty) => {{
                let value = <$ty>::default();
                let json = serde_json::to_string(&value).unwrap();
                let parsed: $ty = serde_json::from_str(&json).unwrap();
                assert_eq!(parsed, value);
            }};
        }
        round_trip!(SpellDefsFile);
        round_trip!(SpellScriptsFile);
        round_trip!(SpellAssetsFile);
        round_trip!(TextureListFile);
        round_trip!(ItemExtFile);
        round_trip!(CharacterSheetFile);
        round_trip!(GlobalsFile);
        round_trip!(HitTableFile);
        round_trip!(CreedItemsFile);
        round_trip!(LetterScalingFile);
        round_trip!(LootUpgradesFile);
        round_trip!(RandomizerFile);
        round_trip!(WeaponClassesFile);
        round_trip!(MageSpawnsFile);
        round_trip!(MapSidecarFile);
    }

    #[test]
    fn frozen_contract_fixture_matches_models() {
        let value: Value =
            serde_json::from_str(include_str!("../tests/fixtures/sidecar_contract.json")).unwrap();
        let expr: ValueExpr = serde_json::from_value(value["value_expr"].clone()).unwrap();
        assert!(matches!(expr, ValueExpr::Binary { .. }));
        let row: HitRow = serde_json::from_value(value["hit_row"].clone()).unwrap();
        assert_eq!(row.stamina_cost, 12.0);
        let creed: CreedItem = serde_json::from_value(value["creed_item"].clone()).unwrap();
        assert_eq!(creed.id, 1);
        assert_eq!(creed.consumables.len(), 4);
        let entry: TextureEntry = serde_json::from_value(value["texture_entry"].clone()).unwrap();
        assert_eq!(entry.file, "spell_fire");
        let sheet: SpellSheet = serde_json::from_value(value["spell_sheet"].clone()).unwrap();
        assert_eq!(sheet.cells[0].width, 64);
    }

    #[test]
    fn loot_upgrade_group_parses_materials_and_item_targets() {
        let json = r#"{
            "materials": [
                { "name": "white_spark", "reqCount": 1, "saltCost": 250 },
                { "name": "white_flame", "req_count": 2, "saltCost": 500 }
            ],
            "items": ["sword"]
        }"#;
        let group: LootUpgradeGroup = serde_json::from_str(json).unwrap();
        assert_eq!(group.materials.len(), 2);
        assert_eq!(group.materials[0].req_count, 1);
        assert_eq!(group.materials[1].req_count, 2);
        assert_eq!(group.materials[1].salt_cost, 500);
        assert_eq!(group.items, vec!["sword"]);
    }

    #[test]
    fn character_sheet_groups_accept_objects_arrays_and_nested_points() {
        let json = r#"{
            "schema_version": 1,
            "groups": {
                "charStats": { "health": 120.0 },
                "deathRespawn": { "Respawn_StartingLocation": { "X": 1.0, "Y": 2.0 } },
                "charAffixes": [{ "eid": "NONE", "value": "0" }]
            }
        }"#;
        let sheet: CharacterSheetFile = serde_json::from_str(json).unwrap();
        assert_eq!(sheet.groups["charStats"]["health"], 120.0);
        assert_eq!(sheet.groups["deathRespawn"]["Respawn_StartingLocation"]["X"], 1.0);
        assert_eq!(sheet.groups["charAffixes"][0]["eid"], "NONE");
    }

    #[test]
    fn merge_map_removes_empty_entries() {
        let mut base = BTreeMap::new();
        base.insert("a".to_string(), 1);
        let mut overlay = BTreeMap::new();
        overlay.insert("a".to_string(), 0);
        overlay.insert("b".to_string(), 2);
        merge_map(&mut base, &overlay, |v| *v == 0);
        assert!(!base.contains_key("a"));
        assert_eq!(base.get("b"), Some(&2));
    }
}

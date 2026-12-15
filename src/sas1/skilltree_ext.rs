//! Salt and Sanctuary skill tree extension sidecar (`skilltree_ext.json`).
use super::skilltree::{NODE_TYPE_LUCK, NODE_TYPE_VIT, SkillNode, SkillTreeCatalog};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const SKILLTREE_EXT_FILE: &str = "skilltree_ext.json";
pub const SKILLTREE_SCHEMA_VERSION: u32 = 1;

fn default_schema_version() -> u32 {
    SKILLTREE_SCHEMA_VERSION
}

/// Extensions stored beside the binary skill tree override, keyed by node name or `name@index`.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct SkillTreeExtFile {
    #[serde(default = "default_schema_version")]
    pub schema_version: u32,
    #[serde(default)]
    pub nodes: BTreeMap<String, SkillNodeExt>,
}

impl Default for SkillTreeExtFile {
    fn default() -> Self {
        Self {
            schema_version: SKILLTREE_SCHEMA_VERSION,
            nodes: BTreeMap::new(),
        }
    }
}

impl SkillTreeExtFile {
    pub fn parse(data: &[u8]) -> Result<Self, String> {
        let mut file: Self = serde_json::from_slice(data)
            .map_err(|error| format!("{}: {error}", SKILLTREE_EXT_FILE))?;
        if file.schema_version == 0 {
            file.schema_version = SKILLTREE_SCHEMA_VERSION;
        }
        if file.schema_version > SKILLTREE_SCHEMA_VERSION {
            return Err(format!(
                "{} schema_version {} is newer than supported version {}",
                SKILLTREE_EXT_FILE, file.schema_version, SKILLTREE_SCHEMA_VERSION
            ));
        }
        Ok(file)
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.values().all(SkillNodeExt::is_empty)
    }

    /// Drop empty per-node entries so saved files only contain real extensions.
    pub fn prune_empty(&mut self) {
        self.nodes.retain(|_, node| !node.is_empty());
    }

    pub fn to_json_bytes(&self) -> Result<Vec<u8>, String> {
        let mut clean = self.clone();
        clean.prune_empty();
        serde_json::to_vec_pretty(&clean)
            .map_err(|error| format!("Failed to serialize {}: {error}", SKILLTREE_EXT_FILE))
    }
}

/// Extras for one node. `max_level` and `affixes` are optional.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct SkillNodeExt {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_level: Option<i32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub affixes: Vec<SkillAffixExt>,
}

impl SkillNodeExt {
    pub fn is_empty(&self) -> bool {
        self.max_level.is_none() && self.affixes.is_empty()
    }
}

/// One per-rank skill affix entry. Rank 1 applies on the first unlock, rank N on the Nth.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct SkillAffixExt {
    #[serde(default = "default_rank")]
    pub rank: i32,
    #[serde(default)]
    pub eid: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub value: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub duration: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub property: String,
}

fn default_rank() -> i32 {
    1
}

impl Default for SkillAffixExt {
    fn default() -> Self {
        Self {
            rank: 1,
            eid: String::new(),
            value: "0".to_string(),
            duration: "0".to_string(),
            property: "0".to_string(),
        }
    }
}

/// Later enabled presets replace earlier extensions for the same key.
pub fn merge_skilltree_ext(base: &mut SkillTreeExtFile, overlay: &SkillTreeExtFile) {
    for (name, node) in &overlay.nodes {
        if node.is_empty() {
            base.nodes.remove(name);
        } else {
            base.nodes.insert(name.clone(), node.clone());
        }
    }
}

/// True when more than one node in the catalog uses this name.
pub fn has_duplicate_name(catalog: &SkillTreeCatalog, name: &str) -> bool {
    catalog
        .nodes
        .iter()
        .filter(|node| node.name == name)
        .take(2)
        .count()
        > 1
}

/// Extension key for one node. Duplicate names use `name@index` so each node can be targeted
/// individually; unique names keep the plain node name.
pub fn extension_key(catalog: &SkillTreeCatalog, index: usize) -> Option<String> {
    let node = catalog.nodes.get(index)?;
    if has_duplicate_name(catalog, &node.name) {
        Some(format!("{}@{}", node.name, index))
    } else {
        Some(node.name.clone())
    }
}

/// Split `name@index` keys. Node names without a numeric suffix return `(key, None)`.
pub fn parse_extension_key(key: &str) -> (&str, Option<usize>) {
    if let Some((name, suffix)) = key.rsplit_once('@')
        && !name.is_empty()
        && !suffix.is_empty()
        && suffix.chars().all(|c| c.is_ascii_digit())
        && let Ok(index) = suffix.parse::<usize>()
    {
        return (name, Some(index));
    }
    (key, None)
}

/// Look up the extension that applies to a specific node. A `name@index` key wins over a
/// plain name key shared by all nodes with that name.
pub fn extension_for_node<'a>(
    ext: &'a SkillTreeExtFile,
    node: &SkillNode,
) -> Option<&'a SkillNodeExt> {
    let specific = format!("{}@{}", node.name, node.id);
    if let Some(entry) = ext.nodes.get(&specific) {
        return Some(entry);
    }
    ext.nodes.get(&node.name)
}

/// Effective max unlock rank for one node, honoring an extension override and extended stat types.
pub fn effective_max_level(node: &SkillNode, ext: &SkillTreeExtFile) -> i32 {
    if let Some(max) = extension_for_node(ext, node).and_then(|entry| entry.max_level)
        && max > 0
    {
        return max;
    }
    if node.cost > 1 {
        1
    } else if (17..=22).contains(&node.node_type)
        || node.node_type == NODE_TYPE_VIT
        || node.node_type == NODE_TYPE_LUCK
    {
        5
    } else {
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NODE_TYPE_STR: i32 = 17;

    fn catalog() -> SkillTreeCatalog {
        let node = |id, name: &str| SkillNode {
            id,
            name: name.to_string(),
            titles: vec![name.to_string(); 13],
            descriptions: vec![String::new(); 13],
            base_descriptions: vec![String::new(); 13],
            node_type: NODE_TYPE_STR,
            value: 1,
            cost: 1,
            parents: [-1, -1],
            loc_x: 0.0,
            loc_y: 0.0,
            img: 1,
        };
        SkillTreeCatalog {
            nodes: vec![node(0, "sword_1"), node(1, "dup"), node(2, "dup")],
            imgs: Vec::new(),
        }
    }

    #[test]
    fn keys_target_duplicates_and_leave_unique_names_plain() {
        let catalog = catalog();
        assert_eq!(extension_key(&catalog, 0).as_deref(), Some("sword_1"));
        assert_eq!(extension_key(&catalog, 1).as_deref(), Some("dup@1"));
        assert_eq!(extension_key(&catalog, 2).as_deref(), Some("dup@2"));
        assert_eq!(parse_extension_key("dup@2"), ("dup", Some(2)));
        assert_eq!(parse_extension_key("sword_1"), ("sword_1", None));
        assert_eq!(parse_extension_key("name@abc"), ("name@abc", None));
    }

    #[test]
    fn per_index_entry_wins_over_shared_name_and_max_level_applies() {
        let catalog = catalog();
        let mut ext = SkillTreeExtFile::default();
        ext.nodes.insert(
            "dup".to_string(),
            SkillNodeExt {
                max_level: Some(2),
                affixes: Vec::new(),
            },
        );
        ext.nodes.insert(
            "dup@2".to_string(),
            SkillNodeExt {
                max_level: Some(4),
                affixes: Vec::new(),
            },
        );
        assert_eq!(effective_max_level(&catalog.nodes[1], &ext), 2);
        assert_eq!(effective_max_level(&catalog.nodes[2], &ext), 4);
        assert_eq!(effective_max_level(&catalog.nodes[0], &ext), 5);
    }

    #[test]
    fn ext_round_trips_and_merge_removes_empty_nodes() {
        let mut ext = SkillTreeExtFile::default();
        ext.nodes.insert(
            "sword_1@0".to_string(),
            SkillNodeExt {
                max_level: Some(3),
                affixes: vec![SkillAffixExt {
                    rank: 2,
                    eid: "ADD_MAX_HP".to_string(),
                    value: "25".to_string(),
                    duration: "0".to_string(),
                    property: "0".to_string(),
                }],
            },
        );
        let bytes = ext.to_json_bytes().unwrap();
        assert_eq!(SkillTreeExtFile::parse(&bytes).unwrap(), ext);
        let mut base = ext.clone();
        let mut overlay = SkillTreeExtFile::default();
        overlay
            .nodes
            .insert("sword_1@0".to_string(), SkillNodeExt::default());
        merge_skilltree_ext(&mut base, &overlay);
        assert!(!base.nodes.contains_key("sword_1@0"));
        assert!(SkillTreeExtFile::parse(b"not json").is_err());
    }
}

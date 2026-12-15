//! Salt and Sanctuary skill tree format (`skilltree/data/{classic,enhanced}/skilltree.zsx`).
use crate::utils::{SaveError, read_string as read_string_io, write_string as write_string_io};
use byteorder::{LittleEndian, ReadBytesExt, WriteBytesExt};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{Cursor, Read, Write};
use std::path::Path;

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct SkillNode {
    pub id: usize,
    pub name: String,
    pub titles: Vec<String>,
    pub descriptions: Vec<String>,
    pub base_descriptions: Vec<String>,
    pub node_type: i32,
    pub value: i32,
    pub cost: i32,
    pub parents: [i32; 2],
    pub loc_x: f32,
    pub loc_y: f32,
    pub img: i32,
}

/// Creed item node types added by the extended node set.
pub const NODE_TYPE_CREED_1: i32 = 29;
pub const NODE_TYPE_CREED_2: i32 = 30;
pub const NODE_TYPE_CREED_3: i32 = 31;
pub const NODE_TYPE_CREED_4: i32 = 32;
pub const NODE_TYPE_VIT: i32 = 33;
pub const NODE_TYPE_LUCK: i32 = 34;
pub const NODE_TYPE_COUNT: usize = 35;

/// Names of the node types, from the constants in the game's `SkillNode` plus the extended set.
pub const NODE_TYPE_NAMES: [&str; NODE_TYPE_COUNT] = [
    "Sword class",
    "Axe class (unused)",
    "Mace class",
    "Dagger class",
    "Spear class (unused)",
    "Shield class",
    "Greatsword class (unused)",
    "Greataxe class (unused)",
    "Greathammer class",
    "Whip class",
    "Staff class",
    "Bow class",
    "Crossbow class",
    "Pistol class (unused)",
    "Poleaxe class",
    "Halberd class (unused)",
    "Armor class",
    "Strength",
    "Dexterity",
    "Magic",
    "Wisdom",
    "Endurance",
    "Will",
    "Health potion",
    "Mana potion",
    "Prayer class",
    "Magic class",
    "Wand class",
    "Light armor class",
    "Creed 1",
    "Creed 2",
    "Creed 3",
    "Creed 4",
    "Vitality",
    "Luck",
];

/// Display name of a node type index, including the extended node types.
pub fn node_type_name(node_type: i32) -> &'static str {
    NODE_TYPE_NAMES
        .get(node_type.max(0) as usize)
        .copied()
        .unwrap_or("Unknown")
}

impl SkillNode {
    /// What this node grants, such as "Strength" or "Sword class".
    pub fn type_name(&self) -> &'static str {
        node_type_name(self.node_type)
    }

    pub fn max_unlock(&self) -> i32 {
        if self.cost > 1 {
            1
        } else if (17..=22).contains(&self.node_type)
            || self.node_type == NODE_TYPE_VIT
            || self.node_type == NODE_TYPE_LUCK
        {
            5
        } else {
            1
        }
    }

    /// True when this node uses one of the extended node types beyond the 29 vanilla ones.
    pub fn is_extended_type(&self) -> bool {
        self.node_type >= NODE_TYPE_CREED_1
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct SkillImg {
    pub img: i32,
    pub loc_x: f32,
    pub loc_y: f32,
    pub rotation: f32,
    pub scale_x: f32,
    pub scale_y: f32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct SkillTreeCatalog {
    pub nodes: Vec<SkillNode>,
    pub imgs: Vec<SkillImg>,
}

fn read_string<R: Read>(reader: &mut R) -> Result<String, SaveError> {
    read_string_io(reader).map_err(SaveError::from)
}

fn write_string<W: Write>(writer: &mut W, value: &str) -> Result<(), SaveError> {
    write_string_io(writer, value)?;
    Ok(())
}

impl SkillTreeCatalog {
    /// Load a skill tree file. Both variants keep the trailing background image block; the game
    /// ignores it for enhanced trees, but the editor preserves it so saves are lossless.
    pub fn load(path: &Path) -> Result<Self, SaveError> {
        Self::from_bytes(&fs::read(path)?)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, SaveError> {
        let mut reader = Cursor::new(data);
        let count = reader.read_i32::<LittleEndian>()?;
        if count < 0 || count > 100_000 {
            return Err(SaveError::InvalidData(format!(
                "invalid skill node count {count}"
            )));
        }

        let mut nodes = Vec::with_capacity(count as usize);
        for id in 0..count as usize {
            let name = read_string(&mut reader)?;
            let mut titles = Vec::with_capacity(13);
            for _ in 0..13 {
                titles.push(read_string(&mut reader)?);
            }
            let mut descriptions = Vec::with_capacity(13);
            for _ in 0..13 {
                descriptions.push(read_string(&mut reader)?);
            }
            let mut base_descriptions = Vec::with_capacity(13);
            for _ in 0..13 {
                base_descriptions.push(read_string(&mut reader)?);
            }
            let node_type = reader.read_i32::<LittleEndian>()?;
            let value = reader.read_i32::<LittleEndian>()?;
            let cost = reader.read_i32::<LittleEndian>()?;
            let parents = [
                reader.read_i32::<LittleEndian>()?,
                reader.read_i32::<LittleEndian>()?,
            ];
            let loc_x = reader.read_f32::<LittleEndian>()?;
            let loc_y = reader.read_f32::<LittleEndian>()?;
            let img = reader.read_i32::<LittleEndian>()?;
            nodes.push(SkillNode {
                id,
                name,
                titles,
                descriptions,
                base_descriptions,
                node_type,
                value,
                cost,
                parents,
                loc_x,
                loc_y,
                img,
            });
        }

        let img_count = reader.read_i32::<LittleEndian>()?;
        if img_count < 0 || img_count > 100_000 {
            return Err(SaveError::InvalidData(format!(
                "invalid skill image count {img_count}"
            )));
        }
        let mut imgs = Vec::with_capacity(img_count as usize);
        for _ in 0..img_count {
            imgs.push(SkillImg {
                img: reader.read_i32::<LittleEndian>()?,
                loc_x: reader.read_f32::<LittleEndian>()?,
                loc_y: reader.read_f32::<LittleEndian>()?,
                rotation: reader.read_f32::<LittleEndian>()?,
                scale_x: reader.read_f32::<LittleEndian>()?,
                scale_y: reader.read_f32::<LittleEndian>()?,
            });
        }

        Ok(SkillTreeCatalog { nodes, imgs })
    }

    pub fn to_bytes(&self) -> Result<Vec<u8>, SaveError> {
        let mut out = Vec::new();
        out.write_i32::<LittleEndian>(self.nodes.len() as i32)?;
        for node in &self.nodes {
            write_string(&mut out, &node.name)?;
            for index in 0..13 {
                write_string(
                    &mut out,
                    node.titles.get(index).map(String::as_str).unwrap_or(""),
                )?;
            }
            for index in 0..13 {
                write_string(
                    &mut out,
                    node.descriptions
                        .get(index)
                        .map(String::as_str)
                        .unwrap_or(""),
                )?;
            }
            for index in 0..13 {
                write_string(
                    &mut out,
                    node.base_descriptions
                        .get(index)
                        .map(String::as_str)
                        .unwrap_or(""),
                )?;
            }
            out.write_i32::<LittleEndian>(node.node_type)?;
            out.write_i32::<LittleEndian>(node.value)?;
            out.write_i32::<LittleEndian>(node.cost)?;
            out.write_i32::<LittleEndian>(node.parents[0])?;
            out.write_i32::<LittleEndian>(node.parents[1])?;
            out.write_f32::<LittleEndian>(node.loc_x)?;
            out.write_f32::<LittleEndian>(node.loc_y)?;
            out.write_i32::<LittleEndian>(node.img)?;
        }
        out.write_i32::<LittleEndian>(self.imgs.len() as i32)?;
        for img in &self.imgs {
            out.write_i32::<LittleEndian>(img.img)?;
            out.write_f32::<LittleEndian>(img.loc_x)?;
            out.write_f32::<LittleEndian>(img.loc_y)?;
            out.write_f32::<LittleEndian>(img.rotation)?;
            out.write_f32::<LittleEndian>(img.scale_x)?;
            out.write_f32::<LittleEndian>(img.scale_y)?;
        }
        Ok(out)
    }

    pub fn save(&self, path: &Path) -> Result<(), SaveError> {
        fs::write(path, self.to_bytes()?)?;
        Ok(())
    }
}

#[cfg(test)]
mod type_name_tests {
    use super::*;

    #[test]
    fn stat_nodes_are_the_multi_level_ones() {
        let node = |node_type| SkillNode {
            id: 0,
            name: String::new(),
            titles: Vec::new(),
            descriptions: Vec::new(),
            base_descriptions: Vec::new(),
            node_type,
            value: 0,
            cost: 1,
            parents: [-1, -1],
            loc_x: 0.0,
            loc_y: 0.0,
            img: 0,
        };
        for node_type in 17..=22 {
            assert_eq!(node(node_type).max_unlock(), 5);
        }
        assert_eq!(node(17).type_name(), "Strength");
        assert_eq!(node(22).type_name(), "Will");
        assert_eq!(node(0).type_name(), "Sword class");
        assert_eq!(node(99).type_name(), "Unknown");
        for node_type in [NODE_TYPE_VIT, NODE_TYPE_LUCK] {
            assert_eq!(node(node_type).max_unlock(), 5);
        }
        for node_type in [
            NODE_TYPE_CREED_1,
            NODE_TYPE_CREED_2,
            NODE_TYPE_CREED_3,
            NODE_TYPE_CREED_4,
        ] {
            assert_eq!(node(node_type).max_unlock(), 1);
            assert!(node(node_type).is_extended_type());
        }
        assert_eq!(node(NODE_TYPE_CREED_1).type_name(), "Creed 1");
        assert_eq!(node(NODE_TYPE_LUCK).type_name(), "Luck");
    }

    #[test]
    fn catalog_round_trips_with_trailing_images() {
        let texts = |value: &str| vec![value.to_string(); 13];
        let catalog = SkillTreeCatalog {
            nodes: vec![
                SkillNode {
                    id: 0,
                    name: "sword_1".to_string(),
                    titles: texts("Class 1 Swordfighter"),
                    descriptions: texts("Wield Swords."),
                    base_descriptions: texts("Sword story."),
                    node_type: 0,
                    value: 1,
                    cost: 1,
                    parents: [16, -1],
                    loc_x: -3.154_873_4,
                    loc_y: -370.594,
                    img: 6,
                },
                SkillNode {
                    id: 1,
                    name: "vit_1".to_string(),
                    titles: texts("Vitality"),
                    descriptions: texts("Gain Vitality."),
                    base_descriptions: texts(""),
                    node_type: NODE_TYPE_VIT,
                    value: 1,
                    cost: 1,
                    parents: [-1, -1],
                    loc_x: 10.0,
                    loc_y: 20.0,
                    img: 7,
                },
            ],
            imgs: vec![
                SkillImg {
                    img: 10,
                    loc_x: -2325.44,
                    loc_y: -2103.7188,
                    rotation: 0.0,
                    scale_x: 1.6597,
                    scale_y: 1.6597,
                },
                SkillImg {
                    img: 17,
                    loc_x: 12.5,
                    loc_y: 34.5,
                    rotation: 0.68,
                    scale_x: 2.4,
                    scale_y: 1.8,
                },
            ],
        };
        let bytes = catalog.to_bytes().unwrap();
        let parsed = SkillTreeCatalog::from_bytes(&bytes).unwrap();
        assert_eq!(parsed, catalog);
        // Both variants must keep the image block, since enhanced files carry it too.
        assert!(bytes.len() > 100);
        assert_eq!(parsed.imgs.len(), 2);
    }
}

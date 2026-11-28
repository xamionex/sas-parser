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

/// Names of the node types, from the constants in the game's `SkillNode`.
const NODE_TYPE_NAMES: [&str; 29] = [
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
];

impl SkillNode {
    /// What this node grants, such as "Strength" or "Sword class".
    pub fn type_name(&self) -> &'static str {
        NODE_TYPE_NAMES
            .get(self.node_type.max(0) as usize)
            .copied()
            .unwrap_or("Unknown")
    }

    pub fn max_unlock(&self) -> i32 {
        if self.cost > 1 {
            1
        } else if (17..=22).contains(&self.node_type) {
            5
        } else {
            1
        }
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
    pub fn load(path: &Path, enhanced: bool) -> Result<Self, SaveError> {
        Self::from_bytes(&fs::read(path)?, enhanced)
    }

    pub fn from_bytes(data: &[u8], enhanced: bool) -> Result<Self, SaveError> {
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

        let mut imgs = Vec::new();
        if !enhanced {
            let img_count = reader.read_i32::<LittleEndian>()?;
            if img_count < 0 || img_count > 100_000 {
                return Err(SaveError::InvalidData(format!(
                    "invalid skill image count {img_count}"
                )));
            }
            imgs.reserve(img_count as usize);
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
        }

        Ok(SkillTreeCatalog { nodes, imgs })
    }

    pub fn to_bytes(&self, enhanced: bool) -> Result<Vec<u8>, SaveError> {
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
        if !enhanced {
            out.write_i32::<LittleEndian>(self.imgs.len() as i32)?;
            for img in &self.imgs {
                out.write_i32::<LittleEndian>(img.img)?;
                out.write_f32::<LittleEndian>(img.loc_x)?;
                out.write_f32::<LittleEndian>(img.loc_y)?;
                out.write_f32::<LittleEndian>(img.rotation)?;
                out.write_f32::<LittleEndian>(img.scale_x)?;
                out.write_f32::<LittleEndian>(img.scale_y)?;
            }
        }
        Ok(out)
    }

    pub fn save(&self, path: &Path, enhanced: bool) -> Result<(), SaveError> {
        fs::write(path, self.to_bytes(enhanced)?)?;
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
    }
}

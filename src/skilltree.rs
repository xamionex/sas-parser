use crate::utils::{read_string, write_string};
use byteorder::{LittleEndian, ReadBytesExt, WriteBytesExt};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{Cursor, Write};
use std::path::Path;

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct SkillNode {
    pub id: usize,
    pub name: String,
    pub titles: Vec<String>,            // 13 languages
    pub descriptions: Vec<String>,      // 13 languages
    pub base_descriptions: Vec<String>, // 13 languages
    pub node_type: i32,
    pub value: i32,
    pub cost: i32,
    pub parents: [i32; 2],
    pub loc_x: f32,
    pub loc_y: f32,
}

/// Background image layer stored in the SaS2 skill tree file.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct SkillImg {
    pub img: i32,
    pub loc_x: f32,
    pub loc_y: f32,
    pub rotation: f32,
    pub scale_x: f32,
    pub scale_y: f32,
}

pub const NODE_TYPE_COUNT: usize = 32;

pub const NODE_TYPE_NAMES: [&str; NODE_TYPE_COUNT] = [
    "Strength",
    "Dexterity",
    "Vitality",
    "Will",
    "Endurance",
    "Arcana",
    "Conviction",
    "Resolve",
    "Luck",
    "Vanguard",
    "Twin Daggers",
    "Axe",
    "Katana",
    "Rapier",
    "Scythe",
    "Halfspear",
    "Greatblade",
    "Stave",
    "Greathammer",
    "Longbow",
    "Thrown",
    "Channeling Rod",
    "Throwing Dagger",
    "Throwing Axe",
    "Crossbow",
    "Light Armor",
    "Heavy Armor",
    "Dark Glyphs",
    "Divine Glyphs",
    "Greatsword",
    "Glaive",
    "Whip",
];

pub fn node_type_name(node_type: i32) -> &'static str {
    if node_type < 0 {
        return "Disabled";
    }
    NODE_TYPE_NAMES
        .get(node_type as usize)
        .copied()
        .unwrap_or("Unknown")
}

impl SkillNode {
    pub fn max_unlock(&self) -> i32 {
        if self.cost > 1 {
            1
        } else if (0..=8).contains(&self.node_type) {
            5
        } else {
            1
        }
    }

    pub fn type_name(&self) -> &'static str {
        node_type_name(self.node_type)
    }

    pub fn stat_name(&self) -> Option<&'static str> {
        if (0..=8).contains(&self.node_type) {
            Some(NODE_TYPE_NAMES[self.node_type as usize])
        } else {
            None
        }
    }

    pub fn is_disabled(&self) -> bool {
        self.node_type < 0
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct SkillTreeCatalog {
    pub nodes: Vec<SkillNode>,
    #[serde(default)]
    pub imgs: Vec<SkillImg>,
    /// Bytes after the image block. The installed SaS2 file has unreferenced trailing
    /// bytes that the game ignores; preserve them so editor saves are lossless.
    #[serde(default)]
    pub trailing: Vec<u8>,
}

impl SkillTreeCatalog {
    pub fn load_from_bytes(data: &[u8]) -> Result<Self, String> {
        let mut reader = Cursor::new(data);
        let count = reader
            .read_i32::<LittleEndian>()
            .map_err(|e| e.to_string())?;
        if count < 0 || count > 100_000 {
            return Err(format!("invalid skill node count {count}"));
        }
        let mut nodes = Vec::with_capacity(count as usize);

        for id in 0..count {
            let name = read_string(&mut reader).map_err(|e| e.to_string())?;

            let mut titles = Vec::with_capacity(13);
            for _ in 0..13 {
                titles.push(read_string(&mut reader).map_err(|e| e.to_string())?);
            }

            let mut descriptions = Vec::with_capacity(13);
            for _ in 0..13 {
                descriptions.push(read_string(&mut reader).map_err(|e| e.to_string())?);
            }

            let mut base_descriptions = Vec::with_capacity(13);
            for _ in 0..13 {
                base_descriptions.push(read_string(&mut reader).map_err(|e| e.to_string())?);
            }

            let node_type = reader
                .read_i32::<LittleEndian>()
                .map_err(|e| e.to_string())?;
            let value = reader
                .read_i32::<LittleEndian>()
                .map_err(|e| e.to_string())?;
            let cost = reader
                .read_i32::<LittleEndian>()
                .map_err(|e| e.to_string())?;

            let mut parents = [0; 2];
            for parent in &mut parents {
                *parent = reader
                    .read_i32::<LittleEndian>()
                    .map_err(|e| e.to_string())?;
            }

            let loc_x = reader
                .read_f32::<LittleEndian>()
                .map_err(|e| e.to_string())?;
            let loc_y = reader
                .read_f32::<LittleEndian>()
                .map_err(|e| e.to_string())?;

            nodes.push(SkillNode {
                id: id as usize,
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
            });
        }

        let img_count = reader
            .read_i32::<LittleEndian>()
            .map_err(|e| e.to_string())?;
        if img_count < 0 || img_count > 100_000 {
            return Err(format!("invalid skill image count {img_count}"));
        }
        let mut imgs = Vec::with_capacity(img_count as usize);
        for _ in 0..img_count {
            imgs.push(SkillImg {
                img: reader
                    .read_i32::<LittleEndian>()
                    .map_err(|e| e.to_string())?,
                loc_x: reader
                    .read_f32::<LittleEndian>()
                    .map_err(|e| e.to_string())?,
                loc_y: reader
                    .read_f32::<LittleEndian>()
                    .map_err(|e| e.to_string())?,
                rotation: reader
                    .read_f32::<LittleEndian>()
                    .map_err(|e| e.to_string())?,
                scale_x: reader
                    .read_f32::<LittleEndian>()
                    .map_err(|e| e.to_string())?,
                scale_y: reader
                    .read_f32::<LittleEndian>()
                    .map_err(|e| e.to_string())?,
            });
        }
        let position = reader.position() as usize;
        let trailing = data.get(position..).unwrap_or(&[]).to_vec();

        Ok(SkillTreeCatalog {
            nodes,
            imgs,
            trailing,
        })
    }

    pub fn load_from_path(path: &Path) -> Result<Self, String> {
        let data = fs::read(path).map_err(|e| e.to_string())?;
        Self::load_from_bytes(&data)
    }

    pub fn load(path: &Path) -> Result<Self, String> {
        Self::load_from_path(path)
    }

    pub fn to_bytes(&self) -> Result<Vec<u8>, String> {
        let mut out = Vec::new();
        out.write_i32::<LittleEndian>(self.nodes.len() as i32)
            .map_err(|e| e.to_string())?;
        for node in &self.nodes {
            write_node(&mut out, node).map_err(|e| e.to_string())?;
        }
        out.write_i32::<LittleEndian>(self.imgs.len() as i32)
            .map_err(|e| e.to_string())?;
        for img in &self.imgs {
            out.write_i32::<LittleEndian>(img.img)
                .map_err(|e| e.to_string())?;
            out.write_f32::<LittleEndian>(img.loc_x)
                .map_err(|e| e.to_string())?;
            out.write_f32::<LittleEndian>(img.loc_y)
                .map_err(|e| e.to_string())?;
            out.write_f32::<LittleEndian>(img.rotation)
                .map_err(|e| e.to_string())?;
            out.write_f32::<LittleEndian>(img.scale_x)
                .map_err(|e| e.to_string())?;
            out.write_f32::<LittleEndian>(img.scale_y)
                .map_err(|e| e.to_string())?;
        }
        out.extend_from_slice(&self.trailing);
        Ok(out)
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        let bytes = self.to_bytes()?;
        fs::write(path, bytes).map_err(|e| e.to_string())
    }
}

fn write_node<W: Write>(writer: &mut W, node: &SkillNode) -> std::io::Result<()> {
    write_string(writer, &node.name)?;
    for index in 0..13 {
        write_string(
            writer,
            node.titles.get(index).map(String::as_str).unwrap_or(""),
        )?;
    }
    for index in 0..13 {
        write_string(
            writer,
            node.descriptions
                .get(index)
                .map(String::as_str)
                .unwrap_or(""),
        )?;
    }
    for index in 0..13 {
        write_string(
            writer,
            node.base_descriptions
                .get(index)
                .map(String::as_str)
                .unwrap_or(""),
        )?;
    }
    writer.write_i32::<LittleEndian>(node.node_type)?;
    writer.write_i32::<LittleEndian>(node.value)?;
    writer.write_i32::<LittleEndian>(node.cost)?;
    writer.write_i32::<LittleEndian>(node.parents[0])?;
    writer.write_i32::<LittleEndian>(node.parents[1])?;
    writer.write_f32::<LittleEndian>(node.loc_x)?;
    writer.write_f32::<LittleEndian>(node.loc_y)?;
    Ok(())
}

// Icon mapping from node_type to texture atlas index (from SkillNode.skillImg in C#)
pub const SKILL_IMG: [i32; 32] = [
    22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 10, 12, 11, 40, 43, 41, 39, 14, 46, 42, 13, 15, 45, 47,
    44, 37, 34, 141, 157, 205, 173, 189,
];

/// Texture atlas cell index for a node type, matching SkillTreeDraw.GetSkillRect.
pub fn skill_icon_index(node_type: i32) -> i32 {
    if node_type >= 0 && (node_type as usize) < SKILL_IMG.len() {
        SKILL_IMG[node_type as usize]
    } else if node_type < 0 {
        SKILL_IMG[0]
    } else {
        node_type
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_preserves_images_and_trailing_bytes() {
        let catalog = SkillTreeCatalog {
            nodes: vec![SkillNode {
                id: 0,
                name: "new_0".to_string(),
                titles: vec!["Strength".to_string(); 13],
                descriptions: vec!["Gain Strength.".to_string(); 13],
                base_descriptions: vec![String::new(); 13],
                node_type: 0,
                value: 1,
                cost: 1,
                parents: [-1, -1],
                loc_x: 1.5,
                loc_y: -2.5,
            }],
            imgs: vec![SkillImg {
                img: 1,
                loc_x: 3.0,
                loc_y: 4.0,
                rotation: 0.5,
                scale_x: 2.0,
                scale_y: 2.0,
            }],
            trailing: vec![0, 0, 0, 0, 1, 2, 3, 4, 5],
        };
        let bytes = catalog.to_bytes().unwrap();
        assert_eq!(SkillTreeCatalog::load_from_bytes(&bytes).unwrap(), catalog);
    }

    #[test]
    fn type_names_and_unlock_caps_match_the_game() {
        let node = |node_type| SkillNode {
            node_type,
            cost: 1,
            ..Default::default()
        };
        assert_eq!(node(0).max_unlock(), 5);
        assert_eq!(node(8).max_unlock(), 5);
        assert_eq!(node(9).max_unlock(), 1);
        assert_eq!(node(31).max_unlock(), 1);
        assert_eq!(node(9).type_name(), "Vanguard");
        assert_eq!(node(-1).type_name(), "Disabled");
        assert!(node(-1).is_disabled());
    }
}

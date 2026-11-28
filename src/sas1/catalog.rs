use crate::utils::{SaveError, read_string as read_string_io, write_string as write_string_io};
use byteorder::{LittleEndian, ReadBytesExt, WriteBytesExt};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{Cursor, Read, Write};
use std::path::Path;

fn read_bool<R: Read>(reader: &mut R) -> Result<bool, SaveError> {
    let mut value = [0u8; 1];
    reader.read_exact(&mut value)?;
    Ok(value[0] != 0)
}

fn write_bool<W: Write>(writer: &mut W, value: bool) -> Result<(), SaveError> {
    writer.write_all(&[if value { 1 } else { 0 }])?;
    Ok(())
}

fn read_string<R: Read>(reader: &mut R) -> Result<String, SaveError> {
    read_string_io(reader).map_err(SaveError::from)
}

fn write_string<W: Write>(writer: &mut W, value: &str) -> Result<(), SaveError> {
    write_string_io(writer, value)?;
    Ok(())
}

pub const LOOT_CATEGORIES: usize = 8;
pub const LOOT_LANGUAGES: usize = 13;
pub const MONSTER_DROPS: usize = 6;

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct UpgradePath {
    pub req_loot: String,
    pub out_loot: String,
    pub cost: i32,
    pub req_count: i32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct LootDef {
    pub name: String,
    pub title: Vec<String>,
    pub desc: Vec<String>,
    pub texture: String,
    pub category: i32,
    pub loot_type: i32,
    pub upgrade: i32,
    pub upgrade_fac: f32,
    pub flags: i32,
    pub weight: f32,
    pub special: i32,
    pub img: i32,
    pub value: f32,
    pub durability: f32,
    pub values: Vec<f32>,
    pub upgrade_path: Vec<UpgradePath>,
}

impl LootDef {
    pub fn read<R: Read>(reader: &mut R) -> Result<Self, SaveError> {
        let name = read_string(reader)?;
        let mut title = Vec::with_capacity(LOOT_LANGUAGES);
        let mut desc = Vec::with_capacity(LOOT_LANGUAGES);
        for _ in 0..LOOT_LANGUAGES {
            title.push(read_string(reader)?);
            desc.push(read_string(reader)?);
        }
        let texture = read_string(reader)?;
        let category = reader.read_i32::<LittleEndian>()?;
        let loot_type = reader.read_i32::<LittleEndian>()?;
        let upgrade = reader.read_i32::<LittleEndian>()?;
        let upgrade_fac = reader.read_f32::<LittleEndian>()?;
        let flags = reader.read_i32::<LittleEndian>()?;
        let weight = reader.read_f32::<LittleEndian>()?;
        let special = reader.read_i32::<LittleEndian>()?;
        let img = reader.read_i32::<LittleEndian>()?;
        let value = reader.read_f32::<LittleEndian>()?;
        let durability = reader.read_f32::<LittleEndian>()?;

        let value_count = value_count(category);
        let path_count = upgrade_path_count(category);
        let mut values = Vec::with_capacity(value_count);
        for _ in 0..value_count {
            values.push(reader.read_f32::<LittleEndian>()?);
        }
        let mut upgrade_path = Vec::with_capacity(path_count);
        for _ in 0..path_count {
            upgrade_path.push(UpgradePath::read(reader)?);
        }

        Ok(LootDef {
            name,
            title,
            desc,
            texture,
            category,
            loot_type,
            upgrade,
            upgrade_fac,
            flags,
            weight,
            special,
            img,
            value,
            durability,
            values,
            upgrade_path,
        })
    }

    pub fn write<W: Write>(&self, writer: &mut W) -> Result<(), SaveError> {
        write_string(writer, &self.name)?;
        for i in 0..LOOT_LANGUAGES {
            write_string(writer, self.title.get(i).map(String::as_str).unwrap_or(""))?;
            write_string(writer, self.desc.get(i).map(String::as_str).unwrap_or(""))?;
        }
        write_string(writer, &self.texture)?;
        writer.write_i32::<LittleEndian>(self.category)?;
        writer.write_i32::<LittleEndian>(self.loot_type)?;
        writer.write_i32::<LittleEndian>(self.upgrade)?;
        writer.write_f32::<LittleEndian>(self.upgrade_fac)?;
        writer.write_i32::<LittleEndian>(self.flags)?;
        writer.write_f32::<LittleEndian>(self.weight)?;
        writer.write_i32::<LittleEndian>(self.special)?;
        writer.write_i32::<LittleEndian>(self.img)?;
        writer.write_f32::<LittleEndian>(self.value)?;
        writer.write_f32::<LittleEndian>(self.durability)?;

        let value_count = value_count(self.category);
        for i in 0..value_count {
            writer.write_f32::<LittleEndian>(self.values.get(i).copied().unwrap_or(0.0))?;
        }
        let path_count = upgrade_path_count(self.category);
        for i in 0..path_count {
            match self.upgrade_path.get(i) {
                Some(path) => path.write(writer)?,
                None => UpgradePath::default().write(writer)?,
            }
        }
        Ok(())
    }
}

impl UpgradePath {
    pub fn read<R: Read>(reader: &mut R) -> Result<Self, SaveError> {
        if !read_bool(reader)? {
            return Ok(UpgradePath::default());
        }
        Ok(UpgradePath {
            req_loot: read_string(reader)?,
            req_count: reader.read_i32::<LittleEndian>()?,
            out_loot: read_string(reader)?,
            cost: reader.read_i32::<LittleEndian>()?,
        })
    }

    pub fn write<W: Write>(&self, writer: &mut W) -> Result<(), SaveError> {
        if self.req_loot.is_empty() || self.out_loot.is_empty() {
            write_bool(writer, false)?;
            return Ok(());
        }
        write_bool(writer, true)?;
        write_string(writer, &self.req_loot)?;
        writer.write_i32::<LittleEndian>(self.req_count)?;
        write_string(writer, &self.out_loot)?;
        writer.write_i32::<LittleEndian>(self.cost)?;
        Ok(())
    }
}

pub fn value_count(category: i32) -> usize {
    match category {
        0 => 25,
        1 => 13,
        2 => 12,
        3 => 2,
        4 => 1,
        5 => 3,
        6 => 1,
        7 => 1,
        _ => 1,
    }
}

pub fn upgrade_path_count(category: i32) -> usize {
    match category {
        0 | 1 | 2 | 3 => 2,
        4 | 5 | 6 | 7 => 1,
        _ => 1,
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct LootCategory {
    pub items: Vec<LootDef>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct LootCatalog {
    pub categories: Vec<LootCategory>,
}

impl LootCatalog {
    pub fn from_bytes(data: &[u8]) -> Result<Self, SaveError> {
        let mut reader = Cursor::new(data);
        let mut categories = Vec::with_capacity(LOOT_CATEGORIES);
        for _ in 0..LOOT_CATEGORIES {
            let count = reader.read_i32::<LittleEndian>()?;
            if count < 0 || count > 1_000_000 {
                return Err(SaveError::InvalidData(format!(
                    "invalid loot count {count}"
                )));
            }
            let mut items = Vec::with_capacity(count as usize);
            for _ in 0..count {
                items.push(LootDef::read(&mut reader)?);
            }
            categories.push(LootCategory { items });
        }
        let _ = reader.position();
        Ok(LootCatalog { categories })
    }

    pub fn to_bytes(&self) -> Result<Vec<u8>, SaveError> {
        let mut out = Vec::new();
        for index in 0..LOOT_CATEGORIES {
            let empty = LootCategory::default();
            let category = self.categories.get(index).unwrap_or(&empty);
            out.write_i32::<LittleEndian>(category.items.len() as i32)?;
            for item in &category.items {
                item.write(&mut out)?;
            }
        }
        Ok(out)
    }

    pub fn load(path: &Path) -> Result<Self, SaveError> {
        Self::from_bytes(&fs::read(path)?)
    }

    pub fn save(&self, path: &Path) -> Result<(), SaveError> {
        fs::write(path, self.to_bytes()?)?;
        Ok(())
    }

    pub fn find(&self, name: &str) -> Option<&LootDef> {
        for category in &self.categories {
            if let Some(item) = category.items.iter().find(|item| item.name == name) {
                return Some(item);
            }
        }
        None
    }

    pub fn total_items(&self) -> usize {
        self.categories
            .iter()
            .map(|category| category.items.len())
            .sum()
    }

    /// Entry at a flat id, where ids count every item of category 0, then category 1, and so on.
    /// The flat id gives SaS1 loot a single number like the SaS2 `loot_idx`.
    pub fn flat_get(&self, id: usize) -> Option<&LootDef> {
        let mut remaining = id;
        for category in &self.categories {
            if remaining < category.items.len() {
                return category.items.get(remaining);
            }
            remaining -= category.items.len();
        }
        None
    }

    /// Flat id of the item at `position` inside `category`.
    pub fn flat_id(&self, category: usize, position: usize) -> Option<usize> {
        let preceding: usize = self
            .categories
            .get(..category)?
            .iter()
            .map(|category| category.items.len())
            .sum();
        let size = self.categories.get(category)?.items.len();
        (position < size).then_some(preceding + position)
    }

    /// Every item in flat id order.
    pub fn flat_iter(&self) -> impl Iterator<Item = &LootDef> {
        self.categories
            .iter()
            .flat_map(|category| category.items.iter())
    }

    /// Name lookup table: item name to (category, position). Build it once per catalog load.
    pub fn name_index(&self) -> std::collections::HashMap<String, (usize, usize)> {
        let mut index = std::collections::HashMap::with_capacity(self.total_items());
        for (category_idx, category) in self.categories.iter().enumerate() {
            for (position, item) in category.items.iter().enumerate() {
                index
                    .entry(item.name.clone())
                    .or_insert((category_idx, position));
            }
        }
        index
    }
}

#[cfg(test)]
mod flat_tests {
    use super::*;

    fn def(name: &str) -> LootDef {
        LootDef {
            name: name.to_string(),
            ..Default::default()
        }
    }

    fn catalog() -> LootCatalog {
        LootCatalog {
            categories: vec![
                LootCategory {
                    items: vec![def("a"), def("b")],
                },
                LootCategory { items: vec![] },
                LootCategory {
                    items: vec![def("c")],
                },
            ],
        }
    }

    #[test]
    fn flat_ids_cross_empty_categories() {
        let catalog = catalog();
        assert_eq!(catalog.flat_get(0).map(|d| d.name.as_str()), Some("a"));
        assert_eq!(catalog.flat_get(2).map(|d| d.name.as_str()), Some("c"));
        assert!(catalog.flat_get(3).is_none());
        assert_eq!(catalog.flat_id(2, 0), Some(2));
        assert_eq!(catalog.flat_id(0, 2), None);
    }

    #[test]
    fn name_index_points_at_first_match() {
        let index = catalog().name_index();
        assert_eq!(index.get("c"), Some(&(2, 0)));
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct MonsterDrop {
    pub drop_rate: f32,
    pub drop_loot: String,
    pub drop_count: i32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct MonsterDef {
    pub name: String,
    pub title: Vec<String>,
    pub desc: Vec<String>,
    pub box_width: f32,
    pub box_height: f32,
    pub phase_thresh: f32,
    pub craze_thresh: f32,
    pub def: String,
    pub texture: String,
    pub helm: String,
    pub armor: String,
    pub gloves: String,
    pub boots: String,
    pub weapon: String,
    pub shield: String,
    pub step_snd: String,
    pub jab_snd: String,
    pub fierce_snd: String,
    pub hit_snd: String,
    pub growl_snd: String,
    pub laugh_snd: String,
    pub die_snd: String,
    pub scream_snd: String,
    pub hair: i32,
    pub hair_color: i32,
    pub beard: i32,
    pub beard_color: i32,
    pub skin_idx: i32,
    pub skin_class: i32,
    pub eyes: i32,
    pub hp: f32,
    pub attack: f32,
    pub defense: f32,
    pub poise: f32,
    pub stamina: f32,
    pub poise_attack: f32,
    pub block_reduce: f32,
    pub block_deflect: f32,
    pub block_dmg_reduce: f32,
    pub block_mag_reduce: f32,
    pub run_speed: f32,
    pub fire_def: f32,
    pub lit_def: f32,
    pub bladed_def: f32,
    pub poison_def: f32,
    pub holy_def: f32,
    pub dark_def: f32,
    pub salt: i32,
    pub ai: i32,
    pub monster_type: i32,
    pub flags: i32,
    pub giant: bool,
    pub hover: bool,
    pub creature: i32,
    pub slow_back: bool,
    pub bestiary: bool,
    pub fade_layer: bool,
    pub attack_anim: String,
    pub strong_anim: String,
    pub special_anim: String,
    pub attack_reach: i32,
    pub strong_reach: i32,
    pub special_reach: i32,
    pub idle_anim: String,
    pub run_anim: String,
    pub run_start_anim: String,
    pub run_end_anim: String,
    pub block_anim: String,
    pub block_in_anim: String,
    pub block_out_anim: String,
    pub block_adv_anim: String,
    pub block_ret_anim: String,
    pub block_abs_anim: String,
    pub drops: Vec<MonsterDrop>,
}

impl MonsterDef {
    /// Name of the monster type, from the `TYPE_*` constants of the game's `MonsterDef`.
    pub fn type_name(&self) -> &'static str {
        match self.monster_type {
            0 => "NPC",
            1 => "Monster",
            2 => "Chest",
            3 => "Switch",
            4 => "Tripwire",
            5 => "Trap",
            6 => "Destructible Trap",
            7 => "Critter",
            8 => "Mimic",
            9 => "Extractable",
            _ => "Other",
        }
    }

    pub fn read<R: Read>(reader: &mut R) -> Result<Self, SaveError> {
        let name = read_string(reader)?;
        let mut title = Vec::with_capacity(LOOT_LANGUAGES);
        let mut desc = Vec::with_capacity(LOOT_LANGUAGES);
        for _ in 0..LOOT_LANGUAGES {
            title.push(read_string(reader)?);
        }
        for _ in 0..LOOT_LANGUAGES {
            desc.push(read_string(reader)?);
        }
        let box_width = reader.read_i32::<LittleEndian>()? as f32;
        let box_height = reader.read_i32::<LittleEndian>()? as f32;
        let phase_thresh = reader.read_f32::<LittleEndian>()?;
        let craze_thresh = reader.read_f32::<LittleEndian>()?;
        let def = read_string(reader)?;
        let texture = read_string(reader)?;
        let helm = read_string(reader)?;
        let armor = read_string(reader)?;
        let gloves = read_string(reader)?;
        let boots = read_string(reader)?;
        let weapon = read_string(reader)?;
        let shield = read_string(reader)?;
        let step_snd = read_string(reader)?;
        let jab_snd = read_string(reader)?;
        let fierce_snd = read_string(reader)?;
        let hit_snd = read_string(reader)?;
        let growl_snd = read_string(reader)?;
        let laugh_snd = read_string(reader)?;
        let die_snd = read_string(reader)?;
        let scream_snd = read_string(reader)?;
        let hair = reader.read_i32::<LittleEndian>()?;
        let hair_color = reader.read_i32::<LittleEndian>()?;
        let beard = reader.read_i32::<LittleEndian>()?;
        let beard_color = reader.read_i32::<LittleEndian>()?;
        let skin_idx = reader.read_i32::<LittleEndian>()?;
        let skin_class = reader.read_i32::<LittleEndian>()?;
        let eyes = reader.read_i32::<LittleEndian>()?;
        let hp = reader.read_f32::<LittleEndian>()?;
        let attack = reader.read_f32::<LittleEndian>()?;
        let defense = reader.read_f32::<LittleEndian>()?;
        let poise = reader.read_f32::<LittleEndian>()?;
        let stamina = reader.read_f32::<LittleEndian>()?;
        let poise_attack = reader.read_f32::<LittleEndian>()?;
        let block_reduce = reader.read_f32::<LittleEndian>()?;
        let block_deflect = reader.read_f32::<LittleEndian>()?;
        let block_dmg_reduce = reader.read_f32::<LittleEndian>()?;
        let block_mag_reduce = reader.read_f32::<LittleEndian>()?;
        let run_speed = reader.read_f32::<LittleEndian>()?;
        let fire_def = reader.read_f32::<LittleEndian>()?;
        let lit_def = reader.read_f32::<LittleEndian>()?;
        let bladed_def = reader.read_f32::<LittleEndian>()?;
        let poison_def = reader.read_f32::<LittleEndian>()?;
        let holy_def = reader.read_f32::<LittleEndian>()?;
        let dark_def = reader.read_f32::<LittleEndian>()?;
        let salt = reader.read_i32::<LittleEndian>()?;
        let ai = reader.read_i32::<LittleEndian>()?;
        let monster_type = reader.read_i32::<LittleEndian>()?;
        let flags = reader.read_i32::<LittleEndian>()?;
        let giant = read_bool(reader)?;
        let hover = read_bool(reader)?;
        let creature = reader.read_i32::<LittleEndian>()?;
        let slow_back = read_bool(reader)?;
        let bestiary = read_bool(reader)?;
        let fade_layer = read_bool(reader)?;
        let attack_anim = read_string(reader)?;
        let strong_anim = read_string(reader)?;
        let special_anim = read_string(reader)?;
        let attack_reach = reader.read_i32::<LittleEndian>()?;
        let strong_reach = reader.read_i32::<LittleEndian>()?;
        let special_reach = reader.read_i32::<LittleEndian>()?;
        let idle_anim = read_string(reader)?;
        let run_anim = read_string(reader)?;
        let run_start_anim = read_string(reader)?;
        let run_end_anim = read_string(reader)?;
        let block_anim = read_string(reader)?;
        let block_in_anim = read_string(reader)?;
        let block_out_anim = read_string(reader)?;
        let block_adv_anim = read_string(reader)?;
        let block_ret_anim = read_string(reader)?;
        let block_abs_anim = read_string(reader)?;
        let mut drops = Vec::with_capacity(MONSTER_DROPS);
        for _ in 0..MONSTER_DROPS {
            drops.push(MonsterDrop {
                drop_rate: reader.read_f32::<LittleEndian>()?,
                drop_loot: read_string(reader)?,
                drop_count: reader.read_i32::<LittleEndian>()?,
            });
        }

        Ok(MonsterDef {
            name,
            title,
            desc,
            box_width,
            box_height,
            phase_thresh,
            craze_thresh,
            def,
            texture,
            helm,
            armor,
            gloves,
            boots,
            weapon,
            shield,
            step_snd,
            jab_snd,
            fierce_snd,
            hit_snd,
            growl_snd,
            laugh_snd,
            die_snd,
            scream_snd,
            hair,
            hair_color,
            beard,
            beard_color,
            skin_idx,
            skin_class,
            eyes,
            hp,
            attack,
            defense,
            poise,
            stamina,
            poise_attack,
            block_reduce,
            block_deflect,
            block_dmg_reduce,
            block_mag_reduce,
            run_speed,
            fire_def,
            lit_def,
            bladed_def,
            poison_def,
            holy_def,
            dark_def,
            salt,
            ai,
            monster_type,
            flags,
            giant,
            hover,
            creature,
            slow_back,
            bestiary,
            fade_layer,
            attack_anim,
            strong_anim,
            special_anim,
            attack_reach,
            strong_reach,
            special_reach,
            idle_anim,
            run_anim,
            run_start_anim,
            run_end_anim,
            block_anim,
            block_in_anim,
            block_out_anim,
            block_adv_anim,
            block_ret_anim,
            block_abs_anim,
            drops,
        })
    }

    pub fn write<W: Write>(&self, writer: &mut W) -> Result<(), SaveError> {
        write_string(writer, &self.name)?;
        for i in 0..LOOT_LANGUAGES {
            write_string(writer, self.title.get(i).map(String::as_str).unwrap_or(""))?;
        }
        for i in 0..LOOT_LANGUAGES {
            write_string(writer, self.desc.get(i).map(String::as_str).unwrap_or(""))?;
        }
        writer.write_i32::<LittleEndian>(self.box_width as i32)?;
        writer.write_i32::<LittleEndian>(self.box_height as i32)?;
        writer.write_f32::<LittleEndian>(self.phase_thresh)?;
        writer.write_f32::<LittleEndian>(self.craze_thresh)?;
        write_string(writer, &self.def)?;
        write_string(writer, &self.texture)?;
        write_string(writer, &self.helm)?;
        write_string(writer, &self.armor)?;
        write_string(writer, &self.gloves)?;
        write_string(writer, &self.boots)?;
        write_string(writer, &self.weapon)?;
        write_string(writer, &self.shield)?;
        write_string(writer, &self.step_snd)?;
        write_string(writer, &self.jab_snd)?;
        write_string(writer, &self.fierce_snd)?;
        write_string(writer, &self.hit_snd)?;
        write_string(writer, &self.growl_snd)?;
        write_string(writer, &self.laugh_snd)?;
        write_string(writer, &self.die_snd)?;
        write_string(writer, &self.scream_snd)?;
        writer.write_i32::<LittleEndian>(self.hair)?;
        writer.write_i32::<LittleEndian>(self.hair_color)?;
        writer.write_i32::<LittleEndian>(self.beard)?;
        writer.write_i32::<LittleEndian>(self.beard_color)?;
        writer.write_i32::<LittleEndian>(self.skin_idx)?;
        writer.write_i32::<LittleEndian>(self.skin_class)?;
        writer.write_i32::<LittleEndian>(self.eyes)?;
        writer.write_f32::<LittleEndian>(self.hp)?;
        writer.write_f32::<LittleEndian>(self.attack)?;
        writer.write_f32::<LittleEndian>(self.defense)?;
        writer.write_f32::<LittleEndian>(self.poise)?;
        writer.write_f32::<LittleEndian>(self.stamina)?;
        writer.write_f32::<LittleEndian>(self.poise_attack)?;
        writer.write_f32::<LittleEndian>(self.block_reduce)?;
        writer.write_f32::<LittleEndian>(self.block_deflect)?;
        writer.write_f32::<LittleEndian>(self.block_dmg_reduce)?;
        writer.write_f32::<LittleEndian>(self.block_mag_reduce)?;
        writer.write_f32::<LittleEndian>(self.run_speed)?;
        writer.write_f32::<LittleEndian>(self.fire_def)?;
        writer.write_f32::<LittleEndian>(self.lit_def)?;
        writer.write_f32::<LittleEndian>(self.bladed_def)?;
        writer.write_f32::<LittleEndian>(self.poison_def)?;
        writer.write_f32::<LittleEndian>(self.holy_def)?;
        writer.write_f32::<LittleEndian>(self.dark_def)?;
        writer.write_i32::<LittleEndian>(self.salt)?;
        writer.write_i32::<LittleEndian>(self.ai)?;
        writer.write_i32::<LittleEndian>(self.monster_type)?;
        writer.write_i32::<LittleEndian>(self.flags)?;
        write_bool(writer, self.giant)?;
        write_bool(writer, self.hover)?;
        writer.write_i32::<LittleEndian>(self.creature)?;
        write_bool(writer, self.slow_back)?;
        write_bool(writer, self.bestiary)?;
        write_bool(writer, self.fade_layer)?;
        write_string(writer, &self.attack_anim)?;
        write_string(writer, &self.strong_anim)?;
        write_string(writer, &self.special_anim)?;
        writer.write_i32::<LittleEndian>(self.attack_reach)?;
        writer.write_i32::<LittleEndian>(self.strong_reach)?;
        writer.write_i32::<LittleEndian>(self.special_reach)?;
        write_string(writer, &self.idle_anim)?;
        write_string(writer, &self.run_anim)?;
        write_string(writer, &self.run_start_anim)?;
        write_string(writer, &self.run_end_anim)?;
        write_string(writer, &self.block_anim)?;
        write_string(writer, &self.block_in_anim)?;
        write_string(writer, &self.block_out_anim)?;
        write_string(writer, &self.block_adv_anim)?;
        write_string(writer, &self.block_ret_anim)?;
        write_string(writer, &self.block_abs_anim)?;
        for i in 0..MONSTER_DROPS {
            match self.drops.get(i) {
                Some(drop) => {
                    writer.write_f32::<LittleEndian>(drop.drop_rate)?;
                    write_string(writer, &drop.drop_loot)?;
                    writer.write_i32::<LittleEndian>(drop.drop_count)?;
                }
                None => {
                    writer.write_f32::<LittleEndian>(0.0)?;
                    write_string(writer, "")?;
                    writer.write_i32::<LittleEndian>(0)?;
                }
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct MonsterCatalog {
    pub monsters: Vec<MonsterDef>,
}

impl MonsterCatalog {
    pub fn from_bytes(data: &[u8]) -> Result<Self, SaveError> {
        let mut reader = Cursor::new(data);
        let count = reader.read_i32::<LittleEndian>()?;
        if count < 0 || count > 1_000_000 {
            return Err(SaveError::InvalidData(format!(
                "invalid monster count {count}"
            )));
        }
        let mut monsters = Vec::with_capacity(count as usize);
        for _ in 0..count {
            monsters.push(MonsterDef::read(&mut reader)?);
        }
        let _ = reader.position();
        Ok(MonsterCatalog { monsters })
    }

    pub fn to_bytes(&self) -> Result<Vec<u8>, SaveError> {
        let mut out = Vec::new();
        out.write_i32::<LittleEndian>(self.monsters.len() as i32)?;
        for monster in &self.monsters {
            monster.write(&mut out)?;
        }
        Ok(out)
    }

    pub fn load(path: &Path) -> Result<Self, SaveError> {
        Self::from_bytes(&fs::read(path)?)
    }

    pub fn save(&self, path: &Path) -> Result<(), SaveError> {
        fs::write(path, self.to_bytes()?)?;
        Ok(())
    }

    pub fn find(&self, name: &str) -> Option<&MonsterDef> {
        self.monsters.iter().find(|monster| monster.name == name)
    }
}

use crate::utils::{SaveError, read_string as read_string_io, write_string as write_string_io};
use byteorder::{LittleEndian, ReadBytesExt, WriteBytesExt};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::io::{Cursor, Read, Write};
use std::path::{Path, PathBuf};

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

fn save_json<T: Serialize>(value: &T) -> Result<String, serde_json::Error> {
    serde_json::to_string_pretty(value)
}

pub const SAVE_MAGIC: i32 = 29;
pub const INVENTORY_SLOTS: usize = 10_000;
pub const LEGACY_INVENTORY_SLOTS: usize = 1024;
pub const STAT_ITEM_CLASSES: usize = 30;
pub const STAT_TREE_UNLOCKS: usize = 500;
pub const STAT_CLASS_UNLOCKS: usize = 2;
pub const CREED_COUNT: usize = 10;
pub const NPC_STANDING_COUNT: usize = 32;
pub const SANCTUARY_COUNT: usize = 40;
pub const CONSUMABLE_COUNT: usize = 6;
pub const INCANTATION_COUNT: usize = 6;
pub const RING_COUNT: usize = 4;
pub const LOADOUT_COUNT: usize = 6;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EquippedLoot {
    pub catalog_idx: i32,
    pub category: i32,
    pub inv_idx: i32,
}

impl Default for EquippedLoot {
    fn default() -> Self {
        Self {
            catalog_idx: -1,
            category: -1,
            inv_idx: -1,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Item {
    pub name: String,
    pub durability: f32,
    pub count: i32,
    pub category: i32,
    pub upgrade: i32,
    pub elemental: i32,
    pub sanctuary_consumable_creed: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Stats {
    pub level: i32,
    pub item_class: Vec<i32>,
    pub tree_unlocks: Vec<i32>,
    pub class_unlocks: Vec<i32>,
}

impl Default for Stats {
    fn default() -> Self {
        Stats {
            level: 0,
            item_class: vec![0; STAT_ITEM_CLASSES],
            tree_unlocks: vec![0; STAT_TREE_UNLOCKS],
            class_unlocks: vec![0; STAT_CLASS_UNLOCKS],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Cosmetics {
    pub skin_idx: i32,
    pub skin_class: i32,
    pub hair: i32,
    pub hair_color: i32,
    pub beard: i32,
    pub beard_color: i32,
    pub eye_color: i32,
}

impl Default for Cosmetics {
    fn default() -> Self {
        Cosmetics {
            skin_idx: 0,
            skin_class: 0,
            hair: 0,
            hair_color: 0,
            beard: 0,
            beard_color: 0,
            eye_color: 0,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Equipment {
    pub helm: EquippedLoot,
    pub armor: EquippedLoot,
    pub gloves: EquippedLoot,
    pub boots: EquippedLoot,
    /// Six entries: loadout row 0 slots 0-2, then row 1 slots 0-2.
    pub loadout: Vec<EquippedLoot>,
    pub consumable: Vec<EquippedLoot>,
    pub incantation: Vec<EquippedLoot>,
    pub ring: Vec<EquippedLoot>,
    pub two_handed: Vec<bool>,
    pub sel_consumable: i32,
    pub sel_incantation: i32,
    pub selected_use_row: i32,
    pub loadout_idx: i32,
}

impl Equipment {
    pub fn new() -> Self {
        Equipment {
            helm: EquippedLoot::default(),
            armor: EquippedLoot::default(),
            gloves: EquippedLoot::default(),
            boots: EquippedLoot::default(),
            loadout: vec![EquippedLoot::default(); LOADOUT_COUNT],
            consumable: vec![EquippedLoot::default(); CONSUMABLE_COUNT],
            incantation: vec![EquippedLoot::default(); INCANTATION_COUNT],
            ring: vec![EquippedLoot::default(); RING_COUNT],
            two_handed: vec![false; 2],
            sel_consumable: 0,
            sel_incantation: 0,
            selected_use_row: 0,
            loadout_idx: 0,
        }
    }

    pub fn loadout_slot(&self, row: usize, slot: usize) -> Option<&EquippedLoot> {
        self.loadout.get(row * 3 + slot)
    }

    pub fn loadout_slot_mut(&mut self, row: usize, slot: usize) -> Option<&mut EquippedLoot> {
        self.loadout.get_mut(row * 3 + slot)
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Beast {
    pub kills: i32,
    pub killed_by: i32,
    pub drops: Vec<i32>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Sanctuary {
    pub creed: i32,
    pub visit_count: i32,
    pub pilgrims: Vec<i32>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct SaltOwner {
    pub salt_tied_up: i32,
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct SaltStatue {
    pub x: f32,
    pub y: f32,
    pub anim: i32,
    pub key: i32,
    pub face: i32,
    pub salt: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SaveData {
    pub is_enhanced: bool,
    pub name: String,
    pub hardcore: bool,
    pub kills: i32,
    pub deaths: i32,
    pub sanctuary_rest_count: i32,
    pub corruption: i32,
    pub challenge_type: i32,
    pub elapsed_time_ticks: i64,
    pub playthrough_number: i32,
    pub last_sanctuary_idx: i32,
    pub current_creed_idx: i32,
    pub respawn_x: f32,
    pub respawn_y: f32,
    pub sanctuary_respawn_x: f32,
    pub sanctuary_respawn_y: f32,
    pub stats: Stats,
    pub creed_standing: Vec<i32>,
    /// Ten rows of four unlocks.
    pub creed_unlocks: Vec<Vec<i32>>,
    pub creed_level: Vec<i32>,
    pub npc_standing: Vec<i32>,
    pub expunged_count: i32,
    pub salt: i32,
    pub gold: i32,
    pub cosmetics: Cosmetics,
    pub equipment: Equipment,
    pub inventory: Vec<Option<Item>>,
    pub beasts: BTreeMap<String, Beast>,
    pub flags: Vec<String>,
    pub sanctuaries: Vec<Sanctuary>,
    pub salt_owner: Option<SaltOwner>,
    pub salt_statue: Option<SaltStatue>,
}

impl SaveData {
    pub fn from_bytes(data: &[u8]) -> Result<Self, SaveError> {
        let mut reader = Cursor::new(data);
        let magic = reader.read_i32::<LittleEndian>()?;
        if magic != SAVE_MAGIC && magic != 0 {
            return Err(SaveError::InvalidMagic(magic));
        }

        let first = read_string(&mut reader)?;
        // A zero header is a legacy Salt and Sanctuary save. Only accept it when the
        // marker string follows, so other files with a zero header are still rejected.
        if magic == 0 && first != "slv|v2" && first != "enh|v2" {
            return Err(SaveError::InvalidMagic(magic));
        }
        let (is_enhanced, name, has_marker) = if first == "slv|v2" || first == "enh|v2" {
            (first == "enh|v2", read_string(&mut reader)?, true)
        } else {
            (false, first, false)
        };

        let hardcore = read_bool(&mut reader)?;
        let kills = reader.read_i32::<LittleEndian>()?;
        let deaths = reader.read_i32::<LittleEndian>()?;
        let sanctuary_rest_count = reader.read_i32::<LittleEndian>()?;
        let corruption = reader.read_i32::<LittleEndian>()?;
        let challenge_type = reader.read_i32::<LittleEndian>()?;
        let elapsed_time_ticks = reader.read_i64::<LittleEndian>()?;
        let playthrough_number = reader.read_i32::<LittleEndian>()?;
        let last_sanctuary_idx = reader.read_i32::<LittleEndian>()?;
        let current_creed_idx = reader.read_i32::<LittleEndian>()?;
        let respawn_x = reader.read_f32::<LittleEndian>()?;
        let respawn_y = reader.read_f32::<LittleEndian>()?;
        let sanctuary_respawn_x = reader.read_f32::<LittleEndian>()?;
        let sanctuary_respawn_y = reader.read_f32::<LittleEndian>()?;

        let stats = Stats {
            level: reader.read_i32::<LittleEndian>()?,
            item_class: read_i32_vec(&mut reader, STAT_ITEM_CLASSES)?,
            tree_unlocks: read_i32_vec(&mut reader, STAT_TREE_UNLOCKS)?,
            class_unlocks: read_i32_vec(&mut reader, STAT_CLASS_UNLOCKS)?,
        };

        let creed_standing = read_i32_vec(&mut reader, CREED_COUNT)?;
        let mut creed_unlocks = Vec::with_capacity(CREED_COUNT);
        for _ in 0..CREED_COUNT {
            creed_unlocks.push(read_i32_vec(&mut reader, 4)?);
        }
        let creed_level = read_i32_vec(&mut reader, CREED_COUNT)?;
        let npc_standing = read_i32_vec(&mut reader, NPC_STANDING_COUNT)?;

        let expunged_count = reader.read_i32::<LittleEndian>()?;
        let salt = reader.read_i32::<LittleEndian>()?;
        let gold = reader.read_i32::<LittleEndian>()?;

        let cosmetics = Cosmetics {
            skin_idx: reader.read_i32::<LittleEndian>()?,
            skin_class: reader.read_i32::<LittleEndian>()?,
            hair: reader.read_i32::<LittleEndian>()?,
            hair_color: reader.read_i32::<LittleEndian>()?,
            beard: reader.read_i32::<LittleEndian>()?,
            beard_color: reader.read_i32::<LittleEndian>()?,
            eye_color: reader.read_i32::<LittleEndian>()?,
        };

        let equipment = read_equipment(&mut reader)?;

        // Saves without a format marker predate the expanded inventory and only store 1024 slots.
        let stored_slots = if has_marker {
            INVENTORY_SLOTS
        } else {
            LEGACY_INVENTORY_SLOTS
        };
        let mut inventory = Vec::with_capacity(stored_slots);
        for _ in 0..stored_slots {
            if read_bool(&mut reader)? {
                inventory.push(Some(read_item(&mut reader)?));
            } else {
                inventory.push(None);
            }
        }
        // Saving always writes a v2 marker, so the in-memory form is always the full size.
        inventory.resize(INVENTORY_SLOTS, None);

        let beast_count = reader.read_i32::<LittleEndian>()?;
        if beast_count < 0 || beast_count > 100_000 {
            return Err(SaveError::InvalidData(format!(
                "invalid beast count {beast_count}"
            )));
        }
        let mut beasts = BTreeMap::new();
        for _ in 0..beast_count {
            let key = read_string(&mut reader)?;
            let kills = reader.read_i32::<LittleEndian>()?;
            let killed_by = reader.read_i32::<LittleEndian>()?;
            let drops = read_i32_vec(&mut reader, 6)?;
            beasts.insert(
                key,
                Beast {
                    kills,
                    killed_by,
                    drops,
                },
            );
        }

        let flag_count = reader.read_i32::<LittleEndian>()?;
        if flag_count < 0 || flag_count > 1_000_000 {
            return Err(SaveError::InvalidData(format!(
                "invalid flag count {flag_count}"
            )));
        }
        let mut flags = Vec::with_capacity(flag_count as usize);
        for _ in 0..flag_count {
            flags.push(read_string(&mut reader)?);
        }

        let mut sanctuaries = Vec::with_capacity(SANCTUARY_COUNT);
        for _ in 0..SANCTUARY_COUNT {
            sanctuaries.push(Sanctuary {
                creed: reader.read_i32::<LittleEndian>()?,
                visit_count: reader.read_i32::<LittleEndian>()?,
                pilgrims: read_i32_vec(&mut reader, 4)?,
            });
        }

        let salt_owner = if read_bool(&mut reader)? {
            Some(SaltOwner {
                salt_tied_up: reader.read_i32::<LittleEndian>()?,
                x: reader.read_f32::<LittleEndian>()?,
                y: reader.read_f32::<LittleEndian>()?,
            })
        } else {
            None
        };

        let salt_statue = if read_bool(&mut reader)? {
            Some(SaltStatue {
                x: reader.read_f32::<LittleEndian>()?,
                y: reader.read_f32::<LittleEndian>()?,
                anim: reader.read_i32::<LittleEndian>()?,
                key: reader.read_i32::<LittleEndian>()?,
                face: reader.read_i32::<LittleEndian>()?,
                salt: reader.read_i32::<LittleEndian>()?,
            })
        } else {
            None
        };

        // The game opens saves with OpenOrCreate and does not truncate, so a shorter save written over a longer one can leave zeroes or stale bytes at the end.
        // The vanilla reader stops after the salt statue flag and ignores them.
        let _ = reader.position();

        Ok(SaveData {
            is_enhanced,
            name,
            hardcore,
            kills,
            deaths,
            sanctuary_rest_count,
            corruption,
            challenge_type,
            elapsed_time_ticks,
            playthrough_number,
            last_sanctuary_idx,
            current_creed_idx,
            respawn_x,
            respawn_y,
            sanctuary_respawn_x,
            sanctuary_respawn_y,
            stats,
            creed_standing,
            creed_unlocks,
            creed_level,
            npc_standing,
            expunged_count,
            salt,
            gold,
            cosmetics,
            equipment,
            inventory,
            beasts,
            flags,
            sanctuaries,
            salt_owner,
            salt_statue,
        })
    }

    pub fn to_bytes(&self) -> Result<Vec<u8>, SaveError> {
        let mut out = Vec::new();
        out.write_i32::<LittleEndian>(SAVE_MAGIC)?;
        write_string(&mut out, if self.is_enhanced { "enh|v2" } else { "slv|v2" })?;
        write_string(&mut out, &self.name)?;
        write_bool(&mut out, self.hardcore)?;
        out.write_i32::<LittleEndian>(self.kills)?;
        out.write_i32::<LittleEndian>(self.deaths)?;
        out.write_i32::<LittleEndian>(self.sanctuary_rest_count)?;
        out.write_i32::<LittleEndian>(self.corruption)?;
        out.write_i32::<LittleEndian>(self.challenge_type)?;
        out.write_i64::<LittleEndian>(self.elapsed_time_ticks)?;
        out.write_i32::<LittleEndian>(self.playthrough_number)?;
        out.write_i32::<LittleEndian>(self.last_sanctuary_idx)?;
        out.write_i32::<LittleEndian>(self.current_creed_idx)?;
        out.write_f32::<LittleEndian>(self.respawn_x)?;
        out.write_f32::<LittleEndian>(self.respawn_y)?;
        out.write_f32::<LittleEndian>(self.sanctuary_respawn_x)?;
        out.write_f32::<LittleEndian>(self.sanctuary_respawn_y)?;

        out.write_i32::<LittleEndian>(self.stats.level)?;
        write_fixed_i32(&mut out, &self.stats.item_class, STAT_ITEM_CLASSES)?;
        write_fixed_i32(&mut out, &self.stats.tree_unlocks, STAT_TREE_UNLOCKS)?;
        write_fixed_i32(&mut out, &self.stats.class_unlocks, STAT_CLASS_UNLOCKS)?;

        write_fixed_i32(&mut out, &self.creed_standing, CREED_COUNT)?;
        for row in 0..CREED_COUNT {
            let empty = Vec::new();
            let values = self.creed_unlocks.get(row).unwrap_or(&empty);
            write_fixed_i32(&mut out, values, 4)?;
        }
        write_fixed_i32(&mut out, &self.creed_level, CREED_COUNT)?;
        write_fixed_i32(&mut out, &self.npc_standing, NPC_STANDING_COUNT)?;

        out.write_i32::<LittleEndian>(self.expunged_count)?;
        out.write_i32::<LittleEndian>(self.salt)?;
        out.write_i32::<LittleEndian>(self.gold)?;

        out.write_i32::<LittleEndian>(self.cosmetics.skin_idx)?;
        out.write_i32::<LittleEndian>(self.cosmetics.skin_class)?;
        out.write_i32::<LittleEndian>(self.cosmetics.hair)?;
        out.write_i32::<LittleEndian>(self.cosmetics.hair_color)?;
        out.write_i32::<LittleEndian>(self.cosmetics.beard)?;
        out.write_i32::<LittleEndian>(self.cosmetics.beard_color)?;
        out.write_i32::<LittleEndian>(self.cosmetics.eye_color)?;

        write_equipment(&mut out, &self.equipment)?;

        for slot in 0..INVENTORY_SLOTS {
            match self.inventory.get(slot).and_then(|v| v.as_ref()) {
                Some(item) => {
                    write_bool(&mut out, true)?;
                    write_item(&mut out, item)?;
                }
                None => write_bool(&mut out, false)?,
            }
        }

        out.write_i32::<LittleEndian>(self.beasts.len() as i32)?;
        for (key, beast) in &self.beasts {
            write_string(&mut out, key)?;
            out.write_i32::<LittleEndian>(beast.kills)?;
            out.write_i32::<LittleEndian>(beast.killed_by)?;
            write_fixed_i32(&mut out, &beast.drops, 6)?;
        }

        out.write_i32::<LittleEndian>(self.flags.len() as i32)?;
        for flag in &self.flags {
            write_string(&mut out, flag)?;
        }

        for index in 0..SANCTUARY_COUNT {
            if let Some(sanctuary) = self.sanctuaries.get(index) {
                out.write_i32::<LittleEndian>(sanctuary.creed)?;
                out.write_i32::<LittleEndian>(sanctuary.visit_count)?;
                write_fixed_i32(&mut out, &sanctuary.pilgrims, 4)?;
            } else {
                out.write_i32::<LittleEndian>(0)?;
                out.write_i32::<LittleEndian>(0)?;
                write_fixed_i32(&mut out, &Vec::new(), 4)?;
            }
        }

        match &self.salt_owner {
            Some(owner) => {
                write_bool(&mut out, true)?;
                out.write_i32::<LittleEndian>(owner.salt_tied_up)?;
                out.write_f32::<LittleEndian>(owner.x)?;
                out.write_f32::<LittleEndian>(owner.y)?;
            }
            None => write_bool(&mut out, false)?,
        }

        match &self.salt_statue {
            Some(statue) => {
                write_bool(&mut out, true)?;
                out.write_f32::<LittleEndian>(statue.x)?;
                out.write_f32::<LittleEndian>(statue.y)?;
                out.write_i32::<LittleEndian>(statue.anim)?;
                out.write_i32::<LittleEndian>(statue.key)?;
                out.write_i32::<LittleEndian>(statue.face)?;
                out.write_i32::<LittleEndian>(statue.salt)?;
            }
            None => write_bool(&mut out, false)?,
        }

        Ok(out)
    }

    pub fn load_from_path(path: &Path) -> Result<Self, SaveError> {
        Self::from_bytes(&fs::read(path)?)
    }

    pub fn save_to_path(&self, path: &Path) -> Result<(), SaveError> {
        fs::write(path, self.to_bytes()?)?;
        Ok(())
    }

    pub fn to_json(&self) -> Result<String, SaveError> {
        Ok(save_json(self)?)
    }

    pub fn equipped_count(&self) -> usize {
        self.inventory.iter().filter(|item| item.is_some()).count()
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct RandSegment {
    pub str_flag: String,
    pub texture: String,
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct MonsterTier {
    pub name: String,
    pub tier: i32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct RandomizerExt {
    pub seed: i32,
    pub rand_version: i32,
    pub challenge_5: i32,
    pub challenge_6: i32,
    pub segments: Vec<RandSegment>,
    pub monster_tiers: Vec<MonsterTier>,
}

impl RandomizerExt {
    pub fn from_bytes(data: &[u8]) -> Result<Self, SaveError> {
        let mut reader = Cursor::new(data);
        let seed = reader.read_i32::<LittleEndian>()?;
        let rand_version = reader.read_i32::<LittleEndian>()?;
        let challenge_5 = reader.read_i32::<LittleEndian>()?;
        let challenge_6 = reader.read_i32::<LittleEndian>()?;

        let segment_count = reader.read_i32::<LittleEndian>()?;
        if segment_count < 0 || segment_count > 1_000_000 {
            return Err(SaveError::InvalidData(format!(
                "invalid randomizer segment count {segment_count}"
            )));
        }
        let mut segments = Vec::with_capacity(segment_count as usize);
        for _ in 0..segment_count {
            segments.push(RandSegment {
                str_flag: read_string(&mut reader)?,
                texture: read_string(&mut reader)?,
                x: reader.read_f32::<LittleEndian>()?,
                y: reader.read_f32::<LittleEndian>()?,
            });
        }

        let tier_count = reader.read_i32::<LittleEndian>()?;
        if tier_count < 0 || tier_count > 1_000_000 {
            return Err(SaveError::InvalidData(format!(
                "invalid monster tier count {tier_count}"
            )));
        }
        let mut monster_tiers = Vec::with_capacity(tier_count as usize);
        for _ in 0..tier_count {
            monster_tiers.push(MonsterTier {
                name: read_string(&mut reader)?,
                tier: reader.read_i32::<LittleEndian>()?,
            });
        }

        let _ = reader.position();

        Ok(RandomizerExt {
            seed,
            rand_version,
            challenge_5,
            challenge_6,
            segments,
            monster_tiers,
        })
    }

    pub fn to_bytes(&self) -> Result<Vec<u8>, SaveError> {
        let mut out = Vec::new();
        out.write_i32::<LittleEndian>(self.seed)?;
        out.write_i32::<LittleEndian>(self.rand_version)?;
        out.write_i32::<LittleEndian>(self.challenge_5)?;
        out.write_i32::<LittleEndian>(self.challenge_6)?;
        out.write_i32::<LittleEndian>(self.segments.len() as i32)?;
        for segment in &self.segments {
            write_string(&mut out, &segment.str_flag)?;
            write_string(&mut out, &segment.texture)?;
            out.write_f32::<LittleEndian>(segment.x)?;
            out.write_f32::<LittleEndian>(segment.y)?;
        }
        out.write_i32::<LittleEndian>(self.monster_tiers.len() as i32)?;
        for tier in &self.monster_tiers {
            write_string(&mut out, &tier.name)?;
            out.write_i32::<LittleEndian>(tier.tier)?;
        }
        Ok(out)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SaveSlot {
    pub save: SaveData,
    pub randomizer: Option<RandomizerExt>,
}

impl SaveSlot {
    pub fn load(slv_path: &Path) -> Result<Self, SaveError> {
        let save = SaveData::load_from_path(slv_path)?;
        let rand_path = randomizer_path(slv_path);
        let randomizer = if rand_path.exists() {
            Some(RandomizerExt::from_bytes(&fs::read(rand_path)?)?)
        } else {
            None
        };
        Ok(SaveSlot { save, randomizer })
    }

    pub fn save(&self, slv_path: &Path) -> Result<(), SaveError> {
        self.save.save_to_path(slv_path)?;
        let rand_path = randomizer_path(slv_path);
        if let Some(randomizer) = &self.randomizer {
            fs::write(rand_path, randomizer.to_bytes()?)?;
        } else if rand_path.exists() {
            fs::remove_file(rand_path)?;
        }
        Ok(())
    }
}

pub fn randomizer_path(slv_path: &Path) -> PathBuf {
    slv_path.with_extension("rand")
}

fn read_i32_vec<R: Read>(reader: &mut R, count: usize) -> Result<Vec<i32>, SaveError> {
    let mut values = Vec::with_capacity(count);
    for _ in 0..count {
        values.push(reader.read_i32::<LittleEndian>()?);
    }
    Ok(values)
}

fn write_fixed_i32<W: Write>(
    writer: &mut W,
    values: &[i32],
    count: usize,
) -> Result<(), SaveError> {
    for i in 0..count {
        writer.write_i32::<LittleEndian>(values.get(i).copied().unwrap_or(0))?;
    }
    Ok(())
}

fn read_equipped<R: Read>(reader: &mut R) -> Result<EquippedLoot, SaveError> {
    Ok(EquippedLoot {
        catalog_idx: reader.read_i32::<LittleEndian>()?,
        category: reader.read_i32::<LittleEndian>()?,
        inv_idx: reader.read_i32::<LittleEndian>()?,
    })
}

fn write_equipped<W: Write>(writer: &mut W, loot: &EquippedLoot) -> Result<(), SaveError> {
    writer.write_i32::<LittleEndian>(loot.catalog_idx)?;
    writer.write_i32::<LittleEndian>(loot.category)?;
    writer.write_i32::<LittleEndian>(loot.inv_idx)?;
    Ok(())
}

fn read_equipment<R: Read>(reader: &mut R) -> Result<Equipment, SaveError> {
    let helm = read_equipped(reader)?;
    let armor = read_equipped(reader)?;
    let gloves = read_equipped(reader)?;
    let boots = read_equipped(reader)?;

    let mut loadout = Vec::with_capacity(LOADOUT_COUNT);
    for _ in 0..LOADOUT_COUNT {
        loadout.push(read_equipped(reader)?);
    }
    let mut consumable = Vec::with_capacity(CONSUMABLE_COUNT);
    for _ in 0..CONSUMABLE_COUNT {
        consumable.push(read_equipped(reader)?);
    }
    let mut incantation = Vec::with_capacity(INCANTATION_COUNT);
    for _ in 0..INCANTATION_COUNT {
        incantation.push(read_equipped(reader)?);
    }
    let mut ring = Vec::with_capacity(RING_COUNT);
    for _ in 0..RING_COUNT {
        ring.push(read_equipped(reader)?);
    }
    let mut two_handed = Vec::with_capacity(2);
    for _ in 0..2 {
        two_handed.push(read_bool(reader)?);
    }
    Ok(Equipment {
        helm,
        armor,
        gloves,
        boots,
        loadout,
        consumable,
        incantation,
        ring,
        two_handed,
        sel_consumable: reader.read_i32::<LittleEndian>()?,
        sel_incantation: reader.read_i32::<LittleEndian>()?,
        selected_use_row: reader.read_i32::<LittleEndian>()?,
        loadout_idx: reader.read_i32::<LittleEndian>()?,
    })
}

fn write_equipment<W: Write>(writer: &mut W, equipment: &Equipment) -> Result<(), SaveError> {
    write_equipped(writer, &equipment.helm)?;
    write_equipped(writer, &equipment.armor)?;
    write_equipped(writer, &equipment.gloves)?;
    write_equipped(writer, &equipment.boots)?;

    for i in 0..LOADOUT_COUNT {
        write_equipped(
            writer,
            equipment.loadout.get(i).unwrap_or(&EquippedLoot::default()),
        )?;
    }
    for i in 0..CONSUMABLE_COUNT {
        write_equipped(
            writer,
            equipment
                .consumable
                .get(i)
                .unwrap_or(&EquippedLoot::default()),
        )?;
    }
    for i in 0..INCANTATION_COUNT {
        write_equipped(
            writer,
            equipment
                .incantation
                .get(i)
                .unwrap_or(&EquippedLoot::default()),
        )?;
    }
    for i in 0..RING_COUNT {
        write_equipped(
            writer,
            equipment.ring.get(i).unwrap_or(&EquippedLoot::default()),
        )?;
    }
    for i in 0..2 {
        write_bool(
            writer,
            equipment.two_handed.get(i).copied().unwrap_or(false),
        )?;
    }
    writer.write_i32::<LittleEndian>(equipment.sel_consumable)?;
    writer.write_i32::<LittleEndian>(equipment.sel_incantation)?;
    writer.write_i32::<LittleEndian>(equipment.selected_use_row)?;
    writer.write_i32::<LittleEndian>(equipment.loadout_idx)?;
    Ok(())
}

fn read_item<R: Read>(reader: &mut R) -> Result<Item, SaveError> {
    Ok(Item {
        name: read_string(reader)?,
        durability: reader.read_f32::<LittleEndian>()?,
        count: reader.read_i32::<LittleEndian>()?,
        category: reader.read_i32::<LittleEndian>()?,
        upgrade: reader.read_i32::<LittleEndian>()?,
        elemental: reader.read_i32::<LittleEndian>()?,
        sanctuary_consumable_creed: reader.read_i32::<LittleEndian>()?,
    })
}

fn write_item<W: Write>(writer: &mut W, item: &Item) -> Result<(), SaveError> {
    write_string(writer, &item.name)?;
    writer.write_f32::<LittleEndian>(item.durability)?;
    writer.write_i32::<LittleEndian>(item.count)?;
    writer.write_i32::<LittleEndian>(item.category)?;
    writer.write_i32::<LittleEndian>(item.upgrade)?;
    writer.write_i32::<LittleEndian>(item.elemental)?;
    writer.write_i32::<LittleEndian>(item.sanctuary_consumable_creed)?;
    Ok(())
}

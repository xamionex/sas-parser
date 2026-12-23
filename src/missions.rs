//! Reader for the SaS2 mission catalog (Missions/data/missions.zms): roaming mages, hunts and bounty templates.

use crate::utils::{SaveError, read_string};
use byteorder::{LittleEndian, ReadBytesExt};
use std::io::Cursor;

const LANGUAGES: usize = 13;
const RUNES: usize = 5;

/// Mission.GetMissionType values.
pub const TYPE_WORLD: i32 = 0;
pub const TYPE_NAMED_HUNT: i32 = 1;
pub const TYPE_FATED_HUNT: i32 = 2;
pub const TYPE_BOUNTY_TEMPLATE: i32 = 5;

/// MissionTargetFlags values.
pub const FLAG_HIDDEN: i32 = 19;
pub const FLAG_OPTIONAL: i32 = 20;
pub const FLAG_AMBUSH_SUMMON: i32 = 21;
pub const FLAG_AMBUSH_RAGE: i32 = 22;
pub const FLAG_EYE_SEEKER: i32 = 34;
pub const FLAG_HEART_SEEKER: i32 = 35;

/// Target flags that are followed by a list of path points.
const PATH_FLAGS: std::ops::RangeInclusive<i32> = 23..=32;

const FIELD_TYPE: i32 = 19;

/// One mage of a mission. Texts are the English ones.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MissionTarget {
    pub title: String,
    pub monster: String,
    pub tier: i32,
    pub flags: Vec<i32>,
}

impl MissionTarget {
    /// The hunt cannot be finished without this mage.
    pub fn is_required(&self) -> bool {
        !self.flags.contains(&FLAG_HIDDEN) && !self.flags.contains(&FLAG_OPTIONAL)
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Mission {
    pub name: String,
    pub title: String,
    pub description: String,
    pub area: i32,
    pub tier: i32,
    /// One of the TYPE constants, or another value for missions without mages.
    pub kind: i32,
    pub targets: Vec<MissionTarget>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct MissionCatalog {
    pub missions: Vec<Mission>,
}

impl MissionCatalog {
    pub fn load_from_bytes(data: &[u8]) -> Result<Self, SaveError> {
        let mut reader = Cursor::new(data);
        let count = read_count(&mut reader)?;
        let missions = (0..count).map(|_| read_mission(&mut reader)).collect::<Result<_, _>>()?;
        if reader.position() != data.len() as u64 {
            return Err(SaveError::InvalidData("trailing data after the last mission".into()));
        }
        Ok(Self { missions })
    }

    pub fn find(&self, name: &str) -> Option<&Mission> {
        self.missions.iter().find(|mission| mission.name == name)
    }
}

fn read_int(reader: &mut Cursor<&[u8]>) -> Result<i32, SaveError> {
    Ok(reader.read_i32::<LittleEndian>()?)
}

fn read_count(reader: &mut Cursor<&[u8]>) -> Result<i32, SaveError> {
    let count = read_int(reader)?;
    if count < 0 {
        return Err(SaveError::InvalidData(format!("negative count {count}")));
    }
    Ok(count)
}

fn read_ints(reader: &mut Cursor<&[u8]>) -> Result<Vec<i32>, SaveError> {
    (0..read_count(reader)?).map(|_| read_int(reader)).collect()
}

/// Read one text per language and keep the first.
fn read_text(reader: &mut Cursor<&[u8]>) -> Result<String, SaveError> {
    let english = read_string(reader)?;
    for _ in 1..LANGUAGES {
        read_string(reader)?;
    }
    Ok(english)
}

fn read_target(reader: &mut Cursor<&[u8]>) -> Result<MissionTarget, SaveError> {
    let title = read_text(reader)?;
    let _name = read_text(reader)?;
    let monster = read_string(reader)?;
    let _alt_monster = read_string(reader)?;
    let _kill_count = read_int(reader)?;
    let tier = read_int(reader)?;
    let flags = read_ints(reader)?;
    if flags.iter().any(|flag| PATH_FLAGS.contains(flag)) {
        for _ in 0..read_count(reader)? {
            reader.read_f32::<LittleEndian>()?;
            reader.read_f32::<LittleEndian>()?;
        }
    }
    let _description = read_text(reader)?;
    Ok(MissionTarget { title, monster, tier, flags })
}

fn read_mission(reader: &mut Cursor<&[u8]>) -> Result<Mission, SaveError> {
    let name = read_string(reader)?;
    let title = read_text(reader)?;
    let description = read_text(reader)?;
    let targets = (0..read_count(reader)?).map(|_| read_target(reader)).collect::<Result<_, _>>()?;
    let _flags = read_ints(reader)?;
    let area = read_int(reader)?;
    let _value = read_int(reader)?;
    let tier = read_int(reader)?;
    for _ in 0..RUNES {
        read_int(reader)?;
    }
    for _ in 0..read_count(reader)? {
        read_string(reader)?;
    }
    let mut kind = 0;
    for _ in 0..read_count(reader)? {
        let id = read_int(reader)?;
        match read_int(reader)? {
            0 => {
                reader.read_f32::<LittleEndian>()?;
            }
            1 | 3 | 4 => {
                read_string(reader)?;
            }
            2 | 5 => {
                let value = read_int(reader)?;
                if id == FIELD_TYPE {
                    kind = value;
                }
            }
            _ => {}
        }
    }
    Ok(Mission { name, title, description, area, tier, kind, targets })
}

#[cfg(test)]
mod tests {
    use super::*;

    const GAME: &str = "/home/petar/.local/share/Steam/steamapps/common/Project Mage";

    #[test]
    fn reads_every_mission_of_the_game() {
        let data = std::fs::read(format!("{GAME}/Missions/data/missions.zms")).unwrap();
        let catalog = MissionCatalog::load_from_bytes(&data).unwrap();
        assert_eq!(catalog.missions.len(), 77);
        let village = catalog.find("w_village").unwrap();
        assert_eq!((village.kind, village.area, village.targets.len()), (TYPE_WORLD, 1, 15));
        assert_eq!((village.targets[1].monster.as_str(), village.targets[7].tier), ("cryomancer", 5));
        assert!(village.targets.iter().all(|target| !target.is_required()));
        let hunt = catalog.find("m_pyro").unwrap();
        assert_eq!((hunt.kind, hunt.title.as_str()), (TYPE_NAMED_HUNT, "Devour Arzhan-Tin"));
        assert!(hunt.targets[0].is_required() && !hunt.targets[1].is_required());
    }

    #[test]
    fn a_cut_file_is_an_error() {
        let data = std::fs::read(format!("{GAME}/Missions/data/missions.zms")).unwrap();
        assert!(MissionCatalog::load_from_bytes(&data[..data.len() - 1]).is_err());
        assert!(MissionCatalog::load_from_bytes(&[255; 4]).is_err());
    }
}

//! Game selection and a common wrapper for both save formats.

use crate::sas1;
use crate::types::SaveData as Sas2SaveData;
use crate::utils::{SaveError, read_7bit_encoded_int};
use std::fs;
use std::path::Path;

/// The binary edition. A SaS1 edition defaults to SaS1 and a SaS2 edition defaults to SaS2, but both editions can open either game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edition {
    Sas1,
    Sas2,
}

impl Edition {
    pub fn default_game(self) -> Game {
        match self {
            Edition::Sas1 => Game::Sas1,
            Edition::Sas2 => Game::Sas2,
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Edition::Sas1 => "SaS1",
            Edition::Sas2 => "SaS2",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Edition::Sas1 => "Salt and Sanctuary",
            Edition::Sas2 => "Salt and Sacrifice",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Game {
    Sas1,
    Sas2,
}

impl Game {
    pub fn label(self) -> &'static str {
        match self {
            Game::Sas1 => "Salt and Sanctuary",
            Game::Sas2 => "Salt and Sacrifice",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Game::Sas1 => "SaS1",
            Game::Sas2 => "SaS2",
        }
    }
}

/// A save from either game. Use `as_sas1`/`as_sas2` for game-specific editing.
#[derive(Debug, Clone)]
pub enum GameSave {
    Sas1(sas1::SaveData),
    Sas2(Sas2SaveData),
}

impl GameSave {
    /// Load a save from disk, detecting the game from the header.
    pub fn load(path: &Path) -> Result<Self, SaveError> {
        let data = fs::read(path)?;
        Self::from_bytes(&data)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, SaveError> {
        if data.len() < 4 {
            return Err(SaveError::InvalidData("save is too short".into()));
        }
        let header = i32::from_le_bytes([data[0], data[1], data[2], data[3]]);
        let sas1_header = header == sas1::SAVE_MAGIC
            || (header == 0
                && peek_save_name(data, 4)
                    .is_some_and(|name| name == "slv|v2" || name == "enh|v2"));
        if sas1_header {
            Ok(GameSave::Sas1(sas1::SaveData::from_bytes(data)?))
        } else {
            Ok(GameSave::Sas2(Sas2SaveData::from_bytes(data)?))
        }
    }

    pub fn to_bytes(&self) -> Result<Vec<u8>, SaveError> {
        match self {
            GameSave::Sas1(save) => save.to_bytes(),
            GameSave::Sas2(save) => save.to_bytes(),
        }
    }

    pub fn save(&self, path: &Path) -> Result<(), SaveError> {
        fs::write(path, self.to_bytes()?)?;
        Ok(())
    }

    pub fn game(&self) -> Game {
        match self {
            GameSave::Sas1(_) => Game::Sas1,
            GameSave::Sas2(_) => Game::Sas2,
        }
    }

    pub fn as_sas1(&self) -> Option<&sas1::SaveData> {
        match self {
            GameSave::Sas1(save) => Some(save),
            GameSave::Sas2(_) => None,
        }
    }

    pub fn as_sas1_mut(&mut self) -> Option<&mut sas1::SaveData> {
        match self {
            GameSave::Sas1(save) => Some(save),
            GameSave::Sas2(_) => None,
        }
    }

    pub fn as_sas2(&self) -> Option<&Sas2SaveData> {
        match self {
            GameSave::Sas2(save) => Some(save),
            GameSave::Sas1(_) => None,
        }
    }

    pub fn as_sas2_mut(&mut self) -> Option<&mut Sas2SaveData> {
        match self {
            GameSave::Sas2(save) => Some(save),
            GameSave::Sas1(_) => None,
        }
    }

    /// JSON export. Only the SaS1 model derives serde at the moment.
    pub fn to_json(&self) -> Result<String, SaveError> {
        match self {
            GameSave::Sas1(save) => Ok(serde_json::to_string_pretty(save)?),
            GameSave::Sas2(_) => Err(SaveError::InvalidData(
                "JSON export is not available for SaS2 saves yet".into(),
            )),
        }
    }
}

/// Detect the game from a game folder layout.
pub fn detect_game_folder(root: &Path) -> Option<Game> {
    if root.join("Loot").join("data").join("loot.zls").exists() {
        return Some(Game::Sas2);
    }
    let sas1_loot = root.join("loot").join("data");
    if sas1_loot.join("classic").join("loot.zlx").exists()
        || sas1_loot.join("enhanced").join("loot.zlx").exists()
    {
        return Some(Game::Sas1);
    }
    None
}

/// Peek at a save header without parsing the whole file.
pub fn detect_save_game(path: &Path) -> Option<Game> {
    let data = fs::read(path).ok()?;
    if data.len() < 4 {
        return None;
    }
    let header = i32::from_le_bytes([data[0], data[1], data[2], data[3]]);
    if header == sas1::SAVE_MAGIC {
        Some(Game::Sas1)
    } else if header == 0
        && peek_save_name(&data, 4).is_some_and(|name| name == "slv|v2" || name == "enh|v2")
    {
        Some(Game::Sas1)
    } else if (17..=100).contains(&header) || header > 100 {
        Some(Game::Sas2)
    } else {
        None
    }
}

/// Read a .NET string without consuming more than the available data.
pub fn peek_save_name(data: &[u8], offset: usize) -> Option<String> {
    let mut cursor = std::io::Cursor::new(&data[offset..]);
    let len = read_7bit_encoded_int(&mut cursor).ok()? as usize;
    let start = offset + cursor.position() as usize;
    let end = start.checked_add(len)?;
    if end > data.len() {
        return None;
    }
    Some(String::from_utf8_lossy(&data[start..end]).into_owned())
}

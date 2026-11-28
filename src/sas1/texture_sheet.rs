//! Salt and Sanctuary texture sheet format (`texturesheet/data/master.zcm`).
use crate::utils::{SaveError, read_string_lossy, write_string};
use byteorder::{LittleEndian, ReadBytesExt, WriteBytesExt};
use std::collections::HashMap;
use std::fs;
use std::io::Cursor;
use std::path::Path;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpriteCell {
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub origin_x: f32,
    pub origin_y: f32,
    pub char_ref: i32,
    pub flags: i32,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct TextureSheet {
    pub name: String,
    pub kind: i32,
    pub cells: Vec<Option<SpriteCell>>,
}

#[derive(Debug, Clone, Default)]
pub struct TextureSheetCatalog {
    pub sheets: Vec<TextureSheet>,
    pub by_name: HashMap<String, usize>,
}

impl TextureSheetCatalog {
    pub fn load(path: &Path) -> Result<Self, SaveError> {
        Self::from_bytes(&fs::read(path)?)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, SaveError> {
        let mut reader = Cursor::new(data);
        let count = reader.read_i32::<LittleEndian>()?;
        if count < 0 || count > 100_000 {
            return Err(SaveError::InvalidData(format!(
                "invalid texture sheet count {count}"
            )));
        }
        let mut sheets = Vec::with_capacity(count as usize);
        let mut by_name = HashMap::with_capacity(count as usize);
        for index in 0..count as usize {
            let name = read_string_lossy(&mut reader)?;
            let kind = reader.read_i32::<LittleEndian>()?;
            let cell_count = reader.read_i32::<LittleEndian>()?;
            if cell_count < 0 || cell_count > 1_000_000 {
                return Err(SaveError::InvalidData(format!(
                    "invalid cell count {cell_count}"
                )));
            }
            let mut cells = Vec::with_capacity(cell_count as usize);
            for _ in 0..cell_count {
                if reader.read_u8()? == 0 {
                    cells.push(None);
                    continue;
                }
                let cell_name = read_string_lossy(&mut reader)?;
                let x = reader.read_i32::<LittleEndian>()?;
                let y = reader.read_i32::<LittleEndian>()?;
                let width = reader.read_i32::<LittleEndian>()?;
                let height = reader.read_i32::<LittleEndian>()?;
                let origin_x = reader.read_f32::<LittleEndian>()?;
                let origin_y = reader.read_f32::<LittleEndian>()?;
                let (char_ref, flags) = match kind {
                    1 => (
                        reader.read_i32::<LittleEndian>()?,
                        reader.read_i32::<LittleEndian>()?,
                    ),
                    2 | 4 => (0, reader.read_i32::<LittleEndian>()?),
                    _ => (0, 0),
                };
                cells.push(Some(SpriteCell {
                    name: cell_name,
                    x,
                    y,
                    width,
                    height,
                    origin_x,
                    origin_y,
                    char_ref,
                    flags,
                }));
            }
            by_name.insert(name.clone(), index);
            sheets.push(TextureSheet { name, kind, cells });
        }
        Ok(TextureSheetCatalog { sheets, by_name })
    }

    pub fn to_bytes(&self) -> Result<Vec<u8>, SaveError> {
        let mut out = Vec::new();
        out.write_i32::<LittleEndian>(self.sheets.len() as i32)?;
        for sheet in &self.sheets {
            write_string(&mut out, &sheet.name)?;
            out.write_i32::<LittleEndian>(sheet.kind)?;
            out.write_i32::<LittleEndian>(sheet.cells.len() as i32)?;
            for cell in &sheet.cells {
                match cell {
                    Some(cell) => {
                        out.write_u8(1)?;
                        write_string(&mut out, &cell.name)?;
                        out.write_i32::<LittleEndian>(cell.x)?;
                        out.write_i32::<LittleEndian>(cell.y)?;
                        out.write_i32::<LittleEndian>(cell.width)?;
                        out.write_i32::<LittleEndian>(cell.height)?;
                        out.write_f32::<LittleEndian>(cell.origin_x)?;
                        out.write_f32::<LittleEndian>(cell.origin_y)?;
                        match sheet.kind {
                            1 => {
                                out.write_i32::<LittleEndian>(cell.char_ref)?;
                                out.write_i32::<LittleEndian>(cell.flags)?;
                            }
                            2 | 4 => out.write_i32::<LittleEndian>(cell.flags)?,
                            _ => {}
                        }
                    }
                    None => out.write_u8(0)?,
                }
            }
        }
        Ok(out)
    }

    pub fn save(&self, path: &Path) -> Result<(), SaveError> {
        fs::write(path, self.to_bytes()?)?;
        Ok(())
    }

    pub fn get(&self, name: &str) -> Option<&TextureSheet> {
        self.by_name
            .get(name)
            .and_then(|index| self.sheets.get(*index))
    }

    pub fn get_mut(&mut self, name: &str) -> Option<&mut TextureSheet> {
        let index = *self.by_name.get(name)?;
        self.sheets.get_mut(index)
    }
}

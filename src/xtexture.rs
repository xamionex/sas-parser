use crate::subflags::SubFlagDefCatalog;
use crate::utils::{read_bytes_string, read_string_lossy, write_bytes_string, SaveError};
use byteorder::{LittleEndian, ReadBytesExt, WriteBytesExt};
use std::collections::HashMap;
use std::io::{Cursor, Read, Write};

/// A sprite cell with its source rectangle and origin, taken from the XTexture metadata.
#[derive(Debug, Clone)]
pub struct XSprite {
    pub src_rect: (i32, i32, i32, i32), // x, y, width, height
    pub origin: (f32, f32),             // pivot point in source-space
    pub flags: i32,                     // clothing index (unused for assembly)
}

/// Lightweight version of the XTexture metadata, only the cell array.
#[derive(Debug, Clone)]
pub struct XTextureMeta {
    pub cells: Vec<Option<XSprite>>,
}

impl XTextureMeta {
    /// Load metadata from a standalone '.zsx' texture file (e.g. gfx/arenacheck.zsx).
    /// Uses strict UTF-8 because standalone files are written by the editor/tools.
    pub fn load_from_bytes(data: &[u8], flag_defs: &SubFlagDefCatalog) -> Result<Self, SaveError> {
        let mut r = Cursor::new(data);
        Self::read_from_reader(&mut r, flag_defs)
    }

    /// Convenience: open a file and call 'load_from_bytes'.
    pub fn load_from_path(
        path: &std::path::Path,
        flag_defs: &SubFlagDefCatalog,
    ) -> Result<Self, SaveError> {
        let data = std::fs::read(path).map_err(|e| SaveError::Io(e.into()))?;
        Self::load_from_bytes(&data, flag_defs)
    }

    /// Load **all** texture metadata from a 'master.zcm' bundle.
    /// Uses **lossy** string conversion because some names contain non-UTF-8 bytes.
    pub fn load_all_from_master_bytes(
        data: &[u8],
        flag_defs: &SubFlagDefCatalog,
    ) -> Result<HashMap<String, XTextureMeta>, SaveError> {
        let mut r = Cursor::new(data);
        let count = r.read_i32::<LittleEndian>()?;
        let mut map = HashMap::with_capacity(count as usize);

        for _ in 0..count {
            // Read the texture name, lossy, because the game stores ANSI names here.
            let name = read_string_lossy(&mut r)?;
            let meta = Self::read_from_reader(&mut r, flag_defs)?;
            map.insert(name, meta);
        }

        Ok(map)
    }

    /// Convenience: open a 'master.zcm' file and parse it.
    pub fn load_all_from_master_path(
        path: &std::path::Path,
        flag_defs: &SubFlagDefCatalog,
    ) -> Result<HashMap<String, XTextureMeta>, SaveError> {
        let data = std::fs::read(path).map_err(|e| SaveError::Io(e.into()))?;
        Self::load_all_from_master_bytes(&data, flag_defs)
    }

    /// Reads the XTexture data (type + cells) from the current cursor position.
    fn read_from_reader(
        r: &mut Cursor<&[u8]>,
        flag_defs: &SubFlagDefCatalog,
    ) -> Result<Self, SaveError> {
        let texture_type = r.read_i32::<LittleEndian>()?;
        let cell_count = r.read_i32::<LittleEndian>()?;
        let mut cells = Vec::with_capacity(cell_count as usize);

        for _ in 0..cell_count {
            let exists = r.read_u8()? != 0;
            if !exists {
                cells.push(None);
                continue;
            }

            // Read an XSprite. Use lossy decoding: master.zcm stores ANSI names that may not be
            // valid UTF-8, and a strict failure here would discard the entire bundle's metadata.
            let _name = read_string_lossy(r)?;
            let src_x = r.read_i32::<LittleEndian>()?;
            let src_y = r.read_i32::<LittleEndian>()?;
            let src_w = r.read_i32::<LittleEndian>()?;
            let src_h = r.read_i32::<LittleEndian>()?;
            let origin_x = r.read_f32::<LittleEndian>()?;
            let origin_y = r.read_f32::<LittleEndian>()?;

            let subflag_count = r.read_i32::<LittleEndian>()?;
            for _ in 0..subflag_count {
                skip_subflag(r, flag_defs)?;
            }

            // Read type-specific per-cell fields.
            // For monster textures (type 0) there are none, but we still have to
            // skip them when the texture is of another type, otherwise the cursor
            // will be misaligned for the next entry.
            let flags = match texture_type {
                1 => {
                    // TYPE_CLOTHES: char_ref (i32), flags (i32)
                    let _char_ref = r.read_i32::<LittleEndian>()?;
                    r.read_i32::<LittleEndian>()?
                }
                2 | 4 => {
                    // TYPE_MAP / TYPE_CHAR: flags (i32)
                    r.read_i32::<LittleEndian>()?
                }
                _ => 0, // TYPE_NORMAL / TYPE_CHARACTER, no extra fields
            };

            cells.push(Some(XSprite {
                src_rect: (src_x, src_y, src_w, src_h),
                origin: (origin_x, origin_y),
                flags,
            }));
        }

        Ok(XTextureMeta { cells })
    }
}

// ----------------------------------------------------------------------------
// Lossless model
//
// The types above are a lightweight, lossy view used for read-only assembly.
// The types below preserve every field (including raw, possibly non-UTF-8 name
// bytes and all subflag data) so an XTexture / master.zcm can be round-tripped
// byte-for-byte and edited in place.
// ----------------------------------------------------------------------------

/// One XSpriteSubFlag, mirroring the game's `XSpriteSubFlag` read/write exactly.
/// Fields not indicated by the matching `SubFlagDef` stay at their defaults and
/// are not written, just as the game does.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct XSubFlagRaw {
    pub flag_def_idx: i32,
    pub vector: (f32, f32),
    pub rotation: f32,
    pub flip: bool,
    pub index0: i32,
    pub index1: i32,
    pub options: i32,
}

impl XSubFlagRaw {
    fn read<R: Read>(r: &mut R, flag_defs: &SubFlagDefCatalog) -> Result<Self, SaveError> {
        let flag_def_idx = r.read_i32::<LittleEndian>()?;
        let def = flag_defs.defs.get(flag_def_idx as usize).ok_or_else(|| {
            SaveError::InvalidData(format!(
                "Flag def index {} out of range (max {})",
                flag_def_idx,
                flag_defs.defs.len()
            ))
        })?;

        let mut s = XSubFlagRaw {
            flag_def_idx,
            ..Default::default()
        };
        if def.has_vec {
            s.vector = (r.read_f32::<LittleEndian>()?, r.read_f32::<LittleEndian>()?);
        }
        if def.has_rotation {
            s.rotation = r.read_f32::<LittleEndian>()?;
        }
        if def.has_flip {
            s.flip = r.read_u8()? != 0;
        }
        if def.index_type0 > 0 {
            s.index0 = r.read_i32::<LittleEndian>()?;
        }
        if def.index_type1 > 0 {
            s.index1 = r.read_i32::<LittleEndian>()?;
        }
        if def.options > 0 {
            s.options = r.read_i32::<LittleEndian>()?;
        }
        Ok(s)
    }

    fn write<W: Write>(&self, w: &mut W, flag_defs: &SubFlagDefCatalog) -> Result<(), SaveError> {
        w.write_i32::<LittleEndian>(self.flag_def_idx)?;
        let def = flag_defs.defs.get(self.flag_def_idx as usize).ok_or_else(|| {
            SaveError::InvalidData(format!(
                "Flag def index {} out of range (max {})",
                self.flag_def_idx,
                flag_defs.defs.len()
            ))
        })?;
        if def.has_vec {
            w.write_f32::<LittleEndian>(self.vector.0)?;
            w.write_f32::<LittleEndian>(self.vector.1)?;
        }
        if def.has_rotation {
            w.write_f32::<LittleEndian>(self.rotation)?;
        }
        if def.has_flip {
            w.write_u8(self.flip as u8)?;
        }
        if def.index_type0 > 0 {
            w.write_i32::<LittleEndian>(self.index0)?;
        }
        if def.index_type1 > 0 {
            w.write_i32::<LittleEndian>(self.index1)?;
        }
        if def.options > 0 {
            w.write_i32::<LittleEndian>(self.options)?;
        }
        Ok(())
    }
}

/// One sprite cell with all fields preserved. `name_bytes` keeps the raw,
/// possibly non-UTF-8 name. `char_ref` is only meaningful for type 1; `flags`
/// for types 1/2/4 (mirrors the game). These are written conditioned on the
/// owning texture's type, so the round-trip matches the reader exactly.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct XSpriteRaw {
    pub name_bytes: Vec<u8>,
    pub src_rect: (i32, i32, i32, i32),
    pub origin: (f32, f32),
    pub subflags: Vec<XSubFlagRaw>,
    pub char_ref: i32,
    pub flags: i32,
}

impl XSpriteRaw {
    /// UTF-8 (lossy) view of the sprite name for display purposes.
    pub fn name(&self) -> std::borrow::Cow<'_, str> {
        String::from_utf8_lossy(&self.name_bytes)
    }
}

/// A full XTexture (type + cell array), losslessly preserved.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct XTextureRaw {
    pub texture_type: i32,
    /// `None` entries are cells whose presence byte was `false`.
    pub cells: Vec<Option<XSpriteRaw>>,
}

impl XTextureRaw {
    /// Read a standalone '.zsx' texture (no leading name; just the XTexture body).
    pub fn load_from_bytes(data: &[u8], flag_defs: &SubFlagDefCatalog) -> Result<Self, SaveError> {
        let mut r = Cursor::new(data);
        Self::read(&mut r, flag_defs)
    }

    /// Convenience: open and parse a standalone '.zsx' file.
    pub fn load_from_path(
        path: &std::path::Path,
        flag_defs: &SubFlagDefCatalog,
    ) -> Result<Self, SaveError> {
        let data = std::fs::read(path).map_err(|e| SaveError::Io(e.into()))?;
        Self::load_from_bytes(&data, flag_defs)
    }

    /// Serialize a standalone '.zsx' texture body to bytes.
    pub fn to_bytes(&self, flag_defs: &SubFlagDefCatalog) -> Result<Vec<u8>, SaveError> {
        let mut out = Vec::new();
        self.write(&mut out, flag_defs)?;
        Ok(out)
    }

    /// Convenience: serialize and write a standalone '.zsx' file.
    pub fn save_to_path(
        &self,
        path: &std::path::Path,
        flag_defs: &SubFlagDefCatalog,
    ) -> Result<(), SaveError> {
        let bytes = self.to_bytes(flag_defs)?;
        std::fs::write(path, bytes).map_err(|e| SaveError::Io(e.into()))?;
        Ok(())
    }

    fn read<R: Read>(r: &mut R, flag_defs: &SubFlagDefCatalog) -> Result<Self, SaveError> {
        let texture_type = r.read_i32::<LittleEndian>()?;
        let cell_count = r.read_i32::<LittleEndian>()?;
        if cell_count < 0 {
            return Err(SaveError::InvalidData(format!(
                "Negative cell count {}",
                cell_count
            )));
        }
        let mut cells = Vec::with_capacity(cell_count as usize);
        for _ in 0..cell_count {
            let exists = r.read_u8()? != 0;
            if !exists {
                cells.push(None);
                continue;
            }
            let name_bytes = read_bytes_string(r)?;
            let src_rect = (
                r.read_i32::<LittleEndian>()?,
                r.read_i32::<LittleEndian>()?,
                r.read_i32::<LittleEndian>()?,
                r.read_i32::<LittleEndian>()?,
            );
            let origin = (r.read_f32::<LittleEndian>()?, r.read_f32::<LittleEndian>()?);
            let subflag_count = r.read_i32::<LittleEndian>()?;
            if subflag_count < 0 {
                return Err(SaveError::InvalidData(format!(
                    "Negative subflag count {}",
                    subflag_count
                )));
            }
            let mut subflags = Vec::with_capacity(subflag_count as usize);
            for _ in 0..subflag_count {
                subflags.push(XSubFlagRaw::read(r, flag_defs)?);
            }
            let (char_ref, flags) = match texture_type {
                1 => (
                    r.read_i32::<LittleEndian>()?,
                    r.read_i32::<LittleEndian>()?,
                ),
                2 | 4 => (0, r.read_i32::<LittleEndian>()?),
                _ => (0, 0),
            };
            cells.push(Some(XSpriteRaw {
                name_bytes,
                src_rect,
                origin,
                subflags,
                char_ref,
                flags,
            }));
        }
        Ok(XTextureRaw {
            texture_type,
            cells,
        })
    }

    fn write<W: Write>(&self, w: &mut W, flag_defs: &SubFlagDefCatalog) -> Result<(), SaveError> {
        w.write_i32::<LittleEndian>(self.texture_type)?;
        w.write_i32::<LittleEndian>(self.cells.len() as i32)?;
        for cell in &self.cells {
            match cell {
                None => w.write_u8(0)?,
                Some(s) => {
                    w.write_u8(1)?;
                    write_bytes_string(w, &s.name_bytes)?;
                    w.write_i32::<LittleEndian>(s.src_rect.0)?;
                    w.write_i32::<LittleEndian>(s.src_rect.1)?;
                    w.write_i32::<LittleEndian>(s.src_rect.2)?;
                    w.write_i32::<LittleEndian>(s.src_rect.3)?;
                    w.write_f32::<LittleEndian>(s.origin.0)?;
                    w.write_f32::<LittleEndian>(s.origin.1)?;
                    w.write_i32::<LittleEndian>(s.subflags.len() as i32)?;
                    for sf in &s.subflags {
                        sf.write(w, flag_defs)?;
                    }
                    match self.texture_type {
                        1 => {
                            w.write_i32::<LittleEndian>(s.char_ref)?;
                            w.write_i32::<LittleEndian>(s.flags)?;
                        }
                        2 | 4 => {
                            w.write_i32::<LittleEndian>(s.flags)?;
                        }
                        _ => {}
                    }
                }
            }
        }
        Ok(())
    }
}

/// All textures from a 'master.zcm' bundle, order- and byte-preserving.
/// Names are kept as raw bytes because the game stores ANSI (non-UTF-8) names.
#[derive(Debug, Clone, Default)]
pub struct MasterTextures {
    pub entries: Vec<(Vec<u8>, XTextureRaw)>,
}

impl MasterTextures {
    /// Parse a full 'master.zcm' losslessly.
    pub fn load_from_bytes(data: &[u8], flag_defs: &SubFlagDefCatalog) -> Result<Self, SaveError> {
        let mut r = Cursor::new(data);
        let count = r.read_i32::<LittleEndian>()?;
        if count < 0 {
            return Err(SaveError::InvalidData(format!(
                "Negative texture count {}",
                count
            )));
        }
        let mut entries = Vec::with_capacity(count as usize);
        for _ in 0..count {
            let name_bytes = read_bytes_string(&mut r)?;
            let tex = XTextureRaw::read(&mut r, flag_defs)?;
            entries.push((name_bytes, tex));
        }
        Ok(MasterTextures { entries })
    }

    /// Convenience: open and parse a 'master.zcm' file.
    pub fn load_from_path(
        path: &std::path::Path,
        flag_defs: &SubFlagDefCatalog,
    ) -> Result<Self, SaveError> {
        let data = std::fs::read(path).map_err(|e| SaveError::Io(e.into()))?;
        Self::load_from_bytes(&data, flag_defs)
    }

    /// Serialize the whole bundle back to 'master.zcm' bytes.
    pub fn to_bytes(&self, flag_defs: &SubFlagDefCatalog) -> Result<Vec<u8>, SaveError> {
        let mut out = Vec::new();
        out.write_i32::<LittleEndian>(self.entries.len() as i32)?;
        for (name_bytes, tex) in &self.entries {
            write_bytes_string(&mut out, name_bytes)?;
            tex.write(&mut out, flag_defs)?;
        }
        Ok(out)
    }

    /// Convenience: serialize and write a 'master.zcm' file.
    pub fn save_to_path(
        &self,
        path: &std::path::Path,
        flag_defs: &SubFlagDefCatalog,
    ) -> Result<(), SaveError> {
        let bytes = self.to_bytes(flag_defs)?;
        std::fs::write(path, bytes).map_err(|e| SaveError::Io(e.into()))?;
        Ok(())
    }

    /// Find a texture by its UTF-8 (lossy) name.
    pub fn get(&self, name: &str) -> Option<&XTextureRaw> {
        self.entries
            .iter()
            .find(|(n, _)| String::from_utf8_lossy(n) == name)
            .map(|(_, t)| t)
    }

    /// Mutable lookup by UTF-8 (lossy) name.
    pub fn get_mut(&mut self, name: &str) -> Option<&mut XTextureRaw> {
        self.entries
            .iter_mut()
            .find(|(n, _)| String::from_utf8_lossy(n) == name)
            .map(|(_, t)| t)
    }
}

/// Skips one XSpriteSubFlag in the stream, advancing the cursor correctly.
fn skip_subflag(
    r: &mut Cursor<&[u8]>,
    catalog: &SubFlagDefCatalog,
) -> Result<(), SaveError> {
    let def_idx = r.read_i32::<LittleEndian>()? as usize;
    if def_idx >= catalog.defs.len() {
        return Err(SaveError::InvalidData(format!(
            "Flag def index {} out of range (max {})",
            def_idx,
            catalog.defs.len()
        )));
    }
    let def = &catalog.defs[def_idx];

    if def.has_vec {
        let _ = r.read_f32::<LittleEndian>()?;
        let _ = r.read_f32::<LittleEndian>()?;
    }
    if def.has_rotation {
        let _ = r.read_f32::<LittleEndian>()?;
    }
    if def.has_flip {
        let _ = r.read_u8()?;
    }
    if def.index_type0 > 0 {
        let _ = r.read_i32::<LittleEndian>()?;
    }
    if def.index_type1 > 0 {
        let _ = r.read_i32::<LittleEndian>()?;
    }
    if def.options > 0 {
        let _ = r.read_i32::<LittleEndian>()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::subflags::SubFlagDef;

    fn test_flag_defs() -> SubFlagDefCatalog {
        SubFlagDefCatalog {
            defs: vec![
                // idx 0: every optional field present
                SubFlagDef {
                    name: "full".into(),
                    has_vec: true,
                    has_rotation: true,
                    has_flip: true,
                    index_type0: 4,
                    index_type1: 1,
                    meta: 0,
                    options: 1,
                    item_list: vec![],
                },
                // idx 1: minimal (only flag_def_idx is written)
                SubFlagDef {
                    name: "min".into(),
                    has_vec: false,
                    has_rotation: false,
                    has_flip: false,
                    index_type0: 0,
                    index_type1: 0,
                    meta: 0,
                    options: 0,
                    item_list: vec![],
                },
            ],
        }
    }

    fn sample_master() -> MasterTextures {
        MasterTextures {
            entries: vec![
                // type 0, UTF-8 name, gap cell + full subflag
                (
                    b"sprites".to_vec(),
                    XTextureRaw {
                        texture_type: 0,
                        cells: vec![
                            None,
                            Some(XSpriteRaw {
                                name_bytes: b"cellA".to_vec(),
                                src_rect: (1, 2, 3, 4),
                                origin: (1.5, 2.5),
                                subflags: vec![
                                    XSubFlagRaw {
                                        flag_def_idx: 0,
                                        vector: (9.0, 8.0),
                                        rotation: 0.25,
                                        flip: true,
                                        index0: 7,
                                        index1: 3,
                                        options: 2,
                                    },
                                    XSubFlagRaw {
                                        flag_def_idx: 1,
                                        ..Default::default()
                                    },
                                ],
                                char_ref: 0,
                                flags: 0,
                            }),
                        ],
                    },
                ),
                // type 1 (clothes), non-UTF-8 name bytes, char_ref + flags present
                (
                    vec![0x66, 0xE9, 0x6F],
                    XTextureRaw {
                        texture_type: 1,
                        cells: vec![Some(XSpriteRaw {
                            name_bytes: b"c".to_vec(),
                            src_rect: (10, 20, 30, 40),
                            origin: (0.0, -1.0),
                            subflags: vec![],
                            char_ref: 5,
                            flags: 9,
                        })],
                    },
                ),
                // type 4 (char), flags present
                (
                    b"mapthing".to_vec(),
                    XTextureRaw {
                        texture_type: 4,
                        cells: vec![Some(XSpriteRaw {
                            name_bytes: vec![],
                            src_rect: (0, 0, 1, 1),
                            origin: (0.0, 0.0),
                            subflags: vec![],
                            char_ref: 0,
                            flags: 42,
                        })],
                    },
                ),
            ],
        }
    }

    #[test]
    fn master_round_trips_byte_for_byte() {
        let defs = test_flag_defs();
        let master = sample_master();
        let bytes = master.to_bytes(&defs).expect("serialize");
        let parsed = MasterTextures::load_from_bytes(&bytes, &defs).expect("parse");
        let bytes2 = parsed.to_bytes(&defs).expect("reserialize");
        assert_eq!(bytes, bytes2, "master.zcm round-trip is not byte-stable");
        assert_eq!(parsed.entries.len(), 3);
        // non-UTF-8 name preserved exactly
        assert_eq!(parsed.entries[1].0, vec![0x66, 0xE9, 0x6F]);
        // type-specific fields preserved
        assert_eq!(parsed.entries[1].1.cells[0].as_ref().unwrap().char_ref, 5);
        assert_eq!(parsed.entries[2].1.cells[0].as_ref().unwrap().flags, 42);
    }

    #[test]
    fn standalone_zsx_round_trips() {
        let defs = test_flag_defs();
        let tex = sample_master().entries.remove(0).1;
        let bytes = tex.to_bytes(&defs).expect("serialize");
        let parsed = XTextureRaw::load_from_bytes(&bytes, &defs).expect("parse");
        let bytes2 = parsed.to_bytes(&defs).expect("reserialize");
        assert_eq!(bytes, bytes2, ".zsx round-trip is not byte-stable");
        // gap cell preserved
        assert!(parsed.cells[0].is_none());
        assert_eq!(parsed.cells[1].as_ref().unwrap().subflags.len(), 2);
    }
}
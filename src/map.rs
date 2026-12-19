use crate::subflags::SubFlagDefCatalog;
use crate::utils::{SaveError, read_string, write_string};
use crate::xtexture::{MasterTextures, XTextureRaw};
use byteorder::{LittleEndian, ReadBytesExt, WriteBytesExt};
use std::io::{Cursor, Write};

/// Layers of a map. The last one holds the entities.
const LAYERS: usize = 20;

/// Most elements a single list of a map can claim, so a damaged file fails instead of filling the memory.
const MAX_COUNT: i32 = 10_000_000;

/// An entity placed on a map's layer 19 (NPCs, merchants, etc.).
#[derive(Debug, Clone)]
pub struct MapEntity {
    pub idx: i32,
    pub loc: (f32, f32),
    pub int_flag: i32,
    pub texture: String,
    pub str_flag: String,
}

/// A sprite on one of the visual layers.
#[derive(Debug, Clone, PartialEq)]
pub struct MapSeg {
    pub idx: i32,
    pub loc: (f32, f32),
    pub rotation: f32,
    pub scaling: (f32, f32),
    pub texture: String,
    pub flip: u8,
    /// Text and number pairs that actors, doors and spawn points carry after the common fields.
    pub flags: Vec<(String, i32)>,
}

/// A run of equal cells in a column of the collision or layer grid.
pub type CellRun = (i32, u8);

#[derive(Debug, Clone, PartialEq)]
pub struct SequenceSeg {
    pub id: i32,
    pub rotation: f32,
    pub loc: (f32, f32),
    pub scaling: (f32, f32),
}

/// One state of a moving part of the map.
#[derive(Debug, Clone, PartialEq)]
pub struct SequenceState {
    /// One entry per map layer.
    pub layers: Vec<Option<Vec<SequenceSeg>>>,
    pub col_origin: (i32, i32),
    pub col_size: (i32, i32),
    pub col: Vec<i32>,
}

/// A named moving part of the map, such as a door or lift, with its script.
#[derive(Debug, Clone, PartialEq)]
pub struct MapSequence {
    pub name: String,
    pub states: Vec<SequenceState>,
    pub script: Vec<String>,
}

/// A parsed .zax map file. Writing it back without changes gives the same bytes.
#[derive(Debug, Clone, Default)]
pub struct MapData {
    pub x_units: i32,
    pub y_units: i32,
    /// The 19 visual layers.
    pub layers: Vec<Vec<MapSeg>>,
    pub entities: Vec<MapEntity>,
    /// Collision cells, one list of runs per column.
    pub collision: Vec<Vec<CellRun>>,
    /// Indoor and outdoor cells, one list of runs per column.
    pub cell_layers: Vec<Vec<CellRun>>,
    pub sequences: Vec<MapSequence>,
    /// Bytes after the parts the game reads.
    pub trailing: Vec<u8>,
}

fn read_count(r: &mut Cursor<&[u8]>, what: &str) -> Result<i32, SaveError> {
    let count = r.read_i32::<LittleEndian>()?;
    if !(0..=MAX_COUNT).contains(&count) {
        return Err(SaveError::InvalidData(format!("Invalid {what} count {count}")));
    }
    Ok(count)
}

fn read_vec2(r: &mut Cursor<&[u8]>) -> Result<(f32, f32), SaveError> {
    Ok((r.read_f32::<LittleEndian>()?, r.read_f32::<LittleEndian>()?))
}

fn write_vec2(out: &mut Vec<u8>, value: (f32, f32)) -> Result<(), SaveError> {
    out.write_f32::<LittleEndian>(value.0)?;
    out.write_f32::<LittleEndian>(value.1)?;
    Ok(())
}

impl MapData {
    /// Parse a .zax map from raw bytes. `master` and `flag_defs` are needed because the layout of a visual seg depends on its texture type and subflags.
    pub fn load_from_bytes(
        data: &[u8],
        master: &MasterTextures,
        flag_defs: &SubFlagDefCatalog,
    ) -> Result<Self, SaveError> {
        // Unknown textures are taken to have no extra fields.
        Self::load_with(data, &|texture, idx| {
            master.get(texture).map_or(0, |sheet| flag_count(sheet, idx, flag_defs))
        })
    }

    /// Like [`Self::load_from_bytes`], with `flag_count` telling how many text and number pairs a texture and cell store.
    pub fn load_with(data: &[u8], flag_count: &dyn Fn(&str, i32) -> usize) -> Result<Self, SaveError> {
        let mut r = Cursor::new(data);
        let r = &mut r;
        let mut map = MapData {
            x_units: read_count(r, "column")?,
            y_units: r.read_i32::<LittleEndian>()?,
            ..Default::default()
        };
        for _ in 0..LAYERS - 1 {
            let count = read_count(r, "seg")?;
            let segs = (0..count).map(|_| read_seg(r, flag_count));
            map.layers.push(segs.collect::<Result<_, _>>()?);
        }
        for _ in 0..read_count(r, "entity")? {
            map.entities.push(MapEntity {
                idx: r.read_i32::<LittleEndian>()?,
                loc: read_vec2(r)?,
                int_flag: r.read_i32::<LittleEndian>()?,
                texture: read_string(r)?,
                str_flag: read_string(r)?,
            });
        }
        map.collision = read_grid(r, map.x_units)?;
        map.cell_layers = read_grid(r, map.x_units)?;
        for _ in 0..read_count(r, "sequence")? {
            map.sequences.push(read_sequence(r)?);
        }
        map.trailing = data[r.position() as usize..].to_vec();
        Ok(map)
    }

    pub fn to_bytes(&self) -> Result<Vec<u8>, SaveError> {
        let mut out = Vec::new();
        out.write_i32::<LittleEndian>(self.x_units)?;
        out.write_i32::<LittleEndian>(self.y_units)?;
        if self.layers.len() != LAYERS - 1 {
            return Err(SaveError::InvalidData(format!("A map needs {} visual layers", LAYERS - 1)));
        }
        for layer in &self.layers {
            out.write_i32::<LittleEndian>(layer.len() as i32)?;
            for seg in layer {
                out.write_i32::<LittleEndian>(seg.idx)?;
                write_vec2(&mut out, seg.loc)?;
                out.write_f32::<LittleEndian>(seg.rotation)?;
                write_vec2(&mut out, seg.scaling)?;
                write_string(&mut out, &seg.texture)?;
                out.write_u8(seg.flip)?;
                for (text, number) in &seg.flags {
                    write_string(&mut out, text)?;
                    out.write_i32::<LittleEndian>(*number)?;
                }
            }
        }
        out.write_i32::<LittleEndian>(self.entities.len() as i32)?;
        for entity in &self.entities {
            out.write_i32::<LittleEndian>(entity.idx)?;
            write_vec2(&mut out, entity.loc)?;
            out.write_i32::<LittleEndian>(entity.int_flag)?;
            write_string(&mut out, &entity.texture)?;
            write_string(&mut out, &entity.str_flag)?;
        }
        for grid in [&self.collision, &self.cell_layers] {
            for column in grid {
                for (length, value) in column {
                    out.write_i32::<LittleEndian>(*length)?;
                    out.write_u8(*value)?;
                }
                out.write_i32::<LittleEndian>(-1)?;
            }
        }
        out.write_i32::<LittleEndian>(self.sequences.len() as i32)?;
        for sequence in &self.sequences {
            write_sequence(&mut out, sequence)?;
        }
        out.write_all(&self.trailing)?;
        Ok(out)
    }
}

fn read_grid(r: &mut Cursor<&[u8]>, columns: i32) -> Result<Vec<Vec<CellRun>>, SaveError> {
    let mut grid = Vec::new();
    for _ in 0..columns {
        let mut column = Vec::new();
        loop {
            let length = r.read_i32::<LittleEndian>()?;
            if length == -1 {
                break;
            }
            column.push((length, r.read_u8()?));
        }
        grid.push(column);
    }
    Ok(grid)
}

fn read_sequence(r: &mut Cursor<&[u8]>) -> Result<MapSequence, SaveError> {
    let name = read_string(r)?;
    let mut states = Vec::new();
    for _ in 0..read_count(r, "sequence state")? {
        let mut layers = Vec::new();
        for _ in 0..LAYERS {
            if r.read_u8()? == 0 {
                layers.push(None);
                continue;
            }
            let mut segs = Vec::new();
            for _ in 0..read_count(r, "sequence seg")? {
                segs.push(SequenceSeg {
                    id: r.read_i32::<LittleEndian>()?,
                    rotation: r.read_f32::<LittleEndian>()?,
                    loc: read_vec2(r)?,
                    scaling: read_vec2(r)?,
                });
            }
            layers.push(Some(segs));
        }
        let col_origin = (r.read_i32::<LittleEndian>()?, r.read_i32::<LittleEndian>()?);
        let col_size = (read_count(r, "sequence column")?, read_count(r, "sequence row")?);
        let mut col = Vec::new();
        for _ in 0..i64::from(col_size.0) * i64::from(col_size.1) {
            col.push(r.read_i32::<LittleEndian>()?);
        }
        states.push(SequenceState { layers, col_origin, col_size, col });
    }
    let mut script = Vec::new();
    for _ in 0..read_count(r, "script line")? {
        script.push(read_string(r)?);
    }
    Ok(MapSequence { name, states, script })
}

fn write_sequence(out: &mut Vec<u8>, sequence: &MapSequence) -> Result<(), SaveError> {
    write_string(out, &sequence.name)?;
    out.write_i32::<LittleEndian>(sequence.states.len() as i32)?;
    for state in &sequence.states {
        for layer in &state.layers {
            let Some(segs) = layer else {
                out.write_u8(0)?;
                continue;
            };
            out.write_u8(1)?;
            out.write_i32::<LittleEndian>(segs.len() as i32)?;
            for seg in segs {
                out.write_i32::<LittleEndian>(seg.id)?;
                out.write_f32::<LittleEndian>(seg.rotation)?;
                write_vec2(out, seg.loc)?;
                write_vec2(out, seg.scaling)?;
            }
        }
        for value in [state.col_origin.0, state.col_origin.1, state.col_size.0, state.col_size.1] {
            out.write_i32::<LittleEndian>(value)?;
        }
        for value in &state.col {
            out.write_i32::<LittleEndian>(*value)?;
        }
    }
    out.write_i32::<LittleEndian>(sequence.script.len() as i32)?;
    for line in &sequence.script {
        write_string(out, line)?;
    }
    Ok(())
}

/// Number of text and number pairs stored after a seg, following the game's Seg.Read.
pub fn flag_count(tex: &XTextureRaw, idx: i32, flag_defs: &SubFlagDefCatalog) -> usize {
    match tex.texture_type {
        3 => 1,
        2 => {
            let Some(Some(cell)) = tex.cells.get(idx as usize) else {
                return 0;
            };
            let carries = |flag_def_idx: usize, item: usize| {
                let Some(def) = flag_defs.defs.get(flag_def_idx).filter(|def| def.index_type0 == 4) else {
                    return false;
                };
                let Some((kind, _)) = def.item_list.get(item) else {
                    return false;
                };
                match def.name.as_str() {
                    "Map Trigger" => kind == "Door" || kind == "Secret Door",
                    "Map Flag" => kind == "InvaderSpawn" || kind == "AllySpawn",
                    _ => false,
                }
            };
            cell.subflags
                .iter()
                .filter(|sub| carries(sub.flag_def_idx as usize, sub.index0 as usize))
                .count()
        }
        _ => 0,
    }
}

/// Read one visual-layer seg, replicating the game's Seg.Read layout.
fn read_seg(r: &mut Cursor<&[u8]>, flag_count: &dyn Fn(&str, i32) -> usize) -> Result<MapSeg, SaveError> {
    let mut seg = MapSeg {
        idx: r.read_i32::<LittleEndian>()?,
        loc: read_vec2(r)?,
        rotation: r.read_f32::<LittleEndian>()?,
        scaling: read_vec2(r)?,
        texture: read_string(r)?,
        flip: r.read_u8()?,
        flags: Vec::new(),
    };
    for _ in 0..flag_count(&seg.texture, seg.idx) {
        seg.flags.push((read_string(r)?, r.read_i32::<LittleEndian>()?));
    }
    Ok(seg)
}

#[cfg(test)]
mod tests {
    use super::*;

    const GAME: &str = "/home/petar/.local/share/Steam/steamapps/common/Project Mage";

    fn catalogs() -> Option<(MasterTextures, SubFlagDefCatalog)> {
        let gfx = std::path::Path::new(GAME).join("Content/gfx");
        if !gfx.exists() {
            eprintln!("Skipped, the game is not installed");
            return None;
        }
        let flag_defs = SubFlagDefCatalog::load_from_path(&gfx.join("flagdefs.zfd")).unwrap();
        let master = MasterTextures::load_from_path(&gfx.join("master.zcm"), &flag_defs).unwrap();
        Some((master, flag_defs))
    }

    #[test]
    fn parse_camp_map_entities() {
        let Some((master, flag_defs)) = catalogs() else {
            return;
        };
        let data = std::fs::read(std::path::Path::new(GAME).join("Map/data/camp.zax")).unwrap();
        let map = MapData::load_from_bytes(&data, &master, &flag_defs).unwrap();
        for name in ["merchant", "smith", "dawnlight"] {
            assert!(map.entities.iter().any(|e| e.texture == name));
        }
    }

    #[test]
    fn every_installed_map_round_trips() {
        let Some((master, flag_defs)) = catalogs() else {
            return;
        };
        let mut maps = 0;
        for entry in std::fs::read_dir(std::path::Path::new(GAME).join("Map/data")).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_none_or(|e| e != "zax") {
                continue;
            }
            let data = std::fs::read(&path).unwrap();
            let map = MapData::load_from_bytes(&data, &master, &flag_defs)
                .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
            assert!(map.to_bytes().unwrap() == data, "{} changed", path.display());
            println!("{} trailing {}", path.display(), map.trailing.len());
            maps += 1;
        }
        assert!(maps > 0);
    }
}

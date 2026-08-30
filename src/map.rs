use crate::subflags::SubFlagDefCatalog;
use crate::utils::{read_string, SaveError};
use crate::xtexture::MasterTextures;
use byteorder::{LittleEndian, ReadBytesExt};
use std::io::Cursor;

/// An entity placed on a map's layer 19 (NPCs, merchants, etc.).
#[derive(Debug, Clone)]
pub struct MapEntity {
    pub idx: i32,
    pub loc: (f32, f32),
    pub int_flag: i32,
    pub texture: String,
    pub str_flag: String,
}

/// A parsed .zax map file.
/// Only the entity layer (19) is kept, the visual layers are skipped using the texture catalog to know each seg's layout.
#[derive(Debug, Clone, Default)]
pub struct MapData {
    pub x_units: i32,
    pub y_units: i32,
    pub entities: Vec<MapEntity>,
}

impl MapData {
    /// Parse a .zax map from raw bytes. `master` and `flag_defs` are needed to skip the visual layers (seg layout depends on texture type/subflags).
    pub fn load_from_bytes(
        data: &[u8],
        master: &MasterTextures,
        flag_defs: &SubFlagDefCatalog,
    ) -> Result<Self, SaveError> {
        let mut r = Cursor::new(data);
        let x_units = r.read_i32::<LittleEndian>()?;
        let y_units = r.read_i32::<LittleEndian>()?;

        let mut entities = Vec::new();
        for layer in 0..20 {
            let count = r.read_i32::<LittleEndian>()?;
            if count < 0 {
                return Err(SaveError::InvalidData(format!(
                    "Negative seg count {} in layer {}",
                    count, layer
                )));
            }
            if layer == 19 {
                for _ in 0..count {
                    let idx = r.read_i32::<LittleEndian>()?;
                    let lx = r.read_f32::<LittleEndian>()?;
                    let ly = r.read_f32::<LittleEndian>()?;
                    let int_flag = r.read_i32::<LittleEndian>()?;
                    let texture = read_string(&mut r)?;
                    let str_flag = read_string(&mut r)?;
                    entities.push(MapEntity {
                        idx,
                        loc: (lx, ly),
                        int_flag,
                        texture,
                        str_flag,
                    });
                }
            } else {
                for _ in 0..count {
                    read_seg(&mut r, master, flag_defs)?;
                }
            }
        }

        Ok(MapData {
            x_units,
            y_units,
            entities,
        })
    }
}

/// Read one visual-layer seg, replicating the game's Seg.Read layout.
fn read_seg(
    r: &mut Cursor<&[u8]>,
    master: &MasterTextures,
    flag_defs: &SubFlagDefCatalog,
) -> Result<(), SaveError> {
    let _idx = r.read_i32::<LittleEndian>()?;
    let _loc_x = r.read_f32::<LittleEndian>()?;
    let _loc_y = r.read_f32::<LittleEndian>()?;
    let _rotation = r.read_f32::<LittleEndian>()?;
    let _scale_x = r.read_f32::<LittleEndian>()?;
    let _scale_y = r.read_f32::<LittleEndian>()?;
    let texture = read_string(r)?;
    let _flip = r.read_u8()? != 0;

    let Some(tex) = master.get(&texture) else {
        // Unknown texture: assume no extra fields (best effort).
        return Ok(());
    };

    if tex.texture_type == 3 {
        // type 3: strFlag + intFlag follow.
        let _str_flag = read_string(r)?;
        let _int_flag = r.read_i32::<LittleEndian>()?;
    } else if tex.texture_type == 2 {
        // type 2: subflag-driven extras (doors, spawns).
        if let Some(Some(cell)) = tex.cells.get(_idx as usize) {
            for sub in &cell.subflags {
                let Some(def) = flag_defs.defs.get(sub.flag_def_idx as usize) else {
                    continue;
                };
                let is_door = def.name == "Map Trigger"
                    && def.index_type0 == 4
                    && def
                        .item_list
                        .get(sub.index0 as usize)
                        .map(|(a, _)| a == "Door" || a == "Secret Door")
                        .unwrap_or(false);
                let is_spawn = def.name == "Map Flag"
                    && def.index_type0 == 4
                    && def
                        .item_list
                        .get(sub.index0 as usize)
                        .map(|(a, _)| a == "InvaderSpawn" || a == "AllySpawn")
                        .unwrap_or(false);
                if is_door || is_spawn {
                    let _str_flag = read_string(r)?;
                    let _int_flag = r.read_i32::<LittleEndian>()?;
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_camp_map_entities() {
        let game = "/home/petar/.local/share/Steam/steamapps/common/Project Mage";
        let flag_defs = SubFlagDefCatalog::load_from_path(
            &std::path::Path::new(game).join("Content/gfx/flagdefs.zfd"),
        )
        .unwrap();
        let master = MasterTextures::load_from_path(
            &std::path::Path::new(game).join("Content/gfx/master.zcm"),
            &flag_defs,
        )
        .unwrap();
        let data = std::fs::read(
            std::path::Path::new(game).join("Map/data/camp.zax"),
        )
        .unwrap();
        let map = MapData::load_from_bytes(&data, &master, &flag_defs).unwrap();
        assert!(map.entities.iter().any(|e| e.texture == "merchant"));
        assert!(map.entities.iter().any(|e| e.texture == "smith"));
        assert!(map.entities.iter().any(|e| e.texture == "dawnlight"));
    }
}

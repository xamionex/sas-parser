//! Salt and Sanctuary map format (`map/data/{classic,enhanced}/*.zax`).
//!
//! Layout (game `MapEdit.map.Map.Read`): i32 xUnits, i32 yUnits, 19 visual layers of segs, the
//! entity layer 19, a run-length collision grid, a run-length area grid and the sequence list.
//! Visual segs carry an optional string/int flag pair whose presence depends on the seg
//! texture's sheet type and cell flags, so reading needs the texture sheet catalog. SaS1 segs
//! have no flip byte, unlike the SaS2 layout in `crate::map`.
use crate::sas1::texture_sheet::TextureSheetCatalog;
use crate::utils::{SaveError, read_string, write_string};
use byteorder::{LittleEndian, ReadBytesExt, WriteBytesExt};
use std::fs;
use std::io::{Cursor, Read, Write};
use std::path::Path;

pub const LAYER_COUNT: usize = 20;
pub const VISUAL_LAYER_COUNT: usize = 19;
pub const ENTITY_LAYER: usize = 19;
/// Collision cells are 64 world units wide and 32 tall (`ScrollManager` grid).
pub const CELL_WIDTH: f32 = 64.0;
pub const CELL_HEIGHT: f32 = 32.0;

/// Texture sheet kind 2 cell flags that store a string/int flag pair in the map seg.
const FLAGGED_MAP_CELL_FLAGS: [i32; 9] = [9, 10, 11, 13, 14, 15, 22, 29, 30];

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SegFlags {
    pub str_flag: String,
    pub int_flag: i32,
}

/// One placed sprite on a visual layer.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MapSeg {
    pub idx: i32,
    pub loc_x: f32,
    pub loc_y: f32,
    pub rotation: f32,
    pub scale_x: f32,
    pub scale_y: f32,
    pub texture: String,
    /// SaS2 only. Not 0 draws the sprite mirrored.
    pub flip: u8,
    /// SaS1 stores one pair when the texture layout requires it, see [`seg_has_flags`]. SaS2 cells can store several.
    pub flags: Vec<SegFlags>,
}

/// One entity on layer 19 (monster catalog index, facing and script).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MapEntity {
    pub idx: i32,
    pub loc_x: f32,
    pub loc_y: f32,
    pub int_flag: i32,
    pub texture: String,
    pub str_flag: String,
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SequenceSeg {
    pub id: i32,
    pub rotation: f32,
    pub loc_x: f32,
    pub loc_y: f32,
    pub scale_x: f32,
    pub scale_y: f32,
}

/// One recorded sequence state: per-layer seg transforms and a collision patch.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SequenceState {
    /// 20 entries; `None` marks a layer the state does not touch.
    pub layers: Vec<Option<Vec<SequenceSeg>>>,
    pub col_x: i32,
    pub col_y: i32,
    pub col_width: i32,
    pub col_height: i32,
    /// `col_width * col_height` values, x major (`col[x * col_height + y]`); -1 keeps the cell.
    pub col: Vec<i32>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct MapSequence {
    pub name: String,
    pub states: Vec<SequenceState>,
    pub script: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Sas1Map {
    pub x_units: i32,
    pub y_units: i32,
    /// The 19 visual layers (0..18).
    pub layers: Vec<Vec<MapSeg>>,
    pub entities: Vec<MapEntity>,
    /// Collision codes, `x * y_units + y`.
    pub collision: Vec<u8>,
    /// Area and layer tint ids, `x * y_units + y`.
    pub area: Vec<u8>,
    pub sequences: Vec<MapSequence>,
    /// Stale bytes after the sequence list left by MapEdit's non-truncating writer. The game
    /// ignores them; they are kept so an unchanged map saves back byte for byte.
    pub trailing: Vec<u8>,
}

/// Whether a seg using this texture and cell stores the flag pair. Unknown textures resolve to
/// sheet 0 like `Textures.GetTextureIdx`.
pub fn seg_has_flags(
    sheets: &TextureSheetCatalog,
    texture: &str,
    idx: i32,
) -> Result<bool, String> {
    let sheet = sheets
        .get(texture)
        .or_else(|| sheets.sheets.first())
        .ok_or_else(|| "texture sheet catalog is empty".to_string())?;
    match sheet.kind {
        3 => Ok(true),
        2 => {
            let cell = usize::try_from(idx)
                .ok()
                .and_then(|index| sheet.cells.get(index))
                .ok_or_else(|| format!("cell {idx} is out of range for texture '{texture}'"))?;
            let flags = cell.as_ref().map(|cell| cell.flags).unwrap_or(0);
            Ok(FLAGGED_MAP_CELL_FLAGS.contains(&flags))
        }
        _ => Ok(false),
    }
}

fn read_count<R: Read>(reader: &mut R, what: &str, max: i32) -> Result<usize, SaveError> {
    let count = reader.read_i32::<LittleEndian>()?;
    if count < 0 || count > max {
        return Err(SaveError::InvalidData(format!(
            "invalid {what} count {count}"
        )));
    }
    Ok(count as usize)
}

fn read_grid<R: Read>(
    reader: &mut R,
    x_units: usize,
    y_units: usize,
    what: &str,
) -> Result<Vec<u8>, SaveError> {
    let mut grid = vec![0u8; x_units * y_units];
    for x in 0..x_units {
        let mut y = 0usize;
        loop {
            let run = reader.read_i32::<LittleEndian>()?;
            if run == -1 {
                break;
            }
            let value = reader.read_u8()?;
            if run < 0 || y + run as usize > y_units {
                return Err(SaveError::InvalidData(format!(
                    "{what} run {run} at column {x} row {y} overflows {y_units} rows"
                )));
            }
            let start = x * y_units + y;
            grid[start..start + run as usize].fill(value);
            y += run as usize;
        }
    }
    Ok(grid)
}

fn write_grid<W: Write>(
    writer: &mut W,
    grid: &[u8],
    x_units: usize,
    y_units: usize,
) -> std::io::Result<()> {
    for x in 0..x_units {
        let column = &grid[x * y_units..(x + 1) * y_units];
        let mut start = 0usize;
        for y in 1..=y_units {
            if y == y_units || column[y] != column[start] {
                writer.write_i32::<LittleEndian>((y - start) as i32)?;
                writer.write_u8(column[start])?;
                start = y;
            }
        }
        if y_units == 0 {
            writer.write_i32::<LittleEndian>(0)?;
            writer.write_u8(0)?;
        }
        writer.write_i32::<LittleEndian>(-1)?;
    }
    Ok(())
}

impl Sas1Map {
    pub fn load(path: &Path, sheets: &TextureSheetCatalog) -> Result<Self, SaveError> {
        Self::from_bytes(&fs::read(path)?, sheets)
    }

    pub fn from_bytes(data: &[u8], sheets: &TextureSheetCatalog) -> Result<Self, SaveError> {
        let mut r = Cursor::new(data);
        let x_units = r.read_i32::<LittleEndian>()?;
        let y_units = r.read_i32::<LittleEndian>()?;
        if !(0..=100_000).contains(&x_units) || !(0..=100_000).contains(&y_units) {
            return Err(SaveError::InvalidData(format!(
                "invalid map size {x_units}x{y_units}"
            )));
        }
        let mut layers = Vec::with_capacity(VISUAL_LAYER_COUNT);
        for layer in 0..VISUAL_LAYER_COUNT {
            let count = read_count(&mut r, "seg", 1_000_000)?;
            let mut segs = Vec::with_capacity(count);
            for _ in 0..count {
                let idx = r.read_i32::<LittleEndian>()?;
                let loc_x = r.read_f32::<LittleEndian>()?;
                let loc_y = r.read_f32::<LittleEndian>()?;
                let rotation = r.read_f32::<LittleEndian>()?;
                let scale_x = r.read_f32::<LittleEndian>()?;
                let scale_y = r.read_f32::<LittleEndian>()?;
                let texture = read_string(&mut r)?;
                let has_flags = seg_has_flags(sheets, &texture, idx)
                    .map_err(|error| SaveError::InvalidData(format!("layer {layer}: {error}")))?;
                let flags = if has_flags {
                    vec![SegFlags {
                        str_flag: read_string(&mut r)?,
                        int_flag: r.read_i32::<LittleEndian>()?,
                    }]
                } else {
                    Vec::new()
                };
                segs.push(MapSeg {
                    idx,
                    loc_x,
                    loc_y,
                    rotation,
                    scale_x,
                    scale_y,
                    texture,
                    flip: 0,
                    flags,
                });
            }
            layers.push(segs);
        }
        let count = read_count(&mut r, "entity", 1_000_000)?;
        let mut entities = Vec::with_capacity(count);
        for _ in 0..count {
            entities.push(MapEntity {
                idx: r.read_i32::<LittleEndian>()?,
                loc_x: r.read_f32::<LittleEndian>()?,
                loc_y: r.read_f32::<LittleEndian>()?,
                int_flag: r.read_i32::<LittleEndian>()?,
                texture: read_string(&mut r)?,
                str_flag: read_string(&mut r)?,
            });
        }
        let (xu, yu) = (x_units as usize, y_units as usize);
        let collision = read_grid(&mut r, xu, yu, "collision")?;
        let area = read_grid(&mut r, xu, yu, "area")?;
        let count = read_count(&mut r, "sequence", 100_000)?;
        let mut sequences = Vec::with_capacity(count);
        for _ in 0..count {
            sequences.push(read_sequence(&mut r)?);
        }
        // MapEdit opens the file without truncating, so older and longer saves leave stale bytes
        // after the sequence list. The game never reads them; keep them for byte-exact output.
        let trailing = data[r.position() as usize..].to_vec();
        Ok(Self {
            x_units,
            y_units,
            layers,
            entities,
            collision,
            area,
            sequences,
            trailing,
        })
    }

    pub fn to_bytes(&self) -> Result<Vec<u8>, SaveError> {
        let (xu, yu) = (self.x_units.max(0) as usize, self.y_units.max(0) as usize);
        if self.collision.len() != xu * yu || self.area.len() != xu * yu {
            return Err(SaveError::InvalidData(
                "collision and area grids must match the map size".into(),
            ));
        }
        if self.layers.len() != VISUAL_LAYER_COUNT {
            return Err(SaveError::InvalidData(format!(
                "expected {VISUAL_LAYER_COUNT} visual layers, found {}",
                self.layers.len()
            )));
        }
        let mut out = Vec::with_capacity(4 * 1024 * 1024);
        out.write_i32::<LittleEndian>(self.x_units)?;
        out.write_i32::<LittleEndian>(self.y_units)?;
        for layer in &self.layers {
            out.write_i32::<LittleEndian>(layer.len() as i32)?;
            for seg in layer {
                out.write_i32::<LittleEndian>(seg.idx)?;
                out.write_f32::<LittleEndian>(seg.loc_x)?;
                out.write_f32::<LittleEndian>(seg.loc_y)?;
                out.write_f32::<LittleEndian>(seg.rotation)?;
                out.write_f32::<LittleEndian>(seg.scale_x)?;
                out.write_f32::<LittleEndian>(seg.scale_y)?;
                write_string(&mut out, &seg.texture)?;
                for flags in &seg.flags {
                    write_string(&mut out, &flags.str_flag)?;
                    out.write_i32::<LittleEndian>(flags.int_flag)?;
                }
            }
        }
        out.write_i32::<LittleEndian>(self.entities.len() as i32)?;
        for entity in &self.entities {
            out.write_i32::<LittleEndian>(entity.idx)?;
            out.write_f32::<LittleEndian>(entity.loc_x)?;
            out.write_f32::<LittleEndian>(entity.loc_y)?;
            out.write_i32::<LittleEndian>(entity.int_flag)?;
            write_string(&mut out, &entity.texture)?;
            write_string(&mut out, &entity.str_flag)?;
        }
        write_grid(&mut out, &self.collision, xu, yu)?;
        write_grid(&mut out, &self.area, xu, yu)?;
        out.write_i32::<LittleEndian>(self.sequences.len() as i32)?;
        for sequence in &self.sequences {
            write_sequence(&mut out, sequence)?;
        }
        out.extend_from_slice(&self.trailing);
        Ok(out)
    }

    pub fn save(&self, path: &Path) -> Result<(), SaveError> {
        fs::write(path, self.to_bytes()?)?;
        Ok(())
    }

    /// Blank map with empty layers and zeroed grids.
    pub fn new_blank(x_units: i32, y_units: i32) -> Self {
        let cells = (x_units.max(0) * y_units.max(0)) as usize;
        Self {
            x_units,
            y_units,
            layers: vec![Vec::new(); VISUAL_LAYER_COUNT],
            entities: Vec::new(),
            collision: vec![0; cells],
            area: vec![0; cells],
            sequences: Vec::new(),
            trailing: Vec::new(),
        }
    }

    pub fn cell_index(&self, x: i32, y: i32) -> Option<usize> {
        (x >= 0 && y >= 0 && x < self.x_units && y < self.y_units)
            .then(|| (x * self.y_units + y) as usize)
    }

    /// Add or drop each seg's flag pair so it matches the layout the game reads. Returns the
    /// number of changed segs, or an error for segs whose cell does not exist.
    pub fn sync_seg_flags(&mut self, sheets: &TextureSheetCatalog) -> Result<usize, String> {
        let mut changed = 0;
        for (layer_index, layer) in self.layers.iter_mut().enumerate() {
            for (seg_index, seg) in layer.iter_mut().enumerate() {
                let needs = seg_has_flags(sheets, &seg.texture, seg.idx)
                    .map_err(|error| format!("layer {layer_index} seg {seg_index}: {error}"))?;
                if seg.flags.len() != usize::from(needs) {
                    seg.flags.resize(usize::from(needs), SegFlags::default());
                    changed += 1;
                }
            }
        }
        Ok(changed)
    }

    /// Resize the map, keeping the overlapping grid cells and zero-filling new ones. Segs,
    /// entities and sequences keep their world coordinates.
    pub fn resize(&mut self, x_units: i32, y_units: i32) {
        let (old_x, old_y) = (self.x_units.max(0) as usize, self.y_units.max(0) as usize);
        let (new_x, new_y) = (x_units.max(0) as usize, y_units.max(0) as usize);
        let remap = |grid: &[u8]| {
            let mut out = vec![0u8; new_x * new_y];
            for x in 0..old_x.min(new_x) {
                for y in 0..old_y.min(new_y) {
                    out[x * new_y + y] = grid[x * old_y + y];
                }
            }
            out
        };
        self.collision = remap(&self.collision);
        self.area = remap(&self.area);
        self.x_units = x_units.max(0);
        self.y_units = y_units.max(0);
    }
}

fn read_sequence<R: Read>(r: &mut R) -> Result<MapSequence, SaveError> {
    let name = read_string(r)?;
    let state_count = read_count(r, "sequence state", 100_000)?;
    let mut states = Vec::with_capacity(state_count);
    for _ in 0..state_count {
        let mut layers = Vec::with_capacity(LAYER_COUNT);
        for _ in 0..LAYER_COUNT {
            if r.read_u8()? != 0 {
                let count = read_count(r, "sequence seg", 1_000_000)?;
                let mut segs = Vec::with_capacity(count);
                for _ in 0..count {
                    segs.push(SequenceSeg {
                        id: r.read_i32::<LittleEndian>()?,
                        rotation: r.read_f32::<LittleEndian>()?,
                        loc_x: r.read_f32::<LittleEndian>()?,
                        loc_y: r.read_f32::<LittleEndian>()?,
                        scale_x: r.read_f32::<LittleEndian>()?,
                        scale_y: r.read_f32::<LittleEndian>()?,
                    });
                }
                layers.push(Some(segs));
            } else {
                layers.push(None);
            }
        }
        let col_x = r.read_i32::<LittleEndian>()?;
        let col_y = r.read_i32::<LittleEndian>()?;
        let col_width = r.read_i32::<LittleEndian>()?;
        let col_height = r.read_i32::<LittleEndian>()?;
        if !(0..=100_000).contains(&col_width)
            || !(0..=100_000).contains(&col_height)
            || (col_width as i64) * (col_height as i64) > 10_000_000
        {
            return Err(SaveError::InvalidData(format!(
                "invalid sequence collision size {col_width}x{col_height}"
            )));
        }
        let mut col = Vec::with_capacity((col_width * col_height) as usize);
        for _ in 0..col_width * col_height {
            col.push(r.read_i32::<LittleEndian>()?);
        }
        states.push(SequenceState {
            layers,
            col_x,
            col_y,
            col_width,
            col_height,
            col,
        });
    }
    let line_count = read_count(r, "sequence script line", 100_000)?;
    let mut script = Vec::with_capacity(line_count);
    for _ in 0..line_count {
        script.push(read_string(r)?);
    }
    Ok(MapSequence {
        name,
        states,
        script,
    })
}

fn write_sequence<W: Write>(w: &mut W, sequence: &MapSequence) -> Result<(), SaveError> {
    write_string(w, &sequence.name)?;
    w.write_i32::<LittleEndian>(sequence.states.len() as i32)?;
    for state in &sequence.states {
        for index in 0..LAYER_COUNT {
            match state.layers.get(index).and_then(|layer| layer.as_ref()) {
                Some(segs) => {
                    w.write_u8(1)?;
                    w.write_i32::<LittleEndian>(segs.len() as i32)?;
                    for seg in segs {
                        w.write_i32::<LittleEndian>(seg.id)?;
                        w.write_f32::<LittleEndian>(seg.rotation)?;
                        w.write_f32::<LittleEndian>(seg.loc_x)?;
                        w.write_f32::<LittleEndian>(seg.loc_y)?;
                        w.write_f32::<LittleEndian>(seg.scale_x)?;
                        w.write_f32::<LittleEndian>(seg.scale_y)?;
                    }
                }
                None => w.write_u8(0)?,
            }
        }
        if state.col.len() != (state.col_width.max(0) * state.col_height.max(0)) as usize {
            return Err(SaveError::InvalidData(format!(
                "sequence '{}' collision patch size does not match {}x{}",
                sequence.name, state.col_width, state.col_height
            )));
        }
        w.write_i32::<LittleEndian>(state.col_x)?;
        w.write_i32::<LittleEndian>(state.col_y)?;
        w.write_i32::<LittleEndian>(state.col_width)?;
        w.write_i32::<LittleEndian>(state.col_height)?;
        for value in &state.col {
            w.write_i32::<LittleEndian>(*value)?;
        }
    }
    w.write_i32::<LittleEndian>(sequence.script.len() as i32)?;
    for line in &sequence.script {
        write_string(w, line)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sas1::texture_sheet::{SpriteCell, TextureSheet};

    fn sheets() -> TextureSheetCatalog {
        let mut catalog = TextureSheetCatalog::default();
        let cell = |flags| {
            Some(SpriteCell {
                flags,
                ..Default::default()
            })
        };
        for (name, kind, cells) in [
            ("plain", 0, vec![cell(0)]),
            ("map", 2, vec![cell(0), cell(9), cell(22), cell(12)]),
            ("smash", 3, vec![cell(0)]),
        ] {
            catalog
                .by_name
                .insert(name.to_string(), catalog.sheets.len());
            catalog.sheets.push(TextureSheet {
                name: name.to_string(),
                kind,
                cells,
            });
        }
        catalog
    }

    fn sample() -> Sas1Map {
        let mut map = Sas1Map::new_blank(3, 4);
        map.layers[0].push(MapSeg {
            idx: 0,
            loc_x: 1.0,
            loc_y: 2.0,
            rotation: 0.5,
            scale_x: 1.0,
            scale_y: 1.0,
            texture: "plain".into(),
            ..Default::default()
        });
        map.layers[7].push(MapSeg {
            idx: 1,
            texture: "map".into(),
            flags: vec![SegFlags {
                str_flag: "door".into(),
                int_flag: 3,
            }],
            ..Default::default()
        });
        map.layers[18].push(MapSeg {
            idx: 0,
            texture: "smash".into(),
            flags: vec![SegFlags::default()],
            ..Default::default()
        });
        map.entities.push(MapEntity {
            idx: 12,
            loc_x: 100.0,
            loc_y: 50.0,
            int_flag: 1,
            texture: String::new(),
            str_flag: "boss".into(),
        });
        map.collision[1] = 1;
        map.collision[2] = 1;
        map.collision[5] = 90;
        map.area[11] = 4;
        let mut state = SequenceState {
            layers: vec![None; LAYER_COUNT],
            col_x: 1,
            col_y: 2,
            col_width: 2,
            col_height: 1,
            col: vec![-1, 1],
        };
        state.layers[7] = Some(vec![SequenceSeg {
            id: 0,
            rotation: 1.0,
            loc_x: 3.0,
            loc_y: 4.0,
            scale_x: 1.0,
            scale_y: 1.0,
        }]);
        map.sequences.push(MapSequence {
            name: "gate".into(),
            states: vec![state.clone(), state],
            script: vec!["wait 10".into()],
        });
        map
    }

    #[test]
    fn layout_follows_sheet_kind_and_cell_flags() {
        let catalog = sheets();
        assert!(!seg_has_flags(&catalog, "plain", 0).unwrap());
        assert!(!seg_has_flags(&catalog, "map", 0).unwrap());
        assert!(seg_has_flags(&catalog, "map", 1).unwrap());
        assert!(seg_has_flags(&catalog, "map", 2).unwrap());
        assert!(!seg_has_flags(&catalog, "map", 3).unwrap());
        assert!(seg_has_flags(&catalog, "smash", 99).unwrap());
        assert!(seg_has_flags(&catalog, "map", 9).is_err());
        // Unknown textures fall back to sheet 0 like the game.
        assert!(!seg_has_flags(&catalog, "missing", 0).unwrap());
    }

    #[test]
    fn round_trip_is_byte_exact() {
        let catalog = sheets();
        let map = sample();
        let bytes = map.to_bytes().unwrap();
        let parsed = Sas1Map::from_bytes(&bytes, &catalog).unwrap();
        assert_eq!(parsed, map);
        assert_eq!(parsed.to_bytes().unwrap(), bytes);
    }

    #[test]
    fn keeps_trailing_bytes_and_rejects_overflowing_runs() {
        let catalog = sheets();
        let mut bytes = sample().to_bytes().unwrap();
        bytes.extend_from_slice(&[0, 1, 2]);
        let parsed = Sas1Map::from_bytes(&bytes, &catalog).unwrap();
        assert_eq!(parsed.trailing, vec![0, 1, 2]);
        assert_eq!(parsed.to_bytes().unwrap(), bytes);
        let mut map = Sas1Map::new_blank(1, 2);
        map.collision = vec![0, 0];
        let mut bytes = map.to_bytes().unwrap();
        // Visual layers (19 counts) and the entity count come first; patch the first run.
        let run_offset = 8 + 4 * VISUAL_LAYER_COUNT + 4;
        bytes[run_offset..run_offset + 4].copy_from_slice(&5i32.to_le_bytes());
        assert!(Sas1Map::from_bytes(&bytes, &catalog).is_err());
    }

    #[test]
    fn sync_flags_and_resize() {
        let catalog = sheets();
        let mut map = sample();
        map.layers[0][0].texture = "smash".into();
        map.layers[7][0].idx = 0;
        assert_eq!(map.sync_seg_flags(&catalog).unwrap(), 2);
        assert_eq!(map.layers[0][0].flags.len(), 1);
        assert!(map.layers[7][0].flags.is_empty());
        map.resize(4, 2);
        assert_eq!(map.collision.len(), 8);
        assert_eq!(map.collision[1], 1);
        assert_eq!(map.cell_index(3, 1), Some(7));
        assert_eq!(map.cell_index(4, 0), None);
    }

    /// Installed maps and the Sodium Enriched fixture; skipped when the files are absent.
    #[test]
    fn installed_fortress_maps_round_trip() {
        let game = Path::new("/mnt/Skyabridged/steamapps/common/Salt and Sanctuary");
        let Ok(catalog) = TextureSheetCatalog::load(&game.join("texturesheet/data/master.zcm"))
        else {
            return;
        };
        for path in [
            game.join("map/data/enhanced/fortress.zax"),
            game.join("map/data/classic/fortress.zax"),
            Path::new("/tmp/opencode/fixtures/sodium/fortress.zax").to_path_buf(),
        ] {
            let Ok(data) = fs::read(&path) else {
                continue;
            };
            let map = Sas1Map::from_bytes(&data, &catalog)
                .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
            assert_eq!(map.x_units, 1587);
            assert_eq!(map.y_units, 1766);
            assert!(
                map.to_bytes().unwrap() == data,
                "{} differs",
                path.display()
            );
            let segs: usize = map.layers.iter().map(Vec::len).sum();
            eprintln!(
                "{}: {} segs, {} entities, {} sequences, {} trailing bytes",
                path.display(),
                segs,
                map.entities.len(),
                map.sequences.len(),
                map.trailing.len()
            );
        }
    }
}

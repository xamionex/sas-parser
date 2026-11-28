use crate::utils::{SaveError, read_string, write_string};
use byteorder::{LittleEndian, ReadBytesExt, WriteBytesExt};
use std::io::{Cursor, Write};

/// A single sprite part, as stored in the '.zsx' file (Part.Read in C#).
#[derive(Debug, Clone, Default)]
pub struct Part {
    /// Tile index on the sprite sheet (>= 0 = valid, < 0 = hidden).
    pub idx: i32,
    /// Position of the part's center in local (character) space.
    pub location: (f32, f32),
    /// Rotation in radians.
    pub rotation: f32,
    /// Scale (x, y).
    pub scaling: (f32, f32),
    /// Horizontal flip flag (0 = normal, non-zero = flipped).
    pub flip: i32,
    /// Parent part index (-1 = root).
    pub parent: i32,
    /// Offset from parent in parent-local space (only meaningful when parent >= 0).
    pub parent_loc_offset: (f32, f32),
    /// Rotation offset relative to parent (only meaningful when parent >= 0).
    pub parent_rotation_offset: f32,
}

/// One animation frame, containing up to 32 parts.
#[derive(Debug, Clone)]
pub struct Frame {
    pub parts: Vec<Part>,
}

/// A single keyframe inside an animation sequence.
#[derive(Debug, Clone)]
pub struct KeyFrame {
    /// Index into the 'CharDef::frames' list that this keyframe displays.
    pub frame_ref: i32,
    /// How long this keyframe is shown (game ticks).
    pub duration: i32,
    /// Whether the engine interpolates from this keyframe to the next.
    pub lerp: bool,
    /// Script commands attached to this keyframe (preserved verbatim).
    pub scripts: Vec<String>,
}

/// One named animation (a sequence of keyframes).
#[derive(Debug, Clone)]
pub struct Animation {
    pub name: String,
    pub key_frames: Vec<KeyFrame>,
}

/// Character definition loaded from a '.zsx' file.
///
/// Mirrors 'Skellingtons.character.def.CharDef' (ReadShort path).
#[derive(Debug, Clone)]
pub struct CharDef {
    /// File stem (set from the path when loaded from disk), used as a friendly id.
    pub name: String,
    /// The path string stored inside the file (first field). Preserved for round-trip.
    pub path: String,
    pub tex_name: String,
    /// "specTex" flag stored after texName. Preserved for round-trip.
    pub spec_tex: i32,
    pub animations: Vec<Animation>,
    /// Frames are stored in the order they appear in the file.
    /// A keyframe's 'frame_ref' directly indexes into this vector.
    pub frames: Vec<Frame>,
}

impl CharDef {
    /// Parse raw '.zsx' bytes.
    ///
    /// Format (C# 'CharDef.ReadShort'):
    ///
    /// string   path
    /// string   texName
    /// i32      specTex
    ///
    /// i32      anim_count
    /// for each animation:
    ///   string   name               // empty => skip rest of this entry
    ///   i32      keyframe_count
    ///   for each keyframe:
    ///     i32    frameRef
    ///     i32    duration
    ///     bool   lerp               // 1 byte
    ///     u8     script_count
    ///     for each script: string
    ///
    /// i32      frame_count
    /// for each k in 0..frame_count:
    ///   bool   exists              // 1 byte, false => frame k is absent
    ///   if exists:
    ///     i32  parts_count
    ///     for each part (Part.Read):
    ///       i32  idx
    ///       f32  location.X
    ///       f32  location.Y
    ///       f32  rotation
    ///       f32  scaling.X
    ///       f32  scaling.Y
    ///       i32  flip
    ///       i32  parent
    ///       if parent > -1:
    ///         f32  parentLocOffset.X
    ///         f32  parentLocOffset.Y
    ///         f32  parentRotationOffset
    ///
    pub fn load_from_bytes(data: &[u8], name: String) -> Result<Self, SaveError> {
        let mut r = Cursor::new(data);

        // header
        let path = read_string(&mut r)?;
        let tex_name = read_string(&mut r)?;
        let spec_tex = r.read_i32::<LittleEndian>()?;

        // animations
        let anim_count = r.read_i32::<LittleEndian>()?;
        if anim_count < 0 || anim_count > 2_000 {
            return Err(SaveError::InvalidData(format!(
                "Implausible animation count {}",
                anim_count
            )));
        }
        let mut animations = Vec::with_capacity(anim_count as usize);

        for _ in 0..anim_count {
            let anim_name = read_string(&mut r)?;
            if anim_name.is_empty() {
                // Game code writes the entry but skips reading the rest when the name is empty, so we do the same.
                continue;
            }

            let kf_count = r.read_i32::<LittleEndian>()?;
            if kf_count < 0 || kf_count > 10_000 {
                return Err(SaveError::InvalidData(format!(
                    "Implausible keyframe count {}",
                    kf_count
                )));
            }
            let mut key_frames = Vec::with_capacity(kf_count as usize);

            for _ in 0..kf_count {
                let frame_ref = r.read_i32::<LittleEndian>()?;
                let duration = r.read_i32::<LittleEndian>()?;
                let lerp = r.read_u8()? != 0;

                let script_count = r.read_u8()?;
                let mut scripts = Vec::with_capacity(script_count as usize);
                for _ in 0..script_count {
                    scripts.push(read_string(&mut r)?);
                }

                key_frames.push(KeyFrame {
                    frame_ref,
                    duration,
                    lerp,
                    scripts,
                });
            }

            animations.push(Animation {
                name: anim_name,
                key_frames,
            });
        }

        // frames
        let frame_count = r.read_i32::<LittleEndian>()?;
        if frame_count < 0 || frame_count > 20_000 {
            return Err(SaveError::InvalidData(format!(
                "Implausible frame count {}",
                frame_count
            )));
        }
        let mut frames = Vec::new();

        for _k in 0..frame_count {
            let exists = r.read_u8()? != 0;
            if !exists {
                // Absent frame, skip all data (the game simply doesn't add it to the list).
                continue;
            }

            let parts_count = r.read_i32::<LittleEndian>()?;
            if parts_count < 0 || parts_count > 32 {
                return Err(SaveError::InvalidData(format!(
                    "Implausible parts count {} at frame index {}",
                    parts_count, _k
                )));
            }

            let mut parts = Vec::with_capacity(parts_count as usize);
            for _ in 0..parts_count {
                let idx = r.read_i32::<LittleEndian>()?;
                let loc_x = r.read_f32::<LittleEndian>()?;
                let loc_y = r.read_f32::<LittleEndian>()?;
                let rotation = r.read_f32::<LittleEndian>()?;
                let scale_x = r.read_f32::<LittleEndian>()?;
                let scale_y = r.read_f32::<LittleEndian>()?;
                let flip = r.read_i32::<LittleEndian>()?;
                let parent = r.read_i32::<LittleEndian>()?;

                let (parent_loc_offset, parent_rotation_offset) = if parent > -1 {
                    let ox = r.read_f32::<LittleEndian>()?;
                    let oy = r.read_f32::<LittleEndian>()?;
                    let rot = r.read_f32::<LittleEndian>()?;
                    ((ox, oy), rot)
                } else {
                    ((0.0, 0.0), 0.0)
                };

                parts.push(Part {
                    idx,
                    location: (loc_x, loc_y),
                    rotation,
                    scaling: (scale_x, scale_y),
                    flip,
                    parent,
                    parent_loc_offset,
                    parent_rotation_offset,
                });
            }

            frames.push(Frame { parts });
        }

        Ok(CharDef {
            name,
            path,
            tex_name,
            spec_tex,
            animations,
            frames,
        })
    }

    /// Serialize back to the '.zsx' byte format (mirrors the game's CharDef writer).
    ///
    /// Empty-named animations and absent frames are not emitted: the game compacts both on
    /// read (and mis-indexes if they exist), so valid files never contain them. Every stored
    /// animation/frame is written, with frames flagged present.
    pub fn to_bytes(&self) -> Result<Vec<u8>, SaveError> {
        let mut buf: Vec<u8> = Vec::new();

        write_string(&mut buf, &self.path)?;
        write_string(&mut buf, &self.tex_name)?;
        buf.write_i32::<LittleEndian>(self.spec_tex)?;

        // animations
        buf.write_i32::<LittleEndian>(self.animations.len() as i32)?;
        for anim in &self.animations {
            write_string(&mut buf, &anim.name)?;
            // The game only reads the rest of an entry when the name is non-empty; a stored
            // animation always has a name, so we always emit its keyframes here.
            buf.write_i32::<LittleEndian>(anim.key_frames.len() as i32)?;
            for kf in &anim.key_frames {
                buf.write_i32::<LittleEndian>(kf.frame_ref)?;
                buf.write_i32::<LittleEndian>(kf.duration)?;
                buf.write_u8(if kf.lerp { 1 } else { 0 })?;
                buf.write_u8(kf.scripts.len() as u8)?;
                for s in &kf.scripts {
                    write_string(&mut buf, s)?;
                }
            }
        }

        // frames
        buf.write_i32::<LittleEndian>(self.frames.len() as i32)?;
        for frame in &self.frames {
            buf.write_u8(1)?; // exists
            buf.write_i32::<LittleEndian>(frame.parts.len() as i32)?;
            for part in &frame.parts {
                part.write(&mut buf)?;
            }
        }

        Ok(buf)
    }

    /// Write the '.zsx' bytes to a file on disk.
    pub fn save_to_path(&self, path: &std::path::Path) -> Result<(), SaveError> {
        let bytes = self.to_bytes()?;
        std::fs::write(path, bytes).map_err(|e| SaveError::Io(e.into()))
    }

    /// Open and parse a '.zsx' file directly from disk.
    pub fn load_from_path(path: &std::path::Path) -> Result<Self, SaveError> {
        let name = path
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        let data = std::fs::read(path).map_err(|e| SaveError::Io(e.into()))?;
        Self::load_from_bytes(&data, name)
    }

    /// Return the frame for the idle animation, or 'None' if unavailable.
    ///
    /// Looks for an animation named "idle", falls back to animation[0],
    /// and returns the frame referenced by its first keyframe.
    pub fn idle_frame(&self) -> Option<&Frame> {
        let anim = self
            .animations
            .iter()
            .find(|a| a.name == "idle")
            .or_else(|| self.animations.first())?;

        let frame_ref = anim.key_frames.first()?.frame_ref;
        let idx = frame_ref as usize;

        // If the index is out of bounds (shouldn't happen, but be safe), fall back to the first frame.
        if idx >= self.frames.len() {
            eprintln!(
                "Idle frame_ref {} out of {} frames, using first frame",
                idx,
                self.frames.len()
            );
            self.frames.first()
        } else {
            Some(&self.frames[idx])
        }
    }
}

impl Part {
    /// Serialize one part (mirrors the game's Part.Write).
    fn write<W: Write>(&self, w: &mut W) -> Result<(), SaveError> {
        w.write_i32::<LittleEndian>(self.idx)?;
        w.write_f32::<LittleEndian>(self.location.0)?;
        w.write_f32::<LittleEndian>(self.location.1)?;
        w.write_f32::<LittleEndian>(self.rotation)?;
        w.write_f32::<LittleEndian>(self.scaling.0)?;
        w.write_f32::<LittleEndian>(self.scaling.1)?;
        w.write_i32::<LittleEndian>(self.flip)?;
        w.write_i32::<LittleEndian>(self.parent)?;
        if self.parent > -1 {
            w.write_f32::<LittleEndian>(self.parent_loc_offset.0)?;
            w.write_f32::<LittleEndian>(self.parent_loc_offset.1)?;
            w.write_f32::<LittleEndian>(self.parent_rotation_offset)?;
        }
        Ok(())
    }
}

//! Salt and Sanctuary character definitions (`character/data/**/*.zsx`).
//!
//! The layout is the same as the SaS2 `CharDef.ReadShort` path, but SaS1 files keep empty
//! animation entries and absent frames as placeholders, so both are preserved here.
use crate::char_def::{Animation, Frame, KeyFrame, Part};
use crate::utils::{SaveError, read_string as read_string_io, write_string as write_string_io};
use byteorder::{LittleEndian, ReadBytesExt, WriteBytesExt};
use std::fs;
use std::io::{Cursor, Read, Write};
use std::path::Path;

#[derive(Debug, Clone, Default)]
pub struct Sas1CharDef {
    pub name: String,
    pub path: String,
    pub tex_name: String,
    pub spec_tex: i32,
    pub animations: Vec<Option<Animation>>,
    pub frames: Vec<Option<Frame>>,
}

fn read_string<R: Read>(reader: &mut R) -> Result<String, SaveError> {
    read_string_io(reader).map_err(SaveError::from)
}

fn write_string<W: Write>(writer: &mut W, value: &str) -> Result<(), SaveError> {
    write_string_io(writer, value)?;
    Ok(())
}

impl Sas1CharDef {
    pub fn load(path: &Path) -> Result<Self, SaveError> {
        let name = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("char")
            .to_string();
        let mut def = Self::from_bytes(&fs::read(path)?)?;
        def.name = name;
        Ok(def)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, SaveError> {
        let mut reader = Cursor::new(data);
        let path = read_string(&mut reader)?;
        let tex_name = read_string(&mut reader)?;
        let spec_tex = reader.read_i32::<LittleEndian>()?;

        let animation_count = reader.read_i32::<LittleEndian>()?;
        if animation_count < 0 || animation_count > 10_000 {
            return Err(SaveError::InvalidData(format!(
                "invalid animation count {animation_count}"
            )));
        }
        let mut animations = Vec::with_capacity(animation_count as usize);
        for _ in 0..animation_count {
            let name = read_string(&mut reader)?;
            if name.is_empty() {
                animations.push(None);
                continue;
            }
            let key_count = reader.read_i32::<LittleEndian>()?;
            if key_count < 0 || key_count > 100_000 {
                return Err(SaveError::InvalidData(format!(
                    "invalid keyframe count {key_count}"
                )));
            }
            let mut key_frames = Vec::with_capacity(key_count as usize);
            for _ in 0..key_count {
                let frame_ref = reader.read_i32::<LittleEndian>()?;
                let duration = reader.read_i32::<LittleEndian>()?;
                let lerp = reader.read_u8()? != 0;
                let script_count = reader.read_u8()?;
                let mut scripts = Vec::with_capacity(script_count as usize);
                for _ in 0..script_count {
                    scripts.push(read_string(&mut reader)?);
                }
                key_frames.push(KeyFrame {
                    frame_ref,
                    duration,
                    lerp,
                    scripts,
                });
            }
            animations.push(Some(Animation { name, key_frames }));
        }

        let frame_count = reader.read_i32::<LittleEndian>()?;
        if frame_count < 0 || frame_count > 100_000 {
            return Err(SaveError::InvalidData(format!(
                "invalid frame count {frame_count}"
            )));
        }
        let mut frames = Vec::with_capacity(frame_count as usize);
        for _ in 0..frame_count {
            if reader.read_u8()? == 0 {
                frames.push(None);
                continue;
            }
            let part_count = reader.read_i32::<LittleEndian>()?;
            if part_count < 0 || part_count > 32 {
                return Err(SaveError::InvalidData(format!(
                    "invalid part count {part_count}"
                )));
            }
            let mut parts = Vec::with_capacity(part_count as usize);
            for _ in 0..part_count {
                let idx = reader.read_i32::<LittleEndian>()?;
                let loc_x = reader.read_f32::<LittleEndian>()?;
                let loc_y = reader.read_f32::<LittleEndian>()?;
                let rotation = reader.read_f32::<LittleEndian>()?;
                let scale_x = reader.read_f32::<LittleEndian>()?;
                let scale_y = reader.read_f32::<LittleEndian>()?;
                let flip = reader.read_i32::<LittleEndian>()?;
                let parent = reader.read_i32::<LittleEndian>()?;
                let (parent_loc_offset, parent_rotation_offset) = if parent > -1 {
                    (
                        (
                            reader.read_f32::<LittleEndian>()?,
                            reader.read_f32::<LittleEndian>()?,
                        ),
                        reader.read_f32::<LittleEndian>()?,
                    )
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
            frames.push(Some(Frame { parts }));
        }

        Ok(Sas1CharDef {
            name: String::new(),
            path,
            tex_name,
            spec_tex,
            animations,
            frames,
        })
    }

    pub fn to_bytes(&self) -> Result<Vec<u8>, SaveError> {
        let mut out = Vec::new();
        write_string(&mut out, &self.path)?;
        write_string(&mut out, &self.tex_name)?;
        out.write_i32::<LittleEndian>(self.spec_tex)?;
        out.write_i32::<LittleEndian>(self.animations.len() as i32)?;
        for animation in &self.animations {
            match animation {
                Some(animation) => {
                    write_string(&mut out, &animation.name)?;
                    out.write_i32::<LittleEndian>(animation.key_frames.len() as i32)?;
                    for key in &animation.key_frames {
                        out.write_i32::<LittleEndian>(key.frame_ref)?;
                        out.write_i32::<LittleEndian>(key.duration)?;
                        out.write_u8(if key.lerp { 1 } else { 0 })?;
                        out.write_u8(key.scripts.len().min(255) as u8)?;
                        for script in key.scripts.iter().take(255) {
                            write_string(&mut out, script)?;
                        }
                    }
                }
                None => write_string(&mut out, "")?,
            }
        }
        out.write_i32::<LittleEndian>(self.frames.len() as i32)?;
        for frame in &self.frames {
            match frame {
                Some(frame) => {
                    out.write_u8(1)?;
                    out.write_i32::<LittleEndian>(frame.parts.len() as i32)?;
                    for part in &frame.parts {
                        out.write_i32::<LittleEndian>(part.idx)?;
                        out.write_f32::<LittleEndian>(part.location.0)?;
                        out.write_f32::<LittleEndian>(part.location.1)?;
                        out.write_f32::<LittleEndian>(part.rotation)?;
                        out.write_f32::<LittleEndian>(part.scaling.0)?;
                        out.write_f32::<LittleEndian>(part.scaling.1)?;
                        out.write_i32::<LittleEndian>(part.flip)?;
                        out.write_i32::<LittleEndian>(part.parent)?;
                        if part.parent > -1 {
                            out.write_f32::<LittleEndian>(part.parent_loc_offset.0)?;
                            out.write_f32::<LittleEndian>(part.parent_loc_offset.1)?;
                            out.write_f32::<LittleEndian>(part.parent_rotation_offset)?;
                        }
                    }
                }
                None => out.write_u8(0)?,
            }
        }
        Ok(out)
    }

    pub fn save(&self, path: &Path) -> Result<(), SaveError> {
        fs::write(path, self.to_bytes()?)?;
        Ok(())
    }

    pub fn animation(&self, name: &str) -> Option<&Animation> {
        self.animations
            .iter()
            .flatten()
            .find(|animation| animation.name == name)
    }

    pub fn idle_frame(&self) -> Option<&Frame> {
        let animation = self.animation("idle")?;
        let key = animation.key_frames.first()?;
        self.frames
            .get(key.frame_ref.max(0) as usize)
            .and_then(|frame| frame.as_ref())
    }

    pub fn first_frame_of(&self, name: &str) -> Option<(usize, &Frame)> {
        let animation = self.animation(name)?;
        let key = animation.key_frames.first()?;
        let index = key.frame_ref.max(0) as usize;
        self.frames
            .get(index)
            .and_then(|frame| frame.as_ref())
            .map(|frame| (index, frame))
    }
}

//! Renders static character frames and player previews from SaS1 texture sheets.
use crate::char_def::{Frame, Part};
use crate::sas1::char_def::Sas1CharDef;
use crate::sas1::cosmetics::{self, ColorDef, SkinDef};
use crate::sas1::texture_sheet::{SpriteCell, TextureSheetCatalog};
use image::RgbaImage;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct DrawPart {
    pub sheet: String,
    pub cell: usize,
    pub location: (f32, f32),
    pub rotation: f32,
    pub scale: (f32, f32),
    pub tint: [f32; 3],
}

impl DrawPart {
    fn from_part(
        sheet: &str,
        part: &Part,
        transform: (f32, f32, f32),
        tint: [f32; 3],
    ) -> Option<Self> {
        if part.idx < 0 {
            return None;
        }
        Some(DrawPart {
            sheet: sheet.to_string(),
            cell: part.idx as usize,
            location: (transform.0, transform.1),
            rotation: transform.2,
            // The game draws part sprites at half of the authored part scale.
            scale: (part.scaling.0 * 0.5, part.scaling.1 * 0.5),
            tint,
        })
    }
}

/// Resolve parent-relative transforms once per frame, like CharDraw's UpdateAllDrawChildren.
fn compute_transforms(parts: &[Part]) -> Vec<(f32, f32, f32)> {
    fn resolve(
        index: usize,
        parts: &[Part],
        transforms: &mut Vec<(f32, f32, f32)>,
        done: &mut Vec<bool>,
    ) -> (f32, f32, f32) {
        if done[index] {
            return transforms[index];
        }
        let part = &parts[index];
        let transform = if part.parent > -1 && (part.parent as usize) < parts.len() {
            let (px, py, parent_rotation) = resolve(part.parent as usize, parts, transforms, done);
            let ox = part.parent_loc_offset.0;
            let oy = part.parent_loc_offset.1;
            let x = px
                + parent_rotation.cos() * ox
                + (parent_rotation + std::f32::consts::FRAC_PI_2).cos() * oy;
            let y = py
                + parent_rotation.sin() * ox
                + (parent_rotation + std::f32::consts::FRAC_PI_2).sin() * oy;
            (x, y, parent_rotation + part.parent_rotation_offset)
        } else {
            (part.location.0, part.location.1, part.rotation)
        };
        transforms[index] = transform;
        done[index] = true;
        transform
    }

    let mut transforms = vec![(0.0, 0.0, 0.0); parts.len()];
    let mut done = vec![false; parts.len()];
    for index in 0..parts.len() {
        resolve(index, parts, &mut transforms, &mut done);
    }
    transforms
}

/// Bounds of one rendered part in the preview canvas, in canvas pixels.
#[derive(Debug, Clone, Copy)]
pub struct FramePartBounds {
    pub part_index: usize,
    pub min_x: f32,
    pub min_y: f32,
    pub max_x: f32,
    pub max_y: f32,
    pub center_x: f32,
    pub center_y: f32,
}

pub struct SpriteRenderer {
    root: PathBuf,
    sheets: TextureSheetCatalog,
    images: HashMap<String, RgbaImage>,
}

/// First keyframe whose frame reference points at a real frame slot.
fn first_valid_frame(animation: &crate::char_def::Animation) -> Option<usize> {
    animation
        .key_frames
        .iter()
        .find(|key| key.frame_ref >= 0)
        .map(|key| key.frame_ref as usize)
}

impl SpriteRenderer {
    pub fn new(root: impl Into<PathBuf>, sheets: TextureSheetCatalog) -> Self {
        SpriteRenderer {
            root: root.into(),
            sheets,
            images: HashMap::new(),
        }
    }

    pub fn sheets(&self) -> &TextureSheetCatalog {
        &self.sheets
    }

    pub fn texture_path(&self, name: &str) -> PathBuf {
        self.root
            .join("Content")
            .join("gfx")
            .join(format!("{name}.xnb"))
    }

    pub fn image(&mut self, name: &str) -> Option<&RgbaImage> {
        if !self.images.contains_key(name) {
            let path = self.texture_path(name);
            let image =
                crate::xnb_loader::load_texture_from_path(&path.display().to_string()).ok()?;
            self.images.insert(name.to_string(), image);
        }
        self.images.get(name)
    }

    /// Render a monster's idle frame. Falls back to the char-def texture name.
    /// Props (chests, switches, traps, obelisks) have no `idle` animation, so the first animation
    /// with a valid frame is used instead; a char def with no animations falls back to its first
    /// frame. This keeps every monster and prop visible in the grid instead of a placeholder.
    pub fn monster_preview(
        &mut self,
        char_def: &Sas1CharDef,
        texture_override: Option<&str>,
        scale: f32,
    ) -> Option<RgbaImage> {
        let frame_index = char_def
            .animation("idle")
            .and_then(first_valid_frame)
            .or_else(|| {
                char_def
                    .animations
                    .iter()
                    .filter_map(|animation| animation.as_ref())
                    .find_map(first_valid_frame)
            })
            .or_else(|| char_def.frames.iter().position(|frame| frame.is_some()))?;
        self.render_frame(char_def, texture_override, frame_index, scale)
    }

    /// Crop the first non-empty cell of a sheet, for monster entries whose char def cannot render.
    pub fn sheet_cell_preview(&mut self, sheet_name: &str, scale: f32) -> Option<RgbaImage> {
        let sheet = self.sheets.get(sheet_name)?;
        let cell = sheet.cells.iter().flatten().next()?;
        let x = cell.x.max(0) as u32;
        let y = cell.y.max(0) as u32;
        let width = cell.width.max(0) as u32;
        let height = cell.height.max(0) as u32;
        if width == 0 || height == 0 {
            return None;
        }
        let image = self.image(sheet_name)?;
        let x = x.min(image.width().saturating_sub(1));
        let y = y.min(image.height().saturating_sub(1));
        let width = width.min(image.width() - x);
        let height = height.min(image.height() - y);
        if width == 0 || height == 0 {
            return None;
        }
        let crop = image::imageops::crop_imm(image, x, y, width, height).to_image();
        if (scale - 1.0).abs() > 0.001 && scale > 0.0 {
            Some(image::imageops::resize(
                &crop,
                (crop.width() as f32 * scale).max(1.0) as u32,
                (crop.height() as f32 * scale).max(1.0) as u32,
                image::imageops::FilterType::Lanczos3,
            ))
        } else {
            Some(crop)
        }
    }

    /// Render an arbitrary frame index from a char def.
    pub fn render_frame(
        &mut self,
        char_def: &Sas1CharDef,
        texture_override: Option<&str>,
        frame_index: usize,
        scale: f32,
    ) -> Option<RgbaImage> {
        let frame = char_def.frames.get(frame_index)?.as_ref()?;
        let sheet_name = texture_override
            .filter(|name| self.sheets.get(name).is_some())
            .unwrap_or(&char_def.tex_name)
            .to_string();
        let sheet = self.sheets.get(&sheet_name)?;
        let transforms = compute_transforms(&frame.parts);
        let parts: Vec<DrawPart> = frame
            .parts
            .iter()
            .enumerate()
            .filter_map(|(index, part)| {
                let idx = part.idx;
                if idx < 0
                    || idx as usize >= sheet.cells.len()
                    || sheet.cells[idx as usize].is_none()
                {
                    return None;
                }
                DrawPart::from_part(&sheet_name, part, transforms[index], [1.0, 1.0, 1.0])
            })
            .collect();
        self.render(&parts, scale)
    }

    /// Render the player's idle frame with the selected skin, hair, beard and eyes.
    pub fn player_preview(
        &mut self,
        char_def: &Sas1CharDef,
        skin: &SkinDef,
        female: bool,
        hair_index: i32,
        beard_index: i32,
        hair_color_index: i32,
        beard_color_index: i32,
        eye_color_index: i32,
        scale: f32,
    ) -> Option<RgbaImage> {
        let parts = self.player_parts(
            char_def,
            skin,
            female,
            hair_index,
            beard_index,
            hair_color_index,
            beard_color_index,
            eye_color_index,
            false,
        )?;
        self.render(&parts, scale)
    }

    /// Render only the head parts. Used for tight head previews and cosmetic tiles.
    pub fn player_head_preview(
        &mut self,
        char_def: &Sas1CharDef,
        skin: &SkinDef,
        female: bool,
        hair_index: i32,
        beard_index: i32,
        hair_color_index: i32,
        beard_color_index: i32,
        eye_color_index: i32,
        scale: f32,
    ) -> Option<RgbaImage> {
        let parts = self.player_parts(
            char_def,
            skin,
            female,
            hair_index,
            beard_index,
            hair_color_index,
            beard_color_index,
            eye_color_index,
            true,
        )?;
        self.render(&parts, scale)
    }

    #[allow(clippy::too_many_arguments)]
    fn player_parts(
        &self,
        char_def: &Sas1CharDef,
        skin: &SkinDef,
        female: bool,
        hair_index: i32,
        beard_index: i32,
        hair_color_index: i32,
        beard_color_index: i32,
        eye_color_index: i32,
        head_only: bool,
    ) -> Option<Vec<DrawPart>> {
        let frame = char_def.idle_frame()?;
        let skin_texture = if female {
            skin.female_texture
        } else {
            skin.male_texture
        };
        let eye_texture = if female {
            skin.female_eye_texture
        } else {
            skin.male_eye_texture
        };
        let hair = cosmetics::hair(hair_index);
        let beard = cosmetics::beard(beard_index);
        let hair_color =
            cosmetics::hair_color(hair_color_index).unwrap_or(&cosmetics::HAIR_COLORS[0]);
        let beard_color =
            cosmetics::hair_color(beard_color_index).unwrap_or(&cosmetics::HAIR_COLORS[0]);
        let eye_color = cosmetics::eye_color(eye_color_index).unwrap_or(&cosmetics::EYE_COLORS[0]);

        let hair_texture = hair.and_then(|h| h.texture);
        let beard_texture = beard.and_then(|b| b.texture);
        let hair_tint = [hair_color.r, hair_color.g, hair_color.b];
        let beard_tint = [beard_color.r, beard_color.g, beard_color.b];
        let eye_tint = [eye_color.r, eye_color.g, eye_color.b];

        let sheet = self.sheets.get(skin_texture)?;
        let body_cells = sheet.cells.len().min(256);
        let transforms = compute_transforms(&frame.parts);
        let mut parts = Vec::new();

        for (part_index, part) in frame.parts.iter().enumerate() {
            if part.idx < 0 || part.idx as usize >= body_cells {
                continue;
            }
            let cell_index = part.idx as usize;
            if sheet.cells[cell_index].is_none() {
                continue;
            }
            if head_only && cell_index >= 5 {
                continue;
            }
            let transform = transforms[part_index];
            if let Some(draw) = DrawPart::from_part(skin_texture, part, transform, [1.0, 1.0, 1.0])
            {
                parts.push(draw);
            }

            if cell_index < 5 {
                let eye_cell = cell_index * 3;
                if let Some(eye_sheet) = self.sheets.get(eye_texture) {
                    if eye_cell < eye_sheet.cells.len() && eye_sheet.cells[eye_cell].is_some() {
                        parts.push(DrawPart {
                            sheet: eye_texture.to_string(),
                            cell: eye_cell,
                            location: (transform.0, transform.1),
                            rotation: transform.2,
                            scale: (part.scaling.0 * 0.5, part.scaling.1 * 0.5),
                            tint: eye_tint,
                        });
                    }
                }
                if skin.eyebrows {
                    if let Some(brow_cell) =
                        find_cell_by_flags(&self.sheets, "eyebrows", cell_index)
                    {
                        parts.push(DrawPart {
                            sheet: "eyebrows".to_string(),
                            cell: brow_cell,
                            location: (transform.0, transform.1),
                            rotation: transform.2,
                            scale: (part.scaling.0 * 0.5, part.scaling.1 * 0.5),
                            tint: hair_tint,
                        });
                    }
                }
            }

            if let Some(beard_texture) = beard_texture {
                if let Some(beard_cell) =
                    find_cell_by_flags(&self.sheets, beard_texture, cell_index)
                {
                    parts.push(DrawPart {
                        sheet: beard_texture.to_string(),
                        cell: beard_cell,
                        location: (transform.0, transform.1),
                        rotation: transform.2,
                        scale: (part.scaling.0 * 0.5, part.scaling.1 * 0.5),
                        tint: beard_tint,
                    });
                }
            }

            if let Some(hair_texture) = hair_texture {
                if let Some(hair_cell) = find_cell_by_flags(&self.sheets, hair_texture, cell_index)
                {
                    parts.push(DrawPart {
                        sheet: hair_texture.to_string(),
                        cell: hair_cell,
                        location: (transform.0, transform.1),
                        rotation: transform.2,
                        scale: (part.scaling.0 * 0.5, part.scaling.1 * 0.5),
                        tint: hair_tint,
                    });
                }
            }
        }

        Some(parts)
    }

    pub fn render(&mut self, parts: &[DrawPart], scale: f32) -> Option<RgbaImage> {
        self.render_with_bounds(parts, scale)
            .map(|(image, _)| trim_transparent(image))
    }

    /// Render a frame without trimming, returning the canvas and the bounds of each part in
    /// canvas pixels. Used by editors that draw selection boxes over the preview.
    pub fn render_frame_with_parts(
        &mut self,
        char_def: &Sas1CharDef,
        texture_override: Option<&str>,
        frame_index: usize,
        scale: f32,
    ) -> Option<(RgbaImage, Vec<FramePartBounds>)> {
        let frame = char_def.frames.get(frame_index)?.as_ref()?;
        let sheet_name = texture_override
            .filter(|name| self.sheets.get(name).is_some())
            .unwrap_or(&char_def.tex_name)
            .to_string();
        if self.sheets.get(&sheet_name).is_none() {
            return None;
        }
        let transforms = compute_transforms(&frame.parts);
        let parts: Vec<(usize, DrawPart)> = frame
            .parts
            .iter()
            .enumerate()
            .filter_map(|(index, part)| {
                let idx = part.idx;
                if idx < 0 || idx as usize >= self.sheets.get(&sheet_name)?.cells.len() {
                    return None;
                }
                if self.sheets.get(&sheet_name)?.cells[idx as usize].is_none() {
                    return None;
                }
                DrawPart::from_part(&sheet_name, part, transforms[index], [1.0, 1.0, 1.0])
                    .map(|draw| (index, draw))
            })
            .collect();
        let draw_parts: Vec<DrawPart> = parts.iter().map(|(_, draw)| draw.clone()).collect();
        let (image, mut bounds) = self.render_with_bounds(&draw_parts, scale)?;
        for (bound, (index, _)) in bounds.iter_mut().zip(parts.iter()) {
            bound.part_index = *index;
        }
        Some((image, bounds))
    }

    fn render_with_bounds(
        &mut self,
        parts: &[DrawPart],
        scale: f32,
    ) -> Option<(RgbaImage, Vec<FramePartBounds>)> {
        let scale = if scale > 0.0 { scale } else { 1.0 };
        let mut images = HashMap::new();
        for part in parts {
            if !images.contains_key(&part.sheet) {
                if let Some(image) = self.image(&part.sheet) {
                    images.insert(part.sheet.clone(), image.clone());
                }
            }
        }

        let mut min_x = f32::INFINITY;
        let mut min_y = f32::INFINITY;
        let mut max_x = f32::NEG_INFINITY;
        let mut max_y = f32::NEG_INFINITY;

        for part in parts {
            let Some(cell) = self.cell(&part.sheet, part.cell) else {
                continue;
            };
            let (x0, y0, x1, y1) = transformed_bounds(cell, part, scale);
            min_x = min_x.min(x0);
            min_y = min_y.min(y0);
            max_x = max_x.max(x1);
            max_y = max_y.max(y1);
        }
        if !min_x.is_finite() {
            return None;
        }

        let margin = 8.0;
        min_x -= margin;
        min_y -= margin;
        max_x += margin;
        max_y += margin;
        let width = (max_x - min_x).ceil().max(1.0) as u32;
        let height = (max_y - min_y).ceil().max(1.0) as u32;
        if width > 8192 || height > 8192 {
            return None;
        }
        let mut canvas = RgbaImage::new(width, height);
        let offset_x = -min_x;
        let offset_y = -min_y;

        let mut bounds = Vec::with_capacity(parts.len());
        for part in parts {
            let Some(cell) = self.cell(&part.sheet, part.cell) else {
                continue;
            };
            let (x0, y0, x1, y1) = transformed_bounds(cell, part, scale);
            bounds.push(FramePartBounds {
                part_index: 0,
                min_x: x0 + offset_x,
                min_y: y0 + offset_y,
                max_x: x1 + offset_x,
                max_y: y1 + offset_y,
                center_x: part.location.0 + offset_x,
                center_y: part.location.1 + offset_y,
            });
        }

        for part in parts {
            let sheet_image = match images.get(&part.sheet) {
                Some(image) => image,
                None => continue,
            };
            let Some(cell) = self.cell(&part.sheet, part.cell) else {
                continue;
            };
            draw_cell(
                &mut canvas,
                sheet_image,
                cell,
                part,
                scale,
                offset_x,
                offset_y,
            );
        }

        Some((canvas, bounds))
    }

    fn cell(&self, sheet: &str, index: usize) -> Option<&SpriteCell> {
        self.sheets
            .get(sheet)
            .and_then(|sheet| sheet.cells.get(index))
            .and_then(|cell| cell.as_ref())
    }
}

fn find_cell_by_flags(catalog: &TextureSheetCatalog, sheet: &str, flags: usize) -> Option<usize> {
    let sheet = catalog.get(sheet)?;
    sheet.cells.iter().position(|cell| {
        cell.as_ref()
            .map(|cell| cell.flags == flags as i32)
            .unwrap_or(false)
    })
}

fn transformed_bounds(cell: &SpriteCell, part: &DrawPart, scale: f32) -> (f32, f32, f32, f32) {
    let sx = part.scale.0.abs().max(0.001) * scale;
    let sy = part.scale.1.abs().max(0.001) * scale;
    let pivot_x = cell.origin_x - cell.x as f32;
    let pivot_y = cell.origin_y - cell.y as f32;
    let cos = part.rotation.cos();
    let sin = part.rotation.sin();
    let mut min_x = f32::INFINITY;
    let mut min_y = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    let mut max_y = f32::NEG_INFINITY;
    for (cx, cy) in [
        (0.0, 0.0),
        (cell.width as f32, 0.0),
        (0.0, cell.height as f32),
        (cell.width as f32, cell.height as f32),
    ] {
        let lx = (cx - pivot_x) * sx;
        let ly = (cy - pivot_y) * sy;
        let x = part.location.0 + cos * lx - sin * ly;
        let y = part.location.1 + sin * lx + cos * ly;
        min_x = min_x.min(x);
        min_y = min_y.min(y);
        max_x = max_x.max(x);
        max_y = max_y.max(y);
    }
    (min_x, min_y, max_x, max_y)
}

#[allow(clippy::too_many_arguments)]
fn draw_cell(
    canvas: &mut RgbaImage,
    sheet: &RgbaImage,
    cell: &SpriteCell,
    part: &DrawPart,
    scale: f32,
    offset_x: f32,
    offset_y: f32,
) {
    if cell.width <= 0 || cell.height <= 0 {
        return;
    }
    let sx = part.scale.0.abs().max(0.001) * scale;
    let sy = part.scale.1.abs().max(0.001) * scale;
    let pivot_x = cell.origin_x - cell.x as f32;
    let pivot_y = cell.origin_y - cell.y as f32;
    let cos = part.rotation.cos();
    let sin = part.rotation.sin();
    let (bx0, by0, bx1, by1) = transformed_bounds(cell, part, scale);
    let x0 = (bx0 + offset_x).floor().max(0.0) as i64;
    let y0 = (by0 + offset_y).floor().max(0.0) as i64;
    let x1 = (bx1 + offset_x).ceil().min(canvas.width() as f32) as i64;
    let y1 = (by1 + offset_y).ceil().min(canvas.height() as f32) as i64;

    for y in y0..y1 {
        for x in x0..x1 {
            let dx = x as f32 + 0.5 - offset_x - part.location.0;
            let dy = y as f32 + 0.5 - offset_y - part.location.1;
            let lx = (cos * dx + sin * dy) / sx;
            let ly = (-sin * dx + cos * dy) / sy;
            let target_x = lx + pivot_x + cell.x as f32;
            let target_y = ly + pivot_y + cell.y as f32;
            let inside = target_x >= cell.x as f32
                && target_y >= cell.y as f32
                && target_x < (cell.x + cell.width) as f32
                && target_y < (cell.y + cell.height) as f32;
            if !inside {
                continue;
            }
            let sample = sample_bilinear(sheet, target_x, target_y);
            if sample[3] == 0 {
                continue;
            }
            let src = [
                (sample[0] as f32 * part.tint[0]).clamp(0.0, 255.0) as u8,
                (sample[1] as f32 * part.tint[1]).clamp(0.0, 255.0) as u8,
                (sample[2] as f32 * part.tint[2]).clamp(0.0, 255.0) as u8,
                sample[3],
            ];
            let dst = canvas.get_pixel_mut(x as u32, y as u32);
            let a = src[3] as f32 / 255.0;
            let out_a = a + (dst[3] as f32 / 255.0) * (1.0 - a);
            if out_a <= 0.0 {
                continue;
            }
            for channel in 0..3 {
                let value = (src[channel] as f32 * a
                    + dst[channel] as f32 * (dst[3] as f32 / 255.0) * (1.0 - a))
                    / out_a;
                dst[channel] = value.clamp(0.0, 255.0) as u8;
            }
            dst[3] = (out_a * 255.0).clamp(0.0, 255.0) as u8;
        }
    }
}

fn sample_bilinear(image: &RgbaImage, x: f32, y: f32) -> [u8; 4] {
    let width = image.width() as i64;
    let height = image.height() as i64;
    let x0 = x.floor() as i64;
    let y0 = y.floor() as i64;
    let fx = x - x0 as f32;
    let fy = y - y0 as f32;
    let mut out = [0u8; 4];
    let mut total = 0.0f32;
    for (dx, dy, weight) in [
        (0, 0, (1.0 - fx) * (1.0 - fy)),
        (1, 0, fx * (1.0 - fy)),
        (0, 1, (1.0 - fx) * fy),
        (1, 1, fx * fy),
    ] {
        if weight <= 0.0 {
            continue;
        }
        let px = x0 + dx;
        let py = y0 + dy;
        if px < 0 || py < 0 || px >= width || py >= height {
            continue;
        }
        let pixel = image.get_pixel(px as u32, py as u32);
        for channel in 0..4 {
            out[channel] = out[channel].saturating_add((pixel[channel] as f32 * weight) as u8);
        }
        total += weight;
    }
    if total > 0.0 && total < 1.0 {
        for channel in 0..4 {
            out[channel] = ((out[channel] as f32) / total).clamp(0.0, 255.0) as u8;
        }
    }
    out
}

fn trim_transparent(image: RgbaImage) -> RgbaImage {
    let mut min_x = image.width();
    let mut min_y = image.height();
    let mut max_x = 0;
    let mut max_y = 0;
    for (x, y, pixel) in image.enumerate_pixels() {
        if pixel[3] > 0 {
            min_x = min_x.min(x);
            min_y = min_y.min(y);
            max_x = max_x.max(x);
            max_y = max_y.max(y);
        }
    }
    if min_x > max_x || min_y > max_y {
        return image;
    }
    image::imageops::crop_imm(&image, min_x, min_y, max_x - min_x + 1, max_y - min_y + 1).to_image()
}

pub fn tint_from_color(color: &ColorDef) -> [f32; 3] {
    [color.r, color.g, color.b]
}

pub fn load_sheets(root: &Path) -> Result<TextureSheetCatalog, String> {
    let path = root.join("texturesheet").join("data").join("master.zcm");
    TextureSheetCatalog::load(&path).map_err(|error| format!("{}: {error}", path.display()))
}

pub fn load_char_def(root: &Path, name: &str, enhanced: bool) -> Result<Sas1CharDef, String> {
    let variant = if enhanced { "enhanced" } else { "classic" };
    let base = root.join("character").join("data");
    let mut path = base.join(variant).join(format!("{name}.zsx"));
    if !path.exists() {
        path = base.join("classic").join(format!("{name}.zsx"));
    }
    Sas1CharDef::load(&path).map_err(|error| format!("{}: {error}", path.display()))
}

pub fn first_frame<'a>(char_def: &'a Sas1CharDef, animation: &str) -> Option<&'a Frame> {
    char_def.first_frame_of(animation).map(|(_, frame)| frame)
}

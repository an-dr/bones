//! Fonts: text measurement for layout and glyph atlases for drawing.
//!
//! Each `(font, pixel size)` pair gets its own atlas, a white image whose
//! alpha is glyph coverage, so a sprite tint colours the text. Glyphs are
//! rasterised the first time they are needed; a changed atlas is reported
//! once through `take_updates` for the adapter to upload.

use std::collections::{BTreeMap, HashMap};

use fontdue::{Font, FontSettings, Metrics};

use crate::modules::game_engine::ui::paint::Rect;

const DEFAULT_FONT: &[u8] = include_bytes!("fonts/Hack-Regular.ttf");
const ATLAS_WIDTH: u32 = 512;
const ATLAS_MAX_HEIGHT: u32 = 4096;
const GLYPH_PADDING: u32 = 1;

/// A glyph atlas that changed since the last `take_updates`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AtlasImage {
    /// The atlas index `DrawCommand::Sprite` refers to.
    pub atlas: u32,
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// RGBA pixels, row-major: white, with alpha as coverage.
    pub rgba: Vec<u8>,
}

/// One glyph placed in a line of text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PlacedGlyph {
    pub atlas: u32,
    pub src: Rect,
    pub dst: Rect,
}

#[derive(Debug, Clone, Copy)]
struct GlyphSlot {
    src: Rect,
    metrics: Metrics,
}

struct Atlas {
    index: u32,
    height: u32,
    alpha: Vec<u8>,
    glyphs: HashMap<char, GlyphSlot>,
    cursor_x: u32,
    cursor_y: u32,
    row_height: u32,
    dirty: bool,
}

impl Atlas {
    fn new(index: u32) -> Self {
        Self {
            index,
            height: 64,
            alpha: vec![0; (ATLAS_WIDTH * 64) as usize],
            glyphs: HashMap::new(),
            cursor_x: 0,
            cursor_y: 0,
            row_height: 0,
            dirty: false,
        }
    }

    /// Reserves a `w`×`h` cell, growing the atlas downwards when it is full.
    fn allocate(&mut self, w: u32, h: u32) -> Option<(u32, u32)> {
        let (cell_w, cell_h) = (w + GLYPH_PADDING, h + GLYPH_PADDING);
        if cell_w > ATLAS_WIDTH {
            return None;
        }
        if self.cursor_x + cell_w > ATLAS_WIDTH {
            self.cursor_x = 0;
            self.cursor_y += self.row_height;
            self.row_height = 0;
        }
        while self.cursor_y + cell_h > self.height {
            if self.height * 2 > ATLAS_MAX_HEIGHT {
                return None;
            }
            self.height *= 2;
            self.alpha.resize((ATLAS_WIDTH * self.height) as usize, 0);
        }
        let at = (self.cursor_x, self.cursor_y);
        self.cursor_x += cell_w;
        self.row_height = self.row_height.max(cell_h);
        Some(at)
    }
}

/// Loaded fonts and their atlases.
pub(crate) struct Fonts {
    fonts: BTreeMap<String, Font>,
    atlases: BTreeMap<(String, u32), Atlas>,
    next_atlas: u32,
}

impl Fonts {
    pub fn new() -> Self {
        let default = Font::from_bytes(DEFAULT_FONT, FontSettings::default())
            .expect("the embedded default font parses");
        Self {
            fonts: BTreeMap::from([("default".to_owned(), default)]),
            atlases: BTreeMap::new(),
            next_atlas: 0,
        }
    }

    pub fn load(&mut self, name: &str, bytes: &[u8]) -> Result<(), String> {
        let font = Font::from_bytes(bytes, FontSettings::default())
            .map_err(|err| format!("font `{name}` does not parse: {err}"))?;
        self.fonts.insert(name.to_owned(), font);
        self.atlases.retain(|(font, _), _| font != name);
        Ok(())
    }

    pub fn has(&self, name: &str) -> bool {
        self.fonts.contains_key(name)
    }

    fn font<'a>(&'a self, name: &str) -> &'a Font {
        self.fonts.get(name).unwrap_or(&self.fonts["default"])
    }

    /// Height of one line: ascent plus descent.
    pub fn line_height(&self, font: &str, size: f32) -> f32 {
        let font = self.font(font);
        font.horizontal_line_metrics(size)
            .map_or(size, |m| (m.ascent - m.descent).ceil())
    }

    /// Width and height of `text` on one line.
    pub fn measure(&self, font_name: &str, size: f32, text: &str) -> (f32, f32) {
        let font = self.font(font_name);
        let mut width = 0.0;
        let mut previous = None;
        for c in text.chars() {
            if let Some(prev) = previous {
                width += font.horizontal_kern(prev, c, size).unwrap_or(0.0);
            }
            width += font.metrics(c, size).advance_width;
            previous = Some(c);
        }
        (width.ceil(), self.line_height(font_name, size))
    }

    /// `text` broken into lines: at each line break, and between words
    /// wherever a line would grow past `width`. A word longer than `width`
    /// keeps a line of its own. Without a width only line breaks split it.
    pub fn wrap(&self, font: &str, size: f32, text: &str, width: Option<f32>) -> Vec<String> {
        let mut lines = Vec::new();
        for paragraph in text.split('\n') {
            // A text from a Windows file ends its lines with `\r\n`.
            let paragraph = paragraph.strip_suffix('\r').unwrap_or(paragraph);
            let Some(width) = width else {
                lines.push(paragraph.to_owned());
                continue;
            };
            let mut line = String::new();
            for word in paragraph.split(' ') {
                let candidate = if line.is_empty() {
                    word.to_owned()
                } else {
                    format!("{line} {word}")
                };
                if !line.is_empty() && self.measure(font, size, &candidate).0 > width {
                    lines.push(std::mem::replace(&mut line, word.to_owned()));
                } else {
                    line = candidate;
                }
            }
            lines.push(line);
        }
        lines
    }

    /// Width and height of `text` broken into lines by [`Fonts::wrap`].
    pub fn measure_wrapped(
        &self,
        font: &str,
        size: f32,
        text: &str,
        width: Option<f32>,
    ) -> (f32, f32) {
        let lines = self.wrap(font, size, text, width);
        let widest = lines
            .iter()
            .map(|line| self.measure(font, size, line).0)
            .fold(0.0, f32::max);
        (widest, self.line_height(font, size) * lines.len() as f32)
    }

    /// Places `text` with its line box's top-left corner at `(x, y)`.
    pub fn layout_line(
        &mut self,
        font_name: &str,
        size: f32,
        text: &str,
        x: f32,
        y: f32,
    ) -> Vec<PlacedGlyph> {
        let name = if self.fonts.contains_key(font_name) {
            font_name
        } else {
            "default"
        };
        let px = size.round().max(1.0) as u32;
        let key = (name.to_owned(), px);
        let font = &self.fonts[name];
        let ascent = font
            .horizontal_line_metrics(px as f32)
            .map_or(px as f32, |m| m.ascent);
        let atlas = self.atlases.entry(key).or_insert_with(|| {
            let atlas = Atlas::new(self.next_atlas);
            self.next_atlas += 1;
            atlas
        });

        let mut placed = Vec::with_capacity(text.len());
        let mut pen = x;
        let baseline = y + ascent;
        let mut previous = None;
        for c in text.chars() {
            if let Some(prev) = previous {
                pen += font.horizontal_kern(prev, c, px as f32).unwrap_or(0.0);
            }
            previous = Some(c);
            let slot = match atlas.glyphs.get(&c) {
                Some(slot) => *slot,
                None => {
                    let (metrics, coverage) = font.rasterize(c, px as f32);
                    let (w, h) = (metrics.width as u32, metrics.height as u32);
                    let src = match atlas.allocate(w, h) {
                        Some((ax, ay)) => {
                            for row in 0..h {
                                let from = (row * w) as usize;
                                let to = ((ay + row) * ATLAS_WIDTH + ax) as usize;
                                atlas.alpha[to..to + w as usize]
                                    .copy_from_slice(&coverage[from..from + w as usize]);
                            }
                            atlas.dirty = true;
                            Rect::new(ax as i32, ay as i32, w, h)
                        }
                        None => Rect::new(0, 0, 0, 0),
                    };
                    let slot = GlyphSlot { src, metrics };
                    atlas.glyphs.insert(c, slot);
                    slot
                }
            };
            if slot.src.w > 0 && slot.src.h > 0 {
                let gx = (pen + slot.metrics.xmin as f32).round() as i32;
                let gy = (baseline - slot.metrics.height as f32 - slot.metrics.ymin as f32).round()
                    as i32;
                placed.push(PlacedGlyph {
                    atlas: atlas.index,
                    src: slot.src,
                    dst: Rect::new(gx, gy, slot.src.w, slot.src.h),
                });
            }
            pen += slot.metrics.advance_width;
        }
        placed
    }

    /// Atlases that gained glyphs since the last call.
    pub fn take_updates(&mut self) -> Vec<AtlasImage> {
        let mut updates = Vec::new();
        for atlas in self.atlases.values_mut().filter(|a| a.dirty) {
            atlas.dirty = false;
            let mut rgba = Vec::with_capacity(atlas.alpha.len() * 4);
            for &a in &atlas.alpha {
                rgba.extend_from_slice(&[255, 255, 255, a]);
            }
            updates.push(AtlasImage {
                atlas: atlas.index,
                width: ATLAS_WIDTH,
                height: atlas.height,
                rgba,
            });
        }
        updates.sort_by_key(|u| u.atlas);
        updates
    }
}

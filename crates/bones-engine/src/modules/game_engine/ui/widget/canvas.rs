use std::collections::BTreeMap;

use crate::modules::game_engine::ui::clip::clip;
use crate::modules::game_engine::ui::fonts::Fonts;
use crate::modules::game_engine::ui::paint::{Colors, DrawCommand, ImageInfo, Rect, SpriteSource};

/// Where a widget draws. Coordinates are relative to its content box, and
/// colours are written as in documents: `#rrggbb` or a theme colour name.
pub struct Canvas<'a, 'theme> {
    pub(crate) area: Rect,
    pub(crate) focused: bool,
    pub(crate) commands: &'a mut Vec<DrawCommand>,
    pub(crate) colors: &'a mut Colors<'theme>,
    pub(crate) fonts: &'a mut Fonts,
    pub(crate) images: &'a BTreeMap<String, ImageInfo>,
}

impl Canvas<'_, '_> {
    /// The content box's width.
    pub fn width(&self) -> u32 {
        self.area.w
    }

    /// The content box's height.
    pub fn height(&self) -> u32 {
        self.area.h
    }

    /// Whether the widget has focus.
    pub fn focused(&self) -> bool {
        self.focused
    }

    /// Fills a rectangle.
    pub fn fill(&mut self, rect: Rect, color: &str) {
        let color = self.colors.resolve(color);
        let rect = self.place(rect);
        self.push(DrawCommand::Rect { rect, color });
    }

    /// Writes one line in the default font with its top left at `x`, `y`.
    pub fn text(&mut self, x: i32, y: i32, size: f32, color: &str, text: &str) {
        let tint = self.colors.resolve(color);
        let (x, y) = ((self.area.x + x) as f32, (self.area.y + y) as f32);
        for glyph in self.fonts.layout_line("default", size, text, x, y) {
            self.push(DrawCommand::Sprite {
                source: SpriteSource::Atlas(glyph.atlas),
                src: glyph.src,
                dst: glyph.dst,
                tint,
            });
        }
    }

    /// Draws an image the screen's owner sent, scaled into `rect`. An
    /// unknown name draws nothing.
    pub fn image(&mut self, name: &str, rect: Rect) {
        let Some(info) = self.images.get(name) else {
            self.colors
                .problems
                .insert(format!("unknown image `{name}`"));
            return;
        };
        let command = DrawCommand::Sprite {
            source: SpriteSource::Sprite(info.sprite),
            src: Rect::new(0, 0, info.width, info.height),
            dst: self.place(rect),
            tint: [255, 255, 255, 255],
        };
        self.push(command);
    }

    fn place(&self, rect: Rect) -> Rect {
        Rect::new(self.area.x + rect.x, self.area.y + rect.y, rect.w, rect.h)
    }

    fn push(&mut self, command: DrawCommand) {
        self.commands.extend(clip(command, self.area));
    }
}

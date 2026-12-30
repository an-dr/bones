//! The engine-agnostic draw list a screen paints into.

use std::collections::{BTreeMap, BTreeSet};

use crate::modules::game_engine::ui::clip::clip;
use crate::modules::game_engine::ui::fonts::Fonts;
use crate::modules::game_engine::ui::layout::{content_rect, Placed, DEFAULT_TEXT_SIZE};
use crate::modules::game_engine::ui::model::{Kind, TextAlign, Theme};
use crate::modules::game_engine::ui::widget::{Canvas, Widgets};

/// A rectangle in logical canvas pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rect {
    /// Left edge.
    pub x: i32,
    /// Top edge.
    pub y: i32,
    /// Width.
    pub w: u32,
    /// Height.
    pub h: u32,
}

impl Rect {
    /// A rectangle from its corner and size.
    pub const fn new(x: i32, y: i32, w: u32, h: u32) -> Self {
        Self { x, y, w, h }
    }

    /// Whether the point lies inside.
    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.w as i32 && y < self.y + self.h as i32
    }

    /// The part both cover, if any.
    pub fn intersect(&self, other: Rect) -> Option<Rect> {
        let left = self.x.max(other.x);
        let top = self.y.max(other.y);
        let right = (self.x + self.w as i32).min(other.x + other.w as i32);
        let bottom = (self.y + self.h as i32).min(other.y + other.h as i32);
        (right > left && bottom > top)
            .then(|| Rect::new(left, top, (right - left) as u32, (bottom - top) as u32))
    }

    /// The centre point.
    pub fn center(&self) -> (f32, f32) {
        (
            self.x as f32 + self.w as f32 / 2.0,
            self.y as f32 + self.h as f32 / 2.0,
        )
    }
}

/// An RGBA colour, straight alpha.
pub type Color = [u8; 4];

/// What a sprite draw shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SpriteSource {
    /// A glyph atlas, by the index `AtlasImage::atlas` reports.
    Atlas(u32),
    /// A sprite the game loaded and registered with `Ui::register_image`.
    Sprite(u32),
}

/// One draw, in paint order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum DrawCommand {
    /// A filled rectangle.
    Rect {
        /// Where.
        rect: Rect,
        /// Fill colour.
        color: Color,
    },
    /// Part of an image, scaled into `dst` and multiplied by `tint`.
    Sprite {
        /// Which image.
        source: SpriteSource,
        /// Source rectangle within the image.
        src: Rect,
        /// Destination rectangle on the canvas.
        dst: Rect,
        /// Colour multiplied into the image.
        tint: Color,
    },
}

/// Everything one screen draws, on one layer, in order.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Frame {
    /// The `gfx` layer.
    pub layer: u8,
    /// Draws in paint order: later draws cover earlier ones.
    pub commands: Vec<DrawCommand>,
}

/// A registered image.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImageInfo {
    /// The game's sprite id.
    pub sprite: u32,
    /// Full width in pixels.
    pub width: u32,
    /// Full height in pixels.
    pub height: u32,
}

/// Resolves colour strings against the theme.
pub(crate) struct Colors<'a> {
    pub theme: &'a Theme,
    pub problems: &'a mut BTreeSet<String>,
}

const MISSING_COLOR: Color = [255, 0, 255, 255];

impl Colors<'_> {
    pub fn resolve(&mut self, value: &str) -> Color {
        self.resolve_depth(value, 0)
    }

    fn resolve_depth(&mut self, value: &str, depth: u8) -> Color {
        if let Some(hex) = value.strip_prefix('#') {
            if let Some(color) = parse_hex(hex) {
                return color;
            }
            self.problems.insert(format!("bad colour `{value}`"));
            return MISSING_COLOR;
        }
        match self.theme.colors.get(value) {
            Some(named) if depth < 4 => {
                let named = named.clone();
                self.resolve_depth(&named, depth + 1)
            }
            _ => {
                self.problems.insert(format!("unknown colour `{value}`"));
                MISSING_COLOR
            }
        }
    }

    fn text_default(&mut self) -> Color {
        if self.theme.colors.contains_key("text") {
            self.resolve("text")
        } else {
            [255, 255, 255, 255]
        }
    }
}

fn parse_hex(hex: &str) -> Option<Color> {
    let byte = |i: usize| u8::from_str_radix(hex.get(i..i + 2)?, 16).ok();
    match hex.len() {
        6 => Some([byte(0)?, byte(2)?, byte(4)?, 255]),
        8 => Some([byte(0)?, byte(2)?, byte(4)?, byte(6)?]),
        _ => None,
    }
}

/// Visual state of one node while painting.
pub(crate) struct NodeState {
    pub focused: bool,
    pub pressed: bool,
}

pub(crate) fn paint(
    placed: &[Placed],
    states: &dyn Fn(&Placed) -> NodeState,
    colors: &mut Colors<'_>,
    fonts: &mut Fonts,
    images: &BTreeMap<String, ImageInfo>,
    widgets: &Widgets,
    layer: u8,
) -> Frame {
    let mut commands = Vec::new();
    for node in placed {
        let from = commands.len();
        paint_node(node, states, colors, fonts, images, widgets, &mut commands);
        if let Some(area) = node.clip {
            let drawn: Vec<DrawCommand> = commands.drain(from..).collect();
            commands.extend(drawn.into_iter().filter_map(|command| clip(command, area)));
        }
    }
    Frame { layer, commands }
}

fn paint_node(
    node: &Placed,
    states: &dyn Fn(&Placed) -> NodeState,
    colors: &mut Colors<'_>,
    fonts: &mut Fonts,
    images: &BTreeMap<String, ImageInfo>,
    widgets: &Widgets,
    commands: &mut Vec<DrawCommand>,
) {
    let mut style = node.style.clone();
    let mut ring = false;
    let mut focused = false;
    if node.focusable() || matches!(node.kind, Kind::Button | Kind::Slider | Kind::Input) {
        let state = states(node);
        focused = state.focused && !node.disabled;
        // Anything but a button with no look of its own for focus gets
        // an outline.
        ring = node.kind != Kind::Button && focused && node.style.focused.is_none();
        if node.disabled {
            if let Some(s) = &node.style.disabled_style {
                style.apply_state(s);
            }
        } else {
            if state.focused {
                if let Some(s) = &node.style.focused {
                    style.apply_state(s);
                }
            }
            if state.pressed {
                if let Some(s) = &node.style.pressed {
                    style.apply_state(s);
                }
            }
        }
    }

    if let Some(background) = &style.background {
        let color = colors.resolve(background);
        commands.push(DrawCommand::Rect {
            rect: node.rect,
            color,
        });
    }
    let border = style.border_width.unwrap_or(0.0).round() as u32;
    if border > 0 {
        if let Some(border_color) = &style.border_color {
            let color = colors.resolve(border_color);
            for rect in border_rects(node.rect, border) {
                commands.push(DrawCommand::Rect { rect, color });
            }
        }
    }

    if ring {
        for rect in border_rects(node.rect, 2) {
            commands.push(DrawCommand::Rect {
                rect,
                color: [255, 255, 255, 255],
            });
        }
    }

    let content = content_rect(node);
    match node.kind {
        Kind::Label | Kind::Button | Kind::Input => {
            let mut text = node.text.clone().unwrap_or_default();
            let mut faded = false;
            if let Some(field) = &node.input {
                faded = field.value.is_empty() && !focused;
                if !focused && field.value.is_empty() {
                    text.clone_from(&field.placeholder);
                } else if focused {
                    text = format!("{}_", field.value);
                }
            }
            if text.is_empty() {
                return;
            }
            let size = style.size.unwrap_or(DEFAULT_TEXT_SIZE);
            let font = style.font.as_deref().unwrap_or("default");
            let mut color = match &style.color {
                Some(c) => colors.resolve(c),
                None => colors.text_default(),
            };
            if faded {
                color[3] /= 2;
            }
            // A label breaks into lines to fit its box; other text is one line.
            let lines = if node.kind == Kind::Label {
                fonts.wrap(font, size, &text, Some(content.w as f32))
            } else {
                vec![text]
            };
            let line_h = fonts.line_height(font, size);
            let mut y = content.y as f32 + (content.h as f32 - line_h * lines.len() as f32) / 2.0;
            for line in &lines {
                let text_w = fonts.measure(font, size, line).0;
                let x = match style.text_align.unwrap_or(TextAlign::Left) {
                    TextAlign::Left => content.x as f32,
                    TextAlign::Center => content.x as f32 + (content.w as f32 - text_w) / 2.0,
                    TextAlign::Right => content.x as f32 + content.w as f32 - text_w,
                };
                for glyph in fonts.layout_line(font, size, line, x.round(), y.round()) {
                    commands.push(DrawCommand::Sprite {
                        source: SpriteSource::Atlas(glyph.atlas),
                        src: glyph.src,
                        dst: glyph.dst,
                        tint: color,
                    });
                }
                y += line_h;
            }
        }
        Kind::Bar | Kind::Slider => {
            let fill = match &node.fill {
                Some(fill) => colors.resolve(fill),
                None => [255, 255, 255, 255],
            };
            let width = (content.w as f32 * node.ratio).round() as u32;
            if width > 0 && content.h > 0 {
                commands.push(DrawCommand::Rect {
                    rect: Rect::new(content.x, content.y, width, content.h),
                    color: fill,
                });
            }
        }
        Kind::Image => {
            let Some(info) = node.image.as_ref().and_then(|name| images.get(name)) else {
                return;
            };
            let src = match node.src {
                Some([x, y, w, h]) => Rect::new(x as i32, y as i32, w, h),
                None => Rect::new(0, 0, info.width, info.height),
            };
            let tint = match &style.color {
                Some(c) => colors.resolve(c),
                None => [255, 255, 255, 255],
            };
            commands.push(DrawCommand::Sprite {
                source: SpriteSource::Sprite(info.sprite),
                src,
                dst: content,
                tint,
            });
        }
        Kind::Widget => {
            let Some((name, params)) = &node.widget else {
                return;
            };
            if let Some(widget) = widgets.get(name) {
                let mut canvas = Canvas {
                    area: content,
                    focused,
                    commands,
                    colors,
                    fonts,
                    images,
                };
                widget.draw(params, &mut canvas);
            }
        }
        _ => {}
    }
}

/// Four filled rectangles forming a border `width` pixels thick inside `rect`.
fn border_rects(rect: Rect, width: u32) -> [Rect; 4] {
    let w = width.min(rect.w / 2).min(rect.h / 2).max(1);
    let inner_h = rect.h.saturating_sub(2 * w);
    [
        Rect::new(rect.x, rect.y, rect.w, w),
        Rect::new(rect.x, rect.y + (rect.h - w) as i32, rect.w, w),
        Rect::new(rect.x, rect.y + w as i32, w, inner_h),
        Rect::new(rect.x + (rect.w - w) as i32, rect.y + w as i32, w, inner_h),
    ]
}

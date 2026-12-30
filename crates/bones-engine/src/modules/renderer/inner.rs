use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap};

use ab_glyph::FontRef;
use bones_engine_messages::gfx::Command;
use bones_engine_messages::gfx::SetView;
use sdl3::image::LoadTexture;
use sdl3::pixels::{Color, FColor, PixelFormat};
use sdl3::rect::Rect;
use sdl3::render::{Canvas, FPoint, FRect, Texture, TextureCreator, Vertex};
use sdl3::video::{Window, WindowContext};

use crate::infra::draw_target::UiMesh;
use crate::modules::renderer::circle_geometry::{circle_fill_lines, circle_outline_points};
use crate::modules::renderer::pass::{passes, Pass};
use crate::modules::renderer::retained_draw::RetainedDraw;
use crate::modules::renderer::screen::Screen;
use crate::modules::renderer::straight_alpha;
use crate::modules::renderer::text_alignment::aligned_text_x;
use crate::modules::renderer::text_rasterizer::rasterize_text;

/// The name SDL gives its software renderer.
const SOFTWARE: &str = "software";

pub(crate) struct Inner {
    pub(crate) canvas: Canvas<Window>,
    // SDL's software renderer, which an offscreen window gets, ignores the
    // premultiplied blend mode for triangles and would replace what is below.
    straight_alpha: bool,
    pub(crate) texture_creator: TextureCreator<WindowContext>,
    // `unsafe_textures` (sdl3 feature): a `Texture<'r>` borrowing from
    // `texture_creator` can't be cached in the same struct as its own
    // creator without it — sdl3's sanctioned way to keep textures
    // across frames instead of a self-referential struct.
    textures: HashMap<u32, Texture>,
    // Separate id space from `textures` (gfx sprite ids are extension-
    // assigned `u32`s; ui texture ids are egui's own `u64` texture ids).
    ui_textures: HashMap<u64, Texture>,
    // Retained gfx/* state (Docs: Presentation design): the most recent clear
    // color, and each sender's most recently *completed* draw batch —
    // composited every frame regardless of whether that sender published
    // again, so a paused extension keeps its last frame visible. `pending`
    // accumulates the batch currently being received; `composite` swaps it
    // into `retained` (full replacement, not a merge) once per frame.
    clear_color: Option<Color>,
    pending_draws: HashMap<String, Vec<RetainedDraw>>,
    retained_draws: HashMap<String, Vec<RetainedDraw>>,
    // `HashMap` iteration order is unspecified, so composite order across
    // senders can't come from `retained_draws` directly (ADR-009 promises
    // per-sender FIFO, not cross-sender nondeterminism). Records each
    // sender's first-seen order; composite draws in this order.
    sender_order: Vec<String>,
    // World-to-screen camera: (x, y, zoom), `gfx/set-camera`. Global (one
    // viewport for the scene), retained like `clear_color` — last writer
    // wins. Defaults to an identity transform.
    camera: (f32, f32, f32),
    // Further viewports, and the main one's rectangle, `gfx/set-view`.
    views: BTreeMap<u8, SetView>,
    // The window's size at construction (`Kernel::window(...)`)
    // — every `gfx/*` coordinate stays expressed in this fixed logical
    // space forever after, regardless of `gfx::SetDisplay` resizing the
    // actual window; `composite` scales to fit. Never updated post-`new`.
    reference_size: (u32, u32),
    // Pure-Rust rasterization (ab_glyph) rather than SDL3's `ttf` feature:
    // that feature links `sdl3-ttf-sys`, which bundles HarfBuzz, which
    // fails to link in this workspace's dev profile on this toolchain
    // (MSVC ARM64: unresolved `_CrtDbgReport` from harfbuzz.cc.obj — a
    // debug/release CRT mismatch between cargo's dev profile and the
    // vendored C++ build; `--release` links fine, dev does not, which
    // breaks the default `cargo build`/`cargo test` workflow). ab_glyph is
    // already resolved transitively via egui, so this adds no new
    // dependency risk. One embedded font (Hack-Regular, already vendored
    // via egui — see Cargo.toml).
    font: FontRef<'static>,
}

impl Inner {
    pub(crate) fn new(
        canvas: Canvas<Window>,
        texture_creator: TextureCreator<WindowContext>,
        font: FontRef<'static>,
    ) -> Self {
        let reference_size = canvas.window().size();
        let straight_alpha = canvas.renderer_name == SOFTWARE;
        Self {
            canvas,
            straight_alpha,
            texture_creator,
            textures: HashMap::new(),
            ui_textures: HashMap::new(),
            clear_color: None,
            pending_draws: HashMap::new(),
            retained_draws: HashMap::new(),
            sender_order: Vec::new(),
            camera: (0.0, 0.0, 1.0),
            views: BTreeMap::new(),
            reference_size,
            font,
        }
    }

    pub(crate) fn logical_size(&self) -> (u32, u32) {
        self.reference_size
    }

    /// Handles one decoded `gfx/*` command from `sender`. Cache-populating
    /// commands (`Clear`, `LoadSprite`) apply immediately since they're
    /// idempotent state, not a per-frame draw; `DrawSprite` only
    /// accumulates into `pending_draws` — actual drawing happens in
    /// `composite`, once per frame.
    pub(crate) fn record(&mut self, sender: &str, command: Command) -> Result<(), String> {
        match command {
            Command::Clear(clear) => {
                let (r, g, b, a) = (clear.r, clear.g, clear.b, clear.a);
                self.clear_color = Some(Color::RGBA(r, g, b, a));
            }
            Command::ClearDrawBatch(_) => {
                clear_pending_draws(&mut self.pending_draws, sender);
            }
            Command::LoadSprite(load) => {
                let texture = self
                    .texture_creator
                    .load_texture_bytes(load.png_bytes)
                    .map_err(|e| e.to_string())?;
                self.textures.insert(load.id, texture);
            }
            Command::DrawSprite(draw) => {
                push_pending_draw(&mut self.pending_draws, sender, RetainedDraw::Sprite(draw));
            }
            Command::SetView(view) => {
                if view.w == 0 || view.h == 0 {
                    self.views.remove(&view.view);
                } else {
                    self.views.insert(view.view, view);
                }
            }
            Command::SetCamera(camera) => {
                self.camera = (camera.x, camera.y, camera.zoom);
            }
            Command::SetDisplay(display) => {
                // SDL can ignore an explicit resize while the window is
                // still fullscreen, so a windowed target size must be
                // applied only after leaving fullscreen — reversed for the
                // opposite direction, where the windowed size is set first
                // (fullscreen entry ignores it, but it's what the window
                // returns to on the next windowed SetDisplay).
                let window = self.canvas.window_mut();
                if display.fullscreen {
                    window
                        .set_size(display.width, display.height)
                        .map_err(|e| e.to_string())?;
                    window.set_fullscreen(true).map_err(|e| e.to_string())?;
                } else {
                    window.set_fullscreen(false).map_err(|e| e.to_string())?;
                    window
                        .set_size(display.width, display.height)
                        .map_err(|e| e.to_string())?;
                }
            }
            Command::DrawRect(draw) => {
                push_pending_draw(&mut self.pending_draws, sender, RetainedDraw::Rect(draw));
            }
            Command::DrawLine(draw) => {
                push_pending_draw(&mut self.pending_draws, sender, RetainedDraw::Line(draw));
            }
            Command::DrawCircle(draw) => {
                push_pending_draw(&mut self.pending_draws, sender, RetainedDraw::Circle(draw));
            }
            Command::DrawTriangle(draw) => {
                push_pending_draw(
                    &mut self.pending_draws,
                    sender,
                    RetainedDraw::Triangle(draw),
                );
            }
            Command::DrawText(draw) => {
                push_pending_draw(
                    &mut self.pending_draws,
                    sender,
                    RetainedDraw::Text {
                        text: draw.text.to_string(),
                        x: draw.x,
                        y: draw.y,
                        size: draw.size,
                        color: draw.color,
                        layer: draw.layer,
                        screen_space: draw.screen_space,
                        align: draw.align,
                    },
                );
            }
            _ => return Err("the renderer does not know this command".into()),
        }
        Ok(())
    }

    /// Runs once per frame (the renderer's `render` phase, before ui draws
    /// above it and before `present`): swaps this frame's completed
    /// per-sender batches into `retained_draws`, then draws the clear
    /// color followed by every retained draw — ordered by `layer`
    /// (ties broken by sender-arrival order, since `sort_by_key` is
    /// stable) — through the current camera transform.
    pub(crate) fn composite(&mut self) -> Result<(), String> {
        if let Some(color) = self.clear_color {
            self.canvas.set_draw_color(color);
            self.canvas.clear();
        }
        retain_completed_batches(
            &mut self.pending_draws,
            &mut self.retained_draws,
            &mut self.sender_order,
        );

        let mut ordered: Vec<RetainedDraw> = Vec::new();
        for sender in &self.sender_order {
            let draws = self
                .retained_draws
                .get(sender)
                .expect("sender_order and retained_draws stay in sync");
            ordered.extend_from_slice(draws);
        }
        ordered.sort_by_key(|draw| draw.layer());

        // Two independent scale factors, both relative to `reference_size`
        // (the fixed logical space every `gfx/*` coordinate is expressed
        // in): `game_scale` preserves aspect ratio (letterboxed/pillarboxed
        // if the window's aspect ratio differs) so world content is never
        // stretched or distorted; `ui_scale_x`/`ui_scale_y` stretch to fill
        // the window exactly, independent of the game's letterboxing, so a
        // `screen_space` HUD stays anchored to the actual window's corners/
        // edges rather than shrinking into unused letterbox space.
        let (win_w, win_h) = self.canvas.window().size();
        let (ref_w, ref_h) = self.reference_size;
        let game_scale = (win_w as f32 / ref_w as f32).min(win_h as f32 / ref_h as f32);
        let game_offset_x = (win_w as f32 - ref_w as f32 * game_scale) / 2.0;
        let game_offset_y = (win_h as f32 - ref_h as f32 * game_scale) / 2.0;
        let ui_scale_x = win_w as f32 / ref_w as f32;
        let ui_scale_y = win_h as f32 / ref_h as f32;

        self.canvas.set_blend_mode(sdl3::render::BlendMode::Blend);
        let window = Screen {
            scale: game_scale,
            offset: (game_offset_x, game_offset_y),
            stretch: (ui_scale_x, ui_scale_y),
        };
        if self.views.is_empty() {
            let pass = passes(self.camera, [])[0];
            for draw in &ordered {
                self.draw(draw, &pass, &window)?;
            }
            return Ok(());
        }
        // Each view draws the world; what is fixed to the window goes on
        // top, once.
        let views = passes(self.camera, self.views.values());
        for pass in &views {
            let clip = pass.rect.map(|(x, y, w, h)| {
                screen_rect(
                    window.place(x as f32, y as f32),
                    window.place((x + w) as f32, (y + h) as f32),
                )
            });
            self.canvas.set_clip_rect(clip);
            if let (true, Some(rect), Some(color)) = (pass.clear, clip, self.clear_color) {
                self.canvas.set_draw_color(color);
                self.canvas.fill_rect(rect).map_err(|e| e.to_string())?;
            }
            for draw in ordered.iter().filter(|draw| !draw.screen_space()) {
                self.draw(draw, pass, &window)?;
            }
        }
        self.canvas.set_clip_rect(None);
        for draw in ordered.iter().filter(|draw| draw.screen_space()) {
            self.draw(draw, &views[0], &window)?;
        }
        Ok(())
    }

    /// Draws one retained command through a pass's camera.
    fn draw(&mut self, draw: &RetainedDraw, pass: &Pass, window: &Screen) -> Result<(), String> {
        let (camera_x, camera_y, zoom) = pass.camera;
        let (left, top) = pass.rect.map_or((0, 0), |(x, y, ..)| (x, y));
        let to_screen = |x: i32, y: i32| -> (i32, i32) {
            window.place(
                (x as f32 - camera_x) * zoom + left as f32,
                (y as f32 - camera_y) * zoom + top as f32,
            )
        };
        let world_scale = zoom * window.scale;
        let (ui_scale_x, ui_scale_y) = window.stretch;
        match draw {
            RetainedDraw::Sprite(draw) => {
                let texture = self
                    .textures
                    .get_mut(&draw.id)
                    .ok_or_else(|| format!("unknown sprite id {}", draw.id))?;
                let (tint_r, tint_g, tint_b, tint_a) = draw.tint;
                texture.set_color_mod(tint_r, tint_g, tint_b);
                texture.set_alpha_mod(tint_a);

                let src = inset_source(draw.src_x, draw.src_y, draw.src_w, draw.src_h);
                let dst = screen_rect(
                    to_screen(draw.dst_x, draw.dst_y),
                    to_screen(
                        draw.dst_x + draw.dst_w as i32,
                        draw.dst_y + draw.dst_h as i32,
                    ),
                );
                self.canvas
                    .copy_ex(
                        texture,
                        src,
                        dst,
                        draw.angle as f64,
                        None::<FPoint>,
                        draw.flip_h,
                        draw.flip_v,
                    )
                    .map_err(|e| e.to_string())?;
            }
            RetainedDraw::Rect(draw) => {
                let (r, g, b, a) = draw.color;
                self.canvas.set_draw_color(Color::RGBA(r, g, b, a));
                // `screen_space` draws bypass the camera transform and
                // the game's letterboxed scale entirely, stretching to
                // fill the window instead — see `ui_scale_x`/`ui_scale_y`
                // above — for HUD/menu content that must stay anchored
                // to the actual window as the camera pans or the window
                // resizes.
                let (screen_x, screen_y, scale_x, scale_y) = if draw.screen_space {
                    (
                        (draw.x as f32 * ui_scale_x).round() as i32,
                        (draw.y as f32 * ui_scale_y).round() as i32,
                        ui_scale_x,
                        ui_scale_y,
                    )
                } else {
                    let (x, y) = to_screen(draw.x, draw.y);
                    (x, y, world_scale, world_scale)
                };
                let screen_w = (draw.w as f32 * scale_x).round().max(0.0) as u32;
                let screen_h = (draw.h as f32 * scale_y).round().max(0.0) as u32;
                let rect = Rect::new(screen_x, screen_y, screen_w, screen_h);
                let result = if draw.filled {
                    self.canvas.fill_rect(rect)
                } else {
                    self.canvas.draw_rect(rect)
                };
                result.map_err(|e| e.to_string())?;
            }
            RetainedDraw::Line(draw) => {
                let (r, g, b, a) = draw.color;
                self.canvas.set_draw_color(Color::RGBA(r, g, b, a));
                let (x1, y1) = to_screen(draw.x1, draw.y1);
                let (x2, y2) = to_screen(draw.x2, draw.y2);
                self.canvas
                    .draw_line(
                        FPoint::new(x1 as f32, y1 as f32),
                        FPoint::new(x2 as f32, y2 as f32),
                    )
                    .map_err(|e| e.to_string())?;
            }
            RetainedDraw::Circle(draw) => {
                let (r, g, b, a) = draw.color;
                self.canvas.set_draw_color(Color::RGBA(r, g, b, a));
                let (cx, cy) = to_screen(draw.x, draw.y);
                let radius = (draw.radius as f32 * world_scale).round().max(0.0) as i32;
                if draw.filled {
                    for (p1, p2) in circle_fill_lines(cx, cy, radius) {
                        self.canvas.draw_line(p1, p2).map_err(|e| e.to_string())?;
                    }
                } else {
                    let points = circle_outline_points(cx, cy, radius);
                    self.canvas
                        .draw_points(points.as_slice())
                        .map_err(|e| e.to_string())?;
                }
            }
            RetainedDraw::Triangle(draw) => {
                let (r, g, b, a) = draw.color;
                let color = FColor {
                    r: r as f32 / 255.0,
                    g: g as f32 / 255.0,
                    b: b as f32 / 255.0,
                    a: a as f32 / 255.0,
                };
                let (x1, y1) = to_screen(draw.x1, draw.y1);
                let (x2, y2) = to_screen(draw.x2, draw.y2);
                let (x3, y3) = to_screen(draw.x3, draw.y3);
                let points = [
                    FPoint::new(x1 as f32, y1 as f32),
                    FPoint::new(x2 as f32, y2 as f32),
                    FPoint::new(x3 as f32, y3 as f32),
                ];
                if draw.filled {
                    // No texture: `render_geometry` only needs
                    // `tex_coord` when a texture is passed, so an
                    // arbitrary placeholder is fine here.
                    let vertices: Vec<Vertex> = points
                        .iter()
                        .map(|&position| Vertex {
                            position,
                            color,
                            tex_coord: FPoint::new(0.0, 0.0),
                        })
                        .collect();
                    self.canvas
                        .render_geometry(&vertices, None, &[0u32, 1, 2][..])
                        .map_err(|e| e.to_string())?;
                } else {
                    self.canvas.set_draw_color(Color::RGBA(r, g, b, a));
                    for [start, end] in [
                        [points[0], points[1]],
                        [points[1], points[2]],
                        [points[2], points[0]],
                    ] {
                        self.canvas
                            .draw_line(start, end)
                            .map_err(|e| e.to_string())?;
                    }
                }
            }
            RetainedDraw::Text {
                text,
                x,
                y,
                size,
                color,
                screen_space,
                align,
                ..
            } => {
                if text.is_empty() {
                    return Ok(());
                }
                let (width, height, rgba) = rasterize_text(&self.font, text, *size as f32, *color);
                let mut texture = self
                    .texture_creator
                    .create_texture_streaming(PixelFormat::RGBA32, width, height)
                    .map_err(|e| e.to_string())?;
                texture.set_blend_mode(sdl3::render::BlendMode::Blend);
                texture
                    .update(None, &rgba, width as usize * 4)
                    .map_err(|e| e.to_string())?;

                let (anchor_x, screen_y, scale_x, scale_y) = if *screen_space {
                    (
                        (*x as f32 * ui_scale_x).round() as i32,
                        (*y as f32 * ui_scale_y).round() as i32,
                        ui_scale_x,
                        ui_scale_y,
                    )
                } else {
                    let (sx, sy) = to_screen(*x, *y);
                    (sx, sy, world_scale, world_scale)
                };
                let screen_w = (width as f32 * scale_x).round().max(0.0) as u32;
                let screen_h = (height as f32 * scale_y).round().max(0.0) as u32;
                let screen_x = aligned_text_x(anchor_x, screen_w, *align);
                self.canvas
                    .copy(
                        &texture,
                        None,
                        Rect::new(screen_x, screen_y, screen_w, screen_h),
                    )
                    .map_err(|e| e.to_string())?;
            }
        }
        Ok(())
    }

    pub(crate) fn set_ui_texture(
        &mut self,
        id: u64,
        width: u32,
        height: u32,
        rgba: &[u8],
    ) -> Result<(), String> {
        let mut texture = self
            .texture_creator
            .create_texture_streaming(PixelFormat::RGBA32, width, height)
            .map_err(|e| e.to_string())?;
        let rgba = match self.straight_alpha {
            true => {
                texture.set_blend_mode(sdl3::render::BlendMode::Blend);
                straight_alpha::pixels(rgba)
            }
            false => {
                set_premultiplied_blend(&mut texture)?;
                Cow::Borrowed(rgba)
            }
        };
        texture
            .update(None, &rgba, width as usize * 4)
            .map_err(|e| e.to_string())?;
        self.ui_textures.insert(id, texture);
        Ok(())
    }

    pub(crate) fn free_ui_texture(&mut self, id: u64) {
        self.ui_textures.remove(&id);
    }

    pub(crate) fn update_ui_texture_region(
        &mut self,
        id: u64,
        x: u32,
        y: u32,
        width: u32,
        height: u32,
        rgba: &[u8],
    ) -> Result<(), String> {
        let rgba = match self.straight_alpha {
            true => straight_alpha::pixels(rgba),
            false => Cow::Borrowed(rgba),
        };
        let texture = self
            .ui_textures
            .get_mut(&id)
            .ok_or_else(|| format!("unknown ui texture id {id}"))?;
        texture
            .update(
                Rect::new(x as i32, y as i32, width, height),
                &rgba,
                width as usize * 4,
            )
            .map_err(|e| e.to_string())
    }

    pub(crate) fn draw_ui_mesh(&mut self, mesh: &UiMesh) -> Result<(), String> {
        let texture = self
            .ui_textures
            .get(&mesh.texture)
            .ok_or_else(|| format!("unknown ui texture id {}", mesh.texture))?;
        let mut colors: Vec<[u8; 4]> = mesh.vertices.iter().map(|v| [v.r, v.g, v.b, v.a]).collect();
        if self.straight_alpha {
            straight_alpha::vertices(&mut colors, &mesh.indices);
        }
        let vertices: Vec<Vertex> = mesh
            .vertices
            .iter()
            .zip(colors)
            .map(|(v, [r, g, b, a])| Vertex {
                position: FPoint::new(v.x, v.y),
                color: FColor {
                    r: r as f32 / 255.0,
                    g: g as f32 / 255.0,
                    b: b as f32 / 255.0,
                    a: a as f32 / 255.0,
                },
                tex_coord: FPoint::new(v.u, v.v),
            })
            .collect();
        let (cx, cy, cw, ch) = mesh.clip;
        self.canvas.set_clip_rect(Some(Rect::new(cx, cy, cw, ch)));
        let result = self
            .canvas
            .render_geometry(&vertices, Some(texture), &mesh.indices)
            .map_err(|e| e.to_string());
        self.canvas.set_clip_rect(None);
        result
    }
}

fn push_pending_draw(
    pending_draws: &mut HashMap<String, Vec<RetainedDraw>>,
    sender: &str,
    draw: RetainedDraw,
) {
    pending_draws
        .entry(sender.to_string())
        .or_default()
        .push(draw);
}

fn clear_pending_draws(pending_draws: &mut HashMap<String, Vec<RetainedDraw>>, sender: &str) {
    pending_draws.insert(sender.to_string(), Vec::new());
}

fn retain_completed_batches(
    pending_draws: &mut HashMap<String, Vec<RetainedDraw>>,
    retained_draws: &mut HashMap<String, Vec<RetainedDraw>>,
    sender_order: &mut Vec<String>,
) {
    for (sender, draws) in pending_draws.drain() {
        if !retained_draws.contains_key(&sender) {
            sender_order.push(sender.clone());
        }
        retained_draws.insert(sender, draws);
    }
}

#[cfg(test)]
mod tests;

/// Ui textures and vertex colours are premultiplied (the `draw-target`
/// contract), so they blend as `src + dst * (1 - src.a)`. The safe `sdl3`
/// wrapper has no variant for SDL's premultiplied mode, hence the raw call.
fn set_premultiplied_blend(texture: &mut sdl3::render::Texture) -> Result<(), String> {
    // SAFETY: `texture.raw()` is a live texture owned by `texture`, and the
    // mode is one of SDL's own constants.
    let set = unsafe {
        sdl3::sys::render::SDL_SetTextureBlendMode(
            texture.raw(),
            sdl3::sys::blendmode::SDL_BLENDMODE_BLEND_PREMULTIPLIED,
        )
    };
    if set {
        Ok(())
    } else {
        Err(sdl3::get_error().to_string())
    }
}

/// How far a sprite's source rectangle is pulled in on every side, in
/// source pixels. At a fractional scale the sampler can land on the edge
/// of a texel outside the rectangle and pull in the neighbouring frame or
/// tile of an atlas, which shows as thin lines along tile edges; a source
/// a hair inside the rectangle never reaches it.
const SOURCE_INSET: f32 = 0.01;

fn inset_source(x: i32, y: i32, w: u32, h: u32) -> FRect {
    FRect::new(
        x as f32 + SOURCE_INSET,
        y as f32 + SOURCE_INSET,
        (w as f32 - 2.0 * SOURCE_INSET).max(0.0),
        (h as f32 - 2.0 * SOURCE_INSET).max(0.0),
    )
}

/// The screen rectangle between two rounded corners. Rounding the corners
/// rather than the size keeps neighbours edge to edge: two tiles that meet
/// in the world meet on screen at any scale, with no one-pixel gap.
fn screen_rect(top_left: (i32, i32), bottom_right: (i32, i32)) -> Rect {
    let w = (bottom_right.0 - top_left.0).max(0) as u32;
    let h = (bottom_right.1 - top_left.1).max(0) as u32;
    Rect::new(top_left.0, top_left.1, w, h)
}

#[cfg(test)]
mod placement_tests {
    use super::*;

    #[test]
    fn neighbours_meet_edge_to_edge_at_a_fractional_scale() {
        let scale = 1.37_f32;
        let screen = |x: i32| (x as f32 * scale).round() as i32;
        let left = screen_rect((screen(0), 0), (screen(64), screen(64)));
        let right = screen_rect((screen(64), 0), (screen(128), screen(64)));
        assert_eq!(left.x() + left.width() as i32, right.x());
    }

    #[test]
    fn the_source_stays_inside_its_rectangle() {
        let src = inset_source(64, 0, 64, 64);
        assert!(src.x > 64.0 && src.x + src.w < 128.0);
    }
}

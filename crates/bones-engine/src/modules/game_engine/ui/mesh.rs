//! A screen's draw list as textured meshes for the `draw-target` service.

use crate::infra::draw_target::{UiMesh, UiVertex};

use crate::modules::game_engine::ui::paint::{Color, DrawCommand, Frame, Rect, SpriteSource};
use crate::modules::game_engine::ui::screens::{Entry, View};
use crate::modules::game_engine::ui::AtlasImage;

/// Texture id of the 1×1 white texture every filled rectangle samples.
pub(crate) const WHITE: u64 = 1;

/// Glyph atlases of one screen use ids from `serial * ATLAS_STRIDE` up.
const ATLAS_STRIDE: u64 = 1 << 16;

/// The texture id of a screen's glyph atlas.
pub(crate) fn atlas_texture(serial: u64, atlas: u32) -> u64 {
    serial * ATLAS_STRIDE + u64::from(atlas)
}

/// An atlas (white, alpha as coverage) as premultiplied RGBA.
pub(crate) fn premultiplied(atlas: &AtlasImage) -> Vec<u8> {
    let mut out = atlas.rgba.clone();
    for px in 0..out.len() / 4 {
        let at = px * 4;
        let a = u16::from(out[at + 3]);
        for c in &mut out[at..at + 3] {
            *c = ((u16::from(*c) * a + 127) / 255) as u8;
        }
    }
    out
}

/// The meshes that draw `frame`, scaled from UI units to the window.
///
/// Images are the ones owners sent over `game-ui/image`, uploaded as UI
/// textures; an image not uploaded yet is skipped.
pub(crate) fn meshes(
    frame: &Frame,
    entry: &Entry,
    images: &std::collections::BTreeMap<u32, (u32, u32)>,
    view: View,
    clip: (u32, u32),
) -> Vec<UiMesh> {
    let clip = (0, 0, clip.0, clip.1);
    let mut out: Vec<UiMesh> = Vec::new();
    for command in &frame.commands {
        let (texture, dst, uv, color) = match *command {
            DrawCommand::Rect { rect, color } => (WHITE, rect, [0.0, 0.0, 1.0, 1.0], color),
            DrawCommand::Sprite {
                source: SpriteSource::Atlas(atlas),
                src,
                dst,
                tint,
            } => {
                let Some(&(w, h)) = entry.atlases.get(&atlas) else {
                    continue;
                };
                let (w, h) = (w as f32, h as f32);
                let uv = [
                    src.x as f32 / w,
                    src.y as f32 / h,
                    (src.x as f32 + src.w as f32) / w,
                    (src.y as f32 + src.h as f32) / h,
                ];
                (atlas_texture(entry.serial, atlas), dst, uv, tint)
            }
            DrawCommand::Sprite {
                source: SpriteSource::Sprite(index),
                src,
                dst,
                tint,
            } => {
                let Some(&(w, h)) = images.get(&index) else {
                    continue;
                };
                let (w, h) = (w as f32, h as f32);
                let uv = [
                    src.x as f32 / w,
                    src.y as f32 / h,
                    (src.x as f32 + src.w as f32) / w,
                    (src.y as f32 + src.h as f32) / h,
                ];
                (
                    crate::modules::game_engine::ui::images::image_texture(index),
                    dst,
                    uv,
                    tint,
                )
            }
        };
        // Consecutive quads on one texture share a mesh.
        if out.last().map(|m| m.texture) != Some(texture) {
            out.push(UiMesh {
                vertices: Vec::new(),
                indices: Vec::new(),
                texture,
                clip,
            });
        }
        let mesh = out.last_mut().expect("pushed above");
        push_quad(mesh, dst, uv, color, view.scale);
    }
    out
}

fn push_quad(mesh: &mut UiMesh, dst: Rect, uv: [f32; 4], color: Color, scale: f32) {
    let a = u16::from(color[3]);
    let mul = |c: u8| ((u16::from(c) * a + 127) / 255) as u8;
    let (r, g, b) = (mul(color[0]), mul(color[1]), mul(color[2]));
    let x0 = dst.x as f32 * scale;
    let y0 = dst.y as f32 * scale;
    let x1 = (dst.x as f32 + dst.w as f32) * scale;
    let y1 = (dst.y as f32 + dst.h as f32) * scale;
    let base = mesh.vertices.len() as u32;
    for (x, y, u, v) in [
        (x0, y0, uv[0], uv[1]),
        (x1, y0, uv[2], uv[1]),
        (x1, y1, uv[2], uv[3]),
        (x0, y1, uv[0], uv[3]),
    ] {
        mesh.vertices.push(UiVertex {
            x,
            y,
            u,
            v,
            r,
            g,
            b,
            a: color[3],
        });
    }
    mesh.indices
        .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
}

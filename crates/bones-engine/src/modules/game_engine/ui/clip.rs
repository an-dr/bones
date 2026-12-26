//! Cutting draws to the viewport of a scroll container or a widget.

use crate::modules::game_engine::ui::paint::{DrawCommand, Rect};

/// The part of `command` inside `area`, if any. An image keeps its scale.
pub(crate) fn clip(command: DrawCommand, area: Rect) -> Option<DrawCommand> {
    match command {
        DrawCommand::Rect { rect, color } => rect
            .intersect(area)
            .map(|rect| DrawCommand::Rect { rect, color }),
        DrawCommand::Sprite {
            source,
            src,
            dst,
            tint,
        } => {
            let visible = dst.intersect(area)?;
            // A length along `dst`, in source pixels.
            let along = |length: i32, of_src: u32, of_dst: u32| {
                (i64::from(length) * i64::from(of_src) / i64::from(of_dst.max(1))) as i32
            };
            let cut = Rect::new(
                src.x + along(visible.x - dst.x, src.w, dst.w),
                src.y + along(visible.y - dst.y, src.h, dst.h),
                along(visible.w as i32, src.w, dst.w).max(1) as u32,
                along(visible.h as i32, src.h, dst.h).max(1) as u32,
            );
            Some(DrawCommand::Sprite {
                source,
                src: cut,
                dst: visible,
                tint,
            })
        }
    }
}

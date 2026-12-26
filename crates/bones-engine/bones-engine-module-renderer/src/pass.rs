use bones_engine_messages::gfx::SetView;

/// One drawing of the scene: what is drawn through which camera, and where.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Pass {
    /// World position of the top left corner, and the zoom.
    pub camera: (f32, f32, f32),
    /// The rectangle drawn into, in logical coordinates; the whole window
    /// when absent.
    pub rect: Option<(u32, u32, u32, u32)>,
    /// Whether the rectangle is cleared first, covering the views below.
    pub clear: bool,
}

/// The main camera's pass, then each other view's.
pub(crate) fn passes<'a>(
    camera: (f32, f32, f32),
    views: impl IntoIterator<Item = &'a SetView>,
) -> Vec<Pass> {
    let mut passes = vec![Pass {
        camera,
        rect: None,
        clear: false,
    }];
    for view in views {
        let rect = Some((view.x, view.y, view.w, view.h));
        if view.view == 0 {
            passes[0].rect = rect;
        } else {
            passes.push(Pass {
                camera: (view.camera_x, view.camera_y, view.zoom),
                rect,
                clear: true,
            });
        }
    }
    passes
}

#[cfg(test)]
mod tests;

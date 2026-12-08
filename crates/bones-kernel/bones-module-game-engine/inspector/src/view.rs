//! Where the cursor points in the world.

/// What turns a window point into a world point.
#[derive(Debug, Clone, Copy)]
pub(crate) struct View {
    /// The renderer's logical canvas.
    pub canvas: (u32, u32),
    /// The window it is letterboxed into.
    pub window: (u32, u32),
    /// The main view's top left corner on the canvas.
    pub origin: (f32, f32),
    /// The world point at that corner, and the zoom.
    pub camera: (f32, f32, f32),
}

impl Default for View {
    fn default() -> Self {
        Self {
            canvas: (800, 600),
            window: (800, 600),
            origin: (0.0, 0.0),
            camera: (0.0, 0.0, 1.0),
        }
    }
}

impl View {
    pub fn world(&self, (x, y): (f32, f32)) -> (f32, f32) {
        let (cw, ch) = (self.canvas.0.max(1) as f32, self.canvas.1.max(1) as f32);
        let (ww, wh) = (self.window.0.max(1) as f32, self.window.1.max(1) as f32);
        let scale = (ww / cw).min(wh / ch);
        let logical = (
            (x - (ww - cw * scale) / 2.0) / scale,
            (y - (wh - ch * scale) / 2.0) / scale,
        );
        let (camera_x, camera_y, zoom) = self.camera;
        let zoom = if zoom > 0.0 { zoom } else { 1.0 };
        (
            (logical.0 - self.origin.0) / zoom + camera_x,
            (logical.1 - self.origin.1) / zoom + camera_y,
        )
    }
}

#[cfg(test)]
mod tests;

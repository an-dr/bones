/// How logical coordinates land on the window.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Screen {
    /// The letterboxed scale of the scene.
    pub scale: f32,
    pub offset: (f32, f32),
    /// The stretch of what is fixed to the window.
    pub stretch: (f32, f32),
}

impl Screen {
    /// Where a point of the logical scene is on the window.
    pub fn place(&self, x: f32, y: f32) -> (i32, i32) {
        (
            (x * self.scale + self.offset.0).round() as i32,
            (y * self.scale + self.offset.1).round() as i32,
        )
    }
}

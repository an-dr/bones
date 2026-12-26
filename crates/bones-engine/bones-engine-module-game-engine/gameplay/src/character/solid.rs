/// Something a character cannot pass through: a box, or the isosceles
/// triangle inscribed in one, apex up.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Solid {
    pub centre: (f32, f32),
    pub half: (f32, f32),
    pub triangle: bool,
}

impl Solid {
    /// The steepness of a triangle's sides, in degrees from level.
    pub fn slope(&self) -> f32 {
        (2.0 * self.half.1).atan2(self.half.0).to_degrees()
    }

    pub fn top(&self) -> f32 {
        self.centre.1 - self.half.1
    }

    pub fn bottom(&self) -> f32 {
        self.centre.1 + self.half.1
    }

    /// The height of a triangle's surface at `x`, within its width.
    pub fn surface(&self, x: f32) -> Option<f32> {
        let across = (x - self.centre.0).abs();
        (self.half.0 > 0.0 && across <= self.half.0)
            .then(|| self.top() + 2.0 * self.half.1 * across / self.half.0)
    }

    /// Whether the box at `at` with `half` extents overlaps this one's box.
    pub fn overlaps(&self, at: (f32, f32), half: (f32, f32)) -> bool {
        // Touching is not overlapping, so a resting body slides freely.
        const SKIN: f32 = 0.01;
        (at.0 - self.centre.0).abs() < half.0 + self.half.0 - SKIN
            && (at.1 - self.centre.1).abs() < half.1 + self.half.1 - SKIN
    }
}

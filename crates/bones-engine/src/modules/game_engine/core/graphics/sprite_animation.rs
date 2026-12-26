use bones_engine_messages::game_core::SpritePresentation;

/// Frame-index-from-elapsed-time presentation over a sprite sheet
/// (ADR-019: built directly, no crate warranted).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpriteAnimation {
    /// The loaded sprite that holds the sheet.
    pub sprite_id: u32,
    /// Width of a frame in the sheet.
    pub frame_w: u32,
    /// Height of a frame in the sheet.
    pub frame_h: u32,
    /// How many frames it has.
    pub frame_count: u32,
    /// Seconds each frame is shown.
    pub frame_duration: f32,
    /// Frames in a row of the sheet before the next row.
    pub frames_per_row: u32,
    /// Width it is drawn at, in world pixels.
    pub draw_w: u32,
    /// Height it is drawn at.
    pub draw_h: u32,
    /// Whether it starts again after its last frame.
    pub looping: bool,
    /// Whether it plays while its entity stands still.
    pub advance_while_stopped: bool,
    /// Mirrored left to right.
    pub flip_h: bool,
    /// Mirrored top to bottom.
    pub flip_v: bool,
    /// Where the animation's first frame starts in the sheet.
    pub origin: (u32, u32),
    /// The frame point that sits on the entity; `None` is the frame centre.
    pub pivot: Option<(f32, f32)>,
    elapsed: f32,
}

impl SpriteAnimation {
    /// A looping animation in one row, drawn at its own size.
    pub fn new(
        sprite_id: u32,
        frame_w: u32,
        frame_h: u32,
        frame_count: u32,
        frame_duration: f32,
    ) -> Self {
        Self {
            sprite_id,
            frame_w,
            frame_h,
            frame_count,
            frame_duration,
            frames_per_row: frame_count.max(1),
            draw_w: frame_w,
            draw_h: frame_h,
            looping: true,
            advance_while_stopped: false,
            flip_h: false,
            flip_v: false,
            origin: (0, 0),
            pivot: None,
            elapsed: 0.0,
        }
    }

    /// The animation a `game-core` message describes.
    pub fn from_presentation(presentation: SpritePresentation) -> Self {
        let sprite = presentation.sprite;
        Self {
            sprite_id: sprite.sprite_id,
            frame_w: sprite.frame_w,
            frame_h: sprite.frame_h,
            frame_count: sprite.frame_count,
            frame_duration: sprite.frame_duration,
            frames_per_row: if presentation.frames_per_row == 0 {
                sprite.frame_count.max(1)
            } else {
                presentation.frames_per_row
            },
            draw_w: presentation.draw_w,
            draw_h: presentation.draw_h,
            looping: presentation.looping,
            advance_while_stopped: presentation.advance_while_stopped,
            flip_h: presentation.flip_h,
            flip_v: presentation.flip_v,
            origin: (0, 0),
            pivot: None,
            elapsed: 0.0,
        }
    }

    /// Advances playback by `dt` seconds. A `frame_count` of `0` or `1`, or
    /// a non-positive `frame_duration`, never advances (a static sprite).
    pub fn advance(&mut self, dt: f32) {
        if self.frame_count <= 1 || self.frame_duration <= 0.0 {
            return;
        }
        let loop_duration = self.frame_duration * self.frame_count as f32;
        self.elapsed = if self.looping {
            (self.elapsed + dt) % loop_duration
        } else {
            (self.elapsed + dt).min(loop_duration)
        };
    }

    /// The frame currently showing, derived from elapsed time rather than
    /// stored directly — reconstructible at any point, never drifts.
    pub fn current_frame(&self) -> u32 {
        if self.frame_count <= 1 || self.frame_duration <= 0.0 {
            return 0;
        }
        ((self.elapsed / self.frame_duration) as u32).min(self.frame_count - 1)
    }

    /// The source-rectangle x offset for `current_frame`, in sprite-sheet
    /// pixels.
    pub fn current_src_x(&self) -> i32 {
        (self.origin.0 + self.current_frame() % self.frames_per_row * self.frame_w) as i32
    }

    /// The source-rectangle y offset for the current grid frame.
    pub fn current_src_y(&self) -> i32 {
        (self.origin.1 + self.current_frame() / self.frames_per_row * self.frame_h) as i32
    }

    /// Where the drawn frame's top-left corner goes for an entity at `(x, y)`:
    /// the pivot, scaled from frame to draw size and mirrored with the frame,
    /// lands on the entity.
    pub fn draw_origin(&self, x: f32, y: f32) -> (f32, f32) {
        let scale_x = self.draw_w as f32 / self.frame_w.max(1) as f32;
        let scale_y = self.draw_h as f32 / self.frame_h.max(1) as f32;
        let (pivot_x, pivot_y) = match self.pivot {
            Some((px, py)) => {
                let px = if self.flip_h {
                    self.frame_w as f32 - px
                } else {
                    px
                };
                let py = if self.flip_v {
                    self.frame_h as f32 - py
                } else {
                    py
                };
                (px * scale_x, py * scale_y)
            }
            None => (self.draw_w as f32 / 2.0, self.draw_h as f32 / 2.0),
        };
        (x - pivot_x, y - pivot_y)
    }

    /// Whether an animation that plays once has shown its last frame in full;
    /// always `false` with a single frame.
    pub fn is_finished(&self) -> bool {
        !self.looping
            && self.frame_count > 1
            && self.frame_duration > 0.0
            && self.elapsed >= self.frame_duration * self.frame_count as f32
    }
}

#[cfg(test)]
mod tests;

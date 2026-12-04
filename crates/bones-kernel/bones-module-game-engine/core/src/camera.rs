use bones_messages::gfx::SetCamera;
use glam::Vec2;

/// Camera-follow configuration and its eased runtime position.
pub(crate) struct Camera {
    follow_entity_id: Option<u32>,
    viewport: Vec2,
    zoom: f32,
    position: Vec2,
    responsiveness: f32,
    target_available: bool,
    shake: Shake,
}

/// A camera shake in progress: an offset that eases out over `duration`.
#[derive(Default)]
struct Shake {
    amplitude: f32,
    duration: f32,
    elapsed: f32,
}

impl Shake {
    fn strength(&self) -> f32 {
        if self.duration <= 0.0 || self.elapsed >= self.duration {
            return 0.0;
        }
        self.amplitude * (1.0 - self.elapsed / self.duration)
    }

    /// A deterministic wobble, so a replayed session shakes the same way.
    fn offset(&self) -> Vec2 {
        let strength = self.strength();
        Vec2::new(
            (self.elapsed * 53.0).sin() * strength,
            (self.elapsed * 47.0).cos() * strength,
        )
    }
}

impl Camera {
    pub(crate) fn new() -> Self {
        Self {
            follow_entity_id: None,
            viewport: Vec2::ZERO,
            zoom: 1.0,
            position: Vec2::ZERO,
            responsiveness: 0.0,
            target_available: false,
            shake: Shake::default(),
        }
    }

    pub(crate) fn set_follow(
        &mut self,
        entity_id: u32,
        viewport_w: f32,
        viewport_h: f32,
        zoom: f32,
    ) {
        self.follow_entity_id = Some(entity_id);
        self.viewport = Vec2::new(viewport_w, viewport_h);
        self.zoom = zoom;
    }

    /// Ignores a zoom that is not above 0.
    pub(crate) fn set_zoom(&mut self, zoom: f32) {
        if zoom.is_finite() && zoom > 0.0 {
            self.zoom = zoom;
        }
    }

    pub(crate) fn set_responsiveness(&mut self, responsiveness: f32) {
        self.responsiveness = responsiveness.max(0.0);
    }

    /// Starts a shake unless a stronger one is already running.
    pub(crate) fn shake(&mut self, amplitude: f32, duration: f32) {
        if !(amplitude.is_finite() && duration.is_finite()) || amplitude <= 0.0 || duration <= 0.0 {
            return;
        }
        if amplitude >= self.shake.strength() {
            self.shake = Shake {
                amplitude,
                duration,
                elapsed: 0.0,
            };
        }
    }

    pub(crate) fn get_followed_entity_id(&self) -> Option<u32> {
        self.follow_entity_id
    }

    /// Advances toward `target_center`, then clamps to the loaded level.
    pub(crate) fn advance(
        &mut self,
        target_center: Option<Vec2>,
        level_size_px: Option<(f32, f32)>,
        dt: f32,
    ) {
        self.shake.elapsed += dt;
        let Some(target_center) = target_center else {
            self.position = Vec2::ZERO;
            self.target_available = false;
            return;
        };

        self.target_available = true;
        let effective_viewport = self.viewport / self.zoom;
        let target = target_center - effective_viewport / 2.0;
        let factor = (self.responsiveness * dt).clamp(0.0, 1.0);
        self.position = if self.responsiveness == 0.0 {
            target
        } else {
            self.position + (target - self.position) * factor
        };
        if let Some((level_w, level_h)) = level_size_px {
            let maximum = (Vec2::new(level_w, level_h) - effective_viewport).max(Vec2::ZERO);
            self.position = self.position.clamp(Vec2::ZERO, maximum);
        }
    }

    pub(crate) fn build_gfx_command(&self) -> SetCamera {
        let shake = self.shake.offset();
        if self.follow_entity_id.is_none() || !self.target_available {
            return SetCamera {
                x: shake.x,
                y: shake.y,
                zoom: 1.0,
            };
        }
        SetCamera {
            x: self.position.x + shake.x,
            y: self.position.y + shake.y,
            zoom: self.zoom,
        }
    }
}

#[cfg(test)]
mod shake_tests {
    use super::*;

    #[test]
    fn a_shake_offsets_the_camera_then_settles() {
        let mut camera = Camera::new();
        camera.shake(4.0, 0.5);
        camera.advance(None, None, 0.1);
        let during = camera.build_gfx_command();
        assert!(during.x != 0.0 || during.y != 0.0);
        assert!(during.x.abs() <= 4.0 && during.y.abs() <= 4.0);
        camera.advance(None, None, 1.0);
        let after = camera.build_gfx_command();
        assert_eq!((after.x, after.y), (0.0, 0.0));
    }

    #[test]
    fn a_weaker_shake_does_not_cut_a_stronger_one_short() {
        let mut camera = Camera::new();
        camera.shake(8.0, 1.0);
        camera.shake(1.0, 0.1);
        assert_eq!(camera.shake.amplitude, 8.0);
    }
}

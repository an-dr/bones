use bones_engine_messages::gfx::SetCamera;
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
    /// What it may show, as opposite corners; the map when absent.
    bounds: Option<(Vec2, Vec2)>,
    look_ahead: f32,
    /// How far ahead of the target it looks now.
    lead: Vec2,
    last_target: Option<Vec2>,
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
            bounds: None,
            look_ahead: 0.0,
            lead: Vec2::ZERO,
            last_target: None,
        }
    }

    /// Confines the view to a rectangle; an empty one lifts the limit.
    pub(crate) fn set_bounds(&mut self, min: Vec2, max: Vec2) {
        let usable = min.is_finite() && max.is_finite() && max.x > min.x && max.y > min.y;
        self.bounds = usable.then_some((min, max));
    }

    pub(crate) fn bounds(&self) -> Option<(Vec2, Vec2)> {
        self.bounds
    }

    pub(crate) fn set_look_ahead(&mut self, distance: f32) {
        self.look_ahead = if distance.is_finite() {
            distance.max(0.0)
        } else {
            0.0
        };
    }

    /// The world point in the middle of the view, while following.
    pub(crate) fn centre(&self) -> Option<Vec2> {
        self.target_available
            .then(|| self.position + self.viewport / self.zoom / 2.0)
    }

    /// The world position of the view's top left corner, and its zoom.
    pub(crate) fn view(&self) -> (Vec2, f32) {
        (self.position, self.zoom)
    }

    /// Turns the lead toward where the target moves, and holds it there
    /// while the target stands.
    fn look(&mut self, target: Vec2, dt: f32) -> Vec2 {
        const TURN: f32 = 3.0;
        let moved = self.last_target.map_or(Vec2::ZERO, |last| target - last);
        self.last_target = Some(target);
        if self.look_ahead == 0.0 {
            self.lead = Vec2::ZERO;
        } else if moved.length() > 0.05 {
            let wanted = moved.normalize() * self.look_ahead;
            self.lead += (wanted - self.lead) * (TURN * dt).clamp(0.0, 1.0);
        }
        target + self.lead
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
            self.last_target = None;
            return;
        };

        self.target_available = true;
        let effective_viewport = self.viewport / self.zoom;
        let target = self.look(target_center, dt) - effective_viewport / 2.0;
        let factor = (self.responsiveness * dt).clamp(0.0, 1.0);
        self.position = if self.responsiveness == 0.0 {
            target
        } else {
            self.position + (target - self.position) * factor
        };
        if let Some((min, max)) = self.bounds {
            // A rectangle smaller than the view sits in its middle.
            let room = max - min - effective_viewport;
            let low = min + room.min(Vec2::ZERO) / 2.0;
            self.position = self.position.clamp(low, low + room.max(Vec2::ZERO));
        } else if let Some((level_w, level_h)) = level_size_px {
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

#[cfg(test)]
mod follow_tests;

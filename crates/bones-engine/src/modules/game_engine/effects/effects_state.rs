//! The fade and the particles in flight.

use bones_engine_messages::game_effects::{Fade, Particles};

/// One rectangle to draw this frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    /// Top-left corner.
    pub x: f32,
    /// Top-left corner.
    pub y: f32,
    /// Width.
    pub w: f32,
    /// Height.
    pub h: f32,
    /// Straight RGBA.
    pub color: (u8, u8, u8, u8),
    /// Screen space (the fade) rather than world space (particles).
    pub screen: bool,
}

#[derive(Debug, Clone, Copy)]
struct Particle {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    age: f32,
    life: f32,
    size: f32,
    color: (u8, u8, u8, u8),
}

#[derive(Debug, Clone, Copy, Default)]
struct FadeState {
    color: (u8, u8, u8),
    from: f32,
    to: f32,
    duration: f32,
    elapsed: f32,
}

impl FadeState {
    fn alpha(&self) -> f32 {
        if self.duration <= 0.0 || self.elapsed >= self.duration {
            return self.to;
        }
        self.from + (self.to - self.from) * self.elapsed / self.duration
    }
}

/// Most particles in flight at once; a burst past it drops the oldest.
pub const MAX_PARTICLES: usize = 512;

/// The fade and the particles in flight.
#[derive(Debug, Default)]
pub struct EffectsState {
    fade: FadeState,
    particles: Vec<Particle>,
}

impl EffectsState {
    pub(crate) fn particles_alive(&self) -> bool {
        !self.particles.is_empty()
    }

    pub(crate) fn fade_active(&self) -> bool {
        self.fade.elapsed < self.fade.duration || self.fade.to > 0.0
    }
    /// Starts a fade from the current opacity.
    pub fn fade(&mut self, fade: &Fade) {
        let duration = if fade.duration.is_finite() {
            fade.duration.max(0.0)
        } else {
            0.0
        };
        self.fade = FadeState {
            color: (fade.r, fade.g, fade.b),
            from: self.fade.alpha(),
            to: fade.a as f32,
            duration,
            elapsed: 0.0,
        };
    }

    /// Adds a burst, evenly spread around the start point.
    pub fn burst(&mut self, burst: &Particles) {
        let numbers = [burst.x, burst.y, burst.speed, burst.life, burst.size];
        if numbers.iter().any(|n| !n.is_finite()) || burst.life <= 0.0 {
            return;
        }
        let count = burst.count.max(1) as usize;
        for index in 0..count {
            // Evenly around the circle, each a little faster or slower, so
            // the burst reads as a puff rather than a ring.
            let angle = std::f32::consts::TAU * index as f32 / count as f32;
            let speed = burst.speed * (0.6 + 0.4 * ((index * 7 % 5) as f32 / 4.0));
            self.particles.push(Particle {
                x: burst.x,
                y: burst.y,
                vx: angle.cos() * speed,
                vy: angle.sin() * speed,
                age: 0.0,
                life: burst.life,
                size: burst.size.max(1.0),
                color: (burst.r, burst.g, burst.b, burst.a),
            });
        }
        let excess = self.particles.len().saturating_sub(MAX_PARTICLES);
        self.particles.drain(..excess);
    }

    /// Advances everything by `dt` seconds.
    pub fn tick(&mut self, dt: f32) {
        self.fade.elapsed += dt;
        for particle in &mut self.particles {
            particle.age += dt;
            particle.x += particle.vx * dt;
            particle.y += particle.vy * dt;
        }
        self.particles
            .retain(|particle| particle.age < particle.life);
    }

    /// What to draw now: the particles, then the fade above them.
    pub fn rects(&self) -> Vec<Rect> {
        let mut rects: Vec<Rect> = self
            .particles
            .iter()
            .map(|particle| {
                let fade = 1.0 - particle.age / particle.life;
                let (r, g, b, a) = particle.color;
                Rect {
                    x: particle.x - particle.size / 2.0,
                    y: particle.y - particle.size / 2.0,
                    w: particle.size,
                    h: particle.size,
                    color: (r, g, b, (a as f32 * fade) as u8),
                    screen: false,
                }
            })
            .collect();
        let alpha = self.fade.alpha().round().clamp(0.0, 255.0) as u8;
        if alpha > 0 {
            let (r, g, b) = self.fade.color;
            rects.push(Rect {
                x: 0.0,
                y: 0.0,
                w: f32::MAX,
                h: f32::MAX,
                color: (r, g, b, alpha),
                screen: true,
            });
        }
        rects
    }
}

#[cfg(test)]
mod tests;

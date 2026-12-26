use crate::modules::game_engine::core::camera::Camera;

/// A second camera and the part of the screen it draws.
pub(crate) struct View {
    pub camera: Camera,
    /// Left, top, width, height.
    pub rect: [u32; 4],
}

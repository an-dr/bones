/// Splits egui's own texture-id namespace into one `u64` key: `Managed` and
/// `User` ids each start at 0, so they'd otherwise collide.
pub(crate) fn compute_texture_key(id: egui::TextureId) -> u64 {
    match id {
        egui::TextureId::Managed(n) => n << 1,
        egui::TextureId::User(n) => (n << 1) | 1,
    }
}

/// `Color32` is premultiplied-alpha (epaint's own convention, for mesh
/// vertex colours and image pixels alike), and so is the `draw-target`
/// contract: the bytes pass through unchanged, and the renderer blends them
/// premultiplied. Converting to straight alpha instead turned egui's
/// transparent edge feathering into transparent black, which darkened the
/// rounded corners of every shape.
pub(crate) fn color_image_to_premultiplied_rgba(image: &egui::ColorImage) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(image.pixels.len() * 4);
    for pixel in &image.pixels {
        bytes.extend_from_slice(&pixel.to_array());
    }
    bytes
}

#[cfg(test)]
mod tests;

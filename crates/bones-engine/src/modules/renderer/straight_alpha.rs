//! Straight alpha for ui meshes, for a renderer that cannot blend
//! premultiplied triangles. A colour that only adds light (more colour than
//! alpha) has no straight form and is clamped.

use std::borrow::Cow;

/// Premultiplied RGBA pixels as straight ones.
pub(crate) fn pixels(premultiplied: &[u8]) -> Cow<'_, [u8]> {
    let mut pixels = premultiplied.to_vec();
    for pixel in pixels.as_chunks_mut::<4>().0 {
        unmultiply(pixel);
    }
    Cow::Owned(pixels)
}

/// Premultiplied vertex colours as straight ones. A transparent vertex takes
/// the colour of a visible one in its triangle: it has none of its own, and
/// fading towards black would darken every smoothed edge.
pub(crate) fn vertices(colors: &mut [[u8; 4]], indices: &[u32]) {
    for color in colors.iter_mut() {
        unmultiply(color);
    }
    for triangle in indices.as_chunks::<3>().0 {
        let corners = triangle.map(|at| at as usize);
        let visible = corners.iter().map(|&at| colors[at]).find(|c| c[3] > 0);
        let Some([r, g, b, _]) = visible else {
            continue;
        };
        for at in corners {
            if colors[at] == [0; 4] {
                colors[at] = [r, g, b, 0];
            }
        }
    }
}

fn unmultiply(color: &mut [u8; 4]) {
    let alpha = color[3] as u32;
    for channel in &mut color[..3] {
        *channel = match alpha {
            0 => 0,
            _ => ((*channel as u32 * 255 + alpha / 2) / alpha).min(255) as u8,
        };
    }
}

#[cfg(test)]
mod tests;

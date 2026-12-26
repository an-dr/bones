//! Images owners send over `game-ui/image`: decoded once, uploaded as UI
//! textures, and registered with every screen of their owner.

use std::collections::BTreeMap;

use crate::modules::game_engine::ui::ImageInfo;

/// Image textures use ids from here up, clear of the glyph atlases.
const IMAGE_BASE: u64 = 1 << 60;

/// The texture id of image `index`.
pub(crate) fn image_texture(index: u32) -> u64 {
    IMAGE_BASE + u64::from(index)
}

/// A decoded image, premultiplied, ready to upload.
pub(crate) struct Upload {
    pub texture: u64,
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// Every owner's images.
#[derive(Default)]
pub(crate) struct Images {
    /// By owner and name.
    by_name: BTreeMap<(String, String), ImageInfo>,
    /// Sizes by index, for texture coordinates.
    pub sizes: BTreeMap<u32, (u32, u32)>,
    next: u32,
    pending: Vec<Upload>,
}

impl Images {
    /// Decodes and stores an image; returns its info for the owner's screens.
    pub fn add(&mut self, owner: &str, name: &str, png_bytes: &[u8]) -> Result<ImageInfo, String> {
        let (width, height, rgba) = decode(png_bytes)?;
        let key = (owner.to_owned(), name.to_owned());
        let index = match self.by_name.get(&key) {
            Some(info) => info.sprite,
            None => {
                self.next += 1;
                self.next
            }
        };
        let info = ImageInfo {
            sprite: index,
            width,
            height,
        };
        self.by_name.insert(key, info);
        self.sizes.insert(index, (width, height));
        self.pending.push(Upload {
            texture: image_texture(index),
            width,
            height,
            rgba,
        });
        Ok(info)
    }

    /// The owner's images, to register with a new screen.
    pub fn of<'a>(&'a self, owner: &'a str) -> impl Iterator<Item = (&'a str, ImageInfo)> + 'a {
        self.by_name
            .iter()
            .filter(move |((o, _), _)| o == owner)
            .map(|((_, name), info)| (name.as_str(), *info))
    }

    /// Forgets an owner's images; returns their textures to free.
    pub fn drop_owner(&mut self, owner: &str) -> Vec<u64> {
        let gone: Vec<_> = self
            .by_name
            .keys()
            .filter(|(o, _)| o == owner)
            .cloned()
            .collect();
        gone.into_iter()
            .filter_map(|key| self.by_name.remove(&key))
            .map(|info| {
                self.sizes.remove(&info.sprite);
                image_texture(info.sprite)
            })
            .collect()
    }

    /// Images decoded since the last call, to upload.
    pub fn take_uploads(&mut self) -> Vec<Upload> {
        std::mem::take(&mut self.pending)
    }
}

/// A PNG as premultiplied RGBA.
fn decode(png_bytes: &[u8]) -> Result<(u32, u32, Vec<u8>), String> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(png_bytes));
    decoder.set_transformations(
        png::Transformations::normalize_to_color8() | png::Transformations::ALPHA,
    );
    let mut reader = decoder.read_info().map_err(|e| e.to_string())?;
    let size = reader.output_buffer_size().ok_or("image too large")?;
    let mut buffer = vec![0; size];
    let info = reader.next_frame(&mut buffer).map_err(|e| e.to_string())?;
    let mut rgba = match info.color_type {
        png::ColorType::Rgba => buffer[..info.buffer_size()].to_vec(),
        png::ColorType::GrayscaleAlpha => buffer[..info.buffer_size()]
            .as_chunks::<2>()
            .0
            .iter()
            .flat_map(|&[gray, alpha]| [gray, gray, gray, alpha])
            .collect(),
        other => return Err(format!("unexpected colour type {other:?}")),
    };
    for pixel in rgba.as_chunks_mut::<4>().0 {
        let a = u16::from(pixel[3]);
        for c in &mut pixel[..3] {
            *c = ((u16::from(*c) * a + 127) / 255) as u8;
        }
    }
    Ok((info.width, info.height, rgba))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 2×1 PNG: one opaque red pixel, one half-transparent white one.
    fn png() -> Vec<u8> {
        let mut out = Vec::new();
        let mut encoder = png::Encoder::new(&mut out, 2, 1);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().unwrap();
        writer
            .write_image_data(&[255, 0, 0, 255, 255, 255, 255, 128])
            .unwrap();
        writer.finish().unwrap();
        out
    }

    #[test]
    fn an_image_decodes_premultiplied_and_keeps_its_index_when_replaced() {
        let mut images = Images::default();
        let info = images.add("hud", "coin", &png()).unwrap();
        assert_eq!((info.width, info.height), (2, 1));
        let upload = images.take_uploads().remove(0);
        assert_eq!(upload.rgba, vec![255, 0, 0, 255, 128, 128, 128, 128]);
        assert_eq!(
            images.add("hud", "coin", &png()).unwrap().sprite,
            info.sprite
        );
        assert_eq!(images.of("hud").count(), 1);
        assert_eq!(images.of("menu").count(), 0);
        assert_eq!(images.drop_owner("hud"), vec![image_texture(info.sprite)]);
        assert!(images.sizes.is_empty());
    }

    #[test]
    fn a_bad_png_is_refused() {
        assert!(Images::default().add("hud", "x", b"nope").is_err());
    }
}

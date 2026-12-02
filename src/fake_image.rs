use crate::ProcessingError;
use sha2::{Digest, Sha256};

/// Deterministic mock images used while fake mode is on.
///
/// Without a seed the image is white. With a seed the background is the first
/// three bytes of `sha256(seed)` and eight contrast pixels are placed from the
/// following hex pairs. The placement matches `FakeImageFactory::fill`.
pub struct FakeImageFactory;

impl FakeImageFactory {
    pub fn render(
        width: u32,
        height: u32,
        seed: Option<&str>,
    ) -> Result<image::RgbImage, ProcessingError> {
        let width = width.max(1);
        let height = height.max(1);

        let Some(seed) = seed else {
            return Ok(image::RgbImage::from_pixel(
                width,
                height,
                image::Rgb([255, 255, 255]),
            ));
        };

        let hash = hex::encode(Sha256::digest(seed.as_bytes()));
        let red = hex_byte(&hash, 0);
        let green = hex_byte(&hash, 2);
        let blue = hex_byte(&hash, 4);

        let mut image = image::RgbImage::from_pixel(width, height, image::Rgb([red, green, blue]));
        let contrast = image::Rgb([255 - red, 255 - green, 255 - blue]);

        for index in 0..8 {
            let x = u32::from(hex_byte(&hash, index * 2)) % width;
            let y = u32::from(hex_byte(&hash, index * 2 + 1)) % height;
            image.put_pixel(x, y, contrast);
        }

        Ok(image)
    }

    pub fn write(
        path: &std::path::Path,
        width: u32,
        height: u32,
        seed: Option<&str>,
        format: FakeFormat,
    ) -> Result<(), ProcessingError> {
        let image = Self::render(width, height, seed)?;
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent).map_err(|error| {
                    ProcessingError::new(format!("Failed to create mock image: {error}"))
                })?;
            }
        }
        image
            .save_with_format(path, format.into())
            .map_err(|error| ProcessingError::new(format!("Failed to create mock image: {error}")))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FakeFormat {
    Png,
    Bmp,
}

impl From<FakeFormat> for image::ImageFormat {
    fn from(format: FakeFormat) -> Self {
        match format {
            FakeFormat::Png => image::ImageFormat::Png,
            FakeFormat::Bmp => image::ImageFormat::Bmp,
        }
    }
}

fn hex_byte(hash: &str, start: usize) -> u8 {
    u8::from_str_radix(&hash[start..start + 2], 16).expect("sha256 hex is valid hexadecimal")
}

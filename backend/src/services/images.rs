use std::io::Cursor;

use axum::{body::Bytes, http::StatusCode};
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, Limits, imageops::FilterType};

use crate::errors::{AppError, Result};

pub const MAX_BYTES: usize = 5 * 1024 * 1024;
const MAX_PIXELS: u64 = 40_000_000;

/// (name, longest edge, WebP quality). `full` stays sharp enough for drawings and schematics.
pub const VARIANTS: [(&str, u32, f32); 3] = [("full", 2000, 90.0), ("card", 800, 82.0), ("thumb", 400, 78.0)];

pub struct Processed {
    pub width: i32,
    pub height: i32,
    pub variants: Vec<(&'static str, Bytes)>,
}

fn rejected(message: &str) -> AppError {
    AppError::new(StatusCode::UNPROCESSABLE_ENTITY, "invalid_image", message)
}

/// Decodes the upload completely, so the result depends on the bytes and never on a file name or
/// declared type. Re-encoding also drops EXIF data, including any GPS position.
pub fn process(bytes: &[u8]) -> Result<Processed> {
    if bytes.len() > MAX_BYTES {
        return Err(AppError::new(StatusCode::PAYLOAD_TOO_LARGE, "image_too_large", "Images can be up to 5 MB each."));
    }
    let format = image::guess_format(bytes).ok().filter(|f| matches!(f, ImageFormat::Jpeg | ImageFormat::Png | ImageFormat::WebP));
    let format = format.ok_or_else(|| rejected("Use a JPEG, PNG or WebP image."))?;
    let damaged = |_| rejected("This image is damaged or could not be read.");
    let reader = || ImageReader::with_format(Cursor::new(bytes), format);
    // Read the header first: a tiny file can claim enormous dimensions.
    let (w, h) = reader().into_dimensions().map_err(damaged)?;
    if u64::from(w) * u64::from(h) > MAX_PIXELS {
        return Err(rejected("This image is too large. Use one under 40 megapixels."));
    }
    if w < 200 || h < 150 {
        return Err(rejected("This image is too small. Use one at least 200 by 150 pixels."));
    }
    let mut decoder = reader().into_decoder().map_err(damaged)?;
    decoder.set_limits(Limits::default()).map_err(damaged)?;
    let orientation = decoder.orientation().map_err(damaged)?;
    let mut source = DynamicImage::from_decoder(decoder).map_err(damaged)?;
    source.apply_orientation(orientation);

    let mut size = (0, 0);
    let mut variants = Vec::with_capacity(VARIANTS.len());
    for (name, edge, quality) in VARIANTS {
        if source.width() > edge || source.height() > edge {
            // Each size is made from the previous one, which is much cheaper than from the original.
            source = source.resize(edge, edge, FilterType::CatmullRom);
        }
        if name == "full" {
            size = (source.width() as i32, source.height() as i32);
        }
        let rgba = source.to_rgba8();
        let encoded = webp::Encoder::from_rgba(&rgba, rgba.width(), rgba.height()).encode(quality);
        variants.push((name, Bytes::copy_from_slice(&encoded)));
    }
    Ok(Processed { width: size.0, height: size.1, variants })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(format: ImageFormat, w: u32, h: u32) -> Vec<u8> {
        let mut out = Cursor::new(Vec::new());
        DynamicImage::ImageRgb8(image::RgbImage::from_fn(w, h, |x, y| image::Rgb([x as u8, y as u8, 90])))
            .write_to(&mut out, format)
            .unwrap();
        out.into_inner()
    }

    #[test]
    fn converts_supported_formats() {
        for format in [ImageFormat::Jpeg, ImageFormat::Png, ImageFormat::WebP] {
            let out = process(&sample(format, 2400, 1200)).unwrap();
            assert_eq!((out.width, out.height), (2000, 1000));
            assert_eq!(out.variants.len(), 3);
            for (_, bytes) in out.variants {
                assert_eq!(image::guess_format(&bytes).unwrap(), ImageFormat::WebP);
            }
        }
    }

    #[test]
    fn rejects_disguised_damaged_and_oversized_files() {
        let code = |b: &[u8]| process(b).err().map(|e| e.code);
        assert_eq!(code(b"<svg onload=alert(1)>").as_deref(), Some("invalid_image"));
        assert_eq!(code(b"GIF89a.......").as_deref(), Some("invalid_image"));
        let png = sample(ImageFormat::Png, 600, 400);
        assert_eq!(code(&png[..png.len() / 3]).as_deref(), Some("invalid_image"));
        assert_eq!(code(&vec![0; MAX_BYTES + 1]).as_deref(), Some("image_too_large"));
        assert_eq!(code(&sample(ImageFormat::Png, 50, 50)).as_deref(), Some("invalid_image"));
    }
}

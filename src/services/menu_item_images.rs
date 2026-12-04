use image::{ImageFormat, ImageReader, Limits, imageops::FilterType};
use std::io::Cursor;
use uuid::Uuid;

pub const MAX_IMAGE_PIXELS: u64 = 20_000_000;

pub fn dimensions(bytes: &[u8]) -> image::ImageResult<(u32, u32)> {
    if oxideav_avif::probe(bytes) {
        let info = oxideav_avif::info(bytes).map_err(avif_error)?;
        return Ok((info.width, info.height));
    }

    ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()?
        .into_dimensions()
}

pub fn resize_to_webp(bytes: &[u8]) -> image::ImageResult<Vec<u8>> {
    let image = if oxideav_avif::probe(bytes) {
        let decoded = oxideav_avif::decode(bytes).map_err(avif_error)?;
        let pixels = image::RgbaImage::from_raw(decoded.width(), decoded.height(), decoded.to_rgba8())
            .ok_or_else(|| image::ImageError::IoError(std::io::Error::other("Invalid AVIF pixel dimensions.")))?;
        image::DynamicImage::ImageRgba8(pixels)
    } else {
        let mut reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format()?;
        let mut limits = Limits::default();
        limits.max_image_width = Some(20_000);
        limits.max_image_height = Some(20_000);
        limits.max_alloc = Some(256 * 1024 * 1024);
        reader.limits(limits);
        reader.decode()?
    };
    let resized = image.resize_to_fill(640, 640, FilterType::Lanczos3);
    let mut output = Cursor::new(Vec::new());
    resized.write_to(&mut output, ImageFormat::WebP)?;

    Ok(output.into_inner())
}

fn avif_error(error: oxideav_avif::Error) -> image::ImageError {
    image::ImageError::IoError(std::io::Error::other(error))
}

pub fn new_filename() -> String {
    format!("{}.webp", Uuid::new_v4())
}

pub fn storage_path(restaurant_slug: &str, filename: &str) -> String {
    format!("restaurants/{restaurant_slug}/menu-items/{filename}")
}

pub fn is_valid_filename(filename: &str) -> bool {
    filename
        .strip_suffix(".webp")
        .and_then(|uuid| Uuid::parse_str(uuid).ok())
        .is_some_and(|uuid| uuid.to_string() == filename.trim_end_matches(".webp"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::DynamicImage;

    #[test]
    fn image_uploads_are_center_cropped_to_square_webp() {
        let image = DynamicImage::ImageRgba8(image::RgbaImage::from_pixel(800, 400, image::Rgba([255, 0, 0, 255])));
        let mut source = Cursor::new(Vec::new());
        image.write_to(&mut source, ImageFormat::Png).unwrap();

        let processed = resize_to_webp(source.get_ref()).unwrap();
        let output = image::load_from_memory(&processed).unwrap();

        assert_eq!(output.width(), 640);
        assert_eq!(output.height(), 640);
    }

    #[test]
    fn avif_uploads_are_converted_to_square_webp() {
        let image = DynamicImage::ImageRgb8(image::RgbImage::from_pixel(800, 400, image::Rgb([255, 0, 0])));
        let mut source = Cursor::new(Vec::new());
        image.write_to(&mut source, ImageFormat::Avif).unwrap();

        let processed = resize_to_webp(source.get_ref()).unwrap();
        let output = image::load_from_memory(&processed).unwrap();

        assert_eq!(output.width(), 640);
        assert_eq!(output.height(), 640);
        assert_eq!(
            ImageReader::new(Cursor::new(&processed))
                .with_guessed_format()
                .unwrap()
                .format(),
            Some(ImageFormat::WebP)
        );
    }
}

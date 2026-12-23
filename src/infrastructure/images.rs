use anyhow::{Result, ensure};
use application::{Format, Raster, ports::ImageCodec};
use image::{
    DynamicImage, ImageBuffer, ImageDecoder, ImageFormat, ImageReader, Rgba, RgbaImage,
    codecs::jpeg::JpegEncoder,
};
use std::io::Cursor;

pub struct Images;

pub(crate) fn view(pixels: &Raster) -> ImageBuffer<Rgba<u8>, &[u8]> {
    ImageBuffer::from_raw(pixels.width(), pixels.height(), pixels.bytes()).unwrap()
}

fn decode(mut decoder: impl ImageDecoder) -> Result<RgbaImage> {
    let (w, h) = decoder.dimensions();
    ensure!(
        Raster::supports((w, h)),
        "上限は6,400万画素，長辺32,768ピクセルです"
    );
    let orientation = decoder.orientation()?;
    let mut image = DynamicImage::from_decoder(decoder)?;
    image.apply_orientation(orientation);
    Ok(image.into_rgba8())
}

impl ImageCodec for Images {
    fn decode(&self, encoded: &[u8]) -> application::Result<Raster> {
        let reader = ImageReader::new(Cursor::new(encoded)).with_guessed_format()?;
        let pixels = decode(reader.into_decoder()?)?;
        Raster::new(pixels.dimensions(), pixels.into_raw())
            .ok_or_else(|| "Invalid RGBA data".into())
    }

    fn encode(&self, image: &Raster, format: Format) -> application::Result<Vec<u8>> {
        let pixels = view(image);
        let mut writer = Cursor::new(Vec::new());
        match format {
            Format::Png => pixels.write_to(&mut writer, ImageFormat::Png)?,
            Format::Jpeg => {
                // Composite alpha onto white so invisible RGB cannot reappear in JPEG.
                let rgb = image::RgbImage::from_fn(pixels.width(), pixels.height(), |x, y| {
                    let [r, g, b, a] = pixels.get_pixel(x, y).0.map(u32::from);
                    image::Rgb([r, g, b].map(|v| ((v * a + 255 * (255 - a) + 127) / 255) as u8))
                });
                JpegEncoder::new_with_quality(&mut writer, 95).encode_image(&rgb)?;
            }
        }
        Ok(writer.into_inner())
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub struct Files;

#[cfg(not(target_arch = "wasm32"))]
impl application::ports::FileStore for Files {
    fn read(&self, path: &std::path::Path) -> application::Result<Vec<u8>> {
        Ok(std::fs::read(path)?)
    }

    fn write_copy(
        &self,
        source: Option<&std::path::Path>,
        path: &std::path::Path,
        bytes: &[u8],
    ) -> application::Result<()> {
        use anyhow::Context;
        use std::io::Write;
        use tempfile::NamedTempFile;

        if let Some(src) = source
            && path.exists()
            && src.canonicalize()? == path.canonicalize()?
        {
            return Err("元画像は上書きできません".into());
        }
        let mut tmp = NamedTempFile::new_in(path.parent().context("保存先が見つかりません")?)?;
        tmp.write_all(bytes)?;
        tmp.persist(path)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orientation_is_applied_before_detection_and_manual_edits() {
        use image::ImageEncoder;
        let pixels = image::RgbImage::from_fn(32, 16, |x, _| {
            if x < 16 {
                image::Rgb([255, 0, 0])
            } else {
                image::Rgb([0, 0, 255])
            }
        });
        let mut bytes = Vec::new();
        let mut jpeg = JpegEncoder::new(&mut bytes);
        // Little-endian TIFF header with just the EXIF orientation tag, 6 = 90° clockwise.
        jpeg.set_exif_metadata(vec![
            73, 73, 42, 0, 8, 0, 0, 0, 1, 0, 18, 1, 3, 0, 1, 0, 0, 0, 6, 0, 0, 0, 0, 0, 0, 0,
        ])
        .unwrap();
        jpeg.encode_image(&pixels).unwrap();
        let reader = ImageReader::with_format(Cursor::new(bytes), ImageFormat::Jpeg);
        let result = decode(reader.into_decoder().unwrap()).unwrap();
        assert_eq!(result.dimensions(), (16, 32));
        assert!(result.get_pixel(8, 4)[0] > 240);
        assert!(result.get_pixel(8, 28)[2] > 240);
    }

    #[test]
    fn jpeg_uses_white_instead_of_hidden_rgb() {
        let pixels = Raster::new((16, 16), [255, 0, 0, 0].repeat(256)).unwrap();
        let bytes = Images.encode(&pixels, Format::Jpeg).unwrap();
        let saved = image::load_from_memory(&bytes).unwrap().into_rgb8();
        assert!(saved.pixels().all(|p| p.0 == [255; 3]));
    }
}

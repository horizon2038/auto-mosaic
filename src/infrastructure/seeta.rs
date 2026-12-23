use application::{Raster, Rect, Result, ports::FaceDetector};
use rustface::{ImageData, Model};

pub struct Seeta(Model);

impl Default for Seeta {
    fn default() -> Self {
        let bytes = include_bytes!("models/seeta_fd_frontal_v1.0.bin");
        Self(rustface::read_model(&bytes[..]).expect("bundled SeetaFace model"))
    }
}

impl FaceDetector for Seeta {
    fn detect(&self, source: &Raster) -> Result<Vec<Rect>> {
        let (w, h) = source.dimensions();
        let scale = (1280. / w.max(h) as f32).min(1.);
        let (sw, sh) = ((w as f32 * scale) as u32, (h as f32 * scale) as u32);
        if sw.min(sh) < 32 {
            return Ok(Vec::new());
        }

        let pixels = super::images::view(source);
        let gray = if scale < 1. {
            image::imageops::grayscale(&image::imageops::thumbnail(&pixels, sw, sh))
        } else {
            image::imageops::grayscale(&pixels)
        };
        let mut detector = rustface::create_detector_with_model(self.0.clone());
        detector.set_min_face_size(32);
        detector.set_score_thresh(2.0);
        detector.set_pyramid_scale_factor(0.8);
        detector.set_slide_window_step(4, 4);
        let (sx, sy) = (w as f32 / sw as f32, h as f32 / sh as f32);
        let faces = detector.detect(&ImageData::new(&gray, sw, sh));
        Ok(faces
            .iter()
            .filter_map(|face| {
                let b = face.bbox();
                let (x, y) = (b.x() as f32, b.y() as f32);
                Rect::from_corners(
                    (x * sx, y * sy),
                    ((x + b.width() as f32) * sx, (y + b.height() as f32) * sy),
                    (w, h),
                )
            })
            .collect())
    }
}

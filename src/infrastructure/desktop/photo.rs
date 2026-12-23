use application::{Application, Document, Raster};
use gpui::RenderImage;
use image::Frame;
use std::{path::Path, sync::Arc};

pub struct Photo {
    pub doc: Document,
    pub original: Arc<RenderImage>,
    pub preview: Arc<RenderImage>,
}

impl Photo {
    pub fn open(app: &Application, path: &Path) -> application::Result<Self> {
        let doc = app.open_file(path)?;
        Ok(Self {
            original: preview(doc.original()),
            preview: preview(doc.pixels()),
            doc,
        })
    }

    pub fn name(&self) -> String {
        self.doc
            .path()
            .and_then(|p| p.file_name())
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default()
    }
}

pub fn preview(image: &Raster) -> Arc<RenderImage> {
    // Keep the GPUI atlas bounded. Export always uses the full resolution result.
    let (w, h) = image.dimensions();
    let pixels = crate::infrastructure::images::view(image);
    let mut bgra = if w.max(h) > 3072 {
        let scale = 3072. / w.max(h) as f32;
        image::imageops::thumbnail(
            &pixels,
            ((w as f32 * scale).round() as u32).max(1),
            ((h as f32 * scale).round() as u32).max(1),
        )
    } else {
        image::RgbaImage::from_raw(w, h, image.bytes().to_vec()).unwrap()
    };
    for pixel in bgra.pixels_mut() {
        pixel.0.swap(0, 2);
    }
    Arc::new(RenderImage::new([Frame::new(bgra)]))
}

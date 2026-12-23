use super::*;
use application::{
    Application, Change, Format, Raster, Rect,
    ports::{FaceDetector, ImageCodec},
};

fn gradient() -> Raster {
    let image = image::RgbaImage::from_fn(128, 128, |x, y| image::Rgba([x as u8, y as u8, 0, 255]));
    Raster::new(image.dimensions(), image.into_raw()).unwrap()
}

#[test]
fn portable_detector_ignores_gradient() {
    let faces = seeta::Seeta::default().detect(&gradient()).unwrap();
    assert!(faces.is_empty());
}

#[cfg(target_vendor = "apple")]
#[test]
fn vision_ignores_gradient() {
    let faces = vision::Vision.detect(&gradient()).unwrap();
    assert!(faces.is_empty());
}

#[test]
fn manual_only_on_an_image_without_faces() {
    let app = Application::new(
        Box::new(seeta::Seeta::default()),
        None,
        Box::new(Images),
        Box::new(Files),
    );
    let bytes = Images.encode(&gradient(), Format::Png).unwrap();
    let mut doc = app.open_bytes(&bytes).unwrap();
    assert!(!doc.detection_failed());
    assert!(doc.edit().regions().is_empty());
    assert_eq!(doc.pixels(), doc.original());
    assert!(doc.change(Change::Add(Rect {
        x: 0,
        y: 0,
        w: 48,
        h: 64
    })));
    assert!(doc.accept(app.render(doc.request())));
    let updated = images::view(doc.pixels());
    let original = images::view(doc.original());
    assert_ne!(updated.get_pixel(0, 0), original.get_pixel(0, 0));
    assert_eq!(updated.get_pixel(48, 32), original.get_pixel(48, 32));
}

#[test]
fn round_trip_preserves_automatic_and_manual_masks_and_original() {
    struct FixedFaces;
    impl FaceDetector for FixedFaces {
        fn detect(&self, _: &Raster) -> application::Result<Vec<Rect>> {
            Ok([12, 52, 92]
                .map(|x| Rect {
                    x,
                    y: 12,
                    w: 20,
                    h: 24,
                })
                .to_vec())
        }
    }

    let app = Application::new(
        Box::new(FixedFaces),
        None,
        Box::new(Images),
        Box::new(Files),
    );
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("original.jpg");
    let bytes = Images.encode(&gradient(), Format::Jpeg).unwrap();
    std::fs::write(&source, &bytes).unwrap();
    let mut doc = app.open_file(&source).unwrap();
    assert_eq!(doc.edit().regions().len(), 3);
    assert!(doc.edit().regions().iter().all(|r| r.face));
    let manual = Rect {
        x: 30,
        y: 60,
        w: 48,
        h: 48,
    };
    assert!(doc.change(Change::Add(manual)));
    assert!(doc.accept(app.render(doc.request())));
    let export = doc.export().unwrap();
    let output = dir.path().join("result.png");
    assert!(app.save_copy(&export, &source, Format::Jpeg).is_err());
    assert!(app.save_copy(&export, &output, Format::Jpeg).is_err());
    app.save_copy(&export, &output, Format::Png).unwrap();
    let saved = image::open(output).unwrap().into_rgba8();
    assert_eq!(saved.dimensions(), doc.original().dimensions());
    assert_eq!(saved.as_raw(), doc.pixels().bytes());
    let original = images::view(doc.original());
    let masks = doc.edit().active();
    assert_eq!(masks.len(), 4);
    for r in masks {
        let p = saved.get_pixel(r.x, r.y);
        assert_eq!(p, saved.get_pixel(r.x + 3, r.y + 3));
        assert_ne!(p, original.get_pixel(r.x, r.y));
    }
    assert_eq!(saved.get_pixel(0, 0), original.get_pixel(0, 0));
    assert_eq!(std::fs::read(source).unwrap(), bytes);
}

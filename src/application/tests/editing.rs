use application::{
    Application, Change, Format, Plan, Raster, Rect, Result, Setting,
    ports::{Accelerator, FaceDetector, FileStore, ImageCodec},
};
use std::path::Path;

struct Unavailable;
impl FaceDetector for Unavailable {
    fn detect(&self, _: &Raster) -> Result<Vec<Rect>> {
        Err("offline".into())
    }
}
impl Accelerator for Unavailable {
    fn name(&self) -> &'static str {
        "unavailable"
    }
    fn render(&self, _: &Raster, _: &Plan) -> Result<Raster> {
        Err("out of memory".into())
    }
}
impl FileStore for Unavailable {
    fn read(&self, _: &Path) -> Result<Vec<u8>> {
        panic!("unexpected file read")
    }
    fn write_copy(&self, _: Option<&Path>, _: &Path, _: &[u8]) -> Result<()> {
        panic!("unexpected file write")
    }
}
struct Raw;
impl ImageCodec for Raw {
    fn decode(&self, encoded: &[u8]) -> Result<Raster> {
        Raster::new((8, 8), encoded.to_vec()).ok_or_else(|| "invalid".into())
    }

    fn encode(&self, pixels: &Raster, _: Format) -> Result<Vec<u8>> {
        Ok(pixels.bytes().to_vec())
    }
}

fn app() -> Application {
    Application::new(
        Box::new(Unavailable),
        Some(Box::new(Unavailable)),
        Box::new(Raw),
        Box::new(Unavailable),
    )
}

const ADD: Change = Change::Add(Rect {
    x: 0,
    y: 0,
    w: 6,
    h: 5,
});
const SOURCE: [u8; 256] = [123; 256];

#[test]
fn manual_edit_and_cpu_fallback_when_platform_services_fail() {
    let app = app();
    let mut bytes = SOURCE;
    bytes[0] = 250;
    let mut doc = app.open_bytes(&bytes).unwrap();
    assert!(doc.detection_failed());
    assert!(doc.export().is_none());
    assert!(doc.change(ADD));
    assert!(doc.export().is_none());
    assert!(doc.accept(app.render(doc.request())));
    assert_eq!(doc.engine(), "CPU");
    let encoded = app.encode(&doc.export().unwrap(), Format::Png).unwrap();
    assert_ne!(encoded[0], bytes[0]);
    assert_eq!(&encoded[24..32], &bytes[24..32]);
    assert_eq!(doc.original().bytes(), bytes);
    assert!(doc.undo());
    assert!(doc.export().is_none());
    assert!(doc.redo());
    assert!(doc.can_export());
}

#[test]
fn obsolete_edits_and_results_for_other_photos_are_rejected() {
    let app = app();
    let mut a = app.open_bytes(&SOURCE).unwrap();
    let mut b = app.open_bytes(&SOURCE).unwrap();
    a.change(ADD);
    b.change(ADD);
    assert!(!a.accept(app.render(b.request())));
    let pending = a.request();
    a.change(Change::Set(Setting::Block, 17));
    assert!(!a.accept(app.render(pending)));
    assert!(a.export().is_none());
    assert!(a.accept(app.render(a.request())));
    assert!(a.export().is_some());
}

#[test]
fn slider_drag_is_one_undo_step_and_can_be_cancelled() {
    let app = app();
    let mut doc = app.open_bytes(&SOURCE).unwrap();
    doc.change(ADD);
    let initial = doc.edit().clone();
    doc.adjust(Setting::Block, 12);
    doc.adjust(Setting::Block, u32::MAX);
    assert_eq!(doc.edit().block(), 128);
    assert!(doc.accept(app.render(doc.request())));
    assert!(doc.export().is_none());
    doc.commit_adjustment();
    assert!(doc.can_export());
    doc.adjust(Setting::Block, 15);
    doc.cancel_adjustment();
    assert_eq!(doc.edit().block(), 128);
    assert!(doc.undo());
    assert_eq!(*doc.edit(), initial);
}

#[test]
fn invalid_masks_cannot_create_an_export() {
    let app = app();
    let mut doc = app.open_bytes(&SOURCE).unwrap();
    assert!(!doc.change(Change::Add(Rect {
        x: 9,
        y: 0,
        w: u32::MAX,
        h: 4
    })));
    assert!(!doc.change(Change::ToggleOrRemove(10)));
    assert!(doc.export().is_none());
    assert!(!doc.can_undo());
}

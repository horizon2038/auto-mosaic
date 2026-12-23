use application::{Application, Change, Document, Format, Rect, Result, ports::Frontend};
use std::{
    io::Cursor,
    sync::{Mutex, OnceLock},
};

#[cfg(target_os = "android")]
mod android;
#[cfg(target_os = "ios")]
mod ios;

// Both hosts present one editor. Serialize native calls, including a possible
// activity recreation while the previous background operation is finishing.
static EDITOR: OnceLock<Mutex<Editor>> = OnceLock::new();

pub struct Mobile;

impl Frontend for Mobile {
    fn run(self, create: fn() -> Application) {
        EDITOR.get_or_init(|| {
            Mutex::new(Editor {
                app: create(),
                doc: None,
            })
        });
    }
}

struct Editor {
    app: Application,
    doc: Option<Document>,
}

impl Editor {
    fn open(&mut self, bytes: &[u8]) -> Result<Vec<u8>> {
        let doc = self.app.open_bytes(bytes)?;
        let preview = Self::preview(&doc)?;
        self.doc = Some(doc);
        Ok(preview)
    }

    // Coordinates are relative to the fitted image, excluding letterboxing.
    fn edit(&mut self, action: i32, corners: [f32; 4]) -> Result<Vec<u8>> {
        let doc = self.doc.as_mut().ok_or("No image")?;
        let changed = match action {
            0 => {
                let (w, h) = doc.original().dimensions();
                let [x, y, u, v] = corners;
                Rect::from_corners(
                    (x * w as f32, y * h as f32),
                    (u * w as f32, v * h as f32),
                    (w, h),
                )
                .is_some_and(|r| doc.change(Change::Add(r)))
            }
            1 => doc.undo(),
            2 => doc.redo(),
            _ => return Err("Invalid edit".into()),
        };
        if changed {
            doc.accept(self.app.render(doc.request()));
        }
        Self::preview(doc)
    }

    fn preview(doc: &Document) -> Result<Vec<u8>> {
        let pixels = super::images::view(doc.pixels());
        let mut bytes = Cursor::new(Vec::new());
        let (w, h) = pixels.dimensions();
        if w.max(h) > 1600 {
            let scale = 1600. / w.max(h) as f32;
            image::imageops::thumbnail(
                &pixels,
                ((w as f32 * scale) as u32).max(1),
                ((h as f32 * scale) as u32).max(1),
            )
            .write_to(&mut bytes, image::ImageFormat::Png)?;
        } else {
            pixels.write_to(&mut bytes, image::ImageFormat::Png)?;
        }
        Ok(bytes.into_inner())
    }

    fn export(&self) -> Result<Vec<u8>> {
        let snapshot = self
            .doc
            .as_ref()
            .and_then(Document::export)
            .ok_or("No active mask")?;
        self.app.encode(&snapshot, Format::Png)
    }

    fn status(&self) -> i32 {
        let Some(doc) = &self.doc else {
            return 0;
        };
        i32::from(doc.can_export())
            | (i32::from(doc.can_undo()) << 1)
            | (i32::from(doc.can_redo()) << 2)
            | (i32::from(doc.detection_failed()) << 3)
    }
}

#[cfg(any(target_os = "android", target_os = "ios"))]
fn with_editor<T: Default>(f: impl FnOnce(&mut Editor) -> Result<T>) -> T {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut editor = EDITOR.get()?.lock().ok()?;
        f(&mut editor).ok()
    }))
    .ok()
    .flatten()
    .unwrap_or_default()
}

#[cfg(test)]
#[test]
fn native_touch_edits_round_trip() {
    use super::{Files, Images, seeta::Seeta};
    use application::ports::ImageCodec;
    let mut editor = Editor {
        app: Application::new(
            Box::new(Seeta::default()),
            None,
            Box::new(Images),
            Box::new(Files),
        ),
        doc: None,
    };
    assert!(editor.export().is_err());
    let pixels =
        application::Raster::new((2048, 128), [120, 90, 70, 255].repeat(2048 * 128)).unwrap();
    let source = Images.encode(&pixels, Format::Png).unwrap();
    let preview = editor.open(&source).unwrap();
    assert_eq!(Images.decode(&preview).unwrap().dimensions(), (1600, 100));
    assert_eq!(editor.status(), 0);
    editor.edit(0, [0.75, 0.75, 0.25, 0.25]).unwrap();
    assert_eq!(editor.status(), 3);
    assert_eq!(
        Images
            .decode(&editor.export().unwrap())
            .unwrap()
            .dimensions(),
        pixels.dimensions()
    );
    editor.edit(1, [0.; 4]).unwrap();
    assert!(editor.export().is_err());
    assert_eq!(editor.status(), 4);
    editor.edit(2, [0.; 4]).unwrap();
    assert!(editor.export().is_ok());
}

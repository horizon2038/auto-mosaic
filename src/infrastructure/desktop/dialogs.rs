use application::{
    Format,
    ports::{FilePicker, Selection},
};
use gpui::Window;
use std::path::Path;

pub struct Dialogs;

impl FilePicker for Dialogs {
    type Parent = Window;

    fn open(&self, parent: &Window) -> Selection {
        let dialog = rfd::AsyncFileDialog::new()
            .set_parent(parent)
            .set_title("画像を開く")
            .add_filter(
                "画像",
                &["png", "jpg", "jpeg", "webp", "bmp", "tif", "tiff"],
            );
        Box::pin(async move { dialog.pick_file().await.map(|f| f.path().to_owned()) })
    }

    fn save(&self, parent: &Window, source: Option<&Path>, format: Format) -> Selection {
        let stem = source
            .and_then(|p| p.file_stem())
            .map(|s| s.to_string_lossy())
            .unwrap_or("image".into());
        let ext = format.extension();
        let mut dialog = rfd::AsyncFileDialog::new()
            .set_parent(parent)
            .set_title("加工した画像を保存")
            .set_file_name(format!("{stem}_mosaic.{ext}"))
            .add_filter(ext.to_uppercase(), &[ext]);
        if let Some(parent) = source.and_then(Path::parent) {
            dialog = dialog.set_directory(parent);
        }
        Box::pin(async move {
            let mut path = dialog.save_file().await?.path().to_owned();
            if path.extension().is_none() {
                path.set_extension(ext);
            }
            Some(path)
        })
    }
}

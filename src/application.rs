#![forbid(unsafe_code)]

mod application {
    pub mod document;
    pub mod ports;
}

pub use application::document::{Document, RenderRequest, Rendered};
pub use application::ports;
pub use domain::{Change, Dimensions, Edit, Raster, Rect, Setting};
pub use domain_service::{Pass, Plan};
use ports::{Accelerator, AsyncAccelerator, FaceDetector, FileStore, ImageCodec};
use std::{path::Path, sync::Arc};

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Png,
    Jpeg,
}

impl Format {
    pub fn extension(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpeg => "jpg",
        }
    }

    fn matches(self, path: &Path) -> bool {
        path.extension()
            .and_then(|s| s.to_str())
            .is_some_and(|ext| {
                ext.eq_ignore_ascii_case(self.extension())
                    || (self == Self::Jpeg && ext.eq_ignore_ascii_case("jpeg"))
            })
    }
}

pub struct Application {
    detector: Box<dyn FaceDetector>,
    accelerator: Option<Box<dyn Accelerator>>,
    codec: Box<dyn ImageCodec>,
    files: Option<Box<dyn FileStore>>,
}

impl Application {
    pub fn new(
        detector: Box<dyn FaceDetector>,
        accelerator: Option<Box<dyn Accelerator>>,
        codec: Box<dyn ImageCodec>,
        files: Box<dyn FileStore>,
    ) -> Self {
        Self {
            detector,
            accelerator,
            codec,
            files: Some(files),
        }
    }

    pub fn in_memory(detector: Box<dyn FaceDetector>, codec: Box<dyn ImageCodec>) -> Self {
        Self {
            detector,
            codec,
            files: None,
            accelerator: None,
        }
    }

    fn files(&self) -> Result<&dyn FileStore> {
        self.files
            .as_deref()
            .ok_or_else(|| "File storage unavailable".into())
    }

    pub fn open_file(&self, path: &Path) -> Result<Document> {
        let mut doc = self.open_bytes(&self.files()?.read(path)?)?;
        doc.path = Some(path.to_owned());
        Ok(doc)
    }

    fn detect(&self, bytes: &[u8]) -> Result<(RenderRequest, bool)> {
        let source = Arc::new(self.codec.decode(bytes)?);
        // A failed detector still allows a manual edit.
        let faces = self.detector.detect(&source);
        let failed = faces.is_err();
        let edit = Edit::new(faces.unwrap_or_default(), source.dimensions());
        Ok((RenderRequest { source, edit }, failed))
    }

    pub fn open_bytes(&self, bytes: &[u8]) -> Result<Document> {
        let (request, failed) = self.detect(bytes)?;
        Ok(Document::new(self.render(request), failed))
    }

    pub async fn open_bytes_async(
        &self,
        bytes: &[u8],
        accelerator: &impl AsyncAccelerator,
    ) -> Result<Document> {
        let (request, failed) = self.detect(bytes)?;
        Ok(Document::new(
            self.render_async(request, accelerator).await,
            failed,
        ))
    }

    pub async fn render_async(
        &self,
        request: RenderRequest,
        accelerator: &impl AsyncAccelerator,
    ) -> Rendered {
        let plan = Plan::new(&request.edit);
        if !plan.passes().is_empty()
            && let Ok(result) = accelerator.render(&request.source, &plan).await
            && result.dimensions() == request.source.dimensions()
        {
            return Rendered {
                request,
                pixels: Arc::new(result),
                engine: accelerator.name(),
            };
        }
        self.render_plan(request, &plan)
    }

    pub fn render(&self, request: RenderRequest) -> Rendered {
        let plan = Plan::new(&request.edit);
        self.render_plan(request, &plan)
    }

    fn render_plan(&self, request: RenderRequest, plan: &Plan) -> Rendered {
        let source = &request.source;
        let (pixels, engine) = if plan.passes().is_empty() {
            (source.clone(), "—")
        } else if let Some(accelerator) = &self.accelerator
            && let Ok(result) = accelerator.render(source, plan)
            && result.dimensions() == source.dimensions()
        {
            (Arc::new(result), accelerator.name())
        } else {
            (Arc::new(plan.apply(source)), "CPU")
        };
        Rendered {
            request,
            pixels,
            engine,
        }
    }

    pub fn encode(&self, export: &Export, format: Format) -> Result<Vec<u8>> {
        self.codec.encode(&export.pixels, format)
    }

    pub fn save_copy(&self, export: &Export, path: &Path, format: Format) -> Result<()> {
        if export.source.as_deref() == Some(path) {
            return Err("元画像は上書きできません".into());
        }
        if !format.matches(path) {
            return Err(format!("保存先の拡張子を .{} にしてください", format.extension()).into());
        }
        self.files()?.write_copy(
            export.source.as_deref(),
            path,
            &self.encode(export, format)?,
        )
    }
}

/// An immutable, full-resolution snapshot of a finished edit.
pub struct Export {
    source: Option<std::path::PathBuf>,
    pixels: Arc<Raster>,
}

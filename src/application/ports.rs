use crate::{Format, Plan, Raster, Rect, Result};
use std::{
    future::Future,
    path::{Path, PathBuf},
    pin::Pin,
};

/// Hosts may enter repeatedly, but must create the application only once per session.
pub trait Frontend {
    fn run(self, create: fn() -> crate::Application);
}

pub trait FaceDetector: Send + Sync {
    fn detect(&self, source: &Raster) -> Result<Vec<Rect>>;
}

pub trait Accelerator: Send + Sync {
    fn name(&self) -> &'static str;
    fn render(&self, source: &Raster, plan: &Plan) -> Result<Raster>;
}

/// An accelerator whose result must be awaited without blocking the host.
pub trait AsyncAccelerator {
    fn name(&self) -> &'static str;
    fn render(&self, source: &Raster, plan: &Plan) -> impl Future<Output = Result<Raster>>;
}

pub trait ImageCodec: Send + Sync {
    fn decode(&self, encoded: &[u8]) -> Result<Raster>;
    fn encode(&self, pixels: &Raster, format: Format) -> Result<Vec<u8>>;
}

pub trait FileStore: Send + Sync {
    fn read(&self, path: &Path) -> Result<Vec<u8>>;
    /// Check aliases to the original file and commit the output atomically.
    fn write_copy(&self, source: Option<&Path>, target: &Path, bytes: &[u8]) -> Result<()>;
}

pub type Selection = Pin<Box<dyn Future<Output = Option<PathBuf>>>>;

pub trait FilePicker {
    type Parent;
    fn open(&self, parent: &Self::Parent) -> Selection;
    fn save(&self, parent: &Self::Parent, source: Option<&Path>, format: Format) -> Selection;
}

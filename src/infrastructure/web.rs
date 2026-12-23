use application::{
    Application, Change, Document, Format, Plan, Raster, Rect, Setting,
    ports::{AsyncAccelerator, Frontend},
};
use js_sys::{Uint8Array, Uint32Array};
use std::sync::OnceLock;
use wasm_bindgen::prelude::*;

// Each component gets its own worker and Wasm instance. No document or
// image bytes are shared between editors.
static SERVICES: OnceLock<(Application, WebGpu)> = OnceLock::new();

pub struct Browser(WebGpu);

impl Browser {
    pub fn new(gpu: WebGpu) -> Self {
        Self(gpu)
    }
}

impl Frontend for Browser {
    fn run(self, create: fn() -> Application) {
        SERVICES.get_or_init(|| (create(), self.0));
    }
}

pub struct WebGpu;

#[wasm_bindgen(module = "/web/gpu.js")]
extern "C" {
    fn available() -> bool;

    #[wasm_bindgen(catch)]
    async fn pixelate(
        shader: &str,
        pixels: Uint8Array,
        width: u32,
        passes: Uint32Array,
    ) -> Result<JsValue, JsValue>;
}

impl AsyncAccelerator for WebGpu {
    fn name(&self) -> &'static str {
        "WebGPU"
    }

    async fn render(&self, source: &Raster, plan: &Plan) -> application::Result<Raster> {
        if !available() {
            return Err("No GPU".into());
        }
        let passes: Vec<u32> = plan
            .passes()
            .iter()
            .flat_map(|p| {
                let Rect { x, y, w, h } = p.rect;
                [x, y, w, h, p.cols, p.rows]
            })
            .collect();
        let output = pixelate(
            include_str!("mosaic.wgsl"),
            Uint8Array::from(source.bytes()),
            source.width(),
            Uint32Array::from(&passes[..]),
        )
        .await
        .map_err(|_| "GPU processing failed")?;
        let bytes = output
            .dyn_into::<Uint8Array>()
            .map_err(|_| "Invalid GPU output")?;
        Raster::new(source.dimensions(), bytes.to_vec()).ok_or_else(|| "Invalid output size".into())
    }
}

#[wasm_bindgen]
pub struct Editor {
    doc: Document,
    app: &'static Application,
    gpu: &'static WebGpu,
}

#[wasm_bindgen]
pub async fn open_image(bytes: Vec<u8>) -> Result<Editor, JsError> {
    let (app, gpu) = SERVICES
        .get()
        .ok_or_else(|| JsError::new("Editor not initialized"))?;
    let doc = app
        .open_bytes_async(&bytes, gpu)
        .await
        .map_err(|e| JsError::new(&e.to_string()))?;
    Ok(Editor { doc, app, gpu })
}

#[wasm_bindgen]
impl Editor {
    pub fn width(&self) -> u32 {
        self.doc.original().width()
    }
    pub fn height(&self) -> u32 {
        self.doc.original().height()
    }
    pub fn block(&self) -> u32 {
        self.doc.edit().block()
    }
    pub fn padding(&self) -> u32 {
        self.doc.edit().padding()
    }
    pub fn can_undo(&self) -> bool {
        self.doc.can_undo()
    }
    pub fn can_redo(&self) -> bool {
        self.doc.can_redo()
    }
    pub fn can_export(&self) -> bool {
        self.doc.can_export()
    }
    pub fn detection_failed(&self) -> bool {
        self.doc.detection_failed()
    }
    pub fn engine(&self) -> String {
        self.doc.engine().into()
    }

    pub fn regions(&self) -> Vec<u32> {
        let edit = self.doc.edit();
        edit.regions()
            .iter()
            .flat_map(|r| {
                let Rect { x, y, w, h } = edit.area(r);
                [x, y, w, h, r.face.into(), r.enabled.into()]
            })
            .collect()
    }

    pub fn add(&mut self, x: f32, y: f32, u: f32, v: f32) -> bool {
        Rect::from_corners((x, y), (u, v), self.doc.original().dimensions())
            .is_some_and(|rect| self.doc.change(Change::Add(rect)))
    }

    pub fn toggle(&mut self, index: usize) -> bool {
        self.doc.change(Change::ToggleOrRemove(index))
    }

    pub fn set_block(&mut self, size: u32) -> bool {
        self.doc.change(Change::Set(Setting::Block, size))
    }

    pub fn set_padding(&mut self, percent: u32) -> bool {
        self.doc.change(Change::Set(Setting::Padding, percent))
    }

    pub fn undo(&mut self) -> bool {
        self.doc.undo()
    }
    pub fn redo(&mut self) -> bool {
        self.doc.redo()
    }

    pub async fn render(&mut self) {
        let result = self.app.render_async(self.doc.request(), self.gpu).await;
        self.doc.accept(result);
    }

    pub fn preview(&self, width: u32, height: u32) -> Vec<u8> {
        let pixels = self.doc.pixels();
        if pixels.dimensions() == (width, height) {
            return pixels.bytes().to_vec();
        }
        image::imageops::thumbnail(
            &super::images::view(pixels),
            width.clamp(1, self.width()),
            height.clamp(1, self.height()),
        )
        .into_raw()
    }

    pub fn export(&self, jpeg: bool) -> Result<Vec<u8>, JsError> {
        let export = self
            .doc
            .export()
            .ok_or_else(|| JsError::new("No active mask"))?;
        let format = if jpeg { Format::Jpeg } else { Format::Png };
        self.app
            .encode(&export, format)
            .map_err(|e| JsError::new(&e.to_string()))
    }
}

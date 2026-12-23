use anyhow::{Context, Result, anyhow};
use application::{Raster, Rect, ports::FaceDetector};

use objc2::{AnyThread, rc::autoreleasepool};
use objc2_core_foundation::CFData;
use objc2_core_graphics::{
    CGBitmapInfo, CGColorRenderingIntent, CGColorSpace, CGDataProvider, CGImage, CGImageAlphaInfo,
};
use objc2_foundation::{NSArray, NSDictionary};
use objc2_vision::{VNDetectFaceRectanglesRequest, VNImageRequestHandler, VNRequest};

#[derive(Default)]
pub struct Vision;

impl FaceDetector for Vision {
    fn detect(&self, source: &Raster) -> application::Result<Vec<Rect>> {
        detect(source).map_err(Into::into)
    }
}

fn detect(image: &Raster) -> Result<Vec<Rect>> {
    autoreleasepool(|_| {
        let (w, h) = image.dimensions();
        let data = CFData::from_bytes(image.bytes());
        let provider = CGDataProvider::with_cf_data(Some(&data)).context("CGDataProvider")?;
        let space = CGColorSpace::new_device_rgb().context("CGColorSpace")?;
        // The buffer owns a copy of the oriented RGBA bytes. Vision only needs RGB.
        // A null decode array selects Core Graphics' default component mapping.
        let cg_image = unsafe {
            CGImage::new(
                w as usize,
                h as usize,
                8,
                32,
                w as usize * 4,
                Some(&space),
                CGBitmapInfo::from_bits_retain(CGImageAlphaInfo::NoneSkipLast.0),
                Some(&provider),
                std::ptr::null(),
                false,
                CGColorRenderingIntent::RenderingIntentDefault,
            )
        }
        .context("CGImage")?;

        // No options or callbacks. Both objects stay on this worker thread and the
        // request is performed synchronously before accessing its typed results.
        let handler = unsafe {
            VNImageRequestHandler::initWithCGImage_options(
                VNImageRequestHandler::alloc(),
                &cg_image,
                &NSDictionary::new(),
            )
        };
        let request = unsafe { VNDetectFaceRectanglesRequest::new() };
        let requests = NSArray::<VNRequest>::from_slice(&[&request]);
        handler
            .performRequests_error(&requests)
            .map_err(|e| anyhow!("{e}"))?;
        let observations = unsafe { request.results() }.context("Vision returned no results")?;
        let mut faces = Vec::new();
        for face in observations.iter() {
            // VNFaceObservation inherits the normalized, lower-left bounding box.
            let b = unsafe { face.boundingBox() };
            let left = b.origin.x * w as f64;
            let bottom = (1. - b.origin.y) * h as f64;
            let right = left + b.size.width * w as f64;
            let top = bottom - b.size.height * h as f64;
            if let Some(rect) = Rect::from_corners(
                (left as f32, top as f32),
                (right as f32, bottom as f32),
                (w, h),
            ) {
                faces.push(rect);
            }
        }
        Ok(faces)
    })
}

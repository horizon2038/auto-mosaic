use anyhow::{Result, bail, ensure};
use application::{Pass, Plan, Raster, Rect, ports::Accelerator};
use pollster::block_on;
use std::sync::mpsc;
use wgpu::{BufferUsages as Usage, util::DeviceExt};

pub struct Gpu {
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipeline: wgpu::ComputePipeline,
}

impl Gpu {
    pub fn new() -> Result<Self> {
        let instance = wgpu::Instance::default();
        let adapter = block_on(instance.request_adapter(&Default::default()))?;
        let (device, queue) = block_on(adapter.request_device(&Default::default()))?;
        let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let shader = device.create_shader_module(wgpu::include_wgsl!("mosaic.wgsl"));
        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("Mosaic"),
            layout: None,
            module: &shader,
            entry_point: Some("main"),
            compilation_options: Default::default(),
            cache: None,
        });
        if let Some(e) = block_on(scope.pop()) {
            bail!("{e}");
        }
        Ok(Self {
            device,
            queue,
            pipeline,
        })
    }

    fn run(&self, image: &Raster, plan: &Plan) -> Result<Raster> {
        ensure!(image.dimensions() == plan.dimensions(), "invalid plan");
        if plan.passes().is_empty() {
            return Ok(image.clone());
        }
        let size = image.bytes().len() as u64;
        ensure!(
            size <= self.device.limits().max_storage_buffer_binding_size,
            "image exceeds GPU buffer limit"
        );
        let scope = self.device.push_error_scope(wgpu::ErrorFilter::OutOfMemory);
        let pixels = self
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("RGBA"),
                contents: image.bytes(),
                usage: Usage::STORAGE | Usage::COPY_SRC,
            });
        let download = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Readback"),
            size,
            usage: Usage::COPY_DST | Usage::MAP_READ,
            mapped_at_creation: false,
        });
        if let Some(e) = block_on(scope.pop()) {
            bail!("{e}");
        }
        let layout = self.pipeline.get_bind_group_layout(0);
        let mut encoder = self.device.create_command_encoder(&Default::default());
        // Use separate passes so overlapping rectangles see all prior writes.
        for &Pass {
            rect: Rect { x, y, w, h },
            cols,
            rows,
        } in plan.passes()
        {
            let params = [x, y, w, h, image.width(), 0].map(u32::to_le_bytes);
            let area = self
                .device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("Area"),
                    contents: params.as_flattened(),
                    usage: Usage::UNIFORM,
                });
            let group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: None,
                layout: &layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: pixels.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: area.as_entire_binding(),
                    },
                ],
            });
            let mut pass = encoder.begin_compute_pass(&Default::default());
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &group, &[]);
            pass.dispatch_workgroups(cols, rows, 1);
        }
        encoder.copy_buffer_to_buffer(&pixels, 0, &download, 0, size);
        self.queue.submit([encoder.finish()]);
        let (tx, rx) = mpsc::channel();
        download.map_async(wgpu::MapMode::Read, .., move |result| {
            let _ = tx.send(result);
        });
        self.device.poll(wgpu::PollType::wait_indefinitely())?;
        rx.recv()??;
        let bytes = download.get_mapped_range(..)?.to_vec();
        download.unmap();
        Raster::new(image.dimensions(), bytes).ok_or_else(|| anyhow::anyhow!("invalid GPU output"))
    }
}

impl Accelerator for Gpu {
    fn name(&self) -> &'static str {
        "WebGPU"
    }
    fn render(&self, source: &Raster, plan: &Plan) -> application::Result<Raster> {
        self.run(source, plan).map_err(Into::into)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use application::{Change, Edit, Setting};
    use image::{Rgba, RgbaImage};

    #[test]
    fn webgpu_matches_cpu_with_overlap_and_partial_tiles() {
        let Ok(gpu) = Gpu::new() else {
            eprintln!("No compute adapter available");
            return;
        };
        let img = RgbaImage::from_fn(317, 239, |x, y| {
            Rgba([x as u8, y as u8, (x * y) as u8, (x + y) as u8])
        });
        let img = Raster::new(img.dimensions(), img.into_raw()).unwrap();
        let rects = [
            Rect {
                x: 11,
                y: 8,
                w: 306,
                h: 231,
            },
            Rect {
                x: 5,
                y: 0,
                w: 101,
                h: 134,
            },
        ];
        for block in [4, 23, 128] {
            let mut edit = Edit::new(Vec::new(), img.dimensions());
            for rect in rects {
                edit.apply(Change::Add(rect));
            }
            edit.apply(Change::Set(Setting::Block, block));
            let plan = Plan::new(&edit);
            let actual = gpu.run(&img, &plan).unwrap();
            assert_eq!(actual, plan.apply(&img));
        }
    }
}

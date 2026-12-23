use domain::{Dimensions, Edit, Raster, Rect};

/// Separate passes preserve the order of overlapping masks.
#[derive(Debug)]
pub struct Pass {
    pub rect: Rect,
    pub cols: u32,
    pub rows: u32,
}

pub struct Plan {
    size: Dimensions,
    passes: Vec<Pass>,
}

impl Plan {
    pub fn new(edit: &Edit) -> Self {
        // Spread remainders evenly instead of leaving a thin, revealing edge.
        let tiles = |len: u32| ((len + edit.block() / 2) / edit.block()).max(1);
        let passes = edit
            .active()
            .into_iter()
            .map(|rect| Pass {
                rect,
                cols: tiles(rect.w),
                rows: tiles(rect.h),
            })
            .collect();
        Self {
            size: edit.dimensions(),
            passes,
        }
    }

    pub fn passes(&self) -> &[Pass] {
        &self.passes
    }
    pub fn dimensions(&self) -> Dimensions {
        self.size
    }

    /// Reference implementation. Accumulate premultiplied RGB so hidden
    /// colors in fully transparent pixels never affect the visible mosaic.
    pub fn apply(&self, source: &Raster) -> Raster {
        assert_eq!(self.size, source.dimensions());
        let mut output = source.clone();
        let stride = source.width() as usize * 4;
        let bytes = output.bytes_mut();
        for &Pass {
            rect: Rect { x, y, w, h },
            cols,
            rows,
        } in &self.passes
        {
            for j in 0..rows {
                let ys = y + j * h / rows..y + (j + 1) * h / rows;
                for i in 0..cols {
                    let xs = x + i * w / cols..x + (i + 1) * w / cols;
                    let lines = ys.clone().map(|py| {
                        let start = py as usize * stride;
                        start + xs.start as usize * 4..start + xs.end as usize * 4
                    });
                    let mut sum = [0u32; 4];
                    for line in lines.clone() {
                        for p in bytes[line].as_chunks::<4>().0 {
                            let [r, g, b, a] = p.map(u32::from);
                            sum[0] += r * a;
                            sum[1] += g * a;
                            sum[2] += b * a;
                            sum[3] += a;
                        }
                    }
                    let [r, g, b, a] = sum;
                    let count = (xs.len() * ys.len()) as u32;
                    let color =
                        [r / a.max(1), g / a.max(1), b / a.max(1), a / count].map(|v| v as u8);
                    for line in lines {
                        bytes[line].as_chunks_mut::<4>().0.fill(color);
                    }
                }
            }
        }
        output
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use domain::Change;

    #[test]
    fn alpha_weighted_average_and_outside_unchanged() {
        let mut src = Raster::new((5, 4), [255, 0, 0, 255].repeat(20)).unwrap();
        src.bytes_mut()[48..52].copy_from_slice(&[0, 255, 255, 0]);
        let r = Rect {
            x: 1,
            y: 1,
            w: 2,
            h: 2,
        };
        let mut edit = Edit::new(vec![], src.dimensions());
        edit.apply(Change::Add(r));
        let dst = Plan::new(&edit).apply(&src);
        for (i, pixel) in dst.bytes().as_chunks::<4>().0.iter().enumerate() {
            if r.contains(((i % 5) as f32, (i / 5) as f32)) {
                assert_eq!(*pixel, [255, 0, 0, 191]);
            } else {
                assert_eq!(pixel, &src.bytes()[4 * i..4 * i + 4]);
            }
        }
    }
}

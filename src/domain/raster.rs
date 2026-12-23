use crate::Dimensions;

/// Straight-alpha RGBA8, in display orientation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Raster {
    size: Dimensions,
    bytes: Vec<u8>,
}

impl Raster {
    pub fn supports((w, h): Dimensions) -> bool {
        w > 0 && h > 0 && w.max(h) <= 32768 && u64::from(w) * u64::from(h) <= 64_000_000
    }

    pub fn new(size: Dimensions, bytes: Vec<u8>) -> Option<Self> {
        (Self::supports(size) && bytes.len() == (size.0 * size.1 * 4) as usize)
            .then_some(Self { size, bytes })
    }

    pub fn dimensions(&self) -> Dimensions {
        self.size
    }
    pub fn width(&self) -> u32 {
        self.size.0
    }
    pub fn height(&self) -> u32 {
        self.size.1
    }
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn bytes_mut(&mut self) -> &mut [u8] {
        &mut self.bytes
    }
}

#[test]
fn invalid_raster_sizes_are_rejected() {
    assert!(Raster::new((u32::MAX, u32::MAX), vec![]).is_none());
    assert!(Raster::new((1, 1), vec![0; 3]).is_none());
    assert!(!Raster::supports((0, 5)));
}

#![forbid(unsafe_code)]

mod domain {
    pub mod edit;
    pub mod raster;
}

pub use domain::edit::{Change, Dimensions, Edit, History, Rect, Region, Setting};
pub use domain::raster::Raster;

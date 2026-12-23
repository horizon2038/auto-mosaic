#![forbid(unsafe_code)]

mod domain_service {
    pub mod mosaic;
}

pub use domain_service::mosaic::{Pass, Plan};

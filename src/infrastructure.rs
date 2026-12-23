mod infrastructure {
    #[cfg(not(target_arch = "wasm32"))]
    mod gpu;
    mod images;

    #[cfg(not(target_arch = "wasm32"))]
    pub use gpu::Gpu;
    #[cfg(not(target_arch = "wasm32"))]
    pub use images::Files;
    pub use images::Images;

    #[cfg(target_arch = "wasm32")]
    pub mod web;

    #[cfg(target_vendor = "apple")]
    mod vision;
    #[cfg(target_vendor = "apple")]
    pub use vision::Vision as NativeDetector;

    #[cfg(any(not(target_vendor = "apple"), test))]
    mod seeta;
    #[cfg(not(target_vendor = "apple"))]
    pub use seeta::Seeta as NativeDetector;

    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    mod desktop;
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    pub use desktop::{Desktop, Dialogs};

    #[cfg(any(
        target_os = "ios",
        target_os = "android",
        all(test, not(target_arch = "wasm32"))
    ))]
    pub mod mobile;

    #[cfg(all(test, not(target_arch = "wasm32")))]
    mod tests;
}

pub use infrastructure::*;

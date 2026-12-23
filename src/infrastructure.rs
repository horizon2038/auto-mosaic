mod infrastructure {
    mod gpu;
    mod images;

    pub use gpu::Gpu;
    pub use images::{Files, Images};

    #[cfg(target_vendor = "apple")]
    mod vision;
    #[cfg(target_vendor = "apple")]
    pub use vision::Vision as NativeDetector;

    #[cfg(any(not(target_vendor = "apple"), test))]
    mod seeta;
    #[cfg(not(target_vendor = "apple"))]
    pub use seeta::Seeta as NativeDetector;

    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    mod desktop;
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    pub use desktop::{Desktop, Dialogs};

    #[cfg(any(target_os = "ios", target_os = "android", test))]
    pub mod mobile;

    #[cfg(test)]
    mod tests;
}

pub use infrastructure::*;

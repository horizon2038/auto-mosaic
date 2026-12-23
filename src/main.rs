use application::{
    Application,
    ports::{Accelerator, Frontend},
};
use infrastructure::{Files, Gpu, Images, NativeDetector};

fn build() -> Application {
    let detector: Box<NativeDetector> = Box::default();
    let accelerator = Gpu::new()
        .inspect_err(|e| eprintln!("WebGPU: {e}"))
        .ok()
        .map(|gpu| Box::new(gpu) as Box<dyn Accelerator>);
    Application::new(detector, accelerator, Box::new(Images), Box::new(Files))
}

pub fn main() {
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    let frontend = infrastructure::Desktop::new(std::rc::Rc::new(infrastructure::Dialogs));

    #[cfg(any(target_os = "ios", target_os = "android"))]
    let frontend = infrastructure::mobile::Mobile;

    frontend.run(build);
}

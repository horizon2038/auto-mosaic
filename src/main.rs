use application::{Application, ports::Frontend};
use infrastructure::{Images, NativeDetector};

#[cfg(target_arch = "wasm32")]
fn build() -> Application {
    Application::in_memory(Box::<NativeDetector>::default(), Box::new(Images))
}

#[cfg(not(target_arch = "wasm32"))]
fn build() -> Application {
    use application::ports::Accelerator;
    use infrastructure::{Files, Gpu};
    let detector: Box<NativeDetector> = Box::default();
    let accelerator = Gpu::new()
        .inspect_err(|e| eprintln!("WebGPU: {e}"))
        .ok()
        .map(|gpu| Box::new(gpu) as Box<dyn Accelerator>);
    Application::new(detector, accelerator, Box::new(Images), Box::new(Files))
}

pub fn main() {
    #[cfg(target_arch = "wasm32")]
    let frontend = infrastructure::web::Browser::new(infrastructure::web::WebGpu);

    #[cfg(not(any(target_arch = "wasm32", target_os = "ios", target_os = "android")))]
    let frontend = infrastructure::Desktop::new(std::rc::Rc::new(infrastructure::Dialogs));

    #[cfg(any(target_os = "ios", target_os = "android"))]
    let frontend = infrastructure::mobile::Mobile;

    frontend.run(build);
}

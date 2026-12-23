#![cfg(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))]
#![expect(
    special_module_name,
    reason = "Web and mobile hosts share the desktop composition root in main.rs"
)]

mod main;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start() {
    main::main();
}

#[cfg(any(target_os = "android", target_os = "ios"))]
mod infrastructure {
    mod mobile {
        mod entry;
    }
}

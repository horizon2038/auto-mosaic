#![cfg(any(target_os = "android", target_os = "ios"))]
#![expect(
    special_module_name,
    reason = "Mobile hosts share the desktop composition root in main.rs"
)]

mod main;

mod infrastructure {
    mod mobile {
        mod entry;
    }
}

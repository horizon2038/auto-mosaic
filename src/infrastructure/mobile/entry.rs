#[cfg(target_os = "ios")]
#[unsafe(no_mangle)]
pub extern "C" fn mosaic_init() {
    crate::main::main();
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_local_automosaic_Editor_init(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
) {
    crate::main::main();
}

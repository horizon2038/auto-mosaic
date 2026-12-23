use super::with_editor;

#[repr(C)]
pub struct Buffer {
    data: *mut u8,
    len: usize,
}

impl From<Vec<u8>> for Buffer {
    fn from(bytes: Vec<u8>) -> Self {
        let len = bytes.len();
        Self {
            data: Box::into_raw(bytes.into_boxed_slice()).cast(),
            len,
        }
    }
}

// SAFETY: the caller borrows a contiguous buffer for this synchronous call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mosaic_open(data: *const u8, len: usize) -> Buffer {
    if data.is_null() || len == 0 || len > isize::MAX as usize {
        return Vec::new().into();
    }
    let data = unsafe { std::slice::from_raw_parts(data, len) };
    with_editor(|e| e.open(data)).into()
}

#[unsafe(no_mangle)]
pub extern "C" fn mosaic_edit(action: i32, x: f32, y: f32, u: f32, v: f32) -> Buffer {
    with_editor(|e| e.edit(action, [x, y, u, v])).into()
}

#[unsafe(no_mangle)]
pub extern "C" fn mosaic_export() -> Buffer {
    with_editor(|e| e.export()).into()
}

#[unsafe(no_mangle)]
pub extern "C" fn mosaic_status() -> i32 {
    with_editor(|e| Ok(e.status()))
}

// SAFETY: the host returns each buffer from this API exactly once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mosaic_free(buffer: Buffer) {
    let bytes = std::ptr::slice_from_raw_parts_mut(buffer.data, buffer.len);
    unsafe {
        drop(Box::from_raw(bytes));
    }
}

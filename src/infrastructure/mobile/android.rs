use super::with_editor;
use jni::{
    JNIEnv,
    objects::{JByteArray, JClass},
    sys::jbyteArray,
};

fn array(env: &JNIEnv<'_>, png: Vec<u8>) -> jbyteArray {
    if png.is_empty() {
        return std::ptr::null_mut();
    }
    env.byte_array_from_slice(&png)
        .map(|a| a.into_raw())
        .unwrap_or_default()
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_local_automosaic_Editor_open(
    env: JNIEnv,
    _: JClass,
    data: JByteArray,
) -> jbyteArray {
    let Ok(bytes) = env.convert_byte_array(data) else {
        return std::ptr::null_mut();
    };
    array(&env, with_editor(|e| e.open(&bytes)))
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_local_automosaic_Editor_edit(
    env: JNIEnv,
    _: JClass,
    action: i32,
    x: f32,
    y: f32,
    u: f32,
    v: f32,
) -> jbyteArray {
    array(&env, with_editor(|e| e.edit(action, [x, y, u, v])))
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_local_automosaic_Editor_export(env: JNIEnv, _: JClass) -> jbyteArray {
    array(&env, with_editor(|e| e.export()))
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_local_automosaic_Editor_status(_: JNIEnv, _: JClass) -> i32 {
    with_editor(|e| Ok(e.status()))
}

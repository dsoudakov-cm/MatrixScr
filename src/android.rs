// Each GLSurfaceView has its own rendering thread and scene.
use super::*;
use jni::{
    objects::{JByteBuffer, JClass},
    sys::jstring,
    JNIEnv,
};
use std::{cell::RefCell, mem::size_of};

thread_local! {
    static STATE: RefCell<(Scene, Vec<Vertex>)> =
        RefCell::new((Scene::configured(17, Options::DEFAULT), Vec::new()));
}

#[no_mangle]
pub extern "system" fn Java_dev_matrixscr_Rain_labels(env: JNIEnv, _: JClass, i: i32) -> jstring {
    env.new_string(LABELS[i as usize].join("|"))
        .unwrap()
        .into_raw()
}

#[no_mangle]
pub extern "system" fn Java_dev_matrixscr_Rain_preset(_: JNIEnv, _: JClass, i: i32) -> i32 {
    match i {
        1 => Options::RED,
        2 => Options::BLUE,
        _ => Options::DEFAULT,
    }
    .encode() as i32
}

#[no_mangle]
pub extern "system" fn Java_dev_matrixscr_Rain_atlas(
    env: JNIEnv,
    _: JClass,
    buf: JByteBuffer,
) -> f32 {
    let pixels = atlas::raster();
    assert_eq!(env.get_direct_buffer_capacity(&buf).unwrap(), pixels.len());
    unsafe {
        std::ptr::copy_nonoverlapping(
            pixels.as_ptr(),
            env.get_direct_buffer_address(&buf).unwrap(),
            pixels.len(),
        );
    }
    1.0 / (FOV * 0.5).tan()
}

#[no_mangle]
pub extern "system" fn Java_dev_matrixscr_Rain_frame(
    env: JNIEnv,
    _: JClass,
    buf: JByteBuffer,
    aspect: f32,
    bits: i32,
) -> i32 {
    STATE.with(|state| {
        let mut state = state.borrow_mut();
        let (scene, vertices) = &mut *state;
        scene.options = Options::decode(bits as u32);
        scene.advance();
        scene.mesh(aspect, vertices);
        let bytes = vertices.len() * size_of::<Vertex>();
        if bytes > env.get_direct_buffer_capacity(&buf).unwrap() {
            return -(bytes as i32);
        }
        // Vertex is repr(C) with no padding. Java owns this buffer through the draw call.
        unsafe {
            std::ptr::copy_nonoverlapping(
                vertices.as_ptr().cast::<u8>(),
                env.get_direct_buffer_address(&buf).unwrap(),
                bytes,
            );
        }
        vertices.len() as i32
    })
}

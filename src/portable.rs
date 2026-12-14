// The host owns the output surface. Rendering uses packed 0x00RRGGBB pixels.
use super::*;
use std::slice;

struct Player {
    scene: Scene,
    vertices: Vec<Vertex>,
    levels: Vec<Vec<u8>>,
}

impl Player {
    fn new() -> Self {
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .subsec_nanos();
        let mut levels = vec![atlas::raster()];
        for level in 0..3 {
            let side = atlas::SIDE >> level;
            let mut next = Vec::with_capacity(side * side / 4);
            let prev = &levels[level];
            for y in (0..side).step_by(2) {
                for x in (0..side).step_by(2) {
                    let k = y * side + x;
                    let sum = prev[k] as u32
                        + prev[k + 1] as u32
                        + prev[k + side] as u32
                        + prev[k + side + 1] as u32;
                    next.push((sum / 4) as u8);
                }
            }
            levels.push(next);
        }
        Self {
            scene: Scene::configured(seed, Options::DEFAULT),
            vertices: vec![],
            levels,
        }
    }

    fn render(&mut self, pixels: &mut [u32], w: usize, h: usize) {
        pixels.fill(0);
        self.scene.advance();
        self.scene.mesh(w as f32 / h as f32, &mut self.vertices);
        let focal = 0.5 * h as f32 / (0.5 * FOV).tan();
        // Each glyph is a camera-facing square, so both triangles share a
        // single inverse transform, including during barrel rolls.
        for quad in self.vertices.chunks_exact(6) {
            let a = quad[0];
            let b = quad[1];
            let c = quad[2];
            let scale = focal / -a.p[2];
            let x = (a.p[0] + c.p[0]) * 0.5 * scale + w as f32 * 0.5;
            let y = h as f32 * 0.5 - (a.p[1] + c.p[1]) * 0.5 * scale;
            let dx = (b.p[0] - a.p[0]) * scale;
            let dy = (a.p[1] - b.p[1]) * scale;
            let span = dx.abs() + dy.abs();
            let width2 = dx * dx + dy * dy;
            if width2 < 1.0 {
                continue;
            }
            let level = if width2 < 256. {
                3
            } else if width2 < 1024. {
                2
            } else if width2 < 4096. {
                1
            } else {
                0
            };
            let tex = &self.levels[level];
            let side = atlas::SIDE >> level;
            let cell = side / 8;
            let start = (a.uv[0] * side as f32) as usize + (a.uv[1] * side as f32) as usize * side;
            let du = dx * cell as f32 / width2;
            let dv = dy * cell as f32 / width2;
            let x0 = ((x - span * 0.5) as usize).min(w);
            let x1 = ((x + span * 0.5).ceil() as usize).min(w);
            let y0 = ((y - span * 0.5) as usize).min(h);
            let y1 = ((y + span * 0.5).ceil() as usize).min(h);
            let mid = cell as f32 * 0.5;
            let rgb = a.color;
            for j in y0..y1 {
                let py = j as f32 + 0.5 - y;
                let px = x0 as f32 + 0.5 - x;
                let mut u = mid + px * du + py * dv;
                let mut v = mid + py * du - px * dv;
                for dst in &mut pixels[j * w + x0..j * w + x1] {
                    let (s, t) = (u as i32 as usize, v as i32 as usize);
                    u += du;
                    v -= dv;
                    if s >= cell || t >= cell {
                        continue;
                    }
                    let alpha = tex[start + t * side + s] as u32;
                    if alpha == 0 {
                        continue;
                    }
                    let rb = (((rgb & 0xff00ff) * alpha) >> 8) & 0xff00ff;
                    let green = (((rgb & 0xff00) * alpha) >> 8) & 0xff00;
                    // Saturate independently so bright columns can overlap.
                    let mut result = 0;
                    for shift in [0, 8, 16] {
                        result |= (((*dst >> shift) & 255) + (((rb + green) >> shift) & 255))
                            .min(255)
                            << shift;
                    }
                    *dst = result;
                }
            }
        }
    }
}

#[no_mangle]
pub extern "C" fn rain_new() -> *mut std::ffi::c_void {
    Box::into_raw(Box::new(Player::new())).cast()
}
#[no_mangle]
pub extern "C" fn rain_preset(id: u32) -> u32 {
    match id {
        1 => Options::RED,
        2 => Options::BLUE,
        _ => Options::DEFAULT,
    }
    .encode()
}
// Pointers are supplied by the synchronous host callbacks. A player is
// confined to its owning view and the pixel buffer holds w*h words.
#[no_mangle]
pub unsafe extern "C" fn rain_frame(
    ptr: *mut std::ffi::c_void,
    pixels: *mut u32,
    w: u32,
    h: u32,
    options: u32,
) {
    if ptr.is_null() || pixels.is_null() || w == 0 || h == 0 || w > 16384 || h > 16384 {
        return;
    }
    let player = &mut *ptr.cast::<Player>();
    player.scene.options = Options::decode(options);
    player.render(
        slice::from_raw_parts_mut(pixels, w as usize * h as usize),
        w as usize,
        h as usize,
    );
}
#[no_mangle]
pub unsafe extern "C" fn rain_free(ptr: *mut std::ffi::c_void) {
    if !ptr.is_null() {
        drop(Box::from_raw(ptr.cast::<Player>()));
    }
}

#[test]
fn frames_are_visible_and_bounded() {
    let mut player = Player::new();
    player.scene.seed = 17;
    for (w, h) in [(240, 160), (160, 320), (1280, 720)] {
        let mut pixels = vec![0; w * h];
        for preset in [Options::DEFAULT, Options::RED, Options::BLUE] {
            player.scene.options = preset;
            player.render(&mut pixels, w, h);
            assert!(pixels.iter().any(|&c| c != 0));
            assert!(pixels.iter().all(|&c| c <= 0xffffff));
        }
    }
}

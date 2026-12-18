#![cfg_attr(windows, windows_subsystem = "windows")]
#[cfg(target_os = "android")]
mod android;
mod atlas;
mod options;
#[cfg(windows)]
mod windows;
use options::*;
use std::time::Instant;
const FOV: f32 = 1.12;
#[repr(C)]
#[derive(Copy, Clone)]
struct Vertex {
    p: [f32; 3],
    color: u32,
    uv: [f32; 2],
}
struct Random(u32);
impl Random {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.0 >> 8) as f32 / 16777216.
    }
}
fn hash(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846ca68b);
    x ^ (x >> 16)
}
struct Scene {
    seed: u32,
    options: Options,
    clock: Instant,
    time: f64,
    fall: f64,
    travel: f32,
}
impl Scene {
    fn configured(seed: u32, options: Options) -> Self {
        Self {
            seed,
            options,
            clock: Instant::now(),
            time: 0.,
            fall: 0.,
            travel: 0.,
        }
    }
    fn advance(&mut self) {
        let now = Instant::now();
        let dt = now.duration_since(self.clock).as_secs_f32().min(0.12);
        self.clock = now;
        self.step(dt);
    }
    fn step(&mut self, dt: f32) {
        self.time += dt as f64;
        let a = self.options.0;
        let slow = if a[6] == 1 {
            1. - 0.975 * ((self.time * 0.67).sin() * 2.).clamp(0., 1.)
        } else {
            1.
        };
        self.fall += dt as f64 * slow * [0.25, 0.5, 1., 1.5, 2., 3.][a[3]];
        self.travel = (self.travel + dt * [0., 0., 1.05, 2.3, 1.75, 7.][a[5]]) % 36.;
    }
    fn mesh(&self, aspect: f32, vertices: &mut Vec<Vertex>) {
        vertices.clear();
        let [density, size, palette, _, length, camera, effect, _] = self.options.0;
        let t = self.time as f32;
        let (cx, cy, yaw, roll) = match camera {
            0 => (0., 0., 0., 0.),
            1 => (
                2.2 * (t * 0.33).sin(),
                0.6 * (t * 0.2).sin(),
                0.08 * (t * 0.33).cos(),
                0.,
            ),
            3 => (
                3. * (t * 0.62).sin(),
                (t * 0.48).sin(),
                0.28 * (t * 0.62).cos(),
                0.13 * (t * 0.62).sin(),
            ),
            4 => (0., 0., 0., t * 0.22),
            _ => (
                0.72 * (t * 0.35).sin(),
                0.3 * (t * 0.41).cos(),
                0.045 * (t * 0.25).sin(),
                0.,
            ),
        };
        let (sn, cs) = yaw.sin_cos();
        let (sr, cr) = roll.sin_cos();
        let h = (FOV * 0.5).tan();
        let spacing = [0.23, 0.32, 0.43, 0.58, 0.78][size];
        let extent = 36. * h * aspect.max(1.) + 19.;
        let total = (extent * [3.0, 5., 8., 12., 17.][density] * 0.43 / spacing) as usize;
        let mut rng = Random(self.seed);
        for index in 0..total {
            // Each column occupies a fixed x,z position. The camera crosses a looping volume.
            let world_x = (rng.next() * 2. - 1.) * extent;
            let distance = (rng.next() * 36. - self.travel).rem_euclid(36.);
            let x = world_x - cx;
            let mut lateral = cs * x - sn * distance;
            let depth = cs * distance + sn * x;
            let pace = 7. + rng.next() * 16.;
            let offset = rng.next() * 150.;
            let len = ([6., 12., 23., 37., 62.][length] * (0.65 + rng.next() * 0.7)) as i32;
            let gap = (10. + rng.next() * 51.) as i32;
            let brightness = 0.52 + 0.55 * rng.next();
            let highlight = rng.next() < 0.32;
            let direction = if effect == 2 && hash(index as u32) % 100 < 55 {
                -1
            } else {
                1
            };
            let key = hash(index as u32 ^ self.seed);
            if depth < 1. || distance < 1. {
                continue;
            }
            let half = h * depth;
            let (wlim, ylim) = if camera == 4 {
                let r = half * aspect.hypot(1.);
                (r, r)
            } else {
                (half * aspect, half)
            };
            if lateral.abs() > wlim + 2. {
                continue;
            }
            let fog = ((distance - 1.) / 2.6).clamp(0., 1.)
                * ((36. - distance) / 7.).clamp(0., 1.)
                * (1. - 0.023 * distance);
            let strength = fog * brightness;
            let progress = offset as f64 + self.fall * pace as f64;
            let head = progress.floor() as i32;
            let range = ((ylim + cy.abs()) / spacing).ceil() as i32 + 1;
            if effect == 4 && hash(key ^ (t * 9.) as u32) % 12 == 0 {
                lateral += 0.7 * (t * 25.).sin()
            }
            let base = match palette {
                0 => [0.045, 1., 0.34],
                1 => [0.10, 0.68, 1.],
                2 => [1., 0.045, 0.11],
                3 => [1., 0.59, 0.05],
                4 => [0.68, 0.24, 1.],
                _ => {
                    [0., 2.094, 4.188].map(|p| 0.54 + 0.46 * (world_x * 0.16 + p + t * 0.55).sin())
                }
            };
            for row in -range..=range {
                let age = (head - direction * row).rem_euclid(len + gap);
                if age >= len {
                    continue;
                }
                let id = hash(key ^ (row as u32).wrapping_mul(357239));
                let y = -(row as f32) * spacing - cy;
                let mut x = lateral;
                if effect == 3 {
                    x += 0.47 * (0.92 * y + 0.48 * distance - 3. * t).sin()
                }
                let (x, y) = (x * cr - y * sr, x * sr + y * cr);
                if x.abs() > half * aspect + spacing || y.abs() > half + spacing {
                    continue;
                }
                let cycle = (head - direction * row).div_euclid(len + gap);
                let change = if id % 5 == 0 || effect == 4 {
                    (self.fall * 8.) as u32
                } else {
                    0
                };
                let cell = hash(id ^ change.wrapping_mul(4711) ^ (cycle as u32));
                if cell % 17 == 0 && age != 0 {
                    continue;
                }
                let glyph = cell % atlas::COUNT;
                let tail = 1. - age as f32 / len as f32;
                let light =
                    strength * (0.49 + 0.74 * ((id >> 8) & 255) as f32 / 255.) * tail.sqrt();
                let spark = if highlight && age == 0 {
                    1.
                } else if highlight && age == 1 {
                    0.3
                } else {
                    0.
                };
                let color = base.into_iter().fold(255u32, |c, v| {
                    (c << 8) | ((255. * (v * light + spark * fog * 1.28)) as u8 as u32)
                });
                let u = (glyph % 8) as f32 / 8.;
                let v = (glyph / 8) as f32 / 8.;
                let corner = |a: f32, b: f32| {
                    let dx = (a - 0.5) * spacing * 1.1;
                    let dy = (0.5 - b) * spacing * 1.1;
                    Vertex {
                        p: [x + dx * cr - dy * sr, y + dx * sr + dy * cr, -depth],
                        color,
                        uv: [u + a / 8., v + b / 8.],
                    }
                };
                let [a, b, c, d] = [
                    corner(0., 0.),
                    corner(1., 0.),
                    corner(1., 1.),
                    corner(0., 1.),
                ];
                vertices.extend_from_slice(&[a, b, c, a, c, d]);
            }
        }
    }
}
#[cfg(windows)]
fn main() {
    unsafe { windows::run() }
}
#[cfg(not(any(windows, target_os = "android")))]
fn main() {
    let mut s = Scene::configured(17, Options::DEFAULT);
    s.advance();
    let mut v = vec![];
    s.mesh(1.6, &mut v);
    println!("{} visible symbols", v.len() / 6);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn saved_values() {
        for mut o in [Options::DEFAULT, Options::RED, Options::BLUE] {
            for (i, list) in LABELS.iter().enumerate() {
                for j in 0..list.len() {
                    o.0[i] = j;
                    assert_eq!(Options::decode(o.encode()), o);
                }
            }
        }
        assert_eq!(Options::decode(u32::MAX), Options::DEFAULT);
    }
    #[test]
    fn volume_and_effects() {
        let mut scene = Scene::configured(17, Options::DEFAULT);
        let mut v = vec![];
        for camera in 0..6 {
            for effect in 0..5 {
                scene.options.0[5] = camera;
                scene.options.0[6] = effect;
                scene.step(0.1);
                scene.mesh(1.78, &mut v);
                assert!(v.len() > 120 && v.len() % 6 == 0);
                assert!(v.iter().any(|a| a.p[2] < -22.));
                assert!(v.iter().any(|a| a.p[2] > -12.));
                assert!(v.iter().all(|a| a.p.iter().all(|c| c.is_finite())
                    && a.uv.iter().all(|c| (0.0..=1.0).contains(c))));
            }
        }
    }
    #[test]
    fn motion_independent_of_refresh_rate() {
        let mut a = Scene::configured(1, Options::DEFAULT);
        let mut b = Scene::configured(1, Options::DEFAULT);
        for _ in 0..120 {
            a.step(1. / 120.);
        }
        for _ in 0..30 {
            b.step(1. / 30.);
        }
        assert!((a.travel - b.travel).abs() < 0.00001 && (a.fall - b.fall).abs() < 0.00001);
    }
}

// Original strokes on a 9 by 13 grid. Each pair encodes x,y in hexadecimal.
// Horizontal and vertical reversals follow Carl Newton's opening-sequence survey.
pub const SYMBOLS: &str = "日ﾊﾋｼﾂｳｰﾅﾐﾓﾆｻﾜｵﾘﾎﾏｴｷﾑﾃｹﾒｶﾕﾗｾﾈｽﾀﾇ0123456789Z*+:=.<>\"|¦_";
pub const COUNT: u32 = 53;
const PATHS: [&str; 53] = [
    "111b7b7111 1676",
    "240b 548b",
    "11192a8a 1683",
    "0133 0536 1b5874",
    "0114 3144 7286481b",
    "4042 16028276592c",
    "0686",
    "0383 5156391b",
    "2173 2678 1a7c",
    "1171 0585 31394a8a",
    "1272 0a8a",
    "0383 2127 6169381b",
    "16028276592b",
    "0383 616c4b 630a",
    "1117 7179381b",
    "0383 414c 261a 667a",
    "028255 36596b",
    "1272 424a 0a8a",
    "306c 1372 0786",
    "510a8a 668c",
    "1272 0585 4549281c",
    "2105 2383 53592b",
    "71571b 247a",
    "03837b5b 41462a0b",
    "12726a 0a8a",
    "1171 0484783b",
    "058376 212a3b8b",
    "3142 1283541a 474c 568a",
    "1272571b 568b",
    "4105 3282581c 2668",
    "1282561b 257a",
    "3112183b5b78735131 1764",
    "23414b 2b6b",
    "1331517375281b7b",
    "1171445677795b2b19",
    "616c 610878",
    "7111164677795b2b19",
    "612314193b5b79775616",
    "1171452b",
    "311314366674735131 3618193b5b79786636",
    "77161413315173785b2b",
    "11711b7b",
    "424a 1379 7319",
    "0686 424a",
    "4344 4849",
    "0484 0888",
    "4a4b",
    "72467a",
    "12861a",
    "2124 6164",
    "414b",
    "4145 474b",
    "0b8b",
];
pub const SIDE: usize = 512;
pub fn raster() -> Vec<u8> {
    debug_assert_eq!(SYMBOLS.chars().count(), COUNT as usize);
    let mut out = vec![0; SIDE * SIDE];
    for (id, path) in PATHS.iter().enumerate() {
        let mut dist = [999f32; 4096];
        for stroke in path.split_whitespace() {
            let mut last: Option<(f32, f32)> = None;
            for xy in stroke.as_bytes().chunks_exact(2) {
                let digit = |a: u8| (a as char).to_digit(16).unwrap() as f32;
                let mut x = digit(xy[0]);
                let mut y = digit(xy[1]);
                if (1..=30).contains(&id) || matches!(id, 33 | 36 | 40) {
                    x = 8. - x
                }
                if matches!(id, 34 | 37) {
                    y = 12. - y
                }
                let (x, y) = (16. + 4. * x, 8. + 4. * y);
                if let Some((a, b)) = last {
                    let (dx, dy): (f32, f32) = (x - a, y - b);
                    for (n, d) in dist.iter_mut().enumerate() {
                        let (px, py) = ((n % 64) as f32 + 0.5 - a, (n / 64) as f32 + 0.5 - b);
                        let u = ((px * dx + py * dy) / (dx * dx + dy * dy).max(0.01)).clamp(0., 1.);
                        *d = d.min((px - dx * u).powi(2) + (py - dy * u).powi(2));
                    }
                }
                last = Some((x, y));
            }
        }
        for (n, d) in dist.into_iter().enumerate() {
            let r = d.sqrt();
            let core = (2.85 - r).clamp(0., 1.);
            let halo = 0.29 * (-d / 29.).exp() + 0.065 * (-d / 100.).exp();
            out[(id / 8 * 64 + n / 64) * SIDE + id % 8 * 64 + n % 64] =
                ((core + halo) * 255.) as u8;
        }
    }
    out
}
#[test]
fn complete() {
    assert_eq!(SYMBOLS.chars().count(), PATHS.len());
    let m = raster();
    for i in 0..53 {
        assert!((0..4096).any(|n| m[(i / 8 * 64 + n / 64) * SIDE + i % 8 * 64 + n % 64] == 255));
    }
}

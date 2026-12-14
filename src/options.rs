pub const LABELS: [&[&str]; 7] = [
    &["Sparse", "Light", "Classic", "Heavy", "Downpour"],
    &["Tiny", "Small", "Medium", "Large", "Giant"],
    &[
        "Matrix green",
        "Ice blue",
        "Crimson",
        "Amber",
        "Ultraviolet",
        "Chroma",
    ],
    &["0.25x", "0.5x", "1x", "1.5x", "2x", "3x"],
    &["Sparks", "Short", "Classic", "Long", "Endless"],
    &[
        "Still",
        "Drift",
        "Fly through",
        "Slalom",
        "Barrel roll",
        "Warp drive",
    ],
    &["Classic", "Bullet time", "Updraft", "Shockwave", "Glitch"],
];
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct Options(pub [usize; 8]);
impl Options {
    pub const DEFAULT: Self = Self([2, 2, 0, 2, 2, 2, 0, 1]);
    pub const RED: Self = Self([2, 3, 2, 3, 2, 5, 3, 1]);
    pub const BLUE: Self = Self([1, 3, 1, 1, 3, 1, 1, 1]);
    pub fn decode(bits: u32) -> Self {
        let a = std::array::from_fn(|i| ((bits >> (4 * i)) & 15) as usize);
        if a[7] > 1 || LABELS.iter().enumerate().any(|(i, l)| a[i] >= l.len()) {
            Self::DEFAULT
        } else {
            Self(a)
        }
    }
    pub fn encode(self) -> u32 {
        self.0
            .iter()
            .rev()
            .fold(0, |bits, &x| (bits << 4) | x as u32)
    }
}

//! swapper-dota-2 weights table (build 6shb-62fce3).

pub const BUILD: &str = "6shb-62fce3";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 7),
    ("utils", 8),
    ("misc", 6),
];

pub fn active(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// 2u3w-1860

//! swapper-dota-2 weights table (build 6shb-62fce3).

pub const BUILD: &str = "6shb-62fce3";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 5),
    ("utils", 2),
    ("misc", 1),
];

pub fn heavy(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// d9a8-4d83

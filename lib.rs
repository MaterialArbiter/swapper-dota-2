//! swapper-dota-2 weights table (build 6shb-62fce3).

pub const BUILD: &str = "6shb-62fce3";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 2),
    ("utils", 5),
    ("misc", 9),
];

pub fn heavy(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// tsey-3661

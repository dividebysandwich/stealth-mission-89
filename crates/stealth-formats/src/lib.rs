pub mod era;
pub mod font;
pub mod span;
pub mod terrain;
pub mod wld;

pub use era::{Era, Years, native_period};
pub use span::Span;

/// The classic theaters' ids, also their asset file names.
pub const THEATERS: [&str; 9] = [
    "libya",
    "persian_gulf",
    "north_cape",
    "central_europe",
    "vietnam",
    "middle_east",
    "desert_storm",
    "cuba",
    "korea",
];

/// A theater's size by its id: the builder's `SPAN` of its region (`tools/theater/regions`), as
/// its theater file's grid has it. Classic unless listed.
pub fn theater_span(id: &str) -> Span {
    match id.to_ascii_lowercase().as_str() {
        "ukraine" | "gulf_of_finland" | "suwalki" => Span(2),
        _ => Span::CLASSIC,
    }
}

/// The size of the theater with this index in [`ALL_THEATERS`] (classic for one not there).
pub fn theater_span_at(index: usize) -> Span {
    ALL_THEATERS.get(index).map_or(Span::CLASSIC, |id| theater_span(id))
}

/// All theater ids: the nine classic theaters, then the newer ones.
pub const ALL_THEATERS: [&str; 12] = [
    "libya",
    "persian_gulf",
    "north_cape",
    "central_europe",
    "vietnam",
    "middle_east",
    "desert_storm",
    "cuba",
    "korea",
    "ukraine",
    "gulf_of_finland",
    "suwalki",
];

/// The theaters whose enemy launches attack drones (Geran) from launch sites: the drone
/// defense missions and the campaign's drone waves.
pub const DRONE_THEATERS: [&str; 3] = ["ukraine", "gulf_of_finland", "suwalki"];

/// Whether theater `code` has attack drones (see [`DRONE_THEATERS`]).
pub fn drone_theater(code: &str) -> bool {
    DRONE_THEATERS.iter().any(|t| t.eq_ignore_ascii_case(code))
}

/// The destroyer tile shape of each theater library with one (`kinds.destroyer` in
/// `tools/theater/libraries/<id>.json`) and whether its ships' bows point north: the escorts
/// of the carrier groups, drawn as Arleigh Burkes from [`BURKE_YEARS`] on.
pub const DESTROYER_SHAPES: [(&str, u8, bool); 8] = [
    ("cuba", 18, false),
    ("korea", 18, true),
    ("vietnam", 18, false),
    ("libya", 69, false),
    ("persian_gulf", 76, true),
    ("desert_storm", 76, true),
    ("middle_east", 76, true),
    ("north_cape", 64, false),
];

/// The destroyer tile shape of theater library `code`, if it has one, and whether the
/// theater's ships point north (as its carrier: `tools/models/carrier.py` `CARRIERS`), else
/// south.
pub fn destroyer_shape(code: &str) -> Option<(u8, bool)> {
    DESTROYER_SHAPES.iter().find(|t| t.0.eq_ignore_ascii_case(code)).map(|t| (t.1, t.2))
}

/// The Arleigh Burke class is in service.
pub const BURKE_YEARS: Years = Years::since(1991);

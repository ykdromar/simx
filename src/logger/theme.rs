use colored::{ColoredString, Colorize};

// Central color palette
pub const ACCENT: (u8, u8, u8) = (70, 220, 200);
pub const HEADING: (u8, u8, u8) = (90, 190, 245);
pub const MUTED: (u8, u8, u8) = (120, 145, 165);
pub const SUCCESS: (u8, u8, u8) = (65, 225, 155);
pub const WARNING: (u8, u8, u8) = (245, 185, 70);
pub const DANGER: (u8, u8, u8) = (250, 115, 115);

pub const BANNER_GRADIENT: [(u8, u8, u8); 6] = [
    (65, 225, 155),
    (65, 220, 180),
    (75, 210, 210),
    (90, 190, 240),
    (120, 170, 250),
    (150, 155, 255),
];

pub fn color(text: &str, rgb: (u8, u8, u8)) -> ColoredString {
    text.truecolor(rgb.0, rgb.1, rgb.2)
}

pub fn color_bold(text: &str, rgb: (u8, u8, u8)) -> ColoredString {
    color(text, rgb).bold()
}

pub fn accent(text: &str) -> ColoredString {
    color(text, ACCENT)
}

pub fn accent_bold(text: &str) -> ColoredString {
    color_bold(text, ACCENT)
}

pub fn heading_bold(text: &str) -> ColoredString {
    color_bold(text, HEADING)
}

pub fn muted(text: &str) -> ColoredString {
    color(text, MUTED)
}

pub fn success_bold(text: &str) -> ColoredString {
    color_bold(text, SUCCESS)
}

pub fn warning_bold(text: &str) -> ColoredString {
    color_bold(text, WARNING)
}

pub fn danger_bold(text: &str) -> ColoredString {
    color_bold(text, DANGER)
}
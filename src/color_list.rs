//! # List of colors used for block's color.
//!
//! Here I define a list of colors that will be used for block's color. There are
//! total 15 colors from Ratatui. I exclude black color, because it mostly can't
//! be seen by player in the terminal screen.

use ratatui::style::Color;

/// List of colors.
pub const COLOR_LIST: [Color; 15] = [
    Color::Red,
    Color::Green,
    Color::Yellow,
    Color::Blue,
    Color::Magenta,
    Color::Cyan,
    Color::Gray,
    Color::DarkGray,
    Color::LightRed,
    Color::LightGreen,
    Color::LightYellow,
    Color::LightBlue,
    Color::LightMagenta,
    Color::LightCyan,
    Color::White,
];

use std::borrow::Cow;

use log::Level;

const COLORS_REGEX: &str = r"(?:&[0-9a-z]{1})";

// https://minecraft.fandom.com/wiki/Formatting_codes

#[derive(Copy, Clone)]
pub enum Color {
    Reset,
    Black,
    DarkBlue,
    DarkGreen,
    DarkAqua,
    DarkRed,
    DarkPurple,
    Gold,
    Gray,
    DarkGray,
    Blue,
    Green,
    HunterGreen,
    Aqua,
    Red,
    LightPurple,
    Yellow,
    White,

    Thistle,
    Plum,
    Violet,
    Magenta,
    Pink,
    Orchid,
    Fuchsia,
    MediumOrchid,
    MediumPurple,
    Coral,
    Orange,
}

impl Color {
    pub fn iter() -> impl Iterator<Item = Color> {
        [
            Color::Black,
            Color::DarkRed,
            Color::Red,
            Color::Coral,
            Color::Orange,
            Color::Gold,
            Color::Yellow,
            Color::Green,
            Color::DarkGreen,
            Color::HunterGreen,
            Color::DarkAqua,
            Color::Aqua,
            Color::Blue,
            Color::DarkBlue,
            Color::LightPurple,
            Color::DarkPurple,
            Color::Thistle,
            Color::Plum,
            Color::Violet,
            Color::Magenta,
            Color::Pink,
            Color::Orchid,
            Color::Fuchsia,
            Color::MediumOrchid,
            Color::MediumPurple,
            Color::White,
            Color::Gray,
            Color::DarkGray,
        ]
        .into_iter()
    }

    pub fn to_str(&self) -> &'static str {
        match *self {
            Color::Reset => "reset",
            Color::Black => "black",
            Color::DarkBlue => "dark_blue",
            Color::DarkGreen => "dark_green",
            Color::DarkAqua => "dark_aqua",
            Color::DarkRed => "dark_red",
            Color::DarkPurple => "dark_purple",
            Color::Gold => "gold",
            Color::Gray => "gray",
            Color::DarkGray => "dark_gray",
            Color::Blue => "blue",
            Color::Green => "green",
            Color::HunterGreen => "hunter_green",
            Color::Aqua => "aqua",
            Color::Red => "red",
            Color::LightPurple => "light_purple",
            Color::Yellow => "yellow",
            Color::White => "white",
            Color::Thistle => "thistle",
            Color::Plum => "plum",
            Color::Violet => "violet",
            Color::Magenta => "magenta",
            Color::Pink => "pink",
            Color::Orchid => "orchid",
            Color::Fuchsia => "fuchsia",
            Color::MediumOrchid => "medium_orchid",
            Color::MediumPurple => "medium_purple",
            Color::Coral => "coral",
            Color::Orange => "orange",
        }
    }

    pub fn to_code(&self) -> &'static str {
        match *self {
            Color::Reset => "&r",
            Color::Black => "&0",
            Color::DarkBlue => "&1",
            Color::DarkGreen => "&2",
            Color::DarkAqua => "&3",
            Color::DarkRed => "&4",
            Color::DarkPurple => "&5",
            Color::Gold => "&6",
            Color::Gray => "&7",
            Color::DarkGray => "&8",
            Color::Blue => "&9",
            Color::Green => "&a",
            Color::Aqua => "&b",
            Color::Red => "&c",
            Color::LightPurple => "&d",
            Color::Yellow => "&e",
            Color::White => "&f",
            Color::Violet => "&g",
            Color::HunterGreen => "&h",
            Color::Magenta => "&l",
            Color::Pink => "&m",
            Color::Coral => "&o",
            Color::Orange => "&s",
            Color::Thistle => "&p",
            Color::Plum => "&q",
            Color::Orchid => "&u",
            Color::Fuchsia => "&v",
            Color::MediumOrchid => "&w",
            Color::MediumPurple => "&x",
        }
    }

    pub fn from_str(origin: &str) -> Option<Color> {
        let color = match origin {
            "&r" => Color::Reset,
            "&0" => Color::Black,
            "&4" => Color::DarkRed,
            "&c" => Color::Red,
            "&o" => Color::Coral,
            "&s" => Color::Orange,
            "&6" => Color::Gold,
            "&e" => Color::Yellow,
            "&a" => Color::Green,
            "&2" => Color::DarkGreen,
            "&h" => Color::HunterGreen,
            "&b" => Color::Aqua,
            "&3" => Color::DarkAqua,
            "&9" => Color::Blue,
            "&1" => Color::DarkBlue,
            "&d" => Color::LightPurple,
            "&5" => Color::DarkPurple,
            "&g" => Color::Violet,
            "&l" => Color::Magenta,
            "&m" => Color::Pink,
            "&p" => Color::Thistle,
            "&q" => Color::Plum,
            "&u" => Color::Orchid,
            "&v" => Color::Fuchsia,
            "&w" => Color::MediumOrchid,
            "&x" => Color::MediumPurple,

            "&f" => Color::White,
            "&7" => Color::Gray,
            "&8" => Color::DarkGray,
            _ => return None,
        };
        Some(color)
    }

    pub fn to_terminal_code(&self) -> Cow<'static, str> {
        match *self {
            Color::Reset => "0".into(),
            Color::Black => "38;2;0;0;0".into(),
            Color::DarkBlue => "38;2;0;0;170".into(),
            Color::DarkGreen => "38;2;0;170;0".into(),
            Color::HunterGreen => "38;2;53;94;59".into(),
            Color::DarkAqua => "38;2;0;170;170".into(),
            Color::DarkRed => "38;2;170;0;0".into(),
            Color::DarkPurple => "38;2;170;0;170".into(),
            Color::Gold => "38;2;255;170;0".into(),
            Color::Gray => "38;2;170;170;170".into(),
            Color::DarkGray => "38;2;102;102;102".into(),
            Color::Blue => "38;2;85;85;255".into(),
            Color::Green => "38;2;85;255;85".into(),
            Color::Aqua => "38;2;85;255;255".into(),
            Color::Red => "38;2;255;85;85".into(),
            Color::LightPurple => "38;2;255;85;255".into(),
            Color::Yellow => "38;2;255;255;85".into(),
            Color::White => "38;2;255;255;255".into(),

            Color::Violet => "38;2;138;92;246".into(),
            Color::Magenta => "38;2;168;85;210".into(),
            Color::Pink => "38;2;200;100;170".into(),
            Color::Coral => "38;2;235;130;120".into(),
            Color::Orange => "38;2;255;170;80".into(),
            Color::Thistle => "38;2;216;191;216".into(),
            Color::Plum => "38;2;221;160;221".into(),
            Color::Orchid => "38;2;218;112;214".into(),
            Color::Fuchsia => "38;2;255;0;255".into(),
            Color::MediumOrchid => "38;2;186;85;211".into(),
            Color::MediumPurple => "38;2;147;112;219".into(),
        }
    }

    pub fn to_terminal(&self) -> String {
        format!("\x1b[0;{}m", self.to_terminal_code())
    }

    pub fn to_godot_tag(&self) -> Cow<'static, str> {
        match *self {
            Color::Reset => "[/color]".into(),
            Color::Black => "[color=#000000]".into(),
            Color::DarkBlue => "[color=#0000AA]".into(),
            Color::DarkGreen => "[color=#00AA00]".into(),
            Color::HunterGreen => "[color=#355E3B]".into(),
            Color::DarkAqua => "[color=#00AAAA]".into(),
            Color::DarkRed => "[color=#AA0000]".into(),
            Color::DarkPurple => "[color=#AA00AA]".into(),
            Color::Gold => "[color=#FFAA00]".into(),
            Color::Gray => "[color=#AAAAAA]".into(),
            Color::DarkGray => "[color=#666666]".into(),
            Color::Blue => "[color=#5555FF]".into(),
            Color::Green => "[color=#55FF55]".into(),
            Color::Aqua => "[color=#55FFFF]".into(),
            Color::Red => "[color=#FF5555]".into(),
            Color::LightPurple => "[color=#FF55FF]".into(),
            Color::Yellow => "[color=#FFFF55]".into(),
            Color::White => "[color=#FFFFFF]".into(),

            Color::Violet => "[color=#8A5CF6]".into(),
            Color::Magenta => "[color=#A855D2]".into(),
            Color::Pink => "[color=#C864AA]".into(),
            Color::Coral => "[color=#EB8278]".into(),
            Color::Orange => "[color=#FFAA50]".into(),
            Color::Thistle => "[color=#D8BFD8]".into(),
            Color::Plum => "[color=#DDA0DD]".into(),
            Color::Orchid => "[color=#DA70D6]".into(),
            Color::Fuchsia => "[color=#FF00FF]".into(),
            Color::MediumOrchid => "[color=#BA55D3]".into(),
            Color::MediumPurple => "[color=#9370DB]".into(),
        }
    }
}

pub fn parse_to_terminal_colors(origin: &String) -> String {
    let mut result = origin.clone();
    let re = regex::Regex::new(COLORS_REGEX).unwrap();

    let mut offset = 0;
    for c in re.find_iter(&origin) {
        if c.start() + offset >= 1 {
            let pre = result.as_bytes()[c.start() - 1 + offset] as char;
            if pre == '\\' {
                result.remove(c.start() - 1 + offset);
                offset -= 1;
                continue;
            }
        }

        let replace_str = match Color::from_str(c.as_str()) {
            Some(c) => c.to_terminal(),
            None => continue,
        };
        result.replace_range(c.start() + offset..c.end() + offset, &replace_str);
        offset += replace_str.len() - c.as_str().len();
    }
    format!("{}{}", result, Color::Reset.to_terminal())
}

pub fn parse_to_console_godot(origin: &String) -> String {
    let re = regex::Regex::new(COLORS_REGEX).unwrap();
    let mut result = String::with_capacity(origin.len());
    let mut cursor = 0;
    let mut color_open = false;

    for code in re.find_iter(origin) {
        result.push_str(&origin[cursor..code.start()]);
        cursor = code.end();

        if result.ends_with('\\') {
            result.pop();
            result.push_str(code.as_str());
            continue;
        }

        let Some(color) = Color::from_str(code.as_str()) else {
            result.push_str(code.as_str());
            continue;
        };

        if color_open {
            result.push_str("[/color]");
            color_open = false;
        }
        if !matches!(color, Color::Reset) {
            result.push_str(&color.to_godot_tag());
            color_open = true;
        }
    }

    result.push_str(&origin[cursor..]);
    if color_open {
        result.push_str("[/color]");
    }
    result
}

pub fn get_log_level_color(level: &Level) -> Cow<'static, str> {
    match level {
        Level::Error => "&c".into(),
        Level::Warn => "&6".into(),
        Level::Info => "&a".into(),
        Level::Debug => "&e".into(),
        Level::Trace => "&8".into(),
    }
}

#[cfg(test)]
mod tests {
    use crate::utils::colors::parse_to_console_godot;

    use super::parse_to_terminal_colors;

    #[test]
    fn test_terminal_colors() {
        let r = parse_to_terminal_colors(&"&5magenta_blue-&1_skeep-\\&2_gold-&6_red-&4_test".to_string());
        assert_eq!(
            r,
            "\u{1b}[0;38;2;170;0;170mmagenta_blue-\u{1b}[0;38;2;0;0;170m_skeep-&2_gold-\u{1b}[0;38;2;255;170;0m_red-\u{1b}[0;38;2;170;0;0m_test\u{1b}[0;0m"
                .to_string()
        );
    }

    #[test]
    fn test_to_godot() {
        let r = parse_to_console_godot(&"time: &8main &aINFO&r: text".to_string());
        assert_eq!(
            r,
            "time: [color=#666666]main [/color][color=#55FF55]INFO[/color]: text".to_string()
        );
    }
}

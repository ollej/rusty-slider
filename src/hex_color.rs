use colorsys::Rgb;
use macroquad::prelude::{Color, WHITE};
use nanoserde::DeJson;

#[derive(DeJson)]
#[nserde(transparent)]
pub struct HexColor(String);

impl HexColor {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<String> for HexColor {
    fn from(value: String) -> Self {
        HexColor(value.into())
    }
}

impl From<&str> for HexColor {
    fn from(value: &str) -> Self {
        HexColor(value.into())
    }
}

impl From<HexColor> for Color {
    fn from(color: HexColor) -> Color {
        Color::from(&color)
    }
}
impl From<&HexColor> for Color {
    fn from(color: &HexColor) -> Color {
        Rgb::from_hex(color.as_str()).map_or(WHITE, |rgb| {
            let [r, g, b] = rgb.to_u8();
            Color::from_rgba(r, g, b, 255)
        })
    }
}

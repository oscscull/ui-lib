use macroquad::prelude::Color;
use crate::tree::Spacing;

#[derive(Debug, Clone)]
pub struct ButtonStyle {
    pub font_size: f32,
    pub padding: Spacing,
    pub background_color: Color,
    pub hover_color: Color,
    pub border_color: Color,
    pub border_width: f32,
    pub text_color: Color,
}

impl Default for ButtonStyle {
    fn default() -> Self {
        Self {
            font_size: 20.0,
            padding: Spacing::uniform(20.0, 10.0),
            background_color: Color::new(0.3, 0.3, 0.4, 1.0),
            hover_color: Color::new(0.4, 0.4, 0.5, 1.0),
            border_color: Color::new(1.0, 1.0, 1.0, 1.0),
            border_width: 2.0,
            text_color: Color::new(1.0, 1.0, 1.0, 1.0),
        }
    }
}

#[derive(Debug, Clone)]
pub struct TextStyle {
    pub font_size: f32,
    pub color: Color,
}

impl Default for TextStyle {
    fn default() -> Self {
        Self {
            font_size: 16.0,
            color: Color::new(1.0, 1.0, 1.0, 1.0),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Theme {
    pub button: ButtonStyle,
    pub text: TextStyle,
}
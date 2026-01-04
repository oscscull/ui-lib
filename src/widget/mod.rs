pub mod button;
pub mod panel;
pub mod text;

use crate::tree::{Size, Spacing};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlexDirection {
    Row,
    Column,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JustifyContent {
    Start,
    End,
    Center,
    SpaceBetween,
    SpaceAround,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlignItems {
    Start,
    End,
    Center,
    Stretch,
}

#[derive(Debug, Clone)]
pub struct LayoutProps {
    pub width: Size,
    pub height: Size,
    pub padding: Spacing,
    pub margin: Spacing,
}

impl Default for LayoutProps {
    fn default() -> Self {
        Self {
            width: Size::Auto,
            height: Size::Auto,
            padding: Spacing::default(),
            margin: Spacing::default(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct FlexContainer {
    pub direction: FlexDirection,
    pub justify: JustifyContent,
    pub align: AlignItems,
    pub gap: f32,
}

impl Default for FlexContainer {
    fn default() -> Self {
        Self {
            direction: FlexDirection::Column,
            justify: JustifyContent::Start,
            align: AlignItems::Start,
            gap: 0.0,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Children(pub Vec<hecs::Entity>);

// Interaction state components
#[derive(Debug, Clone, Copy)]
pub struct Clicked;

#[derive(Debug, Clone, Copy)]
pub struct Hovered;

#[derive(Debug, Clone)]
pub struct ComputedLayout {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}
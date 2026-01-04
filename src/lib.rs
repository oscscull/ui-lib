pub mod input;
pub mod layout;
pub mod render;
pub mod style;
pub mod tree;
pub mod widget;

pub use tree::{UIManager, Size, Spacing};
pub use widget::{FlexDirection, JustifyContent, AlignItems};
pub use style::{Theme, ButtonStyle, TextStyle};

// Re-export hecs Entity for convenience
pub use hecs::Entity;
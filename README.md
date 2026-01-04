# UI Library for Macroquad

A lightweight, flexbox-based UI library for [macroquad](https://github.com/not-fl3/macroquad) with minimal dependencies and a declarative API.

## Features

- **Flexbox Layout** - Familiar Row/Column layouts with justify and align properties
- **Minimal Dependencies** - Only depends on macroquad and hecs
- **Declarative API** - Builder pattern for clean, readable UI code
- **Themeable** - Customizable styles for buttons, text, and panels
- **Intrinsic Sizing** - Widgets size to their content automatically
- **No Magic Numbers** - Only padding/margin/gap use fixed sizes, everything else uses Auto or Flex

## Quick Start

```rust
use macroquad::prelude::*;
use ui::{UIManager, FlexDirection, Size, Spacing, AlignItems};

#[macroquad::main("My App")]
async fn main() {
    let mut ui = UIManager::new();

    // Build UI
    let button = ui.button("Click Me").build();
    
    let panel = ui.panel()
        .flex_direction(FlexDirection::Column)
        .align(AlignItems::Center)
        .gap(10.0)
        .padding(Spacing::all(20.0))
        .child(button)
        .build();

    ui.add_root(panel);

    loop {
        clear_background(BLACK);

        // Update and render
        ui.update(screen_width(), screen_height());
        ui.render();

        // Check interactions
        if ui.clicked(button) {
            println!("Button clicked!");
        }

        ui.clear_interaction_state();
        next_frame().await;
    }
}
```

## Core Concepts

### Size Types

- **`Size::Auto`** - Size based on content (intrinsic sizing)
- **`Size::Flex(factor)`** - Take a portion of available space
- **`Size::Fixed(pixels)`** - Only used for padding, margin, gap

### Layout

Panels use flexbox layout with familiar properties:

```rust
ui.panel()
    .flex_direction(FlexDirection::Column)  // or Row
    .justify(JustifyContent::Center)        // main axis alignment
    .align(AlignItems::Stretch)             // cross axis alignment
    .gap(10.0)                              // space between children
    .padding(Spacing::all(20.0))            // internal padding
```

### Widgets

**Button**
```rust
let btn = ui.button("Label")
    .id("my-button")
    .style(ButtonStyle { /* ... */ })
    .build();
```

**Text**
```rust
let text = ui.text("Hello World")
    .style(TextStyle {
        font_size: 24.0,
        color: WHITE,
    })
    .build();
```

**Panel**
```rust
let panel = ui.panel()
    .background_color(Color::new(0.2, 0.2, 0.3, 1.0))
    .border(WHITE, 2.0)
    .child(widget1)
    .child(widget2)
    .build();
```

### Themes

Create a custom theme for consistent styling:

```rust
let theme = Theme {
    button: ButtonStyle {
        font_size: 20.0,
        padding: Spacing::uniform(20.0, 10.0),
        background_color: Color::new(0.2, 0.3, 0.4, 1.0),
        hover_color: Color::new(0.3, 0.4, 0.5, 1.0),
        border_color: WHITE,
        border_width: 2.0,
        text_color: WHITE,
    },
    text: TextStyle {
        font_size: 16.0,
        color: WHITE,
    },
};

let mut ui = UIManager::with_theme(theme);
```

### Interaction

Query widgets using entity handles or string IDs:

```rust
// Using entity handle
let btn = ui.button("Click").build();
if ui.clicked(btn) { /* ... */ }

// Using string ID
let btn = ui.button("Click").id("my-btn").build();
if ui.clicked("my-btn") { /* ... */ }

// Check hover state
if ui.hovered(btn) { /* ... */ }
```

## Examples

Run the comprehensive showcase:

```bash
cargo run --example demo
```

The showcase demonstrates:
- Alignment options (Start, Center, End, Stretch)
- Justify content (SpaceBetween)
- Custom button styles
- Flex sizing for equal distribution
- Panel backgrounds and borders
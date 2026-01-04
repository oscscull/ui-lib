use macroquad::prelude::*;
use ui::{
    UIManager, FlexDirection, Size, Spacing, JustifyContent, AlignItems,
    Theme, ButtonStyle, TextStyle,
};

enum Screen {
    MainMenu,
    Showcase,
}

#[macroquad::main("UI Demo")]
async fn main() {
    // Create a custom theme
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

    let mut current_screen = Screen::MainMenu;

    loop {
        clear_background(Color::new(0.1, 0.1, 0.15, 1.0));

        match current_screen {
            Screen::MainMenu => {
                if show_main_menu(&theme) {
                    current_screen = Screen::Showcase;
                }
            }
            Screen::Showcase => {
                if show_showcase(&theme) {
                    current_screen = Screen::MainMenu;
                }
            }
        }

        next_frame().await;
    }
}

fn show_main_menu(theme: &Theme) -> bool {
    let mut ui = UIManager::with_theme(theme.clone());

    let title_style = TextStyle {
        font_size: 48.0,
        color: Color::new(0.9, 0.9, 1.0, 1.0),
    };

    let title = ui.text("Main Menu")
        .style(title_style)
        .build();

    let showcase_btn = ui.button("View Showcase")
        .id("showcase")
        .build();

    let quit_btn = ui.button("Quit")
        .id("quit")
        .build();

    let menu_inner = ui.panel()
        .flex_direction(FlexDirection::Column)
        .align(AlignItems::Stretch)
        .gap(15.0)
        .padding(Spacing::all(30.0))
        .width(Size::Auto)
        .height(Size::Auto)
        .child(title)
        .child(showcase_btn)
        .child(quit_btn)
        .build();

    let menu = ui.panel()
        .width(Size::Flex(1.0))
        .height(Size::Flex(1.0))
        .flex_direction(FlexDirection::Row)
        .justify(JustifyContent::Center)
        .align(AlignItems::Center)
        .child(menu_inner)
        .build();

    ui.add_root(menu);

    ui.update(screen_width(), screen_height());
    ui.render();

    let go_to_showcase = ui.clicked("showcase");
    
    if ui.clicked("quit") {
        std::process::exit(0);
    }

    ui.clear_interaction_state();
    
    go_to_showcase
}

fn show_showcase(theme: &Theme) -> bool {
    let mut ui = UIManager::with_theme(theme.clone());

    // Title
    let title = ui.text("UI Showcase")
        .style(TextStyle {
            font_size: 32.0,
            color: Color::new(0.9, 0.9, 1.0, 1.0),
        })
        .build();

    // Section 1: Alignment Demo
    let align_title = ui.text("Alignment: Start, Center, End, Stretch")
        .style(TextStyle {
            font_size: 18.0,
            color: Color::new(0.8, 0.8, 0.9, 1.0),
        })
        .build();

    let align_start = ui.button("Start").build();
    let align_center = ui.button("Center").build();
    let align_end = ui.button("End").build();

    let align_panel_start = ui.panel()
        .flex_direction(FlexDirection::Column)
        .align(AlignItems::Start)
        .width(Size::Fixed(150.0))
        .height(Size::Auto)
        .gap(5.0)
        .padding(Spacing::all(10.0))
        .background_color(Color::new(0.15, 0.15, 0.2, 0.8))
        .border(Color::new(0.3, 0.3, 0.4, 1.0), 1.0)
        .child(align_start)
        .build();

    let align_panel_center = ui.panel()
        .flex_direction(FlexDirection::Column)
        .align(AlignItems::Center)
        .width(Size::Fixed(150.0))
        .height(Size::Auto)
        .gap(5.0)
        .padding(Spacing::all(10.0))
        .background_color(Color::new(0.15, 0.15, 0.2, 0.8))
        .border(Color::new(0.3, 0.3, 0.4, 1.0), 1.0)
        .child(align_center)
        .build();

    let align_panel_end = ui.panel()
        .flex_direction(FlexDirection::Column)
        .align(AlignItems::End)
        .width(Size::Fixed(150.0))
        .height(Size::Auto)
        .gap(5.0)
        .padding(Spacing::all(10.0))
        .background_color(Color::new(0.15, 0.15, 0.2, 0.8))
        .border(Color::new(0.3, 0.3, 0.4, 1.0), 1.0)
        .child(align_end)
        .build();

    let align_row = ui.panel()
        .flex_direction(FlexDirection::Row)
        .gap(10.0)
        .child(align_panel_start)
        .child(align_panel_center)
        .child(align_panel_end)
        .build();

    // Section 2: Justify Content Demo
    let justify_title = ui.text("Justify: Start, Center, End, SpaceBetween")
        .style(TextStyle {
            font_size: 18.0,
            color: Color::new(0.8, 0.8, 0.9, 1.0),
        })
        .build();

    let j1 = ui.button("A").build();
    let j2 = ui.button("B").build();
    let j3 = ui.button("C").build();

    let justify_panel = ui.panel()
        .flex_direction(FlexDirection::Row)
        .justify(JustifyContent::SpaceBetween)
        .padding(Spacing::all(10.0))
        .background_color(Color::new(0.15, 0.15, 0.2, 0.8))
        .border(Color::new(0.3, 0.3, 0.4, 1.0), 1.0)
        .child(j1)
        .child(j2)
        .child(j3)
        .build();

    // Section 3: Custom Styles
    let style_title = ui.text("Custom Button Styles")
        .style(TextStyle {
            font_size: 18.0,
            color: Color::new(0.8, 0.8, 0.9, 1.0),
        })
        .build();

    let red_btn = ui.button("Red Button")
        .style(ButtonStyle {
            background_color: Color::new(0.6, 0.2, 0.2, 1.0),
            hover_color: Color::new(0.7, 0.3, 0.3, 1.0),
            ..theme.button.clone()
        })
        .build();

    let green_btn = ui.button("Green Button")
        .style(ButtonStyle {
            background_color: Color::new(0.2, 0.6, 0.2, 1.0),
            hover_color: Color::new(0.3, 0.7, 0.3, 1.0),
            ..theme.button.clone()
        })
        .build();

    let style_row = ui.panel()
        .flex_direction(FlexDirection::Row)
        .gap(10.0)
        .child(red_btn)
        .child(green_btn)
        .build();

    // Section 4: Flex sizing
    let flex_title = ui.text("Flex Sizing: Flex(1.0) for equal width")
        .style(TextStyle {
            font_size: 18.0,
            color: Color::new(0.8, 0.8, 0.9, 1.0),
        })
        .build();

    let flex1_inner = ui.button("Flex 1")
        .build();
    
    let flex2_inner = ui.button("Flex 1")
        .build();

    // Wrap buttons in panels with Flex width
    let flex1_panel = ui.panel()
        .width(Size::Flex(1.0))
        .align(AlignItems::Stretch)
        .child(flex1_inner)
        .build();
    
    let flex2_panel = ui.panel()
        .width(Size::Flex(1.0))
        .align(AlignItems::Stretch)
        .child(flex2_inner)
        .build();

    let flex_panel = ui.panel()
        .flex_direction(FlexDirection::Row)
        .gap(10.0)
        .padding(Spacing::all(10.0))
        .child(flex1_panel)
        .child(flex2_panel)
        .build();

    // Back button
    let back_btn = ui.button("Back to Main Menu")
        .id("back")
        .build();

    // Main layout
    let content = ui.panel()
        .flex_direction(FlexDirection::Column)
        .align(AlignItems::Stretch)  // Stretch children to fill width
        .gap(20.0)
        .padding(Spacing::all(20.0))
        .width(Size::Auto)
        .child(title)
        .child(align_title)
        .child(align_row)
        .child(justify_title)
        .child(justify_panel)
        .child(style_title)
        .child(style_row)
        .child(flex_title)
        .child(flex_panel)
        .child(back_btn)
        .build();

    let container = ui.panel()
        .width(Size::Flex(1.0))
        .height(Size::Flex(1.0))
        .justify(JustifyContent::Center)
        .align(AlignItems::Center)
        .child(content)
        .build();

    ui.add_root(container);

    ui.update(screen_width(), screen_height());
    ui.render();

    let go_back = ui.clicked("back");
    ui.clear_interaction_state();

    go_back
}
use hecs::World;
use macroquad::prelude::*;
use crate::widget::{ComputedLayout, Hovered};
use crate::widget::button::Button;
use crate::widget::text::Text;
use crate::widget::panel::Panel;

pub fn render(world: &World) {
    // Render panels FIRST (backgrounds, bottom layer)
    for (_, (panel, layout)) in world.query::<(&Panel, &ComputedLayout)>().iter() {
        if let Some(bg_color) = panel.background_color {
            draw_rectangle(
                layout.x,
                layout.y,
                layout.width,
                layout.height,
                bg_color,
            );
        }
        
        if let Some(border_color) = panel.border_color {
            draw_rectangle_lines(
                layout.x,
                layout.y,
                layout.width,
                layout.height,
                panel.border_width,
                border_color,
            );
        }
    }
    
    // Render buttons (middle layer)
    for (entity, (button, layout)) in world.query::<(&Button, &ComputedLayout)>().iter() {
        let is_hovered = world.get::<&Hovered>(entity).is_ok();
        
        let bg_color = if is_hovered {
            button.style.hover_color
        } else {
            button.style.background_color
        };
        
        // Draw button background
        draw_rectangle(
            layout.x,
            layout.y,
            layout.width,
            layout.height,
            bg_color,
        );
        
        // Draw button border
        draw_rectangle_lines(
            layout.x,
            layout.y,
            layout.width,
            layout.height,
            button.style.border_width,
            button.style.border_color,
        );
        
        // Draw button text (centered)
        let text_size = measure_text(&button.label, None, button.style.font_size as u16, 1.0);
        let text_x = layout.x + (layout.width - text_size.width) / 2.0;
        // Vertically center - text baseline should be in the middle
        let text_y = layout.y + layout.height / 2.0 + button.style.font_size / 4.0;
        
        draw_text(
            &button.label,
            text_x,
            text_y,
            button.style.font_size,
            button.style.text_color,
        );
    }
    
    // Render text widgets (top layer)
    for (_, (text, layout)) in world.query::<(&Text, &ComputedLayout)>().iter() {
        let text_size = measure_text(&text.content, None, text.style.font_size as u16, 1.0);
        let text_x = layout.x + (layout.width - text_size.width) / 2.0;
        
        draw_text(
            &text.content,
            text_x,
            layout.y + text.style.font_size,
            text.style.font_size,
            text.style.color,
        );
    }
}
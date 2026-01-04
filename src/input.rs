use hecs::World;
use macroquad::prelude::*;
use crate::widget::{ComputedLayout, Clicked, Hovered};
use crate::widget::button::Button;

pub fn process_input(world: &mut World) {
    let mouse_pos = mouse_position();
    let mouse_clicked = is_mouse_button_pressed(MouseButton::Left);
    
    // Collect all buttons with their layouts and z-order
    let mut buttons: Vec<(hecs::Entity, f32)> = Vec::new();
    
    for (entity, (_, layout)) in world.query::<(&Button, &ComputedLayout)>().iter() {
        if is_point_in_rect(mouse_pos, layout) {
            // Use Y position as simple z-order (rendered last = on top)
            buttons.push((entity, layout.y));
        }
    }
    
    // Sort by y position (higher y = rendered later = on top for now)
    // In a real implementation, you'd want explicit z-index
    buttons.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    
    // Only mark the topmost button
    if let Some(&(top_entity, _)) = buttons.first() {
        let _ = world.insert_one(top_entity, Hovered);
        
        if mouse_clicked {
            let _ = world.insert_one(top_entity, Clicked);
        }
    }
}

fn is_point_in_rect(point: (f32, f32), layout: &ComputedLayout) -> bool {
    point.0 >= layout.x
        && point.0 <= layout.x + layout.width
        && point.1 >= layout.y
        && point.1 <= layout.y + layout.height
}
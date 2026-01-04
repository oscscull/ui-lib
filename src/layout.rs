use hecs::{Entity, World};
use crate::widget::{
    ComputedLayout, FlexContainer, FlexDirection, JustifyContent, 
    AlignItems, LayoutProps, Children
};
use crate::widget::button::Button;
use crate::widget::text::Text;
use crate::tree::Size;

// Helper to calculate intrinsic size based on content
fn calculate_intrinsic_size(world: &World, entity: Entity) -> (Option<f32>, Option<f32>) {
    // Check if it's a button
    if let Ok(button) = world.get::<&Button>(entity) {
        let text_dims = macroquad::text::measure_text(
            &button.label, 
            None, 
            button.style.font_size as u16, 
            1.0
        );
        let width = text_dims.width 
            + button.style.padding.left 
            + button.style.padding.right;
        let height = button.style.font_size 
            + button.style.padding.top 
            + button.style.padding.bottom;
        return (Some(width), Some(height));
    }
    
    // Check if it's a text widget
    if let Ok(text) = world.get::<&Text>(entity) {
        let text_dims = macroquad::text::measure_text(
            &text.content, 
            None, 
            text.style.font_size as u16, 
            1.0
        );
        return (Some(text_dims.width), Some(text.style.font_size * 1.2));
    }
    
    // Check if it's a container with children
    if let (Ok(children), Ok(flex), Ok(layout)) = (
        world.get::<&Children>(entity),
        world.get::<&FlexContainer>(entity),
        world.get::<&LayoutProps>(entity)
    ) {
        return calculate_container_intrinsic_size(world, &children.0, &flex, &layout);
    }
    
    (None, None)
}

// Calculate intrinsic size for a container based on its children
fn calculate_container_intrinsic_size(
    world: &World,
    children: &[Entity],
    flex: &FlexContainer,
    layout: &LayoutProps,
) -> (Option<f32>, Option<f32>) {
    if children.is_empty() {
        return (None, None);
    }
    
    let mut total_main: f32 = 0.0;
    let mut max_cross: f32 = 0.0;
    
    for &child in children {
        let child_size = calculate_intrinsic_size(world, child);
        
        match flex.direction {
            FlexDirection::Column => {
                // Main axis is vertical
                if let Some(h) = child_size.1 {
                    total_main += h;
                }
                // Cross axis is horizontal - find widest child
                if let Some(w) = child_size.0 {
                    max_cross = max_cross.max(w);
                }
            }
            FlexDirection::Row => {
                // Main axis is horizontal
                if let Some(w) = child_size.0 {
                    total_main += w;
                }
                // Cross axis is vertical - find tallest child
                if let Some(h) = child_size.1 {
                    max_cross = max_cross.max(h);
                }
            }
        }
    }
    
    // Add gaps
    total_main += flex.gap * (children.len() - 1) as f32;
    
    // Add padding
    match flex.direction {
        FlexDirection::Column => {
            let width = max_cross + layout.padding.left + layout.padding.right;
            let height = total_main + layout.padding.top + layout.padding.bottom;
            (Some(width), Some(height))
        }
        FlexDirection::Row => {
            let width = total_main + layout.padding.left + layout.padding.right;
            let height = max_cross + layout.padding.top + layout.padding.bottom;
            (Some(width), Some(height))
        }
    }
}

pub fn compute_layout(world: &mut World, root_entities: &[Entity], viewport_width: f32, viewport_height: f32) {
    for &root in root_entities {
        compute_node_layout(world, root, 0.0, 0.0, viewport_width, viewport_height);
    }
}

fn compute_node_layout(
    world: &mut World,
    entity: Entity,
    parent_x: f32,
    parent_y: f32,
    available_width: f32,
    available_height: f32,
) {
    // Clone all data we need first to avoid borrow checker issues
    let layout = match world.get::<&LayoutProps>(entity) {
        Ok(l) => (*l).clone(),
        Err(_) => return,
    };
    
    let children = world.get::<&Children>(entity).ok().map(|c| c.0.clone());
    let flex = world.get::<&FlexContainer>(entity).ok().map(|f| (*f).clone());
    
    // Calculate node size
    let width = match layout.width {
        Size::Fixed(w) => w,
        Size::Flex(factor) => available_width * factor,
        Size::Auto => available_width, // Use available width, not intrinsic
    };
    
    let height = match layout.height {
        Size::Fixed(h) => h,
        Size::Flex(factor) => available_height * factor,
        Size::Auto => available_height, // Use available height, not intrinsic
    };
    
    // Apply margin
    let x = parent_x + layout.margin.left;
    let y = parent_y + layout.margin.top;
    
    // Store computed layout
    let computed = ComputedLayout {
        x,
        y,
        width,
        height,
    };
    
    let _ = world.insert_one(entity, computed.clone());
    
    // If this has children, compute their layout
    if let (Some(children), Some(flex)) = (children, flex) {
        layout_children(world, &children, &flex, &computed, &layout);
    }
}

fn layout_children(
    world: &mut World,
    children: &[Entity],
    flex: &FlexContainer,
    parent_computed: &ComputedLayout,
    parent_layout: &LayoutProps,
) {
    if children.is_empty() {
        return;
    }
    
    // Calculate available space inside padding
    let content_x = parent_computed.x + parent_layout.padding.left;
    let content_y = parent_computed.y + parent_layout.padding.top;
    let content_width = parent_computed.width 
        - parent_layout.padding.left 
        - parent_layout.padding.right;
    let content_height = parent_computed.height 
        - parent_layout.padding.top 
        - parent_layout.padding.bottom;
    
    // Clone all child layouts first
    let mut child_layouts = Vec::new();
    for &child in children {
        if let Ok(child_layout) = world.get::<&LayoutProps>(child) {
            child_layouts.push((*child_layout).clone());
        }
    }
    
    // Count flex children and fixed sizes
    let mut total_flex = 0.0;
    let mut used_space = 0.0;
    
    for child_layout in &child_layouts {
        let size = match flex.direction {
            FlexDirection::Row => &child_layout.width,
            FlexDirection::Column => &child_layout.height,
        };
        
        match size {
            Size::Fixed(s) => used_space += s,
            Size::Flex(factor) => total_flex += factor,
            Size::Auto => {},
        }
    }
    
    // Add gaps to used space
    let total_gap = flex.gap * (children.len() - 1) as f32;
    used_space += total_gap;
    
    // Calculate flex unit size
    let available_flex_space = match flex.direction {
        FlexDirection::Row => content_width - used_space,
        FlexDirection::Column => content_height - used_space,
    };
    
    let flex_unit = if total_flex > 0.0 {
        available_flex_space / total_flex
    } else {
        0.0
    };
    
    // Calculate child sizes
    let mut child_sizes = Vec::new();
    for (i, layout) in child_layouts.iter().enumerate() {
        let size = match flex.direction {
            FlexDirection::Row => &layout.width,
            FlexDirection::Column => &layout.height,
        };
        
        let computed_size = match size {
            Size::Fixed(s) => *s,
            Size::Flex(factor) => {
                if total_flex > 0.0 {
                    flex_unit * factor
                } else {
                    0.0
                }
            }
            Size::Auto => {
                // Get intrinsic size for this child
                let child_entity = children[i];
                let intrinsic = calculate_intrinsic_size(world, child_entity);
                match flex.direction {
                    FlexDirection::Row => intrinsic.0.unwrap_or(0.0),
                    FlexDirection::Column => intrinsic.1.unwrap_or(0.0),
                }
            }
        };
        
        child_sizes.push(computed_size);
    }
    
    // Calculate total size for justify content
    let total_child_size: f32 = child_sizes.iter().sum();
    let remaining_space = match flex.direction {
        FlexDirection::Row => content_width - total_child_size - total_gap,
        FlexDirection::Column => content_height - total_child_size - total_gap,
    };
    
    // Calculate starting position based on justify
    let mut current_pos = match flex.justify {
        JustifyContent::Start => 0.0,
        JustifyContent::End => remaining_space,
        JustifyContent::Center => remaining_space / 2.0,
        JustifyContent::SpaceBetween => 0.0,
        JustifyContent::SpaceAround => {
            if children.len() > 0 {
                remaining_space / (children.len() * 2) as f32
            } else {
                0.0
            }
        }
    };
    
    // Calculate gap between items
    let item_gap = match flex.justify {
        JustifyContent::SpaceBetween => {
            if children.len() > 1 {
                remaining_space / (children.len() - 1) as f32
            } else {
                flex.gap
            }
        }
        JustifyContent::SpaceAround => {
            if children.len() > 0 {
                remaining_space / children.len() as f32
            } else {
                flex.gap
            }
        }
        _ => flex.gap,
    };
    
    // Layout each child
    for (i, &child) in children.iter().enumerate() {
        let child_size = child_sizes[i];
        
        let (child_x, child_y, child_width, child_height) = match flex.direction {
            FlexDirection::Row => {
                let x = content_x + current_pos;
                let y = content_y;
                let w = child_size;
                
                // Get child's intrinsic height for alignment
                let child_intrinsic = calculate_intrinsic_size(world, child);
                let child_intrinsic_height = child_intrinsic.1.unwrap_or(content_height);
                
                let (h, adjusted_y) = match flex.align {
                    AlignItems::Stretch => (content_height, y),
                    AlignItems::Start => (child_intrinsic_height, y),
                    AlignItems::End => (child_intrinsic_height, y + content_height - child_intrinsic_height),
                    AlignItems::Center => (child_intrinsic_height, y + (content_height - child_intrinsic_height) / 2.0),
                };
                
                current_pos += child_size + item_gap;
                (x, adjusted_y, w, h)
            }
            FlexDirection::Column => {
                let x = content_x;
                let y = content_y + current_pos;
                
                // Get child's intrinsic width for alignment
                let child_intrinsic = calculate_intrinsic_size(world, child);
                let child_intrinsic_width = child_intrinsic.0.unwrap_or(content_width);
                
                let (w, adjusted_x) = match flex.align {
                    AlignItems::Stretch => (content_width, x),
                    AlignItems::Start => (child_intrinsic_width, x),
                    AlignItems::End => (child_intrinsic_width, x + content_width - child_intrinsic_width),
                    AlignItems::Center => (child_intrinsic_width, x + (content_width - child_intrinsic_width) / 2.0),
                };
                
                let h = child_size;
                current_pos += child_size + item_gap;
                (adjusted_x, y, w, h)
            }
        };
        
        compute_node_layout(world, child, child_x, child_y, child_width, child_height);
    }
}
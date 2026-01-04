use hecs::{Entity, World};
use std::collections::HashMap;
use crate::style::Theme;

pub struct UIManager {
    world: World,
    id_map: HashMap<String, Entity>,
    root_entities: Vec<Entity>,
    theme: Theme,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Size {
    Fixed(f32),
    Flex(f32),
    Auto,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Spacing {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
}

impl Spacing {
    pub fn all(value: f32) -> Self {
        Self {
            top: value,
            right: value,
            bottom: value,
            left: value,
        }
    }

    pub fn uniform(horizontal: f32, vertical: f32) -> Self {
        Self {
            top: vertical,
            right: horizontal,
            bottom: vertical,
            left: horizontal,
        }
    }
}

impl UIManager {
    pub fn new() -> Self {
        Self {
            world: World::new(),
            id_map: HashMap::new(),
            root_entities: Vec::new(),
            theme: Theme::default(),
        }
    }

    pub fn with_theme(theme: Theme) -> Self {
        Self {
            world: World::new(),
            id_map: HashMap::new(),
            root_entities: Vec::new(),
            theme,
        }
    }

    pub fn theme(&self) -> &Theme {
        &self.theme
    }

    pub fn set_theme(&mut self, theme: Theme) {
        self.theme = theme;
    }

    pub fn world(&self) -> &World {
        &self.world
    }

    pub fn world_mut(&mut self) -> &mut World {
        &mut self.world
    }

    pub fn register_id(&mut self, id: String, entity: Entity) {
        self.id_map.insert(id, entity);
    }

    pub fn get_by_id(&self, id: &str) -> Option<Entity> {
        self.id_map.get(id).copied()
    }

    pub fn add_root(&mut self, entity: Entity) {
        self.root_entities.push(entity);
    }

    pub fn clicked(&self, target: impl Into<EntityOrId>) -> bool {
        if let Some(entity) = target.into().resolve(self) {
            self.world.get::<&crate::widget::Clicked>(entity).is_ok()
        } else {
            false
        }
    }

    pub fn hovered(&self, target: impl Into<EntityOrId>) -> bool {
        if let Some(entity) = target.into().resolve(self) {
            self.world.get::<&crate::widget::Hovered>(entity).is_ok()
        } else {
            false
        }
    }

    pub fn clear_interaction_state(&mut self) {
        // Remove Clicked components from all entities
        let to_clear: Vec<Entity> = self.world
            .query::<&crate::widget::Clicked>()
            .iter()
            .map(|(e, _)| e)
            .collect();
        
        for entity in to_clear {
            let _ = self.world.remove_one::<crate::widget::Clicked>(entity);
        }

        // Remove Hovered components from all entities
        let to_clear: Vec<Entity> = self.world
            .query::<&crate::widget::Hovered>()
            .iter()
            .map(|(e, _)| e)
            .collect();
        
        for entity in to_clear {
            let _ = self.world.remove_one::<crate::widget::Hovered>(entity);
        }
    }

    pub fn update(&mut self, viewport_width: f32, viewport_height: f32) {
        // Compute layout for all root entities
        crate::layout::compute_layout(&mut self.world, &self.root_entities, viewport_width, viewport_height);
        
        // Update input state
        crate::input::process_input(&mut self.world);
    }

    pub fn render(&self) {
        crate::render::render(&self.world);
    }
}

pub enum EntityOrId {
    Entity(Entity),
    Id(String),
}

impl EntityOrId {
    fn resolve(&self, manager: &UIManager) -> Option<Entity> {
        match self {
            EntityOrId::Entity(e) => Some(*e),
            EntityOrId::Id(id) => manager.get_by_id(id),
        }
    }
}

impl From<Entity> for EntityOrId {
    fn from(e: Entity) -> Self {
        EntityOrId::Entity(e)
    }
}

impl From<&str> for EntityOrId {
    fn from(s: &str) -> Self {
        EntityOrId::Id(s.to_string())
    }
}

impl From<String> for EntityOrId {
    fn from(s: String) -> Self {
        EntityOrId::Id(s)
    }
}
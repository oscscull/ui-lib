use crate::tree::{UIManager, Size, Spacing};
use crate::widget::{FlexDirection, JustifyContent, AlignItems, LayoutProps, FlexContainer, Children};
use hecs::Entity;
use macroquad::prelude::Color;

// Marker component for panels
#[derive(Debug, Clone)]
pub struct Panel {
    pub background_color: Option<Color>,
    pub border_color: Option<Color>,
    pub border_width: f32,
}

pub struct PanelBuilder<'a> {
    manager: &'a mut UIManager,
    id: Option<String>,
    layout: LayoutProps,
    flex: FlexContainer,
    children: Vec<Entity>,
    background_color: Option<Color>,
    border_color: Option<Color>,
    border_width: f32,
}

impl<'a> PanelBuilder<'a> {
    pub fn new(manager: &'a mut UIManager) -> Self {
        Self {
            manager,
            id: None,
            layout: LayoutProps::default(),
            flex: FlexContainer::default(),
            children: Vec::new(),
            background_color: None,
            border_color: None,
            border_width: 1.0,
        }
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn width(mut self, width: Size) -> Self {
        self.layout.width = width;
        self
    }

    pub fn height(mut self, height: Size) -> Self {
        self.layout.height = height;
        self
    }

    pub fn padding(mut self, padding: Spacing) -> Self {
        self.layout.padding = padding;
        self
    }

    pub fn flex_direction(mut self, direction: FlexDirection) -> Self {
        self.flex.direction = direction;
        self
    }

    pub fn justify(mut self, justify: JustifyContent) -> Self {
        self.flex.justify = justify;
        self
    }

    pub fn align(mut self, align: AlignItems) -> Self {
        self.flex.align = align;
        self
    }

    pub fn gap(mut self, gap: f32) -> Self {
        self.flex.gap = gap;
        self
    }

    pub fn child(mut self, entity: Entity) -> Self {
        self.children.push(entity);
        self
    }

    pub fn background_color(mut self, color: Color) -> Self {
        self.background_color = Some(color);
        self
    }

    pub fn border(mut self, color: Color, width: f32) -> Self {
        self.border_color = Some(color);
        self.border_width = width;
        self
    }

    pub fn build(self) -> Entity {
        let entity = self.manager.world_mut().spawn((
            Panel { 
                background_color: self.background_color,
                border_color: self.border_color,
                border_width: self.border_width,
            },
            self.layout,
            self.flex,
            Children(self.children),
        ));

        if let Some(id) = self.id {
            self.manager.register_id(id, entity);
        }

        entity
    }
}

impl UIManager {
    pub fn panel(&mut self) -> PanelBuilder {
        PanelBuilder::new(self)
    }
}
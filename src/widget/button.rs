use crate::tree::UIManager;
use crate::widget::LayoutProps;
use crate::style::ButtonStyle;
use hecs::Entity;

#[derive(Debug, Clone)]
pub struct Button {
    pub label: String,
    pub style: ButtonStyle,
}

pub struct ButtonBuilder<'a> {
    manager: &'a mut UIManager,
    id: Option<String>,
    label: String,
    style: ButtonStyle,
    layout: LayoutProps,
}

impl<'a> ButtonBuilder<'a> {
    pub fn new(manager: &'a mut UIManager, label: impl Into<String>) -> Self {
        let style = manager.theme().button.clone();
        Self {
            manager,
            id: None,
            label: label.into(),
            style,
            layout: LayoutProps::default(),
        }
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn style(mut self, style: ButtonStyle) -> Self {
        self.style = style;
        self
    }

    pub fn build(self) -> Entity {
        let entity = self.manager.world_mut().spawn((
            Button { 
                label: self.label,
                style: self.style,
            },
            self.layout,
        ));

        if let Some(id) = self.id {
            self.manager.register_id(id, entity);
        }

        entity
    }
}

impl UIManager {
    pub fn button(&mut self, label: impl Into<String>) -> ButtonBuilder {
        ButtonBuilder::new(self, label)
    }
}
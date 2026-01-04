use crate::tree::UIManager;
use crate::widget::LayoutProps;
use crate::style::TextStyle;
use hecs::Entity;

#[derive(Debug, Clone)]
pub struct Text {
    pub content: String,
    pub style: TextStyle,
}

pub struct TextBuilder<'a> {
    manager: &'a mut UIManager,
    id: Option<String>,
    content: String,
    style: TextStyle,
    layout: LayoutProps,
}

impl<'a> TextBuilder<'a> {
    pub fn new(manager: &'a mut UIManager, content: impl Into<String>) -> Self {
        let style = manager.theme().text.clone();
        Self {
            manager,
            id: None,
            content: content.into(),
            style,
            layout: LayoutProps::default(),
        }
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn style(mut self, style: TextStyle) -> Self {
        self.style = style;
        self
    }

    pub fn build(self) -> Entity {
        let entity = self.manager.world_mut().spawn((
            Text {
                content: self.content,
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
    pub fn text(&mut self, content: impl Into<String>) -> TextBuilder {
        TextBuilder::new(self, content)
    }
}
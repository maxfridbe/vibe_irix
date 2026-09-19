//! Pluggable application renderers; the window manager only knows this interface.
use crate::{
    commands::Action,
    model::{AppKind, Desktop, ShellWindow},
};
use bevy_egui::egui::Ui;
use std::collections::HashMap;

pub struct AppContext<'a> {
    pub desktop: &'a mut Desktop,
    pub actions: &'a mut Vec<Action>,
    pub time: f64,
}

pub trait Application: Send + Sync {
    fn show(&mut self, ui: &mut Ui, window: &mut ShellWindow, context: AppContext<'_>);
}

pub struct ApplicationRegistry {
    renderers: HashMap<AppKind, Box<dyn Application>>,
}
impl Default for ApplicationRegistry {
    fn default() -> Self {
        let mut registry = Self {
            renderers: HashMap::new(),
        };
        for kind in AppKind::ALL {
            registry.register(kind, crate::apps::BuiltinApplication);
        }
        registry.register(AppKind::Script, crate::apps::BuiltinApplication);
        registry.register(AppKind::ShowcaseTools, crate::apps::BuiltinApplication);
        registry
    }
}
impl ApplicationRegistry {
    /// Register or replace the renderer for an application slot.
    pub fn register(&mut self, kind: AppKind, app: impl Application + 'static) {
        self.renderers.insert(kind, Box::new(app));
    }
    pub fn show(&mut self, ui: &mut Ui, window: &mut ShellWindow, context: AppContext<'_>) {
        match self.renderers.get_mut(&window.kind) {
            Some(app) => app.show(ui, window, context),
            None => {
                ui.label("No application renderer is registered.");
            }
        }
    }
}

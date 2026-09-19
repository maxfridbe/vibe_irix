//! Validated commands across the script/native window-manager boundary.
use crate::model::Desktop;
use bevy_egui::egui::{Context, Id, LayerId, Order};
use serde::Deserialize;
use std::collections::BTreeMap;
#[derive(Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct Patch {
    pub x: Option<f32>,
    pub y: Option<f32>,
    pub visible: Option<bool>,
    pub resizable: Option<bool>,
    pub min_size: Option<[f32; 2]>,
    pub max_size: Option<[f32; 2]>,
    pub desk: Option<usize>,
    pub sticky: Option<bool>,
    pub owner: Option<u64>,
    pub modal: Option<bool>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Command {
    pub window: u64,
    pub action: String,
    #[serde(default)]
    pub options: Patch,
}
impl Command {
    pub fn validate(&self) -> Result<(), String> {
        if ![
            "configure",
            "minimize",
            "maximize",
            "restore",
            "focus",
            "lower",
            "center",
        ]
        .contains(&self.action.as_str())
            || self.options.desk.is_some_and(|n| n > 3)
            || [self.options.x, self.options.y]
                .into_iter()
                .flatten()
                .any(|n| !n.is_finite() || n.abs() > 100_000.)
            || [self.options.min_size, self.options.max_size]
                .into_iter()
                .flatten()
                .flatten()
                .any(|n| !n.is_finite() || !(1. ..=4096.).contains(&n))
        {
            return Err("Invalid window command or geometry".into());
        }
        Ok(())
    }
}
pub(super) fn apply(
    desktop: &mut Desktop,
    commands: Vec<Command>,
    ids: &BTreeMap<u64, u64>,
    ctx: &Context,
) {
    let viewport = [
        ctx.screen_rect().width(),
        (ctx.screen_rect().height() - if desktop.large_controls { 58. } else { 39. }).max(1.),
    ];
    for command in commands {
        let Some(&id) = ids.get(&command.window) else {
            continue;
        };
        let owner = command
            .options
            .owner
            .and_then(|owner| ids.get(&owner).copied());
        // Ownership is confined to this run. Reject self ownership and cycles.
        if let Some(mut parent) = owner {
            let mut invalid = false;
            for _ in 0..=ids.len() {
                if parent == id {
                    invalid = true;
                    break;
                }
                let next = desktop
                    .windows
                    .iter()
                    .find(|w| w.id == parent)
                    .and_then(|w| w.owner);
                match next {
                    Some(next) => parent = next,
                    None => break,
                }
            }
            if invalid {
                desktop.notice = "Window ownership cycle rejected".into();
                continue;
            }
        }
        let Some(w) = desktop.windows.iter_mut().find(|w| w.id == id) else {
            continue;
        };
        let p = command.options;
        let min = p.min_size.unwrap_or(w.policy.min_size);
        let max = p.max_size.unwrap_or(w.policy.max_size);
        if min.iter().zip(max).any(|(min, max)| *min > max) {
            desktop.notice = "Window minimum exceeds maximum".into();
            continue;
        }
        match command.action.as_str() {
            "configure" => {
                if let Some(x) = p.x {
                    w.pos[0] = x;
                    w.commit_geometry();
                }
                if let Some(y) = p.y {
                    w.pos[1] = y;
                    w.commit_geometry();
                }
                if let Some(value) = p.visible {
                    w.policy.visible = value;
                }
                if let Some(value) = p.resizable {
                    w.policy.resizable = value;
                }
                if let Some(value) = p.desk {
                    w.desk = value;
                }
                if let Some(value) = p.sticky {
                    w.sticky = value;
                }
                if let Some(value) = p.modal {
                    w.policy.modal = value;
                }
                if p.owner.is_some() {
                    w.owner = owner;
                }
                w.policy.min_size = min;
                w.policy.max_size = max;
                w.constrain(viewport);
            }
            "minimize" => w.minimized = true,
            "maximize" => {
                w.minimized = false;
                w.policy.visible = true;
                if w.restore.is_none() {
                    w.maximize(viewport);
                }
            }
            "restore" => {
                w.minimized = false;
                w.policy.visible = true;
                if w.restore.is_some() {
                    w.maximize(viewport);
                }
            }
            "center" => {
                w.commit_geometry();
                w.pos = [
                    (viewport[0] - w.size[0]) * 0.5,
                    (viewport[1] - w.size[1]) * 0.5,
                ];
                w.constrain(viewport);
            }
            "focus" => {
                w.minimized = false;
                w.policy.visible = true;
                desktop.desk = w.desk;
                let mut owner = w.owner;
                for _ in 0..ids.len() {
                    let Some(parent) = owner else { break };
                    let Some(parent) = desktop.windows.iter_mut().find(|w| w.id == parent) else {
                        break;
                    };
                    parent.minimized = false;
                    parent.policy.visible = true;
                    desktop.desk = parent.desk;
                    owner = parent.owner;
                }
                desktop.focus(id);
                ctx.move_to_top(LayerId::new(
                    Order::Middle,
                    Id::new(("irix-window", desktop.active.unwrap_or(id))),
                ));
            }
            "lower" => {
                if let Some(index) = desktop.windows.iter().position(|w| w.id == id) {
                    let w = desktop.windows.remove(index);
                    desktop.windows.insert(0, w);
                    for w in &desktop.windows {
                        ctx.move_to_top(LayerId::new(
                            Order::Middle,
                            Id::new(("irix-window", w.id)),
                        ));
                    }
                }
                if desktop.active == Some(id) {
                    desktop.active = desktop
                        .windows
                        .iter()
                        .rev()
                        .find(|w| w.id != id && w.on_desk(desktop.desk) && !w.minimized)
                        .map(|w| w.id);
                }
            }
            _ => {}
        }
        if desktop.active == Some(id)
            && desktop
                .windows
                .iter()
                .find(|w| w.id == id)
                .is_some_and(|w| !w.on_desk(desktop.desk) || w.minimized)
        {
            desktop.active = desktop
                .windows
                .iter()
                .rev()
                .find(|w| w.on_desk(desktop.desk) && !w.minimized)
                .map(|w| w.id);
        }
    }
}
pub(super) fn state(desktop: &Desktop, id: u64) -> Option<serde_json::Value> {
    let w = desktop.windows.iter().find(|w| w.id == id)?;
    Some(
        serde_json::json!({"x":w.pos[0],"y":w.pos[1],"width":w.size[0],"height":w.size[1],
        "visible":w.policy.visible,"focused":desktop.active==Some(id),"desk":w.desk,"sticky":w.sticky,
        "state":if w.minimized {"minimized"}else if w.restore.is_some(){"maximized"}else{"normal"},
        "resizable":w.policy.resizable,"minSize":w.policy.min_size,"maxSize":w.policy.max_size,"modal":w.policy.modal}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    fn send(d: &mut Desktop, ids: &BTreeMap<u64, u64>, action: &str, options: serde_json::Value) {
        let command: Command = serde_json::from_value(
            serde_json::json!({"window":1,"action":action,"options":options}),
        )
        .unwrap();
        command.validate().unwrap();
        apply(d, vec![command], ids, &Context::default());
    }
    #[test]
    fn geometry_state_constraints_and_visibility_use_native_manager() {
        let mut d = Desktop::default();
        let id = d.launch(crate::model::AppKind::Script);
        let ids = BTreeMap::from([(1, id)]);
        send(
            &mut d,
            &ids,
            "configure",
            serde_json::json!({"x":100,"y":50,"minSize":[300,200],"maxSize":[700,500],"resizable":false}),
        );
        assert_eq!(d.window(id).pos, [100., 50.]);
        assert!(!d.window(id).policy.resizable);
        let normal = d.window(id).size;
        send(&mut d, &ids, "maximize", serde_json::json!({}));
        assert!(d.window(id).restore.is_some());
        send(&mut d, &ids, "restore", serde_json::json!({}));
        assert_eq!(d.window(id).size, normal);
        send(&mut d, &ids, "minimize", serde_json::json!({}));
        assert!(d.window(id).minimized);
        send(&mut d, &ids, "focus", serde_json::json!({}));
        assert!(!d.window(id).minimized);
        assert_eq!(d.active, Some(id));
        send(
            &mut d,
            &ids,
            "configure",
            serde_json::json!({"visible":false}),
        );
        assert!(!d.window(id).on_desk(0));
        assert_ne!(d.active, Some(id));
        send(
            &mut d,
            &ids,
            "configure",
            serde_json::json!({"visible":true,"desk":2,"sticky":true}),
        );
        assert!(d.window(id).on_desk(0));
    }
    #[test]
    fn owned_modals_redirect_focus_and_cycles_are_rejected() {
        let mut d = Desktop::default();
        let parent = d.launch(crate::model::AppKind::Script);
        let child = d.launch(crate::model::AppKind::Script);
        let ids = BTreeMap::from([(1, child), (2, parent)]);
        send(
            &mut d,
            &ids,
            "configure",
            serde_json::json!({"owner":2,"modal":true}),
        );
        d.focus(parent);
        assert_eq!(d.active, Some(child));
        let ids = BTreeMap::from([(1, parent), (2, child)]);
        send(&mut d, &ids, "configure", serde_json::json!({"owner":2}));
        assert!(d.window(parent).owner.is_none());
        assert!(d.notice.contains("cycle"));
        let grandchild = d.launch(crate::model::AppKind::Script);
        d.window(grandchild).owner = Some(child);
        d.window(parent).minimized = true;
        assert!(!d.owners_visible(Some(child)));
        let ids = BTreeMap::from([(1, grandchild), (2, child), (3, parent)]);
        send(&mut d, &ids, "focus", serde_json::json!({}));
        assert!(d.owners_visible(Some(child)));
    }
}

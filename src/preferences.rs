//! Automatically saved, human-editable X-resources-style desktop preferences.
use crate::{fonts::DesktopFont, model::Desktop, system::mount};
use serde::{Deserialize, Serialize};

pub mod scripts;

// Android file browsers commonly hide dotfiles; keep the X-resources format visible.
pub const FILE: &str = if cfg!(target_os = "android") {
    "Xdefaults"
} else {
    ".Xdefaults"
};
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Preferences {
    pub ui_scale: f32,
    icon_size: f32,
    background: usize,
    desktop_font: DesktopFont,
    active_window_color: [u8; 3],
    grid: bool,
    large_controls: bool,
    horizontal_toolchest: bool,
    focus_follows_pointer: bool,
    show_contents_while_dragging: bool,
    pub slow_mode: bool,
    pub animation_speed: f32,
    saver: crate::saver::Settings,
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            ui_scale: 1.,
            icon_size: 50.,
            background: 0,
            desktop_font: DesktopFont::default(),
            active_window_color: crate::model::DEFAULT_ACTIVE_WINDOW_COLOR,
            grid: true,
            large_controls: cfg!(target_os = "android"),
            horizontal_toolchest: false,
            focus_follows_pointer: false,
            show_contents_while_dragging: true,
            slow_mode: false,
            animation_speed: 0.25,
            saver: Default::default(),
        }
    }
}
impl Preferences {
    pub fn capture(d: &Desktop) -> Self {
        Self {
            ui_scale: d.ui_scale,
            icon_size: d.icon_size,
            background: d.background,
            desktop_font: d.desktop_font,
            active_window_color: d.active_window_color,
            grid: d.grid,
            large_controls: d.large_controls,
            horizontal_toolchest: d.horizontal_toolchest,
            focus_follows_pointer: d.focus_follows_pointer,
            show_contents_while_dragging: d.show_contents_while_dragging,
            slow_mode: d.slow_mode,
            animation_speed: d.animation_speed,
            saver: d.saver,
        }
    }
    pub fn apply(&self, d: &mut Desktop) {
        d.ui_scale = self.ui_scale;
        d.icon_size = self.icon_size;
        d.background = self.background;
        d.desktop_font = self.desktop_font;
        d.active_window_color = self.active_window_color;
        d.grid = self.grid;
        d.large_controls = self.large_controls;
        d.horizontal_toolchest = self.horizontal_toolchest;
        d.focus_follows_pointer = self.focus_follows_pointer;
        d.show_contents_while_dragging = self.show_contents_while_dragging;
        d.slow_mode = self.slow_mode;
        d.animation_speed = self.animation_speed;
        d.saver = self.saver;
    }
    pub fn encode(&self) -> String {
        let mut text = String::from(
            "! Vibe IRIX desktop resources. Changes save automatically.\n! Helvetica/Times/Courier-style faces are embedded Liberation fonts.\n",
        );
        if let Ok(serde_json::Value::Object(values)) = serde_json::to_value(self) {
            for (key, value) in values {
                let value = match &value {
                    serde_json::Value::Number(number) if number.is_f64() => {
                        format!("{:.3}", number.as_f64().unwrap_or_default())
                    }
                    _ => value.to_string(),
                };
                text.push_str(&format!("VibeIrix*{key}: {value}\n"));
            }
        }
        text
    }
    pub fn decode(text: &str) -> Result<Self, String> {
        let mut values = serde_json::Map::new();
        for line in text.lines().map(str::trim) {
            if line.is_empty() || line.starts_with('!') || line.starts_with('#') {
                continue;
            }
            let Some(line) = line.strip_prefix("VibeIrix*") else {
                continue;
            };
            let (key, value) = line.split_once(':').ok_or("Invalid desktop resource")?;
            values.insert(
                key.trim().into(),
                serde_json::from_str(value.trim()).map_err(|e| e.to_string())?,
            );
        }
        let settings: Self = serde_json::from_value(values.into()).map_err(|e| e.to_string())?;
        if !(crate::model::MIN_UI_SCALE..=crate::model::MAX_UI_SCALE).contains(&settings.ui_scale)
            || !(28. ..=128.).contains(&settings.icon_size)
            || !(0.05..=1.).contains(&settings.animation_speed)
            || settings.background > 2
        {
            return Err("Desktop resource value is out of range".into());
        }
        Ok(settings)
    }
}
pub fn initial_scale(size: [f32; 2]) -> f32 {
    let short = size[0].min(size[1]);
    if short < 480. {
        0.6
    } else if short < 650. {
        0.75
    } else {
        1.
    }
}
#[derive(Default)]
pub struct Autosave {
    initialized: bool,
    location: String,
    observed: String,
    saved: String,
    changed_at: f64,
}
impl Autosave {
    pub fn update(&mut self, desktop: &mut Desktop, size: [f32; 2], now: f64) {
        if !self.initialized {
            desktop.ui_scale = initial_scale(size);
            self.initialized = true;
        }
        scripts::publish(&Preferences::capture(desktop));
        if !mount::available() {
            return;
        }
        let path = format!("{}/{FILE}", mount::writable_directory());
        #[cfg(target_arch = "wasm32")]
        let location = format!("{}:{}", path, crate::platform::web::directory_generation());
        #[cfg(not(target_arch = "wasm32"))]
        let location = path.clone();
        if self.location != location {
            self.location = location;
            self.saved.clear();
            scripts::load("");
            let stored = mount::request("read", &path, None);
            let migrating = FILE != ".Xdefaults" && stored.is_err();
            let stored = if migrating {
                mount::request(
                    "read",
                    &format!("{}/.Xdefaults", mount::writable_directory()),
                    None,
                )
            } else {
                stored
            };
            if let Ok(value) = stored
                && let Some(text) = value.as_str()
            {
                scripts::load(text);
                match Preferences::decode(text) {
                    Ok(settings) => {
                        settings.apply(desktop);
                        if !migrating {
                            self.saved = settings.encode();
                            scripts::append(&mut self.saved);
                        }
                    }
                    Err(error) => {
                        desktop.notice = format!("{FILE}: {error}");
                        // Leave malformed user resources intact until a setting changes.
                        self.saved = Preferences::capture(desktop).encode();
                        scripts::append(&mut self.saved);
                    }
                }
            }
        }
        scripts::publish(&Preferences::capture(desktop));
        let mut current = Preferences::capture(desktop).encode();
        scripts::append(&mut current);
        if current != self.observed {
            self.observed = current.clone();
            self.changed_at = now;
        }
        if current != self.saved
            && ((self.saved.is_empty() && now >= self.changed_at) || now - self.changed_at >= 0.5)
        {
            match mount::request("write", &path, Some(&current)) {
                Ok(_) => self.saved = current,
                Err(error) => {
                    desktop.notice = format!("Preferences: {error}");
                    self.changed_at = now + 4.;
                }
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn resources_round_trip_and_reject_invalid_scale() {
        let settings = Preferences {
            ui_scale: 0.6,
            slow_mode: true,
            animation_speed: 0.1,
            ..Default::default()
        };
        let decoded = Preferences::decode(&settings.encode()).unwrap();
        assert_eq!(decoded.ui_scale, 0.6);
        assert!(decoded.slow_mode);
        assert_eq!(decoded.animation_speed, 0.1);
        assert!(Preferences::decode("VibeIrix*uiScale: -1").is_err());
        assert_eq!(
            Preferences::decode("! old settings\nVibeIrix*grid: false")
                .unwrap()
                .ui_scale,
            1.
        );
    }
    #[test]
    fn phone_defaults_do_not_depend_on_orientation() {
        assert_eq!(initial_scale([390., 844.]), 0.6);
        assert_eq!(initial_scale([844., 390.]), 0.6);
        assert_eq!(initial_scale([1280., 800.]), 1.);
    }
}

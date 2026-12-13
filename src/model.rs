use crate::system::{FileSystem, VirtualSystem};
use serde::{Deserialize, Serialize};
pub const MIN_UI_SCALE: f32 = 0.3;
pub const MAX_UI_SCALE: f32 = 2.;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AppKind {
    Files,
    Catalog,
    Navigator,
    Browser,
    Network,
    Console,
    Editor,
    Viewer,
    Audio,
    SoundEditor,
    Calendar,
    Showcase,
    ShowcaseTools,
    Script,
    Chess,
    Teapot,
    Settings,
    Desks,
    System,
    Clock,
    Help,
}
impl AppKind {
    /// Launchable applications; owned tool windows are registered separately.
    pub const ALL: [Self; 19] = [
        Self::Files,
        Self::Catalog,
        Self::Navigator,
        Self::Browser,
        Self::Network,
        Self::Console,
        Self::Editor,
        Self::Viewer,
        Self::Audio,
        Self::SoundEditor,
        Self::Calendar,
        Self::Showcase,
        Self::Chess,
        Self::Teapot,
        Self::Settings,
        Self::Desks,
        Self::System,
        Self::Clock,
        Self::Help,
    ];
    pub fn title(self) -> &'static str {
        match self {
            Self::Files => "Directory View",
            Self::Catalog => "Icon Catalog",
            Self::Network => "Network Monitor",
            Self::Browser => "Markdown Navigator",
            Self::Navigator => "File System Navigator",
            Self::Console => "winterm",
            Self::Editor => "Jot",
            Self::Viewer => "SVG Image Viewer",
            Self::SoundEditor => "SoundEditor",
            Self::Calendar => "Calendar",
            Self::Audio => "Audio Panel",
            Self::Showcase => "IRIS Showcase",
            Self::ShowcaseTools => "Showcase Master Gizmo",
            Self::Script => "TypeScript Window",
            Self::Chess => "Chess",
            Self::Teapot => "glteapot",
            Self::Settings => "Desktop Settings",
            Self::Desks => "Desk Overview",
            Self::System => "System Manager",
            Self::Clock => "Clock",
            Self::Help => "Quick Answers",
        }
    }
}
#[derive(Clone, Serialize, Deserialize)]
pub struct ShellWindow {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sound: Option<crate::sound::Editor>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub calendar: Option<chrono::NaiveDate>,
    #[serde(skip)]
    pub terminal: crate::terminal::Session,
    #[serde(default)]
    pub policy: crate::window_policy::Policy,
    #[serde(default)]
    pub fsn: crate::fsn::Settings,
    #[serde(skip)]
    pub script: Option<crate::scripting::protocol::View>,
    #[serde(default)]
    pub owner: Option<u64>,
    pub id: u64,
    pub kind: AppKind,
    pub pos: [f32; 2],
    pub size: [f32; 2],
    pub restore: Option<([f32; 2], [f32; 2])>,
    /// Preferred normal geometry while the viewport temporarily constrains it.
    #[serde(default)]
    pub constrained_from: Option<([f32; 2], [f32; 2])>,
    pub desk: usize,
    #[serde(default)]
    pub sticky: bool,
    pub minimized: bool,
    pub path: String,
    pub buffer: String,
    pub dirty: bool,
    pub input: String,
    pub output: Vec<String>,
    pub history: Vec<String>,
    pub history_cursor: usize,
    pub tab: usize,
    #[serde(default = "default_view_icon_size")]
    pub view_icon_size: f32,
    pub selected: Option<String>,
    pub status: String,
    #[serde(default)]
    pub showcase: Option<crate::showcase::Document>,
    #[serde(default)]
    pub chess: Option<crate::chess_game::ChessGame>,
}
fn default_view_icon_size() -> f32 {
    50.
}
impl ShellWindow {
    /// Sticky windows participate in every desk, including minimized icons.
    pub fn on_desk(&self, desk: usize) -> bool {
        self.policy.visible && (self.sticky || self.desk == desk)
    }

    pub fn constrain(&mut self, viewport: [f32; 2]) {
        if self.restore.is_none()
            && let Some((pos, size)) = self.constrained_from.take()
        {
            self.pos = pos;
            self.size = size;
        }
        let preferred = (self.pos, self.size);
        // The canvas may be smaller than normal minimums at high zoom; preserve access.
        self.size[0] = self.size[0].clamp(
            self.policy.min_size[0].min(viewport[0]),
            self.policy.max_size[0].min(viewport[0]).max(1.),
        );
        self.size[1] = self.size[1].clamp(
            self.policy.min_size[1].min(viewport[1]),
            self.policy.max_size[1].min(viewport[1]).max(1.),
        );
        self.pos[0] = self.pos[0].clamp(0., (viewport[0] - self.size[0]).max(0.));
        self.pos[1] = self.pos[1].clamp(0., (viewport[1] - self.size[1]).max(0.));
        if self.restore.is_none() && preferred != (self.pos, self.size) {
            self.constrained_from = Some(preferred);
        }
    }
    /// Commit an intentional move/resize instead of restoring a pre-zoom layout.
    pub fn commit_geometry(&mut self) {
        self.constrained_from = None;
    }
    pub fn maximize(&mut self, viewport: [f32; 2]) {
        if let Some((pos, size)) = self.restore.take() {
            self.pos = pos;
            self.size = size;
        } else {
            self.restore = Some(
                self.constrained_from
                    .take()
                    .unwrap_or((self.pos, self.size)),
            );
            self.pos = [0., 0.];
            self.size = viewport;
        }
    }
}
#[derive(Serialize, Deserialize)]
pub struct Desktop {
    pub system: VirtualSystem,
    #[serde(default)]
    pub audio: crate::audio::Mixer,
    pub windows: Vec<ShellWindow>,
    pub next_id: u64,
    pub active: Option<u64>,
    pub desk: usize,
    pub icon_size: f32,
    pub ui_scale: f32,
    #[serde(default)]
    pub slow_mode: bool,
    #[serde(default = "default_animation_speed")]
    pub animation_speed: f32,
    #[serde(default)]
    pub saver: crate::saver::Settings,
    pub background: usize,
    #[serde(default)]
    pub desktop_font: crate::fonts::DesktopFont,
    #[serde(default = "default_active_window_color")]
    pub active_window_color: [u8; 3],
    pub grid: bool,
    #[serde(default)]
    pub large_controls: bool,
    #[serde(default)]
    pub horizontal_toolchest: bool,
    #[serde(default)]
    pub focus_follows_pointer: bool,
    #[serde(default = "default_drag_contents")]
    pub show_contents_while_dragging: bool,
    pub selected_icon: Option<usize>,
    pub icon_positions: Vec<[f32; 2]>,
    #[serde(skip)]
    pub tool_menu: Option<usize>,
    #[serde(skip)]
    pub notice: String,
}
pub const DEFAULT_ACTIVE_WINDOW_COLOR: [u8; 3] = [196, 194, 172];
fn default_active_window_color() -> [u8; 3] {
    DEFAULT_ACTIVE_WINDOW_COLOR
}
fn default_animation_speed() -> f32 {
    0.25
}
fn default_drag_contents() -> bool {
    true
}
impl Default for Desktop {
    fn default() -> Self {
        let mut d = Self {
            system: VirtualSystem::default(),
            audio: Default::default(),
            windows: vec![],
            next_id: 1,
            active: None,
            desk: 0,
            icon_size: 50.,
            ui_scale: 1.,
            slow_mode: false,
            animation_speed: 0.25,
            saver: Default::default(),
            background: 0,
            desktop_font: crate::fonts::DesktopFont::default(),
            active_window_color: DEFAULT_ACTIVE_WINDOW_COLOR,
            grid: true,
            large_controls: cfg!(target_os = "android"),
            horizontal_toolchest: false,
            focus_follows_pointer: false,
            show_contents_while_dragging: true,
            selected_icon: None,
            icon_positions: vec![],
            tool_menu: None,
            notice: String::new(),
        };
        let a = d.launch(AppKind::Files);
        d.window(a).pos = [220., 65.];
        d.window(a).size = [510., 400.];
        let b = d.launch(AppKind::Catalog);
        d.window(b).pos = [390., 445.];
        d.window(b).size = [565., 285.];
        let c = d.launch(AppKind::Console);
        d.window(c).pos = [765., 125.];
        d.window(c).size = [445., 280.];
        d
    }
}
impl Desktop {
    pub fn window(&mut self, id: u64) -> &mut ShellWindow {
        self.windows
            .iter_mut()
            .find(|w| w.id == id)
            .expect("window ID exists")
    }
    pub fn launch(&mut self, kind: AppKind) -> u64 {
        if kind != AppKind::Editor
            && kind != AppKind::SoundEditor
            && kind != AppKind::Files
            && kind != AppKind::Viewer
            && kind != AppKind::Showcase
            && kind != AppKind::Script
            && kind != AppKind::ShowcaseTools
            && let Some(w) = self
                .windows
                .iter_mut()
                .find(|w| w.kind == kind && w.on_desk(self.desk))
        {
            w.minimized = false;
            let id = w.id;
            self.focus(id);
            return id;
        }
        let id = self.next_id;
        self.next_id += 1;
        let size = match kind {
            AppKind::Files => [540., 420.],
            AppKind::Settings => [470., 490.],
            AppKind::Navigator => [850., 570.],
            AppKind::Browser => [820., 650.],
            AppKind::Network => [850., 620.],
            AppKind::Viewer => [620., 540.],
            AppKind::Calendar => [338., 298.],
            AppKind::SoundEditor => [752., 536.],
            AppKind::Audio => [420., 440.],
            AppKind::Showcase => [820., 650.],
            AppKind::ShowcaseTools => [300., 565.],
            AppKind::Chess => [720., 620.],
            AppKind::Clock => [270., 300.],
            AppKind::Desks => [430., 270.],
            _ => [540., 360.],
        };
        self.windows.push(ShellWindow {
            sound: (kind == AppKind::SoundEditor).then(Default::default),
            calendar: None,
            policy: Default::default(),
            fsn: Default::default(),
            script: None,
            owner: None,
            id,
            kind,
            pos: [240. + (id % 5) as f32 * 28., 110. + (id % 5) as f32 * 28.],
            size,
            restore: None,
            constrained_from: None,
            desk: self.desk,
            sticky: false,
            minimized: false,
            path: if kind == AppKind::Editor {
                self.system.new_document("Untitled.txt")
            } else if kind == AppKind::SoundEditor {
                let mut path = self.system.new_document("Untitled.wav");
                let mut occupied: std::collections::HashSet<_> = self
                    .windows
                    .iter()
                    .filter(|w| w.kind == AppKind::SoundEditor)
                    .map(|w| w.path.to_lowercase())
                    .collect();
                if let Some((dir, _)) = path.rsplit_once('/')
                    && let Ok(entries) = self.system.list(dir)
                {
                    occupied.extend(entries.into_iter().map(|(name, _)| name.to_lowercase()));
                }
                let mut n = 2;
                while occupied.contains(&path.to_lowercase()) {
                    path = self.system.new_document(&format!("Untitled-{n}.wav"));
                    n += 1;
                }
                path
            } else if kind == AppKind::Showcase {
                self.system.new_document("Untitled.showcase")
            } else if kind == AppKind::Viewer {
                crate::system::LOGO_PATH.into()
            } else {
                "/usr/people/guest".into()
            },
            buffer: String::new(),
            dirty: false,
            input: String::new(),
            output: if kind == AppKind::Console {
                crate::terminal::irixfetch()
                    .lines()
                    .map(str::to_owned)
                    .collect()
            } else {
                vec![
                    "IRIX Release 6.5 • indigo".into(),
                    "Virtual workstation ready. Type help for commands.".into(),
                    String::new(),
                ]
            },
            terminal: Default::default(),
            history: vec![],
            history_cursor: 0,
            tab: 0,
            view_icon_size: default_view_icon_size(),
            selected: None,
            status: String::new(),
            showcase: (kind == AppKind::Showcase).then(Default::default),
            chess: (kind == AppKind::Chess).then(Default::default),
        });
        self.focus(id);
        if kind == AppKind::Showcase {
            self.showcase_tools(id);
        }
        id
    }
    pub fn showcase_tools(&mut self, owner: u64) {
        if let Some(tool) = self.windows.iter_mut().find(|w| w.owner == Some(owner)) {
            tool.minimized = false;
            let id = tool.id;
            self.focus(id);
            return;
        }
        let id = self.launch(AppKind::ShowcaseTools);
        let tool = self.window(id);
        tool.owner = Some(owner);
        tool.pos = [70., 210.];
    }
    pub fn owners_visible(&self, mut owner: Option<u64>) -> bool {
        for _ in 0..=self.windows.len() {
            let Some(id) = owner else { return true };
            let Some(parent) = self.windows.iter().find(|w| w.id == id) else {
                return false;
            };
            if !parent.on_desk(self.desk) || parent.minimized {
                return false;
            }
            owner = parent.owner;
        }
        false
    }
    pub fn modal_target(&self, mut id: u64) -> u64 {
        for _ in 0..self.windows.len() {
            let child = self.windows.iter().rev().find(|w| {
                w.owner == Some(id) && w.policy.modal && w.on_desk(self.desk) && !w.minimized
            });
            match child {
                Some(child) => id = child.id,
                None => break,
            }
        }
        id
    }
    pub fn focus(&mut self, id: u64) {
        let id = self.modal_target(id);
        if let Some(i) = self.windows.iter().position(|w| w.id == id) {
            let w = self.windows.remove(i);
            self.windows.push(w);
            let companions: Vec<_> = self
                .windows
                .iter()
                .filter(|w| w.owner == Some(id))
                .map(|w| w.id)
                .collect();
            for child in companions {
                if let Some(index) = self.windows.iter().position(|w| w.id == child) {
                    let window = self.windows.remove(index);
                    self.windows.push(window);
                }
            }
            self.active = Some(id);
        }
    }
    pub fn open_file(&mut self, path: &str) {
        if path.to_ascii_lowercase().ends_with(".wav") {
            match self
                .system
                .read_bytes(path)
                .and_then(|data| crate::sound::Editor::open(&data))
            {
                Ok(editor) => {
                    let id = self.launch(AppKind::SoundEditor);
                    let window = self.window(id);
                    window.sound = Some(editor);
                    window.path = path.to_owned();
                }
                Err(error) => self.notice = format!("SoundEditor: {error}"),
            }
            return;
        }
        if crate::file_types::classify(path) == crate::file_types::FileType::Wasm {
            self.notice =
                "WebAssembly module — open Database.ts and Run TS to use sqlite.wasm".into();
            return;
        }
        match self.system.read(path) {
            Ok(text) => {
                if path.ends_with(".showcase") {
                    match crate::showcase::Document::from_json(&text) {
                        Ok(document) => {
                            let id = self.launch(AppKind::Showcase);
                            let w = self.window(id);
                            w.path = path.into();
                            w.showcase = Some(document);
                            w.dirty = false;
                        }
                        Err(error) => self.notice = error,
                    }
                    return;
                }
                let kind = if path.to_ascii_lowercase().ends_with(".svg") {
                    AppKind::Viewer
                } else {
                    AppKind::Editor
                };
                let id = self.launch(kind);
                let w = self.window(id);
                w.path = path.into();
                w.buffer = text;
                if kind == AppKind::Editor {
                    w.output.clear();
                }
            }
            Err(e) => self.notice = e,
        }
    }
    pub fn snapshot(&self) -> Result<String, String> {
        serde_json::to_string_pretty(self).map_err(|e| e.to_string())
    }
    pub fn from_snapshot(s: &str) -> Result<Self, String> {
        let mut d: Self = serde_json::from_str(s).map_err(|e| e.to_string())?;
        // Executable contexts are transient; restoring a session never runs code.
        d.windows
            .retain(|w| !matches!(w.kind, AppKind::Script | AppKind::Teapot));
        if d.active
            .is_some_and(|id| !d.windows.iter().any(|w| w.id == id))
        {
            d.active = d.windows.last().map(|w| w.id);
        }
        let mut ids = std::collections::BTreeSet::new();
        if !(0.05..=1.).contains(&d.animation_speed)
            || !(MIN_UI_SCALE..=MAX_UI_SCALE).contains(&d.ui_scale)
            || !(28. ..=128.).contains(&d.icon_size)
            || d.next_id == 0
            || d.next_id == u64::MAX
            || d.icon_positions.iter().flatten().any(|n| !n.is_finite())
            || d.desk > 3
            || !d.audio.valid()
            || d.background > 2
            || d.windows.iter().any(|w| {
                w.showcase.as_ref().is_some_and(|doc| !doc.valid())
                    || w.chess.as_ref().is_some_and(|game| game.game().is_err())
                    || !(28. ..=128.).contains(&w.view_icon_size)
                    || w.history_cursor > w.history.len()
                    || w.size.iter().any(|n| *n <= 0.)
                    || w.constrained_from.is_some_and(|(p, s)| {
                        p.iter().chain(s.iter()).any(|n| !n.is_finite())
                            || s.iter().any(|n| *n <= 0.)
                    })
                    || w.restore.is_some_and(|(p, s)| {
                        p.iter().chain(s.iter()).any(|n| !n.is_finite())
                            || s.iter().any(|n| *n <= 0.)
                    })
                    || !w.policy.valid()
                    || w.desk > 3
                    || w.id >= d.next_id
                    || !ids.insert(w.id)
                    || w.pos.iter().chain(w.size.iter()).any(|n| !n.is_finite())
            })
        {
            return Err("Invalid session geometry or settings".into());
        }
        d.system.nodes.entry("/mnt".into()).or_insert(None);
        d.system
            .nodes
            .entry(crate::system::mount::ROOT.into())
            .or_insert(None);
        if crate::system::mount::local_path(&d.system.cwd).is_some()
            && !crate::system::mount::available()
        {
            d.system.cwd = "/usr/people/guest".into();
        }
        if d.system
            .binary_files
            .keys()
            .any(|path| !matches!(d.system.nodes.get(path), Some(Some(_))))
            || d.system.nodes.get("/") != Some(&None)
            || d.system.list(&d.system.cwd).is_err()
            || d.system.nodes.keys().any(|path| {
                path != &crate::system::normalize("/", path)
                    || (path != "/"
                        && d.system.nodes.get(&crate::system::normalize(path, "..")) != Some(&None))
            })
        {
            return Err("Invalid virtual filesystem".into());
        }
        crate::demos::install(&mut d.system);
        for window in &mut d.windows {
            if window.kind == AppKind::Editor
                && !window.dirty
                && let Some(path) = crate::demos::migrated_path(&window.path, &window.buffer)
                && let Some(Some(source)) = d.system.nodes.get(&path)
            {
                window.path = path;
                window.buffer = source.clone();
            }
            if window.kind == AppKind::Editor
                && crate::demos::previous(&window.path) == Some(window.buffer.as_str())
                && let Some(Some(source)) = d.system.nodes.get(&window.path)
            {
                window.buffer = source.clone();
            }
        }
        Ok(d)
    }
}
#[cfg(test)]
mod tests {
    #[test]
    fn sessions_reference_embedded_binaries_without_copying_them_to_host_storage() {
        use crate::system::FileSystem;
        let d = super::Desktop::default();
        let saved = d.snapshot().unwrap();
        assert!(
            saved.len() < 1024 * 1024,
            "Built-in bytes bloated the session"
        );
        let restored = super::Desktop::from_snapshot(&saved).unwrap();
        let path = "/usr/people/guest/demos/sqlite.wasm";
        assert_eq!(
            restored.system.read_bytes(path).unwrap(),
            d.system.read_bytes(path).unwrap()
        );
    }
    fn writable_desktop() -> super::Desktop {
        super::Desktop {
            system: crate::system::VirtualSystem::writable(),
            ..Default::default()
        }
    }
    use super::*;
    #[test]
    fn old_sessions_receive_embedded_demo_pair_without_overwriting_files() {
        let mut desktop = writable_desktop();
        desktop
            .system
            .nodes
            .retain(|path, _| !path.starts_with("/usr/people/guest/demos"));
        desktop.system.binary_files.clear();
        desktop
            .system
            .nodes
            .insert("/usr/people/guest/demos".into(), None);
        desktop.system.nodes.insert(
            "/usr/people/guest/demos/old.ts".into(),
            Some("user script".into()),
        );
        let restored = Desktop::from_snapshot(&desktop.snapshot().unwrap()).unwrap();
        assert_eq!(
            restored
                .system
                .read("/usr/people/guest/demos/Database.ts")
                .unwrap(),
            include_str!("../demos/Database.ts")
        );
        assert_eq!(
            restored
                .system
                .read_bytes("/usr/people/guest/demos/sqlite.wasm")
                .unwrap(),
            include_bytes!("../demos/sqlite.wasm")
        );
        assert_eq!(
            restored
                .system
                .read("/usr/people/guest/demos/old.ts")
                .unwrap(),
            "user script"
        );
        let mut edited = restored;
        // Simulate a legacy session containing a user-edited embedded file.
        edited.system.nodes.insert(
            "/usr/people/guest/demos/Database.ts".into(),
            Some("my edits".into()),
        );
        let loaded = Desktop::from_snapshot(&edited.snapshot().unwrap()).unwrap();
        assert_eq!(
            loaded
                .system
                .read("/usr/people/guest/demos/Database.ts")
                .unwrap(),
            "my edits"
        );
    }
    #[test]
    fn launch_restore_and_desk_isolation() {
        let mut d = writable_desktop();
        let a = d.launch(AppKind::Console);
        d.window(a).minimized = true;
        assert_eq!(d.launch(AppKind::Console), a);
        assert!(!d.window(a).minimized);
        d.desk = 1;
        assert_ne!(d.launch(AppKind::Console), a);
    }
    #[test]
    fn maximize_roundtrip_and_resize_bounds() {
        let mut d = writable_desktop();
        let w = &mut d.windows[0];
        let old = (w.pos, w.size);
        w.maximize([1280., 800.]);
        w.maximize([1280., 800.]);
        assert_eq!((w.pos, w.size), old);
        w.constrain([320., 200.]);
        assert!(w.pos[0] + w.size[0] <= 320.);
        assert!(w.pos[1] + w.size[1] <= 200.);
    }
    #[test]
    fn malformed_sessions_are_rejected_before_use() {
        let mut d = writable_desktop();
        d.windows[0].history_cursor = 99;
        assert!(Desktop::from_snapshot(&d.snapshot().unwrap()).is_err());
        d.windows[0].history_cursor = 0;
        d.system
            .nodes
            .insert("/missing/orphan".into(), Some("invalid".into()));
        assert!(Desktop::from_snapshot(&d.snapshot().unwrap()).is_err());
    }
    #[test]
    fn session_preserves_documents_and_geometry() {
        let mut d = writable_desktop();
        d.system.write("/tmp/a", "saved").unwrap();
        d.icon_size = 100.;
        let r = Desktop::from_snapshot(&d.snapshot().unwrap()).unwrap();
        assert_eq!(r.system.read("/tmp/a").unwrap(), "saved");
        assert_eq!(r.icon_size, 100.);
        assert_eq!(r.windows[0].pos, d.windows[0].pos);
    }
}

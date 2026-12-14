//! Commands exchanged between applications and the desktop host.
use crate::model::AppKind;
#[derive(Clone)]
pub enum Action {
    Launch(AppKind),
    NewScript,
    #[cfg(target_os = "android")]
    AndroidRecovery,
    RunScript(u64, String),
    StopScript(u64),
    ScriptEvent(u64, crate::scripting::protocol::Event),
    ShowcaseTools(u64),
    OpenFile(String),
    ShareFile(String),
    OpenDir(String),
    DropFile(FileDrag, AppKind),
    Close(u64),
    SaveSession,
    LoadSession,
    SwitchDesk(usize),
    Tile,
    Cascade,
    ScreenSavers,
    ToggleKeyboard,
    ExitApp,
    Shutdown,
}
/// A virtual-file reference, never a host path or executable command.
#[derive(Clone)]
pub struct FileDrag {
    pub path: String,
    pub is_directory: bool,
}
impl FileDrag {
    pub fn compatible_with(&self, kind: AppKind) -> bool {
        matches!(
            (kind, self.is_directory),
            (AppKind::Editor, false) | (AppKind::Files, true)
        )
    }
}

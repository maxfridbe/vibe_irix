use super::*;

impl Shell {
    pub(super) fn apply(&mut self, action: Action, viewport: [f32; 2]) {
        match action {
            Action::ScreenSavers => self.saver.open = true,
            #[cfg(target_os = "android")]
            Action::AndroidRecovery => {
                if let Err(error) = crate::platform::android::open_recovery() {
                    self.desktop.notice = error;
                }
            }
            Action::NewScript => {
                let id = self.desktop.launch(AppKind::Editor);
                let path = self.desktop.system.new_document("Untitled.ts");
                let w = self.desktop.window(id);
                w.path = path;
                w.output.clear();
            }
            Action::RunScript(id, source) => self.scripts.start(id, source, &mut self.desktop),
            Action::StopScript(id) => self.scripts.stop(id, &mut self.desktop),
            Action::ScriptEvent(run, event) => self.scripts.event(run, event),
            Action::Launch(AppKind::Teapot) => {
                self.scripts.start_application(
                    AppKind::Teapot,
                    "/usr/people/guest/demos/GLTeapot.ts",
                    include_str!("../../demos/GLTeapot.ts"),
                    &mut self.desktop,
                );
            }
            Action::Launch(kind) => {
                self.desktop.launch(kind);
            }
            Action::OpenFile(path) => self.desktop.open_file(&path),
            Action::ShareFile(path) => {
                #[cfg(target_os = "android")]
                {
                    use crate::system::FileSystem;
                    let bytes = if crate::system::mount::android_path(&path).is_some() {
                        Ok(Vec::new())
                    } else {
                        self.desktop.system.read_bytes(&path)
                    };
                    self.desktop.notice = match bytes
                        .and_then(|bytes| crate::platform::android::share(&path, &bytes))
                    {
                        Ok(()) => "Choose an app to send the file".into(),
                        Err(error) => format!("Send: {error}"),
                    };
                }
                #[cfg(not(target_os = "android"))]
                {
                    let _ = path;
                    self.desktop.notice = "File sharing is available in the Android build".into();
                }
            }
            Action::OpenDir(path) => {
                let id = self.desktop.launch(AppKind::Files);
                self.desktop.window(id).path = path;
            }
            Action::DropFile(file, kind) => self.open_dropped_file(file, kind),
            Action::ShowcaseTools(owner) => self.desktop.showcase_tools(owner),
            Action::Close(id) => {
                if let Some(view) = self
                    .desktop
                    .windows
                    .iter()
                    .find(|w| w.id == id)
                    .and_then(|w| w.script.as_ref())
                {
                    self.scripts.event(
                        view.run,
                        crate::scripting::protocol::Event {
                            kind: "closerequest".into(),
                            ..crate::scripting::protocol::Event::close(view.spec.id)
                        },
                    );
                } else {
                    self.pending_close = Some(id);
                }
            }
            Action::SwitchDesk(desk) => {
                self.desktop.desk = desk;
                self.desktop.active = self
                    .desktop
                    .windows
                    .iter()
                    .rev()
                    .find(|w| w.on_desk(desk) && !w.minimized)
                    .map(|w| w.id);
                self.window_manager.menu = None;
            }
            Action::SaveSession => {
                self.desktop.notice = match self
                    .desktop
                    .snapshot()
                    .and_then(|s| self.session_store.save(&s))
                {
                    Ok(()) => "Session saved".into(),
                    Err(e) => format!("Save failed: {e}"),
                };
            }
            Action::LoadSession => self.pending_load = true,
            Action::Tile | Action::Cascade => {
                let count = self
                    .desktop
                    .windows
                    .iter()
                    .filter(|w| w.on_desk(self.desktop.desk) && !w.minimized)
                    .count();
                let columns = (count as f32).sqrt().ceil().max(1.) as usize;
                let rows = count.div_ceil(columns).max(1);
                for (i, w) in self
                    .desktop
                    .windows
                    .iter_mut()
                    .filter(|w| w.on_desk(self.desktop.desk) && !w.minimized)
                    .enumerate()
                {
                    w.restore = None;
                    w.commit_geometry();
                    if matches!(action, Action::Tile) {
                        w.pos = [
                            (i % columns) as f32 * viewport[0] / columns as f32,
                            (i / columns) as f32 * viewport[1] / rows as f32,
                        ];
                        w.size = [viewport[0] / columns as f32, viewport[1] / rows as f32];
                    } else {
                        w.pos = [200. + i as f32 * 27., 25. + i as f32 * 32.];
                        w.size = [540., 360.];
                    }
                    w.constrain(viewport);
                }
            }
            Action::ToggleKeyboard => {
                self.osk.toggle();
            }
            Action::ExitApp => {
                exit_to_launcher();
            }
            Action::Shutdown => {
                self.pending_shutdown = true;
            }
        }
    }
    fn open_dropped_file(&mut self, file: apps::FileDrag, kind: AppKind) {
        if !file.compatible_with(kind) {
            self.desktop.notice = format!(
                "{} cannot open {}. Drop text on Jot or folders on Directory View.",
                kind.title(),
                if file.is_directory {
                    "folders"
                } else {
                    "documents"
                },
            );
            return;
        }
        if !file.is_directory {
            self.desktop.notice.clear();
            self.desktop.open_file(&file.path);
            return;
        }
        use crate::system::FileSystem;
        if let Err(error) = self.desktop.system.list(&file.path) {
            self.desktop.notice = error;
            return;
        }
        let id = self.desktop.launch(AppKind::Files);
        self.desktop.window(id).path = file.path;
        self.desktop.notice.clear();
    }

    pub(super) fn confirmations(&mut self, ctx: &Context) {
        self.confirm_close(ctx);
        self.confirm_load(ctx);
        self.confirm_shutdown(ctx);
    }

    fn confirm_shutdown(&mut self, ctx: &Context) {
        if !self.pending_shutdown {
            return;
        }
        confirmation_window("System Shutdown").show(ctx, |ui| {
            ui.label("Exit Vibe IRIX or shut down the device?");
            ui.add_space(6.);
            ui.horizontal(|ui| {
                if button(ui, "Exit to Launcher").clicked() {
                    self.pending_shutdown = false;
                    exit_to_launcher();
                }
                if button(ui, "Power Off").clicked() {
                    self.pending_shutdown = false;
                    power_off_device();
                }
                if button(ui, "Cancel").clicked() {
                    self.pending_shutdown = false;
                }
            });
        });
    }

    fn confirm_close(&mut self, ctx: &Context) {
        let Some(id) = self.pending_close else { return };
        let dirty = self
            .desktop
            .windows
            .iter()
            .find(|w| w.id == id)
            .is_some_and(|w| w.dirty);
        if !dirty {
            apps::release_window(ctx, id);
            self.desktop
                .windows
                .retain(|w| w.id != id && w.owner != Some(id));
            self.pending_close = None;
            return;
        }
        confirmation_window("Unsaved changes").show(ctx, |ui| {
            ui.label("Save this document before closing?");
            ui.horizontal(|ui| self.close_buttons(ui, id));
        });
    }

    fn close_buttons(&mut self, ui: &mut Ui, id: u64) {
        if button(ui, "Save").clicked() {
            self.save_before_close(id);
        }
        if button(ui, "Discard").clicked() {
            apps::release_window(ui.ctx(), id);
            self.desktop
                .windows
                .retain(|w| w.id != id && w.owner != Some(id));
            self.pending_close = None;
        }
        if button(ui, "Cancel").clicked() {
            self.pending_close = None;
        }
    }

    fn save_before_close(&mut self, id: u64) {
        let Some(index) = self.desktop.windows.iter().position(|w| w.id == id) else {
            return;
        };
        let mut window = self.desktop.windows.remove(index);
        apps::save_document(&mut window, &mut self.desktop);
        if window.dirty {
            self.desktop.notice = window.status.clone();
            self.desktop.windows.insert(index, window);
            return;
        }
        self.desktop.windows.retain(|w| w.owner != Some(id));
        self.pending_close = None;
    }

    fn confirm_load(&mut self, ctx: &Context) {
        if !self.pending_load {
            return;
        }
        confirmation_window("Load saved session").show(ctx, |ui| {
            ui.label("Replace the current virtual files and windows with the saved session?");
            ui.horizontal(|ui| {
                if button(ui, "Load").clicked() {
                    for window in &self.desktop.windows {
                        apps::release_window(ctx, window.id);
                    }
                    self.load_session();
                }
                if button(ui, "Cancel").clicked() {
                    self.pending_load = false;
                }
            });
        });
    }

    fn load_session(&mut self) {
        match self
            .session_store
            .load()
            .and_then(|s| Desktop::from_snapshot(&s))
        {
            Ok(desktop) => {
                self.scripts = Default::default();
                self.desktop = desktop;
            }
            Err(error) => self.desktop.notice = format!("Load failed: {error}"),
        }
        self.pending_load = false;
    }
}

fn confirmation_window(title: &str) -> Window<'_> {
    Window::new(title)
        .collapsible(false)
        .resizable(false)
        .order(Order::Foreground)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
}

/// Restores the Frame 159K Launcher overlay and exits Vibe IRIX cleanly.
fn exit_to_launcher() {
    #[cfg(target_os = "android")]
    {
        let _ = std::process::Command::new("/system/xbin/su")
            .args([
                "0",
                "am",
                "broadcast",
                "-a",
                "com.vibecoding.frame159klauncher.SET_OVERLAY_VISIBLE",
                "--ez",
                "visible",
                "true",
            ])
            .status();
        let _ = std::process::Command::new("/system/xbin/su")
            .args([
                "0",
                "am",
                "start",
                "-a",
                "android.intent.action.MAIN",
                "-c",
                "android.intent.category.HOME",
            ])
            .status();
    }
    std::process::exit(0);
}

/// Powers off the rooted Android device cleanly (direct `su 0` args, no `sh -c`).
fn power_off_device() {
    #[cfg(target_os = "android")]
    {
        let _ = std::thread::spawn(|| {
            let ok = std::process::Command::new("/system/xbin/su")
                .args(["0", "svc", "power", "shutdown"])
                .status()
                .is_ok_and(|s| s.success());
            if !ok {
                let _ = std::process::Command::new("/system/xbin/su")
                    .args(["0", "reboot", "-p"])
                    .status();
            }
        });
    }
    #[cfg(not(target_os = "android"))]
    {
        std::process::exit(0);
    }
}

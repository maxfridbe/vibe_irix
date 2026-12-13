mod support;
use support::Harness;
use vibe_irix::{
    model::{AppKind, Desktop},
    sound::{Edit, Editor, RATE},
    system::FileSystem,
};

#[test]
fn trim_undo_save_reopen_and_restore() {
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    h.click_text("System");
    h.click_text("SoundEditor");
    let id = h.shell.desktop.active.unwrap();
    let editor = h.shell.desktop.window(id).sound.as_mut().unwrap();
    let before = editor.frames.clone();
    editor.selection = 400..1000;
    h.click_text("Trim");
    assert_eq!(
        &**h.shell.desktop.window(id).sound.as_ref().unwrap().frames,
        &before[400..1000]
    );
    h.click_text("Undo");
    assert_eq!(
        h.shell.desktop.window(id).sound.as_ref().unwrap().frames,
        before
    );
    h.click_text("Save");
    let path = h.shell.desktop.window(id).path.clone();
    assert!(!h.shell.desktop.window(id).dirty);
    let bytes = h.shell.desktop.system.read_bytes(&path).unwrap();
    assert_eq!(&bytes[..4], b"RIFF");
    let next = h.shell.desktop.launch(AppKind::SoundEditor);
    assert_ne!(h.shell.desktop.window(next).path, path);
    h.shell.desktop.open_file(&path);
    assert_eq!(
        h.shell
            .desktop
            .windows
            .last()
            .unwrap()
            .sound
            .as_ref()
            .unwrap()
            .frames,
        before
    );
    let restored = Desktop::from_snapshot(&h.shell.desktop.snapshot().unwrap()).unwrap();
    assert_eq!(
        restored
            .windows
            .last()
            .unwrap()
            .sound
            .as_ref()
            .unwrap()
            .frames,
        before
    );
    assert!(
        restored
            .windows
            .last()
            .unwrap()
            .sound
            .as_ref()
            .unwrap()
            .transport
            .is_none()
    );
}
#[test]
fn record_virtual_input_and_apply_effects() {
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    let id = h.shell.desktop.launch(AppKind::SoundEditor);
    h.shell.desktop.audio.input = [1., 0.];
    h.settle();
    h.click_text("Record");
    h.time += 0.45;
    h.click_text("Stop");
    let w = h.shell.desktop.window(id);
    assert!(w.dirty);
    let e = w.sound.as_mut().unwrap();
    assert!(e.frames.len() > RATE as usize / 3 && e.frames.len() < RATE as usize);
    assert!(e.frames.iter().all(|f| f[1] == 0));
    assert!(e.frames.iter().any(|f| f[0] != 0));
    let original = e.frames.clone();
    e.change(Edit::Reverse);
    assert!(e.frames.iter().eq(original.iter().rev()));
    e.change(Edit::FadeOut);
    assert_eq!(e.frames.last(), Some(&[0, 0]));
    e.change(Edit::Normalize);
    assert_eq!(
        e.frames.iter().flatten().map(|s| s.unsigned_abs()).max(),
        Some(32767)
    );
    e.change(Edit::Silence);
    assert!(e.frames.iter().all(|f| *f == [0, 0]));
    assert!(Editor::open(b"not a wav file").is_err());
}
#[test]
fn calendar_and_audio_panel_are_accessible() {
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    h.click_text("System");
    h.click_text("Calendar");
    let id = h.shell.desktop.active.unwrap();
    h.click_text(">");
    assert!(h.shell.desktop.window(id).calendar.is_some());
    h.click_text("Today");
    assert!(h.shell.desktop.window(id).calendar.is_none());
    h.shell.desktop.launch(AppKind::SoundEditor);
    h.settle();
    h.click_text("Audio Panel");
    assert_eq!(h.shell.desktop.windows.last().unwrap().kind, AppKind::Audio);
}
#[test]
#[ignore = "manual screenshot generation"]
fn capture_pictured_apps() {
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    for (kind, pos) in [
        (AppKind::SoundEditor, [30., 80.]),
        (AppKind::Calendar, [850., 24.]),
        (AppKind::Audio, [820., 318.]),
    ] {
        let id = h.shell.desktop.launch(kind);
        h.shell.desktop.window(id).pos = pos;
    }
    h.shell.desktop.audio.test_tone = true;
    h.settle();
    h.capture("Artifacts/logs/irix-apps.png");
}

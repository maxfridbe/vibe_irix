mod support;
use support::Harness;
use vibe_irix::system::{FileSystem, VirtualSystem};

#[test]
fn jot_can_edit_a_virtual_buffer_but_cannot_save_over_the_source() {
    let mut h = Harness::default();
    h.shell.desktop.system = VirtualSystem::default();
    h.shell.desktop.windows.clear();
    let path = "/usr/people/guest/Welcome.txt";
    let original = h.shell.desktop.system.read(path).unwrap();
    h.shell.desktop.open_file(path);
    let id = h.shell.desktop.active.unwrap();
    h.shell.desktop.window(id).buffer = "Scratch edits".into();
    h.shell.desktop.window(id).dirty = true;
    h.settle();
    assert!(h.text_position("Save As…").is_some());
    h.click_text("Save");
    assert!(h.shell.desktop.window(id).status.contains("Read-only"));
    assert!(h.shell.desktop.window(id).dirty);
    assert_eq!(h.shell.desktop.window(id).buffer, "Scratch edits");
    assert_eq!(h.shell.desktop.system.read(path).unwrap(), original);
}

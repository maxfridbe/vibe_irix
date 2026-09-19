use super::*;

pub(super) fn help(ui: &mut Ui) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(72., 72.), Sense::hover());
        crate::branding::draw(ui.painter(), rect);
        ui.vertical(|ui| {
            ui.heading("Vibe IRIX");
            ui.label(crate::branding::VERSION.trim());
            ui.label("A virtual Indigo Magic desktop");
        });
    });
    ui.separator();

    ScrollArea::vertical().auto_shrink([false, false]).show(ui,|ui|{ui.heading("Quick Answers");for (title,body) in [
 ("Opening and selecting icons","Click to select; double-click or use the context menu to open. Drag a text file from Directory View onto Jot in Icon Catalog to edit it. Directory View accepts folders; incompatible application drops show an error. Desktop icons can be dragged. Application carpets stand upright while running."),
 ("Changing the size of the desktop","Open Desktop Settings. The background thumbwheel changes desktop icons. Directory View and Icon Catalog each have their own icon-size thumbwheel. The small square resets to 50 pixels. Interface Scale changes the entire UI independently. Ctrl+plus/minus or Ctrl+mouse wheel also changes scale; Ctrl+0 resets it. Scroll an icon thumbwheel without Ctrl to resize just those icons. Windows recover their previous geometry when zoom or viewport constraints are removed."),
 ("Touch and pen","Tap to select and double-tap to open. Hold an icon or window title for 600 ms to open its context menu. Move before the hold completes to drag. Enable Touch / pen controls in Desktop Settings for larger buttons, title bars and resize grips, and hold support for pens reported as mouse input. A second contact cancels the current pointer action."),
 ("Moving and resizing windows","Drag a title bar to move. Drag an edge or corner to resize. Double-click the title to maximize. The small square minimizes; the large square maximizes. The upper-left menu offers Close and desk actions. Restore minimized windows from the desktop."),
 ("Desks and window layout","The four desk buttons switch workspaces. Open Desk Overview to tile or cascade windows. Use a window's menu to move it to the next desk. Alt+Tab cycles windows; Alt+F4 closes the focused window."),
 ("Working with files","Directory View and Console use the same virtual filesystem. Double-click a text document to edit in Jot. Built-in files are read-only. On Android, choose a storage folder in Desktop Settings; it mounts at /mnt/android. Use Jot Save As to choose a mounted destination, then Ctrl+S to save. Save Session preserves the desktop layout."),
 ("About this recreation","Inspired by the SGI IRIX 6.5 Indigo Magic desktop and 4Dwm. Icons and controls are newly drawn vector geometry. This version simulates a system; it does not execute UNIX programs or access host files through the console. The clock displays device local time.")
 ] {ui.add_space(10.);ui.label(RichText::new(title).strong());ui.label(body);}});
}

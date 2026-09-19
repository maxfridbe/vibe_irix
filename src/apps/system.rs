use super::*;

pub(super) fn system(ui: &mut Ui, d: &mut Desktop, actions: &mut Vec<Action>) {
    menu_row(ui, &["Help"], actions);
    ui.heading("System Manager");
    ui.label("indigo • IRIX 6.5 virtual workstation");
    ui.separator();
    Grid::new("system-facts")
        .spacing(vec2(25., 12.))
        .show(ui, |ui| {
            for (a, b) in [
                ("Processor", "MIPS R4400 (simulated)"),
                ("Memory", "128 MB (simulated)"),
                ("Graphics", "Vector desktop / Bevy"),
                ("User", "guest"),
                ("Storage", "Virtual filesystem"),
            ] {
                ui.label(RichText::new(a).strong());
                ui.label(b);
                ui.end_row();
            }
        });
    ui.separator();
    ui.label(format!(
        "{} virtual filesystem entries",
        d.system.nodes.len()
    ));
    ui.horizontal(|ui| {
        if button(ui, "Desktop").clicked() {
            actions.push(Action::Launch(AppKind::Settings));
        }
        if button(ui, "Console").clicked() {
            actions.push(Action::Launch(AppKind::Console));
        }
        if button(ui, "Files").clicked() {
            actions.push(Action::Launch(AppKind::Files));
        }
    });
}

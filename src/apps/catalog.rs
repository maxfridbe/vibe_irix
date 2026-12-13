use super::*;

pub(super) fn catalog(
    ui: &mut Ui,
    w: &mut ShellWindow,
    d: &mut Desktop,
    actions: &mut Vec<Action>,
) {
    ui.horizontal(|ui| {
        ui.label("Find:");
        let width = (ui.available_width() - 62.).clamp(40., 180.);
        ui.add(crate::widgets::text_box(
            TextEdit::singleline(&mut w.input).desired_width(width),
        ));
        ui.label(format!("{:.0} px", w.view_icon_size));
    });
    let apps: Vec<_> = AppKind::ALL
        .into_iter()
        .filter(|a| match w.tab {
            0 => matches!(
                a,
                AppKind::Files
                    | AppKind::Browser
                    | AppKind::Console
                    | AppKind::Editor
                    | AppKind::Viewer
                    | AppKind::SoundEditor
                    | AppKind::Showcase
                    | AppKind::Chess
                    | AppKind::Teapot
                    | AppKind::Help
            ),
            1 => matches!(
                a,
                AppKind::Clock
                    | AppKind::Calendar
                    | AppKind::Desks
                    | AppKind::Files
                    | AppKind::Catalog
                    | AppKind::Navigator
            ),
            _ => matches!(
                a,
                AppKind::Settings | AppKind::System | AppKind::Audio | AppKind::Network
            ),
        })
        .filter(|a| a.title().to_lowercase().contains(&w.input.to_lowercase()))
        .collect();
    let count = apps.len();
    // Reserve every wrapped tab row before allocating the scrollable icon pane.
    let mut rows = 1.;
    let mut used = 0.;
    for label in ["Applications", "Desktop Tools", "Control Panels"] {
        let width = ui
            .painter()
            .layout_no_wrap(label.into(), FontId::proportional(14.), INK)
            .size()
            .x
            + 26.;
        if used > 0. && used + width > ui.available_width() {
            rows += 1.;
            used = 0.;
        }
        used += width;
    }
    let tabs_height =
        rows * control_height(ui).max(27.) + (rows - 1.) * ui.spacing().item_spacing.y;
    let footer = status_height(ui) + ui.spacing().item_spacing.y;
    let border = 2. * (crate::scroll::PANE_MARGIN + crate::scroll::PANE_STROKE);
    let height = (ui.available_height() - tabs_height - footer - border).max(1.);
    Frame::none()
        .fill(FACE)
        .inner_margin(crate::scroll::PANE_MARGIN)
        .stroke(Stroke::new(crate::scroll::PANE_STROKE, SHADOW))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.spacing_mut().item_spacing.x = 2.;
            ui.horizontal_top(|ui| {
                vertical_thumbwheel(ui, &mut w.view_icon_size, height);
                crate::scroll::vertical_pane(
                    ui,
                    Id::new((w.id, "catalog-scroll")),
                    height,
                    CATALOG,
                    |ui| {
                        ui.horizontal_wrapped(|ui| {
                            for a in apps {
                                let selected = w.selected.as_deref() == Some(a.title());
                                let response = icon_button(
                                    ui,
                                    Icon::App(a),
                                    a.title(),
                                    w.view_icon_size,
                                    selected,
                                    d.windows.iter().any(|v| v.kind == a),
                                );
                                drop_target(ui, &response, a, actions);
                                if response.clicked() {
                                    w.selected = Some(a.title().into());
                                }
                                if response.double_clicked() {
                                    actions.push(Action::Launch(a));
                                }
                                response.context_menu(|ui| {
                                    if button(ui, "Open").clicked() {
                                        actions.push(Action::Launch(a));
                                        ui.close_menu();
                                    }
                                });
                            }
                        });
                    },
                );
            });
        });
    // The tab rail joins the pane without the normal inter-widget gap.
    ui.add_space(-ui.spacing().item_spacing.y);
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.x = 0.;
        ui.horizontal_wrapped(|ui| {
            for (i, label) in ["Applications", "Desktop Tools", "Control Panels"]
                .iter()
                .enumerate()
            {
                if tab(ui, w.tab == i, label).clicked() {
                    w.tab = i;
                }
            }
        });
    });
    status_line(ui, format!("{count} applications • double-click to open"));
}

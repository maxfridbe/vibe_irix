//! Original scalable icon geometry. Coordinates are in an IconSmith-like 100x100 space.
use crate::model::AppKind;
use bevy_egui::egui::*;
#[derive(Clone, Copy)]
pub enum Icon {
    App(AppKind),
    Folder,
    File,
    TypeScript,
    Wasm,
    Workstation,
}
pub fn draw(p: &Painter, r: Rect, icon: Icon, selected: bool, running: bool) {
    let point = |x: f32, y: f32| {
        pos2(
            r.left() + x * r.width() / 100.,
            r.top() + y * r.height() / 100.,
        )
    };
    let scale = r.width() / 100.;
    let ink = Color32::from_rgb(31, 32, 40);
    let neutral = if selected {
        Color32::from_rgb(247, 227, 74)
    } else {
        Color32::from_rgb(202, 203, 199)
    };
    let light = if selected {
        Color32::from_rgb(255, 250, 147)
    } else {
        Color32::from_rgb(244, 242, 228)
    };
    let dark = Color32::from_rgb(118, 119, 136);
    let purple = Color32::from_rgb(113, 85, 153);
    let poly = |pts: &[(f32, f32)], c: Color32| {
        let points: Vec<_> = pts.iter().map(|&(x, y)| point(x, y)).collect();
        if let Some(mesh) = crate::vector::fill_path(&points, c) {
            p.add(Shape::mesh(mesh));
        }
        p.add(Shape::closed_line(points, Stroke::new(scale.max(0.7), ink)));
    };
    let line = |pts: &[(f32, f32)], c: Color32, w: f32| {
        p.add(Shape::line(
            pts.iter().map(|&(x, y)| point(x, y)).collect(),
            Stroke::new(w * scale, c),
        ));
    };
    let rect = |x: f32, y: f32, w: f32, h: f32, c: Color32| {
        p.rect_filled(Rect::from_min_size(point(x, y), vec2(w, h) * scale), 0., c);
    };
    poly(
        &[(18., 84.), (73., 96.), (98., 82.), (44., 68.)],
        Color32::from_black_alpha(85),
    );
    if matches!(icon, Icon::App(_)) {
        if running {
            poly(&[(10., 25.), (39., 10.), (39., 77.), (10., 88.)], purple);
            line(
                &[(15., 32.), (33., 21.), (33., 71.), (15., 80.)],
                light,
                1.5,
            );
        } else {
            poly(&[(7., 79.), (59., 58.), (94., 78.), (39., 96.)], neutral);
            poly(&[(12., 79.), (59., 63.), (84., 78.), (39., 90.)], purple);
        }
    }
    match icon {
        Icon::Folder => {
            poly(
                &[
                    (14., 30.),
                    (34., 19.),
                    (49., 26.),
                    (78., 18.),
                    (79., 69.),
                    (27., 87.),
                    (14., 77.),
                ],
                dark,
            );
            poly(
                &[
                    (14., 30.),
                    (34., 24.),
                    (45., 33.),
                    (77., 24.),
                    (79., 70.),
                    (27., 85.),
                ],
                light,
            );
            poly(&[(27., 43.), (90., 26.), (85., 73.), (27., 89.)], neutral);
            line(&[(31., 46.), (85., 32.)], light, 2.);
        }
        Icon::App(AppKind::Showcase | AppKind::ShowcaseTools | AppKind::Script)
        | Icon::App(AppKind::Viewer)
        | Icon::File
        | Icon::TypeScript
        | Icon::Wasm
        | Icon::App(AppKind::Editor)
        | Icon::App(AppKind::Help) => {
            for n in (0..3).rev() {
                let d = n as f32 * 4.;
                poly(
                    &[
                        (27. + d, 15. + d),
                        (62. + d, 8. + d),
                        (79. + d, 25. + d),
                        (78. + d, 69. + d),
                        (27. + d, 81. + d),
                    ],
                    if n == 0 { light } else { neutral },
                );
            }
            for y in [33., 40., 47., 54., 61.] {
                line(&[(34., y), (69., y - 7.)], dark, 1.5);
            }
            if matches!(icon, Icon::TypeScript | Icon::Wasm) {
                let label = if matches!(icon, Icon::TypeScript) {
                    "TS"
                } else {
                    "WASM"
                };
                p.rect_filled(
                    Rect::from_two_pos(point(26., 43.), point(85., 70.)),
                    0.,
                    Color32::from_rgb(68, 65, 116),
                );
                p.text(
                    point(55., 57.),
                    Align2::CENTER_CENTER,
                    label,
                    FontId::monospace(17. * scale),
                    Color32::WHITE,
                );
            }
            if matches!(icon, Icon::App(AppKind::Editor)) {
                poly(
                    &[(48., 78.), (79., 24.), (86., 28.), (55., 82.)],
                    Color32::from_rgb(217, 116, 71),
                );
                poly(&[(48., 78.), (47., 88.), (55., 82.)], light);
            }
            if matches!(icon, Icon::App(AppKind::Help)) {
                p.text(
                    point(55., 43.),
                    Align2::CENTER_CENTER,
                    "?",
                    FontId::proportional(42. * scale),
                    purple,
                );
            }
        }
        Icon::App(AppKind::Console) | Icon::Workstation | Icon::App(AppKind::System) => {
            poly(&[(17., 20.), (66., 12.), (85., 23.), (37., 33.)], light);
            poly(&[(17., 20.), (37., 33.), (37., 71.), (17., 60.)], dark);
            poly(&[(37., 33.), (85., 23.), (84., 62.), (37., 74.)], neutral);
            poly(
                &[(43., 37.), (79., 30.), (78., 56.), (43., 65.)],
                Color32::from_rgb(38, 43, 52),
            );
            line(
                &[(48., 43.), (54., 46.), (48., 51.)],
                Color32::from_rgb(153, 220, 180),
                2.,
            );
            line(&[(58., 52.), (68., 49.)], light, 2.);
            poly(&[(22., 73.), (67., 66.), (90., 80.), (44., 91.)], neutral);
            for y in 0..3 {
                line(
                    &[
                        (32. + y as f32 * 4., 76. + y as f32 * 3.),
                        (67. + y as f32 * 4., 70. + y as f32 * 3.),
                    ],
                    dark,
                    1.3,
                );
            }
        }
        Icon::App(AppKind::Network) => {
            line(&[(18., 68.), (82., 68.)], dark, 4.);
            line(&[(50., 28.), (50., 68.)], dark, 4.);
            for (x, y) in [(12., 45.), (65., 45.), (37., 8.)] {
                poly(
                    &[(x, y), (x + 24., y), (x + 24., y + 21.), (x, y + 21.)],
                    light,
                );
                poly(
                    &[
                        (x + 3., y + 3.),
                        (x + 21., y + 3.),
                        (x + 21., y + 16.),
                        (x + 3., y + 16.),
                    ],
                    Color32::from_rgb(53, 104, 122),
                );
            }
        }
        Icon::App(AppKind::Browser) => {
            crate::branding::draw_svg(
                p,
                Rect::from_center_size(point(52., 45.), Vec2::splat(74. * scale)),
            );
        }
        Icon::App(AppKind::Files) => {
            draw(p, r, Icon::Folder, selected, false);
        }
        Icon::App(AppKind::Catalog) | Icon::App(AppKind::Desks) | Icon::App(AppKind::Navigator) => {
            poly(&[(22., 16.), (75., 10.), (84., 18.), (31., 25.)], light);
            poly(&[(22., 16.), (31., 25.), (31., 79.), (22., 69.)], dark);
            poly(&[(31., 25.), (84., 18.), (84., 72.), (31., 82.)], neutral);
            for row in 0..3 {
                for col in 0..3 {
                    let x = 39. + col as f32 * 14.;
                    let y = 33. + row as f32 * 15. - col as f32 * 2.;
                    rect(
                        x,
                        y,
                        8.,
                        9.,
                        if (row + col) % 2 == 0 {
                            purple
                        } else {
                            Color32::from_rgb(74, 138, 140)
                        },
                    );
                    line(&[(x, y), (x + 8., y)], light, 1.);
                }
            }
        }
        Icon::App(AppKind::Audio) | Icon::App(AppKind::Settings) => {
            poly(&[(22., 20.), (72., 12.), (87., 23.), (36., 32.)], light);
            poly(&[(22., 20.), (36., 32.), (36., 80.), (22., 69.)], dark);
            poly(&[(36., 32.), (87., 23.), (87., 72.), (36., 82.)], neutral);
            for (x, y) in [(47., 48.), (61., 61.), (75., 39.)] {
                line(&[(x, 35.), (x, 71.)], ink, 2.);
                poly(
                    &[
                        (x - 5., y),
                        (x + 5., y - 2.),
                        (x + 5., y + 5.),
                        (x - 5., y + 7.),
                    ],
                    purple,
                );
            }
        }
        Icon::App(AppKind::Teapot) => {
            crate::branding::draw_asset(
                p,
                r,
                "glteapot",
                include_str!("../assets/branding/glteapot.svg"),
            );
        }
        Icon::App(AppKind::Chess) => {
            let gold = Color32::from_rgb(211, 167, 48);
            poly(
                &[
                    (22., 80.),
                    (28., 66.),
                    (39., 58.),
                    (41., 31.),
                    (60., 31.),
                    (63., 58.),
                    (75., 66.),
                    (81., 80.),
                ],
                gold,
            );
            poly(
                &[
                    (37., 30.),
                    (33., 20.),
                    (47., 20.),
                    (47., 8.),
                    (57., 8.),
                    (57., 20.),
                    (69., 20.),
                    (65., 30.),
                ],
                light,
            );
            for x in [33., 42., 52., 62., 71.] {
                line(&[(x, 76.), (52. + (x - 52.) * 0.4, 36.)], light, 1.5);
            }
            line(&[(26., 78.), (77., 78.)], ink, 2.);
        }
        Icon::App(AppKind::Calendar) => {
            poly(&[(16., 23.), (84., 23.), (84., 83.), (16., 83.)], dark);
            poly(&[(12., 18.), (80., 18.), (80., 78.), (12., 78.)], light);
            poly(
                &[(12., 18.), (80., 18.), (80., 34.), (12., 34.)],
                Color32::from_rgb(174, 39, 42),
            );
            for x in [26., 65.] {
                line(&[(x, 11.), (x, 25.)], ink, 4.);
            }
            for i in 0..12 {
                let x = 22. + (i % 4) as f32 * 14.;
                let y = 43. + (i / 4) as f32 * 13.;
                line(
                    &[(x, y), (x + 6., y)],
                    if i == 6 { Color32::RED } else { ink },
                    4.,
                );
            }
        }
        Icon::App(AppKind::SoundEditor) => {
            poly(&[(9., 20.), (89., 20.), (89., 79.), (9., 79.)], dark);
            poly(&[(7., 17.), (87., 17.), (87., 76.), (7., 76.)], light);
            for i in 0..22 {
                let x = 13. + i as f32 * 3.2;
                let h = 1. + (i as f32 * 1.43).sin().abs() * (12. - i as f32 * 0.39);
                for (y, c) in [(34., Color32::DARK_GREEN), (59., Color32::DARK_BLUE)] {
                    line(&[(x, y - h), (x, y + h)], c, 2.);
                }
            }
        }
        Icon::App(AppKind::Clock) => {
            p.circle_filled(point(55., 45.), 31. * scale, dark);
            p.circle_filled(point(51., 43.), 29. * scale, light);
            p.circle_stroke(point(51., 43.), 29. * scale, Stroke::new(scale, ink));
            for i in 0..12 {
                let a = i as f32 * std::f32::consts::TAU / 12.;
                line(
                    &[
                        (51. + a.sin() * 24., 43. - a.cos() * 24.),
                        (51. + a.sin() * 27., 43. - a.cos() * 27.),
                    ],
                    ink,
                    1.5,
                );
            }
            line(&[(51., 25.), (51., 43.), (65., 50.)], ink, 2.5);
            p.circle_filled(point(51., 43.), 2. * scale, purple);
        }
    }
}

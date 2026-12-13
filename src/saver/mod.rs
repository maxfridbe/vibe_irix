//! In-app screen savers inspired by the IRIX xlock modes. No host locking.
use crate::widgets::{FACE, button};
use bevy_egui::egui::*;
use serde::{Deserialize, Serialize};
use std::time::Duration;
mod effects;
use effects::Scene;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mode {
    #[default]
    Random,
    Octahedra,
    ElectroPaint,
    Diatoms,
    Falls,
    SpacePlants,
    Rotor,
    Pyro,
    Flame,
    Hop,
    Image,
    Life,
    Pop,
    Qix,
    Swarm,
    Blank,
}

impl Mode {
    const MODES: [Self; 16] = [
        Self::Random,
        Self::Octahedra,
        Self::ElectroPaint,
        Self::Diatoms,
        Self::Falls,
        Self::SpacePlants,
        Self::Rotor,
        Self::Pyro,
        Self::Flame,
        Self::Hop,
        Self::Image,
        Self::Life,
        Self::Pop,
        Self::Qix,
        Self::Swarm,
        Self::Blank,
    ];
    fn label(self) -> &'static str {
        match self {
            Self::Octahedra => "Octahedra",
            Self::ElectroPaint => "ElectroPaint",
            Self::Diatoms => "Diatoms",
            Self::Falls => "Falls",
            Self::SpacePlants => "Space Plants",
            Self::Flame => "Fractal Flames",
            Self::Image => "Vibe IRIX Image",
            Self::Random => "Random",
            Self::Hop => "Hop",
            Self::Rotor => "Rotor",
            Self::Pyro => "Pyro",
            Self::Pop => "Pop",
            Self::Qix => "Qix",
            Self::Swarm => "Swarm",
            Self::Life => "Life",
            Self::Blank => "Blank",
        }
    }
    fn description(self) -> &'static str {
        match self {
            Self::Random => "Choose a different display at each start.",
            Self::Octahedra => "Tumbling, bouncing rainbow solids.",
            Self::ElectroPaint => "Mirrored ribbons of cycling color.",
            Self::Diatoms => "Spiraling flowers of light.",
            Self::Falls => "A waterfall breaks into silver spray.",
            Self::SpacePlants => "Branching forms drift through space.",
            Self::Rotor => "Overlapping arms leave luminous trails.",
            Self::Pyro => "A sky full of little fireworks.",
            Self::Flame => "A fractal of curling, colored filaments.",
            Self::Hop => "Hopalong fractals trace the real plane.",
            Self::Image => "Vibe IRIX logos appear across the screen.",
            Self::Life => "Conway’s Game of Life on a wraparound grid.",
            Self::Pop => "One large firework at a time.",
            Self::Qix => "Spinning lines bounce off the edges.",
            Self::Swarm => "A swarm chases a wandering wasp.",
            Self::Blank => "A plain black screen.",
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub mode: Mode,
    /// Zero disables automatic activation.
    pub minutes: u8,
}

#[derive(Default)]
pub(crate) struct Controller {
    pub open: bool,
    start: bool,
    last_input: Option<f64>,
    active: Option<Scene>,
    preview: Option<(Mode, Scene)>,
    last_random: Option<Mode>,
    waking: bool,
}

impl Controller {
    fn choose(&mut self, mode: Mode, now: f64) -> Mode {
        if mode != Mode::Random {
            return mode;
        }
        let mut index = 1 + ((now * 1_000_003.) as u64 % (Mode::MODES.len() - 1) as u64) as usize;
        if Some(Mode::MODES[index]) == self.last_random {
            index = index % (Mode::MODES.len() - 1) + 1;
        }
        let mode = Mode::MODES[index];
        self.last_random = Some(mode);
        mode
    }

    pub fn cover(&mut self, ctx: &Context, now: f64, settings: Settings) -> bool {
        let (activity, held) = ctx.input(|i| {
            (
                i.events.iter().any(|event| {
                    matches!(
                        event,
                        Event::Key { .. }
                            | Event::Text(_)
                            | Event::MouseWheel { .. }
                            | Event::PointerButton { .. }
                            | Event::PointerMoved(_)
                            | Event::Touch { .. }
                            | Event::Zoom(_)
                            | Event::Paste(_)
                    )
                }),
                i.pointer.any_down() || !i.keys_down.is_empty(),
            )
        });
        let last = *self.last_input.get_or_insert(now);
        if activity || held || self.waking {
            self.last_input = Some(now);
            if self.active.take().is_some() || self.waking {
                // Consume the complete wake gesture, including repeats and release.
                self.waking = held;
                ctx.request_repaint();
                return true;
            }
        }
        let idle = !activity
            && !held
            && settings.minutes > 0
            && now - last >= f64::from(settings.minutes) * 60.;
        if self.active.is_none() && (std::mem::take(&mut self.start) || idle) {
            let mode = self.choose(settings.mode, now);
            self.active = Some(Scene::new(mode, now));
            self.preview = None;
        }
        let Some(scene) = self.active.as_mut() else {
            return false;
        };
        ctx.set_cursor_icon(CursorIcon::None);
        let painter = ctx.layer_painter(LayerId::new(Order::Foreground, Id::new("screen-saver")));
        scene.draw(&painter, ctx.screen_rect(), now);
        true
    }

    pub fn panel(&mut self, ctx: &Context, now: f64, settings: &mut Settings) {
        if !self.open {
            return;
        }
        let mut visible = true;
        let width = (ctx.screen_rect().width() - 42.).clamp(180., 478.);
        Window::new("Screen Savers")
            .open(&mut visible)
            .resizable(false)
            .collapsible(false)
            .order(Order::Foreground)
            .default_width(width)
            .frame(Frame::window(&ctx.style()).fill(FACE))
            .show(ctx, |ui| {
                ui.set_width(width);
                let available = ctx.screen_rect().height();
                let controls = if ui.spacing().interact_size.y > 30. {
                    214.
                } else {
                    176.
                };
                let height = (available - controls).clamp(90., 265.);
                let list_width = if width < 330. { width * 0.48 } else { 149. };
                ui.horizontal_top(|ui| {
                    ui.allocate_ui_with_layout(
                        vec2(list_width, height),
                        Layout::top_down(Align::Min),
                        |ui| {
                            ui.set_width(list_width);
                            ScrollArea::vertical()
                                .max_height(height)
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    ui.spacing_mut().item_spacing.y = 1.;
                                    for mode in Mode::MODES {
                                        let text = RichText::new(mode.label()).color(
                                            if mode == settings.mode {
                                                Color32::WHITE
                                            } else {
                                                Color32::BLACK
                                            },
                                        );
                                        if ui
                                            .selectable_label(mode == settings.mode, text)
                                            .clicked()
                                        {
                                            settings.mode = mode;
                                        }
                                    }
                                });
                        },
                    );
                    ui.vertical(|ui| {
                        let preview_width = ui.available_width();
                        ui.label(RichText::new(settings.mode.label()).strong());
                        let preview_height = (height - 78.).max(48.);
                        let (rect, _) = ui.allocate_exact_size(
                            vec2(preview_width, preview_height),
                            Sense::hover(),
                        );
                        if self
                            .preview
                            .as_ref()
                            .is_none_or(|(mode, _)| *mode != settings.mode)
                        {
                            let mode = self.choose(settings.mode, now);
                            self.preview = Some((settings.mode, Scene::new(mode, now)));
                        }
                        if let Some((_, scene)) = &mut self.preview {
                            scene.draw(&ui.painter_at(rect), rect, now);
                        }
                        if height > 155. {
                            ui.label(settings.mode.description());
                        }
                    });
                });
                ui.horizontal_wrapped(|ui| {
                    ui.label("Start after");
                    let label = |m| {
                        if m == 0 {
                            "Off".to_owned()
                        } else {
                            format!("{m} min")
                        }
                    };
                    ComboBox::from_id_salt("saver-delay")
                        .selected_text(label(settings.minutes))
                        .show_ui(ui, |ui| {
                            for m in [0, 1, 2, 5, 10, 15, 30, 60] {
                                ui.selectable_value(&mut settings.minutes, m, label(m));
                            }
                        });
                });
                if available > 370. {
                    ui.label("Move, tap or press a key to return.");
                }
                ui.horizontal_wrapped(|ui| {
                    if button(ui, "Start now").clicked() {
                        self.start = true;
                        ctx.request_repaint();
                    }
                    if button(ui, "Close").clicked() {
                        self.open = false;
                    }
                });
            });
        self.open &= visible;
        if !self.open {
            self.preview = None;
        }
    }
}

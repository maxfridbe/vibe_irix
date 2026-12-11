// Rust guideline compliant 2026-02-21

//! Authentic Silicon Graphics Granite-styled in-application on-screen keyboard
//! scaled to the active desktop UI font size.

use bevy_egui::egui::*;

/// SGI Granite keyboard chassis color (cool speckled granite gray).
const CHASSIS_BG: Color32 = Color32::from_rgb(150, 157, 164);

/// SGI Granite chassis top/left highlight rim.
const CHASSIS_HI: Color32 = Color32::from_rgb(188, 194, 200);

/// SGI Granite chassis bottom/right shadow rim.
const CHASSIS_LO: Color32 = Color32::from_rgb(92, 98, 105);

/// Dark recessed keywell behind the sculpted keycaps.
const KEYWELL_BG: Color32 = Color32::from_rgb(44, 48, 54);

/// Light silver-gray cap face for alphanumeric keys (matches SGI Granite PS/2 keyboard).
const ALPHA_TOP: Color32 = Color32::from_rgb(218, 221, 224);
const ALPHA_SIDE: Color32 = Color32::from_rgb(168, 173, 178);
const ALPHA_HI: Color32 = Color32::from_rgb(240, 242, 245);

/// Darker granite cap face for modifier and control keys.
const MOD_TOP: Color32 = Color32::from_rgb(156, 163, 170);
const MOD_SIDE: Color32 = Color32::from_rgb(112, 118, 126);
const MOD_HI: Color32 = Color32::from_rgb(190, 196, 202);

/// Pressed / latched key face highlight.
const ACTIVE_TOP: Color32 = Color32::from_rgb(138, 146, 164);

/// Crisp dark charcoal legend ink.
const LEGEND_INK: Color32 = Color32::from_rgb(30, 34, 40);

/// Green LED indicator (active / inactive) in the Silicon Graphics badge recess.
const LED_ON: Color32 = Color32::from_rgb(80, 235, 110);
const LED_OFF: Color32 = Color32::from_rgb(68, 82, 74);

/// Key height multiplier relative to the active UI body font size.
const KEY_HEIGHT_MULT: f32 = 2.35;

/// Persistent state for the in-application SGI Granite on-screen keyboard.
#[derive(Default)]
pub struct OnScreenKeyboard {
    /// Whether the keyboard panel is currently open.
    pub visible: bool,
    /// Whether Shift is active for the next key press.
    shift: bool,
    /// Whether Caps Lock is latched.
    caps: bool,
    /// Whether Ctrl modifier is active for the next key press (for Unix Shell).
    ctrl: bool,
    /// Whether Alt modifier is active for the next key press.
    alt: bool,
    /// Last focused widget ID before touching a keyboard key so focus stays intact.
    last_focus: Option<Id>,
    /// Queued synthetic `egui::Event`s emitted by key presses for the next frame.
    pending_events: Vec<Event>,
}

/// Visual keycap group matching the two-tone SGI Granite keyboard.
#[derive(Clone, Copy, PartialEq, Eq)]
enum KeyTone {
    Alpha,
    Modifier,
}

/// Key action triggered when a virtual key is pressed.
#[derive(Clone, Copy)]
enum KeyAction {
    /// Normal character and its shifted character.
    Pair(char, char),
    /// Named control/navigation key.
    Key(Key),
    Shift,
    Caps,
    Ctrl,
    Alt,
}

/// Descriptor for a single sculpted keycap.
#[derive(Clone, Copy)]
struct KeyDef {
    /// Primary legend shown at top-left (or centered for modifiers).
    label: &'static str,
    /// Optional secondary legend (shifted symbol shown subtly at top-left when unshifted).
    sub: &'static str,
    /// Relative width in standard 1u key units.
    width: f32,
    /// Alpha (light) or Modifier (granite) keycap color.
    tone: KeyTone,
    /// Action emitted when tapped.
    action: KeyAction,
}

const fn k_pair(label: &'static str, sub: &'static str, lo: char, hi: char) -> KeyDef {
    KeyDef {
        label,
        sub,
        width: 1.0,
        tone: KeyTone::Alpha,
        action: KeyAction::Pair(lo, hi),
    }
}

const fn k_alpha(label: &'static str, lo: char, hi: char) -> KeyDef {
    KeyDef {
        label,
        sub: "",
        width: 1.0,
        tone: KeyTone::Alpha,
        action: KeyAction::Pair(lo, hi),
    }
}

const fn k_mod(label: &'static str, width: f32, action: KeyAction) -> KeyDef {
    KeyDef {
        label,
        sub: "",
        width,
        tone: KeyTone::Modifier,
        action,
    }
}

const fn k_fn(label: &'static str, key: Key) -> KeyDef {
    KeyDef {
        label,
        sub: "",
        width: 1.0,
        tone: KeyTone::Alpha,
        action: KeyAction::Key(key),
    }
}

impl OnScreenKeyboard {
    /// Toggles keyboard visibility.
    pub fn toggle(&mut self) {
        self.visible = !self.visible;
    }

    /// Drains all synthetic keyboard events emitted during the last frame.
    pub fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.pending_events)
    }

    /// Draws the SGI Granite on-screen keyboard scaled directly to the UI font size.
    pub fn show(&mut self, ctx: &Context, bottom_clearance: f32) {
        if let Some(focused) = ctx.memory(|m| m.focused()) {
            self.last_focus = Some(focused);
        }
        if !self.visible {
            return;
        }

        let font_px = ctx
            .style()
            .text_styles
            .get(&TextStyle::Body)
            .map(|fid| fid.size)
            .unwrap_or(14.0)
            .max(11.0);
        let key_h = (font_px * KEY_HEIGHT_MULT).round();
        let fn_h = (key_h * 0.78).round();
        let gap = (font_px * 0.22).round().max(2.0);
        let pad = (font_px * 0.75).round();
        let screen = ctx.screen_rect();

        // Main block is 15.0u wide + 3.2u nav/arrow cluster = ~18.6u total.
        let ideal_w = (font_px * 58.0).clamp(580.0, (screen.width() - 24.0).max(420.0));
        let inner_w = ideal_w - pad * 2.0;
        let nav_gap = (font_px * 0.9).round();
        let main_w = (inner_w - nav_gap) * (15.0 / 18.2);
        let nav_w = inner_w - nav_gap - main_w;

        let mut pressed_any = false;
        let mut should_hide = false;

        Area::new(Id::new("irix-osk"))
            .anchor(Align2::CENTER_BOTTOM, vec2(0.0, -(bottom_clearance + 8.0)))
            .order(Order::Foreground)
            .show(ctx, |ui| {
                let outer_resp = Frame::none()
                    .fill(CHASSIS_BG)
                    .inner_margin(Margin::same(pad))
                    .show(ui, |ui| {
                        ui.set_width(inner_w);
                        ui.spacing_mut().item_spacing = vec2(gap, gap);

                        // Top Row: Esc, F1-F4, F5-F8, F9-F12 + Silicon Graphics badge & 3 LEDs + Hide
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = vec2(gap, gap);
                            let esc_w = (main_w / 15.0).floor();
                            // Esc key in its own recessed well
                            draw_keywell(ui, |ui| {
                                if granite_key(
                                    ui,
                                    &k_mod("Esc", 1.0, KeyAction::Key(Key::Escape)),
                                    esc_w,
                                    fn_h,
                                    font_px * 0.82,
                                    false,
                                    false,
                                ) {
                                    pressed_any = true;
                                    self.handle_key(KeyAction::Key(Key::Escape));
                                }
                            });
                            ui.add_space(gap * 1.5);

                            let f_w = ((main_w - esc_w - gap * 16.0) / 12.0).max(20.0).floor();
                            let f_groups: [&[KeyDef]; 3] = [
                                &[
                                    k_fn("F1", Key::F1),
                                    k_fn("F2", Key::F2),
                                    k_fn("F3", Key::F3),
                                    k_fn("F4", Key::F4),
                                ],
                                &[
                                    k_fn("F5", Key::F5),
                                    k_fn("F6", Key::F6),
                                    k_fn("F7", Key::F7),
                                    k_fn("F8", Key::F8),
                                ],
                                &[
                                    k_fn("F9", Key::F9),
                                    k_fn("F10", Key::F10),
                                    k_fn("F11", Key::F11),
                                    k_fn("F12", Key::F12),
                                ],
                            ];
                            for group in f_groups {
                                draw_keywell(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing = vec2(gap, 0.0);
                                        for kd in group {
                                            if granite_key(
                                                ui,
                                                kd,
                                                f_w,
                                                fn_h,
                                                font_px * 0.78,
                                                false,
                                                false,
                                            ) {
                                                pressed_any = true;
                                                self.handle_key(kd.action);
                                            }
                                        }
                                    });
                                });
                                ui.add_space(gap);
                            }

                            // Right side: Silicon Graphics badge recess with 3 status LEDs + Hide key
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let hide_def = k_mod("X", 1.0, KeyAction::Key(Key::Escape));
                                if granite_key(
                                    ui,
                                    &hide_def,
                                    (font_px * 2.1).round(),
                                    fn_h,
                                    font_px * 0.85,
                                    false,
                                    false,
                                ) {
                                    should_hide = true;
                                }
                                ui.add_space(gap);
                                draw_sgi_badge(
                                    ui,
                                    (nav_w - font_px * 2.5).max(110.0),
                                    fn_h,
                                    font_px,
                                    self.ctrl,
                                    self.caps,
                                    self.shift,
                                );
                            });
                        });

                        ui.add_space((font_px * 0.45).round());

                        // Main Alphanumeric Block + Right Nav/Arrow Cluster side by side
                        ui.horizontal_top(|ui| {
                            ui.spacing_mut().item_spacing = vec2(nav_gap, 0.0);

                            // Left: Main 5-row US QWERTY keywell
                            draw_keywell(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.set_width(main_w);
                                    ui.spacing_mut().item_spacing = vec2(gap, gap);
                                    let upper = self.shift ^ self.caps;

                                    let main_rows: [&[KeyDef]; 5] = [
                                        &[
                                            k_pair("`", "~", '`', '~'),
                                            k_pair("1", "!", '1', '!'),
                                            k_pair("2", "@", '2', '@'),
                                            k_pair("3", "#", '3', '#'),
                                            k_pair("4", "$", '4', '$'),
                                            k_pair("5", "%", '5', '%'),
                                            k_pair("6", "^", '6', '^'),
                                            k_pair("7", "&", '7', '&'),
                                            k_pair("8", "*", '8', '*'),
                                            k_pair("9", "(", '9', '('),
                                            k_pair("0", ")", '0', ')'),
                                            k_pair("-", "_", '-', '_'),
                                            k_pair("=", "+", '=', '+'),
                                            k_mod("Bksp", 2.0, KeyAction::Key(Key::Backspace)),
                                        ],
                                        &[
                                            k_mod("Tab", 1.5, KeyAction::Key(Key::Tab)),
                                            k_alpha("Q", 'q', 'Q'),
                                            k_alpha("W", 'w', 'W'),
                                            k_alpha("E", 'e', 'E'),
                                            k_alpha("R", 'r', 'R'),
                                            k_alpha("T", 't', 'T'),
                                            k_alpha("Y", 'y', 'Y'),
                                            k_alpha("U", 'u', 'U'),
                                            k_alpha("I", 'i', 'I'),
                                            k_alpha("O", 'o', 'O'),
                                            k_alpha("P", 'p', 'P'),
                                            k_pair("[", "{", '[', '{'),
                                            k_pair("]", "}", ']', '}'),
                                            k_pair("\\", "|", '\\', '|'),
                                        ],
                                        &[
                                            k_mod("Caps", 1.75, KeyAction::Caps),
                                            k_alpha("A", 'a', 'A'),
                                            k_alpha("S", 's', 'S'),
                                            k_alpha("D", 'd', 'D'),
                                            k_alpha("F", 'f', 'F'),
                                            k_alpha("G", 'g', 'G'),
                                            k_alpha("H", 'h', 'H'),
                                            k_alpha("J", 'j', 'J'),
                                            k_alpha("K", 'k', 'K'),
                                            k_alpha("L", 'l', 'L'),
                                            k_pair(";", ":", ';', ':'),
                                            k_pair("'", "\"", '\'', '"'),
                                            k_mod("Enter", 2.25, KeyAction::Key(Key::Enter)),
                                        ],
                                        &[
                                            k_mod("Shift", 2.25, KeyAction::Shift),
                                            k_alpha("Z", 'z', 'Z'),
                                            k_alpha("X", 'x', 'X'),
                                            k_alpha("C", 'c', 'C'),
                                            k_alpha("V", 'v', 'V'),
                                            k_alpha("B", 'b', 'B'),
                                            k_alpha("N", 'n', 'N'),
                                            k_alpha("M", 'm', 'M'),
                                            k_pair(",", "<", ',', '<'),
                                            k_pair(".", ">", '.', '>'),
                                            k_pair("/", "?", '/', '?'),
                                            k_mod("Shift", 2.75, KeyAction::Shift),
                                        ],
                                        &[
                                            k_mod("Ctrl", 1.6, KeyAction::Ctrl),
                                            k_mod("Alt", 1.5, KeyAction::Alt),
                                            KeyDef {
                                                label: "",
                                                sub: "",
                                                width: 8.8,
                                                tone: KeyTone::Alpha,
                                                action: KeyAction::Pair(' ', ' '),
                                            },
                                            k_mod("Alt", 1.5, KeyAction::Alt),
                                            k_mod("Ctrl", 1.6, KeyAction::Ctrl),
                                        ],
                                    ];

                                    for row in main_rows {
                                        let sum_w: f32 = row.iter().map(|k| k.width).sum();
                                        let gaps = gap * (row.len().saturating_sub(1) as f32);
                                        let unit = ((main_w - gaps) / sum_w).max(16.0);
                                        ui.horizontal(|ui| {
                                            ui.spacing_mut().item_spacing = vec2(gap, 0.0);
                                            for kd in row {
                                                let w = (unit * kd.width).floor();
                                                let active = self.is_active(kd.action);
                                                if granite_key(
                                                    ui,
                                                    kd,
                                                    w,
                                                    key_h,
                                                    font_px * 0.9,
                                                    active,
                                                    upper,
                                                ) {
                                                    pressed_any = true;
                                                    self.handle_key(kd.action);
                                                }
                                            }
                                        });
                                    }
                                });
                            });

                            // Right: 3-column Nav cluster (Ins/Home/PgUp, Del/End/PgDn) + Inverted-T Arrows
                            ui.vertical(|ui| {
                                ui.set_width(nav_w);
                                ui.spacing_mut().item_spacing = vec2(gap, gap);
                                let col_w = ((nav_w - gap * 2.0 - 6.0) / 3.0).max(24.0).floor();

                                // Top 2 rows: Nav keys
                                draw_keywell(ui, |ui| {
                                    ui.spacing_mut().item_spacing = vec2(gap, gap);
                                    let nav_rows: [[KeyDef; 3]; 2] = [
                                        [
                                            k_mod("Ins", 1.0, KeyAction::Key(Key::Insert)),
                                            k_mod("Home", 1.0, KeyAction::Key(Key::Home)),
                                            k_mod("PgUp", 1.0, KeyAction::Key(Key::PageUp)),
                                        ],
                                        [
                                            k_mod("Del", 1.0, KeyAction::Key(Key::Delete)),
                                            k_mod("End", 1.0, KeyAction::Key(Key::End)),
                                            k_mod("PgDn", 1.0, KeyAction::Key(Key::PageDown)),
                                        ],
                                    ];
                                    for row in nav_rows {
                                        ui.horizontal(|ui| {
                                            ui.spacing_mut().item_spacing = vec2(gap, 0.0);
                                            for kd in row {
                                                if granite_key(
                                                    ui,
                                                    &kd,
                                                    col_w,
                                                    key_h,
                                                    font_px * 0.72,
                                                    false,
                                                    false,
                                                ) {
                                                    pressed_any = true;
                                                    self.handle_key(kd.action);
                                                }
                                            }
                                        });
                                    }
                                });

                                // Spacer row matching row 3 of main block
                                ui.add_space(key_h + gap);

                                // Bottom 2 rows: Inverted-T arrow cluster
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing = vec2(gap, gap);
                                    // Up arrow centered
                                    ui.horizontal(|ui| {
                                        ui.add_space(col_w + gap + 3.0);
                                        draw_keywell(ui, |ui| {
                                            let up = k_mod("^", 1.0, KeyAction::Key(Key::ArrowUp));
                                            if granite_key(
                                                ui,
                                                &up,
                                                col_w,
                                                key_h,
                                                font_px * 0.9,
                                                false,
                                                false,
                                            ) {
                                                pressed_any = true;
                                                self.handle_key(up.action);
                                            }
                                        });
                                    });
                                    // Left / Down / Right
                                    draw_keywell(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            ui.spacing_mut().item_spacing = vec2(gap, 0.0);
                                            for kd in [
                                                k_mod("<-", 1.0, KeyAction::Key(Key::ArrowLeft)),
                                                k_mod("v", 1.0, KeyAction::Key(Key::ArrowDown)),
                                                k_mod("->", 1.0, KeyAction::Key(Key::ArrowRight)),
                                            ] {
                                                if granite_key(
                                                    ui,
                                                    &kd,
                                                    col_w,
                                                    key_h,
                                                    font_px * 0.85,
                                                    false,
                                                    false,
                                                ) {
                                                    pressed_any = true;
                                                    self.handle_key(kd.action);
                                                }
                                            }
                                        });
                                    });
                                });
                            });
                        });
                    });

                // Paint 3D SGI Granite outer chassis bevel rim around the keyboard body.
                let r = outer_resp.response.rect;
                let p = ui.painter();
                p.line_segment(
                    [r.left_top(), r.right_top()],
                    Stroke::new(2.0_f32, CHASSIS_HI),
                );
                p.line_segment(
                    [r.left_top(), r.left_bottom()],
                    Stroke::new(2.0_f32, CHASSIS_HI),
                );
                p.line_segment(
                    [r.left_bottom(), r.right_bottom()],
                    Stroke::new(2.0_f32, CHASSIS_LO),
                );
                p.line_segment(
                    [r.right_top(), r.right_bottom()],
                    Stroke::new(2.0_f32, CHASSIS_LO),
                );
            });

        if should_hide {
            self.visible = false;
        }
        if pressed_any {
            if let Some(id) = self.last_focus {
                ctx.memory_mut(|m| m.request_focus(id));
            }
            ctx.request_repaint();
        }
    }

    /// Returns whether a modifier key is currently latched/active.
    fn is_active(&self, act: KeyAction) -> bool {
        match act {
            KeyAction::Shift => self.shift,
            KeyAction::Caps => self.caps,
            KeyAction::Ctrl => self.ctrl,
            KeyAction::Alt => self.alt,
            _ => false,
        }
    }

    /// Translates a pressed keycap into synthetic `egui::Event`s or modifier state changes.
    fn handle_key(&mut self, act: KeyAction) {
        match act {
            KeyAction::Shift => self.shift = !self.shift,
            KeyAction::Caps => self.caps = !self.caps,
            KeyAction::Ctrl => self.ctrl = !self.ctrl,
            KeyAction::Alt => self.alt = !self.alt,
            KeyAction::Pair(lo, hi) => {
                let use_upper = if lo.is_ascii_alphabetic() {
                    self.shift ^ self.caps
                } else {
                    self.shift
                };
                let ch = if use_upper { hi } else { lo };
                if self.ctrl {
                    if let Some(key) = char_to_egui_key(lo) {
                        let mods = Modifiers {
                            ctrl: true,
                            command: true,
                            alt: self.alt,
                            shift: self.shift,
                            ..Modifiers::NONE
                        };
                        self.push_key(key, mods);
                    }
                    self.ctrl = false;
                    self.alt = false;
                } else {
                    self.pending_events.push(Event::Text(ch.to_string()));
                }
                self.shift = false;
            }
            KeyAction::Key(key) => {
                let mods = Modifiers {
                    ctrl: self.ctrl,
                    command: self.ctrl,
                    alt: self.alt,
                    shift: self.shift,
                    ..Modifiers::NONE
                };
                self.push_key(key, mods);
                self.ctrl = false;
                self.alt = false;
                self.shift = false;
            }
        }
    }

    /// Emits a key-down and key-up event pair.
    fn push_key(&mut self, key: Key, modifiers: Modifiers) {
        for pressed in [true, false] {
            self.pending_events.push(Event::Key {
                key,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers,
            });
        }
    }
}

/// Paints a dark recessed keywell container around a cluster of SGI Granite keycaps.
fn draw_keywell(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui)) {
    Frame::none()
        .fill(KEYWELL_BG)
        .inner_margin(Margin::same(3.0))
        .stroke(Stroke::new(1.0_f32, CHASSIS_LO))
        .show(ui, add_contents);
}

/// Draws the recessed `"Silicon Graphics"` badge plate with 3 status LEDs (Ctrl, Caps, Shift).
fn draw_sgi_badge(
    ui: &mut Ui,
    width: f32,
    height: f32,
    font_px: f32,
    led1: bool,
    led2: bool,
    led3: bool,
) {
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, 1.0, Color32::from_rgb(138, 145, 152));
    p.rect_stroke(rect, 1.0, Stroke::new(1.0_f32, CHASSIS_LO));
    p.text(
        pos2(rect.center().x, rect.top() + height * 0.34),
        Align2::CENTER_CENTER,
        "Silicon Graphics",
        FontId::proportional((font_px * 0.78).max(9.0)),
        Color32::from_rgb(46, 52, 60),
    );
    let led_y = rect.bottom() - height * 0.24;
    for (i, on) in [led1, led2, led3].into_iter().enumerate() {
        let lx = rect.left() + width * (0.25 + i as f32 * 0.25);
        let led_rect = Rect::from_center_size(pos2(lx, led_y), vec2(8.0, 4.0));
        p.rect_filled(led_rect, 1.0, if on { LED_ON } else { LED_OFF });
    }
}

/// Paints a sculpted 3D SGI Granite keycap (beveled skirt + raised top dish + top-left legend).
fn granite_key(
    ui: &mut Ui,
    kd: &KeyDef,
    width: f32,
    height: f32,
    font_px: f32,
    active: bool,
    upper: bool,
) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    let depressed = active || resp.is_pointer_button_down_on();
    let (top_col, side_col, hi_col) = match kd.tone {
        KeyTone::Alpha => (
            if active { ACTIVE_TOP } else { ALPHA_TOP },
            ALPHA_SIDE,
            ALPHA_HI,
        ),
        KeyTone::Modifier => (if active { ACTIVE_TOP } else { MOD_TOP }, MOD_SIDE, MOD_HI),
    };

    let p = ui.painter();
    // Outer sloped keycap skirt
    p.rect_filled(rect, 2.0, side_col);
    p.rect_stroke(
        rect,
        2.0,
        Stroke::new(1.0_f32, Color32::from_rgb(56, 60, 66)),
    );

    // Sculpted raised keycap top dish (shifts down slightly when pressed)
    let inset_x = 3.0;
    let inset_top = if depressed { 3.5 } else { 2.0 };
    let inset_bot = if depressed { 2.0 } else { 4.5 };
    let dish = Rect::from_min_max(
        pos2(rect.left() + inset_x, rect.top() + inset_top),
        pos2(rect.right() - inset_x, rect.bottom() - inset_bot),
    );
    p.rect_filled(dish, 2.0, top_col);
    p.line_segment(
        [dish.left_top(), dish.right_top()],
        Stroke::new(1.0_f32, hi_col),
    );
    p.line_segment(
        [dish.left_top(), dish.left_bottom()],
        Stroke::new(1.0_f32, hi_col),
    );

    // Classic SGI top-left legend alignment (with dual legends on number/punctuation keys)
    if !kd.sub.is_empty() {
        let top_lbl = if upper { kd.sub } else { kd.sub };
        let bot_lbl = kd.label;
        p.text(
            pos2(dish.left() + 4.0, dish.top() + 2.0),
            Align2::LEFT_TOP,
            top_lbl,
            FontId::proportional((font_px * 0.72).max(8.5)),
            if upper {
                LEGEND_INK
            } else {
                Color32::from_rgb(76, 82, 90)
            },
        );
        p.text(
            pos2(dish.left() + 4.0, dish.bottom() - 2.0),
            Align2::LEFT_BOTTOM,
            bot_lbl,
            FontId::proportional((font_px * 0.85).max(9.5)),
            LEGEND_INK,
        );
    } else if !kd.label.is_empty() {
        let display = if kd.label.len() == 1 && kd.label.as_bytes()[0].is_ascii_alphabetic() {
            if upper {
                kd.label.to_ascii_uppercase()
            } else {
                kd.label.to_ascii_lowercase()
            }
        } else {
            kd.label.to_owned()
        };
        let pos = if kd.tone == KeyTone::Alpha {
            pos2(dish.left() + 4.0, dish.top() + 3.0)
        } else {
            dish.center()
        };
        let align = if kd.tone == KeyTone::Alpha {
            Align2::LEFT_TOP
        } else {
            Align2::CENTER_CENTER
        };
        p.text(
            pos,
            align,
            display,
            FontId::proportional(font_px),
            LEGEND_INK,
        );
    }

    resp.clicked()
}

/// Maps ASCII letters to `egui::Key` for `Ctrl+<letter>` chords in Unix Shell.
fn char_to_egui_key(ch: char) -> Option<Key> {
    match ch.to_ascii_lowercase() {
        'a' => Some(Key::A),
        'b' => Some(Key::B),
        'c' => Some(Key::C),
        'd' => Some(Key::D),
        'e' => Some(Key::E),
        'f' => Some(Key::F),
        'g' => Some(Key::G),
        'h' => Some(Key::H),
        'i' => Some(Key::I),
        'j' => Some(Key::J),
        'k' => Some(Key::K),
        'l' => Some(Key::L),
        'm' => Some(Key::M),
        'n' => Some(Key::N),
        'o' => Some(Key::O),
        'p' => Some(Key::P),
        'q' => Some(Key::Q),
        'r' => Some(Key::R),
        's' => Some(Key::S),
        't' => Some(Key::T),
        'u' => Some(Key::U),
        'v' => Some(Key::V),
        'w' => Some(Key::W),
        'x' => Some(Key::X),
        'y' => Some(Key::Y),
        'z' => Some(Key::Z),
        _ => None,
    }
}

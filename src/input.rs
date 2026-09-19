//! Input normalization shared by the Bevy host and event-driven tests.
//! egui supplies the long-touch recognizer; this adapter balances canceled contacts
//! and gives pointer-only pens that recognizer when Touch/pen controls are enabled.
use bevy_egui::egui::*;
use std::collections::BTreeSet;
#[derive(Default)]
pub struct ContactInput {
    contacts: BTreeSet<(u64, u64)>,
    synthetic_pen: Option<Pos2>,
    multi_contact: bool,
}
const PEN_DEVICE: TouchDeviceId = TouchDeviceId(u64::MAX);
const PEN_ID: TouchId = TouchId(1);
impl ContactInput {
    pub fn prepare(&mut self, raw: &mut RawInput, ctx: &Context, pen_mode: bool) {
        let has_touch_events = raw.events.iter().any(|e| matches!(e, Event::Touch { .. }));
        let mut cancelled = false;
        let mut touched_multiple = false;
        for event in &raw.events {
            if let Event::Touch {
                device_id,
                id,
                phase,
                ..
            } = event
            {
                match phase {
                    TouchPhase::Start => {
                        self.contacts.insert((device_id.0, id.0));
                    }
                    TouchPhase::End => {
                        self.contacts.remove(&(device_id.0, id.0));
                    }
                    TouchPhase::Cancel => {
                        self.contacts.remove(&(device_id.0, id.0));
                        cancelled = true;
                    }
                    TouchPhase::Move => {}
                }
                touched_multiple |= self.contacts.len() > 1;
            }
        }
        let was_multi = self.multi_contact;
        self.multi_contact |= touched_multiple;
        if cancelled || self.multi_contact {
            // Bevy 0.15 sends PointerGone on cancel without a balancing release.
            // Release off-target, after movement, so cancellation cannot become a click.
            raw.events.retain(|e| {
                !matches!(
                    e,
                    Event::PointerMoved(_) | Event::PointerButton { .. } | Event::PointerGone
                )
            });
            if !was_multi {
                let outside = pos2(-10000., -10000.);
                raw.events.extend([
                    Event::PointerMoved(outside),
                    Event::PointerButton {
                        pos: outside,
                        button: PointerButton::Primary,
                        pressed: false,
                        modifiers: Modifiers::NONE,
                    },
                    Event::PointerGone,
                ]);
            }
            if self.contacts.is_empty() {
                self.multi_contact = false;
            }
        }
        if !has_touch_events && self.contacts.is_empty() && !was_multi && !cancelled {
            let mut extra = Vec::new();
            for event in &raw.events {
                match event {
                    Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed: true,
                        ..
                    } if pen_mode => {
                        self.synthetic_pen = Some(*pos);
                        extra.push(pen_event(TouchPhase::Start, *pos));
                    }
                    Event::PointerMoved(pos) if self.synthetic_pen.is_some() => {
                        self.synthetic_pen = Some(*pos);
                        extra.push(pen_event(TouchPhase::Move, *pos));
                    }
                    Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed: false,
                        ..
                    } if self.synthetic_pen.take().is_some() => {
                        extra.push(pen_event(TouchPhase::End, *pos))
                    }
                    Event::PointerGone => {
                        if let Some(pos) = self.synthetic_pen.take() {
                            extra.push(pen_event(TouchPhase::Cancel, pos));
                            let outside = pos2(-10000., -10000.);
                            extra.extend([
                                Event::PointerMoved(outside),
                                Event::PointerButton {
                                    pos: outside,
                                    button: PointerButton::Primary,
                                    pressed: false,
                                    modifiers: Modifiers::NONE,
                                },
                                Event::PointerGone,
                            ]);
                        }
                    }
                    _ => {}
                }
            }
            raw.events.extend(extra);
        }
        let touch_input = pen_mode || !self.contacts.is_empty() || self.synthetic_pen.is_some();
        let touch_slop = 8. / ctx.pixels_per_point();
        ctx.options_mut(|o| {
            o.input_options.max_click_dist = if touch_input { touch_slop } else { 6. };
            o.input_options.max_click_duration = 0.6;
            o.input_options.max_double_click_delay = if touch_input { 0.45 } else { 0.3 };
        });
    }
}
fn pen_event(phase: TouchPhase, pos: Pos2) -> Event {
    Event::Touch {
        device_id: PEN_DEVICE,
        id: PEN_ID,
        phase,
        pos,
        force: None,
    }
}

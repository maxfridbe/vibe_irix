use super::*;

pub(super) fn clock(ui: &mut Ui, _time: f64) {
    use chrono::Timelike;
    let now = crate::platform::clock::now();
    let time =
        f64::from(now.num_seconds_from_midnight()) + f64::from(now.nanosecond()) / 1_000_000_000.;
    ui.ctx()
        .request_repaint_after(std::time::Duration::from_millis(100));
    let side = ui
        .available_width()
        .min((ui.available_height() - 35.).max(80.));
    let (r, _) = ui.allocate_exact_size(vec2(side, side), Sense::hover());
    let p = ui.painter();
    let c = r.center();
    let rad = side * 0.44;
    p.circle_filled(c, rad, Color32::from_rgb(230, 229, 212));
    p.circle_stroke(c, rad, Stroke::new(2.0_f32, SHADOW));
    for n in 0..60 {
        let a = n as f32 * std::f32::consts::TAU / 60.;
        let dir = vec2(a.sin(), -a.cos());
        p.line_segment(
            [
                c + dir * (rad - 5.),
                c + dir * (rad - if n % 5 == 0 { 14. } else { 8. }),
            ],
            Stroke::new(if n % 5 == 0 { 2.0_f32 } else { 1.0_f32 }, INK),
        );
    }
    let seconds = time as f32;
    for (value, period, length, width, color) in [
        (seconds, 43200., 0.48, 4.0_f32, INK),
        (seconds, 3600., 0.7, 3.0_f32, INK),
        (seconds, 60., 0.79, 1.0_f32, Color32::from_rgb(133, 48, 54)),
    ] {
        let a = value / period * std::f32::consts::TAU;
        p.line_segment(
            [c, c + vec2(a.sin(), -a.cos()) * rad * length],
            Stroke::new(width, color),
        );
    }
    p.circle_filled(c, 4., INK);
    ui.label(now.format("%H:%M:%S  •  %Y-%m-%d  UTC%:z").to_string());
}

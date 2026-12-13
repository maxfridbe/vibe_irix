use super::*;
use chrono::{Datelike, Months, NaiveDate};

fn shift(date: NaiveDate, months: i32) -> NaiveDate {
    let delta = Months::new(months.unsigned_abs());
    if months < 0 {
        date.checked_sub_months(delta)
    } else {
        date.checked_add_months(delta)
    }
    .filter(|d| (1..=9999).contains(&d.year()))
    .unwrap_or(date)
}

pub(super) fn show(ui: &mut Ui, w: &mut ShellWindow) {
    let today = crate::platform::clock::now().date_naive();
    let mut date = w.calendar.unwrap_or(today);
    ui.horizontal(|ui| {
        if button(ui, "<").on_hover_text("Previous month").clicked() {
            date = shift(date, -1);
        }
        ui.label(
            RichText::new(date.format("%B").to_string())
                .italics()
                .color(Color32::DARK_BLUE),
        );
        ui.label(
            RichText::new(date.year().to_string())
                .italics()
                .color(Color32::from_rgb(169, 0, 0)),
        );
        if button(ui, ">").on_hover_text("Next month").clicked() {
            date = shift(date, 1);
        }
        if button(ui, "Today").clicked() {
            date = today;
        }
    });
    ui.separator();
    let cell = vec2(
        ui.available_width() / 7.,
        ((ui.available_height() - 24.) / 7.).clamp(15., 44.),
    );
    let first = date.with_day(1).unwrap();
    let offset = first.weekday().num_days_from_sunday() as usize;
    let (grid, _) = ui.allocate_exact_size(cell * 7., Sense::hover());
    let slot = |i: usize| {
        Rect::from_min_size(grid.min + cell * vec2((i % 7) as f32, (i / 7) as f32), cell)
    };
    let font = FontId::proportional((cell.x * 0.38).min(cell.y * 0.72).clamp(9., 16.));
    for (i, name) in ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"]
        .iter()
        .enumerate()
    {
        ui.painter().text(
            slot(i).center(),
            Align2::CENTER_CENTER,
            name,
            font.clone(),
            INK,
        );
    }
    ui.painter().hline(
        grid.x_range(),
        grid.top() + cell.y,
        Stroke::new(1.0_f32, SHADOW),
    );
    for day in 1..=31 {
        let Some(d) = first.with_day(day) else { break };
        let r = slot(6 + offset + day as usize);
        let response = ui.interact(r, ui.id().with(("day", day)), Sense::click());
        if response.clicked() {
            date = d;
        }
        if date == d || response.hovered() {
            ui.painter().rect_filled(
                r.shrink(1.),
                0.,
                if date == d {
                    Color32::from_rgb(65, 68, 112)
                } else {
                    Color32::LIGHT_GRAY
                },
            );
        }
        ui.painter().text(
            r.center(),
            Align2::CENTER_CENTER,
            day.to_string(),
            font.clone(),
            if date == d { Color32::WHITE } else { INK },
        );
        if d == today {
            ui.painter().rect_stroke(
                r.shrink(1.),
                0.,
                Stroke::new(1.5_f32, Color32::from_rgb(186, 36, 22)),
            );
        }
    }
    ui.label(date.format("%A, %B %-d, %Y").to_string());
    w.calendar = (date != today).then_some(date);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn handles_leap_year_and_new_year() {
        let jan = NaiveDate::from_ymd_opt(2024, 1, 31).unwrap();
        assert_eq!(shift(jan, 1).day(), 29);
        assert_eq!(shift(jan, -1).year(), 2023);
    }
}

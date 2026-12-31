//! Halaman Pengingat: istirahat, jam tidur, keadaan laptop, waktu salat, dan daftar buatan pengguna.

use accesskit::Role;
use chrono::Local;

use super::super::canvas::Rect;
use super::super::icons::Icon;
use super::super::theme::{BODY, SMALL, STRONG};
use super::super::ui::{Button, Choice, FieldOptions, Ui};
use super::connect::section;
use super::model::State;
use super::settings::{Rows, flip};
use crate::prayer;
use crate::reminder::{Reminder, parse};

const BREAKS: [u32; 6] = [0, 30, 45, 60, 90, 120];
const BEDTIMES: [&str; 7] = ["", "21:00", "22:00", "22:30", "23:00", "23:30", "00:00"];
const BEFORE: [u32; 5] = [0, 5, 10, 15, 30];
const DAYS: [&str; 4] = ["daily", "workdays", "weekend", "once"];
const MOST: usize = 30;

pub fn draw(ui: &mut Ui, state: &mut State, x: f32, y: f32, w: f32) -> f32 {
    let words = ui.words;
    let settings = state.settings();
    let top = section(ui, "", words.t("reminders.hint"), x, y, w);
    let mut rows = Rows::new(x, top, w);
    let minutes = |count: u32, none: &str| match count {
        0 => Choice::new(words.t(none)),
        count => Choice::new(words.fill("unit.minutes", &[("count", &count.to_string())])),
    };
    let choices = BREAKS.map(|count| minutes(count, "reminders.off"));
    let now = BREAKS.iter().position(|one| *one == settings.break_minutes).unwrap_or(0);
    if let Some(index) = rows.pick(ui, words.t("reminders.break"), &choices, now) {
        state.change(|settings| settings.break_minutes = BREAKS[index]);
    }
    let choices = BEDTIMES.map(|time| match time {
        "" => Choice::new(words.t("reminders.off")),
        time => Choice::new(time.replace(':', ".")),
    });
    let now = BEDTIMES.iter().position(|one| *one == settings.bedtime).unwrap_or(0);
    if let Some(index) = rows.pick(ui, words.t("reminders.bedtime"), &choices, now) {
        state.change(|settings| settings.bedtime = BEDTIMES[index].into());
    }
    let (label, hint) = (words.t("reminders.device"), words.t("reminders.deviceHint"));
    let clicked = rows.toggle(ui, label, hint, settings.remind_device, false);
    flip(state, clicked, |settings| &mut settings.remind_device);
    let (label, hint) = (words.t("reminders.prayer"), words.t("reminders.prayerHint"));
    let clicked = rows.toggle(ui, label, hint, settings.prayer, false);
    flip(state, clicked, |settings| &mut settings.prayer);
    let cities = prayer::CITIES.map(|(name, ..)| Choice::new(name));
    let now = prayer::CITIES.iter().position(|one| one.0 == settings.city).unwrap_or(0);
    if let Some(index) = rows.pick(ui, words.t("reminders.city"), &cities, now) {
        state.change(|settings| settings.city = prayer::CITIES[index].0.into());
    }
    if settings.prayer {
        let choices = BEFORE.map(|count| minutes(count, "reminders.onTime"));
        let now = BEFORE.iter().position(|one| *one == settings.prayer_before).unwrap_or(0);
        if let Some(index) = rows.pick(ui, words.t("reminders.before"), &choices, now) {
            state.change(|settings| settings.prayer_before = BEFORE[index]);
        }
        rows.y = times(ui, &settings.city, x, rows.y + 16.0, w);
    }
    own(ui, state, x, rows.y + 40.0, w)
}

/// Lima waktu salat hari ini, berjajar.
fn times(ui: &mut Ui, city: &str, x: f32, y: f32, w: f32) -> f32 {
    let area = Rect::new(x, y, w, 64.0);
    ui.fill(area, 10.0, ui.theme.sunken);
    let wide = w / 5.0;
    let today = prayer::times(Local::now().date_naive(), city);
    for (index, (name, time)) in prayer::NAMES.into_iter().zip(today).enumerate() {
        let name = ui.words.t(&format!("prayer.{name}"));
        let time = time.format("%H.%M").to_string();
        let cell = Rect::new(x + index as f32 * wide + 16.0, y, wide - 16.0, 64.0);
        ui.left(name, Rect { y: y + 12.0, h: 18.0, ..cell }, SMALL, ui.theme.muted);
        ui.left(&time, Rect { y: y + 31.0, h: 21.0, ..cell }, STRONG, ui.theme.ink);
        ui.say(Role::Label, &format!("{name}: {time}"), cell);
    }
    area.bottom()
}

fn own(ui: &mut Ui, state: &mut State, x: f32, y: f32, w: f32) -> f32 {
    let words = ui.words;
    let mut y = section(ui, words.t("reminders.own"), words.t("reminders.ownHint"), x, y, w);
    let reminders = state.settings().reminders.clone();
    let add = Button::new(words.t("reminders.add")).icon(Icon::Plus).disabled(reminders.len() >= MOST);
    let wide = ui.button_width(&add);
    let days = DAYS.map(|name| Choice::new(words.t(&format!("reminders.{name}"))));
    let now = DAYS.iter().position(|one| *one == state.reminder.days).unwrap_or(0);
    let picker = (0..days.len()).map(|index| ui.picker_width(&days, index, false)).fold(0.0, f32::max);
    let time_wide = 92.0;
    let text_wide = w - wide - picker - time_wide - 24.0;
    let field = |x: f32, wide: f32| Rect::new(x, y, wide, 32.0);
    let label = words.t("reminders.text");
    let options = FieldOptions { placeholder: label, most: 120, ..Default::default() };
    let text = ui.field("isi pengingat", label, field(x, text_wide), &mut state.reminder.text, &options);
    let left = x + text_wide + 8.0;
    let options = FieldOptions { placeholder: "09:30", most: 5, ..Default::default() };
    let time = field(left, time_wide);
    let time = ui.field("jam pengingat", words.t("reminders.time"), time, &mut state.reminder.time, &options);
    let left = left + time_wide + 8.0;
    if let Some(index) =
        ui.picker("hari pengingat", words.t("reminders.days"), field(left, picker), &days, now, false)
    {
        state.reminder.days = DAYS[index].into();
    }
    let clicked = ui.button("tambah pengingat", x + w - wide, y, wide, &add);
    y += 40.0;
    // Titik juga lazim dipakai untuk menulis jam.
    let typed = parse(&state.reminder.time.replace('.', ":"));
    let has_text = !state.reminder.text.trim().is_empty();
    if clicked || text.submitted || time.submitted {
        match typed.filter(|_| has_text && reminders.len() < MOST) {
            Some(time) => {
                let one = Reminder {
                    id: ui.now.to_string(),
                    text: state.reminder.text.trim().to_owned(),
                    time: time.format("%H:%M").to_string(),
                    days: state.reminder.days.clone(),
                };
                state.change(|settings| settings.reminders.push(one));
                (state.reminder.text, state.reminder.time) = Default::default();
                state.reminder_error = None;
            }
            None => {
                state.reminder_error = Some(if has_text { "reminders.badTime" } else { "reminders.noText" });
            }
        }
        ui.dirty = true;
    }
    if let Some(error) = state.reminder_error {
        y += ui.paragraph(words.t(error), x, y, w, SMALL, ui.theme.bad) + 4.0;
    }
    if reminders.is_empty() {
        return y;
    }
    y += 8.0;
    ui.rule(x, y, w);
    for one in &reminders {
        let line = Rect::new(x, y, w - 48.0, 48.0);
        ui.left(&one.time.replace(':', "."), Rect { w: 56.0, ..line }, STRONG, ui.theme.ink);
        let when = words.t(&format!("reminders.{}", one.days));
        let aside = ui.width(when, SMALL).ceil() + 1.0;
        ui.left(&one.text, Rect::new(x + 56.0, y, line.w - 72.0 - aside, 48.0), BODY, ui.theme.ink);
        ui.right(when, line, SMALL, ui.theme.muted);
        ui.say(Role::Label, &format!("{}, {}, {when}", one.text, one.time), line);
        let label = words.fill("reminders.remove", &[("text", &one.text)]);
        if ui.icon_button(("hapus pengingat", &one.id), x + w - 36.0, y + 8.0, Icon::Trash, &label, &label) {
            state.change(|settings| settings.reminders.retain(|other| other.id != one.id));
        }
        y += 48.0;
        ui.rule(x, y, w);
    }
    y
}

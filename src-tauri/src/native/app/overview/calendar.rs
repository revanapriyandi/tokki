//! Kalender satu tahun: satu kotak untuk setiap hari, makin pekat makin banyak tokennya.

use accesskit::Role;

use super::super::super::canvas::{Align, Ink, Rect};
use super::super::super::icons::Icon;
use super::super::super::theme::{BODY, SMALL, mix};
use super::super::super::ui::{Button, Node, Ui, id, keys};
use super::super::super::words::{Words, iso_day};
use super::super::model::{Command, State};
use super::super::parts::skeleton;
use super::{PADDING, card, title};
use crate::usage::calendar::{Calendar, Day};

const TOP: f32 = 94.0;
const NAMES: f32 = 40.0;
const GAP: f32 = 3.0;
const WEEKS: f32 = 53.0;

fn pitch(width: f32) -> f32 {
    (width - 2.0 * PADDING - NAMES) / WEEKS
}

pub fn height(width: f32) -> f32 {
    TOP + 7.0 * pitch(width) + 50.0
}

fn spoken(words: Words, day: &Day) -> String {
    let name = words.weekday(day.start);
    if day.tokens == 0 {
        return words.fill("overview.calendarNone", &[("day", &name)]);
    }
    let (tokens, cost) = (words.compact(day.tokens), words.money(day.cost));
    words.fill("overview.calendarDay", &[("day", &name), ("tokens", &tokens), ("cost", &cost)])
}

/// Kiri dan kanan berpindah seminggu, atas dan bawah berpindah sehari.
fn steer(ui: &mut Ui, at: usize, last: usize) -> Option<usize> {
    let moves = [
        (keys::LEFT, at.saturating_sub(7)),
        (keys::RIGHT, (at + 7).min(last)),
        (keys::UP, at.saturating_sub(1)),
        (keys::DOWN, (at + 1).min(last)),
        (keys::HOME, 0),
        (keys::END, last),
    ];
    let target = moves.into_iter().find_map(|(code, target)| ui.key(code).then_some(target))?;
    (ui.focus_visible, ui.dirty) = (true, true);
    Some(target)
}

pub fn draw(ui: &mut Ui, state: &mut State, area: Rect, time: f64) {
    let words = ui.words;
    card(ui, area);
    let heading = words.t("overview.calendar");
    let wide = area.w - 2.0 * PADDING;
    title(ui, heading, words.t("overview.calendarHint"), area, wide);
    let mut taken = 0.0;
    if let Some(year) = state.recap_year {
        let label = words.fill("recap.title", &[("year", &year.to_string())]);
        let button = Button::new(&label).icon(Icon::Sparkles);
        let room = ui.button_width(&button);
        taken = room + 16.0;
        if ui.button("buka kilas balik", area.right() - PADDING - room, area.y + 16.0, room, &button) {
            state.send(Command::OpenRecap);
        }
    }
    let x = area.x + PADDING;
    let Some(calendar) = state.calendar.clone() else {
        skeleton(ui, &[Rect::new(x, area.y + TOP, wide, area.h - TOP - 24.0)]);
        return;
    };
    let Calendar { days, busiest, .. } = &*calendar;
    let Some(last) = days.len().checked_sub(1) else { return };
    let step = pitch(area.w);
    let grid = Rect::new(x + NAMES, area.y + TOP, step * WEEKS, step * 7.0);
    let cell = |index: usize| {
        let (week, day) = ((index / 7) as f32, (index % 7) as f32);
        Rect::new(grid.x + week * step, grid.y + day * step, step - GAP, step - GAP)
    };

    let at = state.calendar_day.map_or(last, |index| index.min(last));
    let mut node = Node::new(Role::Slider, format!("{heading}. {}", words.t("overview.calendarHint")));
    node = node.value(spoken(words, &days[at]));
    node.range = Some([at as f64, 0.0, last as f64]);
    let press = ui.press(id("kalender"), grid, 6.0, node);
    let mouse = ui.mouse();
    let under = |from: f32, most: f32| (from / step).max(0.0).min(most) as usize;
    let mut picked = press
        .hovered
        .then(|| under(mouse.0 - grid.x, WEEKS - 1.0) * 7 + under(mouse.1 - grid.y, 6.0))
        .filter(|index| *index <= last);
    if press.focused {
        let kept = ui.focus_visible.then_some(at);
        picked = steer(ui, at, last).or(picked).or(kept);
    }
    ui.hand &= !(press.hovered && picked.is_none());
    state.calendar_day = picked;

    for day in [0, 2, 4] {
        let place = Rect::new(x, grid.y + day as f32 * step - 1.0, NAMES - 6.0, step - GAP + 2.0);
        ui.left(words.weekday_short(days[day].start), place, SMALL, ui.theme.muted);
    }
    // Nama bulan hanya di minggu pertamanya, dan tidak di kolom yang terlalu dekat ke tepi.
    let month = |index: usize| iso_day(days[index].start)[..7].to_owned();
    for week in 1..last / 7 {
        if month(week * 7) != month((week - 1) * 7) {
            let name = words.day(days[week * 7].start);
            let name = name.split(' ').find(|part| part.parse::<u32>().is_err()).unwrap_or(&name).to_owned();
            let place = Rect::new(grid.x + week as f32 * step, grid.y - 22.0, 48.0, 18.0);
            ui.left(&name, place, SMALL, ui.theme.muted);
        }
    }

    let most = busiest.map_or(1, |index| days[index].tokens).max(1) as f64;
    // Akar kuadrat membuat hari yang sepi tetap terbedakan dari hari kosong.
    let shade =
        |ui: &Ui, share: f64| mix(ui.theme.activity, 0.18 + 0.82 * share.sqrt() as f32, ui.theme.raised);
    let shown = Rect::new(grid.x - 4.0, grid.y - 4.0, (grid.w + 8.0) * ui.entered(time, 7), grid.h + 8.0);
    ui.clipped(shown, |ui| {
        for (index, day) in days.iter().enumerate() {
            let color = if day.tokens == 0 { ui.theme.sunken } else { shade(ui, day.tokens as f64 / most) };
            ui.fill(cell(index), 3.0, color);
        }
        if let Some(index) = picked {
            let around = cell(index).grown(1.0).moved(0.0, ui.shift);
            ui.canvas.stroke(around, 4.0, 2.0, Ink(ui.theme.ink, ui.alpha));
        }
    });

    let count = |key: &str, count: usize| words.fill(key, &[("count", &words.number(count as i64))]);
    let text = match (picked, busiest) {
        (Some(index), _) => spoken(words, &days[index]),
        (None, Some(index)) => {
            let tokens = words.compact(days[*index].tokens);
            words.fill(
                "overview.calendarBusiest",
                &[("day", &words.weekday(days[*index].start)), ("tokens", &tokens)],
            )
        }
        _ => String::new(),
    };
    ui.right(&text, Rect::new(x, area.y + 21.0, wide - taken, 22.0), BODY, ui.theme.muted);
    let foot = Rect::new(x, grid.bottom() + 14.0, wide, 18.0);
    let facts = [
        count("overview.active", calendar.active),
        count("overview.streak", calendar.streak),
        count("overview.longest", calendar.longest),
    ]
    .join(" · ");
    ui.left(&facts, foot, SMALL, ui.theme.ink);
    let (less, more) = (words.t("overview.less"), words.t("overview.more"));
    let mut right = foot.right() - ui.width(more, SMALL);
    ui.right(more, foot, SMALL, ui.theme.muted);
    right -= 5.0 * 15.0 + 8.0;
    for level in 0..5 {
        let color = if level == 0 { ui.theme.sunken } else { shade(ui, (f64::from(level) / 4.0).powi(2)) };
        ui.fill(Rect::new(right + level as f32 * 15.0, foot.y + 3.0, 12.0, 12.0), 3.0, color);
    }
    let place = Rect::new(right - 88.0, foot.y, 80.0, 18.0);
    ui.text(less, place, SMALL, ui.theme.muted, Align::Right);

    if press.clicked
        && let Some(index) = picked.filter(|index| days[*index].tokens > 0)
    {
        state.calendar_day = None;
        ui.scroll_to_top(state.scroll_key());
        state.show_day(iso_day(days[index].start).parse().ok());
    }
}

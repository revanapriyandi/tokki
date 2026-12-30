//! Tab Harga model: menyinkronkan harga resmi, dan mengisi harga satu per satu.

use std::rc::Rc;

use accesskit::Role;

use super::super::canvas::Rect;
use super::super::icons::Icon;
use super::super::theme::{BODY, SMALL, SMALL_STRONG, STRONG};
use super::super::ui::{Button, Choice, FieldOptions, Node, Ui, id};
use super::super::words::matches;
use super::connect::{section, split};
use super::model::{Command, Job, PriceDraft, State, parse_number};
use super::parts::{Cat, empty_state, list_skeleton, show_all, shown_count, tool_name};
use super::settings::Rows;
use crate::usage::price_list::ModelPrice;
use crate::usage::pricing::Price;
use crate::usage::summary::Totals;

const VISIBLE: usize = 40;
const ROW: f32 = 46.0;
const FIELDS: [&str; 4] = ["price.input", "price.output", "price.cacheRead", "price.cacheWrite"];

pub fn draw(ui: &mut Ui, state: &mut State, x: f32, y: f32, w: f32) -> f32 {
    let words = ui.words;
    let y = sync(ui, state, x, y, w);
    let y = split(ui, x, y, w);
    let add = Button::new(words.t("prices.add")).icon(Icon::Plus);
    let wide = ui.button_width(&add);
    if ui.button("tambah model", x + w - wide, y, wide, &add) {
        state.price_edit = Some(PriceDraft { is_new: true, ..Default::default() });
        ui.focus_to("nama model baru");
    }
    let y = section(ui, words.t("prices.yours"), words.t("prices.unit"), x, y, w);
    let Some(list) = state.price_list.clone() else {
        return list_skeleton(ui, Rect::new(x, y, w, 0.0), 6, false);
    };
    let y = filters(ui, state, &list, x, y, w);
    let mut y = y;
    if let Some(draft) = state.price_edit.clone().filter(|draft| draft.is_new) {
        y = editor(ui, state, &list, draft, None, x, y, w) + 12.0;
    }
    rows(ui, state, &list, x, y, w)
}

/// Kapan terakhir disamakan dengan daftar resmi, tombolnya, dan pilihan otomatisnya.
fn sync(ui: &mut Ui, state: &mut State, x: f32, y: f32, w: f32) -> f32 {
    let words = ui.words;
    let y = section(ui, words.t("prices.syncTitle"), "", x, y, w);
    let button =
        Button::new(words.t("prices.sync")).solid().icon(Icon::RefreshCw).busy(state.price_job == Job::Busy);
    let wide = ui.button_width(&button);
    if ui.button("perbarui harga", x + w - wide, y, wide, &button) {
        (state.price_job, state.prices_changed) = (Job::Busy, None);
        state.send(Command::RefreshPrices);
    }
    let when = match state.prices_at {
        Some(time) => words.fill("settings.pricesUpdated", &[("time", &words.relative(time, ui.now))]),
        None => words.t("settings.pricesBundled").to_owned(),
    };
    let (text, color) = match (state.price_job, state.prices_changed) {
        (Job::Failed, _) => (words.t("settings.pricesFailed").to_owned(), ui.theme.bad),
        (_, Some(0)) => (words.t("prices.same").to_owned(), ui.theme.good),
        (_, Some(count)) => (words.fill("prices.changed", &[("count", &count.to_string())]), ui.theme.good),
        _ => (when, ui.theme.muted),
    };
    let line = Rect::new(x, y, w - wide - 16.0, 32.0);
    ui.left(&text, line, BODY, color);
    ui.status("harga", &text, line);
    ui.rule(x, y + 46.0, w);
    let mut rows = Rows::new(x, y + 61.0, w);
    let on = state.settings().update_prices;
    if rows.toggle(ui, words.t("prices.auto"), words.t("settings.updatePricesHint"), on, false) {
        state.change(|settings| settings.update_prices = !on);
    }
    rows.y
}

fn custom(state: &State, entry: &ModelPrice) -> Option<Price> {
    state.settings().prices.get(&entry.model).copied()
}

fn is_missing(state: &State, entry: &ModelPrice) -> bool {
    entry.totals.tokens > 0 && entry.official.is_none() && custom(state, entry).is_none()
}

fn filters(ui: &mut Ui, state: &mut State, list: &[ModelPrice], x: f32, y: f32, w: f32) -> f32 {
    let words = ui.words;
    let used = list.iter().filter(|entry| entry.totals.tokens > 0).count();
    let missing = list.iter().filter(|entry| is_missing(state, entry)).count();
    let counts = [
        ("prices.used", used),
        ("prices.missing", missing),
        ("prices.custom", state.settings().prices.len()),
        ("prices.all", list.len()),
    ];
    let options = counts.map(|(key, count)| format!("{} {count}", words.t(key)));
    let label = words.t("prices.filter");
    if let Some(index) = ui.segmented("saringan harga", label, x, y, &options, Some(state.price_filter)) {
        state.price_filter = index;
        state.show_all.remove("harga");
    }
    let left = ui.segmented_width(&options) + 16.0;
    let wide = (w - left).min(240.0);
    ui.search("cari model", words.t("prices.search"), x + w - wide, y, wide, &mut state.price_query);
    y + 48.0
}

/// Letak kolom angka, dihitung dari kanan.
fn columns(x: f32, w: f32) -> [Rect; 5] {
    let right = x + w - 40.0;
    [0, 1, 2, 3, 4].map(|index| Rect::new(right - 88.0 * (5 - index) as f32, 0.0, 84.0, 0.0))
}

fn rows(ui: &mut Ui, state: &mut State, list: &Rc<Vec<ModelPrice>>, x: f32, y: f32, w: f32) -> f32 {
    let words = ui.words;
    let searching = !state.price_query.trim().is_empty();
    let mut found: Vec<&ModelPrice> = list
        .iter()
        .filter(|entry| match state.price_filter {
            0 => entry.totals.tokens > 0,
            1 => is_missing(state, entry),
            2 => custom(state, entry).is_some(),
            _ => true,
        })
        .filter(|entry| !searching || matches(&state.price_query, &[&entry.model]))
        .collect();
    // Model yang baru saja diisi tidak boleh hilang dari daftar selama masih disunting.
    if let Some(draft) = state.price_edit.as_ref().filter(|draft| !draft.is_new)
        && !found.iter().any(|entry| entry.model == draft.model)
        && let Some(entry) = list.iter().find(|entry| entry.model == draft.model)
    {
        found.insert(0, entry);
    }
    if found.is_empty() {
        let done = state.price_filter == 1 && !searching;
        let (cat, key) = if done { (Cat::Calm, "prices.done") } else { (Cat::Curious, "prices.none") };
        return empty_state(ui, Rect::new(x, y, w, 0.0), cat, words.t(key), "", &[], true).0;
    }
    let places = columns(x, w);
    for (place, key) in places.iter().zip(FIELDS.into_iter().chain(["prices.usage"])) {
        ui.right(words.t(key), Rect { y, h: 28.0, ..*place }, SMALL, ui.theme.muted);
    }
    let mut y = y + 30.0;
    ui.rule(x, y, w);
    let shown = shown_count(state, "harga", found.len(), VISIBLE);
    for entry in &found[..shown] {
        y = row(ui, state, list, entry, &places, x, y, w);
    }
    show_all(ui, state, "harga", found.len(), VISIBLE, x, y)
}

#[allow(clippy::too_many_arguments)]
fn row(
    ui: &mut Ui,
    state: &mut State,
    list: &Rc<Vec<ModelPrice>>,
    entry: &ModelPrice,
    places: &[Rect; 5],
    x: f32,
    y: f32,
    w: f32,
) -> f32 {
    let words = ui.words;
    let mine = custom(state, entry);
    let price = mine.or(entry.official);
    let open = state.price_edit.as_ref().is_some_and(|draft| !draft.is_new && draft.model == entry.model);
    let area = Rect::new(x, y, w, ROW);
    let (badge, color) = match (mine, entry.official) {
        (Some(_), _) => ("prices.custom", ui.theme.focus),
        (None, Some(_)) => ("prices.official", ui.theme.muted),
        (None, None) => ("prices.missing", ui.theme.warn),
    };
    let values = price.map(|price| [price.input, price.output, price.cache_read, price.cache_write_5m]);
    let texts = values.map(|all| all.map(|value| words.rate(value)));
    let spoken = words.fill("prices.edit", &[("model", &entry.model)]);
    let detail = texts.as_ref().map_or(words.t("prices.missing").to_owned(), |all| all.join(", "));
    let node = Node::new(Role::Button, spoken).value(detail).expanded(open);
    let press = ui.press(id(("harga model", &entry.model)), area, 8.0, node);
    ui.wash(area, 8.0, ui.theme.sunken, press.glow);
    let room = places[0].x - x - 12.0;
    let name = Rect::new(x + 8.0, y + 4.0, room, 20.0);
    ui.left(&entry.model, name, STRONG, ui.theme.ink);
    let tools: Vec<_> = entry.tools.iter().map(|tool| tool_name(tool)).collect();
    let badge = words.t(badge);
    let below = Rect::new(x + 8.0, y + 23.0, room, 18.0);
    ui.left(badge, below, SMALL_STRONG, color);
    let after = ui.width(badge, SMALL_STRONG) + 8.0;
    let rest = Rect { x: below.x + after, w: (room - after).max(0.0), ..below };
    ui.left(&tools.join(", "), rest, SMALL, ui.theme.muted);
    for (index, place) in places.iter().enumerate() {
        let cell = Rect { y, h: ROW, ..*place };
        if index == 4 {
            let tokens = entry.totals.tokens;
            let text = if tokens > 0 { words.compact(tokens) } else { "–".into() };
            ui.right(&text, cell, BODY, ui.theme.muted);
        } else {
            let text = texts.as_ref().map_or("–", |all| all[index].as_str());
            ui.right(text, cell, if index < 2 { STRONG } else { BODY }, ui.theme.ink);
        }
    }
    let turn = ui.ease(id(("panah harga", &entry.model)), if open { 1.0 } else { 0.0 }, 16.0);
    ui.chevron(Rect::new(x + w - 32.0, y, 24.0, ROW), 14.0, turn, ui.theme.muted);
    if press.clicked {
        if open { state.price_edit = None } else { edit(ui, state, entry) }
    }
    let mut bottom = y + ROW;
    if let Some(draft) = state.price_edit.clone().filter(|_| open) {
        bottom = editor(ui, state, list, draft, Some(entry), x, bottom, w) + 12.0;
    }
    ui.rule(x, bottom, w);
    bottom + 1.0
}

/// Membuka isian sebuah model dengan harganya yang sekarang, dan menaruh kursor di kotak pertama.
fn edit(ui: &mut Ui, state: &mut State, entry: &ModelPrice) {
    let price = custom(state, entry).or(entry.official);
    let values = price.map(|price| written(ui, &price)).unwrap_or_default();
    state.price_edit = Some(PriceDraft { model: entry.model.clone(), values, is_new: false });
    ui.focus_to(("isian harga", 0usize));
}

fn written(ui: &Ui, price: &Price) -> [String; 4] {
    [price.input, price.output, price.cache_read, price.cache_write_5m].map(|value| {
        let text = value.to_string();
        if ui.words.english { text } else { text.replace('.', ",") }
    })
}

/// Harga dari isian. Cache yang kosong dihitung sama dengan input, seperti model tanpa potongan cache.
pub fn read(values: &[String; 4]) -> Option<Price> {
    let input = parse_number(&values[0])?;
    let output = parse_number(&values[1])?;
    let cache = |text: &str| if text.trim().is_empty() { Some(input) } else { parse_number(text) };
    let (cache_read, cache_write) = (cache(&values[2])?, cache(&values[3])?);
    Some(Price {
        input,
        output,
        cache_read,
        cache_write_5m: cache_write,
        cache_write_1h: cache_write,
        long: None,
    })
}

/// Beberapa angka yang ditempel sekaligus, misalnya `3 / 15 / 0,3 / 3,75` atau dari sel lembar kerja.
pub fn split_numbers(text: &str) -> Vec<String> {
    let parts = text.split(|letter: char| letter.is_whitespace() || "/;|$".contains(letter));
    let parts = parts.map(|part| part.trim_matches(|letter: char| !letter.is_ascii_digit()));
    parts.filter(|part| parse_number(part).is_some()).map(str::to_owned).collect()
}

pub fn worth(totals: &Totals, price: &Price) -> f64 {
    let parts = [
        (totals.input, price.input),
        (totals.output, price.output),
        (totals.cache_read, price.cache_read),
        (totals.cache_write, price.cache_write_5m),
    ];
    parts.iter().map(|(tokens, price)| *tokens as f64 * price / 1e6).sum()
}

#[allow(clippy::too_many_arguments)]
fn editor(
    ui: &mut Ui,
    state: &mut State,
    list: &Rc<Vec<ModelPrice>>,
    mut draft: PriceDraft,
    entry: Option<&ModelPrice>,
    x: f32,
    y: f32,
    w: f32,
) -> f32 {
    let words = ui.words;
    let known = id(("tinggi isian harga", draft.is_new));
    let panel = Rect::new(x, y, w, ui.remembered(known, 200.0));
    ui.fill(panel, 10.0, ui.theme.sunken);
    let (left, room) = (x + 16.0, w - 32.0);
    let mut top = y + 14.0;
    if draft.is_new {
        let label = words.t("prices.name");
        ui.left(label, Rect::new(left, top, room, 18.0), SMALL, ui.theme.muted);
        let options =
            FieldOptions { placeholder: words.t("prices.nameHint"), most: 120, ..Default::default() };
        ui.field(
            "nama model baru",
            label,
            Rect::new(left, top + 20.0, room, 32.0),
            &mut draft.model,
            &options,
        );
        top += 64.0;
    }
    // Tempelan berisi beberapa angka dibagi ke kotak-kotaknya, mulai dari yang sedang difokus.
    let focused = (0..4usize).find(|index| ui.is_focused(("isian harga", *index)));
    if let Some(first) = focused {
        let numbers = split_numbers(&ui.input.text);
        if numbers.len() > 1 {
            ui.input.text.clear();
            for (value, number) in draft.values.iter_mut().skip(first).zip(numbers) {
                *value = number;
            }
        }
    }
    let wide = (room - 3.0 * 12.0 - 212.0) / 4.0;
    let mut enter = None;
    let same = draft.values[0].clone();
    for (index, key) in FIELDS.into_iter().enumerate() {
        let place = left + index as f32 * (wide + 12.0);
        ui.left(words.t(key), Rect::new(place, top, wide, 18.0), SMALL, ui.theme.muted);
        let hint = if index > 1 { same.as_str() } else { "0" };
        let options = FieldOptions {
            numeric: true,
            most: 14,
            align_right: true,
            placeholder: hint,
            ..Default::default()
        };
        let label = format!("{}, {}", draft.model, words.t(key));
        let area = Rect::new(place, top + 20.0, wide, 32.0);
        if ui.field(("isian harga", index), &label, area, &mut draft.values[index], &options).submitted {
            enter = Some(index);
        }
    }
    copy_from(ui, list, &mut draft, Rect::new(left + room - 200.0, top, 200.0, 52.0));
    top += 62.0;
    let price = read(&draft.values);
    top += ui.paragraph(words.t("prices.paste"), left, top, room, SMALL, ui.theme.muted) + 6.0;
    if let (Some(price), Some(entry)) = (price, entry.filter(|entry| entry.totals.tokens > 0)) {
        let value = words.money(worth(&entry.totals, &price));
        let text = words.fill("prices.worth", &[("value", &value)]);
        top += ui.paragraph(&text, left, top, room, SMALL_STRONG, ui.theme.ink) + 6.0;
    }
    if let Some(long) = entry.and_then(|entry| entry.official).and_then(|price| price.long) {
        let (above, input, output) =
            (words.compact(long.above), words.rate(long.input), words.rate(long.output));
        let text = words.fill("prices.long", &[("above", &above), ("input", &input), ("output", &output)]);
        top += ui.paragraph(&text, left, top, room, SMALL, ui.theme.muted) + 6.0;
    }
    top += 6.0;

    let named = !draft.model.trim().is_empty();
    let ready = price.is_some() && named;
    let next = next_missing(state, list, &draft.model);
    // Enter mengisi kotak berikutnya selama belum lengkap, lalu menyimpan.
    let mut save = false;
    if let Some(index) = enter {
        if ready { save = true } else { ui.focus_to(("isian harga", (index + 1) % 4)) }
    }
    let text = words.t(if next.is_some() { "prices.saveNext" } else { "prices.save" });
    let button = Button::new(text).solid().icon(Icon::Check).disabled(!ready);
    let mut at = left;
    let wide = ui.button_width(&button);
    save |= ui.button("simpan harga", at, top, wide, &button);
    at += wide + 8.0;
    let cancel = Button::new(words.t("connections.cancel"));
    let wide = ui.button_width(&cancel);
    let cancelled = ui.button("batal harga", at, top, wide, &cancel);
    at += wide + 8.0;
    let mut removed = false;
    if state.settings().prices.contains_key(&draft.model) && !draft.is_new {
        let official = entry.is_some_and(|entry| entry.official.is_some());
        let button = Button::new(words.t(if official { "prices.restore" } else { "prices.remove" })).quiet();
        removed = ui.button("hapus harga", at, top, 0.0, &button);
    }
    let bottom = top + 48.0;
    ui.remember(known, bottom - y);

    state.price_edit = Some(draft.clone());
    if removed {
        state.change(|settings| {
            settings.prices.remove(&draft.model);
        });
        state.price_edit = None;
    } else if cancelled {
        state.price_edit = None;
    } else if let Some(price) = price.filter(|_| save && ready) {
        let model = draft.model.trim().to_owned();
        state.change(|settings| {
            settings.prices.insert(model.clone(), price);
        });
        if draft.is_new {
            state.send(Command::LoadPrices);
        }
        match next {
            Some(next) => edit(ui, state, &next),
            None => state.price_edit = None,
        }
    }
    bottom
}

/// Model terpakai berikutnya yang belum punya harga, supaya pengisiannya bisa berurutan.
fn next_missing(state: &State, list: &[ModelPrice], now: &str) -> Option<ModelPrice> {
    let at = list.iter().position(|entry| entry.model == now).map_or(0, |at| at + 1);
    let order = list[at..].iter().chain(&list[..at]);
    order.into_iter().find(|entry| entry.model != now && is_missing(state, entry)).cloned()
}

/// Mengisi keempat kotak dari model lain yang harganya sudah dikenal.
fn copy_from(ui: &mut Ui, list: &[ModelPrice], draft: &mut PriceDraft, area: Rect) {
    let words = ui.words;
    let label = words.t("prices.copyFrom");
    ui.left(label, Rect { h: 18.0, ..area }, SMALL, ui.theme.muted);
    let known: Vec<&ModelPrice> =
        list.iter().filter(|entry| entry.official.is_some() && entry.model != draft.model).collect();
    let mut choices = vec![Choice::new(words.t("prices.choose"))];
    choices.extend(known.iter().map(|entry| {
        let price =
            entry.official.map(|price| format!("{} / {}", words.rate(price.input), words.rate(price.output)));
        Choice { label: entry.model.clone(), hint: price.unwrap_or_default() }
    }));
    let place = Rect::new(area.x, area.y + 20.0, area.w, 32.0);
    if let Some(index) = ui.picker("salin harga dari", label, place, &choices, 0, false)
        && let Some(price) = index.checked_sub(1).and_then(|index| known[index].official)
    {
        draft.values = written(ui, &price);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pasted_prices_fill_every_field_in_either_language() {
        assert_eq!(split_numbers("3 / 15 / 0,3 / 3,75"), ["3", "15", "0,3", "3,75"]);
        assert_eq!(split_numbers("$3.00\t$15.00"), ["3.00", "15.00"]);
        assert_eq!(split_numbers("harga"), Vec::<String>::new());
    }

    #[test]
    fn empty_cache_prices_count_as_input() {
        let values = |all: [&str; 4]| all.map(str::to_owned);
        let price = read(&values(["2,5", "10", "", "3"])).unwrap();
        assert_eq!((price.cache_read, price.cache_write_1h), (2.5, 3.0));
        assert_eq!((read(&values(["2", "", "", ""])), read(&values(["a", "1", "", ""]))), (None, None));
        let totals =
            Totals { input: 1_000_000, output: 500_000, cache_read: 2_000_000, ..Default::default() };
        assert_eq!(worth(&totals, &price), 2.5 + 5.0 + 5.0);
    }
}

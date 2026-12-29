//! Dialog Pengaturan: kategori dan pencarian di kiri, isinya di kanan.

use accesskit::Role;

use super::super::canvas::{Picture, Rect};
use super::super::icons::Icon;
use super::super::theme::{BODY, SMALL, SMALL_STRONG, STRONG};
use super::super::ui::{Button, Choice, FieldOptions, Ui, id};
use super::super::words::matches;
use super::connect::{section, split};
use super::dialogs::title_row;
use super::model::{Command, Job, PriceDraft, State, Tab, parse_number};
use super::parts::{email, figures, list_skeleton, tool_name};
use crate::db::settings::Settings;
use crate::permissions::{Access, Page};
use crate::update;
use crate::usage::pricing::Price;

const HEADER: f32 = 57.0;
const ASIDE: f32 = 232.0;
const INTERVALS: [i64; 5] = [30, 60, 120, 240, 480];
const GAPS: [i64; 4] = [30, 60, 120, 300];
const LEVELS: [i64; 8] = [50, 60, 70, 75, 80, 85, 90, 95];
const SCAN_SECONDS: [u64; 4] = [10, 30, 60, 300];

/// Kategori, ikonnya, dan pengaturan di dalamnya untuk pencarian.
const TABS: [(Tab, &str, Icon, &[&str]); 8] = [
    (
        Tab::General,
        "general",
        Icon::SlidersHorizontal,
        &[
            "settings.language",
            "settings.theme",
            "settings.hideEmails",
            "settings.taskbar",
            "settings.autostart",
            "settings.closeToTray",
        ],
    ),
    (
        Tab::Sync,
        "sync",
        Icon::RefreshCw,
        &["sync.now", "sync.every", "sync.sources", "sync.openFolder", "sync.readAgain"],
    ),
    (
        Tab::Accounts,
        "accounts",
        Icon::UsersRound,
        &["settings.autoCheck", "settings.interval", "settings.gap", "settings.pauseOnMetered"],
    ),
    (
        Tab::Alerts,
        "alerts",
        Icon::Bell,
        &["settings.notify", "settings.warn", "settings.critical", "settings.budget"],
    ),
    (
        Tab::Prices,
        "prices",
        Icon::CircleDollarSign,
        &["settings.updatePrices", "settings.pricesNow", "settings.prices"],
    ),
    (
        Tab::Mascot,
        "mascot",
        Icon::Cat,
        &[
            "mascot.when",
            "mascot.kind",
            "mascot.coat",
            "mascot.size",
            "mascot.follows",
            "mascot.walk",
            "mascot.make",
        ],
    ),
    (
        Tab::Updates,
        "updates",
        Icon::Download,
        &["updates.check", "settings.checkUpdates", "updates.notify", "updates.auto", "updates.notes"],
    ),
    (
        Tab::Permissions,
        "permissions",
        Icon::ShieldCheck,
        &["permissions.notifications", "permissions.startup", "permissions.tray", "permissions.test"],
    ),
];

pub fn draw(ui: &mut Ui, state: &mut State) -> bool {
    let words = ui.words;
    let title = words.t("settings.title");
    let size = ((ui.size.0 * 0.94).min(980.0), (ui.size.1 * 0.88).min(760.0));
    let note = match &state.settings_error {
        Some(error) => words.fill("settings.saveFailed", &[("error", error)]),
        None => words.t("settings.saved").to_owned(),
    };
    let mut closed = false;
    let dismissed = ui.modal("pengaturan", title, size, true, |ui, panel| {
        let left = Rect::new(panel.x + 1.0, panel.y + HEADER, ASIDE, panel.h - HEADER - 1.0);
        ui.search(
            "cari pengaturan",
            words.t("settings.search"),
            left.x + 12.0,
            left.y + 12.0,
            ASIDE - 24.0,
            &mut state.settings_query,
        );
        ui.scroll("kategori", Rect { y: left.y + 52.0, h: left.h - 52.0, ..left }, |ui, area| {
            categories(ui, state, area)
        });
        closed = title_row(ui, title, &note, panel);
        ui.fill(Rect::new(left.right(), left.y, 1.0, left.h), 0.0, ui.theme.line);
        let body = Rect::new(left.right() + 1.0, left.y, panel.w - ASIDE - 3.0, left.h);
        let time = ui.scene(id("isi pengaturan"), state.tab);
        ui.scroll(("isi pengaturan", state.tab), body, |ui, area| {
            let (x, y, w) = (area.x + 24.0, area.y + 20.0, area.w - 48.0);
            let bottom = ui.rise(time, 0, |ui| match state.tab {
                Tab::General => general(ui, state, x, y, w),
                Tab::Sync => sync(ui, state, x, y, w),
                Tab::Accounts => checks(ui, state, x, y, w),
                Tab::Alerts => alerts(ui, state, x, y, w),
                Tab::Prices => prices(ui, state, x, y, w),
                Tab::Mascot => mascot(ui, state, x, y, w),
                Tab::Updates => updates(ui, state, x, y, w),
                Tab::Permissions => permissions(ui, state, x, y, w),
            });
            bottom - area.y + 20.0
        });
    });
    closed || dismissed
}

fn categories(ui: &mut Ui, state: &mut State, area: Rect) -> f32 {
    let words = ui.words;
    let query = state.settings_query.trim().to_owned();
    let mut found = Vec::new();
    for (tab, name, icon, keys) in TABS {
        let title = words.t(&format!("settingsTab.{name}"));
        let mut labels: Vec<&str> = Vec::new();
        if !query.is_empty() {
            labels = keys
                .iter()
                .map(|key| words.t(key))
                .filter(|label| matches(&query, &[label, title]))
                .collect();
            if labels.is_empty() {
                continue;
            }
            labels.truncate(3);
        }
        found.push((tab, title, icon, labels));
    }
    if found.is_empty() {
        return ui.paragraph(
            words.t("palette.empty"),
            area.x + 24.0,
            area.y + 8.0,
            area.w - 48.0,
            BODY,
            ui.theme.muted,
        ) + 16.0;
    }
    let mut y = area.y;
    let mut rows = Vec::new();
    for (_, title, _, labels) in &found {
        let row = Rect::new(area.x + 12.0, y, area.w - 24.0, 37.0 + labels.len() as f32 * 18.0);
        y = row.bottom() + 2.0;
        rows.push((row, (*title).to_owned()));
    }
    let now = found.iter().position(|(tab, ..)| *tab == state.tab);
    let radio = ui.radio("kategori", words.t("settings.sections"), &rows, now);
    for (index, (_, title, icon, labels)) in found.iter().enumerate() {
        let row = rows[index].0;
        if now == Some(index) {
            ui.fill(row, 8.0, if ui.theme.is_dark { ui.theme.selected } else { ui.theme.sunken });
        } else {
            ui.wash(row, 8.0, ui.theme.sunken, radio.glows[index]);
        }
        ui.icon(*icon, Rect::new(row.x + 12.0, row.y, 16.0, 37.0), 16.0, ui.theme.muted);
        ui.left(title, Rect::new(row.x + 40.0, row.y, row.w - 44.0, 37.0), STRONG, ui.theme.ink);
        for (line, label) in labels.iter().enumerate() {
            let place = Rect::new(row.x + 40.0, row.y + 30.0 + line as f32 * 18.0, row.w - 48.0, 18.0);
            ui.left(label, place, SMALL, ui.theme.muted);
        }
    }
    if let Some(index) = radio.clicked {
        state.enter_tab(found[index].0);
    }
    y - area.y
}

/// Letak satu baris pengaturan, dengan garis pemisah di atasnya kecuali yang pertama.
struct Rows {
    x: f32,
    y: f32,
    w: f32,
    first: bool,
}

impl Rows {
    fn new(x: f32, y: f32, w: f32) -> Self {
        Self { x, y, w, first: true }
    }

    fn next(&mut self, ui: &mut Ui) {
        if !std::mem::take(&mut self.first) {
            ui.rule(self.x, self.y + 14.0, self.w);
            self.y += 29.0;
        }
    }

    /// Nama dan penjelasan di kiri. Mengembalikan tepi atas barisnya.
    fn label(&mut self, ui: &mut Ui, label: &str, hint: &str, side: f32) -> f32 {
        self.next(ui);
        let top = self.y;
        ui.left(label, Rect::new(self.x, top, self.w - side - 24.0, 21.0), STRONG, ui.theme.ink);
        let mut height: f32 = 21.0;
        if !hint.is_empty() {
            height += ui.paragraph(hint, self.x, top + 21.0, self.w - side - 24.0, SMALL, ui.theme.muted);
        }
        self.y += height.max(if side > 0.0 { 24.0 } else { 0.0 });
        top
    }

    fn toggle(&mut self, ui: &mut Ui, label: &str, hint: &str, on: bool, disabled: bool) -> bool {
        let top = self.label(ui, label, hint, 40.0);
        ui.toggle(("pengaturan", label), self.x + self.w - 40.0, top, on, label, disabled)
    }

    fn pick(&mut self, ui: &mut Ui, label: &str, choices: &[Choice], now: usize) -> Option<usize> {
        self.next(ui);
        let widest =
            (0..choices.len()).map(|index| ui.picker_width(choices, index, false)).fold(0.0, f32::max);
        let area = Rect::new(self.x + self.w - widest, self.y, widest, 32.0);
        ui.left(label, Rect::new(self.x, self.y, self.w - widest - 16.0, 32.0), STRONG, ui.theme.ink);
        self.y += 32.0;
        ui.picker(("pengaturan", label), label, area, choices, now, false)
    }
}

fn named(ui: &Ui, prefix: &str, names: &[&str]) -> Vec<Choice> {
    names.iter().map(|name| Choice::new(ui.words.t(&format!("{prefix}.{name}")))).collect()
}

/// Pilihan yang nilainya berupa teks di pengaturan.
fn pick_name(
    ui: &mut Ui,
    rows: &mut Rows,
    key: &str,
    prefix: &str,
    names: &[&str],
    now: &str,
) -> Option<String> {
    let choices = named(ui, prefix, names);
    let at = names.iter().position(|name| *name == now).unwrap_or(0);
    rows.pick(ui, ui.words.t(key), &choices, at).map(|index| names[index].to_owned())
}

fn flip(state: &mut State, clicked: bool, field: fn(&mut Settings) -> &mut bool) {
    if clicked {
        state.change(|settings| {
            let value = field(settings);
            *value = !*value;
        });
    }
}

fn general(ui: &mut Ui, state: &mut State, x: f32, y: f32, w: f32) -> f32 {
    let words = ui.words;
    let settings = state.settings();
    let top = section(ui, words.t("settings.display"), "", x, y, w);
    let mut rows = Rows::new(x, top, w);
    let languages = [Choice::new("Bahasa Indonesia"), Choice::new("English")];
    let now = usize::from(settings.language == "en");
    if let Some(index) = rows.pick(ui, words.t("settings.language"), &languages, now) {
        state.change(|settings| settings.language = ["id", "en"][index].into());
    }
    if let Some(theme) =
        pick_name(ui, &mut rows, "settings.theme", "theme", &["system", "light", "dark"], &settings.theme)
    {
        state.change(|settings| settings.theme = theme);
    }
    let (label, hint) = (words.t("settings.hideEmails"), words.t("settings.hideEmailsHint"));
    let clicked = rows.toggle(ui, label, hint, settings.hide_emails, false);
    flip(state, clicked, |settings| &mut settings.hide_emails);

    let top = split(ui, x, rows.y, w);
    let top = section(ui, words.t("settings.app"), "", x, top, w);
    let mut rows = Rows::new(x, top, w);
    let (label, hint) = (words.t("settings.taskbar"), words.t("settings.taskbarHint"));
    let clicked = rows.toggle(ui, label, hint, settings.taskbar, false);
    flip(state, clicked, |settings| &mut settings.taskbar);
    if rows.toggle(
        ui,
        words.t("settings.autostart"),
        words.t("settings.autostartHint"),
        state.autostart,
        false,
    ) {
        state.autostart = !state.autostart;
        let on = state.autostart;
        state.send(Command::SetAutostart(on));
    }
    let (label, hint) = (words.t("settings.closeToTray"), words.t("settings.closeToTrayHint"));
    let clicked = rows.toggle(ui, label, hint, settings.close_to_tray, false);
    flip(state, clicked, |settings| &mut settings.close_to_tray);
    rows.y
}

fn sync(ui: &mut Ui, state: &mut State, x: f32, y: f32, w: f32) -> f32 {
    let words = ui.words;
    let settings = state.settings();
    let now = ui.now;
    let ago =
        |time: Option<i64>| time.map_or(words.t("sync.never").to_owned(), |time| words.relative(time, now));
    let scanning = state.progress.is_some_and(|progress| progress.scanning);
    let busy = state.sync_job == Job::Busy || scanning;
    let mut y = section(ui, words.t("sync.title"), "", x, y, w);
    let status = state.sync.clone();
    let items = [
        (words.t("sync.logs"), ago(state.progress.and_then(|progress| progress.finished_at))),
        (words.t("sync.prices"), ago(status.as_ref().and_then(|status| status.prices_updated_at))),
        (words.t("sync.accounts"), ago(status.as_ref().and_then(|status| status.accounts_checked_at))),
    ];
    y = figures(ui, x, y, w, f64::MAX, &items) + 16.0;
    let button = Button::new(words.t("sync.now")).solid().busy(busy);
    let wide = ui.button_width(&button);
    if ui.button("sinkronkan", x, y, wide, &button) {
        state.sync_job = Job::Busy;
        state.send(Command::SyncNow);
    }
    let note = words.t(if state.sync_job == Job::Failed { "sync.failed" } else { "sync.nowHint" });
    let height = ui.canvas.paragraph_height(note, SMALL, w - wide - 12.0);
    ui.paragraph(note, x + wide + 12.0, y + (32.0 - height) / 2.0, w - wide - 12.0, SMALL, ui.theme.muted);
    y += 46.0;
    ui.rule(x, y, w);
    let mut rows = Rows::new(x, y + 15.0, w);
    let choices = SCAN_SECONDS.map(|value| Choice::new(duration(ui, value as i64)));
    let at = SCAN_SECONDS.iter().position(|value| *value == settings.scan_seconds).unwrap_or(1);
    if let Some(index) = rows.pick(ui, words.t("sync.every"), &choices, at) {
        state.change(|settings| settings.scan_seconds = SCAN_SECONDS[index]);
    }

    y = split(ui, x, rows.y, w);
    y = section(ui, words.t("sync.sources"), words.t("sync.sourcesHint"), x, y, w);
    ui.rule(x, y, w);
    let Some(status) = status else { return list_skeleton(ui, Rect::new(x, y + 8.0, w, 0.0), 5, false) };
    for source in &status.sources {
        let name = tool_name(source.tool);
        let on = !settings.disabled_sources.iter().any(|tool| tool == source.tool);
        let note = if source.requests > 0 {
            let count = words.number(source.requests);
            words.fill("sync.source", &[("count", &count), ("time", &ago(source.last_used))])
        } else {
            words.t(if source.present { "sync.unused" } else { "sync.absent" }).to_owned()
        };
        ui.left(name, Rect::new(x, y + 10.0, w - 60.0, 21.0), STRONG, ui.theme.ink);
        ui.left(&note, Rect::new(x, y + 31.0, w - 60.0, 18.0), SMALL, ui.theme.muted);
        let whole = Rect::new(x, y, w - 60.0, 59.0);
        ui.say(Role::Label, &format!("{name}: {note}"), whole);
        let press = super::super::ui::Press { hovered: ui.over(whole), ..Default::default() };
        ui.tip(id(("letak log", source.tool)), press, &source.location, Rect { w: 240.0, ..whole });
        let label = words.fill("sync.read", &[("tool", name)]);
        if ui.toggle(("sumber", source.tool), x + w - 40.0, y + 18.0, on, &label, false) {
            let tool = source.tool.to_owned();
            state.change(|settings| {
                settings.disabled_sources.retain(|one| *one != tool);
                if on {
                    settings.disabled_sources.push(tool);
                }
            });
        }
        y += 60.0;
        ui.rule(x, y, w);
    }
    let hint = words.fill("sync.dataHint", &[("size", &words.bytes(status.database_bytes))]);
    y = section(ui, words.t("sync.data"), &hint, x, y + 24.0, w);
    let folder = Button::new(words.t("sync.openFolder"));
    let wide = ui.button_width(&folder);
    if ui.button("buka folder data", x, y, wide, &folder) {
        state.send(Command::OpenDataFolder);
    }
    if ui.button(
        "baca ulang semua",
        x + wide + 8.0,
        y,
        0.0,
        &Button::new(words.t("sync.readAgain")).disabled(busy),
    ) {
        state.sync_job = Job::Busy;
        state.send(Command::ReadEverythingAgain);
    }
    y + 32.0
}

fn duration(ui: &Ui, seconds: i64) -> String {
    let (key, count) = match seconds {
        ..60 => ("unit.seconds", seconds),
        60..3600 => ("unit.minutes", seconds / 60),
        _ => ("unit.hours", seconds / 3600),
    };
    ui.words.fill(key, &[("count", &count.to_string())])
}

fn checks(ui: &mut Ui, state: &mut State, x: f32, y: f32, w: f32) -> f32 {
    let words = ui.words;
    let settings = state.settings();
    let top = section(ui, words.t("settings.checks"), "", x, y, w);
    let mut rows = Rows::new(x, top, w);
    let (label, hint) = (words.t("settings.autoCheck"), words.t("settings.autoCheckHint"));
    let clicked = rows.toggle(ui, label, hint, settings.auto_check, false);
    flip(state, clicked, |settings| &mut settings.auto_check);
    let choices = INTERVALS.map(|minutes| Choice::new(duration(ui, minutes * 60)));
    let at = INTERVALS.iter().position(|value| *value == settings.interval_minutes).unwrap_or(1);
    if let Some(index) = rows.pick(ui, words.t("settings.interval"), &choices, at) {
        state.change(|settings| settings.interval_minutes = INTERVALS[index]);
    }
    let choices = GAPS.map(|seconds| Choice::new(duration(ui, seconds)));
    let at = GAPS.iter().position(|value| *value == settings.gap_seconds).unwrap_or(1);
    if let Some(index) = rows.pick(ui, words.t("settings.gap"), &choices, at) {
        state.change(|settings| settings.gap_seconds = GAPS[index]);
    }
    let (label, hint) = (words.t("settings.pauseOnMetered"), words.t("settings.pauseOnMeteredHint"));
    let clicked = rows.toggle(ui, label, hint, settings.pause_on_metered, false);
    flip(state, clicked, |settings| &mut settings.pause_on_metered);
    rows.y
}

fn alerts(ui: &mut Ui, state: &mut State, x: f32, y: f32, w: f32) -> f32 {
    let words = ui.words;
    let settings = state.settings();
    let top = section(ui, words.t("settings.notifications"), "", x, y, w);
    let mut rows = Rows::new(x, top, w);
    let clicked = rows.toggle(ui, words.t("settings.notify"), "", settings.notify, false);
    flip(state, clicked, |settings| &mut settings.notify);
    let mut level = |ui: &mut Ui, key: &str, now: f64, allowed: &dyn Fn(f64) -> bool| {
        let mut values: Vec<f64> =
            LEVELS.iter().map(|value| *value as f64).filter(|value| allowed(*value)).collect();
        // Nilai dari versi lain tetap terlihat walau tidak ada di daftar.
        if !values.contains(&now) {
            values.push(now);
            values.sort_by(f64::total_cmp);
        }
        let choices: Vec<_> =
            values.iter().map(|value| Choice::new(words.whole_percent(value / 100.0))).collect();
        let at = values.iter().position(|value| *value == now).unwrap_or(0);
        rows.pick(ui, words.t(key), &choices, at).map(|index| values[index])
    };
    let (warn, critical) = (settings.warn_percent, settings.critical_percent);
    if let Some(value) = level(ui, "settings.warn", warn, &|value| value < critical) {
        state.change(|settings| settings.warn_percent = value);
    }
    if let Some(value) = level(ui, "settings.critical", critical, &|value| value > warn) {
        state.change(|settings| settings.critical_percent = value);
    }
    let (label, hint) = (words.t("settings.budget"), words.t("settings.budgetHint"));
    let top = rows.label(ui, label, hint, 112.0);
    let saved = settings.monthly_budget.map_or(String::new(), |value| value.to_string());
    let mut text = state.budget.clone().unwrap_or_else(|| saved.clone());
    let options = FieldOptions { numeric: true, align_right: true, most: 12, ..Default::default() };
    let area = Rect::new(x + w - 112.0, top, 112.0, 32.0);
    let edited = ui.field("anggaran", label, area, &mut text, &options);
    if edited.changed {
        state.budget = Some(text);
    }
    if edited.left || edited.submitted {
        state.keep_budget();
    }
    rows.y.max(top + 32.0)
}

fn prices(ui: &mut Ui, state: &mut State, x: f32, y: f32, w: f32) -> f32 {
    let words = ui.words;
    let settings = state.settings();
    let top = section(ui, words.t("settings.prices"), words.t("settings.pricesHint"), x, y, w);
    let mut rows = Rows::new(x, top, w);
    let (label, hint) = (words.t("settings.updatePrices"), words.t("settings.updatePricesHint"));
    let clicked = rows.toggle(ui, label, hint, settings.update_prices, false);
    flip(state, clicked, |settings| &mut settings.update_prices);
    rows.next(ui);
    let mut y = rows.y;
    let button = Button::new(words.t("settings.pricesNow")).busy(state.price_job == Job::Busy);
    let wide = ui.button_width(&button);
    if ui.button("perbarui harga", x + w - wide, y, wide, &button) {
        state.price_job = Job::Busy;
        state.send(Command::RefreshPrices);
    }
    let text = match (state.price_job, state.prices_at) {
        (Job::Failed, _) => words.t("settings.pricesFailed").to_owned(),
        (_, Some(time)) => words.fill("settings.pricesUpdated", &[("time", &words.date_time(time))]),
        _ => words.t("settings.pricesBundled").to_owned(),
    };
    let line = Rect::new(x, y, w - wide - 16.0, 32.0);
    ui.left(&text, line, BODY, ui.theme.muted);
    ui.status("harga", &text, line);
    y += 46.0;
    ui.rule(x, y, w);
    y += 15.0;

    let Some(unpriced) = state.unpriced.clone() else {
        return list_skeleton(ui, Rect::new(x, y, w, 0.0), 2, false);
    };
    let mut models: Vec<String> = settings.prices.keys().cloned().collect();
    models.extend(unpriced.into_iter().filter(|model| !settings.prices.contains_key(model)));
    if models.is_empty() {
        return y + ui.paragraph(words.t("settings.pricesNone"), x, y, w, BODY, ui.theme.ink);
    }
    for (index, model) in models.iter().enumerate() {
        if index > 0 {
            ui.rule(x, y, w);
            y += 15.0;
        }
        y = price_form(ui, state, model, settings.prices.get(model), x, y, w) + 14.0;
    }
    y
}

fn price_form(
    ui: &mut Ui,
    state: &mut State,
    model: &str,
    price: Option<&Price>,
    x: f32,
    y: f32,
    w: f32,
) -> f32 {
    let words = ui.words;
    let line = Rect::new(x, y, w, 21.0);
    ui.left(model, line, STRONG, ui.theme.ink);
    ui.say(Role::Heading, &words.fill("settings.priceFor", &[("model", model)]), line);
    let index = state.drafts.iter().position(|draft| draft.model == model).unwrap_or_else(|| {
        let values = price.map(|price| [price.input, price.output, price.cache_read, price.cache_write_5m]);
        let values = values.map(|all| all.map(|value| value.to_string())).unwrap_or_default();
        state.drafts.push(PriceDraft { model: model.to_owned(), values });
        state.drafts.len() - 1
    });
    let keys = ["price.input", "price.output", "price.cacheRead", "price.cacheWrite"];
    let options = FieldOptions { numeric: true, most: 12, ..Default::default() };
    let mut submitted = false;
    for (field, key) in keys.into_iter().enumerate() {
        let left = x + field as f32 * 88.0;
        ui.left(words.t(key), Rect::new(left, y + 26.0, 86.0, 18.0), SMALL, ui.theme.muted);
        let area = Rect::new(left, y + 48.0, 80.0, 32.0);
        let label = format!("{model}, {}", words.t(key));
        let value = &mut state.drafts[index].values[field];
        submitted |= ui.field(("harga", model, field), &label, area, value, &options).submitted;
    }
    let numbers = state.drafts[index].values.each_ref().map(|text| parse_number(text));
    let ready = numbers.iter().all(Option::is_some);
    let save = Button::new(words.t("price.save")).disabled(!ready);
    let left = x + 4.0 * 88.0;
    let wide = ui.button_width(&save);
    submitted |= ui.button(("simpan harga", model), left, y + 48.0, wide, &save);
    if let (true, [Some(input), Some(output), Some(cache_read), Some(cache_write)]) = (submitted, numbers) {
        let price = Price {
            input,
            output,
            cache_read,
            cache_write_5m: cache_write,
            cache_write_1h: cache_write,
            long: None,
        };
        state.change(|settings| {
            settings.prices.insert(model.to_owned(), price);
        });
    }
    let remove = Button::new(words.t("price.remove")).quiet();
    if price.is_some() && ui.button(("hapus harga", model), left + wide + 4.0, y + 48.0, 0.0, &remove) {
        state.drafts.remove(index);
        state.change(|settings| {
            settings.prices.remove(model);
        });
    }
    y + 80.0
}

fn mascot(ui: &mut Ui, state: &mut State, x: f32, y: f32, w: f32) -> f32 {
    let words = ui.words;
    let settings = state.settings();
    let top = section(ui, words.t("mascot.section"), words.t("mascot.sectionHint"), x, y, w);
    let frame = Rect::new(x, top, 190.0, 218.0);
    ui.fill(frame, 12.0, ui.theme.sunken);
    still(ui, state, &settings, frame);
    let mut rows = Rows::new(x + 214.0, top, w - 214.0);
    let when = ["minimized", "hidden", "off"];
    if let Some(value) = pick_name(ui, &mut rows, "mascot.when", "mascotWhen", &when, &settings.mascot) {
        state.change(|settings| settings.mascot = value);
    }
    let kinds = ["boss", "cool", "cute", "meme", "rabbit", "image"];
    if let Some(value) = pick_name(ui, &mut rows, "mascot.kind", "mascotKind", &kinds, &settings.mascot_kind)
    {
        state.change(|settings| settings.mascot_kind = value);
    }
    if !matches!(settings.mascot_kind.as_str(), "image" | "meme") {
        let coats = ["black", "white", "gray", "orange"];
        if let Some(value) =
            pick_name(ui, &mut rows, "mascot.coat", "mascotCoat", &coats, &settings.mascot_coat)
        {
            state.change(|settings| settings.mascot_coat = value);
        }
    }
    let sizes = ["small", "medium", "large"];
    if let Some(value) = pick_name(ui, &mut rows, "mascot.size", "mascotSize", &sizes, &settings.mascot_size)
    {
        state.change(|settings| settings.mascot_size = value);
    }
    let accounts: Vec<(String, String)> = state
        .accounts
        .iter()
        .flat_map(|accounts| accounts.iter())
        .filter(|account| account.allowed == Some(true))
        .map(|account| {
            (account.id.clone(), format!("{}, {}", tool_name(account.tool), email(account, &settings)))
        })
        .collect();
    let mut choices = vec![Choice::new(words.t("mascot.allActive"))];
    choices.extend(accounts.iter().map(|(_, label)| Choice::new(label.as_str())));
    let at = accounts.iter().position(|(id, _)| *id == settings.mascot_account).map_or(0, |index| index + 1);
    if let Some(index) = rows.pick(ui, words.t("mascot.follows"), &choices, at) {
        let account = index.checked_sub(1).map(|index| accounts[index].0.clone()).unwrap_or_default();
        state.change(|settings| settings.mascot_account = account);
    }
    let y = rows.y.max(frame.bottom()) + 14.0;
    ui.rule(x, y, w);
    let mut rows = Rows::new(x, y + 15.0, w);
    let (label, hint) = (words.t("mascot.walk"), words.t("mascot.walkHint"));
    let clicked = rows.toggle(ui, label, hint, settings.mascot_walk, false);
    flip(state, clicked, |settings| &mut settings.mascot_walk);
    image_maker(ui, state, x, rows.y + 20.0, w)
}

/// Gambar diam maskot terpilih. Versi 3D-nya tetap muncul di layar.
fn still(ui: &mut Ui, state: &State, settings: &Settings, frame: Rect) {
    let area = Rect::new(frame.x, frame.y, frame.w, frame.h);
    if settings.mascot_kind == "image" {
        let Some(image) = &state.mascot_picture else { return };
        let picture =
            Picture { key: image.key, pixels: &image.pixels, width: image.width, height: image.height };
        let ratio = ((area.w - 32.0) / image.width as f32).min((area.h - 32.0) / image.height as f32);
        let (wide, high) = (image.width as f32 * ratio, image.height as f32 * ratio);
        let place = Rect::new(area.x + (area.w - wide) / 2.0, area.y + (area.h - high) / 2.0, wide, high);
        ui.picture(&picture, place);
        return;
    }
    let Some(bytes) = super::mascot_image::still(&settings.mascot_kind, &settings.mascot_coat) else {
        return;
    };
    if let Ok(pixels) = zstd::decode_all(bytes) {
        let key = id(("maskot", &settings.mascot_kind, &settings.mascot_coat));
        ui.picture(&Picture { key, pixels: &pixels, width: 240, height: 276 }, area);
    }
}

fn image_maker(ui: &mut Ui, state: &mut State, x: f32, y: f32, w: f32) -> f32 {
    let words = ui.words;
    let known = id("tinggi pembuat maskot");
    let height = ui.remembered(known, 120.0);
    ui.fill(Rect::new(x, y, w, height), 12.0, ui.theme.sunken);
    let (left, room) = (x + 16.0, w - 32.0);
    let pick = Button::new(words.t("mascot.pick"));
    let wide = ui.button_width(&pick);
    ui.left(words.t("mascot.make"), Rect::new(left, y + 14.0, room - wide, 21.0), STRONG, ui.theme.ink);
    let hint =
        ui.paragraph(words.t("mascot.makeHint"), left, y + 35.0, room - wide - 16.0, SMALL, ui.theme.muted);
    if ui.button("pilih gambar maskot", left + room - wide, y + 14.0, wide, &pick) {
        let clean = state.mascot_clean;
        state.send(Command::PickMascot { clean });
    }
    let mut rows = Rows::new(left, y + 47.0 + hint, room);
    if rows.toggle(ui, words.t("mascot.clean"), words.t("mascot.cleanHint"), state.mascot_clean, false) {
        state.mascot_clean = !state.mascot_clean;
        if let Some(path) = state.mascot_path.clone() {
            let clean = state.mascot_clean;
            state.send(Command::MakeMascot { path, clean });
        }
    }
    if let Some(error) = state.mascot_error {
        rows.y += 10.0;
        rows.y +=
            ui.paragraph(words.t(&format!("mascotError.{error}")), left, rows.y, room, BODY, ui.theme.bad);
    }
    let bottom = rows.y + 16.0;
    ui.remember(known, bottom - y);
    bottom
}

fn updates(ui: &mut Ui, state: &mut State, x: f32, y: f32, w: f32) -> f32 {
    let words = ui.words;
    let settings = state.settings();
    let mut y = section(ui, words.t("updates.title"), "", x, y, w);
    let installed = words.fill("updates.current", &[("version", update::CURRENT)]);
    ui.paragraph(&installed, x, y, w, STRONG, ui.theme.ink);
    let checked = state.updates.checked_at.map(|time| words.relative(time, ui.now));
    let checked = checked.map(|time| words.fill("updates.checked", &[("time", &time)])).unwrap_or_default();
    let (note, color) = match (&state.updates.error, state.updates.job, &state.updates.available) {
        (Some(error), ..) => (words.t(&format!("updateError.{error}")).to_owned(), ui.theme.bad),
        _ if state.updates.installing => (words.t("updates.installing").to_owned(), ui.theme.muted),
        (_, Job::Failed, _) => (words.t("updates.failed").to_owned(), ui.theme.bad),
        (_, _, Some(version)) => (words.fill("update.available", &[("version", version)]), ui.theme.good),
        (_, _, None) if checked.is_empty() => (String::new(), ui.theme.muted),
        _ => (format!("{} {checked}", words.t("updates.latest")), ui.theme.muted),
    };
    if !note.is_empty() {
        let height = ui.paragraph(&note, x, y + 22.0, w, BODY, color);
        ui.nodes.pop();
        ui.status("pembaruan", &note, Rect::new(x, y + 22.0, w, height));
        y += height;
    }
    y += 36.0;
    let mut left = x;
    if let Some(version) = state.updates.available.clone() {
        let text = words.fill("updates.install", &[("version", &version)]);
        let button = Button::new(&text).solid().icon(Icon::Download).busy(state.updates.installing);
        let wide = ui.button_width(&button);
        if ui.button("pasang pembaruan", left, y, wide, &button) {
            if state.updates.installed {
                (state.updates.installing, state.updates.error) = (true, None);
                state.send(Command::InstallUpdate);
            } else {
                state.send(Command::OpenRelease);
            }
        }
        left += wide + 8.0;
    }
    let button = Button::new(words.t("updates.check")).busy(state.updates.job == Job::Busy);
    let wide = ui.button_width(&button);
    if ui.button("cek pembaruan", left, y, wide, &button) {
        (state.updates.job, state.updates.error) = (Job::Busy, None);
        state.send(Command::CheckUpdate);
    }
    if ui.button("catatan rilis", left + wide + 4.0, y, 0.0, &Button::new(words.t("updates.notes")).quiet()) {
        state.send(Command::OpenRelease);
    }
    y += 32.0;
    if !state.updates.installed {
        y += 10.0 + ui.paragraph(words.t("updates.portable"), x, y + 10.0, w, SMALL, ui.theme.muted);
    }
    y = split(ui, x, y, w);
    let mut rows = Rows::new(x, y, w);
    let (label, hint) = (words.t("settings.checkUpdates"), words.t("settings.checkUpdatesHint"));
    let clicked = rows.toggle(ui, label, hint, settings.check_updates, false);
    flip(state, clicked, |settings| &mut settings.check_updates);
    // Keduanya bergantung pada pengecekan otomatis.
    let off = !settings.check_updates;
    let (label, hint) = (words.t("updates.notify"), words.t("updates.notifyHint"));
    let clicked = rows.toggle(ui, label, hint, settings.notify_updates && !off, off);
    flip(state, clicked, |settings| &mut settings.notify_updates);
    let (label, hint) = (words.t("updates.auto"), words.t("updates.autoHint"));
    let locked = off || !state.updates.installed;
    let clicked = rows.toggle(ui, label, hint, settings.auto_update && !locked, locked);
    flip(state, clicked, |settings| &mut settings.auto_update);
    rows.y
}

fn permissions(ui: &mut Ui, state: &mut State, x: f32, y: f32, w: f32) -> f32 {
    let words = ui.words;
    let mut y = section(ui, words.t("permissions.title"), words.t("permissions.hint"), x, y, w);
    let Some(known) = state.permissions else { return list_skeleton(ui, Rect::new(x, y, w, 0.0), 3, false) };
    ui.rule(x, y, w);
    let all = [
        ("notifications", known.notifications, Page::Notifications),
        ("startup", known.startup, Page::Startup),
        ("tray", known.tray, Page::Taskbar),
    ];
    for (name, access, page) in all {
        let title = words.t(&format!("permissions.{name}"));
        let (key, icon, color) = match access {
            Access::Allowed if name == "tray" => ("shown", Icon::CircleCheck, ui.theme.good),
            Access::Blocked if name == "tray" => ("hidden", Icon::Circle, ui.theme.muted),
            Access::Allowed => ("allowed", Icon::CircleCheck, ui.theme.good),
            Access::Blocked => ("blocked", Icon::CircleAlert, ui.theme.warn),
            Access::Policy => ("policy", Icon::CircleAlert, ui.theme.warn),
            Access::Off => ("off", Icon::Circle, ui.theme.muted),
            Access::Unknown => ("unknown", Icon::CircleDashed, ui.theme.muted),
        };
        let status = words.t(&format!("permissions.{key}"));
        let spoken = words.fill("permissions.openFor", &[("name", title)]);
        let button = Button::new(words.t("permissions.open")).spoken(&spoken);
        let wide = ui.button_width(&button);
        let room = w - wide - 24.0;
        let hint = words.t(&format!("permissions.{name}Hint"));
        ui.left(title, Rect::new(x, y + 14.0, room, 21.0), STRONG, ui.theme.ink);
        let height = ui.paragraph(hint, x, y + 35.0, room, SMALL, ui.theme.muted);
        let line = Rect::new(x, y + 39.0 + height, room, 18.0);
        ui.icon(icon, Rect { w: 14.0, ..line }, 14.0, color);
        ui.left(status, Rect { x: x + 20.0, w: room - 20.0, ..line }, SMALL_STRONG, color);
        ui.say(Role::Label, &format!("{title}: {status}"), line);
        // Autostart yang belum dinyalakan cukup dinyalakan di Tokki, tanpa ke Pengaturan Windows.
        if name == "startup" && matches!(access, Access::Off | Access::Allowed) {
            let on = access == Access::Allowed;
            if ui.toggle("izin autostart", x + w - 40.0, y + 14.0, on, title, false) {
                state.autostart = !on;
                state.send(Command::SetAutostart(!on));
            }
        } else if ui.button(("izin", name), x + w - wide, y + 14.0, wide, &button) {
            state.send(Command::OpenWindowsSettings(page));
        }
        y = line.bottom() + 14.0;
        ui.rule(x, y, w);
    }
    if ui.button(
        "contoh notifikasi",
        x,
        y + 16.0,
        0.0,
        &Button::new(words.t("permissions.test")).icon(Icon::Bell),
    ) {
        state.send(Command::TestNotification);
    }
    y + 48.0
}

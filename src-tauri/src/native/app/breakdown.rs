//! Tabel rincian menurut model, proyek, sesi, atau waktu.

use accesskit::Role;

use super::super::canvas::Rect;
use super::super::icons::Icon;
use super::super::theme::{BODY, SMALL, STRONG, mix, tool_color};
use super::super::ui::{Button, Node, Ui, id};
use super::super::words::{Words, folder_name, iso_day, matches};
use super::model::{Column, Command, Grouping, State};
use super::parts::{Cat, empty_state, facts, link, show_all, shown_count, tool_name};
use super::usage::{per_million, value};
use crate::usage::summary::{Summary, Totals};

const VISIBLE: usize = 5;
const ROW: f32 = 50.0;

/// Yang terbuka saat namanya diklik.
#[derive(Clone)]
enum Opens {
    Project(String),
    Day(i64),
    Details,
}

struct Row {
    key: String,
    label: String,
    detail: String,
    tool: String,
    order: i64,
    totals: Totals,
    opens: Opens,
}

fn rows(words: Words, state: &State, summary: &Summary) -> Vec<Row> {
    let folder = |path: &str| {
        let name = folder_name(path);
        if name.is_empty() { words.t("breakdown.noProject").to_owned() } else { name.to_owned() }
    };
    match state.grouping {
        Grouping::Model => summary
            .models
            .iter()
            .map(|group| Row {
                key: format!("{}/{}", group.tool, group.name),
                label: group.name.clone(),
                detail: String::new(),
                tool: group.tool.clone(),
                order: 0,
                totals: group.totals.clone(),
                opens: Opens::Details,
            })
            .collect(),
        Grouping::Project => summary
            .projects
            .iter()
            .map(|group| {
                let can_open = !group.name.is_empty() && state.project.is_none();
                Row {
                    key: format!("{}/{}", group.tool, group.name),
                    label: folder(&group.name),
                    detail: group.name.clone(),
                    tool: group.tool.clone(),
                    order: 0,
                    totals: group.totals.clone(),
                    opens: if can_open { Opens::Project(group.name.clone()) } else { Opens::Details },
                }
            })
            .collect(),
        Grouping::Session => summary
            .top_sessions
            .iter()
            .map(|session| Row {
                key: format!("{}/{}", session.tool, session.id),
                label: format!("{}, {}", folder(&session.project), words.date_time(session.started_at)),
                detail: session.id.clone(),
                tool: session.tool.clone(),
                order: 0,
                totals: session.totals.clone(),
                opens: Opens::Details,
            })
            .collect(),
        Grouping::Day => summary
            .buckets
            .iter()
            .map(|bucket| Row {
                key: bucket.start.to_string(),
                label: if summary.hourly {
                    words.date_time(bucket.start)
                } else {
                    words.weekday(bucket.start)
                },
                detail: String::new(),
                tool: String::new(),
                order: bucket.start,
                totals: bucket.tools.values().fold(Totals::default(), |sum, one| sum.plus(one)),
                opens: if summary.hourly { Opens::Details } else { Opens::Day(bucket.start) },
            })
            .collect(),
    }
}

pub fn draw(ui: &mut Ui, state: &mut State, summary: &Summary, cost: bool, x: f32, y: f32, w: f32) -> f32 {
    let words = ui.words;
    let mut rows = rows(words, state, summary);
    let searchable = state.grouping != Grouping::Day && rows.len() > 5;
    toolbar(ui, state, summary, searchable, x, y, w);
    let y = y + 44.0;
    if searchable && !state.query.trim().is_empty() {
        rows.retain(|row| matches(&state.query, &[&row.label, &row.detail, tool_name(&row.tool)]));
    }
    let by_time = state.grouping == Grouping::Day;
    let default = if by_time {
        Column::Label
    } else if cost {
        Column::Cost
    } else {
        Column::Tokens
    };
    let (column, descending) = state.sort.unwrap_or((default, true));
    rows.sort_by(|a, b| {
        let order = match column {
            Column::Label if by_time => a.order.cmp(&b.order),
            Column::Label => a.label.to_lowercase().cmp(&b.label.to_lowercase()),
            Column::Requests => a.totals.requests.cmp(&b.totals.requests),
            Column::Tokens => a.totals.tokens.cmp(&b.totals.tokens),
            Column::Cost => a.totals.cost.total_cmp(&b.totals.cost),
        };
        if descending { order.reverse() } else { order }
    });
    let first = match state.grouping {
        Grouping::Model => "breakdown.model",
        Grouping::Project => "breakdown.project",
        Grouping::Session => "breakdown.session",
        Grouping::Day if summary.hourly => "breakdown.hour",
        Grouping::Day => "breakdown.day",
    };
    let columns = Columns::new(x, w);
    let headers = [
        (Column::Label, first, columns.label, false),
        (Column::Requests, "breakdown.requests", columns.requests, true),
        (Column::Cost, "breakdown.cost", columns.cost, true),
        (Column::Tokens, "breakdown.tokens", columns.tokens, true),
    ];
    for (name, key, (left, wide), right) in headers {
        header(ui, state, name, words.t(key), Rect::new(left, y, wide, 32.0), right, (column, descending));
    }
    let share = Rect::new(columns.share.0, y, columns.share.1, 32.0);
    ui.right(words.t("breakdown.share"), share, BODY, ui.theme.muted);
    ui.rule(x, y + 32.0, w);

    let total: f64 = rows.iter().map(|row| value(&row.totals, cost)).sum();
    let largest = rows.iter().map(|row| value(&row.totals, cost)).fold(0.0, f64::max);
    let time = ui.scene(id("rincian"), state.grouping);
    let mut y = y + 33.0;
    let shown = shown_count(state, "rincian", rows.len(), VISIBLE);
    for (index, row) in rows.iter().take(shown).enumerate() {
        let one = value(&row.totals, cost);
        let shares =
            (if total > 0.0 { one / total } else { 0.0 }, if largest > 0.0 { one / largest } else { 0.0 });
        y = ui.rise(time, index, |ui| line(ui, state, row, cost, shares, &columns, x, y, w));
    }
    if rows.is_empty() {
        let area = Rect::new(x, y, w, 0.0);
        return empty_state(ui, area, Cat::Curious, words.t("palette.empty"), "", &[], true).0;
    }
    show_all(ui, state, "rincian", rows.len(), VISIBLE, x, y)
}

fn toolbar(ui: &mut Ui, state: &mut State, summary: &Summary, searchable: bool, x: f32, y: f32, w: f32) {
    let words = ui.words;
    ui.heading(words.t("breakdown.title"), x, y + 5.0, 120.0);
    let day = if summary.hourly { "breakdown.hour" } else { "breakdown.day" };
    let keys = ["breakdown.model", "breakdown.project", "breakdown.session", day];
    let options = keys.map(|key| words.t(key).to_owned());
    let mut right = x + w - ui.segmented_width(&options);
    let label = words.t("breakdown.by");
    if let Some(index) =
        ui.segmented("rinci menurut", label, right, y, &options, Some(state.grouping as usize))
    {
        state.grouping = [Grouping::Model, Grouping::Project, Grouping::Session, Grouping::Day][index];
        state.sort = None;
        state.opened.clear();
        state.show_all.remove("rincian");
    }
    let button = Button::new(words.t("breakdown.export")).quiet().icon(Icon::Download).busy(state.exporting);
    let wide = ui.button_width(&button);
    right -= wide + 12.0;
    if ui.button("ekspor", right, y, wide, &button) {
        state.exporting = true;
        state.export_message.clear();
        let filter = state.filter();
        state.send(Command::Export(filter));
    }
    if searchable {
        right -= 208.0 + 12.0;
        ui.search("cari rincian", words.t("filter.search"), right, y, 208.0, &mut state.query);
    }
    let place = Rect::new(x + 90.0, y, (right - x - 102.0).max(0.0), 32.0);
    if !state.export_message.is_empty() {
        ui.right(&state.export_message, place, SMALL, ui.theme.muted);
        ui.status("ekspor", &state.export_message, place);
    }
}

/// Letak kiri dan lebar setiap kolom.
struct Columns {
    label: (f32, f32),
    requests: (f32, f32),
    cost: (f32, f32),
    share: (f32, f32),
    tokens: (f32, f32),
    expand: f32,
}

impl Columns {
    fn new(x: f32, w: f32) -> Self {
        let expand = x + w - 32.0;
        let tokens = expand - 8.0 - 96.0;
        let share = tokens - 80.0;
        let cost = share - 136.0;
        let requests = cost - 112.0;
        Self {
            label: (x, requests - x - 24.0),
            requests: (requests, 112.0),
            cost: (cost, 136.0),
            share: (share, 80.0),
            tokens: (tokens, 96.0),
            expand,
        }
    }
}

fn header(
    ui: &mut Ui,
    state: &mut State,
    column: Column,
    text: &str,
    area: Rect,
    right: bool,
    now: (Column, bool),
) {
    let sorted = now.0 == column;
    let wide = ui.width(text, BODY) + if sorted { 16.0 } else { 0.0 };
    let left = if right { area.right() - wide } else { area.x };
    let place = Rect::new(left, area.y, wide, area.h);
    let mut node = Node::new(Role::ColumnHeader, text);
    if sorted {
        node.value = if now.1 { "▼" } else { "▲" }.into();
    }
    let press = ui.press(id(("kolom", column as usize)), place, 4.0, node);
    let color = mix(ui.theme.ink, press.glow, ui.theme.muted);
    ui.left(text, place, BODY, color);
    if sorted {
        let icon = if now.1 { Icon::ArrowDown } else { Icon::ArrowUp };
        ui.icon(icon, Rect::new(place.right() - 12.0, area.y, 12.0, area.h), 12.0, color);
    }
    if press.clicked {
        state.sort = Some((column, if sorted { !now.1 } else { column != Column::Label }));
    }
}

#[allow(clippy::too_many_arguments)]
fn line(
    ui: &mut Ui,
    state: &mut State,
    row: &Row,
    cost: bool,
    (share, ratio): (f64, f64),
    columns: &Columns,
    x: f32,
    y: f32,
    w: f32,
) -> f32 {
    let words = ui.words;
    let theme = ui.theme;
    let whole = Rect::new(x, y, w, ROW);
    let glow = ui.over(whole);
    let glow = ui.ease(id(("baris", &row.key)), if glow { 1.0 } else { 0.0 }, 18.0);
    ui.wash(whole, 0.0, theme.sunken, glow);

    let (left, wide) = columns.label;
    let tool = if row.tool.is_empty() { "" } else { tool_name(&row.tool) };
    let badge = ui.width(tool, SMALL);
    let place = Rect::new(left, y + 10.0, wide - badge - 12.0, 21.0);
    let filters = !matches!(row.opens, Opens::Details);
    let press = link(ui, ("nama baris", &row.key), &row.label, place, filters);
    ui.tip(id(("nama baris", &row.key)), press, &row.detail, place);
    let after = place.x + ui.width(&row.label, STRONG).min(place.w) + 8.0;
    ui.left(tool, Rect::new(after, y + 11.0, badge + 2.0, 21.0), SMALL, theme.muted);
    let bar = Rect::new(left, y + 37.0, (wide * ratio as f32).max(2.0), 2.0);
    ui.fill(bar, 1.0, if row.tool.is_empty() { theme.edge } else { tool_color(&row.tool, theme) });

    let totals = &row.totals;
    let unpriced = totals.tokens > 0 && totals.unpriced_tokens == totals.tokens;
    let price = if unpriced { words.t("breakdown.noPrice").to_owned() } else { words.money(totals.cost) };
    let cells = [
        (columns.requests, words.number(totals.requests), false),
        (columns.cost, price, cost),
        (columns.share, words.percent(share), false),
        (columns.tokens, words.compact(totals.tokens), !cost),
    ];
    let spoken: Vec<_> = cells.iter().map(|(_, text, _)| text.as_str()).collect();
    ui.say(Role::Label, &format!("{}: {}", row.label, spoken.join(", ")), whole);
    for ((left, wide), text, main) in &cells {
        let (font, color) = if *main { (STRONG, theme.ink) } else { (BODY, theme.muted) };
        ui.right(text, Rect::new(*left, y, *wide, ROW - 1.0), font, color);
    }
    let open = state.opened.contains(&row.key);
    let toggled = ui.expand(("buka baris", &row.key), columns.expand, y + 8.0, open, &row.label);
    match &row.opens {
        _ if toggled => state.toggle_row(&row.key),
        Opens::Details if press.clicked => state.toggle_row(&row.key),
        Opens::Project(path) if press.clicked => state.show_project(Some(path.clone())),
        Opens::Day(start) if press.clicked => state.show_day(iso_day(*start).parse().ok()),
        _ => {}
    }
    let mut bottom = y + ROW;
    if open {
        bottom = details(ui, row, x, bottom, w);
    }
    ui.rule(x, bottom - 1.0, w);
    bottom
}

/// Jenis token, porsi cache, dan rata-rata per permintaan.
fn details(ui: &mut Ui, row: &Row, x: f32, y: f32, w: f32) -> f32 {
    let words = ui.words;
    let totals = &row.totals;
    let input = totals.input + totals.cache_read + totals.cache_write;
    let cached = if input > 0 { totals.cache_read as f64 / input as f64 } else { 0.0 };
    let each = (totals.tokens as f64 / totals.requests.max(1) as f64).round() as i64;
    let items = [
        ("types.input", words.compact(totals.input)),
        ("types.cacheRead", words.compact(totals.cache_read)),
        ("types.cacheWrite", words.compact(totals.cache_write)),
        ("types.thinking", words.compact(totals.thinking)),
        ("types.output", words.compact(totals.output - totals.thinking)),
        ("details.cacheShare", words.percent(cached)),
        ("details.perRequest", words.compact(each)),
        ("totals.perMillion", per_million(words, totals)),
        ("totals.savings", words.money(totals.savings)),
    ]
    .map(|(key, text)| (words.t(key).to_owned(), text));
    let extra = if row.detail.is_empty() { 0.0 } else { 30.0 };
    let known = id(("tinggi rincian", w as i32, row.detail.is_empty()));
    let height = ui.remembered(known, 160.0);
    // Latarnya digambar lebih dulu, jadi tingginya memakai hasil bingkai sebelumnya.
    ui.fill(Rect::new(x, y - 1.0, w, height), 0.0, ui.theme.sunken);
    if extra > 0.0 {
        let place = Rect::new(x + 16.0, y + 14.0, w - 32.0, 18.0);
        ui.left(&row.detail, place, SMALL, ui.theme.muted);
        ui.say(Role::Label, &row.detail, place);
    }
    let bottom = facts(ui, x + 16.0, y + 16.0 + extra, w - 32.0, &items) + 16.0;
    ui.remember(known, bottom - y);
    bottom
}

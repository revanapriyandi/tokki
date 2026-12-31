//! Bilah judul sekaligus navigasi, saringan, dan bilah status.

use std::sync::OnceLock;

use accesskit::Role;

use super::super::canvas::{Align, Picture, Rect};
use super::super::icons::Icon;
use super::super::theme::{BODY, SMALL, SMALL_STRONG, STRONG, mix};
use super::super::ui::{Button, Choice, Node, Ui, id};
use super::super::words::folder_name;
use super::model::{Command, Dialog, RANGES, State, View};
use super::parts::{USAGE_TOOLS, live_dot, tool_name};

pub const TITLE_BAR: f32 = 48.0;
const FILTERS: f32 = 52.0;
const CONTROL: f32 = 46.0;
pub const MAXIMIZE: &str = "maksimalkan jendela";

/// Mengembalikan tinggi seluruh bagian atas.
pub fn draw(ui: &mut Ui, state: &mut State) -> f32 {
    logo(ui, Rect::new(20.0, 13.0, 22.0, 22.0));
    views(ui, state);

    let mut x = ui.size.0 - 3.0 * CONTROL - 8.0 - 6.0 * 34.0;
    let scanning = state.progress.is_some_and(|progress| progress.scanning);
    let words = ui.words;
    let mascot = if state.mascot_shown { "mascot.hideNow" } else { "mascot.show" };
    let (sun, theme) =
        if ui.theme.is_dark { (Icon::Sun, "theme.toLight") } else { (Icon::Moon, "theme.toDark") };
    let commands = [
        (Icon::Search, "palette.title", "Ctrl+K"),
        (Icon::RefreshCw, "app.refresh", "R"),
        (sun, theme, ""),
        (Icon::Cat, mascot, "M"),
        (Icon::Keyboard, "app.shortcuts", "?"),
        (Icon::Settings, "app.settings", ","),
    ];
    for (icon, key, shortcut) in commands {
        let label = words.t(key);
        let clicked = if icon == Icon::RefreshCw && scanning {
            let area = Rect::new(x, 8.0, 32.0, 32.0);
            ui.spinner(area, 16.0, ui.theme.muted);
            ui.node(id(key), area, Node::new(Role::Button, label).disabled(true));
            false
        } else {
            // Namanya tetap walau tulisannya berganti, jadi fokusnya tidak hilang.
            let name = match icon {
                Icon::Cat => "maskot",
                Icon::Sun | Icon::Moon => "tema",
                _ => key,
            };
            let tip = if shortcut.is_empty() { label.to_owned() } else { format!("{label} ({shortcut})") };
            ui.icon_button(name, x, 8.0, icon, label, &tip)
        };
        if clicked {
            match icon {
                Icon::Search => state.open(Some(Dialog::Palette)),
                Icon::RefreshCw => state.refresh(),
                Icon::Cat => state.send(Command::ToggleMascot),
                Icon::Sun | Icon::Moon => state.toggle_theme(ui.theme.is_dark),
                Icon::Keyboard => state.open(Some(Dialog::Shortcuts)),
                _ => state.open(Some(Dialog::Settings)),
            }
        }
        x += 34.0;
    }
    ui.always(|ui| controls(ui, state));
    ui.rule(0.0, TITLE_BAR - 1.0, ui.size.0);
    let busy = scanning || state.view.shows_usage() && state.loading;
    loading_bar(ui, busy);
    if !state.view.shows_usage() || state.in_settings() {
        return TITLE_BAR;
    }
    filters(ui, state);
    TITLE_BAR + FILTERS
}

pub fn logo(ui: &mut Ui, area: Rect) {
    static LOGO: OnceLock<Vec<u8>> = OnceLock::new();
    let icon = tauri::include_image!("icons/128x128.png");
    let pixels = LOGO.get_or_init(|| swap_channels(icon.rgba()));
    let (width, height) = (icon.width() as usize, icon.height() as usize);
    ui.picture(&Picture { key: 1, pixels, width, height }, area);
}

fn swap_channels(rgba: &[u8]) -> Vec<u8> {
    let blend = |color: u8, alpha: u8| (u16::from(color) * u16::from(alpha) / 255) as u8;
    let turn =
        |part: &[u8; 4]| [blend(part[2], part[3]), blend(part[1], part[3]), blend(part[0], part[3]), part[3]];
    rgba.as_chunks::<4>().0.iter().flat_map(turn).collect()
}

fn views(ui: &mut Ui, state: &mut State) {
    let pending = state.pending().len();
    let mut x = 62.0;
    let mut areas = Vec::new();
    for view in View::ALL {
        let text = ui.words.t(&format!("view.{}", view.name()));
        let badge = if view == View::Connections && pending > 0 { 28.0 } else { 0.0 };
        // Lebarnya memakai huruf tebal, jadi tab lain tidak bergeser saat dipilih.
        let wide = ui.width(text, STRONG).ceil() + badge;
        areas.push((Rect::new(x, 0.0, wide, TITLE_BAR - 1.0), text.to_owned()));
        x += wide + 20.0;
    }
    let current = state.view as usize;
    // Di Pengaturan tidak ada tab yang terpilih, dan mengeklik tab mana pun meninggalkannya.
    let now = if state.in_settings() { usize::MAX } else { current };
    let label = ui.words.t("view.label");
    let radio = ui.radio("tampilan", label, &areas, (now != usize::MAX).then_some(now));
    for (index, (area, text)) in areas.iter().enumerate() {
        let strength = if index == now { 1.0 } else { radio.glows[index] };
        let color = mix(ui.theme.ink, strength, ui.theme.muted);
        ui.left(text, *area, if index == now { STRONG } else { BODY }, color);
        if View::ALL[index] == View::Connections && pending > 0 {
            let badge = Rect::new(area.right() - 20.0, 14.0, 20.0, 20.0);
            ui.fill(badge, 10.0, ui.theme.ink);
            ui.text(&pending.to_string(), badge, SMALL_STRONG, ui.theme.bg, Align::Center);
        }
    }
    let left = ui.ease(id("garis tab"), areas[current].0.x, 16.0);
    let wide = ui.ease(id("lebar garis tab"), areas[current].0.w, 16.0);
    let shown = ui.ease(id("garis tab tampak"), if now == current { 1.0 } else { 0.0 }, 16.0);
    ui.wash(Rect::new(left, TITLE_BAR - 2.0, wide, 2.0), 1.0, ui.theme.ink, shown);
    if let Some(index) = radio.clicked {
        state.show_view(View::ALL[index]);
    }
}

/// Tombol jendela, sama letaknya dengan jendela Windows lain.
fn controls(ui: &mut Ui, state: &mut State) {
    let theme = ui.theme;
    let size = if state.maximized { "window.restore" } else { "window.maximize" };
    let all = [
        ("perkecil jendela", "window.minimize", Icon::Minus, Command::Minimize),
        (MAXIMIZE, size, if state.maximized { Icon::Copy } else { Icon::Square }, Command::Maximize),
        ("tutup jendela", "window.close", Icon::X, Command::Close),
    ];
    for (index, (name, key, icon, command)) in all.into_iter().enumerate() {
        let area = Rect::new(ui.size.0 - (3 - index) as f32 * CONTROL, 0.0, CONTROL, TITLE_BAR - 1.0);
        let closes = command == Command::Close;
        let press = ui.press(id(name), area, 0.0, Node::new(Role::Button, ui.words.t(key)));
        ui.wash(area, 0.0, if closes { 0xC42B1C } else { theme.sunken }, press.glow);
        let bright = if closes { 0xFFFFFF } else { theme.ink };
        let color = mix(bright, press.glow, theme.muted);
        ui.faded(if state.is_active { 1.0 } else { 0.6 }, |ui| {
            ui.icon(icon, area, if index == 1 { 14.0 } else { 16.0 }, color);
        });
        ui.hand &= !press.hovered;
        if press.clicked {
            state.send(command);
        }
    }
}

/// Jeda di awal menyembunyikan garis untuk muatan yang selesai seketika.
fn loading_bar(ui: &mut Ui, active: bool) {
    if !active {
        return;
    }
    let area = Rect::new(0.0, TITLE_BAR - 1.0, ui.size.0, 2.0);
    let time = ui.scene(id("garis muat"), ());
    ui.status("garis muat", ui.words.t("app.loading"), area);
    ui.moving = true;
    if time < 0.15 {
        return;
    }
    let wide = if ui.still { area.w } else { area.w / 3.0 };
    let at = if ui.still { 0.0 } else { ((time - 0.15) / 1.1).fract() as f32 };
    let eased = at * at * (3.0 - 2.0 * at);
    let bar = Rect::new(wide * (-1.0 + 4.0 * eased), area.y, wide, area.h);
    ui.clipped(area, |ui| ui.fill(if ui.still { area } else { bar }, 0.0, ui.theme.focus));
}

fn filters(ui: &mut Ui, state: &mut State) {
    let words = ui.words;
    let y = TITLE_BAR + 10.0;
    let mut tools = vec![Choice::new(words.t("filter.allTools"))];
    tools.extend(USAGE_TOOLS.iter().map(|tool| Choice::new(tool_name(tool))));
    let now = state
        .tool
        .as_ref()
        .and_then(|tool| USAGE_TOOLS.iter().position(|one| one == tool))
        .map_or(0, |at| at + 1);
    let wide = ui.picker_width(&tools, now, true);
    let area = Rect::new(24.0, y, wide, 32.0);
    if let Some(index) = ui.picker("saringan alat", words.t("filter.tool"), area, &tools, now, true) {
        state.show_tool(index.checked_sub(1).map(|index| USAGE_TOOLS[index].to_owned()));
    }
    let slash = Rect::new(area.right() + 2.0, y, 8.0, 32.0);
    ui.text("/", slash, BODY, ui.theme.muted, Align::Center);

    // Proyek terpilih tetap ada di daftar walau tidak dipakai dalam rentang ini.
    let mut projects: Vec<String> = state.project.iter().cloned().collect();
    for path in state.summary.iter().flat_map(|summary| &summary.project_options) {
        if !projects.contains(path) {
            projects.push(path.clone());
        }
    }
    let mut choices = vec![Choice::new(words.t("filter.allProjects"))];
    choices.extend(
        projects.iter().map(|path| Choice { label: folder_name(path).to_owned(), hint: path.clone() }),
    );
    let now = usize::from(state.project.is_some());
    let wide = ui.picker_width(&choices, now, true);
    let area = Rect::new(slash.right() + 2.0, y, wide, 32.0);
    if let Some(index) = ui.picker("saringan proyek", words.t("filter.project"), area, &choices, now, true) {
        state.show_project(index.checked_sub(1).map(|index| projects[index].clone()));
    }

    ui.text("/", Rect::new(area.right() + 2.0, y, 8.0, 32.0), BODY, ui.theme.muted, Align::Center);
    let mut models: Vec<String> = state.model.iter().cloned().collect();
    for model in state.summary.iter().flat_map(|summary| &summary.model_options) {
        if !models.contains(model) {
            models.push(model.clone());
        }
    }
    let mut choices = vec![Choice::new(words.t("filter.allModels"))];
    choices.extend(models.iter().map(Choice::new));
    let now = usize::from(state.model.is_some());
    let wide = ui.picker_width(&choices, now, true);
    let area = Rect::new(area.right() + 12.0, y, wide, 32.0);
    if let Some(index) = ui.picker("saringan model", words.t("filter.model"), area, &choices, now, true) {
        state.show_model(index.checked_sub(1).map(|index| models[index].clone()));
    }

    let ranges = RANGES.map(|days| words.t(&format!("range.{days}")).to_owned());
    let now = if state.day.is_some() { None } else { RANGES.iter().position(|days| *days == state.days) };
    let x = ui.size.0 - 24.0 - ui.segmented_width(&ranges);
    if let Some(index) = ui.segmented("rentang", words.t("filter.range"), x, y, &ranges, now) {
        state.show_days(RANGES[index]);
    }
}

/// Alat yang sedang dipakai, keadaan log, dan versi baru.
pub fn footer(ui: &mut Ui, state: &mut State, area: Rect) {
    let words = ui.words;
    ui.fill(area, 0.0, ui.theme.bg);
    ui.rule(area.x, area.y, area.w);
    let live = state.live_now(ui.now);
    let mut x = area.x + 16.0;
    if live.is_empty() {
        let text = words.t("live.none");
        let place = Rect::new(area.x + 24.0, area.y, 420.0, area.h);
        ui.left(text, place, SMALL, ui.theme.muted);
        ui.say(Role::Label, text, place);
    }
    for one in live {
        let name = tool_name(&one.tool).to_owned();
        let place = Rect::new(x, area.y + 4.0, ui.width(&name, SMALL_STRONG).ceil() + 32.0, 28.0);
        let key = id(("sedang bekerja", &one.tool));
        let press =
            ui.press(key, place, 6.0, Node::new(Role::Button, words.fill("live.open", &[("tool", &name)])));
        ui.wash(place, 6.0, ui.theme.sunken, press.glow);
        live_dot(ui, x + 12.0, place.y + 14.0);
        ui.left(&name, Rect::new(x + 24.0, place.y, place.w, place.h), SMALL_STRONG, ui.theme.ink);
        let detail = [one.model.as_str(), folder_name(&one.project)];
        let detail: Vec<_> = detail.into_iter().filter(|part| !part.is_empty()).collect();
        ui.tip(key, press, &detail.join(", "), place);
        if press.clicked {
            show_usage(state);
            state.project = None;
            state.show_tool(Some(one.tool));
        }
        x = place.right() + 4.0;
    }

    let mut right = area.right() - 24.0;
    right = scan_status(ui, state, right, area) - 16.0;
    if let Some(version) = state.updates.available.clone() {
        let text = words.fill("update.available", &[("version", &version)]);
        let mut button = Button::new(&text).quiet().icon(Icon::Download);
        button.font = SMALL_STRONG;
        let wide = ui.button_width(&button);
        if ui.button("versi baru", right - wide, area.y + 2.0, wide, &button) {
            state.open(Some(Dialog::Update));
        }
    }
}

/// Tetap di tampilan sekarang bila isinya sudah pemakaian.
pub fn show_usage(state: &mut State) {
    if !state.view.shows_usage() {
        state.view = View::Tokens;
    }
}

/// Pembacaan pertama bisa beberapa gigabita, jadi kemajuannya selalu terlihat. Mengembalikan tepi kirinya.
fn scan_status(ui: &mut Ui, state: &State, right: f32, area: Rect) -> f32 {
    let Some(progress) = state.progress else { return right };
    let words = ui.words;
    let text = if progress.scanning {
        let (done, total) = (words.bytes(progress.done_bytes), words.bytes(progress.total_bytes));
        words.fill("scan.reading", &[("done", &done), ("total", &total)])
    } else if let Some(time) = progress.finished_at {
        words.fill("scan.updated", &[("time", &words.relative(time, ui.now))])
    } else {
        return right;
    };
    let wide = ui.width(&text, SMALL).ceil();
    let place = Rect::new(right - wide, area.y, wide + 1.0, area.h);
    ui.left(&text, place, SMALL, ui.theme.muted);
    if !progress.scanning {
        ui.say(Role::Label, &text, place);
        return place.x;
    }
    let share = progress.done_bytes as f32 / progress.total_bytes.max(1) as f32;
    let bar = Rect::new(place.x - 168.0, area.y + 15.0, 160.0, 6.0);
    ui.fill(bar, 3.0, ui.theme.line);
    ui.fill(Rect { w: (bar.w * share.clamp(0.0, 1.0)).max(6.0), ..bar }, 3.0, ui.theme.ink);
    let mut node = Node::new(Role::ProgressIndicator, text);
    node.range = Some([f64::from(share) * 100.0, 0.0, 100.0]);
    ui.node(id("membaca log"), bar, node);
    bar.x
}

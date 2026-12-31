//! Perintah yang bisa dikerjakan maskot. Semuanya dipilih pengguna sendiri dari daftarnya.

use tauri::{AppHandle, Manager};
use windows::Win32::Foundation::RECT;

use super::super::desktop::{self, Item};
use super::super::words::Words;
use crate::companion::{self, Wish};
use crate::db::{self, settings};
use crate::notify;
use crate::state::AppState;

#[derive(Debug, Clone, PartialEq)]
pub enum Order {
    Tidy,
    Restore,
    ShowDesktop,
    Open(Item),
    /// Pesan untuk AI. Jawabannya diucapkan maskot.
    Ask(String),
}

/// Jawaban AI: ucapannya, dan perintah yang dimintanya bila pengguna memang memintanya.
pub fn converse(app: &AppHandle, message: &str) -> (String, Option<Order>) {
    let conn = db::open(&app.state::<AppState>().database);
    let answer = conn.as_ref().map_err(|_| "aiFailed").and_then(|conn| companion::ask(conn, message));
    let language = conn.ok().and_then(|conn| settings::load(&conn).ok()).unwrap_or_default().language;
    let words = Words::new(&language);
    let reply = match answer {
        Ok(reply) => reply,
        Err(error) => return (words.t(&format!("orders.{error}")).to_owned(), None),
    };
    let order = match reply.wish {
        Wish::None => None,
        Wish::Tidy => Some(Order::Tidy),
        Wish::Restore if desktop::can_restore() => Some(Order::Restore),
        Wish::Restore => None,
        Wish::Minimize => Some(Order::ShowDesktop),
        Wish::Open => {
            let items = desktop::items().unwrap_or_default();
            match desktop::find(&items, &reply.name) {
                Some(item) => Some(Order::Open(item.clone())),
                None => return (words.fill("orders.notFound", &[("name", &reply.name)]), None),
            }
        }
    };
    (reply.say, order)
}

impl Order {
    pub fn carry_out(self, app: &AppHandle, work: RECT) {
        let done = match self {
            Self::Tidy => desktop::tidy(work),
            Self::Restore => desktop::restore(),
            Self::ShowDesktop => desktop::show(),
            Self::Open(item) => desktop::open(&item.path),
            // Dijawab lewat `window::answer`, bukan di sini.
            Self::Ask(_) => Ok(()),
        };
        let Err(error) = done else { return };
        eprintln!("perintah maskot gagal: {error}");
        let settings = db::open(&app.state::<AppState>().database).and_then(|conn| settings::load(&conn));
        if let Ok(settings) = settings {
            notify::refused(app, &settings, error.to_string() == desktop::AUTO_ARRANGE);
        }
    }
}

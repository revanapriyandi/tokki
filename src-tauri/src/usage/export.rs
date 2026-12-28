//! Ekspor CSV harian ke folder Downloads.

use std::collections::BTreeMap;
use std::error::Error;
use std::fmt::Write;
use std::path::PathBuf;

use chrono::{DateTime, Local, TimeZone};
use rusqlite::Connection;

use super::pricing::{self, Overrides};
use super::range::{self, Filter};
use super::summary::{Totals, rows};
use crate::paths;

const HEADER: &str =
    "date,tool,model,project,requests,input,cache_read,cache_write,output,thinking,tokens,cost_usd\n";

pub fn write(conn: &Connection, filter: &Filter, overrides: &Overrides) -> Result<PathBuf, Box<dyn Error>> {
    let now = Local::now();
    let path = paths::home().join("Downloads").join(format!("tokki-{}.csv", now.format("%Y%m%d-%H%M%S")));
    std::fs::write(&path, csv(conn, filter, overrides, now)?)?;
    Ok(path)
}

fn csv(
    conn: &Connection,
    filter: &Filter,
    overrides: &Overrides,
    now: DateTime<Local>,
) -> Result<String, Box<dyn Error>> {
    let range = range::resolve(filter, now);
    let mut grouped: BTreeMap<[String; 4], Totals> = BTreeMap::new();
    for row in rows(conn, range.start, range.end, filter)? {
        let day = Local
            .timestamp_millis_opt(row.ts)
            .earliest()
            .map(|time| time.format("%Y-%m-%d").to_string())
            .unwrap_or_default();
        let price = pricing::find(&row.model, overrides);
        let key = [day, row.tool.clone(), row.model.clone(), row.project.clone()];
        grouped.entry(key).or_default().add(&row, price);
    }

    let mut text = String::from(HEADER);
    for (key, totals) in grouped {
        let names = key.map(|value| quote(&value)).join(",");
        // Kolom biaya dikosongkan bila harga model belum diketahui.
        let cost = if totals.unpriced_tokens > 0 { String::new() } else { format!("{:.6}", totals.cost) };
        writeln!(
            text,
            "{names},{},{},{},{},{},{},{},{cost}",
            totals.requests,
            totals.input,
            totals.cache_read,
            totals.cache_write,
            totals.output,
            totals.thinking,
            totals.tokens
        )?;
    }
    Ok(text)
}

/// Excel menjalankan sel yang diawali tanda ini sebagai rumus, padahal nama folder bisa berasal dari repo orang lain.
const FORMULA_STARTS: [char; 6] = ['=', '+', '-', '@', '\t', '\r'];

fn quote(value: &str) -> String {
    let guard = if value.starts_with(FORMULA_STARTS) { "'" } else { "" };
    format!("\"{guard}{}\"", value.replace('"', "\"\""))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{self, events::UsageEvent};

    #[test]
    fn folder_names_never_become_formulas() {
        assert_eq!(quote("=1+1"), "\"'=1+1\"");
        assert_eq!(quote("toko"), "\"toko\"");
    }

    #[test]
    fn one_line_per_day_and_empty_cost_without_a_price() {
        let conn = db::memory();
        let now = Local::now();
        let priced = UsageEvent {
            key: "1".into(),
            tool: "claude",
            model: "claude-opus-5-6".into(),
            project: r#"C:\a "b", c"#.into(),
            ts: now.timestamp_millis(),
            input: 1_000_000,
            ..Default::default()
        };
        let same_day = UsageEvent { key: "2".into(), ..priced.clone() };
        let unpriced = UsageEvent { key: "3".into(), model: "x".into(), ..priced.clone() };
        db::events::upsert(&conn, &[priced, same_day, unpriced]).unwrap();

        let filter = Filter { days: 7, ..Default::default() };
        let text = csv(&conn, &filter, &Overrides::new(), now).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 3);
        assert!(lines[1].contains(r#""C:\a ""b"", c",2,2000000,"#));
        assert!(lines[1].ends_with(",2000000,8.000000"));
        assert!(lines[2].ends_with(",1000000,"));
    }
}

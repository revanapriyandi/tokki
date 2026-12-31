//! Hal yang menonjol di sebuah rentang, sama dengan `src/lib/insights.ts`.

use crate::usage::summary::{Summary, Totals};

#[derive(Debug, PartialEq)]
pub enum Insight {
    Spike { start: i64, tokens: i64, usual: i64 },
    Cache { project: String, ratio: f64, overall: f64 },
    Session { project: String, share: f64, tokens: i64 },
}

const SPIKE: f64 = 1.8;
const CACHE_GAP: f64 = 0.1;
const SESSION_SHARE: f64 = 0.15;
/// Proyek yang lebih kecil dari ini tidak cukup berpengaruh untuk disebut.
const PROJECT_SHARE: f64 = 0.03;

pub fn cache_ratio(totals: &Totals) -> f64 {
    totals.cache_read as f64 / (totals.input + totals.cache_read + totals.cache_write).max(1) as f64
}

/// Daftarnya kosong bila tidak ada yang layak disebut.
pub fn find(summary: &Summary) -> Vec<Insight> {
    let mut found = Vec::new();
    let totals = &summary.totals;
    if totals.tokens == 0 {
        return found;
    }
    let all = totals.tokens as f64;
    if !summary.hourly {
        let day = |bucket: &crate::usage::summary::Bucket| {
            (bucket.tools.values().map(|tool| tool.tokens).sum::<i64>(), bucket.start)
        };
        let mut days: Vec<_> = summary.buckets.iter().map(day).filter(|(tokens, _)| *tokens > 0).collect();
        days.sort_by_key(|(tokens, _)| *tokens);
        if let (true, Some(&(tokens, start))) = (days.len() >= 4, days.last()) {
            let usual = days[(days.len() - 1) / 2].0;
            if tokens as f64 >= usual as f64 * SPIKE {
                found.push(Insight::Spike { start, tokens, usual });
            }
        }
    }
    let overall = cache_ratio(totals);
    let large = summary
        .projects
        .iter()
        .filter(|project| !project.name.is_empty() && project.totals.tokens as f64 >= all * PROJECT_SHARE);
    let lowest = large
        .map(|project| (project.name.clone(), cache_ratio(&project.totals)))
        .min_by(|a, b| a.1.total_cmp(&b.1));
    if let Some((project, ratio)) = lowest.filter(|(_, ratio)| overall - ratio >= CACHE_GAP) {
        found.push(Insight::Cache { project, ratio, overall });
    }
    if let Some(session) = summary.top_sessions.first().filter(|_| summary.sessions >= 5) {
        let share = session.totals.tokens as f64 / all;
        if share >= SESSION_SHARE {
            found.push(Insight::Session {
                project: session.project.clone(),
                share,
                tokens: session.totals.tokens,
            });
        }
    }
    found
}

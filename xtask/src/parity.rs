//! `cargo xtask parity`: recompute the feature-parity summary in docs/parity-checklist.md from its row
//! table (each PowerPoint feature scored D / P / M, weighted by priority).

use std::path::Path;

const START: &str = "<!-- SUMMARY -->";
const ROWS: &str = "\n## Rows";

/// The cells of a table line that is a scored row: `Area | Feature | Priority | Status`, with an
/// optional fifth `Headless` cell.
fn row_cells(l: &str) -> Option<Vec<&str>> {
    let cells: Vec<&str> = l.trim().trim_matches('|').split('|').map(str::trim).collect();
    let scored = matches!(cells.len(), 4 | 5) && matches!(cells[2], "P0" | "P1" | "P2") && matches!(cells[3], "D" | "P" | "M");
    scored.then_some(cells)
}

/// (area, feature, priority 0–2, value 0 / 0.5 / 1) for each table row.
pub fn rows(text: &str) -> Vec<(String, String, u8, f64)> {
    let mut out = Vec::new();
    for l in text.lines() {
        let Some(cells) = row_cells(l) else {
            continue;
        };
        let pri = match cells[2] {
            "P0" => 0,
            "P1" => 1,
            "P2" => 2,
            _ => continue,
        };
        let v = match cells[3] {
            "D" => 1.0,
            "P" => 0.5,
            "M" => 0.0,
            _ => continue,
        };
        out.push((cells[0].to_string(), cells[1].to_string(), pri, v));
    }
    out
}

/// A row's `headless:` cell: empty or `unknown`, `no (<reach>)` or `partial (<reach>)` with
/// a reach of `window`, `os` or `engine-gap`. The rows name no command ids, so nothing can check a
/// `yes`: it is refused until a row cites the engine command that does the feature.
pub fn headless_cell(cell: Option<&str>) -> Result<(&'static str, Option<&'static str>), String> {
    let c = cell.unwrap_or("").trim();
    if c.is_empty() || c == "unknown" {
        return Ok(("unknown", None));
    }
    let (value, rest) = c.split_once(' ').unwrap_or((c, ""));
    let value = match value {
        "no" => "no",
        "partial" => "partial",
        "yes" => return Err(format!("headless `{c}`: a row is `yes` only once it names the engine command id that does it")),
        _ => return Err(format!("headless `{c}` is not unknown, `no (<reach>)` or `partial (<reach>)`")),
    };
    let reach = match rest.trim().trim_start_matches('(').trim_end_matches(')') {
        "window" => "window",
        "os" => "os",
        "engine-gap" => "engine-gap",
        r => return Err(format!("headless `{c}`: reach `{r}` is not window, os or engine-gap")),
    };
    Ok((value, Some(reach)))
}

/// Every row's headless value, or the first bad cell.
pub fn headless(text: &str) -> Result<Vec<(&'static str, Option<&'static str>)>, String> {
    text.lines().filter_map(row_cells).map(|c| headless_cell(c.get(4).copied()).map_err(|e| format!("{}: {e}", c[1]))).collect()
}

/// The headless-reach summary line.
pub fn headless_line(values: &[(&str, Option<&str>)]) -> String {
    let count = |v: &str| values.iter().filter(|h| h.0 == v).count();
    let no = |r: &str| values.iter().filter(|h| h.0 == "no" && h.1 == Some(r)).count();
    format!(
        "**Headless reach: {} yes, {} no (window {}, os {}, engine-gap {}), {} partial, {} unknown.** \
         The rows name no command ids yet, so none can be `yes`. A row may add a fifth `Headless` cell, `no (<reach>)` or \
         `partial (<reach>)` with a reach of `window`, `os` or `engine-gap`; a row without one is `unknown`.\n",
        count("yes"),
        count("no"),
        no("window"),
        no("os"),
        no("engine-gap"),
        count("partial"),
        count("unknown")
    )
}

fn weight(p: u8) -> f64 {
    [3.0, 2.0, 1.0][p as usize]
}

pub fn summary(rows: &[(String, String, u8, f64)]) -> String {
    let pct = |rs: &[&(String, String, u8, f64)]| {
        let tot: f64 = rs.iter().map(|r| weight(r.2)).sum();
        if tot == 0.0 { 0.0 } else { 100.0 * rs.iter().map(|r| weight(r.2) * r.3).sum::<f64>() / tot }
    };
    let all: Vec<_> = rows.iter().collect();
    let mut s = format!(
        "**Weighted breadth parity: {:.0}%** over {} features.\n\n| Priority | Features | Done | Partial | Missing | Parity |\n|---|---|---|---|---|---|\n",
        pct(&all),
        rows.len()
    );
    for p in 0..3u8 {
        let rr: Vec<_> = rows.iter().filter(|r| r.2 == p).collect();
        let n = |v: f64| rr.iter().filter(|r| r.3 == v).count();
        let unweighted = if rr.is_empty() { 0.0 } else { 100.0 * rr.iter().map(|r| r.3).sum::<f64>() / rr.len() as f64 };
        s += &format!("| P{p} | {} | {} | {} | {} | {unweighted:.0}% |\n", rr.len(), n(1.0), n(0.5), n(0.0));
    }
    s += "\n| Area | Parity |\n|---|---|\n";
    let mut areas: Vec<&str> = Vec::new();
    for r in rows {
        if !areas.contains(&r.0.as_str()) {
            areas.push(&r.0);
        }
    }
    for a in areas {
        let rr: Vec<_> = rows.iter().filter(|r| r.0 == a).collect();
        s += &format!("| {a} | {:.0}% |\n", pct(&rr));
    }
    let open: Vec<&str> = rows.iter().filter(|r| r.2 == 0 && r.3 < 1.0).map(|r| r.1.as_str()).collect();
    s += &format!("\nOpen P0 items: {}.\n", open.join(", "));
    s
}

pub fn run(root: &Path) -> Result<(), String> {
    let path = root.join("docs/parity-checklist.md");
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let (Some(a), Some(b)) = (text.find(START), text.find(ROWS)) else {
        return Err("docs/parity-checklist.md needs a `<!-- SUMMARY -->` marker before `## Rows`".into());
    };
    let rows = rows(&text[b..]);
    let s = format!("{}\n{}", summary(&rows), headless_line(&headless(&text[b..])?));
    let new = format!("{}{START}\n{s}{}", &text[..a], &text[b..]);
    std::fs::write(&path, new).map_err(|e| e.to_string())?;
    print!("{s}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scores_rows() {
        let t = "| Area | Feature | Priority | Status |\n|---|---|---|---|\n| A | x | P0 | D |\n| A | y | P2 | M |\n| B | z | P1 | P |\n";
        let r = rows(t);
        assert_eq!(r.len(), 3);
        let s = summary(&r);
        // (3·1 + 1·0 + 2·0.5) / 6 = 67%
        assert!(s.contains("**Weighted breadth parity: 67%**"), "{s}");
        assert!(s.contains("Open P0 items: ."));
    }

    #[test]
    fn headless_cells_default_to_unknown_and_refuse_yes() {
        let t = "| A | x | P0 | D |\n| A | y | P1 | M | no (window) |\n| B | z | P2 | P | partial (engine-gap) |\n| B | w | P2 | D | unknown |\n";
        let v = headless(t).unwrap_or_default();
        assert_eq!(v, [("unknown", None), ("no", Some("window")), ("partial", Some("engine-gap")), ("unknown", None)]);
        assert_eq!(rows(t).len(), 4, "a fifth cell keeps the row scored");
        let line = headless_line(&v);
        assert!(line.contains("0 yes, 1 no (window 1, os 0, engine-gap 0), 1 partial, 2 unknown"), "{line}");
        for bad in ["yes", "yes (cmd:a.b)", "no", "no (desk)", "maybe (os)"] {
            assert!(headless(&format!("| A | x | P0 | D | {bad} |\n")).is_err(), "{bad}");
        }
    }
}

#[cfg(test)]
mod ledger_tests {
    /// The percentage the checklist's summary states.
    fn checklist_percentage(text: &str) -> u32 {
        let marker = "**Weighted breadth parity: ";
        let start = text.find(marker).expect("the checklist has a summary") + marker.len();
        text[start..].split('%').next().expect("a percentage follows").trim().parse().expect("a number")
    }

    /// Every `parity: N` in the site's ledger, with the slug it belongs to.
    fn ledger_entries(text: &str) -> Vec<(String, Option<u32>)> {
        let mut out = Vec::new();
        let mut slug = String::new();
        for line in text.lines() {
            // A comment mentioning either key is prose, not an entry.
            if line.trim_start().starts_with("//") {
                continue;
            }
            if let Some(rest) = line.split_once("slug: '") {
                slug = rest.1.split('\'').next().unwrap_or_default().to_string();
            }
            if let Some(rest) = line.split_once("parity: ") {
                let value = rest.1.trim_start().split([',', ' ']).next().unwrap_or_default();
                out.push((slug.clone(), value.parse().ok()));
            }
        }
        out
    }

    /// The site publishes a parity percentage for Oryn Deck. It has to be the one the checklist
    /// computes, because the site's whole claim is that the number is measured and never rounded
    /// up. Nothing connected the two: the figure was copied across by hand, and a later
    /// `cargo xtask parity` that moved it would have left the published number behind.
    /// How many applications the ledger lists. Hub is a server, named as one everywhere on the
    /// site, so it is not counted among them.
    fn application_count(ledger: &str) -> usize {
        ledger_entries(ledger).into_iter().filter(|(slug, _)| slug != "hub").count()
    }

    /// The site says "Twenty-five applications" in three places, in words, while the ledger that
    /// builds every page is a list. Add the twenty-sixth application and the prose is wrong on
    /// the home page, the description search engines read, and the Hub page, with nothing to
    /// notice. The number is small enough to spell out and small enough to check.
    #[test]
    fn the_site_says_how_many_applications_there_actually_are() {
        const WORDS: [&str; 10] = [
            "Twenty",
            "Twenty-one",
            "Twenty-two",
            "Twenty-three",
            "Twenty-four",
            "Twenty-five",
            "Twenty-six",
            "Twenty-seven",
            "Twenty-eight",
            "Twenty-nine",
        ];
        let ledger = include_str!("../../site/data/apps.js");
        let site = include_str!("../../site/build.mjs");
        let count = application_count(ledger);
        let spelled = WORDS.get(count - 20).copied().unwrap_or_else(|| panic!("{count} applications is outside the range this test spells"));
        let written =
            WORDS.iter().filter(|w| site.contains(&format!("{w} applications")) || site.contains(&format!("{w} open-source applications"))).count();
        assert_eq!(written, 1, "the site spells more than one application count, or none");
        assert!(
            site.contains(&format!("{spelled} applications")) || site.contains(&format!("{spelled} open-source applications")),
            "the ledger lists {count} applications and the site says something else"
        );
    }

    #[test]
    fn the_published_parity_is_the_one_the_checklist_computes() {
        let checklist = include_str!("../../docs/parity-checklist.md");
        let ledger = include_str!("../../site/data/apps.js");
        let deck = ledger_entries(ledger).into_iter().find(|(slug, _)| slug == "deck").expect("the ledger lists Oryn Deck");
        assert_eq!(deck.1, Some(checklist_percentage(checklist)), "the site publishes a parity Oryn Deck has not measured");
    }

    /// An application with no checklist has no measurement, and 0 is the honest answer for it.
    /// This is the rule in AGENTS.md — "never hand-edit a parity number up" — made checkable:
    /// a number can only appear here once there is something that computes it.
    #[test]
    fn no_application_publishes_a_parity_nothing_measures() {
        let ledger = include_str!("../../site/data/apps.js");
        for (slug, parity) in ledger_entries(ledger) {
            if slug == "deck" {
                continue;
            }
            assert!(
                matches!(parity, None | Some(0)),
                "{slug} publishes {parity:?}% parity, but docs/parity-checklist.md is Oryn Deck's; \
                 add a checklist that computes {slug}'s number before publishing one"
            );
        }
    }
}

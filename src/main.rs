//! Builds `index.html` from `data/outages.toml` and `templates/page.html`.
//!
//!     cargo run --release            # build index.html
//!     cargo run --release -- --check # fail if index.html is out of date (CI)

use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fmt::Write as _;
use std::{env, fs, process};

const DATA: &str = "data/outages.toml";
const TEMPLATE: &str = "templates/page.html";
const OUTPUT: &str = "index.html";

const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

/// Longest share-card headline number we lay out comfortably.
const MAX_STAT_CHARS: usize = 10;
/// Where the free square sits on the 5-wide on-call bingo board.
const FREE_CELL: usize = 12;
const BINGO_COLS: usize = 5;

#[derive(Deserialize)]
struct OutageFile {
    outage: Vec<Outage>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Outage {
    id: String,
    date: String,
    company: String,
    /// Optional short name for the bingo board.
    short: Option<String>,
    title: String,
    duration: String,
    duration_hours: Option<f64>,
    stat: String,
    stat_label: String,
    category: String,
    cause: String,
    lesson: String,
    source: String,
    source_url: String,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Cat {
    Config,
    BgpDns,
    Software,
    Capacity,
    Hardware,
    Security,
}

impl Cat {
    const ALL: [Cat; 6] = [Cat::Config, Cat::BgpDns, Cat::Software, Cat::Capacity, Cat::Hardware, Cat::Security];
    fn slug(self) -> &'static str {
        match self {
            Cat::Config => "config",
            Cat::BgpDns => "bgp-dns",
            Cat::Software => "software",
            Cat::Capacity => "capacity",
            Cat::Hardware => "hardware",
            Cat::Security => "security",
        }
    }
    fn label(self) -> &'static str {
        match self {
            Cat::Config => "Config change",
            Cat::BgpDns => "BGP / DNS",
            Cat::Software => "Deploy / software bug",
            Cat::Capacity => "Capacity",
            Cat::Hardware => "Hardware / power",
            Cat::Security => "Security",
        }
    }
    fn short(self) -> &'static str {
        match self {
            Cat::Config => "CONFIG",
            Cat::BgpDns => "BGP/DNS",
            Cat::Software => "SOFTWARE",
            Cat::Capacity => "CAPACITY",
            Cat::Hardware => "HARDWARE",
            Cat::Security => "SECURITY",
        }
    }
    fn parse(s: &str) -> Option<Cat> {
        Cat::ALL.into_iter().find(|c| c.slug() == s)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Date {
    y: u16,
    m: u8,
    d: u8,
}

impl Date {
    fn parse(s: &str) -> Option<Date> {
        let p: Vec<&str> = s.split('-').collect();
        if p.len() != 3 || p[0].len() != 4 || p[1].len() != 2 || p[2].len() != 2 {
            return None;
        }
        let (y, m, d) = (p[0].parse().ok()?, p[1].parse().ok()?, p[2].parse().ok()?);
        if !(1970..=2100).contains(&y) || !(1..=12).contains(&m) || !(1..=31).contains(&d) {
            return None;
        }
        Some(Date { y, m, d })
    }
    fn pretty(self) -> String {
        format!("{} {} {}", self.d, MONTHS[self.m as usize - 1], self.y)
    }
    fn stamp(self) -> String {
        format!("{:04}-{:02}-{:02}", self.y, self.m, self.d)
    }
}

/// A validated outage with its parsed fields.
struct Row<'a> {
    o: &'a Outage,
    date: Date,
    cat: Cat,
}

fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

fn validate(list: &[Outage]) -> Result<Vec<Row<'_>>, String> {
    let mut errors = Vec::new();
    let mut ids = HashSet::new();
    let mut rows = Vec::new();
    let mut prev: Option<(Date, &str)> = None;
    if list.is_empty() {
        errors.push("there are no [[outage]] entries".to_string());
    }
    for o in list {
        let who = if o.id.is_empty() { "(missing id)" } else { o.id.as_str() };
        if o.id.is_empty() || !o.id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') {
            errors.push(format!("id {:?} must use lowercase letters, digits and '-'", o.id));
        }
        if !ids.insert(o.id.as_str()) {
            errors.push(format!("id {:?} is used twice; ids must be unique", o.id));
        }
        if !o.source_url.starts_with("https://") {
            errors.push(format!("{who}: source_url {:?} must start with https://", o.source_url));
        }
        for (f, v) in [
            ("company", &o.company),
            ("title", &o.title),
            ("duration", &o.duration),
            ("stat", &o.stat),
            ("stat_label", &o.stat_label),
            ("cause", &o.cause),
            ("lesson", &o.lesson),
            ("source", &o.source),
        ] {
            if v.trim().is_empty() {
                errors.push(format!("{who}: {f} is empty"));
            }
        }
        if o.stat.chars().count() > MAX_STAT_CHARS {
            errors.push(format!("{who}: stat {:?} is longer than {MAX_STAT_CHARS} characters; move detail into stat_label", o.stat));
        }
        if let Some(h) = o.duration_hours {
            if !(h.is_finite() && h > 0.0) {
                errors.push(format!("{who}: duration_hours must be a positive number (leave it out if unknown)"));
            }
        }
        let cat = Cat::parse(&o.category);
        if cat.is_none() {
            let known: Vec<&str> = Cat::ALL.iter().map(|c| c.slug()).collect();
            errors.push(format!("{who}: unknown category {:?}; use one of {}", o.category, known.join(", ")));
        }
        let date = Date::parse(&o.date);
        match date {
            Some(d) => {
                if let Some((p, pid)) = prev {
                    if d < p {
                        errors.push(format!("{who} ({}) comes before {pid} ({}); keep outages in date order", o.date, p.stamp()));
                    }
                }
                prev = Some((d, &o.id));
            }
            None => errors.push(format!("{who}: date {:?} should be YYYY-MM-DD", o.date)),
        }
        if let (Some(date), Some(cat)) = (date, cat) {
            rows.push(Row { o, date, cat });
        }
    }
    if errors.is_empty() {
        Ok(rows)
    } else {
        Err(errors.join("\n  • "))
    }
}

fn hours_text(h: f64) -> String {
    if h < 1.0 {
        format!("{} min", (h * 60.0).round() as u32)
    } else if h < 48.0 {
        let whole = h.floor();
        let m = ((h - whole) * 60.0).round() as u32;
        if m == 0 || m == 60 {
            format!("{} h", if m == 60 { whole + 1.0 } else { whole })
        } else {
            format!("{} h {:02} m", whole, m)
        }
    } else {
        format!("{} days", (h / 24.0).round() as u32)
    }
}

/// Bar width on a log scale from 10 minutes to the longest outage.
fn log_width(h: f64, max_h: f64) -> f64 {
    let lo = (10.0_f64).ln();
    let hi = (max_h * 60.0).ln().max(lo + 1.0);
    (((h * 60.0).ln() - lo) / (hi - lo) * 100.0).clamp(3.0, 100.0)
}

fn render(rows: &[Row]) -> BTreeMap<&'static str, String> {
    let mut out = BTreeMap::new();
    let max_h = rows.iter().filter_map(|r| r.o.duration_hours).fold(1.0, f64::max);

    // Category chips with counts.
    let mut chips = format!("<button class=\"chip on\" type=\"button\" data-kind=\"all\" aria-pressed=\"true\">All <b>{}</b></button>", rows.len());
    for c in Cat::ALL {
        let n = rows.iter().filter(|r| r.cat == c).count();
        if n > 0 {
            let _ = write!(
                chips,
                "<button class=\"chip k-{s}\" type=\"button\" data-kind=\"{s}\" aria-pressed=\"false\"><i></i>{l} <b>{n}</b></button>",
                s = c.slug(),
                l = c.label()
            );
        }
    }
    out.insert("CHIPS", chips);

    // Root cause breakdown, largest first.
    let mut cats: Vec<(Cat, usize)> = Cat::ALL.iter().map(|&c| (c, rows.iter().filter(|r| r.cat == c).count())).filter(|(_, n)| *n > 0).collect();
    cats.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let top = cats.first().map_or(1, |c| c.1);
    let mut chart = String::new();
    for (c, n) in &cats {
        let pct = (*n as f64 / rows.len() as f64 * 100.0).round();
        let names: Vec<String> = rows.iter().filter(|r| r.cat == *c).map(|r| format!("{} {}", esc(&r.o.company), r.date.y)).collect();
        let _ = write!(
            chart,
            "<li class=\"cause k-{s}\"><button type=\"button\" class=\"cause-btn\" data-kind=\"{s}\" title=\"Show only {l}\">\
             <span class=\"cause-name\">{l}</span>\
             <span class=\"cause-track\"><span class=\"cause-bar\" style=\"--w:{w:.1}%\"></span></span>\
             <span class=\"cause-num\"><b data-count=\"{n}\">{n}</b> <small>{pct}%</small></span></button>\
             <p class=\"cause-who\">{who}</p></li>",
            s = c.slug(),
            l = c.label(),
            w = *n as f64 / top as f64 * 100.0,
            who = names.join(" · "),
        );
    }
    out.insert("CAUSE_CHART", chart);
    out.insert("TOP_CAUSE", cats.first().map_or(String::new(), |c| c.0.label().to_lowercase()));
    out.insert("TOP_CAUSE_N", cats.first().map_or(0, |c| c.1).to_string());

    // Duration bars, longest first; unknown durations listed separately.
    let mut timed: Vec<&Row> = rows.iter().filter(|r| r.o.duration_hours.is_some()).collect();
    timed.sort_by(|a, b| b.o.duration_hours.partial_cmp(&a.o.duration_hours).unwrap_or(std::cmp::Ordering::Equal));
    let mut dur = String::new();
    for r in &timed {
        let h = r.o.duration_hours.unwrap_or(0.0);
        let _ = write!(
            dur,
            "<li class=\"dur k-{k}\" data-kind=\"{k}\"><a href=\"#o-{id}\"><span class=\"dur-name\">{co} <small>{y}</small></span>\
             <span class=\"dur-track\"><span class=\"dur-bar\" style=\"--w:{w:.1}%\"></span></span>\
             <span class=\"dur-num\">{t}</span></a></li>",
            k = r.cat.slug(),
            id = esc(&r.o.id),
            co = esc(&r.o.company),
            y = r.date.y,
            w = log_width(h, max_h),
            t = hours_text(h),
        );
    }
    out.insert("DURATION_CHART", dur);
    let untimed: Vec<String> = rows
        .iter()
        .filter(|r| r.o.duration_hours.is_none())
        .map(|r| format!("<a href=\"#o-{}\">{} {}</a>", esc(&r.o.id), esc(&r.o.company), r.date.y))
        .collect();
    out.insert("UNTIMED", untimed.join(", "));

    // Year jump links.
    let years: BTreeSet<u16> = rows.iter().map(|r| r.date.y).collect();
    let mut yl = String::new();
    for y in &years {
        let _ = write!(yl, "<a href=\"#y-{y}\">{y}</a>");
    }
    out.insert("YEARS", yl);

    // The timeline itself, grouped by year.
    let mut tl = String::new();
    let mut year = 0;
    for (i, r) in rows.iter().enumerate() {
        let o = r.o;
        if r.date.y != year {
            if year != 0 {
                tl.push_str("</ol></li>\n");
            }
            year = r.date.y;
            let n = rows.iter().filter(|x| x.date.y == year).count();
            let _ = write!(
                tl,
                "<li class=\"year\" id=\"y-{y}\"><h3 class=\"yr\"><span>{y}</span><small>{n} incident{s}</small></h3><ol class=\"incidents\">",
                y = year,
                s = if n == 1 { "" } else { "s" }
            );
        }
        let bar = match o.duration_hours {
            Some(h) => format!("<span class=\"mini\" title=\"Duration on a log scale\"><span style=\"--w:{:.1}%\"></span></span>", log_width(h, max_h)),
            None => "<span class=\"mini none\" title=\"No clear duration in the source\"><span></span></span>".to_string(),
        };
        let _ = write!(
            tl,
            "<li class=\"inc k-{k}\" id=\"o-{id}\" data-kind=\"{k}\" data-n=\"{num}\" data-company=\"{co}\" data-title=\"{title}\" data-stat=\"{stat}\" data-stat-label=\"{sl}\" data-date=\"{date}\" data-duration=\"{dur}\" data-cat=\"{cl}\">\
             <article class=\"card\">\
             <header class=\"card-head\">\
             <p class=\"meta\"><span class=\"tag\">{short}</span><time datetime=\"{iso}\">{date}</time><span class=\"inc-no\">INC-{num:03}</span><span class=\"read-dot\" aria-hidden=\"true\"></span></p>\
             <p class=\"co\">{co}</p>\
             <h4><button class=\"open\" type=\"button\" aria-expanded=\"false\" aria-controls=\"d-{id}\">{title}<span class=\"chev\" aria-hidden=\"true\"></span></button></h4>\
             <div class=\"row\"><p class=\"stat\"><b>{stat}</b><span>{sl}</span></p>\
             <p class=\"dura\"><span class=\"lbl\">Duration</span><span class=\"dtext\">{dur}</span>{bar}</p></div>\
             </header>\
             <div class=\"details\" id=\"d-{id}\" hidden>\
             <section><h5>&gt; root cause</h5><p>{cause}</p></section>\
             <section class=\"lesson\"><h5>&gt; lesson for sysadmins</h5><p>{lesson}</p></section>\
             <footer><a class=\"src\" href=\"{url}\" target=\"_blank\" rel=\"noopener\">Source: {src} ↗</a>\
             <span class=\"acts\"><button class=\"act share\" type=\"button\">Share card</button>\
             <button class=\"act copy\" type=\"button\" data-href=\"#o-{id}\">Copy link</button>\
             <label class=\"act readbox\"><input type=\"checkbox\" class=\"read\" data-id=\"{id}\"> Read</label></span></footer>\
             </div></article></li>",
            k = r.cat.slug(),
            short = r.cat.short(),
            cl = r.cat.label(),
            num = i + 1,
            id = esc(&o.id),
            iso = r.date.stamp(),
            date = r.date.pretty(),
            co = esc(&o.company),
            title = esc(&o.title),
            stat = esc(&o.stat),
            sl = esc(&o.stat_label),
            dur = esc(&o.duration),
            cause = esc(&o.cause),
            lesson = esc(&o.lesson),
            url = esc(&o.source_url),
            src = esc(&o.source),
        );
    }
    if year != 0 {
        tl.push_str("</ol></li>\n");
    }
    out.insert("TIMELINE", tl);

    // On-call bingo board: every incident plus one free square.
    let mut cells: Vec<Option<&Row>> = rows.iter().map(Some).collect();
    cells.insert(FREE_CELL.min(cells.len()), None);
    while cells.len() % BINGO_COLS != 0 {
        cells.push(None);
    }
    let mut bingo = String::new();
    for (i, c) in cells.iter().enumerate() {
        match c {
            Some(r) => {
                let _ = write!(
                    bingo,
                    "<li><button type=\"button\" class=\"cell k-{k}\" data-id=\"{id}\" data-i=\"{i}\" aria-pressed=\"false\" title=\"{title}\"><span class=\"cell-co\">{co}</span><span class=\"cell-y\">{y}</span></button></li>",
                    k = r.cat.slug(),
                    id = esc(&r.o.id),
                    title = esc(&r.o.title),
                    co = esc(r.o.short.as_deref().unwrap_or(&r.o.company)),
                    y = r.date.y
                );
            }
            None => {
                let _ = write!(bingo, "<li><span class=\"cell free\" data-i=\"{i}\"><span class=\"cell-co\">FREE</span><span class=\"cell-y\">it's DNS</span></span></li>");
            }
        }
    }
    out.insert("BINGO", bingo);
    out.insert("BINGO_ROWS", (cells.len() / BINGO_COLS).to_string());

    // Headline numbers, all derived from the data.
    let companies: BTreeSet<&str> = rows.iter().map(|r| r.o.company.split_whitespace().next().unwrap_or("")).collect();
    let total: f64 = rows.iter().filter_map(|r| r.o.duration_hours).sum();
    let longest = timed.first();
    out.insert("N_OUTAGES", rows.len().to_string());
    out.insert("N_COMPANIES", companies.len().to_string());
    out.insert("N_TIMED", timed.len().to_string());
    out.insert("TOTAL_HOURS", (total.round() as u64).to_string());
    out.insert("FIRST_YEAR", rows.first().map_or(0, |r| r.date.y).to_string());
    out.insert("LAST_YEAR", rows.last().map_or(0, |r| r.date.y).to_string());
    out.insert("LONGEST", longest.map_or(String::new(), |r| format!("{} {}", esc(&r.o.company), r.date.y)));
    out.insert("LONGEST_TEXT", longest.map_or(String::new(), |r| hours_text(r.o.duration_hours.unwrap_or(0.0))));
    out.insert("LATEST", rows.last().map_or(String::new(), |r| format!("{} · {}", esc(&r.o.company), r.date.pretty())));

    // Status ticker: the five most recent incidents.
    let mut tick = String::new();
    for r in rows.iter().rev().take(5) {
        let _ = write!(
            tick,
            "<li><span class=\"t-time\">{}</span> <span class=\"t-sev k-{}\">{}</span> {} — {}</li>",
            r.date.stamp(),
            r.cat.slug(),
            r.cat.short(),
            esc(&r.o.company),
            esc(&r.o.title)
        );
    }
    out.insert("TICKER", tick);
    out
}

fn build() -> Result<(String, usize), String> {
    let raw = fs::read_to_string(DATA).map_err(|e| format!("can't read {DATA}: {e}"))?;
    let file: OutageFile = toml::from_str(&raw).map_err(|e| format!("{DATA} has an error:\n{e}"))?;
    let rows = validate(&file.outage).map_err(|e| format!("{DATA} needs fixing:\n  • {e}"))?;

    let mut page = fs::read_to_string(TEMPLATE).map_err(|e| format!("can't read {TEMPLATE}: {e}"))?;
    page = page.replace("{{GENERATED_NOTE}}", "Generated by the Rust builder from data/outages.toml. Do not edit by hand; run `cargo run --release`.");
    for (k, v) in render(&rows) {
        page = page.replace(&format!("{{{{{k}}}}}"), &v);
    }
    if let Some(pos) = page.find("{{") {
        let end = page[pos..].find("}}").map_or((pos + 20).min(page.len()), |e| pos + e + 2);
        return Err(format!("{TEMPLATE} has an unfilled placeholder {}", &page[pos..end]));
    }
    Ok((page, rows.len()))
}

fn main() {
    let check = env::args().any(|a| a == "--check");
    match build() {
        Ok((page, n)) => {
            if check {
                if fs::read_to_string(OUTPUT).unwrap_or_default() != page {
                    eprintln!("✗ {OUTPUT} is out of date. Run `cargo run --release` and commit the result.");
                    process::exit(1);
                }
                println!("✓ {OUTPUT} is up to date ({n} outages)");
            } else if let Err(e) = fs::write(OUTPUT, page) {
                eprintln!("✗ can't write {OUTPUT}: {e}");
                process::exit(1);
            } else {
                println!("✓ Built {OUTPUT}: {n} outages");
            }
        }
        Err(e) => {
            eprintln!("✗ {e}");
            process::exit(1);
        }
    }
}

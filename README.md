<div align="center">

# 🚨 Outage Timeline

**Famous internet and IT outages on one animated incident-room timeline: what broke, why, and what sysadmins should take from it.**

[![Live site](https://img.shields.io/badge/live-sujanchhetri.github.io%2Foutage--timeline-ff3b3b?style=for-the-badge)](https://sujanchhetri.github.io/outage-timeline/)

![Rust](https://img.shields.io/badge/Rust-builder-000?logo=rust)
![TypeScript](https://img.shields.io/badge/TypeScript-strict-3178c6?logo=typescript&logoColor=white)
![GitHub Pages](https://img.shields.io/badge/hosted%20on-GitHub%20Pages-222?logo=github)
![Check](https://github.com/sujanchhetri/outage-timeline/actions/workflows/check.yml/badge.svg)
![Visitors](https://hits.sh/sujanchhetri.github.io/outage-timeline.svg?label=visitors&color=ff3b3b)

<img src="assets/preview-desktop.png" alt="Outage Timeline on desktop" width="720">

</div>

## What's on it

- **29 incidents from 2012 to 2026**: Knight Capital's $460M glitch, the Dyn DDoS, GitLab's deleted database, the S3 typo, Facebook's BGP vanishing act, Fastly, Roblox's 73 hours, Rogers, Optus, CrowdStrike, AWS's DynamoDB DNS race, Cloudflare's 2025 and 2026 incidents, and more.
- **Root cause in plain English** for every incident, plus a **lesson for sysadmins**.
- **Root cause breakdown chart.** Tap a bar to filter the timeline.
- **Duration bars** on a log scale, so a 25-minute blip and a 14-day restore fit on one chart.
- **Category filter chips** (config change, BGP/DNS, deploy/software bug, capacity, hardware/power, security) and year jump links.
- **Expandable incident cards** with deep links (`#o-crowdstrike-2024`) that open and highlight the card.
- **A 1080×1080 share card per outage**, drawn on a canvas in the browser: download it, send it through the share sheet, or copy the link.
- **On-call bingo.** Opening a card ticks it off a 5×6 board; complete a row or column for bingo. Progress is saved in `localStorage`.
- **Incident-room motion:** radar sweep, alert pulses, a live UTC clock, a typed status ticker, counters, a scroll-filled timeline spine and animated charts. Everything respects `prefers-reduced-motion`.
- **A source on every card.** Official postmortems where they exist; regulator reports or reputable reporting where they don't.

<p align="center"><img src="assets/preview-mobile.png" alt="Mobile view" width="260"></p>

## How it's built

```
data/outages.toml      ← every incident: date, company, category, cause, lesson, source
templates/page.html    ← page layout and styles
src/main.rs            ← Rust builder: validates the data and writes index.html
ts/*.ts                ← TypeScript: filters, scroll motion, cards, bingo, share cards
assets/js/             ← compiled JavaScript (committed, served by Pages)
```

The Rust builder checks that incidents are in chronological order, ids are unique, every source is `https://`, categories are known, and headline stats fit the share card. It escapes every value and fails if any `{{PLACEHOLDER}}` is left unfilled, so nothing broken gets published.

## Add an incident

1. Add an `[[outage]]` block to `data/outages.toml` in date order:

   ```toml
   [[outage]]
   id = "example-2026"
   date = "2026-12-01"                # YYYY-MM-DD
   company = "Example Corp"
   short = "Example"                  # optional, for the bingo board
   title = "What broke, in one line"
   duration = "About 3 hours"         # as the source states it
   duration_hours = 3                 # optional; leave out if the source is unclear
   stat = "42%"                       # ≤ 10 characters
   stat_label = "of requests failed"
   category = "config"                # config · bgp-dns · software · capacity · hardware · security
   cause = "The root cause in plain English."
   lesson = "What people who run systems should take from it."
   source = "Example Corp postmortem"
   source_url = "https://..."
   ```

2. Rebuild:

   ```bash
   npm ci && npm run build      # TypeScript → assets/js
   cargo run --release          # data + template → index.html
   ```

3. Commit `data/`, `index.html` and `assets/js/`. GitHub Actions runs `cargo run --release -- --check` and confirms the compiled JavaScript is up to date.

## Run locally

The page loads ES modules, so serve it rather than opening the file:

```bash
python3 -m http.server 8000
# open http://localhost:8000
```

## Contributing

Know an outage with a good public postmortem? Open an issue or a pull request with the source link. Corrections to dates, durations or figures are very welcome.

## Credits

Built by [Sujan Chhetri](https://github.com/sujanchhetri) · [Najus Digital](https://najusdigital.com). Facts come from the linked postmortems and reports; the "lesson" lines are editorial. Not affiliated with any company listed.

Licensed under [MIT](LICENSE).

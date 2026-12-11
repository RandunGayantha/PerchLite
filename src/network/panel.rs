//! The Network tab: download and upload speed with a minute of history, the
//! card in use, and how much was used. Reads once a second while open, on
//! the UI thread (one quick call); costs nothing while closed.

use windows::Win32::System::SystemInformation::GetTickCount64;

use super::{Counters, fmt_bytes, fmt_speed, moved, read};
use crate::config::Rgba;
use crate::controls::system;
use crate::events::AppEvent;
use crate::layout::RectF;
use crate::panels::{Ctx, Panel, PanelId};
use crate::taskmgr::panel::History;
use crate::ui::hit::{Action, HitRegion};
use crate::ui::painter::{Painter, TextStyle};

const HISTORY: usize = 60;
const GAP: f32 = 6.0;
const RADIUS: f32 = 12.0;
const TILE_ALPHA: u8 = 0x12;
const SPEED_H: f32 = 112.0;
/// A graph's top never goes below 1 Mbps, so a quiet line stays low.
const FLOOR_BITS: f32 = 1_000_000.0;
/// Readings closer than this would make a jumpy speed.
const MIN_STEP_MS: u64 = 700;
const C_DOWN: Rgba = Rgba(0x4D, 0xA6, 0xFF, 0xFF);
const C_UP: Rgba = Rgba(0x5C, 0xE0, 0x8A, 0xFF);
const GLYPH_DOWN: char = '\u{E896}';
const GLYPH_UP: char = '\u{E898}';
const GLYPH_WIFI: char = '\u{E701}';
const GLYPH_WIRED: char = '\u{E839}';
const GLYPH_OPEN: char = '\u{E8A7}';
/// Windows' own page: data used per app over 30 days.
const USAGE_PAGE: &str = "ms-settings:datausage";

pub struct NetworkPanel {
    /// The last reading and when it was taken (ms since start-up).
    last: Counters,
    at: u64,
    /// Bits per second between the last two readings; None until there are two
    /// close enough together.
    speed: Option<(u64, u64)>,
    /// Bytes moved since PixelPerch started.
    session: (u64, u64),
    down: History,
    up: History,
}

fn now_ms() -> u64 {
    unsafe { GetTickCount64() }
}

impl NetworkPanel {
    /// Takes the first reading, so "this session" starts when the app does.
    pub fn new() -> Self {
        Self { last: read(), at: now_ms(), speed: None, session: (0, 0), down: History::default(), up: History::default() }
    }

    /// Adds a reading taken at `at`. A long gap (the tab was closed) counts
    /// towards the totals but says nothing about the speed now.
    fn take(&mut self, now: Counters, at: u64) {
        let (d, u) = (moved(self.last.down, now.down), moved(self.last.up, now.up));
        self.session.0 += d;
        self.session.1 += u;
        let ms = at.saturating_sub(self.at);
        if (1..=3000).contains(&ms) {
            let (db, ub) = (d * 8 * 1000 / ms, u * 8 * 1000 / ms);
            self.speed = Some((db, ub));
            self.down.push(db as f32);
            self.up.push(ub as f32);
        } else {
            self.speed = None;
        }
        self.last = now;
        self.at = at;
    }

    fn sample(&mut self) {
        let t = now_ms();
        if t.saturating_sub(self.at) >= MIN_STEP_MS {
            self.take(read(), t);
        }
    }

    fn speed_tile(&self, p: &mut Painter, r: RectF, label: &str, glyph: char, bits: Option<u64>, hist: &History, c: Rgba) {
        let theme = p.theme.clone();
        p.round_rect(r, RADIUS, Rgba(theme.text.0, theme.text.1, theme.text.2, TILE_ALPHA));
        let x = r.x + 12.0;
        p.icon(glyph, RectF { x, y: r.y + 10.0, w: 14.0, h: 16.0 }, 12.0, c);
        let head = TextStyle { size: 10.0, weight: 600, color: theme.subtext, ..TextStyle::default() };
        p.text(label, RectF { x: x + 18.0, y: r.y + 10.0, w: r.w - 42.0, h: 16.0 }, &head);
        let value = TextStyle { size: 22.0, weight: 600, color: theme.text, mono: true, ..TextStyle::default() };
        let text = bits.map_or_else(|| "…".to_string(), fmt_speed);
        p.text(&text, RectF { x, y: r.y + 28.0, w: r.w - 24.0, h: 30.0 }, &value);
        let chart = RectF { x: r.x + 8.0, y: r.y + 62.0, w: r.w - 16.0, h: r.h - 68.0 };
        p.area_chart(&hist.points(FLOOR_BITS), HISTORY, chart, c);
    }
}

impl Default for NetworkPanel {
    fn default() -> Self {
        Self::new()
    }
}

/// A small tile: a label and two lines.
fn info_tile(p: &mut Painter, r: RectF, label: &str, first: &str, second: &str) {
    let theme = p.theme.clone();
    p.round_rect(r, RADIUS, Rgba(theme.text.0, theme.text.1, theme.text.2, TILE_ALPHA));
    let x = r.x + 10.0;
    let w = r.w - 20.0;
    let head = TextStyle { size: 10.0, weight: 600, color: theme.subtext, ..TextStyle::default() };
    let main = TextStyle { size: 13.0, weight: 600, color: theme.text, ..TextStyle::default() };
    let sub = TextStyle { size: 11.0, color: theme.subtext, ..TextStyle::default() };
    let top = r.y + (r.h - 56.0) / 2.0;
    p.text(label, RectF { x, y: top, w, h: 16.0 }, &head);
    p.text(first, RectF { x, y: top + 18.0, w, h: 20.0 }, &main);
    p.text(second, RectF { x, y: top + 38.0, w, h: 18.0 }, &sub);
}

/// The four small tiles under the speeds, side by side.
fn info_tiles(area: RectF) -> [RectF; 4] {
    let y = area.y + SPEED_H + GAP;
    let h = (area.y + area.h - y).max(0.0);
    let w = (area.w - GAP * 3.0) / 4.0;
    std::array::from_fn(|i| RectF { x: area.x + i as f32 * (w + GAP), y, w, h })
}

fn both(down: u64, up: u64) -> (String, String) {
    (format!("↓ {}", fmt_bytes(down)), format!("↑ {}", fmt_bytes(up)))
}

impl Panel for NetworkPanel {
    fn id(&self) -> PanelId {
        PanelId::Network
    }

    fn on_open(&mut self, _ctx: &mut Ctx) {
        // Counts what moved while closed, and starts the speed afresh.
        self.take(read(), now_ms());
        self.down = History::default();
        self.up = History::default();
    }

    fn on_close(&mut self, _ctx: &mut Ctx) {}

    fn draw(&mut self, p: &mut Painter, area: RectF, hits: &mut Vec<HitRegion>) {
        self.sample();
        let half = (area.w - GAP) / 2.0;
        let (db, ub) = match self.speed {
            Some((d, u)) => (Some(d), Some(u)),
            None => (None, None),
        };
        self.speed_tile(p, RectF { x: area.x, y: area.y, w: half, h: SPEED_H }, "DOWNLOAD", GLYPH_DOWN, db, &self.down, C_DOWN);
        self.speed_tile(p, RectF { x: area.x + half + GAP, y: area.y, w: half, h: SPEED_H }, "UPLOAD", GLYPH_UP, ub, &self.up, C_UP);

        let [conn, session, boot, usage] = info_tiles(area);
        match &self.last.link {
            Some(l) => {
                let speed = if l.speed > 0 { format!("Link {}", fmt_speed(l.speed)) } else { "Connected".into() };
                let theme = p.theme.clone();
                info_tile(p, conn, "CONNECTION", &format!("   {}", l.name), &speed);
                let top = conn.y + (conn.h - 56.0) / 2.0;
                let glyph = if l.wifi { GLYPH_WIFI } else { GLYPH_WIRED };
                p.icon(glyph, RectF { x: conn.x + 9.0, y: top + 20.0, w: 14.0, h: 16.0 }, 11.0, theme.text);
            }
            None => info_tile(p, conn, "CONNECTION", "Offline", "No network"),
        }
        let (d, u) = both(self.session.0, self.session.1);
        info_tile(p, session, "THIS SESSION", &d, &u);
        let (d, u) = both(self.last.down, self.last.up);
        info_tile(p, boot, "SINCE START-UP", &d, &u);
        info_tile(p, usage, "USAGE BY APP", "Last 30 days", "In Windows' Settings");
        let theme = p.theme.clone();
        p.icon(GLYPH_OPEN, RectF { x: usage.x + usage.w - 24.0, y: usage.y + 8.0, w: 16.0, h: 16.0 }, 10.0, theme.subtext);
        hits.push(HitRegion { rect: usage, action: Action::NetUsage, drag: false });
    }

    fn on_action(&mut self, a: &Action, ctx: &mut Ctx) -> bool {
        if *a == Action::NetUsage {
            system::open(USAGE_PAGE);
            ctx.tx.send(AppEvent::CloseIsland);
        }
        false
    }

    fn on_event(&mut self, _e: &AppEvent, _ctx: &mut Ctx) -> bool {
        false
    }

    fn tick_ms(&self) -> Option<u32> {
        Some(1000)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::network::Link;

    fn reading(down: u64, up: u64) -> Counters {
        Counters { down, up, link: Some(Link { name: "Wi-Fi".into(), wifi: true, speed: 433_000_000 }) }
    }

    fn panel() -> NetworkPanel {
        NetworkPanel { last: reading(0, 0), at: 0, speed: None, session: (0, 0), down: History::default(), up: History::default() }
    }

    #[test]
    fn speed_is_bits_per_second_between_two_readings() {
        let mut n = panel();
        n.take(reading(1_250_000, 125_000), 1000);
        assert_eq!(n.speed, Some((10_000_000, 1_000_000)));
        assert_eq!(n.session, (1_250_000, 125_000));
    }

    #[test]
    fn a_long_gap_counts_towards_the_totals_but_gives_no_speed() {
        let mut n = panel();
        n.take(reading(5_000_000, 1_000), 60_000);
        assert_eq!(n.speed, None);
        assert_eq!(n.session, (5_000_000, 1_000));
    }

    #[test]
    fn the_small_tiles_fill_the_row_under_the_speeds() {
        let area = RectF { x: 0.0, y: 0.0, w: 520.0, h: 202.0 };
        let t = info_tiles(area);
        assert!((t[3].x + t[3].w - area.w).abs() < 0.01);
        assert!(t[0].h >= 56.0, "room for three lines: {}", t[0].h);
    }

    #[test]
    fn the_tab_draws_and_offers_windows_usage_page() {
        let area = RectF { x: 0.0, y: 0.0, w: 520.0, h: 202.0 };
        let mut hits = Vec::new();
        let mut n = panel();
        n.take(reading(2_000_000, 300_000), 1000);
        crate::ui::painter::shot::take("network", 520, 202, |p| {
            n.at = now_ms();
            n.draw(p, area, &mut hits);
        });
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].action, Action::NetUsage);
    }

    #[test]
    #[ignore = "a picture for the README"]
    fn picture_network() {
        let mut n = panel();
        let (mut down, mut up) = (0u64, 0u64);
        for (i, (d, u)) in [(1u64, 1u64), (4, 1), (9, 2), (6, 1), (12, 3), (8, 2)].iter().enumerate() {
            down += d * 1_500_000;
            up += u * 200_000;
            n.take(reading(down, up), (i as u64 + 1) * 1000);
        }
        n.at = now_ms();
        crate::ui::painter::shot::tab(PanelId::Network, |p, area, hits| n.draw(p, area, hits));
    }
}

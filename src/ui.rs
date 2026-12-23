//! Everything drawn: title, garage, challenges, parts library, help, the
//! wiring bench and the arena.

use crate::chassis::Ground;
use crate::app::{App, Mode, Popup, RunResult, SPEEDS, Screen, TITLE_MENU};
use crate::campaign;
use crate::challenge::{self, Goal};
use crate::design::{BENCH_H, BENCH_W, Part};
use crate::geom;
use crate::hull;
use crate::parts::{self, BOX_H, BOX_W, Category, Kind};
use crate::route;
use crate::sim::Sim;
use ratatui::Frame;
use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Clear, Paragraph, Wrap};

const ICE: Color = Color::Rgb(110, 170, 210);
const TEXT: Color = Color::Rgb(205, 222, 235);
const DIM: Color = Color::Rgb(95, 115, 135);
const FAINT: Color = Color::Rgb(45, 58, 72);
const AMBER: Color = Color::Rgb(255, 190, 80);
const GOOD: Color = Color::Rgb(120, 230, 150);
const BAD: Color = Color::Rgb(255, 110, 100);
const WALL: Color = Color::Rgb(38, 58, 86);
const WALL_EDGE: Color = Color::Rgb(70, 100, 140);
/// The ice ridges that wall in a course outside.
const RIDGE: Color = Color::Rgb(66, 82, 100);
/// Plain ice outside: a color of its own, since a terminal's background
/// can be close to the snow's.
const OPEN_ICE: Color = Color::Rgb(13, 17, 27);
const GLAZE: Color = Color::Rgb(8, 36, 56);
const RIDGE_EDGE: Color = Color::Rgb(150, 175, 195);
const SLUSH: Color = Color::Rgb(12, 22, 36);
const ME: Color = Color::Rgb(120, 230, 255);
const THEM: Color = Color::Rgb(255, 140, 90);
const WIRE_IDLE: Color = Color::Rgb(140, 155, 175);
const WIRE_OFF: Color = Color::Rgb(60, 78, 98);
const WIRE_ON: Color = Color::Rgb(90, 235, 255);
const WIRE_NEG: Color = Color::Rgb(255, 175, 70);

fn cat_color(c: Category) -> Color {
    match c {
        Category::Sensor => Color::Rgb(90, 205, 215),
        Category::Logic => Color::Rgb(185, 160, 255),
        Category::Drive => Color::Rgb(255, 160, 85),
        Category::Weapon => Color::Rgb(255, 120, 150),
    }
}

fn signal_color(v: f64) -> Color {
    if v > 0.0 {
        WIRE_ON
    } else if v < 0.0 {
        WIRE_NEG
    } else {
        WIRE_OFF
    }
}

fn stars(n: u8) -> String {
    (0..3).map(|i| if i < n { '★' } else { '☆' }).collect()
}

/// Puts a string into the buffer, clipped to `area`.
fn put(buf: &mut Buffer, area: Rect, x: i32, y: i32, s: &str, style: Style) {
    if y < area.y as i32 || y >= (area.y + area.height) as i32 {
        return;
    }
    for (i, ch) in s.chars().enumerate() {
        let cx = x + i as i32;
        if cx >= area.x as i32 && cx < (area.x + area.width) as i32 {
            buf[(cx as u16, y as u16)].set_char(ch).set_style(style);
        }
    }
}

pub fn draw(f: &mut Frame, app: &mut App) {
    let area = f.area();
    f.buffer_mut().set_style(area, Style::default().fg(TEXT));
    if area.width < 60 || area.height < 20 {
        let p = Paragraph::new(format!("Icewire needs a terminal of at least 60x20 (this one is {}x{}).", area.width, area.height)).wrap(Wrap { trim: true });
        f.render_widget(p, area);
        return;
    }
    // while the lesson plays, the game draws above its caption
    let (area, caption) = if app.lesson.is_some() {
        let h = if area.height >= 32 { 9 } else { 8 };
        let [top, cap] = Layout::vertical([Constraint::Min(10), Constraint::Length(h)]).areas(area);
        (top, Some(cap))
    } else {
        (area, None)
    };
    match app.screen {
        Screen::Title => title(f, app, area),
        Screen::League => league(f, app, area),
        Screen::Story => story(f, app, area),
        Screen::Garage => garage(f, app, area),
        Screen::Challenges => challenges(f, app, area),
        Screen::Library => library(f, app, area),
        Screen::Help => help(f, app, area),
        Screen::Bench => {
            app.hull.area = Rect::default();
            if app.running() && app.arena_view {
                arena(f, app, area);
            } else if app.hull.focus {
                hull_screen(f, app, area);
            } else if app.design.bot.is_some() {
                bot_view(f, app, area);
            } else if app.design.lua.is_some() {
                lua_view(f, app, area);
            } else {
                bench(f, app, area);
            }
            if let Some(r) = app.result.clone() {
                result_card(f, app, &r, area);
            }
        }
    }
    if let Some(p) = app.popup.clone() {
        popup(f, app, &p, area);
    }
    if let Some(cap) = caption {
        lesson_caption(f, app, cap);
    }
}

/// The lesson's caption: which step, what is happening and why, the keys
/// just pressed, and how to pause, step and leave.
fn lesson_caption(f: &mut Frame, app: &App, area: Rect) {
    let Some(l) = &app.lesson else { return };
    let beat = &crate::lesson::BEATS[l.beat.min(crate::lesson::BEATS.len() - 1)];
    let n = crate::lesson::BEATS.len();
    let finished = l.done;
    let mut title = vec![
        Span::styled(" Watch and learn ", Style::default().fg(Color::Black).bg(ICE).add_modifier(Modifier::BOLD)),
        Span::styled(format!(" {}/{n} ", l.beat + 1), Style::default().fg(DIM)),
        Span::styled(format!("{} ", beat.title), Style::default().fg(AMBER).add_modifier(Modifier::BOLD)),
    ];
    if l.paused {
        title.push(Span::styled(" paused ", Style::default().fg(Color::Black).bg(AMBER)));
    }
    let block = Block::default().borders(Borders::ALL).border_type(BorderType::Rounded).border_style(Style::default().fg(ICE)).title(Line::from(title));
    let inner = block.inner(area);
    f.render_widget(Clear, area);
    f.render_widget(block, area);
    let [text, keys, foot] = Layout::vertical([Constraint::Min(1), Constraint::Length(1), Constraint::Length(1)]).areas(inner);
    f.render_widget(Paragraph::new(beat.say).style(Style::default().fg(TEXT)).wrap(Wrap { trim: true }), text);
    // the keys of this step, newest last, cut from the left to fit
    let shown = crate::lesson::keys_shown(&l.keys);
    let room = keys.width.saturating_sub(7) as usize;
    let chars: Vec<char> = shown.chars().collect();
    let shown: String = if chars.len() > room { format!("\u{2026}{}", chars[chars.len() - room + 1..].iter().collect::<String>()) } else { shown };
    let mut ks = vec![Span::styled(" keys ", Style::default().fg(DIM))];
    if !shown.is_empty() {
        ks.push(Span::styled(shown, Style::default().fg(WIRE_ON).add_modifier(Modifier::BOLD)));
    }
    f.render_widget(Paragraph::new(Line::from(ks)), keys);
    let help: &[(&str, &str)] = if finished {
        &[("Enter", "keep First Light"), ("Esc", "back to the title"), ("\u{2190}", "a step back")]
    } else {
        &[("Space", "pause"), ("\u{2192}", "next step"), ("\u{2190}", "a step back"), ("Esc", "leave")]
    };
    let mut spans = Vec::new();
    for (k, what) in help {
        spans.push(Span::styled(format!(" {k}"), Style::default().fg(AMBER)));
        spans.push(Span::styled(format!(" {what} "), Style::default().fg(DIM)));
    }
    f.render_widget(Paragraph::new(Line::from(spans)), foot);
}

// ------------------------------------------------------------- Braille

/// A Braille dot canvas over an area of cells.
struct Dots {
    area: Rect,
    cells: Vec<(u8, Color)>,
}

impl Dots {
    fn new(area: Rect) -> Dots {
        Dots { area, cells: vec![(0, Color::Reset); area.width as usize * area.height as usize] }
    }

    fn set(&mut self, x: i32, y: i32, c: Color) {
        if x < 0 || y < 0 {
            return;
        }
        let (cx, cy) = (x / 2, y / 4);
        if cx >= self.area.width as i32 || cy >= self.area.height as i32 {
            return;
        }
        const BITS: [[u8; 4]; 2] = [[0x01, 0x02, 0x04, 0x40], [0x08, 0x10, 0x20, 0x80]];
        let cell = &mut self.cells[(cy * self.area.width as i32 + cx) as usize];
        cell.0 |= BITS[(x % 2) as usize][(y % 4) as usize];
        cell.1 = c;
    }

    fn line(&mut self, x0: f64, y0: f64, x1: f64, y1: f64, c: Color, every: usize) {
        let n = ((x1 - x0).abs().max((y1 - y0).abs()).ceil() as usize).max(1);
        for i in (0..=n).step_by(every.max(1)) {
            let t = i as f64 / n as f64;
            self.set((x0 + (x1 - x0) * t).round() as i32, (y0 + (y1 - y0) * t).round() as i32, c);
        }
    }

    fn render(&self, buf: &mut Buffer) {
        for (i, (bits, c)) in self.cells.iter().enumerate() {
            if *bits == 0 {
                continue;
            }
            let x = self.area.x + (i % self.area.width as usize) as u16;
            let y = self.area.y + (i / self.area.width as usize) as u16;
            let ch = char::from_u32(0x2800 + *bits as u32).unwrap_or(' ');
            buf[(x, y)].set_char(ch).set_fg(*c);
        }
    }
}

// --------------------------------------------------------------- title

const LOGO: [&str; 5] = [
    "█ ▄▀▀▀ █▀▀▀ █   █ █ █▀▀▄ █▀▀▀",
    "█ █    █▄▄  █ ▄ █ █ █▄▄▀ █▄▄ ",
    "█ █    █    █ █ █ █ █  █ █   ",
    "█ ▀▄▄▄ █▄▄▄ ▀▄▀▄▀ █ █  █ █▄▄▄",
    "",
];

fn jupiter(buf: &mut Buffer, area: Rect) {
    // a gas giant low over the ice, banded, with its storm
    let mut d = Dots::new(area);
    let (w, h) = (area.width as i32 * 2, area.height as i32 * 4);
    let horizon = (h as f64 * 0.82) as i32;
    let r = (h as f64 * 0.42).min(w as f64 * 0.2);
    let (cx, cy) = (w as f64 * 0.75, horizon as f64 - r * 0.55);
    let bands = [Color::Rgb(225, 195, 150), Color::Rgb(185, 130, 90), Color::Rgb(235, 215, 180), Color::Rgb(165, 115, 80), Color::Rgb(215, 180, 135)];
    for y in 0..horizon {
        for x in 0..w {
            let (dx, dy) = (x as f64 - cx, (y as f64 - cy) * 1.0);
            if dx * dx + dy * dy <= r * r {
                let shade = (dx * 0.6 + dy) / r; // lit from the upper left
                let band = (((y as f64 - cy) / r * 7.0 + 7.0) as usize) % bands.len();
                let spot = ((x as f64 - (cx + r * 0.3)) / 6.0).powi(2) + ((y as f64 - (cy - r * 0.35)) / 3.0).powi(2) < 1.0;
                let c = if spot { Color::Rgb(200, 90, 60) } else { bands[band] };
                // stipple the dark side
                if shade < 0.35 || (shade < 0.8 && (x + y) % 2 == 0) || (x % 2 == 0 && y % 4 == 0) {
                    d.set(x, y, c);
                }
            }
        }
    }
    // stars, fixed
    let mut seed: u32 = 2026;
    for _ in 0..60 {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
        let x = w / 2 + (seed >> 8) as i32 % (w / 2);
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
        let y = (seed >> 8) as i32 % horizon;
        let (dx, dy) = (x as f64 - cx, y as f64 - cy);
        if dx * dx + dy * dy > (r + 2.0) * (r + 2.0) {
            d.set(x, y, DIM);
        }
    }
    // the ice: a horizon and a few cracks
    for x in 0..w {
        d.set(x, horizon, ICE);
        if x % 7 == 0 {
            d.set(x, horizon + 4 + (x / 7 % 3), FAINT);
        }
    }
    d.render(buf);
}

fn title(f: &mut Frame, app: &App, area: Rect) {
    jupiter(f.buffer_mut(), area);
    let buf = f.buffer_mut();
    let x = area.x as i32 + 4;
    let y0 = area.y as i32 + 2;
    for (i, l) in LOGO.iter().enumerate() {
        put(buf, area, x, y0 + i as i32, l, Style::default().fg(ICE).add_modifier(Modifier::BOLD));
    }
    put(buf, area, x, y0 + 5, "Robot rovers, wired by hand, on the ice of Europa", Style::default().fg(DIM));
    let my = y0 + 7;
    let gap = if area.height >= 30 { 2 } else { 1 };
    for (i, item) in TITLE_MENU.iter().enumerate() {
        let sel = i == app.sel;
        let style = if sel { Style::default().fg(Color::Black).bg(AMBER) } else { Style::default().fg(TEXT) };
        put(buf, area, x, my + i as i32 * gap, &format!(" {}{item} ", if sel { "▸ " } else { "  " }), style);
    }
    let ch = &challenge::ALL[app.ch];
    let note = format!("Rover: {}   Challenge: {}", app.design.name, ch.name);
    put(buf, area, x, area.y as i32 + area.height as i32 - 2, &note, Style::default().fg(DIM));
    put(buf, area, x, area.y as i32 + area.height as i32 - 1, "↑↓ choose   Enter go   Q quit", Style::default().fg(FAINT));
}

// ------------------------------------------------------------- league

fn league(f: &mut Frame, app: &App, area: Rect) {
    let [main, foot] = Layout::vertical([Constraint::Min(5), Constraint::Length(1)]).areas(area);
    let [list, side] = Layout::horizontal([Constraint::Length(38), Constraint::Min(20)]).areas(main);
    let mut lines = Vec::new();
    for (i, c) in campaign::CHAPTERS.iter().enumerate() {
        if let Some((_, title)) = campaign::SEASONS.iter().find(|s| s.0 == i) {
            if i > 0 {
                lines.push(Line::from(""));
            }
            lines.push(Line::from(Span::styled(*title, Style::default().fg(DIM))));
        }
        let sel = i == app.league_sel;
        let (mark, fg) = if i < app.won {
            ("✓", GOOD)
        } else if i == app.won {
            ("▸", AMBER)
        } else {
            ("·", FAINT)
        };
        let style = if sel { Style::default().bg(Color::Rgb(40, 60, 85)).add_modifier(Modifier::BOLD) } else { Style::default() };
        let st = challenge::by_id(c.challenge).and_then(|k| app.records.get(challenge::ALL[k].id)).map(|b| stars(b.1)).unwrap_or_default();
        let name = if i <= app.won { c.title } else { "?" };
        lines.push(Line::from(vec![Span::styled(format!(" {mark} "), style.fg(fg)), Span::styled(format!("Night {:>2}  {:<18}", i + 1, name), style.fg(if i <= app.won { TEXT } else { FAINT })), Span::styled(st, style.fg(AMBER))]));
    }
    if app.won >= campaign::CHAPTERS.len() {
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(" Both seasons won. Same time tomorrow.", Style::default().fg(GOOD))));
    }
    f.render_widget(Paragraph::new(lines).block(frame_block("The league")), list);
    let i = app.league_sel;
    let c = &campaign::CHAPTERS[i];
    let mut info = Vec::new();
    if i <= app.won {
        let ch = challenge::by_id(c.challenge).map(|k| &challenge::ALL[k]);
        info.push(Line::from(Span::styled(format!("Night {}: {}", i + 1, c.title), Style::default().fg(ICE).add_modifier(Modifier::BOLD))));
        if let Some(ch) = ch {
            info.push(Line::from(Span::styled(format!("{}: {}", ch.name, ch.tagline), Style::default().fg(AMBER))));
            info.push(Line::from(""));
            info.push(Line::from(ch.brief));
        }
    } else {
        info.push(Line::from(Span::styled("Still ahead", Style::default().fg(DIM))));
        info.push(Line::from(""));
        info.push(Line::from("Win the nights before this one and Ines will tell you where to be."));
    }
    f.render_widget(Paragraph::new(info).wrap(Wrap { trim: true }).block(frame_block("Tonight")), side);
    keys_line(f, foot, &[("↑↓", "choose"), ("Enter", "play the night"), ("Esc", "back")], app.msg.as_ref().map(|m| m.0.as_str()));
}

fn story(f: &mut Frame, app: &App, area: Rect) {
    let Some(i) = app.chapter else { return };
    let c = &campaign::CHAPTERS[i];
    let [main, foot] = Layout::vertical([Constraint::Min(5), Constraint::Length(1)]).areas(area);
    let art_w = if main.width >= 96 { main.width / 3 } else { 0 };
    let [text, art] = Layout::horizontal([Constraint::Min(40), Constraint::Length(art_w)]).areas(main);
    if art_w > 0 {
        jupiter(f.buffer_mut(), art);
    }
    let title = if app.story_after { format!("Night {}: {}, after", i + 1, c.title) } else { format!("Night {}: {}", i + 1, c.title) };
    let body = if app.story_after { c.after } else { c.before };
    let inner = text.inner(ratatui::layout::Margin::new(2, 1));
    f.render_widget(frame_block(&title), text);
    f.render_widget(Paragraph::new(body).style(Style::default().fg(TEXT)).wrap(Wrap { trim: false }), inner);
    let keys: &[(&str, &str)] = if app.story_after { &[("Enter", "back to the league")] } else { &[("Enter", "to the bench"), ("Esc", "not tonight")] };
    keys_line(f, foot, keys, None);
}

// -------------------------------------------------------------- frames

fn frame_block(title: &str) -> Block<'_> {
    Block::default().borders(Borders::ALL).border_type(BorderType::Rounded).border_style(Style::default().fg(WALL_EDGE)).title(Span::styled(format!(" {title} "), Style::default().fg(ICE).add_modifier(Modifier::BOLD)))
}

fn keys_line(f: &mut Frame, area: Rect, keys: &[(&str, &str)], msg: Option<&str>) {
    let line = if let Some(m) = msg {
        Line::from(Span::styled(format!(" {m}"), Style::default().fg(AMBER)))
    } else {
        let mut spans = Vec::new();
        for (k, what) in keys {
            spans.push(Span::styled(format!(" {k}"), Style::default().fg(AMBER)));
            spans.push(Span::styled(format!(" {what} "), Style::default().fg(DIM)));
        }
        Line::from(spans)
    };
    f.render_widget(Paragraph::new(line), area);
}

fn garage(f: &mut Frame, app: &App, area: Rect) {
    let [main, foot] = Layout::vertical([Constraint::Min(5), Constraint::Length(1)]).areas(area);
    let [list, side] = Layout::horizontal([Constraint::Length(34), Constraint::Min(20)]).areas(main);
    let mut lines = Vec::new();
    for (i, g) in app.garage.iter().enumerate() {
        let sel = i == app.sel;
        let (name, style) = match &g.design {
            Ok(d) => (d.name.clone(), Style::default().fg(TEXT)),
            Err(_) => (format!("{}.rover (unreadable)", g.stem), Style::default().fg(BAD)),
        };
        let mark = if Some(&g.stem) == app.stem.as_ref() { "•" } else { " " };
        let style = if sel { style.bg(Color::Rgb(40, 60, 85)).add_modifier(Modifier::BOLD) } else { style };
        lines.push(Line::from(Span::styled(format!(" {mark} {name:<28}"), style)));
    }
    if lines.is_empty() {
        lines.push(Line::from(Span::styled(" The garage is empty. N builds a new rover.", Style::default().fg(DIM))));
    }
    f.render_widget(Paragraph::new(lines).block(frame_block("Garage")), list);
    let mut info = Vec::new();
    if let Some(g) = app.garage.get(app.sel) {
        match &g.design {
            Ok(d) if d.bot.is_some() => {
                let b = d.bot.as_ref().expect("bot");
                info.push(Line::from(Span::styled(d.name.clone(), Style::default().fg(ICE).add_modifier(Modifier::BOLD))));
                info.push(Line::from("A bot: a program of your own, on the line protocol"));
                info.push(Line::from(""));
                info.push(Line::from(vec![Span::styled("runs  ", Style::default().fg(DIM)), Span::raw(b.command.clone())]));
                info.push(Line::from(""));
                info.push(Line::from(Span::styled(format!("File: rovers/{}.bot in the state folder.", g.stem), Style::default().fg(DIM))));
            }
            Ok(d) if d.lua.is_some() => {
                let script = d.lua.as_deref().unwrap_or("");
                info.push(Line::from(Span::styled(d.name.clone(), Style::default().fg(ICE).add_modifier(Modifier::BOLD))));
                info.push(Line::from(format!("A rover in Lua, {} lines", script.lines().count())));
                info.push(Line::from(""));
                for l in script.lines().skip(1).filter(|l| l.starts_with("--")).take(6) {
                    info.push(Line::from(Span::styled(l.trim_start_matches("--").trim().to_string(), Style::default().fg(DIM))));
                }
                info.push(Line::from(""));
                info.push(Line::from(Span::styled(format!("File: rovers/{}.lua in the state folder; e on the bench opens it in your editor.", g.stem), Style::default().fg(DIM))));
            }
            Ok(d) => {
                info.push(Line::from(Span::styled(d.name.clone(), Style::default().fg(ICE).add_modifier(Modifier::BOLD))));
                info.push(Line::from(format!("{} sensors, {} logic parts, {} wires", d.count(Category::Sensor), d.count(Category::Logic), d.wires.len())));
                info.push(Line::from(""));
                for c in [Category::Sensor, Category::Logic, Category::Drive] {
                    let mut names: Vec<String> = d.parts.iter().filter(|p| p.kind.category() == c).map(|p| p.kind.name().to_string()).collect();
                    names.sort();
                    if !names.is_empty() {
                        info.push(Line::from(vec![Span::styled(format!("{:<8}", c.name()), Style::default().fg(cat_color(c))), Span::raw(names.join(", "))]));
                    }
                }
                info.push(Line::from(""));
                info.push(Line::from(Span::styled(format!("File: rovers/{}.rover in the state folder; plain text, edit it freely.", g.stem), Style::default().fg(DIM))));
            }
            Err(e) => {
                info.push(Line::from(Span::styled(format!("rovers/{}.rover does not read as a rover:", g.stem), Style::default().fg(BAD))));
                info.push(Line::from(e.clone()));
            }
        }
    }
    // the rover itself: its plate when there is room, else small and
    // turning, as in the arena
    let block = frame_block("Rover");
    let inner = block.inner(side);
    f.render_widget(block, side);
    let need = info.len() as u16 + 1;
    let plate_room = inner.height >= need + hull::PLATE_H as u16 && inner.width >= hull::PLATE_W as u16;
    let pic_h = if plate_room { hull::PLATE_H as u16 } else { inner.height.saturating_sub(need).min(12) };
    let [text, pic] = Layout::vertical([Constraint::Min(1), Constraint::Length(pic_h)]).areas(inner);
    f.render_widget(Paragraph::new(info).wrap(Wrap { trim: true }), text);
    if let Some(Ok(d)) = app.garage.get(app.sel).map(|g| &g.design) {
        let look = d.look();
        if plate_room {
            draw_plate(f.buffer_mut(), &look, pic);
        } else if pic.height >= 5 && pic.width >= 14 {
            let zoom = if pic.height >= 10 && pic.width >= 26 { 4 } else { 2 };
            let sc = Scale::new(zoom);
            let sketch = hull::Sketch::of(&look);
            let mut r = crate::sim::Rover::new(pic.width as f64 / 2.0 / sc.tw as f64, pic.height as f64 / 2.0 / sc.th as f64, 0.0);
            r.h = (app.frame as f64 * 0.015).rem_euclid(geom::TAU);
            draw_rover(f.buffer_mut(), pic, sc, (0, 0), RoverLook { sketch: &sketch, design: d, brain: None, team: 0, tick: 0 }, &r);
        }
    }
    keys_line(f, foot, &[("Enter", "to the bench"), ("N", "new"), ("L", "new in Lua"), ("B", "new bot"), ("C", "copy"), ("D", "delete"), ("Esc", "back")], app.msg.as_ref().map(|m| m.0.as_str()));
}

fn challenges(f: &mut Frame, app: &App, area: Rect) {
    let [main, foot] = Layout::vertical([Constraint::Min(5), Constraint::Length(1)]).areas(area);
    let [list, side] = Layout::horizontal([Constraint::Length(40), Constraint::Min(20)]).areas(main);
    let mut lines = Vec::new();
    for (i, c) in challenge::ALL.iter().enumerate() {
        let sel = i == app.sel;
        let best = app.records.get(c.id);
        let st = stars(best.map(|b| b.1).unwrap_or(0));
        let style = if sel { Style::default().bg(Color::Rgb(40, 60, 85)).add_modifier(Modifier::BOLD) } else { Style::default() };
        lines.push(Line::from(vec![Span::styled(format!(" {:<24}", c.name), style.fg(TEXT)), Span::styled(st, style.fg(AMBER))]));
        lines.push(Line::from(Span::styled(format!("   {}", c.tagline), Style::default().fg(DIM))));
        lines.push(Line::from(""));
    }
    let scroll = scroll_to(app.sel * 3, 3, lines.len(), list.height);
    f.render_widget(Paragraph::new(lines).block(frame_block("The night league")).scroll((scroll, 0)), list);
    let c = &challenge::ALL[app.sel];
    let mut info = vec![Line::from(Span::styled(c.name, Style::default().fg(ICE).add_modifier(Modifier::BOLD))), Line::from(""), Line::from(c.brief), Line::from("")];
    info.push(Line::from(vec![Span::styled("Beacon   ", Style::default().fg(DIM)), Span::raw(c.beacon)]));
    info.push(Line::from(vec![Span::styled("Clock    ", Style::default().fg(DIM)), Span::raw(format!("{} s", c.limit))]));
    info.push(Line::from(vec![Span::styled("Stars    ", Style::default().fg(DIM)), Span::raw({
        let [two, three] = c.par_text();
        format!("★ {}   ★★ {two}   ★★★ {three}", if c.opponent.is_some() { "win" } else { "finish" })
    })]));
    match app.records.get(c.id) {
        Some((s, n, who)) => info.push(Line::from(vec![Span::styled("Best     ", Style::default().fg(DIM)), Span::styled(format!("{} in {s:.2} s by {who}", stars(n)), Style::default().fg(AMBER))])),
        None => info.push(Line::from(vec![Span::styled("Best     ", Style::default().fg(DIM)), Span::raw("nobody yet")])),
    }
    f.render_widget(Paragraph::new(info).wrap(Wrap { trim: true }).block(frame_block("Challenge")), side);
    keys_line(f, foot, &[("Enter", "pick and go to the bench"), ("R", "run it now"), ("Esc", "back")], None);
}

/// How far to scroll a framed list so the picked entry (its first line and
/// how many lines it has) shows, near the middle when there is room.
fn scroll_to(first: usize, tall: usize, lines: usize, height: u16) -> u16 {
    let room = height.saturating_sub(2) as usize;
    (first + tall / 2).saturating_sub(room / 2).min(lines.saturating_sub(room)) as u16
}

fn library(f: &mut Frame, app: &App, area: Rect) {
    let [main, foot] = Layout::vertical([Constraint::Min(5), Constraint::Length(1)]).areas(area);
    let [list, side] = Layout::horizontal([Constraint::Length(26), Constraint::Min(20)]).areas(main);
    let mut lines = Vec::new();
    let mut last = None;
    let mut at = 0;
    for (i, k) in parts::ALL.iter().enumerate() {
        if last != Some(k.category()) {
            if last.is_some() {
                lines.push(Line::from(""));
            }
            lines.push(Line::from(Span::styled(k.category().name(), Style::default().fg(cat_color(k.category())).add_modifier(Modifier::BOLD))));
            last = Some(k.category());
        }
        if i == app.lib_sel {
            at = lines.len();
        }
        let style = if i == app.lib_sel { Style::default().bg(Color::Rgb(40, 60, 85)).add_modifier(Modifier::BOLD) } else { Style::default() };
        lines.push(Line::from(Span::styled(format!("  {:<18}", k.name()), style.fg(TEXT))));
    }
    let scroll = scroll_to(at, 1, lines.len(), list.height);
    f.render_widget(Paragraph::new(lines).block(frame_block("Parts")).scroll((scroll, 0)), list);
    let k = parts::ALL[app.lib_sel];
    let [pic, text] = Layout::vertical([Constraint::Length(BOX_H as u16 + 2), Constraint::Min(4)]).areas(side.inner(ratatui::layout::Margin::new(1, 1)));
    f.render_widget(frame_block(k.name()), side);
    let sample = Part::new(0, k, pic.x as i32 + 3, pic.y as i32 + 1);
    let label = sample.label(false);
    draw_box(f.buffer_mut(), pic, &sample, (0, 0), &label, None, false, false);
    let mut info = vec![Line::from(k.about()), Line::from("")];
    let ins = k.inputs();
    info.push(Line::from(vec![Span::styled("Inputs   ", Style::default().fg(DIM)), Span::raw(if ins.is_empty() { "none".to_string() } else { ins.join(", ") })]));
    info.push(Line::from(vec![Span::styled("Output   ", Style::default().fg(DIM)), Span::raw(if k.has_output() { "one, to as many inputs as you like" } else { "none: it drives the rover" })]));
    if !k.mounts().is_empty() {
        info.push(Line::from(vec![Span::styled("Mount    ", Style::default().fg(DIM)), Span::raw(k.mounts().iter().map(|m| m.name()).collect::<Vec<_>>().join(", "))]));
    }
    if !k.modes().is_empty() {
        info.push(Line::from(vec![Span::styled("Modes    ", Style::default().fg(DIM)), Span::raw(k.modes().join(", "))]));
    }
    if let Some(v) = k.value() {
        info.push(Line::from(vec![Span::styled("Setting  ", Style::default().fg(DIM)), Span::raw(format!("{} from {} to {}{}, {} to start", v.label, parts::fmt_num(v.min), parts::fmt_num(v.max), v.unit, parts::fmt_num(v.default)))]));
    }
    let slots = match k.category() {
        Category::Sensor => format!("the Mule has {} sensor slots", parts::SENSOR_SLOTS),
        Category::Logic => format!("the Mule's logic board holds {}", parts::LOGIC_SLOTS),
        Category::Drive => "one per rover, fitted on every Mule".to_string(),
        Category::Weapon => "one mount for each weapon on the Mule's nose".to_string(),
    };
    info.push(Line::from(vec![Span::styled("Fitting  ", Style::default().fg(DIM)), Span::raw(slots)]));
    f.render_widget(Paragraph::new(info).wrap(Wrap { trim: true }), text);
    keys_line(f, foot, &[("↑↓", "browse"), ("Esc", "back")], None);
}

const HELP: &str = r#"Every rover is a Mule: a squat ice-crawler with two drive tracks and a gyro. What it does is up to its wiring. Sensors feel the world, logic decides, drive moves. Signals are numbers; 0 is off and anything else is on.

THE BENCH
  arrows / hjkl   move the cursor (Shift: faster)
  Tab, Shift-Tab  jump from part to part
  a, Enter        add a part at the cursor
  Enter, e        set a part's mount, mode or value
                  (arrows change it, or type a number)
  w               wire from the part under the cursor, then
                  move to the part it feeds and press Enter
  m               move a part (arrows, then Enter)
  A               arrange: every part in columns by signal flow,
                  sensors left, drive right, few crossings (u undoes)
  x, Delete       remove the part or wire under the cursor
  u               undo
  r, F5           run the rover in the challenge
  c               next challenge
  L               compile the wiring to a Lua rover
  n               rename the rover        p   parts library
  g               garage                  Esc back to the title
  b               the Hull tab (b again: back to the Wiring tab; click the tabs too)
  Mouse: click a part to drag it, click its output to start a wire, right-click removes.

THE HULL
  The rover's body, nose up, built from pieces: every sensor, track, gyro and weapon has one, and decoration is yours to add. It has a tab of its own beside the wiring (b flips), and the plate is drawn twice as big when the terminal has room (about 130x52; z switches).
  arrows / hjkl   move the cursor (Shift: faster)
  a               the stores: every piece shelf by shelf with its price and weight (Tab the next shelf). Enter takes it: a body for a part still without one (listed first, in red), a chassis to fit, a body to swap in for the ones you have (wheels for both treads), or armour and decoration into hand
  Enter           pick up the piece under the cursor; Enter again puts it down (green fits, red does not)
  m               mirror it            M   a mirrored copy on the other side
  v               swap a part's body for another kind (treads, wheels, skis)
  c               the chassis: the Mule, the Skiff (narrow and light: quick to turn, small to hit, short of room, slowed most by heavy kit) or the Hauler (wide and heavy: hard to shove, room to spare, carries heavy kit best, easy to hit, tight in narrow aisles). Bare, all three top out at the same speed
  x               take a piece off     Tab jump from piece to piece
  z               the plate twice as big, or all at once
  Costs: every piece has a price, and each challenge a budget (the header shows both). Over budget, the rover does not run. The station starts with the Mule and the basics; a crate from Earth comes after each league night won, with new pieces: wheels, the Skiff, skis, armour, the Hauler, legs, studded wheels and more.
  Armour plate takes a quarter off every hit on the side it covers (two on a side, more); ballast is dead weight that makes the rover hard to shove.
  p               paint: Space brush up and down, Enter one cell, f fill, s a scheme for the whole hull (stripes, a band, checker, camouflage), [ ] color, i pick the color under the cursor, p done
  g               draw by hand: type to write names, numbers or art on the plate, Tab picks a glyph that is hard to type and Enter stamps it, PgUp PgDn color, Backspace rubs out, Esc done
  Where a sensor sits is where it looks: an eye put on the right side is a right ranger, and setting its mount on the bench moves it. While a rover's hull is made from its parts, every part places itself; once you change the hull it is yours, and each part you add asks to be placed (Enter takes the suggested spot). A part with no body stops the rover from running.
  Mouse: click a piece to pick it up, drag it, let go to put it down; right-click takes it off; in paint mode, click and drag to paint.
  The build drives: treads, wheels, studded wheels, skis, track pods, walker legs, spider legs and hover skirts, the turret, the mortar, radar dishes and bumpers weigh, and a heavy rover is slow off the mark and hard to shove. Wheels are quicker but slide on ice; skis glide far and turn wide; track pods grip nearly like treads and are a little quicker; legs never slide and step round sharply but walk slowly, spider legs slowest and grippiest of all; hover skirts are the fastest flat out but hardly grip, turn wide and drift on. Weight off the middle (◇ marks the centre of mass) pulls the rover to that side, tracks set wide turn slower, and a turret off centre kicks the rover round with every shot. Compass, gauge, gyro, eyes, whiskers, logic and decoration weigh nothing, so decorate freely. The side panel shows mass, top speed, how fast it gets going, its spin and grip as you build.

THE ARENA
  Space  pause      .  one tick at a time      f  faster      -  slower
  Tab    the live bench: every wire lit with its signal as the rover runs
  z      zoom out, and round again: close up, half way, the whole arena
  r      run again                              Esc  stop and rewire
  Before a battle, a shoving match or a race against another rover a card shows both rovers in their bodies for a second and a half; any key starts the fight.

OUT ON THE ICE
  The second season is run outside, where the ground changes underfoot. The side panel says what the rover is on, and the hull shows how fast it goes on each.
  Snow    speckled gray: whatever sinks in is slow. Skis and hover skirts glide over it, track pods nearly; wheels bog.
  Glaze   dark blue with glints: meltwater frozen again. Tracks slip and slide on. Studded wheels bite, spider legs hold, hover skirts drift as they always do.
  Rough   gray rubble: legs step over it. Everything that rolls is slowed, skis and hover skirts nearly stopped.
  A sounder hears the ground ahead, up to 4 m in front of the nose: ease off before the glaze, or steer for the swept ice. Some races out here have another rover in them, and the first one home wins.

LUA
  Any wiring compiles to Lua with L: a new rover beside the wired one, one line or two per part, that drives exactly as the wiring does. On a Lua rover's bench, e opens the script in your editor ($VISUAL or $EDITOR, else nano, vi or Notepad) and r runs it; print() shows in the live view. In the garage, l starts a rover in plain Lua.
  Sensors: bumper(side) whisker(side, reach) ranger(side) compass("heading"|"bearing"|"distance") radar("bearing"|"distance") ground("any"|"snow"|"glaze"|"rough", ahead) gauge() time(). Drive: tracks(left, right) and gyro(spin), each -1 to 1. Weapons: fire() lob(meters) loaded("pellet"|"lobber"). Helpers: on(x) bit(test) clamp(x) round(x) print(...).
  b shows a Lua rover's hull too. Once it has a hull of its own, the script may use only what the hull carries: radar() wants a radar dish on it, fire() a turret, and asking for anything else stops the tick with a word on what to fit.
  Scripts get math, string, table and utf8, nothing that touches files or the system, and at most 50000 instructions a tick; a tick over budget drives nothing and the run goes on.

BOTS
  A bot is a program of your own, in any language, that drives a rover over plain text lines: Icewire writes its readings to the program's standard input sixty times a second and reads commands back from its standard output. B in the garage makes a bot rover from the Dodger example; e on its bench edits its command. PROTOCOL.md (beside the game) has every line. A bot gets 100 ms a tick and is out after 30 silent ticks in a row.
  icewire --tournament ROVER ROVER... runs rovers and bots against each other with nobody watching and saves every match as a replay; icewire --replay FILE watches one.

BATTLES
  Every rover starts with 100 charge. A pellet takes 5, a slush ball 15, and a rover at 0 stalls where it stands. Battle stars come from the charge you have left when you win. The radar finds the nearest rover through walls; the gauge reads your own charge.

FIRST STEPS
  Watch and learn, on the title screen, wires a rover in front of you, key by key, and runs it three times, each time cleverer: every key shown, Space to pause, the arrows to step. Then the league on the title screen is two seasons of nights, each a story and a challenge; free play opens every challenge at once. Homer waits in the garage. Run him in Ring Hall (r), watch, then try more power on the tracks, a compass in distance mode to slow for corners, or a ranger to see walls coming.

Rovers are plain text files in the state folder (rovers/*.rover); copy them, share them, edit them by hand."#;

fn help(f: &mut Frame, app: &App, area: Rect) {
    let [main, foot] = Layout::vertical([Constraint::Min(5), Constraint::Length(1)]).areas(area);
    f.render_widget(Paragraph::new(HELP).wrap(Wrap { trim: false }).scroll((app.help_scroll, 0)).block(frame_block("How to play")), main);
    keys_line(f, foot, &[("↑↓ PgDn", "scroll"), ("Esc", "back")], None);
}

// --------------------------------------------------------------- bench

/// Each category's box lines, so parts tell apart by shape as well as
/// colour, and none uses the wires' thin line: sensors rounded, logic
/// double, drive heavy, weapons heavy top and bottom with thin sides.
/// Corners top-left, top-right, bottom-left, bottom-right, then the
/// horizontal and the vertical line.
fn box_lines(c: Category) -> [&'static str; 6] {
    match c {
        Category::Sensor => ["╭", "╮", "╰", "╯", "─", "│"],
        Category::Logic => ["╔", "╗", "╚", "╝", "═", "║"],
        Category::Drive => ["┏", "┓", "┗", "┛", "━", "┃"],
        Category::Weapon => ["┍", "┑", "┕", "┙", "━", "│"],
    }
}

/// Draws one part box. `off` maps bench cells to the screen.
#[allow(clippy::too_many_arguments)]
fn draw_box(buf: &mut Buffer, clip: Rect, p: &Part, off: (i32, i32), label: &str, live: Option<f64>, selected: bool, bad: bool) {
    let (x, y) = (p.x - off.0, p.y - off.1);
    let col = if bad {
        BAD
    } else if selected {
        Color::Rgb(255, 255, 255)
    } else {
        cat_color(p.kind.category())
    };
    let border = Style::default().fg(col);
    let inner_w = (BOX_W - 2) as usize;
    let name: String = p.kind.name().chars().take(inner_w).collect();
    let [tl, tr, bl, br, h, v] = box_lines(p.kind.category());
    let top = format!("{tl}{name}{}{tr}", h.repeat(inner_w - name.chars().count()));
    put(buf, clip, x, y, &top, border.add_modifier(if selected { Modifier::BOLD } else { Modifier::empty() }));
    for r in 1..BOX_H - 1 {
        put(buf, clip, x, y + r, v, border);
        put(buf, clip, x + 1, y + r, &" ".repeat(inner_w), Style::default().bg(Color::Rgb(16, 24, 34)));
        put(buf, clip, x + BOX_W - 1, y + r, v, border);
    }
    put(buf, clip, x, y + BOX_H - 1, &format!("{bl}{}{br}", h.repeat(inner_w)), border);
    // ports
    let ins = p.kind.inputs();
    for (i, n) in ins.iter().enumerate() {
        let mark = if ins.len() == 1 { "▸".to_string() } else { n.chars().next().unwrap_or('?').to_string() };
        put(buf, clip, x, y + 1 + i as i32, &mark, Style::default().fg(TEXT).add_modifier(Modifier::BOLD));
    }
    if p.kind.has_output() {
        put(buf, clip, x + BOX_W - 1, y + 1, "▸", Style::default().fg(TEXT).add_modifier(Modifier::BOLD));
    }
    let lab: String = label.chars().take(inner_w - 1).collect();
    put(buf, clip, x + 2, y + 1, &lab, Style::default().fg(TEXT).bg(Color::Rgb(16, 24, 34)));
    if let Some(v) = live {
        let s = if p.kind.category() == Category::Drive { format!("{}%", parts::fmt_num(v * 100.0)) } else { parts::fmt_num(v) };
        let s = format!("{s:>w$}", w = inner_w);
        put(buf, clip, x + 1, y + 2, &s, Style::default().fg(signal_color(v)).bg(Color::Rgb(16, 24, 34)).add_modifier(Modifier::BOLD));
    }
}

/// The bench's header: the rover, its two tabs (the wiring, or its Lua or
/// bot, and the hull), the challenge, and what the hull costs against the
/// budget. Records where the tabs are, for the mouse.
fn head_spans(app: &mut App, head: Rect, first: &str) -> Vec<Span<'static>> {
    let ch = &challenge::ALL[app.ch];
    let on = Style::default().fg(Color::Black).bg(ICE).add_modifier(Modifier::BOLD);
    let off = Style::default().fg(DIM).bg(Color::Rgb(24, 32, 44));
    let mut hs = vec![
        Span::styled(" ICEWIRE ", Style::default().fg(Color::Black).bg(ICE).add_modifier(Modifier::BOLD)),
        Span::styled(format!(" {} ", app.design.name), Style::default().fg(TEXT).add_modifier(Modifier::BOLD)),
        Span::raw(" "),
    ];
    let mut x = head.x + hs.iter().map(|s| s.width() as u16).sum::<u16>();
    let hull = app.hull.focus;
    for (i, (name, sel)) in [(first.to_string(), !hull), ("Hull".to_string(), hull)].into_iter().enumerate() {
        let sp = Span::styled(format!(" {name} "), if sel { on } else { off });
        let w = sp.width() as u16;
        app.hull.tabs[i] = Rect::new(x, head.y, w, 1);
        x += w + 1;
        hs.push(sp);
        hs.push(Span::raw(" "));
    }
    if let Some(sim) = &app.sim {
        hs.push(Span::styled(format!(" LIVE {:.1} s{} ", sim.secs(), if app.paused { " paused" } else { "" }), Style::default().fg(Color::Black).bg(WIRE_ON)));
    }
    hs.push(Span::styled(format!(" {} ", ch.name), Style::default().fg(AMBER)));
    let cost = app.cost();
    let over = cost > ch.budget;
    hs.push(Span::styled(format!(" {cost} of {} cr ", ch.budget), if over { Style::default().fg(Color::Black).bg(BAD) } else { Style::default().fg(DIM) }));
    hs
}

/// The bench and its tabs.
fn bench(f: &mut Frame, app: &mut App, area: Rect) {
    let [head, main, foot] = Layout::vertical([Constraint::Length(1), Constraint::Min(8), Constraint::Length(1)]).areas(area);
    let side_w = if area.width >= 90 { 30 } else { 24 };
    let [view, side] = Layout::horizontal([Constraint::Min(30), Constraint::Length(side_w)]).areas(main);
    app.bench_area = view;
    app.follow_cursor(view.width as i32, view.height as i32);
    // header
    let mut hs = head_spans(app, head, "Wiring");
    let d = &app.design;
    hs.push(Span::styled(format!(" sensors {}/{}  logic {}/{} ", d.count(Category::Sensor), parts::SENSOR_SLOTS, d.count(Category::Logic), parts::LOGIC_SLOTS), Style::default().fg(DIM)));
    let unplaced = d.unplaced();
    if !unplaced.is_empty() {
        hs.push(Span::styled(format!(" {} to place on the hull (b) ", unplaced.len()), Style::default().fg(Color::Black).bg(BAD)));
    }
    f.render_widget(Paragraph::new(Line::from(hs)), head);

    let live = app.sim.as_ref().map(|s| &s.rovers[0].brain);
    let off = (app.vx - view.x as i32, app.vy - view.y as i32);
    let buf = f.buffer_mut();
    // pegboard
    for sy in 0..view.height as i32 {
        for sx in 0..view.width as i32 {
            let (bx, by) = (sx + app.vx, sy + app.vy);
            let (px, py) = (view.x + sx as u16, view.y + sy as u16);
            if bx >= BENCH_W || by >= BENCH_H {
                buf[(px, py)].set_char('░').set_fg(FAINT);
            } else if bx % 4 == 0 && by % 2 == 0 {
                buf[(px, py)].set_char('·').set_fg(FAINT);
            }
        }
    }
    // wires
    let value_of = |id: Option<u32>| -> Color {
        match (id, live) {
            (Some(id), Some(b)) => d.parts.iter().position(|p| p.id == id).map(|i| signal_color(b.out[i])).unwrap_or(WIRE_IDLE),
            _ => WIRE_IDLE,
        }
    };
    for sy in 0..view.height as i32 {
        for sx in 0..view.width as i32 {
            if let Some(c) = app.layout.at(sx + app.vx, sy + app.vy) {
                let color = value_of(c.h.or(c.v));
                let (px, py) = (view.x + sx as u16, view.y + sy as u16);
                buf[(px, py)].set_char(route::glyph(c.mask)).set_fg(color);
            }
        }
    }
    // boxes
    let moving = match app.mode {
        Mode::Move { id, .. } => Some(id),
        _ => None,
    };
    let wiring_from = match app.mode {
        Mode::Wire { from } => Some(from),
        _ => None,
    };
    let under = app.design.part_at(app.cx, app.cy);
    for (i, p) in d.parts.iter().enumerate() {
        let b_wired = d.wire_into(p.id, 1).is_some();
        let lv = live.map(|b| b.out[i]);
        let bad = (moving == Some(p.id) && !d.fits(p.x, p.y, Some(p.id))) || unplaced.contains(&p.id);
        let sel = under == Some(p.id) || moving == Some(p.id) || wiring_from == Some(p.id);
        draw_box(buf, view, p, off, &p.label(b_wired), lv, sel, bad);
    }
    // cursor
    let (sx, sy) = (app.cx - off.0, app.cy - off.1);
    if sx >= view.x as i32 && sy >= view.y as i32 && sx < (view.x + view.width) as i32 && sy < (view.y + view.height) as i32 {
        let cell = &mut buf[(sx as u16, sy as u16)];
        if cell.symbol() == " " {
            cell.set_char('+');
        }
        cell.set_style(Style::default().fg(Color::Black).bg(if wiring_from.is_some() { WIRE_ON } else { AMBER }));
    }
    bench_side(f, app, side);
    // footer
    let keys: &[(&str, &str)] = if app.running() {
        &[("Tab", "arena"), ("b", "hull"), ("Space", "pause"), (".", "step"), ("f", "faster"), ("Esc", "stop")]
    } else {
        match app.mode {
            Mode::Move { .. } => &[("arrows", "move"), ("Enter", "drop here"), ("Esc", "put back")],
            Mode::Wire { .. } => &[("arrows/Tab", "find a part"), ("Enter", "connect"), ("Esc", "cancel")],
            Mode::Edit => &[("a", "add"), ("w", "wire"), ("Enter", "set"), ("m", "move"), ("x", "remove"), ("u", "undo"), ("b", "hull tab"), ("r", "RUN"), ("c", "challenge"), ("?", "help")],
        }
    };
    keys_line(f, foot, keys, app.msg.as_ref().map(|m| m.0.as_str()));
}

/// The hull tab: the plate, as big as fits, and beside it the stores or
/// the piece under the cursor and how the rover drives.
fn hull_screen(f: &mut Frame, app: &mut App, area: Rect) {
    let [head, main, foot] = Layout::vertical([Constraint::Length(1), Constraint::Min(8), Constraint::Length(1)]).areas(area);
    let side_w = if area.width >= 120 { 46 } else if area.width >= 90 { 36 } else { 28 };
    let [plate, side] = Layout::horizontal([Constraint::Min(30), Constraint::Length(side_w)]).areas(main);
    let first = if app.design.bot.is_some() { "Bot" } else if app.design.lua.is_some() { "Lua" } else { "Wiring" };
    let mut hs = head_spans(app, head, first);
    let n = app.design.unplaced().len();
    if n > 0 {
        hs.push(Span::styled(format!(" {n} to place "), Style::default().fg(Color::Black).bg(BAD)));
    }
    f.render_widget(Paragraph::new(Line::from(hs)), head);
    hull_panel(f, app, plate);
    hull_side(f, app, side);
    let keys: &[(&str, &str)] = if app.running() { &[("b", "wiring"), ("Tab", "arena"), ("Space", "pause"), ("f", "faster"), ("Esc", "stop")] } else { hull_keys(app) };
    keys_line(f, foot, keys, app.msg.as_ref().map(|m| m.0.as_str()));
}

fn hull_keys(app: &App) -> &'static [(&'static str, &'static str)] {
    if app.hull.palette.is_some() {
        &[("↑↓", "choose"), ("Tab", "next shelf"), ("Enter", "take it"), ("Esc", "close")]
    } else if app.hull.ink.is_some() {
        &[("type", "write"), ("Tab", "glyph"), ("Enter", "stamp it"), ("PgUp PgDn", "colour"), ("Bksp", "rub out"), ("Esc", "done")]
    } else if app.hull.paint.is_some() {
        &[("arrows", "move"), ("Space", "brush up/down"), ("Enter", "dab"), ("f", "fill"), ("s", "scheme"), ("[ ]", "colour"), ("i", "pick colour"), ("p", "done")]
    } else if app.hull.carry.is_some() {
        &[("arrows", "move it"), ("Enter", "put down"), ("m", "mirror"), ("Esc", "drop")]
    } else {
        &[("a", "stores"), ("Enter", "pick up"), ("m", "mirror"), ("M", "copy"), ("v", "swap"), ("c", "chassis"), ("x", "off"), ("p", "paint"), ("g", "draw"), ("z", "size"), ("u", "undo"), ("b", "wiring"), ("r", "RUN")]
    }
}

/// The plate: the rover's body as built, nose up, every piece in its own
/// glyphs over the paint, the piece in hand drawn where it would go. Each
/// plate cell is drawn 2x2 when the plate fits that big (or z asks).
fn hull_panel(f: &mut Frame, app: &mut App, area: Rect) {
    let focused = app.hull.focus;
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(if focused { ICE } else { FAINT }))
        .title(Span::styled(" Hull ", Style::default().fg(if focused { ICE } else { DIM })));
    let inner = block.inner(area);
    f.render_widget(block, area);
    let look = app.design.look();
    let cells = look.cells();
    let (pw, ph) = (hull::PLATE_W, hull::PLATE_H);
    let (iw, ih) = (inner.width as i32, inner.height as i32);
    // twice as big when it all fits (or nearly: a few rows scroll)
    let auto = if iw >= pw * 2 && ih >= ph * 2 - 8 { 2 } else { 1 };
    let sc = app.hull.zoom.unwrap_or(auto).clamp(1, 2);
    let (vw, vh) = (iw / sc, ih / sc);
    // centre the plate; scroll to the cursor when it does not fit
    let off_x = if vw >= pw { -(vw - pw) / 2 } else { (app.hull.cx - vw / 2).clamp(0, pw - vw) };
    let off_y = if vh >= ph { -(vh - ph) / 2 } else { (app.hull.cy - vh / 2).clamp(0, ph - vh) };
    // centre the leftover half cell too
    let (pad_x, pad_y) = ((iw - vw * sc) / 2, (ih - vh * sc) / 2);
    let origin = Rect::new(inner.x + pad_x as u16, inner.y + pad_y as u16, (vw * sc) as u16, (vh * sc) as u16);
    app.hull.area = origin;
    app.hull.off = (off_x, off_y);
    app.hull.scale = sc;
    let editing = focused && !app.running();
    let selected = if app.hull.carry.is_none() && !app.running() { look.piece_at(app.hull.cx, app.hull.cy).filter(|&i| !look.pieces[i].piece().base) } else { None };
    // while the rover runs, a piece lights as its part works
    let live: Vec<bool> = match &app.sim {
        Some(sim) => {
            let e = &sim.rovers[0];
            look.pieces
                .iter()
                .map(|p| {
                    let Some(i) = p.part.and_then(|id| e.design.parts.iter().position(|q| q.id == id)) else { return false };
                    match e.design.parts[i].kind {
                        crate::parts::Kind::PelletGun => e.rover.reload_pellet + 8 > crate::sim::PELLET_RELOAD,
                        crate::parts::Kind::Lobber => e.rover.reload_lob + 12 > crate::sim::LOB_RELOAD,
                        crate::parts::Kind::TrackLeft => e.rover.drive.left != 0.0,
                        crate::parts::Kind::TrackRight => e.rover.drive.right != 0.0,
                        crate::parts::Kind::Gyro => e.rover.drive.gyro != 0.0,
                        _ => e.brain.out.get(i).is_some_and(|v| *v != 0.0),
                    }
                })
                .collect()
        }
        None => Vec::new(),
    };
    let rgb = |c: (u8, u8, u8)| Color::Rgb(c.0, c.1, c.2);
    // the screen cells of plate cell (x, y), if it is in view
    let at = |x: i32, y: i32| -> Option<(u16, u16)> {
        let (sx, sy) = (x - off_x, y - off_y);
        (sx >= 0 && sy >= 0 && sx < vw && sy < vh).then(|| (origin.x + (sx * sc) as u16, origin.y + (sy * sc) as u16))
    };
    // one plate cell: its glyph (magnified at 2x) in fg over bg
    let draw = |buf: &mut Buffer, x: i32, y: i32, ch: char, fg: Option<Color>, bg: Option<Color>, add: Modifier| {
        let Some((px, py)) = at(x, y) else { return };
        let glyphs = if sc == 2 { hull::magnify(ch) } else { [ch; 4] };
        for k in 0..(sc * sc) as usize {
            let cell = &mut buf[(px + (k % 2) as u16, py + (k / 2) as u16)];
            cell.set_char(glyphs[k]);
            if let Some(fg) = fg {
                cell.set_fg(fg);
            }
            if let Some(bg) = bg {
                cell.set_bg(bg);
            }
            cell.modifier.insert(add);
        }
    };
    // a style over a plate cell's screen cells, glyphs kept
    let restyle = |buf: &mut Buffer, x: i32, y: i32, st: Style| {
        let Some((px, py)) = at(x, y) else { return };
        for k in 0..(sc * sc) as u16 {
            buf[(px + k % 2, py + k / 2)].set_style(st);
        }
    };
    let buf = f.buffer_mut();
    for y in 0..ph {
        for x in 0..pw {
            let c = cells[(y * pw + x) as usize];
            let bg = c.paint.map(|p| rgb(p.rgb()));
            let bold = if selected.is_some() && c.piece == selected { Modifier::BOLD } else { Modifier::empty() };
            match c.ink {
                Some(ink) => {
                    let on = c.piece.is_some_and(|i| live.get(i).copied().unwrap_or(false));
                    draw(buf, x, y, c.ch, Some(if on { WIRE_ON } else { rgb(ink.rgb()) }), bg, bold);
                }
                None => match c.mark {
                    Some(m) => draw(buf, x, y, c.ch, Some(rgb(m.ink())), bg, bold),
                    // the plate's grid, faintly
                    None => draw(buf, x, y, if x % 2 == 0 && y % 2 == 0 { '·' } else { ' ' }, Some(FAINT), bg, bold),
                },
            }
        }
    }
    // the centre of mass
    if editing {
        let b = crate::chassis::Build::of(&look, &app.design);
        let (x, y) = ((hull::MID_X + b.com_x / hull::CELL_M).floor() as i32, (hull::MID_Y - b.com_y / hull::ROW_M).floor() as i32);
        draw(buf, x, y, '◇', Some(AMBER), None, Modifier::empty());
    }
    // the piece in hand
    if let Some(carry) = &app.hull.carry {
        let col = if look.fits(&carry.piece, None) { GOOD } else { BAD };
        for (x, y, ch) in carry.piece.cells() {
            draw(buf, x, y, ch, Some(col), None, Modifier::empty());
        }
    }
    // the cursor
    if editing {
        let (x, y) = (app.hull.cx, app.hull.cy);
        match app.hull.paint {
            Some(b) => {
                // the brush's colour, with a cross that shows on any paint
                let bg = crate::build::brushes()[b].map(|c| rgb(c.rgb())).unwrap_or(Color::Rgb(60, 60, 60));
                draw(buf, x, y, '+', Some(AMBER), Some(bg), Modifier::BOLD);
            }
            None => {
                if let Some((px, py)) = at(x, y)
                    && buf[(px, py)].symbol() == " "
                {
                    buf[(px, py)].set_char('+');
                }
                restyle(buf, x, y, Style::default().fg(Color::Black).bg(AMBER));
            }
        }
    }
}

/// A hull's plate as it is, centred in `area` (the garage).
fn draw_plate(buf: &mut Buffer, h: &hull::Hull, area: Rect) {
    let cells = h.cells();
    let (pw, ph) = (hull::PLATE_W, hull::PLATE_H);
    let (ox, oy) = ((area.width as i32 - pw) / 2, (area.height as i32 - ph) / 2);
    for y in 0..ph {
        for x in 0..pw {
            let (sx, sy) = (x + ox, y + oy);
            if sx < 0 || sy < 0 || sx >= area.width as i32 || sy >= area.height as i32 {
                continue;
            }
            let c = cells[(y * pw + x) as usize];
            let cell = &mut buf[(area.x + sx as u16, area.y + sy as u16)];
            if let Some((r, g, b)) = c.ink.map(|i| i.rgb()).or(c.mark.map(|m| m.ink())) {
                cell.set_char(c.ch).set_fg(Color::Rgb(r, g, b));
            }
            if let Some(p) = c.paint {
                let (r, g, b) = p.rgb();
                cell.set_bg(Color::Rgb(r, g, b));
            }
        }
    }
}

/// Beside the hull: the piece under the cursor, the palette, the brush.
fn hull_side(f: &mut Frame, app: &App, area: Rect) {
    if let Some(sel) = app.hull.palette {
        return stores(f, app, area, sel);
    }
    let d = &app.design;
    let look = d.look();
    let mut l: Vec<Line> = Vec::new();
    if let Some((g, c)) = app.hull.ink {
        let colour = hull::COLOURS[c];
        let (r, gg, b) = colour.ink();
        l.push(Line::from(Span::styled("Drawing by hand", Style::default().fg(ICE).add_modifier(Modifier::BOLD))));
        l.push(Line::from(vec![Span::styled("Colour ", Style::default().fg(DIM)), Span::styled(format!("{} ", colour.key()), Style::default().fg(Color::Rgb(r, gg, b)))]));
        l.push(Line::from(Span::styled("Type to write; Tab picks one of these, Enter stamps it:", Style::default().fg(DIM))));
        let per = (area.width as usize).saturating_sub(2).max(10);
        for chunk in hull::INK_GLYPHS.chunks(per / 2) {
            let start = chunk.as_ptr() as usize - hull::INK_GLYPHS.as_ptr() as usize;
            let start = start / std::mem::size_of::<char>();
            let spans: Vec<Span> = chunk
                .iter()
                .enumerate()
                .map(|(k, ch)| {
                    let st = if start + k == g { Style::default().fg(Color::Black).bg(AMBER) } else { Style::default().fg(Color::Rgb(r, gg, b)) };
                    Span::styled(format!("{ch}"), st)
                })
                .flat_map(|sp| [sp, Span::raw(" ")])
                .collect();
            l.push(Line::from(spans));
        }
        l.push(Line::from(Span::styled("Drawing is decoration: the editor and the garage show it, the arena is too small to.", Style::default().fg(DIM))));
    } else if let Some(b) = app.hull.paint {
        let brush = crate::build::brushes()[b];
        l.push(Line::from(Span::styled("Painting", Style::default().fg(ICE).add_modifier(Modifier::BOLD))));
        let mut sw = vec![Span::styled("Brush ", Style::default().fg(DIM))];
        match brush {
            Some(c) => {
                let (r, g, bl) = c.rgb();
                sw.push(Span::styled("    ", Style::default().bg(Color::Rgb(r, g, bl))));
                sw.push(Span::raw(format!(" {}", c.key())));
            }
            None => sw.push(Span::raw("scraper (takes paint off)")),
        }
        l.push(Line::from(sw));
        l.push(Line::from(Span::styled(if app.hull.brush_down { "brush down: moving paints" } else { "brush up" }, Style::default().fg(DIM))));
        l.push(Line::from(""));
        let mut row = Vec::new();
        for (i, c) in crate::build::brushes().iter().enumerate() {
            let st = match c {
                Some(c) => {
                    let (r, g, bl) = c.rgb();
                    Style::default().bg(Color::Rgb(r, g, bl))
                }
                None => Style::default().fg(DIM),
            };
            row.push(Span::styled(if i == b { "▲" } else if c.is_none() { "×" } else { " " }, st.fg(Color::White)));
        }
        l.push(Line::from(row));
    } else {
        let what = match &app.hull.carry {
            Some(c) => Some(c.piece.clone()),
            None => look.piece_at(app.hull.cx, app.hull.cy).map(|i| look.pieces[i].clone()),
        };
        match what {
            Some(p) => {
                let pc = p.piece();
                l.push(Line::from(vec![Span::styled(pc.name, Style::default().fg(ICE).add_modifier(Modifier::BOLD)), Span::styled(format!("  {} cr", crate::stock::cost(pc.key)), Style::default().fg(DIM))]));
                if app.hull.carry.is_some() {
                    l.push(Line::from(Span::styled("in hand", Style::default().fg(AMBER))));
                }
                match p.part.and_then(|id| d.part(id)) {
                    Some(part) => {
                        l.push(Line::from(Span::styled(format!("the body of the {} (part {})", part.kind.name().to_lowercase(), part.id), Style::default().fg(cat_color(part.kind.category())))));
                        if !part.kind.mounts().is_empty() {
                            l.push(Line::from(Span::styled(format!("looks {}", part.mount.name()), Style::default().fg(DIM))));
                        }
                    }
                    None if pc.base => l.push(Line::from(Span::styled("the plate everything sits on", Style::default().fg(DIM)))),
                    None if pc.body_of.is_empty() => l.push(Line::from(Span::styled("decoration: the rover drives the same", Style::default().fg(DIM)))),
                    None => l.push(Line::from(Span::styled("a body with no part", Style::default().fg(DIM)))),
                }
            }
            None => {
                l.push(Line::from(Span::styled("The hull", Style::default().fg(ICE).add_modifier(Modifier::BOLD))));
                l.push(Line::from(Span::styled("a adds a piece here", Style::default().fg(DIM))));
            }
        }
    }
    l.push(Line::from(""));
    // how it drives, against a bare Mule
    let b = crate::chassis::Build::of(&look, d);
    let (top, to1) = b.speed(Ground::Ice);
    let dim = Style::default().fg(DIM);
    l.push(Line::from(Span::styled("How it drives", Style::default().fg(ICE).add_modifier(Modifier::BOLD))));
    let ch = look.chassis();
    l.push(Line::from(vec![Span::styled("Chassis   ", dim), Span::raw(format!("{} ", ch.name)), Span::styled(format!("({:.2} m across; c changes it)", ch.radius * 2.0), dim)]));
    let (cost, budget) = (app.cost(), challenge::ALL[app.ch].budget);
    l.push(Line::from(vec![Span::styled("Cost      ", dim), Span::styled(format!("{cost} cr"), if cost > budget { Style::default().fg(BAD).add_modifier(Modifier::BOLD) } else { Style::default() }), Span::styled(format!(" of {budget} for {}", challenge::ALL[app.ch].name), dim)]));
    let armour = b.armour;
    if armour.iter().any(|n| *n > 0) {
        let names = ["nose", "right", "tail", "left"];
        let sides: Vec<String> = (0..4).filter(|&i| armour[i] > 0).map(|i| format!("{} {}%", names[i], (100.0 - crate::chassis::armoured(100.0, armour[i])).round())).collect();
        l.push(Line::from(vec![Span::styled("Armour    ", dim), Span::raw(sides.join(", "))]));
    }
    l.push(Line::from(vec![Span::styled("Mass      ", dim), Span::raw(format!("{:.1} kg", b.mass)), Span::styled(" (a bare Mule 24)", dim)]));
    l.push(Line::from(vec![Span::styled("Top speed ", dim), Span::raw(format!("{top:.1} m/s"))]));
    l.push(Line::from(vec![Span::styled("To 1 m/s  ", dim), Span::raw(if to1.is_finite() { format!("{to1:.2} s") } else { "never".to_string() })]));
    l.push(Line::from(vec![Span::styled("Spin      ", dim), Span::raw(format!("{:.0}°/s on the tracks", b.spin()))]));
    l.push(Line::from(vec![Span::styled("Grip      ", dim), Span::raw(format!("×{:.2}", b.drag(Ground::Ice).1))]));
    let out = |g: Ground| b.speed(g).0;
    l.push(Line::from(vec![Span::styled("Outside   ", dim), Span::raw(format!("snow {:.1}, glaze {:.1} (grip ×{:.2}), rough {:.1} m/s", out(Ground::Snow), out(Ground::Glaze), b.drag(Ground::Glaze).1, out(Ground::Rough)))]));
    let tracks = |t: Option<crate::chassis::Fitted>| t.map(|f| f.track.name).unwrap_or("none");
    l.push(Line::from(vec![Span::styled("Tracks    ", dim), Span::raw(format!("{} / {}", tracks(b.left), tracks(b.right)))]));
    let pull = b.pull(1.0, 1.0).to_degrees();
    if pull.abs() >= 0.5 {
        l.push(Line::from(Span::styled(format!("Pulls {} {:.0}°/s flat out (◇ is the centre of mass)", if pull > 0.0 { "right" } else { "left" }, pull.abs()), Style::default().fg(AMBER))));
    }
    if b.gun_x.abs() > 1e-9 {
        l.push(Line::from(Span::styled("The turret sits off centre: each shot kicks the rover round", Style::default().fg(AMBER))));
    }
    l.push(Line::from(""));
    let in_hand = app.hull.carry.as_ref().and_then(|c| c.piece.part);
    let unplaced: Vec<u32> = d.unplaced().into_iter().filter(|id| Some(*id) != in_hand).collect();
    if !unplaced.is_empty() {
        l.push(Line::from(Span::styled("Waiting for a body:", Style::default().fg(BAD).add_modifier(Modifier::BOLD))));
        for id in &unplaced {
            if let Some(p) = d.part(*id) {
                l.push(Line::from(Span::styled(format!(" {} (part {id})", p.kind.name().to_lowercase()), Style::default().fg(BAD))));
            }
        }
        l.push(Line::from(Span::styled("a lists them first", Style::default().fg(DIM))));
    } else if d.hull.is_none() {
        l.push(Line::from(Span::styled("Made from the parts. Change anything and it is yours: then each part you add asks to be placed.", Style::default().fg(DIM))));
    }
    f.render_widget(Paragraph::new(l).wrap(Wrap { trim: true }).block(Block::default().borders(Borders::LEFT).border_style(Style::default().fg(FAINT))), area);
}

/// The stores, beside the plate: every piece shelf by shelf with its
/// price and weight, those still on their way from Earth greyed, and the
/// one picked drawn large with what it does and what it would cost.
fn stores(f: &mut Frame, app: &App, area: Rect, sel: usize) {
    let list = app.palette();
    let sel = sel.min(list.len().saturating_sub(1));
    let ch = &challenge::ALL[app.ch];
    let cost = app.cost();
    let block = Block::default().borders(Borders::LEFT).border_style(Style::default().fg(FAINT));
    let inner = block.inner(area);
    f.render_widget(block, area);
    let w = inner.width as usize;
    let picked = list.get(sel).and_then(|e| hull::piece(e.key));
    let stamp: Vec<String> = picked.map(|p| hull::Placed { key: p.key, x: 0, y: 0, face: hull::Face::N, mirror: false, part: None }.stamp()).unwrap_or_default();
    let stamp_w = stamp.iter().map(|r| r.chars().count()).max().unwrap_or(0);
    // drawn twice as big when there is room
    let big = stamp_w * 2 <= w.saturating_sub(2) && stamp.len() * 2 <= (inner.height as usize / 3).max(4);
    let sc = if big { 2 } else { 1 };
    let show_stamp = stamp_w * sc <= w.saturating_sub(2);
    let stamp_h = if show_stamp { (stamp.len() * sc).min(10) } else { 0 };
    let detail_h = (stamp_h + 7).min(inner.height as usize / 2) as u16;
    let [title, top, bottom] = Layout::vertical([Constraint::Length(1), Constraint::Min(3), Constraint::Length(detail_h)]).areas(inner);

    // the shelves
    f.render_widget(
        Paragraph::new(Line::from(vec![Span::styled("The stores", Style::default().fg(ICE).add_modifier(Modifier::BOLD)), Span::styled(format!("  {cost} of {} cr spent", ch.budget), Style::default().fg(if cost > ch.budget { BAD } else { DIM }))])),
        title,
    );
    let mut rows: Vec<(Line, bool)> = Vec::new();
    let mut sel_row = 0;
    let mut shelf = "";
    for (i, e) in list.iter().enumerate() {
        if e.shelf != shelf {
            shelf = e.shelf;
            rows.push((Line::from(Span::styled(shelf.to_string(), Style::default().fg(if e.part.is_some() { BAD } else { AMBER }).add_modifier(Modifier::BOLD))), false));
        }
        let price = crate::stock::cost(e.key);
        let kg = hull::piece(e.key).map(|p| if p.base { hull::CHASSIS_KINDS.iter().find(|c| c.base == p.key).map(|c| c.mass).unwrap_or(0.0) } else { crate::chassis::mass_of(p.key) }).unwrap_or(0.0);
        let fresh = app.won > 0 && crate::stock::stock(e.key).is_some_and(|s| s.crate_no == app.won);
        let right = match e.locked {
            Some(n) => format!("after night {n}"),
            None if kg > 0.0 => format!("{price:>3} cr {kg:>4.1} kg"),
            None => format!("{price:>3} cr        "),
        };
        let name = if fresh { format!("{} (new)", e.label) } else { e.label.clone() };
        let room = w.saturating_sub(right.chars().count() + 3);
        let name: String = if name.chars().count() > room { name.chars().take(room.saturating_sub(1)).chain(['…']).collect() } else { name };
        let text = format!(" {name:<room$} {right} ");
        let style = if i == sel {
            Style::default().fg(Color::Black).bg(AMBER)
        } else if e.locked.is_some() {
            Style::default().fg(FAINT)
        } else if e.part.is_some() {
            Style::default().fg(BAD)
        } else if fresh {
            Style::default().fg(GOOD)
        } else {
            Style::default().fg(TEXT)
        };
        if i == sel {
            sel_row = rows.len();
        }
        rows.push((Line::from(Span::styled(text, style)), true));
    }
    let room = top.height as usize;
    let start = if rows.len() <= room { 0 } else { sel_row.saturating_sub(room / 2).min(rows.len() - room) };
    let shown: Vec<Line> = rows.into_iter().skip(start).take(room).map(|(l, _)| l).collect();
    f.render_widget(Paragraph::new(shown), top);

    // the piece picked, large
    let Some(pc) = picked else { return };
    let e = &list[sel];
    let mut l: Vec<Line> = Vec::new();
    l.push(Line::from(""));
    let buf = f.buffer_mut();
    let ink = pc.ink.rgb();
    let accent = pc.accent;
    let y0 = bottom.y + 1;
    if show_stamp {
        let x0 = bottom.x + ((w - stamp_w * sc) / 2) as u16;
        for (dy, row) in stamp.iter().enumerate() {
            for (dx, c) in row.chars().enumerate() {
                if c == '.' {
                    continue;
                }
                let col = match accent {
                    Some((glyphs, a)) if glyphs.contains(c) => a.rgb(),
                    _ => ink,
                };
                let fg = if e.locked.is_some() { FAINT } else { Color::Rgb(col.0, col.1, col.2) };
                let glyphs = if sc == 2 { hull::magnify(c) } else { [c; 4] };
                for (k, g) in glyphs.iter().enumerate().take(sc * sc) {
                    let (x, y) = (dx * sc + k % 2, dy * sc + k / 2);
                    if y < stamp_h {
                        buf[(x0 + x as u16, y0 + y as u16)].set_char(*g).set_fg(fg);
                    }
                }
            }
        }
    }
    let info = Rect::new(bottom.x, y0 + stamp_h as u16 + u16::from(stamp_h > 0), bottom.width, bottom.height.saturating_sub(stamp_h as u16 + 2));
    let blurb = crate::stock::stock(pc.key).map(|s| s.blurb).unwrap_or("");
    l.clear();
    l.push(Line::from(Span::styled(pc.name, Style::default().fg(ICE).add_modifier(Modifier::BOLD))));
    l.push(Line::from(Span::styled(blurb, Style::default().fg(DIM))));
    let price = crate::stock::cost(pc.key);
    match e.locked {
        Some(n) => l.push(Line::from(Span::styled(format!("In {} after night {n} of the league", crate::stock::CRATES[n].title.to_lowercase()), Style::default().fg(AMBER)))),
        None => {
            // what the rover would cost with it
            let with = if pc.base {
                let now = app.design.look().chassis().base;
                cost - crate::stock::cost(now) + price
            } else if !pc.body_of.is_empty() && e.part.is_none() && app.design.lua.is_none() && app.design.bot.is_none() && !app.design.parts.iter().any(|q| pc.body_of.contains(&q.kind)) {
                // nothing for it to be the body of
                l.push(Line::from(Span::styled(format!("{price} cr, the body of a {}: add one on the bench first", pc.body_of[0].name().to_lowercase()), Style::default().fg(AMBER))));
                f.render_widget(Paragraph::new(l).wrap(Wrap { trim: true }), info);
                return;
            } else if !pc.body_of.is_empty() && e.part.is_none() && app.design.lua.is_none() && app.design.bot.is_none() {
                // bought for parts that have bodies: it replaces them
                let look = app.design.look();
                look.pieces.iter().filter(|p| p.part.and_then(|id| app.design.part(id)).is_some_and(|q| pc.body_of.contains(&q.kind)) && p.key.starts_with("bumper") == pc.key.starts_with("bumper")).fold(cost, |c, p| c - crate::stock::cost(p.key) + price)
            } else {
                cost + price
            };
            let over = with > ch.budget;
            l.push(Line::from(vec![Span::styled(format!("{price} cr: "), Style::default().fg(TEXT)), Span::styled(format!("{with} of {} with it", ch.budget), Style::default().fg(if over { BAD } else { GOOD }))]));
        }
    }
    f.render_widget(Paragraph::new(l).wrap(Wrap { trim: true }), info);
}

fn bench_side(f: &mut Frame, app: &App, area: Rect) {
    let d = &app.design;
    let mut l: Vec<Line> = Vec::new();
    let live = app.sim.as_ref().map(|s| &s.rovers[0].brain);
    match app.under().and_then(|id| d.part(id)) {
        Some(p) => {
            let i = d.parts.iter().position(|q| q.id == p.id).unwrap_or(0);
            l.push(Line::from(Span::styled(p.kind.name(), Style::default().fg(cat_color(p.kind.category())).add_modifier(Modifier::BOLD))));
            l.push(Line::from(Span::styled(p.kind.summary(), Style::default().fg(DIM))));
            l.push(Line::from(""));
            if !p.kind.mounts().is_empty() {
                l.push(Line::from(format!("mount  {}", p.mount.name())));
            }
            if !p.kind.modes().is_empty() {
                l.push(Line::from(format!("mode   {}", p.kind.modes()[p.mode])));
            }
            if let Some(v) = p.kind.value() {
                l.push(Line::from(format!("{:<6} {}{}", v.label, parts::fmt_num(p.value), v.unit)));
            }
            for (k, n) in p.kind.inputs().iter().enumerate() {
                let from = d.wires.iter().find(|w| w.to == p.id && w.port == k).and_then(|w| d.part(w.from)).map(|f| f.kind.name()).unwrap_or("nothing");
                let val = live.map(|b| format!(" = {}", parts::fmt_num(b.ins[i][k]))).unwrap_or_default();
                l.push(Line::from(format!("{n:<6} from {from}{val}")));
            }
            let outs: Vec<&str> = d.wires.iter().filter(|w| w.from == p.id).filter_map(|w| d.part(w.to)).map(|t| t.kind.name()).collect();
            if p.kind.has_output() {
                l.push(Line::from(format!("out    to {}", if outs.is_empty() { "nothing yet".into() } else { outs.join(", ") })));
            }
            if let Some(b) = live {
                l.push(Line::from(Span::styled(format!("now    {}", parts::fmt_num(b.out[i])), Style::default().fg(signal_color(b.out[i])))));
            }
        }
        None => {
            if app.layout.wire_at(app.cx, app.cy).is_some() {
                l.push(Line::from(Span::styled("A wire", Style::default().fg(WIRE_IDLE).add_modifier(Modifier::BOLD))));
                l.push(Line::from(Span::styled("x removes it", Style::default().fg(DIM))));
            } else {
                l.push(Line::from(Span::styled("The bench", Style::default().fg(ICE).add_modifier(Modifier::BOLD))));
                l.push(Line::from(Span::styled("a adds a part here", Style::default().fg(DIM))));
            }
        }
    }
    l.push(Line::from(""));
    // the chassis and what sits where
    l.push(Line::from(Span::styled("The Mule", Style::default().fg(ICE).add_modifier(Modifier::BOLD))));
    for m in parts::Mount::SIDES {
        let on: Vec<&str> = d.parts.iter().filter(|p| !p.kind.mounts().is_empty() && p.mount == m).map(|p| p.kind.name()).collect();
        let all = d.parts.iter().filter(|p| p.kind == Kind::Bumper && p.mount == parts::Mount::All).count();
        let mut s = on.join(", ");
        if all > 0 {
            s = if s.is_empty() { "bumper (all)".into() } else { format!("{s}, bumper (all)") };
        }
        l.push(Line::from(vec![Span::styled(format!("{:<6}", m.name()), Style::default().fg(DIM)), Span::raw(if s.is_empty() { "-".to_string() } else { s })]));
    }
    l.push(Line::from(""));
    let ch = &challenge::ALL[app.ch];
    l.push(Line::from(Span::styled(ch.name, Style::default().fg(AMBER).add_modifier(Modifier::BOLD))));
    l.push(Line::from(Span::styled(format!("beacon: {}", ch.beacon), Style::default().fg(DIM))));
    if let Some((s, n, _)) = app.records.get(ch.id) {
        l.push(Line::from(format!("best {s:.2} s {}", stars(n))));
    }
    f.render_widget(Paragraph::new(l).wrap(Wrap { trim: true }).block(Block::default().borders(Borders::LEFT).border_style(Style::default().fg(FAINT))), area);
}

// ----------------------------------------------------------------- lua

const LUA_WORDS: [&str; 22] = ["and", "break", "do", "else", "elseif", "end", "false", "for", "function", "goto", "if", "in", "local", "nil", "not", "or", "repeat", "return", "then", "true", "until", "while"];
const LUA_API: [&str; 18] = ["bumper", "whisker", "ranger", "compass", "radar", "gauge", "ground", "time", "tracks", "gyro", "fire", "lob", "loaded", "on", "bit", "clamp", "round", "print"];

/// One line of Lua in colour: comments, strings, keywords, the rover's
/// own calls and numbers.
fn lua_line(src: &str) -> Vec<Span<'static>> {
    let mut out = Vec::new();
    let chars: Vec<char> = src.chars().collect();
    let mut i = 0;
    let mut plain = String::new();
    let flush = |plain: &mut String, out: &mut Vec<Span<'static>>| {
        if !plain.is_empty() {
            out.push(Span::styled(std::mem::take(plain), Style::default().fg(TEXT)));
        }
    };
    while i < chars.len() {
        let c = chars[i];
        if c == '-' && chars.get(i + 1) == Some(&'-') {
            flush(&mut plain, &mut out);
            out.push(Span::styled(chars[i..].iter().collect::<String>(), Style::default().fg(Color::Rgb(110, 150, 120))));
            break;
        }
        if c == '"' || c == '\'' {
            flush(&mut plain, &mut out);
            let mut j = i + 1;
            while j < chars.len() && chars[j] != c {
                j += if chars[j] == '\\' { 2 } else { 1 };
            }
            let end = (j + 1).min(chars.len());
            out.push(Span::styled(chars[i..end].iter().collect::<String>(), Style::default().fg(AMBER)));
            i = end;
            continue;
        }
        if c.is_alphabetic() || c == '_' {
            let mut j = i;
            while j < chars.len() && (chars[j].is_alphanumeric() || chars[j] == '_') {
                j += 1;
            }
            let w: String = chars[i..j].iter().collect();
            let style = if LUA_WORDS.contains(&w.as_str()) {
                Some(Style::default().fg(Color::Rgb(185, 160, 255)).add_modifier(Modifier::BOLD))
            } else if LUA_API.contains(&w.as_str()) {
                Some(Style::default().fg(Color::Rgb(90, 205, 215)))
            } else {
                None
            };
            match style {
                Some(st) => {
                    flush(&mut plain, &mut out);
                    out.push(Span::styled(w, st));
                }
                None => plain.push_str(&w),
            }
            i = j;
            continue;
        }
        if c.is_ascii_digit() {
            flush(&mut plain, &mut out);
            let mut j = i;
            while j < chars.len() && (chars[j].is_ascii_alphanumeric() || chars[j] == '.') {
                j += 1;
            }
            out.push(Span::styled(chars[i..j].iter().collect::<String>(), Style::default().fg(WIRE_ON)));
            i = j;
            continue;
        }
        plain.push(c);
        i += 1;
    }
    flush(&mut plain, &mut out);
    out
}

fn lua_view(f: &mut Frame, app: &mut App, area: Rect) {
    let [head, main, foot] = Layout::vertical([Constraint::Length(1), Constraint::Min(8), Constraint::Length(1)]).areas(area);
    let side_w = if area.width >= 90 { 34 } else { 26 };
    let [code, side] = Layout::horizontal([Constraint::Min(30), Constraint::Length(side_w)]).areas(main);
    let script = app.design.lua.clone().unwrap_or_default();
    let hs = head_spans(app, head, "Lua");
    f.render_widget(Paragraph::new(Line::from(hs)), head);
    let lines: Vec<&str> = script.lines().collect();
    let max_scroll = lines.len().saturating_sub(code.height as usize / 2) as u16;
    app.lua_scroll = app.lua_scroll.min(max_scroll);
    let width = lines.len().to_string().len().max(2);
    let body: Vec<Line> = lines
        .iter()
        .enumerate()
        .skip(app.lua_scroll as usize)
        .take(code.height as usize)
        .map(|(n, l)| {
            let mut spans = vec![Span::styled(format!("{:>width$} ", n + 1), Style::default().fg(FAINT))];
            spans.extend(lua_line(l));
            Line::from(spans)
        })
        .collect();
    f.render_widget(Paragraph::new(body), code);
    // the side: what it is, whether it loads, what it says
    let mut l = vec![Line::from(Span::styled("A rover in Lua", Style::default().fg(ICE).add_modifier(Modifier::BOLD)))];
    l.push(Line::from(Span::styled(format!("{} lines, at most {} instructions a tick", lines.len(), crate::lua::BUDGET), Style::default().fg(DIM))));
    l.push(Line::from(""));
    match app.sim.as_ref().and_then(|s| s.rovers[0].lua.as_ref()) {
        Some(lb) => {
            match &lb.error {
                Some(e) => l.push(Line::from(Span::styled(e.clone(), Style::default().fg(BAD)))),
                None => l.push(Line::from(Span::styled("Running", Style::default().fg(GOOD)))),
            }
            l.push(Line::from(""));
            l.push(Line::from(Span::styled("print()", Style::default().fg(DIM))));
            let console = lb.console.borrow();
            let room = (side.height as usize).saturating_sub(l.len() + 1);
            for line in console.iter().skip(console.len().saturating_sub(room)) {
                l.push(Line::from(line.clone()));
            }
        }
        None if app.sim.is_none() => match crate::lua::LuaBrain::new(&script) {
            Ok(_) => l.push(Line::from(Span::styled("The script loads.", Style::default().fg(GOOD)))),
            Err(e) => l.push(Line::from(Span::styled(format!("It will not load: {e}"), Style::default().fg(BAD)))),
        },
        None => {}
    }
    if app.sim.is_none() {
        l.push(Line::from(""));
        l.push(Line::from(Span::styled("e opens it in your editor ($EDITOR); save and close to come back. On a wired rover, L compiles its wiring to Lua like this.", Style::default().fg(DIM))));
    }
    f.render_widget(Paragraph::new(l).wrap(Wrap { trim: true }).block(Block::default().borders(Borders::LEFT).border_style(Style::default().fg(FAINT))), side);
    let keys: &[(&str, &str)] = if app.running() {
        &[("Tab", "arena"), ("↑↓", "scroll"), ("Space", "pause"), ("f", "faster"), ("Esc", "stop")]
    } else {
        &[("e", "edit"), ("r", "RUN"), ("↑↓ PgDn", "scroll"), ("c", "challenge"), ("n", "rename"), ("g", "garage"), ("?", "help")]
    };
    keys_line(f, foot, keys, app.msg.as_ref().map(|m| m.0.as_str()));
}

// ---------------------------------------------------------------- bots

const PROTOCOL_BRIEF: &str = "Icewire starts the program and writes \"icewire-bot 1\", the rover's name and the challenge, then \"end\"; the bot answers \"icewire-bot 1\". Then, sixty times a second, Icewire writes a block of readings:

tick 120
time 2
ranger nose 3.2 right 0.8 tail 8 left 0.6
bumper nose 0 right 0 tail 0 left 0
compass heading 90 bearing -12.5 distance 14.2
radar bearing 33 distance 5.1
charge 100
loaded pellet 1 lobber 0
speed 1.92
end

and the bot answers with any of these, then \"end\":

tracks LEFT RIGHT   each -1 to 1
gyro SPIN           -1 to 1, positive turns right
fire
lob METRES

Whatever it writes to standard error shows here during a run. A bot gets 100 ms a tick; one that goes quiet for 30 ticks in a row, or ends, is out. PROTOCOL.md has it all.";

fn bot_view(f: &mut Frame, app: &mut App, area: Rect) {
    let [head, main, foot] = Layout::vertical([Constraint::Length(1), Constraint::Min(8), Constraint::Length(1)]).areas(area);
    let side_w = if area.width >= 90 { 34 } else { 26 };
    let [doc, side] = Layout::horizontal([Constraint::Min(30), Constraint::Length(side_w)]).areas(main);
    let spec = app.design.bot.clone().expect("bot");
    let hs = head_spans(app, head, "Bot");
    f.render_widget(Paragraph::new(Line::from(hs)), head);
    let mut l = vec![
        Line::from(vec![Span::styled("runs   ", Style::default().fg(DIM)), Span::styled(spec.command.clone(), Style::default().fg(AMBER))]),
        Line::from(vec![Span::styled("in     ", Style::default().fg(DIM)), Span::raw(spec.dir.as_ref().map(|d| d.display().to_string()).unwrap_or_else(|| "the folder Icewire started in".into()))]),
        Line::from(""),
    ];
    for p in PROTOCOL_BRIEF.lines() {
        l.push(Line::from(Span::styled(p.to_string(), Style::default().fg(if p.starts_with(|c: char| c.is_ascii_lowercase()) { WIRE_ON } else { TEXT }))));
    }
    f.render_widget(Paragraph::new(l).wrap(Wrap { trim: false }).scroll((app.lua_scroll, 0)), doc);
    let mut s = vec![Line::from(Span::styled("A bot", Style::default().fg(ICE).add_modifier(Modifier::BOLD))), Line::from("")];
    match app.sim.as_ref().map(|sim| &sim.rovers[0]) {
        Some(e) => {
            match &e.bot {
                Some(b) => {
                    match &b.dead {
                        Some(why) => s.push(Line::from(Span::styled(format!("Out: {why}"), Style::default().fg(BAD)))),
                        None => s.push(Line::from(Span::styled("Running", Style::default().fg(GOOD)))),
                    }
                    if let Some(c) = &b.confused {
                        s.push(Line::from(Span::styled(format!("Did not understand: {c}"), Style::default().fg(AMBER))));
                    }
                    s.push(Line::from(""));
                    s.push(Line::from(Span::styled("standard error", Style::default().fg(DIM))));
                    if let Ok(c) = b.console.lock() {
                        let room = (side.height as usize).saturating_sub(s.len() + 1);
                        for line in c.iter().skip(c.len().saturating_sub(room)) {
                            s.push(Line::from(line.clone()));
                        }
                    }
                }
                None => {
                    if let Some(ev) = app.sim.as_ref().and_then(|sim| sim.events.iter().find(|e| e.1.contains("will not start"))) {
                        s.push(Line::from(Span::styled(ev.1.clone(), Style::default().fg(BAD))));
                    }
                }
            }
        }
        None => s.push(Line::from(Span::styled("r starts it in the arena. e edits its command (the .bot file) in your editor. icewire --tournament pits bots against each other with nobody watching.", Style::default().fg(DIM)))),
    }
    f.render_widget(Paragraph::new(s).wrap(Wrap { trim: true }).block(Block::default().borders(Borders::LEFT).border_style(Style::default().fg(FAINT))), side);
    let keys: &[(&str, &str)] = if app.running() { &[("Tab", "arena"), ("Space", "pause"), ("f", "faster"), ("Esc", "stop")] } else { &[("r", "RUN"), ("e", "edit"), ("↑↓", "scroll"), ("c", "challenge"), ("n", "rename"), ("g", "garage"), ("?", "help")] };
    keys_line(f, foot, keys, app.msg.as_ref().map(|m| m.0.as_str()));
}

// --------------------------------------------------------------- arena

/// The arena's scale: cells per meter across and down (a tile is a
/// meter; cells are about twice as tall as wide), Braille dots per meter.
#[derive(Clone, Copy)]
struct Scale {
    tw: i32,
    th: i32,
    dpm: f64,
}

impl Scale {
    /// `zoom` times the old 4 by 2 cells a tile.
    fn new(zoom: i32) -> Scale {
        Scale { tw: 4 * zoom, th: 2 * zoom, dpm: 8.0 * zoom as f64 }
    }
}

fn arena(f: &mut Frame, app: &App, area: Rect) {
    let Some(sim) = &app.sim else { return };
    let [main, feed, foot] = Layout::vertical([Constraint::Min(8), Constraint::Length(2), Constraint::Length(1)]).areas(area);
    let side_w = if area.width >= 90 { 28 } else { 24 };
    let [view, side] = Layout::horizontal([Constraint::Min(30), Constraint::Length(side_w)]).areas(main);
    let zoom = crate::app::ZOOMS[app.zoom];
    draw_map(f.buffer_mut(), sim, view, zoom, camera(app, sim, view, zoom));
    arena_side(f, app, sim, side);
    if app.versus > 0 {
        versus_card(f, app, sim, view);
    }
    let ev: Vec<Line> = sim.events.iter().rev().take(2).map(|(t, m)| Line::from(vec![Span::styled(format!(" {:>6.1}s ", *t as f64 / 60.0), Style::default().fg(DIM)), Span::raw(m.clone())])).collect();
    f.render_widget(Paragraph::new(ev), feed);
    let keys: &[(&str, &str)] = if app.replay.is_some() {
        &[("Space", "pause"), (".", "step"), ("←→", "skip 5 s"), ("f", "faster"), ("z", "zoom"), ("r", "from the start"), ("Esc", "leave")]
    } else {
        &[("Space", "pause"), (".", "step"), ("f", "faster"), ("z", "zoom"), ("Tab", "live wiring"), ("r", "again"), ("Esc", "stop")]
    };
    keys_line(f, foot, keys, app.msg.as_ref().map(|m| m.0.as_str()));
}

/// How far your rover may stray from the middle of the view before the
/// camera follows, as a share of the view each way: small turns and
/// wobbles leave the world standing still.
const SLACK: f64 = 0.09;

/// Where the arena's camera was when it was last drawn.
#[derive(Clone, Copy)]
pub struct Camera {
    /// The zoom and view size the place is for.
    key: (i32, u16, u16),
    at: (f64, f64),
    /// How far it looks towards the other rover: 0 yours, 1 the middle.
    share: f64,
    tick: u32,
}

/// Where the arena's view starts, in cells and fractions of one. It rests
/// while the rover is near the middle and follows at the edge of that; the
/// floor is drawn at the nearest whole cell, the rovers against the exact
/// place, so a rover the camera follows sits still on screen.
fn camera(app: &App, sim: &Sim, view: Rect, zoom: i32) -> (f64, f64) {
    let sc = Scale::new(zoom);
    let (tw, th) = (sc.tw as f64, sc.th as f64);
    let a = &sim.arena;
    let me = &sim.rovers[0].rover;
    let (vw, vh) = (view.width as f64, view.height as f64);
    // on your rover; with another rover near enough to show both, towards
    // the middle of the two, swinging over a second and a half at most
    let was = app.camera.get();
    let (mut fx, mut fy) = (me.x, me.y);
    let mut share = 0.0;
    if let Some(o) = sim.rovers.get(1).map(|e| &e.rover) {
        let margin = 1.4;
        let room_x = (vw / tw - margin).max(0.0);
        let room_y = (vh / th - margin).max(0.0);
        let fit = ((o.x - me.x).abs() / room_x).max((o.y - me.y).abs() / room_y);
        share = if o.fell.is_some() { 0.0 } else { ((1.15 - fit) / 0.3).clamp(0.0, 1.0) };
        if let Some(c) = was {
            let step = sim.tick.abs_diff(c.tick) as f64 / 90.0;
            share = share.clamp(c.share - step, c.share + step);
        }
        fx += (o.x - me.x) / 2.0 * share;
        fy += (o.y - me.y) / 2.0 * share;
    }
    let key = (zoom, view.width, view.height);
    let last = was.filter(|c| c.key == key).map(|c| c.at);
    let follow = |last: Option<f64>, focus: f64, view: f64, map: f64| -> f64 {
        if map <= view {
            return -((view - map) / 2.0).floor();
        }
        let centred = focus - (view / 2.0).floor();
        let slack = (view * SLACK).floor();
        last.map_or(centred, |l| l.clamp(centred - slack, centred + slack)).clamp(0.0, map - view)
    };
    let at = (follow(last.map(|l| l.0), fx * tw, vw, a.w as f64 * tw), follow(last.map(|l| l.1), fy * th, vh, a.h as f64 * th));
    app.camera.set(Some(Camera { key, at, share, tick: sim.tick }));
    at
}

/// A place in the arena moved by what the floor's whole cells leave over,
/// on a fine grid so a rover standing still on screen never flickers.
fn against(pos: f64, cam: f64, scale: i32) -> f64 {
    let cells = pos * scale as f64 - (cam - cam.round());
    ((cells * 64.0).round() / 64.0 + 0.004) / scale as f64
}

fn draw_map(buf: &mut Buffer, sim: &Sim, view: Rect, zoom: i32, cam: (f64, f64)) {
    let (ox, oy) = (cam.0.round() as i32, cam.1.round() as i32);
    let sc = Scale::new(zoom);
    let (tw, th, dpm) = (sc.tw, sc.th, sc.dpm);
    let a = &sim.arena;
    let me = &sim.rovers[0].rover;
    let (mw, mh) = (a.w * tw, a.h * th);
    let (vw, vh) = (view.width as i32, view.height as i32);
    let ring = a.ring;
    for sy in 0..vh {
        for sx in 0..vw {
            let (cx, cy) = (sx + ox, sy + oy);
            let cell = &mut buf[(view.x + sx as u16, view.y + sy as u16)];
            if cx < 0 || cy < 0 || cx >= mw || cy >= mh {
                cell.set_char(' ').set_bg(Color::Reset);
                continue;
            }
            let (tx, ty) = (cx.div_euclid(tw), cy.div_euclid(th));
            if a.window.get((ty * a.w + tx) as usize).copied().unwrap_or(false) {
                // the long window: night sky, and Jupiter's bands across the middle
                let sky = Color::Rgb(10, 12, 26);
                if cy % th == th - 1 {
                    cell.set_char('▄').set_fg(WALL_EDGE).set_bg(sky);
                } else {
                    let span = mw as f64;
                    let f = cx as f64 / span;
                    if (0.35..0.65).contains(&f) {
                        let bands = [Color::Rgb(225, 195, 150), Color::Rgb(185, 130, 90), Color::Rgb(235, 215, 180), Color::Rgb(200, 90, 60)];
                        let k = ((f - 0.35) * 40.0) as usize;
                        cell.set_char('▀').set_fg(bands[k % 3]).set_bg(bands[(k + 1) % 3]);
                        if k == 7 {
                            cell.set_bg(bands[3]);
                        }
                    } else {
                        cell.set_char(if (cx * 7 + 3) % 11 == 0 { '·' } else { ' ' }).set_fg(DIM).set_bg(sky);
                    }
                }
                continue;
            }
            if a.solid(tx, ty) {
                // walls: lit edge where they face open floor
                let open_below = !a.solid(tx, ty + 1) && cy % th == th - 1;
                let (wall, edge) = if sim.ch.outside { (RIDGE, RIDGE_EDGE) } else { (WALL, WALL_EDGE) };
                cell.set_char(if open_below { '▄' } else { ' ' }).set_fg(edge).set_bg(wall);
                continue;
            }
            let i = (ty * a.w + tx) as usize;
            let (wx, wy) = ((cx as f64 + 0.5) / tw as f64, (cy as f64 + 0.5) / th as f64);
            if let Some((rx, ry, rr)) = ring
                && (wx - rx).powi(2) + (wy - ry).powi(2) > rr * rr
            {
                cell.set_char(if (cx + cy * 3) % 7 == 0 { '~' } else { ' ' }).set_fg(Color::Rgb(40, 60, 85)).set_bg(SLUSH);
                continue;
            }
            // outside, a passed checkpoint is just ground again
            if a.cp[i] > 0 && !(sim.ch.outside && (a.cp[i] as usize) <= me.next_cp) {
                let k = a.cp[i] as usize;
                let next = me.next_cp + 1;
                let (ch, col) = if k == next {
                    ('·', AMBER)
                } else if k < next {
                    (' ', FAINT)
                } else {
                    ('·', DIM)
                };
                cell.set_char(ch).set_fg(col);
                if sim.ch.outside {
                    cell.set_bg(if a.ground[i] == Ground::Glaze { GLAZE } else { OPEN_ICE });
                }
                // the checkpoint number in its middle tile
                if k >= next && cx % tw == tw / 4 && cy % th == th / 4 {
                    let cen = a.cp_centres[k - 1];
                    if (cen.0 - (tx as f64 + 0.5)).abs() < 0.6 && (cen.1 - (ty as f64 + 0.5)).abs() < 0.6 {
                        cell.set_char(char::from_digit(k as u32, 10).unwrap_or('?')).set_fg(if k == next { AMBER } else { DIM });
                    }
                }
                continue;
            }
            if a.exit[i] {
                cell.set_char('░').set_fg(GOOD);
                continue;
            }
            // the ground outside: speckled drifts, glints on glaze, rubble
            let grain = (cx.wrapping_mul(73) ^ cy.wrapping_mul(151)).wrapping_mul(37).rem_euclid(101);
            // looked up a little to one side, cell by cell, so the edges
            // of a drift are ragged and not steps
            let off = |k: i32| ((grain * k).rem_euclid(97) as f64 / 97.0 - 0.5) * 0.7;
            let (nx, ny) = (wx + off(31), wy + off(57));
            let near = if a.solid(nx.floor() as i32, ny.floor() as i32) { a.ground[i] } else { a.ground_at(nx, ny) };
            match near {
                Ground::Ice => {}
                Ground::Snow => {
                    cell.set_char(if grain < 14 { '·' } else if grain < 20 { '∙' } else { ' ' }).set_fg(Color::Rgb(135, 150, 170)).set_bg(Color::Rgb(44, 52, 66));
                    continue;
                }
                Ground::Glaze => {
                    let glint = (cx + cy * 2).rem_euclid(19) == 0 && grain < 60;
                    cell.set_char(if glint { '╱' } else { ' ' }).set_fg(Color::Rgb(70, 135, 165)).set_bg(GLAZE);
                    continue;
                }
                Ground::Rough => {
                    cell.set_char(if grain < 22 { '▴' } else if grain < 36 { '^' } else { ' ' }).set_fg(Color::Rgb(125, 120, 115)).set_bg(Color::Rgb(30, 29, 31));
                    continue;
                }
            }
            // a faint mark at each tile corner, so the floor shows movement
            let corner = zoom > 1 && cx % tw == 0 && cy % th == 0;
            cell.set_char(if corner { '·' } else { ' ' }).set_fg(FAINT).set_bg(if sim.ch.outside { OPEN_ICE } else { Color::Reset });
        }
    }
    let mut dots = Dots::new(view);
    let to_dot = |x: f64, y: f64| (x * dpm - (ox * 2) as f64, y * dpm - (oy * 4) as f64);
    // the same for what moves with the rovers
    let moving = |x: f64, y: f64| to_dot(against(x, cam.0, tw), against(y, cam.1, th));
    // the ring's edge
    if let Some((rx, ry, rr)) = ring {
        let n = 240;
        for k in 0..n {
            let t = k as f64 / n as f64 * geom::TAU;
            let (x, y) = to_dot(rx + rr * geom::cos(t), ry + rr * geom::sin(t));
            dots.set(x.round() as i32, y.round() as i32, ICE);
        }
    }
    // trails
    for (n, e) in sim.rovers.iter().enumerate() {
        let col = if n == 0 { Color::Rgb(50, 95, 115) } else { Color::Rgb(110, 65, 45) };
        for (k, (x, y)) in e.rover.trail.iter().enumerate() {
            if k % 2 == 0 {
                let (x, y) = to_dot(*x, *y);
                dots.set(x as i32, y as i32, col);
            }
        }
    }
    // sensor beams
    for b in &sim.beams {
        let (x0, y0) = moving(b.x0, b.y0);
        let (x1, y1) = moving(b.x1, b.y1);
        dots.line(x0, y0, x1, y1, Color::Rgb(150, 120, 60), 2);
    }
    dots.render(buf);
    // rovers, then shots over them
    for (n, e) in sim.rovers.iter().enumerate() {
        if e.rover.fell.is_some_and(|t| sim.tick > t + 30) {
            continue;
        }
        let mut r = e.rover.clone();
        (r.x, r.y) = (against(r.x, cam.0, tw), against(r.y, cam.1, th));
        draw_rover(buf, view, sc, (ox, oy), RoverLook { sketch: &e.sketch, design: &e.design, brain: Some(&e.brain), team: n, tick: sim.tick }, &r);
    }
    let mut dots = Dots::new(view);
    // pellets, with a short tail
    for p in &sim.pellets {
        let (x, y) = moving(p.x, p.y);
        let (tx, ty) = moving(p.x - p.vx * 0.05, p.y - p.vy * 0.05);
        dots.line(tx, ty, x, y, if p.owner == 0 { Color::Rgb(200, 245, 255) } else { Color::Rgb(255, 200, 170) }, 1);
    }
    // lobs: a shadow on the ground and the ball above it, highest midway
    for l in &sim.lobs {
        let t = l.t as f64 / l.flight as f64;
        let (gx, gy) = (l.x0 + (l.x1 - l.x0) * t, l.y0 + (l.y1 - l.y0) * t);
        let (sx, sy) = moving(gx, gy);
        dots.set(sx as i32, sy as i32, DIM);
        let lift = 4.0 * t * (1.0 - t) * 14.0 * zoom as f64;
        let (bx, by) = (sx as i32, (sy - lift) as i32);
        for dy in 0..zoom.max(2) {
            for dx in 0..zoom.max(2) {
                dots.set(bx + dx, by + dy, Color::Rgb(230, 240, 255));
            }
        }
        let (tx, ty) = to_dot(l.x1, l.y1);
        dots.set(tx as i32, ty as i32, Color::Rgb(150, 70, 70));
    }
    // splashes and sparks
    for &(x, y, t, big) in &sim.splashes {
        let age = sim.tick.saturating_sub(t) as f64;
        let rmax = if big { crate::sim::LOB_SPLASH } else { 0.25 };
        let rr = rmax * (age / 12.0).min(1.0);
        if age > 18.0 {
            continue;
        }
        let (cx, cy) = to_dot(x, y);
        let n = if big { 24 } else { 8 };
        for k in 0..n {
            let a = k as f64 / n as f64 * geom::TAU;
            dots.set((cx + geom::cos(a) * rr * dpm).round() as i32, (cy + geom::sin(a) * rr * dpm).round() as i32, if big { Color::Rgb(220, 235, 255) } else { AMBER });
        }
    }
    dots.render(buf);
    // other rovers out of view: an arrow on the edge pointing at them
    for e in sim.rovers.iter().skip(1) {
        let r = &e.rover;
        if r.fell.is_some() {
            continue;
        }
        let (x, y) = ((r.x * tw as f64) as i32 - ox, (r.y * th as f64) as i32 - oy);
        if x >= 0 && y >= 0 && x < vw && y < vh {
            continue;
        }
        let (cxv, cyv) = (vw as f64 / 2.0, vh as f64 / 2.0);
        let (dx, dy) = (x as f64 - cxv, (y as f64 - cyv) * 2.0);
        let ang = geom::heading_of(dx, dy).to_degrees().rem_euclid(360.0);
        let arrow = ['↑', '↗', '→', '↘', '↓', '↙', '←', '↖'][((ang + 22.5) / 45.0) as usize % 8];
        let (ex, ey) = (x.clamp(0, vw - 1), y.clamp(0, vh - 1));
        buf[(view.x + ex as u16, view.y + ey as u16)].set_char(arrow).set_fg(THEM);
    }
}

/// The paint under one cell, in its four quarters.
type Quads = [Option<(u8, u8, u8)>; 4];

/// What a rover looks like and, while it runs, what its parts are doing.
#[derive(Clone, Copy)]
struct RoverLook<'a> {
    sketch: &'a crate::hull::Sketch,
    design: &'a crate::design::Design,
    brain: Option<&'a crate::brain::Brain>,
    /// 0 for the player's rover (its outline in your colour), else theirs.
    team: usize,
    /// The sim's tick, for the flash when hit.
    tick: u32,
}

/// One rover, drawn from its sketch: paint in quadrant blocks, Braille
/// lines over the paint, and its key pieces as glyphs on top.
fn draw_rover(buf: &mut Buffer, view: Rect, sc: Scale, (ox, oy): (i32, i32), look: RoverLook, r: &crate::sim::Rover) {
    use std::collections::HashMap;
    let sk = look.sketch;
    let (n, tick) = (look.team, look.tick);
    let rgb = |c: (u8, u8, u8)| Color::Rgb(c.0, c.1, c.2);
    let stalled = r.stalled.is_some();
    let flash = r.hit_at.is_some_and(|t| tick < t + 6);
    let team = if n == 0 { ME } else { THEM };
    let ink = |i: crate::hull::Ink| -> Color {
        if flash {
            Color::Rgb(255, 255, 255)
        } else if stalled {
            Color::Rgb(80, 88, 96)
        } else if i == crate::hull::Ink::Hull {
            team
        } else {
            rgb(i.rgb())
        }
    };
    // a part at work lights its piece: a sensor reading something, a gun
    // just fired
    let working = |part: Option<u32>| -> Option<bool> {
        let id = part?;
        let brain = look.brain?;
        let i = look.design.parts.iter().position(|p| p.id == id)?;
        let kind = look.design.parts[i].kind;
        Some(match kind {
            crate::parts::Kind::PelletGun => r.reload_pellet + 8 > crate::sim::PELLET_RELOAD,
            crate::parts::Kind::Lobber => r.reload_lob + 12 > crate::sim::LOB_RELOAD,
            _ => brain.out.get(i).is_some_and(|v| *v != 0.0),
        })
    };
    let lit = |c: Color, on: Option<bool>| -> Color {
        match (on, c) {
            (Some(true), _) if !stalled => Color::Rgb(255, 255, 235),
            (Some(false), Color::Rgb(r, g, b)) => Color::Rgb((r as u16 * 3 / 4) as u8, (g as u16 * 3 / 4) as u8, (b as u16 * 3 / 4) as u8),
            _ => c,
        }
    };
    let dull = |c: (u8, u8, u8)| if stalled { ((c.0 as u16 / 3 + 25) as u8, (c.1 as u16 / 3 + 28) as u8, (c.2 as u16 / 3 + 32) as u8) } else { c };
    let (s, c) = (geom::sin(r.h), geom::cos(r.h));
    // world offset from the rover to its own meters, and back
    let to_local = |dx: f64, dy: f64| (dx * c + dy * s, dx * s - dy * c);
    let to_world = |lx: f64, ly: f64| (r.x + lx * c + ly * s, r.y + lx * s - ly * c);
    let (tw, th) = (sc.tw as f64, sc.th as f64);
    let (vw, vh) = (view.width as i32, view.height as i32);
    let in_view = |x: i32, y: i32| x >= 0 && y >= 0 && x < vw && y < vh;
    let reach = sk.reach;
    let (x0, x1) = (((r.x - reach) * tw) as i32 - ox - 1, ((r.x + reach) * tw) as i32 - ox + 1);
    let (y0, y1) = (((r.y - reach) * th) as i32 - oy - 1, ((r.y + reach) * th) as i32 - oy + 1);
    // paint, four samples a cell
    let mut paint: HashMap<(i32, i32), Quads> = HashMap::new();
    for y in y0..=y1 {
        for x in x0..=x1 {
            if !in_view(x, y) {
                continue;
            }
            let mut q = [None; 4];
            for (i, (qx, qy)) in [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)].into_iter().enumerate() {
                let wx = (x + ox) as f64 + qx;
                let wy = (y + oy) as f64 + qy;
                let (lx, ly) = to_local(wx / tw - r.x, wy / th - r.y);
                // scorch marks darken the paint where hits landed
                let burnt = r.scorch.iter().any(|&(sx, sy)| (sx - lx).powi(2) + (sy - ly).powi(2) < 0.0036);
                q[i] = sk.paint_at(lx, ly).map(dull).map(|c| if burnt { ((c.0 as u16 * 2 / 5) as u8, (c.1 as u16 * 2 / 5) as u8, (c.2 as u16 * 2 / 5) as u8) } else { c });
            }
            if q.iter().any(|v| v.is_some()) {
                paint.insert((x, y), q);
            }
        }
    }
    // Braille lines, and barrels as glyphs where a glyph has their angle
    let mut dots: HashMap<(i32, i32), (u8, Color)> = HashMap::new();
    let mut glyphs: HashMap<(i32, i32), (char, Color)> = HashMap::new();
    let heading = r.h.to_degrees().rem_euclid(360.0);
    let barrel_glyph = [(0.0, '║'), (26.57, '╱'), (90.0, '═'), (153.43, '╲'), (180.0, '║'), (206.57, '╱'), (270.0, '═'), (333.43, '╲'), (360.0, '║')]
        .into_iter()
        .find(|(a, _)| (heading - a).abs() <= 8.0)
        .map(|(_, g)| g);
    for l in &sk.lines {
        let (ax, ay) = to_world(l.from.0, l.from.1);
        let (bx, by) = to_world(l.to.0, l.to.1);
        let len = ((bx - ax).hypot(by - ay) * sc.dpm * 2.0).ceil().max(1.0) as i32;
        let col = lit(ink(l.ink), working(l.part));
        if l.barrel && sc.tw >= 8 && barrel_glyph.is_some() {
            let g = barrel_glyph.unwrap_or('║');
            for k in 0..=len {
                let t = k as f64 / len as f64;
                let (wx, wy) = (ax + (bx - ax) * t, ay + (by - ay) * t);
                let cell = ((wx * tw).floor() as i32 - ox, (wy * th).floor() as i32 - oy);
                glyphs.insert(cell, (g, col));
            }
            continue;
        }
        for k in 0..=len {
            let t = k as f64 / len as f64;
            let (wx, wy) = (ax + (bx - ax) * t, ay + (by - ay) * t);
            let dx = (wx * sc.dpm).floor() as i32 - ox * 2;
            let dy = (wy * sc.dpm).floor() as i32 - oy * 4;
            const BITS: [[u8; 4]; 2] = [[0x01, 0x02, 0x04, 0x40], [0x08, 0x10, 0x20, 0x80]];
            let cell = dots.entry((dx.div_euclid(2), dy.div_euclid(4))).or_insert((0, col));
            cell.0 |= BITS[dx.rem_euclid(2) as usize][dy.rem_euclid(4) as usize];
            cell.1 = col;
        }
    }
    // rolling treads: ticks across each track, moving as it rolls
    if sc.tw >= 8 {
        let tick_col = ink(crate::hull::Ink::Wheel);
        for &([l, t, rr, b], left, feet) in &sk.tracks {
            let odo = r.odo[if left { 0 } else { 1 }];
            if feet == crate::hull::HOVER {
                // a hover skirt: spray dots round its edge, creeping round
                // as the fan pushes
                let edge = [(l, t, rr, t), (rr, t, rr, b), (rr, b, l, b), (l, b, l, t)];
                let per: f64 = edge.iter().map(|&(a, b2, c, d)| (c - a).hypot(d - b2)).sum();
                let gap = 0.06;
                let mut s = odo.rem_euclid(gap);
                while s < per {
                    let mut at = s;
                    for &(ax, ay, bx, by) in &edge {
                        let len = (bx - ax).hypot(by - ay);
                        if at <= len {
                            let f = at / len.max(1e-9);
                            let (wx, wy) = to_world(ax + (bx - ax) * f, ay + (by - ay) * f);
                            let dx = (wx * sc.dpm).floor() as i32 - ox * 2;
                            let dy = (wy * sc.dpm).floor() as i32 - oy * 4;
                            const BITS: [[u8; 4]; 2] = [[0x01, 0x02, 0x04, 0x40], [0x08, 0x10, 0x20, 0x80]];
                            let cell = dots.entry((dx.div_euclid(2), dy.div_euclid(4))).or_insert((0, tick_col));
                            cell.0 |= BITS[dx.rem_euclid(2) as usize][dy.rem_euclid(4) as usize];
                            break;
                        }
                        at -= len;
                    }
                    s += gap;
                }
                continue;
            }
            if feet > 0 {
                // legs: a foot at the outer edge for each, swinging fore and
                // aft as the side walks, neighbours out of step
                let outer = if left { l } else { rr };
                let len = t - b;
                let swing = len / (feet as f64 * 3.0);
                for i in 0..feet {
                    let mid = b + len * (i as f64 + 0.5) / feet as f64;
                    let phase = odo * 40.0 + if i % 2 == 0 { 0.0 } else { std::f64::consts::PI };
                    let y = mid + swing * crate::geom::sin(phase);
                    for (fx, fy) in [(outer, y), (outer + if left { 0.012 } else { -0.012 }, y)] {
                        let (wx, wy) = to_world(fx, fy);
                        let dx = (wx * sc.dpm).floor() as i32 - ox * 2;
                        let dy = (wy * sc.dpm).floor() as i32 - oy * 4;
                        const BITS: [[u8; 4]; 2] = [[0x01, 0x02, 0x04, 0x40], [0x08, 0x10, 0x20, 0x80]];
                        let cell = dots.entry((dx.div_euclid(2), dy.div_euclid(4))).or_insert((0, tick_col));
                        cell.0 |= BITS[dx.rem_euclid(2) as usize][dy.rem_euclid(4) as usize];
                    }
                }
                continue;
            }
            let gap = 0.09;
            let phase = odo.rem_euclid(gap);
            let mut y = b + phase;
            while y <= t {
                let (ax, ay) = to_world(l, y);
                let (bx, by) = to_world(rr, y);
                let n = ((bx - ax).hypot(by - ay) * sc.dpm * 2.0).ceil().max(1.0) as i32;
                for k in 0..=n {
                    let f = k as f64 / n as f64;
                    let (wx, wy) = (ax + (bx - ax) * f, ay + (by - ay) * f);
                    let dx = (wx * sc.dpm).floor() as i32 - ox * 2;
                    let dy = (wy * sc.dpm).floor() as i32 - oy * 4;
                    const BITS: [[u8; 4]; 2] = [[0x01, 0x02, 0x04, 0x40], [0x08, 0x10, 0x20, 0x80]];
                    let cell = dots.entry((dx.div_euclid(2), dy.div_euclid(4))).or_insert((0, tick_col));
                    cell.0 |= BITS[dx.rem_euclid(2) as usize][dy.rem_euclid(4) as usize];
                }
                y += gap;
            }
        }
    }
    // key pieces: a glyph each, spread out when two want one cell; too
    // small to read when zoomed out
    if sc.tw >= 8 {
        for &(lx, ly, g, i, part) in &sk.glyphs {
            let (wx, wy) = to_world(lx, ly);
            let (fx, fy) = (wx * tw - ox as f64, wy * th - oy as f64);
            let mut at = (fx.floor() as i32, fy.floor() as i32);
            if glyphs.contains_key(&at) {
                let mut best = None;
                for dy in -1..=1 {
                    for dx in -1..=1 {
                        let p = (at.0 + dx, at.1 + dy);
                        if glyphs.contains_key(&p) {
                            continue;
                        }
                        let d = (p.0 as f64 + 0.5 - fx).powi(2) + ((p.1 as f64 + 0.5 - fy) * 2.0).powi(2);
                        if best.is_none_or(|(bd, _)| d < bd) {
                            best = Some((d, p));
                        }
                    }
                }
                match best {
                    Some((_, p)) => at = p,
                    None => continue,
                }
            }
            glyphs.insert(at, (g, lit(ink(i), working(part))));
        }
    }
    // compose, cell by cell
    let mut cells: Vec<(i32, i32)> = paint.keys().chain(dots.keys()).chain(glyphs.keys()).copied().filter(|&(x, y)| in_view(x, y)).collect();
    cells.sort_unstable();
    cells.dedup();
    for (x, y) in cells {
        let q = paint.get(&(x, y)).copied().unwrap_or([None; 4]);
        let mut counts: Vec<((u8, u8, u8), usize)> = Vec::new();
        for v in q.iter().flatten() {
            match counts.iter_mut().find(|(c, _)| c == v) {
                Some(e) => e.1 += 1,
                None => counts.push((*v, 1)),
            }
        }
        counts.sort_by(|a, b| b.1.cmp(&a.1));
        let under = counts.first().filter(|_| q.iter().flatten().count() >= 2).map(|(c, _)| rgb(*c));
        let cell = &mut buf[(view.x + x as u16, view.y + y as u16)];
        if let Some((g, col)) = glyphs.get(&(x, y)) {
            cell.set_char(*g).set_fg(*col);
            if let Some(b) = under {
                cell.set_bg(b);
            }
        } else if let Some((bits, col)) = dots.get(&(x, y)) {
            cell.set_char(char::from_u32(0x2800 + *bits as u32).unwrap_or(' ')).set_fg(*col);
            if let Some(b) = under {
                cell.set_bg(b);
            }
        } else if let Some(&(top, _)) = counts.first() {
            // quadrant blocks: the commonest paint in front, the next behind
            let mask: usize = q.iter().enumerate().filter(|(_, v)| **v == Some(top)).map(|(i, _)| 1 << i).sum();
            const QUAD: [char; 16] = [' ', '▘', '▝', '▀', '▖', '▌', '▞', '▛', '▗', '▚', '▐', '▜', '▄', '▙', '▟', '█'];
            if mask == 15 {
                // a whole cell of paint is its background, so sparks and
                // shots drawn over it keep it
                cell.set_char(' ').set_bg(rgb(top));
            } else {
                cell.set_char(QUAD[mask]).set_fg(rgb(top));
                if let Some(&(second, _)) = counts.get(1) {
                    cell.set_bg(rgb(second));
                }
            }
        }
    }
}

/// Before a fight: both rovers in their bodies, turning, with what they
/// are and weigh.
fn versus_card(f: &mut Frame, app: &App, sim: &Sim, view: Rect) {
    let w = view.width.min(76);
    let h = view.height.min(17);
    let area = Rect::new(view.x + (view.width - w) / 2, view.y + (view.height - h) / 2, w, h);
    f.render_widget(Clear, area);
    let block = Block::default().borders(Borders::ALL).border_type(BorderType::Rounded).border_style(Style::default().fg(AMBER)).title(Span::styled(format!(" {} ", sim.ch.name), Style::default().fg(AMBER).add_modifier(Modifier::BOLD)));
    let inner = block.inner(area);
    f.render_widget(block, area);
    let [top, foot] = Layout::vertical([Constraint::Min(4), Constraint::Length(1)]).areas(inner);
    let [left, mid, right] = Layout::horizontal([Constraint::Fill(1), Constraint::Length(6), Constraint::Fill(1)]).areas(top);
    f.render_widget(Paragraph::new(Line::from(Span::styled("vs", Style::default().fg(AMBER).add_modifier(Modifier::BOLD)))).alignment(ratatui::layout::Alignment::Center), Rect::new(mid.x, mid.y + mid.height / 2, mid.width, 1));
    for (n, side) in [(0usize, left), (1usize, right)] {
        let Some(e) = sim.rovers.get(n) else { continue };
        let b = &e.build;
        let col = if n == 0 { ME } else { THEM };
        let [pic, text] = Layout::vertical([Constraint::Min(3), Constraint::Length(3)]).areas(side);
        let zoom = if pic.height >= 8 && pic.width >= 22 { 4 } else { 2 };
        let sc = Scale::new(zoom);
        let mut r = crate::sim::Rover::new(pic.width as f64 / 2.0 / sc.tw as f64, pic.height as f64 / 2.0 / sc.th as f64, 0.0);
        let turn = app.frame as f64 * 0.02;
        r.h = if n == 0 { turn } else { -turn + geom::TAU / 2.0 }.rem_euclid(geom::TAU);
        draw_rover(f.buffer_mut(), pic, sc, (0, 0), RoverLook { sketch: &e.sketch, design: &e.design, brain: None, team: n, tick: 0 }, &r);
        // its weapons: wired parts, or (Lua and bots) what its hull carries
        let armed: Vec<&str> = if e.design.parts.is_empty() {
            e.design.look().pieces.iter().flat_map(|p| p.piece().body_of.iter()).filter(|k| k.category() == Category::Weapon).map(|k| k.name()).collect()
        } else {
            e.design.parts.iter().filter(|p| p.kind.category() == Category::Weapon).map(|p| p.kind.name()).collect()
        };
        let l = vec![
            Line::from(Span::styled(e.design.name.clone(), Style::default().fg(col).add_modifier(Modifier::BOLD))),
            Line::from(Span::styled(format!("{}, mass {:.0}", b.chassis, b.mass), Style::default().fg(DIM))),
            Line::from(Span::styled(if armed.is_empty() { "unarmed".to_string() } else { armed.join(", ").to_lowercase() }, Style::default().fg(DIM))),
        ];
        f.render_widget(Paragraph::new(l).alignment(ratatui::layout::Alignment::Center), text);
    }
    f.render_widget(Paragraph::new(Line::from(Span::styled("any key starts it, Esc calls it off", Style::default().fg(DIM)))).alignment(ratatui::layout::Alignment::Center), foot);
}

fn bar(v: f64, w: usize) -> String {
    // a centred bar from -1 to 1
    let half = w / 2;
    let n = ((v.abs() * half as f64).round() as usize).min(half);
    let mut s = vec!['·'; w];
    for k in 0..n {
        if v > 0.0 {
            s[half + k] = '█';
        } else {
            s[half - 1 - k] = '█';
        }
    }
    s.into_iter().collect()
}

fn arena_side(f: &mut Frame, app: &App, sim: &Sim, area: Rect) {
    let ch = sim.ch;
    let e = &sim.rovers[0];
    let r = &e.rover;
    let mut l = vec![Line::from(Span::styled(ch.name, Style::default().fg(AMBER).add_modifier(Modifier::BOLD)))];
    let tcol = if sim.secs() > ch.limit - 10.0 { BAD } else { TEXT };
    l.push(Line::from(vec![Span::styled("Clock  ", Style::default().fg(DIM)), Span::styled(format!("{:5.1} / {} s", sim.secs(), ch.limit), Style::default().fg(tcol))]));
    match ch.goal {
        Goal::Race => {
            let n = sim.arena.cp_centres.len();
            l.push(Line::from(vec![Span::styled("Passed ", Style::default().fg(DIM)), Span::raw(format!("{} of {n} checkpoints", r.next_cp))]));
            if let Some(o) = sim.rovers.get(1) {
                l.push(Line::from(vec![Span::styled("       ", Style::default().fg(DIM)), Span::styled(format!("{} {} of {n}", o.design.name, o.rover.next_cp), Style::default().fg(THEM))]));
            }
        }
        Goal::Maze => {
            let (bx, by) = sim.beacon(0);
            let dist = ((bx - r.x).powi(2) + (by - r.y).powi(2)).sqrt();
            l.push(Line::from(vec![Span::styled(if ch.outside { "Relay  " } else { "Hatch  " }, Style::default().fg(DIM)), Span::raw(format!("{dist:.1} m away"))]));
        }
        Goal::Sumo => {
            let (cx, cy, rr) = sim.arena.ring.unwrap_or((0.0, 0.0, 1.0));
            let edge = |r: &crate::sim::Rover| rr - ((r.x - cx).powi(2) + (r.y - cy).powi(2)).sqrt();
            l.push(Line::from(vec![Span::styled("Edge   ", Style::default().fg(DIM)), Span::raw(format!("you {:.1} m", edge(r).max(0.0)))]));
            if let Some(o) = sim.rovers.get(1) {
                l.push(Line::from(vec![Span::styled("       ", Style::default().fg(DIM)), Span::styled(format!("{} {:.1} m", o.design.name, edge(&o.rover).max(0.0)), Style::default().fg(THEM))]));
            }
        }
        Goal::Battle => {
            let w = (area.width as usize).saturating_sub(14).clamp(5, 13);
            for (n, e) in sim.rovers.iter().enumerate() {
                let c = e.rover.charge;
                let filled = ((c / crate::sim::CHARGE) * w as f64).round() as usize;
                let bar: String = "█".repeat(filled) + &"·".repeat(w - filled.min(w));
                let name: String = if n == 0 && app.replay.is_none() { "You".to_string() } else { e.design.name.chars().take(8).collect() };
                let col = if c < 30.0 { BAD } else if n == 0 { ME } else { THEM };
                l.push(Line::from(vec![Span::styled(format!("{name:<9}"), Style::default().fg(DIM)), Span::styled(bar, Style::default().fg(col)), Span::raw(format!(" {c:.0}"))]));
            }
        }
    }
    if let Some((s, n, _)) = app.records.get(ch.id) {
        l.push(Line::from(vec![Span::styled("Best   ", Style::default().fg(DIM)), Span::raw(format!("{s:.2} s {}", stars(n)))]));
    }
    if app.replay.is_some() {
        l.push(Line::from(""));
        l.push(Line::from(Span::styled("A replay", Style::default().fg(ICE).add_modifier(Modifier::BOLD))));
        for (n, e) in sim.rovers.iter().enumerate() {
            l.push(Line::from(Span::styled(e.design.name.clone(), Style::default().fg(if n == 0 { ME } else { THEM }))));
        }
        let state = if app.paused { "paused" } else { "" };
        l.push(Line::from(""));
        l.push(Line::from(Span::styled(format!("x{}  {state}", SPEEDS[app.speed]), Style::default().fg(AMBER))));
        f.render_widget(Paragraph::new(l).wrap(Wrap { trim: true }).block(Block::default().borders(Borders::LEFT).border_style(Style::default().fg(FAINT))), area);
        return;
    }
    l.push(Line::from(""));
    l.push(Line::from(Span::styled(e.design.name.clone(), Style::default().fg(ME).add_modifier(Modifier::BOLD))));
    l.push(Line::from(vec![Span::styled("Speed  ", Style::default().fg(DIM)), Span::raw(format!("{:.1} m/s", r.speed()))]));
    l.push(Line::from(vec![Span::styled("Facing ", Style::default().fg(DIM)), Span::raw(format!("{:.0}°", r.heading_deg()))]));
    if ch.outside {
        l.push(Line::from(vec![Span::styled("On     ", Style::default().fg(DIM)), Span::raw(sim.arena.ground_at(r.x, r.y).name())]));
    }
    if let Some(b) = &e.bot {
        l.push(Line::from(""));
        match &b.dead {
            Some(why) => l.push(Line::from(Span::styled(format!("out: {why}"), Style::default().fg(BAD)))),
            None => l.push(Line::from(Span::styled("bot", Style::default().fg(DIM)))),
        }
        if let Ok(c) = b.console.lock() {
            for line in c.iter().rev().take(4).collect::<Vec<_>>().into_iter().rev() {
                l.push(Line::from(Span::styled(line.chars().take(area.width as usize).collect::<String>(), Style::default().fg(TEXT))));
            }
        }
    }
    if let Some(lb) = &e.lua {
        l.push(Line::from(""));
        match &lb.error {
            Some(err) => l.push(Line::from(Span::styled(err.chars().take(area.width as usize * 2).collect::<String>(), Style::default().fg(BAD)))),
            None => l.push(Line::from(Span::styled("Lua", Style::default().fg(DIM)))),
        }
        for line in lb.console.borrow().iter().rev().take(4).collect::<Vec<_>>().into_iter().rev() {
            l.push(Line::from(Span::styled(line.chars().take(area.width as usize).collect::<String>(), Style::default().fg(TEXT))));
        }
    }
    let sensors: Vec<(usize, &Part)> = e.design.parts.iter().enumerate().filter(|(_, p)| p.kind.category() == Category::Sensor).collect();
    if !sensors.is_empty() {
        l.push(Line::from(""));
        for (i, p) in sensors.iter().take(6) {
            let what = match p.kind {
                Kind::Compass => parts::COMPASS_MODES[p.mode].to_string(),
                Kind::Sounder => parts::SOUNDER_MODES[p.mode].to_string(),
                Kind::Radar => parts::RADAR_MODES[p.mode].to_string(),
                Kind::Gauge => "charge".to_string(),
                _ => p.mount.name().to_string(),
            };
            let v = e.brain.out[*i];
            l.push(Line::from(vec![Span::styled(format!("{:<8}{:<9}", p.kind.name(), what), Style::default().fg(DIM)), Span::styled(parts::fmt_num(v), Style::default().fg(signal_color(v)))]));
        }
    }
    l.push(Line::from(""));
    let w = (area.width as usize).saturating_sub(10).clamp(6, 16);
    for (name, v) in [("Left  ", r.drive.left), ("Right ", r.drive.right), ("Gyro  ", r.drive.gyro)] {
        l.push(Line::from(vec![Span::styled(name, Style::default().fg(DIM)), Span::styled(bar(v, w), Style::default().fg(signal_color(v)))]));
    }
    l.push(Line::from(""));
    let mut state = format!("x{}", SPEEDS[app.speed]);
    if app.paused {
        state.push_str("  paused");
    }
    l.push(Line::from(Span::styled(state, Style::default().fg(AMBER))));
    f.render_widget(Paragraph::new(l).block(Block::default().borders(Borders::LEFT).border_style(Style::default().fg(FAINT))), area);
}

// -------------------------------------------------------------- popups

fn centered(area: Rect, w: u16, h: u16) -> Rect {
    let w = w.min(area.width);
    let h = h.min(area.height);
    Rect::new(area.x + (area.width - w) / 2, area.y + (area.height - h) / 2, w, h)
}

fn result_card(f: &mut Frame, app: &App, r: &RunResult, area: Rect) {
    let ch = &challenge::ALL[app.ch];
    let rect = if r.crate_in.is_some() { centered(area, 60, 16) } else { centered(area, 46, 9) };
    f.render_widget(Clear, rect);
    let mut l = vec![Line::from(Span::styled(r.text.clone(), Style::default().fg(if r.won { GOOD } else { AMBER }).add_modifier(Modifier::BOLD))), Line::from("")];
    if r.won {
        l.push(Line::from(vec![Span::styled(stars(r.stars), Style::default().fg(AMBER)), Span::raw(if r.best { "   a new best!" } else { "" })]));
        let next = match r.stars {
            1 => format!("{} {} for two stars", if ch.goal == Goal::Battle { "Win" } else { "Finish" }, ch.par_text()[0]),
            2 => format!("{} {} for three", if ch.goal == Goal::Battle { "Win" } else { "Finish" }, ch.par_text()[1]),
            _ => "Hana will want to see that wiring".to_string(),
        };
        l.push(Line::from(Span::styled(next, Style::default().fg(DIM))));
    } else {
        l.push(Line::from(Span::styled("Tab shows the wiring as it was when it ended.", Style::default().fg(DIM))));
    }
    if let Some(n) = r.crate_in {
        let c = &crate::stock::CRATES[n];
        l.push(Line::from(""));
        l.push(Line::from(Span::styled(format!("A crate from Earth: {}", c.title.to_lowercase()), Style::default().fg(ICE).add_modifier(Modifier::BOLD))));
        l.push(Line::from(Span::styled(c.note, Style::default().fg(TEXT))));
        let names: Vec<&str> = crate::stock::in_crate(n).iter().map(|p| p.name).collect();
        l.push(Line::from(Span::styled(format!("New in the stores: {}", names.join(", ")), Style::default().fg(GOOD))));
    }
    l.push(Line::from(""));
    let enter = if r.story { " the story goes on   " } else { " back to the bench   " };
    l.push(Line::from(vec![Span::styled("Enter", Style::default().fg(AMBER)), Span::raw(enter), Span::styled("R", Style::default().fg(AMBER)), Span::raw(" run again")]));
    f.render_widget(Paragraph::new(l).wrap(Wrap { trim: true }).block(frame_block(ch.name)).centered(), rect);
}

fn popup(f: &mut Frame, app: &App, p: &Popup, area: Rect) {
    match p {
        Popup::Add { sel } => {
            let lib = crate::app::library();
            let h = (lib.len() as u16 + 6).min(area.height.saturating_sub(2));
            let rect = centered(area, 70, h);
            f.render_widget(Clear, rect);
            let mut l = Vec::new();
            let mut last = None;
            for (i, k) in lib.iter().enumerate() {
                if last != Some(k.category()) {
                    l.push(Line::from(Span::styled(k.category().name(), Style::default().fg(cat_color(k.category())).add_modifier(Modifier::BOLD))));
                    last = Some(k.category());
                }
                let room = app.design.room_for(*k).is_ok();
                let style = if i == *sel {
                    Style::default().bg(Color::Rgb(40, 60, 85)).add_modifier(Modifier::BOLD)
                } else {
                    Style::default()
                };
                let fg = if room { TEXT } else { FAINT };
                l.push(Line::from(vec![Span::styled(format!("  {:<12}", k.name()), style.fg(fg)), Span::styled(k.summary(), Style::default().fg(DIM))]));
            }
            // keep the chosen part in view
            let at = lib.iter().take(*sel + 1).fold((0u16, None), |(n, last), k| (n + 1 + (last != Some(k.category())) as u16, Some(k.category()))).0;
            let inner_h = rect.height.saturating_sub(2);
            let scroll = at.saturating_sub(inner_h);
            f.render_widget(Paragraph::new(l).scroll((scroll, 0)).block(frame_block("Add a part")), rect);
        }
        Popup::Edit { id, field, typed } => {
            let Some(part) = app.design.part(*id) else { return };
            let fields = App::edit_fields(part.kind);
            let rect = centered(area, 52, fields.len() as u16 + 6);
            f.render_widget(Clear, rect);
            let mut l = vec![Line::from(Span::styled(part.kind.summary(), Style::default().fg(DIM))), Line::from("")];
            for (i, name) in fields.iter().enumerate() {
                let val = match *name {
                    "mount" => part.mount.name().to_string(),
                    "mode" => part.kind.modes()[part.mode].to_string(),
                    _ => {
                        let spec = part.kind.value().expect("value");
                        if i == *field && !typed.is_empty() { format!("{typed}_") } else { format!("{}{}", parts::fmt_num(part.value), spec.unit) }
                    }
                };
                let label = if *name == "value" { part.kind.value().map(|v| v.label).unwrap_or("value") } else { name };
                let sel = i == *field;
                let style = if sel { Style::default().fg(Color::Black).bg(AMBER) } else { Style::default().fg(TEXT) };
                l.push(Line::from(vec![Span::styled(format!("  {label:<7}"), Style::default().fg(DIM)), Span::styled(format!(" ◂ {val} ▸ "), style)]));
            }
            l.push(Line::from(""));
            l.push(Line::from(Span::styled("←→ change  ↑↓ field  type a number  Enter done", Style::default().fg(DIM))));
            f.render_widget(Paragraph::new(l).block(frame_block(part.kind.name())), rect);
        }
        Popup::Name { buf, new } => {
            let rect = centered(area, 40, 5);
            f.render_widget(Clear, rect);
            let l = vec![Line::from(""), Line::from(vec![Span::raw("  "), Span::styled(format!("{buf}_"), Style::default().fg(AMBER))])];
            f.render_widget(Paragraph::new(l).block(frame_block(if *new { "Name the new rover" } else { "Rename the rover" })), rect);
        }
        Popup::Port { to, sel, .. } => {
            let Some(t) = app.design.part(*to) else { return };
            let ins = t.kind.inputs();
            let rect = centered(area, 36, ins.len() as u16 + 4);
            f.render_widget(Clear, rect);
            let mut l = vec![Line::from(Span::styled("Into which input?", Style::default().fg(DIM)))];
            for (i, n) in ins.iter().enumerate() {
                let used = app.design.wire_into(t.id, i).is_some();
                let style = if i == *sel { Style::default().fg(Color::Black).bg(AMBER) } else { Style::default().fg(TEXT) };
                l.push(Line::from(Span::styled(format!("  {n}{}", if used { " (replaces its wire)" } else { "" }), style)));
            }
            f.render_widget(Paragraph::new(l).block(frame_block(t.kind.name())), rect);
        }
        Popup::Delete { stem } => {
            let rect = centered(area, 44, 5);
            f.render_widget(Clear, rect);
            let l = vec![Line::from(""), Line::from(format!("  Delete rovers/{stem}.rover?  y / n"))];
            f.render_widget(Paragraph::new(l).block(frame_block("Delete")), rect);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    fn screen_text(app: &mut App, w: u16, h: u16) -> String {
        let mut t = Terminal::new(TestBackend::new(w, h)).unwrap();
        t.draw(|f| draw(f, app)).unwrap();
        let buf = t.backend().buffer();
        let mut s = String::new();
        for y in 0..h {
            for x in 0..w {
                s.push_str(buf[(x, y)].symbol());
            }
            s.push('\n');
        }
        s
    }

    /// The screen in true colour, for eyes: ICEWIRE_SNAP=folder cargo test
    /// arena_snapshots -- --ignored, then tools/looks/ansi2png.py.
    fn screen_ansi(app: &mut App, w: u16, h: u16) -> String {
        let mut t = Terminal::new(TestBackend::new(w, h)).unwrap();
        t.draw(|f| draw(f, app)).unwrap();
        let buf = t.backend().buffer();
        let mut s = String::new();
        for y in 0..h {
            for x in 0..w {
                let c = &buf[(x, y)];
                if let Color::Rgb(r, g, b) = c.fg {
                    s.push_str(&format!("\x1b[38;2;{r};{g};{b}m"));
                }
                if let Color::Rgb(r, g, b) = c.bg {
                    s.push_str(&format!("\x1b[48;2;{r};{g};{b}m"));
                }
                s.push_str(c.symbol());
                s.push_str("\x1b[0m");
            }
            s.push('\n');
        }
        s
    }

    #[test]
    #[ignore]
    fn arena_snapshots() {
        let Ok(dir) = std::env::var("ICEWIRE_SNAP") else { return };
        let mut app = App::new(false);
        for (rover, ch) in [(crate::design::KETTLE, "dome"), (crate::design::COMET, "ring-hall")] {
            app.design = crate::design::Design::from_text(rover).unwrap();
            app.ch = challenge::by_id(ch).unwrap();
            app.screen = Screen::Bench;
            app.run();
            let mut shot = 0;
            for t in 1..=600 {
                app.tick();
                if (500..=600).contains(&t) && t % 10 == 0 {
                    // the first corner: rovers at in-between angles
                    std::fs::write(format!("{dir}/{ch}-turn-{t}.ansi"), screen_ansi(&mut app, 120, 36)).unwrap();
                }
                if t % 100 == 0 {
                    for z in 0..crate::app::ZOOMS.len() {
                        app.zoom = z;
                        std::fs::write(format!("{dir}/{ch}-{shot:02}-z{}.ansi", crate::app::ZOOMS[z]), screen_ansi(&mut app, 120, 36)).unwrap();
                    }
                    app.zoom = 0;
                    shot += 1;
                }
            }
            app.stop();
        }
    }

    /// How much the arena shakes: how often the camera moves, and how
    /// often the player's rover snaps on screen (more than half a cell in
    /// a frame) while driving at under half a cell a frame. cargo test
    /// --release shake_table -- --ignored --nocapture
    #[test]
    #[ignore]
    fn shake_table() {
        for (rover, ch) in [(crate::design::COMET, "ring-hall"), (crate::design::COMET, "mirror"), (crate::design::COMET, "long-way-home"), (crate::design::SLEET, "dish-farm"), (crate::design::SLEET, "dome"), (crate::design::COMET, "plug")] {
            for z in 0..crate::app::ZOOMS.len() {
                let mut app = App::new(false);
                app.design = crate::design::Design::from_text(rover).unwrap();
                app.ch = challenge::by_id(ch).unwrap();
                app.screen = Screen::Bench;
                app.run();
                app.versus = 0;
                app.zoom = z;
                let zoom = crate::app::ZOOMS[z];
                let (tw, th) = ((4 * zoom) as f64, (2 * zoom) as f64);
                let view = Rect::new(0, 0, 92, 33);
                let (mut frames, mut moves, mut snaps, mut old_snaps, mut old_moves) = (0, 0, 0, 0, 0);
                // floor camera, rover on screen, the same before this fix
                type Seen = ((f64, f64), (f64, f64), (f64, f64), (f64, f64));
                let mut last: Option<Seen> = None;
                while app.result.is_none() && frames < 2400 {
                    app.tick();
                    let sim = app.sim.as_ref().unwrap();
                    let c = camera(&app, sim, view, zoom);
                    let r = &sim.rovers[0].rover;
                    let floor = (c.0.round(), c.1.round());
                    let on = (against(r.x, c.0, 4 * zoom) * tw - floor.0, against(r.y, c.1, 2 * zoom) * th - floor.1);
                    // following exactly, in whole cells, as it was
                    let whole = |p: f64, v: f64, m: f64| if m <= v { 0.0 } else { (p.floor() - (v / 2.0).floor()).clamp(0.0, m - v) };
                    let was = (whole(r.x * tw, 92.0, sim.arena.w as f64 * tw), whole(r.y * th, 33.0, sim.arena.h as f64 * th));
                    let was_on = (r.x * tw - was.0, r.y * th - was.1);
                    if let Some((lf, lo, lw, lwo)) = last {
                        let snap = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).abs() > 0.5 || (a.1 - b.1).abs() > 0.5;
                        moves += (lf != floor) as i32;
                        old_moves += (lw != was) as i32;
                        let slow = r.vx.abs() * tw / 60.0 < 0.5 && r.vy.abs() * th / 60.0 < 0.5;
                        snaps += (slow && snap(on, lo)) as i32;
                        old_snaps += (slow && snap(was_on, lwo)) as i32;
                    }
                    last = Some((floor, on, was, was_on));
                    frames += 1;
                }
                let pc = |n: i32| n as f64 * 100.0 / frames as f64;
                println!("shake {ch:<14} z{zoom}: camera moves {:>4.1}% of frames (following exactly {:>4.1}%), rover snaps {snaps:>3} times ({old_snaps:>3})", pc(moves), pc(old_moves));
            }
        }
    }

    #[test]
    fn a_followed_rover_sits_still_on_screen() {
        let mut app = App::new(false);
        app.design = crate::design::Design::from_text(crate::design::COMET).unwrap();
        app.ch = challenge::by_id("ring-hall").unwrap();
        app.screen = Screen::Bench;
        app.run();
        let view = Rect::new(0, 0, 60, 24);
        let mut seen = std::collections::HashSet::new();
        for t in 0..420 {
            app.tick();
            let sim = app.sim.as_ref().unwrap();
            let c = camera(&app, sim, view, 4);
            // once it is following along the first straight
            if t >= 300 {
                let r = &sim.rovers[0].rover;
                assert!(r.vx > 1.0 && c.0 > 0.0);
                seen.insert((((against(r.x, c.0, 16)) * 16.0 - c.0.round()) * 64.0).round() as i64);
            }
        }
        assert_eq!(seen.len(), 1, "{seen:?}");
    }

    /// Every course outside, the league list and the longer lists.
    #[test]
    #[ignore]
    fn outside_snapshots() {
        let Ok(dir) = std::env::var("ICEWIRE_SNAP") else { return };
        let mut app = App::new(false);
        for ch in ["landing-field", "mirror", "ridge", "plug", "dish-farm", "long-way-home"] {
            app.design = crate::design::Design::from_text(if ch == "dish-farm" { crate::design::SLEET } else { crate::design::COMET }).unwrap();
            app.ch = challenge::by_id(ch).unwrap();
            app.screen = Screen::Bench;
            app.run();
            if app.versus > 0 {
                app.versus = 40;
                std::fs::write(format!("{dir}/{ch}-versus.ansi"), screen_ansi(&mut app, 120, 36)).unwrap();
                app.versus = 0;
            }
            for _ in 0..240 {
                app.tick();
            }
            for z in 0..crate::app::ZOOMS.len() {
                app.zoom = z;
                std::fs::write(format!("{dir}/{ch}-z{}.ansi", crate::app::ZOOMS[z]), screen_ansi(&mut app, 120, 36)).unwrap();
            }
            app.zoom = 0;
            for _ in 0..1500 {
                app.tick();
            }
            std::fs::write(format!("{dir}/{ch}-late.ansi"), screen_ansi(&mut app, 180, 60)).unwrap();
            app.stop();
        }
        app.won = 9;
        app.league_sel = 8;
        app.sel = 12;
        app.lib_sel = 20;
        app.chapter = Some(12);
        for (s, name) in [(Screen::League, "league"), (Screen::Challenges, "challenges"), (Screen::Library, "library"), (Screen::Story, "story")] {
            app.screen = s;
            app.sel = 12;
            std::fs::write(format!("{dir}/{name}.ansi"), screen_ansi(&mut app, 80, 24)).unwrap();
        }
    }

    #[test]
    #[ignore]
    fn hull_snapshots() {
        use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
        let Ok(dir) = std::env::var("ICEWIRE_SNAP") else { return };
        let key = |app: &mut App, c: KeyCode| app.key(KeyEvent::new_with_kind(c, KeyModifiers::NONE, KeyEventKind::Press));
        let mut app = App::new(false);
        app.design = crate::design::Design::from_text(crate::design::NIGHTJAR).unwrap();
        app.relayout();
        app.screen = Screen::Bench;
        app.won = 3;
        key(&mut app, KeyCode::Char('b'));
        std::fs::write(format!("{dir}/hull-big.ansi"), screen_ansi(&mut app, 140, 56)).unwrap();
        std::fs::write(format!("{dir}/hull-wide.ansi"), screen_ansi(&mut app, 160, 42)).unwrap();
        std::fs::write(format!("{dir}/hull-tab.ansi"), screen_ansi(&mut app, 100, 30)).unwrap();
        key(&mut app, KeyCode::Char('a'));
        for _ in 0..9 {
            key(&mut app, KeyCode::Down);
        }
        std::fs::write(format!("{dir}/stores-big.ansi"), screen_ansi(&mut app, 140, 56)).unwrap();
        for _ in 0..12 {
            key(&mut app, KeyCode::Down);
        }
        std::fs::write(format!("{dir}/stores-small.ansi"), screen_ansi(&mut app, 100, 30)).unwrap();
        key(&mut app, KeyCode::Esc);
        // a piece in hand: the gauge, moved towards the radar
        let g = app.design.look().pieces.iter().find(|p| p.key == "gauge").unwrap().clone();
        app.hull.cx = g.x + 1;
        app.hull.cy = g.y + 1;
        key(&mut app, KeyCode::Enter);
        for _ in 0..4 {
            key(&mut app, KeyCode::Down);
        }
        std::fs::write(format!("{dir}/hull-carry.ansi"), screen_ansi(&mut app, 100, 30)).unwrap();
        key(&mut app, KeyCode::Esc);
        key(&mut app, KeyCode::Char('a'));
        key(&mut app, KeyCode::Down);
        std::fs::write(format!("{dir}/hull-palette.ansi"), screen_ansi(&mut app, 100, 30)).unwrap();
        key(&mut app, KeyCode::Esc);
        key(&mut app, KeyCode::Char('p'));
        std::fs::write(format!("{dir}/hull-paint.ansi"), screen_ansi(&mut app, 100, 30)).unwrap();
        key(&mut app, KeyCode::Char('p'));
        // drawing by hand: a name and a star on the hull
        app.hull.cx = 15;
        app.hull.cy = 13;
        key(&mut app, KeyCode::Char('g'));
        for c in "NJ-7".chars() {
            key(&mut app, KeyCode::Char(c));
        }
        for _ in 0..38 {
            key(&mut app, KeyCode::Tab);
        }
        key(&mut app, KeyCode::Char(' '));
        key(&mut app, KeyCode::PageUp);
        key(&mut app, KeyCode::PageUp);
        key(&mut app, KeyCode::PageUp);
        key(&mut app, KeyCode::PageUp);
        key(&mut app, KeyCode::PageUp);
        key(&mut app, KeyCode::PageUp);
        key(&mut app, KeyCode::PageUp);
        key(&mut app, KeyCode::PageUp);
        key(&mut app, KeyCode::Enter);
        std::fs::write(format!("{dir}/hull-ink.ansi"), screen_ansi(&mut app, 100, 30)).unwrap();
        key(&mut app, KeyCode::Esc);
        key(&mut app, KeyCode::Char('b'));
        std::fs::write(format!("{dir}/bench-wide.ansi"), screen_ansi(&mut app, 160, 42)).unwrap();
        // a run on a wide screen, the live wiring and the live hull
        app.screen = Screen::Bench;
        app.design = crate::design::Design::from_text(crate::design::KETTLE).unwrap();
        app.relayout();
        app.ch = challenge::by_id("laundry").unwrap();
        app.run();
        for _ in 0..150 {
            app.tick();
        }
        app.arena_view = false;
        std::fs::write(format!("{dir}/live-wide.ansi"), screen_ansi(&mut app, 160, 42)).unwrap();
        app.stop();
        // the lesson's beat on the body, at the recording size
        let mut l = App::new(true);
        l.lesson_start();
        while l.lesson.as_ref().is_some_and(|x| crate::lesson::BEATS[x.beat].title != "Its body") {
            l.key(KeyEvent::new_with_kind(KeyCode::Right, KeyModifiers::NONE, KeyEventKind::Press));
        }
        for _ in 0..200 {
            l.tick();
        }
        std::fs::write(format!("{dir}/lesson-body.ansi"), screen_ansi(&mut l, 100, 30)).unwrap();
        // the three chassis, in the hull and in the arena
        for (n, c) in crate::hull::CHASSIS_KINDS.iter().enumerate() {
            let mut a = App::new(false);
            let mut d = crate::design::Design::from_text(crate::design::NIGHTJAR).unwrap();
            let mut h = d.look();
            h.set_chassis(c, &d);
            d.hull = Some(h);
            a.design = d;
            a.relayout();
            a.screen = Screen::Bench;
            a.hull.focus = true;
            std::fs::write(format!("{dir}/chassis-{n}-hull.ansi"), screen_ansi(&mut a, 100, 30)).unwrap();
            a.hull.focus = false;
            a.ch = challenge::by_id("dome").unwrap();
            a.run();
            for _ in 0..80 {
                a.tick();
            }
            std::fs::write(format!("{dir}/chassis-{n}-arena.ansi"), screen_ansi(&mut a, 100, 30)).unwrap();
        }
        // every drive, in the hull (big) and walking or rolling in the arena
        for key in ["pods", "legs", "spider", "hover"] {
            let mut a = App::new(false);
            let mut d = crate::design::Design::from_text(crate::design::SPROCKET).unwrap();
            let mut h = d.look();
            for p in h.pieces.iter_mut().filter(|p| p.key == "tread") {
                p.key = key;
            }
            d.hull = Some(h);
            a.design = d;
            a.relayout();
            a.screen = Screen::Bench;
            a.hull.focus = true;
            std::fs::write(format!("{dir}/drive-{key}-hull.ansi"), screen_ansi(&mut a, 140, 56)).unwrap();
            a.hull.focus = false;
            a.ch = challenge::by_id("boiler-room").unwrap();
            a.run();
            for step in 0..3 {
                for _ in 0..(if step == 0 { 120 } else { 6 }) {
                    a.tick();
                }
                std::fs::write(format!("{dir}/drive-{key}-arena-{step}.ansi"), screen_ansi(&mut a, 100, 30)).unwrap();
            }
        }
        // the versus card before a fight
        let mut v = App::new(false);
        v.design = crate::design::Design::from_text(crate::design::KETTLE).unwrap();
        v.screen = Screen::Bench;
        v.ch = challenge::by_id("dome").unwrap();
        v.run();
        for _ in 0..30 {
            v.tick();
        }
        std::fs::write(format!("{dir}/versus.ansi"), screen_ansi(&mut v, 100, 30)).unwrap();
        // the garage: a turning rover at 100x30, its plate at 120x45
        app.garage = [crate::design::NIGHTJAR, crate::design::KETTLE, crate::design::COMET]
            .iter()
            .map(|t| crate::store::Stored { stem: "x".into(), design: crate::design::Design::from_text(t).map_err(|e| e.to_string()) })
            .collect();
        app.screen = Screen::Garage;
        app.sel = 0;
        app.frame = 40;
        std::fs::write(format!("{dir}/garage.ansi"), screen_ansi(&mut app, 100, 30)).unwrap();
        std::fs::write(format!("{dir}/garage-tall.ansi"), screen_ansi(&mut app, 120, 45)).unwrap();
    }

    #[test]
    fn every_screen_draws_at_both_sizes() {
        for (w, h) in [(100, 30), (80, 24)] {
            let mut app = App::new(false);
            app.chapter = Some(3);
            for s in [Screen::Title, Screen::League, Screen::Story, Screen::Garage, Screen::Challenges, Screen::Library, Screen::Help, Screen::Bench] {
                app.screen = s;
                let text = screen_text(&mut app, w, h);
                assert!(!text.trim().is_empty());
            }
            app.screen = Screen::Bench;
            let text = screen_text(&mut app, w, h);
            assert!(text.contains("╭Compass"), "{text}");
            let wired = app.design.clone();
            app.design = crate::design::Design::from_lua(&crate::lua::compile(&wired), "x");
            let text = screen_text(&mut app, w, h);
            assert!(text.contains("Icewire rover: Homer"), "{text}");
            app.design = crate::design::Design::from_bot("icewire bot 1\nname Dodger\nrun python3 dodger.py\n", "x", None).unwrap();
            let text = screen_text(&mut app, w, h);
            assert!(text.contains("python3 dodger.py"), "{text}");
            app.design = wired;
            for ch in 0..challenge::ALL.len() {
                app.ch = ch;
                app.run();
                for _ in 0..90 {
                    app.tick();
                }
                let text = screen_text(&mut app, w, h);
                assert!(text.contains(challenge::ALL[ch].name), "{text}");
                app.arena_view = false;
                let text = screen_text(&mut app, w, h);
                assert!(text.contains("LIVE"), "{text}");
                app.arena_view = true;
            }
        }
    }
}

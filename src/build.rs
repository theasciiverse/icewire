//! The hull editor: the rover's body on its plate, pieces bought from the
//! stores (`stock`), placed, moved, mirrored and painted. A tab of its own
//! beside the wiring (b flips).

use crate::app::{App, Screen};
use crate::stock;
use crate::hull::{self, COLOURS, Colour, Face, Hull, INK_GLYPHS, LIBRARY, PLATE_H, PLATE_W, Placed};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::Rect;

/// A piece in hand: new from the palette, or picked up off the plate.
#[derive(Clone, Debug, PartialEq)]
pub struct Carry {
    pub piece: Placed,
    /// Where it was before it was picked up (None: new).
    pub was: Option<Placed>,
    /// Which of its cells the cursor holds it by.
    pub grab: (i32, i32),
    pub mouse: bool,
}

/// One line of the stores.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub key: &'static str,
    /// The part waiting for this body, for the first lines.
    pub part: Option<u32>,
    pub label: String,
    /// The shelf it sits on ("Waiting" for bodies parts still need).
    pub shelf: &'static str,
    /// The crate it comes in, when that has not come yet.
    pub locked: Option<usize>,
}

#[derive(Clone, Debug, Default)]
pub struct HullEdit {
    /// Keys go to the hull editor (and, on a narrow screen, it shows).
    pub focus: bool,
    pub cx: i32,
    pub cy: i32,
    pub carry: Option<Carry>,
    /// The palette is open, with this line picked.
    pub palette: Option<usize>,
    /// Painting, with this brush (an index into `brushes()`).
    pub paint: Option<usize>,
    /// The brush is down: moving paints.
    pub brush_down: bool,
    /// Drawing glyphs by hand: the palette glyph picked, and the colour (an
    /// index into COLOURS).
    pub ink: Option<(usize, usize)>,
    /// The paint scheme s last laid on.
    pub scheme: usize,
    /// Where the plate was last drawn: its area and the plate cell at its
    /// top left (for the mouse).
    pub area: Rect,
    pub off: (i32, i32),
    /// Plate cells drawn as 1x1 or 2x2 screen cells, as last drawn.
    pub scale: i32,
    /// z: the size picked by hand (None: as big as fits).
    pub zoom: Option<i32>,
    /// The Wiring and Hull tabs in the header, for the mouse.
    pub tabs: [Rect; 2],
}

/// Paint brushes: every colour, then scraping paint off.
pub fn brushes() -> Vec<Option<Colour>> {
    COLOURS.iter().copied().map(Some).chain([None]).collect()
}

pub fn brush_name(b: Option<Colour>) -> &'static str {
    b.map(|c| c.key()).unwrap_or("scraper")
}

impl App {
    /// The hull being built: a rover's own, made from its parts the first
    /// time it is edited.
    fn hull_mut(&mut self) -> &mut Hull {
        if self.design.hull.is_none() {
            self.design.hull = Some(Hull::auto(&self.design));
        }
        self.design.hull.as_mut().expect("hull")
    }

    /// The stores: a body for every part still without one, then every
    /// piece shelf by shelf, those still on their way from Earth marked.
    pub fn palette(&self) -> Vec<Entry> {
        let mut out = Vec::new();
        for id in self.design.unplaced() {
            let Some(p) = self.design.part(id) else { continue };
            if let Some(key) = hull::piece_for(p.kind, p.mount) {
                out.push(Entry { key, part: Some(id), label: format!("{} for the {} (part {id})", hull::piece(key).map(|q| q.name).unwrap_or(key), p.kind.name().to_lowercase()), shelf: "Waiting for a body", locked: None });
            }
        }
        for shelf in stock::SHELVES {
            for pc in LIBRARY.iter().filter(|pc| stock::shelf(pc) == shelf) {
                let locked = stock::stock(pc.key).map(|s| s.crate_no).filter(|n| *n > self.won);
                out.push(Entry { key: pc.key, part: None, label: pc.name.to_string(), shelf, locked });
            }
        }
        out
    }

    /// b: between the wiring and the hull.
    pub fn toggle_hull(&mut self) {
        self.hull.focus = !self.hull.focus;
        self.hull.palette = None;
        if self.hull.focus {
            if self.design.hull.is_none() {
                // start on the middle of the rover
                self.hull.cx = 19;
                self.hull.cy = 13;
            }
            self.say("The hull: a opens the stores, Enter picks up and puts down, p paints, z size, b back to the wiring");
        }
        log::info!("hull focus {}", self.hull.focus);
    }

    /// After a part is added on the bench: a part that needs a body on a
    /// built hull is put in hand at the spot suggested for it.
    pub fn place_new_part(&mut self, id: u32) {
        if self.design.hull.is_none() {
            return;
        }
        let Some(p) = self.design.part(id).cloned() else { return };
        if !p.kind.needs_body() {
            return;
        }
        let h = self.design.hull.as_ref().expect("hull");
        let piece = h.suggest(p.kind, p.mount, Some(id)).unwrap_or(Placed { key: hull::piece_for(p.kind, p.mount).unwrap_or("eye"), x: 19, y: 13, face: Face::of(p.mount), mirror: false, part: Some(id) });
        self.hull.cx = piece.x;
        self.hull.cy = piece.y;
        self.hull.carry = Some(Carry { piece, was: None, grab: (0, 0), mouse: false });
        self.hull.focus = true;
        self.hull.palette = None;
        self.hull.paint = None;
        self.say(format!("Place the {} on the hull: Enter here, or move it first", p.kind.name().to_lowercase()));
    }

    pub fn hull_key(&mut self, k: KeyEvent) {
        if let Some(sel) = self.hull.palette {
            return self.palette_key(k, sel);
        }
        if let Some((g, c)) = self.hull.ink {
            return self.ink_key(k, g, c);
        }
        let fast = k.modifiers.contains(KeyModifiers::SHIFT);
        let n = if fast { 4 } else { 1 };
        let step = match k.code {
            KeyCode::Left | KeyCode::Char('h') => Some((-n, 0)),
            KeyCode::Right | KeyCode::Char('l') => Some((n, 0)),
            KeyCode::Up | KeyCode::Char('k') => Some((0, -n)),
            KeyCode::Down | KeyCode::Char('j') => Some((0, n)),
            _ => None,
        };
        if let Some((dx, dy)) = step {
            self.hull.cx = (self.hull.cx + dx).clamp(0, PLATE_W - 1);
            self.hull.cy = (self.hull.cy + dy).clamp(0, PLATE_H - 1);
            self.follow_carry();
            if self.hull.paint.is_some() && self.hull.brush_down {
                self.paint_here();
            }
            return;
        }
        if let Some(b) = self.hull.paint {
            let nb = brushes().len();
            match k.code {
                KeyCode::Char(' ') => {
                    self.hull.brush_down = !self.hull.brush_down;
                    if self.hull.brush_down {
                        self.checkpoint();
                        self.paint_here();
                    }
                }
                KeyCode::Enter => {
                    self.checkpoint();
                    self.paint_here();
                }
                KeyCode::Char(']') | KeyCode::Tab => {
                    self.hull.paint = Some((b + 1) % nb);
                    self.say(format!("Brush: {}", brush_name(brushes()[(b + 1) % nb])));
                }
                KeyCode::Char('[') | KeyCode::BackTab => {
                    self.hull.paint = Some((b + nb - 1) % nb);
                    self.say(format!("Brush: {}", brush_name(brushes()[(b + nb - 1) % nb])));
                }
                KeyCode::Char('f') => {
                    self.checkpoint();
                    let (x, y, c) = (self.hull.cx, self.hull.cy, brushes()[b]);
                    self.hull_mut().fill(x, y, c);
                    self.changed();
                    self.say(format!("Filled with {}", brush_name(c)));
                }
                KeyCode::Char('s') => {
                    // the next scheme, in the brush's colour and one that
                    // stands out from it
                    let Some(a) = brushes()[b] else {
                        self.say("Pick a colour first ([ ]): the scraper has no scheme");
                        return;
                    };
                    let contrast = match a {
                        Colour::White | Colour::Ice | Colour::Amber | Colour::Grey => Colour::Navy,
                        _ => Colour::Amber,
                    };
                    self.checkpoint();
                    self.hull.scheme = (self.hull.scheme + 1) % hull::SCHEMES.len();
                    let n = self.hull.scheme;
                    self.hull_mut().scheme(n, a, contrast);
                    self.changed();
                    self.say(format!("Scheme: {} in {} and {} (s for the next)", hull::SCHEMES[n], a.key(), contrast.key()));
                }
                KeyCode::Char('i') => {
                    // pick up the colour under the cursor
                    let g = self.design.look().paint_grid();
                    let c = g[(self.hull.cy * PLATE_W + self.hull.cx) as usize];
                    if let Some(i) = brushes().iter().position(|x| *x == c) {
                        self.hull.paint = Some(i);
                        self.say(format!("Brush: {}", brush_name(c)));
                    }
                }
                KeyCode::Char('u') => self.undo(),
                KeyCode::Char('z') => self.zoom_hull(),
                KeyCode::Esc | KeyCode::Char('p') => {
                    self.hull.paint = None;
                    self.hull.brush_down = false;
                    self.say("Done painting");
                }
                _ => {}
            }
            return;
        }
        if self.hull.carry.is_some() {
            match k.code {
                KeyCode::Enter | KeyCode::Char(' ') => self.put_down(),
                KeyCode::Char('m') => self.mirror_carry(),
                KeyCode::Esc => self.cancel_carry(),
                _ => {}
            }
            return;
        }
        match k.code {
            KeyCode::Enter | KeyCode::Char(' ') => match self.piece_here() {
                Some(i) => self.pick_up(i),
                None => self.hull.palette = Some(0),
            },
            KeyCode::Char('a') | KeyCode::Insert => self.hull.palette = Some(0),
            KeyCode::Char('m') => {
                if let Some(i) = self.piece_here() {
                    self.checkpoint();
                    let h = self.hull_mut();
                    h.pieces[i].mirror = !h.pieces[i].mirror;
                    self.changed();
                }
            }
            KeyCode::Char('M') => self.mirror_copy(),
            KeyCode::Char('v') => self.swap_piece(),
            KeyCode::Char('c') => self.next_chassis(),
            KeyCode::Char('x') | KeyCode::Delete | KeyCode::Backspace => self.remove_piece(),
            KeyCode::Char('g') => {
                self.hull.ink = Some((0, COLOURS.iter().position(|c| *c == Colour::White).unwrap_or(0)));
                self.say("Drawing by hand: type to write, Tab picks a glyph and Enter stamps it, PgUp PgDn colour, Backspace rubs out, Esc done");
            }
            KeyCode::Char('p') => {
                self.hull.paint = Some(self.hull.paint.unwrap_or(1));
                self.hull.brush_down = false;
                self.say("Painting: Space brush up and down, Enter one cell, f fill, [ ] colour, i pick a colour, p done");
            }
            KeyCode::Tab | KeyCode::BackTab => self.jump_piece(k.code == KeyCode::BackTab),
            KeyCode::Char('u') => self.undo(),
            KeyCode::Char('z') => self.zoom_hull(),
            KeyCode::Char('r') | KeyCode::F(5) => self.run(),
            KeyCode::Char('b') | KeyCode::Esc => self.toggle_hull(),
            KeyCode::Char('?') | KeyCode::F(1) => self.go(Screen::Help),
            KeyCode::Char('q') => {
                self.save();
                self.go(Screen::Title);
            }
            _ => {}
        }
    }

    /// Drawing glyphs by hand: everything typed is written on the plate.
    fn ink_key(&mut self, k: KeyEvent, g: usize, c: usize) {
        let (x, y) = (self.hull.cx, self.hull.cy);
        let colour = COLOURS[c];
        let write = |app: &mut App, ch: Option<char>| {
            app.checkpoint();
            app.hull_mut().set_mark(x, y, ch.map(|ch| (ch, colour)));
            app.changed();
        };
        match k.code {
            KeyCode::Esc => {
                self.hull.ink = None;
                self.say("Done drawing");
            }
            KeyCode::Left => self.hull.cx = (x - 1).max(0),
            KeyCode::Right => self.hull.cx = (x + 1).min(PLATE_W - 1),
            KeyCode::Up => self.hull.cy = (y - 1).max(0),
            KeyCode::Down => self.hull.cy = (y + 1).min(PLATE_H - 1),
            KeyCode::Tab => self.hull.ink = Some(((g + 1) % INK_GLYPHS.len(), c)),
            KeyCode::BackTab => self.hull.ink = Some(((g + INK_GLYPHS.len() - 1) % INK_GLYPHS.len(), c)),
            KeyCode::PageDown => self.hull.ink = Some((g, (c + 1) % COLOURS.len())),
            KeyCode::PageUp => self.hull.ink = Some((g, (c + COLOURS.len() - 1) % COLOURS.len())),
            KeyCode::Enter => {
                write(self, Some(INK_GLYPHS[g]));
                self.hull.cx = (x + 1).min(PLATE_W - 1);
            }
            KeyCode::Backspace => {
                self.hull.cx = (x - 1).max(0);
                let (x, y) = (self.hull.cx, self.hull.cy);
                self.checkpoint();
                self.hull_mut().set_mark(x, y, None);
                self.changed();
            }
            KeyCode::Delete => write(self, None),
            KeyCode::Char(ch) if !ch.is_control() => {
                if ch == ' ' {
                    write(self, None);
                } else {
                    write(self, Some(ch));
                }
                self.hull.cx = (x + 1).min(PLATE_W - 1);
            }
            _ => {}
        }
    }

    fn palette_key(&mut self, k: KeyEvent, sel: usize) {
        let list = self.palette();
        let n = list.len().max(1);
        match k.code {
            KeyCode::Up | KeyCode::Char('k') => self.hull.palette = Some((sel + n - 1) % n),
            KeyCode::Down | KeyCode::Char('j') => self.hull.palette = Some((sel + 1) % n),
            KeyCode::PageUp => self.hull.palette = Some(sel.saturating_sub(8)),
            KeyCode::PageDown => self.hull.palette = Some((sel + 8).min(n - 1)),
            KeyCode::Home => self.hull.palette = Some(0),
            KeyCode::End => self.hull.palette = Some(n - 1),
            // the next shelf, and the one before
            KeyCode::Tab | KeyCode::Right | KeyCode::Char('l') => {
                let here = list.get(sel).map(|e| e.shelf);
                let next = list.iter().enumerate().skip(sel).find(|(_, e)| Some(e.shelf) != here).map(|(i, _)| i).unwrap_or(0);
                self.hull.palette = Some(next);
            }
            KeyCode::BackTab | KeyCode::Left | KeyCode::Char('h') => {
                let here = list.get(sel).map(|e| e.shelf);
                let start = list.iter().position(|e| Some(e.shelf) == here).unwrap_or(0);
                let prev = if start == 0 { list.last().map(|e| e.shelf) } else { list.get(start - 1).map(|e| e.shelf) };
                self.hull.palette = Some(list.iter().position(|e| Some(e.shelf) == prev).unwrap_or(0));
            }
            KeyCode::Esc | KeyCode::Char('a') => self.hull.palette = None,
            KeyCode::Enter | KeyCode::Char(' ') => {
                let Some(e) = list.get(sel).cloned() else { return };
                self.take(e);
            }
            _ => {}
        }
    }

    /// Enter in the stores: a chassis is fitted, a body goes to the part
    /// that needs it (or replaces the bodies of that kind), anything else
    /// comes into hand.
    fn take(&mut self, e: Entry) {
        if let Some(n) = e.locked {
            self.say(format!("The {} comes in a crate from Earth after night {n} of the league", e.label.to_lowercase()));
            return;
        }
        let pc = hull::piece(e.key).expect("stores hold library pieces");
        if pc.base {
            let Some(c) = hull::CHASSIS_KINDS.iter().find(|c| c.base == pc.key) else { return };
            self.hull.palette = None;
            if self.design.look().chassis().name == c.name {
                self.say(format!("It is a {} already", c.name));
                return;
            }
            self.fit_chassis(c);
            return;
        }
        let free = self.design.lua.is_some() || self.design.bot.is_some();
        let mut part = e.part;
        if part.is_none() && !pc.body_of.is_empty() && !free {
            // a part of this kind still waiting takes it
            part = self.design.unplaced().into_iter().find(|id| self.design.part(*id).is_some_and(|p| pc.body_of.contains(&p.kind) && hull::piece_for(p.kind, p.mount).is_some_and(|k| k.starts_with("bumper") == pc.key.starts_with("bumper"))));
            if part.is_none() {
                self.hull.palette = None;
                return self.refit_bodies(pc);
            }
        }
        self.hull.palette = None;
        let (face, mount) = match part.and_then(|id| self.design.part(id)) {
            Some(p) if !p.kind.mounts().is_empty() => (Face::of(p.mount), Some((p.kind, p.mount))),
            _ => (Face::N, None),
        };
        // a body goes where it is suggested; anything else under the cursor
        let piece = match (mount, part) {
            (Some((kind, m)), id) => self.design.look().suggest(kind, m, id).map(|p| Placed { key: e.key, ..p }),
            (None, Some(id)) => self.design.part(id).and_then(|p| self.design.look().suggest(p.kind, p.mount, Some(id))).map(|p| Placed { key: e.key, ..p }),
            _ => None,
        }
        .unwrap_or(Placed { key: e.key, x: self.hull.cx, y: self.hull.cy, face, mirror: false, part });
        self.hull.cx = piece.x;
        self.hull.cy = piece.y;
        self.hull.carry = Some(Carry { piece, was: None, grab: (0, 0), mouse: false });
        self.say(format!("{} ({} cr): move it, Enter puts it down, m mirrors, Esc drops it", pc.name, stock::cost(e.key)));
    }

    /// A body bought for parts that have one already: every body of that
    /// kind is swapped for it, where it fits (wheels for both treads).
    fn refit_bodies(&mut self, pc: &'static hull::Piece) {
        let look = self.design.look();
        let mine: Vec<usize> = look
            .pieces
            .iter()
            .enumerate()
            .filter(|(_, p)| p.part.and_then(|id| self.design.part(id)).is_some_and(|q| pc.body_of.contains(&q.kind)))
            .filter(|(_, p)| p.key.starts_with("bumper") == pc.key.starts_with("bumper"))
            .map(|(i, _)| i)
            .collect();
        if mine.is_empty() {
            let kind = pc.body_of[0].name().to_lowercase();
            self.say(if pc.key == "bumper-ring" {
                "The bumper ring is a bumper's body when it feels all round: add a bumper on the bench and set its mount to all".to_string()
            } else {
                format!("A body needs its part: add a {kind} on the bench first")
            });
            return;
        }
        if mine.iter().all(|&i| look.pieces[i].key == pc.key) {
            self.say(format!("It has the {} already", pc.name.to_lowercase()));
            return;
        }
        self.checkpoint();
        let (mut done, mut stuck) = (0, 0);
        for i in mine {
            let h = self.hull_mut();
            let old = h.pieces[i].clone();
            if old.key == pc.key {
                continue;
            }
            let new = Placed { key: pc.key, ..old.clone() };
            h.pieces.remove(i);
            let fits = h.fits(&new, None);
            h.pieces.insert(i, if fits { new } else { old });
            if fits { done += 1 } else { stuck += 1 }
        }
        self.changed();
        if done == 0 {
            self.undo();
            self.say(format!("The {} does not fit where the old body is", pc.name.to_lowercase()));
        } else if stuck > 0 {
            self.say(format!("Fitted {done} {}; {stuck} did not fit where the old one was", pc.name.to_lowercase()));
        } else {
            self.say(format!("Fitted: {} ({} cr each)", pc.name, stock::cost(pc.key)));
        }
    }

    /// z: the plate twice as big (scrolling if it must), or as it is.
    fn zoom_hull(&mut self) {
        let big = self.hull.scale < 2;
        self.hull.zoom = Some(if big { 2 } else { 1 });
        self.say(if big { "The plate twice as big (z again for the whole plate at once)" } else { "The plate as it is (z for twice as big)" });
    }

    /// The piece under the hull cursor (not the base plate).
    fn piece_here(&self) -> Option<usize> {
        // the hull as drawn: the rover's own, else the one made from its parts
        // (the same pieces in the same order hull_mut makes it)
        let h = self.design.look();
        h.piece_at(self.hull.cx, self.hull.cy).filter(|&i| !h.pieces[i].piece().base)
    }

    fn pick_up(&mut self, i: usize) {
        self.checkpoint();
        let (cx, cy) = (self.hull.cx, self.hull.cy);
        let h = self.hull_mut();
        let piece = h.pieces.remove(i);
        let grab = (cx - piece.x, cy - piece.y);
        self.hull.carry = Some(Carry { was: Some(piece.clone()), piece, grab, mouse: false });
        self.say("Picked up: move it, Enter puts it down, m mirrors, Esc puts it back");
    }

    /// Moves the piece in hand to the cursor; a body with a side turns to
    /// face the side it is over.
    fn follow_carry(&mut self) {
        let Some(c) = &mut self.hull.carry else { return };
        c.piece.x = self.hull.cx - c.grab.0;
        c.piece.y = self.hull.cy - c.grab.1;
        let Some(id) = c.piece.part else { return };
        let Some(p) = self.design.part(id) else { return };
        if p.kind.mounts().is_empty() || p.kind == crate::parts::Kind::Bumper && p.mount == crate::parts::Mount::All {
            return;
        }
        let side = hull::side_of(&c.piece);
        if p.kind.mounts().contains(&side) {
            c.piece.face = Face::of(side);
        }
    }

    fn put_down(&mut self) {
        let Some(c) = self.hull.carry.clone() else { return };
        let fits = self.hull_mut().fits(&c.piece, None);
        if !fits {
            self.say("It does not fit there: pieces cannot cover each other or leave the plate");
            return;
        }
        if c.was.is_none() {
            self.checkpoint();
        }
        // a body's side is its part's mount
        if let Some(id) = c.piece.part
            && let Some(p) = self.design.part_mut(id)
            && !p.kind.mounts().is_empty()
            && p.mount != crate::parts::Mount::All
        {
            let side = hull::side_of(&c.piece);
            if p.kind.mounts().contains(&side) && p.mount != side {
                p.mount = side;
                let msg = format!("The {} now looks {}", p.kind.name().to_lowercase(), side.name());
                self.say(msg);
            }
        }
        self.hull_mut().pieces.push(c.piece);
        self.hull.carry = None;
        self.changed();
    }

    fn cancel_carry(&mut self) {
        let Some(c) = self.hull.carry.take() else { return };
        match c.was {
            Some(was) => {
                self.hull_mut().pieces.push(was);
                if self.undo.last() == Some(&self.design) {
                    self.undo.pop();
                }
                self.say("Put back");
            }
            None => {
                if c.piece.part.is_some() {
                    self.say("Not placed: the rover will not run until it is (a in the hull lists it)");
                } else {
                    self.say("Dropped");
                }
            }
        }
    }

    fn mirror_carry(&mut self) {
        if let Some(c) = &mut self.hull.carry {
            c.piece.mirror = !c.piece.mirror;
        }
    }

    /// c: the next chassis in the stores (Mule, Skiff, Hauler), everything
    /// carried over that still fits.
    fn next_chassis(&mut self) {
        let cur = self.design.look().chassis().name;
        let kinds: Vec<&'static hull::Chassis> = hull::CHASSIS_KINDS.iter().filter(|c| c.name == cur || stock::arrived(c.base, self.won)).collect();
        if kinds.len() < 2 {
            self.say("The Mule is the only chassis on the station so far: the others come in crates from Earth");
            return;
        }
        let i = kinds.iter().position(|c| c.name == cur).unwrap_or(0);
        let next = kinds[(i + 1) % kinds.len()];
        self.fit_chassis(next);
    }

    fn fit_chassis(&mut self, next: &'static hull::Chassis) {
        self.checkpoint();
        let d = self.design.clone();
        self.hull_mut().set_chassis(next, &d);
        self.changed();
        let waiting = self.design.unplaced().len();
        let more = if waiting > 0 { format!("; {waiting} part(s) found no room and wait for a body (a)") } else { String::new() };
        self.say(format!("{}: {}{more}", next.name, next.blurb));
    }

    /// v: the piece under the cursor swapped for the next piece that can be
    /// the body of the same part (treads, wheels and skis for a track).
    fn swap_piece(&mut self) {
        let Some(i) = self.piece_here() else { return };
        let p = self.design.look().pieces[i].clone();
        let Some(kind) = p.part.and_then(|id| self.design.part(id)).map(|q| q.kind) else {
            self.say("Only a part's body has others to swap with");
            return;
        };
        let options: Vec<&'static str> = LIBRARY.iter().filter(|pc| pc.body_of.contains(&kind) && !pc.key.starts_with("bumper") && (pc.key == p.key || stock::arrived(pc.key, self.won))).map(|pc| pc.key).collect();
        if options.len() < 2 {
            self.say(format!("The {} has just the one body in the stores so far", kind.name().to_lowercase()));
            return;
        }
        let at = options.iter().position(|k| *k == p.key).unwrap_or(0);
        let next = Placed { key: options[(at + 1) % options.len()], ..p.clone() };
        self.checkpoint();
        let h = self.hull_mut();
        h.pieces.remove(i);
        if h.fits(&next, None) {
            let name = next.piece().name;
            h.pieces.insert(i, next);
            self.changed();
            self.say(format!("Swapped for: {name}"));
        } else {
            self.undo();
            self.say("The other body does not fit there");
        }
    }

    /// M: a mirrored copy of a decoration on the other side of the rover.
    fn mirror_copy(&mut self) {
        let Some(i) = self.piece_here() else {
            self.say("Put the cursor on a piece to copy it to the other side");
            return;
        };
        let p = self.design.look().pieces[i].clone();
        if p.part.is_some() {
            self.say("A part has one body; copy decorations, or add another part on the bench");
            return;
        }
        let (w, _) = p.size();
        let copy = Placed { x: PLATE_W - p.x - w, mirror: !p.mirror, ..p };
        self.checkpoint();
        let h = self.hull_mut();
        if h.fits(&copy, None) {
            h.pieces.push(copy);
            self.changed();
            self.say("Copied to the other side");
        } else {
            self.undo.pop();
            self.say("No room for it on the other side");
        }
    }

    fn remove_piece(&mut self) {
        let Some(i) = self.piece_here() else {
            self.say("Nothing here to take off (the hull plate stays)");
            return;
        };
        self.checkpoint();
        let p = self.hull_mut().pieces.remove(i);
        let what = p.piece().name.to_lowercase();
        match p.part.and_then(|id| self.design.part(id)) {
            Some(part) => {
                let m = format!("Took off the {what}: the {} has no body now, and the rover will not run until it has one", part.kind.name().to_lowercase());
                self.say(m);
            }
            None => self.say(format!("Took off the {what}")),
        }
        self.changed();
    }

    fn jump_piece(&mut self, back: bool) {
        let h = self.design.look();
        let mut at: Vec<(i32, i32)> = h.pieces.iter().filter(|p| !p.piece().base).map(|p| (p.y, p.x)).collect();
        at.sort();
        if at.is_empty() {
            return;
        }
        let cur = at.iter().position(|&(y, x)| (x, y) == (self.hull.cx, self.hull.cy));
        let n = at.len();
        let i = match (cur, back) {
            (Some(i), false) => (i + 1) % n,
            (Some(i), true) => (i + n - 1) % n,
            (None, false) => 0,
            (None, true) => n - 1,
        };
        (self.hull.cy, self.hull.cx) = at[i];
    }

    fn paint_here(&mut self) {
        let Some(b) = self.hull.paint else { return };
        let (x, y) = (self.hull.cx, self.hull.cy);
        self.hull_mut().paint_cell(x, y, brushes()[b]);
        self.changed();
    }

    pub fn hull_mouse(&mut self, m: MouseEvent) {
        let a = self.hull.area;
        let inside = m.column >= a.x && m.column < a.x + a.width && m.row >= a.y && m.row < a.y + a.height;
        let sc = self.hull.scale.max(1);
        let (x, y) = ((m.column as i32 - a.x as i32) / sc + self.hull.off.0, (m.row as i32 - a.y as i32) / sc + self.hull.off.1);
        if !inside || !(0..PLATE_W).contains(&x) || !(0..PLATE_H).contains(&y) {
            return;
        }
        self.hull.focus = true;
        self.hull.palette = None;
        self.hull.cx = x;
        self.hull.cy = y;
        match m.kind {
            MouseEventKind::Down(MouseButton::Left) => {
                if self.hull.paint.is_some() {
                    self.checkpoint();
                    self.paint_here();
                } else if self.hull.carry.is_some() {
                    self.put_down();
                } else if let Some(i) = self.piece_here() {
                    self.pick_up(i);
                    if let Some(c) = &mut self.hull.carry {
                        c.mouse = true;
                    }
                }
            }
            MouseEventKind::Drag(MouseButton::Left) => {
                if self.hull.paint.is_some() {
                    self.paint_here();
                } else {
                    self.follow_carry();
                }
            }
            MouseEventKind::Up(MouseButton::Left) => {
                if self.hull.carry.as_ref().is_some_and(|c| c.mouse) {
                    self.follow_carry();
                    let fits = self.design.look().fits(&self.hull.carry.as_ref().expect("carry").piece, None);
                    if fits { self.put_down() } else { self.cancel_carry() }
                }
            }
            MouseEventKind::Down(MouseButton::Right) => self.remove_piece(),
            MouseEventKind::Moved => self.follow_carry(),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::app::{App, Screen};
    use crate::design::{self, Design};
    use crate::hull::{Colour, PLATE_W};
    use crate::parts::{Kind, Mount};
    use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

    fn key(app: &mut App, c: KeyCode) {
        app.key(KeyEvent::new_with_kind(c, KeyModifiers::NONE, KeyEventKind::Press));
    }

    fn bench(src: &str) -> App {
        let mut app = App::new(false);
        // every crate in: the stores have it all
        app.won = crate::stock::CRATES.len();
        app.design = Design::from_text(src).unwrap();
        app.relayout();
        app.screen = Screen::Bench;
        app
    }

    #[test]
    fn move_the_turret_by_keyboard() {
        let mut app = bench(design::SPROCKET);
        key(&mut app, KeyCode::Char('b'));
        assert!(app.hull.focus);
        // the turret's middle
        let gun = app.design.look().pieces.iter().find(|p| p.key == "gun").unwrap().clone();
        app.hull.cx = gun.x + 4;
        app.hull.cy = gun.y + 9;
        key(&mut app, KeyCode::Enter);
        assert!(app.hull.carry.is_some(), "picked up");
        assert!(app.design.hull.is_some(), "the hull is the rover's own once edited");
        key(&mut app, KeyCode::Down);
        key(&mut app, KeyCode::Down);
        key(&mut app, KeyCode::Enter);
        assert!(app.hull.carry.is_none(), "put down: {:?}", app.msg);
        let moved = app.design.hull.as_ref().unwrap().pieces.iter().find(|p| p.key == "gun").unwrap();
        assert_eq!((moved.x, moved.y), (gun.x, gun.y + 2));
        key(&mut app, KeyCode::Char('u'));
        let back = app.design.hull.as_ref().map(|h| h.pieces.iter().find(|p| p.key == "gun").unwrap().clone());
        assert!(back.is_none() || back.unwrap().y == gun.y, "undo puts it back");
    }

    #[test]
    fn a_new_part_asks_for_its_body() {
        let mut app = bench(design::STARTER);
        app.design.hull = Some(app.design.look());
        app.cx = 4;
        app.cy = 20;
        key(&mut app, KeyCode::Char('a'));
        let sel = crate::parts::ALL.iter().position(|k| *k == Kind::Ranger).unwrap();
        app.popup = Some(crate::app::Popup::Add { sel });
        key(&mut app, KeyCode::Enter);
        let id = app.design.parts.iter().find(|p| p.kind == Kind::Ranger).unwrap().id;
        assert!(app.hull.focus && app.hull.carry.is_some(), "the ranger's eye is in hand");
        assert_eq!(app.design.unplaced(), vec![id]);
        key(&mut app, KeyCode::Enter);
        assert!(app.design.unplaced().is_empty(), "placed where suggested: {:?}", app.msg);
        // take it off: the rover will not run
        let eye = app.design.hull.as_ref().unwrap().pieces.iter().find(|p| p.part == Some(id)).unwrap().clone();
        app.hull.cx = eye.x + 1;
        app.hull.cy = eye.y;
        key(&mut app, KeyCode::Char('x'));
        assert_eq!(app.design.unplaced(), vec![id]);
        key(&mut app, KeyCode::Char('r'));
        assert!(app.sim.is_none(), "no run without a body");
        // the palette lists it first
        key(&mut app, KeyCode::Char('a'));
        assert_eq!(app.palette()[0].part, Some(id));
        key(&mut app, KeyCode::Enter);
        key(&mut app, KeyCode::Enter);
        assert!(app.design.unplaced().is_empty());
        key(&mut app, KeyCode::Char('r'));
        assert!(app.sim.is_some(), "runs once placed: {:?}", app.msg);
    }

    #[test]
    fn where_a_body_sits_is_its_mount() {
        let mut app = bench(design::STARTER);
        let id = app.design.add(Kind::Ranger, 4, 20).unwrap();
        app.design.hull = Some(app.design.look());
        // a mount changed on the bench moves the eye
        app.design.part_mut(id).unwrap().mount = Mount::Left;
        app.changed();
        let eye = app.design.hull.as_ref().unwrap().pieces.iter().find(|p| p.part == Some(id)).unwrap().clone();
        assert_eq!(crate::hull::side_of(&eye), Mount::Left);
        // carried to the right side, it looks right
        key(&mut app, KeyCode::Char('b'));
        app.hull.cx = eye.x;
        app.hull.cy = eye.y + 1;
        key(&mut app, KeyCode::Enter);
        assert!(app.hull.carry.is_some());
        for _ in 0..5 {
            app.key(KeyEvent::new_with_kind(KeyCode::Right, KeyModifiers::SHIFT, KeyEventKind::Press));
        }
        key(&mut app, KeyCode::Enter);
        assert!(app.hull.carry.is_none(), "{:?}", app.msg);
        assert_eq!(app.design.part(id).unwrap().mount, Mount::Right);
    }

    #[test]
    fn paint_and_fill() {
        let mut app = bench(design::STARTER);
        key(&mut app, KeyCode::Char('b'));
        key(&mut app, KeyCode::Char('p'));
        let red = super::brushes().iter().position(|b| *b == Some(Colour::Red)).unwrap();
        app.hull.paint = Some(red);
        app.hull.cx = 15;
        app.hull.cy = 12;
        key(&mut app, KeyCode::Enter);
        let g = app.design.hull.as_ref().unwrap().paint_grid();
        assert_eq!(g[(12 * PLATE_W + 15) as usize], Some(Colour::Red));
        key(&mut app, KeyCode::Char(']'));
        key(&mut app, KeyCode::Char('f'));
        let g = app.design.hull.as_ref().unwrap().paint_grid();
        assert_eq!(g[(12 * PLATE_W + 15) as usize], Some(super::brushes()[red + 1].unwrap()), "the red dab was filled over");
        key(&mut app, KeyCode::Char('p'));
        assert!(app.hull.paint.is_none());
    }

    #[test]
    fn decoration_copies_across() {
        let mut app = bench(design::STARTER);
        key(&mut app, KeyCode::Char('b'));
        app.hull.cx = 10;
        app.hull.cy = 21;
        key(&mut app, KeyCode::Char('a'));
        let fin = app.palette().iter().position(|e| e.key == "fin").unwrap();
        app.hull.palette = Some(fin);
        key(&mut app, KeyCode::Enter);
        key(&mut app, KeyCode::Enter);
        let n = app.design.hull.as_ref().unwrap().pieces.iter().filter(|p| p.key == "fin").count();
        assert_eq!(n, 1, "{:?}", app.msg);
        key(&mut app, KeyCode::Char('M'));
        let fins: Vec<_> = app.design.hull.as_ref().unwrap().pieces.iter().filter(|p| p.key == "fin").cloned().collect();
        assert_eq!(fins.len(), 2, "{:?}", app.msg);
        assert_ne!(fins[0].mirror, fins[1].mirror);
    }
}

#[cfg(test)]
mod swap_tests {
    use crate::app::{App, Screen};
    use crate::design::{self, Design};
    use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

    #[test]
    fn v_swaps_a_body_for_another_of_its_kind() {
        let mut app = App::new(false);
        // every crate in: the stores have it all
        app.won = crate::stock::CRATES.len();
        app.design = Design::from_text(design::SPROCKET).unwrap();
        app.relayout();
        app.screen = Screen::Bench;
        let key = |app: &mut App, c: KeyCode| app.key(KeyEvent::new_with_kind(c, KeyModifiers::NONE, KeyEventKind::Press));
        key(&mut app, KeyCode::Char('b'));
        let gun = app.design.look().pieces.iter().find(|p| p.key == "gun").unwrap().clone();
        app.hull.cx = gun.x + 4;
        app.hull.cy = gun.y + 9;
        let mass = |app: &App| crate::chassis::Build::of(&app.design.look(), &app.design).mass;
        let before = mass(&app);
        key(&mut app, KeyCode::Char('v'));
        let keys: Vec<&str> = app.design.look().pieces.iter().map(|p| p.key).collect();
        assert!(keys.contains(&"cupola") && !keys.contains(&"gun"), "{keys:?} {:?}", app.msg);
        assert_eq!(mass(&app), before, "the same weight");
        key(&mut app, KeyCode::Char('v'));
        assert!(app.design.look().pieces.iter().any(|p| p.key == "gun"), "and round again");
    }
}

#[cfg(test)]
mod ink_tests {
    use crate::app::{App, Screen};
    use crate::design::{self, Design};
    use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

    #[test]
    fn write_a_name_on_the_hull() {
        let mut app = App::new(false);
        // every crate in: the stores have it all
        app.won = crate::stock::CRATES.len();
        app.design = Design::from_text(design::STARTER).unwrap();
        app.relayout();
        app.screen = Screen::Bench;
        let key = |app: &mut App, c: KeyCode| app.key(KeyEvent::new_with_kind(c, KeyModifiers::NONE, KeyEventKind::Press));
        key(&mut app, KeyCode::Char('b'));
        app.hull.cx = 16;
        app.hull.cy = 15;
        key(&mut app, KeyCode::Char('g'));
        for c in "HO7".chars() {
            key(&mut app, KeyCode::Char(c));
        }
        key(&mut app, KeyCode::Backspace);
        key(&mut app, KeyCode::Tab);
        key(&mut app, KeyCode::Enter);
        key(&mut app, KeyCode::Esc);
        let h = app.design.hull.clone().unwrap();
        let at = |x: i32| h.cells()[(15 * crate::hull::PLATE_W + x) as usize].ch;
        assert_eq!((at(16), at(17), at(18)), ('H', 'O', crate::hull::INK_GLYPHS[1]), "{:?}", h.marks);
        assert!(app.hull.ink.is_none());
        // the marks survive the rover file
        let back = Design::from_text(&app.design.to_text()).unwrap();
        assert_eq!(back.hull.unwrap().marks, h.marks);
    }
}

#[cfg(test)]
mod chassis_tests {
    use crate::app::{App, Screen};
    use crate::design::{self, Design};
    use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

    #[test]
    fn c_cycles_the_chassis_and_the_build_follows() {
        let mut app = App::new(false);
        // every crate in: the stores have it all
        app.won = crate::stock::CRATES.len();
        app.design = Design::from_text(design::NIGHTJAR).unwrap();
        app.relayout();
        app.screen = Screen::Bench;
        let key = |app: &mut App, c: KeyCode| app.key(KeyEvent::new_with_kind(c, KeyModifiers::NONE, KeyEventKind::Press));
        let build = |app: &App| crate::chassis::Build::of(&app.design.look(), &app.design);
        key(&mut app, KeyCode::Char('b'));
        let mule = build(&app);
        key(&mut app, KeyCode::Char('c'));
        let skiff = build(&app);
        assert_eq!(skiff.chassis, "Skiff", "{:?}", app.msg);
        assert!(skiff.mass < mule.mass && skiff.radius < mule.radius);
        assert!(skiff.spin() > mule.spin(), "narrow tracks spin quicker");
        key(&mut app, KeyCode::Char('c'));
        let hauler = build(&app);
        assert_eq!(hauler.chassis, "Hauler");
        assert!(hauler.mass > mule.mass && hauler.radius > mule.radius && hauler.spin() < mule.spin());
        // every part still has a body on the roomy hauler, and nothing overlaps
        assert!(app.design.unplaced().is_empty(), "{:?}", app.design.unplaced());
        let h = app.design.hull.clone().unwrap();
        for (i, p) in h.pieces.iter().enumerate() {
            assert!(h.fits(p, Some(i)), "{} overlaps", p.key);
        }
        key(&mut app, KeyCode::Char('c'));
        assert_eq!(build(&app).chassis, "Mule", "and round again");
        // it runs, and a skiff's hull survives the file
        key(&mut app, KeyCode::Char('c'));
        let back = Design::from_text(&app.design.to_text()).unwrap();
        assert_eq!(back.look().chassis().name, "Skiff");
    }
}

#[cfg(test)]
mod fuzz_tests {
    use crate::app::{App, Screen};
    use crate::design::{self, Design};
    use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
    use ratatui::layout::Rect;

    /// Random keys and clicks in the hull editor (a thousand a rover, more
    /// with FUZZ_STEPS): nothing
    /// panics, no two pieces ever overlap, and the rover always survives
    /// its own file.
    #[test]
    fn random_keys_never_break_the_hull() {
        let keys = [
            KeyCode::Left, KeyCode::Right, KeyCode::Up, KeyCode::Down, KeyCode::Enter, KeyCode::Esc, KeyCode::Tab, KeyCode::BackTab, KeyCode::Backspace, KeyCode::Delete,
            KeyCode::PageUp, KeyCode::PageDown, KeyCode::Char(' '), KeyCode::Char('a'), KeyCode::Char('m'), KeyCode::Char('M'), KeyCode::Char('v'), KeyCode::Char('c'),
            KeyCode::Char('x'), KeyCode::Char('p'), KeyCode::Char('g'), KeyCode::Char('f'), KeyCode::Char('s'), KeyCode::Char('i'), KeyCode::Char('u'), KeyCode::Char('['),
            KeyCode::Char(']'), KeyCode::Char('7'), KeyCode::Char('Q'), KeyCode::Char('b'),
        ];
        for (seed, src) in [(1u64, design::NIGHTJAR), (2, design::STARTER), (3, design::SPROCKET)] {
            let mut app = App::new(true);
            app.design = Design::from_text(src).unwrap();
            app.relayout();
            app.screen = Screen::Bench;
            app.hull.focus = true;
            app.hull.area = Rect::new(1, 1, 40, 27);
            let mut x = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let mut next = || {
                x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                (x >> 33) as usize
            };
            // FUZZ_STEPS=20000 cargo test --release random_keys for a long run
            let steps: usize = std::env::var("FUZZ_STEPS").ok().and_then(|v| v.parse().ok()).unwrap_or(1000);
            for step in 0..steps {
                if next() % 12 == 0 {
                    let kinds = [MouseEventKind::Down(MouseButton::Left), MouseEventKind::Drag(MouseButton::Left), MouseEventKind::Up(MouseButton::Left), MouseEventKind::Down(MouseButton::Right)];
                    let m = MouseEvent { kind: kinds[next() % kinds.len()], column: (next() % 42) as u16, row: (next() % 29) as u16, modifiers: KeyModifiers::NONE };
                    app.hull_mouse(m);
                } else {
                    let k = keys[next() % keys.len()];
                    let shift = if next() % 8 == 0 { KeyModifiers::SHIFT } else { KeyModifiers::NONE };
                    app.key(KeyEvent::new_with_kind(k, shift, KeyEventKind::Press));
                }
                // stay in the hull editor
                app.screen = Screen::Bench;
                app.hull.focus = true;
                if app.running() {
                    app.stop();
                }
                if step % 97 == 0 {
                    let h = app.design.look();
                    for (i, p) in h.pieces.iter().enumerate() {
                        assert!(h.fits(p, Some(i)), "seed {seed} step {step}: {} overlaps\n{:?}", p.key, h.pieces);
                    }
                    let back = Design::from_text(&app.design.to_text()).unwrap_or_else(|e| panic!("seed {seed} step {step}: {e}\n{}", app.design.to_text()));
                    assert_eq!(back.look(), h, "seed {seed} step {step}");
                }
            }
        }
    }
}

#[cfg(test)]
mod stores_tests {
    use crate::app::{App, Screen};
    use crate::design::{self, Design};
    use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

    fn key(app: &mut App, c: KeyCode) {
        app.key(KeyEvent::new_with_kind(c, KeyModifiers::NONE, KeyEventKind::Press));
    }

    fn hull(src: &str, won: usize) -> App {
        let mut app = App::new(false);
        app.won = won;
        app.design = Design::from_text(src).unwrap();
        app.relayout();
        app.screen = Screen::Bench;
        key(&mut app, KeyCode::Char('b'));
        app
    }

    fn take(app: &mut App, piece: &str) {
        key(app, KeyCode::Char('a'));
        let i = app.palette().iter().position(|e| e.key == piece && e.part.is_none()).unwrap();
        app.hull.palette = Some(i);
        key(app, KeyCode::Enter);
    }

    #[test]
    fn crates_fill_the_stores() {
        let mut app = hull(design::STARTER, 0);
        let fin = app.palette().into_iter().find(|e| e.key == "fin").unwrap();
        assert_eq!(fin.locked, Some(1));
        take(&mut app, "fin");
        assert!(app.hull.carry.is_none(), "not in yet");
        assert!(app.msg.as_ref().unwrap().0.contains("after night 1"), "{:?}", app.msg);
        // only the Mule on the first night
        key(&mut app, KeyCode::Char('c'));
        assert_eq!(app.design.look().chassis().name, "Mule");
        let mut app = hull(design::STARTER, 2);
        take(&mut app, "fin");
        assert!(app.hull.carry.is_some());
        key(&mut app, KeyCode::Esc);
        key(&mut app, KeyCode::Char('c'));
        assert_eq!(app.design.look().chassis().name, "Skiff");
        key(&mut app, KeyCode::Char('c'));
        assert_eq!(app.design.look().chassis().name, "Mule", "the Hauler is not in yet");
    }

    #[test]
    fn buying_bodies_and_a_chassis() {
        let mut app = hull(design::STARTER, 5);
        take(&mut app, "wheels");
        let look = app.design.look();
        assert_eq!(look.pieces.iter().filter(|p| p.key == "wheels").count(), 2, "{:?}", app.msg);
        assert_eq!(look.pieces.iter().filter(|p| p.key == "tread").count(), 0);
        assert_eq!(app.cost(), 265 - 20);
        take(&mut app, "hull-hauler");
        assert_eq!(app.design.look().chassis().name, "Hauler");
        // a body with no part to go to
        let before = app.design.clone();
        take(&mut app, "lobber");
        assert_eq!(app.design, before);
        assert!(app.msg.as_ref().unwrap().0.contains("on the bench first"), "{:?}", app.msg);
    }

    #[test]
    fn over_budget_does_not_run() {
        let mut app = hull(design::STARTER, 5);
        app.ch = crate::challenge::by_id("ring-hall").unwrap();
        // armour all over until it is over budget
        let mut n = 0;
        while app.cost() <= crate::challenge::ALL[app.ch].budget && n < 10 {
            take(&mut app, "armour");
            app.hull.cx = 2 + 9 * (n % 4);
            app.hull.cy = 22 + n / 4;
            key(&mut app, KeyCode::Enter);
            if app.hull.carry.is_some() {
                key(&mut app, KeyCode::Esc);
            }
            n += 1;
        }
        assert!(app.cost() > crate::challenge::ALL[app.ch].budget, "cost {}", app.cost());
        key(&mut app, KeyCode::Char('r'));
        assert!(!app.running());
        assert!(app.msg.as_ref().unwrap().0.contains("Over budget"), "{:?}", app.msg);
    }
}

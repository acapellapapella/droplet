use std::cell::{Cell, RefCell};
use std::f64::consts::TAU;
use std::rc::Rc;
use std::time::Duration;

use gtk::gdk::keys::constants as key;
use gtk::glib::{self, ControlFlow, Propagation, SourceId};
use gtk::prelude::*;
use gtk::{gdk, Application};

use crate::apps::{self, App};
use crate::history::History;
use crate::nav::{Lens, Move, Selection, Zone, COLS, ROWS};
use crate::search::{swap_layout, Query};
use crate::ui::{self, RecentRow, Tile, Ui, GAP, TILE_H};

const MAX_RECENT: usize = 5;
const SHAKE_SECS: f64 = 0.36;
const SHAKE_PX: f64 = 7.0;
const NOMATCH_MS: u64 = 900;
const ICONS_PER_IDLE: usize = 6;

#[derive(Default)]
struct View {
    shown: Vec<usize>,
    recent: Vec<usize>,
    sel: Selection,
}

impl View {
    fn lens(&self) -> Lens {
        Lens {
            grid: self.shown.len(),
            recent: self.recent.len(),
        }
    }

    fn selected_app(&self) -> Option<usize> {
        match self.sel.zone {
            Zone::Grid => self.shown.get(self.sel.index).copied(),
            Zone::Recent => self.recent.get(self.sel.index).copied(),
        }
    }
}

pub struct Launcher {
    app: Application,
    ui: Ui,
    apps: Vec<App>,
    tiles: Vec<Tile>,
    recent_rows: RefCell<Vec<RecentRow>>,
    history: RefCell<History>,
    view: RefCell<View>,
    pointer: Cell<Option<(f64, f64)>>,
    shaking: Cell<bool>,
    nomatch: RefCell<Option<SourceId>>,
    next_icon: Cell<usize>,
}

impl Launcher {
    pub fn new(app: &Application) -> Rc<Self> {
        let history = History::load();
        let apps = apps::load_all();
        let ui = Ui::build(app);
        let tiles = apps.iter().map(Tile::new).collect();

        let this = Rc::new(Self {
            app: app.clone(),
            ui,
            apps,
            tiles,
            recent_rows: RefCell::default(),
            history: RefCell::new(history),
            view: RefCell::default(),
            pointer: Cell::new(None),
            shaking: Cell::new(false),
            nomatch: RefCell::default(),
            next_icon: Cell::new(0),
        });
        this.connect();

        this.ui.window.show_all();
        this.ui.set_status(None);
        this.rebuild_recent();
        this.on_query_changed();
        this.ui.entry.grab_focus();

        let idle = this.clone();
        glib::idle_add_local_full(glib::Priority::LOW, move || idle.load_more_icons());
        this
    }

    fn connect(self: &Rc<Self>) {
        let this = self.clone();
        self.ui
            .window
            .connect_key_press_event(move |_, e| this.on_key(e));

        let this = self.clone();
        self.ui.window.connect_button_press_event(move |_, e| {
            let a = this.ui.card.allocation();
            let (x, y) = e.position();
            let inside = x >= a.x() as f64
                && y >= a.y() as f64
                && x < (a.x() + a.width()) as f64
                && y < (a.y() + a.height()) as f64;
            if !inside {
                this.app.quit();
            }
            Propagation::Proceed
        });

        let this = self.clone();
        self.ui
            .entry
            .connect_changed(move |_| this.on_query_changed());

        for (app, tile) in self.tiles.iter().enumerate() {
            let this = self.clone();
            tile.button.connect_clicked(move |_| this.launch(app));

            let this = self.clone();
            tile.button.connect_motion_notify_event(move |_, e| {
                if this.pointer_moved(e) {
                    let index = this.view.borrow().shown.iter().position(|&a| a == app);
                    if let Some(index) = index {
                        this.select(Selection::grid(index));
                    }
                }
                Propagation::Proceed
            });
        }
    }

    fn pointer_moved(&self, e: &gdk::EventMotion) -> bool {
        let pos = Some(e.root());
        let moved = self.pointer.get() != pos;
        self.pointer.set(pos);
        moved
    }

    fn select(&self, sel: Selection) {
        if self.view.borrow().sel != sel {
            self.view.borrow_mut().sel = sel;
            self.apply_selection();
        }
    }

    fn launch(&self, app: usize) {
        let a = &self.apps[app];
        if let Err(e) = a.launch(&WidgetExt::display(&self.ui.window)) {
            self.ui
                .set_status(Some(&format!("не удалось запустить {}: {e}", a.name)));
            return;
        }
        let mut history = self.history.borrow_mut();
        history.record_launch(&a.id);
        if let Err(e) = history.save() {
            eprintln!("droplet: history: {e}");
        }
        self.app.quit();
    }

    fn forget(self: &Rc<Self>, app: usize) {
        {
            let mut history = self.history.borrow_mut();
            if !history.hide(&self.apps[app].id) {
                return;
            }
            if let Err(e) = history.save() {
                eprintln!("droplet: history: {e}");
            }
        }
        self.rebuild_recent();
        let mut view = self.view.borrow_mut();
        view.sel = view.sel.fit_recent(view.lens());
        drop(view);
        self.apply_selection();
    }

    fn on_query_changed(&self) {
        let text = self.ui.entry.text();
        let mut shown = self.rank(&text);
        if shown.is_empty() && !text.is_empty() {
            shown = self.rank(&swap_layout(&text.to_lowercase()));
        }
        let nothing = shown.is_empty();
        {
            let mut view = self.view.borrow_mut();
            view.shown = shown;
            view.sel = Selection::default();
        }

        self.ui.set_status(None);
        self.rebuild_grid();
        if nothing {
            self.ui
                .empty
                .set_text(&format!("ничего не найдено по «{}»", text.trim()));
        }
        self.apply_selection();
    }

    fn rank(&self, text: &str) -> Vec<usize> {
        let query = Query::new(text);
        let history = self.history.borrow();
        let mut hits: Vec<(u32, i32, usize)> = self
            .apps
            .iter()
            .enumerate()
            .filter_map(|(i, a)| Some((a.keys.score(&query)?, history.launch_count(&a.id), i)))
            .collect();
        hits.sort_by(|(sa, ca, a), (sb, cb, b)| {
            sa.cmp(sb).then(cb.cmp(ca)).then_with(|| {
                self.apps[*a]
                    .name
                    .as_gstr()
                    .collate(self.apps[*b].name.as_str())
            })
        });
        hits.into_iter().map(|(_, _, i)| i).collect()
    }

    fn rebuild_grid(&self) {
        let grid = &self.ui.grid;
        for child in grid.children() {
            grid.remove(&child);
        }
        let shown = self.view.borrow().shown.clone();
        for (i, &app) in shown.iter().enumerate() {
            let tile = &self.tiles[app];
            grid.attach(&tile.button, (i % COLS) as i32, (i / COLS) as i32, 1, 1);
            if i < COLS * ROWS {
                tile.ensure_icon(&self.apps[app]);
            }
        }
        self.ui.empty.set_visible(shown.is_empty());
        grid.set_visible(!shown.is_empty());
        self.ui.scroller.vadjustment().set_value(0.0);
    }

    fn rebuild_recent(self: &Rc<Self>) {
        let recent: Vec<usize> = {
            let history = self.history.borrow();
            history
                .recent()
                .into_iter()
                .filter_map(|id| self.apps.iter().position(|a| a.id == id))
                .take(MAX_RECENT)
                .collect()
        };

        for old in self.recent_rows.take() {
            self.ui.recent_box.remove(&old.row);
        }
        let rows: Vec<RecentRow> = recent
            .iter()
            .enumerate()
            .map(|(index, &app)| self.recent_row(index, app))
            .collect();
        self.ui.recent_box.show_all();
        self.ui.recent_title.set_visible(!recent.is_empty());

        *self.recent_rows.borrow_mut() = rows;
        self.view.borrow_mut().recent = recent;
    }

    fn recent_row(self: &Rc<Self>, index: usize, app: usize) -> RecentRow {
        let r = RecentRow::new(&self.apps[app]);

        let this = self.clone();
        r.open.connect_clicked(move |_| this.launch(app));
        let this = self.clone();
        r.forget.connect_clicked(move |_| this.forget(app));

        for button in [&r.open, &r.forget] {
            let this = self.clone();
            button.connect_motion_notify_event(move |_, e| {
                if this.pointer_moved(e) {
                    this.select(Selection::recent(index));
                }
                Propagation::Proceed
            });
        }
        self.ui.recent_box.pack_start(&r.row, false, false, 0);
        r
    }

    fn apply_selection(&self) {
        let view = self.view.borrow();
        for (i, &app) in view.shown.iter().enumerate() {
            ui::set_class(
                &self.tiles[app].button,
                "selected",
                view.sel.is(Zone::Grid, i),
            );
        }
        for (i, r) in self.recent_rows.borrow().iter().enumerate() {
            ui::set_class(&r.row, "selected", view.sel.is(Zone::Recent, i));
        }
        if view.sel.zone == Zone::Grid && view.sel.index < view.shown.len() {
            let row = view.sel.index / COLS;
            let row_apps = &view.shown[row * COLS..((row + 1) * COLS).min(view.shown.len())];
            for &app in row_apps {
                self.tiles[app].ensure_icon(&self.apps[app]);
            }
            self.scroll_to_row(row);
        }
    }

    fn scroll_to_row(&self, row: usize) {
        let adj = self.ui.scroller.vadjustment();
        let top = (row as i32 * (TILE_H + GAP)) as f64;
        let bottom = top + TILE_H as f64;
        if top < adj.value() {
            adj.set_value(top);
        } else if bottom > adj.value() + adj.page_size() {
            adj.set_value(bottom - adj.page_size());
        }
    }

    fn step(&self, mv: Move) {
        let mut view = self.view.borrow_mut();
        view.sel = view.sel.step(mv, view.lens());
        drop(view);
        self.apply_selection();
    }

    fn activate_selected(self: &Rc<Self>) {
        let app = self.view.borrow().selected_app();
        match app {
            Some(app) => self.launch(app),
            None => self.refuse(),
        }
    }

    fn refuse(self: &Rc<Self>) {
        let entry = &self.ui.entry;
        ui::add_class(entry, "nomatch");
        if let Some(old) = self.nomatch.take() {
            old.remove();
        }
        let this = self.clone();
        let id = glib::timeout_add_local_once(Duration::from_millis(NOMATCH_MS), move || {
            ui::set_class(&this.ui.entry, "nomatch", false);
            this.nomatch.take();
        });
        *self.nomatch.borrow_mut() = Some(id);
        self.shake();
    }

    fn shake(self: &Rc<Self>) {
        if self.shaking.replace(true) {
            return;
        }
        let Some(start) = self.ui.entry.frame_clock().map(|c| c.frame_time()) else {
            self.shaking.set(false);
            return;
        };
        let this = self.clone();
        self.ui.shaker.add_tick_callback(move |w, clock| {
            let t = (clock.frame_time() - start) as f64 / 1e6 / SHAKE_SECS;
            if t >= 1.0 {
                w.set_margin_start(0);
                w.set_margin_end(0);
                this.shaking.set(false);
                return ControlFlow::Break;
            }
            let dx = (SHAKE_PX * (t * 4.0 * TAU).sin() * (1.0 - t)).round() as i32;
            w.set_margin_start(dx.max(0));
            w.set_margin_end((-dx).max(0));
            ControlFlow::Continue
        });
    }

    fn load_more_icons(&self) -> ControlFlow {
        let start = self.next_icon.get();
        let end = (start + ICONS_PER_IDLE).min(self.apps.len());
        for i in start..end {
            self.tiles[i].ensure_icon(&self.apps[i]);
        }
        self.next_icon.set(end);
        if end < self.apps.len() {
            ControlFlow::Continue
        } else {
            ControlFlow::Break
        }
    }

    fn on_key(self: &Rc<Self>, e: &gdk::EventKey) -> Propagation {
        let keyval = e.keyval();
        let mods = e.state() & gtk::accelerator_get_default_mod_mask();
        let mv = match keyval {
            key::Escape => {
                self.app.quit();
                return Propagation::Stop;
            }
            key::Return | key::KP_Enter => {
                self.activate_selected();
                return Propagation::Stop;
            }
            key::Delete | key::KP_Delete if mods == gdk::ModifierType::SHIFT_MASK => {
                let view = self.view.borrow();
                let app = (view.sel.zone == Zone::Recent)
                    .then(|| view.selected_app())
                    .flatten();
                drop(view);
                if let Some(app) = app {
                    self.forget(app);
                }
                return Propagation::Stop;
            }
            key::Left | key::Right if self.entry_takes_arrow(keyval == key::Left) => {
                return Propagation::Proceed;
            }
            key::Left => Move::Left,
            key::Right => Move::Right,
            key::Up => Move::Up,
            key::Down => Move::Down,
            key::Page_Up => Move::PageUp,
            key::Page_Down => Move::PageDown,
            key::Tab | key::ISO_Left_Tab => Move::Tab,
            _ => return Propagation::Proceed,
        };
        self.step(mv);
        Propagation::Stop
    }

    fn entry_takes_arrow(&self, left: bool) -> bool {
        let text = self.ui.entry.text();
        let pos = self.ui.entry.position();
        let at_edge = if left {
            pos == 0
        } else {
            pos as usize == text.chars().count()
        };
        !text.is_empty() && !at_edge && self.view.borrow().sel == Selection::grid(0)
    }
}

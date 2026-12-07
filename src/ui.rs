use gtk::prelude::*;
use gtk::{gdk, pango, Align, IconSize, Orientation, PolicyType};
use gtk_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};

use crate::apps::App;
use crate::nav::{COLS, ROWS};

pub const TILE_H: i32 = 58;
pub const GAP: i32 = 12;
const TILE_W: i32 = 176;
const LEFT_W: i32 = 240;
const TILE_ICON: i32 = 28;
const RECENT_ICON: i32 = 20;
const FALLBACK_ICON: &str = "application-x-executable";

const STYLE: &str = include_str!("style.css");

pub struct Ui {
    pub window: gtk::ApplicationWindow,
    pub card: gtk::Box,
    pub shaker: gtk::Box,
    pub entry: gtk::Entry,
    pub status: gtk::Label,
    pub recent_title: gtk::Label,
    pub recent_box: gtk::Box,
    pub scroller: gtk::ScrolledWindow,
    pub grid: gtk::Grid,
    pub empty: gtk::Label,
}

impl Ui {
    pub fn build(app: &gtk::Application) -> Self {
        let window = layer_window(app);
        load_style(&window);

        let card = gtk::Box::new(Orientation::Horizontal, 24);
        add_class(&card, "card");
        card.set_halign(Align::Center);
        card.set_valign(Align::Center);

        let left = gtk::Box::new(Orientation::Vertical, 0);
        left.set_size_request(LEFT_W, -1);

        let shaker = gtk::Box::new(Orientation::Vertical, 0);
        let entry = gtk::Entry::new();
        entry.set_placeholder_text(Some("поиск"));
        entry.set_width_chars(1);
        shaker.pack_start(&entry, false, false, 0);
        left.pack_start(&shaker, false, false, 0);

        let status = gtk::Label::new(None);
        status.set_line_wrap(true);
        status.set_max_width_chars(28);
        status.set_xalign(0.0);
        add_class(&status, "status");
        left.pack_start(&status, false, false, 0);

        let recent_title = gtk::Label::new(Some("недавние"));
        recent_title.set_xalign(0.0);
        add_class(&recent_title, "section");
        left.pack_start(&recent_title, false, false, 0);

        let recent_box = gtk::Box::new(Orientation::Vertical, 2);
        left.pack_start(&recent_box, false, false, 0);

        let right = gtk::Overlay::new();
        let scroller = gtk::ScrolledWindow::new(None::<&gtk::Adjustment>, None::<&gtk::Adjustment>);
        scroller.set_policy(PolicyType::Never, PolicyType::External);
        let rows = ROWS as i32;
        let cols = COLS as i32;
        let height = rows * TILE_H + (rows - 1) * GAP;
        scroller.set_size_request(cols * TILE_W + (cols - 1) * GAP, height);
        scroller.set_min_content_height(height);
        scroller.set_max_content_height(height);

        let grid = gtk::Grid::new();
        grid.set_row_spacing(GAP as u32);
        grid.set_column_spacing(GAP as u32);
        grid.set_column_homogeneous(true);
        grid.set_valign(Align::Start);
        scroller.add(&grid);
        right.add(&scroller);

        let empty = gtk::Label::new(None);
        empty.set_ellipsize(pango::EllipsizeMode::Middle);
        add_class(&empty, "empty");
        empty.set_no_show_all(true);
        right.add_overlay(&empty);

        card.pack_start(&left, false, false, 0);
        card.pack_start(&right, true, true, 0);
        window.add(&card);
        window.add_events(gdk::EventMask::BUTTON_PRESS_MASK);

        Self {
            window,
            card,
            shaker,
            entry,
            status,
            recent_title,
            recent_box,
            scroller,
            grid,
            empty,
        }
    }

    pub fn set_status(&self, message: Option<&str>) {
        let message = message.unwrap_or_default();
        self.status.set_text(message);
        self.status.set_visible(!message.is_empty());
    }
}

fn layer_window(app: &gtk::Application) -> gtk::ApplicationWindow {
    let window = gtk::ApplicationWindow::new(app);
    window.init_layer_shell();
    window.set_namespace("droplet");
    window.set_layer(Layer::Overlay);
    for edge in [Edge::Left, Edge::Right, Edge::Top, Edge::Bottom] {
        window.set_anchor(edge, true);
    }
    window.set_exclusive_zone(-1);
    window.set_keyboard_mode(KeyboardMode::Exclusive);

    window.set_app_paintable(true);
    if let Some(visual) = WidgetExt::screen(&window).and_then(|s| s.rgba_visual()) {
        window.set_visual(Some(&visual));
    }
    window
}

fn load_style(window: &gtk::ApplicationWindow) {
    let css = gtk::CssProvider::new();
    if let Err(e) = css.load_from_data(STYLE.as_bytes()) {
        eprintln!("droplet: style: {e}");
    }
    if let Some(screen) = WidgetExt::screen(window) {
        gtk::StyleContext::add_provider_for_screen(
            &screen,
            &css,
            gtk::STYLE_PROVIDER_PRIORITY_USER + 1,
        );
    }
}

pub fn add_class(widget: &impl IsA<gtk::Widget>, class: &str) {
    widget.style_context().add_class(class);
}

pub fn set_class(widget: &impl IsA<gtk::Widget>, class: &str, on: bool) {
    let style = widget.style_context();
    if on {
        style.add_class(class);
    } else {
        style.remove_class(class);
    }
}

pub fn set_icon(image: &gtk::Image, app: &App) {
    match app.icon() {
        Some(icon) => image.set_from_gicon(&icon, IconSize::Dialog),
        None => image.set_from_icon_name(Some(FALLBACK_ICON), IconSize::Dialog),
    }
}

fn app_row(app: &App, icon_size: i32, text_class: &str) -> (gtk::Box, gtk::Image) {
    let row = gtk::Box::new(
        Orientation::Horizontal,
        if icon_size > 24 { 14 } else { 10 },
    );
    let image = gtk::Image::new();
    image.set_size_request(icon_size, icon_size);
    image.set_pixel_size(icon_size);

    let label = gtk::Label::new(Some(&app.name));
    label.set_ellipsize(pango::EllipsizeMode::End);
    label.set_xalign(0.0);
    label.set_hexpand(true);
    add_class(&label, text_class);

    row.pack_start(&image, false, false, 0);
    row.pack_start(&label, true, true, 0);
    (row, image)
}

pub struct Tile {
    pub button: gtk::Button,
    pub icon: gtk::Image,
}

impl Tile {
    pub fn new(app: &App) -> Self {
        let button = gtk::Button::new();
        button.set_can_focus(false);
        add_class(&button, "tile");
        button.set_size_request(-1, TILE_H);
        let (row, icon) = app_row(app, TILE_ICON, "tile-text");
        button.add(&row);
        button.add_events(gdk::EventMask::POINTER_MOTION_MASK);
        button.show_all();
        Self { button, icon }
    }

    pub fn ensure_icon(&self, app: &App) {
        if self.icon.storage_type() == gtk::ImageType::Empty {
            set_icon(&self.icon, app);
        }
    }
}

pub struct RecentRow {
    pub row: gtk::Box,
    pub open: gtk::Button,
    pub forget: gtk::Button,
}

impl RecentRow {
    pub fn new(app: &App) -> Self {
        let row = gtk::Box::new(Orientation::Horizontal, 0);
        add_class(&row, "recent");

        let open = gtk::Button::new();
        open.set_can_focus(false);
        add_class(&open, "recent-main");
        let (content, icon) = app_row(app, RECENT_ICON, "recent-text");
        set_icon(&icon, app);
        open.add(&content);

        let forget = gtk::Button::from_icon_name(Some("window-close-symbolic"), IconSize::Menu);
        forget.set_can_focus(false);
        forget.set_tooltip_text(Some("убрать из недавних (Shift+Del)"));
        add_class(&forget, "forget");

        for button in [&open, &forget] {
            button.add_events(gdk::EventMask::POINTER_MOTION_MASK);
        }
        row.pack_start(&open, true, true, 0);
        row.pack_start(&forget, false, false, 0);
        Self { row, open, forget }
    }
}

use std::cell::OnceCell;
use std::rc::Rc;

use gtk::prelude::*;
use gtk::{gio, glib};

use droplet::launcher::Launcher;

fn main() -> glib::ExitCode {
    let app = gtk::Application::new(Some("org.midve.Droplet"), gio::ApplicationFlags::default());
    let open: Rc<OnceCell<Rc<Launcher>>> = Rc::default();
    app.connect_activate(move |app| {
        if open.get().is_some() {
            app.quit();
        } else {
            let _ = open.set(Launcher::new(app));
        }
    });
    app.run()
}

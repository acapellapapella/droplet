use std::io;
use std::os::unix::process::CommandExt;
use std::process::Command;

use gtk::gio::{self, prelude::*, DesktopAppInfo};
use gtk::{gdk, glib};

use crate::search::SearchKeys;

const TERMINAL: &str = "kitty";

pub struct App {
    pub info: DesktopAppInfo,
    pub id: String,
    pub name: glib::GString,
    pub keys: SearchKeys,
}

impl App {
    fn new(info: DesktopAppInfo) -> Option<Self> {
        let id = info.id()?.to_string();
        let name = info.name();

        let mut extra: Vec<String> = Vec::new();
        extra.extend(info.generic_name().map(Into::into));
        extra.extend(info.keywords().into_iter().map(Into::into));
        if let Some(exe) = info.executable().file_name() {
            extra.push(exe.to_string_lossy().into_owned());
        }
        extra.push(id.clone());

        let keys = SearchKeys::new(&name, &extra.join(" "));
        Some(Self {
            info,
            id,
            name,
            keys,
        })
    }

    pub fn icon(&self) -> Option<gio::Icon> {
        self.info.icon()
    }

    pub fn launch(&self, display: &gdk::Display) -> Result<(), String> {
        if self.info.boolean("Terminal") {
            return self.launch_in_terminal();
        }
        let context = display.app_launch_context();
        self.info
            .launch_uris_as_manager(
                &[],
                context.as_ref(),
                glib::SpawnFlags::SEARCH_PATH,
                Some(Box::new(new_session)),
                None,
            )
            .map_err(|e| e.message().to_owned())
    }

    fn launch_in_terminal(&self) -> Result<(), String> {
        let command = self
            .info
            .commandline()
            .map(|c| strip_field_codes(&c.to_string_lossy()))
            .unwrap_or_default();
        let argv = glib::shell_parse_argv(format!("{TERMINAL} -- {command}"))
            .map_err(|e| e.message().to_owned())?;
        let (program, args) = argv.split_first().ok_or("пустая команда")?;

        let mut cmd = Command::new(program);
        cmd.args(args);
        unsafe {
            cmd.pre_exec(|| {
                new_session();
                Ok(())
            });
        }
        cmd.spawn().map(drop).map_err(|e: io::Error| e.to_string())
    }
}

fn new_session() {
    unsafe {
        libc::setsid();
    }
}

pub fn load_all() -> Vec<App> {
    gio::AppInfo::all()
        .into_iter()
        .filter(|info| info.should_show())
        .filter_map(|info| info.downcast::<DesktopAppInfo>().ok())
        .filter_map(App::new)
        .collect()
}

pub fn strip_field_codes(exec: &str) -> String {
    let mut out = String::with_capacity(exec.len());
    let mut chars = exec.chars().peekable();
    while let Some(c) = chars.next() {
        match (c, chars.peek()) {
            ('%', Some('%')) => {
                chars.next();
                out.push('%');
            }
            ('%', Some(_)) => {
                chars.next();
            }
            _ => out.push(c),
        }
    }
    out
}

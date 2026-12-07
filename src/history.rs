use std::collections::HashMap;
use std::fmt::Write as _;
use std::fs::{self, DirBuilder};
use std::io;
use std::os::unix::fs::DirBuilderExt;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use gtk::glib;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Entry {
    pub count: i32,
    pub last: i64,
    pub hidden: bool,
}

pub struct History {
    path: PathBuf,
    entries: HashMap<String, Entry>,
}

impl History {
    pub fn new(path: PathBuf, entries: HashMap<String, Entry>) -> Self {
        Self { path, entries }
    }

    pub fn load() -> Self {
        let path = glib::user_state_dir().join("droplet").join("history");
        let entries = match fs::read_to_string(&path) {
            Ok(text) => parse(&text),
            Err(_) => {
                let rofi = glib::user_cache_dir().join("rofi3.druncache");
                fs::read_to_string(rofi)
                    .map(|text| parse_rofi(&text))
                    .unwrap_or_default()
            }
        };
        Self { path, entries }
    }

    pub fn save(&self) -> io::Result<()> {
        if let Some(dir) = self.path.parent() {
            DirBuilder::new().recursive(true).mode(0o700).create(dir)?;
        }
        let tmp = self.path.with_extension("tmp");
        fs::write(&tmp, serialize(&self.entries))?;
        fs::rename(tmp, &self.path)
    }

    pub fn launch_count(&self, id: &str) -> i32 {
        self.entries.get(id).map_or(0, |e| e.count)
    }

    pub fn record_launch(&mut self, id: &str) {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs() as i64);
        let entry = self.entries.entry(id.to_owned()).or_default();
        entry.count += 1;
        entry.last = now;
        entry.hidden = false;
    }

    pub fn hide(&mut self, id: &str) -> bool {
        match self.entries.get_mut(id) {
            Some(entry) => {
                entry.hidden = true;
                true
            }
            None => false,
        }
    }

    pub fn recent(&self) -> Vec<&str> {
        let mut visible: Vec<(&String, &Entry)> =
            self.entries.iter().filter(|(_, e)| !e.hidden).collect();
        visible.sort_by(|(ia, a), (ib, b)| {
            b.last
                .cmp(&a.last)
                .then(b.count.cmp(&a.count))
                .then(ia.cmp(ib))
        });
        visible.into_iter().map(|(id, _)| id.as_str()).collect()
    }
}

fn int<T: std::str::FromStr + Default>(s: &str) -> T {
    s.trim().parse().unwrap_or_default()
}

pub fn parse(text: &str) -> HashMap<String, Entry> {
    text.lines()
        .filter_map(|line| {
            let mut fields = line.splitn(4, '\t');
            let (count, last, hidden, id) = (
                fields.next()?,
                fields.next()?,
                fields.next()?,
                fields.next()?,
            );
            let entry = Entry {
                count: int(count),
                last: int(last),
                hidden: int::<i32>(hidden) != 0,
            };
            Some((id.to_owned(), entry))
        })
        .collect()
}

pub fn parse_rofi(text: &str) -> HashMap<String, Entry> {
    text.lines()
        .filter_map(|line| {
            let (count, id) = line.split_once(' ')?;
            (!id.is_empty()).then(|| {
                let entry = Entry {
                    count: int(count),
                    ..Entry::default()
                };
                (id.to_owned(), entry)
            })
        })
        .collect()
}

pub fn serialize(entries: &HashMap<String, Entry>) -> String {
    let mut ids: Vec<&String> = entries.keys().collect();
    ids.sort();
    let mut out = String::new();
    for id in ids {
        let e = &entries[id];
        let _ = writeln!(
            out,
            "{}\t{}\t{}\t{}",
            e.count,
            e.last,
            u8::from(e.hidden),
            id
        );
    }
    out
}

use gtk::glib::{self, NormalizeMode};

#[derive(Debug, Default, Clone)]
pub struct SearchKeys {
    pub name: String,
    pub extra: String,
}

impl SearchKeys {
    pub fn new(name: &str, extra: &str) -> Self {
        Self {
            name: fold(name),
            extra: fold(extra),
        }
    }

    pub fn score(&self, query: &Query) -> Option<u32> {
        query.tokens.iter().map(|t| self.token_score(t)).sum()
    }

    fn token_score(&self, token: &str) -> Option<u32> {
        let name = self.name.as_str();
        if name.starts_with(token) {
            return Some(0);
        }
        let mut prev = None;
        for (i, c) in name.char_indices() {
            let word_start = prev.is_some_and(|p: char| !p.is_alphanumeric());
            if word_start && name[i..].starts_with(token) {
                return Some(1);
            }
            prev = Some(c);
        }
        if name.contains(token) {
            Some(2)
        } else if self.extra.contains(token) {
            Some(3)
        } else {
            None
        }
    }
}

pub struct Query {
    tokens: Vec<String>,
}

impl Query {
    pub fn new(text: &str) -> Self {
        Self {
            tokens: fold(text).split_whitespace().map(str::to_owned).collect(),
        }
    }
}

pub fn fold(s: &str) -> String {
    glib::casefold(glib::normalize(s, NormalizeMode::All)).into()
}

const RU: &str = "йцукенгшщзхъфывапролджэячсмитьбюё";
const EN: &str = "qwertyuiop[]asdfghjkl;'zxcvbnm,.`";

pub fn swap_layout(s: &str) -> String {
    s.chars()
        .map(|c| {
            if let Some(i) = RU.chars().position(|r| r == c) {
                EN.chars().nth(i).unwrap_or(c)
            } else if let Some(i) = EN.chars().position(|e| e == c) {
                RU.chars().nth(i).unwrap_or(c)
            } else {
                c
            }
        })
        .collect()
}

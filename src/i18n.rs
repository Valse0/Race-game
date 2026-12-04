//! Çeviri: Türkçe metin anahtardır; tablo `assets/lang/*.tsv` içinde, sütun sırası `Lang` sırasıdır.
use std::collections::HashMap;
use std::fmt::Display;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::OnceLock;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    Tr,
    En,
    Es,
    Hi,
    Pt,
    Id,
    Vi,
}

pub const ALL: [Lang; 7] = [Lang::Tr, Lang::En, Lang::Es, Lang::Hi, Lang::Pt, Lang::Id, Lang::Vi];

impl Lang {
    pub fn index(self) -> usize {
        self as usize
    }

    /// Dilin kendi adı (seçim listesinde).
    pub fn native(self) -> &'static str {
        ["Türkçe", "English", "Español", "हिन्दी", "Português", "Indonesia", "Tiếng Việt"][self.index()]
    }

    /// Cihazın dil etiketinden ("hi-IN", "pt_BR", "in") oyun dili.
    pub fn from_tag(tag: &str) -> Option<Lang> {
        let tag = tag.trim().to_ascii_lowercase();
        let head = tag.split(['-', '_', '.']).next().unwrap_or("");
        Some(match head {
            "tr" => Lang::Tr,
            "en" => Lang::En,
            "es" => Lang::Es,
            "hi" => Lang::Hi,
            "pt" => Lang::Pt,
            "id" | "in" => Lang::Id,
            "vi" => Lang::Vi,
            _ => return None,
        })
    }

    pub fn from_index(i: usize) -> Lang {
        ALL.get(i).copied().unwrap_or(Lang::En)
    }
}

/// Cihaz dili desteklenmiyorsa İngilizce.
pub fn detect(tag: &str) -> Lang {
    Lang::from_tag(tag).unwrap_or(Lang::En)
}

static CURRENT: AtomicU8 = AtomicU8::new(0);

pub fn set(lang: Lang) {
    CURRENT.store(lang as u8, Ordering::Relaxed);
}

pub fn current() -> Lang {
    get()
}

pub fn get() -> Lang {
    Lang::from_index(CURRENT.load(Ordering::Relaxed) as usize)
}

type Row = [&'static str; 7];

const SOURCES: [&str; 2] = [include_str!("../assets/lang/ui.tsv"), include_str!("../assets/lang/levels.tsv")];

fn table() -> &'static HashMap<&'static str, Row> {
    static TABLE: OnceLock<HashMap<&'static str, Row>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut map = HashMap::new();
        for source in SOURCES {
            for line in source.lines() {
                if line.is_empty() || line.starts_with('#') {
                    continue;
                }
                let cells: Vec<&'static str> = line.split('\t').collect();
                if cells.len() != 7 {
                    continue;
                }
                map.insert(cells[0], [cells[0], cells[1], cells[2], cells[3], cells[4], cells[5], cells[6]]);
            }
        }
        map
    })
}

/// Anahtarın seçili dildeki karşılığı; yoksa İngilizce, o da yoksa anahtarın kendisi.
pub fn t(key: &'static str) -> &'static str {
    lookup(key, get())
}

pub fn lookup(key: &'static str, lang: Lang) -> &'static str {
    match table().get(key) {
        Some(row) => {
            let own = row[lang.index()];
            if own.is_empty() {
                row[Lang::En.index()]
            } else {
                own
            }
        }
        None => key,
    }
}

/// Çizim anında: yazı bir anahtarsa seçili dildeki karşılığı, değilse (ör. biçimlenmiş sayılar) kendisi.
pub fn translate(text: &str) -> &str {
    match table().get(text) {
        Some(row) => {
            let own = row[get().index()];
            if own.is_empty() {
                row[Lang::En.index()]
            } else {
                own
            }
        }
        None => {
            trace(text);
            text
        }
    }
}

/// Geliştirme yardımı: `TINT_I18N_TRACE=1` iken çevirisi olmayan harfli yazıları bir kez yazdırır.
#[cfg(debug_assertions)]
fn trace(text: &str) {
    use std::cell::RefCell;
    use std::collections::HashSet;
    static ON: OnceLock<bool> = OnceLock::new();
    thread_local!(static SEEN: RefCell<HashSet<String>> = RefCell::new(HashSet::new()));
    if *ON.get_or_init(|| std::env::var_os("TINT_I18N_TRACE").is_some())
        && text.chars().any(char::is_alphabetic)
        && SEEN.with(|seen| seen.borrow_mut().insert(text.to_owned()))
    {
        eprintln!("ÇEVİRİSİZ: {text}");
    }
}

#[cfg(not(debug_assertions))]
fn trace(_: &str) {}

/// Yer tutucular: `{}` sıradaki değer, `{1}`, `{2}`… belirli değer (dile göre sıra değişebilir).
pub fn tf(key: &'static str, args: &[&dyn Display]) -> String {
    fill(t(key), args)
}

pub fn fill(pattern: &str, args: &[&dyn Display]) -> String {
    let mut out = String::with_capacity(pattern.len() + 8);
    let mut next = 0;
    let mut rest = pattern;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let Some(close) = after.find('}') else {
            out.push_str(&rest[open..]);
            return out;
        };
        let name = &after[..close];
        let index = if name.is_empty() {
            next += 1;
            Some(next - 1)
        } else {
            name.parse::<usize>().ok().and_then(|n| n.checked_sub(1))
        };
        match index.and_then(|i| args.get(i)) {
            Some(arg) => out.push_str(&arg.to_string()),
            None => {
                out.push('{');
                out.push_str(name);
                out.push('}');
            }
        }
        rest = &after[close + 1..];
    }
    out.push_str(rest);
    out
}

/// Satırdaki tüm anahtarları (testler için).
pub fn keys() -> Vec<&'static str> {
    table().keys().copied().collect()
}

pub fn row(key: &str) -> Option<&'static Row> {
    table().get(key)
}

/// Yazı, Devanagari harfi (ya da yalnızca o yazı tipinde bulunan ₹) içeriyor mu? (Hintçe için şekillendirmeli çizim gerekir.)
pub fn has_devanagari(text: &str) -> bool {
    text.chars().any(|c| ('\u{0900}'..='\u{097F}').contains(&c) || c == '\u{20B9}')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fill_positional_and_indexed() {
        assert_eq!(fill("a {} b {}", &[&1, &"x"]), "a 1 b x");
        assert_eq!(fill("{2} önce {1}", &[&"A", &"B"]), "B önce A");
        assert_eq!(fill("eksik {} {}", &[&1]), "eksik 1 {}");
    }

    #[test]
    fn tags() {
        assert_eq!(Lang::from_tag("hi-IN"), Some(Lang::Hi));
        assert_eq!(Lang::from_tag("pt_BR"), Some(Lang::Pt));
        assert_eq!(Lang::from_tag("in"), Some(Lang::Id));
        assert_eq!(detect("fr-FR"), Lang::En);
    }

    fn placeholders(text: &str) -> usize {
        text.matches("{}").count() + (1..9).filter(|n| text.contains(&format!("{{{n}}}"))).count()
    }

    #[test]
    fn translations_are_never_translated_again() {
        for key in keys() {
            let row = row(key).unwrap();
            for lang in ALL {
                let cell = row[lang.index()];
                if let Some(other) = self::row(cell) {
                    assert_eq!(other[lang.index()], cell, "çift çeviri: {key} -> {cell} / {lang:?}");
                }
            }
        }
    }

    #[test]
    fn every_row_is_complete_and_keeps_placeholders() {
        for key in keys() {
            let row = row(key).unwrap();
            let want = placeholders(row[0]);
            for lang in ALL {
                let cell = row[lang.index()];
                assert!(!cell.is_empty(), "boş çeviri: {key} / {lang:?}");
                assert_eq!(placeholders(cell), want, "yer tutucu uyuşmuyor: {key} / {lang:?}");
            }
        }
    }
}

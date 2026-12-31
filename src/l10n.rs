//! The interface language and its strings: which language is in use (`lang`), `tr`, `text` and
//! `localized_format!` that pick a string in it, and the tables. Chinese and English are written
//! where they are used (English set apart in `en.rs`); the languages beyond them come from the tables below. Each table maps the
//! Chinese string — the key `tr`, `text` and `localized_format!` already
//! carry — to its translation; anything missing shows in English.
//! A count that changes the wording is written `{n|one:# ملف|two:ملفان|other:# ملف}`:
//! the CLDR plural category of the value picks a form (`other` when none
//! fits), and `#` stands for the value.
// 便携版定制: 只剩中英,非 wasm 平台上 web 翻译引擎(refill/fill/pieces/plural…)与精简桩函数无人调用。
// 它们是 wasm web 端的完整逻辑,保留在此供 web 构建使用;非 wasm 上允许其为死代码。
#![allow(dead_code)]
use std::sync::atomic::{AtomicU8, Ordering};

/// `ALL` keeps the variants' order: `LANG` holds a variant's index in it. Chinese strings are the keys:
/// other languages look them up in `l10n` and fall back to English.
/// 便携版定制: 只保留 简体中文 / English,其余 8 种语言已删除。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang { En, Zh }

impl Lang {
    pub const ALL: [Lang; 2] = [Lang::En, Lang::Zh];
    /// The `language` preference value.
    pub fn code(self) -> &'static str { match self { Lang::Zh => "zh", Lang::En => "en" } }
    /// The language's own name, as Settings lists it.
    pub fn name(self) -> &'static str { match self { Lang::Zh => "简体中文", Lang::En => "English" } }
}

static LANG: AtomicU8 = AtomicU8::new(Lang::En as u8);

pub fn lang() -> Lang { Lang::ALL.get(LANG.load(Ordering::Relaxed) as usize).copied().unwrap_or(Lang::En) }
/// The interface language from now on (`prefs::apply`).
pub(crate) fn set_lang(lang: Lang) { LANG.store(lang as u8, Ordering::Relaxed); }
/// Not Chinese: English, or a language that shows English where it has no string yet.
pub fn english() -> bool { lang() != Lang::Zh }
pub fn tr(zh: &'static str, en: &'static str) -> &'static str { match lang() { Lang::Zh => zh, Lang::En => en } }
/// `localized_format!` for a given language: `zh` / `en` build the two
/// originals; other languages refill their translation of `template`.
pub fn localized(lang: Lang, template: &str, zh: impl FnOnce() -> String, en: impl FnOnce() -> String) -> String {
    let _ = template;
    match lang { Lang::Zh => zh(), Lang::En => en() }
}

pub fn label(text: impl AsRef<str>) -> String { translate(text.as_ref(), lang()).to_string() }

pub fn text(text: &str) -> &str { translate(text, lang()) }

/// `localize` for any language: its own string, else the English one.
pub(crate) fn translate(text: &str, lang: Lang) -> &str {
    match lang { Lang::Zh => localize(text, false), Lang::En => localize(text, true) }
}

#[macro_export]
macro_rules! localized_format {
    ($zh:literal, $en:literal $(, $arg:expr)* $(,)?) => {
        // Other languages translate the Chinese template; the values are read back out of the Chinese text.
        $crate::l10n::localized($crate::l10n::lang(), $zh, || format!($zh $(, $arg)*), || format!($en $(, $arg)*))
    };
}

/// User titles are content, not translation keys.
pub fn display_title(title: &str) -> String { crate::model::display_title(title) }

/// Core diagnostics stay independent of UI language. Only known message templates
/// are translated here; captured paths, document IDs and OS errors are preserved.
pub fn diagnostic(message: &str) -> String {
    diagnostic_for(message, english())
}

/// Map a BCP 47 / POSIX locale tag to a supported interface language.
/// 便携版定制: 只识别中文(简中/繁中都落 简中),其余一律 None 由调用方落 English。
pub(crate) fn lang_for_locale(locale: &str) -> Option<Lang> {
    let mut parts = locale.split(['.', '@']).next().unwrap_or("").split(['-', '_']);
    let base = parts.next()?.to_ascii_lowercase();
    if base.is_empty() { return None; }
    if base == "zh" { return Some(Lang::Zh); }
    None
}

/// Pick the first supported system language; saved preferences still win.
pub(crate) fn system_lang() -> Lang {
    sys_locale::get_locales().find_map(|l| lang_for_locale(&l)).unwrap_or(Lang::En)
}

mod en;
pub(crate) use en::localize;
use en::diagnostic_for;

/// `localized_format!` for a count `n`: English takes `one` when `n` is 1;
/// other languages keep using the Chinese template's translation.
#[macro_export]
macro_rules! localized_count {
    ($n:expr, $zh:literal, $one:literal, $other:literal $(, $arg:expr)* $(,)?) => {
        if $n == 1 { $crate::localized_format!($zh, $one $(, $arg)*) } else { $crate::localized_format!($zh, $other $(, $arg)*) }
    };
}
use std::collections::HashMap;

// 便携版定制: 非中英语言表已删除,`strings` 模块不再挂载。

/// `lang`'s column in `strings::Row` (none for Chinese and English, which are written in the source).
/// 便携版: 只有中英两语,无翻译列,恒为 None。
#[cfg(not(target_family = "wasm"))]
fn column(_lang: Lang) -> Option<usize> { None }

#[cfg(not(target_family = "wasm"))]
fn strings(_lang: Lang) -> &'static [(&'static str, &'static str)] { &[] }

#[cfg(not(target_family = "wasm"))]
pub fn get(_lang: Lang, _zh: &str) -> Option<&'static str> { None }

/// Whether `lang`'s strings are here: always, but on the web, once its file came (`load`).
#[cfg(target_family = "wasm")]
pub fn ready(lang: Lang) -> bool { matches!(lang, Lang::Zh | Lang::En) }
#[cfg(not(target_family = "wasm"))]
pub fn ready(_: Lang) -> bool { true }
/// Brings `lang`'s strings (on the web, its file; nothing elsewhere). False if they couldn't come.
pub async fn load(lang: Lang) -> bool {
    #[cfg(target_family = "wasm")]
    if !ready(lang) { return web::load(lang).await }
    ready(lang)
}

/// On the web each language is a file of its own beside the page (build.rs writes `l10n-<code>.bin`:
/// `[u32 key length][key][u32 length][translation]…`, little-endian), fetched for the language in use
/// before the window opens, or when Settings switches to it; the other eight stay out of the wasm.
#[cfg(target_family = "wasm")]
mod web {
    use super::*;
    pub struct Table { pub list: Vec<(&'static str, &'static str)>, pub map: HashMap<&'static str, &'static str> }
    thread_local! { static TABLES: std::cell::RefCell<Vec<(Lang, &'static Table)>> = const { std::cell::RefCell::new(Vec::new()) }; }
    pub fn table(lang: Lang) -> Option<&'static Table> { TABLES.with(|t| t.borrow().iter().find(|(l, _)| *l == lang).map(|(_, t)| *t)) }
    type Loading = futures::future::Shared<futures::future::LocalBoxFuture<'static, bool>>;
    thread_local! { static LOADING: std::cell::RefCell<Vec<(Lang, Loading)>> = const { std::cell::RefCell::new(Vec::new()) }; }
    /// One fetch per language however many ask meanwhile; asked for again after one that failed.
    pub async fn load(lang: Lang) -> bool {
        use futures::FutureExt as _;
        let f = LOADING.with(|l| {
            let mut l = l.borrow_mut();
            if let Some((_, f)) = l.iter().find(|(x, _)| *x == lang) { return f.clone() }
            let f = fetch(lang).boxed_local().shared();
            l.push((lang, f.clone()));
            f
        });
        let ok = f.await;
        if !ok { LOADING.with(|l| l.borrow_mut().retain(|(x, _)| *x != lang)) }
        ok
    }
    async fn fetch(lang: Lang) -> bool {
        let name = format!("l10n-{}.bin", lang.code());
        let bytes = match crate::platform::fetch(&crate::platform::asset_url(&name)).await { Ok(b) => b, Err(e) => { log::warn!("{e}"); return false } };
        let Some(list) = parse(Box::leak(bytes.into_boxed_slice())) else { log::warn!("{name}: malformed"); return false };
        let map = list.iter().copied().collect();
        TABLES.with(|t| t.borrow_mut().push((lang, Box::leak(Box::new(Table { list, map })))));
        true
    }
    fn parse(b: &'static [u8]) -> Option<Vec<(&'static str, &'static str)>> {
        let (mut out, mut i) = (vec![], 0);
        let next = |i: &mut usize| -> Option<&'static str> {
            let n = u32::from_le_bytes(b.get(*i..*i + 4)?.try_into().ok()?) as usize;
            let s = std::str::from_utf8(b.get(*i + 4..*i + 4 + n)?).ok()?;
            *i += 4 + n;
            Some(s)
        };
        while i < b.len() { let k = next(&mut i)?; out.push((k, next(&mut i)?)); }
        Some(out)
    }
}
#[cfg(target_family = "wasm")]
fn strings(lang: Lang) -> &'static [(&'static str, &'static str)] { web::table(lang).map_or(&[], |t| t.list.as_slice()) }
#[cfg(target_family = "wasm")]
pub fn get(lang: Lang, zh: &str) -> Option<&'static str> { web::table(lang)?.map.get(zh).copied() }

/// `text` was formatted from the Chinese `template`: read its values back
/// out and put them into `lang`'s version of the template. A translation
/// names a placeholder as the template does — `{n}`, or `{}` / `{0}` `{1}` …
/// for the unnamed ones in order; format specs only apply in the template.
pub fn refill(lang: Lang, template: &str, text: &str) -> Option<String> {
    let target = get(lang, template)?;
    fill(lang, target, &read_back(template, text)?)
}

/// `refill` against every template of `lang` (core diagnostics arrive already formatted).
pub fn refill_any(lang: Lang, text: &str) -> Option<String> {
    strings(lang).iter().filter(|(zh, _)| zh.contains('{')).find_map(|(zh, _)| refill(lang, zh, text))
}

#[derive(Debug, PartialEq)]
enum Piece { Lit(String), Arg(String), Plural(String, String) }

/// A `format!` string as literal runs and placeholder keys: the name, or the
/// position of an unnamed one.
fn pieces(template: &str) -> Option<Vec<Piece>> {
    let (mut out, mut lit, mut next) = (Vec::new(), String::new(), 0);
    let mut chars = template.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '{' if chars.peek() == Some(&'{') => { chars.next(); lit.push('{'); }
            '}' if chars.peek() == Some(&'}') => { chars.next(); lit.push('}'); }
            '{' => {
                let mut inner = String::new();
                loop { match chars.next()? { '}' => break, c => inner.push(c) } }
                let (head, forms) = match inner.split_once('|') { Some((h, f)) => (h, Some(f)), None => (inner.as_str(), None) };
                let name = head.split(':').next().unwrap_or("").trim();
                let key = if name.is_empty() { next += 1; (next - 1).to_string() } else { name.to_string() };
                if !lit.is_empty() { out.push(Piece::Lit(std::mem::take(&mut lit))); }
                out.push(match forms { Some(f) => Piece::Plural(key, f.to_string()), None => Piece::Arg(key) });
            }
            c => lit.push(c),
        }
    }
    if !lit.is_empty() { out.push(Piece::Lit(lit)); }
    Some(out)
}

fn read_back(template: &str, text: &str) -> Option<HashMap<String, String>> {
    let pieces = pieces(template)?;
    let (mut values, mut rest, mut i) = (HashMap::new(), text, 0);
    while i < pieces.len() {
        match &pieces[i] {
            Piece::Lit(s) => rest = rest.strip_prefix(s.as_str())?,
            Piece::Arg(key) | Piece::Plural(key, _) => {
                let value = match pieces.get(i + 1) {
                    None => std::mem::take(&mut rest),
                    // The last literal is matched from the end, so a value may contain it.
                    Some(Piece::Lit(s)) if i + 2 == pieces.len() => { let v = rest.strip_suffix(s.as_str())?; rest = ""; v }
                    Some(Piece::Lit(s)) => { let (v, next) = rest.split_once(s.as_str())?; rest = next; v }
                    Some(Piece::Arg(_) | Piece::Plural(..)) => return None,
                };
                if values.insert(key.clone(), value.to_string()).is_some_and(|old| old != value) { return None; }
                i += 1;
            }
        }
        i += 1;
    }
    rest.is_empty().then_some(values)
}

fn fill(lang: Lang, target: &str, values: &HashMap<String, String>) -> Option<String> {
    pieces(target)?.into_iter().map(|p| match p {
        Piece::Lit(s) => Some(s),
        Piece::Arg(key) => values.get(&key).cloned(),
        Piece::Plural(key, forms) => values.get(&key).map(|v| plural(lang, &forms, v)),
    }).collect()
}

/// The form of `one:…|few:…|other:…` that `value`'s plural category takes, `#` filled in.
/// 便携版定制: 只剩中英,两者复数都归 `other`;`one:` 形对英文 `n == 1` 仍生效。
fn plural(lang: Lang, forms: &str, value: &str) -> String {
    use icu_plurals::{PluralCategory, PluralRules};
    thread_local! {
        static RULES: Vec<Option<PluralRules>> = Lang::ALL.iter().map(|l| {
            let locale = icu_locale_core::Locale::try_from_str(l.code()).ok()?;
            PluralRules::try_new_cardinal(locale.into()).ok()
        }).collect();
    }
    let i = Lang::ALL.iter().position(|l| *l == lang);
    let category = value.trim().parse::<u64>().ok().and_then(|n| RULES.with(|r| Some(r[i?].as_ref()?.category_for(n))));
    let mut other = None;
    for form in forms.split('|') {
        let Some((name, text)) = form.split_once(':') else { continue };
        let name = PluralCategory::get_for_cldr_string(name.trim());
        if name.is_some() && name == category { return text.replace('#', value); }
        if name == Some(PluralCategory::Other) { other = Some(text); }
    }
    other.unwrap_or(value).replace('#', value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_are_read_back_into_the_translation() {
        // 便携版定制: 非中英语言的读回测试已删(只剩中英,无翻译表)。保留占位以防编译器对 mod tests 的告警。
        let values = read_back("{h:02}:{mi:02}", "09:05").unwrap();
        assert_eq!(values["mi"], "05");
        assert!(read_back("{a}{b}", "12").is_none(), "adjacent placeholders are ambiguous");
        assert_eq!(pieces("{{x}} {}").unwrap(), vec![Piece::Lit("{x} ".into()), Piece::Arg("0".into())]);
    }

    // 便携版定制: counts_pick_their_plural_form / plural_forms_are_well_formed /
    // translations_only_use_their_templates_placeholders / every_key_is_in_the_source
    // 均依赖已删除的非中英语言表,一并移除。
}

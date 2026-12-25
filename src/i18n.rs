//! Interface texts in the user's language.
//!
//! Every text the app shows is a Fluent message (<https://projectfluent.org>):
//! `t!("close-settings")` looks its id up in the chosen language and then in
//! English. A language is one `.ftl` file. Those in `assets/languages` ship
//! with the app. A file in the `languages` folder next to `settings.json`
//! adds a language, or replaces texts of a shipped one, and is read again
//! when it changes.
//!
//! Left-to-right languages only: gpui does not mirror a layout.

use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};
use std::time::SystemTime;

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentResource, FluentValue};
use unic_langid::LanguageIdentifier;

pub use fluent_bundle::FluentArgs as Args;

/// The `language` setting that follows the system's languages.
pub const SYSTEM: &str = "system";
const ENGLISH: &str = "en";
/// The message every catalog names its language with.
const NAME_ID: &str = "language-name";

/// The languages that ship with the app, English first. Settings lists them
/// in this order.
const BUILT_IN: &[(&str, &str)] = &[
    ("en", include_str!("../assets/languages/en.ftl")),
    ("zh-CN", include_str!("../assets/languages/zh-CN.ftl")),
    ("uk", include_str!("../assets/languages/uk.ftl")),
    ("be", include_str!("../assets/languages/be.ftl")),
    ("pl", include_str!("../assets/languages/pl.ftl")),
    ("ru", include_str!("../assets/languages/ru.ftl")),
    ("de", include_str!("../assets/languages/de.ftl")),
    ("es", include_str!("../assets/languages/es.ftl")),
    ("fr", include_str!("../assets/languages/fr.ftl")),
    ("pt-BR", include_str!("../assets/languages/pt-BR.ftl")),
    ("ja", include_str!("../assets/languages/ja.ftl")),
];

type Bundle = FluentBundle<FluentResource>;

/// The texts of the chosen language, with what they fall back to.
struct Catalog {
    code: String,
    /// The chosen language first (the user's file before the shipped one),
    /// English last.
    bundles: Vec<Bundle>,
}

static CATALOG: RwLock<Option<Arc<Catalog>>> = RwLock::new(None);

/// A language the interface can be in.
#[derive(Clone, Debug, PartialEq)]
pub struct Language {
    /// What the `language` setting takes: `uk`, `zh-CN`.
    pub code: String,
    /// In the language itself.
    pub name: String,
    /// From a file in the user's `languages` folder.
    pub user: bool,
}

/// The text of `id` in the chosen language, with `args` filled in. Used
/// through `t!`.
pub fn text(id: &str, args: Option<&Args>) -> String {
    let text = catalog().text(id, args);
    // A catalog writes shortcuts the macOS way, "⌘⇧R"; on Linux and Windows
    // that reads "Ctrl+Shift+R".
    if cfg!(target_os = "macos") || !text.contains(['⌘', '⌃', '⌥', '⇧']) {
        text
    } else {
        crate::keys::in_text(&text)
    }
}

/// `t!("id")`, or `t!("id", name = value, count = 3)` for a text with
/// `{ $name }` in it. A number picks the plural form.
macro_rules! t {
    ($id:literal) => {
        $crate::i18n::text($id, None)
    };
    ($id:literal, $($name:ident = $value:expr),+ $(,)?) => {{
        let mut args = $crate::i18n::Args::new();
        $( args.set(stringify!($name), $crate::i18n::Arg::value(&$value)); )+
        $crate::i18n::text($id, Some(&args))
    }};
}

/// What `t!` takes for a `{ $name }`: text, or a number, which also picks
/// the plural form. `t!` borrows the value, so nothing is moved into it.
pub trait Arg {
    fn value(&self) -> FluentValue<'static>;
}

impl<T: Arg + ?Sized> Arg for &T {
    fn value(&self) -> FluentValue<'static> {
        (**self).value()
    }
}

macro_rules! text_args {
    ($($kind:ty),+) => {
        $(impl Arg for $kind {
            fn value(&self) -> FluentValue<'static> {
                FluentValue::String(self.to_string().into())
            }
        })+
    };
}
text_args!(
    str,
    String,
    gpui::SharedString,
    std::path::Display<'_>,
    std::borrow::Cow<'_, str>,
    std::io::Error,
    crate::machine::Failure,
    serde_json::Error,
    std::process::ExitStatus,
    crate::pi::Version,
    char
);

/// A value of pi's JSON as it reads: text without its quotes.
impl Arg for serde_json::Value {
    fn value(&self) -> FluentValue<'static> {
        match self {
            serde_json::Value::String(text) => text.value(),
            serde_json::Value::Number(number) => match number.as_f64() {
                Some(number) => number.value(),
                None => number.to_string().value(),
            },
            other => other.to_string().value(),
        }
    }
}

macro_rules! number_args {
    ($($kind:ty),+) => {
        $(impl Arg for $kind {
            fn value(&self) -> FluentValue<'static> {
                FluentValue::from(*self)
            }
        })+
    };
}
number_args!(usize, u64, u32, i64, i32, f32, f64);

fn catalog() -> Arc<Catalog> {
    if let Some(catalog) = CATALOG.read().ok().and_then(|catalog| catalog.clone()) {
        return catalog;
    }
    // Before the settings are read, and in tests: English.
    let catalog = Arc::new(Catalog::build(ENGLISH, None).0);
    if let Ok(mut current) = CATALOG.write() {
        current.get_or_insert_with(|| catalog.clone());
    }
    catalog
}

/// Makes `setting` the language of the interface: [`SYSTEM`] or a code.
/// Returns the code now in use and what is wrong with the files read.
pub fn select(setting: &str, user_directory: Option<&Path>) -> (String, Vec<String>) {
    let code = if setting.eq_ignore_ascii_case(SYSTEM) {
        let available = languages(user_directory);
        system_language(sys_locale::get_locales(), &available)
    } else {
        setting.to_string()
    };
    let (catalog, problems) = Catalog::build(&code, user_directory);
    let code = catalog.code.clone();
    if let Ok(mut current) = CATALOG.write() {
        *current = Some(Arc::new(catalog));
    }
    (code, problems)
}

/// The shipped languages and the user's, by name.
pub fn languages(user_directory: Option<&Path>) -> Vec<Language> {
    let mut languages: Vec<Language> = BUILT_IN
        .iter()
        .map(|(code, source)| Language {
            code: code.to_string(),
            name: name_in(source).unwrap_or_else(|| code.to_string()),
            user: false,
        })
        .collect();
    for (code, path) in user_files(user_directory) {
        // A user's file for a shipped language changes its texts, not the list.
        if languages
            .iter()
            .any(|language| language.code.eq_ignore_ascii_case(&code))
        {
            continue;
        }
        let name = std::fs::read_to_string(&path)
            .ok()
            .and_then(|source| name_in(&source))
            .unwrap_or_else(|| code.clone());
        languages.push(Language {
            code,
            name,
            user: true,
        });
    }
    // The user's own come after the shipped ones, by name.
    languages[BUILT_IN.len()..].sort_by_key(|language| language.name.to_lowercase());
    languages
}

/// `<code>.ftl` files of the user's folder.
fn user_files(directory: Option<&Path>) -> Vec<(String, PathBuf)> {
    let Some(directory) = directory else {
        return Vec::new();
    };
    let mut files: Vec<(String, PathBuf)> = std::fs::read_dir(directory)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "ftl"))
        .filter_map(|path| Some((path.file_stem()?.to_str()?.to_string(), path)))
        .collect();
    files.sort();
    files
}

/// What a catalog calls its language.
fn name_in(source: &str) -> Option<String> {
    let (bundle, _) = bundle(ENGLISH, source.to_string());
    let pattern = bundle.get_message(NAME_ID)?.value()?;
    let name = bundle.format_pattern(pattern, None, &mut Vec::new());
    Some(name.trim().to_string()).filter(|name| !name.is_empty())
}

/// One file's texts. A file with mistakes still gives the texts that parse;
/// the mistakes come back as lines to show.
fn bundle(code: &str, source: String) -> (Bundle, Vec<String>) {
    let (resource, mut problems) = match FluentResource::try_new(source) {
        Ok(resource) => (resource, Vec::new()),
        Err((resource, errors)) => (
            resource,
            errors.iter().map(|error| error.to_string()).collect(),
        ),
    };
    // The plural forms follow the language of the code; an unknown code
    // gets English's two.
    let language: LanguageIdentifier = code
        .parse()
        .unwrap_or_else(|_| ENGLISH.parse().expect("a language code"));
    let mut bundle = Bundle::new_concurrent(vec![language]);
    // No direction marks around the values filled in: they are invisible
    // characters in copied text, and there is no right-to-left layout.
    bundle.set_use_isolating(false);
    if let Err(errors) = bundle.add_resource(resource) {
        problems.extend(errors.iter().map(|error| error.to_string()));
    }
    (bundle, problems)
}

impl Catalog {
    /// The catalog for `code`, falling back to English when there is no
    /// such language.
    fn build(code: &str, user_directory: Option<&Path>) -> (Self, Vec<String>) {
        let user = user_files(user_directory);
        let shipped = |code: &str| {
            BUILT_IN
                .iter()
                .find(|(known, _)| known.eq_ignore_ascii_case(code))
        };
        let user_file = |code: &str| {
            user.iter()
                .find(|(known, _)| known.eq_ignore_ascii_case(code))
        };
        let known = shipped(code).is_some() || user_file(code).is_some();
        let mut problems = Vec::new();
        if !known && !code.eq_ignore_ascii_case(ENGLISH) {
            problems.push(format!(
                "No language \"{code}\": there is no {code}.ftl in the languages folder. Using English."
            ));
        }
        let code = if known { code } else { ENGLISH };

        let mut bundles = Vec::new();
        let mut chain = vec![code];
        if !code.eq_ignore_ascii_case(ENGLISH) {
            chain.push(ENGLISH);
        }
        for code in chain {
            if let Some((_, path)) = user_file(code) {
                match std::fs::read_to_string(path) {
                    Ok(source) => {
                        let (bundle, errors) = bundle(code, source);
                        let file = path.file_name().unwrap_or_default().to_string_lossy();
                        problems.extend(errors.into_iter().map(|error| format!("{file}: {error}")));
                        bundles.push(bundle);
                    }
                    Err(error) => problems.push(format!("{}: {error}", path.display())),
                }
            }
            if let Some((_, source)) = shipped(code) {
                bundles.push(bundle(code, source.to_string()).0);
            }
        }
        let code = shipped(code)
            .map(|(code, _)| code.to_string())
            .or_else(|| user_file(code).map(|(code, _)| code.clone()))
            .unwrap_or_else(|| ENGLISH.to_string());
        (Self { code, bundles }, problems)
    }

    fn text(&self, id: &str, args: Option<&Args>) -> String {
        for bundle in &self.bundles {
            if let Some(pattern) = bundle.get_message(id).and_then(|message| message.value()) {
                return bundle
                    .format_pattern(pattern, args, &mut Vec::new())
                    .into_owned();
            }
        }
        // A text no catalog has shows as its id, which is easy to search for.
        id.to_string()
    }
}

/// The first of the system's languages that there is a catalog for. `ru-PL`
/// takes `ru`; `zh-Hans-CN` takes `zh-CN`.
fn system_language(locales: impl Iterator<Item = String>, available: &[Language]) -> String {
    let parse = |code: &str| code.parse::<LanguageIdentifier>().ok();
    for locale in locales {
        let Some(wanted) = parse(&locale) else {
            continue;
        };
        let candidates: Vec<(&Language, LanguageIdentifier)> = available
            .iter()
            .filter_map(|language| Some((language, parse(&language.code)?)))
            .filter(|(_, known)| known.language == wanted.language)
            // Simplified Chinese is not offered to a reader of Traditional.
            .filter(|(_, known)| traditional_chinese(known) == traditional_chinese(&wanted))
            .collect();
        let found = candidates
            .iter()
            .find(|(_, known)| known.region.is_some() && known.region == wanted.region)
            .or_else(|| candidates.first());
        if let Some((language, _)) = found {
            return language.code.clone();
        }
    }
    ENGLISH.to_string()
}

/// A new file in the user's folder to write a language in: the English
/// texts under a note on what to do with them. Returns its path and code.
pub fn create_language_file(directory: &Path) -> Result<(PathBuf, String), String> {
    std::fs::create_dir_all(directory).map_err(|error| error.to_string())?;
    let (code, path) = (1..)
        .map(|number| {
            let code = if number == 1 {
                "my-language".to_string()
            } else {
                format!("my-language-{number}")
            };
            let path = directory.join(format!("{code}.ftl"));
            (code, path)
        })
        .find(|(_, path)| !path.exists())
        .unwrap_or_default();
    // Everything after the name of the language is kept as it is.
    let english = BUILT_IN[0].1;
    let texts = english
        .split_once("language-name = English\n")
        .map_or(english, |(_, texts)| texts);
    std::fs::write(&path, format!("{NEW_LANGUAGE_HEADER}{texts}"))
        .map_err(|error| error.to_string())?;
    Ok((path, code))
}

const NEW_LANGUAGE_HEADER: &str = "\
# A language for Pi GPUI. Translate the text after each \"=\"; the app shows
# an edit as soon as this file is saved.
#
# Name the file after the code of the language: de.ftl, pt-BR.ftl. The code
# decides how numbers pick a plural form, and it is what \"language\" in
# settings.json takes. After renaming, pick the language in Settings again.
#
# The format is Fluent (https://projectfluent.org/fluent/guide/).
#   id = Text with a { $name } that the app fills in.
# Keep the ids and the { $names } as they are. A text that is missing here is
# shown in English. Shortcuts are written the macOS way (⌘⇧R); on Linux and
# Windows the app shows them as Ctrl+Shift+R.
#
# To share the language with everyone, send the file to
# https://github.com/bytesbay/pi-gpui (see docs/LANGUAGES.md there).

# The name of this language, in the language itself.
language-name = My language
";

/// Whether a Chinese locale is written in Traditional characters.
fn traditional_chinese(locale: &LanguageIdentifier) -> bool {
    locale.language.as_str() == "zh"
        && match locale.script {
            Some(script) => script.as_str() == "Hant",
            None => locale
                .region
                .is_some_and(|region| matches!(region.as_str(), "TW" | "HK" | "MO")),
        }
}

/// The user's language files, to notice when one changes.
pub struct UserLanguages {
    pub directory: Option<PathBuf>,
    /// The shipped languages and the user's.
    pub available: Vec<Language>,
    /// What is wrong with the files, or with the `language` setting.
    pub problems: Vec<String>,
    /// The code in use.
    pub current: String,
    stamp: Vec<(PathBuf, Option<SystemTime>)>,
}

impl gpui::Global for UserLanguages {}

impl UserLanguages {
    pub fn new(directory: Option<PathBuf>) -> Self {
        Self {
            directory,
            available: Vec::new(),
            problems: Vec::new(),
            current: ENGLISH.to_string(),
            stamp: Vec::new(),
        }
    }

    /// Whether a file was added, removed or saved since the texts were read.
    pub fn changed(&self) -> bool {
        self.files() != self.stamp
    }

    fn files(&self) -> Vec<(PathBuf, Option<SystemTime>)> {
        user_files(self.directory.as_deref())
            .into_iter()
            .map(|(_, path)| {
                let modified = std::fs::metadata(&path)
                    .and_then(|metadata| metadata.modified())
                    .ok();
                (path, modified)
            })
            .collect()
    }

    /// Reads the texts for the `language` setting from the files as they
    /// are now. Whoever observes this global then shows them.
    pub fn apply(&mut self, setting: &str) {
        self.stamp = self.files();
        self.available = languages(self.directory.as_deref());
        let (current, problems) = select(setting, self.directory.as_deref());
        self.current = current;
        self.problems = problems;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str, files: &[(&str, &str)]) -> PathBuf {
        let directory =
            std::env::temp_dir().join(format!("pi-gpui-languages-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&directory).unwrap();
        for (file, source) in files {
            std::fs::write(directory.join(file), source).unwrap();
        }
        directory
    }

    #[test]
    fn shipped_catalogs_have_no_mistakes() {
        for (code, source) in BUILT_IN {
            let (_, problems) = bundle(code, source.to_string());
            assert_eq!(problems, Vec::<String>::new(), "{code}.ftl");
            assert!(name_in(source).is_some(), "{code}.ftl has no {NAME_ID}");
        }
        assert_eq!(BUILT_IN[0].0, ENGLISH);
        let listed: Vec<String> = languages(None)
            .into_iter()
            .map(|language| language.name)
            .collect();
        assert_eq!(
            listed,
            [
                "English",
                "简体中文",
                "Українська",
                "Беларуская",
                "Polski",
                "Русский",
                "Deutsch",
                "Español",
                "Français",
                "Português (Brasil)",
                "日本語"
            ]
        );
    }

    #[test]
    fn a_users_file_adds_a_language_and_falls_back_to_english() {
        let directory = folder(
            "new",
            &[(
                "eo.ftl",
                "language-name = Esperanto\ngreeting = Saluton, { $name }!\n",
            )],
        );
        let listed = languages(Some(&directory));
        assert!(listed.contains(&Language {
            code: "eo".into(),
            name: "Esperanto".into(),
            user: true
        }));
        let (catalog, problems) = Catalog::build("eo", Some(&directory));
        assert_eq!(problems, Vec::<String>::new());
        assert_eq!(catalog.code, "eo");
        let mut args = Args::new();
        args.set("name", "Ada");
        assert_eq!(catalog.text("greeting", Some(&args)), "Saluton, Ada!");
        // Not in eo.ftl: English has it.
        assert_eq!(catalog.text(NAME_ID, None), "Esperanto");
        assert_eq!(catalog.text("no-such-text", None), "no-such-text");
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_users_file_for_a_shipped_language_replaces_single_texts() {
        let directory = folder("override", &[("en.ftl", "language-name = Plain English\n")]);
        let (catalog, _) = Catalog::build("en", Some(&directory));
        assert_eq!(catalog.text(NAME_ID, None), "Plain English");
        // Still one English in the list, under its shipped name.
        let english: Vec<Language> = languages(Some(&directory))
            .into_iter()
            .filter(|language| language.code == "en")
            .collect();
        assert_eq!(english.len(), 1);
        assert!(!english[0].user);
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn english_reads_right_with_values_filled_in() {
        assert_eq!(
            t!(
                "time-full",
                day = 12u32,
                month = 11u32,
                year = "2025",
                time = "14:05:09"
            ),
            "12 Nov 2025, 14:05:09"
        );
        assert_eq!(
            t!("chat-tree-summary", entries = 1usize, branches = 0usize),
            "1 entry, no branches"
        );
        assert_eq!(
            t!("chat-tree-summary", entries = 12usize, branches = 2usize),
            "12 entries, 2 branch points"
        );
    }

    #[test]
    fn belarusian_picks_its_plural_forms() {
        let (catalog, problems) = Catalog::build("be", None);
        assert_eq!(problems, Vec::<String>::new());
        let lines = |count: usize| {
            let mut args = Args::new();
            args.set("count", Arg::value(&count));
            catalog.text("log-lines", Some(&args))
        };
        assert_eq!(lines(1), "1 радок");
        assert_eq!(lines(3), "3 радкі");
        assert_eq!(lines(5), "5 радкоў");
        assert_eq!(lines(21), "21 радок");
    }

    #[test]
    fn german_picks_its_plural_forms() {
        let (catalog, problems) = Catalog::build("de", None);
        assert_eq!(problems, Vec::<String>::new());
        let lines = |count: usize| {
            let mut args = Args::new();
            args.set("count", Arg::value(&count));
            catalog.text("log-lines", Some(&args))
        };
        assert_eq!(lines(1), "1 Zeile");
        assert_eq!(lines(3), "3 Zeilen");
        assert_eq!(lines(21), "21 Zeilen");
    }

    #[test]
    fn a_number_picks_the_plural_form_of_the_language() {
        let source = "sessions = { $count ->\n    [one] { $count } сессия\n    [few] { $count } сессии\n   *[many] { $count } сессий\n}\n";
        let directory = folder("plural", &[("ru.ftl", source)]);
        let (catalog, problems) = Catalog::build("ru", Some(&directory));
        assert_eq!(problems, Vec::<String>::new());
        let count = |count: usize| {
            let mut args = Args::new();
            args.set("count", Arg::value(&count));
            catalog.text("sessions", Some(&args))
        };
        assert_eq!(count(1), "1 сессия");
        assert_eq!(count(3), "3 сессии");
        assert_eq!(count(5), "5 сессий");
        assert_eq!(count(21), "21 сессия");
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn an_unknown_language_and_a_broken_file_are_reported() {
        let (catalog, problems) = Catalog::build("xx", None);
        assert_eq!(catalog.code, "en");
        assert_eq!(problems.len(), 1);
        assert!(problems[0].contains("xx.ftl"), "{problems:?}");

        let directory = folder(
            "broken",
            &[(
                "eo.ftl",
                "language-name = Esperanto\nthis is not fluent\nfine = Bone\n",
            )],
        );
        let (catalog, problems) = Catalog::build("eo", Some(&directory));
        assert!(
            problems
                .iter()
                .any(|problem| problem.starts_with("eo.ftl: ")),
            "{problems:?}"
        );
        // The lines that parse still work.
        assert_eq!(catalog.text("fine", None), "Bone");
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn the_system_language_is_the_first_one_there_is_a_catalog_for() {
        let available: Vec<Language> = ["en", "ru", "uk", "zh-CN", "pt-BR", "pt-PT"]
            .into_iter()
            .map(|code| Language {
                code: code.into(),
                name: code.into(),
                user: false,
            })
            .collect();
        let pick = |locales: &[&str]| {
            system_language(locales.iter().map(|locale| locale.to_string()), &available)
        };
        assert_eq!(pick(&["en-US", "ru-PL", "uk-PL"]), "en");
        assert_eq!(pick(&["ru-PL", "en-US"]), "ru");
        assert_eq!(pick(&["de-DE", "uk-UA"]), "uk");
        assert_eq!(pick(&["zh-Hans-CN"]), "zh-CN");
        assert_eq!(pick(&["zh-SG", "en-US"]), "zh-CN");
        assert_eq!(pick(&["zh-Hant-TW", "ru-RU"]), "ru");
        assert_eq!(pick(&["zh-HK"]), "en");
        assert_eq!(pick(&["pt-PT"]), "pt-PT");
        assert_eq!(pick(&["pt-AO"]), "pt-BR");
        assert_eq!(pick(&["ja-JP"]), "en");
        assert_eq!(pick(&[]), "en");
    }

    /// `id` to its text and the `{ $names }` in it, as written in a catalog.
    fn messages(source: &str) -> Vec<(String, String)> {
        let mut found: Vec<(String, String)> = Vec::new();
        for line in source.lines() {
            let id = line.split_once(" =").map(|(id, _)| id).filter(|id| {
                !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
            });
            match id {
                Some(id) => found.push((id.to_string(), line.to_string())),
                None if line.starts_with([' ', '}']) => {
                    if let Some((_, text)) = found.last_mut() {
                        text.push('\n');
                        text.push_str(line);
                    }
                }
                None => {}
            }
        }
        found
    }

    fn names(text: &str) -> Vec<String> {
        let mut names: Vec<String> = text
            .split('$')
            .skip(1)
            .map(|rest| {
                rest.chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                    .collect()
            })
            .collect();
        names.sort();
        names.dedup();
        names
    }

    /// A shipped language has every text of English, no text of its own,
    /// and no `{ $name }` the app does not fill in.
    #[test]
    fn shipped_languages_follow_english() {
        let english = messages(BUILT_IN[0].1);
        for (code, source) in &BUILT_IN[1..] {
            let translated = messages(source);
            let missing: Vec<&String> = english
                .iter()
                .map(|(id, _)| id)
                .filter(|id| !translated.iter().any(|(known, _)| known == *id))
                .collect();
            assert_eq!(missing, Vec::<&String>::new(), "missing in {code}.ftl");
            for (id, text) in &translated {
                let Some((_, original)) = english.iter().find(|(known, _)| known == id) else {
                    panic!("{code}.ftl has {id}, which English does not");
                };
                let known = names(original);
                let unknown: Vec<String> = names(text)
                    .into_iter()
                    .filter(|name| !known.contains(name))
                    .collect();
                assert_eq!(unknown, Vec::<String>::new(), "{id} in {code}.ftl");
            }
        }
    }

    /// Every text of every shipped language comes out without an error
    /// when its `{ $names }` are filled in.
    #[test]
    fn shipped_texts_format() {
        for (code, source) in BUILT_IN {
            let (bundle, _) = bundle(code, source.to_string());
            // A text may show another one, so every name gets a value.
            let all = names(source);
            for (id, _) in messages(source) {
                for number in [0usize, 1, 2, 5, 21] {
                    let mut args = Args::new();
                    for name in &all {
                        args.set(name.clone(), Arg::value(&number));
                    }
                    let pattern = bundle
                        .get_message(&id)
                        .and_then(|message| message.value())
                        .unwrap_or_else(|| panic!("{id} in {code}.ftl has no text"));
                    let mut errors = Vec::new();
                    let shown = bundle.format_pattern(pattern, Some(&args), &mut errors);
                    assert!(errors.is_empty(), "{id} in {code}.ftl: {errors:?}");
                    assert!(!shown.trim().is_empty(), "{id} in {code}.ftl is empty");
                }
            }
        }
    }

    /// Every `t!("id")` in the source has its text in the English catalog.
    #[test]
    fn every_text_the_app_asks_for_is_in_english() {
        let english = BUILT_IN[0].1;
        let (bundle, _) = bundle(ENGLISH, english.to_string());
        let mut missing = Vec::new();
        let mut stack = vec![PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/src"))];
        while let Some(path) = stack.pop() {
            if path.is_dir() {
                stack.extend(
                    std::fs::read_dir(&path)
                        .unwrap()
                        .flatten()
                        .map(|entry| entry.path()),
                );
                continue;
            }
            if path.extension().is_none_or(|extension| extension != "rs") {
                continue;
            }
            // This file only has the macro and examples of its use.
            if path.ends_with("i18n.rs") {
                continue;
            }
            let source = std::fs::read_to_string(&path).unwrap();
            for (index, _) in source.match_indices("t!(\"") {
                // `assert!(…)`, `format!(…)` and the like end in `t!(` too.
                if source[..index]
                    .chars()
                    .next_back()
                    .is_some_and(|before| before.is_alphanumeric() || before == '_')
                {
                    continue;
                }
                let rest = &source[index + 4..];
                let id = &rest[..rest.find('"').unwrap_or(0)];
                if !bundle.has_message(id) {
                    missing.push(format!("{id} ({})", path.display()));
                }
            }
        }
        assert_eq!(
            missing,
            Vec::<String>::new(),
            "not in assets/languages/en.ftl"
        );
    }
}

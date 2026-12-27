//! Syntax highlighting for code blocks in answers: syntect with bat's syntax
//! set (two-face), pure Rust regexes. Colors come from the theme's
//! `SyntaxColors`, mapped from TextMate scopes the way editor themes do.

use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::ops::Range;
use std::rc::Rc;
use std::str::FromStr;
use std::sync::OnceLock;

use gpui::{Hsla, Rgba};
use syntect::easy::HighlightLines;
use syntect::highlighting::{
    Color as SyntectColor, ScopeSelectors, StyleModifier, Theme, ThemeItem, ThemeSettings,
};
use syntect::parsing::SyntaxSet;
use syntect::util::LinesWithEndings;

use crate::ui::{SyntaxColors, ThemeColors};

/// Larger blocks are shown plain; highlighting them would cost frames.
pub(crate) const MAX_HIGHLIGHTED_BYTES: usize = 100_000;
const CACHE_LIMIT: usize = 256;
/// Lines and bytes scanned when sniffing whether a tool output is a diff.
const MAX_DIFF_SNIFF_LINES: usize = 200;
const MAX_DIFF_SNIFF_BYTES: usize = 64 * 1024;

pub type Highlights = Rc<Vec<(Range<usize>, Hsla)>>;
pub type StyledHighlight = (Range<usize>, Hsla, Option<Hsla>);
pub type DiffHighlights = Rc<Vec<StyledHighlight>>;

pub fn is_diff_language(language: Option<&str>) -> bool {
    language.is_some_and(|language| {
        language.eq_ignore_ascii_case("diff") || language.eq_ignore_ascii_case("patch")
    })
}

/// Foreground and optional background tint for one line of a diff.
///
/// Covers standard unified diffs (`+`, `-`, `@@`, `diff --git`, `---`, `+++`)
/// and pi's line-numbered `edit` diffs (`+42 ...`, `-42 ...`).
pub fn diff_line_style(line: &str, colors: &ThemeColors) -> Option<(Hsla, Option<Hsla>)> {
    let trimmed = line.trim_end_matches(['\r', '\n']);
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.starts_with("@@ ") || trimmed == "@@" {
        return Some((
            colors.text_accent,
            Some(colors.info_background.opacity(0.5)),
        ));
    }
    if trimmed.starts_with("diff --git ")
        || trimmed.starts_with("index ")
        || trimmed.starts_with("--- ")
        || trimmed.starts_with("+++ ")
        || trimmed == "---"
        || trimmed == "+++"
    {
        return Some((colors.text_muted, None));
    }
    if trimmed.starts_with('+') {
        return Some((colors.success, Some(colors.success.opacity(0.12))));
    }
    if trimmed.starts_with('-') {
        return Some((colors.error, Some(colors.error.opacity(0.12))));
    }
    None
}

/// Line-level diff highlights (foreground + background tint) for `diff`/`patch`
/// code blocks and diff tool outputs. Cached by content like `highlight`, so a
/// block re-rendered every frame is classified once.
pub fn highlight_diff(text: &str, colors: &ThemeColors) -> DiffHighlights {
    if text.len() > MAX_HIGHLIGHTED_BYTES {
        return DiffHighlights::default();
    }
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    (
        text,
        colors.text_accent,
        colors.text_muted,
        colors.info_background,
        colors.success,
        colors.error,
    )
        .hash(&mut hasher);
    let key = hasher.finish();
    if let Some(cached) = DIFF_CACHE.with(|cache| cache.borrow().get(&key).cloned()) {
        return cached;
    }
    let mut spans = Vec::new();
    let mut offset = 0;
    for line in LinesWithEndings::from(text) {
        let len = line.len();
        let trimmed_len = line.trim_end_matches(['\r', '\n']).len();
        if trimmed_len > 0
            && let Some((color, background)) = diff_line_style(line, colors)
        {
            spans.push((offset..offset + trimmed_len, color, background));
        }
        offset += len;
    }
    let spans = Rc::new(spans);
    DIFF_CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        if cache.len() >= CACHE_LIMIT {
            cache.clear();
        }
        cache.insert(key, spans.clone());
    });
    spans
}

/// Whether `text` looks like a diff. Inspects at most the first
/// `MAX_DIFF_SNIFF_LINES` lines and `MAX_DIFF_SNIFF_BYTES` bytes, so
/// multi-megabyte logs stay fast.
///
/// Outside `edit` tools, requires unified diff markers (`diff --git`, a hunk
/// header, or `---` directly followed by `+++`) so normal shell output with
/// flags, bullet lists or `--- FAIL` lines is never miscolored.
pub fn looks_like_diff(text: &str, is_edit_tool: bool) -> bool {
    let mut end = text.len().min(MAX_DIFF_SNIFF_BYTES);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    let mut previous_was_old_header = false;
    for line in text[..end].lines().take(MAX_DIFF_SNIFF_LINES) {
        if line.starts_with("diff --git ")
            || (line.starts_with("@@ -") && line[4..].contains(" @@"))
            || (previous_was_old_header && line.starts_with("+++ "))
        {
            return true;
        }
        previous_was_old_header = line.starts_with("--- ");
        if is_edit_tool
            && !line.starts_with("---")
            && !line.starts_with("+++")
            && (line.starts_with('+') || line.starts_with('-'))
        {
            return true;
        }
    }
    false
}

fn syntaxes() -> &'static SyntaxSet {
    static SYNTAXES: OnceLock<SyntaxSet> = OnceLock::new();
    SYNTAXES.get_or_init(two_face::syntax::extra_newlines)
}

/// Loads the syntax set on a background thread, so the first code block
/// does not wait for it.
pub fn preload() {
    std::thread::spawn(|| {
        syntaxes();
    });
}

thread_local! {
    static CACHE: RefCell<HashMap<u64, Highlights>> = RefCell::new(HashMap::new());
    static DIFF_CACHE: RefCell<HashMap<u64, DiffHighlights>> = RefCell::new(HashMap::new());
}

/// Colored ranges for `code`, or `None` for unknown languages. Results are
/// cached by content, so a block re-rendered every frame is highlighted once
/// (and once per change while it streams).
pub fn highlight(code: &str, language: Option<&str>, colors: &SyntaxColors) -> Option<Highlights> {
    let language = language?;
    if code.len() > MAX_HIGHLIGHTED_BYTES {
        return None;
    }
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    (code, language, colors.keyword.to_string()).hash(&mut hasher);
    let key = hasher.finish();
    if let Some(cached) = CACHE.with(|cache| cache.borrow().get(&key).cloned()) {
        return Some(cached);
    }
    let highlights = Rc::new(compute(code, language, colors)?);
    CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        if cache.len() >= CACHE_LIMIT {
            cache.clear();
        }
        cache.insert(key, highlights.clone());
    });
    Some(highlights)
}

/// `highlight` without the cache, for a file read on a background thread:
/// the result is kept by the caller, so a cache there would only hold memory.
pub fn highlight_uncached(
    code: &str,
    language: Option<&str>,
    colors: &SyntaxColors,
) -> Option<Vec<(Range<usize>, Hsla)>> {
    let language = language?;
    if code.len() > MAX_HIGHLIGHTED_BYTES {
        return None;
    }
    compute(code, language, colors)
}

fn compute(code: &str, language: &str, colors: &SyntaxColors) -> Option<Vec<(Range<usize>, Hsla)>> {
    let set = syntaxes();
    let syntax = set
        .find_syntax_by_token(language)
        .or_else(|| set.find_syntax_by_extension(language))?;
    let theme = theme(colors);
    let mut highlighter = HighlightLines::new(syntax, &theme);
    let mut highlights = Vec::new();
    let mut offset = 0;
    for line in LinesWithEndings::from(code) {
        for (style, text) in highlighter.highlight_line(line, set).ok()? {
            let range = offset..offset + text.len();
            offset = range.end;
            if style.foreground != DEFAULT && !text.trim().is_empty() {
                highlights.push((range, to_hsla(style.foreground)));
            }
        }
    }
    Some(highlights)
}

/// Marks "no rule matched": such text keeps the block's text color.
const DEFAULT: SyntectColor = SyntectColor {
    r: 1,
    g: 2,
    b: 3,
    a: 255,
};

/// A syntect theme from the app's syntax colors, with the scope groups most
/// editor themes use.
fn theme(colors: &SyntaxColors) -> Theme {
    let rules: [(&str, Option<Hsla>); 13] = [
        (
            "comment, punctuation.definition.comment",
            Some(colors.comment),
        ),
        (
            "string, punctuation.definition.string, string.quoted",
            Some(colors.string),
        ),
        ("constant.numeric", Some(colors.number)),
        (
            "constant.language, constant.character, constant.other, support.constant",
            Some(colors.constant),
        ),
        (
            "keyword, storage.type, storage.modifier, keyword.control, variable.language",
            Some(colors.keyword),
        ),
        ("keyword.operator", Some(colors.operator)),
        (
            "entity.name.function, support.function, variable.function, meta.function-call.identifier",
            Some(colors.function),
        ),
        (
            "entity.name.type, entity.name.class, entity.name.struct, entity.name.enum, entity.name.trait, support.type, support.class, entity.other.inherited-class",
            Some(colors.r#type),
        ),
        (
            "variable.other.member, variable.other.property, meta.property-name, support.type.property-name, meta.object-literal.key",
            Some(colors.property),
        ),
        ("entity.name.tag", Some(colors.tag)),
        (
            "entity.other.attribute-name, meta.attribute, meta.annotation",
            Some(colors.attribute),
        ),
        ("punctuation", colors.punctuation),
        ("markup.heading, entity.name.section", Some(colors.function)),
    ];
    let scopes = rules
        .into_iter()
        .filter_map(|(selector, color)| {
            Some(ThemeItem {
                scope: ScopeSelectors::from_str(selector).ok()?,
                style: StyleModifier {
                    foreground: Some(to_syntect(color?)),
                    background: None,
                    font_style: None,
                },
            })
        })
        .collect();
    Theme {
        name: None,
        author: None,
        settings: ThemeSettings {
            foreground: Some(DEFAULT),
            ..ThemeSettings::default()
        },
        scopes,
    }
}

fn to_syntect(color: Hsla) -> SyntectColor {
    let rgba = Rgba::from(color);
    let channel = |value: f32| (value.clamp(0., 1.) * 255.).round() as u8;
    SyntectColor {
        r: channel(rgba.r),
        g: channel(rgba.g),
        b: channel(rgba.b),
        a: channel(rgba.a),
    }
}

fn to_hsla(color: SyntectColor) -> Hsla {
    Rgba {
        r: f32::from(color.r) / 255.,
        g: f32::from(color.g) / 255.,
        b: f32::from(color.b) / 255.,
        a: f32::from(color.a) / 255.,
    }
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rust_keywords_strings_and_comments_get_colors() {
        let colors = SyntaxColors::github_dark();
        let code = "// note\nfn main() { let s = \"hi\"; }\n";
        let highlights = highlight(code, Some("rust"), &colors).expect("rust is known");
        let colored = |needle: &str| {
            let start = code.find(needle).unwrap();
            highlights
                .iter()
                .find(|(range, _)| range.start <= start && start < range.end)
                .map(|(_, color)| *color)
        };
        assert_eq!(colored("note"), Some(colors.comment));
        assert_eq!(colored("fn"), Some(colors.keyword));
        assert_eq!(colored("hi"), Some(colors.string));
        assert_eq!(colored("main"), Some(colors.function));
        for language in ["ts", "tsx", "toml", "swift", "sh", "py", "json", "diff"] {
            assert!(
                highlight("x = 1\n", Some(language), &colors).is_some(),
                "{language} should be known"
            );
        }
        assert!(highlight(code, Some("no-such-language"), &colors).is_none());
        assert!(highlight(code, None, &colors).is_none());
    }

    #[test]
    fn diff_lines_get_colors_and_plain_shell_output_does_not() {
        let colors = crate::ui::Theme::ayu_dark().colors;
        let diff = "diff --git a/src/a.rs b/src/a.rs\n--- a/src/a.rs\n+++ b/src/a.rs\n@@ -1,2 +1,2 @@\n-old\n+new\n context\n";
        assert!(is_diff_language(Some("diff")));
        assert!(is_diff_language(Some("PATCH")));
        assert!(!is_diff_language(Some("rust")));
        assert!(looks_like_diff(diff, false));
        assert!(!looks_like_diff("- bullet one\n- bullet two\n", false));
        assert!(looks_like_diff(
            "Successfully edited\n-12 old\n+12 new\n",
            true
        ));
        // Headers without `diff --git` or a hunk count only as a pair.
        assert!(looks_like_diff("--- a/x\n+++ b/x\n-old\n+new\n", false));
        assert!(!looks_like_diff(
            "--- FAIL: TestMatches (0.02s)\n- bullet\n+++ build ok\n",
            false
        ));
        assert!(!looks_like_diff("@@ -not a hunk\n- item\n", false));
        // A diff past the sniffing window is left plain.
        let late = format!("{}diff --git a/x b/x\n", "x\n".repeat(MAX_DIFF_SNIFF_LINES));
        assert!(!looks_like_diff(&late, false));

        let spans = highlight_diff(diff, &colors);
        assert!(Rc::ptr_eq(&spans, &highlight_diff(diff, &colors)));
        let style_of = |needle: &str| {
            let start = diff.find(needle).unwrap();
            spans
                .iter()
                .find(|(range, _, _)| range.start <= start && start < range.end)
                .map(|(_, color, bg)| (*color, *bg))
        };
        assert_eq!(style_of("diff --git"), Some((colors.text_muted, None)));
        assert_eq!(style_of("--- a/"), Some((colors.text_muted, None)));
        assert_eq!(style_of("+++ b/"), Some((colors.text_muted, None)));
        assert_eq!(
            style_of("@@ -1,2"),
            Some((
                colors.text_accent,
                Some(colors.info_background.opacity(0.5))
            ))
        );
        assert_eq!(
            style_of("-old"),
            Some((colors.error, Some(colors.error.opacity(0.12))))
        );
        assert_eq!(
            style_of("+new"),
            Some((colors.success, Some(colors.success.opacity(0.12))))
        );
        assert_eq!(style_of("context"), None);
    }
}

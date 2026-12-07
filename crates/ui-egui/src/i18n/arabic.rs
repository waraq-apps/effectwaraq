//! The Arabic interface catalog (Apache-2.0), embedded at build time.
//! Rows are keyed by the English source text; the app's own rows override the shared ones.

use std::collections::HashMap;
use std::sync::LazyLock;

const SHARED: &str = include_str!("../../locales/ar/common.tsv");
const APP: &str = include_str!("../../locales/ar/effectcraft.tsv");

pub(crate) static INDEX: LazyLock<HashMap<&'static str, &'static str>> = LazyLock::new(|| {
    let mut index = HashMap::new();
    for line in SHARED.lines().chain(APP.lines()) {
        let mut columns = line.split('\t');
        // Only rows without a context: plural and message rows need a message runtime.
        let (Some(""), Some(english), Some(arabic)) = (columns.next(), columns.next(), columns.next()) else { continue };
        index.insert(unescape(english), unescape(arabic));
    }
    index
});

/// `\n`, `\t` and `\\` in a column. The strings live as long as the program (built once).
fn unescape(column: &'static str) -> &'static str {
    if !column.contains('\\') {
        return column;
    }
    let mut out = String::with_capacity(column.len());
    let mut chars = column.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => match chars.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some(other) => out.push(other),
                None => out.push('\\'),
            },
            c => out.push(c),
        }
    }
    Box::leak(out.into_boxed_str())
}

/// A menu label: the row for `source`, also when the menu writes `...` and the catalog `…`.
pub(crate) fn menu(source: &str) -> Option<&'static str> {
    INDEX.get(source).copied().or_else(|| INDEX.get(format!("{}…", source.strip_suffix("...")?).as_str()).copied())
}

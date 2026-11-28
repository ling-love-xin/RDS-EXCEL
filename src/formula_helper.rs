//! Catalogue access for the formula helper popup (batch 21).
//!
//! The generated table in [`crate::formula_data`] mirrors IronCalc's
//! `functions.json`; this module holds the pure lookup/format helpers that the
//! popup and the headless tests share. Nothing here touches GPUI.

use crate::formula_data::{FnInfo, FUNCTIONS};

/// Looks a built-in function up by name, case-insensitively.
pub fn lookup(name: &str) -> Option<&'static FnInfo> {
    let upper = name.trim().to_ascii_uppercase();
    FUNCTIONS
        .binary_search_by(|entry| entry.name.cmp(upper.as_str()))
        .ok()
        .map(|index| &FUNCTIONS[index])
}

/// Every built-in function name, upper-cased and sorted (the order of
/// [`FUNCTIONS`]). Used to feed the completion list.
pub fn names() -> impl Iterator<Item = &'static str> {
    FUNCTIONS.iter().map(|entry| entry.name)
}

/// Names starting with `prefix`, case-insensitively, capped at `limit`.
pub fn matching_names(prefix: &str, limit: usize) -> Vec<&'static str> {
    let upper = prefix.trim().to_ascii_uppercase();
    FUNCTIONS
        .iter()
        .filter(|entry| entry.name.starts_with(&upper))
        .take(limit)
        .map(|entry| entry.name)
        .collect()
}

/// The first sentence of `text`, trimmed — what a list row shows under the
/// name. Mirrors the webapp's `firstSentence` regex `^.*?[.!?](\s|$)`.
pub fn first_sentence(text: &str) -> &str {
    let trimmed = text.trim();
    let bytes = trimmed.as_bytes();
    for (index, byte) in bytes.iter().enumerate() {
        if matches!(byte, b'.' | b'!' | b'?') {
            let next_is_boundary = match bytes.get(index + 1) {
                None => true,
                Some(next) => next.is_ascii_whitespace(),
            };
            if next_is_boundary {
                return trimmed[..=index].trim_end();
            }
        }
    }
    trimmed
}

/// How an argument is drawn in a signature: optional ones get Excel's square
/// brackets, the repeating marker `...` becomes an ellipsis.
pub fn display_arg_name(name: &str, optional: bool) -> String {
    if name == "..." {
        return "…".to_string();
    }
    if optional {
        format!("[{name}]")
    } else {
        name.to_string()
    }
}

/// Docs page for a function, or `None` when its category has no folder.
/// Mirrors the webapp's `docsUrl`: `T.TEST` keeps its dot in the file name and
/// gets `#t-test` as anchor.
pub fn docs_url(name: &str, category: u8) -> Option<String> {
    let folder = match category {
        1 => "database",
        2 => "date_and_time",
        3 => "engineering",
        4 => "financial",
        5 => "information",
        6 => "logical",
        7 => "lookup_and_reference",
        8 => "math_and_trigonometry",
        9 => "statistical",
        10 => "text",
        _ => return None,
    };
    let file = name.to_ascii_lowercase();
    let base = format!("https://docs.ironcalc.com/functions/{folder}/{file}.html");
    let anchor = file.replace([' ', '.'], "-");
    if anchor == file {
        Some(base)
    } else {
        Some(format!("{base}#{anchor}"))
    }
}

/// One rendered signature piece: the argument text plus whether the cursor is
/// currently in it.
pub struct SignatureArg {
    pub label: String,
    pub active: bool,
}

/// Builds the argument row of a signature card, clamping `active_index` onto
/// the last argument the way the webapp does (extra commas land on the
/// repeating argument).
pub fn signature_args(info: &FnInfo, active_index: usize) -> Vec<SignatureArg> {
    if info.args.is_empty() {
        return Vec::new();
    }
    let clamped = active_index.min(info.args.len() - 1);
    info.args
        .iter()
        .enumerate()
        .map(|(index, arg)| SignatureArg {
            label: display_arg_name(arg.name, arg.optional),
            active: index == clamped,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalogue_is_sorted_and_lookup_is_case_insensitive() {
        assert!(FUNCTIONS.windows(2).all(|w| w[0].name < w[1].name));
        assert_eq!(lookup("sum").map(|f| f.name), Some("SUM"));
        assert_eq!(lookup("SumIf").map(|f| f.name), Some("SUMIF"));
        assert!(lookup("NOT_A_FUNCTION").is_none());
        assert!(names().count() > 400);
    }

    #[test]
    fn sum_signature_matches_the_catalogue() {
        let sum = lookup("SUM").expect("SUM exists");
        assert!(sum.args.len() >= 2);
        let labels: Vec<String> = signature_args(sum, 0)
            .into_iter()
            .map(|arg| arg.label)
            .collect();
        assert_eq!(labels[0], "number1");
        assert!(labels[1].starts_with('['), "number2 is optional upstream");
    }

    #[test]
    fn active_index_clamps_to_the_last_argument() {
        let sum = lookup("SUM").expect("SUM exists");
        let args = signature_args(sum, 99);
        assert_eq!(args.last().map(|a| a.active), Some(true));
        assert_eq!(args.iter().filter(|a| a.active).count(), 1);
    }

    #[test]
    fn first_sentence_stops_at_the_first_terminator() {
        assert_eq!(first_sentence("Returns x. Use it when."), "Returns x.");
        assert_eq!(first_sentence("No terminator here"), "No terminator here");
        assert_eq!(first_sentence("3.5 is a number"), "3.5 is a number");
    }

    #[test]
    fn docs_url_follows_the_category_folders() {
        assert_eq!(
            docs_url("ACCRINT", 4).as_deref(),
            Some("https://docs.ironcalc.com/functions/financial/accrint.html")
        );
        assert_eq!(
            docs_url("T.TEST", 9).as_deref(),
            Some("https://docs.ironcalc.com/functions/statistical/t.test.html#t-test")
        );
        assert_eq!(docs_url("LEGACY", 99), None);
    }

    #[test]
    fn matching_prefix_is_limited_and_upper_cased() {
        let matches = matching_names("su", 10);
        assert!(matches.contains(&"SUM"));
        assert!(matches.iter().all(|name| name.starts_with("SU")));
        assert!(matches.len() <= 10);
    }
}

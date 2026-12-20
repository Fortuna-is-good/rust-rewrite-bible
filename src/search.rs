use std::error::Error;
use std::fmt;

use crate::model::{Testament, Translation};
use crate::registry;

pub const DEFAULT_SEARCH_LIMIT: usize = 50;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchOptions<'a> {
    pub query: &'a str,
    /// Registry entries are `'static`, so the selection is `'static` as well.
    /// Storing them as `&'static` keeps `Vec` invariant-free for callers.
    /// An empty list means "search every translation in the registry".
    pub translations: Vec<&'static Translation>,
    pub testament: Option<Testament>,
    pub case_sensitive: bool,
    pub limit: Option<usize>,
}

impl<'a> SearchOptions<'a> {
    pub fn new(query: &'a str) -> Self {
        Self {
            query,
            translations: Vec::new(),
            testament: None,
            case_sensitive: false,
            limit: Some(DEFAULT_SEARCH_LIMIT),
        }
    }

    pub fn with_translations(mut self, translations: Vec<&'static Translation>) -> Self {
        self.translations = translations;
        self
    }

    pub fn testament(mut self, testament: Testament) -> Self {
        self.testament = Some(testament);
        self
    }

    pub fn case_sensitive(mut self, value: bool) -> Self {
        self.case_sensitive = value;
        self
    }

    pub fn case_insensitive(mut self) -> Self {
        self.case_sensitive = false;
        self
    }

    pub fn limit(mut self, limit: usize) -> Self {
        self.limit = Some(limit);
        self
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchMatch<'a> {
    pub translation: &'a Translation,
    pub book_id: &'a str,
    pub book_name: &'a str,
    pub book_order: u8,
    pub testament: Testament,
    pub chapter: u16,
    pub verse: u16,
    pub text: &'a str,
    pub first_match_char_index: Option<usize>,
    pub matched_text: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchResult<'a> {
    pub query: String,
    pub case_sensitive: bool,
    pub translations: Vec<&'static Translation>,
    pub testament: Option<Testament>,
    pub limit: Option<usize>,
    pub matches: Vec<SearchMatch<'a>>,
    pub truncated: bool,
    /// Number of matches counted before the scan stopped. This is usually
    /// `limit + 1` once truncation happens, not a corpus-wide total.
    pub total_matches: usize,
}

impl<'a> SearchResult<'a> {
    pub fn new(
        query: &str,
        case_sensitive: bool,
        translations: Vec<&'static Translation>,
        testament: Option<Testament>,
        limit: Option<usize>,
    ) -> Self {
        Self {
            query: query.to_string(),
            case_sensitive,
            translations,
            testament,
            limit,
            matches: Vec::new(),
            truncated: false,
            total_matches: 0,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SearchError {
    EmptyQuery,
    EmptyLimit,
    NoTranslations,
}

impl fmt::Display for SearchError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyQuery => formatter.write_str("search query must not be empty"),
            Self::EmptyLimit => formatter.write_str("search limit must be greater than zero"),
            Self::NoTranslations => formatter.write_str("no translations selected for search"),
        }
    }
}

impl Error for SearchError {}

fn normalize_case(value: &str, case_sensitive: bool) -> String {
    if case_sensitive {
        value.to_string()
    } else {
        value.to_lowercase()
    }
}

fn matched_display(text: &str, char_index: usize, match_char_length: usize) -> String {
    if char_index == usize::MAX {
        return String::new();
    }

    let mut char_idx = 0usize;
    let mut start_byte: Option<usize> = None;
    let mut end_byte: Option<usize> = None;

    for (byte_index, _ch) in text.char_indices() {
        if char_idx == char_index && start_byte.is_none() {
            start_byte = Some(byte_index);
        }
        if char_idx == char_index + match_char_length {
            end_byte = Some(byte_index);
            break;
        }
        char_idx += 1;
    }

    let start = start_byte.unwrap_or(0);
    let end = end_byte.unwrap_or(text.len());
    text.get(start..end).unwrap_or_default().to_string()
}

/// Folds `text` to lower case while remembering where each original character
/// started inside the folded copy. Folding the whole string can change the
/// character count (for example `İ` folds to two characters), which would
/// silently misalign a match reported against the original text.
struct FoldedText {
    folded: String,
    byte_to_char: Vec<usize>,
}

impl FoldedText {
    fn new(text: &str) -> Self {
        let mut folded = String::with_capacity(text.len());
        let mut byte_to_char = Vec::with_capacity(text.len());
        for (char_index, character) in text.chars().enumerate() {
            let before = folded.len();
            folded.extend(character.to_lowercase());
            for _ in before..folded.len() {
                byte_to_char.push(char_index);
            }
        }
        Self {
            folded,
            byte_to_char,
        }
    }
}

fn fold_query(value: &str) -> String {
    let mut folded = String::with_capacity(value.len());
    for character in value.chars() {
        folded.extend(character.to_lowercase());
    }
    folded
}

/// Returns `(start_char_index, match_char_count)` measured in the original text.
fn find_match(
    text: &str,
    normalized_query: &str,
    case_sensitive: bool,
) -> Option<(usize, usize)> {
    if normalized_query.is_empty() {
        return None;
    }

    if case_sensitive {
        let byte_index = text.find(normalized_query)?;
        let char_index = text[..byte_index].chars().count();
        return Some((char_index, normalized_query.chars().count()));
    }

    let folded_query = fold_query(normalized_query);
    if folded_query.is_empty() {
        return None;
    }

    let folded = FoldedText::new(text);
    let byte_index = folded.folded.find(&folded_query)?;
    let end_byte = byte_index + folded_query.len();
    let start_char = *folded.byte_to_char.get(byte_index)?;
    let end_char = *folded.byte_to_char.get(end_byte.checked_sub(1)?)?;
    Some((start_char, end_char - start_char + 1))
}

fn push_book_matches(
    translation: &'static Translation,
    book: &'static crate::model::Book,
    normalized_query: &str,
    options: &SearchOptions<'_>,
    result: &mut SearchResult<'static>,
) -> bool {
    let limit = options.limit.unwrap_or(usize::MAX);
    if let Some(testament) = options.testament {
        if book.testament != testament {
            return true;
        }
    }

    for chapter in book.chapters {
        for verse in chapter.verses {
            let match_info = find_match(verse.text, normalized_query, options.case_sensitive);
            if let Some((char_index, match_chars)) = match_info {
                result.total_matches += 1;
                if result.matches.len() < limit {
                    result.matches.push(SearchMatch {
                        translation,
                        book_id: book.id,
                        book_name: book.name,
                        book_order: book.order,
                        testament: book.testament,
                        chapter: chapter.number,
                        verse: verse.number,
                        text: verse.text,
                        first_match_char_index: Some(char_index),
                        matched_text: Some(matched_display(
                            verse.text,
                            char_index,
                            match_chars,
                        )),
                    });
                } else {
                    return false;
                }
            }
        }
    }

    true
}

pub fn search(options: &SearchOptions<'_>) -> Result<SearchResult<'static>, SearchError> {
    if options.query.trim().is_empty() {
        return Err(SearchError::EmptyQuery);
    }

    let translations: Vec<&'static Translation> = if options.translations.is_empty() {
        registry::translations().iter().collect()
    } else {
        options.translations.clone()
    };

    if translations.is_empty() {
        return Err(SearchError::NoTranslations);
    }

    let limit = options.limit.unwrap_or(usize::MAX);
    if limit == 0 {
        return Err(SearchError::EmptyLimit);
    }

    let normalized_query = normalize_case(options.query, options.case_sensitive);
    let mut result = SearchResult::new(
        options.query,
        options.case_sensitive,
        translations,
        options.testament,
        options.limit,
    );

    for index in 0..result.translations.len() {
        let translation = result.translations[index];
        for book in translation.books {
            let should_continue =
                push_book_matches(translation, book, &normalized_query, options, &mut result);
            if !should_continue {
                result.truncated = true;
                return Ok(result);
            }
        }
    }

    Ok(result)
}

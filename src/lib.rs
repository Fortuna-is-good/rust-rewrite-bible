#![forbid(unsafe_code)]
#![deny(missing_debug_implementations)]

pub mod data;
pub mod model;
pub mod reference;
pub mod registry;
pub mod search;

use std::error::Error;
use std::fmt;

pub use model::{
    Book, Chapter, Coverage, LicenseKind, Testament, Translation, TranslationStats, Verse,
};
pub use reference::{
    canonical_book, parse_reference, parse_reference_for_translation, CanonicalBook, Reference,
    ReferenceError, CANONICAL_BOOKS,
};
pub use registry::{
    select_translations_flexible, translations_for_languages, validate_registry,
    LanguageSummary, LookupError,
};
pub use search::{search, SearchError, SearchMatch, SearchOptions, SearchResult};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VerseReference<'a> {
    pub translation: &'a Translation,
    pub book_id: &'a str,
    pub book_name: &'a str,
    pub book_order: u8,
    pub testament: Testament,
    pub chapter: u16,
    pub verse_number: u16,
    pub text: &'a str,
}

impl VerseReference<'_> {
    pub fn canonical_reference(&self) -> String {
        canonical_reference_string(
            self.book_id,
            self.chapter,
            self.verse_number,
            self.verse_number,
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChapterContent<'a> {
    pub translation: &'a Translation,
    pub book: &'a Book,
    pub chapter: &'a Chapter,
}

impl<'a> ChapterContent<'a> {
    pub fn verses(&self) -> &'a [Verse] {
        self.chapter.verses
    }

    pub fn reference(&self) -> String {
        canonical_reference_string(
            self.book.id,
            self.chapter.number,
            self.chapter
                .first_verse_number()
                .unwrap_or(1),
            self.chapter
                .last_verse_number()
                .unwrap_or(1),
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerseComparison<'a> {
    pub book_id: &'a str,
    pub book_name: &'a str,
    pub chapter: u16,
    pub verse_number: u16,
    pub references: Vec<VerseReference<'a>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReadingRequest<'a> {
    pub translation: &'a Translation,
    pub book: &'a CanonicalBook,
    pub chapter: u16,
    pub verse_start: Option<u16>,
    pub verse_end: Option<u16>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BibleError {
    TranslationNotFound(String),
    BookNotFound(String),
    ChapterNotFound(String),
    VerseNotFound(String),
    AmbiguousTranslation(String),
}

impl fmt::Display for BibleError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TranslationNotFound(query) => {
                write!(formatter, "translation not found: {query}")
            }
            Self::BookNotFound(query) => write!(formatter, "book not found: {query}"),
            Self::ChapterNotFound(reference) => {
                write!(formatter, "chapter not found: {reference}")
            }
            Self::VerseNotFound(reference) => write!(formatter, "verse not found: {reference}"),
            Self::AmbiguousTranslation(query) => {
                write!(formatter, "ambiguous translation: {query}")
            }
        }
    }
}

impl Error for BibleError {}

pub fn translations() -> &'static [Translation] {
    registry::translations()
}

pub fn validate() -> Result<(), String> {
    registry::validate_registry()
}

fn translation_not_found(query: &str) -> BibleError {
    match registry::resolve_translation(query) {
        Err(LookupError::Ambiguous(query, candidates)) => {
            BibleError::AmbiguousTranslation(format!(
                "{} ({})",
                query,
                candidates.join(", ")
            ))
        }
        _ => BibleError::TranslationNotFound(query.to_string()),
    }
}

fn canonical_reference_string(
    book_id: &str,
    chapter: u16,
    verse_start: u16,
    verse_end: u16,
) -> String {
    if verse_start == verse_end {
        format!("{book_id} {chapter}:{verse_start}")
    } else {
        format!("{book_id} {chapter}:{verse_start}-{verse_end}")
    }
}

pub fn list_languages() -> Vec<LanguageSummary<'static>> {
    registry::list_languages()
}

pub fn find_translation(query: &str) -> Option<&'static Translation> {
    registry::find_translation(query)
}

pub fn resolve_translation(query: &str) -> Result<&'static Translation, LookupError> {
    registry::resolve_translation(query)
}

pub fn select_translations<S: AsRef<str>>(
    specs: &[S],
) -> Result<Vec<&'static Translation>, LookupError> {
    registry::select_translations(specs)
}

pub fn statistics(
    query: Option<&str>,
) -> Result<Vec<TranslationStats>, BibleError> {
    match query {
        Some(query) => {
            let translation = resolve_translation(query).map_err(|_| translation_not_found(query))?;
            Ok(vec![translation.statistics()])
        }
        None => Ok(translations()
            .iter()
            .map(Translation::statistics)
            .collect()),
    }
}

pub fn read_chapter(
    translation_query: &str,
    reference: &Reference,
) -> Result<ChapterContent<'static>, BibleError> {
    let translation = resolve_translation(translation_query)
        .map_err(|_| translation_not_found(translation_query))?;
    let book = reference
        .book
        .ok_or_else(|| BibleError::BookNotFound(reference.book_id().unwrap_or_default().to_string()))?;
    let book_data = translation
        .book_by_id(book.id)
        .ok_or_else(|| BibleError::BookNotFound(book.id.to_string()))?;
    let chapter_number = reference
        .chapter
        .ok_or_else(|| BibleError::ChapterNotFound(book.id.to_string()))?;
    let chapter = book_data
        .chapter(chapter_number)
        .ok_or_else(|| BibleError::ChapterNotFound(format!("{} {}", book.id, chapter_number)))?;

    Ok(ChapterContent {
        translation,
        book: book_data,
        chapter,
    })
}

pub fn read_verse_range(
    translation_query: &str,
    reference: &Reference,
) -> Result<Vec<VerseReference<'static>>, BibleError> {
    let translation = resolve_translation(translation_query)
        .map_err(|_| translation_not_found(translation_query))?;
    let book = reference
        .book
        .ok_or_else(|| BibleError::BookNotFound(reference.book_id().unwrap_or_default().to_string()))?;
    let book_data = translation
        .book_by_id(book.id)
        .ok_or_else(|| BibleError::BookNotFound(book.id.to_string()))?;
    let chapter_number = reference
        .chapter
        .ok_or_else(|| BibleError::ChapterNotFound(book.id.to_string()))?;
    let chapter = book_data
        .chapter(chapter_number)
        .ok_or_else(|| BibleError::ChapterNotFound(format!("{} {}", book.id, chapter_number)))?;

    let (start, end) = match (reference.verse_start, reference.verse_end) {
        (Some(start), Some(end)) => (start, end),
        (None, None) => {
            let start = chapter
                .first_verse_number()
                .ok_or_else(|| BibleError::VerseNotFound(format!("{} {}", book.id, chapter_number)))?;
            let end = chapter
                .last_verse_number()
                .ok_or_else(|| BibleError::VerseNotFound(format!("{} {}", book.id, chapter_number)))?;
            (start, end)
        }
        (Some(start), None) => {
            let last = chapter
                .last_verse_number()
                .ok_or_else(|| BibleError::VerseNotFound(format!("{} {}", book.id, chapter_number)))?;
            (start, last)
        }
        (None, Some(end)) => {
            let first = chapter
                .first_verse_number()
                .ok_or_else(|| BibleError::VerseNotFound(format!("{} {}", book.id, chapter_number)))?;
            (first, end)
        }
    };

    let mut results = Vec::new();
    for verse in chapter.verses {
        if verse.number >= start && verse.number <= end {
            results.push(VerseReference {
                translation,
                book_id: book_data.id,
                book_name: book_data.name,
                book_order: book_data.order,
                testament: book_data.testament,
                chapter: chapter.number,
                verse_number: verse.number,
                text: verse.text,
            });
        }
    }

    if results.is_empty() {
        return Err(BibleError::VerseNotFound(format!(
            "{} {}:{}-{}",
            book.id, chapter_number, start, end
        )));
    }

    Ok(results)
}

pub fn compare_verse(
    reference: &Reference,
    translation_filter: Option<&[&str]>,
) -> Result<VerseComparison<'static>, BibleError> {
    let book = reference
        .book
        .ok_or_else(|| BibleError::BookNotFound(reference.book_id().unwrap_or_default().to_string()))?;
    let chapter_number = reference
        .chapter
        .ok_or_else(|| BibleError::ChapterNotFound(book.id.to_string()))?;
    let verse_number = reference
        .verse_start
        .ok_or_else(|| BibleError::VerseNotFound(format!("{} {}", book.id, chapter_number)))?;
    if let Some(end) = reference.verse_end {
        if end != verse_number {
            return Err(BibleError::VerseNotFound(format!(
                "{} {}:{}-{} is a verse range; comparison accepts one verse at a time",
                book.id, chapter_number, verse_number, end
            )));
        }
    }

    let mut references = Vec::new();
    let active_filter = translation_filter.filter(|filters| !filters.is_empty());

    let selected: Vec<&'static Translation> = match active_filter {
        Some(filters) => {
            registry::select_translations_flexible(filters)
                .map_err(|error| BibleError::TranslationNotFound(error.to_string()))?
        }
        None => translations().iter().collect(),
    };

    for translation in selected {
        if let (Some(book_data), Some(verse)) = (
            translation.book_by_id(book.id),
            translation.verse(book.id, chapter_number, verse_number),
        ) {
            references.push(VerseReference {
                translation,
                book_id: book_data.id,
                book_name: book_data.name,
                book_order: book_data.order,
                testament: book_data.testament,
                chapter: chapter_number,
                verse_number,
                text: verse.text,
            });
        }
    }

    if references.is_empty() {
        return Err(BibleError::VerseNotFound(format!(
            "{} {}:{} in selected translations",
            book.id, chapter_number, verse_number
        )));
    }

    let book_name = references[0].book_name;

    Ok(VerseComparison {
        book_id: book.id,
        book_name,
        chapter: chapter_number,
        verse_number,
        references,
    })
}

use std::collections::{BTreeSet, HashSet};
use std::error::Error;
use std::fmt;

use crate::data::TRANSLATIONS;
use crate::model::{Coverage, Testament, Translation};
use crate::reference::CANONICAL_BOOKS;

pub fn translations() -> &'static [Translation] {
    TRANSLATIONS
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LookupError {
    NotFound(String),
    Ambiguous(String, Vec<&'static str>),
}

impl fmt::Display for LookupError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound(query) => {
                write!(formatter, "no translation or language matches '{query}'")
            }
            Self::Ambiguous(query, candidates) => write!(
                formatter,
                "'{query}' is ambiguous; choose one of: {}",
                candidates.join(", ")
            ),
        }
    }
}

impl Error for LookupError {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LanguageSummary<'a> {
    pub code: &'a str,
    pub name: &'a str,
    pub name_en: &'a str,
    pub translation_ids: Vec<&'a str>,
}

fn folded(value: &str) -> String {
    value.trim().to_lowercase()
}

fn language_exact_match(translation: &Translation, needle: &str) -> bool {
    folded(translation.language_code) == needle
        || folded(translation.language_name) == needle
        || folded(translation.language_name_en) == needle
}

fn language_matches_query(translation: &Translation, needle: &str) -> bool {
    if needle.is_empty() {
        return false;
    }

    let code = folded(translation.language_code);
    let name = folded(translation.language_name);
    let name_en = folded(translation.language_name_en);

    if code == needle || name == needle || name_en == needle {
        return true;
    }

    if code.starts_with(&format!("{needle}-")) || code.starts_with(&format!("{needle}_")) {
        return true;
    }

    name_en.starts_with(&format!("{needle} "))
        || name_en.starts_with(&format!("{needle}("))
        || name_en.starts_with(&format!("{needle},"))
        || name.starts_with(&format!("{needle} "))
        || name.starts_with(&format!("{needle}（"))
}

fn unique_or_ambiguous(
    query: &str,
    matches: Vec<&'static Translation>,
) -> Result<&'static Translation, LookupError> {
    match matches.as_slice() {
        [] => Err(LookupError::NotFound(query.to_string())),
        [only] => Ok(*only),
        _ => Err(LookupError::Ambiguous(
            query.to_string(),
            matches.iter().map(|translation| translation.id).collect(),
        )),
    }
}

fn exact_identity_matches(needle: &str) -> Vec<&'static Translation> {
    translations()
        .iter()
        .filter(|translation| {
            folded(translation.id) == needle || folded(translation.source_id) == needle
        })
        .collect()
}

fn abbreviation_matches(needle: &str) -> Vec<&'static Translation> {
    translations()
        .iter()
        .filter(|translation| folded(translation.abbreviation) == needle)
        .collect()
}

fn title_matches(needle: &str) -> Vec<&'static Translation> {
    translations()
        .iter()
        .filter(|translation| {
            folded(translation.title) == needle || folded(translation.title_en) == needle
        })
        .collect()
}

pub fn resolve_translation(query: &str) -> Result<&'static Translation, LookupError> {
    let needle = folded(query);
    if needle.is_empty() {
        return Err(LookupError::NotFound(query.to_string()));
    }

    let identity = exact_identity_matches(&needle);
    if !identity.is_empty() {
        return unique_or_ambiguous(query, identity);
    }

    let abbreviations = abbreviation_matches(&needle);
    if !abbreviations.is_empty() {
        return unique_or_ambiguous(query, abbreviations);
    }

    let language_matches: Vec<&'static Translation> = translations()
        .iter()
        .filter(|translation| language_exact_match(translation, &needle))
        .collect();
    if !language_matches.is_empty() {
        return unique_or_ambiguous(query, language_matches);
    }

    let titles = title_matches(&needle);
    if !titles.is_empty() {
        return unique_or_ambiguous(query, titles);
    }

    let language_prefix_matches: Vec<&'static Translation> = translations()
        .iter()
        .filter(|translation| language_matches_query(translation, &needle))
        .collect();
    if !language_prefix_matches.is_empty() {
        return unique_or_ambiguous(query, language_prefix_matches);
    }

    Err(LookupError::NotFound(query.to_string()))
}

pub fn find_translation(query: &str) -> Option<&'static Translation> {
    resolve_translation(query).ok()
}

pub fn translations_for_language(
    query: &str,
) -> Result<Vec<&'static Translation>, LookupError> {
    let needle = folded(query);
    if needle.is_empty() {
        return Err(LookupError::NotFound(query.to_string()));
    }

    let matches: Vec<&'static Translation> = translations()
        .iter()
        .filter(|translation| language_matches_query(translation, &needle))
        .collect();

    if matches.is_empty() {
        Err(LookupError::NotFound(query.to_string()))
    } else {
        Ok(matches)
    }
}

fn registry_order(
    selected: Vec<&'static Translation>,
) -> Vec<&'static Translation> {
    let ids: HashSet<&'static str> = selected
        .iter()
        .map(|translation| translation.id)
        .collect();

    translations()
        .iter()
        .filter(|translation| ids.contains(translation.id))
        .collect()
}

fn split_specs<S: AsRef<str>>(specs: &[S]) -> Vec<String> {
    let mut tokens = Vec::new();
    for spec in specs {
        for token in spec.as_ref().split(',') {
            let token = token.trim();
            if !token.is_empty() {
                tokens.push(token.to_string());
            }
        }
    }
    tokens
}

fn select_one_token(token: &str) -> Result<Vec<&'static Translation>, LookupError> {
    let needle = folded(token);
    if needle.is_empty() {
        return Err(LookupError::NotFound(token.to_string()));
    }

    let identity = exact_identity_matches(&needle);
    if !identity.is_empty() {
        return Ok(vec![unique_or_ambiguous(token, identity)?]);
    }

    let abbreviations = abbreviation_matches(&needle);
    if !abbreviations.is_empty() {
        return Ok(vec![unique_or_ambiguous(token, abbreviations)?]);
    }

    let titles = title_matches(&needle);
    if !titles.is_empty() {
        return Ok(vec![unique_or_ambiguous(token, titles)?]);
    }

    let language_matches: Vec<&'static Translation> = translations()
        .iter()
        .filter(|translation| language_matches_query(translation, &needle))
        .collect();
    if !language_matches.is_empty() {
        return Ok(vec![unique_or_ambiguous(token, language_matches)?]);
    }

    Err(LookupError::NotFound(token.to_string()))
}

pub fn select_translations<S: AsRef<str>>(
    specs: &[S],
) -> Result<Vec<&'static Translation>, LookupError> {
    let mut selected = Vec::new();
    for token in split_specs(specs) {
        selected.extend(select_one_token(&token)?);
    }
    Ok(registry_order(selected))
}

pub fn translations_for_languages<S: AsRef<str>>(
    specs: &[S],
) -> Result<Vec<&'static Translation>, LookupError> {
    let mut selected = Vec::new();
    for token in split_specs(specs) {
        selected.extend(translations_for_language(&token)?);
    }
    Ok(registry_order(selected))
}

/// Selects translations for comparison-style filters: every token may match
/// translations by id, source id, abbreviation, title, or language label, and
/// a token is allowed to match more than one translation (for example the
/// language label `zh-Hans`). Unknown tokens are reported as errors.
pub fn select_translations_flexible<S: AsRef<str>>(
    specs: &[S],
) -> Result<Vec<&'static Translation>, LookupError> {
    let mut selected = Vec::new();
    for token in split_specs(specs) {
        let needle = folded(&token);
        if needle.is_empty() {
            continue;
        }

        let matches: Vec<&'static Translation> = translations()
            .iter()
            .filter(|translation| {
                folded(translation.id) == needle
                    || folded(translation.source_id) == needle
                    || folded(translation.abbreviation) == needle
                    || folded(translation.title) == needle
                    || folded(translation.title_en) == needle
                    || language_exact_match(translation, &needle)
                    || language_matches_query(translation, &needle)
            })
            .collect();

        if matches.is_empty() {
            return Err(LookupError::NotFound(token.to_string()));
        }
        selected.extend(matches);
    }
    Ok(registry_order(selected))
}

pub fn list_languages() -> Vec<LanguageSummary<'static>> {
    let mut languages: Vec<LanguageSummary<'static>> = Vec::new();

    for translation in translations() {
        if let Some(existing) = languages.iter_mut().find(|language| {
            language.code == translation.language_code
                && language.name_en == translation.language_name_en
        }) {
            existing.translation_ids.push(translation.id);
        } else {
            languages.push(LanguageSummary {
                code: translation.language_code,
                name: translation.language_name,
                name_en: translation.language_name_en,
                translation_ids: vec![translation.id],
            });
        }
    }

    languages.sort_by(|left, right| {
        left.name_en
            .to_lowercase()
            .cmp(&right.name_en.to_lowercase())
            .then_with(|| left.code.cmp(right.code))
    });

    languages
}

fn check_non_empty(field: &str, value: &str, translation_id: &str) -> Result<(), String> {
    if value.trim().is_empty() {
        Err(format!(
            "translation '{translation_id}' has an empty {field}"
        ))
    } else {
        Ok(())
    }
}

pub fn validate_registry() -> Result<(), String> {
    let mut translation_ids = BTreeSet::new();
    let mut source_ids = BTreeSet::new();

    for translation in translations() {
        check_non_empty("id", translation.id, translation.id)?;
        if !translation_ids.insert(translation.id) {
            return Err(format!("duplicate translation id: {}", translation.id));
        }

        check_non_empty("source_id", translation.source_id, translation.id)?;
        if !source_ids.insert(translation.source_id) {
            return Err(format!(
                "duplicate source id '{}' in translation '{}'",
                translation.source_id, translation.id
            ));
        }

        check_non_empty("language_code", translation.language_code, translation.id)?;
        check_non_empty("language_name", translation.language_name, translation.id)?;
        check_non_empty(
            "language_name_en",
            translation.language_name_en,
            translation.id,
        )?;
        check_non_empty("title", translation.title, translation.id)?;
        check_non_empty("title_en", translation.title_en, translation.id)?;
        check_non_empty("abbreviation", translation.abbreviation, translation.id)?;
        check_non_empty("source_url", translation.source_url, translation.id)?;
        check_non_empty("license_note", translation.license_note, translation.id)?;
        check_non_empty("copyright", translation.copyright, translation.id)?;

        let old_books = translation.old_testament_book_count();
        let new_books = translation.new_testament_book_count();
        match translation.coverage {
            Coverage::FullBible => {
                if old_books != 39 || new_books != 27 {
                    return Err(format!(
                        "translation '{}' is marked full but has {} OT and {} NT books",
                        translation.id, old_books, new_books
                    ));
                }
            }
            Coverage::OldTestament => {
                if old_books != 39 || new_books != 0 {
                    return Err(format!(
                        "translation '{}' is marked OT but has {} OT and {} NT books",
                        translation.id, old_books, new_books
                    ));
                }
            }
            Coverage::NewTestament => {
                if old_books != 0 || new_books != 27 {
                    return Err(format!(
                        "translation '{}' is marked NT but has {} OT and {} NT books",
                        translation.id, old_books, new_books
                    ));
                }
            }
        }

        if translation.books.is_empty() {
            return Err(format!(
                "translation '{}' contains no books",
                translation.id
            ));
        }

        let mut book_ids = BTreeSet::new();
        let mut previous_book_order = 0u8;

        for book in translation.books {
            if book.id.trim().is_empty() {
                return Err(format!(
                    "translation '{}' contains a book with an empty id",
                    translation.id
                ));
            }
            if !book_ids.insert(book.id) {
                return Err(format!(
                    "translation '{}' contains duplicate book id '{}'",
                    translation.id, book.id
                ));
            }
            if book.order == 0 || book.order > 66 {
                return Err(format!(
                    "translation '{}' book '{}' has invalid order {}",
                    translation.id, book.id, book.order
                ));
            }
            if book.order <= previous_book_order {
                return Err(format!(
                    "translation '{}' book '{}' is out of order",
                    translation.id, book.id
                ));
            }
            previous_book_order = book.order;

            if CANONICAL_BOOKS
                .get(usize::from(book.order - 1))
                .map(|canonical| canonical.id)
                != Some(book.id)
            {
                return Err(format!(
                    "translation '{}' book id '{}' does not match canonical book {} ('{}')",
                    translation.id,
                    book.id,
                    book.order,
                    CANONICAL_BOOKS
                        .get(usize::from(book.order - 1))
                        .map(|canonical| canonical.id)
                        .unwrap_or("<none>")
                ));
            }

            let expected_testament = if book.order <= 39 {
                Testament::Old
            } else {
                Testament::New
            };
            if book.testament != expected_testament {
                return Err(format!(
                    "translation '{}' book '{}' has the wrong testament",
                    translation.id, book.id
                ));
            }

            if book.chapters.is_empty() {
                return Err(format!(
                    "translation '{}' book '{}' contains no chapters",
                    translation.id, book.id
                ));
            }

            let mut previous_chapter = 0u16;
            for chapter in book.chapters {
                if chapter.number == 0 || chapter.number <= previous_chapter {
                    return Err(format!(
                        "translation '{}' book '{}' has an invalid chapter order at {}",
                        translation.id, book.id, chapter.number
                    ));
                }
                previous_chapter = chapter.number;

                if chapter.verses.is_empty() {
                    return Err(format!(
                        "translation '{}' book '{}' chapter {} contains no verses",
                        translation.id, book.id, chapter.number
                    ));
                }

                let mut previous_verse = 0u16;
                for verse in chapter.verses {
                    if verse.number == 0 || verse.number <= previous_verse {
                        return Err(format!(
                            "translation '{}' {} {}:{} has an invalid verse order",
                            translation.id, book.id, chapter.number, verse.number
                        ));
                    }
                    previous_verse = verse.number;

                    // A translation may intentionally omit a verse that its
                    // source text does not number (for example Luke 17:36 in
                    // `en-web`). Those slots are kept verbatim as empty text so
                    // the embedded data matches the source exactly.
                }
            }
        }
    }

    Ok(())
}

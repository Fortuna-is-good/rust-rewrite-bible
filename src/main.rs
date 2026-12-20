use std::env;
use std::fmt;
use std::process;

use bible_rs::{
    parse_reference, parse_reference_for_translation, resolve_translation, search,
    select_translations, translations, translations_for_languages, validate, Coverage, LookupError,
    Reference, ReferenceError, SearchError, SearchOptions, Testament, Translation,
};

const EXIT_INTERNAL: i32 = 1;
const EXIT_USAGE: i32 = 2;
const DEFAULT_SEARCH_LIMIT: usize = 50;

#[derive(Debug)]
enum CliError {
    Usage(String),
    Lookup(LookupError),
    Reference(ReferenceError),
}

impl fmt::Display for CliError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Usage(message) => formatter.write_str(message),
            Self::Lookup(error) => write!(formatter, "{error}"),
            Self::Reference(error) => write!(formatter, "{error}"),
        }
    }
}

impl From<LookupError> for CliError {
    fn from(value: LookupError) -> Self {
        Self::Lookup(value)
    }
}

impl From<ReferenceError> for CliError {
    fn from(value: ReferenceError) -> Self {
        Self::Reference(value)
    }
}

impl From<SearchError> for CliError {
    fn from(value: SearchError) -> Self {
        Self::Usage(value.to_string())
    }
}

fn usage(message: impl Into<String>) -> CliError {
    CliError::Usage(message.into())
}

#[derive(Debug, Default)]
struct GlobalOptions {
    translations: Vec<String>,
    languages: Vec<String>,
    testament: Option<String>,
    case_sensitive: bool,
    limit: Option<usize>,
    coverage: Option<String>,
}

#[derive(Debug)]
struct ParsedArguments {
    command: String,
    positional: Vec<String>,
    options: GlobalOptions,
    show_help: bool,
    show_version: bool,
}

fn usage_text() -> &'static str {
    r#"rust-bible: multilingual Bible library and command-line reader

USAGE:
    rust-bible <COMMAND> [OPTIONS] [ARGUMENTS]

COMMANDS:
    list [--language <lang>] [--translation <id>] [--coverage full|ot|nt]
        List translations. Filters can be repeated or comma-separated.
    languages
        List language labels and the translations available for each.
    books <translation>
        List the books of a translation, grouped by testament.
    read <translation> <reference>
        Read a chapter or verse range. References accept English, Chinese,
        numeric book order, chapter-only, verse, and verse-range forms.
        Unquoted references such as `John 3:16` are also accepted.
    search <query> [--translation <spec>]... [--language <lang>]...
        [--coverage full|ot|nt] [--testament old|new] [--case-sensitive]
        [--limit N]
        Search the selected translations. The default limit is 50.
    compare <reference> [--translation <spec>]... [--language <lang>]...
        [--coverage full|ot|nt]
        Compare one verse across the selected translations.
    info <translation>
        Show metadata, source, copyright, and license information.
    stats [translation]
        Show book, chapter, verse, character, and byte counts.
    help
        Show this help.
    version
        Show version information.

NOTES:
    --translation/--translations and --language/--lang can be repeated.
    Translation selectors accept stable IDs, source IDs, abbreviations,
    titles, and unambiguous language labels.
    Selectors are comma-separated when a single flag is used.
    Use `--` to pass arguments that begin with `-` as plain text.

EXAMPLES:
    rust-bible list --coverage full
    rust-bible languages
    rust-bible books zh-cuv-s
    rust-bible read en-kjv "John 3:16"
    rust-bible read zh-cuv-s 创世记 1
    rust-bible search "in the beginning" --language en --limit 20
    rust-bible compare "John 3:16" --translation en-kjv,zh-cuv-s
    rust-bible info en-kjv
    rust-bible stats en-kjv

EXIT CODES:
    0  success
    2  usage error, unknown translation, or unknown reference
    1  registry validation or internal error
"#
}

fn take_value<I: Iterator<Item = String>>(
    arguments: &mut I,
    option: &str,
) -> Result<String, CliError> {
    arguments
        .next()
        .ok_or_else(|| usage(format!("{option} requires a value")))
}

fn parse_arguments<I: IntoIterator<Item = String>>(
    arguments: I,
) -> Result<ParsedArguments, CliError> {
    let mut arguments = arguments.into_iter();
    let mut command = String::new();
    let mut positional = Vec::new();
    let mut options = GlobalOptions::default();
    let mut show_help = false;
    let mut show_version = false;
    let mut only_positional = false;

    while let Some(argument) = arguments.next() {
        if only_positional {
            positional.push(argument);
            continue;
        }

        // Command words are only recognised in the first (command) slot. After
        // that, tokens such as `search help` or `search version` are plain
        // positional data.
        let at_command_slot = command.is_empty();

        // `--` ends option parsing; everything after it is literal positional
        // text, so queries or book names that begin with a dash stay intact.
        if argument == "--" {
            only_positional = true;
            continue;
        }

        match argument.as_str() {
            "list" | "languages" | "books" | "read" | "search" | "compare" | "info" | "stats" => {
                if at_command_slot {
                    command = argument.clone();
                } else {
                    positional.push(argument);
                }
            }
            "help" => {
                if at_command_slot {
                    command = "help".to_string();
                    show_help = true;
                } else {
                    positional.push(argument);
                }
            }
            "version" => {
                if at_command_slot {
                    command = "version".to_string();
                    show_version = true;
                } else {
                    positional.push(argument);
                }
            }
            "--help" | "-h" => {
                show_help = true;
            }
            "--version" | "-V" => {
                show_version = true;
            }
            "--language" | "--lang" => {
                let value = take_value(&mut arguments, &argument)?;
                options.languages.push(value);
            }
            "--translation" | "--translations" => {
                let value = take_value(&mut arguments, &argument)?;
                options.translations.push(value);
            }
            "--coverage" => {
                let value = take_value(&mut arguments, &argument)?;
                options.coverage = Some(value);
            }
            "--testament" => {
                let value = take_value(&mut arguments, &argument)?;
                options.testament = Some(value);
            }
            "--case-sensitive" => {
                options.case_sensitive = true;
            }
            "--limit" => {
                let value = take_value(&mut arguments, &argument)?;
                let limit = value
                    .parse::<usize>()
                    .map_err(|_| usage(format!("invalid limit '{}'", value)))?;
                options.limit = Some(limit);
            }
            value if value.starts_with('-') && value.len() > 1 => {
                return Err(usage(format!("unknown option '{}'", value)));
            }
            value => {
                positional.push(value.to_string());
            }
        }
    }

    if command.is_empty() {
        if show_help {
            command = "help".to_string();
        } else if show_version {
            command = "version".to_string();
        } else {
            return Err(usage("missing command; run 'rust-bible --help'"));
        }
    }

    Ok(ParsedArguments {
        command,
        positional,
        options,
        show_help,
        show_version,
    })
}

fn selected_translations(options: &GlobalOptions) -> Result<Vec<&'static Translation>, CliError> {
    let mut selected: Vec<&'static Translation> =
        if options.translations.is_empty() && options.languages.is_empty() {
            translations().iter().collect()
        } else {
            let mut selected: Vec<&'static Translation> = Vec::new();
            if !options.translations.is_empty() {
                selected.extend(select_translations(&options.translations)?);
            }
            if !options.languages.is_empty() {
                selected.extend(translations_for_languages(&options.languages)?);
            }
            selected.sort_by_key(|translation| translation.id);
            selected.dedup_by(|left, right| left.id == right.id);
            selected
        };

    if let Some(value) = options.coverage.as_deref() {
        let coverage =
            Coverage::parse(value).ok_or_else(|| usage(format!("unknown coverage '{}'", value)))?;
        selected.retain(|translation| translation.coverage == coverage);
    }

    if selected.is_empty() {
        return Err(usage("no translations match the filters"));
    }

    Ok(selected)
}

fn parse_testament(value: Option<&str>) -> Result<Option<Testament>, CliError> {
    match value {
        None => Ok(None),
        Some(value) => match value.trim().to_lowercase().as_str() {
            "old" | "ot" | "old-testament" | "old_testament" => Ok(Some(Testament::Old)),
            "new" | "nt" | "new-testament" | "new_testament" => Ok(Some(Testament::New)),
            _ => Err(usage(format!(
                "unknown testament '{}'; use 'old' or 'new'",
                value
            ))),
        },
    }
}

fn validate_global_options(options: &GlobalOptions) -> Result<(), CliError> {
    if let Some(value) = options.coverage.as_deref() {
        Coverage::parse(value).ok_or_else(|| usage(format!("unknown coverage '{}'", value)))?;
    }
    parse_testament(options.testament.as_deref())?;
    if options.limit == Some(0) {
        return Err(usage("limit must be greater than zero"));
    }
    Ok(())
}

fn translation_from_positional(
    positional: &[String],
    command: &str,
) -> Result<&'static Translation, CliError> {
    let value = positional
        .first()
        .ok_or_else(|| usage(format!("{command} requires a translation")))?;
    Ok(resolve_translation(value)?)
}

fn ensure_positional_count(
    positional: &[String],
    expected: usize,
    command: &str,
) -> Result<(), CliError> {
    if positional.len() == expected {
        Ok(())
    } else if expected == 0 {
        Err(usage(format!(
            "{command} does not accept positional arguments"
        )))
    } else {
        Err(usage(format!(
            "{command} expects {expected} positional argument(s), got {}",
            positional.len()
        )))
    }
}

fn parse_reference_across_translations(input: &str) -> Result<Reference, CliError> {
    match parse_reference(input, None) {
        Ok(reference) => Ok(reference),
        Err(primary_error) => {
            for translation in translations() {
                if let Ok(reference) = parse_reference_for_translation(input, translation, None) {
                    return Ok(reference);
                }
            }
            Err(CliError::Reference(primary_error))
        }
    }
}

fn run_list(options: &GlobalOptions) -> Result<(), CliError> {
    let selected = selected_translations(options)?;
    println!(
        "{:<16} {:<8} {:<5} {:<16} TITLE (EN) | TITLE",
        "ID", "LANG", "COV", "LICENSE"
    );
    for translation in selected {
        println!(
            "{:<16} {:<8} {:<5} {:<16} {} | {}",
            translation.id,
            translation.language_code,
            translation.coverage,
            translation.license,
            translation.title_en,
            translation.title,
        );
    }
    Ok(())
}

fn run_languages() {
    for language in bible_rs::list_languages() {
        println!(
            "{:<8} {:<24} {:<24} {:>2} translation(s): {}",
            language.code,
            language.name,
            language.name_en,
            language.translation_ids.len(),
            language.translation_ids.join(", "),
        );
    }
}

fn run_books(translation: &Translation) {
    println!(
        "{} - {} / {}",
        translation.id, translation.title, translation.title_en
    );
    println!("{}", translation.coverage.display_name());
    println!("Old Testament:");
    for book in translation
        .books
        .iter()
        .filter(|book| book.testament == Testament::Old)
    {
        println!(
            "  {:>2}. {:<4} {} | {} ({} chapter(s))",
            book.order,
            book.id,
            book.name,
            book.english_name,
            book.chapter_count(),
        );
    }
    println!("New Testament:");
    for book in translation
        .books
        .iter()
        .filter(|book| book.testament == Testament::New)
    {
        println!(
            "  {:>2}. {:<4} {} | {} ({} chapter(s))",
            book.order,
            book.id,
            book.name,
            book.english_name,
            book.chapter_count(),
        );
    }
}

fn run_read(translation: &Translation, reference: &Reference) -> Result<(), CliError> {
    let book_id = reference
        .book_id()
        .ok_or_else(|| usage("read requires a book"))?;
    let book = translation.book_by_id(book_id).ok_or_else(|| {
        usage(format!(
            "book '{}' is not present in translation '{}'",
            book_id, translation.id
        ))
    })?;
    let chapter_number = reference
        .chapter
        .ok_or_else(|| usage("read requires a chapter number"))?;
    let chapter = book.chapter(chapter_number).ok_or_else(|| {
        usage(format!(
            "chapter {} was not found in {}",
            chapter_number, book.id
        ))
    })?;
    let first = chapter
        .first_verse_number()
        .ok_or_else(|| usage(format!("{} {} has no verses", book.id, chapter.number)))?;
    let last = chapter
        .last_verse_number()
        .ok_or_else(|| usage(format!("{} {} has no verses", book.id, chapter.number)))?;
    let start = reference.verse_start.unwrap_or(first);
    let end = reference.verse_end.unwrap_or(last);
    if start > end {
        return Err(usage(format!("verse range {start}-{end} is reversed")));
    }

    let selected: Vec<_> = chapter
        .verses
        .iter()
        .filter(|verse| verse.number >= start && verse.number <= end)
        .collect();
    if selected.is_empty() {
        return Err(usage(format!(
            "no verses found for {} {}:{}-{}",
            book.id, chapter.number, start, end
        )));
    }

    println!(
        "{} | {} ({}) | {}",
        translation.id, book.name, book.english_name, translation.title
    );
    for verse in selected {
        println!(
            "{} {}:{}  {}",
            book.id, chapter.number, verse.number, verse.text
        );
    }
    Ok(())
}

fn run_search(options: &GlobalOptions, positional: &[String]) -> Result<(), CliError> {
    let query = positional.join(" ");
    if query.trim().is_empty() {
        return Err(usage("search requires a non-empty query"));
    }

    let selected = selected_translations(options)?;
    let testament = parse_testament(options.testament.as_deref())?;
    let search_options = SearchOptions {
        query: &query,
        translations: selected,
        testament,
        case_sensitive: options.case_sensitive,
        limit: options.limit.or(Some(DEFAULT_SEARCH_LIMIT)),
    };

    let result = search(&search_options)?;
    if result.matches.is_empty() {
        println!("No matches found.");
        return Ok(());
    }

    for matched in &result.matches {
        println!(
            "{} {} {}:{}:{} {}",
            matched.translation.id,
            matched.testament.as_str(),
            matched.book_id,
            matched.chapter,
            matched.verse,
            matched.text,
        );
    }

    if result.truncated {
        println!(
            "... results truncated after {} match(es)",
            result.matches.len()
        );
    }
    Ok(())
}

fn run_compare(options: &GlobalOptions, positional: &[String]) -> Result<(), CliError> {
    let input = positional.join(" ");
    if input.trim().is_empty() {
        return Err(usage("compare requires a reference"));
    }

    let reference = parse_reference_across_translations(&input)?;
    let book = reference
        .book
        .ok_or_else(|| usage("compare requires a book"))?;
    let chapter = reference
        .chapter
        .ok_or_else(|| usage("compare requires a chapter"))?;
    let verse = reference
        .verse_start
        .ok_or_else(|| usage("compare requires a verse"))?;
    if let Some(end) = reference.verse_end {
        if end != verse {
            return Err(usage("compare accepts one verse at a time"));
        }
    }

    let selected = selected_translations(options)?;
    let mut printed_header = false;
    let mut compared = 0usize;
    for translation in selected {
        if let Some(verse_data) = translation.verse(book.id, chapter, verse) {
            if !printed_header {
                println!("{} {}:{}", book.english_name, chapter, verse);
                printed_header = true;
            }
            println!(
                "  {:<16} {:<8} {}",
                translation.id, translation.abbreviation, verse_data.text
            );
            compared += 1;
        }
    }

    if compared == 0 {
        return Err(usage(format!(
            "no selected translation contains {} {}:{}",
            book.id, chapter, verse
        )));
    }
    Ok(())
}

fn run_info(translation: &Translation) {
    println!("ID: {}", translation.id);
    println!(
        "Language: {} ({}, {})",
        translation.language_name_en, translation.language_name, translation.language_code
    );
    println!("Title: {}", translation.title);
    println!("Title (English): {}", translation.title_en);
    println!("Abbreviation: {}", translation.abbreviation);
    println!("Year: {}", translation.year);
    println!("Coverage: {}", translation.coverage.display_name());
    println!("License: {}", translation.license);
    println!("License note: {}", translation.license_note);
    println!("Copyright: {}", translation.copyright);
    println!("Source ID: {}", translation.source_id);
    println!("Source URL: {}", translation.source_url);
}

fn run_stats(translation: Option<&Translation>) {
    match translation {
        Some(translation) => {
            let stats = translation.statistics();
            println!("Translation: {}", stats.translation_id);
            println!(
                "Books: {} (OT: {}, NT: {})",
                stats.books, stats.old_testament_books, stats.new_testament_books
            );
            println!("Chapters: {}", stats.chapters);
            println!("Verses: {}", stats.verses);
            println!("Characters: {}", stats.characters);
            println!("Bytes: {}", stats.bytes);
        }
        None => {
            println!("All translations:");
            for translation in translations() {
                let stats = translation.statistics();
                println!(
                    "  {:<16} books:{:>3} chapters:{:>4} verses:{:>6}",
                    stats.translation_id, stats.books, stats.chapters, stats.verses
                );
            }
        }
    }
}

fn run(parsed: ParsedArguments) -> Result<(), CliError> {
    validate_global_options(&parsed.options)?;
    match parsed.command.as_str() {
        "list" => {
            ensure_positional_count(&parsed.positional, 0, "list")?;
            run_list(&parsed.options)
        }
        "languages" => {
            ensure_positional_count(&parsed.positional, 0, "languages")?;
            run_languages();
            Ok(())
        }
        "books" => {
            ensure_positional_count(&parsed.positional, 1, "books")?;
            let translation = translation_from_positional(&parsed.positional, "books")?;
            run_books(translation);
            Ok(())
        }
        "read" => {
            if parsed.positional.len() < 2 {
                return Err(usage("read requires a translation and a reference"));
            }
            let translation = translation_from_positional(&parsed.positional, "read")?;
            let input = parsed.positional[1..].join(" ");
            let reference = parse_reference_for_translation(&input, translation, None)?;
            run_read(translation, &reference)
        }
        "search" => run_search(&parsed.options, &parsed.positional),
        "compare" => run_compare(&parsed.options, &parsed.positional),
        "info" => {
            ensure_positional_count(&parsed.positional, 1, "info")?;
            let translation = translation_from_positional(&parsed.positional, "info")?;
            run_info(translation);
            Ok(())
        }
        "stats" => {
            if parsed.positional.len() > 1 {
                return Err(usage("stats accepts at most one translation"));
            }
            let translation = match parsed.positional.first() {
                Some(value) => Some(resolve_translation(value)?),
                None => None,
            };
            run_stats(translation);
            Ok(())
        }
        other => Err(usage(format!("unknown command '{}'", other))),
    }
}

fn main() {
    let parsed = match parse_arguments(env::args().skip(1)) {
        Ok(parsed) => parsed,
        Err(error) => {
            eprintln!("Error: {error}\nRun 'rust-bible --help' for usage information.");
            process::exit(EXIT_USAGE);
        }
    };

    if parsed.show_help || parsed.command == "help" {
        println!("{}", usage_text());
        return;
    }

    if parsed.show_version || parsed.command == "version" {
        println!("rust-bible {}", env!("CARGO_PKG_VERSION"));
        return;
    }

    if let Err(error) = validate() {
        eprintln!("Registry validation error: {error}");
        process::exit(EXIT_INTERNAL);
    }

    if let Err(error) = run(parsed) {
        eprintln!("Error: {error}");
        process::exit(EXIT_USAGE);
    }
}

#[cfg(test)]
mod argument_tests {
    use super::parse_arguments;

    fn words(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn command_words_after_first_position_are_arguments() {
        let parsed = parse_arguments(words(&["search", "help", "version"])).expect("parse");
        assert_eq!(parsed.command, "search");
        assert_eq!(parsed.positional, vec!["help", "version"]);
        assert!(!parsed.show_help);
        assert!(!parsed.show_version);
    }

    #[test]
    fn double_dash_stops_option_parsing() {
        let parsed = parse_arguments(words(&["search", "--", "--limit"])).expect("parse");
        assert_eq!(parsed.command, "search");
        assert_eq!(parsed.positional, vec!["--limit"]);
    }

    #[test]
    fn first_command_word_is_recognised() {
        let parsed = parse_arguments(words(&["read", "en-kjv", "John", "3:16"])).expect("parse");
        assert_eq!(parsed.command, "read");
        assert_eq!(parsed.positional, vec!["en-kjv", "John", "3:16"]);
    }

    #[test]
    fn help_flag_without_command_shows_help() {
        let parsed = parse_arguments(words(&["--help"])).expect("parse");
        assert_eq!(parsed.command, "help");
        assert!(parsed.show_help);
    }
}

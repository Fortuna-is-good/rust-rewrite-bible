use std::collections::HashSet;

use bible_rs::model::Testament;
use bible_rs::ReferenceError;
use bible_rs::{
    canonical_book, compare_verse, list_languages, parse_reference,
    parse_reference_for_translation, read_chapter, read_verse_range, resolve_translation, search,
    select_translations, statistics, translations, translations_for_languages, validate,
    BibleError, LookupError, SearchError, SearchOptions, Translation, TranslationStats,
};

fn translation(id: &str) -> &'static Translation {
    resolve_translation(id).unwrap_or_else(|error| panic!("resolve {id}: {error}"))
}

#[test]
fn registry_counts_and_validation() {
    let all = translations();
    assert_eq!(all.len(), 55);
    assert!(validate().is_ok());
    assert_eq!(list_languages().len(), 41);

    let ids: HashSet<&str> = all.iter().map(|item| item.id).collect();
    assert_eq!(ids.len(), all.len());

    let source_ids: HashSet<&str> = all.iter().map(|item| item.source_id).collect();
    assert_eq!(source_ids.len(), all.len());

    let chapters: usize = all.iter().map(|item| item.chapter_count()).sum();
    let verses: usize = all.iter().map(|item| item.verse_count()).sum();
    assert_eq!(chapters, 63_277);
    assert_eq!(verses, 1_654_038);
}

#[test]
fn coverage_and_license_counts() {
    let all = translations();
    assert_eq!(
        all.iter()
            .filter(|item| item.coverage.as_str() == "full")
            .count(),
        52
    );
    assert_eq!(
        all.iter()
            .filter(|item| item.coverage.as_str() == "ot")
            .count(),
        1
    );
    assert_eq!(
        all.iter()
            .filter(|item| item.coverage.as_str() == "nt")
            .count(),
        2
    );

    assert_eq!(
        all.iter()
            .filter(|item| item.license.as_str() == "Public Domain")
            .count(),
        30
    );
    assert_eq!(
        all.iter()
            .filter(|item| item.license.is_share_alike())
            .count(),
        23
    );
    assert_eq!(
        all.iter()
            .filter(|item| item.license.as_str() == "CC BY 4.0")
            .count(),
        1
    );
    assert_eq!(
        all.iter()
            .filter(|item| item.license.as_str() == "CC BY 3.0 Brazil")
            .count(),
        1
    );
}

#[test]
fn full_bibles_have_66_books_and_1189_chapters() {
    let full: Vec<&Translation> = translations()
        .iter()
        .filter(|item| item.coverage.as_str() == "full")
        .collect();
    assert_eq!(full.len(), 52);

    for item in full {
        assert_eq!(item.book_count(), 66, "{} book count", item.id);
        assert_eq!(item.chapter_count(), 1189, "{} chapter count", item.id);
        assert_eq!(item.old_testament_book_count(), 39, "{} OT books", item.id);
        assert_eq!(item.new_testament_book_count(), 27, "{} NT books", item.id);
    }
}

#[test]
fn partial_canon_translations() {
    let masoretic = translation("he-masoretic");
    assert_eq!(masoretic.coverage.as_str(), "ot");
    assert_eq!(masoretic.book_count(), 39);
    assert_eq!(masoretic.chapter_count(), 929);
    assert_eq!(masoretic.old_testament_book_count(), 39);
    assert_eq!(masoretic.new_testament_book_count(), 0);
    assert_eq!(masoretic.book_by_id("MAL").map(|book| book.id), Some("MAL"));
    assert!(masoretic.book_by_id("MAT").is_none());

    let sbl = translation("el-sbl");
    assert_eq!(sbl.coverage.as_str(), "nt");
    assert_eq!(sbl.book_count(), 27);
    assert_eq!(sbl.chapter_count(), 260);
    assert_eq!(sbl.new_testament_book_count(), 27);
    assert_eq!(sbl.book_by_id("MAT").map(|book| book.id), Some("MAT"));
    assert!(sbl.book_by_id("GEN").is_none());

    let byzantine = translation("el-byzantine");
    assert_eq!(byzantine.coverage.as_str(), "nt");
    assert_eq!(byzantine.book_count(), 27);
    assert_eq!(byzantine.chapter_count(), 260);
}

#[test]
fn canonical_book_lookup() {
    let books = bible_rs::CANONICAL_BOOKS;
    assert_eq!(books.len(), 66);

    let ids: HashSet<&str> = books.iter().map(|book| book.id).collect();
    assert_eq!(ids.len(), 66);

    for (index, book) in books.iter().enumerate() {
        assert_eq!(usize::from(book.order), index + 1);
        let expected = if index < 39 {
            Testament::Old
        } else {
            Testament::New
        };
        assert_eq!(book.testament, expected);
    }

    assert_eq!(books[0].id, "GEN");
    assert_eq!(books[38].id, "MAL");
    assert_eq!(books[39].id, "MAT");
    assert_eq!(books[65].id, "REV");

    assert_eq!(canonical_book("GEN").map(|book| book.id), Some("GEN"));
    assert_eq!(canonical_book("genesis").map(|book| book.id), Some("GEN"));
    assert_eq!(canonical_book("约").map(|book| book.id), Some("JHN"));
    assert_eq!(canonical_book("诗").map(|book| book.id), Some("PSA"));
    assert_eq!(canonical_book("启示录").map(|book| book.id), Some("REV"));
    assert_eq!(canonical_book("1 Cor").map(|book| book.id), Some("1CO"));
    assert_eq!(canonical_book("43").map(|book| book.id), Some("JHN"));
    assert!(canonical_book("notabook").is_none());
    assert!(canonical_book("").is_none());
}

#[test]
fn resolve_translation_forms() {
    assert_eq!(translation("zh-cuv-s").id, "zh-cuv-s");
    assert_eq!(translation("cmn-cu89t").id, "zh-cuv-t");
    assert_eq!(translation("eng-kjv2006").id, "en-kjv");
    assert_eq!(translation("KJV").id, "en-kjv");
    assert_eq!(translation("King James (Authorized) Version").id, "en-kjv");
    assert_eq!(translation("King James Version (1769)").id, "en-kjv");
    assert_eq!(translation("de").id, "de-luther1912");
    assert_eq!(translation("Deutsch").id, "de-luther1912");
}

#[test]
fn ambiguous_and_unknown_translation_queries() {
    let error = resolve_translation("English").expect_err("English is ambiguous");
    match error {
        LookupError::Ambiguous(query, candidates) => {
            assert_eq!(query, "English");
            assert_eq!(candidates.len(), 3);
            assert!(candidates.contains(&"en-kjv"));
        }
        other => panic!("unexpected lookup error: {other}"),
    }

    let error = resolve_translation("zh-Hans").expect_err("zh-Hans has two translations");
    match error {
        LookupError::Ambiguous(query, candidates) => {
            assert_eq!(query, "zh-Hans");
            assert_eq!(candidates.len(), 2);
            assert!(candidates.contains(&"zh-cuv-s"));
            assert!(candidates.contains(&"zh-ccb"));
        }
        other => panic!("unexpected lookup error: {other}"),
    }

    assert!(matches!(
        resolve_translation("no-such-translation"),
        Err(LookupError::NotFound(_))
    ));
}

#[test]
fn select_translations_and_language_filters() {
    let selected = select_translations(&["zh-cuv-s", "en-kjv", "ar-vandyck"]).expect("select ids");
    let selected_ids: Vec<&str> = selected.iter().map(|item| item.id).collect();
    assert_eq!(selected_ids, vec!["zh-cuv-s", "en-kjv", "ar-vandyck"]);

    let by_language = select_translations(&["de"]).expect("select German");
    assert_eq!(by_language.len(), 1);
    assert_eq!(by_language[0].id, "de-luther1912");

    let via_language_api = translations_for_languages(&["de"]).expect("German language API");
    assert_eq!(via_language_api.len(), 1);
    assert_eq!(via_language_api[0].id, "de-luther1912");

    let error = select_translations(&["English"]).expect_err("English is ambiguous");
    assert!(matches!(
        error,
        LookupError::Ambiguous(_, ref candidates) if candidates.len() == 3
    ));

    let via_abbreviation = select_translations(&["KJV"]).expect("KJV abbreviation");
    assert_eq!(via_abbreviation.len(), 1);
    assert_eq!(via_abbreviation[0].id, "en-kjv");

    let error = select_translations(&["no-such-translation"]).expect_err("unknown selector");
    assert!(matches!(error, LookupError::NotFound(_)));

    let flexible =
        bible_rs::select_translations_flexible(&["zh-Hans"]).expect("flexible language select");
    let flexible_ids: Vec<&str> = flexible.iter().map(|item| item.id).collect();
    assert_eq!(flexible_ids.len(), 2);

    let error = bible_rs::select_translations_flexible(&["no-such-translation"])
        .expect_err("unknown flexible selector");
    assert!(matches!(error, LookupError::NotFound(_)));
}

#[test]
fn parse_reference_variants() {
    let reference = parse_reference("John 3:16", None).expect("John 3:16");
    assert_eq!(reference.book_id(), Some("JHN"));
    assert_eq!(reference.chapter, Some(3));
    assert_eq!(reference.verse_start, Some(16));
    assert_eq!(reference.verse_end, Some(16));

    let reference = parse_reference("约 3:16", None).expect("约 3:16");
    assert_eq!(reference.book_id(), Some("JHN"));
    assert_eq!(reference.chapter, Some(3));
    assert_eq!(reference.verse_start, Some(16));

    let reference = parse_reference("约３：１６", None).expect("full-width reference");
    assert_eq!(reference.book_id(), Some("JHN"));
    assert_eq!(reference.chapter, Some(3));
    assert_eq!(reference.verse_start, Some(16));
    assert_eq!(reference.verse_end, Some(16));

    let error = parse_reference("3:16", None).expect_err("reference without a book");
    assert!(matches!(error, ReferenceError::MissingBook));

    let john = canonical_book("JHN").expect("JHN");
    let continued = parse_reference("16:17", Some(john)).expect("continued reference");
    assert_eq!(continued.book_id(), Some("JHN"));
    assert_eq!(continued.chapter, Some(16));
    assert_eq!(continued.verse_start, Some(17));

    let reference = parse_reference("创世记 1", None).expect("创世记 1");
    assert_eq!(reference.book_id(), Some("GEN"));
    assert_eq!(reference.chapter, Some(1));
    assert_eq!(reference.verse_start, None);

    let reference = parse_reference("Ps 23", None).expect("Ps 23");
    assert_eq!(reference.book_id(), Some("PSA"));
    assert_eq!(reference.chapter, Some(23));

    let reference = parse_reference("JHN 3:16-18", None).expect("JHN 3:16-18");
    assert_eq!(reference.verse_start, Some(16));
    assert_eq!(reference.verse_end, Some(18));

    let reference = parse_reference("1 Cor 13:4-7", None).expect("1 Cor 13:4-7");
    assert_eq!(reference.book_id(), Some("1CO"));
    assert_eq!(reference.chapter, Some(13));
    assert_eq!(reference.verse_start, Some(4));
    assert_eq!(reference.verse_end, Some(7));

    let reference = parse_reference("43 3:16", None).expect("numeric book order");
    assert_eq!(reference.book_id(), Some("JHN"));
    assert_eq!(reference.chapter, Some(3));
    assert_eq!(reference.verse_start, Some(16));

    let chinese_ccb = translation("zh-ccb");
    let localized = parse_reference_for_translation("创世记 1:1", chinese_ccb, None)
        .expect("localized Chinese book name");
    assert_eq!(localized.book_id(), Some("GEN"));
    assert_eq!(localized.chapter, Some(1));
    assert_eq!(localized.verse_start, Some(1));
}

#[test]
fn known_verses_from_different_translations() {
    let kjv = translation("en-kjv");
    let genesis = kjv.verse("GEN", 1, 1).expect("KJV GEN 1:1");
    assert!(genesis.text.contains("In the beginning"));

    let cuv = translation("zh-cuv-s");
    let genesis = cuv.verse("GEN", 1, 1).expect("CUV GEN 1:1");
    assert!(genesis.text.contains("起初"));

    let arabic = translation("ar-vandyck");
    let genesis = arabic.verse("GEN", 1, 1).expect("Arabic GEN 1:1");
    assert!(!genesis.text.is_empty());
}

#[test]
fn chapter_and_verse_range_api() {
    let john = parse_reference("John 3:16", None).expect("John 3:16");
    let content = read_chapter("en-kjv", &john).expect("read John 3");
    assert_eq!(content.translation.id, "en-kjv");
    assert_eq!(content.book.id, "JHN");
    assert_eq!(content.chapter.number, 3);
    assert!(content.reference().starts_with("JHN 3:"));
    assert!(content
        .verses()
        .iter()
        .any(|verse| verse.number == 16 && verse.text.contains("For God so loved")));

    let range_reference = parse_reference("John 3:16-18", None).expect("John 3:16-18");
    let range = read_verse_range("en-kjv", &range_reference).expect("read John 3:16-18");
    let numbers: Vec<u16> = range.iter().map(|verse| verse.verse_number).collect();
    assert_eq!(numbers, vec![16, 17, 18]);
    assert_eq!(range[0].canonical_reference(), "JHN 3:16");
    assert!(range.iter().all(|verse| !verse.text.is_empty()));

    let psalm_reference = parse_reference("Ps 23", None).expect("Ps 23");
    let psalm = read_verse_range("en-kjv", &psalm_reference).expect("read Ps 23");
    assert_eq!(psalm.len(), 6);

    let chinese_reference = parse_reference("约 3:16", None).expect("约 3:16");
    let chinese_content =
        read_chapter("zh-cuv-s", &chinese_reference).expect("read Chinese John 3");
    assert_eq!(chinese_content.book.id, "JHN");

    let error = read_chapter("he-masoretic", &john).expect_err("John is not in the OT");
    assert!(matches!(error, BibleError::BookNotFound(_)));

    let jude = parse_reference("Jude 2", None).expect("Jude 2");
    let error = read_verse_range("en-kjv", &jude).expect_err("Jude has one chapter");
    assert!(matches!(error, BibleError::ChapterNotFound(_)));
}

#[test]
fn compare_verse_api() {
    let john = parse_reference("John 3:16", None).expect("John 3:16");
    let filters: &[&str] = &["en-kjv", "zh-cuv-s"];
    let comparison = compare_verse(&john, Some(filters)).expect("compare John 3:16");
    assert_eq!(comparison.book_id, "JHN");
    assert_eq!(comparison.chapter, 3);
    assert_eq!(comparison.verse_number, 16);

    let ids: Vec<&str> = comparison
        .references
        .iter()
        .map(|item| item.translation.id)
        .collect();
    assert_eq!(ids, vec!["zh-cuv-s", "en-kjv"]);
    assert!(comparison
        .references
        .iter()
        .all(|item| item.verse_number == 16 && !item.text.is_empty()));

    let all = compare_verse(&john, None).expect("compare all translations");
    assert!(all.references.len() >= 50);

    let language_filters: &[&str] = &["zh-Hans"];
    let chinese = compare_verse(&john, Some(language_filters)).expect("compare Simplified Chinese");
    assert_eq!(chinese.references.len(), 2);

    let empty_filters: &[&str] = &[];
    let unfiltered = compare_verse(&john, Some(empty_filters)).expect("empty filter means all");
    assert_eq!(unfiltered.references.len(), all.references.len());

    let error = compare_verse(&john, Some(&["no-such-translation"])).expect_err("unknown filter");
    assert!(matches!(error, BibleError::TranslationNotFound(_)));

    let range_reference = parse_reference("John 3:16-18", None).expect("John 3:16-18");
    let error = compare_verse(&range_reference, None).expect_err("range not comparable");
    assert!(matches!(error, BibleError::VerseNotFound(_)));
}

#[test]
fn statistics_api() {
    let mut stats_list = statistics(Some("en-kjv")).expect("KJV statistics");
    assert_eq!(stats_list.len(), 1);
    let stats: TranslationStats = stats_list.remove(0);
    assert_eq!(stats.translation_id, "en-kjv");
    assert_eq!(stats.books, 66);
    assert_eq!(stats.old_testament_books, 39);
    assert_eq!(stats.new_testament_books, 27);
    assert_eq!(stats.chapters, 1189);
    assert_eq!(stats.verses, 31_102);
    assert!(stats.bytes > 4_000_000 && stats.bytes < 5_000_000);
    assert!(stats.characters > 3_000_000);

    let error = statistics(Some("no-such-translation")).expect_err("unknown translation");
    assert!(matches!(error, BibleError::TranslationNotFound(_)));
}

#[test]
fn search_english_and_chinese() {
    let english = vec![translation("en-kjv")];
    let options = SearchOptions::new("beginning")
        .with_translations(english)
        .limit(10);
    let result = search(&options).expect("search beginning");
    assert!(!result.matches.is_empty());
    let first = &result.matches[0];
    assert_eq!(first.book_id, "GEN");
    assert_eq!(first.chapter, 1);
    assert_eq!(first.verse, 1);
    assert_eq!(first.matched_text.as_deref(), Some("beginning"));

    let chinese = vec![translation("zh-cuv-s")];
    let options = SearchOptions::new("起初")
        .with_translations(chinese)
        .limit(10);
    let result = search(&options).expect("search 起初");
    assert!(!result.matches.is_empty());
    let first = &result.matches[0];
    assert_eq!(first.book_id, "GEN");
    assert_eq!(first.chapter, 1);
    assert_eq!(first.verse, 1);
    assert!(first.text.contains("起初"));
    assert_eq!(first.matched_text.as_deref(), Some("起初"));
}

#[test]
fn search_arabic_and_display_text() {
    let arabic = vec![translation("ar-vandyck")];
    let options = SearchOptions::new("ٱللَّه")
        .with_translations(arabic)
        .limit(10);
    let result = search(&options).expect("search Arabic");
    assert!(!result.matches.is_empty());
    assert!(result
        .matches
        .iter()
        .all(|item| item.matched_text.as_deref() == Some("ٱللَّه")));
}

#[test]
fn search_limit_and_total_counts() {
    let all: Vec<&'static Translation> = translations().iter().collect();
    let options = SearchOptions::new("the").with_translations(all).limit(5);
    let result = search(&options).expect("limited search");
    assert!(result.truncated);
    assert_eq!(result.matches.len(), 5);
    assert!(result.total_matches > 5);

    let english = vec![translation("en-kjv")];
    let options = SearchOptions::new("God")
        .with_translations(english)
        .limit(usize::MAX);
    let result = search(&options).expect("unlimited KJV search");
    assert!(!result.truncated);
    assert_eq!(result.matches.len(), result.total_matches);
    assert!(result.total_matches > 100);
}

#[test]
fn search_case_sensitivity_and_testament() {
    let english = vec![translation("en-kjv")];
    let insensitive = search(
        &SearchOptions::new("GOD")
            .with_translations(english.clone())
            .limit(usize::MAX),
    )
    .expect("case-insensitive search");
    let sensitive = search(
        &SearchOptions::new("GOD")
            .with_translations(english.clone())
            .case_sensitive(true)
            .limit(usize::MAX),
    )
    .expect("case-sensitive search");

    assert!(insensitive.total_matches > 100);
    assert!(sensitive.total_matches <= insensitive.total_matches);
    assert!(insensitive
        .matches
        .iter()
        .any(|item| item.matched_text.as_deref() == Some("God")));

    let options = SearchOptions::new("Jesus")
        .with_translations(english)
        .testament(Testament::New)
        .limit(25);
    let result = search(&options).expect("New Testament search");
    assert!(!result.matches.is_empty());
    assert!(result
        .matches
        .iter()
        .all(|item| item.testament == Testament::New));
}

#[test]
fn search_reports_usage_errors() {
    assert!(matches!(
        search(&SearchOptions::new("")),
        Err(SearchError::EmptyQuery)
    ));
    assert!(matches!(
        search(&SearchOptions::new("God").limit(0)),
        Err(SearchError::EmptyLimit)
    ));
}

#[test]
fn translation_metadata_is_complete() {
    for item in translations() {
        assert!(!item.id.is_empty(), "empty id");
        assert!(
            !item.language_code.is_empty(),
            "{} empty language code",
            item.id
        );
        assert!(
            !item.language_name.is_empty(),
            "{} empty language name",
            item.id
        );
        assert!(
            !item.language_name_en.is_empty(),
            "{} empty English name",
            item.id
        );
        assert!(!item.title.is_empty(), "{} empty title", item.id);
        assert!(!item.title_en.is_empty(), "{} empty English title", item.id);
        assert!(
            !item.abbreviation.is_empty(),
            "{} empty abbreviation",
            item.id
        );
        assert!(!item.source_id.is_empty(), "{} empty source id", item.id);
        assert!(!item.source_url.is_empty(), "{} empty source URL", item.id);
        assert!(
            !item.license_note.is_empty(),
            "{} empty license note",
            item.id
        );
        assert!(!item.copyright.is_empty(), "{} empty copyright", item.id);
    }
}

#[test]
fn source_empty_verse_slots_are_preserved() {
    let web = translation("en-web");
    let empty_slots = web
        .books
        .iter()
        .flat_map(|book| book.chapters.iter())
        .flat_map(|chapter| chapter.verses.iter())
        .filter(|verse| verse.text.is_empty())
        .count();
    assert!(empty_slots > 0);

    let kjv = translation("en-kjv");
    for book in kjv.books {
        for chapter in book.chapters {
            for verse in chapter.verses {
                assert!(
                    !verse.text.is_empty(),
                    "{}:{}:{} is unexpectedly empty",
                    book.id,
                    chapter.number,
                    verse.number
                );
            }
        }
    }
}

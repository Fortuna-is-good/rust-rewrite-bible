use std::error::Error;
use std::fmt;

use crate::model::{Testament, Translation};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CanonicalBook {
    pub id: &'static str,
    pub order: u8,
    pub english_name: &'static str,
    pub chinese_name: &'static str,
    pub testament: Testament,
}

pub const CANONICAL_BOOKS: &[CanonicalBook] = &[
    CanonicalBook {
        id: "GEN",
        order: 1,
        english_name: "Genesis",
        chinese_name: "创世记",
        testament: Testament::Old,
    },
    CanonicalBook {
        id: "EXO",
        order: 2,
        english_name: "Exodus",
        chinese_name: "出埃及记",
        testament: Testament::Old,
    },
    CanonicalBook {
        id: "LEV",
        order: 3,
        english_name: "Leviticus",
        chinese_name: "利未记",
        testament: Testament::Old,
    },
    CanonicalBook {
        id: "NUM",
        order: 4,
        english_name: "Numbers",
        chinese_name: "民数记",
        testament: Testament::Old,
    },
    CanonicalBook {
        id: "DEU",
        order: 5,
        english_name: "Deuteronomy",
        chinese_name: "申命记",
        testament: Testament::Old,
    },
    CanonicalBook {
        id: "JOS",
        order: 6,
        english_name: "Joshua",
        chinese_name: "约书亚记",
        testament: Testament::Old,
    },
    CanonicalBook {
        id: "JDG",
        order: 7,
        english_name: "Judges",
        chinese_name: "士师记",
        testament: Testament::Old,
    },
    CanonicalBook {
        id: "RUT",
        order: 8,
        english_name: "Ruth",
        chinese_name: "路得记",
        testament: Testament::Old,
    },
    CanonicalBook {
        id: "1SA",
        order: 9,
        english_name: "1 Samuel",
        chinese_name: "撒母耳记上",
        testament: Testament::Old,
    },
    CanonicalBook {
        id: "2SA",
        order: 10,
        english_name: "2 Samuel",
        chinese_name: "撒母耳记下",
        testament: Testament::Old,
    },
    CanonicalBook {
        id: "1KI",
        order: 11,
        english_name: "1 Kings",
        chinese_name: "列王纪上",
        testament: Testament::Old,
    },
    CanonicalBook {
        id: "2KI",
        order: 12,
        english_name: "2 Kings",
        chinese_name: "列王纪下",
        testament: Testament::Old,
    },
    CanonicalBook {
        id: "1CH",
        order: 13,
        english_name: "1 Chronicles",
        chinese_name: "历代志上",
        testament: Testament::Old,
    },
    CanonicalBook {
        id: "2CH",
        order: 14,
        english_name: "2 Chronicles",
        chinese_name: "历代志下",
        testament: Testament::Old,
    },
    CanonicalBook {
        id: "EZR",
        order: 15,
        english_name: "Ezra",
        chinese_name: "以斯拉记",
        testament: Testament::Old,
    },
    CanonicalBook {
        id: "NEH",
        order: 16,
        english_name: "Nehemiah",
        chinese_name: "尼希米记",
        testament: Testament::Old,
    },
    CanonicalBook {
        id: "EST",
        order: 17,
        english_name: "Esther",
        chinese_name: "以斯帖记",
        testament: Testament::Old,
    },
    CanonicalBook {
        id: "JOB",
        order: 18,
        english_name: "Job",
        chinese_name: "约伯记",
        testament: Testament::Old,
    },
    CanonicalBook {
        id: "PSA",
        order: 19,
        english_name: "Psalms",
        chinese_name: "诗篇",
        testament: Testament::Old,
    },
    CanonicalBook {
        id: "PRO",
        order: 20,
        english_name: "Proverbs",
        chinese_name: "箴言",
        testament: Testament::Old,
    },
    CanonicalBook {
        id: "ECC",
        order: 21,
        english_name: "Ecclesiastes",
        chinese_name: "传道书",
        testament: Testament::Old,
    },
    CanonicalBook {
        id: "SNG",
        order: 22,
        english_name: "Song of Solomon",
        chinese_name: "雅歌",
        testament: Testament::Old,
    },
    CanonicalBook {
        id: "ISA",
        order: 23,
        english_name: "Isaiah",
        chinese_name: "以赛亚书",
        testament: Testament::Old,
    },
    CanonicalBook {
        id: "JER",
        order: 24,
        english_name: "Jeremiah",
        chinese_name: "耶利米书",
        testament: Testament::Old,
    },
    CanonicalBook {
        id: "LAM",
        order: 25,
        english_name: "Lamentations",
        chinese_name: "耶利米哀歌",
        testament: Testament::Old,
    },
    CanonicalBook {
        id: "EZK",
        order: 26,
        english_name: "Ezekiel",
        chinese_name: "以西结书",
        testament: Testament::Old,
    },
    CanonicalBook {
        id: "DAN",
        order: 27,
        english_name: "Daniel",
        chinese_name: "但以理书",
        testament: Testament::Old,
    },
    CanonicalBook {
        id: "HOS",
        order: 28,
        english_name: "Hosea",
        chinese_name: "何西阿书",
        testament: Testament::Old,
    },
    CanonicalBook {
        id: "JOL",
        order: 29,
        english_name: "Joel",
        chinese_name: "约珥书",
        testament: Testament::Old,
    },
    CanonicalBook {
        id: "AMO",
        order: 30,
        english_name: "Amos",
        chinese_name: "阿摩司书",
        testament: Testament::Old,
    },
    CanonicalBook {
        id: "OBA",
        order: 31,
        english_name: "Obadiah",
        chinese_name: "俄巴底亚书",
        testament: Testament::Old,
    },
    CanonicalBook {
        id: "JON",
        order: 32,
        english_name: "Jonah",
        chinese_name: "约拿书",
        testament: Testament::Old,
    },
    CanonicalBook {
        id: "MIC",
        order: 33,
        english_name: "Micah",
        chinese_name: "弥迦书",
        testament: Testament::Old,
    },
    CanonicalBook {
        id: "NAM",
        order: 34,
        english_name: "Nahum",
        chinese_name: "那鸿书",
        testament: Testament::Old,
    },
    CanonicalBook {
        id: "HAB",
        order: 35,
        english_name: "Habakkuk",
        chinese_name: "哈巴谷书",
        testament: Testament::Old,
    },
    CanonicalBook {
        id: "ZEP",
        order: 36,
        english_name: "Zephaniah",
        chinese_name: "西番雅书",
        testament: Testament::Old,
    },
    CanonicalBook {
        id: "HAG",
        order: 37,
        english_name: "Haggai",
        chinese_name: "哈该书",
        testament: Testament::Old,
    },
    CanonicalBook {
        id: "ZEC",
        order: 38,
        english_name: "Zechariah",
        chinese_name: "撒迦利亚书",
        testament: Testament::Old,
    },
    CanonicalBook {
        id: "MAL",
        order: 39,
        english_name: "Malachi",
        chinese_name: "玛拉基书",
        testament: Testament::Old,
    },
    CanonicalBook {
        id: "MAT",
        order: 40,
        english_name: "Matthew",
        chinese_name: "马太福音",
        testament: Testament::New,
    },
    CanonicalBook {
        id: "MRK",
        order: 41,
        english_name: "Mark",
        chinese_name: "马可福音",
        testament: Testament::New,
    },
    CanonicalBook {
        id: "LUK",
        order: 42,
        english_name: "Luke",
        chinese_name: "路加福音",
        testament: Testament::New,
    },
    CanonicalBook {
        id: "JHN",
        order: 43,
        english_name: "John",
        chinese_name: "约翰福音",
        testament: Testament::New,
    },
    CanonicalBook {
        id: "ACT",
        order: 44,
        english_name: "Acts",
        chinese_name: "使徒行传",
        testament: Testament::New,
    },
    CanonicalBook {
        id: "ROM",
        order: 45,
        english_name: "Romans",
        chinese_name: "罗马书",
        testament: Testament::New,
    },
    CanonicalBook {
        id: "1CO",
        order: 46,
        english_name: "1 Corinthians",
        chinese_name: "哥林多前书",
        testament: Testament::New,
    },
    CanonicalBook {
        id: "2CO",
        order: 47,
        english_name: "2 Corinthians",
        chinese_name: "哥林多后书",
        testament: Testament::New,
    },
    CanonicalBook {
        id: "GAL",
        order: 48,
        english_name: "Galatians",
        chinese_name: "加拉太书",
        testament: Testament::New,
    },
    CanonicalBook {
        id: "EPH",
        order: 49,
        english_name: "Ephesians",
        chinese_name: "以弗所书",
        testament: Testament::New,
    },
    CanonicalBook {
        id: "PHP",
        order: 50,
        english_name: "Philippians",
        chinese_name: "腓立比书",
        testament: Testament::New,
    },
    CanonicalBook {
        id: "COL",
        order: 51,
        english_name: "Colossians",
        chinese_name: "歌罗西书",
        testament: Testament::New,
    },
    CanonicalBook {
        id: "1TH",
        order: 52,
        english_name: "1 Thessalonians",
        chinese_name: "帖撒罗尼迦前书",
        testament: Testament::New,
    },
    CanonicalBook {
        id: "2TH",
        order: 53,
        english_name: "2 Thessalonians",
        chinese_name: "帖撒罗尼迦后书",
        testament: Testament::New,
    },
    CanonicalBook {
        id: "1TI",
        order: 54,
        english_name: "1 Timothy",
        chinese_name: "提摩太前书",
        testament: Testament::New,
    },
    CanonicalBook {
        id: "2TI",
        order: 55,
        english_name: "2 Timothy",
        chinese_name: "提摩太后书",
        testament: Testament::New,
    },
    CanonicalBook {
        id: "TIT",
        order: 56,
        english_name: "Titus",
        chinese_name: "提多书",
        testament: Testament::New,
    },
    CanonicalBook {
        id: "PHM",
        order: 57,
        english_name: "Philemon",
        chinese_name: "腓利门书",
        testament: Testament::New,
    },
    CanonicalBook {
        id: "HEB",
        order: 58,
        english_name: "Hebrews",
        chinese_name: "希伯来书",
        testament: Testament::New,
    },
    CanonicalBook {
        id: "JAS",
        order: 59,
        english_name: "James",
        chinese_name: "雅各书",
        testament: Testament::New,
    },
    CanonicalBook {
        id: "1PE",
        order: 60,
        english_name: "1 Peter",
        chinese_name: "彼得前书",
        testament: Testament::New,
    },
    CanonicalBook {
        id: "2PE",
        order: 61,
        english_name: "2 Peter",
        chinese_name: "彼得后书",
        testament: Testament::New,
    },
    CanonicalBook {
        id: "1JN",
        order: 62,
        english_name: "1 John",
        chinese_name: "约翰一书",
        testament: Testament::New,
    },
    CanonicalBook {
        id: "2JN",
        order: 63,
        english_name: "2 John",
        chinese_name: "约翰二书",
        testament: Testament::New,
    },
    CanonicalBook {
        id: "3JN",
        order: 64,
        english_name: "3 John",
        chinese_name: "约翰三书",
        testament: Testament::New,
    },
    CanonicalBook {
        id: "JUD",
        order: 65,
        english_name: "Jude",
        chinese_name: "犹大书",
        testament: Testament::New,
    },
    CanonicalBook {
        id: "REV",
        order: 66,
        english_name: "Revelation",
        chinese_name: "启示录",
        testament: Testament::New,
    },
];

struct BookAlias {
    book_id: &'static str,
    alias: &'static str,
}

const BOOK_ALIASES: &[BookAlias] = &[
    BookAlias {
        book_id: "GEN",
        alias: "Genesis",
    },
    BookAlias {
        book_id: "GEN",
        alias: "Gen",
    },
    BookAlias {
        book_id: "GEN",
        alias: "Ge",
    },
    BookAlias {
        book_id: "GEN",
        alias: "Gn",
    },
    BookAlias {
        book_id: "GEN",
        alias: "创世记",
    },
    BookAlias {
        book_id: "GEN",
        alias: "創世記",
    },
    BookAlias {
        book_id: "GEN",
        alias: "创世纪",
    },
    BookAlias {
        book_id: "GEN",
        alias: "創世紀",
    },
    BookAlias {
        book_id: "GEN",
        alias: "创",
    },
    BookAlias {
        book_id: "GEN",
        alias: "創",
    },
    BookAlias {
        book_id: "EXO",
        alias: "Exodus",
    },
    BookAlias {
        book_id: "EXO",
        alias: "Exod",
    },
    BookAlias {
        book_id: "EXO",
        alias: "Exo",
    },
    BookAlias {
        book_id: "EXO",
        alias: "Ex",
    },
    BookAlias {
        book_id: "EXO",
        alias: "出埃及记",
    },
    BookAlias {
        book_id: "EXO",
        alias: "出埃及記",
    },
    BookAlias {
        book_id: "EXO",
        alias: "出",
    },
    BookAlias {
        book_id: "LEV",
        alias: "Leviticus",
    },
    BookAlias {
        book_id: "LEV",
        alias: "Lev",
    },
    BookAlias {
        book_id: "LEV",
        alias: "Le",
    },
    BookAlias {
        book_id: "LEV",
        alias: "Lv",
    },
    BookAlias {
        book_id: "LEV",
        alias: "利未记",
    },
    BookAlias {
        book_id: "LEV",
        alias: "利未記",
    },
    BookAlias {
        book_id: "LEV",
        alias: "利",
    },
    BookAlias {
        book_id: "NUM",
        alias: "Numbers",
    },
    BookAlias {
        book_id: "NUM",
        alias: "Num",
    },
    BookAlias {
        book_id: "NUM",
        alias: "Nu",
    },
    BookAlias {
        book_id: "NUM",
        alias: "Nm",
    },
    BookAlias {
        book_id: "NUM",
        alias: "Nb",
    },
    BookAlias {
        book_id: "NUM",
        alias: "民数记",
    },
    BookAlias {
        book_id: "NUM",
        alias: "民數記",
    },
    BookAlias {
        book_id: "NUM",
        alias: "民",
    },
    BookAlias {
        book_id: "DEU",
        alias: "Deuteronomy",
    },
    BookAlias {
        book_id: "DEU",
        alias: "Deut",
    },
    BookAlias {
        book_id: "DEU",
        alias: "De",
    },
    BookAlias {
        book_id: "DEU",
        alias: "Dt",
    },
    BookAlias {
        book_id: "DEU",
        alias: "申命记",
    },
    BookAlias {
        book_id: "DEU",
        alias: "申命記",
    },
    BookAlias {
        book_id: "DEU",
        alias: "申",
    },
    BookAlias {
        book_id: "JOS",
        alias: "Joshua",
    },
    BookAlias {
        book_id: "JOS",
        alias: "Josh",
    },
    BookAlias {
        book_id: "JOS",
        alias: "Jos",
    },
    BookAlias {
        book_id: "JOS",
        alias: "约书亚记",
    },
    BookAlias {
        book_id: "JOS",
        alias: "約書亞記",
    },
    BookAlias {
        book_id: "JOS",
        alias: "书",
    },
    BookAlias {
        book_id: "JOS",
        alias: "書",
    },
    BookAlias {
        book_id: "JDG",
        alias: "Judges",
    },
    BookAlias {
        book_id: "JDG",
        alias: "Judg",
    },
    BookAlias {
        book_id: "JDG",
        alias: "Jdg",
    },
    BookAlias {
        book_id: "JDG",
        alias: "Jg",
    },
    BookAlias {
        book_id: "JDG",
        alias: "士师记",
    },
    BookAlias {
        book_id: "JDG",
        alias: "士師記",
    },
    BookAlias {
        book_id: "JDG",
        alias: "士",
    },
    BookAlias {
        book_id: "RUT",
        alias: "Ruth",
    },
    BookAlias {
        book_id: "RUT",
        alias: "Rth",
    },
    BookAlias {
        book_id: "RUT",
        alias: "Ru",
    },
    BookAlias {
        book_id: "RUT",
        alias: "路得记",
    },
    BookAlias {
        book_id: "RUT",
        alias: "路得記",
    },
    BookAlias {
        book_id: "RUT",
        alias: "得",
    },
    BookAlias {
        book_id: "1SA",
        alias: "1 Samuel",
    },
    BookAlias {
        book_id: "1SA",
        alias: "1 Sam",
    },
    BookAlias {
        book_id: "1SA",
        alias: "1 Sa",
    },
    BookAlias {
        book_id: "1SA",
        alias: "First Samuel",
    },
    BookAlias {
        book_id: "1SA",
        alias: "I Samuel",
    },
    BookAlias {
        book_id: "1SA",
        alias: "撒母耳记上",
    },
    BookAlias {
        book_id: "1SA",
        alias: "撒母耳記上",
    },
    BookAlias {
        book_id: "1SA",
        alias: "撒上",
    },
    BookAlias {
        book_id: "2SA",
        alias: "2 Samuel",
    },
    BookAlias {
        book_id: "2SA",
        alias: "2 Sam",
    },
    BookAlias {
        book_id: "2SA",
        alias: "2 Sa",
    },
    BookAlias {
        book_id: "2SA",
        alias: "Second Samuel",
    },
    BookAlias {
        book_id: "2SA",
        alias: "II Samuel",
    },
    BookAlias {
        book_id: "2SA",
        alias: "撒母耳记下",
    },
    BookAlias {
        book_id: "2SA",
        alias: "撒母耳記下",
    },
    BookAlias {
        book_id: "2SA",
        alias: "撒下",
    },
    BookAlias {
        book_id: "1KI",
        alias: "1 Kings",
    },
    BookAlias {
        book_id: "1KI",
        alias: "1 Kgs",
    },
    BookAlias {
        book_id: "1KI",
        alias: "1 Ki",
    },
    BookAlias {
        book_id: "1KI",
        alias: "First Kings",
    },
    BookAlias {
        book_id: "1KI",
        alias: "I Kings",
    },
    BookAlias {
        book_id: "1KI",
        alias: "列王纪上",
    },
    BookAlias {
        book_id: "1KI",
        alias: "列王紀上",
    },
    BookAlias {
        book_id: "1KI",
        alias: "王上",
    },
    BookAlias {
        book_id: "2KI",
        alias: "2 Kings",
    },
    BookAlias {
        book_id: "2KI",
        alias: "2 Kgs",
    },
    BookAlias {
        book_id: "2KI",
        alias: "2 Ki",
    },
    BookAlias {
        book_id: "2KI",
        alias: "Second Kings",
    },
    BookAlias {
        book_id: "2KI",
        alias: "II Kings",
    },
    BookAlias {
        book_id: "2KI",
        alias: "列王纪下",
    },
    BookAlias {
        book_id: "2KI",
        alias: "列王紀下",
    },
    BookAlias {
        book_id: "2KI",
        alias: "王下",
    },
    BookAlias {
        book_id: "1CH",
        alias: "1 Chronicles",
    },
    BookAlias {
        book_id: "1CH",
        alias: "1 Chron",
    },
    BookAlias {
        book_id: "1CH",
        alias: "1 Chr",
    },
    BookAlias {
        book_id: "1CH",
        alias: "1 Ch",
    },
    BookAlias {
        book_id: "1CH",
        alias: "First Chronicles",
    },
    BookAlias {
        book_id: "1CH",
        alias: "I Chronicles",
    },
    BookAlias {
        book_id: "1CH",
        alias: "历代志上",
    },
    BookAlias {
        book_id: "1CH",
        alias: "歷代志上",
    },
    BookAlias {
        book_id: "1CH",
        alias: "代上",
    },
    BookAlias {
        book_id: "2CH",
        alias: "2 Chronicles",
    },
    BookAlias {
        book_id: "2CH",
        alias: "2 Chron",
    },
    BookAlias {
        book_id: "2CH",
        alias: "2 Chr",
    },
    BookAlias {
        book_id: "2CH",
        alias: "2 Ch",
    },
    BookAlias {
        book_id: "2CH",
        alias: "Second Chronicles",
    },
    BookAlias {
        book_id: "2CH",
        alias: "II Chronicles",
    },
    BookAlias {
        book_id: "2CH",
        alias: "历代志下",
    },
    BookAlias {
        book_id: "2CH",
        alias: "歷代志下",
    },
    BookAlias {
        book_id: "2CH",
        alias: "代下",
    },
    BookAlias {
        book_id: "EZR",
        alias: "Ezra",
    },
    BookAlias {
        book_id: "EZR",
        alias: "Ezr",
    },
    BookAlias {
        book_id: "EZR",
        alias: "以斯拉记",
    },
    BookAlias {
        book_id: "EZR",
        alias: "以斯拉記",
    },
    BookAlias {
        book_id: "EZR",
        alias: "拉",
    },
    BookAlias {
        book_id: "NEH",
        alias: "Nehemiah",
    },
    BookAlias {
        book_id: "NEH",
        alias: "Neh",
    },
    BookAlias {
        book_id: "NEH",
        alias: "尼希米记",
    },
    BookAlias {
        book_id: "NEH",
        alias: "尼希米記",
    },
    BookAlias {
        book_id: "NEH",
        alias: "尼",
    },
    BookAlias {
        book_id: "EST",
        alias: "Esther",
    },
    BookAlias {
        book_id: "EST",
        alias: "Est",
    },
    BookAlias {
        book_id: "EST",
        alias: "Es",
    },
    BookAlias {
        book_id: "EST",
        alias: "以斯帖记",
    },
    BookAlias {
        book_id: "EST",
        alias: "以斯帖記",
    },
    BookAlias {
        book_id: "EST",
        alias: "斯",
    },
    BookAlias {
        book_id: "JOB",
        alias: "Job",
    },
    BookAlias {
        book_id: "JOB",
        alias: "Jb",
    },
    BookAlias {
        book_id: "JOB",
        alias: "约伯记",
    },
    BookAlias {
        book_id: "JOB",
        alias: "約伯記",
    },
    BookAlias {
        book_id: "JOB",
        alias: "伯",
    },
    BookAlias {
        book_id: "PSA",
        alias: "Psalms",
    },
    BookAlias {
        book_id: "PSA",
        alias: "Psalm",
    },
    BookAlias {
        book_id: "PSA",
        alias: "Ps",
    },
    BookAlias {
        book_id: "PSA",
        alias: "Psa",
    },
    BookAlias {
        book_id: "PSA",
        alias: "Psm",
    },
    BookAlias {
        book_id: "PSA",
        alias: "诗篇",
    },
    BookAlias {
        book_id: "PSA",
        alias: "詩篇",
    },
    BookAlias {
        book_id: "PSA",
        alias: "诗",
    },
    BookAlias {
        book_id: "PSA",
        alias: "詩",
    },
    BookAlias {
        book_id: "PRO",
        alias: "Proverbs",
    },
    BookAlias {
        book_id: "PRO",
        alias: "Prov",
    },
    BookAlias {
        book_id: "PRO",
        alias: "Pro",
    },
    BookAlias {
        book_id: "PRO",
        alias: "Pr",
    },
    BookAlias {
        book_id: "PRO",
        alias: "箴言",
    },
    BookAlias {
        book_id: "PRO",
        alias: "箴",
    },
    BookAlias {
        book_id: "ECC",
        alias: "Ecclesiastes",
    },
    BookAlias {
        book_id: "ECC",
        alias: "Eccles",
    },
    BookAlias {
        book_id: "ECC",
        alias: "Eccl",
    },
    BookAlias {
        book_id: "ECC",
        alias: "Ecc",
    },
    BookAlias {
        book_id: "ECC",
        alias: "Ec",
    },
    BookAlias {
        book_id: "ECC",
        alias: "Qoheleth",
    },
    BookAlias {
        book_id: "ECC",
        alias: "传道书",
    },
    BookAlias {
        book_id: "ECC",
        alias: "傳道書",
    },
    BookAlias {
        book_id: "ECC",
        alias: "传",
    },
    BookAlias {
        book_id: "ECC",
        alias: "傳",
    },
    BookAlias {
        book_id: "SNG",
        alias: "Song of Solomon",
    },
    BookAlias {
        book_id: "SNG",
        alias: "Song of Songs",
    },
    BookAlias {
        book_id: "SNG",
        alias: "Song",
    },
    BookAlias {
        book_id: "SNG",
        alias: "Sng",
    },
    BookAlias {
        book_id: "SNG",
        alias: "Sol",
    },
    BookAlias {
        book_id: "SNG",
        alias: "SOS",
    },
    BookAlias {
        book_id: "SNG",
        alias: "Canticles",
    },
    BookAlias {
        book_id: "SNG",
        alias: "Cant",
    },
    BookAlias {
        book_id: "SNG",
        alias: "雅歌",
    },
    BookAlias {
        book_id: "SNG",
        alias: "歌",
    },
    BookAlias {
        book_id: "ISA",
        alias: "Isaiah",
    },
    BookAlias {
        book_id: "ISA",
        alias: "Isa",
    },
    BookAlias {
        book_id: "ISA",
        alias: "Is",
    },
    BookAlias {
        book_id: "ISA",
        alias: "以赛亚书",
    },
    BookAlias {
        book_id: "ISA",
        alias: "以賽亞書",
    },
    BookAlias {
        book_id: "ISA",
        alias: "赛",
    },
    BookAlias {
        book_id: "ISA",
        alias: "賽",
    },
    BookAlias {
        book_id: "JER",
        alias: "Jeremiah",
    },
    BookAlias {
        book_id: "JER",
        alias: "Jer",
    },
    BookAlias {
        book_id: "JER",
        alias: "Je",
    },
    BookAlias {
        book_id: "JER",
        alias: "Jr",
    },
    BookAlias {
        book_id: "JER",
        alias: "耶利米书",
    },
    BookAlias {
        book_id: "JER",
        alias: "耶利米書",
    },
    BookAlias {
        book_id: "JER",
        alias: "耶",
    },
    BookAlias {
        book_id: "LAM",
        alias: "Lamentations",
    },
    BookAlias {
        book_id: "LAM",
        alias: "Lam",
    },
    BookAlias {
        book_id: "LAM",
        alias: "La",
    },
    BookAlias {
        book_id: "LAM",
        alias: "耶利米哀歌",
    },
    BookAlias {
        book_id: "LAM",
        alias: "哀",
    },
    BookAlias {
        book_id: "EZK",
        alias: "Ezekiel",
    },
    BookAlias {
        book_id: "EZK",
        alias: "Ezek",
    },
    BookAlias {
        book_id: "EZK",
        alias: "Eze",
    },
    BookAlias {
        book_id: "EZK",
        alias: "Ezk",
    },
    BookAlias {
        book_id: "EZK",
        alias: "以西结书",
    },
    BookAlias {
        book_id: "EZK",
        alias: "以西結書",
    },
    BookAlias {
        book_id: "EZK",
        alias: "结",
    },
    BookAlias {
        book_id: "EZK",
        alias: "結",
    },
    BookAlias {
        book_id: "DAN",
        alias: "Daniel",
    },
    BookAlias {
        book_id: "DAN",
        alias: "Dan",
    },
    BookAlias {
        book_id: "DAN",
        alias: "Da",
    },
    BookAlias {
        book_id: "DAN",
        alias: "Dn",
    },
    BookAlias {
        book_id: "DAN",
        alias: "但以理书",
    },
    BookAlias {
        book_id: "DAN",
        alias: "但以理書",
    },
    BookAlias {
        book_id: "DAN",
        alias: "但",
    },
    BookAlias {
        book_id: "HOS",
        alias: "Hosea",
    },
    BookAlias {
        book_id: "HOS",
        alias: "Hos",
    },
    BookAlias {
        book_id: "HOS",
        alias: "Ho",
    },
    BookAlias {
        book_id: "HOS",
        alias: "何西阿书",
    },
    BookAlias {
        book_id: "HOS",
        alias: "何西阿書",
    },
    BookAlias {
        book_id: "HOS",
        alias: "何",
    },
    BookAlias {
        book_id: "JOL",
        alias: "Joel",
    },
    BookAlias {
        book_id: "JOL",
        alias: "Joe",
    },
    BookAlias {
        book_id: "JOL",
        alias: "Jol",
    },
    BookAlias {
        book_id: "JOL",
        alias: "Jl",
    },
    BookAlias {
        book_id: "JOL",
        alias: "约珥书",
    },
    BookAlias {
        book_id: "JOL",
        alias: "約珥書",
    },
    BookAlias {
        book_id: "JOL",
        alias: "珥",
    },
    BookAlias {
        book_id: "AMO",
        alias: "Amos",
    },
    BookAlias {
        book_id: "AMO",
        alias: "Amo",
    },
    BookAlias {
        book_id: "AMO",
        alias: "Am",
    },
    BookAlias {
        book_id: "AMO",
        alias: "阿摩司书",
    },
    BookAlias {
        book_id: "AMO",
        alias: "阿摩司書",
    },
    BookAlias {
        book_id: "AMO",
        alias: "摩",
    },
    BookAlias {
        book_id: "OBA",
        alias: "Obadiah",
    },
    BookAlias {
        book_id: "OBA",
        alias: "Obad",
    },
    BookAlias {
        book_id: "OBA",
        alias: "Oba",
    },
    BookAlias {
        book_id: "OBA",
        alias: "Ob",
    },
    BookAlias {
        book_id: "OBA",
        alias: "俄巴底亚书",
    },
    BookAlias {
        book_id: "OBA",
        alias: "俄巴底亞書",
    },
    BookAlias {
        book_id: "OBA",
        alias: "俄",
    },
    BookAlias {
        book_id: "JON",
        alias: "Jonah",
    },
    BookAlias {
        book_id: "JON",
        alias: "Jon",
    },
    BookAlias {
        book_id: "JON",
        alias: "Jnh",
    },
    BookAlias {
        book_id: "JON",
        alias: "约拿书",
    },
    BookAlias {
        book_id: "JON",
        alias: "約拿書",
    },
    BookAlias {
        book_id: "JON",
        alias: "拿",
    },
    BookAlias {
        book_id: "MIC",
        alias: "Micah",
    },
    BookAlias {
        book_id: "MIC",
        alias: "Mic",
    },
    BookAlias {
        book_id: "MIC",
        alias: "Mi",
    },
    BookAlias {
        book_id: "MIC",
        alias: "弥迦书",
    },
    BookAlias {
        book_id: "MIC",
        alias: "彌迦書",
    },
    BookAlias {
        book_id: "MIC",
        alias: "弥",
    },
    BookAlias {
        book_id: "MIC",
        alias: "彌",
    },
    BookAlias {
        book_id: "NAM",
        alias: "Nahum",
    },
    BookAlias {
        book_id: "NAM",
        alias: "Nah",
    },
    BookAlias {
        book_id: "NAM",
        alias: "Nam",
    },
    BookAlias {
        book_id: "NAM",
        alias: "Na",
    },
    BookAlias {
        book_id: "NAM",
        alias: "那鸿书",
    },
    BookAlias {
        book_id: "NAM",
        alias: "那鴻書",
    },
    BookAlias {
        book_id: "NAM",
        alias: "鸿",
    },
    BookAlias {
        book_id: "NAM",
        alias: "鴻",
    },
    BookAlias {
        book_id: "HAB",
        alias: "Habakkuk",
    },
    BookAlias {
        book_id: "HAB",
        alias: "Hab",
    },
    BookAlias {
        book_id: "HAB",
        alias: "Hb",
    },
    BookAlias {
        book_id: "HAB",
        alias: "哈巴谷书",
    },
    BookAlias {
        book_id: "HAB",
        alias: "哈巴谷書",
    },
    BookAlias {
        book_id: "HAB",
        alias: "哈",
    },
    BookAlias {
        book_id: "ZEP",
        alias: "Zephaniah",
    },
    BookAlias {
        book_id: "ZEP",
        alias: "Zeph",
    },
    BookAlias {
        book_id: "ZEP",
        alias: "Zep",
    },
    BookAlias {
        book_id: "ZEP",
        alias: "Zp",
    },
    BookAlias {
        book_id: "ZEP",
        alias: "西番雅书",
    },
    BookAlias {
        book_id: "ZEP",
        alias: "西番雅書",
    },
    BookAlias {
        book_id: "ZEP",
        alias: "番",
    },
    BookAlias {
        book_id: "HAG",
        alias: "Haggai",
    },
    BookAlias {
        book_id: "HAG",
        alias: "Hag",
    },
    BookAlias {
        book_id: "HAG",
        alias: "Hg",
    },
    BookAlias {
        book_id: "HAG",
        alias: "哈该书",
    },
    BookAlias {
        book_id: "HAG",
        alias: "哈該書",
    },
    BookAlias {
        book_id: "HAG",
        alias: "该",
    },
    BookAlias {
        book_id: "HAG",
        alias: "該",
    },
    BookAlias {
        book_id: "ZEC",
        alias: "Zechariah",
    },
    BookAlias {
        book_id: "ZEC",
        alias: "Zech",
    },
    BookAlias {
        book_id: "ZEC",
        alias: "Zec",
    },
    BookAlias {
        book_id: "ZEC",
        alias: "Zc",
    },
    BookAlias {
        book_id: "ZEC",
        alias: "撒迦利亚书",
    },
    BookAlias {
        book_id: "ZEC",
        alias: "撒迦利亞書",
    },
    BookAlias {
        book_id: "ZEC",
        alias: "亚",
    },
    BookAlias {
        book_id: "ZEC",
        alias: "亞",
    },
    BookAlias {
        book_id: "MAL",
        alias: "Malachi",
    },
    BookAlias {
        book_id: "MAL",
        alias: "Mal",
    },
    BookAlias {
        book_id: "MAL",
        alias: "Ml",
    },
    BookAlias {
        book_id: "MAL",
        alias: "玛拉基书",
    },
    BookAlias {
        book_id: "MAL",
        alias: "瑪拉基書",
    },
    BookAlias {
        book_id: "MAL",
        alias: "玛",
    },
    BookAlias {
        book_id: "MAL",
        alias: "瑪",
    },
    BookAlias {
        book_id: "MAT",
        alias: "Matthew",
    },
    BookAlias {
        book_id: "MAT",
        alias: "Matt",
    },
    BookAlias {
        book_id: "MAT",
        alias: "Mat",
    },
    BookAlias {
        book_id: "MAT",
        alias: "Mt",
    },
    BookAlias {
        book_id: "MAT",
        alias: "马太福音",
    },
    BookAlias {
        book_id: "MAT",
        alias: "馬太福音",
    },
    BookAlias {
        book_id: "MAT",
        alias: "马太",
    },
    BookAlias {
        book_id: "MAT",
        alias: "馬太",
    },
    BookAlias {
        book_id: "MAT",
        alias: "太",
    },
    BookAlias {
        book_id: "MRK",
        alias: "Mark",
    },
    BookAlias {
        book_id: "MRK",
        alias: "Mrk",
    },
    BookAlias {
        book_id: "MRK",
        alias: "Mar",
    },
    BookAlias {
        book_id: "MRK",
        alias: "Mk",
    },
    BookAlias {
        book_id: "MRK",
        alias: "马可福音",
    },
    BookAlias {
        book_id: "MRK",
        alias: "馬可福音",
    },
    BookAlias {
        book_id: "MRK",
        alias: "马可",
    },
    BookAlias {
        book_id: "MRK",
        alias: "馬可",
    },
    BookAlias {
        book_id: "MRK",
        alias: "可",
    },
    BookAlias {
        book_id: "LUK",
        alias: "Luke",
    },
    BookAlias {
        book_id: "LUK",
        alias: "Luk",
    },
    BookAlias {
        book_id: "LUK",
        alias: "Lk",
    },
    BookAlias {
        book_id: "LUK",
        alias: "路加福音",
    },
    BookAlias {
        book_id: "LUK",
        alias: "路",
    },
    BookAlias {
        book_id: "JHN",
        alias: "John",
    },
    BookAlias {
        book_id: "JHN",
        alias: "Jhn",
    },
    BookAlias {
        book_id: "JHN",
        alias: "Joh",
    },
    BookAlias {
        book_id: "JHN",
        alias: "Jn",
    },
    BookAlias {
        book_id: "JHN",
        alias: "约翰福音",
    },
    BookAlias {
        book_id: "JHN",
        alias: "約翰福音",
    },
    BookAlias {
        book_id: "JHN",
        alias: "约",
    },
    BookAlias {
        book_id: "JHN",
        alias: "約",
    },
    BookAlias {
        book_id: "ACT",
        alias: "Acts",
    },
    BookAlias {
        book_id: "ACT",
        alias: "Act",
    },
    BookAlias {
        book_id: "ACT",
        alias: "Ac",
    },
    BookAlias {
        book_id: "ACT",
        alias: "使徒行传",
    },
    BookAlias {
        book_id: "ACT",
        alias: "使徒行傳",
    },
    BookAlias {
        book_id: "ACT",
        alias: "徒",
    },
    BookAlias {
        book_id: "ROM",
        alias: "Romans",
    },
    BookAlias {
        book_id: "ROM",
        alias: "Rom",
    },
    BookAlias {
        book_id: "ROM",
        alias: "Ro",
    },
    BookAlias {
        book_id: "ROM",
        alias: "Rm",
    },
    BookAlias {
        book_id: "ROM",
        alias: "罗马书",
    },
    BookAlias {
        book_id: "ROM",
        alias: "羅馬書",
    },
    BookAlias {
        book_id: "ROM",
        alias: "罗",
    },
    BookAlias {
        book_id: "ROM",
        alias: "羅",
    },
    BookAlias {
        book_id: "1CO",
        alias: "1 Corinthians",
    },
    BookAlias {
        book_id: "1CO",
        alias: "1 Cor",
    },
    BookAlias {
        book_id: "1CO",
        alias: "1 Co",
    },
    BookAlias {
        book_id: "1CO",
        alias: "First Corinthians",
    },
    BookAlias {
        book_id: "1CO",
        alias: "I Corinthians",
    },
    BookAlias {
        book_id: "1CO",
        alias: "哥林多前书",
    },
    BookAlias {
        book_id: "1CO",
        alias: "哥林多前書",
    },
    BookAlias {
        book_id: "1CO",
        alias: "林前",
    },
    BookAlias {
        book_id: "2CO",
        alias: "2 Corinthians",
    },
    BookAlias {
        book_id: "2CO",
        alias: "2 Cor",
    },
    BookAlias {
        book_id: "2CO",
        alias: "2 Co",
    },
    BookAlias {
        book_id: "2CO",
        alias: "Second Corinthians",
    },
    BookAlias {
        book_id: "2CO",
        alias: "II Corinthians",
    },
    BookAlias {
        book_id: "2CO",
        alias: "哥林多后书",
    },
    BookAlias {
        book_id: "2CO",
        alias: "哥林多後書",
    },
    BookAlias {
        book_id: "2CO",
        alias: "林后",
    },
    BookAlias {
        book_id: "2CO",
        alias: "林後",
    },
    BookAlias {
        book_id: "GAL",
        alias: "Galatians",
    },
    BookAlias {
        book_id: "GAL",
        alias: "Gal",
    },
    BookAlias {
        book_id: "GAL",
        alias: "Ga",
    },
    BookAlias {
        book_id: "GAL",
        alias: "加拉太书",
    },
    BookAlias {
        book_id: "GAL",
        alias: "加拉太書",
    },
    BookAlias {
        book_id: "GAL",
        alias: "加",
    },
    BookAlias {
        book_id: "EPH",
        alias: "Ephesians",
    },
    BookAlias {
        book_id: "EPH",
        alias: "Eph",
    },
    BookAlias {
        book_id: "EPH",
        alias: "Ep",
    },
    BookAlias {
        book_id: "EPH",
        alias: "以弗所书",
    },
    BookAlias {
        book_id: "EPH",
        alias: "以弗所書",
    },
    BookAlias {
        book_id: "EPH",
        alias: "弗",
    },
    BookAlias {
        book_id: "PHP",
        alias: "Philippians",
    },
    BookAlias {
        book_id: "PHP",
        alias: "Phil",
    },
    BookAlias {
        book_id: "PHP",
        alias: "Php",
    },
    BookAlias {
        book_id: "PHP",
        alias: "Pp",
    },
    BookAlias {
        book_id: "PHP",
        alias: "腓立比书",
    },
    BookAlias {
        book_id: "PHP",
        alias: "腓立比書",
    },
    BookAlias {
        book_id: "PHP",
        alias: "腓",
    },
    BookAlias {
        book_id: "COL",
        alias: "Colossians",
    },
    BookAlias {
        book_id: "COL",
        alias: "Col",
    },
    BookAlias {
        book_id: "COL",
        alias: "歌罗西书",
    },
    BookAlias {
        book_id: "COL",
        alias: "歌羅西書",
    },
    BookAlias {
        book_id: "COL",
        alias: "西",
    },
    BookAlias {
        book_id: "1TH",
        alias: "1 Thessalonians",
    },
    BookAlias {
        book_id: "1TH",
        alias: "1 Thess",
    },
    BookAlias {
        book_id: "1TH",
        alias: "1 Thes",
    },
    BookAlias {
        book_id: "1TH",
        alias: "1 Th",
    },
    BookAlias {
        book_id: "1TH",
        alias: "First Thessalonians",
    },
    BookAlias {
        book_id: "1TH",
        alias: "I Thessalonians",
    },
    BookAlias {
        book_id: "1TH",
        alias: "帖撒罗尼迦前书",
    },
    BookAlias {
        book_id: "1TH",
        alias: "帖撒羅尼迦前書",
    },
    BookAlias {
        book_id: "1TH",
        alias: "帖前",
    },
    BookAlias {
        book_id: "2TH",
        alias: "2 Thessalonians",
    },
    BookAlias {
        book_id: "2TH",
        alias: "2 Thess",
    },
    BookAlias {
        book_id: "2TH",
        alias: "2 Thes",
    },
    BookAlias {
        book_id: "2TH",
        alias: "2 Th",
    },
    BookAlias {
        book_id: "2TH",
        alias: "Second Thessalonians",
    },
    BookAlias {
        book_id: "2TH",
        alias: "II Thessalonians",
    },
    BookAlias {
        book_id: "2TH",
        alias: "帖撒罗尼迦后书",
    },
    BookAlias {
        book_id: "2TH",
        alias: "帖撒羅尼迦後書",
    },
    BookAlias {
        book_id: "2TH",
        alias: "帖后",
    },
    BookAlias {
        book_id: "2TH",
        alias: "帖後",
    },
    BookAlias {
        book_id: "1TI",
        alias: "1 Timothy",
    },
    BookAlias {
        book_id: "1TI",
        alias: "1 Tim",
    },
    BookAlias {
        book_id: "1TI",
        alias: "1 Ti",
    },
    BookAlias {
        book_id: "1TI",
        alias: "First Timothy",
    },
    BookAlias {
        book_id: "1TI",
        alias: "I Timothy",
    },
    BookAlias {
        book_id: "1TI",
        alias: "提摩太前书",
    },
    BookAlias {
        book_id: "1TI",
        alias: "提摩太前書",
    },
    BookAlias {
        book_id: "1TI",
        alias: "提前",
    },
    BookAlias {
        book_id: "2TI",
        alias: "2 Timothy",
    },
    BookAlias {
        book_id: "2TI",
        alias: "2 Tim",
    },
    BookAlias {
        book_id: "2TI",
        alias: "2 Ti",
    },
    BookAlias {
        book_id: "2TI",
        alias: "Second Timothy",
    },
    BookAlias {
        book_id: "2TI",
        alias: "II Timothy",
    },
    BookAlias {
        book_id: "2TI",
        alias: "提摩太后书",
    },
    BookAlias {
        book_id: "2TI",
        alias: "提摩太後書",
    },
    BookAlias {
        book_id: "2TI",
        alias: "提后",
    },
    BookAlias {
        book_id: "2TI",
        alias: "提後",
    },
    BookAlias {
        book_id: "TIT",
        alias: "Titus",
    },
    BookAlias {
        book_id: "TIT",
        alias: "Tit",
    },
    BookAlias {
        book_id: "TIT",
        alias: "Ti",
    },
    BookAlias {
        book_id: "TIT",
        alias: "提多书",
    },
    BookAlias {
        book_id: "TIT",
        alias: "提多書",
    },
    BookAlias {
        book_id: "TIT",
        alias: "多",
    },
    BookAlias {
        book_id: "PHM",
        alias: "Philemon",
    },
    BookAlias {
        book_id: "PHM",
        alias: "Phlm",
    },
    BookAlias {
        book_id: "PHM",
        alias: "Phm",
    },
    BookAlias {
        book_id: "PHM",
        alias: "Phile",
    },
    BookAlias {
        book_id: "PHM",
        alias: "腓利门书",
    },
    BookAlias {
        book_id: "PHM",
        alias: "腓利門書",
    },
    BookAlias {
        book_id: "PHM",
        alias: "门",
    },
    BookAlias {
        book_id: "PHM",
        alias: "門",
    },
    BookAlias {
        book_id: "HEB",
        alias: "Hebrews",
    },
    BookAlias {
        book_id: "HEB",
        alias: "Heb",
    },
    BookAlias {
        book_id: "HEB",
        alias: "He",
    },
    BookAlias {
        book_id: "HEB",
        alias: "希伯来书",
    },
    BookAlias {
        book_id: "HEB",
        alias: "希伯來書",
    },
    BookAlias {
        book_id: "HEB",
        alias: "来",
    },
    BookAlias {
        book_id: "HEB",
        alias: "來",
    },
    BookAlias {
        book_id: "JAS",
        alias: "James",
    },
    BookAlias {
        book_id: "JAS",
        alias: "Jas",
    },
    BookAlias {
        book_id: "JAS",
        alias: "Jam",
    },
    BookAlias {
        book_id: "JAS",
        alias: "雅各书",
    },
    BookAlias {
        book_id: "JAS",
        alias: "雅各書",
    },
    BookAlias {
        book_id: "JAS",
        alias: "雅",
    },
    BookAlias {
        book_id: "1PE",
        alias: "1 Peter",
    },
    BookAlias {
        book_id: "1PE",
        alias: "1 Pet",
    },
    BookAlias {
        book_id: "1PE",
        alias: "1 Pe",
    },
    BookAlias {
        book_id: "1PE",
        alias: "First Peter",
    },
    BookAlias {
        book_id: "1PE",
        alias: "I Peter",
    },
    BookAlias {
        book_id: "1PE",
        alias: "彼得前书",
    },
    BookAlias {
        book_id: "1PE",
        alias: "彼得前書",
    },
    BookAlias {
        book_id: "1PE",
        alias: "彼前",
    },
    BookAlias {
        book_id: "2PE",
        alias: "2 Peter",
    },
    BookAlias {
        book_id: "2PE",
        alias: "2 Pet",
    },
    BookAlias {
        book_id: "2PE",
        alias: "2 Pe",
    },
    BookAlias {
        book_id: "2PE",
        alias: "Second Peter",
    },
    BookAlias {
        book_id: "2PE",
        alias: "II Peter",
    },
    BookAlias {
        book_id: "2PE",
        alias: "彼得后书",
    },
    BookAlias {
        book_id: "2PE",
        alias: "彼得後書",
    },
    BookAlias {
        book_id: "2PE",
        alias: "彼后",
    },
    BookAlias {
        book_id: "2PE",
        alias: "彼後",
    },
    BookAlias {
        book_id: "1JN",
        alias: "1 John",
    },
    BookAlias {
        book_id: "1JN",
        alias: "1 Jn",
    },
    BookAlias {
        book_id: "1JN",
        alias: "1 Jo",
    },
    BookAlias {
        book_id: "1JN",
        alias: "First John",
    },
    BookAlias {
        book_id: "1JN",
        alias: "I John",
    },
    BookAlias {
        book_id: "1JN",
        alias: "约翰一书",
    },
    BookAlias {
        book_id: "1JN",
        alias: "約翰一書",
    },
    BookAlias {
        book_id: "1JN",
        alias: "约一",
    },
    BookAlias {
        book_id: "1JN",
        alias: "約一",
    },
    BookAlias {
        book_id: "2JN",
        alias: "2 John",
    },
    BookAlias {
        book_id: "2JN",
        alias: "2 Jn",
    },
    BookAlias {
        book_id: "2JN",
        alias: "2 Jo",
    },
    BookAlias {
        book_id: "2JN",
        alias: "Second John",
    },
    BookAlias {
        book_id: "2JN",
        alias: "II John",
    },
    BookAlias {
        book_id: "2JN",
        alias: "约翰二书",
    },
    BookAlias {
        book_id: "2JN",
        alias: "約翰二書",
    },
    BookAlias {
        book_id: "2JN",
        alias: "约二",
    },
    BookAlias {
        book_id: "2JN",
        alias: "約二",
    },
    BookAlias {
        book_id: "3JN",
        alias: "3 John",
    },
    BookAlias {
        book_id: "3JN",
        alias: "3 Jn",
    },
    BookAlias {
        book_id: "3JN",
        alias: "3 Jo",
    },
    BookAlias {
        book_id: "3JN",
        alias: "Third John",
    },
    BookAlias {
        book_id: "3JN",
        alias: "III John",
    },
    BookAlias {
        book_id: "3JN",
        alias: "约翰三书",
    },
    BookAlias {
        book_id: "3JN",
        alias: "約翰三書",
    },
    BookAlias {
        book_id: "3JN",
        alias: "约三",
    },
    BookAlias {
        book_id: "3JN",
        alias: "約三",
    },
    BookAlias {
        book_id: "JUD",
        alias: "Jude",
    },
    BookAlias {
        book_id: "JUD",
        alias: "Jud",
    },
    BookAlias {
        book_id: "JUD",
        alias: "Jd",
    },
    BookAlias {
        book_id: "JUD",
        alias: "犹大书",
    },
    BookAlias {
        book_id: "JUD",
        alias: "猶大書",
    },
    BookAlias {
        book_id: "JUD",
        alias: "犹",
    },
    BookAlias {
        book_id: "JUD",
        alias: "猶",
    },
    BookAlias {
        book_id: "REV",
        alias: "Revelation",
    },
    BookAlias {
        book_id: "REV",
        alias: "Rev",
    },
    BookAlias {
        book_id: "REV",
        alias: "Apocalypse",
    },
    BookAlias {
        book_id: "REV",
        alias: "Apoc",
    },
    BookAlias {
        book_id: "REV",
        alias: "启示录",
    },
    BookAlias {
        book_id: "REV",
        alias: "啟示錄",
    },
    BookAlias {
        book_id: "REV",
        alias: "启",
    },
    BookAlias {
        book_id: "REV",
        alias: "啟",
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reference {
    pub book: Option<&'static CanonicalBook>,
    pub chapter: Option<u16>,
    pub verse_start: Option<u16>,
    pub verse_end: Option<u16>,
}

impl Reference {
    pub fn book_id(&self) -> Option<&'static str> {
        self.book.map(|book| book.id)
    }

    pub fn is_chapter_only(&self) -> bool {
        self.chapter.is_some() && self.verse_start.is_none()
    }

    /// Returns `true` when the reference pins a verse (a single verse or a range).
    pub fn is_verse_spec(&self) -> bool {
        self.verse_start.is_some()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReferenceError {
    Empty,
    UnknownBook(String),
    MissingChapter,
    InvalidNumber(String),
    InvalidVerse(String),
    InvalidRange(u16, u16),
    MissingBook,
}

impl fmt::Display for ReferenceError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => formatter.write_str("reference is empty"),
            Self::UnknownBook(value) => write!(formatter, "unknown book '{value}'"),
            Self::MissingChapter => formatter.write_str("chapter number is missing"),
            Self::InvalidNumber(value) => write!(formatter, "invalid number '{value}'"),
            Self::InvalidVerse(value) => write!(formatter, "invalid verse specification '{value}'"),
            Self::InvalidRange(start, end) => {
                write!(formatter, "verse range {start}-{end} is reversed")
            }
            Self::MissingBook => formatter.write_str("reference is missing a book name or number"),
        }
    }
}

impl Error for ReferenceError {}

pub fn canonical_book(query: &str) -> Option<&'static CanonicalBook> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return None;
    }

    if let Some(book) = CANONICAL_BOOKS
        .iter()
        .find(|book| book.id.eq_ignore_ascii_case(trimmed))
    {
        return Some(book);
    }

    let key = normalize_name(trimmed);
    if key.is_empty() {
        return None;
    }

    if key.chars().all(|character| character.is_ascii_digit()) {
        if let Ok(order) = key.parse::<u8>() {
            if (1..=66).contains(&order) {
                return CANONICAL_BOOKS.get(usize::from(order - 1));
            }
        }
        return None;
    }

    for alias in BOOK_ALIASES {
        if normalize_name(alias.alias) == key {
            return CANONICAL_BOOKS.iter().find(|book| book.id == alias.book_id);
        }
    }

    None
}

fn normalize_name(value: &str) -> String {
    let mut output = String::with_capacity(value.len());
    for character in value.chars() {
        if character.is_whitespace()
            || matches!(character, '.' | '\'' | '’' | '-' | '_' | '·' | '•')
        {
            continue;
        }
        output.extend(character.to_lowercase());
    }
    output
}

fn canonical_book_from_name(name: &str) -> Option<&'static CanonicalBook> {
    canonical_book(name)
}

pub fn find_book_with_translation(
    name: &str,
    translation: &Translation,
) -> Option<&'static CanonicalBook> {
    let key = normalize_name(name);
    if key.is_empty() {
        return None;
    }

    for book in translation.books {
        if normalize_name(book.name) == key || normalize_name(book.english_name) == key {
            if let Some(canonical) = canonical_book(book.id) {
                return Some(canonical);
            }
        }
    }

    canonical_book_from_name(name)
        .filter(|canonical| translation.book_by_id(canonical.id).is_some())
}

fn normalize_reference_input(input: &str) -> String {
    let mut mapped = String::with_capacity(input.len());
    for character in input.trim().chars() {
        let replacement = match character {
            '：' | '∶' => ':',
            '，' | '、' | '﹐' => ',',
            '–' | '—' | '−' | '－' | '﹣' | '‑' => '-',
            '～' | '∼' => '~',
            '　' => ' ',
            '０'..='９' => {
                char::from_u32(0x30 + (character as u32 - 0xFF10)).unwrap_or(character)
            }
            'Ａ'..='Ｚ' => {
                char::from_u32(0x41 + (character as u32 - 0xFF21)).unwrap_or(character)
            }
            'ａ'..='ｚ' => {
                char::from_u32(0x61 + (character as u32 - 0xFF41)).unwrap_or(character)
            }
            _ => character,
        };
        mapped.push(replacement);
    }

    let mut collapsed = String::with_capacity(mapped.len());
    let mut previous_was_space = false;
    for character in mapped.chars() {
        if character.is_whitespace() {
            if !previous_was_space && !collapsed.is_empty() {
                collapsed.push(' ');
            }
            previous_was_space = true;
        } else {
            collapsed.push(character);
            previous_was_space = false;
        }
    }

    collapsed.trim().to_string()
}

fn split_trailing_digits(value: &str) -> (&str, Option<&str>) {
    let trimmed = value.trim_end();
    let mut digit_start = trimmed.len();

    for (index, character) in trimmed.char_indices().rev() {
        if character.is_ascii_digit() {
            digit_start = index;
        } else {
            break;
        }
    }

    let digits = &trimmed[digit_start..];
    if digits.is_empty() {
        (trimmed, None)
    } else {
        let prefix = trimmed[..digit_start]
            .trim_end_matches(|character: char| character.is_whitespace() || character == ',');
        (prefix, Some(digits))
    }
}

fn parse_positive_u16(value: &str, original: &str) -> Result<u16, ReferenceError> {
    let parsed = value
        .trim()
        .parse::<u16>()
        .map_err(|_| ReferenceError::InvalidNumber(original.to_string()))?;
    if parsed == 0 {
        Err(ReferenceError::InvalidNumber(original.to_string()))
    } else {
        Ok(parsed)
    }
}

fn parse_verse_spec(specification: &str) -> Result<(u16, u16), ReferenceError> {
    let normalized = specification.trim().replace(',', "-");
    let mut parts = normalized.split(['-', '~']);
    let first = parts.next().unwrap_or("").trim();
    let second = parts.next();

    if parts.next().is_some() || first.is_empty() {
        return Err(ReferenceError::InvalidVerse(specification.to_string()));
    }

    let start = parse_positive_u16(first, specification)?;
    let end = match second {
        Some(value) => {
            if value.trim().is_empty() {
                return Err(ReferenceError::InvalidVerse(specification.to_string()));
            }
            parse_positive_u16(value, specification)?
        }
        None => start,
    };

    if end < start {
        return Err(ReferenceError::InvalidRange(start, end));
    }

    Ok((start, end))
}

fn parse_reference_with<F>(
    input: &str,
    current_book: Option<&'static CanonicalBook>,
    lookup: F,
) -> Result<Reference, ReferenceError>
where
    F: Fn(&str) -> Option<&'static CanonicalBook>,
{
    let normalized = normalize_reference_input(input);
    if normalized.is_empty() {
        return Err(ReferenceError::Empty);
    }

    if let Some(colon_index) = normalized.rfind(':') {
        let before_colon = normalized[..colon_index].trim();
        let after_colon = normalized[colon_index + 1..].trim();
        let (book_part, chapter_digits) = split_trailing_digits(before_colon);

        let chapter_digits = chapter_digits.ok_or(ReferenceError::MissingChapter)?;
        let chapter = parse_positive_u16(chapter_digits, chapter_digits)?;

        let book = Some(if book_part.is_empty() {
            current_book.ok_or(ReferenceError::MissingBook)?
        } else {
            lookup(book_part).ok_or_else(|| ReferenceError::UnknownBook(book_part.to_string()))?
        });

        let (verse_start, verse_end) = parse_verse_spec(after_colon)?;

        return Ok(Reference {
            book,
            chapter: Some(chapter),
            verse_start: Some(verse_start),
            verse_end: Some(verse_end),
        });
    }

    let (prefix, trailing_digits) = split_trailing_digits(&normalized);
    if let Some(digits) = trailing_digits {
        if prefix.is_empty() {
            if let Some(book) = current_book {
                let chapter = parse_positive_u16(digits, digits)?;
                return Ok(Reference {
                    book: Some(book),
                    chapter: Some(chapter),
                    verse_start: None,
                    verse_end: None,
                });
            }

            let book =
                lookup(digits).ok_or_else(|| ReferenceError::UnknownBook(normalized.clone()))?;
            return Ok(Reference {
                book: Some(book),
                chapter: None,
                verse_start: None,
                verse_end: None,
            });
        }

        if let Some(book) = lookup(prefix) {
            let chapter = parse_positive_u16(digits, digits)?;
            return Ok(Reference {
                book: Some(book),
                chapter: Some(chapter),
                verse_start: None,
                verse_end: None,
            });
        }
    }

    if let Some(book) = lookup(&normalized) {
        return Ok(Reference {
            book: Some(book),
            chapter: None,
            verse_start: None,
            verse_end: None,
        });
    }

    let (prefix, _) = split_trailing_digits(&normalized);
    if !prefix.is_empty() {
        return Err(ReferenceError::UnknownBook(prefix.to_string()));
    }

    Err(ReferenceError::UnknownBook(normalized))
}

pub fn parse_reference(
    input: &str,
    current_book: Option<&'static CanonicalBook>,
) -> Result<Reference, ReferenceError> {
    parse_reference_with(input, current_book, canonical_book_from_name)
}

pub fn parse_reference_for_translation(
    input: &str,
    translation: &Translation,
    current_book: Option<&'static CanonicalBook>,
) -> Result<Reference, ReferenceError> {
    parse_reference_with(input, current_book, |name| {
        find_book_with_translation(name, translation)
    })
}

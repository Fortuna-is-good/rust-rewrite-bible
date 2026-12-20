use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Testament {
    Old,
    New,
}

impl Testament {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Old => "old",
            Self::New => "new",
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Old => "Old Testament",
            Self::New => "New Testament",
        }
    }
}

impl fmt::Display for Testament {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.display_name())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Coverage {
    FullBible,
    OldTestament,
    NewTestament,
}

impl Coverage {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::FullBible => "full",
            Self::OldTestament => "ot",
            Self::NewTestament => "nt",
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::FullBible => "Full Bible (Old and New Testaments)",
            Self::OldTestament => "Old Testament only",
            Self::NewTestament => "New Testament only",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "full" | "all" | "complete" | "bible" => Some(Self::FullBible),
            "ot" | "old" | "old-testament" | "old_testament" => Some(Self::OldTestament),
            "nt" | "new" | "new-testament" | "new_testament" => Some(Self::NewTestament),
            _ => None,
        }
    }
}

impl fmt::Display for Coverage {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LicenseKind {
    PublicDomain,
    CcBy4_0,
    CcBy3_0,
    CcBySa4_0,
}

impl LicenseKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::PublicDomain => "Public Domain",
            Self::CcBy4_0 => "CC BY 4.0",
            Self::CcBy3_0 => "CC BY 3.0 Brazil",
            Self::CcBySa4_0 => "CC BY-SA 4.0",
        }
    }

    pub const fn is_share_alike(self) -> bool {
        matches!(self, Self::CcBySa4_0)
    }

    pub const fn requires_attribution(self) -> bool {
        !matches!(self, Self::PublicDomain)
    }
}

impl fmt::Display for LicenseKind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Verse {
    pub number: u16,
    pub text: &'static str,
}

impl Verse {
    pub const fn new(number: u16, text: &'static str) -> Self {
        Self { number, text }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Chapter {
    pub number: u16,
    pub verses: &'static [Verse],
}

impl Chapter {
    pub const fn new(number: u16, verses: &'static [Verse]) -> Self {
        Self { number, verses }
    }

    pub fn verse(&self, number: u16) -> Option<&Verse> {
        self.verses.iter().find(|verse| verse.number == number)
    }

    pub fn verse_count(&self) -> usize {
        self.verses.len()
    }

    pub fn first_verse_number(&self) -> Option<u16> {
        self.verses.first().map(|verse| verse.number)
    }

    pub fn last_verse_number(&self) -> Option<u16> {
        self.verses.last().map(|verse| verse.number)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Book {
    pub id: &'static str,
    pub order: u8,
    pub name: &'static str,
    pub english_name: &'static str,
    pub testament: Testament,
    pub chapters: &'static [Chapter],
}

impl Book {
    pub const fn new(
        id: &'static str,
        order: u8,
        name: &'static str,
        english_name: &'static str,
        testament: Testament,
        chapters: &'static [Chapter],
    ) -> Self {
        Self {
            id,
            order,
            name,
            english_name,
            testament,
            chapters,
        }
    }

    pub fn chapter(&self, number: u16) -> Option<&Chapter> {
        self.chapters
            .iter()
            .find(|chapter| chapter.number == number)
    }

    pub fn chapter_count(&self) -> usize {
        self.chapters.len()
    }

    pub fn verse_count(&self) -> usize {
        self.chapters
            .iter()
            .map(|chapter| chapter.verses.len())
            .sum()
    }

    pub fn contains_chapter(&self, number: u16) -> bool {
        self.chapter(number).is_some()
    }

    pub fn contains_verse(&self, chapter: u16, verse: u16) -> bool {
        self.chapter(chapter)
            .and_then(|chapter| chapter.verse(verse))
            .is_some()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Translation {
    pub id: &'static str,
    pub language_code: &'static str,
    pub language_name: &'static str,
    pub language_name_en: &'static str,
    pub title: &'static str,
    pub title_en: &'static str,
    pub abbreviation: &'static str,
    pub year: &'static str,
    pub source_id: &'static str,
    pub source_url: &'static str,
    pub license: LicenseKind,
    pub license_note: &'static str,
    pub copyright: &'static str,
    pub coverage: Coverage,
    pub books: &'static [Book],
}

impl Translation {
    pub fn book_by_id(&self, id: &str) -> Option<&Book> {
        self.books
            .iter()
            .find(|book| book.id.eq_ignore_ascii_case(id))
    }

    pub fn book_by_order(&self, order: u8) -> Option<&Book> {
        self.books.iter().find(|book| book.order == order)
    }

    pub fn chapter(&self, book_id: &str, chapter: u16) -> Option<&Chapter> {
        self.book_by_id(book_id)
            .and_then(|book| book.chapter(chapter))
    }

    pub fn verse(&self, book_id: &str, chapter: u16, verse: u16) -> Option<&Verse> {
        self.chapter(book_id, chapter)
            .and_then(|chapter| chapter.verse(verse))
    }

    pub fn book_count(&self) -> usize {
        self.books.len()
    }

    pub fn old_testament_book_count(&self) -> usize {
        self.books
            .iter()
            .filter(|book| book.testament == Testament::Old)
            .count()
    }

    pub fn new_testament_book_count(&self) -> usize {
        self.books
            .iter()
            .filter(|book| book.testament == Testament::New)
            .count()
    }

    pub fn chapter_count(&self) -> usize {
        self.books
            .iter()
            .map(|book| book.chapter_count())
            .sum()
    }

    pub fn verse_count(&self) -> usize {
        self.books.iter().map(|book| book.verse_count()).sum()
    }

    pub fn statistics(&self) -> TranslationStats {
        let mut chapters = 0usize;
        let mut verses = 0usize;
        let mut characters = 0usize;
        let mut bytes = 0usize;

        for book in self.books {
            chapters += book.chapters.len();
            for chapter in book.chapters {
                verses += chapter.verses.len();
                for verse in chapter.verses {
                    characters += verse.text.chars().count();
                    bytes += verse.text.len();
                }
            }
        }

        TranslationStats {
            translation_id: self.id,
            books: self.books.len(),
            old_testament_books: self.old_testament_book_count(),
            new_testament_books: self.new_testament_book_count(),
            chapters,
            verses,
            characters,
            bytes,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TranslationStats {
    pub translation_id: &'static str,
    pub books: usize,
    pub old_testament_books: usize,
    pub new_testament_books: usize,
    pub chapters: usize,
    pub verses: usize,
    pub characters: usize,
    pub bytes: usize,
}

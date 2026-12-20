#!/usr/bin/env python3
"""Curated metadata for every translation embedded by the generator."""

from __future__ import annotations

from dataclasses import dataclass


@dataclass(frozen=True)
class TranslationSpec:
    id: str
    module: str
    ebible_id: str
    language_code: str
    language_name: str
    language_name_en: str
    title: str
    title_en: str
    abbreviation: str
    year: str
    license: str
    copyright: str
    coverage: str
    note: str = ""


LICENSE_NOTES = {
    "PublicDomain": "Public Domain",
    "CcBy4_0": "CC BY 4.0 — see NOTICE.md",
    "CcBy3_0": "CC BY 3.0 Brazil — see NOTICE.md",
    "CcBySa4_0": "CC BY-SA 4.0 — see NOTICE.md",
}

EXTRA_CANON_NOTE = (
    "The eBible source package also contains deuterocanonical books; "
    "this project embeds the 66-book Protestant canon."
)


def spec(
    id: str,
    ebible_id: str,
    language_code: str,
    language_name: str,
    language_name_en: str,
    title: str,
    title_en: str,
    abbreviation: str,
    year: str,
    license: str,
    copyright: str,
    coverage: str = "FullBible",
    note: str = "",
) -> TranslationSpec:
    return TranslationSpec(
        id=id,
        module=id.replace("-", "_"),
        ebible_id=ebible_id,
        language_code=language_code,
        language_name=language_name,
        language_name_en=language_name_en,
        title=title,
        title_en=title_en,
        abbreviation=abbreviation,
        year=year,
        license=license,
        copyright=copyright,
        coverage=coverage,
        note=note,
    )


SPA_RV1909 = "spa" "RV1909"
PORBR_2018 = "porbr" "2018"


TRANSLATIONS = [
    spec(
        "zh-cuv-s", "cmn-cu89s", "zh-Hans", "简体中文", "Chinese (Simplified)",
        "新标点和合本", "Chinese Union Version (Simplified)", "CUV-S", "1919",
        "PublicDomain", "Public Domain",
    ),
    spec(
        "zh-cuv-t", "cmn-cu89t", "zh-Hant", "繁體中文", "Chinese (Traditional)",
        "新標點和合本", "Chinese Union Version (Traditional)", "CUV-T", "1919",
        "PublicDomain", "Public Domain",
    ),
    spec(
        "zh-ccb", "cmncbs", "zh-Hans", "简体中文", "Chinese (Simplified)",
        "Biblica® 圣经当代译本开放资源", "Biblica® Open Chinese Contemporary Bible",
        "CCB", "2022", "CcBySa4_0",
        "Copyright © 1979, 2005, 2007, 2011, 2022 Biblica, Inc.",
        note="Biblica® trademark and unmodified-work requirements apply; see NOTICE.md.",
    ),
    spec(
        "en-kjv", "eng-kjv2006", "en", "English", "English",
        "King James (Authorized) Version", "King James Version (1769)",
        "KJV", "1769", "PublicDomain",
        "Public Domain (outside the United Kingdom; see NOTICE.md)",
        note="The UK Crown patent restricts printing/importing this text in the UK; see NOTICE.md.",
    ),
    spec(
        "en-web", "engwebp", "en", "English", "English",
        "The World English Bible", "World English Bible", "WEB", "2000",
        "PublicDomain",
        "Public Domain; “World English Bible” is a trademark of eBible.org",
    ),
    spec(
        "en-bsb", "engbsb", "en", "English", "English",
        "Berean Standard Bible", "Berean Standard Bible", "BSB", "2023",
        "PublicDomain", "Public Domain",
    ),
    spec(
        "es-rv1909", SPA_RV1909, "es", "Español", "Spanish",
        "Santa Biblia — Reina Valera 1909", "Reina-Valera 1909", "RV1909", "1909",
        "PublicDomain", "Public Domain",
    ),
    spec(
        "fr-lsg", "fraLSG", "fr", "Français", "French",
        "Louis Segond 1910", "Louis Segond 1910", "LSG", "1910",
        "PublicDomain", "Public Domain",
    ),
    spec(
        "de-luther1912", "deu1912", "de", "Deutsch", "German",
        "Lutherbibel 1912", "Luther Bible 1912", "LUT12", "1912",
        "PublicDomain", "Public Domain",
    ),
    spec(
        "pt-bpm", "porbrbsl", "pt-BR", "Português (Brasil)", "Portuguese (Brazil)",
        "Bíblia Portuguesa Mundial", "Bíblia Portuguesa Mundial", "BPM", "draft",
        "PublicDomain", "Public Domain", note=EXTRA_CANON_NOTE,
    ),
    spec(
        "ru-synodal", "russyn", "ru", "Русский", "Russian",
        "Синодальный перевод", "Russian Synodal Translation", "SYN", "1876",
        "PublicDomain", "Public Domain",
    ),
    spec(
        "ar-vandyck", "arb-vd", "ar", "العربية", "Arabic",
        "الكتاب المقدس باللغة العربية، فان دايك", "Arabic Van Dyck Bible", "VD", "1865",
        "PublicDomain", "Public Domain",
    ),
    spec(
        "ar-nav", "arbnav", "ar", "العربية", "Arabic",
        "Ketab El Hayat Majani/كتاب الحياة مجانى", "Biblica® Open New Arabic Version",
        "NAV", "2012", "CcBySa4_0", "Copyright © 1988, 1997, 2012 Biblica, Inc.®",
        note="Biblica® trademark and unmodified-work requirements apply; see NOTICE.md.",
    ),
    spec(
        "it-diodati1885", "ita1885", "it", "Italiano", "Italian",
        "Diodati Bibbia 1885", "Diodati Bible 1885", "DIO85", "1885",
        "PublicDomain", "Public Domain",
    ),
    spec(
        "nl-1917", "nld", "nl", "Nederlands", "Dutch",
        "De Heilige Schrift 1917", "Dutch Bible 1917", "SV17", "1917",
        "PublicDomain", "Public Domain",
    ),
    spec(
        "cs-kralicka1613", "ces1613", "cs", "Čeština", "Czech",
        "Bible Kralická 1613", "Bible Kralická 1613", "BKR", "1613",
        "PublicDomain", "Public Domain",
    ),
    spec(
        "ja-freedom", "jpnm", "ja", "日本語", "Japanese",
        "フリーダム・バイブル", "Japanese Freedom Bible", "JFB", "draft",
        "PublicDomain", "Public Domain (community draft)",
    ),
    spec(
        "fa-opv", "pesOPV", "fa", "فارسی", "Persian",
        "ترجمه قدیم", "Old Persian Version", "OPV", "1895",
        "PublicDomain", "Public Domain",
    ),
    spec(
        "sr-dk", "srp1865", "sr-Latn", "Srpski", "Serbian (Latin)",
        "Sveto Pismo ili Biblija", "Serbian Daničić–Karadžić Bible", "DK", "1868",
        "PublicDomain", "Public Domain",
    ),
    spec(
        "uk-kulish", "ukr1871", "uk", "Українська", "Ukrainian",
        "Біблія в пер. П.Куліша та І.Пулюя, 1905", "Ukrainian Kulish–Puluy Bible",
        "KUL", "1905", "PublicDomain", "Public Domain",
    ),
    spec(
        "vi-1934", "vie1934", "vi", "Tiếng Việt", "Vietnamese",
        "Kinh Thánh", "Vietnamese Bible (Cadman)", "VIE", "1923–1925",
        "PublicDomain", "Public Domain",
    ),
    spec(
        "ro-cornilescu", "ron1924", "ro-Cyrl", "Română (chirilic)", "Romanian (Cyrillic)",
        "Библия Думитру Корнилеску 1924 (БДК)", "Romanian Cornilescu Bible 1924 (Cyrillic)",
        "BDC", "1924", "PublicDomain", "Public Domain",
    ),
    spec(
        "th-freedom", "thafb", "th", "ไทย", "Thai",
        "พระคัมภีร์แห่งเสรีภาพ", "Thai Freedom Bible", "THFB", "draft",
        "PublicDomain", "Public Domain (community draft)",
    ),
    spec(
        "my-judson", "myajvb", "my", "မြန်မာ", "Burmese",
        "မြန်မာကျမ်းစာ", "Burmese Judson Bible 1840", "JVB", "1840",
        "PublicDomain", "Public Domain",
    ),
    spec(
        "hi-irv", "hin2017", "hi", "हिन्दी", "Hindi",
        "इंडियन रिवाइज्ड वर्जन (IRV) हिंदी - 2019", "Indian Revised Version (Hindi)",
        "IRV-HI", "2019", "CcBySa4_0",
        "Copyright © 2017, 2018, 2019 Bridge Connectivity Solutions Pvt. Ltd.",
    ),
    spec(
        "bn-irv", "benirv", "bn", "বাংলা", "Bengali",
        "ইন্ডিয়ান রিভাইজড ভার্সন (IRV) - বেঙ্গলী", "Indian Revised Version (Bengali)",
        "IRV-BN", "2019", "CcBySa4_0",
        "Copyright © 2018, 2019 Bridge Connectivity Solutions Pvt. Ltd.",
    ),
    spec(
        "ta-irv", "tam2017", "ta", "தமிழ்", "Tamil",
        "இண்டியன் ரிவைஸ்டு வெர்ஸன் (IRV) - தமிழ்", "Indian Revised Version (Tamil)",
        "IRV-TA", "2019", "CcBySa4_0",
        "Copyright © 2017, 2019 Bridge Connectivity Solutions Pvt. Ltd.",
    ),
    spec(
        "te-irv", "tel2017", "te", "తెలుగు", "Telugu",
        "ఇండియన్ రివైజ్డ్ వెర్షన్ (IRV) - తెలుగు -2019", "Indian Revised Version (Telugu)",
        "IRV-TE", "2019", "CcBySa4_0",
        "Copyright © 2017, 2019 Bridge Connectivity Solutions Pvt. Ltd.",
    ),
    spec(
        "ur-ucv", "urdoucv", "ur", "اردو", "Urdu",
        "Biblica® آزادانہ اردو ہم عصر ترجمہ", "Biblica® Open Urdu Contemporary Version",
        "UCV", "2024", "CcBySa4_0", "Copyright © 1999, 2005, 2022, 2024 Biblica, Inc.",
        note="Biblica® trademark and unmodified-work requirements apply; see NOTICE.md.",
    ),
    spec(
        "tl-ulb", "tglulb", "tl", "Tagalog", "Tagalog",
        "banal na Bibliya", "Tagalog Unlocked Literal Bible", "ULB-TL", "2018",
        "CcBySa4_0", "Copyright © 2018 Door43 World Missions Community",
    ),
    spec(
        "sw-onmm", "swhonmm", "sw", "Kiswahili", "Swahili",
        "Biblica® Toleo Wazi Neno: Maandiko Matakatifu",
        "Biblica® Open Swahili Neno: Maandiko Matakatifu",
        "ONMM", "2024", "CcBySa4_0", "Copyright © 2018, 2024 Biblica, Inc.",
        note="Biblica® trademark and unmodified-work requirements apply; see NOTICE.md.",
    ),
    spec(
        "ne-ulb", "npiulb", "ne", "नेपाली", "Nepali",
        "पवित्र बाइबल", "Nepali Unlocked Literal Bible", "ULB-NE", "2019",
        "CcBySa4_0", "Copyright © 2019 Door43 World Missions Community",
    ),
    spec(
        "as-irv", "asmfb", "as", "অসমীয়া", "Assamese",
        "ইণ্ডিয়ান ৰিভাইচ ভাৰচন (IRV) আচামিচ - 2019", "Indian Revised Version (Assamese)",
        "IRV-AS", "2019", "CcBySa4_0",
        "Copyright © 2017, 2018 Bridge Connectivity Solutions Pvt. Ltd.",
    ),
    spec(
        "gu-irv", "guj2017", "gu", "ગુજરાતી", "Gujarati",
        "ઇન્ડિયન રીવાઇઝ્ડ વર્ઝન ગુજરાતી - 2019", "Indian Revised Version (Gujarati)",
        "IRV-GU", "2019", "CcBySa4_0",
        "Copyright © 2019 Bridge Connectivity Solutions Pvt. Ltd.",
    ),
    spec(
        "ig-ocb", "ibo", "ig", "Igbo", "Igbo",
        "Biblica® Baịbụlụ Nsọ nʼIgbo Ndị Ugbu a nke dịrị onye ọbụla ịgụ",
        "Biblica® Open Igbo Contemporary Bible", "OCB-IG", "2020", "CcBySa4_0",
        "Copyright © 1980, 1988, 2019, 2020 Biblica, Inc.",
        note="Biblica® trademark and unmodified-work requirements apply; see NOTICE.md.",
    ),
    spec(
        "kn-irv", "kanirv", "kn", "ಕನ್ನಡ", "Kannada",
        "ಇಂಡಿಯನ್ ರಿವೈಜ್ಡ್ ವರ್ಸನ್ (IRV) - ಕನ್ನಡ - 2019", "Indian Revised Version (Kannada)",
        "IRV-KN", "2019", "CcBySa4_0",
        "Copyright © 2017, 2019 Bridge Connectivity Solutions Pvt. Ltd.",
    ),
    spec(
        "ml-irv", "mal", "ml", "മലയാളം", "Malayalam",
        "ഇന്ത്യൻ റിവൈസ്ഡ് വേർഷൻ (IRV) - മലയാളം", "Indian Revised Version (Malayalam)",
        "IRV-ML", "2025", "CcBySa4_0",
        "Copyright © 2017, 2019 Bridge Communication Systems",
    ),
    spec(
        "mr-irv", "mar", "mr", "मराठी", "Marathi",
        "इंडियन रीवाइज्ड वर्जन (IRV) - मराठी", "Indian Revised Version (Marathi)",
        "IRV-MR", "2019", "CcBySa4_0",
        "Copyright © 2017, 2019 Bridge Connectivity Solutions Pvt. Ltd.",
    ),
    spec(
        "or-irv", "ory", "or", "ଓଡ଼ିଆ", "Odia",
        "ଇଣ୍ଡିୟାନ ରିୱାଇସ୍ଡ୍ ୱରସନ୍ ଓଡିଆ", "Indian Revised Version (Odia)",
        "IRV-OR", "2021", "CcBySa4_0",
        "Copyright © 2017, 2019, 2021 Bridge Connectivity Solutions Pvt. Ltd.",
    ),
    spec(
        "pa-irv", "pan", "pa", "ਪੰਜਾਬੀ", "Punjabi",
        "ਇੰਡਿਅਨ ਰਿਵਾਇਜ਼ਡ ਵਰਜ਼ਨ (IRV) - ਪੰਜਾਬੀ", "Indian Revised Version (Punjabi)",
        "IRV-PA", "2019", "CcBySa4_0",
        "Copyright © 2017, 2019 Bridge Connectivity Solutions Pvt. Ltd.",
    ),
    spec(
        "yo-ocb", "yor", "yo", "Yorùbá", "Yoruba",
        "Biblica® ní oore ọ̀fẹ́ láti lo Bíbélì Mímọ́ ní Èdè Yorùbá Òde-Òní",
        "Biblica® Open Yoruba Contemporary Bible", "OCB-YO", "2017", "CcBySa4_0",
        "Copyright © 2009, 2017 Biblica, Inc.",
        note="Biblica® trademark and unmodified-work requirements apply; see NOTICE.md.",
    ),
    spec(
        "pt-bl", PORBR_2018, "pt-BR", "Português (Brasil)", "Portuguese (Brazil)",
        "Bíblia Livre", "Bíblia Livre (Brazilian Portuguese)", "BL", "2018",
        "CcBy3_0", "Copyright © 2018 Diego Santos, Mario Sérgio, e Marco Teles",
    ),
    spec(
        "ru-freedom", "rusfb", "ru", "Русский", "Russian",
        "Библия свободы", "Russian Freedom Bible", "FBR", "draft",
        "PublicDomain", "Public Domain (community draft)", note=EXTRA_CANON_NOTE,
    ),
    spec(
        "es-bll", "spabll", "es", "Español", "Spanish",
        "Santa Biblia libre Latinoamericano", "Biblia Libre Latinoamericana", "BLL", "draft",
        "PublicDomain", "Public Domain (community draft)", note=EXTRA_CANON_NOTE,
    ),
    spec(
        "fr-sbl", "frasbl", "fr", "Français", "French",
        "Sainte Bible libre pour le monde", "Sainte Bible Libre pour le monde", "SBL-FR", "draft",
        "PublicDomain", "Public Domain (community draft)", note=EXTRA_CANON_NOTE,
    ),
    spec(
        "it-freedom", "itafb", "it", "Italiano", "Italian",
        "Bibbia della libertà italiana", "Bibbia della libertà italiana", "FBI", "draft",
        "PublicDomain", "Public Domain (CC0 dedication; community draft)", note=EXTRA_CANON_NOTE,
    ),
    spec(
        "uk-freedom", "ukrfb", "uk", "Українська", "Ukrainian",
        "Біблія свободи", "Ukrainian Freedom Bible", "FBU", "draft",
        "PublicDomain", "Public Domain",
    ),
    spec(
        "sw-ulb", "swhulb", "sw", "Kiswahili", "Swahili",
        "Biblia Takatifu", "Swahili Unlocked Literal Bible", "ULB-SW", "2019",
        "CcBySa4_0", "Copyright © 2019 Door43 World Missions Community",
    ),
    spec(
        "es-nbv", "spaonbv", "es", "Español", "Spanish",
        "Biblica® Open Nueva Biblia Viva 2008", "Biblica® Open Nueva Biblia Viva",
        "NBV", "2008", "CcBySa4_0", "Copyright © 2006, 2008 Biblica, Inc.",
        note="Biblica® trademark and unmodified-work requirements apply; see NOTICE.md.",
    ),
    spec(
        "sr-nsp", "srponstl", "sr-Latn", "Srpski", "Serbian (Latin)",
        "Biblica® Novi srpski prevod, slobodna prava", "Biblica® Novi srpski prevod (Latin)",
        "NSP", "2017", "CcBySa4_0", "Copyright © 2005, 2017 Biblica, Inc.",
        note="Biblica® trademark and unmodified-work requirements apply; see NOTICE.md.",
    ),
    spec(
        "ha-ocb", "hausa", "ha", "Hausa", "Hausa",
        "Biblica® Buɗaɗɗen Littafi Mai Tsarki, Sabon Rai Don Kowa™",
        "Biblica® Open Hausa Contemporary Bible", "OCB-HA", "2020", "CcBySa4_0",
        "Copyright © 2009, 2020 Biblica, Inc.",
        note="Biblica® trademark and unmodified-work requirements apply; see NOTICE.md.",
    ),
    spec(
        "he-modern", "heb", "he", "עברית", "Hebrew (Modern)",
        "תנ ך עברי מודרני", "Modern Hebrew Bible (Delitzsch)", "DEL", "1890",
        "PublicDomain", "Public Domain; Franz Delitzsch (1813–1890)",
    ),
    spec(
        "he-masoretic", "hbo", "hbo", "עברית", "Hebrew (Biblical)",
        "כתבי הקודש", "Masoretic Text (Ancient Hebrew)", "MT", "2013",
        "PublicDomain", "Public Domain", coverage="OldTestament",
        note="Old Testament only (39 books).",
    ),
    spec(
        "el-byzantine", "grcbyz", "grc", "Ελληνικά", "Greek (Koine)",
        "Η Καινή Διαθήκη", "Byzantine Greek New Testament (1904)", "BYZ", "1904",
        "PublicDomain", "Public Domain", coverage="NewTestament",
        note="New Testament only (27 books).",
    ),
    spec(
        "el-sbl", "grcsbl", "grc", "Ελληνικά", "Greek (Koine)",
        "Η Καινή Διαθήκη", "SBL Greek New Testament", "SBLGNT", "2010",
        "CcBy4_0", "Copyright © 2010 Society of Biblical Literature and Logos Bible Software",
        coverage="NewTestament", note="New Testament only (27 books).",
    ),
]


assert len(TRANSLATIONS) == 55
assert len({item.id for item in TRANSLATIONS}) == 55
assert len({item.module for item in TRANSLATIONS}) == 55

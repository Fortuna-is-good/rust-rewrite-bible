# Rust 重寫聖經

**Rust Rewrite Bible** · [English](README.md) | [簡體中文](README.zh-CN.md) | **繁體中文**

[![License: MITNC-1.0](https://img.shields.io/badge/License-MITNC--1.0-red.svg)](https://github.com/the-shop/mitnc/blob/main/LICENSE)

> 聖經熬過了帝國、分裂、印刷術，以及至少一個標點位置極度不幸的版本。
> 它一直沒有自己的 `Cargo.toml`。我們決定補上，因為網際網路似乎已經認定：
> 所有老系統都必須用 Rust 重寫一遍。

一個零依賴的 Rust 函式庫與命令列讀經器，內嵌基督教聖經（舊約與新約）：
**55 個譯本、41 個語言標籤**。經文沒有被「翻譯成 Rust」，而是以 Rust
原始碼保存、由 Rust 索引，並且無需編譯就能直接閱讀。

> **原始碼優先：** 所有聖經經文資料都直接存放在 `src/data/` 下的 Rust 原始碼檔案中。
> 無需編譯任何內容，即可閱讀、檢查、校驗或稽核內嵌文字。只有建置函式庫或命令列程式時
> 才需要 Rust 工具鏈。

## 一場沒人要求的重寫

先把話說白：「用 Rust 重寫」已經成了網際網路對一切看不懂、維護不動、也懶得讀的
軟體的萬用回覆。通常的順序是：先發公告，再做基準測試；基準測試還沒跑，測試還沒寫，
大家就已經忘了原專案其實是個 shell 指令稿。

本專案跟隨傳統，但保留了一點底線：**文字才是主角**。我們不是為了讓聖經「記憶體安全」
才重寫它——聖經從來不是不安全的那一部分。Rust 在這裡負責保存資料、解析經文引用、
搜尋語料，並讓命令列有點正事可做。

聖經其實是最不適合蹭重寫熱潮的對象：它體量巨大、語言眾多、版權關係複雜，
而且由不同年代的委員會反覆編輯。它沒有 semver，沒有 changelog，只有 55 個版本、
63,277 章和 1,654,038 條經文，而且全都得在 `cargo` 建置之後仍然保持原樣，
不能被某位熱情的實習生順手「最佳化」掉。

所以這不是「更快的聖經」。這是儘量貼近來源、在授權允許範圍內不做改動的聖經，
外面套了一層 Rust API。借用檢查器不是神學家。

## 老實交代的清單

- **55 個譯本，41 個語言標籤**
- **52 個完整的 66 卷聖經**，**1 個舊約**（馬索拉希伯來文，39 卷），**2 個新約**（拜占庭希臘文與 SBL 希臘文，各 27 卷）
- 所有內嵌版本合計 **63,277 章**、**1,654,038 條經文**
- **334,763,880 位元組** UTF-8 經文文字，以 `&'static str` 資料形式存放
- **30 個公有領域**、**23 個 CC BY-SA 4.0**、**1 個 CC BY 4.0**、**1 個 CC BY 3.0 Brazil** 文字
- **零第三方依賴**，僅使用標準函式庫，`#![forbid(unsafe_code)]`
- 決定性產生工具、逐譯本 SHA-256 雜湊、靜態資料校驗

最大的單一產生模組約 14.5 MB，整個 `src/` 目錄約 443 MB。這個體積足以讓程式碼審查工具
冒汗，但仍在 GitHub 的單檔案限制內，也不需要 Git LFS 或編譯產物。儲存庫刻意採用
「原始碼優先」：你可以先稽核文字，再決定要不要建置讀取它的程式。

## Rust 不是人類語言

這句話必須說清楚，因為「用 Rust 重寫聖經」聽起來像個翻譯專案。它不是。
55 個版本仍然使用各自的人類語言：希伯來文、希臘文、中文、英文、阿拉伯文、泰米爾文、
斯瓦希里文等等。Rust 是儲存和查詢層，不取代任何一個詞。

每個版本都表示為一棵靜態資料樹：

`Translation -> Book -> Chapter -> Verse`（譯本 -> 書卷 -> 章 -> 節）

每節經文都以 Rust 字串切片原樣保留其人類語言文字，並配有結構化的規範書卷 ID
（`GEN` 到 `REV`）和章/節編號。這使得同一多語言語料庫無需資料庫、網路連線或執行階段依賴，
即可在 Rust 中閱讀、搜尋、對照和校驗。資料是舊的，存取層是新的，整套把戲就這麼點。

## 無需編譯即可閱讀

閱讀本儲存庫不需要工具鏈。這不是謙虛，而是刻意設計：如果讀聖經之前必須先裝編譯器，
那這個門檻就是多餘的。

直接瀏覽或稽核原始碼：

- `src/data/mod.rs` — 全部 55 個內嵌版本的索引
- `src/data/<模組>.rs` — 單一譯本產生的 Rust 資料（例如 `en_kjv.rs`、`zh_cuv_s.rs`、`ar_vandyck.rs`）
- `tools/generated_manifest.json` — 每個譯本的數量統計、首/末經文引用和 SHA-256 雜湊
- `NOTICE.md` — 每個譯本的來源、版權、授權和署名詳情
- `LICENSES/` — 第三方授權全文

靜態校驗僅需 Python 3.10+。不需要 Cargo，不需要 nightly，也不需要等二十分鐘的首次建置：

```bash
python tools/verify_generated.py
```

`verify_generated.py` 會對照 `tools/translation_specs.py` 和清單檔案檢查每個產生模組，
包括書卷順序、正典歸屬、章/節編號順序、後設資料、雜湊、總量和單檔案大小。不需要 Cargo。
說直白點，它就是拿來確認「產生出來的聖經還是聖經」的那一部分。

本專案以 GitHub 原始碼形式散佈，不發布到 crates.io。內嵌經文資料位於 `src/data/`；
`Cargo.toml` 中的 `publish = false` 用於避免將約 443 MB 的原始碼樹提交到 crate 儲存庫。
是的，一個裝著好幾本完整聖經的 crate，並不是 crates.io 意義上的 crate。我們確認過。

## 建置與執行

需求：Rust **1.70 或更新**。沒有第三方 crate，沒有建置指令稿，沒有 proc macro，
也沒有 `unsafe`。依賴圖是一條直線，上面只有一個節點。

```bash
cargo build --release
cargo test
cargo run --release -- languages
```

Cargo 套件名稱是 `rust-rewrite-bible`；函式庫的名稱是 `bible_rs`；命令列程式的名稱是 `rust-bible`。首次建置慢，因為編譯器
要讀完 443 MB 原始碼；第二次建置快，因為編譯器也不想再讀一遍。

### 命令列命令

| 命令 | 用途 |
| --- | --- |
| `list` | 列出譯本，含 ID、語言代碼、涵蓋範圍、授權和標題 |
| `languages` | 列出 41 個語言標籤及其譯本 ID |
| `books <譯本>` | 按舊約/新約分組列出書卷 |
| `read <譯本> <引用>` | 閱讀一章或一段經文範圍 |
| `search <查詢>` | 在所選譯本中搜尋，支援可選過濾 |
| `compare <引用>` | 在所選譯本間對照一節經文 |
| `info <譯本>` | 顯示來源、版權、授權和版本後設資料 |
| `stats [譯本]` | 顯示書卷、章、節、字元和位元組統計 |
| `help`、`version` | 顯示說明或版本資訊 |

常用選項：

- `--translation <規格>` / `--translations <規格>` — 選擇器接受穩定 ID、來源 ID、縮寫、標題或明確無歧義的語言標籤；可重複使用該選項或用逗號分隔
- `--language <語言>` / `--lang <語言>` — 選擇語言標籤或語言代碼；可重複或逗號分隔
- `--coverage full|ot|nt` — 按全書、舊約或新約過濾
- `--testament old|new` — 將 `search` 限制在某一約
- `--case-sensitive` — 使 `search` 區分大小寫
- `--limit <n>` — 搜尋結果上限（預設 `50`）
- `--` — 終止選項解析，其後的內容一律視為普通文字

結束代碼：`0` 成功，`2` 用法錯誤/未知譯本/未知引用，`1` 註冊表校驗或內部錯誤。

### 命令列範例

```bash
cargo run --release -- list --coverage full
cargo run --release -- languages
cargo run --release -- books zh-cuv-s
cargo run --release -- read en-kjv "John 3:16"
cargo run --release -- read zh-cuv-t 創世記 1
cargo run --release -- read en-kjv John 3:16-18
cargo run --release -- search "in the beginning" --language en --limit 20
cargo run --release -- compare "John 3:16" --translation en-kjv,zh-cuv-t
cargo run --release -- info en-kjv
cargo run --release -- stats en-kjv
```

經文引用支援：

- 英文名和縮寫：`John 3:16`、`1 Cor 13:4-7`、`Ps 23`
- 簡體和繁體中文書名：`約 3:16`、`創世記 1`
- 規範書卷序號：`43 3:16`（約翰福音是第 43 卷）
- 僅章、單節和節範圍形式
- 全形數字、冒號和連字號，如 `約３：１６`
- 對 `read` 而言，譯本內出現的在地化書名

最後一條才是麻煩所在：解析器得同時扛住 “John 3:16”、“約翰福音 3:16”、
“約３：１６”，以及使用者輸入一個只在 55 個版本之一裡存在的書名。另一種方案是讓
所有使用者背下規範書卷 ID。相較之下，寫解析器便宜多了。

## 函式庫 API

這個 API 刻意做得很無聊。聖經函式庫應該是一個依賴樹裡最不令人意外的部分，
`bible_rs` 的目標是「第一次就正常」，而不是「錯誤訊息很有戲劇性」。

```rust
use bible_rs::{
    compare_verse, parse_reference, read_verse_range, resolve_translation, search, SearchOptions,
};

fn main() {
    let reference = parse_reference("John 3:16", None).expect("valid reference");
    let verses = read_verse_range("en-kjv", &reference).expect("verse exists");
    println!("{}", verses[0].text);

    let filters: &[&str] = &["en-kjv", "zh-cuv-t"];
    let comparison = compare_verse(&reference, Some(filters)).expect("verse exists");
    for item in comparison.references {
        println!("{}: {}", item.translation.id, item.text);
    }

    let translations = vec![resolve_translation("en-kjv").expect("known translation")];
    let options = SearchOptions::new("beginning")
        .with_translations(translations)
        .limit(10);
    let result = search(&options).expect("valid query");
    println!("{} match(es)", result.total_matches);
}
```

核心函式庫模組：

- **註冊表與後設資料：** `translations()`、`resolve_translation()`、`select_translations()`、`list_languages()`、`translations_for_languages()`、`validate()`
- **經文引用：** `parse_reference()`、`parse_reference_for_translation()`、`canonical_book()`、`CANONICAL_BOOKS`
- **閱讀與對照：** `read_chapter()`、`read_verse_range()`、`compare_verse()`、`statistics()`
- **搜尋：** `search()`、`SearchOptions`、`SearchOptions::new().with_translations(...).limit(...)`、大小寫敏感、正典過濾
- **資料模型：** `Translation`、`Book`、`Chapter`、`Verse`、`Coverage`、`Testament`、`LicenseKind`、`TranslationStats`
- **錯誤型別：** `LookupError`、`ReferenceError`、`BibleError`、`SearchError`

所有內嵌資料都是 `'static` 的，因此傳回的引用直接借用編譯進程式內的語料，
除摘要、比對顯示文字等自有後設資料字串外不做分配。如果你期待的是 ORM、外掛系統
或非同步資料庫連線池，那這確實是錯的函式庫——而這正是重點。

### 搜尋行為

- 簡單的字串搜尋，不做模糊比對或詞幹還原
- 預設不區分大小寫，使用 Unicode 小寫摺疊
- 同時報告經文原文中的字元索引和保留原大小寫的搭配字串
- `SearchOptions::new(...)` 預設上限為 50；函式庫中用 `.limit(usize::MAX)` 取消限制，CLI 中用 `--limit`
- 空查詢和零上限會傳回 `SearchError`
- 函式庫 API 中的空譯本清單表示搜尋所有譯本，因此只有當註冊表本身為空時才可能傳回 `SearchError::NoTranslations`

搜尋引擎就是子字串掃描。它不語意化、不向量化、不接模型，也不會憑空編出一節經文。
它能在 KJV 裡找到 `God`，在 CUV 裡找到 `神`——這就是本 README 願意承諾的全部
神學洞察力。

## 資料保真與範圍

內嵌文字產生自 eBible.org 的 Verse-Per-Line（VPL）檔案。產生器是決定性的，
這一點很重要，因為「相信我，文字沒改」不能算一種校驗策略。

- 保留經文措辭、標點、補詞方括號（如 `[be]`）和段落標記（如 `¶`）
- 開頭的 `BOOK C:V` 引用前綴被轉換為結構化 Rust 欄位，而不是在各個字串裡重複
- 僅用於繪製引用前綴的 Unicode 雙向控制字被移除；可見字元未做任何改動
- 來源版本中明確存在的空節號槽（例如 `en-web` 的路加福音 17:36）按原樣保留為空字串，不填充編造文字
- 在地化書名取自同一版本的 USFM 後設資料（`\toc1`，其次 `\toc2`、`\mt1`、`\h`）
- 任何譯本都沒有被改寫、訂正或正規化

最後一條就是全部編輯政策：**我們不修聖經**。來源版本有空節槽，就保留空節槽；
來源版本用 `[be]`，方括號就留著。用 Rust 重寫並不代表取得了改寫文字的授權。

本專案內嵌的是 **66 卷新教正典**。部分 eBible 套件還包含次經；那些書卷屬於範圍取捨
而被排除，並非被刪改。合集中包含一個僅舊約版本（`he-masoretic`）和兩個僅新約版本
（`el-byzantine`、`el-sbl`）。正典是爭論了幾百年的問題，本儲存庫不打算在
pull request 裡重新開庭。

## 譯本目錄

### 語言（41 個標籤）

| 語言 | 代碼 | 譯本數 | 穩定 ID |
| --- | --- | ---: | --- |
| 阿拉伯語 Arabic | `ar` | 2 | `ar-vandyck`, `ar-nav` |
| 阿薩姆語 Assamese | `as` | 1 | `as-irv` |
| 孟加拉語 Bengali | `bn` | 1 | `bn-irv` |
| 緬甸語 Burmese | `my` | 1 | `my-judson` |
| 中文（簡體）Chinese (Simplified) | `zh-Hans` | 2 | `zh-cuv-s`, `zh-ccb` |
| 中文（繁體）Chinese (Traditional) | `zh-Hant` | 1 | `zh-cuv-t` |
| 捷克語 Czech | `cs` | 1 | `cs-kralicka1613` |
| 荷蘭語 Dutch | `nl` | 1 | `nl-1917` |
| 英語 English | `en` | 3 | `en-kjv`, `en-web`, `en-bsb` |
| 法語 French | `fr` | 2 | `fr-lsg`, `fr-sbl` |
| 德語 German | `de` | 1 | `de-luther1912` |
| 希臘語（通用希臘語）Greek (Koine) | `grc` | 2 | `el-byzantine`, `el-sbl` |
| 古吉拉特語 Gujarati | `gu` | 1 | `gu-irv` |
| 豪薩語 Hausa | `ha` | 1 | `ha-ocb` |
| 希伯來語（聖經）Hebrew (Biblical) | `hbo` | 1 | `he-masoretic` |
| 希伯來語（現代）Hebrew (Modern) | `he` | 1 | `he-modern` |
| 印地語 Hindi | `hi` | 1 | `hi-irv` |
| 伊博語 Igbo | `ig` | 1 | `ig-ocb` |
| 義大利語 Italian | `it` | 2 | `it-diodati1885`, `it-freedom` |
| 日語 Japanese | `ja` | 1 | `ja-freedom` |
| 坎納達語 Kannada | `kn` | 1 | `kn-irv` |
| 馬拉雅拉姆語 Malayalam | `ml` | 1 | `ml-irv` |
| 馬拉地語 Marathi | `mr` | 1 | `mr-irv` |
| 尼泊爾語 Nepali | `ne` | 1 | `ne-ulb` |
| 奧里亞語 Odia | `or` | 1 | `or-irv` |
| 波斯語 Persian | `fa` | 1 | `fa-opv` |
| 葡萄牙語（巴西）Portuguese (Brazil) | `pt-BR` | 2 | `pt-bpm`, `pt-bl` |
| 旁遮普語 Punjabi | `pa` | 1 | `pa-irv` |
| 羅馬尼亞語（西裡爾）Romanian (Cyrillic) | `ro-Cyrl` | 1 | `ro-cornilescu` |
| 俄語 Russian | `ru` | 2 | `ru-synodal`, `ru-freedom` |
| 塞爾維亞語（拉丁）Serbian (Latin) | `sr-Latn` | 2 | `sr-dk`, `sr-nsp` |
| 西班牙語 Spanish | `es` | 3 | `es-rv1909`, `es-bll`, `es-nbv` |
| 斯瓦希里語 Swahili | `sw` | 2 | `sw-onmm`, `sw-ulb` |
| 他加祿語 Tagalog | `tl` | 1 | `tl-ulb` |
| 泰米爾語 Tamil | `ta` | 1 | `ta-irv` |
| 泰盧固語 Telugu | `te` | 1 | `te-irv` |
| 泰語 Thai | `th` | 1 | `th-freedom` |
| 烏克蘭語 Ukrainian | `uk` | 2 | `uk-kulish`, `uk-freedom` |
| 烏爾都語 Urdu | `ur` | 1 | `ur-ucv` |
| 越南語 Vietnamese | `vi` | 1 | `vi-1934` |
| 約魯巴語 Yoruba | `yo` | 1 | `yo-ocb` |

<details>
<summary><strong>全部 55 個譯本（穩定 ID、版本、涵蓋範圍、授權）</strong></summary>

| 穩定 ID | 語言 | 版本 | 涵蓋範圍 | 授權 |
| --- | --- | --- | --- | --- |
| `zh-cuv-s` | 簡體中文 | 新標點和合本（Chinese Union Version, Simplified） | 全書（66 卷） | 公有領域 |
| `zh-cuv-t` | 繁體中文 | 新標點和合本（Chinese Union Version, Traditional） | 全書（66 卷） | 公有領域 |
| `zh-ccb` | 簡體中文 | 聖經當代譯本（Biblica® Open Chinese Contemporary Bible） | 全書（66 卷） | CC BY-SA 4.0 |
| `en-kjv` | English | 欽定版聖經（King James Version, 1769） | 全書（66 卷） | 公有領域 |
| `en-web` | English | 世界英文聖經（World English Bible） | 全書（66 卷） | 公有領域 |
| `en-bsb` | English | 布氏標準聖經（Berean Standard Bible） | 全書（66 卷） | 公有領域 |
| `es-rv1909` | Español | Reina-Valera 1909 | 全書（66 卷） | 公有領域 |
| `fr-lsg` | Français | Louis Segond 1910 | 全書（66 卷） | 公有領域 |
| `de-luther1912` | Deutsch | 路德聖經 1912（Luther Bible 1912） | 全書（66 卷） | 公有領域 |
| `pt-bpm` | Português (Brasil) | Bíblia Portuguesa Mundial | 全書（66 卷） | 公有領域 |
| `ru-synodal` | Русский | 俄語會眾譯本（Russian Synodal Translation） | 全書（66 卷） | 公有領域 |
| `ar-vandyck` | العربية | 范迪克阿拉伯語聖經（Arabic Van Dyck Bible） | 全書（66 卷） | 公有領域 |
| `ar-nav` | العربية | 新阿拉伯語譯本（Biblica® Open New Arabic Version） | 全書（66 卷） | CC BY-SA 4.0 |
| `it-diodati1885` | Italiano | 迪奧達蒂聖經 1885（Diodati Bible 1885） | 全書（66 卷） | 公有領域 |
| `nl-1917` | Nederlands | 荷蘭語聖經 1917（Dutch Bible 1917） | 全書（66 卷） | 公有領域 |
| `cs-kralicka1613` | Čeština | 克拉洛維採聖經 1613（Bible Kralická 1613） | 全書（66 卷） | 公有領域 |
| `ja-freedom` | 日本語 | 日語自由聖經（Japanese Freedom Bible） | 全書（66 卷） | 公有領域 |
| `fa-opv` | فارسی | 古波斯語譯本（Old Persian Version） | 全書（66 卷） | 公有領域 |
| `sr-dk` | Srpski（拉丁） | 丹契奇–卡拉季奇塞爾維亞聖經（Daničić–Karadžić） | 全書（66 卷） | 公有領域 |
| `uk-kulish` | Українська | 庫利什–普盧伊烏克蘭聖經（Kulish–Puluy） | 全書（66 卷） | 公有領域 |
| `vi-1934` | Tiếng Việt | 越南語聖經（Cadman，1934） | 全書（66 卷） | 公有領域 |
| `ro-cornilescu` | Română（西裡爾） | 科爾內列斯庫羅馬尼亞聖經 1924（西裡爾） | 全書（66 卷） | 公有領域 |
| `th-freedom` | ไทย | 泰語自由聖經（Thai Freedom Bible） | 全書（66 卷） | 公有領域 |
| `my-judson` | မြန်မာ | 緬甸朱德森聖經 1840（Judson Bible 1840） | 全書（66 卷） | 公有領域 |
| `hi-irv` | हिन्दी | 印度修訂譯本（印地語，Indian Revised Version） | 全書（66 卷） | CC BY-SA 4.0 |
| `bn-irv` | বাংলা | 印度修訂譯本（孟加拉語，Indian Revised Version） | 全書（66 卷） | CC BY-SA 4.0 |
| `ta-irv` | தமிழ் | 印度修訂譯本（泰米爾語，Indian Revised Version） | 全書（66 卷） | CC BY-SA 4.0 |
| `te-irv` | తెలుగు | 印度修訂譯本（泰盧固語，Indian Revised Version） | 全書（66 卷） | CC BY-SA 4.0 |
| `ur-ucv` | اردو | 烏爾都語當代譯本（Biblica® Open Urdu Contemporary Version） | 全書（66 卷） | CC BY-SA 4.0 |
| `tl-ulb` | Tagalog | 他加祿語直譯聖經（Tagalog Unlocked Literal Bible） | 全書（66 卷） | CC BY-SA 4.0 |
| `sw-onmm` | Kiswahili | 斯瓦希里語聖經（Biblica® Open Swahili Neno: Maandiko Matakatifu） | 全書（66 卷） | CC BY-SA 4.0 |
| `ne-ulb` | नेपाली | 尼泊爾語直譯聖經（Nepali Unlocked Literal Bible） | 全書（66 卷） | CC BY-SA 4.0 |
| `as-irv` | অসমীয়া | 印度修訂譯本（阿薩姆語，Indian Revised Version） | 全書（66 卷） | CC BY-SA 4.0 |
| `gu-irv` | ગુજરાતી | 印度修訂譯本（古吉拉特語，Indian Revised Version） | 全書（66 卷） | CC BY-SA 4.0 |
| `ig-ocb` | Igbo | 伊博語當代聖經（Biblica® Open Igbo Contemporary Bible） | 全書（66 卷） | CC BY-SA 4.0 |
| `kn-irv` | ಕನ್ನಡ | 印度修訂譯本（坎納達語，Indian Revised Version） | 全書（66 卷） | CC BY-SA 4.0 |
| `ml-irv` | മലയാളം | 印度修訂譯本（馬拉雅拉姆語，Indian Revised Version） | 全書（66 卷） | CC BY-SA 4.0 |
| `mr-irv` | मराठी | 印度修訂譯本（馬拉地語，Indian Revised Version） | 全書（66 卷） | CC BY-SA 4.0 |
| `or-irv` | ଓଡ଼ିଆ | 印度修訂譯本（奧里亞語，Indian Revised Version） | 全書（66 卷） | CC BY-SA 4.0 |
| `pa-irv` | ਪੰਜਾਬੀ | 印度修訂譯本（旁遮普語，Indian Revised Version） | 全書（66 卷） | CC BY-SA 4.0 |
| `yo-ocb` | Yorùbá | 約魯巴語當代聖經（Biblica® Open Yoruba Contemporary Bible） | 全書（66 卷） | CC BY-SA 4.0 |
| `pt-bl` | Português (Brasil) | 自由聖經（Bíblia Livre，巴西葡萄牙語） | 全書（66 卷） | CC BY 3.0 Brazil |
| `ru-freedom` | Русский | 俄語自由聖經（Russian Freedom Bible） | 全書（66 卷） | 公有領域 |
| `es-bll` | Español | 拉丁美洲自由聖經（Biblia Libre Latinoamericana） | 全書（66 卷） | 公有領域 |
| `fr-sbl` | Français | 世界自由聖經（Sainte Bible Libre pour le monde） | 全書（66 卷） | 公有領域 |
| `it-freedom` | Italiano | 義大利語自由聖經（Bibbia della libertà italiana） | 全書（66 卷） | 公有領域 |
| `uk-freedom` | Українська | 烏克蘭語自由聖經（Ukrainian Freedom Bible） | 全書（66 卷） | 公有領域 |
| `sw-ulb` | Kiswahili | 斯瓦希里語直譯聖經（Swahili Unlocked Literal Bible） | 全書（66 卷） | CC BY-SA 4.0 |
| `es-nbv` | Español | 新生命聖經（Biblica® Open Nueva Biblia Viva） | 全書（66 卷） | CC BY-SA 4.0 |
| `sr-nsp` | Srpski（拉丁） | 新塞爾維亞譯本（Biblica® Novi srpski prevod，拉丁） | 全書（66 卷） | CC BY-SA 4.0 |
| `ha-ocb` | Hausa | 豪薩語當代聖經（Biblica® Open Hausa Contemporary Bible） | 全書（66 卷） | CC BY-SA 4.0 |
| `he-modern` | עברית（現代） | 現代希伯來語聖經（Delitzsch） | 全書（66 卷） | 公有領域 |
| `he-masoretic` | עברית（聖經） | 馬索拉文本（古希伯來語） | 舊約（39 卷） | 公有領域 |
| `el-byzantine` | Ελληνικά | 拜占庭希臘文新約（1904） | 新約（27 卷） | 公有領域 |
| `el-sbl` | Ελληνικά | SBL 希臘文新約 | 新約（27 卷） | CC BY 4.0 |

</details>

模組名稱將 `-` 替換為 `_`：例如 `zh-cuv-s` 位於 `src/data/zh_cuv_s.rs`。

## 授權與署名

`LICENSE` 中的 **MITNC-1.0 授權**僅適用於 Rust 程式碼、建置/校驗工具和專案原創檔案，
**不適用**於聖經文字。這裡就是「隨便貼個 MIT 上去」開始失效的地方。

MITNC-1.0 就是 MIT 加上一條「禁止 Claude」，原文發布於
<https://github.com/the-shop/mitnc>：它不向 Anthropic, PBC、其關聯方，
以及為它們運作的自動化系統授予任何權利，包括訓練、評測和抓取。它屬於
source-available，而不是 OSI 認可的開源授權，因為它歧視了一類接收者。
我們把這句話放在明面上，而不是塞進腳註裡。

`LICENSE` 是上游原文，僅按上游要求替換了版權行；`LICENSES/MITNC-1.0.txt` 是未經修改的上游原文。`Cargo.toml` 按上游建議使用 `license-file = "LICENSE"`。

每個聖經文字保留其自身授權：

- **30 個公有領域**版本
- **23 個 CC BY-SA 4.0** 版本
- **1 個 CC BY 4.0** 版本（`el-sbl`）
- **1 個 CC BY 3.0 Brazil** 版本（`pt-bl`）

各譯本的來源套件、版權宣告、署名、商標說明和授權詳情請見 [`NOTICE.md`](NOTICE.md)；授權全文見 [`LICENSES/`](LICENSES)：

- `LICENSES/MITNC-1.0.txt`
- `LICENSES/CC-BY-SA-4.0.txt`
- `LICENSES/CC-BY-4.0.txt`
- `LICENSES/CC-BY-3.0-BR.txt`

儲存庫整體 SPDX 彙總（Cargo 後設資料按上游建議使用 `license-file = "LICENSE"`，而不是 `license` 欄位）：

`LicenseRef-MITNC-1.0 AND CC-BY-SA-4.0 AND CC-BY-4.0 AND LicenseRef-CC-BY-3.0-BR`

`LicenseRef-CC-BY-3.0-BR` 指 `pt-bl` 使用的創用CC姓名標示 3.0 巴西在地化版本；其法律文字收錄在 `LICENSES/CC-BY-3.0-BR.txt`。

重要再散佈說明：

- 創用CC（Creative Commons）文字要求署名，修改或改編時須遵守相同方式共享（ShareAlike）條款。
- Biblica® 版本保留其商標和「不得修改作品」的要求；詳見 `NOTICE.md` 中的 Biblica 說明。
- KJV 在英國另有王室專利/印刷權說明。
- 「World English Bible」名稱是 eBible.org 的商標；修改後的文字不得使用該名稱。
- 本說明不構成法律意見。任何再散佈或衍生作品請核對完整授權文字。

如果你 fork 這個專案去做聖經應用，程式碼部分是簡單的；授權部分才會讓你半夜睡不著。
上線前先讀 `NOTICE.md`。商標條款不是裝飾。

## 重新產生內嵌原始碼

`src/data/` 中的產生模組是決定性的，並作為原始碼提交。請勿手動編輯；應更新
`tools/translation_specs.py` 後重新產生。手動修改產生檔案，只是替未來製造一個
帶宗教主題的合併衝突。

原始 eBible 套件因體積大且閱讀原始碼時並不需要，故不提交。完整重新產生流程：

1. `tools/translation_specs.py` 所列版本的 VPL 檔案，位於 `source-data/ebible_zips/<ebible_id>_vpl.zip`。
2. 用於在地化書名的 USFM 檔案，位於 `source-data/usfm_zips/<穩定ID>.zip`（`python tools/extract_book_names.py --write-config` 可寫出 URL 清單）。
3. 當 USFM 標題無法取得時，使用 `source-data/book_names.json` 中的回退資料。
4. 執行 `python tools/fetch_sources.py` 下載缺少的 VPL 檔案；`tools/verify_generated.py` 會依據清單中的 SHA-256 雜湊校驗產生的經文。
5. 執行 `python tools/extract_book_names.py --extract`。
6. 執行 `python tools/generate_rust.py`（全部版本）或 `--translations id1,id2`（子集）。完整執行會更新 `src/data/mod.rs` 和 `tools/generated_manifest.json`。
7. 執行 `python tools/build_notice.py` 和 `python tools/verify_generated.py`。
8. 如有 Rust 工具鏈，執行 `cargo test`。

`tools/generated_manifest.json` 記錄數量、每卷經文序列的 SHA-256 雜湊、首/末引用和總量。`tools/verify_generated.py` 無需編譯 Rust 即可做靜態校驗。

工具鏈就是 Python 加一個 zip 檔案。它不炫技，但它可重現。這是兩種不同的品質，
本專案選了後者。

## 儲存庫結構

```text
src/
  lib.rs               公共函式庫 API 與閱讀/對照輔助函式
  model.rs             靜態資料模型與統計
  reference.rs         規範書卷、別名和經文引用解析
  registry.rs          譯本查詢、過濾、語言摘要、校驗
  search.rs            Unicode 感知的子串搜尋
  main.rs              rust-bible 命令列
  data/
    mod.rs             全部 55 個資料模組
    *.rs               產生的經文資料
tests/
  integration.rs       函式庫整合測試
tools/
  translation_specs.py 每個譯本的策展後設資料
  fetch_sources.py      VPL 檔案下載器
  generate_rust.py     決定性 VPL 到 Rust 產生器
  extract_book_names.py USFM 書名擷取
  build_notice.py      從相同後設資料產生 NOTICE.md
  verify_generated.py  靜態資料校驗
  validate_ebible.py   已下載 VPL 檔案的診斷報告
  generated_manifest.json
LICENSES/              第三方授權文字
NOTICE.md              署名與授權詳情
```

## 貢獻、安全與行為準則

- [`CONTRIBUTING.md`](CONTRIBUTING.md) / [`CONTRIBUTING.zh-TW.md`](CONTRIBUTING.zh-TW.md)
- [`SECURITY.md`](SECURITY.md)
- [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md)

在提出大型結構性改動或新增譯本之前，請先開 issue，以便先審查授權和來源核驗。

新增譯本不是把文字貼進一個新模組就完事。它需要來源套件、授權、署名和產生的雜湊。
「網路上看到的」不構成來源鏈。

## 常見問題

**閱讀聖經資料需要編譯嗎？**
不需要。文字就是 `src/data/` 下的普通 Rust 原始碼，靜態校驗工具無需 Rust 即可執行。

**這是把聖經翻譯成 Rust 程式語言嗎？**
不是。Rust 是儲存和查詢的實作語言；經文仍以 41 個人類語言標籤呈現。

**那到底為什麼要用 Rust 重寫？**
因為網際網路要求來一次 Rust 重寫，而這是危害最小的一種。文字沒變，變的只是存取層。

**包含舊約和新約嗎？**
包含。52 個版本同時含兩約（各 66 卷），另有馬索拉希伯來文舊約和兩個希臘文新約。

**為什麼有些經文條目是空的？**
少數來源 VPL 檔案包含明確編號的空節槽，表示該版本省略了某些經文。這些槽按原樣保留，而不是填充編造文字。

**包含次經（兩約之間的書卷）嗎？**
不包含。本儲存庫有意只內嵌 66 卷新教正典。部分來源包含有額外書卷，屬於範圍取捨而排除。

**這算生產可用嗎？**
資料經過校驗，程式碼沒有第三方依賴，建置就是普通 `cargo`。這算不算「生產可用」，
取決於你對「生產」的定義。至少它已經「README 可用」。

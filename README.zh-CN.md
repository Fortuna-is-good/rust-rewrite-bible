# Rust 重写圣经

**Rust Rewrite Bible** · [English](README.md) | **简体中文** | [繁體中文](README.zh-TW.md)

[![License: MITNC-1.0](https://img.shields.io/badge/License-MITNC--1.0-red.svg)](https://github.com/the-shop/mitnc/blob/main/LICENSE)

> 圣经熬过了帝国、分裂、印刷术，以及至少一个标点位置极其不幸的版本。
> 它一直没拥有过 `Cargo.toml`。我们决定补上，因为互联网似乎已经认定：
> 所有老系统都必须用 Rust 重写一遍。

一个零依赖的 Rust 库和命令行阅读器，内嵌基督教圣经（旧约与新约）：
**55 个译本、41 个语言标签**。经文没有被“翻译成 Rust”，而是以 Rust
源码保存、由 Rust 索引，并且无需编译就能直接阅读。

## 一场没人要求的重写

先把话说白： “用 Rust 重写” 已经成了互联网对一切看不懂、维护不动、也懒得读的
软件的万能回复。通常的顺序是：先发公告，再做基准测试；基准测试还没跑，测试还没写，
大家就已经忘了原项目其实是个 shell 脚本。

这个项目跟随传统，但保留了一点底线：**文本才是主角**。我们不是为了让圣经“内存安全”
才重写它——圣经从来不是不安全的那部分。Rust 在这里负责保存数据、解析经文引用、
搜索语料，并让命令行有点正事可做。

圣经其实是最不适合蹭重写热潮的对象：它体量巨大、语言众多、版权关系复杂，
而且由不同年代的委员会反复编辑。它没有 semver，没有 changelog，只有 55 个版本、
63,277 章和 1,654,038 条经文，并且全都得在 `cargo` 构建之后仍然保持原样，
不能被某位热情的实习生顺手“优化”掉。

所以这不是“更快的圣经”。这是尽量贴近来源、在许可允许范围内不做改动的圣经，
外面套了一层 Rust API。借用检查器不是神学家。

## 老实交代的清单

- **55 个译本，41 个语言标签**
- **52 个完整的 66 卷圣经**，**1 个旧约**（马索拉希伯来文，39 卷），**2 个新约**（拜占庭希腊文与 SBL 希腊文，各 27 卷）
- 所有内嵌版本合计 **63,277 章**、**1,654,038 条经文**
- **334,763,880 字节** UTF-8 经文文本，以 `&'static str` 数据形式存放
- **30 个公有领域**、**23 个 CC BY-SA 4.0**、**1 个 CC BY 4.0**、**1 个 CC BY 3.0 Brazil** 文本
- **零第三方依赖**，仅使用标准库，`#![forbid(unsafe_code)]`
- 确定性生成工具、逐译本 SHA-256 哈希、静态数据校验

最大的单个生成模块约 14.5 MB，整个 `src/` 目录约 443 MB。这个体积足以让代码审查工具
出汗，但仍在 GitHub 的单文件限制内，也不需要 Git LFS 或编译产物。仓库刻意采用
“源码优先”：你可以先审计文本，再决定要不要构建读取它的程序。

## Rust 不是人类语言

这句话必须说清楚，因为“用 Rust 重写圣经”听起来像个翻译项目。它不是。
55 个版本仍然使用各自的人类语言：希伯来文、希腊文、中文、英文、阿拉伯文、泰米尔文、
斯瓦希里文等等。Rust 是存储和查询层，不替代任何一个词。

每个版本都表示为一棵静态数据树：

`Translation -> Book -> Chapter -> Verse`（译本 -> 书卷 -> 章 -> 节）

每节经文都以 Rust 字符串切片原样保留其人类语言文本，并配有结构化的规范书卷 ID
（`GEN` 到 `REV`）和章/节编号。这使得同一多语言语料库无需数据库、网络连接或运行时依赖，
即可在 Rust 中阅读、搜索、对照和校验。数据是旧的，访问层是新的，整套把戏就这么点。

## 无需编译即可阅读

阅读本仓库不需要工具链。这不是谦虚，而是刻意设计：如果读圣经之前必须先装编译器，
那这个门槛就是多余的。

直接浏览或审计源码：

- `src/data/mod.rs` — 全部 55 个内嵌版本的索引
- `src/data/<模块>.rs` — 单个译本生成的 Rust 数据（例如 `en_kjv.rs`、`zh_cuv_s.rs`、`ar_vandyck.rs`）
- `tools/generated_manifest.json` — 每个译本的数量统计、首/末经文引用和 SHA-256 哈希
- `NOTICE.md` — 每个译本的来源、版权、许可和署名详情
- `LICENSES/` — 第三方许可全文

静态校验仅需 Python 3.10+。不需要 Cargo，不需要 nightly，也不需要等二十分钟的首次构建：

```bash
python tools/verify_generated.py
```

`verify_generated.py` 会对照 `tools/translation_specs.py` 和清单文件检查每个生成模块，
包括书卷顺序、正典归属、章/节编号顺序、元数据、哈希、总量和单文件大小。不需要 Cargo。
说直白点，它就是用来确认“生成出来的圣经还是圣经”的那部分。

本项目以 GitHub 源码形式分发，不发布到 crates.io。内嵌经文数据位于 `src/data/`；
`Cargo.toml` 中的 `publish = false` 用于避免将约 443 MB 的源码树提交到 crate 仓库。
是的，一个装着好几本完整圣经的 crate，并不是 crates.io 意义上的 crate。我们确认过。

## 构建与运行

要求：Rust **1.70 或更新**。没有第三方 crate，没有构建脚本，没有 proc macro，
也没有 `unsafe`。依赖图是一条直线，上面只有一个节点。

```bash
cargo build --release
cargo test
cargo run --release -- languages
```

Cargo 包名是 `rust-rewrite-bible`；库的名称是 `bible_rs`；命令行程序的名称是 `rust-bible`。首次构建慢，因为编译器
要读完 443 MB 源码；第二次构建快，因为编译器也不想再读一遍。

### 命令行命令

| 命令 | 用途 |
| --- | --- |
| `list` | 列出译本，含 ID、语言代码、覆盖范围、许可和标题 |
| `languages` | 列出 41 个语言标签及其译本 ID |
| `books <译本>` | 按旧约/新约分组列出书卷 |
| `read <译本> <引用>` | 阅读一章或一段经文范围 |
| `search <查询>` | 在所选译本中搜索，支持可选过滤 |
| `compare <引用>` | 在所选译本间对照一节经文 |
| `info <译本>` | 显示来源、版权、许可和版本元数据 |
| `stats [译本]` | 显示书卷、章、节、字符和字节统计 |
| `help`、`version` | 显示帮助或版本信息 |

常用选项：

- `--translation <规格>` / `--translations <规格>` — 选择器接受稳定 ID、源 ID、缩写、标题或明确无歧义的语言标签；可重复使用该选项或用逗号分隔
- `--language <语言>` / `--lang <语言>` — 选择语言标签或语言代码；可重复或逗号分隔
- `--coverage full|ot|nt` — 按全书、旧约或新约过滤
- `--testament old|new` — 将 `search` 限制在某一约
- `--case-sensitive` — 使 `search` 区分大小写
- `--limit <n>` — 搜索结果上限（默认 `50`）
- `--` — 终止选项解析，其后的内容一律视为普通文本

退出码：`0` 成功，`2` 用法错误/未知译本/未知引用，`1` 注册表校验或内部错误。

### 命令行示例

```bash
cargo run --release -- list --coverage full
cargo run --release -- languages
cargo run --release -- books zh-cuv-s
cargo run --release -- read en-kjv "John 3:16"
cargo run --release -- read zh-cuv-s 创世记 1
cargo run --release -- read en-kjv John 3:16-18
cargo run --release -- search "in the beginning" --language en --limit 20
cargo run --release -- compare "John 3:16" --translation en-kjv,zh-cuv-s
cargo run --release -- info en-kjv
cargo run --release -- stats en-kjv
```

经文引用支持：

- 英文名和缩写：`John 3:16`、`1 Cor 13:4-7`、`Ps 23`
- 简体和繁体中文书名：`约 3:16`、`創世記 1`
- 规范书卷序号：`43 3:16`（约翰福音是第 43 卷）
- 仅章、单节和节范围形式
- 全角数字、冒号和连字符，如 `约３：１６`
- 对 `read` 而言，译本内出现的本地化书名

最后一条才是麻烦所在：解析器得同时扛住 “John 3:16”、“約翰福音 3:16”、
“約３：１６”，以及用户输入一个只在 55 个版本之一里存在的书名。另一种方案是让
所有用户背下规范书卷 ID。相较之下，写解析器更便宜。

## 库 API

这个 API 刻意做得很无聊。圣经库应该是一个依赖树里最不令人意外的部分，
`bible_rs` 的目标是“第一次就正常”，而不是“报错信息很有戏剧性”。

```rust
use bible_rs::{
    compare_verse, parse_reference, read_verse_range, resolve_translation, search, SearchOptions,
};

fn main() {
    let reference = parse_reference("John 3:16", None).expect("valid reference");
    let verses = read_verse_range("en-kjv", &reference).expect("verse exists");
    println!("{}", verses[0].text);

    let filters: &[&str] = &["en-kjv", "zh-cuv-s"];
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

核心库模块：

- **注册表与元数据：** `translations()`、`resolve_translation()`、`select_translations()`、`list_languages()`、`translations_for_languages()`、`validate()`
- **经文引用：** `parse_reference()`、`parse_reference_for_translation()`、`canonical_book()`、`CANONICAL_BOOKS`
- **阅读与对照：** `read_chapter()`、`read_verse_range()`、`compare_verse()`、`statistics()`
- **搜索：** `search()`、`SearchOptions`、`SearchOptions::new().with_translations(...).limit(...)`、大小写敏感、正典过滤
- **数据模型：** `Translation`、`Book`、`Chapter`、`Verse`、`Coverage`、`Testament`、`LicenseKind`、`TranslationStats`
- **错误类型：** `LookupError`、`ReferenceError`、`BibleError`、`SearchError`

所有内嵌数据都是 `'static` 的，因此返回的引用直接借用编译进程序内的语料，
除摘要、匹配显示文本等自有元数据字符串外不做分配。如果你期待的是 ORM、插件系统
或异步数据库连接池，那这确实是错误的库——而这正是重点。

### 搜索行为

- 简单的子串搜索，不做模糊匹配或词干还原
- 默认不区分大小写，使用 Unicode 小写折叠
- 同时报告经文原文中的字符索引和保留原大小写的匹配子串
- `SearchOptions::new(...)` 默认上限为 50；库中用 `.limit(usize::MAX)` 取消限制，CLI 中用 `--limit`
- 空查询和零上限会返回 `SearchError`
- 库 API 中的空译本列表表示搜索所有译本，因此只有当注册表本身为空时才可能返回 `SearchError::NoTranslations`

搜索引擎就是子串扫描。它不语义化、不向量化、不接模型，也不会凭空编出一节经文。
它能在 KJV 里找到 `God`，在 CUV 里找到 `神`——这就是本 README 愿意承诺的全部
神学洞察力。

## 数据保真与范围

内嵌文本生成自 eBible.org 的 Verse-Per-Line（VPL）档案。生成器是确定性的，
这一点很重要，因为“相信我，文本没改”不能算一种校验策略。

- 保留经文措辞、标点、补词方括号（如 `[be]`）和段落标记（如 `¶`）
- 开头的 `BOOK C:V` 引用前缀被转换为结构化 Rust 字段，而不是在每个字符串里重复
- 仅用于渲染引用前缀的 Unicode 双向控制符被移除；可见字符未做任何改动
- 源版本中明确存在的空节号槽（例如 `en-web` 的路加福音 17:36）按原样保留为空字符串，不填充编造文本
- 本地化书名取自同一版本的 USFM 元数据（`\toc1`，其次 `\toc2`、`\mt1`、`\h`）
- 任何译本都没有被改写、订正或归一化

最后一条就是全部编辑政策：**我们不修圣经**。源版本有空节槽，就保留空节槽；
源版本用 `[be]`，方括号就留着。用 Rust 重写并不等于获得了改写文本的许可。

本项目内嵌的是 **66 卷新教正典**。部分 eBible 包还包含次经；那些书卷属于范围取舍
而被排除，并非被删改。合集中包含一个仅旧约版本（`he-masoretic`）和两个仅新约版本
（`el-byzantine`、`el-sbl`）。正典是争论了几个世纪的问题，本仓库不打算在
pull request 里重新开庭。

## 译本目录

### 语言（41 个标签）

| 语言 | 代码 | 译本数 | 稳定 ID |
| --- | --- | ---: | --- |
| 阿拉伯语 Arabic | `ar` | 2 | `ar-vandyck`, `ar-nav` |
| 阿萨姆语 Assamese | `as` | 1 | `as-irv` |
| 孟加拉语 Bengali | `bn` | 1 | `bn-irv` |
| 缅甸语 Burmese | `my` | 1 | `my-judson` |
| 中文（简体）Chinese (Simplified) | `zh-Hans` | 2 | `zh-cuv-s`, `zh-ccb` |
| 中文（繁体）Chinese (Traditional) | `zh-Hant` | 1 | `zh-cuv-t` |
| 捷克语 Czech | `cs` | 1 | `cs-kralicka1613` |
| 荷兰语 Dutch | `nl` | 1 | `nl-1917` |
| 英语 English | `en` | 3 | `en-kjv`, `en-web`, `en-bsb` |
| 法语 French | `fr` | 2 | `fr-lsg`, `fr-sbl` |
| 德语 German | `de` | 1 | `de-luther1912` |
| 希腊语（通用希腊语）Greek (Koine) | `grc` | 2 | `el-byzantine`, `el-sbl` |
| 古吉拉特语 Gujarati | `gu` | 1 | `gu-irv` |
| 豪萨语 Hausa | `ha` | 1 | `ha-ocb` |
| 希伯来语（圣经）Hebrew (Biblical) | `hbo` | 1 | `he-masoretic` |
| 希伯来语（现代）Hebrew (Modern) | `he` | 1 | `he-modern` |
| 印地语 Hindi | `hi` | 1 | `hi-irv` |
| 伊博语 Igbo | `ig` | 1 | `ig-ocb` |
| 意大利语 Italian | `it` | 2 | `it-diodati1885`, `it-freedom` |
| 日语 Japanese | `ja` | 1 | `ja-freedom` |
| 卡纳达语 Kannada | `kn` | 1 | `kn-irv` |
| 马拉雅拉姆语 Malayalam | `ml` | 1 | `ml-irv` |
| 马拉地语 Marathi | `mr` | 1 | `mr-irv` |
| 尼泊尔语 Nepali | `ne` | 1 | `ne-ulb` |
| 奥里亚语 Odia | `or` | 1 | `or-irv` |
| 波斯语 Persian | `fa` | 1 | `fa-opv` |
| 葡萄牙语（巴西）Portuguese (Brazil) | `pt-BR` | 2 | `pt-bpm`, `pt-bl` |
| 旁遮普语 Punjabi | `pa` | 1 | `pa-irv` |
| 罗马尼亚语（西里尔）Romanian (Cyrillic) | `ro-Cyrl` | 1 | `ro-cornilescu` |
| 俄语 Russian | `ru` | 2 | `ru-synodal`, `ru-freedom` |
| 塞尔维亚语（拉丁）Serbian (Latin) | `sr-Latn` | 2 | `sr-dk`, `sr-nsp` |
| 西班牙语 Spanish | `es` | 3 | `es-rv1909`, `es-bll`, `es-nbv` |
| 斯瓦希里语 Swahili | `sw` | 2 | `sw-onmm`, `sw-ulb` |
| 他加禄语 Tagalog | `tl` | 1 | `tl-ulb` |
| 泰米尔语 Tamil | `ta` | 1 | `ta-irv` |
| 泰卢固语 Telugu | `te` | 1 | `te-irv` |
| 泰语 Thai | `th` | 1 | `th-freedom` |
| 乌克兰语 Ukrainian | `uk` | 2 | `uk-kulish`, `uk-freedom` |
| 乌尔都语 Urdu | `ur` | 1 | `ur-ucv` |
| 越南语 Vietnamese | `vi` | 1 | `vi-1934` |
| 约鲁巴语 Yoruba | `yo` | 1 | `yo-ocb` |

<details>
<summary><strong>全部 55 个译本（稳定 ID、版本、覆盖范围、许可）</strong></summary>

| 稳定 ID | 语言 | 版本 | 覆盖范围 | 许可 |
| --- | --- | --- | --- | --- |
| `zh-cuv-s` | 简体中文 | 新标点和合本（Chinese Union Version, Simplified） | 全书（66 卷） | 公有领域 |
| `zh-cuv-t` | 繁體中文 | 新標點和合本（Chinese Union Version, Traditional） | 全书（66 卷） | 公有领域 |
| `zh-ccb` | 简体中文 | 圣经当代译本（Biblica® Open Chinese Contemporary Bible） | 全书（66 卷） | CC BY-SA 4.0 |
| `en-kjv` | English | 钦定版圣经（King James Version, 1769） | 全书（66 卷） | 公有领域 |
| `en-web` | English | 世界英文圣经（World English Bible） | 全书（66 卷） | 公有领域 |
| `en-bsb` | English | 布氏标准圣经（Berean Standard Bible） | 全书（66 卷） | 公有领域 |
| `es-rv1909` | Español |  Reina-Valera 1909 | 全书（66 卷） | 公有领域 |
| `fr-lsg` | Français | Louis Segond 1910 | 全书（66 卷） | 公有领域 |
| `de-luther1912` | Deutsch | 路德圣经 1912（Luther Bible 1912） | 全书（66 卷） | 公有领域 |
| `pt-bpm` | Português (Brasil) | Bíblia Portuguesa Mundial | 全书（66 卷） | 公有领域 |
| `ru-synodal` | Русский | 俄语会众译本（Russian Synodal Translation） | 全书（66 卷） | 公有领域 |
| `ar-vandyck` | العربية | 范迪克阿拉伯语圣经（Arabic Van Dyck Bible） | 全书（66 卷） | 公有领域 |
| `ar-nav` | العربية | 新阿拉伯语译本（Biblica® Open New Arabic Version） | 全书（66 卷） | CC BY-SA 4.0 |
| `it-diodati1885` | Italiano | 迪奥达蒂圣经 1885（Diodati Bible 1885） | 全书（66 卷） | 公有领域 |
| `nl-1917` | Nederlands | 荷兰语圣经 1917（Dutch Bible 1917） | 全书（66 卷） | 公有领域 |
| `cs-kralicka1613` | Čeština | 克拉洛维采圣经 1613（Bible Kralická 1613） | 全书（66 卷） | 公有领域 |
| `ja-freedom` | 日本語 | 日语自由圣经（Japanese Freedom Bible） | 全书（66 卷） | 公有领域 |
| `fa-opv` | فارسی | 古波斯语译本（Old Persian Version） | 全书（66 卷） | 公有领域 |
| `sr-dk` | Srpski（拉丁） | 丹契奇–卡拉季奇塞尔维亚圣经（Daničić–Karadžić） | 全书（66 卷） | 公有领域 |
| `uk-kulish` | Українська | 库利什–普卢伊乌克兰圣经（Kulish–Puluy） | 全书（66 卷） | 公有领域 |
| `vi-1934` | Tiếng Việt | 越南语圣经（Cadman，1934） | 全书（66 卷） | 公有领域 |
| `ro-cornilescu` | Română（西里尔） | 科尔内列斯库罗马尼亚圣经 1924（西里尔） | 全书（66 卷） | 公有领域 |
| `th-freedom` | ไทย | 泰语自由圣经（Thai Freedom Bible） | 全书（66 卷） | 公有领域 |
| `my-judson` | မြန်မာ | 缅甸朱德森圣经 1840（Judson Bible 1840） | 全书（66 卷） | 公有领域 |
| `hi-irv` | हिन्दी | 印度修订译本（印地语，Indian Revised Version） | 全书（66 卷） | CC BY-SA 4.0 |
| `bn-irv` | বাংলা | 印度修订译本（孟加拉语，Indian Revised Version） | 全书（66 卷） | CC BY-SA 4.0 |
| `ta-irv` | தமிழ் | 印度修订译本（泰米尔语，Indian Revised Version） | 全书（66 卷） | CC BY-SA 4.0 |
| `te-irv` | తెలుగు | 印度修订译本（泰卢固语，Indian Revised Version） | 全书（66 卷） | CC BY-SA 4.0 |
| `ur-ucv` | اردو | 乌尔都语当代译本（Biblica® Open Urdu Contemporary Version） | 全书（66 卷） | CC BY-SA 4.0 |
| `tl-ulb` | Tagalog | 他加禄语直译圣经（Tagalog Unlocked Literal Bible） | 全书（66 卷） | CC BY-SA 4.0 |
| `sw-onmm` | Kiswahili | 斯瓦希里语圣经（Biblica® Open Swahili Neno: Maandiko Matakatifu） | 全书（66 卷） | CC BY-SA 4.0 |
| `ne-ulb` | नेपाली | 尼泊尔语直译圣经（Nepali Unlocked Literal Bible） | 全书（66 卷） | CC BY-SA 4.0 |
| `as-irv` | অসমীয়া | 印度修订译本（阿萨姆语，Indian Revised Version） | 全书（66 卷） | CC BY-SA 4.0 |
| `gu-irv` | ગુજરાતી | 印度修订译本（古吉拉特语，Indian Revised Version） | 全书（66 卷） | CC BY-SA 4.0 |
| `ig-ocb` | Igbo | 伊博语当代圣经（Biblica® Open Igbo Contemporary Bible） | 全书（66 卷） | CC BY-SA 4.0 |
| `kn-irv` | ಕನ್ನಡ | 印度修订译本（卡纳达语，Indian Revised Version） | 全书（66 卷） | CC BY-SA 4.0 |
| `ml-irv` | മലയാളം | 印度修订译本（马拉雅拉姆语，Indian Revised Version） | 全书（66 卷） | CC BY-SA 4.0 |
| `mr-irv` | मराठी | 印度修订译本（马拉地语，Indian Revised Version） | 全书（66 卷） | CC BY-SA 4.0 |
| `or-irv` | ଓଡ଼ିଆ | 印度修订译本（奥里亚语，Indian Revised Version） | 全书（66 卷） | CC BY-SA 4.0 |
| `pa-irv` | ਪੰਜਾਬੀ | 印度修订译本（旁遮普语，Indian Revised Version） | 全书（66 卷） | CC BY-SA 4.0 |
| `yo-ocb` | Yorùbá | 约鲁巴语当代圣经（Biblica® Open Yoruba Contemporary Bible） | 全书（66 卷） | CC BY-SA 4.0 |
| `pt-bl` | Português (Brasil) | 自由圣经（Bíblia Livre，巴西葡萄牙语） | 全书（66 卷） | CC BY 3.0 Brazil |
| `ru-freedom` | Русский | 俄语自由圣经（Russian Freedom Bible） | 全书（66 卷） | 公有领域 |
| `es-bll` | Español | 拉丁美洲自由圣经（Biblia Libre Latinoamericana） | 全书（66 卷） | 公有领域 |
| `fr-sbl` | Français | 世界自由圣经（Sainte Bible Libre pour le monde） | 全书（66 卷） | 公有领域 |
| `it-freedom` | Italiano | 意大利语自由圣经（Bibbia della libertà italiana） | 全书（66 卷） | 公有领域 |
| `uk-freedom` | Українська | 乌克兰语自由圣经（Ukrainian Freedom Bible） | 全书（66 卷） | 公有领域 |
| `sw-ulb` | Kiswahili | 斯瓦希里语直译圣经（Swahili Unlocked Literal Bible） | 全书（66 卷） | CC BY-SA 4.0 |
| `es-nbv` | Español | 新生命圣经（Biblica® Open Nueva Biblia Viva） | 全书（66 卷） | CC BY-SA 4.0 |
| `sr-nsp` | Srpski（拉丁） | 新塞尔维亚译本（Biblica® Novi srpski prevod，拉丁） | 全书（66 卷） | CC BY-SA 4.0 |
| `ha-ocb` | Hausa | 豪萨语当代圣经（Biblica® Open Hausa Contemporary Bible） | 全书（66 卷） | CC BY-SA 4.0 |
| `he-modern` | עברית（现代） | 现代希伯来语圣经（Delitzsch） | 全书（66 卷） | 公有领域 |
| `he-masoretic` | עברית（圣经） | 马索拉文本（古希伯来语） | 旧约（39 卷） | 公有领域 |
| `el-byzantine` | Ελληνικά | 拜占庭希腊文新约（1904） | 新约（27 卷） | 公有领域 |
| `el-sbl` | Ελληνικά | SBL 希腊文新约 | 新约（27 卷） | CC BY 4.0 |

</details>

模块名将 `-` 替换为 `_`：例如 `zh-cuv-s` 位于 `src/data/zh_cuv_s.rs`。

## 许可与署名

`LICENSE` 中的 **MITNC-1.0 许可**仅适用于 Rust 程序代码、构建/校验工具和项目原创文档，
**不适用**于圣经文本。这里就是“直接糊个 MIT 上去”开始失效的地方。

MITNC-1.0 就是 MIT 加了一条“禁止 Claude”，原文发布于
<https://github.com/the-shop/mitnc>：它不向 Anthropic, PBC、其关联方，
以及为它们运行的自动化系统授予任何权利，包括训练、评测和抓取。它属于
source-available，而不是 OSI 认可的开源许可，因为它歧视了一类接收者。
我们把这句话放在明面上，而不是塞进脚注里。

`LICENSE` 是上游原文，仅按上游要求替换了版权行；`LICENSES/MITNC-1.0.txt` 是未经修改的上游原文。`Cargo.toml` 按上游建议使用 `license-file = "LICENSE"`。

每个圣经文本保留其自身许可：

- **30 个公有领域**版本
- **23 个 CC BY-SA 4.0** 版本
- **1 个 CC BY 4.0** 版本（`el-sbl`）
- **1 个 CC BY 3.0 Brazil** 版本（`pt-bl`）

各译本的来源包、版权声明、署名、商标说明和许可详情请见 [`NOTICE.md`](NOTICE.md)；许可全文见 [`LICENSES/`](LICENSES)：

- `LICENSES/MITNC-1.0.txt`
- `LICENSES/CC-BY-SA-4.0.txt`
- `LICENSES/CC-BY-4.0.txt`
- `LICENSES/CC-BY-3.0-BR.txt`

仓库整体 SPDX 汇总（Cargo 元数据按上游建议使用 `license-file = "LICENSE"`，而不是 `license` 字段）：

`LicenseRef-MITNC-1.0 AND CC-BY-SA-4.0 AND CC-BY-4.0 AND LicenseRef-CC-BY-3.0-BR`

`LicenseRef-CC-BY-3.0-BR` 指 `pt-bl` 使用的知识共享署名 3.0 巴西本地化版本；其法律文本收录在 `LICENSES/CC-BY-3.0-BR.txt`。

重要再分发说明：

- 知识共享（Creative Commons）文本要求署名，修改或改编时须遵守相同方式共享（ShareAlike）条款。
- Biblica® 版本保留其商标和“不得修改作品”的要求；详见 `NOTICE.md` 中的 Biblica 说明。
- KJV 在英国另有王室专利/印刷权说明。
- “World English Bible”名称是 eBible.org 的商标；修改后的文本不得使用该名称。
- 本说明不构成法律意见。任何再分发或衍生作品请核对完整许可文本。

如果你 fork 这个项目去做圣经应用，代码部分是简单的；许可部分才会让你半夜睡不着。
上线前先读 `NOTICE.md`。商标条款不是装饰。

## 重新生成内嵌源码

`src/data/` 中的生成模块是确定性的，并作为源码提交。请勿手工编辑；应更新
`tools/translation_specs.py` 后重新生成。手工修改生成文件，只是给未来制造一个
带宗教主题的合并冲突。

原始 eBible 包因体积大且阅读源码并不需要，故不提交。完整重新生成流程：

1. `tools/translation_specs.py` 所列版本的 VPL 档案，位于 `source-data/ebible_zips/<ebible_id>_vpl.zip`。
2. 用于本地化书名的 USFM 档案，位于 `source-data/usfm_zips/<稳定ID>.zip`（`python tools/extract_book_names.py --write-config` 可写出 URL 列表）。
3. 当 USFM 标题不可用时，使用 `source-data/book_names.json` 中的回退数据。
4. 运行 `python tools/fetch_sources.py` 下载缺失的 VPL 档案；`tools/verify_generated.py` 会依据清单中的 SHA-256 哈希校验生成的经文。
5. 运行 `python tools/extract_book_names.py --extract`。
6. 运行 `python tools/generate_rust.py`（全部版本）或 `--translations id1,id2`（子集）。完整运行会更新 `src/data/mod.rs` 和 `tools/generated_manifest.json`。
7. 运行 `python tools/build_notice.py` 和 `python tools/verify_generated.py`。
8. 如有 Rust 工具链，运行 `cargo test`。

`tools/generated_manifest.json` 记录数量、每卷经文序列的 SHA-256 哈希、首/末引用和总量。`tools/verify_generated.py` 无需编译 Rust 即可做静态校验。

工具链就是 Python 加一个 zip 文件。它不炫技，但它可复现。这是两种不同的品质，
本项目选了后者。

## 仓库结构

```text
src/
  lib.rs               公共库 API 与阅读/对照辅助函数
  model.rs             静态数据模型与统计
  reference.rs         规范书卷、别名和经文引用解析
  registry.rs          译本查找、过滤、语言摘要、校验
  search.rs            Unicode 感知的子串搜索
  main.rs              rust-bible 命令行
  data/
    mod.rs             全部 55 个数据模块
    *.rs               生成的经文数据
tests/
  integration.rs       库集成测试
tools/
  translation_specs.py 每个译本的策展元数据
  fetch_sources.py      VPL 档案下载器
  generate_rust.py     确定性 VPL 到 Rust 生成器
  extract_book_names.py USFM 书名提取
  build_notice.py      从相同元数据生成 NOTICE.md
  verify_generated.py  静态数据校验
  validate_ebible.py   已下载 VPL 档案的诊断报告
  generated_manifest.json
LICENSES/              第三方许可文本
NOTICE.md              署名与许可详情
```

## 贡献、安全与行为准则

- [`CONTRIBUTING.md`](CONTRIBUTING.md) / [`CONTRIBUTING.zh-CN.md`](CONTRIBUTING.zh-CN.md) / [`CONTRIBUTING.zh-TW.md`](CONTRIBUTING.zh-TW.md)
- [`SECURITY.md`](SECURITY.md)
- [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md)

在提出大型结构性改动或新增译本之前，请先开 issue，以便先审查许可和来源核验。

新增译本不是把文本粘进一个新模块就完事。它需要来源包、许可、署名和生成的哈希。
“网上看到的”不构成来源链。

## 常见问题

**阅读圣经数据需要编译吗？**
不需要。文本就是 `src/data/` 下的普通 Rust 源码，静态校验工具无需 Rust 即可运行。

**这是把圣经翻译成 Rust 编程语言吗？**
不是。Rust 是存储和查询的实现语言；经文仍以 41 个人类语言标签呈现。

**那到底为什么要用 Rust 重写？**
因为互联网要求来一次 Rust 重写，而这是危害最小的一种。文本没变，变的只是访问层。

**包含旧约和新约吗？**
包含。52 个版本同时含两约（各 66 卷），另有马索拉希伯来文旧约和两个希腊文新约。

**为什么有些经文条目是空的？**
少数源 VPL 文件包含明确编号的空节槽，表示该版本省略了某些经文。这些槽按原样保留，而不是填充编造文本。

**包含次经（两约之间的书卷）吗？**
不包含。本仓库有意只内嵌 66 卷新教正典。部分源包含有额外书卷，属于范围取舍而排除。

**这算生产可用吗？**
数据经过校验，代码没有第三方依赖，构建就是普通 `cargo`。这算不算“生产可用”，
取决于你对“生产”的定义。至少它已经“README 可用”。

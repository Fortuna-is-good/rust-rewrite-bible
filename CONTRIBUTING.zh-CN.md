# 为 rust-rewrite-bible 做贡献

感谢你帮助改进 **rust-rewrite-bible**（Rust 重写圣经）。这是一个无第三方依赖的 Rust 库（`bible_rs`）和命令行阅读器（`rust-bible`），以静态 Rust 源码数据的形式内置了 **55 个圣经译本**，覆盖 **41 个语言标签**。当前合集包括 30 个公有领域译本、23 个 CC BY-SA 4.0 译本、1 个 CC BY 4.0 译本和 1 个 CC BY 3.0 Brazil 译本：其中 52 个为包含 66 卷书的完整圣经，1 个为旧约，2 个为新约。

我们欢迎各类贡献：缺陷报告、解析器／经文引用／搜索／CLI 修复、工具改进、文档、经核实的元数据更正，以及许可合规的新译本。参与本项目即表示你同意遵守[行为准则](CODE_OF_CONDUCT.md)。如发现安全漏洞，请勿公开提交议题；请遵循 [SECURITY.md](SECURITY.md)。

## 项目结构与纯源码状态

- `src/lib.rs`、`src/model.rs`、`src/reference.rs`、`src/registry.rs`、`src/search.rs` 和 `src/main.rs` — 手写的 Rust 库、经文引用解析器、搜索、注册表与 CLI。
- `src/data/*.rs` 和 `src/data/mod.rs` — 生成的 Rust 模块，包含内置译本及其元数据。请勿手动编辑这些文件。
- `tools/translation_specs.py` — 每个译本的整理元数据（稳定 ID、eBible 来源 ID、语言、标题、许可、版权、覆盖范围与备注）。
- `tools/generate_rust.py` — 根据 eBible 逐节版（Verse Per Line，VPL）压缩包生成 `src/data/*.rs`、`src/data/mod.rs` 和 `tools/generated_manifest.json`。
- `tools/extract_book_names.py` — 从 eBible USFM 压缩包中提取各译本本地化的书卷名称。
- `tools/build_notice.py` — 根据 `tools/translation_specs.py` 和生成的清单重新生成 [NOTICE.md](NOTICE.md)。
- `tools/verify_generated.py` — 仅依赖 Python 的静态校验，用于检查生成的数据与清单，无需 Rust 工具链。
- `tools/validate_ebible.py` — 对已下载的 eBible VPL 压缩包生成诊断报告。
- `tests/integration.rs` — 面向该库的 Rust 集成测试。
- `LICENSE`、`LICENSES/` 和 `NOTICE.md` — 许可、署名与逐译本声明。

**纯源码交付。** 本仓库以纯源码（source-only）形式维护。项目所有者不要求提供编译产物，`target/` 等构建输出也被 git 忽略。请不要假定仓库中已提交编译好的二进制文件或其他构建产物。`source-data/` 下下载的压缩包及工作文件、Python 缓存、Python 字节码和操作系统元数据文件同样被 git 忽略（见 `.gitignore`）；请勿提交它们。相反，`tools/generated_manifest.json`（各译本的统计数、SHA-256 摘要及总计）属于受版本跟踪的生成产物；数据变化时应重新生成并提交，切勿手动编辑。

**工具链说明。** 当前用于维护本仓库的环境**没有安装 Rust 工具链**，内置数据直接以 Rust 源码文件形式生成。Python 3.10 或更高版本（仅使用标准库）即可完成生成与校验流程。如果你有 Rust 工具链，请运行下文所述的 Rust 检查；除非你确实运行过，否则不要声称测试、格式化或构建已通过。

## 许可边界

- [LICENSE](LICENSE) 中的 MITNC-1.0 许可**仅**适用于 Rust 程序代码、构建与校验工具以及项目原创文档。向这些部分提交贡献，即表示你同意以 MITNC-1.0 授权你的贡献，除非你明确声明其他许可。MITNC-1.0 是 MIT 加一条“禁止 Claude”条款：不向 Anthropic, PBC、其关联方，以及为它们运行的自动化系统授予任何权利。它属于 **source-available，而非 OSI 认可的开源许可**，因为它歧视了一类接收者。
- MITNC-1.0 许可**不**适用于任何圣经经文。每个内置译本都保留自己的许可，记录在 `src/data/` 的元数据、[NOTICE.md](NOTICE.md) 以及 [LICENSES/](LICENSES/) 下的完整许可文本中：
  - 公有领域（Public Domain）：30 个译本
  - CC BY-SA 4.0：23 个译本
  - CC BY 4.0：1 个译本
  - CC BY 3.0 Brazil：1 个译本
- 公有领域文本不受版权保护。知识共享（Creative Commons）文本仍按原许可分发。部分译本还附带商标或地区性声明，包括 Biblica 商标及不得修改作品的要求、World English Bible 商标，以及英王钦定本（King James Version）在英国受王室专利限制的说明。请尊重每个译本的 `copyright`、`license_note` 和 `NOTICE.md` 条款。
- 切勿加入来自保留所有权利、许可不兼容或许可不明的译本的经文，也切勿从其他译本引入措辞来“修正”已内置的译本。不得删除或篡改版权、署名、许可或商标声明。
- 内置文本来自 eBible.org 的 VPL 压缩包。经文措辞、标点、方括号中补充的词（如 `[be]`）以及段落标记（如 `¶`）均原样保留。仅做以下结构性处理：
  1. 将每节前的 `BOOK C:V` 引用前缀转换为结构化的 Rust 数据，而不是在每个字符串中重复；
  2. 移除上游仅用于显示引用前缀的 Unicode 双向控制字符，不改变任何可见字符；
  3. 源文件中存在的空节号占位（即该译本省略的经文，例如 `en-web` 中的 Luke 17:36）保留为空字符串，而不是填入臆造文本；
  4. 本地化书卷名称取自同一译本的 USFM 元数据（依次为 `\toc1`、`\toc2`、`\mt1`、`\h`）。

任何译本都不会被改写、纠错或规范化。

## 报告问题

请先搜索已有议题，然后在仓库的 GitHub 议题区提交。对于较大的结构性改动，请先提交议题讨论设计方案，再开始编写代码。请包含：

- 你期望的结果与实际发生的结果；
- 受影响的稳定译本 ID（例如 `en-kjv` 或 `zh-cuv-s`）、相关命令或库调用；如适用，请给出具体的 `书卷缩写 章:节`；
- 你的运行平台；若涉及构建或运行问题，请附上 `rustc --version` 的输出；
- 尽可能小的复现示例。请勿粘贴整章或大量受版权保护的段落，只引用定位问题所需的最少内容。

缺陷、文档缺漏、工具问题和元数据疑问请使用议题反馈。安全漏洞请按 [SECURITY.md](SECURITY.md) 私下报告，不要公开提交议题。权利人如有署名或下架请求，请通过仓库的 GitHub 渠道私下联系维护者，而不要在公开议题中发布。

## 提出经文或元数据更正

请区分我们转换环节的问题与上游文本本身的问题：

- **转换或生成器缺陷。** 如果我们的输出未能忠实对应上游 eBible VPL 压缩包（节号占位缺失或多余、Unicode 损坏、书卷顺序或本地化书名错误、数量不匹配、稳定 ID 错误，或元数据与 `tools/translation_specs.py` 不一致），请提交议题或拉取请求。请注明上游压缩包地址（`https://ebible.org/Scriptures/<ebible_id>_vpl.zip` 或其 `_about.htm`）、受影响的稳定 ID 和具体经节。应修复生成器或 specs 后重新生成，切勿手动修改 `src/data/*.rs`。
- **上游措辞、标点或分节。** 内置文本逐字保留自 eBible.org，不由我们改写。如果上游文本有误，请向 eBible.org 或原权利人反馈。若上游发布了更正版本，可提议基于更新后的压缩包重新生成。任何并非逐字来自上游的改动都需要维护者与许可审查；对于 CC BY-SA 4.0 文本，改动必须遵守署名和相同方式共享（ShareAlike）条款；对于 Biblica 文本，必须遵循 [NOTICE.md](NOTICE.md) 中关于商标和不得修改作品的要求。
- **元数据或署名更正。** 请在 `tools/translation_specs.py` 中提出修改（当 NOTICE 中的署名需要调整时，也请修改 `tools/build_notice.py` 中的 `ATTRIBUTIONS`），并提供可核实的依据：压缩包内的 `_about.htm`、eBible.org 目录页或出版方的许可页面。请附上确切的来源 URL 以及引用的许可或版权行，然后重新生成数据和 [NOTICE.md](NOTICE.md)，不要直接编辑生成文件。
- **不得从其他译本复制内容。** 更正必须来自同一译本的上游来源或其权利人。在议题或拉取请求中复制受版权保护的译文不可接受；为说明问题所必需的简短摘录除外。

## 新增译本

只有当来源与许可均可核实、且维护者已完成许可审核时，新译本才会被接受。在投入大量精力提交拉取请求之前，请先提交提议议题，以便维护者确认资格并避免重复版本。

### 来源要求

- 在 `https://ebible.org/Scriptures/<ebible_id>_vpl.zip` 提供可公开访问的 eBible.org 逐节版（VPL）压缩包。`ebible_id` 记录在 `tools/translation_specs.py` 中，并作为 `source_id` 和 `source_url` 内嵌。
- VPL 压缩包中必须恰好包含一个 `*_vpl.txt` 文件。在所声明覆盖范围内，每个非空行都必须是可解析的 VPL 引用加经文文本。未知书卷代码、重复经节、空章、缺失书卷、不支持的控制字符（`\x00`、`\r`、`\n`）、无法解析的行，或超出 1–65535 范围的章号／节号，都会导致生成失败。
- 覆盖范围必须与内容及本项目的正典范围相符：
  - `FullBible`：66 卷（39 卷旧约和 27 卷新约），1,189 章；
  - `OldTestament`：39 卷，929 章；
  - `NewTestament`：27 卷，260 章。
- 即使来源压缩包包含次经（deuterocanonical books），本项目也只内置 66 卷新教正典；这是项目范围的决定，而非对文本的修改。不得在声明的覆盖范围之外擅自增删书卷。
- 本地化书卷名称从 `https://ebible.org/Scriptures/<ebible_id>_usfm.zip` 的 USFM 压缩包中提取，并在本地保存为 `source-data/usfm_zips/<project_id>.zip`（`project_id` 即稳定 ID）。如果没有可用的 USFM 压缩包，可在 `tools/extract_book_names.py` 中添加经核实的回退映射，但每个预期书卷都必须能解析到该版本自身的本地化名称。

### 许可准入审核

每个译本在纳入之前都必须通过维护者的许可审核。当前可接受的 `LicenseKind` 仅限于：

| `LicenseKind` | 可接受的许可 |
| --- | --- |
| `PublicDomain` | 公有领域，或 CC0／公有领域贡献 |
| `CcBy4_0` | CC BY 4.0 |
| `CcBy3_0` | CC BY 3.0 Brazil |
| `CcBySa4_0` | CC BY-SA 4.0 |

以任何其他条款发布的译本（包括非商业性使用 NonCommercial、禁止演绎 NoDerivatives、保留所有权利，或许可不清晰、相互冲突）均不予接受。未经维护者事先批准，不得新增 `LicenseKind` 变体：这需要法律审查，并同步更新 `src/model.rs`、`LICENSE_NOTES`、`LICENSE_LABELS`、`LICENSES/`、`NOTICE.md` 以及校验中的数量断言。

你的提议和拉取请求必须包含可核实的许可依据：

- 指向 eBible.org 压缩包或其 `_about.htm` 的链接，以及出版方的许可声明；
- 要写入 `copyright` 并在 `NOTICE.md` 中列出的确切版权或署名行；
- 确认允许以源码形式再分发，以及是否允许修改（本项目按未修改原文内置文本）；
- 任何需要体现在 `note`、`license_note`、`ATTRIBUTIONS` 或 `NOTICE.md` 中的商标、相同方式共享、署名或地区性限制。

对于 CC BY-SA 4.0 文本和源自 Biblica 的作品，请在 [NOTICE.md](NOTICE.md) 中保留所要求的商标声明和未修改作品声明。对于 CC BY 文本，请提供适当署名及许可链接。如有疑问，请在提议议题中询问，再提交拉取请求。

### 稳定 ID 与元数据规则

每个译本都需要一个唯一且永久的稳定 ID。ID 会出现在 CLI、库查询、生成的文件名和模块名、`NOTICE.md` 以及下游用户脚本中，因此 ID 一旦发布，**绝不可重命名或重复使用**。

- 仅使用小写 ASCII 字母、数字和连字符，格式为 `[a-z0-9]+(-[a-z0-9]+)+`。
- 以与 `language_code` 一致的主要语言子标签开头（例如 `en-kjv`、`zh-cuv-s`、`pt-bl`、`sr-nsp`、`he-masoretic` 或 `el-sbl`）。加上简短且能区分版本的后缀；仅在需要区分文字或版本时增加额外片段（例如 `zh-cuv-s` 与 `zh-cuv-t`）。
- ID 中不得使用下划线、空格、大写字母，也不得以数字开头。Rust 模块名按 `id.replace("-", "_")` 自动派生（例如 `en-kjv` 对应 `src/data/en_kjv.rs`），因此替换后的名称必须是合法的模块标识符。
- ID 不得与 `tools/translation_specs.py` 中已有的 `id`、派生的 `module` 或 `ebible_id`（`source_id`）重复。
- 请准确、非空地填写每个 `spec(...)` 字段：
  - `id`、`ebible_id`（与 eBible.org 压缩包名称一致）以及自动派生的 `module`；
  - `language_code`（BCP 47 风格标签，如 `en`、`zh-Hans`、`pt-BR`、`sr-Latn` 或 `grc`）、本地化的 `language_name` 和英文 `language_name_en`；
  - 本地化的 `title`、英文 `title_en`、`abbreviation` 和 `year`（使用来源版本年份；仅当来源本身是草案时才用 `draft`）；
  - `license`（上述通过审核的值之一）、`copyright`（确切的署名行）、可选的 `note` 和 `coverage`（`FullBible`、`OldTestament` 或 `NewTestament`）。
- 若要新增的版本归入已有语言标签，请复用该标签完全相同的 `language_code` 和 `language_name_en`；`list_languages` 按这两个字段分组。新增语言标签时，需要提供准确的本地化名称和英文名称。

### 新增译本的步骤

1. **提议**：在议题中说明该译本的 eBible ID、覆盖范围、许可依据、署名信息和建议的稳定 ID。
2. **添加 spec**：使用 `spec(...)` 辅助函数，将条目加入 `tools/translation_specs.py` 的 `TRANSLATIONS`。如果该译本需要特定署名，请在 `tools/build_notice.py` 的 `ATTRIBUTIONS` 中添加。
3. **登记书名提取**：在 `tools/extract_book_names.py` 的 `TRANSLATIONS` 列表中添加由 `ebible_id`、`project_id` 和预期覆盖范围组成的元组，并在本地放置 USFM 压缩包，或添加经核实的回退名称。
4. **下载来源压缩包**到被 git 忽略的 `source-data/` 目录：
   - `source-data/ebible_zips/<ebible_id>_vpl.zip`
   - `source-data/usfm_zips/<project_id>.zip`（用于本地化书卷名称）
   `source-data/book_names.json` 是 `tools/extract_book_names.py` 读取的本地回退目录。
5. **在仓库根目录本地生成**：

   ```sh
   python tools/extract_book_names.py
   python tools/generate_rust.py
   python tools/build_notice.py
   python tools/verify_generated.py
   ```

   完整运行 `generate_rust.py` 会写入 `src/data/*.rs`、`src/data/mod.rs` 和 `tools/generated_manifest.json`；这三部分都是受版本跟踪的生成产物，发生变化时应一并提交。`build_notice.py` 会读取该清单并重写 `NOTICE.md`。如果只想快速重新生成指定模块，可运行 `python tools/generate_rust.py --translations <id>[,<id>...]`，它只写出这些模块，不会更新 `src/data/mod.rs` 或清单；完整运行时也可使用 `--no-mod` 跳过重写这两者。最后仍应执行一次完整生成。
6. **有意识地更新数量断言。** 目前 `tools/verify_generated.py`、`tools/build_notice.py` 和 `tests/integration.rs` 中断言了 55 个译本、41 个语言标签、覆盖范围分布（52 个完整圣经／1 个旧约／2 个新约）以及许可分布（30 个公有领域／23 个 CC BY-SA 4.0／1 个 CC BY 4.0／1 个 CC BY 3.0 Brazil）。新增译本时，需要同步更新这些总数及任何文档中的汇总数字；不得削弱这些检查。
7. **只提交预期内的源码改动**：更新后的 `tools/` 源码、新生成的 `src/data/<module>.rs`、更新后的 `src/data/mod.rs`、重新生成的 `tools/generated_manifest.json` 和 `NOTICE.md`、数量断言更新，以及测试或文档。请勿提交 `source-data/`、`target/`、`tools/__pycache__/`、Python 字节码或操作系统元数据文件。

## 生成与校验流程

这些 Python 脚本仅使用标准库，并应从仓库根目录运行（脚本会相对自身位置解析路径）。脚本不会下载任何内容；请先把 eBible 压缩包放入被 git 忽略的 `source-data/` 目录树中。

```sh
# 可选：检查已下载的 VPL 压缩包（检查全部，或指定 eBible ID）
python tools/validate_ebible.py
python tools/validate_ebible.py engwebp

# 重建本地化书卷名称映射（需要 USFM 压缩包和回退目录）；
# 使用 --write-config 仅写出本地 USFM 下载列表，使用 --extract 重建映射
python tools/extract_book_names.py

# 重新生成所有 Rust 数据模块、src/data/mod.rs 和 tools/generated_manifest.json
python tools/generate_rust.py

# 根据 translation_specs.py 和 generated_manifest.json 重新生成 NOTICE.md
python tools/build_notice.py

# 对生成数据、元数据、清单和数量进行静态校验（无需 Rust）
python tools/verify_generated.py
```

- `tools/verify_generated.py` 会检查：`src/data/mod.rs` 是否严格按 specs 顺序列出模块；每个模块是否可解析，并在每个内嵌元数据字段上与 `tools/translation_specs.py` 一致；每个译本的 SHA-256 摘要和统计数是否与 `tools/generated_manifest.json` 一致；章数总计以及许可／覆盖范围分布是否精确；是否有模块接近 GitHub 的 100 MB 文件上限（达到 95,000,000 字节即判失败）；以及是否残留占位标记。任何改动生成数据的拉取请求都必须通过该检查，并包含重新生成的 `tools/generated_manifest.json`。
- 如果缺少 `tools/generated_manifest.json`，或其中缺少某个译本，`tools/build_notice.py` 会失败。重建 `NOTICE.md` 之前，请始终先运行完整的生成流程。
- 请以 `tools/translation_specs.py` 和 `tools/build_notice.py` 为唯一事实来源。切勿手动编辑 `NOTICE.md`、`src/data/mod.rs` 或 `src/data/*.rs`；每个生成模块开头都有生成文件头，且 `verify_generated.py` 会强制校验一致性。

## Rust 格式化与测试

在有 Rust 工具链可用时，请注意：本 crate 面向 Rust 1.70（2021 edition），并且有意保持零第三方依赖。请勿添加第三方依赖。`src/lib.rs` 声明了 `#![forbid(unsafe_code)]` 和 `#![deny(missing_debug_implementations)]`，因此新的公开类型必须实现 `Debug`，且不得引入 `unsafe` 代码。

在仓库根目录运行：

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

- `cargo test` 会运行 `tests/integration.rs` 中的集成测试套件，覆盖注册表与语言数量、覆盖范围与许可分布、书卷／章／节查询、经文引用解析、对比、统计、搜索、元数据完整性，以及空节占位的保留。
- 已提交的生成模块带有 `#![allow(clippy::all)]`；不要依赖它来压制手写代码中的 clippy 告警。
- 如果你无法运行 Rust 检查（例如当前环境没有 Rust 工具链），请在拉取请求描述中明确说明，并列出实际运行过的 Python 检查。切勿声称未运行的检查已通过。
- 改动手写 Rust 行为时，请新增或更新测试。对于生成数据的改动，请依靠 `tools/verify_generated.py`，并注明预期数量的变化。

## 拉取请求（PR）检查清单

- [ ] 改动聚焦，并关联相应议题，或清楚说明了理由。
- [ ] 遵守许可边界：未加入未经审核或条款不兼容／不清晰的文本，未手动编辑内置圣经文本，也未从其他译本引入内容；版权、署名和商标声明保持完整。
- [ ] 生成文件均由工具产出，而非手动编辑；`src/data/*.rs`、`src/data/mod.rs`、`tools/generated_manifest.json` 和 `NOTICE.md` 与 `tools/translation_specs.py` 保持同步。
- [ ] 如果改动了生成数据、specs 或工具，`python tools/verify_generated.py` 已通过，或拉取请求中说明了为何无法在本地运行。
- [ ] 新增译本时：包含可核实的 eBible VPL 来源、经审核的许可依据、准确的版权与署名、唯一的稳定 ID、本地化书卷名称，以及更新后的数量断言与测试。
- [ ] 如果改动了手写 Rust 代码，在有工具链时已运行 `cargo fmt --all -- --check`、`cargo clippy --all-targets -- -D warnings` 和 `cargo test`（或拉取请求已说明未运行）；未引入新依赖，也未使用 `unsafe`。
- [ ] 未提交 `source-data/`、`target/`、`tools/__pycache__/`、Python 字节码和操作系统元数据文件。
- [ ] 我有权提交此贡献，并同意将原创代码、工具和文档贡献按 MITNC-1.0 授权（source-available，非 OSI 认可的开源许可）。

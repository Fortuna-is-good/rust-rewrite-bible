# 為 rust-rewrite-bible 做貢獻

感謝你協助改進 **rust-rewrite-bible**（Rust 重寫聖經）。這是一個零第三方依賴的 Rust 函式庫（`bible_rs`）與命令列讀經器（`rust-bible`），以靜態 Rust 原始碼資料的形式內嵌 **55 個聖經譯本**，覆蓋 **41 個語言標籤**。目前合集包括 30 個公有領域譯本、23 個 CC BY-SA 4.0 譯本、1 個 CC BY 4.0 譯本和 1 個 CC BY 3.0 Brazil 譯本：其中 52 個為包含 66 卷書的完整聖經，1 個為舊約，2 個為新約。

我們歡迎各類貢獻：缺陷報告、解析器／經文引用／搜尋／CLI 修復、工具改進、檔案、經核實的後設資料更正，以及授權合規的新譯本。參與本專案即表示你同意遵守[行為準則](CODE_OF_CONDUCT.md)。如發現安全漏洞，請勿公開提交議題；請遵循 [SECURITY.md](SECURITY.md)。

## 專案結構與純原始碼狀態

- `src/lib.rs`、`src/model.rs`、`src/reference.rs`、`src/registry.rs`、`src/search.rs` 和 `src/main.rs` — 手寫的 Rust 函式庫、經文引用解析器、搜尋、註冊表與 CLI。
- `src/data/*.rs` 和 `src/data/mod.rs` — 產生的 Rust 模組，包含內嵌譯本及其後設資料。請勿手動編輯這些檔案。
- `tools/translation_specs.py` — 每個譯本的整理後設資料（穩定 ID、eBible 來源 ID、語言、標題、授權、版權、涵蓋範圍與備註）。
- `tools/generate_rust.py` — 根據 eBible 逐節版（Verse Per Line，VPL）壓縮檔產生 `src/data/*.rs`、`src/data/mod.rs` 和 `tools/generated_manifest.json`。
- `tools/extract_book_names.py` — 從 eBible USFM 壓縮檔中提取各譯本本地化的書卷名稱。
- `tools/build_notice.py` — 根據 `tools/translation_specs.py` 和產生的清單重新產生 [NOTICE.md](NOTICE.md)。
- `tools/verify_generated.py` — 僅依賴 Python 的靜態校驗，用於檢查產生的資料與清單，無需 Rust 工具鏈。
- `tools/validate_ebible.py` — 對已下載的 eBible VPL 壓縮檔產生診斷報告。
- `tests/integration.rs` — 面向該函式庫的 Rust 整合測試。
- `LICENSE`、`LICENSES/` 和 `NOTICE.md` — 授權、署名與逐譯本聲明。

**純原始碼交付。** 本儲存庫以純原始碼（source-only）形式維護。專案所有者不要求提供編譯產物，`target/` 等建置輸出也被 git 忽略。請不要假定儲存庫中已提交編譯好的二進位檔或其他建置產物。`source-data/` 下下載的壓縮檔及工作檔案、Python 快取、Python 位元組碼和作業系統中繼資料檔案同樣被 git 忽略（見 `.gitignore`）；請勿提交它們。相反，`tools/generated_manifest.json`（各譯本的統計數、SHA-256 摘要及總計）屬於受版本追蹤的產生輸出；資料變化時應重新產生並提交，切勿手動編輯。

**工具鏈說明。** 目前用於維護本儲存庫的環境**沒有安裝 Rust 工具鏈**，內嵌資料直接以 Rust 原始碼檔案形式產生。Python 3.10 或更新版本（僅使用標準函式庫）即可完成產生與校驗流程。如果你有 Rust 工具鏈，請執行下文所述的 Rust 檢查；除非你確實執行過，否則不要聲稱測試、格式化或建置已通過。

## 授權邊界

- [LICENSE](LICENSE) 中的 MITNC-1.0 授權**僅**適用於 Rust 程式碼、建置與校驗工具以及專案原創檔案。向這些部分提交貢獻，即表示你同意以 MITNC-1.0 授權你的貢獻，除非你明確聲明其他授權。MITNC-1.0 是 MIT 加一條「禁止 Claude」條款：不向 Anthropic, PBC、其關聯方，以及為它們運作的自動化系統授予任何權利。它屬於 **source-available，而非 OSI 認可的開源授權**，因為它歧視了一類接收者。
- MITNC-1.0 授權**不**適用於任何聖經經文。每個內嵌譯本都保留自己的授權，記錄在 `src/data/` 的後設資料、[NOTICE.md](NOTICE.md) 以及 [LICENSES/](LICENSES/) 下的完整授權文字中：
  - 公有領域（Public Domain）：30 個譯本
  - CC BY-SA 4.0：23 個譯本
  - CC BY 4.0：1 個譯本
  - CC BY 3.0 Brazil：1 個譯本
- 公有領域文字不受版權保護。創用CC（Creative Commons）文字仍按原授權分發。部分譯本還附帶商標或地區性聲明，包括 Biblica 商標及不得修改作品的要求、World English Bible 商標，以及英王欽定本（King James Version）在英國受王室專利限制的說明。請尊重每個譯本的 `copyright`、`license_note` 和 `NOTICE.md` 條款。
- 切勿加入來自保留所有權利、授權不相容或授權不明的譯本經文，也切勿從其他譯本引入措辭來「修正」已內嵌的譯本。不得刪除或竄改版權、署名、授權或商標聲明。
- 內嵌文字來自 eBible.org 的 VPL 壓縮檔。經文措辭、標點、方括號中補充的文字（如 `[be]`）以及段落標記（如 `¶`）均原樣保留。僅做以下結構性處理：
  1. 將每節前的 `BOOK C:V` 引用前綴轉換為結構化的 Rust 資料，而不是在每個字串中重複；
  2. 移除上游僅用於顯示引用前綴的 Unicode 雙向控制字元，不改變任何可見字元；
  3. 來源檔案中存在的空節號占位（即該譯本省略的經文，例如 `en-web` 中的 Luke 17:36）保留為空字串，而不是填入臆造文字；
  4. 本地化書卷名稱取自同一譯本的 USFM 後設資料（依次為 `\toc1`、`\toc2`、`\mt1`、`\h`）。

任何譯本都不會被改寫、糾正或正規化。

## 報告問題

請先搜尋已有議題，然後在儲存庫的 GitHub 議題區提交。對於較大的結構性改動，請先提交議題討論設計方案，再開始編寫程式。請包含：

- 你期望的結果與實際發生的結果；
- 受影響的穩定譯本 ID（例如 `en-kjv` 或 `zh-cuv-s`）、相關命令或函式庫呼叫；如適用，請給出具體的 `書卷縮寫 章:節`；
- 你的執行平台；若涉及建置或執行問題，請附上 `rustc --version` 的輸出；
- 盡可能小的重現範例。請勿貼上整章或大量受版權保護的段落，只引用定位問題所需的最少內容。

缺陷、檔案缺漏、工具問題和後設資料疑問請使用議題回饋。安全漏洞請按 [SECURITY.md](SECURITY.md) 私下報告，不要公開提交議題。權利人如有署名或下架請求，請透過儲存庫的 GitHub 管道私下聯繫維護者，而不要在公開議題中發布。

## 提出經文或後設資料更正

請區分我們轉換環節的問題與上游文字本身的問題：

- **轉換或產生器缺陷。** 如果我們的輸出未能忠實對應上游 eBible VPL 壓縮檔（節號占位缺失或過多、Unicode 損壞、書卷順序或本地化書名錯誤、數量不匹配、穩定 ID 錯誤，或後設資料與 `tools/translation_specs.py` 不一致），請提交議題或拉取請求。請註明上游壓縮檔位址（`https://ebible.org/Scriptures/<ebible_id>_vpl.zip` 或其 `_about.htm`）、受影響的穩定 ID 和具體經節。應修復產生器或 specs 後重新產生，切勿手動修改 `src/data/*.rs`。
- **上游措辭、標點或分節。** 內嵌文字逐字保留自 eBible.org，不由我們改寫。如果上游文字有誤，請向 eBible.org 或原權利人回饋。若上游發布了更正版本，可提議基於更新後的壓縮檔重新產生。任何並非逐字來自上游的改動都需要維護者與授權審查；對於 CC BY-SA 4.0 文字，改動必須遵守署名和相同方式共享（ShareAlike）條款；對於 Biblica 文字，必須遵循 [NOTICE.md](NOTICE.md) 中關於商標和不得修改作品的要求。
- **後設資料或署名更正。** 請在 `tools/translation_specs.py` 中提出修改（當 NOTICE 中的署名需要調整時，也請修改 `tools/build_notice.py` 中的 `ATTRIBUTIONS`），並提供可核實的依據：壓縮檔內的 `_about.htm`、eBible.org 目錄頁或出版方的授權頁面。請附上確切來源 URL 以及引用的授權或版權行，然後重新產生資料和 [NOTICE.md](NOTICE.md)，不要直接編輯產生檔案。
- **不得從其他譯本複製內容。** 更正必須來自同一譯本的上游來源或其權利人。在議題或拉取請求中複製受版權保護的譯文不可接受；為說明問題所必需的簡短摘錄除外。

## 新增譯本

只有當來源與授權均可核實、且維護者已完成授權審核時，新譯本才會被接受。在投入大量精力提交拉取請求之前，請先提交提議議題，以便維護者確認資格並避免重複版本。

### 來源要求

- 在 `https://ebible.org/Scriptures/<ebible_id>_vpl.zip` 提供可公開訪問的 eBible.org 逐節版（VPL）壓縮檔。`ebible_id` 記錄在 `tools/translation_specs.py` 中，並作為 `source_id` 和 `source_url` 內嵌。
- VPL 壓縮檔中必須恰好包含一個 `*_vpl.txt` 檔案。在所聲明涵蓋範圍內，每個非空行都必須是可解析的 VPL 引用加經文文字。未知書卷代碼、重複經節、空章、缺失書卷、不支援的控制字元（`\x00`、`\r`、`\n`）、無法解析的行，或超出 1–65535 範圍的章號／節號，都會導致產生失敗。
- 涵蓋範圍必須與內容及本專案的正典範圍相符：
  - `FullBible`：66 卷（39 卷舊約和 27 卷新約），1,189 章；
  - `OldTestament`：39 卷，929 章；
  - `NewTestament`：27 卷，260 章。
- 即使來源壓縮檔包含次經（deuterocanonical books），本專案也只內嵌 66 卷新教正典；這是專案範圍的決定，而非對文字的修改。不得在聲明的涵蓋範圍之外擅自增刪書卷。
- 本地化書卷名稱從 `https://ebible.org/Scriptures/<ebible_id>_usfm.zip` 的 USFM 壓縮檔中提取，並在本地儲存為 `source-data/usfm_zips/<project_id>.zip`（`project_id` 即穩定 ID）。如果沒有可用的 USFM 壓縮檔，可在 `tools/extract_book_names.py` 中新增經核實的回退映射，但每個預期書卷都必須能解析到該版本自身的本地化名稱。

### 授權准入審核

每個譯本在納入之前都必須通過維護者的授權審核。目前可接受的 `LicenseKind` 僅限於：

| `LicenseKind` | 可接受的授權 |
| --- | --- |
| `PublicDomain` | 公有領域，或 CC0／公有領域貢獻 |
| `CcBy4_0` | CC BY 4.0 |
| `CcBy3_0` | CC BY 3.0 Brazil |
| `CcBySa4_0` | CC BY-SA 4.0 |

以任何其他條款發布的譯本（包括非商業性使用 NonCommercial、禁止演繹 NoDerivatives、保留所有權利，或授權不清晰、相互衝突）均不予接受。未經維護者事先批准，不得新增 `LicenseKind` 變體：這需要法律審查，並同步更新 `src/model.rs`、`LICENSE_NOTES`、`LICENSE_LABELS`、`LICENSES/`、`NOTICE.md` 以及校驗中的數量斷言。

你的提議和拉取請求必須包含可核實的授權依據：

- 指向 eBible.org 壓縮檔或其 `_about.htm` 的連結，以及出版方的授權聲明；
- 要寫入 `copyright` 並在 `NOTICE.md` 中列出的確切版權或署名行；
- 確認允許以原始碼形式再散布，以及是否允許修改（本專案按未修改原文內嵌文字）；
- 任何需要體現在 `note`、`license_note`、`ATTRIBUTIONS` 或 `NOTICE.md` 中的商標、相同方式共享、署名或地區性限制。

對於 CC BY-SA 4.0 文字和源自 Biblica 的作品，請在 [NOTICE.md](NOTICE.md) 中保留所要求的商標聲明和未修改作品聲明。對於 CC BY 文字，請提供適當署名及授權連結。如有疑問，請在提議議題中詢問，再提交拉取請求。

### 穩定 ID 與後設資料規則

每個譯本都需要一個唯一且永久的穩定 ID。ID 會出現在 CLI、函式庫查詢、產生的檔案名稱和模組名稱、`NOTICE.md` 以及下游使用者指令碼中，因此 ID 一旦發布，**絕不可重新命名或重複使用**。

- 僅使用小寫 ASCII 字母、數字和連字號，格式為 `[a-z0-9]+(-[a-z0-9]+)+`。
- 以與 `language_code` 一致的主要語言子標籤開頭（例如 `en-kjv`、`zh-cuv-s`、`pt-bl`、`sr-nsp`、`he-masoretic` 或 `el-sbl`）。加上簡短且能區分版本的後綴；僅在需要區分文字或版本時增加額外片段（例如 `zh-cuv-s` 與 `zh-cuv-t`）。
- ID 中不得使用底線、空格、大寫字母，也不得以數字開頭。Rust 模組名稱按 `id.replace("-", "_")` 自動派生（例如 `en-kjv` 對應 `src/data/en_kjv.rs`），因此替換後的名稱必須是合法的模組識別碼。
- ID 不得與 `tools/translation_specs.py` 中已有的 `id`、派生的 `module` 或 `ebible_id`（`source_id`）重複。
- 請準確、非空地填寫每個 `spec(...)` 欄位：
  - `id`、`ebible_id`（與 eBible.org 壓縮檔名稱一致）以及自動派生的 `module`；
  - `language_code`（BCP 47 風格標籤，如 `en`、`zh-Hans`、`pt-BR`、`sr-Latn` 或 `grc`）、本地化的 `language_name` 和英文 `language_name_en`；
  - 本地化的 `title`、英文 `title_en`、`abbreviation` 和 `year`（使用來源版本年份；僅當來源本身是草案時才用 `draft`）；
  - `license`（上述通過審核的值之一）、`copyright`（確切的署名行）、可選的 `note` 和 `coverage`（`FullBible`、`OldTestament` 或 `NewTestament`）。
- 若要新增的版本歸入已有語言標籤，請複用該標籤完全相同的 `language_code` 和 `language_name_en`；`list_languages` 按這兩個欄位分組。新增語言標籤時，需要提供準確的本地化名稱和英文名稱。

### 新增譯本的步驟

1. **提議**：在議題中說明該譯本的 eBible ID、涵蓋範圍、授權依據、署名資訊和建議的穩定 ID。
2. **新增 spec**：使用 `spec(...)` 輔助函式，將條目加入 `tools/translation_specs.py` 的 `TRANSLATIONS`。如果該譯本需要特定署名，請在 `tools/build_notice.py` 的 `ATTRIBUTIONS` 中新增。
3. **登記書名提取**：在 `tools/extract_book_names.py` 的 `TRANSLATIONS` 清單中新增由 `ebible_id`、`project_id` 和預期涵蓋範圍組成的元組，並在本機放置 USFM 壓縮檔，或新增經核實的回退名稱。
4. **下載來源壓縮檔**到被 git 忽略的 `source-data/` 目錄：
   - `source-data/ebible_zips/<ebible_id>_vpl.zip`
   - `source-data/usfm_zips/<project_id>.zip`（用於本地化書卷名稱）
   `source-data/book_names.json` 是 `tools/extract_book_names.py` 讀取的本機回退目錄。
5. **在儲存庫根目錄本機產生**：

   ```sh
   python tools/extract_book_names.py
   python tools/generate_rust.py
   python tools/build_notice.py
   python tools/verify_generated.py
   ```

   完整執行 `generate_rust.py` 會寫入 `src/data/*.rs`、`src/data/mod.rs` 和 `tools/generated_manifest.json`；這三部分都是受版本追蹤的產生輸出，發生變化時應一併提交。`build_notice.py` 會讀取該清單並重寫 `NOTICE.md`。如果只想快速重新產生指定模組，可執行 `python tools/generate_rust.py --translations <id>[,<id>...]`，它只寫出這些模組，不會更新 `src/data/mod.rs` 或清單；完整執行時也可使用 `--no-mod` 跳過重寫這兩者。最後仍應執行一次完整產生。
6. **有意識地更新數量斷言。** 目前 `tools/verify_generated.py`、`tools/build_notice.py` 和 `tests/integration.rs` 中斷言了 55 個譯本、41 個語言標籤、涵蓋範圍分布（52 個完整聖經／1 個舊約／2 個新約）以及授權分布（30 個公有領域／23 個 CC BY-SA 4.0／1 個 CC BY 4.0／1 個 CC BY 3.0 Brazil）。新增譯本時，需要同步更新這些總數及任何檔案中的彙整數字；不得削弱這些檢查。
7. **只提交預期內的原始碼改動**：更新後的 `tools/` 原始碼、新產生的 `src/data/<module>.rs`、更新後的 `src/data/mod.rs`、重新產生的 `tools/generated_manifest.json` 和 `NOTICE.md`、數量斷言更新，以及測試或檔案。請勿提交 `source-data/`、`target/`、`tools/__pycache__/`、Python 位元組碼或作業系統中繼資料檔案。

## 產生與校驗流程

這些 Python 指令碼僅使用標準函式庫，並應從儲存庫根目錄執行（指令碼會相對自身位置解析路徑）。指令碼不會下載任何內容；請先把 eBible 壓縮檔放入被 git 忽略的 `source-data/` 目錄樹中。

```sh
# 可選：檢查已下載的 VPL 壓縮檔（檢查全部，或指定 eBible ID）
python tools/validate_ebible.py
python tools/validate_ebible.py engwebp

# 重建本地化書卷名稱映射（需要 USFM 壓縮檔和回退目錄）；
# 使用 --write-config 僅寫出本機 USFM 下載清單，使用 --extract 重建映射
python tools/extract_book_names.py

# 重新產生所有 Rust 資料模組、src/data/mod.rs 和 tools/generated_manifest.json
python tools/generate_rust.py

# 根據 translation_specs.py 和 generated_manifest.json 重新產生 NOTICE.md
python tools/build_notice.py

# 對產生資料、後設資料、清單和數量進行靜態校驗（無需 Rust）
python tools/verify_generated.py
```

- `tools/verify_generated.py` 會檢查：`src/data/mod.rs` 是否嚴格按 specs 順序列出模組；每個模組是否可解析，並在每個內嵌後設資料欄位上與 `tools/translation_specs.py` 一致；每個譯本的 SHA-256 摘要和統計數是否與 `tools/generated_manifest.json` 一致；章數總計以及授權／涵蓋範圍分布是否精確；是否有模組接近 GitHub 的 100 MB 檔案上限（達到 95,000,000 位元組即判失敗）；以及是否殘留占位標記。任何改動產生資料的拉取請求都必須通過該檢查，並包含重新產生的 `tools/generated_manifest.json`。
- 如果缺少 `tools/generated_manifest.json`，或其中缺少某個譯本，`tools/build_notice.py` 會失敗。重建 `NOTICE.md` 之前，請始終先執行完整的產生流程。
- 請以 `tools/translation_specs.py` 和 `tools/build_notice.py` 為唯一事實來源。切勿手動編輯 `NOTICE.md`、`src/data/mod.rs` 或 `src/data/*.rs`；每個產生模組開頭都有產生檔案標頭，且 `verify_generated.py` 會強制校驗一致性。

## Rust 格式化與測試

在有 Rust 工具鏈可用時，請注意：本 crate 面向 Rust 1.70（2021 edition），並且有意保持零第三方依賴。請勿新增第三方依賴。`src/lib.rs` 宣告了 `#![forbid(unsafe_code)]` 和 `#![deny(missing_debug_implementations)]`，因此新的公開型別必須實作 `Debug`，且不得引入 `unsafe` 程式碼。

在儲存庫根目錄執行：

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

- `cargo test` 會執行 `tests/integration.rs` 中的整合測試套件，覆蓋註冊表與語言數量、涵蓋範圍與授權分布、書卷／章／節查詢、經文引用解析、對照、統計、搜尋、後設資料完整性，以及空節占位的保留。
- 已提交的產生模組帶有 `#![allow(clippy::all)]`；不要依賴它來壓制手寫程式碼中的 clippy 告警。
- 如果你無法執行 Rust 檢查（例如目前環境沒有 Rust 工具鏈），請在拉取請求描述中明確說明，並列出實際執行過的 Python 檢查。切勿聲稱未執行的檢查已通過。
- 改動手寫 Rust 行為時，請新增或更新測試。對於產生資料的改動，請依靠 `tools/verify_generated.py`，並註明預期數量的變化。

## 拉取請求（PR）檢查清單

- [ ] 改動聚焦，並關聯相應議題，或清楚說明了緣由。
- [ ] 遵守授權邊界：未加入未經審核或條款不相容／不清晰的文字，未手動編輯內嵌聖經文字，也未從其他譯本引入內容；版權、署名和商標聲明保持完整。
- [ ] 產生檔案均由工具產出，而非手動編輯；`src/data/*.rs`、`src/data/mod.rs`、`tools/generated_manifest.json` 和 `NOTICE.md` 與 `tools/translation_specs.py` 保持同步。
- [ ] 如果改動了產生資料、specs 或工具，`python tools/verify_generated.py` 已通過，或拉取請求中說明了為何無法在本機執行。
- [ ] 新增譯本時：包含可核實的 eBible VPL 來源、經審核的授權依據、準確的版權與署名、唯一的穩定 ID、本地化書卷名稱，以及更新後的數量斷言與測試。
- [ ] 如果改動了手寫 Rust 程式碼，在有工具鏈時已執行 `cargo fmt --all -- --check`、`cargo clippy --all-targets -- -D warnings` 和 `cargo test`（或拉取請求已說明未執行）；未引入新依賴，也未使用 `unsafe`。
- [ ] 未提交 `source-data/`、`target/`、`tools/__pycache__/`、Python 位元組碼和作業系統中繼資料檔案。
- [ ] 我有權提交此貢獻，並同意將原創程式碼、工具和檔案貢獻依 MITNC-1.0 授權（source-available，非 OSI 認可的開源授權）。

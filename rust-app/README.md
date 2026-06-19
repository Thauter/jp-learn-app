# JLPT 真日文學習系統 N5–N2 · Rust + WebAssembly

一個用 Rust 寫嘅互動日文學習網頁 app。  
從 PDF 抽出真日文 data、配合 SRS 智能重複、Anki 匯出、限時模擬試、漢字字典等等。  
**全 frontend 純 WASM，無 backend**，直接靜態 hosting 都得。

---

## ✨ Features 總覽

### 11 個 section（sidebar）

| Section | 簡介 |
|---|---|
| **首頁 Dashboard** | 全部 progress 一覽，包括 SRS 留記率、連續日、總卡數、完成度 |
| **基礎變化表** | N4 て形 / ない形 / た形 等接續 |
| **N4 文法卡** | 131 個 N4 文法，搜尋 / 收藏 / 標記完成 |
| **混淆比較** | 常見相似文型 / 詞彙比較表 |
| **Flashcards** | 隨機抽文法卡，反轉睇解釋 |
| **練習題** | 100 條 ABCD 練習題，洗牌 + 即時答案 + 解析 |
| **單字小表** | 347 個 N4 單字，filter / TTS / 收藏 |
| **30日溫習計劃** | 預設每日進度 |
| **🆕 SRS 溫習** | 智能間隔重複（N4 / N2 / N1 單字 + N1 漢字 917 字） |
| **🆕 JLPT Mock** | 真 N1 文法模擬試，25 題，限時 60 分鐘，自動計分 |
| **🆕 漢字字典** | N1 漢字 917 字 + 例句，撳即 TTS 讀 |

### SRS 算法（3 揀 1）

- **FSRS v4**（default）：stability-based，最 modern
- **SM-2**：SuperMemo 2 經典，ease factor 算法
- **Leitner box**：5 箱制，最易明

rating 掣：`❌ Again` / `😣 Hard` / `✅ Good` / `⚡ Easy`

### High-tech 細項

- ✅ **字典 lookup**：撳任何漢字即用 TTS 讀出
- ✅ **Anki export**：撳掣 export `anki_export.txt` (TSV 格式，Anki import 直接用)
- ✅ **Dashboard**：N4 完成度 + SRS 留記率 + 連續日 streak
- ✅ **限時模擬試**：60 分鐘倒數 + 答案解析
- ✅ **智能 SRS**：自動揀 due 卡、shuffle、新卡同 due 卡 mix
- ✅ **TTS (Web Speech API)**：所有日文即時讀音
- ✅ **Dark mode + 5 級字體大小**：Zoom 友善
- ✅ **localStorage 持久化**：進度唔會跌

---

## 📁 Project structure

```
rust-app/
├── src/
│   ├── lib.rs                # WASM entry
│   ├── app.rs                # 主 UI（imperative DOM, web-sys）
│   ├── data_loader.rs        # 載晒 14 個 JSON file
│   ├── speech.rs             # Web Speech API wrapper
│   ├── srs.rs                # FSRS v4 / SM-2 / Leitner engine
│   ├── storage.rs            # localStorage helper
│   └── types.rs              # 共用 struct
├── styles/main.css           # 全部 styling（zoom 友善）
├── public/data/              # 14 個 JSON 數據
│   ├── grammar.json          # 131 N4 文法
│   ├── vocab.json            # 347 N4 單字
│   ├── questions.json        # 100 N4 練習題
│   ├── basics.json / comparisons.json / furi.json
│   ├── vocab_n4.json         # 69 TRY! N4 單字
│   ├── vocab_n2.json         # 51 N2 語彙
│   ├── vocab_n1.json         # 1563 N1 語彙文型
│   ├── kanji_n1.json         # 349 N1 漢字 + 例句
│   ├── grammar_n2n3.json     # 116 句 N2/N3 暗誦文
│   ├── grammar_n3.json       # 8 個 N3 文法
│   ├── grammar_n1_quiz.json  # 328 條 N1 mock 題
│   └── grammar_n4_extra.json # 33 個 N4 文法分類
├── extract_all_pdfs.py       # 一次過抽 8 個 PDF → JSON
├── extract_pdf.py            # 抽單個 PDF 嘅 text dump
├── dump_pdfs.py              # 全部 PDF 落 txt（debug 用）
├── serve.py                  # Python static server (port 1420, no-cache)
├── Cargo.toml
├── Trunk.toml
├── index.html
└── package.json              # trunk build + 同步 dist
```

---

## 🚀 開機步驟

### Prereqs
- Rust 1.81+
- Trunk (`cargo install trunk`)
- wasm32 target (`rustup target add wasm32-unknown-unknown`)
- Python 3.10+ (`pypdf` + `gloo-*` WASM crates 都 auto-handled)
- 已有 `pdf/` folder 入面嘅 PDF

### One-time 抽 PDF → JSON

```bash
cd rust-app
python extract_all_pdfs.py
```

會輸出 8 個 JSON 入 `public/data/`. 詳細 log 顯示每個 PDF 抽到幾多 entry.

### Build WASM

**PowerShell 必加** (Trunk clap 解析 `NO_COLOR` 嘅 env var 會 conflict):

```powershell
cd rust-app
[Environment]::SetEnvironmentVariable("NO_COLOR", $null, "Process")
trunk build --release
```

Output 喺 `dist/`：
- `index.html`
- `jlpt-n4-rust-*.js` (29 KB)
- `jlpt-n4-rust-*_bg.wasm` (~480 KB)
- `main.css`

### 同步 public assets 落 dist

Trunk 唔會自動 copy `public/data/`, 要手動:

```powershell
Copy-Item public/data dist/ -Recurse -Force
Copy-Item styles dist/ -Recurse -Force
```

或者用 npm script:

```bash
npm run build:dist
```

### 開 dev server

```powershell
python serve.py
```

會跑 `http://127.0.0.1:1420/`，每個 response 都加 `Cache-Control: no-store` header。

開 browser → `http://127.0.0.1:1420/` → WASM 載完就見到 11 個 sidebar items.

---

## 🧠 SRS 用法

1. 撳 sidebar **SRS 溫習**
2. 揀算法 (FSRS / SM-2 / Leitner) — 右上 3 粒掣
3. 撳 **🚀 開始溫書**，自動抽 20 張 due + new 卡
4. 撅 `❌ Again` / `😣 Hard` / `✅ Good` / `⚡ Easy` 評分
5. 自動排下次 due day，localStorage 持久化
6. 連續日 streak + 平均留記率 dashboard 即時更新

---

## 📥 Anki export

1. 撳 sidebar **SRS 溫習** (或首頁)
2. 撳 **📥 匯出 Anki** 掣
3. 自動 download `anki_export.txt` (TSV format)
4. Anki → File → Import → 揀個 .txt → separator `Tab`
5. 推薦 fields: Front=kanji, Back=kana+meaning+level

---

## 📝 JLPT Mock 用法

1. 撳 sidebar **JLPT Mock**
2. 撳 **🚀 開考**
3. 限時 60 分鐘，倒數 live
4. 25 題 random 抽自 N1 文法 mock 75 頁 (328 條)
5. 答完 / 時間到自動交卷 + 計分 + 顯示答案解析

---

## 🔍 漢字字典用法

1. 撳 sidebar **漢字字典**
2. 輸入假名 / 漢字 / 例句 keyword 搜尋 (case-insensitive)
3. 撳任何漢字 card 即用 TTS 讀出
4. 顯示 60 個/page，總共 349 個 N1 漢字 + 例句

---

## 🛠 Tech stack

- **Rust 1.81+** + **WebAssembly** via `wasm-bindgen` 0.2
- **Imperative DOM** via `web-sys` 0.3 (冇用 Leptos view! macro)
- **`gloo-net` / `gloo-storage`** for fetch / localStorage
- **`js-sys`** for Date / Math.random
- **`getrandom`** for WASM-compatible randomness
- **Trunk 0.21** for build & dev server
- **Python 3.10 + pypdf** for PDF extraction
- **Web Speech API** for TTS (browser native)
- **All static** — deploy 落 Netlify / GitHub Pages / S3 都得

---

## 🐛 Troubleshooting

### `unknown <link data-trunk .../> attr value rel="stylesheet"`

Trunk 0.21 唔再 accept `rel="stylesheet"`. 用:
```html
<link data-trunk rel="copy-file" href="styles/main.css" />
<link rel="stylesheet" href="styles/main.css" />
```

### `PowerShell: error parsing color flag`

PowerShell 將 ANSI color codes 當 argument 處理. 一定加：
```powershell
[Environment]::SetEnvironmentVariable("NO_COLOR", $null, "Process")
```

### Browser 顯示舊 build

`serve.py` 已經 set `Cache-Control: no-store`，但 force-reload 一定穩陣 (Ctrl+Shift+R / Cmd+Shift+R).

### localStorage 之前唔識新 fields

個 `Progress` struct 已經有 `#[serde(default = "...")]`，舊 progress load 都唔 crash. 但 SRS state 由零開始。

### TTS 唔出聲

Safari iOS 要先 user interaction 先可以 play. Chrome / Edge / Firefox 自動 OK.

---

## 📊 Data sources

PDF 入面嘅日文 data：

| File | Pages | 抽到 entries |
|---|---|---|
| `JN027wordlist.pdf` (TRY! N4) | 31 | 69 單字 |
| `日語N2語彙整理.pdf` | 14 | 51 單字 |
| `N1參考資料N1語彙文型分類表.pdf` | 15 | 1563 詞 |
| `N1參考資料N1漢字917字用例集.pdf` | 125 | 349 漢字 |
| `N2.N3參考資料N2.N3文法機能語170暗誦文.pdf` | 9 | 116 句 |
| `日語N3文法整理.pdf` | 10 | 8 個文型 |
| `N1參考資料N1文法問題集.pdf` | 75 | 328 題 |
| `N4參考資料N4文法分類問題集.pdf` | 13 | 33 個 |

Total **2,207 個 entries** 覆蓋 N4 至 N1。

---

## 📜 License

MIT

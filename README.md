# Onee Meta 漫畫元數據編輯器

> **v2.0.0 起，Windows 桌面版由 Rust + GPUI 實作。** 發行版為免安裝 ZIP，內含 `onee-meta.exe`、`assets/`，並可一併附上可攜版 Calibre runtime。Linux 與 Android 的平台邊界已預留於 `src-rust/platform.rs`。

PySide6 版本保留在 `src/` 作為行為對照；Rust 版本是正式發行應用。架構與遷移細節見 [RUST_REFACTOR.md](RUST_REFACTOR.md)。

## 功能

* **批次元數據編輯**：多選漫畫，一次修改並寫入 `ComicInfo.xml`。
* **完整 ComicInfo 欄位**：書籍資訊、替代版本、摘要、角色劇情、內容屬性、創作團隊、出版資訊。
* **佔位符系統**：`{index}`、`{order}`、`{file_name}`、`{parent_folder}`、`{year}`、`{month}`、`{day}`、`{date}`、`{image_count}`，支援 `{index:03d}`、`{file_name:.5s}` 等格式。
* **資料夾與壓縮漫畫**：掃描資料夾、`.zip`、`.cbz`；首頁預覽；沿用原版將資料夾／壓縮檔整理為 `.cbz` 的流程。
* **內建閱讀器**：單頁、雙頁、縱向連續滾動，支援鍵盤翻頁。
* **雙漫畫列表**：關閉、左右並排、上下垂直。
* **多語言**：讀取 `assets/translations/*.ts`，保留 `app_setting.json` 的 `lang` 設定。
* **Calibre 生態整合**：可攜版 runtime、外掛列表、啟停、匯入、移除、多選 metadata 外掛搜尋，以及開啟 Calibre 原生設定。
* **無縫設定相容**：沿用 `assets/app_setting.json` 的欄位與格式。

## 開發

```powershell
cargo test
cargo run
```

Windows release 需要 MSVC、Windows SDK 與 `fxc.exe`（GPUI shader 編譯）：

```powershell
./scripts/fetch-calibre.ps1 -Version 9.19.0
./scripts/package-windows.ps1 -Version 2.0.0
```

若不需要內附 Calibre，可跳過 `fetch-calibre.ps1`；應用程式仍可使用系統安裝或設定中指定的 Calibre。

## 使用方式

1. 點擊左上角「選擇漫畫資料夾路徑」，選擇收藏根目錄。
2. 在左側列表選擇一本或多本漫畫。
3. 在「資訊」分頁展開欄位，輸入固定文字或佔位符。
4. 按「儲存編輯」批次寫入；資料夾會依原版行為整理成 `.cbz`。
5. 在「設定」分頁調整字體、圖片副檔名、允許檔案、語言、Calibre 路徑與雙列表佈局。
6. 單本漫畫的右側 Calibre 面板可搜尋 metadata；雙擊列表可開啟閱讀器。

## 平台狀態

| 平台 | 狀態 |
| --- | --- |
| Windows x64 | 正式實作（GPUI） |
| Linux | 核心可重用；平台外殼待接 |
| Android | 核心可重用；document-provider 外殼待接 |

## 授權

GPL-3.0-only。Calibre 本體亦為 GPL-3.0；第三方 Calibre 外掛各自依其授權提供，應用程式只負責管理與呼叫使用者安裝的外掛。

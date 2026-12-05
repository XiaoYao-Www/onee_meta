# Onee Meta 漫畫元數據編輯器

> **v3.0.3：恢復雙列表拖曳排序，摘要為真正多行編輯，Review 只列出實際變更欄位。** 使用 Rust + GPUI，免安裝 ZIP 內含 `onee-meta.exe`、`assets/`，可一併附上可攜版 Calibre runtime。Linux 與 Android 的平台邊界保留於 `src-rust/platform.rs`。

PySide6 版本保留在 `src/` 作為行為對照；Rust 版本是正式發行應用。架構與遷移細節見 [RUST_REFACTOR.md](RUST_REFACTOR.md)。

## 功能

* **批次元數據編輯**：多選漫畫，一次修改並寫入 `ComicInfo.xml`。
* **完整 ComicInfo 欄位**：書籍資訊、替代版本、摘要、角色劇情、內容屬性、創作團隊、出版資訊。
* **佔位符系統**：`{index}`、`{order}`、`{file_name}`、`{parent_folder}`、`{year}`、`{month}`、`{day}`、`{date}`、`{image_count}`，支援 `{index:03d}`、`{file_name:.5s}` 等格式。
* **安全寫入**：先開啟「檢視變更」Review，確認範圍與模式後才寫入；預設只更新中繼資料，不改變資料夾／壓縮檔格式。
* **明確轉換**：只有使用者在 Review 中選擇「轉換為 CBZ」並勾選確認時，才會取代原始資料夾或壓縮檔。
* **資料夾與壓縮漫畫**：掃描資料夾、`.zip`、`.cbz`；首頁預覽；寫入前可備份舊 `ComicInfo.xml`。
* **內建閱讀器**：獨立視窗，單頁、雙頁、縱向連續滾動，支援鍵盤翻頁。
* **單一漫畫庫 + 詳細工作區**：左側清單、右側章節導覽與編輯表單，選取以穩定 ID 保存。
* **雙列表拖曳排序**：可切換關閉／左右／上下雙列表；兩個列表共享同一手動順序，拖到另一列表頂端即可快速移到最前，也可拖到「移至最後」區域。
* **多語言**：讀取 `assets/translations/*.ts`，保留 `app_setting.json` 的 `lang` 設定。
* **Calibre 整合**：可攜版 runtime 探索、metadata 外掛搜尋，以及開啟 Calibre 原生介面。
* **設定相容**：沿用 `assets/app_setting.json` 的欄位與格式；v3 設定向後相容。

## 開發

```powershell
cargo test
cargo run
```

Windows release 需要 MSVC、Windows SDK 與 `fxc.exe`（GPUI shader 編譯）：

```powershell
./scripts/fetch-calibre.ps1 -Version 9.19.0
./scripts/package-windows.ps1 -Version 3.0.3
```

若不需要內附 Calibre，可跳過 `fetch-calibre.ps1`；應用程式仍可使用系統安裝或設定中指定的 Calibre。

## 使用方式

1. 點擊左上角「選擇資料夾」，選擇收藏根目錄。
2. 在左側清單選擇一本或多本漫畫。
3. 在右側章節導覽選擇欄位群組，輸入固定文字或佔位符；多選時未動到的欄位會保留原值。
4. 按右上角「檢視 (N)」確認變更；預設「只更新中繼資料」，按「寫入」才會修改檔案。
5. 需要轉換格式時，在 Review 中明確選擇「轉換為 CBZ」並勾選風險確認。
6. 按 `F2` 或 `Ctrl+,` 開啟設定，調整主題、字體、語言、圖片副檔名、允許檔案與 Calibre 路徑。
7. 單本漫畫的右側 Calibre 面板可搜尋 metadata；雙擊列表可開啟閱讀器。

## 平台狀態

| 平台 | 狀態 |
| --- | --- |
| Windows x64 | 正式實作（GPUI） |
| Linux | 核心可重用；平台外殼待接 |
| Android | 核心可重用；document-provider 外殼待接 |

## 授權

GPL-3.0-only。Calibre 本體亦為 GPL-3.0；第三方 Calibre 外掛各自依其授權提供，應用程式只負責管理與呼叫使用者安裝的外掛。

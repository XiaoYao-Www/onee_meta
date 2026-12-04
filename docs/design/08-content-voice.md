# 08 — Content and Voice

## Language

- Traditional Chinese is the default UI language.
- English remains available through the existing translation catalog.
- User-facing copy lives in translation resources, not hardcoded component
  strings. Source keys may be Chinese for compatibility with the existing
  `.ts` files.
- Token names, code identifiers, and developer docs use English.

## Naming

- Use the user's vocabulary: 漫畫, 資料夾, 中繼資料, 標籤, 系列, 集數.
- Avoid system vocabulary: payload, record, object, write operation.
- Actions use verb + object: `選擇資料夾`, `檢視變更`, `寫入 3 本`,
  `轉換為 CBZ`.
- The same action keeps the same name in the button, progress, and result.

## Buttons

| Context | Text |
|---|---|
| Choose folder | 選擇資料夾 |
| Rescan | 重新掃描 |
| Review | 檢視變更 |
| Confirm write | 寫入 N 本 |
| Conversion | 轉換為 CBZ |
| Cancel | 取消 |
| Retry | 重試 |
| Undo | 復原這次寫入 |
| Reader | 開啟閱讀器 |
| Reveal | 在檔案總管中顯示 |
| Plugin manager | 管理外掛 |

## Errors

Pattern: `[what failed]。[why / path]。[next action]`

Examples:

- `無法讀取 ComicInfo.xml：檔案不是有效 XML。請修正或刪除該檔案後重新掃描。`
- `找不到 Calibre。請在設定中指定 Calibre 目錄，或使用內附的可攜版。`
- `寫入失敗：資料夾沒有寫入權限。請檢查權限或改用其他資料夾。`
- `無法開啟壓縮檔：檔案可能損壞。請確認檔案後重試。`

Avoid:

- `發生錯誤`
- `操作失敗`
- `請稍後再試` when a concrete action exists
- apologies and exclamation marks

## Empty states

- `尚未選擇漫畫資料夾`
- `此資料夾沒有可辨識的漫畫`
- `沒有符合「{query}」的漫畫`
- `從左側選擇漫畫開始編輯`
- `沒有可用的 Calibre 外掛`

## Review dialog

- Title: `檢視變更`
- Summary: `3 本漫畫 · 12 個欄位變更`
- Metadata mode: `只更新中繼資料`
- Conversion mode: `轉換為 CBZ`
- Warning: `轉換會刪除原始資料夾或壓縮檔，且無法復原。`
- Acknowledgement: `我了解原始檔案會被取代`

## Tone

- Calm, precise, concise.
- No marketing language.
- No cute metaphors in error states.
- Use sentence case, not all caps.

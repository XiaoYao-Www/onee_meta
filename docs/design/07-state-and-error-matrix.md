# 07 — State and Error Matrix

## Library

| State | UI |
|---|---|
| No library | Empty state: "尚未選擇漫畫資料夾" + primary "選擇資料夾" |
| Scanning | Status bar progress; library skeleton only after 200ms; Cancel |
| Empty library | "此資料夾沒有可辨識的漫畫" + Rescan + explanation of supported formats |
| Populated | list + selection summary |
| Search no results | "沒有符合「query」的漫畫" + Clear search |
| Scan error | Inline banner with path, reason, Retry, Choose another folder |

## Selection

| State | UI |
|---|---|
| None | Workspace empty state: "從左側選擇漫畫開始編輯" |
| One | Detail header + form |
| Many | Batch header + mixed fields + "N books selected" |
| Hidden selected | Status bar "N selected · M hidden by filter" |

## Metadata field

| State | UI |
|---|---|
| Clean | normal value |
| Dirty | accent dot + "未儲存" tooltip |
| Mixed | `Mixed` badge + Keep/Clear/Set controls |
| Invalid | red border + inline error + first invalid field focused on review |
| Disabled | muted text and no interaction |

## Write

| State | UI |
|---|---|
| No changes | Review disabled |
| Review | modal with diff, mode, warnings |
| Writing | status bar progress + Cancel |
| Success | status summary + result panel + Undo (metadata only) |
| Partial failure | result panel grouped by failure reason + Retry failed |
| Conversion | red warning + acknowledgement checkbox + danger primary |

## Calibre

| State | UI |
|---|---|
| Not configured | inline "找不到 Calibre" + Choose path + bundled runtime hint |
| No plugins | "沒有可用的 metadata 外掛" + Manage plugins |
| Searching | inline spinner, Cancel |
| No results | "沒有找到符合的資料" + edit query |
| Error | inline banner with stderr summary + Retry |
| Results | cards + per-field checkboxes + Apply selected |

## Reader

| State | UI |
|---|---|
| Loading page | page skeleton, no full-screen overlay |
| No pages | "此漫畫沒有可顯示的頁面" |
| Corrupt archive | error panel with path and reason |
| End of book | last page disabled next button |

## Settings

| State | UI |
|---|---|
| Valid | normal |
| Invalid path | inline error, Apply disabled |
| Calibre unavailable | warning row, plugins disabled |
| Unsaved draft | Apply/Cancel visible, close confirms |

## General error copy

- State what failed.
- State the path or book involved.
- State the next action.
- Do not say "發生錯誤" without a reason.
- Do not use a blocking dialog for a recoverable field error.

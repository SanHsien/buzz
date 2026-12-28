# Fork 維護說明

> **2026-12-28 起停止維護並封存。** 以下保留當時的差異清單供查閱。原因見 `docs/fork/DECISIONS.md`。

本 repo fork 自 [`block/buzz`](https://github.com/block/buzz)（前身 `block/sprout`），沿用 Apache-2.0 與完整 Git 歷史。

## 為什麼維護 fork

- 追蹤 Buzz（中繼器、桌面、行動端、AI 代理整合的通訊平台）。
- 產品**功能**與上游相同；本 fork 沒有自己的功能或行為變更。但下表的「上游持有檔的修補」不是零：
  鎖檔升級會改變實際建置進去的依賴版本，workflow 修補會改變 fork 上的 CI 行為。

**回貢判準：修的是上游的 bug 就送回去；這裡獨創的維護骨架留在這裡。**
回貢前必須在當次對話取得維護者明確同意；「fork」「建環境」「開 PR」都不是同意。

## 與上游的差異

| 項目 | 說明 |
|---|---|
| `FORK.md`、`NOTICE.md`、`docs/fork/` | 來源、授權、決策與同步說明 |
| `tools/check_upstream_updates.py`、`tools/upstream_baseline.json` | 上游 commit／PR／issue 增量檢查與水位 |
| `tools/check_dependency_freshness.py`、`.github/dependency-deferrals.json` | 每月比對宣告的依賴下限（npm、Cargo、workflow pins） |
| `.github/workflows/upstream-check.yml`、`dependency-freshness.yml`、`codeql.yml`、`fork-tools.yml`、`fork-windows.yml` | 上述檢查、CodeQL、維護工具測試、Windows 建置與測試 |
| `.github/dependabot.yml` | 上游用 Renovate，本 fork 改用 Dependabot |
| `.cursor/rules/no-upstream-pr.mdc` | 防呆：禁止誤對上游開 PR 或推送 |
| `tests/fork/`、`tools/dev_check.ps1` | 維護工具的測試與本機 gate |

### 上游持有檔的修補

同步上游時衝突一律以上游為準，再重做修補。帶 `fork patch (SanHsien/buzz)` 標記的檔案由
`tests/fork` 核對一定列在這裡；沒有標記的（鎖檔、測試碼）在下表明列。

| 檔案 | 修補 |
|---|---|
| `.github/workflows/docker.yml`、`.github/workflows/sprig-image.yml` | 非 `block` owner 只 build、不 push（映像名固定在 `ghcr.io/block/*`） |
| `.github/workflows/sprig.yml` | 滾動 release 與 `sprig-v*` tag release 兩個發佈 job 都只在 `block` owner 執行 |
| `.github/workflows/auto-tag-on-release-pr-merge.yml`、`.github/workflows/benchmark-harbor.yml`、`.github/workflows/ci.yml`、`.github/workflows/codex-security-review.yml`、`.github/workflows/desktop-release-candidate.yml`、`.github/workflows/docker.yml`、`.github/workflows/helm-chart.yml`、`.github/workflows/mesh-lifecycle.yml`、`.github/workflows/minio-image.yml`、`.github/workflows/push-gateway-helm-chart.yml`、`.github/workflows/release.yml`、`.github/workflows/sprig-image.yml`、`.github/workflows/sprig.yml` | 觸發條件只留 `workflow_dispatch`（2026-12-24）：上游的發布、映像檔、伺服器與跨平台檢查，本 fork 用不到，曾讓 GitHub 停用 Actions。自動跑的改由 `fork-windows.yml` 負責；`tests/fork` 會擋下同步上游時帶回來的自動觸發 |
| `.github/workflows/_ci-rust.yml`（`windows-rust` 的 `if`） | 多收一個 `windows` lane，讓 `fork-windows.yml` 只跑這個工作（2026-12-24） |
| `crates/buzz-acp/src/test_bash.rs`（fork 新增）、`crates/buzz-acp/src/acp.rs`、`crates/buzz-acp/src/relay/recovery_tests.rs`、`crates/buzz-acp/src/acp_frame_writer.rs`、`crates/buzz-acp/src/lib.rs`、`crates/buzz-acp/src/pool.rs` | 只改測試碼（2026-12-25）：Windows 上 `bash` 會先找到 WSL，改由 `test_bash::path()` 找 Git Bash；捕捉檔路徑加引號；閒置計時與塞滿連線兩支測試補 Windows 專用步驟 |
| `.github/workflows/_ci-rust.yml` | 非 `block` owner 時 Windows Rust 逾時 45 → 90 分鐘（無暖快取） |
| `deny.toml` | `RUSTSEC-2026-0253`（lru 0.16.4）一條帶影響評估與移除條件的 ignore（`RUSTSEC-2026-0387` 已由上游 `d676c7b` 的 p256 0.14 取代，ignore 移除）；`RUSTSEC-2026-0459` 的註解加註「只對根 workspace 成立」；`RUSTSEC-2026-0462` 的 ignore 與 rmcp 的 `bans` wrapper／feature 圍欄隨 buzz-agent 遷移移除 |
| `.github/workflows/_ci-security.yml`、`desktop/src-tauri/deny.toml`（fork 新增） | 根目錄 `cargo-deny check` 不讀 `desktop/src-tauri`（獨立 workspace 與鎖檔）；加一步以桌面自己的 `deny.toml`、`--all-features` 檢查 advisories／bans／sources，RUSTSEC-2026-0459 等例外各帶理由與退出條件（2026-11-11 獨立覆核發現）。根目錄 `deny.toml` 的 0459 註解改為只對根 workspace 成立；2026-11-23 補 zip 4／8 的 0545–0548 與 chrono／humantime（0543／0542）例外，url 升 2.5.9（RUSTSEC-2026-0592），見 `docs/fork/DECISIONS.md` 2026-11-23 |
| `Cargo.lock`、`desktop/src-tauri/Cargo.lock`、`pnpm-lock.yaml`、`benchmarks/harbor-buzz-orchestra/uv.lock`、`benchmarks/harbor-buzz-orchestra/testbed/uv.lock` | 相容的鎖檔升級（tokio、hickory、vite、tiptap、benchmark 的 Python 依賴、桌面鎖的 rmcp 3.9.0 等），**manifest 宣告不動**；清單見 `docs/fork/DECISIONS.md` |
| `pnpm-workspace.yaml` | 覆寫 `parse5@8`、`postcss-selector-parser@6`、`semver@6` 到修正版（2026-12-25 的 Dependabot 警示，只有建置與測試工具會用到）；上游自己解析到修正版就刪除對應行 |
| `crates/buzz-push-gateway/Cargo.toml`、`src/app_attest/{authenticator,certificate}.rs`、`src/app_attest_assertion_tests.rs`（含 `Cargo.lock` 的 p256 鏈） | 逐字帶入上游 `d676c7b`（p256 0.13 → 0.14，RUSTSEC-2026-0387）；不是 fork 自己的設計，下次合併上游時內容相同，不會衝突 |
| `.github/workflows/_ci-clients.yml`、`deny.toml`、`Cargo.lock`（pulldown-cmark 0.13.6） | 逐字帶入上游 `c609d33e8`（#8711，Android lane 釘 JDK 17，ubuntu 26.04 預設 JDK 25）與 `c9b8f1176`（#8922，RUSTSEC-2026-0433／0429）；2026-11-23 另帶入 `66b463fb2`（#9609，chrono／humantime／zip 8 例外，衝突只在 quick-xml 註解、保留 fork 版）；`cherry-pick -x` 保留出處，下次合併上游時內容相同，不會衝突 |
| `desktop/src/features/messages/lib/useRichTextEditor.ts`、`desktop/scripts/tiptap-lock-alignment.test.mjs` | 相容 tiptap ≥ 3.23（`Editor.destroy()` 之後 `editor.commands` 會丟錯）：`clearContent`／`setContent`／`focusEnd`／`focusPreserve` 改走 `editor.chain().<cmd>().run()`（已銷毀時為 no-op）；測試核對鎖檔裡 `@tiptap/*` 同一版。原因與取捨見 `docs/fork/DECISIONS.md` 2026-11-08（再續）；上游若自己補了防護就丟掉 |
| `desktop/src/shared/styles/globals/composer.css`、`desktop/tests/e2e/mentions.spec.ts`（檔尾一支測試） | `.ProseMirror` 的 `white-space: pre-wrap／break-spaces` 等規則從 TipTap 執行期注入的共用 `<style data-tiptap-style>` 複製到 app 樣式表：`Editor.unmount()` 在當下沒有 `.tiptap` 元素時會刪掉那個共用標籤，composer 重掛載時會撞到，之後輸入的尾端空白變 U+00A0、mention chip 後的游標跑回 chip 內（Desktop Smoke E2E (5) 紅燈）。測試在刪掉該標籤後仍要求 `pre-wrap`。原因見 `docs/fork/DECISIONS.md` 2026-11-23（再續）；上游自己補了就丟掉 |
| `desktop/tests/helpers/{composer,channelHeadReady}.ts` 與 8 支 e2e spec（`inbox-edit`、`empty-edit-delete`、`file-attachment`、`mention-recipients`、`messaging`、`remote-owned-mentions`、`thread-follow`、`thread-head-stale-edit`） | 逐字帶入上游 `428f0dcd2`（#8682，只改測試）：`clearComposer`／`replaceComposerText` 等 app 的延遲 focus-to-end 落定後再清空或填入，修 `inbox-edit.spec.ts:560` 的 `fill("")` 清不掉（run 45057281448）；`cherry-pick -x` 保留出處，下次合併上游時內容相同 |
| `.github/workflows/_ci-desktop.yml`（`desktop-smoke-e2e`）、`.github/workflows/_ci-relay.yml`（`desktop-e2e-integration-shard`） | 兩個要裝 Playwright chromium 的 job 釘 `ubuntu-24.04`：鎖定的 Playwright 1.60.0 不支援 ubuntu 26.04，fork 沒有上游那份暖瀏覽器快取 |
| `README.md` | 標題下加一段「Maintained fork」說明，寫明上游 `block/buzz`、原作者 Block, Inc. 與 Apache-2.0，並連到本檔與 `NOTICE.md`（2026-11-08 出處盤點的 README 缺口）；合併上游時保留這一段 |
| `crates/buzz-agent/Cargo.toml`、`crates/buzz-agent/src/mcp.rs`（含兩份 `Cargo.lock` 移除 rmcp 1.8.0） | rmcp 1.8 → 3.9.0 遷移（公告 RUSTSEC-2026-0462 等的修補版只有 3.x）：產品碼只有 `tool_result_content` 的型別改名（`Content`／`RawContent` → `ContentBlock`，該 enum 是 `#[non_exhaustive]`，多一個保底分支把未知區塊以標記略過）；`TokioChildProcess` 的用法不用改。行為與上游相同，是產品碼的例外，已用 `fork patch` 標記；同步上游時以上游為準（上游自己遷移時內容應相同）（2026-11-11 獨立覆核發現） |
| `Cargo.toml`（根）、`crates/buzz-dev-mcp/Cargo.toml` | rmcp 宣告：`buzz-dev-mcp` 下限 3.4.1 → 3.9.0（與鎖檔實際版本一致，3.9.0 以下含公告）；根 `[workspace.dependencies]` 沒有任何成員繼承的 `rmcp = "1.1.0"` 移除（2026-11-11 獨立覆核發現）。這是 manifest 宣告的例外，鎖檔不變 |
| `crates/buzz-dev-mcp/src/{shell,read_file}.rs` | 只動 `#[cfg(test)]`：Windows 平行測試共用一把 env 鎖（`e3561ee`），不影響執行期 |
| `desktop/src-tauri/src/media_proxy.rs` | 本機媒體 proxy（綁 `127.0.0.1:0`）加 Host／Origin 守門（axum middleware `reject_foreign_requests`）擋 DNS rebinding：`Host` 必須是 `127.0.0.1`／`localhost`／`[::1]`（可帶本 proxy 的 port，帶別的 port 或別的名字回 403）；有 `Origin` 時只收 `tauri://localhost`、`http://tauri.localhost`（debug 建置另收 Vite dev 的 `http://localhost:1420`），沒有 `Origin`（`<video>`／`<img>` 直接載入）照常放行。原 handler 內的 Origin 檢查移到 middleware，行為相同；加了 4 個 `cargo test`。是產品碼的例外，已用 `fork patch` 標記；原因與取捨見 `docs/fork/DECISIONS.md` 2026-11-23（媒體 proxy）；上游自己補了 Host 檢查就丟掉本修補 |
| `crates/buzz-acp/src/base_prompt.md` | 刪掉 `## Buzz CLI` 段第三次重複的「Run `buzz --help` or `buzz <group> --help` for full usage.」一句（同段開頭已講兩次）。這份是送給受管 agent 的提示，加標記會進提示本身，所以不加 `fork patch` 標記、只列在這裡；同步上游時以上游為準，上游若仍保留該句就重刪。原因見 `docs/fork/DECISIONS.md` 2026-11-22 |

上游持有的 `AGENTS.md`、`CLAUDE.md` 等**不改**，避免日後同步衝突。唯一的例外是 `README.md` 標題下那段「Maintained fork」說明，見上表，合併上游時要保留。

根目錄 `deny.toml` 的 `RUSTSEC-2026-0600` 例外只適用現有 rustls 設定，並由 `bans.features` 禁用 `kube-client` 的 `openssl-tls`。升到修補版後撤除這組規則，見 `docs/fork/DECISIONS.md`。

## 分支與 remote

- `origin/main`：`SanHsien/buzz`，主要維護線。
- `upstream`：`block/buzz`，只追蹤、不推送。

不要 `git push upstream`。同步方式見 [`docs/fork/UPSTREAM.md`](docs/fork/UPSTREAM.md)。

## 開發環境

```powershell
git clone https://github.com/SanHsien/buzz.git
cd buzz
gh repo set-default SanHsien/buzz
pwsh -NoProfile -File tools/dev_check.ps1
```

`dev_check.ps1` 只跑維護工具的測試（不編譯 Rust、不啟動桌面視窗）。產品本身的建置與測試依上游 `CONTRIBUTING.md`／`TESTING.md`。

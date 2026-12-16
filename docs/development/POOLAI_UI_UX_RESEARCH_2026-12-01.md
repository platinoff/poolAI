# PoolAI UI/UX research + reformat plan — 2026-12-01

**Trigger:** owner relayed user feedback — "інтерфейс поганий місцями, шматки коду
замість робочого функціоналу, не зрозуміло як користуватись, багато функціоналу відсутнє".
**Method:** live stand `target/debug/poolai.exe` on `0.0.0.0:8091` (built 2026-11-30,
env `POOLAI_HTTP_PORT=8091`, `POOLAI_COORDINATOR_URL=http://127.0.0.1:8091`),
in-app browser console/snapshot + HTTP probes, read-only FM/concept/plan scan.
No npm/Node used (ecosystem rule). Full `cargo test-ci` stays CI-authoritative.

## 1. Live evidence — what is actually broken

| Probe | Result | Reading |
|---|---|---|
| `GET /ui` | 200, 189 KB single-page UI, 17 buttons, 30 links, 2 scripts | Navigation renders; not an empty shell |
| Browser console on `/ui` | **`poolai-ui-wasm init failed CompileError: WebAssembly.instantiateStreaming(): ... violates CSP`** | Opt-in WASM UI silently dead — matches "шматки коду замість функціоналу" |
| `GET /ui` CSP header | `default-src 'self'; script-src 'self' 'unsafe-inline'; style-src 'self' 'unsafe-inline'` | no `'wasm-unsafe-eval'` → UIX-1 |
| Nav hrefs `/ui/status`, `/health`, `/metrics`, `/workers`, `/libs`, `/vm`, `/raid`, `/auth` | all **200** | Basic navigation works |
| Bootstrap banner link `/ui/admin/users` | **404** | Admin routes are `#[cfg(feature = "enterprise")]` only (src/ui/mod.rs:86-94), but the link is rendered unconditionally → UIX-2 |
| `/ui/admin`, `/ui/dashboards`, `/ui/components`, `/ui/themes` | **404** | Same feature/route boundary or unbuilt surface; needs product decision |
| `/ui/status`, `/ui/health`, `/ui/metrics` | raw `JSON.stringify` in `<pre>` (`renderJsonPre`) | **"chunks of code instead of working functionality"** — fixed (UIX-5) with `renderKv` key/value rendering; `renderJsonPre` removed, no call sites remain (UIX-4.4) |

## 2. What the docs promise (steady-state baseline)

- **FM-013/014/015**: admin JSON contracts (`admin_ui_api_contracts.rs`, 27 tests) — API side, not browser UI.
- **FM-018/019/031**: skip links, focus-visible, aria-live/current, pa11y 21 URLs, axe Playwright.
- **FM-039/044/045**: Playwright admin suite via paths-filter, design tokens + unified tables/forms.
- **PH-S14**: high-contrast theme + axe contrast fixes — done.
- **Concept** `POOLAI_GALAXY_GRID.md`, `DESIGN_SYSTEM.md`, `ADMIN_UI_JSON_CONTRACTS.md`:
  dashboard/grid/vision are the intended surfaces; admin UI is enterprise-scoped.
- **CI run 1722**: Pa11y WCAG + Playwright E2E were path-filter **skips**, so no fresh browser
  verdict backs the FM claims (tracked as UX-3 on the GSV board).

**Conclusion:** the user is not imagining it — two concrete browser-visible defects are
confirmed (CSP wasm, broken admin link), and the "how do I use this?" complaint is a
discoverability/onboarding gap rather than a missing-Route problem for the core pages.

## 3. Reformat/debug plan (logical order)

| Band | Scope | Product | Gate | Owner |
|---|---|---|---|---|
| **UIX-1** ✅ | CSP `'wasm-unsafe-eval'` + test | poolai | fmt/clippy/check + focused tests; live console clean after restart | no |
| **UIX-2** ✅ | Non-404 fallback for `/ui/admin/users` + test | poolai | same; no enterprise feature silently enabled | no |
| **UIX-3** ✅ | This research + plan | poolai | docs-only, one commit | no |
| **UX-3** (open) | Real Pa11y/Playwright verdict for run-1722-adjacent UI | poolai | authorized CI dispatch; no local npm | CI-runner |
| **UIX-4** (open parent) | Onboarding/help: guided first-run, empty states, role-aware nav, plain-language labels | poolai | owner picks remaining scope; concrete safe slices below executed | **yes** |
| **UIX-4.1** ✅ | Read-only `/ui/help` onboarding page + Help nav link (no JS framework) | poolai | fmt/clippy/focused test; live `/ui/help` 200 + nav link | no |
| **UIX-4.2** ✅ | `renderKv` empty-state next-step hint; no fake write wording on read-only pages where safe | poolai | fmt/clippy/check + focused test; no `:8091`; no `enterprise` | no |
| **UIX-4.3** ✅ | `/ui/help` first-run 3 steps (status → workers → libs) with the API endpoint each step uses | poolai | fmt/check + focused test `help_page_renders_onboarding`; no `:8091`; no `enterprise` | no |
| **UIX-4.4** ✅ | Graceful wasm-unavailable message on every page (inline banner instead of a silent console warning) | poolai | fmt/check + focused test `wasm_static::wasm_failure_shows_a_graceful_message`; no new JS framework | no |
| **UIX-4.5** ✅ | No dead affordances contract: every `/ui/*` link on the help page must resolve (non-404) | poolai | focused test `help_page_links_have_no_dead_affordances` | no |
| **UIX-5** ✅ | `/ui/status`, `/ui/health`, `/ui/metrics` rendered **raw JSON in `<pre>`** ("chunks of code"); added `renderKv` key/value table renderer | poolai | fmt/clippy/focused tests; live `/ui/status` shows a table | no |

### Reformatting principles (for UIX-4 and follow-ups)

1. **One page = one job.** Keep `/ui` as a landing with plain-language cards, not a wall of links.
2. **No dead affordances.** Every rendered link must resolve in the current build; feature-gated
   routes get an explanatory fallback, never a bare 404.
3. **Explain WASM.** If wasm UI is optional, show a small graceful message when it is unavailable
   instead of silently logging a console error.
4. **First-run onboarding**: 3-step help ("status → workers → libs"), each with the API endpoint it uses.
5. **Empty states**: nodes/workers/artifacts at zero must say what to do next, not show `[]`.
6. **Rust-first**: fixes in `src/ui/*.rs` + contract tests; no npm/Node, no new JS framework.

## 4. Out of scope

Enabling `enterprise` feature without owner go; `:8091` exposure beyond loopback/LAN policy;
RB-\* book work; G13/image→answer claims; any new tunnel or User-scope MCP.

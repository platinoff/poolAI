# Admin & dashboard a11y verification (FM-019)

**Status:** Baseline implemented in code (2026-06-06). **Канон зрізу:** [`FUNCTION_MANAGEMENT.md`](../catalog/FUNCTION_MANAGEMENT.md) **§5.4**.

Повний WCAG 2.2 AA з автоматичним `pa11y` у CI — **не в обсязі** поточного baseline; нижче — регресійні перевірки після змін у `src/ui/` або admin HTML.

---

## 1. Автоматичні (обов’язково перед push)

MSYS2 UCRT64, з кореня репо:

```bash
export PATH="$HOME/.cargo/bin:/c/msys64/ucrt64/bin:/c/msys64/usr/bin:$PATH"
export K8S_OPENAPI_ENABLED_VERSION=1.28
cd /s/rust/poolAI
cargo fmt --all
cargo test-ci
cargo test -p poolai --features enterprise ui::admin --lib
```

Очікування: усі тести `ui::admin::*` (modals, forms, tablist) — **ok**.

---

## 2. Ручна клавіатурна перевірка (admin)

Сервер: `cargo run --features enterprise` (або ваш звичний профіль). Увійти як Admin.

| Сторінка | URL | Перевірка |
|----------|-----|-----------|
| Users | `/ui/admin/users` | Tab лишається в модалці; Esc закриває; Create/Edit modals |
| Security | `/ui/admin/security` | Tab між OAuth2/SAML/Policies (`aria-selected`); modals OAuth2/SAML/Policy |
| Config | `/ui/admin/config` | Tab General…Health; фокус на панелі |
| Dashboard | `/ui` | Skip links; Ctrl+K search; Esc закриває modals |
| Workers / Libraries / VM / RAID | `/ui/workers`, `/ui/libs`, `/ui/vm`, `/ui/raid` | Create/Install modals: Tab у діалозі; Esc; closed `aria-modal="false"` |

**Критерій pass:** жоден Tab не «втикає» фокус під overlay; активна вкладка оголошується візуально + через `aria-selected`.

---

## 3. pa11y (локально + CI)

**Скрипт:** `bin/pa11y-ci.sh` — strict: `/ui/login`; з `PA11Y_ADMIN_STRICT=1` (CI default) — **24** auth URLs після login actions (`admin` / `admin123`, див. `DEFAULT_DEV_ADMIN_*` у `user_manager.rs`), цілі канонічні Topcoat `/admin/*` + `/ui*` близнюки (TC-9d; таблиця §3.1 історична, канон — `ADMIN_URLS` у скрипті і контракт `tests/pa11y_ci_script.rs`).

### 3.1 Матриця URL (strict / planned)

| URL | Режим | Стан у `pa11y-ci.sh` | Примітка |
|-----|--------|----------------------|----------|
| `/ui/login` | unauthenticated | **strict** | `STRICT_URLS` |
| `/ui/admin/users` | auth actions | **strict** (`PA11Y_ADMIN_STRICT=1`) | `ADMIN_URLS` |
| `/ui/admin/security` | auth actions | **strict** | tablist OAuth2/SAML |
| `/ui/workers` | auth actions | **strict** | dashboard modal slice |
| `/ui` | auth actions | **strict** | dashboard home |
| `/ui/status` | auth actions | **strict** | status page |
| `/ui/health` | auth actions | **strict** | health page |
| `/ui/metrics` | auth actions | **strict** | metrics page |
| `/ui/admin` | auth actions | **strict** | admin dashboard home |
| `/ui/admin/config` | auth actions | **strict** | tablist General…Health |
| `/ui/admin/tenants` | auth actions | **strict** (S8) | tenant management |
| `/ui/admin/audit` | auth actions | **strict** (S8) | audit logs viewer |
| `/ui/admin/monitoring` | auth actions | **strict** (S8) | monitoring dashboard |
| `/ui/admin/instances` | auth actions | **strict** (S9) | model instances admin |
| `/ui/admin/topology` | auth actions | **strict** (S9) | topology admin |
| `/ui/admin/vm` | auth actions | **strict** (FM-031) | admin VM shell |
| `/ui/admin/workers` | auth actions | **strict** (FM-031) | admin workers shell |
| `/ui/admin/libs` | auth actions | **strict** (FM-031) | admin libraries shell |
| `/ui/admin/raid` | auth actions | **strict** (FM-031) | admin RAID shell |
| `/ui/libs` | auth actions | **strict** | libraries dashboard (маршрут `/ui/libs`, не `/ui/libraries`) |
| `/ui/vm` | auth actions | **strict** | VM instances |
| `/ui/raid` | auth actions | **strict** | RAID artifacts table |

**Зріз 2026-05-18 (S9):** `PA11Y_ADMIN_STRICT=1 bash bin/pa11y-ci.sh --start` — **0 errors** на login + 18 auth URLs.

**WCAG 2.2 (S10):** pa11y v9 не приймає `PA11Y_STANDARD=WCAG22AA`; використовуй `PA11Y_WCAG22=1` (axe `wcag22aa` tags + `WCAG2AA`):

```bash
PA11Y_WCAG22=1 PA11Y_ADMIN_STRICT=1 bash bin/pa11y-ci.sh --start
```

**Зріз S10:** **0 errors** на login + 18 auth URLs (audit filter labels).

```bash
# MSYS2: poolai вже на :8080
bash bin/pa11y-ci.sh

# strict admin (login fixture через pa11y actions)
PA11Y_ADMIN_STRICT=1 bash bin/pa11y-ci.sh

# або зібрати + підняти poolai, потім scan
bash bin/pa11y-ci.sh --start
```

### 3.2 CI merge gate (FM-019, S22)

| Job (workflow **CI**) | Коли | Що перевіряє |
|------------------------|------|----------------|
| **`pa11y-contract`** | Кожен push/PR на `main` | `cargo test --test pa11y_ci_script` — **24** `ADMIN_URLS` + `PA11Y_WCAG22` / login fixture у `bin/pa11y-ci.sh` |
| **`pa11y-wcag22`** | PR/push, якщо змінились `src/ui/**`, `bin/pa11y-ci.sh`, workflows, `tests/pa11y_ci_script.rs` | Reusable [`.github/workflows/a11y.yml`](../../.github/workflows/a11y.yml): `PA11Y_WCAG22=1`, `PA11Y_ADMIN_STRICT=1`, **0 errors** на login + 24 auth URLs |

Ручний повний прогін: `workflow_dispatch` у workflow **A11y (pa11y)**.

**Бюджет часу (TC-9d, фікс 45-хв timeout):** job скасовувався на `timeout-minutes: 45` — скани йшли серіально, кожен URL свіжим `npx pa11y@9` + Chrome + login, без outer cap: зависший Chrome не вбивався нічим, а pa11y default timeout 30с на весь прогін (Chrome init + login + axe) на навантаженому раннері давав timeout-и здоровим сторінкам. Тепер у скрипті: pa11y ставиться один раз (`npm install --prefix`), скани — пул `PA11Y_JOBS=4`, явний `timeout: 45000` + `wait: 1000` у конфігу, hard cap `timeout -k` 75с/URL (`PA11Y_URL_TIMEOUT`), таймінги фаз (build/install/scan) у лозі. Стеля scan-фази: ceil(25/4)×75с ≈ 7.5 хв. WCAG покриття не звужувалось: ті самі 25 URL, `WCAG2AA`+`wcag22aa`, threshold 0. **Продовження (CI red-jobs, main `1e23c69`, run 52002871685):** job знову скасувався рівно на 45 хв третій run поспіль (`3faf6f2`, `95b690f`, `1e23c69`), хоча scan стеля 7.5 хв, а той самий debug-build у Playwright job разом із усім suite вклався в 696 с; cache-крок Pa11y 0 с = cache miss. Отже час їла необмежена фаза поза scan: кандидати — puppeteer Chrome download всередині `npm install pa11y@9`, необмежений `wait` у cleanup, завислий пул. Тепер обмежено все: build cap `PA11Y_BUILD_TIMEOUT=1500`с, install cap `PA11Y_INSTALL_TIMEOUT=240`с і `PUPPETEER_SKIP_DOWNLOAD=1` + системний Chrome раннера (`executablePath`, `PA11Y_CHROME` override), watchdog пулу `PA11Y_SCAN_DEADLINE`, bounded cleanup (TERM→10с→KILL). Job тепер або зелений, або падає гучно у винній фазі до 45 хв. Логи job-ів публічний API не віддає (403 admin), тому фаза-винуватець до цього фікса не виміряна — чесно не вгадано.

**Playwright червоний, Pa11y зелений (CI red-jobs 3134fed, run 52132283728):** усі 16 джобів перераховано публічним API — 15 success / 1 failure / 0 cancelled; Pa11y зелений 2хв56с (третій зелений поспіль після обмеження фаз), єдиний червоний — `Playwright admin E2E / Playwright admin suite` 11хв05с, крок `Build poolai and run smoke tests` завершився exit 1 за 10хв16с (не timeout). Логи job-ів публічний API не віддає (403 admin), єдина анотація була «Process completed with exit code 1», тож імена впалих тестів публічно невідомі; visual бейзлайни (29 PNG) досі до-Topcoat (останній дотик 2026-12-16), регенерація — owner-gate PH-S37 `Update visual baselines`, фейкових PNG не робимо і покриття не звужуємо. Тому `bin/e2e-playwright.sh` у CI тепер біжить ті самі чотири групи, що й `npm run test:ci` (smoke/admin/a11y/visual), окремими названими фазами: cap `POOLAI_E2E_PHASE_TIMEOUT=600`с/фазу, усі фази біжать навіть при червоній, кожен впалий тест називається публічною `::error` анотацією з JSON-репорту Playwright, агрегатний exit лишається ненульовим. Наступний CI run покаже в анотаціях, чи червоний тільки visual (тоді PH-S37) чи й smoke/admin/a11y (тоді фікс за іменами). Контракт: `ci_playwright_phases_name_failed_tests_ci_red_3134fed` у `tests/pa11y_ci_script.rs`.

**Анотації назвали тести (CI #1815, main `c0ac794`, run 52187215944):** 16 джобів — 15 success / 1 failure (`Playwright admin E2E`), Pa11y зелений. Фази: smoke зелена; admin червона 153с — 3 jobs-спеки (lease columns / expired badge / migrating badge) створювали job через `request`-фікстуру без Bearer-токена і отримували 401 замість 201, VM create via form не знаходив рядок, бо список рендерився raw-JSON `<pre>` без `<tr>`; a11y червона 109с — `/admin/users`, `/admin/tenants`, `/admin/monitoring`, `/admin/updates-compat` (єдині сторінки з видимими checkbox / standalone-лінками: WCAG 2.2 AA target-size 24px проти UA ~13px checkbox і ~19px лінка; security-форми з checkbox сховані за табами і сторінка зелена); visual червона 251с — 24 названі snapshot-и, бейзлайни owner-gate PH-S37, фейкових PNG не робимо. Фікси банди `band/playwright-admin-a11y`: `adminAuthHeaders(page)` у спеках, VM-список через wire-таблицю, chrome CSS 24px target-и + placeholder-контраст + `color-scheme`, фокусований `tabindex=0` на scrollable `<pre>`, анотації тепер несуть і перші рядки помилок (axe rule id). Тести/WCAG/visual не послаблено. Контракт: `playwright_admin_a11y_roots_fixed_ci_1815`.

**Раунд 2 (CI #1816, main `b898bb8`, run 52290014342):** 16 джобів — 15 success / 1 failure (`Playwright admin E2E`), Pa11y і windows зелені, a11y-фаза зелена (target-size фікс спрацював). Admin червона 148с на одному тесті — `jobs page shows lease columns when present`: timeout 15с на `getByRole('columnheader', { name: /lease owner/i })` в обох спробах (retry теж), тоді як expired/migrating jobs-тести зелені, тобто рядки рендеряться. Корінь: Playwright/ARIA маплять `<th>` без `scope` у роль `cell`, `scope="col"` — у `columnheader`, `scope="row"` — у `rowheader`; legacy FM-019 `adminEnhanceTablesA11y` ставив `scope="col"` на кожен th, Topcoat-рендерери це загубили. Фікс банди `band/playwright-admin-2`: спільний wire-рендерер ставить `scope="col"` на th за замовчуванням, key/value смуги — `wireRowHeaderCell` (`scope="row"`), tenants-таблиця дістала `thead` + `scope="col"`, статичні заголовки users/topology — `scope="col"`, updates-compat — `scope="row"`. Visual досі червона 24 snapshot-и — owner-gate PH-S37, фейкових PNG не робимо. Контракт: `playwright_admin_lease_columnheader_scope_ci_1816`.

**Branch protection (рекомендація):** required checks `Pa11y script contract` + `Pa11y WCAG 2.2` (коли UI paths змінені).

**CI (канон):** [`.github/workflows/ci.yml`](../../.github/workflows/ci.yml) — `pa11y-contract` + `pa11y-wcag22`; reusable scan — [`.github/workflows/a11y.yml`](../../.github/workflows/a11y.yml); `PA11Y_WCAG22=1`.

Ручний одиночний URL:

```bash
npx pa11y http://127.0.0.1:8080/ui/admin/users --runner axe
```

Поріг strict URL: **0 errors** (`PA11Y_THRESHOLD`, default `0`). Admin без сесії може давати додаткові findings — optional крок у скрипті.

---

## 4. Що вже в коді (не дублювати в спринтах)

| Область | Файли |
|---------|--------|
| Modals (trap, Esc, `aria-modal`) | `src/ui/admin_common.js` |
| Forms (`aria-required`, labels) | `admin_common.js`, `admin/users.rs`, … |
| Tablist ARIA | `admin/security.rs`, `admin/config.rs`, `adminSyncTabA11y` |
| Dynamic tables | `adminEnhanceTablesA11y`, `adminObserveDynamicA11y` |
| Dashboard nav / search | `src/ui/mod.rs` (`dashMarkCurrentNav`, Ctrl+K) |
| Skip links / live regions | `admin/mod.rs`, FM-018 |
| Playwright axe 16/16 + stable contrast | `e2e/tests/a11y.spec.ts`, `helpers.ts` (`waitForAdminAxeReady`) |

---

## 5. Backlog (поза baseline)

- ~~Повний прохід dashboard modals (workers, libs, VM, RAID)~~ — **Partial ✅ 2026-05-18** (`src/ui/mod.rs`, `ui::dashboard_a11y_tests`).
- ~~`pa11y` / axe у CI~~ — **Partial ✅** `a11y.yml` + `bin/pa11y-ci.sh` (login + `PA11Y_ADMIN_STRICT` auth actions).
- ~~Оновлення застарілих `[ ]` у [`UI_IMPROVEMENTS_PLAN.md`](../UI_IMPROVEMENTS_PLAN.md)~~ — **Archived ✅ 2026-05-18** (S4 docs; канон §5.4 + цей runbook).
- ~~Розширити `ADMIN_URLS`: `/ui`, `/ui/admin/config`~~ — **Partial ✅ 2026-05-18** (S5; 6 auth URLs strict).

- ~~Admin subpages у `ADMIN_URLS`~~ — **Partial ✅ 2026-05-18** (S8–S9: tenants, audit, monitoring, instances, topology).
- ~~Admin vm/workers/libs/raid у `ADMIN_URLS` + axe Playwright~~ — **✅ FM-031** (2026-05-20; 21 auth URLs).
- ~~WCAG 2.2 локально~~ — **Partial ✅ S10** (`PA11Y_WCAG22=1`, 0 errors).
- ~~`PA11Y_WCAG22` у CI~~ — **Partial ✅ S11** (`a11y.yml` env).
- ~~Повний merge gate у `ci.yml`~~ — **Partial ✅ S22** (`pa11y-wcag22` + `pa11y-contract`; paths-filter).

**Last updated:** 2026-05-23 — PH-S14 high-contrast theme + Playwright axe `color-contrast` (`e2e/tests/a11y.spec.ts`, `bin/e2e-a11y-hc.sh`).

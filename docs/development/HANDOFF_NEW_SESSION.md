# Передача контексту новій сесії (PoolAI)

## 2026-12-28 (Muse Linux): TC-9d body i18n slice 4 — динамічні статус-рядки й wire-ключі generic-таблиць EN/UK, гілка `band/tc9d-i18n-slice4` поверх main `498611d`

- Reality-first: remote `main` = `498611dd3af10253f2a5d9b3b51f5d17af9ee920` (T8 cargo-deny), гілки `band/tc9d-i18n-slice4` у remote не було (404), дерево чисте, локальний snapshot-еквівалент `d91ef9a`. Owner-gate не чіпались, RS27-5 без змін, гілки не видалялись, `.github/workflows` не чіпались, фейкових PNG не робилось.
- Зріз: динамічні статус-рядки inline-скриптів (статус/hint/badge/empty-state, busy-тексти кнопок, value-слова клітинок `Yes`/`Disabled`/`unknown`, confirm/prompt фрагменти), залишковий статичний body-текст `p`/`div`/`span`/`a` і wire-ключі generic-таблиць. Таблиці `PAGE_STATUS_UK` (288 рядків) і `PAGE_WIRE_UK` (102) у `src/ui/topcoat_ui.rs` — єдине джерело, JS-словник `PAGE_UK` генерується з п'яти таблиць; разом i18n-таблиці тепер 766 рядків.
- Механізм: хром-скрипт розширив текстовий селектор на `p/td/span/div/small/a/summary/strong/b/li/h4`, додав точний + найдовший префіксний (`fetch error: ` + error) і суфіксний (`? This cannot be undone.`) збіг тільки по статус-таблиці, адопцію нового відомого англійського статусу при перезаписі елемента скриптом (poll/busy-тексти лишаються перекладними, невідомий server/wire текст не чіпається), `title` до атрибутного проходу, MutationObserver тепер і `characterData` (статус на наявному елементі перекладається одразу; власні переписування — no-op, циклу нема). Confirm/prompt — через `poolaiPageText` у місці виклику (11 місць; нативні діалоги не мають DOM-вузла), дефолтна мова en дає ідентичний текст. Wire-ключ без рядка (нове API-поле, gauge) лишається англійським fallback, доки не доданий у таблицю.
- Перевірки посилено, не послаблено: новий контракт `page_status_wire_i18n_tables_are_complete_tc9d` сканує власний source (статус-літерали, wireCell/raid-лейбли, empty-state аргументи, form/raid helper тексти, статичний body, value-слова; ≥400 входжень) і вимагає UK-рядок для кожного, таблиці сортовані/унікальні/без повторів раніших ключів, wire-ключі скриптів покриті явним списком; маркер ai-ml тесту уточнено під словник (hint-текст у хромі — не API-виклик, `aiMlSections`/script-літерали досі заборонені без ml). JS синтаксис `node --check` OK, поведінку верифіковано DOM-стабом 23/23 на справжньому хром-скрипті (точний/префікс/суфікс, wire-key th, busy-адопція, observer characterData, confirm/prompt, aria/title, EN назад). Межа чесно: Playwright/Pa11y локально не прогнались (у VM нема браузера), перший справжній прогін — CI; visual baselines (29 PNG) досі owner-gate PH-S37; e2e селектори не зачеплені (дефолт en).
- Гейт Linux цифрами: `cargo gate --test-ci` **PASS 406.6s** — fmt 3.7 PASS · ratio 0.6 PASS **95.83%** (floor 95) · deny 4.9 PASS обидва графи · clippy 1.4 PASS (теплий; холодний clippy 54.5 PASS у перерваному sigterm прогоні, перший прогін впав на власному unused-mut у новому тесті, виправлено і перегнано повністю) · test-ci 396.1 PASS **2484/0/7** (+1 новий контракт). Windows/MSYS2 не перевірялось.
- Лишилось тікетами: (1) CI вердикт цієї банди; Playwright visual червона до owner-gate PH-S37 (29 PNG); (2) T7 toolchain — локальний Linux stable уже 1.101.0, MSYS2-перевірка на боксі власника лишається; (3) фізичне видалення легасі — рішення власника; (4) workflow-частина CI disk — механізм із workflows permission; (5) нові wire-ключі API додавати в `PAGE_WIRE_UK` за потреби. RS27-5 без змін, owner-gate проєкти не чіпались.

## 2026-12-28 (Muse Linux): T8 cargo-deny — advisories scope `all` запінено, гілка `band/t8-cargo-deny` поверх main `abb8aa7`

- Суть: cargo-deny 0.22.0 звузив дефолт `unmaintained` з `all` до `workspace` і додав `unsound` з дефолтом `workspace`; `deny.toml` тепер явно пінить `unmaintained = "all"` + `unsound = "all"`, щоб транзитивні знахідки не зникали мовчки. Політику не послаблено, ignore не додано. Пін інструмента cargo-deny 0.22.3: gate deny-крок друкує встановлену версію проти піна (warn-only на mismatch), контракт `deny_toml_pins_advisory_scope_all` у `src/bin/poolai_gate.rs`, нотатка в `SECURITY.md` (застарілі пункти аудиту про chrono/deny.toml оновлено).
- Виміряно 0.22.3 до і після піна, обидва графи (`x86_64-pc-windows-gnu`, `x86_64-unknown-linux-gnu`): `advisories ok, bans ok, licenses ok` до і після (тільки duplicate-version warnings); явна політика нових знахідок не відкрила.
- Гейт Linux цифрами: `cargo gate --test-ci` **PASS 709.8s** — fmt 3.6 PASS · ratio 4.0 PASS **95.82%** (floor 95) · deny 4.1 PASS обидва графи, `cargo-deny 0.22.3 (pin 0.22.3)` · clippy 56.3 PASS · test-ci 641.9 PASS **2483/0/7** (+1 новий контракт). Windows/MSYS2 не перевірялось.
- Лишилось тікетами: (1) CI вердикт цієї банди; Playwright visual червона до owner-gate PH-S37 (29 PNG); (2) i18n slice 4; (3) T7 toolchain; (4) фізичне видалення легасі — рішення власника; (5) workflow-частина CI disk — механізм із workflows permission. RS27-5 без змін, owner-gate проєкти не чіпались, `.github/workflows` не чіпались.

## 2026-12-28 (Muse Linux): Playwright admin раунд 2 — lease columnheader scope CI #1816, гілка `band/playwright-admin-2` поверх main `b898bb8`

- Reality-first цифрами (публічний GitHub API + анотації, не лист): remote `main` = `b898bb8475d7d2d1dc361e3baf135ccb980e2977`, гілки `band/playwright-admin-2` не було (404), checkout чистий, локальний snapshot-еквівалент `670c869`. CI run `52290014342` (#1816) = **failure, 16 джобів: 15 success / 1 failure / 0 cancelled** (windows і Pa11y WCAG 2.2 зелені), червоний тільки `Playwright admin E2E / Playwright admin suite`. Анотації: smoke й a11y фази зелені (target-size фікс #1815 спрацював); admin червона 148с на **одному** тесті — `jobs page shows lease columns when present (PH-S96, PH-S152 wasm)`, timeout 15с на `getByRole('columnheader', { name: /lease owner/i })` в обох спробах (retry теж), тоді як expired/migrating jobs-тести зелені — рядки рендеряться, заголовки є в DOM; visual червона — 24 названі snapshot-и, бейзлайни 29 PNG owner-gate PH-S37, фейкових PNG не робилось, visual з `test:ci` не різався.
- Корінь доведено джерелом рольового рушія Playwright (`playwright-core` injected script): `TH` без `scope` → роль `cell`, `scope="col"` → `columnheader`, `scope="row"` → `rowheader`. Legacy FM-019 `adminEnhanceTablesA11y` (`src/ui/admin_common.js`) ставив `scope="col"` на кожен th динамічних таблиць, Topcoat-рендерери це загубили при міграції — єдиний `columnheader`-локатор у спеках і впав. Фікс без послаблення тестів/WCAG: спільний `wireCell('th', …)` ставить `scope="col"` за замовчуванням (jobs/instances/security/monitoring/libraries/raid/wire-таблиці), новий `wireRowHeaderCell` (`scope="row"`) для key/value смуг (wire-об'єкти, grid-pricing, updates-compat strip, topology stats/node resources), tenants-таблиця дістала `thead` + `scope="col"`, статичні заголовки users/topology — `scope="col"`, updates-compat — `scope="row"`; bare `<th>("…")` у Topcoat не лишилось. Runbook §3.2 оновлено. Контракт: `playwright_admin_lease_columnheader_scope_ci_1816` у `tests/pa11y_ci_script.rs`. Живий стенд (debug, порт 18080): `/admin/jobs|users|topology|updates-compat|tenants` усі 200 і несуть scope у відданому HTML/JS. Справжній Playwright локально не ганявся (браузера у VM нема, системний Chromium заблокований політикою) — перший справжній вердикт CI: admin має позеленіти, visual лишиться червоним до PH-S37.
- Гейт Linux цифрами: `cargo gate --test-ci` **PASS 716.6s** — fmt 3.4 PASS · ratio 3.0 PASS **95.82%** (floor 95) · deny 3.7 PASS обидва графи · clippy 60.5 PASS · test-ci 646.0 PASS **2482/0/7** (+1 новий контракт). Чесно про шлях: перший прогін gate перервав рестарт рантайму, другий впав на lld bus error на пошкоджених рестартом артефактах — `cargo clean -p poolai` (6994 файли, 10.8 GiB) і повний перегін дав PASS вище; кодових падінь не було.
- Лишилось тікетами: (1) CI вердикт цієї банди — admin зелена очікується, якщо ні, анотація `failure details` назве тест і помилку; (2) **owner-gate**: запуск PH-S37 `Update visual baselines` в Actions → PR з 29 PNG → merge, до того visual червона і job загалом червоний; (3) i18n slice 4: динамічні статус-рядки й wire-ключі generic-таблиць; (4) T7 toolchain Rust 1.101.0; (5) фізичне видалення легасі файлів — рішення власника; (6) workflow-частина CI disk — механізм із workflows permission. RS27-5 без змін, owner-gate проєкти не чіпались, гілки не видалялись, `.github/workflows` не чіпались.

## 2026-12-28 (Muse Linux): Playwright admin/a11y корені CI #1815, гілка `band/playwright-admin-a11y` поверх main `c0ac794`

- Reality-first цифрами (публічний GitHub API + анотації): remote `main` = `c0ac794d3ddacf1a444608c18e43b6b5540e42f2`, гілки `band/playwright-admin-a11y` не було (404), checkout чистий, локальний еквівалент `b46a68d`. CI run `52187215944` (#1815) = **failure, 16 джобів: 15 success / 1 failure / 0 cancelled**, червоний тільки `Playwright admin E2E / Playwright admin suite`; Pa11y WCAG 2.2 зелений. Анотації попередньої банди спрацювали: smoke зелена; admin червона 153с — 4 тести (`jobs page shows lease columns`, `jobs page shows expired lease badge`, `jobs page shows migrating status badge`, `vm page creates instance via form`); a11y червона 109с — 4 сторінки (`/admin/users`, `/admin/tenants`, `/admin/monitoring`, `/admin/updates-compat`); visual червона 251с — 24 названі snapshot-и, бейзлайни 29 PNG owner-gate PH-S37, фейкових PNG не робилось, visual не різався.
- Корені, відтворені локально на живому стенді (debug `enterprise,cloud,test-utils`): (1) три jobs-спеки створювали job через Playwright `request`-фікстуру без Bearer-токена — `POST /api/v1/jobs` відповідає 401 `AUTH_MISSING_HEADER` замість очікуваних 201 (перевірено curl: без токена 401, з токеном 201); (2) VM-список рендерився raw-JSON `<pre>` через `poll_script`, жодного `<tr>` — тест чекав рядок з іменем і UUID; (3) a11y: впалі сторінки — єдині з видимими checkbox (users 1, tenants 2, monitoring 2) або standalone-лінками+`<pre>` (updates-compat 12 лінків) — WCAG 2.2 AA axe `target-size` 24px проти UA ~13px checkbox і ~19px лінка; security з 3 checkbox зелена, бо форми сховані за табами (`display:none` до взаємодії). jsdom+axe по живому DOM — 0 порушень поза layout-правилами, палітра темна вся ≥4.5:1 крім UA placeholder (~3.8:1) і невикористаних danger/secondary. Справжній Chromium локально не скачався (download timeout + протухла картка схвалення двічі) — axe rule id локально не виміряний, чесно; наступний CI назве його анотацією.
- Фікси без послаблення тестів/WCAG: `adminAuthHeaders(page)` у `e2e/tests/helpers.ts` + заголовки у 3 jobs-спеках і `createJobViaApi`; VM-список через спільний wire-табличний рендерер (`wireLoadInto`, рядок на інстанс, id+name клітинки; jsdom-верифікація: TABLE 2 рядки); chrome CSS — checkbox/radio 24x24, лінки `inline-block` min-height 24px, button/input/select/textarea/summary min-height 24px, `::placeholder` muted-токен, `color-scheme` за темою; scrollable `<pre>` фокусований (`tabindex=0`, 10 динамічних + статичний updates-compat); a11y-спека називає rule id+target у повідомленні, `bin/e2e-playwright.sh` анотує перші рядки помилок з JSON-репорту (`failure details`). Runbook §3.2 оновлено. Контракт: `playwright_admin_a11y_roots_fixed_ci_1815` у `tests/pa11y_ci_script.rs` (перший прогін gate впав на власному assert-екрануванні контракту, виправлено і перегнано повністю).
- Гейт Linux цифрами: `cargo gate --test-ci` **PASS 742.4s** — fmt 3.8 PASS · ratio 4.3 PASS **95.82%** (floor 95) · deny 5.1 PASS обидва графи · clippy 66.1 PASS · test-ci 663.1 PASS **2481/0/7** (+1 новий контракт). Спеки парсяться (`playwright test --list admin a11y` = 54 тести), `bash -n` OK. Windows/MSYS2 і справжній Playwright локально не ганялись (нема браузера) — перший справжній вердикт CI: admin/a11y мають позеленіти, visual лишиться червоним до PH-S37.
- Лишилось тікетами: (1) CI вердикт цієї банди — якщо a11y ще червона, анотація `failure details` назве axe rule id, фікс за ним наступною бандою; (2) **owner-gate**: запуск PH-S37 `Update visual baselines` в Actions → PR з 29 PNG → merge; (3) i18n slice 4: динамічні статус-рядки й wire-ключі generic-таблиць; (4) T7 toolchain Rust 1.101.0; (5) фізичне видалення легасі файлів — рішення власника; (6) workflow-частина CI disk — механізм із workflows permission. RS27-5 без змін, owner-gate проєкти не чіпались, гілки не видалялись, `.github/workflows` не чіпались.

## 2026-12-27 (Muse Linux): CI red-jobs 3134fed — 16 джобів перераховано, Playwright називає впалі тести, гілка `band/ci-red-3134fed` поверх main `3134fed`

- Reality-first цифрами (публічний GitHub API; лист GitHub показує лише частину): remote `main` = `3134fed618bbf1e604437d377ee487a2ef87b60c` (i18n slice 3), CI run `52132283728` (#1814) = **failure, 16 джобів: 15 success / 1 failure / 0 cancelled**. Success: Vision manifest FM drift gate (PH-S205) 47с, Test Suite ubuntu 15хв38с, Test Suite windows 1год54хв42с, Check (no features) 58с, Detect UI/pa11y/E2E changes 7с, Pa11y script contract 43с, Check Features jwt,https 1хв21с / raft 1хв06с / https 1хв14с / jwt 1хв05с / cloud,cloud-sdk 2хв41с, OpenAPI gap audit 47с, Rust diagnostics 1хв54с, Rust LOC ratio hold gate (PH-S165) 46с, Pa11y WCAG 2.2 2хв56с. Failure: `Playwright admin E2E / Playwright admin suite` 11хв05с, крок `Build poolai and run smoke tests` exit 1 за 10хв16с (не timeout, не cancel). Pa11y зелений третій run поспіль (4хв55с → 3хв01с → 2хв56с) — обмеження фаз попередніх банд спрацювало. Documentation run на тому ж коміті — success.
- Корінь за доказами, без вгадування імен тестів: логи job-ів публічний API не віддає (403, треба admin), єдина failure-анотація — «Process completed with exit code 1», локальне відтворення в браузері недоступне (Chromium download не схвалено вчасно). Visual бейзлайни 29 PNG досі до-Topcoat (останній дотик 2026-12-16, міграція 2026-12-26), тож visual-фаза детерміновано червона до регенерації; чи червоні також smoke/admin/a11y — публічно невідомо, і саме ця сліпота є фіксованим дефектом банди. Регенерація бейзлайнів — **owner-gate PH-S37** (`Update visual baselines` workflow), фейкових PNG не робилось, тести/WCAG/visual пороги не послаблено, `.github/workflows` не чіпались (snapshot-push їх не доставляє, 403).
- Фікс одним зрізом у `bin/e2e-playwright.sh`: CI біжить ті самі чотири групи, що й `npm run test:ci` (smoke/admin/a11y/visual, `e2e/package.json` без змін), окремими названими фазами — cap `POOLAI_E2E_PHASE_TIMEOUT=600`с/фазу (`timeout -k 10s`), усі фази біжать навіть при червоній, `--reporter=list,json`, кожен впалий тест називається публічною `::error` анотацією з JSON-репорту Playwright (чанки по 8), плюс анотації фази й підсумку; фаза без JSON-репорту називається окремо; агрегатний exit ненульовий при будь-якій червоній фазі, stand smoke після червоного suite не біжить (семантика збережена). Механіку верифіковано стабом (фейковий `npx` + health-endpoint): visual червоний → усі 4 фази, анотації з іменами, exit 1; усі зелені → exit 0. Справжній Playwright локально не прогнався (нема браузера) — перший справжній прогін CI, його анотації покажуть імена.
- Контракт: новий тест `ci_playwright_phases_name_failed_tests_ci_red_3134fed` у `tests/pa11y_ci_script.rs` пінить фази/cap/JSON/анотації/агрегатний exit і забороняє `--retries`/порогові послаблення; старий assert `npm run test:ci` замінено піном фаз + незмінного `test:ci` у package.json. Runbook §3.2 оновлено цифрами run-у.
- Гейт Linux цифрами: `cargo gate --test-ci` **PASS 717.0s** — fmt 3.7 PASS · ratio 3.8 PASS **95.84%** (floor 95; було 95.87 — shell CI-glue виріс) · deny 4.8 PASS обидва графи · clippy 67.4 PASS · test-ci 637.4 PASS **2480/0/7** (+1 новий контракт). Windows/MSYS2 не перевірялось.
- Лишилось тікетами: (1) CI вердикт цієї банди: анотації Playwright назвуть впалі тести — якщо тільки visual, далі owner-gate PH-S37; якщо smoke/admin/a11y, фікс за іменами наступною бандою; (2) **owner-gate**: запуск PH-S37 `Update visual baselines` в Actions → PR з 29 PNG → merge; (3) i18n slice 4: динамічні статус-рядки й wire-ключі generic-таблиць; (4) T7 toolchain Rust 1.101.0; (5) фізичне видалення легасі файлів — рішення власника; (6) workflow-частина CI disk — механізм із workflows permission. RS27-5 без змін, owner-gate проєкти не чіпались, гілки не видалялись.

## 2026-12-27 (Muse Linux): TC-9d body i18n slice 3 — placeholder-и, option текст, aria-label-и EN/UK, гілка `band/tc9d-i18n-slice3` поверх main `3745057`

- Reality-first: remote `main` = `3745057ed9508c247392b0f40f0db909487e2c4e` (i18n slice 2), GSV remote `main` = `c367e2b` (реєстр 16 і плани 2027 уже в main); чистий worktree того ж вмісту, нова гілка від нього. Вибір проти T7 toolchain 1.101.0 цифрами: локальний stable на Linux VM — 1.100.1, T7 потребує rustup update на VM плюс MSYS2-перевірки на боксі власника (тут недоступна), а `rust-toolchain.toml` і так плаває за stable; slice 3 — один файл і відомий gate. T7 лишається тікетом. Owner-gate не чіпались, RS27-5 без змін, гілки не видалялись, `.github/workflows` не чіпались.
- Зріз: усі статичні `placeholder` (49 входжень), `aria-label` (45) і `option` тексти (55) Topcoat сторінок + config select опції, що будує inline-скрипт (5: Trace/Debug/Info/Warn/Error). Таблиця `PAGE_ATTRS_UK` (84 рядки) у `src/ui/topcoat_ui.rs` — єдине джерело, JS-словник `PAGE_UK` генерується з трьох таблиць (спільні ключі Operator/Users/cpu_usage не дублюються); ідентифікатори й приклади (`worker_id`, `my-model-lib`, `1.0.0`) мапляться самі в себе, option `value` ніколи не змінюється — тільки видимий текст.
- Механізм: хром-скрипт додав `option` до текстового селектора (перший текстовий вузол, як button/label/th) і атрибутний прохід `[placeholder]`/`[aria-label]` з тим самим orig/UK guard-ом (оригінал у `dataset.poolaiI18nPh`/`poolaiI18nAria`, script-set значення не затираються), перемикання EN↔UK оборотне; MutationObserver тепер ловить і динамічні option/placeholder/aria-label піддерева (зміна атрибута вже наявного елемента скриптом перекладеться на наступному apply, не миттєво — чесна межа).
- Перевірки посилено, не послаблено: новий контракт `page_attrs_i18n_table_is_complete_tc9d` сканує власний source (placeholder/aria-label літерали, статичні option включно з value `>`/`<`, config `{ value, label }` опції) і вимагає UK-рядок для кожного (≥150 входжень), таблиця сортована/унікальна/без повторів раніших ключів; assert селектора в контракті slice 2 оновлено під розширений механізм. JS синтаксис `node --check` OK, поведінку верифіковано DOM-стабом 8/8 на справжньому хром-скрипті (placeholder, aria-label, option текст без value, button регресія, script-set guard, EN назад ×3). Межа чесно: Playwright/Pa11y локально не прогнались (у VM нема браузера), перший справжній прогін — CI; visual baselines (29 PNG) досі легасі DOM, фейкових PNG не робилось; дефолтна мова en, e2e селектори не зачеплені.
- Гейт Linux цифрами: `cargo gate --test-ci` **PASS 728.4s** — fmt 4.2 PASS · ratio 3.7 PASS **95.87%** (floor 95; без змін) · deny 5.3 PASS обидва графи · clippy 64.1 PASS · test-ci 651.1 PASS **2479/0/7** (+1 новий контракт). Windows/MSYS2 не перевірялось.
- Лишилось тікетами: (1) CI вердикт цієї банди + попередніх: Pa11y зелений чи гучний fail у фазі, Playwright червоний до перегенерації бейзлайнів; (2) **owner-gate**: запуск PH-S37 `Update visual baselines` у Actions (або браузерний стенд) → PR з 29 PNG → merge; (3) i18n slice 4: динамічні статус-рядки й wire-ключі generic-таблиць; (4) T7 toolchain Rust 1.101.0 (rustup update Linux + MSYS2, MSRV не піднімати); (5) фізичне видалення легасі файлів — рішення власника; (6) workflow-частина CI disk — механізм із workflows permission. RS27-5 без змін, owner-gate проєкти не чіпались.

## 2026-12-27 (Muse Linux): TC-9d body i18n slice 2 — кнопки, лейбли, заголовки таблиць EN/UK, гілка `band/tc9d-i18n-slice2` поверх main `0a5904c`

- Reality-first: remote `main` = `0a5904c7f1b66fd56a48cf670c22e560c90a7940` (CI red-jobs), гілки slice 2 у remote не було; чистий worktree того ж вмісту, нова гілка від нього. Реєстр GSV і плани 2027 не чіпались, owner-gate не чіпались, RS27-5 без змін, гілки не видалялись, `.github/workflows` не чіпались.
- Зріз: усі статичні `button`/`label`/`th` літерали Topcoat сторінок (113 унікальних, включно з checkbox-лейблами) + динамічні, що будують inline-скрипти (`label:` колонки/поля security+config, header-масиви instances/tenants/monitoring/libs/raid/jobs, grid-pricing key/value заголовки, row-action кнопки View/Edit/Usage/Quota/Lease/Renew/Patch/View Details/Uninstall/Save Configuration/Restore from Snapshot). Таблиця `PAGE_CONTROLS_UK` (180 рядків) у `src/ui/topcoat_ui.rs` — єдине джерело, JS-словник `PAGE_UK` генерується з неї разом із `PAGE_HEADINGS_UK` slice 1 (спільні ключі не дублюються); ідентифікатори (`ID`, `GPU`, `VM`) мапляться самі в себе.
- Механізм: хром-скрипт переписує перший текстовий вузол `h1/h2/h3/title/button/label/th` (вкладені span/checkbox зберігаються, пробіли по краях зберігаються), `[data-i18n]` хрому пропускає, busy-текст кнопок (`Logging in…`, `Running demo…`) не затирає — чіпає тільки оригінал або його UK-рядок, перемикання EN↔UK оборотне. Динамічні рядки після першого пейнтa перекладає MutationObserver (childList; власні переписування — characterData, циклу нема).
- Перевірки посилено, не послаблено: новий контракт `page_controls_i18n_table_is_complete_tc9d` сканує власний source (статика, `label:`-спеки без select-опцій, grid-pricing, monitoring-масиви, явний список динамічних) і вимагає UK-рядок для кожного літерала (≥200 входжень), таблиця сортована/унікальна/без повторів заголовків; контракт сам знайшов пропущений лейбл `Require MFA`. JS синтаксис `node --check` OK, поведінку верифіковано DOM-стабом 8/8 (статика, динамічна кнопка, busy-текст, відновлення, checkbox-лейбл, EN назад). Межа чесно: Playwright/Pa11y локально не прогнались (у VM нема браузера), перший справжній прогін — CI; visual baselines (29 PNG) досі легасі DOM, фейкових PNG не робилось; дефолтна мова en, e2e селектори не зачеплені.
- Гейт Linux цифрами: `cargo gate --test-ci` **PASS 841.7s** — fmt 3.8 PASS · ratio 3.9 PASS **95.87%** (floor 95; було 95.86) · deny 5.7 PASS обидва графи · clippy 157.2 PASS · test-ci 671.1 PASS **2478/0/7** (+1 новий контракт). Windows/MSYS2 не перевірялось.
- Лишилось тікетами: (1) CI вердикт цієї банди + попередньої: Pa11y зелений чи гучний fail у фазі, Playwright червоний до перегенерації бейзлайнів; (2) **owner-gate**: запуск PH-S37 `Update visual baselines` у Actions (або браузерний стенд) → PR з 29 PNG → merge; (3) i18n slice 3: placeholder-и, `option` текст, aria-label-и, динамічні статус-рядки й wire-ключі generic-таблиць; (4) фізичне видалення легасі файлів — рішення власника; (5) workflow-частина CI disk — механізм із workflows permission. RS27-5 без змін, owner-gate проєкти не чіпались.

## 2026-12-27 (Muse Linux): CI red-jobs — перераховано всі 16 джобів, Pa11y фази обмежено, гілка `band/ci-red-jobs` поверх main `1e23c69`

- Reality-first цифрами (публічний GitHub API, лист GitHub показує лише частину): remote `main` = `1e23c6908086e7ad97adc134982c866ccf03df19`, останній CI run `52002871685` = **failure, 16 джобів: 14 success / 1 failure / 1 cancelled**. Success: Vision manifest FM drift, Pa11y script contract, Rust LOC ratio, Check Features (raft), Check (no features), Check Features (jwt), Test Suite (windows-latest) 48м41с, Check Features (jwt,https), OpenAPI gap audit, Test Suite (ubuntu-latest) 15м14с, Check Features (cloud,cloud-sdk), Check Features (https), Rust diagnostics, Detect UI/pa11y/E2E changes. **Failure: Playwright admin E2E / Playwright admin suite**, крок `Build poolai and run smoke tests` exit 1, 696 с. **Cancelled: Pa11y WCAG 2.2**, анотація `exceeded the maximum execution time of 45m0s`, крок pa11y 2698 с. Documentation run на тому ж main — success, Benchmarks (schedule) — success. Ubuntu disk-full і T1 цим закриті зеленим ubuntu вдруге поспіль; реєстр 16 і плани 2027 у GSV main не зливались (окреме рішення власника), owner-gate не чіпались, RS27-5 без змін, гілки не видалялись, `.github/workflows` не чіпались (snapshot-push 403, GitHub App без workflows permission).
- Корінь Pa11y за цифрами, без вгадування фази: cancel рівно 45 хв третій run поспіль (`3faf6f2`, `95b690f`, `1e23c69`), хоча scan стеля ceil(25/4)×75с ≈ 7.5 хв, а той самий debug-build `enterprise,cloud,test-utils` у Playwright job разом із усім suite вклався в 696 с; cache-крок Pa11y 0 с = cache miss. Логи job-ів публічний API не віддає (403, потрібні admin rights), тож винна фаза не виміряна. Необмеженими лишались: puppeteer Chrome download всередині `npm install pa11y@9`, сам build, пул без watchdog, `wait` у cleanup. Фікс у `bin/pa11y-ci.sh`: системний Chrome раннера (`detect_chrome`, `PA11Y_CHROME` override) + `PUPPETEER_SKIP_DOWNLOAD=1` + `executablePath` в обох конфігах, install cap `PA11Y_INSTALL_TIMEOUT=240`с, build cap `PA11Y_BUILD_TIMEOUT=1500`с, watchdog пулу `PA11Y_SCAN_DEADLINE` з частковими логами, bounded cleanup TERM→10с→KILL. WCAG не послаблено: 25 URL, `WCAG2AA`+`wcag22aa`, threshold 0. Механіку верифіковано стабом (fake health + fake pa11y): 25/25 OK за 7 с, `executablePath` у конфігу, зависший pa11y вбито cap-ом 3 с (25× FAIL 124, exit 1, 28 с), watchdog deadline 4 с вбив воркерів (exit 1, 7 с). Справжній Pa11y локально не прогнався (у VM нема браузера) — перший справжній вердикт CI на цій гілці/main; тепер job або зелений, або падає гучно у винній фазі до 45 хв.
- Корінь Playwright: `test:ci` = smoke+admin+a11y+visual, visual бейзлайни 29 PNG досі до-Topcoat DOM і без хрому — детермінований червоний за картинкою, селектори вже Topcoat (попередня банда). Перегенерувати можна тільки там, де є браузер: workflow `update-visual-baselines.yml` (PH-S37) існує, але тільки `workflow_dispatch`, а GitHub MCP Actions-інструментів не має і snapshot-push workflow не доставляє — це owner-gate крок (один запуск PH-S37 у Actions або браузерний стенд), фейкових PNG не робилось, visual з `test:ci` не вирізався (це було б послабленням). У `bin/e2e-playwright.sh` додано build cap `POOLAI_E2E_BUILD_TIMEOUT=1500`с і bounded stand-stop у cleanup (60 с), щоб наступний лог показував фази цифрами.
- Контракт: новий тест `ci_scripts_bound_every_phase_ci_red_jobs` у `tests/pa11y_ci_script.rs` пінить усі cap-и, skip-download, watchdog, bounded cleanup і забороняє тихе звуження `test:ci`/WCAG. Runbook §3 оновлено цифрами run-у.
- Гейт Linux цифрами: `cargo gate --test-ci` **PASS 740.1s** — fmt 4.7 PASS · ratio 5.4 PASS **95.86%** (floor 95; було 95.92 — shell CI-glue виріс) · deny 6.0 PASS обидва графи · clippy 67.0 PASS · test-ci 657.2 PASS **2477/0/7** (+1 новий контракт). Windows/MSYS2 не перевірялось, Playwright/Pa11y локально без браузера не ганялись.
- Лишилось тікетами: (1) CI вердикт цієї банди: Pa11y зелений чи гучний fail у фазі; Playwright лишиться червоним до перегенерації бейзлайнів; (2) **owner-gate**: запуск PH-S37 `Update visual baselines` у Actions (або браузерний стенд) → PR з 29 PNG → merge; (3) workflow-частина CI disk (диск раннера/target з кешу) — механізм із workflows permission; (4) i18n slice 2 (кнопки/лейбли/таблиці); (5) фізичне видалення легасі файлів — рішення власника. RS27-5 без змін, owner-gate проєкти не чіпались.

## 2026-12-26 (Muse Linux): TC-9d body i18n slice 1 — заголовки й тайтли EN/UK, гілка `band/tc9d-i18n-headings` поверх main `95b690f`

- Reality-first: remote `main` = `95b690fb46bcb9301edf2e60ede8ebf8169a6bb7` (theme/i18n parity chrome), свіжий worktree від нього, дерево чисте. CI-вердикт на `95b690f` доступними інструментами не видно — чесно невідомий, зелене не вигадано; реєстр GSV не чіпався (власник чекає CI-вердикту poolAI), owner-gate не чіпались, RS27-5 без змін, гілки не видалялись, `.github/workflows` не чіпались.
- Обрано тікет (3) з попередньої банди — повний i18n тіл сторінок; перший безпечний зріз: усі статичні тайтли й заголовки `h1`/`h2`/`h3` усіх Topcoat сторінок. Інвентар: 112 унікальних рядків, 148 входжень (33 документи). Таблиця `PAGE_HEADINGS_UK` у `src/ui/topcoat_ui.rs` — єдине джерело, JS-словник `PAGE_UK` генерується з неї (копії в JS нема, дрейфу нема); хром-скрипт переписує тільки перший текстовий вузол заголовка, вкладені count-`span` (monitoring) зберігаються, оригінал тримається в `dataset.poolaiI18nOrig`, перемикання EN↔UK оборотне, ідентифікатори (`PoolAI`, `cpu_usage` тощо) мапляться самі в себе.
- Перевірки посилено, не послаблено: новий контракт `page_headings_i18n_table_is_complete_tc9d` сканує власний source і вимагає UK-рядок для кожного статичного літерала заголовка/тайтла (≥130 входжень), таблиця сортована й унікальна, згенерований скрипт несе таблицю без плейсхолдера. Межа чесно: Playwright/Pa11y локально не прогнались (у VM нема браузера), перший справжній прогін — CI; visual baselines (29 PNG) досі легасі DOM без хрому, фейкових PNG не робилось.
- Гейт Linux цифрами: `cargo gate --test-ci` **PASS 250.1s** (теплий target; перший прогін перервав рестарт рантайму посеред test-ci після fmt/ratio/deny/clippy PASS, другий прогнано повністю) — fmt 3.9 PASS · ratio 0.9 PASS **95.92%** (floor 95) · deny 8.3 PASS обидва графи · clippy 1.9 PASS (кеш; холодний clippy того ж коду 151.9 PASS у перерваному прогоні) · test-ci 235.1 PASS **2476/0/7** (+1 новий контракт). Windows/MSYS2 не перевірялось.
- Лишилось тікетами: (1) CI вердикти на новому main: ubuntu disk-full/T1, Playwright, Pa11y; (2) visual baselines (29 PNG) перегенерувати там, де є браузерний стенд/CI; (3) i18n slice 2: кнопки, лейбли, заголовки таблиць і динамічні рядки тіл сторінок (заголовки/тайтли/хром уже паритетні); (4) фізичне видалення легасі файлів — рішення власника закрити `topcoat-ui`-less шлях + механізм із deletions, snapshot-push не вміє. RS27-5 без змін, owner-gate не чіпались.

## 2026-12-26 (Muse Linux): TC-9d Topcoat theme/i18n parity, гілка `band/tc9d-theme-i18n` поверх main `5de4547`

- Reality-first: remote `main` = `5de4547` (CI disk strip). CI-вердикт на `5de4547` доступними інструментами не видно (GitHub MCP без Actions, сторінка коміта checks не показує) — чесно невідомий; реєстр GSV і плани 2027 не чіпались (власник чекає CI-вердикту poolAI), owner-gate не чіпались, RS27-5 без змін, гілки не видалялись.
- Аудит до: Topcoat сторінки (33 документи, 43 маршрути) рендерили фіксований `lang="en"` і жодної теми — легасі вподобання `poolai_theme` (dark/light/high-contrast) і `poolai_ui_lang` (en/uk) мовчки ігнорувались, visual-матриця і high-contrast axe перевіряли нестилізований DOM як є.
- Фікс: спільний хром на всі 33 документи (`chrome_head`/`chrome_bar` у `src/ui/topcoat_ui.rs`, один без-cfg `RawScript`): CSS-змінні генеруються з легасі констант `themes.rs` (`DARK/LIGHT/HIGH_CONTRAST_THEME`, дрейфу токенів нема), селектори `[data-poolai-theme=...]`, head-скрипт штампує тему й мову на кореневий елемент до першого пейнтa з тих самих ключів localStorage (`poolai_theme`, `poolai_ui_lang`, дефолти dark/en, `ua`→`uk` як легасі), тулбар з перемикачами теми (3) і мови (EN/UK, легасі id `poolai-lang-toggle`, `aria-pressed`), підписи хрому перекладаються en/uk, `[data-i18n]` з відомим ключем застосовується при перемиканні, події `poolai:langchange`/`poolai:themechange`, `window.PoolAiI18n`/`poolaiApplyTheme` як легасі. Тіла сторінок лишаються англійським fallback — повний переклад рядків кожної сторінки окремий тікет нижче, паритет тут не перебільшено.
- Перевірки не послаблено, а посилено: e2e `expectVisualLang` тепер асертить реальну примлену мову (було фіксований en), новий `expectVisualTheme` асертить `data-poolai-theme` у visual-матриці (3 тести) і high-contrast axe (реальна HC-тема замість нестилізованого DOM). Новий контракт `every_page_carries_theme_i18n_chrome_tc9d` у gate: усі 43 маршрути несуть хром, токени звірені з легасі константами. Спеки парсяться (85 тестів, `--list`).
- Межа перевірки чесно: Playwright/Pa11y локально не прогнались — у цій VM нема придатного браузера; перший справжній прогін visual/axe/Pa11y — CI. Visual baselines (29 PNG) досі легасі DOM і тепер ще й без хрому — перегенерувати на браузерному стенді/CI, фейкових PNG не робилось.
- Гейт Linux цифрами: `cargo gate --test-ci` **PASS 718.1s** — fmt 3.6 PASS · ratio 4.2 PASS **95.92%** (floor 95) · deny 5.3 PASS обидва графи · clippy 62.2 PASS · test-ci 642.8 PASS **2475/0/7** (+1 новий контракт). Windows/MSYS2 не перевірялось. Нотатка середовища: gate двічі падав на лінкуванні через вичерпану логічну квоту диска VM (393 ГБ target-кешів екосистеми, `Disk quota exceeded`/lld bus error, не тести); звільнено найстаріший інтегрований кеш `poolAI-tc9b/target` (тільки build-артефакти) і gate пройшов повністю.
- Лишилось тікетами: (1) CI вердикти на новому main: ubuntu disk-full/T1, Playwright, Pa11y; (2) visual baselines (29 PNG) перегенерувати там, де є браузерний стенд/CI; (3) повний i18n рядків тіл Topcoat сторінок (хром і мова вже паритетні); (4) фізичне видалення легасі файлів — рішення власника закрити `topcoat-ui`-less шлях + механізм із deletions, snapshot-push не вміє. RS27-5 без змін, owner-gate не чіпались.

## 2026-12-26 (Muse Linux): CI ubuntu disk-full — strip symbols, гілка `band/ci-disk-strip` поверх main `3faf6f2`

- Reality-first: remote `main` = `3faf6f2` (Pa11y фікс), стара `band/ci-ubuntu-disk` `21616f3` окремо, strip у main ще не було. Причина: CI ubuntu на `2fd2cea` впав `No space left on device` раннера, не на тестах; T1 вердикт досі чекає зеленого ubuntu.
- Фікс: `strip = "symbols"` у `[profile.dev]` і `[profile.test]`, line tables (`debug = 1`) лишаються — багато feature-set бінарників в одному `target/` менші, диск раннера легший. Workflow частина (звільнення диска, target геть з кешу) snapshot-push не доставляється: GitHub App без workflows permission, 403, блокер доступу записано раніше.
- Гейт Linux цифрами: `cargo gate --test-ci` **PASS 920.6s** — fmt 3.5 · ratio 4.1 **95.92%** · deny 5.5 обидва графи · clippy 157.1 · test 750.4 **2474/0/7**. Windows/MSYS2 не перевірялось.
- Далі: CI на новому main = вердикт T1, Playwright і Pa11y; visual baselines, фізичне видалення легасі за рішенням власника. RS27-5 без змін, owner-gate не чіпались.

## 2026-12-26 (Muse Linux): TC-9d Pa11y 45-хв timeout — корінь і фікс, гілка `band/tc9d-pa11y-timeout` поверх main `1f4fe4a`

- Reality-first: remote `main` = `1f4fe4a` (parent `59330ee`, Playwright селектори Topcoat DOM). Цілі Pa11y уже канонічні: 1 strict `/ui/login` + 24 auth URL (`/ui*` + Topcoat `/admin/*`, login actions, `PA11Y_ADMIN_STRICT=1`, `PA11Y_WCAG22=1`). Корінь 45-хв cancel (run `51879691951` і раніше, job `Pa11y WCAG 2.2` cancelled на `timeout-minutes: 45`): scan-фаза була необмежена і серіальна — кожен з 25 URL свіжим `npx --yes pa11y@9` (25 резолвів пакета, puppeteer Chrome download схований у першому) + свіжий Chrome + login, без outer cap: зависший Chrome/pa11y не вбивався нічим (pa11y config timeout лише reject-ить promise, CLI може жити далі), а pa11y default timeout 30000мс на весь прогін (Chrome init + login actions + axe) на навантаженому раннері давав timeout-и здоровим сторінкам. Плюс debug-build `enterprise,cloud,test-utils` з `CARGO_BUILD_JOBS=1` у workflow. Лог job-а з доступних інструментів не видно (GitHub MCP без Actions), тож розбивка build vs scan по фазах до цього фікса не виміряна — тепер скрипт логує таймінги фаз, наступний CI run покаже цифрами.
- Фікс одним зрізом у `bin/pa11y-ci.sh` (workflow-файли snapshot-push не доставляє — GitHub App без workflows permission, 403; `.github/workflows/a11y.yml` не чіпався): pa11y ставиться один раз (`npm install --prefix` у cfg-dir, `PA11Y` env override як раніше), скани пулом `PA11Y_JOBS=4` (per-URL логи, друк у порядку задач), явний `"timeout": 45000` (`PA11Y_TIMEOUT_MS`) + `"wait": 1000` settle (`PA11Y_WAIT_MS`, wire-регіони встигають замінити Loading) в обох конфігах, hard cap `timeout -k 5s 75s` на URL (`PA11Y_URL_TIMEOUT`): зависший URL = один гучний FAIL exit 124, пул іде далі. Стеля scan-фази ceil(25/4)×75с ≈ 7.5 хв проти необмеженої серіальної. Таймінги build/server/install/scan + per-URL секунди у лозі. `PA11Y_BUILD_JOBS` дозволяє підняти cargo jobs без правки workflow, дефолт не змінено (workflow пінить 1; підняття — окреме рішення за цифрами фаз, ризик OOM раннера).
- WCAG не послаблено: ті самі 25 URL, `WCAG2AA` + axe `wcag22aa` tags, threshold 0, жоден URL не виключено. Новий контракт `pa11y_ci_script_bounds_scan_phase_tc9d` у `tests/pa11y_ci_script.rs` пінить cap/pool/install-once/timeout і забороняє тихе звуження. Runbook §3 оновлено (24 auth URL, бюджет часу).
- Межа перевірки чесно: справжній Pa11y локально не прогнався — у цій VM нема придатного браузера. Механіку верифіковано стабом (fake health + fake pa11y): 25 URL, jobs=4, зависший URL вбито cap-ом за 3с (FAIL 124), axe-fail URL лишився FAIL, exit=1, scan 7с. Перший справжній вердикт — CI job `Pa11y WCAG 2.2` на цій гілці/main; якщо знову вперється в 45 хв, лог фаз покаже build vs scan, і наступний крок — workflow (`CARGO_BUILD_JOBS`/cache/`timeout-minutes`) механізмом із workflows permission, не snapshot.
- Гейт Linux цифрами: `cargo gate --test-ci` **PASS 853.6s** — fmt 3.5 PASS · ratio 4.2 PASS **95.92%** (floor 95; було 95.96 — shell CI-glue виріс, контрактний тест Rust) · deny 5.3 PASS обидва графи · clippy 61.7 PASS · test-ci 778.9 PASS **2474/0/7** (+1 новий контракт). Windows/MSYS2 не перевірялось (`timeout` є в MSYS2 coreutils; без нього скрипт падає назад на прямий виклик).
- Лишилось тікетами: (1) CI вердикт Pa11y job після цього фікса (+ за потреби workflow-частина власником/git-приймальником); (2) visual baselines (29 PNG) легасі DOM — перегенерувати там, де є браузерний стенд/CI; (3) Topcoat theme/i18n parity; (4) CI ubuntu disk-full — `band/ci-ubuntu-disk` окремо; (5) фізичне видалення легасі файлів — рішення власника закрити `topcoat-ui`-less шлях + механізм із deletions. RS27-5 без змін, owner-gate не чіпались, гілки не видалялись.

## 2026-12-26 (Muse Linux): TC-9d Playwright селектори під Topcoat DOM, гілка `band/tc9d-playwright-topcoat` поверх main `59330ee`

- Reality-first: remote `main` = `59330ee` (TC-9d чистка легасі, 24/24 redirect-и 308, production без легасі HTML). CI-стан на `59330ee` доступними інструментами не видно (GitHub MCP без Actions, сторінка коміта checks не показує) — вердикт лишається за CI; GSV і реєстр не чіпались (власник чекає CI poolAI перед merge реєстру), owner-gate не чіпались, RS27-5 без змін.
- Аудит до: URL уже канонічні `/admin/*`, але селектори цілились у легасі shell — 34 з 75 `#id` у спеках не існували в Topcoat рендері (`.admin-table`, `main.admin-main`, `#tenants-list`/`#workers-list`/`#vm-instances`/`#monitoring-content`/`#audit-events`/`#instances-list`, модалки create, `data-i18n` кнопки, `poolaiUiWasm` очікування). Після: 67/68 `#id` існують у `src/ui/topcoat_ui.rs` (виняток — vision `#map-starfield`, не Topcoat сторінка). Переведено 5 e2e файлів (admin/a11y/visual/smoke/helpers) на реальний Topcoat DOM: `#data` wire-регіони, `#monitoring-dashboards`, plain table/`<pre>`, inline create-форми users/vm, Topcoat vm-процедури, lease `td[title]` замість легасі класів, скріншот `body`, settled-wait регіону (непорожній текст без Loading) у helpers. Перевірки не послаблено: ті самі сторінки, флоу й асерти, перекладені.
- Контракт у gate: новий тест `e2e_selectors_target_topcoat_dom_tc9d` у `tests/e2e_scope_audit.rs` — кожен `#id` спек існує в Topcoat джерелі, легасі селектори заборонені, `lang` обов'язковий. Продуктові axe-фікси в `topcoat_ui.rs`: `lang="en"` на всіх 33 Topcoat сторінках (axe html-has-lang) і `aria-label` на 40 раніше непідписаних контролах (workers/tenants/vm/advisories + `/ui` близнюки).
- Межа перевірки чесно: Playwright локально не прогнався — у цій VM нема придатного браузера (системний Chromium заблокований політикою, завантаження Playwright chromium не схвалено). Селектори звірено з фактичним HTML живого сервера (debug, enterprise,cloud,test-utils, стенд на 18080: `lang="en"`, aria-label, id регіонів, 308 з `/ui/admin/users`) і inline скриптами рендеру; спеки парсяться (84 тести, `--list`). Перший справжній прогін — CI job Playwright на цій гілці/main.
- Гейт Linux цифрами: `cargo gate --test-ci` **PASS 846.3s** — fmt 3.1 PASS · ratio 1.5 PASS **95.96%** (floor 95) · deny 6.9 PASS обидва графи · clippy 67.4 PASS · test-ci 767.5 PASS **2473/0/7** (+1 новий контракт). Windows/MSYS2 не перевірялось.
- Лишилось тікетами: (1) **visual baselines** (29 PNG) досі легасі DOM — перегенерувати там, де є браузерний стенд/CI (`update-visual-baselines.yml` існує), до того visual job червоний за картинкою, не за селекторами; (2) Topcoat theme/i18n parity — матриця visual і high-contrast axe поки асертять рендер en/unstyled як є, бо перемикача теми/мови в Topcoat нема; (3) Pa11y 45м timeout — корінь не встановлено, окремий тікет (цілі Pa11y уже канонічні `/admin/*`); (4) CI ubuntu disk-full — `band/ci-ubuntu-disk` окремо; (5) фізичне видалення легасі файлів — рішення власника закрити `topcoat-ui`-less шлях + механізм із deletions. RS27-5 без змін.

## 2026-12-26 (Muse Linux): TC-9d чистка легасі — легасі admin модулі геть із дефолтної production-збірки, гілка `band/tc9d-legacy-cleanup` поверх main `a4fd449`

- Reality-first: remote `main` = `a4fd449` (TC-9d libs/raid, 24/24 редиректи), `band/ci-ubuntu-disk` = `21616f3` у remote окремо — не чіпалась і не мерджилась. Банда від актуального main (локальний вміст `f674a04` = snapshot main `a4fd449`), гілки не видалялись, owner-gate не чіпались, RS27-5 без змін.
- Безпечний зріз чистки (API і редиректи без змін): 24 легасі модулі `src/ui/admin/*.rs` (7425 рядків) і 18 `admin_layout*` функцій у `src/ui/admin/mod.rs` тепер компілюються тільки `#[cfg(any(not(feature = "topcoat-ui"), test))]` — дефолтна production-збірка несе тільки 24 redirect-и 308 на Topcoat `/admin/*`, без легасі HTML і без `include_str!` легасі `admin_styles.css`+`admin_*.js` (3086 рядків). Blanket `allow(dead_code)` у `src/ui/mod.rs` звужено до `all(topcoat-ui, test)`. Тести не послаблено: легасі контрактні тести лишаються під `test` у дефолтному гейті, рахунок той самий 2472/0/7.
- Чому не фізичне видалення файлів цим зрізом: (1) snapshot-push не вміє deletions; (2) збірка без `topcoat-ui` досі підтримуваний легасі шлях (`cargo check --no-default-features --features enterprise` PASS у цій банді) — знос файлів = рішення власника закрити цей шлях, окремий тікет нижче.
- Гейт Linux цифрами: `cargo gate --test-ci` **PASS 974.4s** — fmt 3.9 PASS · ratio 4.4 PASS **95.95%** (floor 95, без змін) · deny 6.3 PASS обидва графи · clippy 94.1 PASS · test-ci 865.8 PASS **2472/0/7**. Додатково: clippy `--all-targets --features topcoat-ui,enterprise -D warnings` PASS 80.2s; `cargo check --lib --features enterprise` PASS; `cargo check --lib --no-default-features --features enterprise` PASS (легасі шлях цілий). Windows/MSYS2 не перевірялось, Playwright/Pa11y не ганялись (known-red/45м timeout — окремі тікети).
- Лишилось TC-9d (наступні банди, по одній): (1) **рішення власника**: закривати чи ні `topcoat-ui`-less легасі шлях; якщо так — фізичне видалення `src/ui/admin/*` (24 файли), легасі сторінок `src/ui/mod.rs`, `src/ui/admin_*.js|css` і легасі i18n у `poolai-ui-core` механізмом із deletions (git-приймальник/delete_file), snapshot-push цього не вміє; (2) Playwright селектори під Topcoat DOM і visual baselines; (3) Pa11y 45м timeout — корінь не встановлено; (4) CI ubuntu disk-full — наступний run на новому main, `band/ci-ubuntu-disk` окремо. RS27-5 без змін (Serde/Hyper adopt, Topcoat/Moka partial, Rig/Blaze defer, ChunkLru дефолт).

## 2026-12-26 (Muse Linux): TC-9d libs/raid — останні легасі admin сторінки портовано в Topcoat, гілка `band/tc9d-libs-raid` поверх main `6b3bca1`

- Reality-first: remote `main` = `6b3bca1` (TC-9d перший зріз, 22 редиректи), `band/ci-ubuntu-disk` = `21616f3` у remote окремо — не чіпалась і не мерджилась. Ця банда від актуального main, main не чіпався, гілки не видалялись.
- Портовано Topcoat `/admin/libs` і `/admin/raid` (enterprise-gated, як легасі admin маршрути; один без-cfg `RawScript`): libs — таблиця бібліотек (name/version/status, install/uninstall/update row-actions), upload-форма (name/version/file→base64), poll 10с; raid — cluster/strategy/BurstRAID/SmallWorld картки (`#raid-cluster-status`, `#raid-burst-metrics`, `#raid-smallworld-metrics`), таблиця артефактів + snapshot-картка, upload-форма, дії Create Snapshot/Sync Artifacts/Run GC/Rebalance/Restore/Delete, poll 10с. Id елементів легасі збережено (`#libraries-list`, `#raid-admin`, `#raid-artifacts`).
- Auth/permission бар той самий, що легасі: клієнт дзеркалить Admin/Operator гейт (`poolai_role`, write-кнопки disabled + hint), записи йдуть через наявні guarded axum API (`/api/v1/libraries*`, `/api/v1/raid*` — `auth_middleware` + їхні permission-бари), нових Topcoat процедур не вигадано, API не чіпався. Клітинки таблиць/карток — `textContent`, без `innerHTML` з wire-даних (wasm-рендери `poolaiRenderLibsPanel`/`poolaiUiWasm` не використовуються).
- TC-9d редиректи завершено: `LEGACY_ADMIN_REDIRECTS` тепер 24/24 — легасі `/ui/admin/libs` і `/ui/admin/raid` дають 308 на Topcoat `/admin/libs` і `/admin/raid` у `topcoat-ui` збірці; без `topcoat-ui` усі легасі сторінки як були. Pa11y (`bin/pa11y-ci.sh`) і Playwright цілі (admin/a11y/visual spec) переведено на канонічні `/admin/libs`+`/admin/raid`, контрактні піни оновлено (`tests/pa11y_ci_script.rs`). Тести: новий контракт `admin_libs_and_raid_pages_keep_legacy_wires_and_write_gate`, redirect-контракт 24/24 (тест «libs/raid лишаються легасі» знято як виконаний), обидві сторінки додані в unescaped-script контракт.
- Гейт Linux цифрами: `cargo gate --test-ci` **PASS 857.1s** — fmt 3.3 PASS · ratio 2.8 PASS **95.95%** (floor 95, було 95.93) · deny 5.4 PASS обидва графи · clippy 56.5 PASS · test-ci 789.1 PASS (net тестів без змін vs 2472/0/7 бази: +1 контракт сторінок, −1 знятий legacy-тест). Додатково clippy `--all-targets --features topcoat-ui,enterprise -D warnings` PASS і `cargo check --no-default-features --features enterprise` PASS (легасі шлях). Windows/MSYS2 не перевірялось, Playwright/Pa11y не ганялись (known-red/45м timeout — окремі тікети нижче).
- Лишилось TC-9d (наступні банди, по одній): (1) видалення легасі модулів `src/ui/admin/*` і легасі сторінок `src/ui/mod.rs` після soak редиректів (snapshot-push не вміє deletions — потрібен окремий механізм/приймальник); (2) Playwright селектори під Topcoat DOM (цілі вже канонічні всі 24, known-red лишається до цієї банди) і visual baselines; (3) Pa11y 45м timeout — корінь не встановлено, окремий розбір; (4) JS/CSS/i18n залишки `src/ui/*.js|css` і `poolai-ui-core` depth-чистка; (5) CI ubuntu disk-full — дивитись наступний run (`band/ci-ubuntu-disk` окремо в remote), за повтору чистити кеш/таргет у workflow. RS27-5 без змін (Serde/Hyper adopt, Topcoat/Moka partial, Rig/Blaze defer, ChunkLru дефолт), owner-gate не чіпались.

## 2026-12-26 (Muse Linux): TC-9d перша безпечна банда — legacy `/ui/admin/*` редиректи на Topcoat, гілка `band/tc9d-legacy-removal` поверх main `2fd2cea`

- Reality-first: remote `main` = `2fd2cea` (parent `c3127f7`, інтеграція TC-9b+T1 уже в main). CI run 51879691951 на `2fd2cea`: **failure**, 16 job-ів. Succeeded: Test Suite windows (1г52м20с), Check (no features), Detect UI/pa11y/E2E, OpenAPI gap audit, Vision manifest drift, Rust diagnostics, Rust LOC ratio, Pa11y script contract, Check Features jwt і jwt,https (https/raft/cloud,cloud-sdk — continue-on-error, окремо не верифіковано). **Failed: Test Suite ubuntu 26м34с — причина `No space left on device` раннера (інфраструктура, не тест), тож T1 telegram-фікс CI не спростовано і не підтверджено зеленим; Playwright admin E2E failed 22м44с; Pa11y WCAG 2.2 cancelled на 45м timeout.** Наступний CI run на main/цій гілці — справжній вердикт T1.
- Інвентар легасі: 24 маршрути `/ui/admin/*` (`src/ui/admin/`, enterprise), Topcoat покриває 22 під `/admin/*`; **нема Topcoat `/admin/libs` і `/admin/raid`**. Легасі обсяг: `src/ui/mod.rs` ~6150 рядків + `src/ui/admin/*.rs` ~8800 + components/themes ~1590, JS/CSS у `src/ui/` 3418 рядків (admin_*.js, i18n_core.js, admin_styles.css), `crates/poolai-ui-core` depth-модулі й i18n. Default уже `topcoat-ui` (TC-9c фактично зроблено), легасі — fallback для non-Topcoat збірок і непортованих сторінок.
- Ця банда (перший безпечний зріз TC-9d, API не чіпався): у `topcoat-ui`+`enterprise` збірці 22 портовані `/ui/admin/*` URL-и дають permanent redirect (308) на канонічні Topcoat `/admin/*` (`LEGACY_ADMIN_REDIRECTS` у `src/ui/admin/mod.rs`); `/ui/admin/libs` і `/ui/admin/raid` лишаються легасі HTML; без `topcoat-ui` усі легасі сторінки як були. Легасі хендлери лишаються скомпільовані (`allow(dead_code)` під topcoat, чесно позначено) до банди видалення. Pa11y (`bin/pa11y-ci.sh`) і Playwright цілі (admin/a11y/visual/smoke spec) переведено на `/admin/*` для портованих сторінок, libs/raid — `/ui/admin/*`; контрактні піни оновлено (`tests/pa11y_ci_script.rs`, `tests/e2e_scope_audit.rs`, `VISUAL_ADMIN_ROUTES`). Нові тести: `tc9d_legacy_redirect_tests` 2/2 (22 редиректи + libs/raid 200).
- Гейт Linux цифрами: `cargo gate --test-ci` **PASS 221.0s** (теплий кеш після двох холодних прогонів 931.9s/991.7s, кожен падав на одному контрактному піні легасі URL — обидва оновлено, не послаблено) — fmt 2.4 PASS · ratio 0.7 PASS 95.93% · deny 6.9 PASS обидва графи · clippy 1.5 PASS · test-ci 209.4 PASS, сумарно **2472 passed / 0 failed / 7 ignored** (2470 + 2 нові). Додатково clippy `--all-targets --features topcoat-ui,enterprise -D warnings` PASS і `cargo check --no-default-features --features enterprise` PASS (легасі шлях). Windows/MSYS2 не перевірялось.
- Лишилось TC-9d (наступні банди, по одній): (1) Topcoat `/admin/libs`+`/admin/raid` або свідомий редирект на `/ui/libs`+`/ui/raid` — рішення власника; (2) видалення легасі модулів `src/ui/admin/*` і легасі сторінок `src/ui/mod.rs` після soak редиректів (snapshot-push не вміє deletions — потрібен окремий механізм/приймальник); (3) Playwright селектори під Topcoat DOM (цілі вже канонічні, known-red лишається до цієї банди) і visual baselines; (4) Pa11y 45м timeout — корінь не встановлено, окремий розбір; (5) JS/CSS/i18n залишки `src/ui/*.js|css` і `poolai-ui-core` depth-чистка; (6) CI ubuntu disk-full — дивитись наступний run, за повтору чистити кеш/таргет у workflow. RS27-5 без змін, owner-gate не чіпались, гілки не видалялись.

## 2026-12-25 (Muse Linux): TC-9b integration + T1 — одна гілка `band/tc9b-integration` поверх main `c3127f7`

- Що це: інтеграція всіх 9 TC-9b гілок і T1 в ОДИН snapshot-коміт поверх remote `main` `c3127f7` (main не рухався, перевірено `git ls-remote` перед роботою; гілки не видалялись, main не чіпався). Порядок злиття: script-escape `afcfe8d` ПЕРШОЮ → monitoring `4b50f69` → jobs `8144e9d` → grid-pricing `d3b3a15` → updates-compat `3474497` → topology `8e0cbf0` → users `84721bf` → config `5a9f42d` → home-login `39fdfc9` → T1 `band/t1-poolai-ci` `7e1591b`. Записи всіх 10 банд збережено нижче дослівно, жоден handoff не затерто.
- Конфлікти (усі в `src/ui/topcoat_ui.rs` + цей handoff, T1 ще `tests/tgbot_coordinator_bridge_integration.rs`): лишено ОДИН без-cfg `RawScript` зі script-escape; enterprise-cfg копію monitoring і `#[cfg_attr(not(feature = "enterprise"), allow(dead_code))]` копії jobs/grid-pricing/updates-compat/topology/users/config/home-login прибрано. Router `.page(...)` — усі 10 сторінок (monitoring/jobs/grid-pricing/updates-compat/topology/users/config + home/login/login_alias). Контрактні тести всіх банд збережено: тестовий модуль перебудовано зі script-escape бази + 8 сторінкових тестів дослівно з їхніх гілок (keep-both у спільних якорях переплутував вставки всередину чужих масивів — це виправлено перебудовою, не послабленням тестів) + home-login правка `migrated_pages_answer_200_and_fallbacks_reach_axum`. `ui::topcoat_ui` enterprise+test-utils: **46/46** (38 до інтеграції + 8 нових сторінкових), clippy `--all-targets --features topcoat-ui,enterprise -D warnings` PASS.
- Гейт Linux цифрами: `cargo gate --test-ci` **PASS 852.8s** — fmt 4.0 PASS · ratio 2.8 PASS 95.93% (floor 95, stretch 96 advisory) · deny 6.2 PASS обидва графи · clippy 59.2 PASS · test-ci повна матриця 780.6 PASS, сумарно **2470 passed / 0 failed / 7 ignored** (2462 до інтеграції + 8 нових сторінкових тестів). Windows/MSYS2 не перевірялось.
- Приймання власником (MSYS2 bash, не PowerShell; лептоп ~8 ГБ — локально достатньо `cargo gate`, повний test-ci лишається за Linux/CI): `export PATH="/c/Users/plati/.cargo/bin:$HOME/.cargo/bin:/ucrt64/bin:/usr/bin:$PATH"; unset RUSTUP_TOOLCHAIN; export K8S_OPENAPI_ENABLED_VERSION=1.28; cd /s/rust/poolAI; git fetch origin; git checkout band/tc9b-integration; git status -sb; git log -2 --oneline; cargo gate`. Перевірити очима: `/ui`, `/ui/auth`, `/ui/login`, `/admin/monitoring`, `/admin/jobs`, `/admin/grid-pricing`, `/admin/updates-compat`, `/admin/topology`, `/admin/users`, `/admin/config` — блоки, wires, write-gate як у легасі; inline-скрипти неекрановані (`&&`/`=>` у браузері працюють).
- Merge у main: власник/приймальник мерджить ЦЮ гілку одним комітом (`git checkout main; git merge --ff-only band/tc9b-integration` якщо main досі `c3127f7`; якщо main рушив — свідомий merge по змісту, не сліпий pull). Окремі TC-9b/T1 гілки після цього не мерджити повторно (дублі) і не видаляти без слова власника. Після merge перевірити CI run на новому main: Test Suite ubuntu — це вердикт T1 (telegram race фікс); Playwright admin E2E + Pa11y known-red легасі `/ui/admin/*` запарковано до TC-9d, не регресія цієї інтеграції. TC-9d (знос легасі) — тільки після merge і MSYS2-прийняття. RS27-5 без змін, owner-gate не чіпались.

## 2026-12-25 (Muse Linux): TC-9b script-escape repair — RawScript на всіх портованих Topcoat сторінках

- База: remote `main` `c3127f7` (D6e secret rotate), гілка `band/tc9b-script-escape` від main (НЕ від monitoring). Monitoring-сторінка лишається окремо в `band/tc9b-monitoring` (remote `4b50f69`, локально `26fc5da`), у main її ще нема; ця банда її не портила, тільки взяла еталон `RawScript` з того коміту.
- Ремонт: `RawScript` (`NodeViewParts::push_str_unescaped`, як GSV `RawHtml`; тільки repo-owned текст, ніколи user input) перенесено в `src/ui/topcoat_ui.rs` без enterprise-cfg і переведено всі 21 inline `<script>` сайтів файлу (page_doc poll-сторінки, memory/workers/libs/vm/raid, admin workers/instances/dashboard/audit/tenants/ai-ml/telegram-seats/seed-inventory/security/security-advisories/grid-verification/grid-replication-pricing/payout-batch/network-profiles/admin-vm): Topcoat екранував динамічний текст (`&&` → `&amp;&amp;`, `=>` → `=&gt;`), тож inline JS у браузері ламався. Поза обсягом лишився лише `src/bin/topcoat_pilot.rs` (TC-2 pilot, feature `topcoat-pilot`, не портована сторінка) — його 3 константні скрипти досі без wrapper-а.
- Контрактний тест `ported_pages_render_scripts_unescaped`: усі портовані сторінки (19 default + 11 enterprise, ai-ml з `ml`) мусять містити неекрановані `=>` і жодних `=&gt;`/`&amp;&amp;`; сторінки з wire/security/tenants/instances/network-profiles glue додатково пінять verbatim `&&`.
- Гейт Linux цифрами: `cargo gate --test-ci` **PASS 849.9s** — fmt 3.6 PASS · ratio 2.7 PASS 95.86% (floor 95, stretch 96 advisory) · deny 5.6 PASS обидва графи · clippy `--all-targets -D warnings` 66.1 PASS · test-ci повна матриця 771.9 PASS, сумарно 2462 passed / 0 failed / 7 ignored; додатково `cargo clippy --all-targets --features topcoat-ui,enterprise -- -D warnings` PASS, `ui::topcoat_ui` default 17/17, enterprise+test-utils 38/38. Windows/MSYS2 не перевірялось — приймальник ганяє канонічний гейт перед merge: `export PATH="/c/Users/plati/.cargo/bin:$HOME/.cargo/bin:/ucrt64/bin:/usr/bin:$PATH"; unset RUSTUP_TOOLCHAIN; export K8S_OPENAPI_ENABLED_VERSION=1.28; cd /s/rust/poolAI; cargo gate`. RS27-5 без змін, owner-gate не чіпались, гілки не видалялись.
- Лишилось TC-9b за чергою: jobs → grid-pricing → updates-compat → topology → users → config → home+login останніми → TC-9d (легасі Playwright known-red запарковано до TC-9d). Monitoring merge — окремо, після/паралельно цій банді; при merge monitoring його enterprise-cfg `RawScript` треба злити з цим без-cfg варіантом (один wrapper на файл).

## 2026-12-25 (Muse Linux): TC-9b admin monitoring page ported to Topcoat

- База: remote `main` `c3127f7` (D6e secret rotate, D6 закрито), гілка `band/tc9b-monitoring`. Черга серії за планом глибини/GSV HANDOFF: security (D6a–D6e) → **monitoring (ця банда)** → jobs → grid-pricing → updates-compat → topology → users → config (admin libs/raid також у плані глибини) → home+login останніми → TC-9d. Playwright known-red легасі запарковано до TC-9d, не чіпався.
- `/admin/monitoring` (enterprise, як легасі-роут): monitoring-store badge (`GET /api/enterprise/monitoring/store`), метрики 24h таблицями D1 (cpu_usage/memory_usage/request_rate, `GET /api/enterprise/monitoring/metrics?metric=&start_time=&end_time=&limit=200`), ML Pipeline Step Metrics (з `ml` — `GET /api/enterprise/ai-ml/pipeline` таблицею; без `ml` — чесне «API unavailable», як легасі/ai-ml сторінка), Run ML Demo (`GET /api/enterprise/ai-ml/pipeline/demo`), Active Alerts (Severity/Metric/Current Value/Threshold/Triggered/Status/Actions, `alerts?acknowledged=false&limit=20`) з Acknowledge row-action, Dashboards, Alert Rules, форми Create Dashboard / Create Alert Rule з легасі полями й payload-формами, Refresh, polling 5 s як легасі. Легасі wasm chart/panel рендерери мертві після TC-6, тому чарти — D1 таблиці, не сирий JSON.
- Три guarded процедури з тим самим баром, що axum-хендлери (`auth_middleware` + `admin:all` або `write:monitoring`): `/api/topcoat/monitoring/alerts/acknowledge`, `/api/topcoat/monitoring/dashboards/create`, `/api/topcoat/monitoring/alert-rules/create` — ті самі `EnterpriseService` виклики й payload-форми (`DashboardCreateInput`, `AlertRule`).
- **Знахідка:** Topcoat екранує динамічний текст у `<script>` (`&` → `&amp;`), тож inline JS попередніх Topcoat-сторінок з `&&`/`=>`/query-string у браузері ламається. Monitoring-скрипт рендериться через `RawScript` (`NodeViewParts::push_str_unescaped`, як GSV `RawHtml`; тільки repo-owned текст, ніколи user input) і тест пінить неекрановані `&&` та `&limit=20`. Ремонт решти сторінок тим самим wrapper-ом — окрема банда, ця її не робила.
- Тест `admin_monitoring_page_and_procedures_keep_the_axum_bars` (enterprise): маркери сторінки; dashboard create 401/403/admin ok + стан у manager; alert-rule create 403/admin ok; реальний алерт через правило + `record_metric`, ack 401/403/admin ok + acknowledged стан; invalid UUID відкидається.
- Гейт Linux цифрами: `cargo gate --test-ci` **PASS 850.1s** — fmt 2.7 PASS · ratio 1.7 PASS 95.87% (floor 95, stretch 96 advisory) · deny 5.9 PASS обидва графи (windows-gnu + linux-gnu) · clippy `--all-targets -D warnings` 55.0 PASS · test-ci повна матриця (ml,enterprise,cloud,test-utils,job-store-sqlite,prometheus) 784.8 PASS, сумарно 2462 passed / 0 failed / 7 ignored. Додатково за рецептом D4: `cargo clippy --all-targets --features topcoat-ui,enterprise -- -D warnings` PASS, `ui::topcoat_ui` default 16/16. Windows/MSYS2 не перевірялось — приймальник ганяє канонічний гейт перед merge: `export PATH="/c/Users/plati/.cargo/bin:$HOME/.cargo/bin:/ucrt64/bin:/usr/bin:$PATH"; unset RUSTUP_TOOLCHAIN; export K8S_OPENAPI_ENABLED_VERSION=1.28; cd /s/rust/poolAI; cargo gate`. RS27-5 без змін, owner-gate не чіпались, гілки не видалялись.

## 2026-12-25 (Muse Linux): TC-9b admin jobs page ported to Topcoat

- База: remote `main` `c3127f7` (D6e secret rotate), гілка `band/tc9b-jobs` від main (НЕ від monitoring і НЕ від script-escape цілком). Monitoring-сторінка лишається окремо в `band/tc9b-monitoring` (remote `4b50f69`), script-escape ремонт — окремо в `band/tc9b-script-escape` (remote `afcfe8d`, локально `62a2eee`); у main їх ще нема, ця банда їх не дублювала.
- `/admin/jobs` (enterprise, як легасі-роут `/ui/admin/jobs`): store-backend badge (`store_backend` з `GET /api/v1/jobs`), таблиця jobs (ID/Kind/Status/Created/Worker/VM + Galaxy lease-колонки owner/epoch `#n`/state Active-Expired/expires з тултипами, `migrating` статус із підписом і тултипом), Refresh, polling 10 s як легасі. Клітинки рендеряться через `textContent` (D1-стиль), не `innerHTML` з wire-даними; легасі i18n/wasm-рендерери не портовані (як у попередніх бандах — англійські підписи легасі fallback-ів).
- Writes — наявні guarded процедури з тим самим баром, що axum легасі (`write:jobs` / `write:all`, reads відкриті): create-форма (kind/priority/input artifact ids) → `/api/topcoat/jobs/create`, Schedule tick → `/api/topcoat/jobs/schedule`, row-actions Lease/Renew (lease owner з форми, epoch обов'язковий для renew) → `/api/topcoat/jobs/lease` + `/lease/renew`, Patch (inline-форма замість легасі модалки: id/status/epoch, row-кнопка заповнює форму) → `/api/topcoat/jobs/patch`. Сторінка дзеркалить бар role-aware як легасі UIX-8.2b (`poolai_role` admin/operator, `data-jobs-write` disabled + hint для Viewer); серверний бар лишається в процедурах.
- `RawScript` узято без-cfg варіант як у script-escape (`NodeViewParts::push_str_unescaped`, тільки repo-owned текст): скрипт jobs рендериться неекрановано. **Merge-нотатка:** коли script-escape і monitoring мерджаться, лишити ОДИН `RawScript` на файл — без-cfg варіант зі script-escape (він переводить усі портовані сторінки); enterprise-cfg копію з monitoring і `#[cfg_attr(not(feature = "enterprise"), allow(dead_code))]` з цієї банди прибрати (allow потрібен тільки поки jobs — єдиний користувач wrapper-а і він enterprise-only).
- Тест `admin_jobs_page_keeps_legacy_wires_and_write_gate` (enterprise): маркери badge/таблиці/lease-колонок/role-gate/row-actions, усі 5 процедур, відсутність легасі write-API у скрипті, неекрановані `=>`/`&&` без `=&gt;`/`&amp;&amp;`.
- Гейт Linux цифрами: `cargo gate --test-ci` **PASS 838.6s** — fmt 3.4 PASS · ratio 3.6 PASS 95.87% (floor 95, stretch 96 advisory) · deny 5.4 PASS обидва графи · clippy `--all-targets -D warnings` 59.4 PASS · test-ci повна матриця 766.7 PASS. Додатково: `cargo clippy --all-targets --features topcoat-ui,enterprise -- -D warnings` PASS, `ui::topcoat_ui` default 16/16, enterprise+test-utils 38/38. Windows/MSYS2 не перевірялось — приймальник ганяє канонічний гейт перед merge: `export PATH="/c/Users/plati/.cargo/bin:$HOME/.cargo/bin:/ucrt64/bin:/usr/bin:$PATH"; unset RUSTUP_TOOLCHAIN; export K8S_OPENAPI_ENABLED_VERSION=1.28; cd /s/rust/poolAI; cargo gate`. RS27-5 без змін, owner-gate не чіпались, гілки не видалялись, push не робився (координатор).
- Лишилось TC-9b за чергою: grid-pricing → updates-compat → topology → users → config → home+login останніми → TC-9d (легасі Playwright known-red запарковано до TC-9d). Merge monitoring і script-escape — окремо, з RawScript-нотаткою вище.
## 2026-12-25 (Muse Linux): TC-9b admin grid-pricing page ported to Topcoat

- База: remote `main` `c3127f7` (D6e secret rotate), гілка `band/tc9b-grid-pricing` від main (НЕ від monitoring/script-escape/jobs цілком). Ті банди лишаються окремо в remote: `band/tc9b-monitoring` `4b50f69`, `band/tc9b-script-escape` `afcfe8d` (локально `62a2eee`), `band/tc9b-jobs` `8144e9d` (локально `a572dc1`); у main їх ще нема, ця банда їх не дублювала (крім RawScript-нотатки нижче).
- `/admin/grid-pricing` (enterprise, як легасі-роут `/ui/admin/grid-pricing`, PH-S82): форма snapshot (task/model/unit, дефолти `inference:text` / `default` / `inference_blended_token`, усі 5 unit-опцій легасі), Fetch snapshot, таблиця snapshot (task/model/unit, market min і PoolAI quote у USD, provider at min, cached at, source, freshness + L1 freshness-рядки cache age/TTL/fresh-until/stale-until, коли `l1_cache` є), fee-split strip (Galaxy §1.2: primary dev bps+%, secondary admin min–max bps, applied, hint) з `GET /api/v1/grid/fee-split-metrics`, звірений з `/metrics` (`galaxy_fee_split_applied_total`), як легасі PH-S780…S781. Клітинки через `textContent` (D1-стиль), не `innerHTML` з wire-даними; легасі i18n не портовано (як у попередніх бандах — англійські підписи легасі fallback-ів).
- Read-only, як легасі: записів нема, тож нових процедур і permission-барів не вигадано; читання — той самий Bearer-if-present fetch (`wireHeaders`), що в інших портованих сторінках. Чесна примітка: легасі wasm-форматери прибрано TC-6, а легасі скрипт читав `usd_micro` / `updated_at`, яких wire не несе, — порт форматує реальні поля (`market_min_usd_micro`, `poolai_quote_usd_micro`, `cached_at_secs`) JS-дзеркалом `poolai-ui-core::pricing` (`format_usd_micro`: 6 знаків + ` USD`; `format_unix_secs`: RFC3339 Z).
- `RawScript` узято без-cfg варіант як у script-escape (`NodeViewParts::push_str_unescaped`, тільки repo-owned текст): скрипт grid-pricing рендериться неекрановано. **Merge-нотатка:** коли script-escape/monitoring/jobs/grid-pricing мерджаться, лишити ОДИН `RawScript` на файл — без-cfg варіант зі script-escape (він переводить усі портовані сторінки); enterprise-cfg копію з monitoring і `#[cfg_attr(not(feature = "enterprise"), allow(dead_code))]` з jobs/grid-pricing прибрати (allow потрібен тільки поки enterprise-сторінка — єдиний користувач wrapper-а в цій банді).
- Тест `admin_grid_pricing_page_keeps_legacy_form_and_wires` (enterprise): маркери форми/дефолтів/5 unit-опцій, pricing wire-полів і L1-рядків, fee-split strip і `/metrics`-звірки, відсутність wasm (`poolaiUiWasm`, `/ui/wasm/`) і write-методів у скрипті, неекрановані `=>`/`&&` без `=&gt;`/`&amp;&amp;`.
- Гейт Linux цифрами: `cargo gate --test-ci` **PASS 829.0s** — fmt 3.4 PASS · ratio 2.5 PASS 95.86% (floor 95, stretch 96 advisory) · deny 5.8 PASS обидва графи · clippy `--all-targets -D warnings` 55.2 PASS · test-ci повна матриця 762.0 PASS. Додатково: `cargo clippy --all-targets --features topcoat-ui,enterprise -- -D warnings` PASS, `ui::topcoat_ui` default 16/16, enterprise+test-utils 38/38. Windows/MSYS2 не перевірялось — приймальник ганяє канонічний гейт перед merge: `export PATH="/c/Users/plati/.cargo/bin:$HOME/.cargo/bin:/ucrt64/bin:/usr/bin:$PATH"; unset RUSTUP_TOOLCHAIN; export K8S_OPENAPI_ENABLED_VERSION=1.28; cd /s/rust/poolAI; cargo gate`. RS27-5 без змін, owner-gate не чіпались, гілки не видалялись.
- Лишилось TC-9b за чергою: updates-compat → topology → users → config → home+login останніми → TC-9d (легасі Playwright known-red запарковано до TC-9d). Merge monitoring/script-escape/jobs — окремо, з RawScript-нотаткою вище.
## 2026-12-25 (Muse Linux): TC-9b admin updates-compat page ported to Topcoat

- База: remote `main` `c3127f7` (D6e secret rotate, D1–D6 закриті), гілка `band/tc9b-updates-compat` від main (НЕ від monitoring/script-escape/jobs/grid-pricing цілком). Ті банди лишаються окремо в remote: `band/tc9b-monitoring` `4b50f69`, `band/tc9b-script-escape` `afcfe8d`, `band/tc9b-jobs` `8144e9d`, `band/tc9b-grid-pricing` `d3b3a15`; у main їх ще нема, ця банда їх не дублювала (крім RawScript-нотатки нижче).
- `/admin/updates-compat` (enterprise, як легасі-роут `/ui/admin/updates-compat`, PH-S93): серверні блоки легасі дослівно за змістом — протокол (coordinator protocol/build, `POOLAI_COORDINATOR_PROTOCOL_VERSION` + default, default negotiation зі статусом і підписом як колишній `compatStatusLabel`), update policy (`POOLAI_UPDATE_POLICY`, manifest URL з `POOLAI_RELEASE_MANIFEST_URL`), signed capability (dev verify pk, `POOLAI_GALAXY_CAPABILITY_VERIFY_PK_HEX` + `POOLAI_CAPABILITY_VERIFY_KEY` alias, лінки §6.6 і fixture), verify signed release (4 doc-лінки + команда `poolai-verify-release`), protocol compatibility matrix (Galaxy §9.3). Чотири read-only стріпи: edge verification (`GET /api/v1/grid/edge-verification-metrics`, PH-S1122…S1124), prefetch (`/api/v1/grid/prefetch-metrics`, PH-S750…S752), locality (`/api/v1/grid/locality-metrics`, PH-S760…S762), governance (`/api/v1/grid/governance-metrics` + `/api/v1/grid/update-policy`, PH-S790…S792), кожен звірений зі своїм `/metrics` gauge (`galaxy_fraud_proof_pending_total`, `galaxy_prefetch_pull_bytes_total`, `galaxy_hot_promote_total`, `poolai_advisory_acknowledged_total`). Клітинки через `textContent` (D1-стиль), не `innerHTML` з wire-даними; легасі i18n не портовано (як у попередніх бандах — англійські підписи легасі fallback-ів).
- Read-only, як легасі: записів нема, тож нових процедур і permission-барів не вигадано; читання — той самий Bearer-if-present fetch (`wireHeaders`), що в інших портованих сторінках. Чесні примітки: легасі wasm strip-рендерери прибрано TC-6 і сторінка падала в сирий JSON — порт рендерить метрики kv-таблицями і додає рядок звірки `/metrics`; manifest URL з env тепер рендериться екрановано (легасі вставляв сирим у HTML); легасі locality-скрипт мав битий `wasm.` reference (undefined var) — порт парсить gauge regex-ом, як інші стріпи.
- `RawScript` узято без-cfg варіант як у script-escape/jobs/grid-pricing (`NodeViewParts::push_str_unescaped`, тільки repo-owned текст): скрипт updates-compat рендериться неекрановано. **Merge-нотатка:** коли script-escape/monitoring/jobs/grid-pricing/updates-compat мерджаться, лишити ОДИН `RawScript` на файл — без-cfg варіант зі script-escape (він переводить усі портовані сторінки); enterprise-cfg копію з monitoring і `#[cfg_attr(not(feature = "enterprise"), allow(dead_code))]` з jobs/grid-pricing/updates-compat прибрати (allow потрібен тільки поки enterprise-сторінка — єдиний користувач wrapper-а в цій банді).
- Тест `admin_updates_compat_page_keeps_legacy_blocks_and_strips` (enterprise): маркери серверних блоків/env/doc-лінків, 4 стріпів і їхніх wire/gauge, відсутність wasm (`poolaiUiWasm`, `/ui/wasm/`) і write-методів у скрипті, неекрановані `=>`/`&&` без `=&gt;`/`&amp;&amp;`.
- Гейт Linux цифрами: `cargo gate --test-ci` **PASS 840.1s** — fmt 3.4 PASS · ratio 2.6 PASS 95.87% (floor 95, stretch 96 advisory) · deny 5.5 PASS обидва графи · clippy `--all-targets -D warnings` 59.0 PASS · test-ci повна матриця 769.7 PASS. Додатково: `cargo clippy --all-targets --features topcoat-ui,enterprise -- -D warnings` PASS, `ui::topcoat_ui` default 16/16, enterprise+test-utils 38/38. Windows/MSYS2 не перевірялось — приймальник ганяє канонічний гейт перед merge: `export PATH="/c/Users/plati/.cargo/bin:$HOME/.cargo/bin:/ucrt64/bin:/usr/bin:$PATH"; unset RUSTUP_TOOLCHAIN; export K8S_OPENAPI_ENABLED_VERSION=1.28; cd /s/rust/poolAI; git fetch origin && git checkout band/tc9b-updates-compat && git status -sb; cargo gate`. RS27-5 без змін, owner-gate не чіпались, гілки не видалялись.
- Лишилось TC-9b за чергою: topology → users → config → home+login останніми → TC-9d (легасі Playwright known-red запарковано до TC-9d). Merge monitoring/script-escape/jobs/grid-pricing/updates-compat — окремо, з RawScript-нотаткою вище.
## 2026-12-25 (Muse Linux): admin topology page ported to Topcoat (TC-9b, band/tc9b-topology від main c3127f7)
- `/admin/topology` (enterprise, як легасі `/ui/admin/topology`, FM-037): stats strip (node_count / latency_measurements / last_updated), Cluster Graph (SVG + Refresh + легенда, repo-owned `topology_graph.js` verbatim через `include_str!`), Topology Overview таблиця (Node ID / GPU / CPU / Current Load / View Details), Latency Heatmap, Latency Matrix таблиця, node resources detail (GPU/CPU/System Memory/Load) замість легасі-модалки. Wire: `GET /api/v1/topology`, `/nodes`, `/latency`, `/graph?width=&height=360`, `/nodes/{id}`; live-оновлення WebSocket `/api/v1/ws/metrics` (`subscribe_topology` → `topology_update`, reconnect backoff 1s→30s), polling-інтервалу нема — як легасі. Клітинки через `textContent` (D1), єдиний `innerHTML` — серверний `heatmap_html` з graph layout, як у легасі.
- Read-only як легасі: writes нема, процедур і вигаданого permission-бару нема; reads — Bearer-if-present fetch. Wasm stats-strip renderer зник (TC-6, strip рендерився порожнім), тож strip — key/value таблиця; форматери load/latency/timestamp дзеркалять `admin_ui_helpers.js`. i18n-патч легасі не портовано (англ. fallback-тексти, як інші TC-9b сторінки).
- Скрипт через без-cfg `RawScript` (script-escape банда, `NodeViewParts::push_str_unescaped`, тільки repo-owned текст); monitoring/script-escape/jobs/grid-pricing/updates-compat сторінки тут не дубльовано. При merge лишити одне визначення RawScript (script-escape) і прибрати `cfg_attr allow(dead_code)` цієї банди (enterprise topology — єдиний користувач обгортки тут).
- Тест `admin_topology_page_keeps_legacy_blocks_and_wires` пінить блоки, wire, WS, відсутність write-методів і wasm-glue, неекрановані `=>`/`&&`.
- Гейт (Linux): `cargo gate --test-ci` **PASS 1302.3s** — fmt 4.3 · ratio 95.87% (floor 95) · deny обидва графи 7.6 · clippy `--all-targets -D warnings` 206.5 · test-ci повна матриця 1077.8 PASS. Додатково clippy `--all-targets --features topcoat-ui,enterprise -D warnings` PASS, `ui::topcoat_ui` default 16/16 і enterprise,test-utils 38/38. Playwright/Pa11y known-red запарковано до TC-9d, не чіпалось.
- Черга TC-9b далі: users → config → home+login останніми → TC-9d зносить легасі. Приймання під Windows (MSYS2): fetch, checkout `band/tc9b-topology`, `cargo gate`, merge у main після зеленого; гілки попередніх TC-9b банд (monitoring/script-escape/jobs/grid-pricing/updates-compat) ще не в main — мерджити свідомо, один RawScript.
## 2026-12-25 (Muse Linux): admin users page ported to Topcoat (TC-9b, band/tc9b-users від main c3127f7)
- `/admin/users` (enterprise, як легасі `/ui/admin/users`): таблиця Users (Username / Role / Status Active|Inactive / Created / Actions Edit+Delete), create-форма (username/password/role Admin|Operator|Viewer, Viewer за замовчуванням) і edit-форма (username, опційний новий пароль, role, active) inline замість легасі-модалок, delete-confirm дослівно, bootstrap-admin ack (`poolai_bootstrap_admin_ack`) при зміні пароля admin — як легасі. Завантаження раз і після кожного запису, polling-інтервалу нема — як легасі. Клітинки через `textContent` (D1), без `innerHTML` з wire-даних.
- Writes тільки наявними guarded шляхами, нових процедур не вигадано: create — наявна процедура `user_create` (`POST /api/topcoat/users/create`, `admin:all` — той самий бар, що `POST /api/v1/users`); Topcoat update/delete процедури не існує, тож edit/delete лишаються на наявних guarded axum ендпоінтах `PUT`/`DELETE /api/v1/users/{id}` (auth middleware + `admin:all` у хендлері, Bearer) — прецедент network-profiles. Reads `GET /api/v1/users[/{id}]` відкриті в axum, Bearer-if-present як легасі. Сторінка дзеркалить легасі `isAdmin()` role-aware (`poolai_role` admin, `data-users-write` disabled + hint для не-адміна); серверний бар лишається в процедурі й хендлерах. i18n-патч легасі не портовано (англ. fallback-тексти, як інші TC-9b сторінки).
- Скрипт через без-cfg `RawScript` (script-escape банда, `NodeViewParts::push_str_unescaped`, тільки repo-owned текст); monitoring/script-escape/jobs/grid-pricing/updates-compat/topology сторінки тут не дубльовано (база — remote main `c3127f7`, ті банди в remote окремо, topology `8e0cbf0`, у main їх нема). При merge лишити одне визначення RawScript (script-escape) і прибрати `cfg_attr allow(dead_code)` цієї банди (enterprise users — єдиний користувач обгортки тут).
- Тест `admin_users_page_keeps_legacy_blocks_wires_and_write_gate` (enterprise) пінить блоки/форми, wire, create-процедуру, PUT/DELETE легасі, role-gate, відсутність прямого POST у легасі-колекцію і wasm-glue, неекрановані `=>`/`&&`.
- Гейт (Linux): `cargo gate --test-ci` **PASS 1170.4s** — fmt 5.8 · ratio 95.87% (floor 95) 5.5 · deny обидва графи 8.1 · clippy 82.6 · test-ci повна матриця 1068.4 PASS. Додатково clippy `--all-targets --features topcoat-ui,enterprise -D warnings` PASS, `ui::topcoat_ui` default 16/16 і enterprise,test-utils 38/38. Playwright/Pa11y known-red запарковано до TC-9d, не чіпалось.
- Черга TC-9b далі: config → home+login останніми → TC-9d зносить легасі. Приймання під Windows (MSYS2): `export PATH="/c/Users/plati/.cargo/bin:$HOME/.cargo/bin:/ucrt64/bin:/usr/bin:$PATH"; unset RUSTUP_TOOLCHAIN; export K8S_OPENAPI_ENABLED_VERSION=1.28; cd /s/rust/poolAI; git fetch; git checkout band/tc9b-users; cargo gate` — merge у main після зеленого; гілки попередніх TC-9b банд (monitoring/script-escape/jobs/grid-pricing/updates-compat/topology) ще не в main — мерджити свідомо, один RawScript.

## 2026-12-25 (Muse Linux): admin config page ported to Topcoat (TC-9b, band/tc9b-config від main c3127f7)
- `/admin/config` (enterprise, як легасі `/ui/admin/config`): шість вкладок General / Performance / GPU / Security / Monitoring / Health у легасі-порядку з tablist/tab/tabpanel ARIA, кожна вантажить `GET /api/v1/config` і рендерить форму з легасі id/name/дефолтами/діапазонами (system name/log level/max workers/queue/metrics, pool + auto-scaling/threshold/timeout, HTTPS enabled/cert/key path, monitoring metrics/alert threshold/retention/detailed logging, GPU enabled/memory/temperature/power/count, health expected workers + hint), Save Configuration на кожній вкладці, polling-інтервалу нема — як легасі. Значення ставляться DOM-властивостями, підписи через `textContent` (D1), без `innerHTML` з wire-даних.
- Writes тільки наявним guarded шляхом, нової процедури не вигадано: Topcoat config-процедури не існує, тож save як легасі перечитує свіжий config, мерджить поля вкладки (включно з `system.version` fallback `0.1.0` і `cert_path`/`key_path` null) і пише весь документ наявним guarded axum `PUT /api/v1/config` (auth middleware + `admin:all` у хендлері, Bearer — той самий бар, що легасі; прецедент users/network-profiles). Read `GET /api/v1/config` відкритий в axum, Bearer-if-present як легасі. Сторінка дзеркалить легасі admin-gate role-aware (`poolai_role` admin, `data-config-write` disabled + hint для не-адміна); серверний бар лишається в хендлері. i18n-патч легасі не портовано (англ. fallback-тексти, як інші TC-9b сторінки).
- Скрипт через без-cfg `RawScript` (script-escape банда, `NodeViewParts::push_str_unescaped`, тільки repo-owned текст); monitoring/script-escape/jobs/grid-pricing/updates-compat/topology/users сторінки тут не дубльовано (база — remote main `c3127f7`, ті банди в remote окремо, users `84721bf`, у main їх нема). При merge лишити одне визначення RawScript (script-escape) і прибрати `cfg_attr allow(dead_code)` цієї банди (enterprise config — єдиний користувач обгортки тут).
- Тест `admin_config_page_keeps_legacy_tabs_wires_and_write_gate` (enterprise) пінить вкладки/форми/поля, wire GET/PUT, role-gate, відсутність вигаданої `/api/topcoat/config` процедури і wasm-glue, неекрановані `=>`/`&&`.
- Гейт (Linux): `cargo gate --test-ci` **PASS 829.1s** — fmt 3.5 · ratio 95.87% (floor 95) 3.2 · deny обидва графи 5.5 · clippy 58.5 · test-ci повна матриця 758.4 PASS (2462/0/7). Додатково clippy `--all-targets --features topcoat-ui,enterprise -D warnings` PASS, `ui::topcoat_ui` default 16/16 і enterprise,test-utils 38/38. Playwright/Pa11y known-red запарковано до TC-9d, не чіпалось.
- Черга TC-9b далі: home+login останніми → TC-9d зносить легасі. Приймання під Windows (MSYS2): `export PATH="/c/Users/plati/.cargo/bin:$HOME/.cargo/bin:/ucrt64/bin:/usr/bin:$PATH"; unset RUSTUP_TOOLCHAIN; export K8S_OPENAPI_ENABLED_VERSION=1.28; cd /s/rust/poolAI; git fetch; git checkout band/tc9b-config; cargo gate` — merge у main після зеленого; гілки попередніх TC-9b банд (monitoring/script-escape/jobs/grid-pricing/updates-compat/topology/users) ще не в main — мерджити свідомо, один RawScript.
## 2026-12-25 (Muse Linux): home+login pages ported to Topcoat (TC-9b, band/tc9b-home-login від main c3127f7)
- Останні легасі сторінки: `/ui` home і `/ui/auth` + `/ui/login` login (не enterprise, як легасі; додано в `MIGRATED_PAGES`). Home — блоки API / UI / PoolAI power / Quick links / Notes дослівно, Admin quick link тільки в enterprise-збірці як легасі, клієнтський auth gate як легасі `requireAuth` (нема stored user або прострочений токен без успішного refresh → `/ui/auth`; refresh — наявний `POST /api/v1/refresh` з Bearer). Power-кнопки `home-power-shutdown`/`home-power-reboot` пишуть наявним `POST /api/v1/ops/power` (dev-stand guard, без host reboot): в axum цей endpoint без auth middleware і легасі fetch Bearer не слав — бар збережено дослівно, нової процедури не вигадано; статус через `textContent` у `home-power-status`.
- Login — форма `loginForm`/`username`/`password`/`loginBtn`, alert, OAuth2-слот і test accounts дослівно; submit пише наявним публічним axum `POST /api/v1/login` (без нової процедури і без вигаданого permission-бара), зберігає ті самі localStorage ключі (`poolai_token`, `poolai_user`, `poolai_role`, `poolai_token_exp`, `poolai_bootstrap_admin_show`) і редиректить на `/ui`; залогінений на load → `/ui`; OAuth2 callback query (`token`/`error`) як легасі; провайдери з `GET /api/enterprise/security/oauth2/providers` (enterprise поверхня, failed/empty ховає блок як легасі), кнопки будуються DOM-властивостями/`textContent` без `innerHTML` з wire-даних, клік → `/api/enterprise/auth/{provider}`. i18n-патч легасі не портовано (англ. fallback-тексти, як інші TC-9b сторінки); layout-хром легасі (nav/theme/lang) не портовано, як інші TC-9b сторінки.
- Скрипти через без-cfg `RawScript` (script-escape банда, `NodeViewParts::push_str_unescaped`, тільки repo-owned текст, verbatim без екранування `=>`/`&&`); monitoring/script-escape/jobs/grid-pricing/updates-compat/topology/users/config сторінки тут не дубльовано (база — remote main `c3127f7`, ті банди в remote окремо, config `5a9f42d`, у main їх нема). При merge лишити одне визначення RawScript (script-escape); тут обгортка вживається в кожній збірці, `allow(dead_code)` не треба.
- Тест `home_and_login_pages_keep_legacy_blocks_wires_and_auth_gate` пінить блоки/форму/ключі, wire login/refresh/power/OAuth2, auth gate, enterprise Admin link, відсутність вигаданих `/api/topcoat/*` процедур і wasm-glue, неекрановані `=>`/`&&`; `migrated_pages_answer_200_and_fallbacks_reach_axum` покриває `/ui`, `/ui/auth`, `/ui/login`.
- Гейт (Linux): `cargo gate --test-ci` **PASS 853.0s** — fmt 3.6 · ratio 95.87% (floor 95) 3.7 · deny обидва графи 5.2 · clippy 60.1 · test-ci повна матриця 780.3 PASS (2462/0/7). Додатково clippy `--all-targets --features topcoat-ui,enterprise -D warnings` PASS, `ui::topcoat_ui` default 17/17 і enterprise,test-utils 38/38. Playwright/Pa11y known-red запарковано до TC-9d, не чіпалось.
- Черга далі: TC-9b сторінки завершено (home+login були останніми) → TC-9d зносить легасі axum UI і закриває Playwright-червоне. Приймання під Windows (MSYS2): `export PATH="/c/Users/plati/.cargo/bin:$HOME/.cargo/bin:/ucrt64/bin:/usr/bin:$PATH"; unset RUSTUP_TOOLCHAIN; export K8S_OPENAPI_ENABLED_VERSION=1.28; cd /s/rust/poolAI; git fetch origin && git checkout band/tc9b-home-login && git status -sb; cargo gate` — merge у main після зеленого; гілки попередніх TC-9b банд (monitoring/script-escape/jobs/grid-pricing/updates-compat/topology/users/config) ще не в main — мерджити свідомо, один RawScript.
## 2026-12-25 (Muse Linux): T1 — poolAI CI ubuntu red на `c3127f7`, гілка `band/t1-poolai-ci`
- Діагностика фактами GitHub API (run `51791865452`, CI #1802, head `c3127f7`): 16 job-ів — 13 success, `Test Suite (ubuntu-latest, stable)` failure (job `160114953253`), Playwright admin E2E failure (known-red легасі `/ui/admin/*`, запарковано до TC-9d, не предмет T1), Pa11y WCAG cancelled (45-хв таймаут). Windows Test Suite success повністю. В ubuntu впав крок 14 `Run tests (default) - Required` (3m46s, exit 101 за annotations; другий exit 101 — advisory крок 13 `Run tests (no features)`, continue-on-error). Лог job-а без авторизації недоступний (403), тож точний впавший тест кроку 14 з CI не видно — чесна межа. Базовий #1799 (`8884d1f`) ubuntu success, але з одним exit-101 annotation (advisory крок 13 падав і тоді); #1800/#1801 (D6c/D6d) cancelled concurrency-ом, тож `c3127f7` — перший повний вердикт після D6c–D6e.
- Локальне відтворення на Linux, точна команда кроку 14 (`cargo test -j 1 --lib --tests --features ml,enterprise,cloud,test-utils,job-store-sqlite,prometheus -- --test-threads=1`, `K8S_OPENAPI_ENABLED_VERSION=1.28`): **PASS 2461/0/7**, 13m02s. Команда кроку 13 (`cargo test --no-default-features`, паралельні потоки): **EXIT=101**, 1402 passed / 1 failed — `unbind_telegram_via_coordinator_ph_s515` (`tests/tgbot_coordinator_bridge_integration.rs:111`, `assertion failed: result.ok`). Ізольовано бінарник: 6/6 FAILED паралельно, 3/3 ok `--test-threads=1`. Причина: `VirtualNodeTelegramBindingService` — process-global store, webhook- і unbind-тести обидва `clear_all()`; паралельно webhook `clear_all()` зносить binding 99001 до unbind. На windows-leg той самий крок success (таймінг), на ubuntu — детерміновано червоний.
- Фікс (ця банда, один коміт): `tests/tgbot_coordinator_bridge_integration.rs` — статичний `TELEGRAM_BINDING_TEST_LOCK` серіалізує три тести, що чіпають глобальний store (webhook, seats, unbind), патерн як у `virtual_node_telegram_binding_integration` (`#![allow(clippy::await_holding_lock)]`). Тести не послаблено. Після фікса бінарник 6/6 ok паралельно; повний крок 13 дійшов далі (1704 passed) і впав тільки на 3 pre-existing doctest-ах (`auth.rs authenticate_user`, `vm/isolation.rs`, `vm/mod.rs` — doctest-и поза кроком 14 `--lib --tests`, advisory).
- Гейт цифрами: `cargo gate --test-ci` **PASS 869.6s** — fmt 3.2 / ratio 4.4 (95.86%) / deny 7.0 обидва графи / clippy 66.7 / test 788.3 (**2461 passed / 0 failed / 7 ignored**).
- Чесна межа: чи саме цей race звалив required крок 14 у CI — не доведено (лог недоступний, локально крок 14 зелений і до, і після фікса; можливі також runner-інфраструктура/кеш). Доведено: реальний детермінований ubuntu-red дефект у тому ж job-і виправлено; вердикт по кроку 14 дасть наступний CI run на main після merge. Якщо ubuntu знову впаде на кроці 14 — потрібен лог job-а з авторизованої сесії власника, не вгадування.
- Приймання (MSYS2): `git fetch origin && git checkout band/t1-poolai-ci && git status -sb`, далі `cargo gate`; merge у main — власник/приймальник, після merge перевірити CI run на новому main (Test Suite ubuntu). TC-9b гілки не чіпались, RS27-5 без змін.

## 2026-12-22 (SubQ Windows): browser wasm UI removed (TC-6 / TC-9d wasm slice)
- Канон 2027: wasm лишається лише для compute, UI-browser wasm прибрано. Видалено крейт `crates/poolai-ui-wasm` (3 файли, lib 1107 рядків) з workspace, `src/ui/wasm_static.rs` (132), `bin/build-ui-wasm.sh`, `src/ui/wasm/README.md`, wasm32-target у `.cargo/config.toml` і регресійний `tests/multi_module_admin_wasm_regression.rs`. З `poolai-ui-core` прибрано 5 browser-only модулів (admin_dom 50 · api_error 144 · grid_verification 73 · lease 112 · updates_compat 47 = 426 рядків); `prometheus` лишився бо його внутрішньо вживає `stand_smoke_metrics`.
- Легасі axum HTML UI **лишається** (Topcoat покриває лише 11 read-only сторінок + 13 write procedures; рішення власника 2026-12-22). Щоб сторінки не ламались без wasm, додано `src/ui/admin_ui_helpers.js` — простий JS-fallback об'єкта `window.poolaiUiWasm` (форматери й підписи, жодного .wasm не вантажиться); renderer-strips, які були wasm-only, тепер просто не рендеряться (guarded calls).
- Оновлено: README (без wasm-крейта), тести, що пінили wasm-модуль (jobs, grid_pricing, payout_batch, updates_compat, dashboard/login shell, galaxy_horizon_bands_02), vision canon (revision 517, −11 вузлів / −8 ребер).
- Локальний гейт: `cargo gate` **PASS 161.8s** (fmt 7.2 · ratio 95.83% · deny обидва графи · clippy 64.6 · lib 644/0/1 ignored). `cargo clippy -p poolai --lib --features enterprise -D warnings` чисто; `test galaxy_horizon_bands_02 --features test-utils,prometheus -- --test-threads=1` 93/93 (у паралельному прогоні один пре-існуючий тест флейкнув, ізольовано зелений).
- Повний `cargo test-ci` — лише GitHub Actions (owner policy); CI-вердикт перевірити після push. Локальний `.gitignore` власника не стейджився.

## 2026-12-22 (SubQ Windows): `topcoat-ui` flipped to default (TC-9c)
- `Cargo.toml`: `default = ["topcoat-ui"]`; axum UI лишається через `--no-default-features` (окремої `ui-legacy` фічі нема). Топкоут-шел обслуговує 11 read-only `/ui` сторінок + guarded write procedures, решта йде в axum через `TowerRoute`; TLS-шлях лишається `axum_server`.
- FM `MODULE-TOPCOAT-UI` оновлено (default on, статус Default UI); AGENTS не мав topcoat-рядків; ratio не змінюється (код уже Rust).
- Локальний гейт: `cargo gate` **PASS 198.1s** (fmt 6.3 · ratio 95.83% · deny обидва графи · clippy 7.2 · lib 647/0/1 ignored, прогін 44.8s). `cargo check -p poolai --lib` на default PASS 4m52s.
- Повний `cargo test-ci` — лише GitHub Actions (owner policy 2026-11-18); CI-вердикт цієї банди перевірити після push.
- Локальний `.gitignore` власника (`data/poolai-8091.log`) не стейджився.

## Пост-приймальний фікс 2026-12-20 (SubQ Windows): cloud-sdk SigV4 після chrono→jiff
- CI **#1773** (run 50650858360, `main` `6a6a2cba9`, post-merge) червоний на блокуючому кроці `Lint with clippy (cloud-sdk feature)` обох ОС: `src/cloud/providers/aws.rs` передавав jiff `UtcTimestamp` у `AwsSign::new` (`aws-sign-v4 0.3` вимагає `chrono::DateTime<Utc>`, E0308) і кликав `datetime.format(...)` (у jiff немає, E0599). Причина — chrono→jiff банда 6 (`19e7e8ecc`): код перейшов на `time::now()`, а крейт-підписувач лишився chrono-вимогливим; на Linux-банді cloud-sdk граф не компілювався (OOM), тож регресію зловив CI.
- Фікс: first-party SigV4 signer `src/cloud/providers/aws_sigv4.rs` (jiff `UtcTimestamp` + `hmac 0.12` / `sha2 0.10` / `hex 0.4` / `reqwest::Url`, уже прямі залежності; канонічні URI/query/headers, payload hash, `AWS4-HMAC-SHA256` scope). `aws.rs` (EC2 RunInstances + ECS RunTask REST-fallback) тепер кличе `sign_v4(...)`, `X-Amz-Date` через `strftime`. `aws-sign-v4` прибрано з `Cargo.toml` і зі списку фічі `cloud-sdk`; Cargo.lock −118 рядків (`aws-sign-v4`, `android_system_properties`, chrono-варіантів менше). `deny.toml`-коментар і `docs/cloud/CLOUD_SDK_STATUS.md` / `docs/development/CLOUD_SDK_SETUP.md` оновлені; chrono лишається в lock тільки транзитивно (k8s-openapi під cloud-sdk, teloxide під tgbot) — поза default-графами deny.
- Перевірка Windows (MSYS2): `cargo check --lib --features cloud,cloud-sdk` PASS 475s · `cargo clippy --all-targets --features cloud,cloud-sdk -- -D warnings` PASS 440s · юніт-тести підписувача 2/2 (документований AWS-вектор `20150830T123600Z` → `Signature=5d672d79…b5d7` + EC2 POST-форма) · **`cargo gate` PASS 199.2s** (fmt 6.3 · ratio 95.83% floor PASS · deny обидва графи PASS · clippy 54.2 · lib 639/0/1 ignored).
- Локальний `.gitignore` власника (`data/poolai-8091.log`) досі не стейджився. RS27-5, owner-gate проєкти — без змін.

## Приймання `linux-port` 2026-12-20 (SubQ Windows, MSYS2): MERGED
- `linux-port` (snapshot `0423e92c2`: Muse 2026-12-18..20 — LAN/TLS/PBKDF2/raft auth, deny.toml, chrono→jiff банди 1–7, OpenCode V2) → `main` merge `bce804c18` + vision canon sync `19ab9088c` (manifest rev 515, FM footer 515, INDEX/README/NEXT/vision.svg). `linux-port` видалено локально й на remote.
- Windows-гейт `cargo gate`: **PASS 249.0s** — fmt 6.6s PASS · ratio 6.2s PASS 95.83% (floor 95; stretch 96% advisory, не блокер) · deny 26.2s PASS обидва графи (windows-gnu + linux-gnu: advisories ok, bans ok, licenses ok) · clippy 79.8s PASS · lib test 130.2s PASS **639 passed / 0 failed / 1 ignored**.
- Локальний `.gitignore` власника (`data/poolai-8091.log`) не чіпався/не стейджився. RS27-5, owner-gate проєкти — без змін.

## OpenCode V2 конфіг 2026-12-20 (Muse Linux): останній проєкт екосистеми
- База: локальний `linux-port` = `402fe65` (chrono банда 7 фінал), remote `linux-port` = `8a374b7` (snapshot того ж дерева, diff 0). `opencode.json` переведено на формат OpenCode V2, як уже зроблено в LinFS/telenetis/rebook/llama-rs/GSV/rusty-engine/ORR_DESKTOP/adoreble_wifi/gsv-fruttyfly: `skills` тепер масив `[".agents/skills", "S:/rust/GSV/.agents/skills"]` (було `skills.paths`, значення і порядок дослівно, локальний шлях poolAI збережено на відміну від сусідів, де тільки GSV), MCP-сервер під `mcp.servers.gsv_mcp_openbot` (було `mcp.gsv_mcp_openbot`; type/command/cwd і Windows-шляхи `S:/rust/GSV/target/live/gsv-mcp.exe`, `--repo-root S:/rust/GSV` дослівно). `instructions` без змін. У AGENTS.md посилання `skills.paths` оновлено на `skills` (масив, OpenCode V2). JSON валідний (перевірено парсером, значення звірено з попереднім конфігом).
- Гейт Linux цифрами (`cargo gate`, RUSTUP_TOOLCHAIN=stable-x86_64-unknown-linux-gnu): **PASS 183.7s** — fmt 4.5 / ratio 3.8 (95.83%) / deny 5.0 PASS обидва графи без ignore / clippy 57.6 / lib 112.8 (643/0/1 ignored, прогін 59.0s). Код цією бандою не рухався. Windows/OpenCode під Windows НЕ перевірялось — SubQ: відкрити poolAI в OpenCode, перевірити discovery скілів (.agents/skills + GSV) і що gsv_mcp_openbot піднявся; MSYS2 канон дослівно: `export PATH="/c/Users/plati/.cargo/bin:$HOME/.cargo/bin:/ucrt64/bin:/usr/bin:$PATH"; unset RUSTUP_TOOLCHAIN; export K8S_OPENAPI_ENABLED_VERSION=1.28; cd /s/rust/poolAI; cargo gate`.

## Chrono→jiff банда 7 ФІНАЛ 2026-12-20 (Muse Linux): chrono прибрано, deny ignore знято
- База: локальний `linux-port` = `5f14b2d` (банда 6), remote `linux-port` = `19e7e8e` (snapshot того ж дерева, diff 0), `main` = `3d2db51` без змін. Мігровано останнє: `crates/poolai-solana-adapter` DomainEventEnvelope.emitted_at на UtcTimestamp + `poolai_ui_core::time::serde_rfc3339_z` (NDJSON wire байт-в-байт як chrono; адаптер отримав path-залежність poolai-ui-core замість chrono — центральний time-модуль один на екосистему poolAI), тести virtual_node_tasks_integration/network_profile_hydrate_integration/telegram_oauth_callback_integration. chrono прибрано з Cargo.toml poolai і poolai-solana-adapter; **rg `chrono::|use chrono` src+crates+tests+benches = 0** (було 229/110 на старті банди 1).
- Deny ignore RUSTSEC-2026-0543 знято, але гейт спочатку це НЕ підтвердив: chrono тягнувся у dev-граф через невикористаний dev-dep `k8s-openapi` (жоден тест/example крейт не імпортує; cloud-sdk вмикає k8s-openapi/v1_28 сам). Dev-dep прибрано, після чого `cargo tree -i chrono` у default+dev графі порожній, а `cargo deny check licenses bans advisories` обидва графи (windows-gnu + linux-gnu) — ok без жодного ignore. chrono лишився в Cargo.lock тільки транзитивно за optional cloud-sdk (aws-sign-v4, k8s-openapi) і tgbot (teloxide-core) — поза default-графами deny; якщо колись cloud-sdk/tgbot увійдуть у deny-граф, advisory повернеться і це буде свідоме рішення власника.
- Попутно знайдено і полагоджено: poolai-solana-adapter не компілювався standalone (instruction.rs дерівить BorshSerialize/Deserialize, а borsh був без feature derive) — додано `features = ["derive"]`, адаптер тепер 28/28 lib-тестів.
- Гейт Linux цифрами (`cargo gate`, RUSTUP_TOOLCHAIN=stable-x86_64-unknown-linux-gnu): **PASS 197.4s** — fmt 3.6 / ratio 3.7 (95.83%) / deny 5.3 PASS обидва графи БЕЗ ignore / clippy 62.7 / lib 122.1 (643/0/1 ignored, прогін 61.5s). Додатково: `cargo check --all-targets`, `--lib --features raft` і `--lib --features enterprise,cloud,ml,topcoat-ui` чисто; цільові (virtual_node_tasks 2, network_profile_hydrate 1, telegram_oauth 3, features enterprise,test-utils) — 6/6 на `--test-threads=1`; solana-adapter lib 28/28. Міграція chrono→jiff завершена (банди 1–7). Windows-збірка НЕ перевірялась; SubQ MSYS2 канон дослівно: `export PATH="/c/Users/plati/.cargo/bin:$HOME/.cargo/bin:/ucrt64/bin:/usr/bin:$PATH"; unset RUSTUP_TOOLCHAIN; export K8S_OPENAPI_ENABLED_VERSION=1.28; cd /s/rust/poolAI; cargo gate`.

## Chrono→jiff банда 6 2026-12-20 (Muse Linux): enterprise+cloud+services решта цілком
- База: локальний `linux-port` = `7723cf6` (банда 5), remote `linux-port` = `ff00675` (snapshot того ж дерева, diff 0), `main` = `3d2db51` без змін. Мігровано за планом: `enterprise/security` (SAML `validate_saml_audience_and_time` на UtcTimestamp + parse_rfc3339 зі збереженим space→T fallback; IssueInstant через format_rfc3339 байт-в-байт; telegram auth_date на now_unix_secs), `enterprise/multi_tenancy` (Tenant.created_at/updated_at), `enterprise/monitoring` (Alert.triggered_at, MetricDataPoint.timestamp, Dashboard.created_at; SQLite рядки через format_rfc3339/parse_rfc3339 байт-в-байт, 30-денний cutoff на SignedDuration::from_hours(720)), `enterprise/audit` (AuditEvent.timestamp, AuditQueryFilters start/end, rotate-ім'я файлу через strftime `%Y%m%d_%H%M%S`), `services/enterprise_service` (audit/monitoring фільтри parse_rfc3339), `services/virtual_node_{task,telegram_binding,telegram_wallet}_service` (created/completed/bound_at, wallet cooldown через duration_since), `cloud/providers/{azure,aws,gcp}` (cfg cloud-sdk: кеш токенів на UtcTimestamp+SignedDuration, Azure expiresOn RFC3339/naive через parse_rfc3339/parse_naive_utc, AWS X-Amz-Date strftime `%Y%m%dT%H%M%SZ`, GCP JWT iat/exp на as_second), `grid/galaxy_capability_doc` (validation clock + expires_at parse), `bin/poolai_loc_audit` (generated_at strftime `%Y-%m-%d`). Усі серіалізовані поля `UtcTimestamp` + `serde_rfc3339_z`, wire і SQLite-рядки байт-в-байт як chrono. time-модуль розширено: `format_chrono_display` (= chrono Display `2026-06-13 12:00:00.100 UTC`, для SAML-помилки і cloud-логів expires_at; +асерти у time-тестах 5/5).
- Вимушені споживачі в тій самій банді (тести банди 7, що конструюють мігровані типи): enterprise_monitoring_integration, enterprise_monitoring_sqlite_integration, enterprise_audit_integration, sso_api_contracts_integration, admin_ui_api_contracts (enterprise-зріз). Усього 19 файлів коду+тестів, область банди chrono-чиста.
- Лишилось chrono: **4 рядки / 4 файли** (rg `chrono::|use chrono`, src+crates+tests+benches; було 56/22): `crates/poolai-solana-adapter/src/events.rs` + тести virtual_node_tasks_integration (ArtifactMetadata.created_at, зламаний ще бандою 4 під required-features test-utils), network_profile_hydrate_integration (last_seen, test-utils), telegram_oauth_callback_integration (timestamp-рядок). Банда 7 фінал: ці 4 файли, прибрати chrono з Cargo.toml poolai і poolai-solana-adapter, зняти deny ignore RUSTSEC-2026-0543, `cargo deny` обидва графи без ignore.
- Гейт Linux цифрами (`cargo gate`, RUSTUP_TOOLCHAIN=stable-x86_64-unknown-linux-gnu): **PASS 177.2s** — fmt 2.8 / ratio 1.4 (95.83%) / deny 5.3 PASS обидва графи / clippy 55.7 / lib 112.1 (643/0/1 ignored, прогін 60.9s). Додатково: `cargo check --all-targets` і `--lib --features enterprise,cloud,ml,topcoat-ui` чисто; цільові інтеграційні enterprise (monitoring 9, monitoring_sqlite 10, audit 12, sso 4) — 35/35 на `--test-threads=1`, ui-core time 5/5. Чесно: `--features cloud,cloud-sdk` на цій VM (6 ГБ) НЕ компілюється — rustc aws-sdk-ec2 вбиває OOM навіть з jobs=1/debug=0 (pre-existing, не ця банда; cloud-код перевірено тільки читанням і типами центральних хелперів) — SubQ/CI мають підтвердити cloud-sdk граф. Windows-збірка НЕ перевірялась; SubQ MSYS2 канон дослівно: `export PATH="/c/Users/plati/.cargo/bin:$HOME/.cargo/bin:/ucrt64/bin:/usr/bin:$PATH"; unset RUSTUP_TOOLCHAIN; export K8S_OPENAPI_ENABLED_VERSION=1.28; cd /s/rust/poolAI; cargo gate`.

## Chrono→jiff банда 5 2026-12-20 (Muse Linux): runtime/pool/vm/libs/rewards/ml цілком
- База: локальний `linux-port` = `147fa46` (банда 4), remote `linux-port` = `62418e5` (snapshot того ж дерева, diff 0), `main` = `3d2db51` без змін (звірено перед роботою). Мігровано за планом: `runtime/{worker (WorkerMetrics.last_activity),process (ProcessInfo.started_at),health (last_check),instance (ModelInstance.created_at/last_activity),cache (expires_at, TTL на SignedDuration::from_secs)}`, `pool/{worker (WorkerStatus.last_health_check),topology (Topology.last_updated)}`, `vm/mod` (VmInstance/ResourceUsageHistoryEntry/VmTemplate/VmNetwork created_at/timestamp) + `vm/resources/windows` (JobObjectState.created_at, Windows дослівно, на Linux не компілюється — перевірка за SubQ), `libs/{manager,mod (LibraryMetadata.installed_at),manifest (updated_at),versioning (VersionInfo.installed_at)}`, `rewards/mod` (Reward.timestamp, UserProgress.last_reward_date; streak-дні через `duration_since().as_secs()/86_400` = chrono num_days, cleanup cutoff на SignedDuration::from_hours(days*24)), `ml/{versioning,pipeline,experiments}` (created/started/completed/ended_at). Усі серіалізовані поля `UtcTimestamp` + `serde_rfc3339_z`/`::option` з явним `default` на Option, wire байт-в-байт як chrono; doc-приклади переведено на `poolai::core::time`.
- Вимушені споживачі в тій самій банді: `network/api/topology` і `core/ws_manager` (last_updated через format_rfc3339 — байт-в-байт як chrono to_rfc3339), `services/instance_service` (created_at ×3 через format_rfc3339), тести runtime_worker_integration/network_ws_integration/pool_worker_tests. Усього 23 файли коду+тестів, область банди chrono-чиста (rg `chrono::|use chrono` по ній = 0).
- Лишилось chrono: **56 рядків / 22 файли** (rg `chrono::|use chrono`, src+crates+tests+benches; було 94/42), прямі залежності poolai + poolai-solana-adapter, deny ignore RUSTSEC-2026-0543 до останньої банди. План решти: (6) enterprise+cloud+services решта — `enterprise/{security (SAML-парсинг окремо уважно),multi_tenancy,monitoring,audit}`, `services/enterprise_service`, `services/virtual_node_{task,telegram_binding,telegram_wallet}_service`, `cloud/providers/{azure,aws,gcp}`, `grid/galaxy_capability_doc`, `bin/poolai_loc_audit`; (7) tests/benches решта + poolai-solana-adapter, прибрати chrono з Cargo.toml poolai, зняти deny ignore, `cargo deny` обидва графи без ignore.
- Гейт Linux цифрами (`cargo gate`, RUSTUP_TOOLCHAIN=stable-x86_64-unknown-linux-gnu): **PASS 193.8s** — fmt 4.1 / ratio 3.8 (95.83%) / deny 5.3 PASS обидва графи / clippy 58.4 / lib 122.3 (643/0/1 ignored, прогін 64.5s). Додатково: `cargo check --all-targets` чисто (лише pre-existing manifest-warning `urlencoding`), `--lib --features raft` і `--lib --features enterprise,cloud,ml,topcoat-ui` чисто; цільові інтеграційні (pool_worker 9, runtime_worker 6, network_ws 7) — 22/22 на `--test-threads=1`. Чесно: доктести `vm::` мають 2 pre-existing фейли (VmNetwork/NetworkInterfaceMode приклади без нових полів NetworkIsolationConfig — не chrono, цією бандою не чіпав). Windows-збірка НЕ перевірялась; SubQ MSYS2 канон дослівно: `export PATH="/c/Users/plati/.cargo/bin:$HOME/.cargo/bin:/ucrt64/bin:/usr/bin:$PATH"; unset RUSTUP_TOOLCHAIN; export K8S_OPENAPI_ENABLED_VERSION=1.28; cd /s/rust/poolAI; cargo gate`.

## Chrono→jiff банда 4 2026-12-20 (Muse Linux): raid-область + grid/map цілком
- База: локальний `linux-port` = `bf01336` (банда 3), remote `linux-port` = `922cc96` (snapshot того ж дерева), `main` = `3d2db51` без змін (звірено GitHub перед роботою). Мігровано за планом: `raid/mod` (StrategyStatus.last_rebalance, RaidNode.last_seen, ArtifactRef.stored_at, GC cutoff на SignedDuration::from_hours), `raid/protocol` (ProtocolMessage.timestamp, ArtifactMetadata.created_at, stored/deleted_at, SyncArtifactsPayload.last_sync_timestamp + remote_versions через `serde_rfc3339_z::option_map`, ArtifactConflict.local/remote_version, HealthCheckResponse.last_heartbeat, ClusterNode.last_seen), `raid/events` (усі 7 варіантів RaidEvent + EventRecord/Snapshot.timestamp, get_events_in_range), `raid/manifest` (updated_at), `raid/client` (sync_artifacts параметри), `raid/replication` (ReplicationMetadata.last_replication_attempt/replicated_at, conflict time_diff через duration_since), `raid/burst_raid` (лічильники/BurstState/ArtifactBurstStats.last_burst_time, cooldown на SignedDuration), `raid/circuit_breaker` (opened_at, elapsed через duration_since), `raid/small_world`, `services/raid_service` (local_artifact_versions, load_events_in_range), `services/raid_distributed_protocol_service` (build_sync_conflicts remote_versions), `network/api/raid` (events-range parse через parse_rfc3339, stored_at/last_seen/start/end через format_rfc3339 — байт-в-байт як chrono to_rfc3339), `grid/map` created_at артефактів (відкладений з банди 2). Усі серіалізовані поля `UtcTimestamp` + `serde_rfc3339_z`/`::option`/`::option_map` з явним `default` на Option, wire і manifest/event-log JSON байт-в-байт як chrono.
- Вимушені споживачі в тій самій банді: `workers/raid_artifact_probe`, бін `poolai_p2b_tq01_snapshot`, `benches/runtime_benchmarks` (created_at через parse_rfc3339 замість with_ymd_and_hms), тести raid_protocol_integration/p62_raid_wire_contracts/distributed_raid_wire_integration/distributed_replication_tests/raid_libs_integration/event_sourcing_integration. Усього 22 файли коду+тестів+бенч, raid-область chrono-чиста (rg `chrono::|use chrono` по raid/raid-services/api-raid/grid-map = 0).
- Лишилось chrono: **94 рядки / 42 файли** (rg `chrono::|use chrono`, src+crates+tests+benches; було 144/64), прямі залежності poolai + poolai-solana-adapter, deny ignore RUSTSEC-2026-0543 до останньої банди. План решти: (5) runtime/pool/vm/libs/rewards/ml — `runtime/{worker,process,health,instance,cache}`, `pool/{worker,topology}`, `vm/mod` + `vm/resources/windows`, `libs/{manager,mod,manifest,versioning}`, `rewards/mod`, `ml/{versioning,pipeline,experiments}` (~33 рядки); (6) enterprise+cloud+services решта — `enterprise/{security (SAML-парсинг окремо уважно),multi_tenancy,monitoring,audit}`, `services/enterprise_service`, `services/virtual_node_{task,telegram_binding,telegram_wallet}_service`, `cloud/providers/{azure,aws,gcp}`, `grid/galaxy_capability_doc`, `bin/poolai_loc_audit` (~41 рядок); (7) tests/benches решта + poolai-solana-adapter, прибрати chrono з Cargo.toml poolai, зняти deny ignore, `cargo deny` обидва графи без ignore (~20 рядків).
- Гейт Linux цифрами (`cargo gate`, RUSTUP_TOOLCHAIN=stable-x86_64-unknown-linux-gnu): **PASS 188.1s** — fmt 3.4 / ratio 3.5 (95.83%) / deny 5.3 PASS обидва графи / clippy 63.7 / lib 112.2 (643/0/1 ignored, прогін 60.13s). Додатково: `cargo check --all-targets` чисто (лише pre-existing manifest-warning `urlencoding`), `--lib --features raft` чисто, `--lib --features enterprise,cloud,ml,topcoat-ui` чисто; цільові інтеграційні (raid_protocol 9, distributed_raid_wire 15, distributed_replication 10, event_sourcing 8, p62_raid_wire 2, raid_libs 5) — 49/49 на `--test-threads=1` (distributed_raid_wire потребує `--features test-utils`). Windows-збірка НЕ перевірялась; SubQ MSYS2 канон дослівно: `export PATH="/c/Users/plati/.cargo/bin:$HOME/.cargo/bin:/ucrt64/bin:/usr/bin:$PATH"; unset RUSTUP_TOOLCHAIN; export K8S_OPENAPI_ENABLED_VERSION=1.28; cd /s/rust/poolAI; cargo gate`.

## Chrono→jiff банда 3 2026-12-20 (Muse Linux): job-область цілком
- База: локальний `linux-port` = `c4ea248` (банда 2), remote `linux-port` = `a04e3e1` (snapshot того ж дерева, diff 0). Мігровано за планом: `job/types` (JobRecord.created_at/lease_expires_at/leased_at + lease_active_at/lease_epoch_matches/check_patch_lease_epoch/check_grid_result_lease_epoch на UtcTimestamp), `job/store` (міст `from_unix_nanos` прибрано, `job_past_deadline` бере now напряму; сам helper у time-модулі лишився для наступних банд), `job/lease_acquire` (acquire/renew/maybe_acquire на SignedDuration), `job/lease_failover` (elapsed через `duration_since().as_secs()`), `job/scheduler`, `job/onchain`, `job/domain_events` (DomainEventEnvelope.emitted_at — NDJSON wire для solana-sidecar байт-в-байт, сам адаптер chrono до банди 7), `job/store_sqlite`, `observability/lease_trace` (expires_at_iso через format_rfc3339), `network/api/jobs` (CreateJobRequest/JobSummary lease_expires_at, created_at-рядок через format_rfc3339). Усі поля `UtcTimestamp` + `serde_rfc3339_z`/`::option` з явним `default` на Option, wire байт-в-байт як chrono.
- Вимушені споживачі в тій самій банді: `grid/dispatch` (JobRecord-конструкції, check_grid_result_lease_epoch, payout `now.to_rfc3339()` → format_rfc3339 — файл став повністю chrono-чистим, банді 6 там робити нічого), `grid/galaxy_replication_metrics`, `grid/galaxy_replay_jobs`, `grid/galaxy_verification_checker_jobs`, тести job_store_raid_persistence/jobs_failover_budget/jobs_scheduler_unhealthy/jobs_worker_unhealthy. Усього 18 файлів коду+тестів, job-область chrono-чиста (rg chrono по job/lease_trace/api-jobs/dispatch = 0).
- Лишилось chrono: **144 рядки / 64 файли** (rg `chrono::|use chrono`, src+crates+tests+benches; було 178/82), прямі залежності poolai + poolai-solana-adapter, deny ignore RUSTSEC-2026-0543 до останньої банди. Наступна банда 4 за планом банди 1: raid (`raid/mod`, `raid/protocol`, `raid/events`, `raid/manifest`, `raid/client`, `raid/replication`, `raid/burst_raid`, `raid/circuit_breaker`, `services/raid_*`, `network/api/raid`) + `grid/map` created_at артефактів, свідомо відкладений з банди 2.
- Гейт Linux цифрами (`cargo gate`, RUSTUP_TOOLCHAIN=stable-x86_64-unknown-linux-gnu): **PASS 178.6s** — fmt 3.5 / ratio 3.7 (95.83%) / deny 5.3 PASS обидва графи / clippy 54.6 / lib 111.5 (643/0/1 ignored, прогін 59.5s). Додатково: `cargo check --all-targets` чисто, `--lib --tests --features job-store-sqlite` чисто, `--lib --features enterprise,cloud,ml,topcoat-ui` чисто; цільові інтеграційні (jobs_api_contracts 14, grid_envelope_lease 5, job_store_raid_persistence 3, jobs_failover_budget 2, jobs_scheduler_unhealthy 1, jobs_worker_unhealthy 1) — 26/26 на `--test-threads=1`. Чесно про флакі: grid_envelope_lease на дефолтному паралелізмі падає на різних тестах (job_id з `SystemTime::now().elapsed().as_nanos()` колідує між паралельними тестами на глобальному JobStore — pre-existing, не ця банда, не чіпав за скоупом). Windows-збірка НЕ перевірялась; SubQ MSYS2 канон дослівно: `export PATH="/c/Users/plati/.cargo/bin:$HOME/.cargo/bin:/ucrt64/bin:/usr/bin:$PATH"; unset RUSTUP_TOOLCHAIN; export K8S_OPENAPI_ENABLED_VERSION=1.28; cd /s/rust/poolAI; cargo gate`.

## Chrono→jiff банда 2 2026-12-20 (Muse Linux): core-типи + вимушені споживачі
- Перед роботою звірено GitHub: `main` = `3d2db51` (SubQ нічого нового не пушив), `linux-port` = `9c28818` (банда 1). Мігровано: `core/state` (Worker.last_seen, SystemState.start_time/last_activity), `core/user_manager` (User/UserInfo created_at/updated_at), `core/discovery_types` (PeerInfo.last_seen), `core/model_interface` (ModelState.last_activity), `core/error` (ErrorMetrics.last_error_time), `core/oauth2_pending` (created_at + cutoff на SignedDuration) — усі поля `UtcTimestamp` + `serde_rfc3339_z`/`::option`, wire байт-в-байт як chrono.
- Вимушені споживачі в тій самій банді (інакше не компілюється): `services/discovery_service`, `network/discovery`, `runtime/model_loader`, `grid/envelope` (sent_at/deadline/last_seen), `grid/map`, `grid/galaxy_worker_dto`, `grid/galaxy_network_profile`, один тест-рядок `grid/dispatch`, тести core_state/core_model_interface/grid_network_scalability. Через envelope.deadline підтягнуто одне поле з банди 3: `JobSpec.deadline` (+ `job_past_deadline` на UtcTimestamp, точний міст `from_unix_nanos` у `job/store` до банди 3, тест-рядки job/scheduler+job/map). `grid/map` created_at артефактів свідомо лишився chrono до банди 4 (raid).
- time-модуль розширено: re-export `SignedDuration`, `from_unix_nanos`, `parse_naive_utc` (для Azure у банді 6), serde `option_map` (для raid remote_versions у банді 4); +1 тест (5/5 time). **Пастка, знайдена гейтом:** `#[serde(with=...)]` на `Option<_>` губить неявний missing-field default chrono/serde — усім Option-полям додано явний `default`, інакше legacy JSON без поля падає (6 тестів це спіймали до коміту).
- Лишилось chrono: **178 рядків / 82 файли** (rg `chrono::|use chrono`, src+crates+tests+benches), прямі залежності poolai + poolai-solana-adapter, deny ignore RUSTSEC-2026-0543 до останньої банди. Наступна банда 3 за планом банди 1: job (`job/types` created_at/lease_*, `job/store`, `job/lease_*`, `job/scheduler`, `job/onchain`, `job/domain_events`, `job/store_sqlite`, `observability/lease_trace`, `network/api/jobs`), прибрати міст from_unix_nanos у store.
- Гейт Linux цифрами (`cargo gate`, RUSTUP_TOOLCHAIN=stable-x86_64-unknown-linux-gnu): **PASS 69.1s** — fmt 3.0 / ratio 0.5 (95.83%) / deny 5.8 PASS обидва графи / clippy 0.7 / lib 59.1 (643/0/1 ignored). Додатково `cargo check --lib --features enterprise,cloud,ml` чисто (oauth2_pending під enterprise). Чесно про флакі: один прогін гейту впав на pre-existing global-metrics `galaxy_pricing_oracle` (642/1, поодинці зелений, клас відомий з банди 1), повторний повний гейт PASS. Windows-збірка НЕ перевірялась; SubQ MSYS2 канон дослівно: `export PATH="/c/Users/plati/.cargo/bin:$HOME/.cargo/bin:/ucrt64/bin:/usr/bin:$PATH"; unset RUSTUP_TOOLCHAIN; export K8S_OPENAPI_ENABLED_VERSION=1.28; cd /s/rust/poolAI; cargo gate`.

## Chrono→jiff банда 1 2026-12-19 (Muse Linux): центральний time-модуль + ui-крейти чисті
- Інвентаризація (rg `chrono::|use chrono`, src+crates+tests+benches): було **229 рядків / 110 файлів** (deny-коментар «~85 місць» занижував: 85 — це були файли лише src/). Паттерни: `Utc::now` ~51, `DateTime<Utc>` у публічних полях ~25+, `Duration::seconds/minutes/hours/days` ~32, `parse_from_rfc3339` 5, `SecondsFormat::Secs` 4, `with_ymd_and_hms` у тестах. Прямі залежності chrono: poolai, poolai-ui-core, poolai-ui-wasm, poolai-solana-adapter.
- **Форматний контракт (перевірено емпірично проти chrono 0.4.45):** chrono serde `DateTime<Utc>` = `2024-06-13T12:00:00.100Z` (fraction групується 3/6/9 цифр), jiff serde трімить до `.1` — НЕ байт-ідентично; chrono `to_rfc3339()` = `...+00:00`, jiff Display = `...Z`. Тому центральний модуль `crates/poolai-ui-core/src/time.rs` (ре-експорт `crate::core::time` у main): `UtcTimestamp=jiff::Timestamp`, `now/now_unix_secs/parse_rfc3339/from_unix_secs`, `format_rfc3339` (=chrono to_rfc3339), `format_rfc3339_secs_z` (=SecondsFormat::Secs+Z), `format_utc_display/format_hms_utc`, serde-модуль `serde_rfc3339_z` (+`::option`) байт-в-байт як chrono serde. **Правило наступних банд: мігровані поля — тільки через цей serde-модуль, не derive на сирому Timestamp.** +4 тести форматів (вкл. `.100`, offset-парсинг, legacy-рядки chrono).
- Мігровано цим зрізом (12 файлів повністю чисті від chrono): poolai-ui-core `format/lease/pricing/ml` (lease_state тепер бере `UtcTimestamp`), poolai-ui-wasm весь, main string/secs-only: `services/chat_completion_service` (4× timestamp), `services/system_service`, `raid/raft` (2×), `network/api/grid`, `grid/galaxy_verification_replay`, біни `poolai_speed_index`+`poolai_rust_diagnostics`. chrono прибрано з Cargo.toml ui-core і ui-wasm, додано `jiff 1` (default-features=false, std+serde — без tzdb, тільки UTC). Лишилось: **206 рядків / 98 файлів**, прямі chrono-залежності: poolai + poolai-solana-adapter; deny ignore RUSTSEC-2026-0543 лишається до останньої банди.
- **Наступні банди (по одній, ≤10 задач, один коміт):** (2) core-типи: `core/state`, `core/user_manager`, `core/discovery_types`, `core/model_interface`, `core/error`, `core/oauth2_pending` — поля на `UtcTimestamp`+serde-модуль, споживачі `Utc::now()` у цих файлах; (3) job: `job/types` (deadline/created_at/lease_*), `job/store`, `job/lease_*`, `observability/lease_trace` — lease-логіка на SignedDuration, wire jobs API незмінний; (4) raid: `raid/mod`, `raid/protocol`, `raid/events`, `raid/manifest`, `raid/client`, `raid/replication`, `raid/burst_raid`, `raid/circuit_breaker`, `services/raid_*`, `network/api/raid`; (5) runtime/pool/vm/libs/rewards: `runtime/*`, `pool/*`, `vm/*`, `libs/*`, `rewards/mod`; (6) enterprise+grid+services решта (`enterprise/security` SAML-парсинг окремо уважно, `enterprise/monitoring`, `grid/dispatch`); (7) tests/benches + poolai-solana-adapter, прибрати chrono з Cargo.toml poolai, зняти deny ignore, `cargo deny` обидва графи без ignore.
- Гейт Linux цифрами (`cargo gate`, RUSTUP_TOOLCHAIN=stable-x86_64-unknown-linux-gnu): **PASS 66.0s** — fmt 2.3 / ratio 0.6 (95.82%, підлога 95% ✅) / deny 4.0 PASS обидва графи (jiff ліцензії ок) / clippy 0.6 / lib-тести 58.6 (643/0/1 ignored). ui-core lib 340/340 (вкл. 4 нові time), ui-wasm lib 12/12. Чесно про флакі: два попередні прогони гейту падали на різних global-metrics тестах (galaxy_locality egress, galaxy_pricing_oracle) при дефолтному паралелізмі; поодинці і `--test-threads=2` (643/0) зелені — pre-existing клас, не ця банда. Хеші — у звіті банди; SubQ Windows: MSYS2 канон дослівно `export PATH="/c/Users/plati/.cargo/bin:$HOME/.cargo/bin:/ucrt64/bin:/usr/bin:$PATH"; unset RUSTUP_TOOLCHAIN; export K8S_OPENAPI_ENABLED_VERSION=1.28; cd /s/rust/poolAI; cargo gate`. Windows-збірка цією бандою НЕ перевірялась.

## Захист 2026-12-19 (Muse Linux): `deny.toml` + cargo-deny у гейті — deny більше не SKIP
- Нова політика `deny.toml` за зразком GSV kit (`GSV/deny.toml`, per-graph): `[graph]` targets `x86_64-pc-windows-gnu` + `x86_64-unknown-linux-gnu`, all-features OFF (графи = default-збірка `default = []`, як реально компілюється; optional-графи jwt/https/raft/cloud-sdk покриває CI). Licenses allow: MIT, Apache-2.0, BSD-3-Clause, 0BSD, BSL-1.0, Unlicense, Zlib, Unicode-3.0 (ISC з GSV-списку прибрано: жоден граф poolAI її не зустрічає, cargo-deny попереджав license-not-encountered на обох триплетах — наперед не дозволяємо). Bans: `multiple-versions = "warn"` (8 дублів на граф: base64, block-buffer, cpufeatures, crypto-common, digest, getrandom, sha2, syn — сигнал, не фейл) + deny `openssl`/`openssl-sys` tripwire (TLS тут rustls; openssl у lock лише за optional deps, default-граф його не тягне; vendored OpenSSL на боксі власника потребував би perl/NASM).
- Advisories: єдиний ignore — **RUSTSEC-2026-0543 chrono unmaintained** (усі версії, безпечного апгрейду нема; це не вразливість, CVE на 0.4.45 нема). chrono 0.4.45 — пряма залежність poolai + poolai-ui-core, ~85 місць `chrono::` у src/ (timestamps, serde wire-формати), тож заміна в цій банді = широкий ризиковий рефактор без безпекового виграшу. **План міграції (окрема банда):** оцінити `time` 0.3 (уже в lock транзитивно) vs `jiff` (обидва — рекомендовані RUSTSEC альтернативи), інвентаризувати call sites, зберегти serde-формати байт-в-байт (контрактні тести на wire), прибрати chrono і цей ignore. Будь-який НОВИЙ advisory гейт валить.
- Гейт: `src/bin/poolai_gate.rs` deny-крок тепер per-graph колектор як у GSV — `cargo deny --target <triple> check licenses bans advisories` для обох графів, фейл будь-якого = фейл кроку (обидва ганяються, щоб один прогін показував всю картину); SKIP лишився тільки чесний: нема бінарника cargo-deny / `--skip-deny` / `--quick`. +1 юніт-тест (5/5 `cargo test --bin poolai-gate`). Одна команда як була: `cargo gate`.
- Гейт Linux цифрами (ця VM, `RUSTUP_TOOLCHAIN=stable-x86_64-unknown-linux-gnu`, cargo-deny 0.20.2): **PASS 181.0s** — fmt 3.5 / ratio 3.4 (95.82%, підлога 95% ✅, stretch 96% ще ні) / **deny 5.1 PASS, 2 графи ok, не SKIP** (advisories+bans+licenses ok на windows-gnu і linux-gnu; попередження тільки duplicate-warn) / clippy 55.3 / lib-тести 113.7 (643/0/1 ignored, прогін 60.1s). Після фінальної правки allowlist (мінус ISC) обидва deny-графи перегнано окремо — ok/ok, license-not-encountered зник.
- **SubQ під Windows (MSYS2, канон дослівно):** `export PATH="/c/Users/plati/.cargo/bin:$HOME/.cargo/bin:/ucrt64/bin:/usr/bin:$PATH"; unset RUSTUP_TOOLCHAIN; export K8S_OPENAPI_ENABLED_VERSION=1.28; cd /s/rust/poolAI; cargo gate` — потрібен встановлений cargo-deny (`cargo install cargo-deny`), інакше deny чесно SKIP і це НЕ повне приймання цієї банди. Windows-збірка цією бандою НЕ перевірялась (windows-gnu граф перевірено тільки cargo-deny аналізом з Linux).
- Лишилось: Windows-гейт SubQ з cargo-deny; chrono-міграція окремою бандою (план вище); CI advisories/deny job — ще не додано (локальний гейт уже hard); duplicate-warn розбір — за бажанням власника, не блокує.

## Gate-автоматизація 2026-12-18 (Muse Linux): `cargo gate`
- Одна команда локального гейту наявним механізмом проєкту (Rust bin + alias, як `test-ci`): `cargo gate` = fmt `--check` → ratio (`poolai-loc-audit --min-ratio 0.95`, тверда підлога 95%, stretch 96% advisory у звіті; вивід у `target/gate-rust-ratio.json`, щоб гейт не бруднив треканий `docs/development/rust_ratio.json`) → deny → clippy `--all-targets -D warnings` → `cargo test --lib`. Порядок cheap-first, fail-fast (`--keep-going` є), таймінг кожного кроку, підсумок PASS/FAIL/SKIP, exit ≠ 0 при фейлі (2 — usage). `--quick` = fmt+ratio+clippy без тестів/deny. `--test-ci` замінює lib-тести повною матрицею `cargo test-ci` — опція є, локально цією бандою НЕ ганялась (вердикт CI, owner policy 2026-11-18); `--quick --test-ci` разом = usage-помилка. Код: `src/bin/poolai_gate.rs` (+4 юніт-тести, `cargo test --bin poolai-gate`), `[[bin]] poolai-gate` у Cargo.toml, alias `gate` у `.cargo/config.toml` поруч із `test-ci`/`test-raft-ci` (їх не чіпав).
- Deny чесно SKIP: `deny.toml` у репо нема (політика — рішення власника, окремий пункт у SECURITY-банді нижче), тож крок каже SKIP з причиною, не фейковий PASS. З'явиться `deny.toml` — крок сам почне ганяти `cargo deny check licenses bans advisories` (нема бінарника cargo-deny = теж SKIP). Ratio тут не in-process (аудит живе тільки в біні на 4.2k рядків) — теплий прогін 0.5s, холодний лінк біна платить один раз і гріє лібу для test-кроку. Головний дубль канону: clippy і test компілюють ті самі цілі різними драйверами/профілями — не лікується без зміни канону, тільки теплий `target/` + `--quick` на ітераціях. Профілі збірки не мінялись.
- Гейт Linux цифрами (ця VM): `--quick` PASS 64.4s (fmt 3.2 / ratio 2.2, 95.79% підлога ✅ stretch 96% ще ні / clippy 58.9 холодний), повний локальний PASS 123.4s (fmt 3.0 / ratio 0.5 / deny SKIP нема deny.toml / clippy 0.6 теплий / lib-тести 119.3, з них сам прогін 643/0/1 ignored за 59.4s). `K8S_OPENAPI_ENABLED_VERSION=1.28` gate підставляє дочірнім cargo, якщо не задано; решта env недоторкана.
- **SubQ під Windows (MSYS2, канон):** `export PATH="/c/Users/plati/.cargo/bin:$HOME/.cargo/bin:/ucrt64/bin:/usr/bin:$PATH"; unset RUSTUP_TOOLCHAIN; export K8S_OPENAPI_ENABLED_VERSION=1.28; cd /s/rust/poolAI; cargo gate` — одна команда замість fmt/clippy/check вручну; повний `cargo test-ci` як і раніше тільки CI (або `cargo gate --test-ci` на машині, де це дозволено). Ризик Windows той самий, що в GSV: test-крок релінкує біни, запущений `poolai-gate.exe` залочений — у нормі зовнішній `cargo run` щойно зібрав його з тих самих сорсів (перелінку нема), правки посеред гейту можуть дати locked-exe помилку — перезапустити. Windows-збірка цією бандою НЕ перевірялась.
- Лишилось: Windows-гейт SubQ; `deny.toml`/CI advisories — owner-банда (gate підхопить автоматично); clippy свідомо не розширено до `--workspace` (канон root package; розширення може підняти нові warnings у crates — окреме рішення).

## 🔴 ПРИЙМАННЯ 2026-12-18 — Muse (Linux) → SubQ (Windows S:/rust)

Власник скаже: **«продовжуй згідно планів»** — це і є інструкція прийняти цю гілку.
Автор роботи нижче: **Muse у Linux** (2026-12-18), Windows-збірка НЕ перевірялась — її перевіряє **SubQ під Windows**.

- **Гілка:** `linux-port` поверх `main`; пуш у GitHub заблокований, доки власник не вибере репозиторії для GitHub App (403 Resource not accessible by integration). Коли гілка з'явиться на remote — `git fetch origin && git checkout linux-port`.
- **Коміти Muse (від бази до HEAD, без цього handoff-коміту):**
  - `f8a2a20` UIX-8.8: galaxy_horizon_bands_02 required-features test-utils,prometheus (63 помилки clippy)
  - `402c76f` спільний env/global-state лок lib-тестів, RAII EnvGuard
  - `fc01113` міграція 44 інтеграційних ENV_LOCK на спільний лок
  - `6513fa6` README + анімовані SVG + SECURITY.md
- **Що зроблено:** blocking CI clippy no-features знову зелений; флакі env-тестів убито спільним локом (fn-local static ENV_LOCK ніколи не синхронізував); README чесний про dev-only дефолтну збірку.
- **Безпека (банда 2026-12-18, окремий коміт поверх `a4152e0`):** `/raft/*` shared-secret auth (`POOLAI_RAFT_SECRET` → header `x-poolai-raft-secret`, constant-time, 401; транспорт шле секрет; без секрету — dev-сумісний open + гучний startup warn, harness не ламається); паролі — salted PBKDF2-HMAC-SHA256 210k (тільки наявні `hmac`/`sha2`/`rand`, без нових залежностей), legacy `sha256$`/plaintext верифікуються й апгрейдяться при логіні, порівняння constant-time; TLS: https enabled + невалідна політика/сертифікати = fail-closed exit, HTTP-fallback лише за явним `POOLAI_TLS_ALLOW_HTTP_FALLBACK=1`. Глобальний auth-middleware свідомо НЕ додано (зламав би UI shell/login/health/discovery) — per-route write-auth лишається owner-paced, див. SECURITY.md п.1. Плюс 4 pre-existing clippy warnings у `tests/raft_integration.rs`.
- **Гейт на Linux (Muse):** fmt чисто, clippy 0 (no-features і jwt,https), lib 641/0 стабільно на --test-threads=2 і =4, bands_02 93/93, OpenAPI gap 0, vision-sync rev 514 ok, ratio 95.78%. Security-банда: fmt чисто, clippy `--all-targets --features raft,https,jwt,test-utils -D warnings` 0 (лише pre-existing manifest-warning `urlencoding`), lib 643/0/1 ignored, raft_auth 2/2 + raft_wire 3/3, ratio 95.78%.
- **Ризики саме Windows-збірки:** повний cargo test-ci вердикт тільки CI (270 тест-файлів, локально не ганявся); UX-3 CI для закриття UIX-8.8; Windows MSYS2 гейт обов'язковий.
- **Наступні банди за планом:** CI test-ci + UX-3; ~30 іменованих не-ENV локів у тестах; безпека owner-банди лишилось: per-route write-auth покриття / глобальний auth-middleware (рішення власника, SECURITY.md п.1), argon2 + persistent user store, rate-limit wiring, deny.toml/CI advisories; openraft міграція — рішення власника. Власнику для кластера: задати `POOLAI_RAFT_SECRET` на всіх членах.

**Кроки приймання SubQ (MSYS2 bash, канон):**
```bash
export PATH="/c/Users/plati/.cargo/bin:$HOME/.cargo/bin:/ucrt64/bin:/usr/bin:$PATH"
unset RUSTUP_TOOLCHAIN  # rust-toolchain.toml пінить stable-x86_64-pc-windows-gnu; ${USER} в MSYS порожній
cd /s/rust/poolAI
git fetch origin && git checkout linux-port && git status -sb
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
# ratio: канонічний loc-audit проєкту/GSV --stretch-96, де він є
git checkout main && git merge --no-ff linux-port
git push origin main && git branch -d linux-port && git push origin --delete linux-port
```

**Критерії готовності приймання:** MSYS2-гейт зелений на Windows, merge у базову гілку, гілку `linux-port` видалено локально й на remote, цей handoff оновлено одним рядком про merge (дата, merge-коміт). Якщо гейт червоний — не мерджити, зафіксувати першу помилку тут і окремою бандою фіксити; Windows-гілки коду не переписувати заради Linux.
**Не чіпати без власника:** RS27-5 рішення, owner-gate проєкти, секрети/`.env*`/`data/*`, `git add -A` заборонено.

---

> **Екосистемний канон (2026-11-17):** [`../../../GSV/docs/gsv/GSV_ECOSYSTEM_SYMBIOSIS.md`](../../../GSV/docs/gsv/GSV_ECOSYSTEM_SYMBIOSIS.md) — GSV «тато» (операційний план) · poolAI «мама» (FM/management план); повний стан усіх 17 дерев, дублі poolAI↔GSV, адаптований план розвантаження poolAI (P0–P4), протокол пошуку зламаних функцій/дублів. До P1-owner-go poolAI-trunk не рухати; лише вказівник тут.

**Оновлено:** 2026-12-02 (UIX-6.1..6.7 read-only `/ui/*` complete · UIX-6.5..6.7 `b0ed5b9d4` · GSV ticket `t-1796175536773089600`)

**UIX-6 read-only UI (2026-12-01/02):** `/ui/jobs`, `/ui/memory`, `/ui/discovery`, `/ui/rewards`, `/ui/ops`, `/ui/instances`, `/ui/topology`, `/ui/grid`; no write ops; no `enterprise`; `/grid/pricing` not polled without `task_profile`,`model_profile`,`unit_key`. Plan `docs/development/POOLAI_UI_EXISTING_FEATURES_PLAN_2026-12-01.md`. Owner-gated remainder: write-op parity, `enterprise`, `ai_ml`/`raft_rpc`.

**Оновлено (історичне):** 2026-08-17 (GSV kit band 127 ✅ · vision canon `docs/vision/` · band 126 ✅ · FM §5.12 0 open · horizon band 128)

**GSV steady-state reconciliation (2026-12-02):** GSV global canon + `STEADY_STATE_HANDOFF_2026-11-30` + plan register override stale poolAI band/queue claims below. poolAI operational queue = `docs/catalog/FUNCTION_MANAGEMENT.md` §5.12 + GSV board `gsv_tickets`; no implicit continuation; no `:8091`; no `git add -A`; full `cargo test-ci` = CI.

**PoolAI UI full handoff (2026-12-02):** `docs/development/POOLAI_UI_FULL_INTERFACE_2026-12-02.md` + `docs/development/POOLAI_UI_HANDOFF_DRAIN_2026-12-02.md`. UIX-6 read-only complete; UIX-8.1 no-404 + `enterprise` slice `f4678fbc3`; UIX-8.2 re-scoped no-write-on-read-only; **UIX-8.2a done** (jobs write auth: `RequireWriteJobs` extractor, `write:jobs`/`write:all`, OpenAPI security + 401/403, worker `POOLAI_WORKER_TOKEN`); **UIX-8.2b done** (role-aware write forms on `/ui/admin/jobs`, existing APIs only); **UIX-8.3 done** (`/ui/memory` register-shard form on the existing POST); **UIX-8.4 done** (`POST /rewards` `write:all` + admin award form + OpenAPI); **UIX-8.5 done** (`/ui/admin/ai-ml` honest disabled/live); **UIX-8.7 done** (role-aware nav, EN/UK patch, a11y); **UIX-8.6 done** (Raft node startup wiring behind `raft` + `POOLAI_RAFT_*`, `/raft/*` merged only with an attached node; `cargo test-raft-ci` green). Remaining: UIX-8.8 (full gate). GSV `docs/gsv/reports/POOLAI_UI_FULL_HANDOFF_2026-12-02.md`. No full-interface claim.

**P6.2 collapse (2026-12-15):** 103 galaxy_horizon ceremony suites merged assert-preserving (verbatim `mod` blocks) into `tests/galaxy_horizon_bands_01.rs` (10) + `tests/galaxy_horizon_bands_02.rs` (93); 24 env-mutating suites stay separate. `[[test]]` entries of merged files removed from `Cargo.toml`; `file_list.csv` + `docs/vision/` regenerated (rev 510); FM `MODULE-P62-COLLAPSE` added and historical rows remapped to `galaxy_horizon_bands_0X::<old stem>`. Local green: bands_01 10/10 and bands_02 93/93 with `test-ci` features + `--test-threads=1`. Full `cargo test-ci` verdict remains CI.

**GSV:** код і **shared VDT kit** — **`S:\rust\GSV`**. У PoolAI лишився вказівник [`GSV/README.md`](../../GSV/README.md), `.cursor/rules/gsv-kit-pointer.mdc`, і vision-канон [`docs/vision/`](../vision/README.md). Drain — відкрити `S:\rust\GSV` (або `gsv.code-workspace`) → `абракадабра` → AskQuestion.

**Наступна сесія:** **`абракадабра`** з workspace GSV — див. **канон у [AGENTS.md](../../AGENTS.md)** і `S:/rust/GSV/docs/NEXT_SESSION_PROMPT.md`.
**Коротко:** AskQuestion продукт → S0 диск/clean → project scan (**warnings first**) → drain наступного band · Speeds + Rust → vision → **push + самарі в кінці**.

--- 

### 🔹 Канон воркфлоу для `абракадабра` (VDT-цикл)
**Джерело:** [AGENTS.md](../../AGENTS.md §100–113)

1. **S0:**
   - `df -h /s | tail -1` + `bash scripts/check_target_disk.sh` → `cargo clean` за потреби.
   - `git fetch` → `git status -sb` → `git log -1 --oneline`.
   - Прочитати: `HANDOFF_NEW_SESSION.md` (кроки 1–12), **FM §5.1–§5.12**, `NEXT_SESSION_PROMPT.md`.
   - `cargo run --bin poolai-vision-sync -- --check`.

2. **Project scan (якщо §5.12 < 10 відкритих):**
   - **Warnings/diagnostics першими:** `rust_diagnostics.json` (`cargo run --bin poolai-rust-diagnostics -- --print`), clippy warnings, compile errors.
   - **Concept/roadmap/architect rows:** `rg "\- \[ \]" docs/development/NEXT_STEPS_ARCHITECT_*.md`, `docs/concept/POOLAI_GALAXY_GRID.md`, FM §5.1.
   - **Gaps:** `DOCS_LEGACY_AUDIT`, `OPENAPI_GAP_AUDIT`, `rg "TODO|FIXME" src/`.
   - **Результат:** Додати **10 PH-S*** у **FM §5.12** (нумерація N+1 від останнього; колонка «Джерело»).

3. **Drain:** усі відкриті PH-S* (код → scope-тести; **без** mid-drain push).

4. **Vision close:**
   - FM §5.12 ✅ → HANDOFF + NEXT → `poolai-vision-sync` (manifest `revision++`).
   - FM/NEXT/INDEX rev = `manifest.revision` → `--check`.

5. **Test:**
   - `cargo fmt --all` → `cargo test-ci` → `bash bin/record-test-ci-speed.sh` + `bash bin/record-rust-diagnostics.sh`.

6. **Git (кінець сесії):**
   - Один commit (код + `docs/vision/*` + speed/diagnostics JSON + FM/HANDOFF/NEXT).
   - **`git push origin main` + самарі** (обов'язково останній крок).

**⚠️ Правила:**
- Не `git add -A` (тільки файли спринту).
- Не `git commit --amend` після push без явного запиту.
- Не паралелити `cargo test-ci`.
- Warnings > 0 або errors > 0 → 1–3 PH-S* **на початок смуги** (Джерело: `rust_diagnostics` / lint code).
- Fallback-смуга: galaxy metrics stubs, wasm glue, stand smoke, concept wire, loc-audit, docs canon, vision sync, INDEX.

## Band 126 — GSV stand smoke + ops canon (PH-S1899…S1908, **✅**)

| Sprint | Фокус |
|--------|--------|
| **PH-S1899** | FM §5.107 band 126 (rows 1831–1840) + §5.12 header |
| **PH-S1900** | `gsv_http_stand_smoke` bin (`GSV/src/bin/gsv_http_stand_smoke.rs`; `--base-url`/`--json`; `SmokeCaseResult`/`SmokeReport`; 3 unit tests; `GSV/Cargo.toml` `[[bin]]`) |
| **PH-S1901** | Live smoke 48/48 (7 core + 15 vision + 6 SVG + 20 ui cards; check_ok vs check_json за наявністю `ok` поля) |
| **PH-S1902** | Contracts (`GSV/tests/gsv_stand_smoke_contracts.rs`, 6: vision ok-gate 15, struct-wire JSON 5, status 200 5, cards render, report shape, card-list↔registry parity) |
| **PH-S1903** | GSV docs canon (`GSV_SERVER.md` stand smoke; `GSV_BOXES.md`; GSV README; `GSV_TECH_ROADMAP.md` band 126) |
| **PH-S1904** | Ratio hold 96.87% (`gsv-loc-audit --stretch-96`; tests **230**; clippy 0; fmt clean) |
| **PH-S1905** | GSV vision docs canon (MEMORY/HANDOFF/NEXT/VISION band 126; rev 493; horizon band 127) |
| **PH-S1906** | poolAI vision parity (FM §5.107 + §5.12 header; `docs/vision/README.md`; poolAI HANDOFF/NEXT band 126) |
| **PH-S1907** | vision-sync rev 493 (manifest `revision++`; `poolai-vision-sync` → snapshot update; `--check` ok) |
| **PH-S1908** | Band close (Speeds/Rust panel; один commit; `git push` + самарі; `gsv-server` restart) |

**PH-S1899…S1908 ✅ (2026-08-16):** GSV stand smoke + ops canon — `gsv_http_stand_smoke`
bin: 48 live checks (7 core + 15 vision ok-gate + 6 SVG status + 20 ui cards), `--base-url`
(default `http://127.0.0.1:9999`, env `GSV_BASE_URL`) + `--json`, gates `check_ok`/`check_json`/
`check_status`/`check_card`, exit 1 on FAIL, 3 unit tests; contracts 6; docs canon
`GSV_SERVER.md`/`GSV_BOXES.md`/GSV README/`GSV_TECH_ROADMAP.md` + GSV MEMORY/HANDOFF/NEXT/VISION;
FM §5.107 rows ✅ + §5.12 header (0 open, rev 493); poolAI vision README/HANDOFF/NEXT parity;
ratio **96.87%** (rust 11176 / product 11537, gate ≥95% ✅, stretch ≥96% ✅); tests **230**
(102 lib + 3 stand-smoke bin + 8 omni + 7 ratio + 32 server + 6 stand-smoke contracts + 12 ui +
8 update + 52 vision), clippy **0**, fmt clean; vision rev **494**. Horizon: band 127.

## Band 124 — GPULimits admin/ops glue (PH-S1879…S1888, **🔜**)

| Sprint | Фокус |
|--------|--------|
| **PH-S1879** | `gpu_limits_admin_ops_depth` ui-core module (`gpu_limits_admin_ops_depth.rs`; depth enum + criteria registry, 10) |
| **PH-S1880** | Store-wire slice glue (`gpu_limits_store_wire_json`; `#gpu-limits-store-badge` dashboard strip reads `GET /api/v1/gpu-limits`) |
| **PH-S1881** | HTML contracts (`gpu_limits_admin_ops_integration`; dashboard markers + i18n `admin.gpuLimits.*`) |
| **PH-S1882** | `VERIFY_GPU_LIMITS_ADMIN_OPS` + quick `--gpu-limits-admin-ops` (`verify-dev-stand` gate; `bin/run-poolai.sh`) |
| **PH-S1883** | Stand smoke export shape band 124 (`gpu_limits_admin_ops_band124_export_shape_ph_s1883`) |
| **PH-S1884** | `poolai-loc-audit --gpu-limits-admin-ops` (`rust_ratio.json` fields) |
| **PH-S1885** | Docs `GPU_LIMITS_ADMIN_OPS.md` + canon (RUN_LOCAL/INDEX/HANDOFF/NEXT) |
| **PH-S1886** | vision-sync --check (drift gate green) |
| **PH-S1887** | Ratio hold advisory (`--gpu-limits-admin-ops --advisory --min-ratio 0.95`) |
| **PH-S1888** | GPULimits admin/ops band close (`galaxy_horizon_bands_02::galaxy_horizon_s1879_integration`; FM §5.105; HANDOFF/NEXT band 125) |

**PH-S1879…S1888 🔜 (2026-08-11):** enterprise phase H «GPU admission + worker limits
(single-host)». Pattern mirror: band 104 `ratio96_admin_ops_depth`. `gpu_limits_admin_ops_depth.rs`
(enum `None..FullBand124`, 10 criteria, 10 cases, `FM_BAND124_ROWS`, `depth_stub`);
`#gpu-limits-store-badge` + `loadGpuLimitsStoreWire` + `refreshGpuLimits` in
`src/ui/admin/dashboard.rs` (reads `GET /api/v1/gpu-limits`); i18n `admin.gpuLimits.*`
EN/UK in `crates/poolai-ui-core/src/i18n.rs`; `tests/gpu_limits_admin_ops_integration.rs`;
`bin/verify-dev-stand.sh` `VERIFY_GPU_LIMITS_ADMIN_OPS` + `bin/run-poolai.sh
--gpu-limits-admin-ops`; `gpu_limits_admin_ops_band124_export_shape_ph_s1883` stand smoke;
`poolai-loc-audit --gpu-limits-admin-ops`; `GPU_LIMITS_ADMIN_OPS.md` band-124 canon.
Band-close test: `tests/galaxy_horizon_bands_02::galaxy_horizon_s1879_integration.rs`.

## Band 123 — GPULimits API contracts (PH-S1869…S1878, **✅**)

| Sprint | Фокус |
|--------|--------|
| **PH-S1869** | `gpu_limits_api_depth` ui-core module (`gpu_limits_api_depth.rs`; depth enum + criteria registry, 10) |
| **PH-S1870** | `gpu-limits` HTTP route (`src/network/api/system.rs`; `GET /api/v1/gpu-limits` → durable store wire shape) |
| **PH-S1871** | API contracts (`gpu_limits_api_contracts_integration`; 200 + wire markers) |
| **PH-S1872** | `VERIFY_GPU_LIMITS_API` + quick `--gpu-limits-api` (`verify-dev-stand` gate; `bin/run-poolai.sh`) |
| **PH-S1873** | Stand smoke export shape band 123 (`gpu_limits_api_band123_export_shape_ph_s1869`) |
| **PH-S1874** | `poolai-loc-audit --gpu-limits-api` (`rust_ratio.json` fields) |
| **PH-S1875** | Docs `GPU_LIMITS.md` + canon (RUN_LOCAL/INDEX/HANDOFF/NEXT) |
| **PH-S1876** | vision-sync --check (drift gate green) |
| **PH-S1877** | Ratio hold advisory (`--gpu-limits-api --advisory --min-ratio 0.95`) |
| **PH-S1878** | GPULimits API band close (`galaxy_horizon_bands_02::galaxy_horizon_s1869_integration`; FM §5.104; HANDOFF/NEXT band 124) |

**PH-S1869…S1878 ✅ (2026-08-11):** enterprise phase H «GPU admission + worker limits
(single-host)». Pattern mirror: band 122 `gpu_limits_depth`. `gpu_limits_api_depth.rs`
(enum `None..FullBand123`, 3 slices, 10 criteria, 10 cases, `FM_BAND123_ROWS`,
`depth_stub`); `GET /api/v1/gpu-limits` in `src/network/api/system.rs`
(`gpu_limits_store_wire_json`); `tests/gpu_limits_api_contracts_integration.rs`;
`bin/verify-dev-stand.sh` `VERIFY_GPU_LIMITS_API` + `bin/run-poolai.sh
--gpu-limits-api`; `gpu_limits_api_band123_export_shape_ph_s1869` stand smoke;
`poolai-loc-audit --gpu-limits-api`; `GPU_LIMITS.md` band-123 canon. Band-close test:
`tests/galaxy_horizon_bands_02::galaxy_horizon_s1869_integration.rs`.

## Band 122 — GPULimits store/wire (PH-S1859…S1868, **✅**)

| Sprint | Фокус |
|--------|--------|
| **PH-S1859** | `gpu_limits_depth` ui-core module (`gpu_limits_depth.rs`; depth enum + criteria registry, 10) |
| **PH-S1860** | Store/wire slice (`gpu_limits_store.rs`; durable `docs/development/gpu_limits.json`) |
| **PH-S1861** | API contracts (`gpu_limits_integration`; store roundtrip + wire shape markers) |
| **PH-S1862** | `VERIFY_GPU_LIMITS` + quick `--gpu-limits` (`verify-dev-stand` gate; `bin/run-poolai.sh`) |
| **PH-S1863** | Stand smoke export shape band 122 (`gpu_limits_band122_export_shape_ph_s1859`) |
| **PH-S1864** | `poolai-loc-audit --gpu-limits` (`rust_ratio.json` fields) |
| **PH-S1865** | Docs `GPU_LIMITS.md` + canon (RUN_LOCAL/INDEX/HANDOFF/NEXT) |
| **PH-S1866** | vision-sync --check (drift gate green) |
| **PH-S1867** | Ratio hold advisory (`--gpu-limits --advisory --min-ratio 0.95`) |
| **PH-S1868** | GPULimits band close (`galaxy_horizon_bands_02::galaxy_horizon_s1859_integration`; FM §5.103; HANDOFF/NEXT band 123) |

**PH-S1859…S1868 ✅ (2026-08-11):** enterprise phase H «GPU admission + worker limits
(single-host)». Pattern mirror: band 107 `RATIO96_DOCS_CANON`. `gpu_limits_depth.rs`
(enum `None..FullBand122`, 3 slices, 10 criteria, 10 cases, `FM_BAND122_ROWS`,
`depth_stub`); `gpu_limits_store.rs` (load/save/wire, `GpuLimitsStoreState`,
`admission_active`); `tests/gpu_limits_integration.rs`; `bin/verify-dev-stand.sh`
`VERIFY_GPU_LIMITS` + `bin/run-poolai.sh --gpu-limits`;
`gpu_limits_band122_export_shape_ph_s1859` stand smoke; `poolai-loc-audit
--gpu-limits`; `GPU_LIMITS.md` + `gpu_limits.json`. Band-close test:
`tests/galaxy_horizon_bands_02::galaxy_horizon_s1859_integration.rs`.

## Band 110 — GSV vision map UI (PH-S1739…S1748, **✅**)

| Sprint | Фокус |
|--------|--------|
| **PH-S1739** | Vision map wire (`map_report`/`wire_map`; `GET /api/vision/map` — layers L0..L5 z-sorted + `node_count`/`edges_from` + `edge_kinds` tally) |
| **PH-S1740** | vision.svg port (`GSV/ui/vision.svg` + `GET /assets/vision.svg` `image/svg+xml`; audit Ignored, ratio-neutral) |
| **PH-S1741** | Vision Map UI card (`ui/index.html`: layer chips + edge kinds + svg link) |
| **PH-S1742** | Vision map contracts (`tests/gsv_vision_contracts.rs`, **10**) |
| **PH-S1743** | Feed status filter (`GET /api/vision/feed?status=closed\|open\|all`) |
| **PH-S1744** | GSV vision docs canon (`VISION.md`; `GSV_MIGRATION.md` rows ✅; MEMORY band 110) |
| **PH-S1745** | poolAI vision parity (`docs/vision/README.md` band 110; `GSV_TECH_ROADMAP.md` band 110) |
| **PH-S1746** | Ratio hold advisory (`gsv-loc-audit --min-ratio 0.95 --advisory` **96.01%** ✅ + poolAI ratio96 advisory hold 95.02%) |
| **PH-S1747** | vision-sync close (`gsv-vision-sync` refresh + `poolai-vision-sync` rev **461**) |
| **PH-S1748** | Band close (ratio hold ≥95%; fmt/clippy/test; docs canon; push) |

**PH-S1739…S1748 ✅ (2026-08-05):** Vision map UI: `boxes/vision.rs` `map_report`/`wire_map` →
`GET /api/vision/map` (rev 461, 1218 nodes, 535 edges, layers L0..L5 z-sorted: L0:4 L1:253 L2:156
L3:679 L4:124 L5:2; edge kinds: catalog/concept-ref/crate/implements/mirror/queue/session-tracks/
sprint-scope/wire/workspace); `GSV/ui/vision.svg` порт + `GET /assets/vision.svg`; Vision Map card;
`GET /api/vision/feed?status=`; contracts **106** (55 unit + 18 omni + 8 server + 8 update + 7 ratio +
10 vision), clippy **0**, fmt clean. Ratio: GSV **96.01%** (rust 5411 / product 5636, gate ≥95% ✅) +
poolAI **95.02%** advisory hold. Vision rev **461**.

## Band 111 — GSV sprint-map + doc-preview (PH-S1749…S1758, **✅**)

| Sprint | Фокус |
|--------|--------|
| **PH-S1749** | Sprint-map wire (`sprint_map_report`/`wire_sprint_map`; `GET /api/vision/sprint-map` — sprint-scope/queue/session-tracks links + modules + kinds) |
| **PH-S1750** | Doc-preview wire (`doc_preview`/`wire_doc_preview`; `GET /api/vision/doc-preview?id=` — node + 1-hop neighbors) |
| **PH-S1751** | Sprint-map contracts (`tests/gsv_vision_contracts.rs`, **12**) |
| **PH-S1752** | Doc-preview contracts (`tests/gsv_vision_contracts.rs`, **14**) |
| **PH-S1753** | Sprint Map UI card (`ui/index.html`: modules/kinds/links) |
| **PH-S1754** | Doc Preview UI card (`ui/index.html`: node id input + out/in links + sections) |
| **PH-S1755** | GSV vision docs canon (`VISION.md`; MEMORY band 111; HANDOFF/NEXT band 111) |
| **PH-S1756** | poolAI vision parity (`GSV_MIGRATION.md` row 21 ✅; `docs/vision/README.md`; `GSV_TECH_ROADMAP.md` band 111) |
| **PH-S1757** | Ratio hold advisory (`gsv-loc-audit --min-ratio 0.95 --advisory` **95.77%** ✅ + poolAI ratio96 advisory hold 95.02%) |
| **PH-S1758** | Band close (ratio hold ≥95%; fmt/clippy/test; docs canon; vision-sync; push) |

**PH-S1749…S1758 ✅ (2026-08-05):** Sprint map + doc-preview: `GET /api/vision/sprint-map`
(sprint-map live: rev 462, 266 links = 251 session-tracks + 13 sprint-scope + 2 queue, 8 modules,
3 kinds) та `GET /api/vision/doc-preview?id=` (galaxy_grid: 101 out / 3 in; missing node →
`ok:false` + error); Sprint Map + Doc Preview UI cards; contracts **113** (58 unit + 18 omni +
8 server + 8 update + 7 ratio + 14 vision), clippy **0**, fmt clean. Ratio: GSV **95.77%**
(rust 5862 / product 6121, gate ≥95% ✅) + poolAI **95.02%** advisory hold. Vision rev **462**.

## Band 112 — GSV vision auto-sync + sprint-queue planning (PH-S1759…S1768, **✅**)

| Sprint | Фокус |
|--------|--------|
| **PH-S1759** | Extensions mirror (`Extensions` struct + read/save/load/source; `gsv_extensions.json` snapshot; `wire_extensions` → `GET /api/vision/extensions`; `sync()`/`collect_drift`/bin include extensions) |
| **PH-S1760** | Vision auto-sync wire (`wire_sync` → `GET /api/vision/sync` — re-mirror + drift gate) |
| **PH-S1761** | Sprint-queue planning wire (`SprintQueueReport`/`wire_sprint_queue` → `GET /api/vision/sprint-queue` — entries ∪ active) |
| **PH-S1762** | Extensions contracts (`tests/gsv_vision_contracts.rs`, **17**) |
| **PH-S1763** | Sprint-queue contracts (sync endpoint + sprint-queue endpoint + real-workspace report, **19**) |
| **PH-S1764** | Vision Sync + Sprint Queue UI cards (`ui/index.html`: Resync button + drift status; next/active/open + planned) |
| **PH-S1765** | GSV vision docs canon (`VISION.md`; MEMORY band 112; HANDOFF/NEXT band 112) |
| **PH-S1766** | poolAI vision parity (`GSV_MIGRATION.md` rows ✅; `docs/vision/README.md`; `GSV_TECH_ROADMAP.md` band 112) |
| **PH-S1767** | Ratio hold advisory (`gsv-loc-audit --min-ratio 0.95 --advisory` **95.56%** ✅ + poolAI ratio96 advisory hold 95.02%) |
| **PH-S1768** | Band close (ratio hold ≥95%; fmt/clippy/test; docs canon; vision-sync; push) |

**PH-S1759…S1768 ✅ (2026-08-05):** Vision auto-sync + sprint-queue planning:
`GET /api/vision/extensions` (extension mirror: active_sprint PH-S1759, revision 310, ui_version 4,
37 planning scopes) + `gsv_extensions.json` snapshot; `GET /api/vision/sync` (re-mirror + `drift: []`);
`GET /api/vision/sprint-queue` (next PH-S1759 == active, open_count 0, planned = entries ∪ active);
Vision Sync (Resync button) + Sprint Queue UI cards; contracts **118** (58 unit + 8 omni + 7 ratio +
18 server + 8 update + 19 vision), clippy **0**, fmt clean. Ratio: GSV **95.56%**
(rust 6162 / product 6448, gate ≥95% ✅) + poolAI **95.02%** advisory hold. Vision rev **463**.

## Band 113 — GSV Galaxy UI: node search + interactive map (PH-S1769…S1778, **✅**)

| Sprint | Фокус |
|--------|--------|
| **PH-S1769** | Node search wire (`NodeSearchReport`/`node_search_report`/`wire_node_search` → `GET /api/vision/node-search?q=&layer=` — case-insensitive id/label/path/sections, top-N 25, layer-z-sorted, links_out/in tallies) |
| **PH-S1770** | Node search contracts (`tests/gsv_vision_contracts.rs`, **22**) |
| **PH-S1771** | Node-search endpoint contract (`tests/gsv_server_contracts.rs`, **19**) |
| **PH-S1772** | Inline SVG map card (Vision Map card embeds `assets/vision.svg` inline + chips/kinds) |
| **PH-S1773** | Layer filter + search UX (`ui/index.html`: clickable layer chips + node-search input + results → doc-preview deep-link) |
| **PH-S1774** | GSV vision docs canon (`VISION.md`; MEMORY band 113; HANDOFF/NEXT band 113) |
| **PH-S1775** | poolAI vision parity (`GSV_MIGRATION.md` rows ✅; `docs/vision/README.md`; `GSV_TECH_ROADMAP.md` band 113) |
| **PH-S1776** | Ratio hold advisory (`gsv-loc-audit --min-ratio 0.95 --advisory` **95.15%** ✅ + poolAI ratio96 advisory hold 95.02%) |
| **PH-S1777** | vision-sync close (`gsv-vision-sync` refresh + poolAI vision rev 465) |
| **PH-S1778** | Band close (ratio hold ≥95%; fmt/clippy/test; docs canon; vision-sync; push) |

**PH-S1769…S1778 ✅ (2026-08-05):** Galaxy UI node search + interactive map:
`GET /api/vision/node-search?q=&layer=` (case-insensitive id/label/path/sections, top-N 25,
layer-z-sorted, links_out/in tallies from edges); Vision Map card inline `assets/vision.svg` +
layer filter chips + search → doc-preview deep-link у `GSV/ui/index.html`; contracts **122**
(58 unit + 8 omni + 7 ratio + 19 server + 8 update + 22 vision), clippy **0**, fmt clean.
Ratio: GSV **95.15%** (rust 6360 / product 6684, gate ≥95% ✅) + poolAI **95.02%** advisory hold.
Vision rev **465**.

## Band 114 — GSV Sprint-board + progress UI (PH-S1779…S1788, **✅**)

| Sprint | Фокус |
|--------|--------|
| **PH-S1779** | Sprint-board wire (`SprintBoardReport`/`SprintBoardColumn`/`sprint_board_report`/`wire_sprint_board` → `GET /api/vision/sprint-board` — open/closed/planned columns + counts + `progress_pct` = closed/total) |
| **PH-S1780** | Progress wire (`SprintProgressReport`/`SprintLayerProgress`/`sprint_progress_report`/`wire_sprint_progress` → `GET /api/vision/sprint-progress` — status counts + per-layer `node_count`/`linked_count`, z-ascending) |
| **PH-S1781** | Sprint-board contracts (`tests/gsv_vision_contracts.rs`, **30**) |
| **PH-S1782** | Progress contracts (`tests/gsv_vision_contracts.rs` — layers match manifest, statuses sum, z-ordered, linked reflect queue, **38**) |
| **PH-S1783** | Endpoint contracts (`tests/gsv_server_contracts.rs` — sprint-board + sprint-progress ok + shape, **21**) |
| **PH-S1784** | Sprint Board card (`ui/index.html`: progress bar + open/closed/planned колонки-details, `bar()` helper) |
| **PH-S1785** | Sprint Progress card (`ui/index.html`: progress bar + per-layer таблиця nodes/linked) |
| **PH-S1786** | GSV vision docs canon (`VISION.md`; MEMORY band 114; HANDOFF/NEXT band 114) |
| **PH-S1787** | poolAI vision parity (`GSV_MIGRATION.md` rows ✅; `docs/vision/README.md`; `GSV_TECH_ROADMAP.md` band 114; FM §5.95) |
| **PH-S1788** | Band close (ratio hold ≥95%; fmt/clippy/test; docs canon; vision-sync; push) |

**PH-S1779…S1788 ✅ (2026-08-05):** GSV Sprint-board + progress UI:
`GET /api/vision/sprint-board` (open/closed/planned columns + `progress_pct` = closed/total)
та `GET /api/vision/sprint-progress` (status counts + per-layer `node_count`/`linked_count`
distribution, z-ascending); Sprint Board + Sprint Progress UI cards у `GSV/ui/index.html`
(progress bar + columns-details / per-layer таблиця); contracts **140**
(58 unit + 8 omni + 7 ratio + 21 server + 8 update + 38 vision), clippy **0**, fmt clean.
Ratio: GSV **95.02%** (rust 6832 / product 7190, gate ≥95% ✅) + poolAI **95.02%** advisory hold.
Vision rev **467**.

## Band 115 — GSV migration completion / legacy vision supersession (PH-S1789…S1798, **✅**)

| Sprint | Фокус |
|--------|--------|
| **PH-S1789** | Legacy parity audit (`GSV/docs/LEGACY_PARITY.md` — кожна legacy-панель → GSV endpoint+card / superseded / out-of-scope) |
| **PH-S1790** | Speeds wire (`SpeedIndexReport`/`SpeedIndexLatest`/`read_speed_index`/`save`/`load`/`wire_speed_index` → `GET /api/vision/speeds`, empty-tolerant, mirror `gsv_speed_index.json`) |
| **PH-S1791** | Rust diagnostics wire (`RustDiagnosticsReport`/`RustDiagLatest`/`read_rust_diagnostics`/`wire_rust_diagnostics` → `GET /api/vision/rust-diagnostics`, mirror `gsv_rust_diagnostics.json`) |
| **PH-S1792** | Contracts (`gsv_vision_contracts.rs` + `gsv_server_contracts.rs` — speeds/rust-diagnostics ok/shape/empty-tolerant) |
| **PH-S1793** | Speed Index + Rust Diagnostics UI cards (`ui/index.html`: present/empty states, latest metrics, top clippy codes) |
| **PH-S1794** | GSV_MIGRATION rows + roadmap (`GSV_MIGRATION.md` vision.js/css superseded; `GSV_TECH_ROADMAP.md` band 115) |
| **PH-S1795** | GSV vision docs canon (`VISION.md` speeds/rust-diagnostics API; MEMORY band 115; HANDOFF/NEXT band 115) |
| **PH-S1796** | poolAI vision parity (`docs/vision/README.md`; FM §5.12 §5.96; `GSV_TECH_ROADMAP.md` band 115; poolAI HANDOFF/NEXT band 115) |
| **PH-S1797** | Ratio hold advisory (`gsv-loc-audit --min-ratio 0.95 --advisory`) |
| **PH-S1798** | Band close (ratio hold ≥95%; fmt/clippy/test; docs canon; vision-sync rev 468; push) |

**PH-S1789…S1798 ✅ (2026-08-07):** GSV migration completion — legacy vision supersession:
`GET /api/vision/speeds` (speed index: latest test-CI wall/ok + bench median + history counts,
mirror `gsv_speed_index.json`, empty-tolerant) та `GET /api/vision/rust-diagnostics` (clippy
warnings/errors + top_codes + history count, mirror `gsv_rust_diagnostics.json`, empty-tolerant);
Speed Index + Rust Diagnostics UI cards у `GSV/ui/index.html`; parity audit
`GSV/docs/LEGACY_PARITY.md` (Speeds + Rust — єдині прогалини, закрито; `vision.js`/`vision.css`
superseded); contracts **150** (64 unit + 8 omni + 7 ratio + 23 server + 8 update + 40 vision),
clippy **0**, fmt clean. Ratio: GSV **95.04%** (rust 7303 / product 7684, gate ≥95% ✅) +
poolAI **95.04%** advisory hold. Vision rev **468**.

## Band 116 — GSV history charts / speed + rust analytics (PH-S1799…S1808, **✅**)

| Sprint | Фокус |
|--------|--------|
| **PH-S1799** | Scope + queue (`docs/catalog/FUNCTION_MANAGEMENT.md` §5.97 band 116 PH-S1799…S1808; `poolai-vision-sync` manifest 10 open) |
| **PH-S1800** | Speeds history wire (`SpeedTestCiRecord`/`SpeedBenchRecord` + `test_ci_history`/`bench_history` у `SpeedIndexReport`; `read_speed_index` carry arrays) |
| **PH-S1801** | Rust diagnostics history wire (`RustDiagRecord` + `history` у `RustDiagnosticsReport`) |
| **PH-S1802** | Contracts (`gsv_vision_contracts.rs` 20 → **23**: typed parse + SVG bars + empty state, `data_dir_of`) |
| **PH-S1803** | Speed history chart (`speed_index_chart_svg` → `GET /api/vision/speeds.svg` Rust SVG: test-CI wall bars green ok/red fail ≤24 + bench footer; `<img id="i-speed-chart">`) |
| **PH-S1804** | Rust history chart (`rust_diagnostics_chart_svg` → `GET /api/vision/rust-diagnostics.svg` warnings orange + errors red grouped bars + command footer; `<img id="i-rust-chart">`) |
| **PH-S1805** | Stand smoke + wasm defer (обидва SVG 200 `image/svg+xml`; `poolai-ui-wasm` defer row у `GSV_MIGRATION.md`) |
| **PH-S1806** | GSV vision docs canon (`GSV/docs/VISION.md` + band 116 section/endpoints; MEMORY band 116; HANDOFF/NEXT band 116) |
| **PH-S1807** | poolAI vision parity (`docs/vision/README.md` band 116; FM §5.12 §5.97; `GSV_TECH_ROADMAP.md` band 116; poolAI HANDOFF/NEXT band 116) |
| **PH-S1808** | Band close (ratio hold ≥95%; fmt/clippy/test; docs canon; vision-sync rev 469; push) |

**PH-S1799…S1808 ✅ (2026-08-07):** GSV history charts — speed + rust analytics:
`GET /api/vision/speeds.svg` (Rust-rendered SVG: test-CI wall bars green ok / red fail, ≤24 runs,
footer latest bench) та `GET /api/vision/rust-diagnostics.svg` (warnings orange + errors red
grouped bars, command footer); typed history (`SpeedTestCiRecord`/`SpeedBenchRecord`/
`RustDiagRecord` + `test_ci_history`/`bench_history`/`history`); `<img>` charts у Speed Index/
Rust Diagnostics cards у `GSV/ui/index.html`; `poolai-ui-wasm` defer (`GSV_MIGRATION.md`);
contracts **153** (67 unit + 8 omni + 7 ratio + 23 server + 8 update + 40 vision), clippy **0**,
fmt clean. Ratio: GSV **95.26%** (rust 7663 / product 8044, gate ≥95% ✅) + poolAI **95.04%**
advisory hold. Vision rev **469**.

## Band 117 — GSV legacy vision deactivation (PH-S1809…S1818, **✅**)

| Sprint | Фокус |
|--------|--------|
| **PH-S1809** | Scope + queue (`docs/catalog/FUNCTION_MANAGEMENT.md` §5.98 band 117 PH-S1809…S1818; `poolai-vision-sync` manifest 10 open, rev 469) |
| **PH-S1810** | Legacy index deactivation (`docs/vision/index.html` → minimal GSV pointer page, no `vision.js`/`vision.css` refs) |
| **PH-S1811** | Legacy JS/CSS deactivation (DEACTIVATED banner у `vision.js`/`vision.css`; deactivation note у `docs/vision/README.md`) |
| **PH-S1812** | Live link retarget (`poolai-vision-sync` feed links + GSV `vision.rs` sample links → `http://127.0.0.1:8891/#b-sprint-board`; RUN_LOCAL/GSV_SERVER/gsv README/SPEED_INDEX/RUST_DIAGNOSTICS → GSV) |
| **PH-S1813** | Legacy test retirement (`poolai_vision_sync.rs` unit ×4 + `galaxy_horizon_s1011/s1019/s1039` → deactivated pointer state; e2e `vision.spec.ts`/`a11y.spec.ts`; `VISION_MAP_BAND40_ROWS` markers) |
| **PH-S1814** | GSV parity docs (`LEGACY_PARITY.md` + `GSV_MIGRATION.md` band 117) |
| **PH-S1815** | GSV vision docs canon (`VISION.md`/`MEMORY.md`/HANDOFF/NEXT band 117) |
| **PH-S1816** | poolAI vision parity (`docs/vision/README.md`; FM §5.12 §5.98; `GSV_TECH_ROADMAP.md` band 117; poolAI HANDOFF/NEXT band 117) |
| **PH-S1817** | Ratio + rev prep (ratio hold advisory; vision-sync rev 470 poolai + gsv + --check) |
| **PH-S1818** | Band close (ratio hold; fmt/clippy/test poolAI test-ci + GSV 153; docs canon; vision-sync rev 470; push) |

**PH-S1809…S1818 ✅ (2026-08-07):** GSV legacy vision deactivation:
`docs/vision/index.html` → minimal GSV pointer page (legacy Galaxy UI no longer referenced);
`vision.js`/`vision.css` — DEACTIVATED banner (band 117; файли лишаються архівом — не видаляємо,
`docs/vision/` канон-джерело даних); `docs/vision/README.md` deactivation note;
live link retarget: `poolai-vision-sync` feed + GSV `vision.rs` sample feed links →
`http://127.0.0.1:8891/#b-sprint-board`; RUN_LOCAL/GSV_SERVER/docs-gsv README/SPEED_INDEX/
RUST_DIAGNOSTICS → GSV; legacy test retirement: `poolai_vision_sync.rs` unit ×4 +
`galaxy_horizon_s1011/s1019/s1039` → deactivated pointer state, e2e `vision.spec.ts`/`a11y.spec.ts`
pointer assertions, `VISION_MAP_BAND40_ROWS` markers; `LEGACY_PARITY.md`/`GSV_MIGRATION.md`/
`VISION.md`/`GSV_TECH_ROADMAP.md` band 117; GSV MEMORY/HANDOFF/NEXT band 117; GSV ratio **95.26%**
gate ✅ + poolAI advisory hold; vision rev **470**.

## Band 118 — GSV sprint UI migration (PH-S1819…S1828, **✅**)

| Sprint | Фокус |
|--------|--------|
| **PH-S1819** | Scope + queue (`docs/catalog/FUNCTION_MANAGEMENT.md` §5.99 band 118 PH-S1819…S1828; §5.12 header master horizon) |
| **PH-S1820** | Sprint theme wire (`SprintThemeReport` + `sprint_theme_report`/`wire_sprint_theme` → `GET /api/vision/sprint-theme`: sprint `#a78bfa`/next `#c4b5fd`, pill/chip/queue colors, layers L0–L5, edge-kind palettes) |
| **PH-S1821** | Sprint focus SVG (`sprint_token_matches`/`path_matches_glob`/`nodes_for_sprint` + `sprint_focus_svg` → `GET /api/vision/sprint-focus.svg?sprint=`: sprint-dim in-scope accent / out-of-scope opacity 0.22/text 0.28; default active sprint; empty-state) |
| **PH-S1822** | Contracts (`gsv_vision_contracts` theme real-workspace + wire + focus svg; `gsv_server_contracts` theme + focus endpoints) |
| **PH-S1823** | UI sprint colors (`--sprint*` CSS-змінні + sprint-pill/queue chips у Sprint Queue/Board cards; Sprint Focus card + `loadSprintTheme`/`loadSprintFocus`) |
| **PH-S1824** | GSV vision docs canon (`VISION.md` +band 118; MEMORY band 118; GSV HANDOFF/NEXT band 118) |
| **PH-S1825** | poolAI vision parity (`docs/vision/README.md`; FM §5.12 §5.99; `GSV_TECH_ROADMAP.md` band 118; poolAI HANDOFF/NEXT band 118) |
| **PH-S1826** | Ratio hold advisory (`gsv-loc-audit --min-ratio 0.95 --advisory` **95.35%** + poolAI ratio96 advisory hold) |
| **PH-S1827** | poolai-vision-sync close (rev **471**; `--check` ok; sprint-queue/feed updated) |
| **PH-S1828** | Band close (ratio hold; fmt/clippy/test GSV **163**; docs canon; vision-sync rev 471; push) |

**PH-S1819…S1828 ✅ (2026-08-08):** GSV sprint UI migration:
`SprintThemeReport`/`SprintPillTheme`/`SprintChipTheme`/`SprintQueueStateTheme` +
`sprint_theme_report`/`wire_sprint_theme` → `GET /api/vision/sprint-theme` (sprint `#a78bfa`/
next `#c4b5fd`, pill/chip/queue colors, layer L0–L5 + edge-kind palettes, revision/git_head/
active/next); `sprint_token_matches`/`path_matches_glob`/`nodes_for_sprint`/`sprint_focus_svg`
→ `GET /api/vision/sprint-focus.svg?sprint=` (sprint-dim: in-scope accent, out-of-scope
opacity 0.22/text 0.28, edges tinted; default active sprint; empty-state); contracts **163**
(71 unit + 8 omni + 7 ratio + 25 server + 8 update + 44 vision), clippy **0**, fmt clean;
`--sprint*` CSS-змінні + sprint-pill/queue chips у Sprint Queue/Board cards + Sprint Focus
card (`<img id="i-sprint-focus">`); `VISION.md`/`MEMORY.md`/GSV HANDOFF/NEXT/`GSV_MIGRATION.md`/
`GSV_TECH_ROADMAP.md` band 118; poolAI vision README parity; GSV ratio **95.35%**
(rust 8328 / product 8734, gate ≥95% ✅) + poolAI **95.04%** advisory hold; vision rev **471**.

## Band 109 — GSV vision sync/migration (PH-S1729…S1738, **✅**)

| Sprint | Фокус |
|--------|--------|
| **PH-S1729** | Vision box scaffold (`GSV/src/boxes/vision.rs` serde manifest/feed + sync; `boxes/mod.rs`; Cargo `[[bin]]`) |
| **PH-S1730** | Vision manifest wire (`docs/vision/manifest.json` → `GSV/data/gsv_manifest.json`; `GET /api/vision/manifest`) |
| **PH-S1731** | Vision feed wire (`docs/vision/feed.json` → `GSV/data/gsv_feed.json`; `GET /api/vision/feed`) |
| **PH-S1732** | `gsv-vision-sync` bin (`--check` drift gate; revision/git_head summary) |
| **PH-S1733** | Vision UI panels (Vision card: summary + feed ticker; ratio ≥95%) |
| **PH-S1734** | Vision contracts (`tests/gsv_vision_contracts.rs`, 7) |
| **PH-S1735** | GSV vision docs canon (`GSV/docs/VISION.md`; `GSV_MIGRATION.md` ✅ rows; MEMORY mark) |
| **PH-S1736** | poolAI vision parity (`docs/vision/README.md` GSV note; cross-check `poolai-vision-sync --check`) |
| **PH-S1737** | Ratio hold advisory (`gsv-loc-audit --min-ratio 0.95 --advisory` 95.45% ✅ + poolAI ratio96 advisory hold 95.02%) |
| **PH-S1738** | Band close (ratio hold ≥95%; fmt/clippy/test; docs canon; vision-sync rev 459) |

**PH-S1729…S1738 ✅ (2026-08-05):** Vision box — GSV mirror poolAI vision canon: `boxes/vision.rs`
(manifest nodes/edges/layers + feed serde, read/save/load/wire/sync/drift) + `gsv-vision-sync` bin
(`--check` gate); `GET /api/vision` + `/api/vision/manifest` + `/api/vision/feed`; Vision UI card;
`tests/gsv_vision_contracts.rs` (7); snapshot `GSV/data/gsv_manifest.json` + `gsv_feed.json`
(rev 458 → 459, 1218 nodes, 535 edges, 12 feed items); `GSV/docs/VISION.md` + `GSV_MIGRATION.md`
rows ✅ + MEMORY; poolAI vision README parity. Ratio: GSV **95.45%** (rust 4387 / product 4596,
gate ≥95% ✅) + poolAI **95.02%** advisory hold. GSV tests **101** (53 unit + 18 omni + 8 server +
8 update + 7 ratio + 7 vision), clippy **0**, fmt clean.

## Band 108 — GSV roles/ratio canon (PH-S1719…S1728, **✅**)

| Sprint | Фокус |
|--------|--------|
| **PH-S1719** | GSV roles canon (`GSV/docs/GSV_ROLES.md` + README pointer) |
| **PH-S1720** | `gsv-loc-audit` bin (LOC ratio audit → `GSV/data/rust_ratio.json`, `--min-ratio/--advisory`) |
| **PH-S1721** | Ratio contracts (`tests/gsv_ratio_contracts.rs`, 7) |
| **PH-S1722** | Ratio box + wire (`boxes/ratio.rs`; `GET /api/ratio`; UI Ratio card) |
| **PH-S1723** | GSV memory mark (`GSV/docs/MEMORY.md` + docs index) |
| **PH-S1724** | GSV HANDOFF/NEXT (`GSV/docs/HANDOFF_NEW_SESSION.md` + `NEXT_SESSION_PROMPT.md`) |
| **PH-S1725** | FM band 108 + roadmap (FM §5.12 §5.89; `GSV_TECH_ROADMAP.md`) |
| **PH-S1726** | poolAI docs parity (digest · docs/gsv README · vision) |
| **PH-S1727** | poolAI HANDOFF + NEXT (band 108 ✅ · horizon band 109) |
| **PH-S1728** | Band close (ratio hold ≥95%; fmt/clippy/test; docs canon; vision-sync rev 458) |

**PH-S1719…S1728 ✅ (2026-08-05):** GSV як poolAI-grade проєкт: ролі/сесія/ratio-канон
`GSV/docs/GSV_ROLES.md`; `gsv-loc-audit` + `boxes/ratio.rs` (git-tracked audit,
`normalize_git_root` MSYS `/s/...` → `S:/...`); ratio **95.52%** (gate ≥95% ✅);
Ratio box + `GET /api/ratio` + UI card; `ui/index.html` компакт (198 LOC);
`GSV/docs/{README,MEMORY,HANDOFF_NEW_SESSION,NEXT_SESSION_PROMPT}`; FM §5.12 §5.89 ✅;
poolAI docs parity; vision rev **458**. GSV tests **87** (46 unit + 18 + 8 omni + 7 ratio + 8 update), clippy **0**.

## Band 107 — Ratio96 docs canon (PH-S1709…S1718, **✅**)

| Sprint | Фокус |
|--------|--------|
| **PH-S1709** | `ratio96_docs_canon_depth` ui-core module (`ratio96_docs_canon_depth.rs`; depth enum + criteria registry, 10) |
| **PH-S1710** | Docs slice aggregate (`RATIO96_DOCS_CANON_SLICES`; four `RATIO96_*.md` present) |
| **PH-S1711** | Criteria contracts (`ratio96_docs_canon_integration`; markers + registry) |
| **PH-S1712** | `VERIFY_RATIO96_DOCS_CANON` + quick `--ratio96-docs-canon` (`verify-dev-stand` gate; `bin/run-poolai.sh`) |
| **PH-S1713** | Stand smoke export shape band 107 (`ratio96_docs_canon_band107_export_shape`) |
| **PH-S1714** | `poolai-loc-audit --ratio96-docs-canon` (`rust_ratio.json` fields) |
| **PH-S1715** | Docs `RATIO96_DOCS_CANON.md` + canon (RUN_LOCAL/INDEX/HANDOFF/NEXT) |
| **PH-S1716** | vision-sync --check (drift gate green) |
| **PH-S1717** | Ratio hold advisory (`--ratio96-docs-canon --advisory --min-ratio 0.95`) |
| **PH-S1718** | Ratio96 docs-canon band close (`galaxy_horizon_bands_02::galaxy_horizon_s1709_integration`; FM §5.88; HANDOFF/NEXT band 108) |

**PH-S1709…S1718 ✅ (2026-08-02):** `ratio96_docs_canon_depth.rs` (enum `None..FullBand107`, slices `RATIO96_DEPTH/ADMIN_OPS/STAND_SMOKE/LOC_AUDIT`, 10 criteria, 10 cases, `FM_BAND107_ROWS`, `depth_stub`); `tests/ratio96_docs_canon_integration.rs`; `bin/verify-dev-stand.sh` `VERIFY_RATIO96_DOCS_CANON` + `bin/run-poolai.sh --ratio96-docs-canon`; `ratio96_docs_canon_band107_export_shape` stand smoke; `poolai-loc-audit --ratio96-docs-canon`; `RATIO96_DOCS_CANON.md` + RUN_LOCAL; rust_ratio.json advisory hold (95.01%); `docs/vision/index.html` legacy kivi-boxes removed. FM §5.88 ✅. Vision rev **457**. Band-close test: `tests/galaxy_horizon_bands_02::galaxy_horizon_s1709_integration.rs`.

## Band 104 — Ratio96 admin/ops glue (PH-S1679…S1688, **✅**)

| Sprint | Фокус |
|--------|--------|
| **PH-S1679** | `ratio96_admin_ops_depth` scaffold + criteria registry (10) |
| **PH-S1680** | `ratio96` store/wire slice + `GET /ops/ratio96` |
| **PH-S1681** | `ratio96` API contracts (`ratio96_admin_ops_integration`) |
| **PH-S1682** | `ratio96` admin/ops glue (`#ratio96-store-badge` + `refreshRatio96` + i18n) |
| **PH-S1683** | Stand smoke `ratio96` export (`ratio96_admin_ops_band104_export_shape`) |
| **PH-S1684** | poolai-loc-audit `--ratio96-admin-ops` |
| **PH-S1685** | Docs canon sync (`RATIO96_ADMIN_OPS.md`; RUN_LOCAL/README; `VERIFY_RATIO96_ADMIN_OPS`) |
| **PH-S1686** | poolai-vision-sync --check |
| **PH-S1687** | Ratio hold advisory |
| **PH-S1688** | Band close (`galaxy_horizon_bands_02::galaxy_horizon_s1679_integration`) |

**PH-S1679…S1688 ✅ (2026-08-02):** `ratio96_admin_ops_depth.rs` (enum + `RATIO96_ADMIN_OPS_CRITERIA` 10); `ratio96_store_wire_json` + `GET /api/v1/ops/ratio96`; `tests/ratio96_admin_ops_integration.rs`; dashboard `#ratio96-store-badge` + `refreshRatio96` + `admin.ratio96.*` i18n; `ratio96_admin_ops_band104_export_shape`; `--ratio96-admin-ops` loc-audit zriz; `RATIO96_ADMIN_OPS.md`; `VERIFY_RATIO96_ADMIN_OPS`. FM §5.12 §5.85 ✅. Vision rev **444**. Band-close test: `tests/galaxy_horizon_bands_02::galaxy_horizon_s1679_integration.rs`.

## Band 105 — Ratio96 stand smoke (PH-S1689…S1698, **✅**)

| Sprint | Фокус |
|--------|--------|
| **PH-S1689** | `ratio96_stand_smoke_depth` scaffold + criteria registry (10) |
| **PH-S1690** | Live `ratio96` store wire smoke (`smoke_ratio96_store_wire`) |
| **PH-S1691** | Live `ratio96` query smoke (`smoke_ratio96_query`) |
| **PH-S1692** | `ratio96` field fixtures (`smoke_ratio96_field_fixtures`) |
| **PH-S1693** | Stand smoke `ratio96` export (`ratio96_stand_smoke_band105_export_shape`) |
| **PH-S1694** | poolai-loc-audit `--ratio96-stand-smoke` |
| **PH-S1695** | Docs canon sync (`RATIO96_STAND_SMOKE.md`; RUN_LOCAL/README; `VERIFY_RATIO96_STAND_SMOKE`) |
| **PH-S1696** | poolai-vision-sync --check |
| **PH-S1697** | Ratio hold advisory |
| **PH-S1698** | Band close (`galaxy_horizon_bands_02::galaxy_horizon_s1689_integration`) |

## Band 106 — Ratio96 loc-audit (PH-S1699…S1708, **✅**)

| Sprint | Фокус |
|--------|--------|
| **PH-S1699** | `ratio96_loc_audit_depth` scaffold + criteria registry (10) |
| **PH-S1700** | Live `ratio96` loc-audit smoke (`smoke_ratio96_loc_audit`) |
| **PH-S1701** | Live `ratio96` migration advisory (`smoke_ratio96_migration_advisory`) |
| **PH-S1702** | `ratio96` loc-audit export (`ratio96_loc_audit_band106_export_shape`) |
| **PH-S1703** | poolai-loc-audit `--ratio96-loc-audit` |
| **PH-S1704** | Docs canon sync (`RATIO96_LOC_AUDIT.md`; RUN_LOCAL/README; `VERIFY_RATIO96_LOC_AUDIT`) |
| **PH-S1705** | poolai-vision-sync --check |
| **PH-S1706** | Ratio hold advisory |
| **PH-S1707** | Band close (`galaxy_horizon_bands_02::galaxy_horizon_s1699_integration`) |
| **PH-S1708** | Project scan replenish (10 PH-S* from §5.1 / architect / roadmap) |

**PH-S1699…S1708 ✅ (2026-08-02):** `ratio96_loc_audit_depth.rs` (enum + `RATIO96_LOC_AUDIT_CRITERIA` 10); `smoke_ratio96_loc_audit` + `smoke_ratio96_migration_advisory` + `ratio96_loc_audit_band106_export_shape`; `--ratio96-loc-audit` loc-audit zriz; `RATIO96_LOC_AUDIT.md`; `VERIFY_RATIO96_LOC_AUDIT`; `galaxy_horizon_bands_02::galaxy_horizon_s1699_integration`. FM §5.12 §5.87 ✅. Vision rev **456**.

**PH-S1689…S1698 ✅ (2026-08-02):** `ratio96_stand_smoke_depth.rs` (enum + `RATIO96_STAND_SMOKE_CRITERIA` 10); `smoke_ratio96_store_wire` + `smoke_ratio96_query` + `smoke_ratio96_field_fixtures` + `ratio96_stand_smoke_band105_export_shape`; `--ratio96-stand-smoke` loc-audit; `RATIO96_STAND_SMOKE.md`; `VERIFY_RATIO96_STAND_SMOKE`; `galaxy_horizon_bands_02::galaxy_horizon_s1689_integration`. FM §5.12 §5.86 ✅. Vision rev **445**.

## Band 103 — Lint/diagnostics cleanup (PH-S1669…S1678, **✅**)

| Sprint | Фокус |
|--------|--------|
| **PH-S1669** | `await_holding_lock` src test-modules (`grid.rs` + `discovery.rs`) |
| **PH-S1670** | `await_holding_lock` integration tests ×79 (`#![allow]` banner) |
| **PH-S1671** | `needless_borrows_for_generic_args` ui-core ×85 (`clippy --fix -p poolai-ui-core`) |
| **PH-S1672** | `field_reassign_with_default` + `needless_update` + `manual_clamp` ×24 |
| **PH-S1673** | `dead_code` batch (admin wasm-only fns · `ENV_POOLAI_BIN` · test fn · `pending` · ShardSyncBus `is_empty`) |
| **PH-S1674** | `too_many_arguments` ×12 + `type_complexity` ×2 (alias `PersistedMonitoringConfig`) |
| **PH-S1675** | misc diagnostics (redundant guard · from_ref · from_str→parse · large Err · loop index · doc list · identical if) |
| **PH-S1676** | Verify re-scan — clippy (CI set) **0 warnings / 0 errors** |
| **PH-S1677** | loc-audit (`--advisory`, ratio 95.00%) + vision-sync + record diagnostics |
| **PH-S1678** | Band close — `galaxy_horizon_bands_02::galaxy_horizon_s1669_integration`; FM §5.84 ✅ · HANDOFF · NEXT_SESSION |

**PH-S1669…S1678 ✅ (2026-08-02):** clippy (CI feature set `ml,enterprise,cloud,test-utils,job-store-sqlite,prometheus`) **0 warnings / 0 errors** (baseline 256 warnings). Додано `#[allow(clippy::await_holding_lock)]` у 2 src test-modules + 71 integration tests (файли з тест-сериалізаційними `Mutex`); `--fix` для `needless_borrows` (ui-core ×85) та workspace-misc; решта ручними правками (field_reassign struct literals, `clamp`, `from_ref`, `is_empty`, type alias, `parse` rename, allowed `too_many_arguments`/`result_large_err`/`result_unit_err`/`dead_code`). Видалено dead-code: admin wasm-only assertion helpers (`#[cfg(test)]`), `ENV_POOLAI_BIN`, `register_remote_protocol_1_0_unsupported` (дубль), `PollTasksResponse.pending` (залишено `#[allow]` + `#[serde(default)]`). FM §5.12 §5.84 ✅. Vision rev 441. Band-close test: `tests/galaxy_horizon_bands_02::galaxy_horizon_s1669_integration.rs`.

## P0 / service (2026-07-27)

| # | Sprint | Фокус | Статус |
|---|--------|--------|--------|
| 1 | **PH-SVC85** | Vision **Rust** panel + `poolai-rust-diagnostics` + CI job | **✅** |
| 2 | **PH-SVC75…84** | Cursor 3.13.21 research + rules/agents + vision tools verify | **✅** |
| 3 | **PH-SVC65…74** | GitHub App / Actions installation tokens: opaque JWT ~520; rules + SECRETS §5 | **✅** |
| 4 | **PH-SVC55…64** | Security hygiene: untrack PEMs + audit logs; `.gitignore`; permissions; docs | **✅** |
| 5 | **PH-SVC41** | Pa11y: drop invalid `cargo build --debug` | **✅** |
| 6 | **PH-SVC42** | Playwright: same `--debug` fix | **✅** |
| 7 | **PH-SVC43** | Docs: TLS reload `block_in_place`+`await` for `cargo doc --features jwt,https` | **✅** |
| 8 | **PH-SVC45…54** | Cursor 3.13.10 + Auto-review + vision eye/prune ≤2000 | **✅** |
| 9 | **PH-SVC34** | Re-verify GH Actions after push (JWT-format `GITHUB_TOKEN` ok) | **[ ]** |
| 10 | **PH-SVC35** | Secret scanning #1 Atlassian — **revoke у Atlassian** | **[ ]** OWNER |
| 11 | **PH-SVC31…33 / 36…40 / 44** | prior service | **✅** |

Канон secret: [`SECRETS_MANAGEMENT.md`](../security/SECRETS_MANAGEMENT.md) §1/§4/§5 · local TLS [`certs/README.md`](../../certs/README.md) · GH tokens [`GITHUB_APP_INSTALLATION_TOKENS_2026-07-25.md`](./GITHUB_APP_INSTALLATION_TOKENS_2026-07-25.md). Сталевий стан: [`STABLE_STATE_SUMMARY.md`](../status/STABLE_STATE_SUMMARY.md).

**Cursor / toolchain (service):** local desktop **3.13.21** · Auto-review · Router Balance/Intelligence for drain · vision Speeds/Rust/eye verified · research [`CURSOR_UPDATE_RESEARCH_2026-07-27.md`](./CURSOR_UPDATE_RESEARCH_2026-07-27.md) · FM **§5.16**.

**Completion path:** [`PH_S_PROJECT_COMPLETION_ROADMAP_2026-07-22.md`](./PH_S_PROJECT_COMPLETION_ROADMAP_2026-07-22.md) · **600** спринтів → PH-S2278 (після band 103 lint cleanup).

## Band 102 — GSV migration · Galaxy StarWalker Vision (PH-S1659…S1668, **✅**)

Окремий проєкт **GSV** — vision migration у Rust-first bin-сервер з боксами (95–100% Rust / 0–5% wasm). Архітектура + docs: [`GSV/README.md`](../../GSV/README.md) · [`GSV/docs/gsv/`](../../../GSV/docs/gsv/README.md) · **TechPreroadMap** [`GSV_TECH_ROADMAP.md`](../../../GSV/docs/gsv/GSV_TECH_ROADMAP.md). Priority: owner (перед master-backlog Ratio96 phase F).

| Sprint | Фокус |
|--------|--------|
| **PH-S1659** | GSV docs/architecture + Cargo scaffold |
| **PH-S1660** | gsv-server bin scaffold (`GET /`, `/api/health`) |
| **PH-S1661** | Tracker box (`/api/tracker`) |
| **PH-S1662** | SLI console box (`/api/sli`) |
| **PH-S1663** | Toolchain box (`/api/toolchain`) |
| **PH-S1664** | IDE box (opencode + cursor чати) |
| **PH-S1665** | Update box (SSE `update_available`; «Update» замість reload) |
| **PH-S1666** | Box preview (Rust-кольори) + SLI terminal |
| **PH-S1667** | Tests/bench hooks (без перекомпіляції) |
| **PH-S1668** | Band close (offline-стійкість + metrics resync; tests; docs canon) |

**PH-S1659…S1668 ✅ (2026-08-02):** `GSV/` окремий Rust-проєкт: `gsv-server` (axum 0.8, SSE `/events`, single-page UI `GSV/ui/index.html`); бокси Tracker · SLI console · Toolchain · IDE · Update/offline · Box preview · SLI terminal · Tests/bench hooks; **52 tests green** (26 unit + 18 contracts + 8 update-flow), clippy **0**, live-smoke ок; timestamps RFC3339 (chrono). FM §5.12 §5.83 ✅. Vision sync (manifest rev 439 → після цього handoff).

## Band 101 — Ratio96 depth scaffold (PH-S1649…S1658, **✅**)

| Sprint | Фокус |
|--------|--------|
| **PH-S1649** | `ratio96_depth` + criteria registry |
| **PH-S1650** | `ratio96_store_depth` store/wire slice |
| **PH-S1651** | Criteria contracts (`ratio96_depth_contracts`) |
| **PH-S1652** | `VERIFY_RATIO96` + quick `--ratio96` |
| **PH-S1653** | Stand smoke export shape band 101 |
| **PH-S1654** | `poolai-loc-audit --ratio96` |
| **PH-S1655** | Docs `RATIO96_DEPTH.md` + canon |
| **PH-S1656** | vision-sync --check |
| **PH-S1657** | Ratio hold advisory |
| **PH-S1658** | Band close |

**PH-S1658 ✅ (2026-08-01):** `ratio96_depth.rs`; `RATIO96_PHASE_F_SLICES`; `ratio96_store_depth.rs`; `ratio96_depth_contracts.rs`; `VERIFY_RATIO96`; `ratio96_band101_export_shape`; `--ratio96`; `RATIO96_DEPTH.md` + `RATIO96_RATIO_ADVISORY.md`; `galaxy_horizon_bands_02::galaxy_horizon_s1649_integration`. Phase F Ratio96 depth scaffold drained.

## Band 100 — Monitoring horizon-close (PH-S1639…S1648, **✅**)

| Sprint | Фокус |
|--------|--------|
| **PH-S1639** | `monitoring_horizon_depth` + criteria registry + clippy errors fix |
| **PH-S1640** | Horizon slice aggregate (`MONITORING_HORIZON_SLICES`) + needless-borrows batch |
| **PH-S1641** | Criteria contracts (`monitoring_horizon_integration`) |
| **PH-S1642** | `VERIFY_MONITORING_HORIZON` + quick `--monitoring-horizon` |
| **PH-S1643** | Stand smoke export shape band 100 |
| **PH-S1644** | `poolai-loc-audit --monitoring-horizon` |
| **PH-S1645** | Docs `MONITORING_HORIZON.md` + canon |
| **PH-S1646** | vision-sync --check |
| **PH-S1647** | Ratio hold advisory |
| **PH-S1648** | Band close |

**PH-S1648 ✅ (2026-08-01):** `monitoring_horizon_depth.rs`; `MONITORING_HORIZON_SLICES`; `--monitoring-horizon`; `VERIFY_MONITORING_HORIZON`; `MONITORING_HORIZON.md`; `galaxy_horizon_bands_02::galaxy_horizon_s1639_integration`; clippy errors → 0 (`absurd_extreme_comparisons` removed; diagnostics scan features aligned with CI test set); `needless_borrows_for_generic_args` batch applied. Phase E Monitoring horizon close drained.

## Band 99 — Monitoring ratio-advisory (PH-S1629…S1638, **✅**)

| Sprint | Фокус |
|--------|--------|
| **PH-S1629** | `monitoring_ratio_advisory_depth` + criteria registry |
| **PH-S1630** | Slice aggregate (`MONITORING_RATIO_ADVISORY_SLICES`) |
| **PH-S1631** | Criteria contracts (`monitoring_ratio_advisory_integration`) |
| **PH-S1632** | `VERIFY_MONITORING_RATIO_ADVISORY` + quick `--monitoring-ratio-advisory` |
| **PH-S1633** | Stand smoke export shape band 99 |
| **PH-S1634** | `poolai-loc-audit --monitoring-ratio-advisory` |
| **PH-S1635** | Docs `MONITORING_RATIO_ADVISORY.md` + canon |
| **PH-S1636** | vision-sync --check |
| **PH-S1637** | Ratio hold advisory |
| **PH-S1638** | Band close |

**PH-S1638 ✅ (2026-08-01):** `monitoring_ratio_advisory_depth.rs`; `MONITORING_RATIO_ADVISORY_SLICES`; `--monitoring-ratio-advisory`; `VERIFY_MONITORING_RATIO_ADVISORY`; `MONITORING_RATIO_ADVISORY.md`; `galaxy_horizon_bands_02::galaxy_horizon_s1629_integration`. Phase E Monitoring ratio-advisory aggregate drained.

## Band 98 — Monitoring vision-sync (PH-S1619…S1628, **✅**)

| Sprint | Фокус |
|--------|--------|
| **PH-S1619** | `monitoring_vision_sync_depth` + criteria registry |
| **PH-S1620** | Slice aggregate (`MONITORING_VISION_SYNC_SLICES`) |
| **PH-S1621** | Criteria contracts (`monitoring_vision_sync_integration`) |
| **PH-S1622** | `VERIFY_MONITORING_VISION_SYNC` + quick `--monitoring-vision-sync` |
| **PH-S1623** | Stand smoke export shape band 98 |
| **PH-S1624** | `poolai-loc-audit --monitoring-vision-sync` |
| **PH-S1625** | Docs `MONITORING_VISION_SYNC.md` + canon |
| **PH-S1626** | vision-sync --check |
| **PH-S1627** | Ratio hold advisory |
| **PH-S1628** | Band close |

**PH-S1628 ✅ (2026-07-29):** `monitoring_vision_sync_depth.rs`; `MONITORING_VISION_SYNC_SLICES`; `--monitoring-vision-sync`; `VERIFY_MONITORING_VISION_SYNC`; `MONITORING_VISION_SYNC.md`; `galaxy_horizon_bands_02::galaxy_horizon_s1619_integration`. Phase E Monitoring vision-sync aggregate drained.

**§5.12:** **0** відкритих. **Vision:** rev **432**. **Pending completion:** **650** (→ PH-S2278). **Next expected band:** 99 (`PH-S1629…S1638`, Monitoring ratio advisory).

## Band 97 — Monitoring docs canon (PH-S1609…S1618, **✅**)

| Sprint | Фокус |
|--------|--------|
| **PH-S1609** | `monitoring_docs_canon_depth` + criteria registry |
| **PH-S1610** | Slice aggregate (`MONITORING_DOCS_CANON_SLICES`) |
| **PH-S1611** | Criteria contracts (`monitoring_docs_canon_integration`) |
| **PH-S1612** | `VERIFY_MONITORING_DOCS_CANON` + quick `--monitoring-docs-canon` |
| **PH-S1613** | Stand smoke export shape band 97 |
| **PH-S1614** | `poolai-loc-audit --monitoring-docs-canon` |
| **PH-S1615** | Docs `MONITORING_DOCS_CANON.md` + canon |
| **PH-S1616** | vision-sync --check |
| **PH-S1617** | Ratio hold advisory |
| **PH-S1618** | Band close |

**PH-S1618 ✅ (2026-07-29):** `monitoring_docs_canon_depth.rs`; `MONITORING_DOCS_CANON_SLICES`; `--monitoring-docs-canon`; `VERIFY_MONITORING_DOCS_CANON`; `MONITORING_DOCS_CANON.md`; `galaxy_horizon_bands_02::galaxy_horizon_s1609_integration`. Phase E Monitoring docs-canon aggregate drained.

**§5.12:** **0** відкритих. **Vision:** rev **431** (at close). **Pending completion:** **660** (→ PH-S2278). **Next expected band:** 98 (`PH-S1619…S1628`, Monitoring vision-sync) — **drained**.

## Security findings closed (PH-SVC55…64, by severity)

| Severity | Finding | Fix |
|----------|---------|-----|
| **Critical** | Private key `certs/key.pem` tracked + pushed | `git rm --cached`; ignore; regenerate `CN=localhost` |
| **High** | `certs/cert.pem` (PII subject) in git | untracked; generate via `certs/README.md` |
| **High** | Six `data/audit/*.log.gz` tracked | untracked; `data/audit/` + `.gitkeep` |
| **Medium** | `.env` / `*.pem` / e2e log+pid gaps | `.gitignore` + permissions block staging |
| **Low** | Corrupted MSYS path / e2e tmp artifacts | ignore patterns widened |
| **Open (OWNER)** | PH-SVC35 Atlassian token (historical) | revoke in Atlassian; no history rewrite |

## Band 96 — Monitoring loc-audit (PH-S1599…S1608, **✅**)

| Sprint | Фокус |
|--------|--------|
| **PH-S1599** | `monitoring_loc_audit_depth` + criteria registry |
| **PH-S1600** | Slice aggregate (`MONITORING_LOC_AUDIT_SLICES`) |
| **PH-S1601** | Criteria contracts (`monitoring_loc_audit_integration`) |
| **PH-S1602** | `VERIFY_MONITORING_LOC_AUDIT` + quick `--monitoring-loc-audit` |
| **PH-S1603** | Stand smoke export shape band 96 |
| **PH-S1604** | `poolai-loc-audit --monitoring-loc-audit` |
| **PH-S1605** | Docs `MONITORING_LOC_AUDIT.md` + canon |
| **PH-S1606** | vision-sync --check + Sprint Queue drained-empty UX |
| **PH-S1607** | Ratio hold advisory |
| **PH-S1608** | Band close |

**PH-S1608 ✅ (2026-07-28):** `monitoring_loc_audit_depth.rs`; `MONITORING_LOC_AUDIT_SLICES`; `--monitoring-loc-audit`; `VERIFY_MONITORING_LOC_AUDIT`; `MONITORING_LOC_AUDIT.md`; Vision Sprint Queue drained UX; `galaxy_horizon_bands_02::galaxy_horizon_s1599_integration`. Phase E Monitoring loc-audit aggregate drained.

**§5.12:** **0** відкритих. **Vision:** rev **428**. **Pending completion:** **670** (→ PH-S2278). **Next expected band:** 97 (`PH-S1609…S1618`, Monitoring docs canon).

## Band 95 — Monitoring stand smoke (PH-S1589…S1598, **✅**)

| Sprint | Фокус |
|--------|--------|
| **PH-S1589** | `monitoring_stand_smoke_depth` + criteria registry |
| **PH-S1590** | Live `GET /monitoring/store` smoke |
| **PH-S1591** | Live alerts query (+ severity filter) |
| **PH-S1592** | Live alert-rules/validate fixtures |
| **PH-S1593** | CLI `--monitoring-stand-smoke` + export shape |
| **PH-S1594** | `poolai-loc-audit --monitoring-stand-smoke` |
| **PH-S1595** | `VERIFY_MONITORING_STAND_SMOKE` + quick flag |
| **PH-S1596** | Docs `MONITORING_STAND_SMOKE.md` + canon |
| **PH-S1597** | Ratio hold advisory |
| **PH-S1598** | Band close |

**PH-S1598 ✅ (2026-07-28):** `monitoring_stand_smoke_depth.rs`; live store/alerts/validate runners; `--monitoring-stand-smoke`; `VERIFY_MONITORING_STAND_SMOKE`; `MONITORING_STAND_SMOKE.md`; `galaxy_horizon_bands_02::galaxy_horizon_s1589_integration`. Phase E Monitoring stand smoke drained.

**§5.12:** **0** відкритих. **Vision:** rev **426** (at close). **Pending completion:** **680** (→ PH-S2278). **Next expected band:** 96 (`PH-S1599…S1608`, Monitoring loc-audit) — **drained**.

## Band 94 — Monitoring admin/ops glue (PH-S1579…S1588, **✅**)

| Sprint | Фокус |
|--------|--------|
| **PH-S1579** | `monitoring_admin_ops_depth` + clippy `required-features` |
| **PH-S1580** | `#monitoring-store-badge` store strip |
| **PH-S1581** | `refreshMonitoring` query ops glue |
| **PH-S1582** | HTML contracts (`monitoring_admin_ops_integration`) |
| **PH-S1583** | i18n `admin.mon.store*` |
| **PH-S1584** | `VERIFY_MONITORING_ADMIN_OPS` + quick `--monitoring-admin-ops` |
| **PH-S1585** | Stand smoke + loc-audit `--monitoring-admin-ops` |
| **PH-S1586** | Docs `MONITORING_ADMIN_OPS.md` + canon |
| **PH-S1587** | Ratio hold advisory |
| **PH-S1588** | Band close |

**PH-S1588 ✅ (2026-07-28):** `monitoring_admin_ops_depth.rs`; `#monitoring-store-badge` ← `GET /monitoring/store`; `refreshMonitoring`; `--monitoring-admin-ops`; `VERIFY_MONITORING_ADMIN_OPS`; `MONITORING_ADMIN_OPS.md`; `galaxy_horizon_bands_02::galaxy_horizon_s1579_integration`. Phase E Monitoring admin/ops glue drained.

**§5.12:** **0** відкритих. **Vision:** rev **424**. **Pending completion:** **690** (→ PH-S2278). **Next expected band:** 95 (`PH-S1589…S1598`, Monitoring stand smoke) — **drained**.

## Band 93 — Monitoring API contracts (PH-S1569…S1578, **✅**)

| Sprint | Фокус |
|--------|--------|
| **PH-S1569** | `monitoring_api_contracts_depth` + rustc unused batch |
| **PH-S1570** | Query HTTP lifecycle (alerts/rules/metrics) |
| **PH-S1571** | `GET /monitoring/store` |
| **PH-S1572** | OpenAPI `MonitoringStoreWire` |
| **PH-S1573** | `POST /monitoring/alert-rules/validate` fixtures |
| **PH-S1574** | `VERIFY_MONITORING_API` + quick `--monitoring-api` |
| **PH-S1575** | Stand smoke + loc-audit `--monitoring-api` |
| **PH-S1576** | Docs `MONITORING_API.md` + canon |
| **PH-S1577** | Ratio hold advisory |
| **PH-S1578** | Band close |

**PH-S1578 ✅ (2026-07-28):** `monitoring_api_contracts_depth.rs`; `GET /monitoring/store`; validate fixtures; `--monitoring-api`; `VERIFY_MONITORING_API`; `MONITORING_API.md`; `galaxy_horizon_bands_02::galaxy_horizon_s1569_integration`. Phase E Monitoring API contracts drained.

**§5.12:** **0** відкритих. **Vision:** rev **422**. **Pending completion:** **700** (→ PH-S2278). **Next expected band:** 94 (`PH-S1579…S1588`, Monitoring admin/ops glue).

## Band 92 — Monitoring store wire (PH-S1559…S1568, **✅**)

| Sprint | Фокус |
|--------|--------|
| **PH-S1559** | `monitoring_store_depth` scaffold |
| **PH-S1560** | Store wire (`POOLAI_MONITORING_STORE` + `monitoring_store_wire()`) |
| **PH-S1561** | Criteria contracts (`monitoring_store_wire_integration`) |
| **PH-S1562** | `VERIFY_MONITORING_STORE` + quick `--monitoring-store` |
| **PH-S1563** | Stand smoke export shape band 92 |
| **PH-S1564** | `poolai-loc-audit --monitoring-store` |
| **PH-S1565** | Docs `MONITORING_STORE.md` + canon |
| **PH-S1566** | vision-sync --check |
| **PH-S1567** | Ratio hold advisory |
| **PH-S1568** | Band close |

**PH-S1568 ✅ (2026-07-28):** `monitoring_store_depth.rs`; `monitoring_store_wire()`; `--monitoring-store`; `VERIFY_MONITORING_STORE`; `MONITORING_STORE.md`; `galaxy_horizon_bands_02::galaxy_horizon_s1559_integration`. Phase E Monitoring store wire drained.

**§5.12:** **0** відкритих. **Vision:** rev **420**. **Pending completion:** **710** (→ PH-S2278). **Next expected band:** 93 (`PH-S1569…S1578`, Monitoring API contracts).

## Band 91 — Monitoring depth scaffold (PH-S1549…S1558, **✅**)

| Sprint | Фокус |
|--------|--------|
| **PH-S1549** | `monitoring_depth` scaffold |
| **PH-S1550** | Store/wire (`POOLAI_MONITORING_DATA_DIR` + `validate_monitoring_alert_fields`) |
| **PH-S1551** | Criteria contracts (`monitoring_depth_audit`) |
| **PH-S1552** | `VERIFY_MONITORING` + quick `--monitoring` |
| **PH-S1553** | Stand smoke export shape band 91 |
| **PH-S1554** | `poolai-loc-audit --monitoring` |
| **PH-S1555** | Docs `MONITORING_DEPTH.md` + canon |
| **PH-S1556** | vision-sync --check |
| **PH-S1557** | Ratio hold advisory |
| **PH-S1558** | Band close |

**PH-S1558 ✅ (2026-07-28):** `monitoring_depth.rs`; `MONITORING_CRITERIA`; `--monitoring`; `VERIFY_MONITORING`; `MONITORING_DEPTH.md`; `galaxy_horizon_bands_02::galaxy_horizon_s1549_integration`. Phase E Monitoring depth scaffold drained.

**§5.12:** **0** відкритих. **Vision:** rev **418**. **Pending completion:** **720** (→ PH-S2278). **Next expected band:** 92 (`PH-S1559…S1568`, Monitoring store wire) — **drained**.

## Band 90 — Policies horizon close (PH-S1539…S1548, **✅**)

| Sprint | Фокус |
|--------|--------|
| **PH-S1539** | `policy_horizon_depth` scaffold |
| **PH-S1540** | Slice aggregate (phase-D `--policy*` + ratio-advisory) |
| **PH-S1541** | Criteria contracts |
| **PH-S1542** | `VERIFY_POLICY_HORIZON` + quick `--policy-horizon` |
| **PH-S1543** | Stand smoke export shape band 90 |
| **PH-S1544** | `poolai-loc-audit --policy-horizon` |
| **PH-S1545** | Docs `POLICIES_HORIZON.md` + canon |
| **PH-S1546** | vision-sync --check |
| **PH-S1547** | Ratio hold advisory |
| **PH-S1548** | Band close |

**PH-S1548 ✅ (2026-07-28):** `policy_horizon_depth.rs`; `POLICY_HORIZON_SLICES`; `--policy-horizon`; `VERIFY_POLICY_HORIZON`; `POLICIES_HORIZON.md`; `galaxy_horizon_bands_02::galaxy_horizon_s1539_integration`. Phase D Policies horizon close drained.

**§5.12:** **10** відкритих. **Vision:** rev **415**. **Pending completion:** **730** (→ PH-S2278). **Next expected band:** 91 (`PH-S1549…S1558`, Monitoring).

## Band 89 — Policies ratio-advisory (PH-S1529…S1538, ✅)

| Sprint | Фокус |
|--------|--------|
| **PH-S1529** | `policy_ratio_advisory_depth` scaffold |
| **PH-S1530** | Slice aggregate (prior `--policy*` + vision-sync) |
| **PH-S1531** | Criteria contracts |
| **PH-S1532** | `VERIFY_POLICY_RATIO_ADVISORY` + quick `--policy-ratio-advisory` |
| **PH-S1533** | Stand smoke export shape band 89 |
| **PH-S1534** | `poolai-loc-audit --policy-ratio-advisory` |
| **PH-S1535** | Docs `POLICIES_RATIO_ADVISORY.md` + canon |
| **PH-S1536** | vision-sync --check |
| **PH-S1537** | Ratio hold advisory |
| **PH-S1538** | Band close |

**PH-S1538 ✅ (2026-07-27):** `policy_ratio_advisory_depth.rs`; `POLICY_RATIO_ADVISORY_SLICES`; `--policy-ratio-advisory`; `VERIFY_POLICY_RATIO_ADVISORY`; `POLICIES_RATIO_ADVISORY.md`; `galaxy_horizon_bands_02::galaxy_horizon_s1529_integration`. Phase D Policies ratio-advisory closed.

## Band 88 — Policies vision-sync (PH-S1519…S1528, ✅)

| Sprint | Фокус |
|--------|--------|
| **PH-S1519** | `policy_vision_sync_depth` scaffold |
| **PH-S1520** | Vision slice aggregate |
| **PH-S1521** | Criteria contracts |
| **PH-S1522** | `VERIFY_POLICY_VISION_SYNC` + quick `--policy-vision-sync` |
| **PH-S1523** | Stand smoke export shape band 88 |
| **PH-S1524** | `poolai-loc-audit --policy-vision-sync` |
| **PH-S1525** | Docs `POLICIES_VISION_SYNC.md` + canon |
| **PH-S1526** | vision-sync --check |
| **PH-S1527** | Ratio hold advisory |
| **PH-S1528** | Band close |

**PH-S1528 ✅ (2026-07-27):** `policy_vision_sync_depth.rs`; `POLICY_VISION_SYNC_SLICES`; `--policy-vision-sync`; `VERIFY_POLICY_VISION_SYNC`; `POLICIES_VISION_SYNC.md`; `galaxy_horizon_bands_02::galaxy_horizon_s1519_integration`. Phase D Policies vision-sync closed.

## Band 87 — Policies docs-canon (PH-S1509…S1518, ✅)

| Sprint | Фокус |
|--------|--------|
| **PH-S1509** | `policy_docs_canon_depth` scaffold |
| **PH-S1510** | Slice aggregate (`POLICIES_*.md`) |
| **PH-S1511** | Criteria contracts |
| **PH-S1512** | `VERIFY_POLICY_DOCS_CANON` + quick `--policy-docs-canon` |
| **PH-S1513** | Stand smoke export shape band 87 |
| **PH-S1514** | `poolai-loc-audit --policy-docs-canon` |
| **PH-S1515** | Docs `POLICIES_DOCS_CANON.md` + canon |
| **PH-S1516** | vision-sync --check |
| **PH-S1517** | Ratio hold advisory |
| **PH-S1518** | Band close |

**PH-S1518 ✅ (2026-07-27):** `policy_docs_canon_depth.rs`; `POLICY_DOCS_CANON_SLICES`; `--policy-docs-canon`; `VERIFY_POLICY_DOCS_CANON`; `POLICIES_DOCS_CANON.md`; `galaxy_horizon_bands_02::galaxy_horizon_s1509_integration`. Phase D Policies docs-canon closed.

## Band 86 — Policies loc-audit aggregate (PH-S1499…S1508, ✅)

| Sprint | Фокус |
|--------|--------|
| **PH-S1499** | `policy_loc_audit_depth` scaffold |
| **PH-S1500** | Slice aggregate (phase-D `policy*`) |
| **PH-S1501** | Criteria contracts |
| **PH-S1502** | `VERIFY_POLICY_LOC_AUDIT` + quick `--policy-loc-audit` |
| **PH-S1503** | Stand smoke export shape band 86 |
| **PH-S1504** | `poolai-loc-audit --policy-loc-audit` |
| **PH-S1505** | Docs `POLICIES_LOC_AUDIT.md` + canon |
| **PH-S1506** | vision-sync --check |
| **PH-S1507** | Ratio hold advisory |
| **PH-S1508** | Band close |

**PH-S1508 ✅ (2026-07-27):** `policy_loc_audit_depth.rs`; `POLICY_LOC_AUDIT_SLICES`; `--policy-loc-audit`; `VERIFY_POLICY_LOC_AUDIT`; `POLICIES_LOC_AUDIT.md`; `galaxy_horizon_bands_02::galaxy_horizon_s1499_integration`. Phase D Policies loc-audit aggregate closed.

## Band 85 — Policies stand smoke (PH-S1489…S1498, ✅)

| Sprint | Фокус |
|--------|--------|
| **PH-S1489** | `policy_stand_smoke_depth` scaffold |
| **PH-S1490** | Live store wire smoke `GET /policy/store` |
| **PH-S1491** | Live security policies query smoke |
| **PH-S1492** | Live policy-field fixture smoke |
| **PH-S1493** | CLI `--policy-stand-smoke` |
| **PH-S1494** | `poolai-loc-audit --policy-stand-smoke` |
| **PH-S1495** | `VERIFY_POLICY_STAND_SMOKE` |
| **PH-S1496** | Docs `POLICIES_STAND_SMOKE.md` + canon |
| **PH-S1497** | Ratio hold advisory |
| **PH-S1498** | Band close |

**PH-S1498 ✅ (2026-07-25):** `policy_stand_smoke_depth.rs`; `smoke_policy_store_wire` / `smoke_policy_policies_query` / `smoke_policy_field_fixtures`; `--policy-stand-smoke` (stand smoke + loc-audit); `VERIFY_POLICY_STAND_SMOKE`; `POLICIES_STAND_SMOKE.md`; `galaxy_horizon_bands_02::galaxy_horizon_s1489_integration`. Phase D Policies stand smoke closed.

## Band 84 — Policies admin/ops glue (PH-S1479…S1488, ✅)

| Sprint | Фокус |
|--------|--------|
| **PH-S1479** | `policy_admin_ops_depth` scaffold |
| **PH-S1480** | Admin policy store-wire status strip |
| **PH-S1481** | Admin policy query ops glue |
| **PH-S1482** | Admin policy ops HTML contracts |
| **PH-S1483** | i18n Policies admin ops keys |
| **PH-S1484** | `VERIFY_POLICY_ADMIN_OPS` + `--policy-admin-ops` |
| **PH-S1485** | Stand smoke + loc-audit `--policy-admin-ops` |
| **PH-S1486** | Docs `POLICIES_ADMIN_OPS.md` + canon |
| **PH-S1487** | vision-sync + ratio hold |
| **PH-S1488** | Band close |

**PH-S1488 ✅ (2026-07-25):** `policy_admin_ops_depth.rs`; `#policy-store-badge` ← `GET /policy/store`; `refreshSecurityPolicies`; `--policy-admin-ops`; `VERIFY_POLICY_ADMIN_OPS`; `POLICIES_ADMIN_OPS.md`; `galaxy_horizon_bands_02::galaxy_horizon_s1479_integration`. Phase D Policies admin/ops glue closed.

## Band 83 — Policies API contracts (PH-S1469…S1478, ✅)

| Sprint | Фокус |
|--------|--------|
| **PH-S1469** | `policy_api_contracts_depth` scaffold |
| **PH-S1470** | Policy query HTTP lifecycle |
| **PH-S1471** | `GET /policy/store` wire status |
| **PH-S1472** | OpenAPI `PolicyStoreWire` |
| **PH-S1473** | Policy field validation fixtures |
| **PH-S1474** | `VERIFY_POLICY_API` + `--policy-api` |
| **PH-S1475** | Stand smoke + loc-audit `--policy-api` |
| **PH-S1476** | Docs `POLICIES_API.md` + canon |
| **PH-S1477** | vision-sync + ratio hold |
| **PH-S1478** | Band close |

**PH-S1478 ✅ (2026-07-25):** `policy_api_contracts_depth.rs`; `GET /policy/store`; query filters + validate fixtures; `--policy-api`; `VERIFY_POLICY_API`; `POLICIES_API.md`; `galaxy_horizon_bands_02::galaxy_horizon_s1469_integration`. Phase D Policies API contracts closed.

## Band 82 — Policies store wire (PH-S1459…S1468, ✅)

| Sprint | Фокус |
|--------|--------|
| **PH-S1459** | `policy_store_depth` scaffold |
| **PH-S1460** | `policy_store_wire` durable path |
| **PH-S1461** | store wire contracts |
| **PH-S1462** | `VERIFY_POLICY_STORE` + `--policy-store` |
| **PH-S1463** | Stand smoke `policy_store` export |
| **PH-S1464** | poolai-loc-audit `--policy-store` |
| **PH-S1465** | Docs `POLICIES_STORE.md` + canon |
| **PH-S1466** | vision-sync --check |
| **PH-S1467** | Ratio hold advisory |
| **PH-S1468** | Band close |

**PH-S1468 ✅ (2026-07-25):** `policy_store_depth.rs`; `POOLAI_POLICY_DATA_DIR`; `policy_store_wire()`; `--policy-store`; `VERIFY_POLICY_STORE`; `POLICIES_STORE.md`; `galaxy_horizon_bands_02::galaxy_horizon_s1459_integration`. Phase D Policies store wire closed.

## Band 81 — Policies depth scaffold (PH-S1449…S1458, ✅)

| Sprint | Фокус |
|--------|--------|
| **PH-S1449** | `policy_depth` scaffold |
| **PH-S1450** | `policy` store/wire slice |
| **PH-S1451** | `policy` API contracts |
| **PH-S1452** | `policy` admin/ops glue |
| **PH-S1453** | Stand smoke `policy` export |
| **PH-S1454** | poolai-loc-audit `--policy` |
| **PH-S1455** | Docs `POLICIES_DEPTH.md` + canon |
| **PH-S1456** | vision-sync --check |
| **PH-S1457** | Ratio hold advisory |
| **PH-S1458** | Band close |

**PH-S1458 ✅ (2026-07-24):** `policy_depth.rs`; `POOLAI_POLICY_STORE`; `--policy`; `VERIFY_POLICY`; `POLICIES_DEPTH.md`; `galaxy_horizon_bands_02::galaxy_horizon_s1449_integration`. Phase D Policies depth closed.

## Band 80 — Audit horizon close (PH-S1439…S1448, ✅)

| Sprint | Фокус |
|--------|--------|
| **PH-S1439** | `audit_horizon_depth` ui-core module |
| **PH-S1440** | Slice aggregate (phase-C audit*) |
| **PH-S1441** | Criteria contracts |
| **PH-S1442** | `VERIFY_AUDIT_HORIZON` + quick |
| **PH-S1443** | Stand smoke export shape |
| **PH-S1444** | `poolai-loc-audit --audit-horizon` |
| **PH-S1445** | `AUDIT_HORIZON.md` + canon |
| **PH-S1446** | vision-sync --check |
| **PH-S1447** | Ratio hold advisory |
| **PH-S1448** | Band close |

**PH-S1448 ✅ (2026-07-24):** `audit_horizon_depth.rs`; `AUDIT_HORIZON_SLICES`; `--audit-horizon`; `VERIFY_AUDIT_HORIZON`; `AUDIT_HORIZON.md`; `galaxy_horizon_bands_02::galaxy_horizon_s1439_integration`. Phase C Audit closed.

## Band 79 — Audit ratio-advisory (PH-S1429…S1438, ✅)

| Sprint | Фокус |
|--------|--------|
| **PH-S1429** | `audit_ratio_advisory_depth` ui-core module |
| **PH-S1430** | Slice aggregate (prior audit*) |
| **PH-S1431** | Criteria contracts |
| **PH-S1432** | `VERIFY_AUDIT_RATIO_ADVISORY` + quick |
| **PH-S1433** | Stand smoke export shape |
| **PH-S1434** | `poolai-loc-audit --audit-ratio-advisory` |
| **PH-S1435** | `AUDIT_RATIO_ADVISORY.md` + canon |
| **PH-S1436** | vision-sync --check |
| **PH-S1437** | Ratio hold advisory |
| **PH-S1438** | Band close |

**PH-S1438 ✅ (2026-07-24):** `audit_ratio_advisory_depth.rs`; `AUDIT_RATIO_ADVISORY_SLICES`; `--audit-ratio-advisory`; `VERIFY_AUDIT_RATIO_ADVISORY`; `AUDIT_RATIO_ADVISORY.md`; `galaxy_horizon_bands_02::galaxy_horizon_s1429_integration`. Phase C Audit ratio-advisory closed.

## Band 78 — Audit vision-sync (PH-S1419…S1428, ✅)

| Sprint | Фокус |
|--------|--------|
| **PH-S1419** | `audit_vision_sync_depth` ui-core module |
| **PH-S1420** | Vision slice aggregate stub |
| **PH-S1421** | Criteria contracts |
| **PH-S1422** | `VERIFY_AUDIT_VISION_SYNC` + quick |
| **PH-S1423** | Stand smoke export shape |
| **PH-S1424** | `poolai-loc-audit --audit-vision-sync` |
| **PH-S1425** | `AUDIT_VISION_SYNC.md` + canon |
| **PH-S1426** | vision-sync --check |
| **PH-S1427** | Ratio hold advisory |
| **PH-S1428** | Band close |

**PH-S1428 ✅ (2026-07-24):** `audit_vision_sync_depth.rs`; `AUDIT_VISION_SYNC_SLICES`; `--audit-vision-sync`; `VERIFY_AUDIT_VISION_SYNC`; `AUDIT_VISION_SYNC.md`; `galaxy_horizon_bands_02::galaxy_horizon_s1419_integration`. Phase C Audit vision-sync closed.

## Band 77 — Audit docs canon (PH-S1409…S1418, ✅)

| Sprint | Фокус |
|--------|--------|
| **PH-S1409** | `audit_docs_canon_depth` ui-core module |
| **PH-S1410** | Slice aggregate (`AUDIT_*.md`) |
| **PH-S1411** | Criteria contracts |
| **PH-S1412** | `VERIFY_AUDIT_DOCS_CANON` + quick |
| **PH-S1413** | Stand smoke export shape |
| **PH-S1414** | `poolai-loc-audit --audit-docs-canon` |
| **PH-S1415** | `AUDIT_DOCS_CANON.md` + canon |
| **PH-S1416** | vision-sync --check |
| **PH-S1417** | Ratio hold advisory |
| **PH-S1418** | Band close |

**PH-S1418 ✅ (2026-07-24):** `audit_docs_canon_depth.rs`; `AUDIT_DOCS_CANON_SLICES`; `--audit-docs-canon`; `VERIFY_AUDIT_DOCS_CANON`; `AUDIT_DOCS_CANON.md`; `galaxy_horizon_bands_02::galaxy_horizon_s1409_integration`. Phase C Audit docs-canon closed.

## Band 76 — Audit loc-audit aggregate (PH-S1399…S1408, ✅)

| Sprint | Фокус |
|--------|--------|
| **PH-S1399** | `audit_loc_audit_depth` ui-core module |
| **PH-S1400** | Slice aggregate (audit→stand-smoke) |
| **PH-S1401** | Criteria contracts |
| **PH-S1402** | `VERIFY_AUDIT_LOC_AUDIT` + quick |
| **PH-S1403** | Stand smoke export shape |
| **PH-S1404** | `poolai-loc-audit --audit-loc-audit` |
| **PH-S1405** | `AUDIT_LOC_AUDIT.md` + canon |
| **PH-S1406** | vision-sync --check |
| **PH-S1407** | Ratio hold advisory |
| **PH-S1408** | Band close |

**PH-S1408 ✅ (2026-07-24):** `audit_loc_audit_depth.rs`; `AUDIT_LOC_AUDIT_SLICES`; `--audit-loc-audit`; `VERIFY_AUDIT_LOC_AUDIT`; `AUDIT_LOC_AUDIT.md`; `galaxy_horizon_bands_02::galaxy_horizon_s1399_integration`. Phase C Audit loc-audit aggregate closed.

## Band 75 — Audit stand smoke (PH-S1389…S1398, ✅)

| Sprint | Фокус |
|--------|--------|
| **PH-S1389** | `audit_stand_smoke_depth` ui-core module |
| **PH-S1390** | Live store wire smoke |
| **PH-S1391** | Live audit events query smoke |
| **PH-S1392** | Live event-field fixture smoke |
| **PH-S1393** | CLI `--audit-stand-smoke` |
| **PH-S1394** | `poolai-loc-audit --audit-stand-smoke` |
| **PH-S1395** | `VERIFY_AUDIT_STAND_SMOKE` |
| **PH-S1396** | `AUDIT_STAND_SMOKE.md` + canon |
| **PH-S1397** | Ratio hold advisory |
| **PH-S1398** | Band close |

**PH-S1398 ✅ (2026-07-24):** `audit_stand_smoke_depth.rs`; `smoke_audit_*`; `--audit-stand-smoke`; `VERIFY_AUDIT_STAND_SMOKE`; `AUDIT_STAND_SMOKE.md`; `galaxy_horizon_bands_02::galaxy_horizon_s1389_integration`. Phase C Audit stand smoke closed.

## Band 74 — Audit admin/ops glue (PH-S1379…S1388, ✅)

| Sprint | Фокус |
|--------|--------|
| **PH-S1379** | `audit_admin_ops_depth` ui-core module |
| **PH-S1380** | Admin audit store-wire status strip |
| **PH-S1381** | Admin audit query ops glue |
| **PH-S1382** | Admin audit ops HTML contracts |
| **PH-S1383** | i18n Audit admin ops keys |
| **PH-S1384** | `VERIFY_AUDIT_ADMIN_OPS` + quick `--audit-admin-ops` |
| **PH-S1385** | Stand smoke + loc-audit `--audit-admin-ops` |
| **PH-S1386** | `AUDIT_ADMIN_OPS.md` + canon |
| **PH-S1387** | Ratio hold advisory |
| **PH-S1388** | Band close |

**PH-S1388 ✅ (2026-07-23):** `audit_admin_ops_depth.rs`; `#audit-store-badge`; `refreshAuditEvents`; `ADMIN_AUDIT_*` store/refresh; `--audit-admin-ops`; `VERIFY_AUDIT_ADMIN_OPS`; `AUDIT_ADMIN_OPS.md`; `galaxy_horizon_bands_02::galaxy_horizon_s1379_integration`. Phase C Audit admin/ops glue closed.

## Band 73 — Audit API contracts (PH-S1369…S1378, ✅)

| Sprint | Фокус |
|--------|--------|
| **PH-S1369** | `audit_api_contracts_depth` ui-core module |
| **PH-S1370** | Audit query HTTP lifecycle |
| **PH-S1371** | Store-wire status HTTP read |
| **PH-S1372** | OpenAPI `AuditStoreWire` + errors |
| **PH-S1373** | Event field validation fixtures |
| **PH-S1374** | `VERIFY_AUDIT_API` + quick `--audit-api` |
| **PH-S1375** | Stand smoke + loc-audit `--audit-api` |
| **PH-S1376** | `AUDIT_API.md` + canon |
| **PH-S1377** | vision-sync + ratio hold |
| **PH-S1378** | Band close |

## Band 72 — Audit store wire (PH-S1359…S1368, ✅)

| Sprint | Фокус |
|--------|--------|
| **PH-S1359** | `audit_store_depth` ui-core module |
| **PH-S1360** | Audit store wire durable path |
| **PH-S1361** | Store wire contracts |
| **PH-S1362** | `VERIFY_AUDIT_STORE` + quick `--audit-store` |
| **PH-S1363** | Stand smoke export shape band 72 |
| **PH-S1364** | `poolai-loc-audit --audit-store` |
| **PH-S1365** | `AUDIT_STORE.md` + canon |
| **PH-S1366** | vision-sync --check |
| **PH-S1367** | Ratio hold advisory |
| **PH-S1368** | Band close |

**§5.12:** **0** відкритих (band 72 ✅ — journal). **Vision:** rev **381**.

**PH-S1368 ✅ (2026-07-23):** `audit_store_depth.rs`; `audit_store_wire()`; `POOLAI_AUDIT_DATA_DIR`; `--audit-store`; `VERIFY_AUDIT_STORE`; `AUDIT_STORE.md`; `galaxy_horizon_bands_02::galaxy_horizon_s1359_integration`. Phase C Audit store wire closed.

## Band 71 — Audit depth scaffold (PH-S1349…S1358, ✅)

| Sprint | Фокус |
|--------|--------|
| **PH-S1349** | `audit_depth` ui-core module |
| **PH-S1350** | Audit store/wire slice stub |
| **PH-S1351** | Criteria contracts |
| **PH-S1352** | `VERIFY_AUDIT` + quick `--audit` |
| **PH-S1353** | Stand smoke export shape band 71 |
| **PH-S1354** | `poolai-loc-audit --audit` |
| **PH-S1355** | `AUDIT_DEPTH.md` + canon |
| **PH-S1356** | vision-sync --check |
| **PH-S1357** | Ratio hold advisory |
| **PH-S1358** | Band close |

**§5.12:** **0** відкритих (band 71 ✅ — journal). **Vision:** rev **381**.

**PH-S1358 ✅ (2026-07-23):** `audit_depth.rs`; `POOLAI_AUDIT_STORE`; `--audit`; `VERIFY_AUDIT`; `AUDIT_DEPTH.md`; `galaxy_horizon_bands_02::galaxy_horizon_s1349_integration`. Phase C Audit depth scaffold closed.

## Band 70 — SSO horizon close (PH-S1339…S1348, ✅)

| Sprint | Фокус |
|--------|--------|
| **PH-S1339** | `sso_horizon_depth` ui-core module |
| **PH-S1340** | Horizon slice aggregate stub (`SSO_HORIZON_SLICES`) |
| **PH-S1341** | Criteria contracts |
| **PH-S1342** | `VERIFY_SSO_HORIZON` + quick `--sso-horizon` |
| **PH-S1343** | Stand smoke export shape band 70 |
| **PH-S1344** | `poolai-loc-audit --sso-horizon` |
| **PH-S1345** | `SSO_HORIZON.md` + canon |
| **PH-S1346** | vision-sync --check |
| **PH-S1347** | Ratio hold advisory |
| **PH-S1348** | Band close |

**§5.12:** **0** відкритих (band 70 ✅ — journal). **Vision:** rev **381**.

**PH-S1348 ✅ (2026-07-23):** `sso_horizon_depth.rs`; `SSO_HORIZON_SLICES`; `--sso-horizon`; `VERIFY_SSO_HORIZON`; `SSO_HORIZON.md`; `galaxy_horizon_bands_02::galaxy_horizon_s1339_integration`. Phase B SSO horizon closed.

## Band 69 — SSO ratio advisory (PH-S1329…S1338, ✅)

| Sprint | Фокус |
|--------|--------|
| **PH-S1329** | `sso_ratio_advisory_depth` ui-core module |
| **PH-S1330** | Ratio-advisory slice aggregate stub (`SSO_RATIO_ADVISORY_SLICES`) |
| **PH-S1331** | Criteria contracts |
| **PH-S1332** | `VERIFY_SSO_RATIO_ADVISORY` + quick `--sso-ratio-advisory` |
| **PH-S1333** | Stand smoke export shape band 69 |
| **PH-S1334** | `poolai-loc-audit --sso-ratio-advisory` |
| **PH-S1335** | `SSO_RATIO_ADVISORY.md` + canon |
| **PH-S1336** | vision-sync --check |
| **PH-S1337** | Ratio hold advisory |
| **PH-S1338** | Band close |

**§5.12:** **0** відкритих (band 69 ✅ — journal). **Vision:** rev **381**.

**PH-S1338 ✅ (2026-07-23):** `sso_ratio_advisory_depth.rs`; `SSO_RATIO_ADVISORY_SLICES`; `--sso-ratio-advisory`; `VERIFY_SSO_RATIO_ADVISORY`; `SSO_RATIO_ADVISORY.md`; `galaxy_horizon_bands_02::galaxy_horizon_s1329_integration`. Phase B SSO ratio-advisory closed.

## Band 68 — SSO vision sync (PH-S1319…S1328, ✅)

| Sprint | Фокус |
|--------|--------|
| **PH-S1319** | `sso_vision_sync_depth` ui-core module |
| **PH-S1320** | Vision-sync slice aggregate stub (`SSO_VISION_SYNC_SLICES`) |
| **PH-S1321** | Criteria contracts |
| **PH-S1322** | `VERIFY_SSO_VISION_SYNC` + quick `--sso-vision-sync` |
| **PH-S1323** | Stand smoke export shape band 68 |
| **PH-S1324** | `poolai-loc-audit --sso-vision-sync` |
| **PH-S1325** | `SSO_VISION_SYNC.md` + canon |
| **PH-S1326** | vision-sync --check |
| **PH-S1327** | Ratio hold advisory |
| **PH-S1328** | Band close |

**§5.12:** **0** відкритих (band 68 ✅ — journal). **Vision:** rev **381**.

**PH-S1328 ✅ (2026-07-23):** `sso_vision_sync_depth.rs`; `SSO_VISION_SYNC_SLICES`; `--sso-vision-sync`; `VERIFY_SSO_VISION_SYNC`; `SSO_VISION_SYNC.md`; `galaxy_horizon_bands_02::galaxy_horizon_s1319_integration`. Phase B SSO vision-sync closed.

## Band 67 — SSO docs canon (PH-S1309…S1318, ✅)

| Sprint | Фокус |
|--------|--------|
| **PH-S1309** | `sso_docs_canon_depth` ui-core module |
| **PH-S1310** | Docs slice aggregate stub (`SSO_DOCS_CANON_SLICES`) |
| **PH-S1311** | Criteria contracts |
| **PH-S1312** | `VERIFY_SSO_DOCS_CANON` + quick `--sso-docs-canon` |
| **PH-S1313** | Stand smoke export shape band 67 |
| **PH-S1314** | `poolai-loc-audit --sso-docs-canon` |
| **PH-S1315** | `SSO_DOCS_CANON.md` + canon |
| **PH-S1316** | vision-sync --check |
| **PH-S1317** | Ratio hold advisory |
| **PH-S1318** | Band close |

**§5.12:** **0** відкритих (band 67 ✅ — journal). **Vision:** rev **381**.

**PH-S1318 ✅ (2026-07-23):** `sso_docs_canon_depth.rs`; `SSO_DOCS_CANON_SLICES`; `--sso-docs-canon`; `VERIFY_SSO_DOCS_CANON`; `SSO_DOCS_CANON.md`; `galaxy_horizon_bands_02::galaxy_horizon_s1309_integration`. Phase B SSO docs-canon closed.

## Band 66 — SSO loc-audit aggregate (PH-S1299…S1308, ✅)

| Sprint | Фокус |
|--------|--------|
| **PH-S1299** | `sso_loc_audit_depth` ui-core module |
| **PH-S1300** | Slice aggregate stub (`SSO_LOC_AUDIT_SLICES`) |
| **PH-S1301** | Criteria contracts |
| **PH-S1302** | `VERIFY_SSO_LOC_AUDIT` + quick `--sso-loc-audit` |
| **PH-S1303** | Stand smoke export shape band 66 |
| **PH-S1304** | `poolai-loc-audit --sso-loc-audit` |
| **PH-S1305** | `SSO_LOC_AUDIT.md` + canon |
| **PH-S1306** | vision-sync --check |
| **PH-S1307** | Ratio hold advisory |
| **PH-S1308** | Band close |

**§5.12:** **0** відкритих (band 66 ✅ — journal). **Vision:** rev **381**.

**PH-S1308 ✅ (2026-07-23):** `sso_loc_audit_depth.rs`; slice aggregate; `--sso-loc-audit`; `VERIFY_SSO_LOC_AUDIT`; `SSO_LOC_AUDIT.md`; `galaxy_horizon_bands_02::galaxy_horizon_s1299_integration`. Phase B SSO loc-audit aggregate closed.

## Band 65 — SSO stand smoke (PH-S1289…S1298, ✅)

| Sprint | Фокус |
|--------|--------|
| **PH-S1289** | `sso_stand_smoke_depth` ui-core module |
| **PH-S1290** | Live store wire smoke |
| **PH-S1291** | Live OAuth2/SAML CRUD smoke |
| **PH-S1292** | Live callback fixture smoke |
| **PH-S1293** | CLI `--sso-stand-smoke` |
| **PH-S1294** | `poolai-loc-audit --sso-stand-smoke` |
| **PH-S1295** | `VERIFY_SSO_STAND_SMOKE` |
| **PH-S1296** | `SSO_STAND_SMOKE.md` + canon |
| **PH-S1297** | Ratio hold advisory |
| **PH-S1298** | Band close |

**§5.12:** **0** відкритих (band 65 ✅ — journal). **Vision:** rev **381**.

**PH-S1298 ✅ (2026-07-22):** `sso_stand_smoke_depth.rs`; live store/CRUD/callback smoke; `--sso-stand-smoke`; `VERIFY_SSO_STAND_SMOKE`; `SSO_STAND_SMOKE.md`; `galaxy_horizon_bands_02::galaxy_horizon_s1289_integration`. Phase B SSO stand smoke closed.

## Band 64 — SSO admin/ops glue (PH-S1279…S1288, ✅)

| Sprint | Фокус |
|--------|--------|
| **PH-S1279** | `sso_admin_ops_depth` ui-core module |
| **PH-S1280** | Admin SSO store-wire status strip |
| **PH-S1281** | Admin OAuth2/SAML ops glue |
| **PH-S1282** | `sso_admin_ops_integration` contracts |
| **PH-S1283** | i18n ADMIN_SSO_* keys |
| **PH-S1284** | `VERIFY_SSO_ADMIN_OPS` + quick `--sso-admin-ops` |
| **PH-S1285** | Stand smoke + loc-audit `--sso-admin-ops` |
| **PH-S1286** | `SSO_ADMIN_OPS.md` + canon sync |
| **PH-S1287** | Ratio hold advisory |
| **PH-S1288** | Band close |

**§5.12:** **0** відкритих (band 64 ✅ — journal). **Vision:** rev **381**.

**PH-S1288 ✅ (2026-07-22):** `sso_admin_ops_depth.rs`; `#sso-store-badge`; OAuth2/SAML refresh glue; `ADMIN_SSO_*`; `--sso-admin-ops`; `VERIFY_SSO_ADMIN_OPS`; `SSO_ADMIN_OPS.md`; `galaxy_horizon_bands_02::galaxy_horizon_s1279_integration`. Phase B SSO admin/ops glue closed.

## Band 63 — SSO API contracts (PH-S1269…S1278, ✅)


| Sprint | Фокус |
|--------|--------|
| **PH-S1269** | `sso_api_contracts_depth` ui-core module |
| **PH-S1270** | OAuth2 HTTP CRUD lifecycle |
| **PH-S1271** | SAML HTTP CRUD lifecycle |
| **PH-S1272** | `GET /security/sso/store` wire read |
| **PH-S1273** | OpenAPI `SsoStoreWire` |
| **PH-S1274** | Callback fixtures (no live IdP) |
| **PH-S1275** | `VERIFY_SSO_API` + quick `--sso-api` |
| **PH-S1276** | Stand smoke + loc-audit `--sso-api` |
| **PH-S1277** | `SSO_API.md` + canon sync |
| **PH-S1278** | Band close |

**§5.12:** **0** відкритих (band 63 ✅). **Vision:** rev **381**. **Enterprise pending:** 870 (→ PH-S2148).

**PH-S1278 ✅ (2026-07-22):** `sso_api_contracts_depth.rs`; OAuth2/SAML HTTP CRUD; `GET /security/sso/store`; `SsoStoreWire`; `--sso-api`; `VERIFY_SSO_API`; `SSO_API.md`; `galaxy_horizon_bands_02::galaxy_horizon_s1269_integration`. Phase B SSO API contracts closed.

## Band 62 — SSO store wire (PH-S1259…S1268, ✅)

| Sprint | Фокус |
|--------|--------|
| **PH-S1259** | `sso_store_depth` ui-core module |
| **PH-S1260** | `sso_store_wire()` + `POOLAI_SSO_DATA_DIR` |
| **PH-S1261** | Criteria contracts (`sso_store_wire_integration`) |
| **PH-S1262** | `VERIFY_SSO_STORE` + quick `--sso-store` |
| **PH-S1263** | Stand smoke export shape band 62 |
| **PH-S1264** | `poolai-loc-audit --sso-store` |
| **PH-S1265** | `SSO_STORE.md` + canon sync |
| **PH-S1266** | vision-sync --check |
| **PH-S1267** | Ratio hold advisory |
| **PH-S1268** | Band close |

**§5.12:** **0** відкритих (band 62 ✅). **Vision:** rev **381**. **Enterprise pending:** 880 (→ PH-S2148).

**PH-S1268 ✅ (2026-07-22):** `sso_store_depth.rs`; `sso_store_wire()`; `POOLAI_SSO_DATA_DIR`; `--sso-store`; `VERIFY_SSO_STORE`; `SSO_STORE.md`; `galaxy_horizon_bands_02::galaxy_horizon_s1259_integration`. Phase B SSO store wire closed.

## Band 61 — SSO depth scaffold (PH-S1249…S1258, ✅)

| Sprint | Фокус |
|--------|--------|
| **PH-S1249** | `sso_depth` ui-core module |
| **PH-S1250** | `POOLAI_SSO_STORE` + SAML audience/NotOnOrAfter stub |
| **PH-S1251** | Criteria contracts (`sso_depth_audit`) |
| **PH-S1252** | `VERIFY_SSO` + quick `--sso` |
| **PH-S1253** | Stand smoke export shape band 61 |
| **PH-S1254** | `poolai-loc-audit --sso` |
| **PH-S1255** | `SSO_DEPTH.md` + canon sync |
| **PH-S1256** | vision-sync --check |
| **PH-S1257** | Ratio hold advisory |
| **PH-S1258** | Band close |

**§5.12:** **0** відкритих (band 61 ✅). **Vision:** rev **381**. **Enterprise pending:** 890 (→ PH-S2148).

**PH-S1258 ✅ (2026-07-21):** `sso_depth.rs`; `POOLAI_SSO_STORE`; SAML audience/time stub; `--sso`; `VERIFY_SSO`; `SSO_DEPTH.md`; `galaxy_horizon_bands_02::galaxy_horizon_s1249_integration`. Phase B SSO depth scaffold closed.

## Band 60 — Tenant horizon close (PH-S1239…S1248, ✅)

| Sprint | Фокус |
|--------|--------|
| **PH-S1239** | `tenant_horizon_depth` ui-core module |
| **PH-S1240** | Phase-A slice aggregate (`TENANT_HORIZON_SLICES`) |
| **PH-S1241** | Criteria contracts (`tenant_horizon_integration`) |
| **PH-S1242** | `VERIFY_TENANT_HORIZON` + quick `--tenant-horizon` |
| **PH-S1243** | Stand smoke export shape band 60 |
| **PH-S1244** | `poolai-loc-audit --tenant-horizon` |
| **PH-S1245** | `TENANT_HORIZON.md` + canon sync |
| **PH-S1246** | vision-sync --check |
| **PH-S1247** | Ratio hold advisory |
| **PH-S1248** | Band close |

**§5.12:** **0** відкритих (band 60 ✅). **Vision:** rev **381**. **Enterprise pending:** 900 (→ PH-S2148).

**PH-S1248 ✅ (2026-07-21):** `tenant_horizon_depth.rs`; `TENANT_HORIZON_SLICES`; `--tenant-horizon`; `VERIFY_TENANT_HORIZON`; `TENANT_HORIZON.md`; `galaxy_horizon_bands_02::galaxy_horizon_s1239_integration`. Phase A Tenants closed.

## Band 59 — Tenant ratio advisory (PH-S1229…S1238, ✅)

| Sprint | Фокус |
|--------|--------|
| **PH-S1229** | `tenant_ratio_advisory_depth` ui-core module |
| **PH-S1230** | SQLite restart-safe CRUD + slice aggregate (`TENANT_RATIO_ADVISORY_SLICES`) |
| **PH-S1231** | Criteria contracts (`tenant_ratio_advisory_integration` + sqlite durable) |
| **PH-S1232** | `VERIFY_TENANT_RATIO_ADVISORY` + quick `--tenant-ratio-advisory` |
| **PH-S1233** | Stand smoke export shape band 59 |
| **PH-S1234** | `poolai-loc-audit --tenant-ratio-advisory` |
| **PH-S1235** | `TENANT_RATIO_ADVISORY.md` + canon sync |
| **PH-S1236** | vision-sync --check |
| **PH-S1237** | Ratio hold advisory |
| **PH-S1238** | Band close |

**§5.12:** **0** відкритих (band 59 ✅). **Vision:** rev **381** (після sync). **Enterprise pending:** 910 (→ PH-S2148).

**PH-S1238 ✅ (2026-07-21):** `tenant_ratio_advisory_depth.rs`; `persist_tenant_to_sqlite`; `--tenant-ratio-advisory`; `VERIFY_TENANT_RATIO_ADVISORY`; `TENANT_RATIO_ADVISORY.md`; `galaxy_horizon_bands_02::galaxy_horizon_s1229_integration`.

## Band 58 — Tenant vision sync (PH-S1219…S1228, ✅)

| Sprint | Фокус |
|--------|--------|
| **PH-S1219** | `tenant_vision_sync_depth` ui-core module |
| **PH-S1220** | Slice aggregate stub (`TENANT_VISION_SYNC_SLICES`) |
| **PH-S1221** | Criteria contracts (`tenant_vision_sync_integration`) |
| **PH-S1222** | `VERIFY_TENANT_VISION_SYNC` + quick `--tenant-vision-sync` |
| **PH-S1223** | Stand smoke export shape band 58 |
| **PH-S1224** | `poolai-loc-audit --tenant-vision-sync` |
| **PH-S1225** | `TENANT_VISION_SYNC.md` + canon sync |
| **PH-S1226** | vision-sync --check |
| **PH-S1227** | Ratio hold advisory |
| **PH-S1228** | Band close |

**§5.12:** **0** відкритих (band 58 ✅). **Vision:** rev **381** (після sync). **Enterprise pending:** 920 (→ PH-S2148).

**PH-S1228 ✅ (2026-07-21):** `tenant_vision_sync_depth.rs`; slice aggregate; `--tenant-vision-sync`; `VERIFY_TENANT_VISION_SYNC`; `TENANT_VISION_SYNC.md`; `galaxy_horizon_bands_02::galaxy_horizon_s1219_integration`.

## Band 57 — Tenant docs canon (PH-S1209…S1218, ✅)

| Sprint | Фокус |
|--------|--------|
| **PH-S1209** | `tenant_docs_canon_depth` ui-core module |
| **PH-S1210** | Slice aggregate stub (`TENANT_DOCS_CANON_SLICES`) |
| **PH-S1211** | Criteria contracts (`tenant_docs_canon_integration`) |
| **PH-S1212** | `VERIFY_TENANT_DOCS_CANON` + quick `--tenant-docs-canon` |
| **PH-S1213** | Stand smoke export shape band 57 |
| **PH-S1214** | `poolai-loc-audit --tenant-docs-canon` |
| **PH-S1215** | `TENANT_DOCS_CANON.md` + canon sync |
| **PH-S1216** | vision-sync --check |
| **PH-S1217** | Ratio hold advisory |
| **PH-S1218** | Band close |

**§5.12:** **0** відкритих (band 57 ✅). **Vision:** rev **381**. **Enterprise pending:** 930 (→ PH-S2148).

**PH-S1218 ✅ (2026-07-21):** `tenant_docs_canon_depth.rs`; slice aggregate; `--tenant-docs-canon`; `VERIFY_TENANT_DOCS_CANON`; `TENANT_DOCS_CANON.md`; `galaxy_horizon_bands_02::galaxy_horizon_s1209_integration`.

## Band 56 — Tenant loc-audit aggregate (PH-S1199…S1208, ✅)

| Sprint | Фокус |
|--------|--------|
| **PH-S1199** | `tenant_loc_audit_depth` ui-core module |
| **PH-S1200** | Slice aggregate stub (`TENANT_LOC_AUDIT_SLICES`) |
| **PH-S1201** | Criteria contracts (`tenant_loc_audit_integration`) |
| **PH-S1202** | `VERIFY_TENANT_LOC_AUDIT` + quick `--tenant-loc-audit` |
| **PH-S1203** | Stand smoke export shape band 56 |
| **PH-S1204** | `poolai-loc-audit --tenant-loc-audit` |
| **PH-S1205** | `TENANT_LOC_AUDIT.md` + canon sync |
| **PH-S1206** | vision-sync --check |
| **PH-S1207** | Ratio hold advisory |
| **PH-S1208** | Band close |

**§5.12:** **0** відкритих (band 56 ✅). **Vision:** rev **381** (після sync). **Enterprise pending:** 940 (→ PH-S2148).

**PH-S1208 ✅ (2026-07-21):** `tenant_loc_audit_depth.rs`; slice aggregate; `--tenant-loc-audit`; `VERIFY_TENANT_LOC_AUDIT`; `TENANT_LOC_AUDIT.md`; `galaxy_horizon_bands_02::galaxy_horizon_s1199_integration`.

## Band 55 — Tenant stand smoke (PH-S1189…S1198, ✅)

| Sprint | Фокус |
|--------|--------|
| **PH-S1189** | `tenant_stand_smoke_depth` ui-core module |
| **PH-S1190** | Live stand smoke `GET /tenants/store` |
| **PH-S1191** | Live stand smoke tenant CRUD |
| **PH-S1192** | Live stand smoke usage + quota + isolation |
| **PH-S1193** | CLI `--tenant-stand-smoke` + export suite |
| **PH-S1194** | `poolai-loc-audit --tenant-stand-smoke` |
| **PH-S1195** | `VERIFY_TENANT_STAND_SMOKE` + quick flag |
| **PH-S1196** | `TENANT_STAND_SMOKE.md` + canon sync |
| **PH-S1197** | Ratio hold advisory |
| **PH-S1198** | Band close |

**§5.12:** **0** відкритих (band 55 ✅). **Vision:** rev **381** (після sync). **Enterprise pending:** 950 (→ PH-S2148).

**PH-S1198 ✅ (2026-07-21):** `tenant_stand_smoke_depth.rs`; live store/CRUD/usage; `--tenant-stand-smoke`; `VERIFY_TENANT_STAND_SMOKE`; `TENANT_STAND_SMOKE.md`; `galaxy_horizon_bands_02::galaxy_horizon_s1189_integration`.

## Band 54 — Tenant admin/ops glue (PH-S1179…S1188, ✅)

| Sprint | Фокус |
|--------|--------|
| **PH-S1179** | `tenant_admin_ops_depth` ui-core module |
| **PH-S1180** | Admin store-wire status strip |
| **PH-S1181** | Admin usage + quota ops glue |
| **PH-S1182** | Admin ops HTML contracts |
| **PH-S1183** | i18n store/usage/quota keys |
| **PH-S1184** | `VERIFY_TENANT_ADMIN_OPS` + quick `--tenant-admin-ops` |
| **PH-S1185** | Stand smoke + loc-audit `--tenant-admin-ops` |
| **PH-S1186** | `TENANT_ADMIN_OPS.md` + canon sync |
| **PH-S1187** | Ratio hold advisory |
| **PH-S1188** | Band close |

**§5.12:** **0** відкритих (band 54 ✅). **Vision:** rev **381** (після sync). **Enterprise pending:** 960 (→ PH-S2148).

**PH-S1188 ✅ (2026-07-20):** `tenant_admin_ops_depth.rs`; store strip; usage/quota glue; `VERIFY_TENANT_ADMIN_OPS`; `TENANT_ADMIN_OPS.md`; `galaxy_horizon_bands_02::galaxy_horizon_s1179_integration`.

## Band 53 — Tenant API contracts (PH-S1169…S1178, ✅)

| Sprint | Фокус |
|--------|--------|
| **PH-S1169** | `tenant_api_contracts_depth` ui-core module |
| **PH-S1170** | HTTP CRUD lifecycle contracts |
| **PH-S1171** | Quota + usage HTTP contracts |
| **PH-S1172** | Cross-tenant isolation API |
| **PH-S1173** | `GET /tenants/store` wire read |
| **PH-S1174** | OpenAPI `TenantStoreWire` + errors |
| **PH-S1175** | `VERIFY_TENANT_API` + quick `--tenant-api` |
| **PH-S1176** | Stand smoke + loc-audit `--tenant-api` |
| **PH-S1177** | `TENANT_API.md` + canon sync |
| **PH-S1178** | Band close |

**§5.12:** **0** відкритих (band 53 ✅). **Vision:** rev **381** (після sync). **Enterprise pending:** 970 (→ PH-S2148).

**PH-S1178 ✅ (2026-07-20):** `tenant_api_contracts_depth.rs`; HTTP CRUD/quota/isolation; `GET /tenants/store`; `VERIFY_TENANT_API`; `TENANT_API.md`; `galaxy_horizon_bands_02::galaxy_horizon_s1169_integration`.

## Band 52 — Tenant store wire (PH-S1159…S1168, ✅)

| Sprint | Фокус |
|--------|--------|
| **PH-S1159** | `tenant_depth` ui-core module |
| **PH-S1160** | `tenant_store_wire()` + `POOLAI_TENANT_DATA_DIR` |
| **PH-S1161** | `tenant_store_wire_integration` contracts |
| **PH-S1162** | `VERIFY_TENANT_STORE` + quick `--tenant-store` |
| **PH-S1163** | Stand smoke export shape |
| **PH-S1164** | `poolai-loc-audit --tenant-store` |
| **PH-S1165** | RUN_LOCAL / RUST_RATIO / TENANT_STORE sync |
| **PH-S1166** | vision-sync --check |
| **PH-S1167** | Ratio hold advisory |
| **PH-S1168** | Band close |

**§5.12:** **0** відкритих (band 52 ✅). **Vision:** rev **381** (після sync). **Enterprise pending:** 980 (→ PH-S2148).

**PH-S1168 ✅ (2026-07-20):** `tenant_depth.rs`; `tenant_store_wire()`; `--tenant-store`; `VERIFY_TENANT_STORE`; `TENANT_STORE.md`; `galaxy_horizon_bands_02::galaxy_horizon_s1159_integration`.

## Band 51 — Tenant persistence scaffold (PH-S1149…S1158, ✅)

| Sprint | Фокус |
|--------|--------|
| **PH-S1149** | `tenant_persistence_depth` ui-core module |
| **PH-S1150** | `poolai-loc-audit --tenant-persist` |
| **PH-S1151** | `tenant_persistence_audit` test |
| **PH-S1152** | `POOLAI_TENANT_STORE` + `tenant_store_mode()` |
| **PH-S1153** | `VERIFY_TENANT_PERSIST` verify hook |
| **PH-S1154** | `quick --tenant-persist` |
| **PH-S1155** | Stand smoke export shape |
| **PH-S1156** | RUN_LOCAL / RUST_RATIO / GALAXY sync |
| **PH-S1157** | `TENANT_PERSIST.md` + master backlog 1000 |
| **PH-S1158** | Band close |

**§5.12:** **0** відкритих (band 51 ✅). **Vision:** rev **381**.

**PH-S1158 ✅ (2026-07-19):** `tenant_persistence_depth.rs`; `--tenant-persist`; `VERIFY_TENANT_PERSIST`; `PH_S_MASTER_BACKLOG_1000.md`; FM §5.14b/§5.17; `galaxy_horizon_bands_02::galaxy_horizon_s1149_integration`.

## Band 50 — CI canon gate (PH-S1139…S1148, ✅)

| Sprint | Фокус |
|--------|--------|
| **PH-S1139** | `ci_canon_depth` ui-core module |
| **PH-S1140** | `poolai-loc-audit --ci-canon` |
| **PH-S1141** | `ci_canon_audit` test |
| **PH-S1142** | `VERIFY_CI_CANON` + verify-dev-stand hook |
| **PH-S1143** | `quick --ci-canon` + openapi-gap-audit |
| **PH-S1144** | Stand smoke CI canon export shape |
| **PH-S1145** | RUN_LOCAL.md band 50 ops sync |
| **PH-S1146** | RUST_RATIO + GALAXY_GRID_ROADMAP band 50 sync |
| **PH-S1147** | `CI_CANON.md` canon gate docs |
| **PH-S1148** | Band close |

**§5.12:** **0** відкритих (band 50 ✅). **Vision:** rev **381**.

**PH-S1148 ✅ (2026-07-19):** `ci_canon_depth.rs`; `--ci-canon`; `VERIFY_CI_CANON`; `quick --ci-canon`; `galaxy_horizon_bands_02::galaxy_horizon_s1139_integration`; local dual-gate (test-ci + openapi-gap + rust-ratio advisory).

## Band 49 — Pre-push vision canon gate (PH-S1129…S1138, ✅)

| Sprint | Фокус |
|--------|--------|
| **PH-S1129** | `pre_push_hook_depth` ui-core module |
| **PH-S1130** | `poolai-loc-audit --pre-push-canon` |
| **PH-S1131** | `pre_push_hook_audit` test |
| **PH-S1132** | `poolai-vision-sync` canon doc validation |
| **PH-S1133** | `bin/pre-push-hook.sh` + install script |
| **PH-S1134** | `VERIFY_PRE_PUSH_CANON` + `quick --pre-push-canon` |
| **PH-S1135** | RUN_LOCAL.md band 49 ops sync |
| **PH-S1136** | RUST_RATIO + GALAXY_GRID_ROADMAP band 49 sync |
| **PH-S1137** | PRE_PUSH_HOOK.md canon gate docs |
| **PH-S1138** | Band close |

**§5.12:** **0** відкритих (band 49 ✅). **Vision:** rev **381**.

**PH-S1138 ✅ (2026-07-19):** `pre_push_hook_depth.rs`; `--pre-push-canon`; `VERIFY_PRE_PUSH_CANON`; `quick --pre-push-canon`; `galaxy_horizon_bands_02::galaxy_horizon_s1129_integration`; `poolai-vision-sync` canon doc `--check`.

## Band 48 — Galaxy edge verification horizon (PH-S1119…S1128, ✅)

| Sprint | Фокус |
|--------|--------|
| **PH-S1119** | `galaxy_edge_verification_depth` ui-core module |
| **PH-S1120** | `poolai-loc-audit --edge-verification-advisory` |
| **PH-S1121** | `galaxy_edge_verification_audit` test |
| **PH-S1122** | `GET /api/v1/grid/edge-verification-metrics` |
| **PH-S1123** | Grid stub + stand smoke parity v4 |
| **PH-S1124** | Admin updates-compat edge-verification wasm strip |
| **PH-S1125** | `VERIFY_EDGE_VERIFICATION` + `quick --edge-verification` |
| **PH-S1126** | RUN_LOCAL.md band 48 ops sync |
| **PH-S1127** | RUST_RATIO + GALAXY_GRID_ROADMAP band 48 sync |
| **PH-S1128** | Band close |

**§5.12:** **0** відкритих (band 48 ✅). **Vision:** rev **381**.

**PH-S1128 ✅ (2026-07-18):** `galaxy_edge_verification_depth.rs`; `--edge-verification-advisory`; `VERIFY_EDGE_VERIFICATION`; `quick --edge-verification`; `galaxy_horizon_bands_02::galaxy_horizon_s1119_integration`; edge-verification-metrics HTTP wire.

## Band 47 — STABLE touch-up (PH-S1109…S1118, ✅)

| Sprint | Фокус |
|--------|--------|
| **PH-S1109** | `stable_state_touchup_depth` ui-core module |
| **PH-S1110** | `poolai-loc-audit --stable-touchup` |
| **PH-S1111** | `stable_state_touchup_audit` test |
| **PH-S1112** | STABLE criteria registry |
| **PH-S1113** | `VERIFY_STABLE_TOUCHUP` verify hook |
| **PH-S1114** | `quick --stable-touchup` + stand smoke export shape |
| **PH-S1115** | RUN_LOCAL.md band 47 ops sync |
| **PH-S1116** | RUST_RATIO_STRATEGY band 47 sync |
| **PH-S1117** | GALAXY_GRID_ROADMAP + STABLE touch-up |
| **PH-S1118** | Band close |

**§5.12:** **0** відкритих (band 47 ✅). **Vision:** rev **381**.

**PH-S1118 ✅ (2026-07-18):** `stable_state_touchup_depth.rs`; `--stable-touchup`; `VERIFY_STABLE_TOUCHUP`; `quick --stable-touchup`; `galaxy_horizon_bands_02::galaxy_horizon_s1109_integration`; vision **rev 320**.

**Vision feed fix (2026-07-18):** `poolai-vision-sync` — `last_sprint_closed` / feed ticker by highest PH-S serial; `next_sprint` from Master horizon when §5.12 open=0.

## Band 46 — Ratio/rust migration advisory (PH-S1099…S1108, ✅)

| Sprint | Фокус |
|--------|--------|
| **PH-S1099** | `rust_migration_advisory_depth` ui-core module |
| **PH-S1100** | `poolai-loc-audit --migration-advisory` |
| **PH-S1101** | `rust_migration_advisory_audit` test |
| **PH-S1102** | Admin JS migration candidate registry |
| **PH-S1103** | `VERIFY_MIGRATION_ADVISORY` verify hook |
| **PH-S1104** | `quick --migration-advisory` + stand smoke export shape |
| **PH-S1105** | RUN_LOCAL.md band 46 ops sync |
| **PH-S1106** | RUST_RATIO_STRATEGY band 46 sync |
| **PH-S1107** | GALAXY_GRID_ROADMAP + rust ratio |
| **PH-S1108** | Band close |

**§5.12:** **0** відкритих (band 46 ✅). **Vision:** rev **381**.

**PH-S1108 ✅ (2026-07-18):** `rust_migration_advisory_depth.rs`; `--migration-advisory`; `VERIFY_MIGRATION_ADVISORY`; `quick --migration-advisory`; `galaxy_horizon_bands_02::galaxy_horizon_s1099_integration`; vision **rev 318**.

## Band 45 — Stand smoke + RUN_LOCAL ops (PH-S1089…S1098, ✅)

| Sprint | Фокус |
|--------|--------|
| **PH-S1089** | RUN_LOCAL health export shape |
| **PH-S1090** | Monitoring alerts stand smoke |
| **PH-S1091** | Monitoring dashboards stand smoke |
| **PH-S1092** | VM instances stand smoke |
| **PH-S1093** | `--run-local-smoke` CLI subset |
| **PH-S1094** | `verify-dev-stand` stand smoke hook |
| **PH-S1095** | `run-poolai quick --stand-smoke` |
| **PH-S1096** | RUN_LOCAL.md band 45 ops sync |
| **PH-S1097** | GALAXY_GRID_ROADMAP + rust ratio |
| **PH-S1098** | Band close |

**§5.12:** **0** відкритих (band 45 ✅). **Vision:** rev **381**.

**PH-S1098 ✅ (2026-07-18):** `stand_smoke_run_local_depth.rs`; `--run-local-smoke`; `VERIFY_STAND_SMOKE`; `quick --stand-smoke`; `galaxy_horizon_bands_02::galaxy_horizon_s1089_integration`; vision **rev 317**.

## Band 44 — Admin wasm slim panels (PH-S1079…S1088, ✅)

| Sprint | Фокус |
|--------|--------|
| **PH-S1079** | Monitoring alerts wasm slim depth |
| **PH-S1080** | Monitoring dashboards wasm slim depth |
| **PH-S1081** | Instances + Telegram seats depth |
| **PH-S1082** | Virtual nodes + network profiles depth |
| **PH-S1083** | Grid prefetch/locality strips depth |
| **PH-S1084** | Grid governance/fee-split strips depth |
| **PH-S1085** | `admin/mod.rs` wasm glue regression |
| **PH-S1086** | `admin_wasm_slim_depth` ui-core module |
| **PH-S1087** | GALAXY_GRID_ROADMAP + rust ratio advisory |
| **PH-S1088** | Band close |

**§5.12:** **0** відкритих (band 44 ✅). **Vision:** rev **381**.

**PH-S1088 ✅ (2026-07-18):** `admin_wasm_slim_depth.rs`; band-44 depth flags for monitoring/instances/telegram/virtual-nodes/network-profiles/grid strips; `admin_wasm_slim_depth_stub_band44_export_shape_ph_s1084`; `galaxy_horizon_bands_01::galaxy_horizon_s1079_integration`; vision **rev 316**.

## Band 43 — Grid metrics parity hardening (PH-S1069…S1078, ✅)

| Sprint | Фокус |
|--------|--------|
| **PH-S1069** | Verification extended parity (mismatch/match) |
| **PH-S1070** | Replication extended parity (executor/rate-cap) |
| **PH-S1071** | Pricing extended parity (forced_fallback + provider) |
| **PH-S1072** | Prefetch + settlement/trust extended parity |
| **PH-S1073** | `validate_band6_metrics_parity_v3` + stand smoke v3 |
| **PH-S1074** | Grid metrics parity contract tests |
| **PH-S1075** | PROMETHEUS_METRICS band 43 sync |
| **PH-S1076** | GALAXY_GRID_ROADMAP maintenance rows |
| **PH-S1077** | `grid_metrics_parity_depth` ui-core stub |
| **PH-S1078** | Band close |

**§5.12:** **0** відкритих (band 43 ✅). **Vision:** rev **381**.

**PH-S1078 ✅ (2026-07-18):** `validate_band6_metrics_parity_v3`; extended parity pairs; stand smoke `grid_metrics_json_prometheus_parity_band6_v3`; `grid_metrics_parity_contracts`; `galaxy_horizon_bands_01::galaxy_horizon_s1069_integration`; vision **rev 315**.

## Band 42 — OpenAPI/docs wire sync (PH-S1059…S1068, ✅)

| Sprint | Фокус |
|--------|--------|
| **PH-S1059** | OpenAPI gap audit regression gate |
| **PH-S1060** | Grid OpenAPI contract extend (seed/verification) |
| **PH-S1061** | Memory shards OpenAPI contract |
| **PH-S1062** | Ops power stand smoke OpenAPI |
| **PH-S1063** | OpenAPI examples depth tier-2 |
| **PH-S1064** | POOLAI_GALAXY_GRID maintenance markers |
| **PH-S1065** | GALAXY_GRID_ROADMAP maintenance rows |
| **PH-S1066** | DIGEST + DOCS_LEGACY + INDEX refresh |
| **PH-S1067** | `openapi_wire_depth` ui-core stub |
| **PH-S1068** | Band close |

**§5.12:** **0** відкритих (band 42 ✅). **Vision:** rev **381**.

**PH-S1068 ✅ (2026-07-18):** `grid_openapi_contracts` + `memory_api_contracts`; stand smoke `ops_power_openapi`; openapi.yaml examples; `galaxy_horizon_bands_01::galaxy_horizon_s1059_integration`; vision **rev 314**.

## Band 41 — E2E visual/axe regression (PH-S1049…S1058, ✅)

| Sprint | Фокус |
|--------|--------|
| **PH-S1049** | Visual parity tier-1 (config, jobs) |
| **PH-S1050** | Visual parity tier-2 grid panels (updates, seed, advisories) |
| **PH-S1051** | Vision axe smoke |
| **PH-S1052** | Vision map visual snapshot |
| **PH-S1053** | High-contrast axe extend |
| **PH-S1054** | `waitForVisualSnapshotReady` helper |
| **PH-S1055** | e2e scope visual/axe parity gate |
| **PH-S1056** | rust_ratio loc-audit |
| **PH-S1057** | `e2e_visual_axe_depth` ui-core stub |
| **PH-S1058** | Band close |

**§5.12:** **0** відкритих (band 41 ✅). **Vision:** rev **381**.

**PH-S1058 ✅ (2026-07-18):** Visual snapshots for 8 admin routes; vision axe + HC extend; `galaxy_horizon_bands_01::galaxy_horizon_s1049_integration`; vision **rev 313**.

## Band 40 — Vision map/a11y/perf (PH-S1039…S1048, ✅)

| Sprint | Фокус |
|--------|--------|
| **PH-S1039** | Skip links + landmarks (`role="main"`) |
| **PH-S1040** | Icon control `aria-label` / `aria-pressed` parity |
| **PH-S1041** | Explorer tree keyboard (`role="tree"`, Arrow keys) |
| **PH-S1042** | Link graph neighbour focus + Enter select |
| **PH-S1043** | Sprint-dim incremental (`updateMapSprintDim`) |
| **PH-S1044** | Dense-map LOD threshold hardening (>120 nodes/layer) |
| **PH-S1045** | Background tab perf (pause starfield + orbit) |
| **PH-S1046** | `vision_map_depth` ui-core stub |
| **PH-S1047** | Vision Playwright smoke extend |
| **PH-S1048** | Band close |

**§5.12:** **0** відкритих (band 40 ✅). **Vision:** rev **381**.

**PH-S1048 ✅ (2026-07-18):** Vision skip links/landmarks; tree + link-graph a11y; sprint-dim incremental; dense LOD; tab-hidden perf; `galaxy_horizon_bands_01::galaxy_horizon_s1039_integration`; vision **rev 312**.

## Band 39 — Admin tables/forms polish (PH-S1029…S1038, ✅)

| Sprint | Фокус |
|--------|--------|
| **PH-S1029** | Empty-state parity (tenants, security) |
| **PH-S1030** | Security tables a11y polish |
| **PH-S1031** | Tenants + jobs table containers |
| **PH-S1032** | Instances + topology table init |
| **PH-S1033** | Grid panel tables (network/seed/advisories) |
| **PH-S1034** | Raid artifacts table polish |
| **PH-S1035** | Modal form `aria-required` parity |
| **PH-S1036** | Config + dashboard forms/empty states |
| **PH-S1037** | `admin_tables_forms_depth` stub |
| **PH-S1038** | Band close |

**§5.12:** **0** відкритих (band 39 ✅). **Vision:** rev **381**.

**PH-S1038 ✅ (2026-07-18):** FM-019 adoption — `adminEmptyStateHtml`/`adminInitTablesIn`/`aria-label` across admin tables; modal `aria-required`; `galaxy_horizon_bands_01::galaxy_horizon_s1029_integration`; vision **rev 311**.

## Band 38 — UI/debug polish (PH-S1019…S1028, ✅)

| Sprint | Фокус |
|--------|--------|
| **PH-S1019** | Vision power menu polish |
| **PH-S1020** | Admin power modal i18n |
| **PH-S1021** | Home UI power shortcut |
| **PH-S1022** | Clippy unused imports |
| **PH-S1023** | chrono ui-core fix |
| **PH-S1024** | admin duplicate test attr |
| **PH-S1025** | Design tokens audit |
| **PH-S1026** | Ops power feedback |
| **PH-S1027** | poolai-msys hardening |
| **PH-S1028** | Band close |

**§5.12:** **0** відкритих (band 38 ✅). **Vision:** rev **381**.

**PH-S1028 ✅ (2026-07-18):** Vision power a11y + announce; admin/home power i18n; `galaxy_horizon_bands_01::galaxy_horizon_s1019_integration`; `ui_debug_depth`; vision **rev 310**.

## Band 37 — owner ops UX v2 (PH-S1011…S1018, ✅)

| Sprint | Фокус |
|--------|--------|
| **PH-S1011** | Light compile profile (minimal features, швидша збірка) |
| **PH-S1012** | `run-poolai quick` — легкий запуск повного стенду |
| **PH-S1013** | Vision easy launch у README + `open-docs-vision` |
| **PH-S1014** | Збереження останніх параметрів запуску (`last_run.json`) |
| **PH-S1015** | Admin UI: кнопка power → modal виключити/перезавантажити |
| **PH-S1016** | API wire `POST /api/v1/ops/power` + integration test |
| **PH-S1017** | Vision UI: poweroff/reset + `localStorage` стану |
| **PH-S1018** | Band close: docs + `galaxy_horizon_bands_01::galaxy_horizon_s1011_integration` |

**§5.12:** **0** відкритих (band 37 ✅). **Vision:** rev **381**. Деталі — FM **§5.17** · [`NEXT_SESSION_PROMPT.md`](./NEXT_SESSION_PROMPT.md).

**PH-S1018 ✅ (2026-07-18):** band 37 close — `run-poolai quick`/`--light`; `last_run.json`; `POST /api/v1/ops/power`; admin + vision power UI; `galaxy_horizon_bands_01::galaxy_horizon_s1011_integration`; vision **rev 308**.

## Maintenance mode (PH-S1010)

Після **PH-S1010** / FM **§5.15** ✅ сесії працюють у **maintenance mode**:

| Крок | Дія |
|------|-----|
| S0 | `git fetch`; HANDOFF; FM **§5.15**; `poolai-vision-sync --check`; `df -h /s` |
| Scope | Лише BLOCKED/Deferred (FM-003 LAN, FM-041 Cloud SDK) або явний FM-horizon v2 за запитом власника |
| Тести | `cargo fmt --all` → `cargo test-ci` перед push |
| Docs | STABLE «development complete»; INDEX/DIGEST без нових PH-S* у §5.12 |
| **Не** | Автоматичний project scan / replenish §5.12 без запиту власника |

**Completion roadmap v2 (2026-06-20):** [`PH_S_COMPLETION_ROADMAP_2026-06-20.md`](./PH_S_COMPLETION_ROADMAP_2026-06-20.md) — **351/351** PH-S660…S1010 ✅ · FM **§5.15** ✅. Реєстр: [`PH_S_MASTER_BACKLOG_351.md`](./PH_S_MASTER_BACKLOG_351.md).

**PH-S1010 ✅ (2026-07-18):** STABLE «development complete» final; HANDOFF maintenance active; `admin_charts.js` wasm-only zriz; `product_complete_depth` + `galaxy_horizon_bands_01::galaxy_horizon_s1010_integration`; `poolai-loc-audit` → `rust_ratio.json` **≥95%**; vision **rev 306**.

**PH-S1000…S1009 ✅ (2026-07-18):** `multi_module_wire_smoke.rs` top 5 grid APIs (PH-S1000); `multi_module_admin_wasm_regression.rs` ui-core gate (PH-S1001); `multi_module_stand_smoke_audit.rs` + stand smoke `--json` (PH-S1002); cargo test-ci scope note final HANDOFF (PH-S1003); openapi-gap + test-ci dual gate FM (PH-S1004); `poolai-loc-audit` → `rust_ratio.json` **94.95%** (PH-S1005); `multi_module_depth_stub` + `galaxy_horizon_bands_01::galaxy_horizon_s1000_integration` (PH-S1009); vision **rev 305**.

**PH-S990…S999 ✅ (2026-07-18):** `telegram_wallet_integration.rs` (PH-S990); grid job lease canon extend (PH-S991); protocol middleware canon (PH-S992); jobs RAID restart canon (PH-S993); vm write lifecycle PH-S994; `poolai-loc-audit` → `rust_ratio.json` **94.94%** (PH-S995); `poolai-testing-policy` band 34 gap note (PH-S996); `integration_gap_depth_stub` + `galaxy_horizon_bands_02::galaxy_horizon_s990_integration` (PH-S999); vision **rev 304**.

**PH-S980…S989 ✅ (2026-07-18):** STABLE «Development complete (draft)» (PH-S980); INDEX product-complete zriz steps 1–12 (PH-S981); README Next Focus → maintenance prep (PH-S982); HANDOFF maintenance template (PH-S983); DEVELOPMENT_PROGRESS 100% code scope note (PH-S984); `poolai-loc-audit` → `rust_ratio.json` **94.92%** (PH-S985); FM **§5.15** draft (PH-S986); `stable_depth_stub` + `galaxy_horizon_bands_02::galaxy_horizon_s980_integration` (PH-S989); vision **rev 303**.

**PH-S970…S979 ✅ (2026-07-18):** Galaxy §1–3 implemented markers (PH-S970); §4–6 markers (PH-S971); §7–9 markers + §8 TBD/LAN BLOCKED (PH-S972/S973); GALAXY_GRID_ROADMAP horizon final (PH-S974); `poolai-loc-audit` → `rust_ratio.json` **94.92%** (PH-S975); INDEX concept cross-links (PH-S976); `concept_markers_depth_stub` + `galaxy_horizon_bands_02::galaxy_horizon_s970_integration` (PH-S979); vision **rev 302**.

**PH-S960…S969 ✅ (2026-07-17):** DOCS_LEGACY_AUDIT triage (PH-S960); flat docs stale banners (PH-S961); concept de-hype zriz (PH-S962); ARCHITECT FM §5.1 alignment (PH-S963); DOCS_LEGACY §5.3 batch (PH-S964); `poolai-loc-audit` → `rust_ratio.json` **94.92%** (PH-S965); INDEX step 12 FM pointer (PH-S966); `docs_legacy_depth_stub` + `galaxy_horizon_bands_02::galaxy_horizon_s960_integration` (PH-S969); vision **rev 300**.

**PH-S950…S959 ✅ (2026-07-17):** FUNCTIONALITY_DIGEST grid 57 stems (PH-S950); job/lease rows (PH-S951); ui/wasm crates (PH-S952); bins table all `src/bin/` (PH-S953); OpenAPI gap audit pointer (PH-S954); `poolai-loc-audit` → `rust_ratio.json` **94.91%** (PH-S955); `digest_depth_stub` + `galaxy_horizon_bands_02::galaxy_horizon_s950_integration` (PH-S959); vision **rev 298**.

**PH-S940…S949 ✅ (2026-06-22):** e2e scope audit `tests/e2e_scope_audit.rs` (PH-S940); `jobs_raid` archived + `e2e_ts_loc_reduction` **30** LOC (PH-S941); `stretch_spirit_gate_met` loc-audit (PH-S942); `ops_shell_canon_met` (PH-S943); `stretch_depth_stub` (PH-S944); `poolai-loc-audit` → `rust_ratio.json` **94.91%** (PH-S945); RUST_RATIO §5.13 band 29 row (PH-S946); `galaxy_horizon_bands_02::galaxy_horizon_s940_integration` (PH-S949); vision **rev 295**.

**PH-S930…S939 ✅ (2026-06-22):** admin_common table init wasm-only (PH-S930); empty state wasm-only (PH-S931); i18n_core `mergeRustI18nPatch` audit (PH-S932); `ratio_95_formal_gate_met` loc-audit test (PH-S933); `ui_js_loc_reduction` metric **131** LOC (PH-S934); `poolai-loc-audit` → `rust_ratio.json` **94.88%** (PH-S935); RUST_RATIO §5.13 band 28 row (PH-S936); `galaxy_horizon_bands_02::galaxy_horizon_s930_integration` (PH-S939); vision **rev 294**.

**PH-S920…S929 ✅ (2026-06-22):** admin_charts sparkline wasm-only (PH-S920); line chart wasm-only (PH-S921); regression tests mod.rs (PH-S922); build-ui-wasm.sh gate (PH-S923); `charts_depth_stub` (PH-S924); `poolai-loc-audit` → `rust_ratio.json` **94.80%** (PH-S925); RUST_RATIO §5.13 charts row (PH-S926); `galaxy_horizon_bands_02::galaxy_horizon_s920_integration` (PH-S929); vision **rev 293**.

**PH-S910…S919 ✅ (2026-06-22):** trust score SQLite persist + JSON migrate (PH-S910); payout gate uses persisted trust when metrics omit score (PH-S911); admin `renderGridTrustPersistStrip` wasm (PH-S912); stand smoke trust-metrics `trust_persist_depth` parity (PH-S913); `trust_persist_depth_stub` (PH-S914); `poolai-loc-audit` → `rust_ratio.json` **94.78%** (PH-S915); Galaxy §6.5 trust persist docs (PH-S916); `galaxy_horizon_s910_integration` (PH-S919); vision **rev 292**.

**PH-S900…S909 ✅ (2026-06-21):** pricing live provider timeout hardening + `galaxy_pricing_provider_timeouts_total` (PH-S900); pricing forced-fallback stand smoke (PH-S901); admin grid-pricing wasm freshness metadata strip (PH-S902); stand smoke pricing-metrics JSON↔Prom parity (PH-S903); `pricing_depth_stub` + `pricing_depth` wire (PH-S904); `poolai-loc-audit` → `rust_ratio.json` **94.77%** (PH-S905); Galaxy §4.2 live fetch implemented table (PH-S906); `galaxy_horizon_bands_02::galaxy_horizon_s900_integration` (PH-S909); vision **rev 291**.

**PH-S890…S899 ✅ (2026-06-21):** replication quorum gate production HTTP integration (PH-S890); replication rate cap HTTP wire (PH-S891); admin replication-pricing wasm rate cap strip (PH-S892); stand smoke replication_depth parity (PH-S893); `replication_depth_stub` + `replication_depth` wire (PH-S894); `poolai-loc-audit` → `rust_ratio.json` **94.74%** (PH-S895); Galaxy §6.4 implemented table (PH-S896); `galaxy_horizon_s890_integration` (PH-S899); vision **rev 290**.

**PH-S880…S889 ✅ (2026-06-21):** checker task drain lifecycle HTTP integration (PH-S880); shadow job submit depth (PH-S881); admin grid-verification wasm metrics+tasks strip (PH-S882); stand smoke verification-checker/lifecycle depth (PH-S883); `verification_lifecycle_depth_stub` + `lifecycle_depth` wire (PH-S884); `poolai-loc-audit` → `rust_ratio.json` **94.73%** (PH-S885); Galaxy §6.2 implemented table (PH-S886); `galaxy_horizon_s880_integration` (PH-S889); vision **rev 289**.

**PH-S870…S879 ✅ (2026-06-21):** on-chain cleared mock RPC depth + `galaxy_settlement_onchain_submit_total` (PH-S870); solana-adapter schema v1 fixture (PH-S871); domain events NDJSON persist depth (PH-S872); stand smoke on-chain payout-batch depth (PH-S873); `solana_depth_stub` (PH-S874); `poolai-loc-audit` → `rust_ratio.json` **94.71%** (PH-S875); SOLANA_ADAPTER_CONCEPT band 22 sync (PH-S876); `galaxy_horizon_s870_integration` (PH-S879); vision **rev 288**.

**PH-S860…S869 ✅ (2026-06-21):** `memory_store_depth_stub` + `tests/memory_shard_persistence` (PH-S860); seed-inventory HTTP depth fields (PH-S861); wasm `poolaiRenderMemorySeedMetaStrip` (PH-S862); stand smoke seed-inventory depth (PH-S863); `memory_layer_depth_stub` (PH-S864); `poolai-loc-audit` → `rust_ratio.json` **94.70%** (PH-S865); POOLAI_MEMORY_LAYER.md sync (PH-S866); `galaxy_horizon_bands_02::galaxy_horizon_s860_integration` (PH-S869); vision **rev 287**.

**PH-S850…S859 ✅ (2026-06-21):** `job_store_raid_persistence` HTTP+RAID reload (PH-S850); `verify-dev-stand` RAID jobs path PH-S851; wasm `poolaiRenderJobsStoreBadge` (PH-S852); stand smoke `jobs_store_backend` (PH-S853); `job_store_depth_stub` (PH-S854); `poolai-loc-audit` → `rust_ratio.json` **94.71%** (PH-S855); RUN_LOCAL RAID preset sync (PH-S856); `galaxy_horizon_bands_02::galaxy_horizon_s850_integration` (PH-S859); vision **rev 286**.

**PH-S840…S849 ✅ (2026-06-21):** openapi.yaml sync 4 missing routes + grid metrics examples (PH-S840/S844); `poolai-openapi-gap-audit` **0 missing** (PH-S841); `tests/grid_openapi_contracts.rs` (PH-S842); stand smoke OpenAPI path cases (PH-S843); `OPENAPI_GAP_AUDIT` doc sync (PH-S846); `poolai-loc-audit` → `rust_ratio.json` **94.71%** (PH-S845); `galaxy_horizon_bands_02::galaxy_horizon_s840_integration` (PH-S849); vision **rev 285**.

**PH-S830…S839 ✅ (2026-06-21):** `validate_band6_metrics_parity_v2` all grid `*-metrics` APIs (PH-S830); prefetch/locality JSON↔Prom bin tests (PH-S831); governance/fee parity bin tests (PH-S832); live runner `grid_metrics_json_prometheus_parity_band6_v2` (PH-S833); export shape regression suite (PH-S834); `poolai-loc-audit` → `rust_ratio.json` **94.70%** (PH-S835); PROMETHEUS_METRICS stand smoke v2 sync (PH-S836); `galaxy_horizon_bands_02::galaxy_horizon_s830_integration` (PH-S839); vision **rev 284**.

**PH-S820…S829 ✅ (2026-06-21):** wasm-only vm panel `poolaiRenderVmPanel` (PH-S820); workers/libs wasm `poolaiRenderLibsPanel` + ui-core `libs.rs` (PH-S821); admin/mod.rs regression PH-S822; stand smoke vm/workers API shape (PH-S823); `admin_vm_workers` Galaxy §2.3 subset + `admin_wasm_slim_depth_stub` vm/workers/libs (PH-S824); `poolai-loc-audit` → `rust_ratio.json` **94.68%** (PH-S825); FM/HANDOFF/NEXT/STABLE/GALAXY sync (PH-S826); `galaxy_horizon_bands_02::galaxy_horizon_s820_integration` (PH-S829); vision **rev 283**.

**PH-S810…S819 ✅ (2026-06-21):** wasm slim secret rotation `poolaiRenderSecretRotationPanel` (PH-S810); topology stats strip `poolaiRenderTopologyStatsStrip` (PH-S811); admin/mod.rs regression PH-S812; stand smoke security/topology shape (PH-S813); `admin_wasm_slim_depth_stub` Security/Topology (PH-S814); `poolai-loc-audit` → `rust_ratio.json` **94.67%** (PH-S815); FM/HANDOFF/NEXT/STABLE/GALAXY sync (PH-S816); `galaxy_horizon_bands_02::galaxy_horizon_s810_integration` (PH-S819); vision **rev 282**.

**PH-S800…S809 ✅ (2026-06-21):** wasm slim ML monitoring panel `poolaiRenderMlPipelineMetricsPanel` (PH-S800); payout-batch wasm-only `poolaiRenderPayoutBatchPanel` (PH-S801); admin/mod.rs regression PH-S802; stand smoke monitoring/settlement/payout shape (PH-S803); `admin_wasm_slim_depth_stub` MlPipeline/PayoutBatch (PH-S804); `poolai-loc-audit` → `rust_ratio.json` **94.68%** (PH-S805); FM/HANDOFF/NEXT/STABLE/GALAXY sync (PH-S806); `galaxy_horizon_bands_02::galaxy_horizon_s800_integration` (PH-S809); vision **rev 281**.

**PH-S790…S799 ✅ (2026-06-21):** `GET /api/v1/grid/update-policy` env snapshot (PH-S790); `GET /api/v1/grid/governance-metrics` + JSON↔Prom parity advisory/verify/notify (PH-S791); admin updates-compat governance wasm strip (PH-S792); stand smoke governance-metrics + update-policy API (PH-S793); `governance_depth_stub` (PH-S794); `poolai-loc-audit` → `rust_ratio.json` **94.69%** (PH-S795); SECURITY_HARDENING §9.5 hub sync (PH-S796); `galaxy_horizon_s790_integration`; FM/HANDOFF/NEXT/STABLE/GALAXY sync; vision **rev 280**.

**PH-S780…S789 ✅ (2026-06-21):** `GET /api/v1/grid/fee-split-metrics` + JSON↔Prom parity `galaxy_fee_split_applied_total` (PH-S780); grid-pricing fee hint wasm strip (PH-S781); stand smoke fee-split-metrics API (PH-S782); `galaxy_fee_split_depth_stub` (PH-S783); BENCHMARKS fee-split bench pointer (PH-S784); `poolai-loc-audit` → `rust_ratio.json` (PH-S785); GALAXY §1.2 fee split implemented table (PH-S786); `galaxy_horizon_bands_02::galaxy_horizon_s780_integration`; FM/HANDOFF/NEXT/STABLE/GALAXY sync; vision **rev 279**.

**PH-S770…S779 ✅ (2026-06-21):** offline payout batch queue on cleared + `galaxy_settlement_payout_batch_queue_depth` (PH-S770); `GET /api/v1/grid/payout-batch-metrics` + JSON↔Prom parity (PH-S771); admin payout-batch history wasm strip (PH-S771); stand smoke payout-batch/history/metrics API (PH-S772); `settlement_payout_depth_stub` (PH-S773); `galaxy_settlement_mode` offline vs on-chain gate (PH-S774); `poolai-loc-audit` → `rust_ratio.json` **94.65%**; hold advisory `--min-ratio 0.95`; GALAXY §8.2 payout implemented table (PH-S776); `galaxy_horizon_s770_integration`; FM/HANDOFF/NEXT/STABLE/GALAXY sync; vision **rev 278**.

**PH-S760…S769 ✅ (2026-06-21):** `GET /api/v1/grid/locality-metrics` + JSON↔Prom parity hot-tier promote/evict (PH-S760/S761); admin updates-compat locality wasm strip (PH-S762); stand smoke locality-metrics API (PH-S763); `locality_hot_tier_depth_stub` (PH-S764); `poolai-loc-audit` → `rust_ratio.json` **94.63%**; hold advisory `--min-ratio 0.95`; GALAXY §5.2–5.4 implemented table (PH-S766); `galaxy_horizon_s760_integration`; FM/HANDOFF/NEXT/STABLE/GALAXY sync; vision **rev 277**.

**PH-S750…S759 ✅ (2026-06-20):** `GET /api/v1/grid/prefetch-metrics` + JSON↔Prom parity `galaxy_prefetch_pull_bytes_total` (PH-S750); backpressure profile integration (PH-S751); admin updates-compat prefetch wasm strip (PH-S752); stand smoke prefetch-metrics API (PH-S753); `prefetch_depth_stub` (PH-S754); `poolai-loc-audit` → `rust_ratio.json` **94.62%**; hold advisory `--min-ratio 0.95`; GALAXY §5.5 implemented table (PH-S756); `galaxy_horizon_s750_integration`; FM/HANDOFF/NEXT/STABLE/GALAXY sync; vision **rev 276**.

**PH-S740…S749 ✅ (2026-06-20):** strict signed capability gate 403 + `galaxy_capability_unsigned_rejected_total` (PH-S740); dev fixture pass integration (PH-S741); admin updates-compat capability panel (PH-S742); stand smoke signed-cap reject export shape (PH-S743); `capability_admission_depth_stub` (PH-S744); `poolai-loc-audit` → `rust_ratio.json` **94.59%**; hold advisory `--min-ratio 0.95`; SECURITY_HARDENING ↔ Galaxy §6.6 cross-link (PH-S746); `galaxy_horizon_s740_integration`; FM/HANDOFF/NEXT/STABLE/GALAXY sync; vision **rev 275**.

**PH-S730…S739 ✅ (2026-06-20):** `reload_network_profile_store_from_disk` + restart integration (PH-S730); `merge_network_profile_json` + heartbeat merge persist (PH-S731); admin `renderNetworkProfilesPanel` ui-core/wasm glue (PH-S732); stand smoke network-profiles export shape (PH-S733); `network_profile_depth_stub` + parity band8 extend (PH-S734); `poolai-loc-audit` → `rust_ratio.json` **94.57%**; hold advisory `--min-ratio 0.95`; `galaxy_horizon_s730_integration`; FM/HANDOFF/NEXT/STABLE/GALAXY sync; vision **rev 274**.

**PH-S720…S729 ✅ (2026-06-20):** `re_migrate_policy_depth_stub` + dispatch hook (PH-S720); `routing_policy_locality_gate` (PH-S721); admin payout-batch `renderGridSettlementTrustMetricsStrip` wasm strip (PH-S722); stand smoke settlement/trust JSON↔Prom parity (PH-S723); `stand_smoke_metrics_parity_depth_stub` band7 extend (PH-S724); `poolai-loc-audit` → `rust_ratio.json` **94.55%**; hold advisory `--min-ratio 0.95`; `galaxy_horizon_bands_02::galaxy_horizon_s720_integration`; FM/HANDOFF/NEXT/STABLE/GALAXY sync; vision **rev 273**.

**Band archive (PH-S660…S879):** журнал FM §5.12 [`FUNCTION_MANAGEMENT.md`](../catalog/FUNCTION_MANAGEMENT.md#512-research-backlog-ph-s65-galaxy-wire--ops-2026-05-27) · `git log --oneline -30` · [`PH_S_MASTER_BACKLOG_351.md`](./PH_S_MASTER_BACKLOG_351.md).

**Autoprogon:** [`AUTO_RUN_SESSION_2026-07-01.md`](./AUTO_RUN_SESSION_2026-07-01.md) S21–S34 ✅ · **Horizon:** [`HORIZON_TO_100_PLAN.md`](./HORIZON_TO_100_PLAN.md).

**FM-003:** dev stand ✅; LAN §4 — **BLOCKED** (2 хosti). **FM-016+ / FM-012 / Post-Horizon FM-020…031** ✅ — env §2a нижче; FM §5.1.

**Зріз:** FM §5.1 [`FUNCTION_MANAGEMENT.md`](../catalog/FUNCTION_MANAGEMENT.md). **Гілка:** `main` (`git push origin main`).

**Rules:** **`абракадабра`** — drain 10 з §5.12 → vision close → push; [`.cursor/rules/poolai-session-iteration.mdc`](../../.cursor/rules/poolai-session-iteration.mdc).

**§5.12:** **0** відкритих. **Vision:** rev **381**. **Наступна:** **`абракадабра`** project scan.

**Роадмеп:** [`GALAXY_GRID_ROADMAP_2026-05-27.md`](./GALAXY_GRID_ROADMAP_2026-05-27.md) · **Промпт:** [`NEXT_SESSION_PROMPT.md`](./NEXT_SESSION_PROMPT.md).

## 1. Канонічний порядок документації та планів

Той самий список, що в кореневому [`README.md`](../../README.md) (*Documentation map*) і [`docs/README.md`](../README.md) (*Canonical reading order*), кроки **1–12**.

| Крок | Що читати |
|------|-----------|
| 0b | [`REPOSITORY_LAYOUT.md`](./REPOSITORY_LAYOUT.md) — `src/` vs `src/bin/` vs `bin/` vs `scripts/` vs `crates/`. |
| 1 | Кореневий [`README.md`](../../README.md) — швидкий старт, збірка, CI, карта доків. |
| 2 | [`INDEX_2026-03-17.md`](../INDEX_2026-03-17.md) — навігація по всьому `docs/`. |
| 3 | [`NEXT_STEPS_ARCHITECT_2026-03-17.md`](./NEXT_STEPS_ARCHITECT_2026-03-17.md) — **головний** план Rust Architect (P1–P6, TurboQuant). |
| 4 | **Цей файл** — [`HANDOFF_NEW_SESSION.md`](./HANDOFF_NEW_SESSION.md): гілка, git-push, зріз P2/P3, next steps. |
| 5 | Концепція: [`concept/poolAI_concept_root.txt`](../concept/poolAI_concept_root.txt), Grid/Memory/Job у `docs/concept/` та [`JOB_LAYER_CONCEPT_2026-03-17.md`](./JOB_LAYER_CONCEPT_2026-03-17.md). |
| 6 | Архітектура: [`ARCHITECTURE_REVIEW.md`](../ARCHITECTURE_REVIEW.md), [`ARCHITECTURE_BEST_PRACTICES.md`](../ARCHITECTURE_BEST_PRACTICES.md). |
| 7 | Продуктивність: [`performance/BENCHMARKS.md`](../performance/BENCHMARKS.md), [`performance/PROFILING.md`](../performance/PROFILING.md); **`poolai_health_load --json`** для baseline; опційно [`benchmarks.yml`](../../.github/workflows/benchmarks.yml). |
| 8 | CI: [`ci.yml`](../../.github/workflows/ci.yml). |
| 9 | Інвентар: [`file_list.csv`](../../file_list.csv) (оновлюй також `docs/catalog/` при зміні витягу); повний список: `git ls-files`. |
| 10 | Git push (Windows): [`.cursor/commands/git-push.md`](../../.cursor/commands/git-push.md). |
| 11 | Витяг функціоналу: [`catalog/FUNCTIONALITY_DIGEST_2026-04-06.md`](../catalog/FUNCTIONALITY_DIGEST_2026-04-06.md). |
| 12 | Керування функціоналом: [`catalog/FUNCTION_MANAGEMENT.md`](../catalog/FUNCTION_MANAGEMENT.md) (**§5.1 — наступні кроки за FM-***); правило [`.cursor/rules/functionality-management.mdc`](../../.cursor/rules/functionality-management.mdc). |

Індекс планів у `docs/development/`: [`README.md`](./README.md). **Таксономія каталогу `docs/`:** [`../STRUCTURE.md`](../STRUCTURE.md). OpenAPI: [`docs/openapi.yaml`](../openapi.yaml). UI↔API: [`UI_QUALITY_AND_E2E_PLAN_2026-04-06.md`](./UI_QUALITY_AND_E2E_PLAN_2026-04-06.md). **Крок 11 / витяг функціоналу:** [`catalog/FUNCTIONALITY_DIGEST_2026-04-06.md`](../catalog/FUNCTIONALITY_DIGEST_2026-04-06.md). **Крок 12 / беклог:** [`catalog/FUNCTION_MANAGEMENT.md`](../catalog/FUNCTION_MANAGEMENT.md) (**§5.1** — наступні кроки за FM-*). **Project skill:** [`.agents/skills/poolai-documentation/SKILL.md`](../../.agents/skills/poolai-documentation/SKILL.md) (Cursor/OpenCode).

## 2a. Virtual node / Telegram env (FM-016+)

| Змінна | Де | Призначення |
|--------|-----|-------------|
| `POOLAI_COORDINATOR_URL` | worker | Base URL coordinator (без trailing `/`) |
| `POOLAI_PROTOCOL_VERSION` | worker | Galaxy wire protocol на register-remote (default `1.2`) |
| `POOLAI_BUILD_ID` | worker | Build id на register-remote (default `CARGO_PKG_VERSION`) |
| `POOLAI_COORDINATOR_PROTOCOL_VERSION` | coordinator | Coordinator protocol для compat matrix (default `1.2`) |
| `POOLAI_GALAXY_PRICE_CACHE_TTL_SECS` | coordinator | Pricing oracle fresh TTL (default `300`; `galaxy_pricing_oracle`, §4.2) |
| `POOLAI_GALAXY_PRICE_MAX_STALE_SECS` | coordinator | Pricing oracle stale window (default `3600`) |
| `POOLAI_GALAXY_PRICING_FORCE_FALLBACK` | coordinator | `1` — аварійний L2-only режим (`pricing_forced_fallback` log + metric; PH-S81) |
| `POOLAI_GALAXY_PRICING_FALLBACK_JSON` | coordinator | L2 fixed quote map by unit key (usd_micro JSON); PH-S75/S78 |
| `POOLAI_GALAXY_PRICING_PROVIDERS` | coordinator | JSON allow-list provider catalog (PH-S92); no live HTTP fetch |
| `POOLAI_JOB_LEASE_TTL_SECS` | coordinator | Default lease TTL seconds (default `90`; `JobLeaseConfig`, Galaxy §4.3.1; PH-S97) |
| `POOLAI_JOB_LEASE_RENEW_INTERVAL_SECS` | coordinator | Optional renew/heartbeat interval seconds (default `lease_ttl/3`, max `lease_ttl`; PH-S111) |
| `POOLAI_TELEGRAM_ID` | worker | Telegram user id → `POST .../telegram/bind` після register |
| `POOLAI_WORKER_CACHE_DIR` | worker | Локальний кеш probe-артефактів після успішного `raid_artifact_probe` |
| `POOLAI_VIRTUAL_NODE_DATA_DIR` | coordinator | Персистентні tasks/bindings (напр. `data/virtual_nodes`) |
| `POOLAI_JOB_DATA_DIR` | coordinator | Персистентні jobs (напр. `data/jobs`; default `jobs.json`) |
| `POOLAI_ONCHAIN_EVENTS_DIR` | coordinator | NDJSON `events.ndjson` для sidecar (`JobCompleted` / memory epics; PH-S38) |
| `POOLAI_JOB_STORE` | coordinator | `sqlite` → `jobs.db` (`--features job-store-sqlite`); `raid` → snapshot у RAID (`POOLAI_RAID_BASE_PATH` **до** першого `JobStore::global()`); інакше JSON (`POOLAI_JOB_DATA_DIR` / `jobs.json`) |
| `POOLAI_RAID_BASE_PATH` | coordinator | Каталог RAID-артефактів (обов’язково для `POOLAI_JOB_STORE=raid`; той самий шлях, що для `/api/v1/raid/*`) |
| `POOLAI_MEMORY_DATA_DIR` | coordinator | Персистентні memory shards (напр. `data/memory`, `shards.json`) |
| `POOLAI_MONITORING_DATA_DIR` | coordinator | Enterprise monitoring SQLite (`monitoring.db`: metrics, dashboards, alert_rules) |
| `POOLAI_SOLANA_CONFIG` | sidecar | Шлях до TOML (default: bundled `config/devnet.toml`) |
| `POOLAI_SOLANA_CLUSTER` | sidecar | `devnet` / `localnet` (mainnet rejected) |
| `POOLAI_SOLANA_MOCK_RPC` | sidecar | `1` — mock submit у stdout ack (`rpc` block); default **off** (FM-033 real RPC) |
| `POOLAI_SOLANA_KEYPAIR_PATH` | sidecar | Solana CLI JSON keypair для devnet `sendTransaction` |
| `POOLAI_SOLANA_PROGRAM_ID` | sidecar | Deployed `poolai-events` program id (інакше Memo fallback) |
| `OTEL_EXPORTER_OTLP_ENDPOINT` | coordinator | OTLP HTTP collector URL (feature `otel`; export off if unset) |
| `OTEL_SERVICE_NAME` | coordinator | OTel `service.name` (default `poolai`) |
| *(OTel lease spans)* | coordinator | Span attrs contract: [`OPENTELEMETRY_TRACING.md`](./OPENTELEMETRY_TRACING.md) § Job lease spans (`job.lease.*`; PH-S124 docs, PH-S126 code) |
| *(build)* `prometheus` feature | coordinator | Enables `GET /metrics` Prometheus text scrape (FM-043; included in `cargo test-ci`) |
| `HTTPS_CERT_PATH` / `HTTPS_KEY_PATH` | coordinator | PEM paths when `https.enabled` (FM-044) |
| `HTTPS_CERT_RELOAD_SECS` | coordinator | Optional hot reload interval for TLS certificates |

**Стек (агенти):** Rust-only runtime — [`.cursor/rules/runtime-stack-policy.mdc`](../../.cursor/rules/runtime-stack-policy.mdc); `docs/STRUCTURE.md` §7. **Не** пропонувати Python для ML/API.
| `POOLAI_TELEGRAM_WEBHOOK_SECRET` | coordinator | Опційно: header `X-Telegram-Webhook-Secret` для webhook |
| `POOLAI_TELEGRAM_AUTH_MAX_AGE_SECS` | enterprise OAuth | Max вік `auth_date` для Telegram Login Widget (default 86400) |
| `TELEGRAM_BOT_TOKEN` | `poolai-telegram-bot` | Token від @BotFather |

Збірка бота: `cargo build --bin poolai-telegram-bot --features tgbot`. Запуск: `TELEGRAM_BOT_TOKEN=... POOLAI_COORDINATOR_URL=http://127.0.0.1:8080 poolai-telegram-bot`.

Секрети — лише в env на хості, не в репо.

## 2b. FM-003 dev stand (одна машина)

| Скрипт | Призначення |
|--------|-------------|
| `bin/run-lan-nodes.sh` / `.sh` | Два `poolai` на 8080+8081 |
| `bin/run-virtual-node-dev.sh` / `.sh` | Coordinator + `poolai-worker` |
| `bin/verify-dev-stand.sh` / `.sh` | Health + discovery + pool join + bootstrap tasks (>=4) + ML pipeline demo (PH-S17); опційно `VERIFY_RAID_JOB_STORE=1` — RAID job persist після restart (PH-S54) |
| `bin/verify-lan-prep.sh` / `.sh` | FM-027: dual-port or `POOLAI_NODE_*_URL` health + discovery peers |
| `bin/capture-p2b-single-host-metrics.sh` / `.sh` | FM-028: `run-lan-nodes` + health_load ×2 + TQ01 snapshot → `data/lan-stand/metrics-fm028-*.json` |

Runbook: [`LAN_BENCHMARK_RUNBOOK.md`](../performance/LAN_BENCHMARK_RUNBOOK.md) §5–5.1. **Запуск усього проєкту:** [`RUN_LOCAL.md`](./RUN_LOCAL.md) (`bin/run-poolai.sh`).

## 2. Git push (Windows / Cursor)

- **Канонічна інструкція:** [`.cursor/commands/git-push.md`](../../.cursor/commands/git-push.md) — MSYS2 UCRT64 **зовнішній** термінал, `PATH` з `~/.cargo/bin`, `K8S_OPENAPI_ENABLED_VERSION=1.28` за потреби cloud-sdk, формат коміта з Summary.
- Не робити `git add -A` без потреби; не стаджити `data/audit/*.log.gz`.
- Старі одноразові нотатки `PUSH_*.md` перенесені в [`docs/archive/`](../archive/); актуальні проблеми — [`docs/troubleshooting/`](../troubleshooting/).

## 3. Що вже зроблено (орієнтир для нової сесії)

- **`src/services/`**: `raid_service`, **`raid_distributed_protocol_service`** (distributed RAID JSON protocol; тонкий `raid_distributed_handlers.rs`), `vm_service`, `library_service`, **`instance_service`** (`/api/v1/instance/*`, `/state`), **`chat_completion_service`** (`/v1/chat/completions` — тонкий `completions.rs`), **`system_service`** (status/health/metrics/models/GPU, login, config get/update), **`ui_service`** (теми/компоненти + enterprise-дашборди через `EnterpriseService`), **`discovery_service`**, **`topology_service`**, **`worker_pool_service`**, **`rewards_service`** (`/api/v1/rewards/*`), `enterprise_service`, `cloud_service`, `admin_service` + `GET /api/v1/admin/overview` (`src/network/api/admin.rs`). HTML **`GET /api/v1/status`** — модуль **`network/api/system_status_html.rs`** (не в `SystemService`).
- **RaidService (P2)**: крім list — `put_artifact`, `delete_artifact`, `quota`, `cluster_status`; DTO квоти/статусу в `raid_service.rs`; тонкі handlers у `src/network/api/raid.rs`.
- **ML pipeline (Stage 4.4)**: детерміновані Rust-бекенди для `Preprocessing`, `Training`, `Evaluation`, `Deployment` (`src/ml/pipeline.rs`).
- **TurboQuant (P2b, фаза 1)**: `src/ml/turboquant.rs` (формат `TQ01`), інтеграція в крок `Quantization` за конфігом; див. `docs/ml/TURBOQUANT_INTEGRATION.md`.
- **Priority 3 / FM-005 (HTTP-шар)** ✅: `json_errors.rs` — **`HttpAppError`**, **`IntoResponse`**; **`AppError::RestError`**. Покриття: **`api/*`**, **`raid*`** (**`raid_api_err`**), **`enterprise_api`**, **`authenticate_user`** / **`refresh_access_token`** / **`login`/`refresh` handlers**, **`check_permission`**, **`auth_middleware`** / **`permission_middleware`**.
- **P3 (auth / WS / rate limit)**: **`auth.rs`**, **`ws.rs`**, **`rate_limit.rs`** — той самий JSON-формат помилок (`src/network/json_errors.rs`); UI читає `error.message`. **`http_status_for_app_error`**, **`IntoResponse`** для **`AppError`** / **`HttpAppError`**. Приклад змішаного стилю: **`api/rewards.rs`** — частина GET → **`Result<Json<_>, AppError>`**, **`/rewards/progress/*`** → **`Result<_, HttpAppError>`** (**`ApiNotFound`** / **`NOT_FOUND`**).
- **Перевірка тестів (як CI)**: `K8S_OPENAPI_ENABLED_VERSION=1.28` + `cargo test-ci` (alias у `.cargo/config.toml`: `ml,enterprise,cloud,test-utils,job-store-sqlite,prometheus`). **Raft (PH-S04…S06, PH-S21):** `cargo test-raft-ci` — `raft_wire_integration` + `raft_multi_node_harness` + `raft_membership_log` (`--features raft,test-utils`). Інжектований `AppState`: `tests/appstate_http_injection_integration.rs`, `vm_api_contracts.rs`, `distributed_raid_wire_integration`. На Windows при OOM: `-j 1 -- --test-threads=1`.
- **cargo test-ci scope note final (PH-S1003, band 35):** API/grid/job/telegram wire → `cargo test-ci` (+ `poolai-openapi-gap-audit` після API); Raft scope → `cargo test-raft-ci`; Admin UI / axe / visual → `bash bin/e2e-playwright.sh --start`; API-only band — Playwright skip не блокує push якщо `cargo test-ci` green. Див. [`.cursor/rules/poolai-testing-policy.mdc`](../../.cursor/rules/poolai-testing-policy.mdc) band 35.
- **Clippy (2026-04-10):** перед push доцільно прогнати ті самі команди, що в [`.github/workflows/ci.yml`](../../.github/workflows/ci.yml): `cargo clippy --all-targets --no-default-features -- -D warnings`, `cargo clippy --all-targets --features jwt,https -- -D warnings`, і з `K8S_OPENAPI_ENABLED_VERSION=1.28` — `cargo clippy --all-targets --features cloud,cloud-sdk -- -D warnings`. Для змін у **enterprise** / UI — також `cargo clippy -p poolai --features enterprise -- -D warnings`. Код і `tests/*` вирівняні під ці матриці.
- **FM-012 ✅ (2026-05-16):** i18n UA/EN + Telegram OAuth hardening — [`oauth.rs`](../../src/network/enterprise_api/oauth.rs), [`security.rs`](../../src/enterprise/security.rs), [`i18n_core.js`](../../src/ui/i18n_core.js); unit-тести allowlist/expiry/RBAC.

## 4. Наступні кроки (канон: FM-* + Architect)

**PH-S03…S14 закрито** (лише **PH-S01/PH-S15** Deferred, **PH-S02/PH-S16** BLOCKED). **Єдине зведення FM** — [`catalog/FUNCTION_MANAGEMENT.md`](../catalog/FUNCTION_MANAGEMENT.md) **§5.1**, **§5.9**, legacy **§5.8**, «не зроблено» **§5.3**.

| Порядок | Фокус | Стан |
|--------|--------|------|
| — | **PH-S24** Security ops | **✅** (rotation hooks + pen-test checklist) |
| — | **PH-S16** / **FM-003** LAN §4 | **BLOCKED** (2 хости) |
| — | **PH-S15** / **FM-041** Cloud SDK | **Deferred** |

**Закрито (2026-05-24–25):** **PH-S25…S34** — post-S24 maintenance (E2E, OpenAPI secrets, security/metrics, visual baseline script); **PH-S23** — Playwright admin flows; **PH-S22** topology WS; **PH-S21** Raft membership. **Не повторювати** PH-S03…S34; PH-S29 metrics test (`82d35fd3`).

**Промпт:** [`NEXT_SESSION_PROMPT.md`](./NEXT_SESSION_PROMPT.md).

## 5. Автономний режим (VDT → локальний CI → git push)

**Ролі:** людина (власник/креатив) · агент-оркестратор · субагенти `explore`/`shell`/`generalPurpose` — [`.cursor/rules/virtual-development-team.mdc`](../../.cursor/rules/virtual-development-team.mdc).

1. Старт: [`NEXT_SESSION_PROMPT.md`](./NEXT_SESSION_PROMPT.md) — **`абракадабра`** (drain **PH-S770…S779**, band 12); ops LAN **BLOCKED**; FM-041 Deferred.
2. Ітерація: `poolai-session-iteration.mdc` — S0, MSYS2 bash, `df -h /s`, **один PH-S***, staging/commit/push.
3. **Локальний CI (канон):** `cargo fmt` → `cargo test-ci`; за scope — `test-raft-ci`, `poolai-openapi-gap-audit`, `e2e` `test:ci`. **GitHub CI не блокує** ітерацію.
4. Оркестратор: `autonomous-orchestrator.mdc`; бенч — лише за scope спринту (`BENCHMARKS.md`, `poolai_health_load`).
5. **Не в обсязі:** FM-003 §4 LAN (2 хости); mainnet Solana; native Azure Compute SDK crate.
6. **Push:** MSYS2 UCRT64, [`git-push.md`](../../.cursor/commands/git-push.md); код у коміті → Summary + самарі в чат.
7. **Не в git:** `data/audit/*.log*`, `data/dev/`, `comitmsg/*.txt` (чернетки commit-msg; див. `comitmsg/README.md`), `bin/commit-*.sh`, `target/`.

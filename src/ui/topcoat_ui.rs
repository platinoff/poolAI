//! TC-9a/TC-9b: Topcoat UI shell behind the optional `topcoat-ui` feature.
//!
//! Topcoat serves the migrated read-only pages and forwards everything else to
//! the existing axum app via `TowerRoute`, so `/api` and the not-yet-migrated
//! `/ui` pages keep working unchanged. Specific Topcoat routes win over the
//! catch-all (proven in the `topcoat-pilot` bin, 2026-12-15).

use std::collections::HashMap;
use std::future::Future;

use topcoat::{
    context::{try_context, Cx},
    router::{
        error::{forbidden, unauthorized},
        page,
        tower::TowerRoute,
        Router,
    },
    runtime::procedure,
    view::{view, View},
};

use crate::core::state::ApiContext;
use crate::memory::{memory_shard_from_raid, MemoryShardId, MemoryShardRef, MemoryShardStore};
use crate::network::auth::{has_any_permission, validate_token, Claims};
use crate::rewards::{RewardLevel, RewardType};
use crate::services::rewards_service::RewardsService;

/// Trusted raw script node (TC-9b, from the monitoring band): Topcoat escapes
/// dynamic text (`&` becomes `&amp;`), which corrupts inline JS (`&&`, `=>`,
/// query strings) inside a raw-text `<script>` element. Repo-owned script
/// text renders verbatim through this wrapper, like GSV's `RawHtml`. Never
/// pass user input through it (XSS).
struct RawScript(String);

impl topcoat::view::NodeViewParts for RawScript {
    fn into_view_parts(self, _cx: &Cx, parts: &mut topcoat::view::PartsWriter<'_>) {
        parts.push_str_unescaped(&self.0);
    }
}

/// TC-9d theme/i18n parity: shared chrome for every Topcoat page.
///
/// The legacy shell read `poolai_theme` (`dark` | `light` |
/// `high-contrast`, default dark) and `poolai_ui_lang` (`en` | `uk`,
/// default en) from localStorage and applied the `themes.rs` tokens as
/// CSS variables under `data-poolai-theme`. Topcoat pages rendered a
/// fixed `lang="en"` and no theme at all, so the primed preferences
/// (visual matrix, high-contrast axe) were silently ignored. This
/// chrome restores the same keys, the same token values (generated
/// from the legacy `Theme` constants, so they cannot drift) and the
/// same toggle ids (`poolai-lang-toggle`), plus a theme toggle.
/// Chrome labels translate, any `[data-i18n]` node with a known key
/// is applied on switch like the legacy `i18n_core.js`, and page
/// titles/headings plus buttons, labels and table headers translate
/// from `PAGE_HEADINGS_UK`/`PAGE_CONTROLS_UK`, placeholders,
/// `option` text and aria-labels from `PAGE_ATTRS_UK`, and dynamic
/// status lines plus generic-table wire keys from
/// `PAGE_STATUS_UK`/`PAGE_WIRE_UK` (dynamic rows via a
/// MutationObserver). Server/wire text with no row stays English
/// fallback.
fn theme_vars(selector: &str, theme: &crate::ui::Theme) -> String {
    format!(
        "{selector} {{\n  --bg: {};\n  --surface: {};\n  --surface-secondary: {};\n  --text: {};\n  --text-muted: {};\n  --border: {};\n  --primary: {};\n  --primary-hover: {};\n  --danger: {};\n  --danger-hover: {};\n  --secondary: {};\n  --secondary-hover: {};\n  --success: {};\n  --warning: {};\n  --info: {};\n  --link: {};\n  --link-hover: {};\n}}\n",
        theme.background,
        theme.surface,
        theme.surface_secondary,
        theme.text,
        theme.text_muted,
        theme.border,
        theme.primary,
        theme.primary_hover,
        theme.danger,
        theme.danger_hover,
        theme.secondary,
        theme.secondary_hover,
        theme.success,
        theme.warning,
        theme.info,
        theme.link,
        theme.link_hover,
    )
}

fn chrome_css() -> String {
    let mut css = theme_vars(":root", &crate::ui::DARK_THEME);
    css.push_str(&theme_vars(
        "[data-poolai-theme=\"dark\"]",
        &crate::ui::DARK_THEME,
    ));
    css.push_str(&theme_vars(
        "[data-poolai-theme=\"light\"]",
        &crate::ui::LIGHT_THEME,
    ));
    css.push_str(&theme_vars(
        "[data-poolai-theme=\"high-contrast\"]",
        &crate::ui::HIGH_CONTRAST_THEME,
    ));
    // WCAG 2.2 AA target-size (axe `target-size`, CI #1815 a11y red on
    // the only pages with visible checkboxes / standalone links:
    // /admin/users, /admin/tenants, /admin/monitoring,
    // /admin/updates-compat): every interactive target is at least
    // 24x24 CSS px. UA checkboxes render ~13px and inline links
    // ~19px tall, so both are sized up here instead of weakening the
    // axe tags. Placeholder text takes the muted token (8.6:1 on the
    // dark background) instead of the UA grey (~3.8:1 on surface),
    // and `color-scheme` keeps UA widgets on the active theme.
    css.push_str(
        ":root, [data-poolai-theme=\"dark\"], [data-poolai-theme=\"high-contrast\"] { color-scheme: dark; }\n\
         [data-poolai-theme=\"light\"] { color-scheme: light; }\n\
         body { background: var(--bg); color: var(--text); font-family: system-ui, sans-serif; margin: 16px; }\n\
         a { color: var(--link); display: inline-block; min-height: 24px; padding-block: 2px; }\n\
         a:hover { color: var(--link-hover); }\n\
         button, input, select, textarea { background: var(--surface); color: var(--text); border: 1px solid var(--border); border-radius: 4px; padding: 4px 8px; min-height: 24px; }\n\
         button, select { min-width: 24px; }\n\
         input[type=\"checkbox\"], input[type=\"radio\"] { width: 24px; height: 24px; min-width: 24px; min-height: 24px; padding: 0; vertical-align: middle; accent-color: var(--primary); }\n\
         summary { min-height: 24px; }\n\
         ::placeholder { color: var(--text-muted); opacity: 1; }\n\
         button:hover { border-color: var(--primary); }\n\
         button[aria-pressed=\"true\"] { background: var(--primary); color: #000000; border-color: var(--primary); }\n\
         :focus-visible { outline: 2px solid var(--primary); outline-offset: 1px; }\n\
         table { border-collapse: collapse; }\n\
         th, td { border: 1px solid var(--border); padding: 4px 8px; text-align: left; }\n\
         pre { background: var(--surface); border: 1px solid var(--border); padding: 8px; overflow-x: auto; }\n\
         .muted { color: var(--text-muted); }\n\
         #poolai-chrome { display: flex; flex-wrap: wrap; gap: 12px; align-items: center; background: var(--surface); border: 1px solid var(--border); border-radius: 6px; padding: 6px 10px; margin-bottom: 12px; }\n\
         #poolai-chrome .poolai-chrome-group { display: inline-flex; gap: 4px; align-items: center; }\n",
    );
    css
}

/// TC-9d body i18n, first slice: every static page title and
/// `h1`/`h2`/`h3` heading on the Topcoat pages, EN -> UK. The chrome
/// script is generated from this table (single source, no JS copy to
/// drift) and rewrites only the first text node of a heading, so
/// nested count spans survive. Identifier headings (`PoolAI`,
/// metric names) map to themselves. Buttons, labels and table
/// headers live in `PAGE_CONTROLS_UK` below.
const PAGE_HEADINGS_UK: &[(&str, &str)] = &[
    ("AI / ML", "ШІ / ML"),
    ("Active Alerts", "Активні сповіщення"),
    ("Admin Dashboard", "Панель адміністратора"),
    ("Alert Rules", "Правила сповіщень"),
    ("Audit Events", "Події аудиту"),
    ("Audit Logs", "Журнал аудиту"),
    ("Checker tasks", "Завдання перевірки"),
    ("Cluster Graph", "Граф кластера"),
    ("Create Alert Rule", "Створити правило сповіщень"),
    ("Create Dashboard", "Створити панель"),
    ("Create New User", "Створити нового користувача"),
    ("Create VM instance", "Створити інстанс VM"),
    ("Create instance", "Створити інстанс"),
    ("Create tenant", "Створити орендаря"),
    ("Create worker", "Створити воркера"),
    ("Dashboards", "Панелі"),
    ("Delete VM instance", "Видалити інстанс VM"),
    ("Delete artifact", "Видалити артефакт"),
    ("Delete worker", "Видалити воркера"),
    ("Discovery", "Виявлення"),
    ("Edge verification metrics", "Метрики перевірки edge"),
    ("Edit User", "Редагувати користувача"),
    ("Edit tenant", "Редагувати орендаря"),
    ("Fee split (Galaxy §1.2)", "Розподіл комісії (Galaxy §1.2)"),
    ("First run in 3 steps", "Перший запуск за 3 кроки"),
    ("GPU Limits (Phase H)", "Ліміти GPU (фаза H)"),
    (
        "GPU Limits Migration (Phase H)",
        "Міграція лімітів GPU (фаза H)",
    ),
    ("Galaxy virtual nodes", "Віртуальні вузли Galaxy"),
    ("Getting started", "Початок роботи"),
    ("Governance ops metrics", "Метрики операцій керування"),
    ("Grid", "Сітка"),
    ("Grid pricing", "Ціни сітки"),
    ("Grid replication/pricing", "Реплікація/ціни сітки"),
    ("Grid verification", "Перевірка сітки"),
    ("Health", "Стан"),
    ("Help", "Допомога"),
    ("History (last 5)", "Історія (останні 5)"),
    ("Home", "Головна"),
    ("Home - PoolAI", "Головна - PoolAI"),
    ("Install library", "Встановити бібліотеку"),
    ("Instance details", "Деталі інстанса"),
    ("Instances", "Інстанси"),
    ("Jobs", "Завдання"),
    ("Latency Heatmap", "Теплова карта затримки"),
    ("Latency Matrix", "Матриця затримки"),
    ("Latest batch", "Останній пакет"),
    ("Libraries", "Бібліотеки"),
    ("Library Management", "Керування бібліотеками"),
    (
        "Locality / hot-tier metrics",
        "Метрики локальності / гарячого рівня",
    ),
    ("Login", "Вхід"),
    ("Login - PoolAI", "Вхід - PoolAI"),
    ("ML Pipeline Step Metrics", "Метрики кроків ML-конвеєра"),
    ("Memory", "Пам'ять"),
    ("Metrics", "Метрики"),
    (
        "Metrics Overview (Last Hour)",
        "Огляд метрик (остання година)",
    ),
    (
        "Metrics Visualization (Last 24 Hours)",
        "Візуалізація метрик (останні 24 години)",
    ),
    ("Model Instances", "Інстанси моделей"),
    ("Monitoring Dashboard", "Панель моніторингу"),
    ("Network Topology", "Топологія мережі"),
    ("Network profiles", "Мережеві профілі"),
    ("OAuth2 provider", "Провайдер OAuth2"),
    ("Ops", "Операції"),
    ("Pages", "Сторінки"),
    ("Payout batch", "Пакет виплат"),
    ("Placement preview", "Попередній перегляд розміщення"),
    ("PoolAI", "PoolAI"),
    (
        "Prefetch live pull metrics",
        "Метрики живого prefetch-отримання",
    ),
    ("Pricing metrics", "Метрики цін"),
    (
        "Protocol compatibility matrix",
        "Матриця сумісності протоколу",
    ),
    ("Protocol version", "Версія протоколу"),
    ("Quick Stats", "Швидка статистика"),
    ("RAID Artifacts", "Артефакти RAID"),
    ("RAID Management", "Керування RAID"),
    ("Recent Activity", "Нещодавня активність"),
    ("Register shard", "Зареєструвати шард"),
    ("Replication metrics", "Метрики реплікації"),
    ("Rewards", "Винагороди"),
    ("Rust Ratio (Phase F)", "Частка Rust (фаза F)"),
    ("SAML provider", "Провайдер SAML"),
    ("Security Management", "Керування безпекою"),
    ("Security advisories", "Сповіщення безпеки"),
    ("Security policy", "Політика безпеки"),
    ("Seed inventory", "Інвентар seed"),
    ("Settlement metrics", "Метрики розрахунків"),
    (
        "Signed capability documents",
        "Підписані документи можливостей",
    ),
    ("Status", "Статус"),
    ("Store artifact", "Зберегти артефакт"),
    ("System Configuration", "Конфігурація системи"),
    ("System Overview", "Огляд системи"),
    ("Telegram seats", "Місця Telegram"),
    ("Tenant Management", "Керування орендарями"),
    ("Tenants", "Орендарі"),
    ("Topology", "Топологія"),
    ("Topology Overview", "Огляд топології"),
    ("Trust metrics", "Метрики довіри"),
    ("Update job status", "Оновити статус завдання"),
    ("Update policy", "Політика оновлень"),
    ("Updates & compatibility", "Оновлення та сумісність"),
    ("Upload Artifact", "Завантажити артефакт"),
    ("Upload Library", "Завантажити бібліотеку"),
    ("User Management", "Керування користувачами"),
    ("Users", "Користувачі"),
    ("VM Instances", "Інстанси VM"),
    ("VM Management", "Керування VM"),
    ("VM action", "Дія VM"),
    ("Verification metrics", "Метрики перевірки"),
    ("Verify signed release", "Перевірити підписаний реліз"),
    ("Worker Management", "Керування воркерами"),
    ("Workers", "Воркери"),
    ("cpu_usage", "cpu_usage"),
    ("memory_usage", "memory_usage"),
    ("request_rate", "request_rate"),
];

/// TC-9d body i18n, second slice: buttons, form labels and table
/// headers on the Topcoat pages, EN -> UK. Covers the static
/// `button`/`label`/`th` literals plus the dynamic ones the inline
/// scripts build (`label:` column/field specs, header arrays,
/// row-action buttons); the chrome script's MutationObserver
/// translates rows rendered after first paint. Keys already in
/// `PAGE_HEADINGS_UK` are not repeated; the JS dictionary merges
/// both tables. Identifiers (`ID`, `GPU`, `VM`) map to themselves.
/// Placeholders, `option` text and aria-labels live in
/// `PAGE_ATTRS_UK` below; dynamic status strings are the next
/// i18n ticket.
const PAGE_CONTROLS_UK: &[(&str, &str)] = &[
    ("Acknowledge", "Підтвердити"),
    ("Actions", "Дії"),
    ("Active", "Активний"),
    ("Alert Threshold (0.0-1.0)", "Поріг сповіщення (0.0-1.0)"),
    (
        "Allowed IP ranges (CIDR, comma separated)",
        "Дозволені діапазони IP (CIDR, через кому)",
    ),
    ("Applied", "Застосовано"),
    ("Artifact Data (Base64)", "Дані артефакту (Base64)"),
    ("Artifact Name", "Назва артефакту"),
    (
        "Attribute mapping (key: value per line)",
        "Відповідність атрибутів (ключ: значення в рядку)",
    ),
    ("Authorization URL", "URL авторизації"),
    ("Auto Scaling", "Автомасштабування"),
    ("Available CPU Cores", "Доступні ядра CPU"),
    ("Available GPU Memory", "Доступна пам'ять GPU"),
    ("Bandwidth Mbps", "Пропускна здатність, Мбіт/с"),
    ("Cache TTL (s)", "TTL кешу (с)"),
    ("Cache age (s)", "Вік кешу (с)"),
    ("Cached at", "Кешовано о"),
    ("Cancel", "Скасувати"),
    ("Certificate Path", "Шлях до сертифіката"),
    ("Client ID", "ID клієнта"),
    ("Client secret", "Секрет клієнта"),
    ("Configured", "Налаштовано"),
    ("Coordinator build", "Збірка координатора"),
    ("Coordinator protocol", "Протокол координатора"),
    ("Create", "Створити"),
    ("Create Policy", "Створити політику"),
    ("Create Snapshot", "Створити знімок"),
    ("Create User", "Створити користувача"),
    ("Create job", "Створити завдання"),
    ("Created", "Створено"),
    ("Current Load", "Поточне навантаження"),
    ("Current Value", "Поточне значення"),
    ("Dashboard Name", "Назва панелі"),
    (
        "Default negotiation (no worker version)",
        "Узгодження за замовчуванням (без версії воркера)",
    ),
    ("Delete", "Видалити"),
    ("Description", "Опис"),
    ("Detailed Logging", "Детальне логування"),
    ("Dev verify public key", "Публічний ключ перевірки dev"),
    ("Edit", "Редагувати"),
    ("Egress", "Вихідний трафік"),
    ("Enable GPU", "Увімкнути GPU"),
    ("Enable HTTPS", "Увімкнути HTTPS"),
    ("Enabled", "Увімкнено"),
    ("End date", "Дата завершення"),
    ("Entity ID", "ID сутності"),
    ("Env override", "Перевизначення з env"),
    ("Expected Workers", "Очікувана кількість воркерів"),
    ("Fetch snapshot", "Отримати знімок"),
    ("Fresh until", "Свіже до"),
    ("Freshness", "Свіжість"),
    ("From Node", "З вузла"),
    ("GPU", "GPU"),
    ("GPU Count", "Кількість GPU"),
    ("GPU Memory Limit (MB)", "Ліміт пам'яті GPU (МБ)"),
    ("General", "Загальні"),
    ("Grace Active", "Grace активний"),
    ("Hooks", "Хуки"),
    ("ID", "ID"),
    (
        "Input artifact ids (comma separated)",
        "ID вхідних артефактів (через кому)",
    ),
    ("Install", "Встановити"),
    ("Instance ID", "ID інстанса"),
    ("Job ID", "ID завдання"),
    ("Key Path", "Шлях до ключа"),
    ("Kind", "Тип"),
    ("Last Rotated", "Остання ротація"),
    ("Latency (ms)", "Затримка (мс)"),
    ("Latency p50", "Затримка p50"),
    ("Layout (JSON, optional)", "Розкладка (JSON, необов'язково)"),
    ("Lease", "Оренда"),
    ("Lease epoch", "Епоха оренди"),
    ("Lease expires", "Оренда спливає"),
    ("Lease owner", "Власник оренди"),
    ("Lease owner (optional)", "Власник оренди (необов'язково)"),
    ("Lease state", "Стан оренди"),
    ("Level", "Рівень"),
    (
        "Library File (e.g., .zip, .tar.gz)",
        "Файл бібліотеки (напр. .zip, .tar.gz)",
    ),
    ("Library Name", "Назва бібліотеки"),
    ("Load", "Завантажити"),
    ("Log Level", "Рівень логування"),
    ("MFA Required", "Потрібна MFA"),
    ("Market min (USD)", "Мінімум ринку (USD)"),
    ("Max Failed Attempts", "Макс. невдалих спроб"),
    ("Max Workers", "Макс. воркерів"),
    ("Max failed login attempts", "Макс. невдалих спроб входу"),
    ("Metric", "Метрика"),
    ("Metric Name", "Назва метрики"),
    ("Metrics (comma-separated)", "Метрики (через кому)"),
    ("Metrics Interval (seconds)", "Інтервал метрик (секунди)"),
    ("Model ID", "ID моделі"),
    ("Model profile", "Профіль моделі"),
    ("Monitoring", "Моніторинг"),
    ("Name", "Назва"),
    (
        "New Password (leave empty to keep current)",
        "Новий пароль (порожньо — лишити поточний)",
    ),
    ("Node ID", "ID вузла"),
    ("Nodes", "Вузли"),
    ("OAuth2 Providers", "Провайдери OAuth2"),
    ("Operator", "Оператор"),
    ("Password", "Пароль"),
    ("Patch", "Патч"),
    ("Peer", "Пір"),
    ("Performance", "Продуктивність"),
    ("Placement (JSON)", "Розміщення (JSON)"),
    ("Pool Max Workers", "Макс. воркерів пулу"),
    ("Pool Queue Size", "Розмір черги пулу"),
    ("PoolAI quote (USD)", "Котирування PoolAI (USD)"),
    ("Power Limit (Watts)", "Ліміт потужності (вати)"),
    ("Preview placement", "Попередній перегляд розміщення"),
    ("Primary dev", "Основний dev"),
    ("Priority", "Пріоритет"),
    ("Provider at min", "Провайдер за мінімумом"),
    ("Public", "Публічна"),
    ("Public Dashboard", "Публічна панель"),
    ("Query", "Запит"),
    ("Queue Size", "Розмір черги"),
    ("Quota", "Квота"),
    ("Rebalance", "Перебалансувати"),
    ("Reboot", "Перезавантажити"),
    ("Redirect URI", "URI перенаправлення"),
    ("Refresh", "Оновити"),
    ("Region", "Регіон"),
    ("Register", "Зареєструвати"),
    ("Register Provider", "Зареєструвати провайдера"),
    ("Release manifest URL", "URL маніфесту релізу"),
    ("Renew", "Продовжити"),
    ("Request Timeout (seconds)", "Таймаут запиту (секунди)"),
    ("Require MFA", "Вимагати MFA"),
    ("Resources", "Ресурси"),
    ("Restore from Snapshot", "Відновити зі знімка"),
    ("Retention Days", "Дні зберігання"),
    ("Role", "Роль"),
    ("Rotate", "Ротувати"),
    ("Rotation Count", "Кількість ротацій"),
    ("Rule Name", "Назва правила"),
    ("Run", "Запустити"),
    ("Run GC", "Запустити GC"),
    ("Run ML Demo", "Запустити ML-демо"),
    ("SAML Providers", "Провайдери SAML"),
    ("SLO URL (optional)", "URL SLO (необов'язково)"),
    ("SSO URL", "URL SSO"),
    ("Save", "Зберегти"),
    ("Save Changes", "Зберегти зміни"),
    ("Save Configuration", "Зберегти конфігурацію"),
    ("Save profile", "Зберегти профіль"),
    (
        "Scaling Threshold (0.0-1.0)",
        "Поріг масштабування (0.0-1.0)",
    ),
    ("Schedule tick", "Запланувати tick"),
    ("Scopes (comma separated)", "Обсяги доступу (через кому)"),
    ("Secondary admin", "Вторинний admin"),
    ("Secret rotation", "Ротація секретів"),
    ("Security", "Безпека"),
    ("Security Policies", "Політики безпеки"),
    ("Session Timeout", "Таймаут сесії"),
    ("Session timeout (seconds)", "Таймаут сесії (секунди)"),
    ("Severity", "Серйозність"),
    ("Shutdown", "Вимкнути"),
    ("Size", "Розмір"),
    ("Source", "Джерело"),
    ("Stale until", "Застаріє о"),
    ("Start date", "Дата початку"),
    ("Store", "Зберегти"),
    ("Strategy", "Стратегія"),
    ("Sync Artifacts", "Синхронізувати артефакти"),
    ("System Name", "Назва системи"),
    ("Task profile", "Профіль завдання"),
    ("Temperature Limit (°C)", "Ліміт температури (°C)"),
    ("Threshold", "Поріг"),
    ("To Node", "До вузла"),
    ("Token URL", "URL токена"),
    ("Triggered", "Спрацювало"),
    ("Uninstall", "Деінсталювати"),
    ("Unit key", "Ключ одиниці"),
    ("Update", "Оновити"),
    ("Upload", "Завантажити"),
    ("Usage", "Використання"),
    ("Username", "Ім'я користувача"),
    ("VM", "VM"),
    ("Version", "Версія"),
    ("View", "Переглянути"),
    ("View Details", "Детальніше"),
    ("Worker", "Воркер"),
    ("X.509 certificate", "Сертифікат X.509"),
];

/// TC-9d body i18n, third slice: `placeholder` and `aria-label`
/// attribute text plus `option` text on the Topcoat pages, EN -> UK.
/// Covers the static attribute/option literals and the config
/// select options the inline script builds (`{ value, label }`
/// specs); option `value`s never change, only the visible text.
/// Keys already in `PAGE_HEADINGS_UK`/`PAGE_CONTROLS_UK` are not
/// repeated; the JS dictionary merges all three tables.
/// Identifiers and examples (`worker_id`, `my-model-lib`, `1.0.0`)
/// map to themselves. Dynamic status strings and wire keys of the
/// generic tables live in `PAGE_STATUS_UK`/`PAGE_WIRE_UK` below.
const PAGE_ATTRS_UK: &[(&str, &str)] = &[
    ("1.0.0", "1.0.0"),
    ("90.0", "90.0"),
    ("Admin", "Адміністратор"),
    ("All Levels", "Усі рівні"),
    ("Critical", "Критичний"),
    ("Dashboard description", "Опис панелі"),
    ("Debug", "Налагодження"),
    ("Enter new password", "Введіть новий пароль"),
    ("Enter password", "Введіть пароль"),
    ("Equal (==)", "Дорівнює (==)"),
    ("Error", "Помилка"),
    ("Greater or equal (>=)", "Більше або дорівнює (>=)"),
    ("Greater than (>)", "Більше ніж (>)"),
    ("HardwareVm", "HardwareVm"),
    ("Info", "Інформація"),
    ("Latency matrix", "Матриця затримок"),
    ("Less or equal (<=)", "Менше або дорівнює (<=)"),
    ("Less than (<)", "Менше ніж (<)"),
    ("My Dashboard", "Моя панель"),
    (
        "Paste base64-encoded data here",
        "Вставте сюди дані в base64",
    ),
    ("ProcessSandbox", "ProcessSandbox"),
    ("Security management", "Керування безпекою"),
    ("System configuration", "Конфігурація системи"),
    ("Topology overview", "Огляд топології"),
    ("Trace", "Трасування"),
    ("Viewer", "Глядач"),
    ("Warn", "Попередження"),
    ("Warning", "Попередження"),
    ("action", "дія"),
    (
        "advisory id (e.g. CVE-2026-0001)",
        "id сповіщення (напр. CVE-2026-0001)",
    ),
    ("artifact id (uuid)", "id артефакту (uuid)"),
    ("artifact_id", "artifact_id"),
    ("base64 data", "дані base64"),
    ("completed", "завершено"),
    (
        "cpu_usage, memory_usage, request_rate",
        "cpu_usage, memory_usage, request_rate",
    ),
    ("direct", "прямий"),
    ("embeddings", "ембеддинги"),
    ("executing", "виконується"),
    ("failed", "невдало"),
    ("fine_tune", "донавчання"),
    ("gpu_second", "GPU-секунда"),
    ("high-cpu-alert", "high-cpu-alert"),
    ("indexing", "індексування"),
    ("inference", "інференс"),
    ("inference_blended_token", "змішаний токен інференсу"),
    ("inference_input_token", "вхідний токен інференсу"),
    ("inference_output_token", "вихідний токен інференсу"),
    ("instance id (uuid)", "id інстансу (uuid)"),
    ("isolation", "ізоляція"),
    ("job_flat", "фіксовано за завдання"),
    ("lan_only", "лише LAN"),
    ("leased", "в оренді"),
    ("max CPU cores", "макс. ядер CPU"),
    ("max VM instances", "макс. інстансів VM"),
    ("max memory (MB)", "макс. пам'ять (МБ)"),
    ("max storage (MB)", "макс. сховище (МБ)"),
    ("max workers", "макс. воркерів"),
    (
        "max_concurrent_requests (default 10)",
        "max_concurrent_requests (типово 10)",
    ),
    ("memory", "пам'ять"),
    ("migrating", "мігрує"),
    ("my-artifact", "my-artifact"),
    ("my-model-lib", "my-model-lib"),
    ("name", "назва"),
    ("newuser", "newuser"),
    (
        "raid_logical_name (optional)",
        "raid_logical_name (необов'язково)",
    ),
    (
        "request_timeout_ms (default 5000)",
        "request_timeout_ms (типово 5000)",
    ),
    ("restart", "перезапуск"),
    ("rewarded", "винагороджено"),
    ("scheduled", "заплановано"),
    ("shard_id (optional)", "shard_id (необов'язково)"),
    ("start", "старт"),
    ("stop", "стоп"),
    ("submitted", "надіслано"),
    ("system", "система"),
    ("tenant id (UUID)", "id тенанта (UUID)"),
    ("tenant name", "назва тенанта"),
    ("training", "навчання"),
    ("verifying", "перевірка"),
    ("version", "версія"),
    ("version (default latest)", "версія (типово найновіша)"),
    ("vpn_proxy", "VPN-проксі"),
    ("white_ip", "білий IP"),
    ("worker_id", "worker_id"),
    (
        "worker_id (alphanumeric, - and _)",
        "worker_id (літери, цифри, - та _)",
    ),
];

/// TC-9d body i18n, fourth slice: dynamic status lines and the
/// remaining static body text on the Topcoat pages, EN -> UK.
/// Covers status/hint/badge/empty-state strings the inline scripts
/// set via `textContent`, busy button texts, value words in table
/// cells (`Yes`/`Disabled`/`unknown`), confirm/prompt fragments
/// (applied through `poolaiPageText` at call time, since native
/// dialogs have no DOM node to rewrite) and the static `p`/`div`/
/// `span`/`a` body lines slices 1-3 did not reach. Keys ending in
/// a space, `(` or `"` are prefixes of concatenated status lines
/// (`fetch error: ` + error); keys starting with a space or `?`
/// are suffixes. The chrome script applies exact, prefix and
/// suffix matches and adopts a new known English status when a
/// script rewrites the element, so polling updates stay
/// translatable. Server/wire text with no row stays English
/// fallback. Keys already in the earlier tables are not repeated;
/// the JS dictionary merges all tables.
const PAGE_STATUS_UK: &[(&str, &str)] = &[
    (" artifacts.", " артефактів."),
    ("\"? This action cannot be undone.", "\"? Цю дію не можна скасувати."),
    ("? This cannot be undone.", "? Цю дію не можна скасувати."),
    ("API", "API"),
    ("Accepted", "Прийнято"),
    ("Action failed", "Дія не вдалася"),
    ("Active while lease_expires_at is in the future.", "Активна, доки lease_expires_at у майбутньому."),
    ("Active:", "Активний:"),
    ("Admin: admin / admin123", "Адміністратор: admin / admin123"),
    ("Alert acknowledged", "Сповіщення підтверджено"),
    ("Alert rule created successfully", "Правило сповіщень успішно створено"),
    ("Are you sure you want to delete this user? This action cannot be undone.", "Ви впевнені, що хочете видалити цього користувача? Цю дію не можна скасувати."),
    ("Are you sure you want to trigger RAID rebalancing? This may impact system performance.", "Ви впевнені, що хочете запустити перебалансування RAID? Це може вплинути на продуктивність системи."),
    ("Artifact deleted successfully", "Артефакт успішно видалено"),
    ("Artifact deleted.", "Артефакт видалено."),
    ("Artifact stored.", "Артефакт збережено."),
    ("Artifact uploaded successfully", "Артефакт успішно завантажено"),
    ("Artifacts (", "Артефакти ("),
    ("Artifacts in Burst:", "Артефактів у Burst:"),
    ("Artifacts sync started", "Синхронізацію артефактів розпочато"),
    ("Artifacts:", "Артефакти:"),
    ("AutoML", "AutoML"),
    ("Avg Clustering Coefficient:", "Середній коефіцієнт кластеризації:"),
    ("Base replication:", "Базова реплікація:"),
    ("Burst threshold (RPS):", "Поріг Burst (RPS):"),
    ("BurstRAID Metrics", "Метрики BurstRAID"),
    ("BurstRAID strategy not active on this node.", "Стратегія BurstRAID неактивна на цьому вузлі."),
    ("CPU Cores:", "Ядра CPU:"),
    ("Cluster status", "Стан кластера"),
    ("Cluster:", "Кластер:"),
    ("Configuration saved successfully", "Конфігурацію успішно збережено"),
    ("Create a new snapshot? This will capture the current state of all artifacts.", "Створити новий знімок? Він зафіксує поточний стан усіх артефактів."),
    ("Create failed", "Не вдалося створити"),
    ("Create failed (", "Не вдалося створити ("),
    ("Create failed: ", "Не вдалося створити: "),
    ("Created:", "Створено:"),
    ("Current Load:", "Поточне навантаження:"),
    ("Current Snapshot", "Поточний знімок"),
    ("Dashboard created successfully", "Панель успішно створено"),
    ("Delete OAuth2 provider \"", "Видалити провайдера OAuth2 \""),
    ("Delete SAML provider \"", "Видалити провайдера SAML \""),
    ("Delete artifact \"", "Видалити артефакт \""),
    ("Delete failed", "Не вдалося видалити"),
    ("Delete failed (", "Не вдалося видалити ("),
    ("Delete failed: ", "Не вдалося видалити: "),
    ("Delete instance ", "Видалити інстанс "),
    ("Delete security policy \"", "Видалити політику безпеки \""),
    ("Delete tenant ", "Видалити орендаря "),
    ("Dev capability verify key fixture", "Фікстура ключа перевірки dev-можливостей"),
    ("Dev fixtures README", "README dev-фікстур"),
    ("Dev-stand shutdown/reboot (no host reboot).", "Вимкнення/перезавантаження dev-стенда (без перезавантаження хоста)."),
    ("Disabled", "Вимкнено"),
    ("Editing user ", "Редагування користувача "),
    ("Enter version to install (leave empty for latest):", "Введіть версію для встановлення (порожньо — найновіша):"),
    ("Enter version to update to (leave empty for latest):", "Введіть версію для оновлення (порожньо — найновіша):"),
    ("Error creating job: ", "Помилка створення завдання: "),
    ("Error deleting user: ", "Помилка видалення користувача: "),
    ("Error installing library: ", "Помилка встановлення бібліотеки: "),
    ("Error loading RAID data: ", "Помилка завантаження даних RAID: "),
    ("Error loading configuration: ", "Помилка завантаження конфігурації: "),
    ("Error loading fee split metrics: ", "Помилка завантаження метрик розподілу комісії: "),
    ("Error loading jobs: ", "Помилка завантаження завдань: "),
    ("Error loading latency matrix", "Помилка завантаження матриці затримок"),
    ("Error loading libraries: ", "Помилка завантаження бібліотек: "),
    ("Error loading metrics: ", "Помилка завантаження метрик: "),
    ("Error loading monitoring: ", "Помилка завантаження моніторингу: "),
    ("Error loading node resources: ", "Помилка завантаження ресурсів вузла: "),
    ("Error loading nodes", "Помилка завантаження вузлів"),
    ("Error loading pricing: ", "Помилка завантаження цін: "),
    ("Error loading topology: ", "Помилка завантаження топології: "),
    ("Error loading user for edit: ", "Помилка завантаження користувача для редагування: "),
    ("Error loading users: ", "Помилка завантаження користувачів: "),
    ("Error reading file", "Помилка читання файлу"),
    ("Error running scheduler: ", "Помилка запуску планувальника: "),
    ("Error saving configuration: ", "Помилка збереження конфігурації: "),
    ("Error updating job: ", "Помилка оновлення завдання: "),
    ("Error updating library: ", "Помилка оновлення бібліотеки: "),
    ("Error uploading artifact: ", "Помилка завантаження артефакту: "),
    ("Error uploading library: ", "Помилка завантаження бібліотеки: "),
    ("Error: ", "Помилка: "),
    ("Failed (", "Не вдалося ("),
    ("Failed to process OAuth2 token: ", "Не вдалося обробити токен OAuth2: "),
    ("Failed to start OAuth2 login: ", "Не вдалося розпочати вхід OAuth2: "),
    ("GPU Memory:", "Пам'ять GPU:"),
    ("Galaxy §4.3.1: worker or peer id holding the active lease (acquire/renew CAS owner).", "Galaxy §4.3.1: ID воркера або піра, що тримає активну оренду (власник CAS acquire/renew)."),
    ("Galaxy §5.2 locality placement", "Galaxy §5.2 розміщення за локальністю"),
    ("Galaxy §5.5 task-driven prefetch", "Galaxy §5.5 prefetch за завданнями"),
    ("Galaxy §6.6 edge verification", "Galaxy §6.6 перевірка edge"),
    ("Galaxy §6.6 untrusted telegram_edge", "Galaxy §6.6 недовірений telegram_edge"),
    ("Galaxy §9.3 compat matrix (docs)", "Galaxy §9.3 матриця сумісності (документація)"),
    ("Galaxy §9.5 update policy", "Galaxy §9.5 політика оновлень"),
    ("Galaxy §9.6 advisories", "Galaxy §9.6 сповіщення"),
    ("Galaxy §9.6 advisory stub list; acknowledge records audit metric (PH-S573).", "Список заглушок сповіщень Galaxy §9.6; підтвердження записує метрику аудиту (PH-S573)."),
    ("Garbage collection completed. Removed ", "Збирання сміття завершено. Видалено "),
    ("Inactive", "Неактивний"),
    ("Initialized:", "Ініціалізовано:"),
    ("Install failed (", "Не вдалося встановити ("),
    ("Installed", "Встановлено"),
    ("Instance created: ", "Інстанс створено: "),
    ("Insufficient permissions. Admin or Operator role required.", "Недостатньо прав. Потрібна роль адміністратора або оператора."),
    ("Insufficient permissions. Admin role required.", "Недостатньо прав. Потрібна роль адміністратора."),
    ("Invalid placement JSON: ", "Недійсний JSON розміщення: "),
    ("Job created: ", "Завдання створено: "),
    ("Job persistence backend", "Бекенд збереження завдань"),
    ("Job updated: ", "Завдання оновлено: "),
    ("Last updated", "Останнє оновлення"),
    ("Latency measurements", "Вимірювання затримки"),
    ("Leader ID:", "ID лідера:"),
    ("Lease acquired: ", "Оренду отримано: "),
    ("Lease expiry timestamp (Galaxy §4.3.1).", "Мітка часу спливання оренди (Galaxy §4.3.1)."),
    ("Lease renewed: ", "Оренду продовжено: "),
    ("Library install requested.", "Запитано встановлення бібліотеки."),
    ("Library installation started", "Встановлення бібліотеки розпочато"),
    ("Library uninstalled successfully", "Бібліотеку успішно деінстальовано"),
    ("Library update started", "Оновлення бібліотеки розпочато"),
    ("Library uploaded successfully", "Бібліотеку успішно завантажено"),
    ("Libs", "Бібліотеки"),
    ("Live from /api/enterprise/ai-ml (enterprise + ml build).", "Наживо з /api/enterprise/ai-ml (збірка enterprise + ml)."),
    ("Live from /api/enterprise/ai-ml/pipeline (enterprise + ml build).", "Наживо з /api/enterprise/ai-ml/pipeline (збірка enterprise + ml)."),
    ("Loading configuration…", "Завантаження конфігурації…"),
    ("Loading edge verification metrics…", "Завантаження метрик перевірки edge…"),
    ("Loading fee split metrics…", "Завантаження метрик розподілу комісії…"),
    ("Loading governance metrics…", "Завантаження метрик керування…"),
    ("Loading locality metrics…", "Завантаження метрик локальності…"),
    ("Loading prefetch metrics…", "Завантаження метрик prefetch…"),
    ("Loading pricing…", "Завантаження цін…"),
    ("Loading store…", "Завантаження сховища…"),
    ("Loading users…", "Завантаження користувачів…"),
    ("Loading…", "Завантаження…"),
    ("Logging in…", "Вхід…"),
    ("Login failed", "Не вдалося увійти"),
    ("Lower secondary fee (1–5%) improves market competitiveness; higher fee reduces worker payout.", "Нижча вторинна комісія (1–5%) покращує конкурентоспроможність на ринку; вища комісія зменшує виплату воркеру."),
    ("ML demo pipeline completed", "ML-демо-конвеєр завершено"),
    ("ML pipeline API unavailable. Build with enterprise + ml features to enable AI/ML pipelines.", "API ML-конвеєра недоступний. Зберіть із функціями enterprise + ml, щоб увімкнути AI/ML-конвеєри."),
    ("ML pipeline API unavailable: ", "API ML-конвеєра недоступний: "),
    ("Manage AI model instances, placement, and lifecycle.", "Керуйте інстансами AI-моделей, розміщенням і життєвим циклом."),
    ("Mode:", "Режим:"),
    ("Model ID required.", "Потрібен ID моделі."),
    ("Monitoring refreshed", "Моніторинг оновлено"),
    ("Monitoring store wire unavailable", "Wire сховища моніторингу недоступний"),
    ("Monitoring store: ", "Сховище моніторингу: "),
    ("Monotonic CAS generation; PATCH, renew, and grid result must match this epoch.", "Монотонне покоління CAS; PATCH, renew і результат сітки мають збігатися з цією епохою."),
    ("N/A", "Н/Д"),
    ("Name and data are required", "Потрібні назва й дані"),
    ("Name, version, and file are required", "Потрібні назва, версія й файл"),
    ("Never", "Ніколи"),
    ("No", "Ні"),
    ("No OAuth2 providers registered", "Немає зареєстрованих провайдерів OAuth2"),
    ("No SAML providers registered", "Немає зареєстрованих провайдерів SAML"),
    ("No active alerts", "Немає активних сповіщень"),
    ("No alert rules", "Немає правил сповіщень"),
    ("No artifacts found", "Артефактів не знайдено"),
    ("No dashboards created", "Панелей не створено"),
    ("No instances found", "Інстансів не знайдено"),
    ("No jobs yet", "Завдань ще немає"),
    ("No latency measurements available", "Немає доступних вимірювань затримки"),
    ("No libraries found", "Бібліотек не знайдено"),
    ("No nodes found", "Вузлів не знайдено"),
    ("No placement options available", "Немає доступних варіантів розміщення"),
    ("No rotatable secrets registered", "Немає зареєстрованих секретів для ротації"),
    ("No security policies defined", "Політик безпеки не визначено"),
    ("No snapshot available", "Знімка немає"),
    ("No tenants found", "Орендарів не знайдено"),
    ("No users found", "Користувачів не знайдено"),
    ("Node Resources: ", "Ресурси вузла: "),
    ("Nodes:", "Вузли:"),
    ("Not Installed", "Не встановлено"),
    ("Notes", "Примітки"),
    ("Number of workers expected for health checks", "Кількість воркерів, очікувана для перевірок стану"),
    ("OAuth2 authentication failed: ", "Автентифікація OAuth2 не вдалася: "),
    ("OAuth2 provider deleted: ", "Провайдера OAuth2 видалено: "),
    ("OAuth2 provider registered.", "Провайдера OAuth2 зареєстровано."),
    ("OAuth2 provider updated.", "Провайдера OAuth2 оновлено."),
    ("Open read-only dashboard", "Відкрити панель лише для читання"),
    ("Operator: operator / op123", "Оператор: operator / op123"),
    ("Optimization", "Оптимізація"),
    ("Or sign in with:", "Або увійдіть через:"),
    ("Paste base64-encoded artifact data", "Вставте дані артефакту в base64"),
    ("Patch needs a job id.", "Для патча потрібен ID завдання."),
    ("Peer id and region required.", "Потрібні ID піра й регіон."),
    ("Persisted peer profiles (Galaxy §8.1). Upsert via PUT (PH-S596).", "Збережені профілі пірів (Galaxy §8.1). Upsert через PUT (PH-S596)."),
    ("Pick a user with Edit first.", "Спочатку виберіть користувача через «Редагувати»."),
    ("Pipelines", "Конвеєри"),
    ("Policy store", "Сховище політик"),
    ("PoolAI power", "Живлення PoolAI"),
    ("Power ", "Живлення "),
    ("Power action failed", "Дія живлення не вдалася"),
    ("Profile saved.", "Профіль збережено."),
    ("Quick links", "Швидкі посилання"),
    ("RAID", "RAID"),
    ("RAID Strategy Status", "Стан стратегії RAID"),
    ("RELEASE_MANIFEST_SAMPLE.md", "RELEASE_MANIFEST_SAMPLE.md"),
    ("Raft consensus", "Консенсус Raft"),
    ("Read-only Galaxy governance pointers. Policy prose lives in docs — not duplicated here.", "Вказівники керування Galaxy лише для читання. Текст політики живе в документації — тут не дублюється."),
    ("Read-only Galaxy replication tier and pricing oracle counters (PH-S690/S691).", "Лічильники рівня реплікації Galaxy й оракула цін лише для читання (PH-S690/S691)."),
    ("Read-only coordinator seat snapshot (Galaxy §3.1, PH-S505).", "Знімок місць координатора лише для читання (Galaxy §3.1, PH-S505)."),
    ("Read-only coordinator seed inventory stub (Galaxy §5.5, PH-S195).", "Заглушка інвентаря seed координатора лише для читання (Galaxy §5.5, PH-S195)."),
    ("Read-only view of pending Galaxy verification checker tasks (PH-S494).", "Перегляд лише для читання очікуючих завдань перевірки Galaxy (PH-S494)."),
    ("Read-only: sign in as admin or operator to manage RAID.", "Лише читання: увійдіть як адміністратор або оператор, щоб керувати RAID."),
    ("Read-only: sign in as admin or operator to manage libraries.", "Лише читання: увійдіть як адміністратор або оператор, щоб керувати бібліотеками."),
    ("Read-only: sign in as admin to create, edit or delete users.", "Лише читання: увійдіть як адміністратор, щоб створювати, редагувати чи видаляти користувачів."),
    ("Read-only: sign in as admin to save configuration.", "Лише читання: увійдіть як адміністратор, щоб зберігати конфігурацію."),
    ("Read-only: sign in as operator or admin to write jobs.", "Лише читання: увійдіть як оператор або адміністратор, щоб писати завдання."),
    ("Rebalancing Enabled:", "Перебалансування увімкнено:"),
    ("Rebalancing triggered successfully", "Перебалансування успішно запущено"),
    ("Registration failed (", "Не вдалося зареєструвати ("),
    ("Renew needs a lease epoch.", "Для продовження потрібна епоха оренди."),
    ("Replication (base / max):", "Реплікація (базова / макс.):"),
    ("Replication:", "Реплікація:"),
    ("Requires write:jobs (operator or admin).", "Потрібно write:jobs (оператор або адміністратор)."),
    ("Restore from snapshot? This will restore the RAID state from the latest snapshot. This action cannot be undone.", "Відновити зі знімка? Це відновить стан RAID з останнього знімка. Цю дію не можна скасувати."),
    ("Restored from snapshot successfully", "Успішно відновлено зі знімка"),
    ("Role:", "Роль:"),
    ("Rotation finished with hook errors: ", "Ротацію завершено з помилками хуків: "),
    ("Run garbage collection? This will remove old artifacts that are no longer referenced.", "Запустити збирання сміття? Це видалить старі артефакти, на які більше немає посилань."),
    ("Running demo…", "Запуск демо…"),
    ("Runtime env readout for Galaxy §9.5 opt-in update policy (PH-S549). Policy prose lives in docs.", "Зчитування env середовища виконання для політики оновлень Galaxy §9.5 за згодою (PH-S549). Текст політики живе в документації."),
    ("SAML provider deleted: ", "Провайдера SAML видалено: "),
    ("SAML provider registered.", "Провайдера SAML зареєстровано."),
    ("SAML provider updated.", "Провайдера SAML оновлено."),
    ("SECURITY_HARDENING.md", "SECURITY_HARDENING.md"),
    ("SSO store", "Сховище SSO"),
    ("Save failed (", "Не вдалося зберегти ("),
    ("Save failed: ", "Не вдалося зберегти: "),
    ("Saving…", "Збереження…"),
    ("Scheduler tick: ", "Tick планувальника: "),
    ("Secret rotation completed: ", "Ротацію секретів завершено: "),
    ("Security policy created.", "Політику безпеки створено."),
    ("Security policy deleted: ", "Політику безпеки видалено: "),
    ("Security policy updated.", "Політику безпеки оновлено."),
    ("Sequence:", "Послідовність:"),
    ("Shard registered.", "Шард зареєстровано."),
    ("Sign in with ", "Увійти через "),
    ("Signed in as admin/operator: RAID writes allowed.", "Увійшли як адміністратор/оператор: запис RAID дозволено."),
    ("Signed in as admin/operator: library writes allowed.", "Увійшли як адміністратор/оператор: запис бібліотек дозволено."),
    ("Signed in as admin: configuration writes allowed (admin:all).", "Увійшли як адміністратор: запис конфігурації дозволено (admin:all)."),
    ("Signed in as admin: user writes allowed (admin:all).", "Увійшли як адміністратор: запис користувачів дозволено (admin:all)."),
    ("Signed in: jobs write allowed (write:jobs / write:all).", "Увійшли: запис завдань дозволено (write:jobs / write:all)."),
    ("Skip to main content", "Перейти до основного вмісту"),
    ("SmallWorld Network Metrics", "Метрики мережі SmallWorld"),
    ("SmallWorld strategy not active on this node.", "Стратегія SmallWorld неактивна на цьому вузлі."),
    ("Snapshot created successfully", "Знімок успішно створено"),
    ("Storage used:", "Використано сховища:"),
    ("Store: ", "Сховище: "),
    ("System Memory:", "Системна пам'ять:"),
    ("Target Clustering:", "Цільова кластеризація:"),
    ("Term:", "Термін:"),
    ("Test accounts:", "Тестові облікові записи:"),
    ("This build does not include the ml feature, so the AI/ML API is not mounted. Nothing is shown as live.", "Ця збірка не містить функції ml, тож AI/ML API не змонтовано. Нічого не показується як живе."),
    ("Topology refresh initiated", "Оновлення топології розпочато"),
    ("Total Artifacts:", "Усього артефактів:"),
    ("Total Nodes:", "Усього вузлів:"),
    ("Total Requests:", "Усього запитів:"),
    ("UI", "UI"),
    ("Uninstall library \"", "Деінсталювати бібліотеку \""),
    ("Unknown tab: ", "Невідома вкладка: "),
    ("Unsupported", "Не підтримується"),
    ("Update job status: ", "Оновити статус завдання: "),
    ("Upgrade required", "Потрібне оновлення"),
    ("User created successfully", "Користувача успішно створено"),
    ("User deleted successfully", "Користувача успішно видалено"),
    ("User updated successfully", "Користувача успішно оновлено"),
    ("VM action requested.", "Запитано дію VM."),
    ("VM create requested.", "Запитано створення VM."),
    ("VM delete requested.", "Запитано видалення VM."),
    ("Verify-release quickstart (§ PH-S71)", "Швидкий старт verify-release (§ PH-S71)"),
    ("View Details ", "Детальніше "),
    ("View network topology, latency matrix, and node resources.", "Переглядайте топологію мережі, матрицю затримок і ресурси вузлів."),
    ("Viewer: viewer / view123", "Глядач: viewer / view123"),
    ("Worker created.", "Воркера створено."),
    ("Worker deleted.", "Воркера видалено."),
    ("Write actions", "Дії запису"),
    ("Write operations are available for authenticated users with appropriate permissions.", "Операції запису доступні автентифікованим користувачам із відповідними правами."),
    ("Yes", "Так"),
    ("accepted", "прийнято"),
    ("delete failed: ", "не вдалося видалити: "),
    ("fetch error: ", "помилка отримання: "),
    ("load failed: ", "не вдалося завантажити: "),
    ("no metrics", "немає метрик"),
    ("no rows", "немає рядків"),
    ("ok: ", "ок: "),
    ("preview error: ", "помилка попереднього перегляду: "),
    ("rotation failed: ", "ротація не вдалася: "),
    ("save failed: ", "не вдалося зберегти: "),
    ("tenant JSON: ", "JSON орендаря: "),
    ("unconfigured", "неналаштовано"),
    ("unknown", "невідомо"),
    ("view error: ", "помилка перегляду: "),
];

/// TC-9d body i18n, fourth slice: wire keys of the generic
/// tables, EN -> UK. The generic renderer uses JSON object keys
/// as column/row headers (`wireRenderTable`); these are the keys
/// the Topcoat scripts and store badges read, so their headers
/// translate through the same `th` rewrite. A wire key with no
/// row (new API field, gauge name) stays English fallback until
/// it is added here. Keys already in the earlier tables are not
/// repeated.
const PAGE_WIRE_UK: &[(&str, &str)] = &[
    ("acknowledged", "підтверджено"),
    ("active", "активний"),
    ("artifact_count", "кількість артефактів"),
    ("authorization_url", "URL авторизації"),
    ("available_cpu_cores", "доступні ядра CPU"),
    ("available_gpu_memory_mb", "доступна пам'ять GPU (МБ)"),
    ("available_memory_mb", "доступна пам'ять (МБ)"),
    ("backend", "бекенд"),
    ("base_path", "базовий шлях"),
    ("cached_at_secs", "кешовано о (сек)"),
    ("client_id", "ID клієнта"),
    ("cluster_status", "стан кластера"),
    ("configured", "налаштовано"),
    ("created_at", "створено"),
    ("current_load", "поточне навантаження"),
    ("current_value", "поточне значення"),
    ("description", "опис"),
    ("enabled", "увімкнено"),
    ("entity_id", "ID сутності"),
    ("freshness", "свіжість"),
    ("grace_active", "grace активний"),
    ("health", "стан"),
    ("hook_count", "кількість хуків"),
    ("horizon_depth", "глибина горизонту"),
    ("id", "ID"),
    ("input_artifact_ids", "ID вхідних артефактів"),
    ("installed", "встановлено"),
    ("installed_version", "встановлена версія"),
    ("instance_id", "ID інстансу"),
    ("is_public", "публічна"),
    ("jobs", "завдання"),
    ("kind", "тип"),
    ("l1_cache", "кеш L1"),
    ("last_rotated_unix", "остання ротація (unix)"),
    ("last_updated", "останнє оновлення"),
    ("latency_matrix", "матриця затримок"),
    ("latency_measurements", "вимірювання затримки"),
    ("leader_id", "ID лідера"),
    ("lease_epoch", "епоха оренди"),
    ("lease_expires_at", "оренда спливає"),
    ("lease_owner", "власник оренди"),
    ("max_cpu_cores", "макс. ядер CPU"),
    ("max_failed_attempts", "макс. невдалих спроб"),
    ("max_memory_mb", "макс. пам'ять (МБ)"),
    ("max_storage_mb", "макс. сховище (МБ)"),
    ("max_vm_instances", "макс. інстансів VM"),
    ("max_workers", "макс. воркерів"),
    ("memory_mb", "пам'ять (МБ)"),
    ("metadata", "метадані"),
    ("metric", "метрика"),
    ("metrics", "метрики"),
    ("mode", "режим"),
    ("model_id", "ID моделі"),
    ("model_profile", "профіль моделі"),
    ("node_count", "кількість вузлів"),
    ("node_id", "ID вузла"),
    ("nodes", "вузли"),
    ("note", "примітка"),
    ("operator", "оператор"),
    ("path", "шлях"),
    ("placement", "розміщення"),
    ("previews", "попередні перегляди"),
    ("primary_dev_fee_bps", "комісія основного dev (bps)"),
    ("priority", "пріоритет"),
    ("provider_id_at_min", "ID провайдера за мінімумом"),
    ("query", "запит"),
    ("queue_size", "розмір черги"),
    ("region", "регіон"),
    ("removed_count", "кількість видалених"),
    ("replication_status", "стан реплікації"),
    ("require_mfa", "потрібна MFA"),
    ("role", "роль"),
    ("rotation_count", "кількість ротацій"),
    (
        "secondary_admin_fee_max_bps",
        "макс. комісія вторинного admin (bps)",
    ),
    (
        "secondary_admin_fee_min_bps",
        "мін. комісія вторинного admin (bps)",
    ),
    ("sequence", "послідовність"),
    ("session_timeout", "таймаут сесії"),
    ("severity", "серйозність"),
    ("size", "розмір"),
    ("source", "джерело"),
    ("status", "статус"),
    ("store", "сховище"),
    ("store_backend", "бекенд сховища"),
    ("task_profile", "профіль завдання"),
    ("term", "термін"),
    ("threshold", "поріг"),
    ("timestamp", "мітка часу"),
    ("total_artifacts", "усього артефактів"),
    ("total_cpu_cores", "усього ядер CPU"),
    ("total_gpu_memory_mb", "усього пам'яті GPU (МБ)"),
    ("total_memory_mb", "усього пам'яті (МБ)"),
    ("total_requests", "усього запитів"),
    ("triggered_at", "спрацювало"),
    ("trust_store_backend", "бекенд сховища довіри"),
    ("type", "тип"),
    ("unit_key", "ключ одиниці"),
    ("updated_at", "оновлено"),
    ("usage", "використання"),
    ("usage_percent", "використання (%)"),
    ("username", "ім'я користувача"),
    ("vm_id", "ID VM"),
    ("workers", "воркери"),
];

fn js_string(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '<' => out.push_str("\\u003c"),
            _ => out.push(ch),
        }
    }
    out.push('"');
    out
}

fn page_uk_js() -> String {
    let mut out = String::from("{");
    for (en, uk) in PAGE_HEADINGS_UK
        .iter()
        .chain(PAGE_CONTROLS_UK)
        .chain(PAGE_ATTRS_UK)
        .chain(PAGE_STATUS_UK)
        .chain(PAGE_WIRE_UK)
    {
        out.push_str(&js_string(en));
        out.push(':');
        out.push_str(&js_string(uk));
        out.push(',');
    }
    out.push('}');
    out
}

/// Prefix/suffix dictionary for concatenated status lines: only the
/// status table, so a short control label (`Name`) can never
/// prefix-match a longer status sentence.
fn page_status_uk_js() -> String {
    let mut out = String::from("{");
    for (en, uk) in PAGE_STATUS_UK {
        out.push_str(&js_string(en));
        out.push(':');
        out.push_str(&js_string(uk));
        out.push(',');
    }
    out.push('}');
    out
}

const CHROME_SCRIPT: &str = r#"
(function () {
  'use strict';
  var PAGE_UK = __PAGE_UK__;
  var PAGE_STATUS_UK = __PAGE_STATUS_UK__;
  var STRINGS = {
    en: {
      'chrome.theme': 'Theme',
      'chrome.language': 'Language',
      'chrome.theme.dark': 'Dark',
      'chrome.theme.light': 'Light',
      'chrome.theme.highContrast': 'High contrast'
    },
    uk: {
      'chrome.theme': 'Тема',
      'chrome.language': 'Мова',
      'chrome.theme.dark': 'Темна',
      'chrome.theme.light': 'Світла',
      'chrome.theme.highContrast': 'Високий контраст'
    }
  };
  function normalizeTheme(name) {
    return (name === 'light' || name === 'high-contrast') ? name : 'dark';
  }
  function normalizeLang(lang) {
    var x = String(lang || '').toLowerCase();
    return (x === 'uk' || x === 'ua') ? 'uk' : 'en';
  }
  function stored(key) {
    try { return localStorage.getItem(key); } catch (e) { return null; }
  }
  function store(key, value) {
    try { localStorage.setItem(key, value); } catch (e) {}
  }
  function getTheme() { return normalizeTheme(stored('poolai_theme')); }
  function getLang() { return normalizeLang(stored('poolai_ui_lang')); }
  function t(key) {
    var row = STRINGS[getLang()] || STRINGS.en;
    return row[key] || STRINGS.en[key] || key;
  }
  // Exact row, else longest status prefix (`fetch error: ` + error)
  // and/or status suffix (`? This cannot be undone.`); null when the
  // text has no row and stays English fallback.
  function pageTextUk(text) {
    if (PAGE_UK[text]) return PAGE_UK[text];
    var best = null;
    var bestSuffix = null;
    for (var key in PAGE_STATUS_UK) {
      var last = key.charAt(key.length - 1);
      if (key.length < text.length &&
          (last === ' ' || last === '(' || last === '"') &&
          text.indexOf(key) === 0 &&
          (!best || key.length > best.length)) best = key;
      var first = key.charAt(0);
      if (key.length < text.length &&
          (first === ' ' || first === '?' || first === '"') &&
          text.slice(text.length - key.length) === key &&
          (!bestSuffix || key.length > bestSuffix.length)) bestSuffix = key;
    }
    if (!best && !bestSuffix) return null;
    var out = best ? PAGE_STATUS_UK[best] + text.slice(best.length) : text;
    if (bestSuffix) {
      out = out.slice(0, out.length - bestSuffix.length) + PAGE_STATUS_UK[bestSuffix];
    }
    return out;
  }
  // Native confirm/prompt dialogs have no DOM node to rewrite, so
  // page scripts pass their text through here at call time.
  function poolaiPageText(text) {
    if (getLang() !== 'uk') return text;
    return pageTextUk(text) || text;
  }
  function translatePage(lang) {
    document.querySelectorAll('h1, h2, h3, h4, title, button, label, th, option, p, td, span, div, small, a, summary, strong, b, li').forEach(function (el) {
      if (el.hasAttribute('data-i18n')) return;
      var node = null;
      for (var i = 0; i < el.childNodes.length; i++) {
        if (el.childNodes[i].nodeType === 3 && el.childNodes[i].textContent.trim()) { node = el.childNodes[i]; break; }
      }
      if (!node) return;
      var current = node.textContent.trim();
      if (!el.dataset.poolaiI18nOrig) el.dataset.poolaiI18nOrig = current;
      var orig = el.dataset.poolaiI18nOrig;
      var uk = pageTextUk(orig);
      if (current !== orig && current !== uk) {
        // A script rewrote the element (busy text, next poll status):
        // adopt a known English status as the new original, leave
        // unknown server/wire text untouched.
        var adopted = pageTextUk(current);
        if (!adopted) return;
        orig = current;
        el.dataset.poolaiI18nOrig = orig;
        uk = adopted;
      }
      if (!uk) return;
      var prefix = /^\s/.test(node.textContent) ? ' ' : '';
      var suffix = /\s$/.test(node.textContent) ? ' ' : '';
      var next = prefix + ((lang === 'uk') ? uk : orig) + suffix;
      if (node.textContent !== next) node.textContent = next;
    });
    // Attribute text (placeholder, aria-label, title): same
    // orig/UK guard, so a script-set attribute is never clobbered;
    // a known English replacement is adopted like status text.
    [['placeholder', 'poolaiI18nPh'], ['aria-label', 'poolaiI18nAria'], ['title', 'poolaiI18nTitle']].forEach(function (pair) {
      document.querySelectorAll('[' + pair[0] + ']').forEach(function (el) {
        if (!el.dataset[pair[1]]) el.dataset[pair[1]] = el.getAttribute(pair[0]);
        var orig = el.dataset[pair[1]];
        var uk = pageTextUk(orig);
        var current = el.getAttribute(pair[0]);
        if (current !== orig && current !== uk) {
          var adopted = pageTextUk(current);
          if (!adopted) return;
          orig = current;
          el.dataset[pair[1]] = orig;
          uk = adopted;
        }
        if (!uk) return;
        var next = (lang === 'uk') ? uk : orig;
        if (current !== next) el.setAttribute(pair[0], next);
      });
    });
  }
  function apply() {
    var theme = getTheme();
    var lang = getLang();
    document.documentElement.dataset.poolaiTheme = theme;
    document.documentElement.lang = lang;
    translatePage(lang);
    document.querySelectorAll('[data-i18n]').forEach(function (el) {
      var key = el.getAttribute('data-i18n');
      if (key && STRINGS.en[key]) el.textContent = t(key);
    });
    document.querySelectorAll('[data-theme-set]').forEach(function (btn) {
      btn.setAttribute('aria-pressed', btn.getAttribute('data-theme-set') === theme ? 'true' : 'false');
    });
    document.querySelectorAll('[data-lang-set]').forEach(function (btn) {
      btn.setAttribute('aria-pressed', btn.getAttribute('data-lang-set') === lang ? 'true' : 'false');
    });
  }
  function setTheme(name) {
    store('poolai_theme', normalizeTheme(name));
    apply();
    document.dispatchEvent(new CustomEvent('poolai:themechange', { detail: { theme: getTheme() } }));
  }
  function setLang(lang) {
    store('poolai_ui_lang', normalizeLang(lang));
    apply();
    document.dispatchEvent(new CustomEvent('poolai:langchange', { detail: { lang: getLang() } }));
  }
  function bind() {
    document.querySelectorAll('[data-theme-set]').forEach(function (btn) {
      btn.addEventListener('click', function () { setTheme(btn.getAttribute('data-theme-set')); });
    });
    document.querySelectorAll('[data-lang-set]').forEach(function (btn) {
      btn.addEventListener('click', function () { setLang(btn.getAttribute('data-lang-set')); });
    });
    apply();
    // Dynamic rows (poll renders, row actions, status lines) arrive
    // after first paint; translate new subtrees and placeholder/
    // aria-label/title attributes as they land. Our own text
    // rewrites are characterData and translatePage is a no-op when
    // the text already matches, so observing characterData (a
    // status text set on an existing element) cannot loop.
    if (window.MutationObserver && document.body) {
      var observer = new MutationObserver(function (mutations) {
        for (var i = 0; i < mutations.length; i++) {
          if (mutations[i].type === 'characterData') {
            var parent = mutations[i].target.parentElement;
            if (parent && parent.matches('button, label, th, option, p, td, span, div, small, a, summary, strong, b, li, h3, h4')) {
              translatePage(getLang());
              return;
            }
            continue;
          }
          var target = mutations[i].target;
          if (target.nodeType === 1 &&
              target.matches('button, label, th, option, p, td, span, div, small, a, summary, strong, b, li, h3, h4, [placeholder], [aria-label], [title]')) {
            translatePage(getLang());
            return;
          }
          var added = mutations[i].addedNodes;
          for (var j = 0; j < added.length; j++) {
            var node = added[j];
            if (node.nodeType === 1 &&
                (node.matches('button, label, th, option, p, td, span, div, small, a, summary, strong, b, li, h3, h4, [placeholder], [aria-label], [title]') ||
                 node.querySelector('button, label, th, option, p, td, span, div, small, a, summary, strong, b, li, h3, h4, [placeholder], [aria-label], [title]'))) {
              translatePage(getLang());
              return;
            }
          }
        }
      });
      observer.observe(document.body, { childList: true, characterData: true, subtree: true });
    }
  }
  // Head script: stamp theme/lang on the root element before first paint,
  // then bind the toolbar once the body exists.
  document.documentElement.dataset.poolaiTheme = getTheme();
  document.documentElement.lang = getLang();
  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', bind);
  } else {
    bind();
  }
  window.PoolAiI18n = { getLang: getLang, setLang: setLang, t: t, apply: apply, pageText: poolaiPageText };
  window.poolaiPageText = poolaiPageText;
  window.poolaiApplyTheme = setTheme;
  window.poolaiNormalizeTheme = normalizeTheme;
})();
"#;

/// Head half of the chrome: theme CSS + the preference script.
/// Rendered through the one `RawScript` node (repo-owned text only),
/// because a nested `impl View` is not a `NodeViewParts` in Topcoat.
fn chrome_head() -> RawScript {
    RawScript(format!(
        "<style>{}</style><script>{}</script>",
        chrome_css(),
        CHROME_SCRIPT
            .replace("__PAGE_UK__", &page_uk_js())
            .replace("__PAGE_STATUS_UK__", &page_status_uk_js())
    ))
}

/// Body half of the chrome: theme + language toggles (legacy ids/keys).
fn chrome_bar() -> RawScript {
    RawScript(
        "<div id=\"poolai-chrome\">\
         <span id=\"poolai-theme-toggle\" class=\"poolai-chrome-group\">\
         <span data-i18n=\"chrome.theme\">Theme</span> \
         <button type=\"button\" data-theme-set=\"dark\" aria-pressed=\"true\" data-i18n=\"chrome.theme.dark\">Dark</button> \
         <button type=\"button\" data-theme-set=\"light\" aria-pressed=\"false\" data-i18n=\"chrome.theme.light\">Light</button> \
         <button type=\"button\" data-theme-set=\"high-contrast\" aria-pressed=\"false\" data-i18n=\"chrome.theme.highContrast\">High contrast</button>\
         </span> \
         <span id=\"poolai-lang-toggle\" class=\"poolai-chrome-group\">\
         <span data-i18n=\"chrome.language\">Language</span> \
         <button type=\"button\" data-lang-set=\"en\" aria-pressed=\"true\">EN</button> \
         <button type=\"button\" data-lang-set=\"uk\" aria-pressed=\"false\">UK</button>\
         </span></div>"
            .to_string(),
    )
}

const POLL_TEMPLATE: &str = r#"
async function poll(id, url) {
  const el = document.getElementById(id);
  try {
    const r = await fetch(url, {credentials: 'same-origin'});
    const j = await r.json();
    el.innerHTML = '';
    const pre = document.createElement('pre'); pre.tabIndex = 0;
    pre.textContent = JSON.stringify(j, null, 2);
    el.appendChild(pre);
  } catch (e) {
    el.textContent = 'fetch error: ' + e;
  }
}
__CALLS__
"#;

/// Builds the polling script for `(div id, api url)` pairs.
fn poll_script(targets: &[(&str, &str)]) -> String {
    let mut calls = String::new();
    for (id, url) in targets {
        calls.push_str(&format!("poll('{id}', '{url}');\n"));
        calls.push_str(&format!(
            "setInterval(() => poll('{id}', '{url}'), 5000);\n"
        ));
    }
    POLL_TEMPLATE.replace("__CALLS__", &calls)
}

/// Wraps the existing axum app: Topcoat owns the migrated pages, everything
/// else falls through to axum unchanged.
///
/// `state` registers [`ApiContext`] in the request context for the write
/// procedures; the unit tests pass `None` unless they exercise a write.
pub fn topcoat_router(app: axum::Router, state: Option<ApiContext>) -> Router {
    let builder = Router::builder()
        .page(home)
        .page(login)
        .page(login_alias)
        .page(status)
        .page(health)
        .page(metrics)
        .page(jobs)
        .page(memory)
        .page(discovery)
        .page(rewards)
        .page(ops)
        .page(instances)
        .page(topology)
        .page(grid)
        .page(workers)
        .page(libs)
        .page(vm_page)
        .page(raid)
        .page(help)
        .page(admin_workers)
        .page(admin_instances)
        .page(admin_dashboard)
        .page(admin_audit)
        .route(memory_register)
        .route(reward_create)
        .route(job_create)
        .route(job_schedule)
        .route(user_create)
        .route(vm_create)
        .route(job_lease)
        .route(job_lease_renew)
        .route(job_patch)
        .route(raid_artifact_create)
        .route(raid_artifact_delete)
        .route(instance_create)
        .route(instance_delete)
        .route(vm_delete)
        .route(vm_action)
        .route(worker_create)
        .route(worker_delete)
        .route(library_install)
        .route(secrets_rotate);
    // Tenant management needs the enterprise API surface
    // (`ApiContext::tenant_manager`), so it is registered only when that
    // feature is compiled in - same as the legacy `/ui/admin/tenants` route.
    #[cfg(feature = "enterprise")]
    let builder = builder
        .page(admin_tenants)
        .page(admin_ai_ml)
        .page(admin_telegram_seats)
        .page(admin_seed_inventory)
        .page(admin_security_advisories)
        .page(admin_grid_verification)
        .page(admin_grid_replication_pricing)
        .page(admin_payout_batch)
        .page(admin_network_profiles)
        .page(admin_vm_page)
        .page(admin_security)
        .page(admin_monitoring)
        .page(admin_jobs)
        .page(admin_grid_pricing)
        .page(admin_updates_compat)
        .page(admin_topology)
        .page(admin_users)
        .page(admin_config)
        .page(admin_libs_page)
        .page(admin_raid_page)
        .route(tenant_create)
        .route(tenant_update)
        .route(tenant_delete)
        .route(advisory_acknowledge)
        .route(oauth2_provider_create)
        .route(oauth2_provider_update)
        .route(oauth2_provider_delete)
        .route(saml_provider_create)
        .route(saml_provider_update)
        .route(saml_provider_delete)
        .route(security_policy_create)
        .route(security_policy_update)
        .route(security_policy_delete)
        .route(monitoring_alert_acknowledge)
        .route(monitoring_dashboard_create)
        .route(monitoring_alert_rule_create);
    let builder = builder.route(TowerRoute::any("/{*rest}", app));
    let mut builder = builder;
    if let Some(state) = state {
        builder = builder.with(state);
    }
    builder.build()
}

/// The read-only pages served by Topcoat (also the parity-test list).
pub const MIGRATED_PAGES: &[&str] = &[
    "/ui",
    "/ui/auth",
    "/ui/login",
    "/ui/status",
    "/ui/health",
    "/ui/metrics",
    "/ui/jobs",
    "/ui/memory",
    "/ui/discovery",
    "/ui/rewards",
    "/ui/ops",
    "/ui/instances",
    "/ui/topology",
    "/ui/grid",
    "/ui/workers",
    "/ui/libs",
    "/ui/vm",
    "/ui/raid",
    "/ui/help",
    "/admin",
    "/admin/audit",
    "/admin/workers",
];

fn page_doc<'a>(cx: &'a Cx, title: &'a str, script: String) -> impl View + 'a {
    let _ = cx;
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head><title>(title)</title>(chrome_head())</head>
            <body>
                (chrome_bar())
                <div id="data"></div>
                <div id="data2"></div>
                <div id="data3"></div>
                <script>(RawScript(script))</script>
            </body>
        </html>
    }
}

#[page("/ui/status")]
async fn status(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(page_doc(
        cx,
        "Status",
        poll_script(&[("data", "/api/v1/status")]),
    ))
}

#[page("/ui/health")]
async fn health(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(page_doc(
        cx,
        "Health",
        poll_script(&[("data", "/api/v1/health")]),
    ))
}

#[page("/ui/metrics")]
async fn metrics(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(page_doc(
        cx,
        "Metrics",
        poll_script(&[("data", "/api/v1/metrics")]),
    ))
}

#[page("/ui/jobs")]
async fn jobs(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(page_doc(
        cx,
        "Jobs",
        poll_script(&[("data", "/api/v1/jobs")]),
    ))
}

/// Polling + register form glue for the memory write page (TC-9b).
fn memory_script() -> String {
    format!(
        r#"{}
document.getElementById('memory-register').addEventListener('submit', async (event) => {{
  event.preventDefault();
  const status = document.getElementById('memory-register-status');
  const token = localStorage.getItem('poolai_token') || '';
  const args = [
    document.getElementById('memory-artifact-id').value.trim(),
    document.getElementById('memory-version').value.trim(),
    document.getElementById('memory-shard-id').value.trim(),
    document.getElementById('memory-raid-name').value.trim(),
  ];
  try {{
    const response = await fetch('/api/topcoat/memory/register', {{
      method: 'POST',
      headers: {{
        'content-type': 'application/json',
        'authorization': token ? 'Bearer ' + token : '',
      }},
      body: JSON.stringify(args),
    }});
    status.textContent = response.ok
      ? 'Shard registered.'
      : 'Registration failed (' + response.status + ').';
  }} catch (error) {{
    status.textContent = 'fetch error: ' + error;
  }}
}});
"#,
        poll_script(&[("data", "/api/v1/memory/shards")])
    )
}

#[page("/ui/memory")]
async fn memory(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head><title>("Memory")</title>(chrome_head())</head>
            <body>
                (chrome_bar())
                <div id="data"></div>
                <div id="data2"></div>
                <div id="data3"></div>
                <form id="memory-register">
                    <h2>("Register shard")</h2>
                    <input id="memory-artifact-id" placeholder="artifact_id" aria-label="artifact_id" required="required">
                    <input id="memory-version" placeholder="version" aria-label="version" required="required">
                    <input id="memory-shard-id" placeholder="shard_id (optional)" aria-label="shard_id (optional)">
                    <input id="memory-raid-name" placeholder="raid_logical_name (optional)" aria-label="raid_logical_name (optional)">
                    <button type="submit">("Register")</button>
                    <p id="memory-register-status" role="status"></p>
                </form>
                <script>(RawScript(memory_script()))</script>
            </body>
        </html>
    })
}

#[page("/ui/discovery")]
async fn discovery(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(page_doc(
        cx,
        "Discovery",
        poll_script(&[
            ("data", "/api/v1/discovery/peers"),
            ("data2", "/api/v1/discovery/virtual-nodes"),
        ]),
    ))
}

#[page("/ui/rewards")]
async fn rewards(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(page_doc(
        cx,
        "Rewards",
        poll_script(&[("data", "/api/v1/rewards")]),
    ))
}

#[page("/ui/ops")]
async fn ops(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(page_doc(
        cx,
        "Ops",
        poll_script(&[("data", "/api/v1/ops/ratio96")]),
    ))
}

#[page("/ui/instances")]
async fn instances(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(page_doc(
        cx,
        "Instances",
        poll_script(&[("data", "/api/v1/instance")]),
    ))
}

#[page("/ui/topology")]
async fn topology(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(page_doc(
        cx,
        "Topology",
        poll_script(&[("data", "/api/v1/topology/nodes")]),
    ))
}

#[page("/ui/grid")]
async fn grid(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(page_doc(
        cx,
        "Grid",
        poll_script(&[
            ("data", "/api/v1/grid/seed-inventory"),
            ("data2", "/api/v1/grid/trust-metrics"),
            ("data3", "/api/v1/grid/governance-metrics"),
        ]),
    ))
}

/// Polling + create/delete form glue for the workers page (TC-9b).
fn workers_script() -> String {
    format!(
        r#"{}
document.getElementById('worker-create').addEventListener('submit', async (event) => {{
  event.preventDefault();
  const status = document.getElementById('worker-create-status');
  const token = localStorage.getItem('poolai_token') || '';
  const payload = {{
    worker_id: document.getElementById('worker-id').value.trim(),
    max_concurrent_requests: parseInt(document.getElementById('worker-max-concurrent').value, 10) || 10,
    request_timeout_ms: parseInt(document.getElementById('worker-timeout').value, 10) || 5000,
  }};
  try {{
    const response = await fetch('/api/topcoat/workers/create', {{
      method: 'POST',
      headers: {{
        'content-type': 'application/json',
        'authorization': token ? 'Bearer ' + token : '',
      }},
      body: JSON.stringify([JSON.stringify(payload)]),
    }});
    status.textContent = response.ok
      ? 'Worker created.'
      : 'Create failed (' + response.status + ').';
  }} catch (error) {{
    status.textContent = 'fetch error: ' + error;
  }}
}});
document.getElementById('worker-delete').addEventListener('submit', async (event) => {{
  event.preventDefault();
  const status = document.getElementById('worker-delete-status');
  const token = localStorage.getItem('poolai_token') || '';
  const id = document.getElementById('worker-delete-id').value.trim();
  try {{
    const response = await fetch('/api/topcoat/workers/delete', {{
      method: 'POST',
      headers: {{
        'content-type': 'application/json',
        'authorization': token ? 'Bearer ' + token : '',
      }},
      body: JSON.stringify([id]),
    }});
    status.textContent = response.ok
      ? 'Worker deleted.'
      : 'Delete failed (' + response.status + ').';
  }} catch (error) {{
    status.textContent = 'fetch error: ' + error;
  }}
}});
"#,
        poll_script(&[("data", "/api/v1/workers")])
    )
}

#[page("/ui/workers")]
async fn workers(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head><title>("Workers")</title>(chrome_head())</head>
            <body>
                (chrome_bar())
                <div id="data"></div>
                <form id="worker-create">
                    <h2>("Create worker")</h2>
                    <input id="worker-id" placeholder="worker_id" aria-label="worker_id" required="required">
                    <input id="worker-max-concurrent" placeholder="max_concurrent_requests (default 10)" aria-label="max_concurrent_requests (default 10)">
                    <input id="worker-timeout" placeholder="request_timeout_ms (default 5000)" aria-label="request_timeout_ms (default 5000)">
                    <button type="submit">("Create")</button>
                    <p id="worker-create-status" role="status"></p>
                </form>
                <form id="worker-delete">
                    <h2>("Delete worker")</h2>
                    <input id="worker-delete-id" placeholder="worker_id" aria-label="worker_id" required="required">
                    <button type="submit">("Delete")</button>
                    <p id="worker-delete-status" role="status"></p>
                </form>
                <script>(RawScript(workers_script()))</script>
            </body>
        </html>
    })
}

/// Polling + install form glue for the libraries page (TC-9b).
fn libs_script() -> String {
    format!(
        r#"{}
document.getElementById('lib-install').addEventListener('submit', async (event) => {{
  event.preventDefault();
  const status = document.getElementById('lib-install-status');
  const token = localStorage.getItem('poolai_token') || '';
  const name = document.getElementById('lib-name').value.trim();
  const version = document.getElementById('lib-version').value.trim() || 'latest';
  try {{
    const response = await fetch('/api/topcoat/libs/install', {{
      method: 'POST',
      headers: {{
        'content-type': 'application/json',
        'authorization': token ? 'Bearer ' + token : '',
      }},
      body: JSON.stringify([name, version]),
    }});
    status.textContent = response.ok
      ? 'Library install requested.'
      : 'Install failed (' + response.status + ').';
  }} catch (error) {{
    status.textContent = 'fetch error: ' + error;
  }}
}});
"#,
        poll_script(&[("data", "/api/v1/libraries")])
    )
}

#[page("/ui/libs")]
async fn libs(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head><title>("Libraries")</title>(chrome_head())</head>
            <body>
                (chrome_bar())
                <div id="data"></div>
                <form id="lib-install">
                    <h2>("Install library")</h2>
                    <input id="lib-name" placeholder="name" aria-label="name" required="required">
                    <input id="lib-version" placeholder="version (default latest)" aria-label="version (default latest)">
                    <button type="submit">("Install")</button>
                    <p id="lib-install-status" role="status"></p>
                </form>
                <script>(RawScript(libs_script()))</script>
            </body>
        </html>
    })
}

/// Polling + create/delete/action form glue for the VM page (TC-9b). The
/// write procedures (`vm/create`, `vm/delete`, `vm/action`) already exist.
/// The instance list renders through the shared wire table renderer (one
/// `<tr>` per instance with id + name cells), not the raw-JSON `<pre>`
/// poll dump: the admin E2E create/delete flow keys off the list row and
/// the instance id rendered in it (CI #1815 admin red).
fn vm_script() -> String {
    format!(
        r#"{}
function vmForm(id, url, okText, failText, args) {{
  document.getElementById(id).addEventListener('submit', async (event) => {{
    event.preventDefault();
    const token = localStorage.getItem('poolai_token') || '';
    const status = document.getElementById(id + '-status');
    try {{
      const response = await fetch(url, {{
        method: 'POST',
        headers: {{
          'content-type': 'application/json',
          'authorization': token ? 'Bearer ' + token : '',
        }},
        body: JSON.stringify(args()),
      }});
      status.textContent = response.ok ? okText : failText + ' (' + response.status + ').';
    }} catch (error) {{
      status.textContent = 'fetch error: ' + error;
    }}
  }});
}}
vmForm('vm-create', '/api/topcoat/vm/create', 'VM create requested.', 'Create failed', () => [
  document.getElementById('vm-name').value.trim(),
  document.getElementById('vm-isolation').value,
]);
vmForm('vm-delete', '/api/topcoat/vm/delete', 'VM delete requested.', 'Delete failed', () => [
  document.getElementById('vm-delete-id').value.trim(),
]);
vmForm('vm-action', '/api/topcoat/vm/action', 'VM action requested.', 'Action failed', () => [
  document.getElementById('vm-action-id').value.trim(),
  document.getElementById('vm-action-op').value,
]);
wireLoadInto('data', '/api/v1/vm/instances');
setInterval(() => wireLoadInto('data', '/api/v1/vm/instances'), 5000);
"#,
        wire_renderer_script()
    )
}

#[page("/ui/vm")]
async fn vm_page(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head><title>("VM Instances")</title>(chrome_head())</head>
            <body>
                (chrome_bar())
                <div id="data"></div>
                <form id="vm-create">
                    <h2>("Create VM instance")</h2>
                    <input id="vm-name" placeholder="name" aria-label="name" required="required">
                    <select id="vm-isolation" aria-label="isolation">
                        <option value="ProcessSandbox">"ProcessSandbox"</option>
                        <option value="HardwareVm">"HardwareVm"</option>
                    </select>
                    <button type="submit">("Create")</button>
                    <p id="vm-create-status" role="status"></p>
                </form>
                <form id="vm-delete">
                    <h2>("Delete VM instance")</h2>
                    <input id="vm-delete-id" placeholder="instance id (uuid)" aria-label="instance id (uuid)" required="required">
                    <button type="submit">("Delete")</button>
                    <p id="vm-delete-status" role="status"></p>
                </form>
                <form id="vm-action">
                    <h2>("VM action")</h2>
                    <input id="vm-action-id" placeholder="instance id (uuid)" aria-label="instance id (uuid)" required="required">
                    <select id="vm-action-op" aria-label="action">
                        <option value="start">"start"</option>
                        <option value="stop">"stop"</option>
                        <option value="restart">"restart"</option>
                    </select>
                    <button type="submit">("Run")</button>
                    <p id="vm-action-status" role="status"></p>
                </form>
                <script>(RawScript(vm_script()))</script>
            </body>
        </html>
    })
}

/// Polling + create/delete form glue for the RAID artifacts page (TC-9b).
fn raid_script() -> String {
    format!(
        r#"{}
function raidForm(id, url, okText, failText, args) {{
  document.getElementById(id).addEventListener('submit', async (event) => {{
    event.preventDefault();
    const token = localStorage.getItem('poolai_token') || '';
    const status = document.getElementById(id + '-status');
    try {{
      const response = await fetch(url, {{
        method: 'POST',
        headers: {{
          'content-type': 'application/json',
          'authorization': token ? 'Bearer ' + token : '',
        }},
        body: JSON.stringify(args()),
      }});
      status.textContent = response.ok ? okText : failText + ' (' + response.status + ').';
    }} catch (error) {{
      status.textContent = 'fetch error: ' + error;
    }}
  }});
}}
raidForm('raid-create', '/api/topcoat/raid/artifact/create', 'Artifact stored.', 'Create failed', () => [
  document.getElementById('raid-name').value.trim(),
  document.getElementById('raid-data').value.trim(),
]);
raidForm('raid-delete', '/api/topcoat/raid/artifact/delete', 'Artifact deleted.', 'Delete failed', () => [
  document.getElementById('raid-delete-id').value.trim(),
]);
"#,
        poll_script(&[("data", "/api/v1/raid/artifacts")])
    )
}

#[page("/ui/raid")]
async fn raid(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head><title>("RAID Artifacts")</title>(chrome_head())</head>
            <body>
                (chrome_bar())
                <div id="data"></div>
                <form id="raid-create">
                    <h2>("Store artifact")</h2>
                    <input id="raid-name" placeholder="name" aria-label="name" required="required">
                    <textarea id="raid-data" placeholder="base64 data" aria-label="base64 data" required="required"></textarea>
                    <button type="submit">("Store")</button>
                    <p id="raid-create-status" role="status"></p>
                </form>
                <form id="raid-delete">
                    <h2>("Delete artifact")</h2>
                    <input id="raid-delete-id" placeholder="artifact id (uuid)" aria-label="artifact id (uuid)" required="required">
                    <button type="submit">("Delete")</button>
                    <p id="raid-delete-status" role="status"></p>
                </form>
                <script>(RawScript(raid_script()))</script>
            </body>
        </html>
    })
}

/// Static help page (TC-9b): the same onboarding pointers as the legacy
/// `/ui/help`, linking to the Topcoat pages (unmigrated targets fall through
/// to the axum app).
#[page("/ui/help")]
async fn help(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head><title>("Help")</title>(chrome_head())</head>
            <body>
                (chrome_bar())
                <h1>("Help")</h1>
                <h2>("Getting started")</h2>
                <p>"PoolAI is a local-first grid/router. Start read-only, then connect workers."</p>
                <h3>("First run in 3 steps")</h3>
                <ol>
                    <li><a href="/ui/status">"Check status"</a>" - is the server up? "<code>"/api/v1/status"</code></li>
                    <li><a href="/ui/workers">"Connect a worker"</a>" - register or inspect workers"</li>
                    <li><a href="/ui/libs">"Register libraries"</a>" - models and weights"</li>
                </ol>
                <h3>("Pages")</h3>
                <ul>
                    <li><a href="/ui/status">"Status"</a>" - is PoolAI running?"</li>
                    <li><a href="/ui/health">"Health"</a>" - database / memory / workers / GPU checks"</li>
                    <li><a href="/ui/metrics">"Metrics"</a>" - system metrics"</li>
                    <li><a href="/ui/workers">"Workers"</a>" - worker management"</li>
                    <li><a href="/ui/libs">"Libs"</a>" - library management"</li>
                    <li><a href="/ui/vm">"VM"</a>" - VM instance management"</li>
                    <li><a href="/ui/raid">"RAID"</a>" - RAID artifact management"</li>
                    <li><a href="/ui/jobs">"Jobs"</a>" - job layer status"</li>
                    <li><a href="/ui/memory">"Memory"</a>" - memory shards"</li>
                    <li><a href="/ui/discovery">"Discovery"</a>" - peers + virtual nodes"</li>
                    <li><a href="/ui/rewards">"Rewards"</a>" - reward statistics"</li>
                    <li><a href="/ui/ops">"Ops"</a>" - ratio96 operations wire"</li>
                    <li><a href="/ui/instances">"Instances"</a>" - model instances"</li>
                    <li><a href="/ui/topology">"Topology"</a>" - node resources"</li>
                    <li><a href="/ui/grid">"Grid"</a>" - read-only grid metrics"</li>
                </ul>
                <p>"Write operations require authentication with an appropriate role. See "<a href="/ui/auth">"Login"</a>" if actions are disabled."</p>
            </body>
        </html>
    })
}

/// Home glue (TC-9b, last legacy pages): the legacy `/ui` home kept its
/// client auth gate (`requireAuth`: no stored user, or an expired token the
/// refresh cannot renew, redirects to `/ui/auth`) and the PoolAI power
/// shortcut (`POST /api/v1/ops/power`, dev-stand guard, no host reboot).
/// The power endpoint has no auth middleware in axum and the legacy fetch
/// sent no Bearer token, so this port keeps exactly that bar and invents
/// no procedure; the token refresh keeps the legacy Bearer call to
/// `POST /api/v1/refresh`. The Admin quick link exists only in enterprise
/// builds, like legacy. Status text goes through `textContent`, never
/// `innerHTML` with wire data.
fn home_script() -> String {
    let enterprise = if cfg!(feature = "enterprise") {
        "true"
    } else {
        "false"
    };
    format!(
        r#"
const homeEnterprise = {enterprise};
function homeGetUser() {{
  const user = localStorage.getItem('poolai_user');
  const role = localStorage.getItem('poolai_role');
  return user ? {{ username: user, role: role || 'Viewer' }} : null;
}}
function homeRemoveToken() {{
  localStorage.removeItem('poolai_token');
  localStorage.removeItem('poolai_user');
  localStorage.removeItem('poolai_role');
  localStorage.removeItem('poolai_token_exp');
}}
async function homeRefreshToken() {{
  try {{
    const token = localStorage.getItem('poolai_token');
    if (!token) return false;
    const res = await fetch('/api/v1/refresh', {{
      method: 'POST',
      headers: {{ 'accept': 'application/json', 'content-type': 'application/json', 'authorization': 'Bearer ' + token }},
    }});
    if (res.ok) {{
      const data = await res.json();
      localStorage.setItem('poolai_token', data.token);
      if (data.role) {{
        const user = homeGetUser();
        if (user) {{
          localStorage.setItem('poolai_user', user.username);
          localStorage.setItem('poolai_role', data.role);
        }}
      }}
      return true;
    }}
    return false;
  }} catch (e) {{
    return false;
  }}
}}
async function homeValidateToken() {{
  const token = localStorage.getItem('poolai_token');
  if (!token) return false;
  try {{
    const parts = token.split('.');
    if (parts.length === 3) {{
      const payload = JSON.parse(atob(parts[1]));
      const now = Math.floor(Date.now() / 1000);
      if (payload.exp && payload.exp < now) {{
        return await homeRefreshToken();
      }}
      return true;
    }} else if (token.startsWith('dev_token_')) {{
      const tokenData = localStorage.getItem('poolai_token_exp');
      if (tokenData) {{
        const exp = parseInt(tokenData, 10);
        const now = Math.floor(Date.now() / 1000);
        if (exp && exp < now) {{
          return await homeRefreshToken();
        }}
      }}
      return true;
    }}
    return false;
  }} catch (e) {{
    return false;
  }}
}}
async function homeRequireAuth() {{
  const user = homeGetUser();
  if (!user) {{
    window.location.href = '/ui/auth';
    return false;
  }}
  const isValid = await homeValidateToken();
  if (!isValid) {{
    homeRemoveToken();
    window.location.href = '/ui/auth';
    return false;
  }}
  return true;
}}
function homePowerAnnounce(message) {{
  const status = document.getElementById('home-power-status');
  if (status) status.textContent = message;
}}
async function homePowerAction(action) {{
  try {{
    localStorage.setItem('poolai.home.lastLaunch', JSON.stringify({{
      port: window.location.port || '8080',
      path: window.location.pathname,
      saved_at: Date.now(),
    }}));
    localStorage.setItem('poolai.home.lastPower', JSON.stringify({{ action: action, saved_at: Date.now() }}));
  }} catch (e) {{ /* ignore */ }}
  const response = await fetch('/api/v1/ops/power', {{
    method: 'POST',
    headers: {{ 'Content-Type': 'application/json' }},
    body: JSON.stringify({{ action: action }}),
  }});
  return response.json();
}}
function homeBindPower(id, action) {{
  const button = document.getElementById(id);
  if (!button) return;
  button.addEventListener('click', () => {{
    homePowerAction(action).then((body) => {{
      homePowerAnnounce('Power ' + action + ': ' + (body.note || 'accepted'));
    }}).catch(() => {{
      homePowerAnnounce('Power action failed');
    }});
  }});
}}
if (homeEnterprise) {{
  const slot = document.getElementById('home-admin-quick');
  if (slot) {{
    slot.appendChild(document.createTextNode(' · '));
    const link = document.createElement('a');
    link.href = '/ui/admin';
    link.textContent = 'Admin';
    slot.appendChild(link);
  }}
}}
homeBindPower('home-power-shutdown', 'shutdown');
homeBindPower('home-power-reboot', 'reboot');
homeRequireAuth();
"#
    )
}

/// Home page (TC-9b): the legacy `/ui` blocks verbatim (API, UI, PoolAI
/// power, quick links, notes) behind the same client auth gate.
#[page("/ui")]
async fn home(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head><title>("Home - PoolAI")</title>(chrome_head())</head>
            <body>
                (chrome_bar())
                <h1>("Home")</h1>
                <div class="grid">
                    <div class="item">
                        <div><b>("API")</b></div>
                        <div class="muted">"Base: "<code>"/api/v1"</code></div>
                        <div><a href="/api/v1/status">"/api/v1/status"</a></div>
                    </div>
                    <div class="item">
                        <div><b>("UI")</b></div>
                        <div class="muted">"Pages under "<code>"/ui"</code></div>
                        <div><a href="/ui/status">("Open read-only dashboard")</a></div>
                    </div>
                </div>
                <div class="grid">
                    <div class="item">
                        <div><b>("PoolAI power")</b></div>
                        <div class="muted">("Dev-stand shutdown/reboot (no host reboot).")</div>
                        <div>
                            <button type="button" class="btn" id="home-power-shutdown">("Shutdown")</button>
                            <button type="button" class="btn btn-secondary" id="home-power-reboot">("Reboot")</button>
                        </div>
                        <p id="home-power-status" role="status"></p>
                    </div>
                    <div class="item">
                        <b>("Quick links")</b>
                        <div>
                            <a href="/ui/metrics">("Metrics")</a>" · "
                            <a href="/ui/workers">("Workers")</a>" · "
                            <a href="/ui/libs">("Libs")</a>" · "
                            <a href="/ui/vm">("VM")</a>" · "
                            <a href="/ui/raid">("RAID")</a><span id="home-admin-quick"></span>
                        </div>
                    </div>
                    <div class="item">
                        <div><b>("Notes")</b></div>
                        <div class="muted">("Write operations are available for authenticated users with appropriate permissions.")</div>
                    </div>
                </div>
                <script>(RawScript(home_script()))</script>
            </body>
        </html>
    })
}

/// Login glue (TC-9b, last legacy pages): the legacy `/ui/auth` + `/ui/login`
/// form posts credentials to the existing public axum `POST /api/v1/login`
/// (no new procedure, no invented permission bar), stores the same
/// localStorage keys (`poolai_token`, `poolai_user`, `poolai_role`,
/// `poolai_token_exp`, `poolai_bootstrap_admin_show`) and redirects to
/// `/ui`. An already signed-in user is redirected to `/ui` on load, the
/// OAuth2 callback query (`token`/`error`) is handled like legacy, and the
/// provider buttons come from `GET /api/enterprise/security/oauth2/providers`
/// (enterprise surface; a failed or empty read hides the block, like
/// legacy) and redirect to `/api/enterprise/auth/{provider}`. Provider
/// buttons are built with DOM properties and `textContent`, never
/// `innerHTML` with wire data.
fn login_script() -> String {
    r#"
function loginShowAlert(message, type) {
  const alert = document.getElementById('alert');
  if (!alert) return;
  alert.className = 'alert alert-' + (type || 'error');
  alert.textContent = message;
  alert.style.display = 'block';
}
function loginHideAlert() {
  const alert = document.getElementById('alert');
  if (alert) alert.style.display = 'none';
}
function loginApiError(payload) {
  if (!payload || typeof payload !== 'object') return null;
  const e = payload.error;
  if (typeof e === 'string') return e;
  if (e && typeof e === 'object' && typeof e.message === 'string') return e.message;
  if (typeof payload.message === 'string') return payload.message;
  return null;
}
function loginSetUser(username, role) {
  localStorage.setItem('poolai_user', username);
  localStorage.setItem('poolai_role', role);
}
async function handleLogin(event) {
  event.preventDefault();
  loginHideAlert();
  const username = document.getElementById('username').value;
  const password = document.getElementById('password').value;
  const btn = document.getElementById('loginBtn');
  btn.disabled = true;
  btn.textContent = 'Logging in…';
  try {
    const res = await fetch('/api/v1/login', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ username, password }),
    });
    if (!res.ok) {
      const data = await res.json();
      throw new Error(loginApiError(data) || 'Login failed');
    }
    const data = await res.json();
    localStorage.setItem('poolai_token', data.token);
    loginSetUser(username, data.role);
    try {
      if (data.bootstrap_default_admin === true) {
        localStorage.setItem('poolai_bootstrap_admin_show', '1');
      } else {
        localStorage.removeItem('poolai_bootstrap_admin_show');
      }
    } catch (e) { /* ignore */ }
    if (data.expires_in) {
      const exp = Math.floor(Date.now() / 1000) + data.expires_in;
      localStorage.setItem('poolai_token_exp', exp.toString());
    }
    window.location.href = '/ui';
  } catch (e) {
    loginShowAlert(e.message || 'Login failed', 'error');
  } finally {
    btn.disabled = false;
    btn.textContent = 'Login';
  }
}
function handleOAuth2Login(provider) {
  loginHideAlert();
  try {
    window.location.href = '/api/enterprise/auth/' + provider;
  } catch (e) {
    loginShowAlert('Failed to start OAuth2 login: ' + e.message, 'error');
  }
}
async function checkOAuth2Callback() {
  const urlParams = new URLSearchParams(window.location.search);
  const token = urlParams.get('token');
  const error = urlParams.get('error');
  if (error) {
    loginShowAlert('OAuth2 authentication failed: ' + error, 'error');
    window.history.replaceState({}, document.title, '/ui/auth');
    return;
  }
  if (token) {
    try {
      localStorage.setItem('poolai_token', token);
      const username = urlParams.get('username') || 'oauth2_user';
      const role = urlParams.get('role') || 'Viewer';
      loginSetUser(username, role);
      const expiresIn = urlParams.get('expires_in');
      if (expiresIn) {
        const exp = Math.floor(Date.now() / 1000) + parseInt(expiresIn, 10);
        localStorage.setItem('poolai_token_exp', exp.toString());
      } else {
        const exp = Math.floor(Date.now() / 1000) + 3600;
        localStorage.setItem('poolai_token_exp', exp.toString());
      }
      window.history.replaceState({}, document.title, '/ui');
      window.location.href = '/ui';
    } catch (e) {
      loginShowAlert('Failed to process OAuth2 token: ' + e.message, 'error');
    }
  }
}
async function loadOAuth2Providers() {
  const container = document.getElementById('oauth2-providers');
  if (!container) return;
  try {
    const res = await fetch('/api/enterprise/security/oauth2/providers');
    if (!res.ok) return;
    const providers = await res.json();
    const availableProviders = Array.isArray(providers)
      ? providers.filter((p) => p.enabled && (p.name === 'github' || p.name === 'google' || p.name === 'telegram'))
      : [];
    if (availableProviders.length === 0) {
      container.style.display = 'none';
      return;
    }
    container.textContent = '';
    const heading = document.createElement('div');
    heading.textContent = 'Or sign in with:';
    container.appendChild(heading);
    const row = document.createElement('div');
    availableProviders.forEach((provider) => {
      const providerName = provider.name.toLowerCase();
      let icon = '';
      let label = providerName.charAt(0).toUpperCase() + providerName.slice(1);
      if (providerName === 'github') {
        icon = '🔷';
      } else if (providerName === 'google') {
        icon = '🔴';
      } else if (providerName === 'telegram') {
        icon = '✈️';
        label = 'Telegram';
      }
      const button = document.createElement('button');
      button.type = 'button';
      button.className = 'btn oauth2-btn';
      button.style.minWidth = '120px';
      button.setAttribute('aria-label', 'Sign in with ' + label);
      button.textContent = icon + ' ' + label;
      button.addEventListener('click', () => handleOAuth2Login(providerName));
      row.appendChild(button);
    });
    container.appendChild(row);
    container.style.display = 'block';
  } catch (e) {
    container.style.display = 'none';
  }
}
if (localStorage.getItem('poolai_user')) {
  window.location.href = '/ui';
} else {
  checkOAuth2Callback();
  loadOAuth2Providers();
  const loginForm = document.getElementById('loginForm');
  if (loginForm) loginForm.addEventListener('submit', handleLogin);
}
"#
    .to_string()
}

/// Login page body shared by `/ui/auth` and `/ui/login` (TC-9b): the legacy
/// form, alert, OAuth2 provider slot and test accounts verbatim.
fn login_view(cx: &Cx) -> impl View + '_ {
    let _ = cx;
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head><title>("Login - PoolAI")</title>(chrome_head())</head>
            <body>
                (chrome_bar())
                <a href="#auth_main" class="skip_link">("Skip to main content")</a>
                <div class="wrap">
                    <div class="topbar">
                        <div class="brand"><h1>("PoolAI")</h1></div>
                    </div>
                    <div class="content" id="auth_main" role="main">
                        <div class="card">
                            <h2>("Login")</h2>
                            <div id="alert" role="alert" aria-live="assertive"></div>
                            <form id="loginForm">
                                <div class="form-group">
                                    <label for="username">("Username")</label>
                                    <input type="text" id="username" name="username" required="required" autocomplete="username">
                                </div>
                                <div class="form-group">
                                    <label for="password">("Password")</label>
                                    <input type="password" id="password" name="password" required="required" autocomplete="current-password">
                                </div>
                                <button type="submit" class="btn" id="loginBtn">("Login")</button>
                            </form>
                            <div id="oauth2-providers" style="display: none;"></div>
                            <div>
                                <div><strong>("Test accounts:")</strong></div>
                                <div>("Admin: admin / admin123")</div>
                                <div>("Operator: operator / op123")</div>
                                <div>("Viewer: viewer / view123")</div>
                            </div>
                        </div>
                    </div>
                </div>
                <script>(RawScript(login_script()))</script>
            </body>
        </html>
    }
}

/// Login page (TC-9b): legacy `/ui/auth`.
#[page("/ui/auth")]
async fn login(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(login_view(cx))
}

/// Login page alias (TC-9b): legacy `/ui/login` served the same page.
#[page("/ui/login")]
async fn login_alias(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(login_view(cx))
}

/// Polling + create/delete form glue for the admin workers page (TC-9b).
fn admin_workers_script() -> String {
    format!(
        r#"{}
document.getElementById('aw-create').addEventListener('submit', async (event) => {{
  event.preventDefault();
  const status = document.getElementById('aw-create-status');
  const token = localStorage.getItem('poolai_token') || '';
  const payload = {{
    worker_id: document.getElementById('aw-worker-id').value.trim(),
    max_concurrent_requests: parseInt(document.getElementById('aw-max-concurrent').value, 10) || 10,
    request_timeout_ms: parseInt(document.getElementById('aw-timeout').value, 10) || 5000,
  }};
  try {{
    const response = await fetch('/api/topcoat/workers/create', {{
      method: 'POST',
      headers: {{
        'content-type': 'application/json',
        'authorization': token ? 'Bearer ' + token : '',
      }},
      body: JSON.stringify([JSON.stringify(payload)]),
    }});
    status.textContent = response.ok ? 'Worker created.' : 'Create failed (' + response.status + ').';
  }} catch (error) {{
    status.textContent = 'fetch error: ' + error;
  }}
}});
document.getElementById('aw-delete').addEventListener('submit', async (event) => {{
  event.preventDefault();
  const status = document.getElementById('aw-delete-status');
  const token = localStorage.getItem('poolai_token') || '';
  const id = document.getElementById('aw-delete-id').value.trim();
  try {{
    const response = await fetch('/api/topcoat/workers/delete', {{
      method: 'POST',
      headers: {{
        'content-type': 'application/json',
        'authorization': token ? 'Bearer ' + token : '',
      }},
      body: JSON.stringify([id]),
    }});
    status.textContent = response.ok ? 'Worker deleted.' : 'Delete failed (' + response.status + ').';
  }} catch (error) {{
    status.textContent = 'fetch error: ' + error;
  }}
}});
"#,
        poll_script(&[
            ("data", "/api/v1/workers"),
            ("data2", "/api/v1/discovery/virtual-nodes")
        ])
    )
}

#[page("/admin/workers")]
async fn admin_workers(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head><title>("Worker Management")</title>(chrome_head())</head>
            <body>
                (chrome_bar())
                <h1>("Worker Management")</h1>
                <h2>("Workers")</h2>
                <div id="data"></div>
                <form id="aw-create">
                    <h3>("Create worker")</h3>
                    <input id="aw-worker-id" placeholder="worker_id (alphanumeric, - and _)" aria-label="worker_id (alphanumeric, - and _)" required="required">
                    <input id="aw-max-concurrent" placeholder="max_concurrent_requests (default 10)" aria-label="max_concurrent_requests (default 10)">
                    <input id="aw-timeout" placeholder="request_timeout_ms (default 5000)" aria-label="request_timeout_ms (default 5000)">
                    <button type="submit">("Create")</button>
                    <p id="aw-create-status" role="status"></p>
                </form>
                <form id="aw-delete">
                    <h3>("Delete worker")</h3>
                    <input id="aw-delete-id" placeholder="worker_id" aria-label="worker_id" required="required">
                    <button type="submit">("Delete")</button>
                    <p id="aw-delete-status" role="status"></p>
                </form>
                <h2>("Galaxy virtual nodes")</h2>
                <div id="data2"></div>
                <script>(RawScript(admin_workers_script()))</script>
            </body>
        </html>
    })
}

/// Model instances glue (TC-9b D2 reference): table with row actions
/// (View/Delete), create form through the guarded procedure, and placement
/// preview.
fn admin_instances_script() -> String {
    let mut script = wire_renderer_script().to_string();
    script.push_str(
        r#"
function instancesSetStatus(text) {
  const status = document.getElementById('instances-status');
  if (status) status.textContent = text;
}
function instancesRender(data) {
  const el = document.getElementById('data');
  if (!el) return;
  el.innerHTML = '';
  const list = (data && data.instances) || [];
  if (!list.length) {
    el.appendChild(wireCell('p', 'No instances found'));
    return;
  }
  const table = document.createElement('table');
  const head = document.createElement('thead');
  const headRow = document.createElement('tr');
  ['Instance ID', 'Model ID', 'Status', 'Strategy', 'Nodes', 'Created', 'Actions'].forEach((label) => {
    headRow.appendChild(wireCell('th', label));
  });
  head.appendChild(headRow);
  table.appendChild(head);
  const body = document.createElement('tbody');
  list.forEach((item) => {
    const tr = document.createElement('tr');
    const placement = item.placement || {};
    const cells = [
      item.instance_id,
      item.model_id,
      item.status,
      placement.strategy,
      Array.isArray(placement.node_ids) ? placement.node_ids.join(', ') : '',
      item.created_at,
    ];
    cells.forEach((value) => {
      tr.appendChild(wireCell('td', value === null || value === undefined ? '' : String(value)));
    });
    const actions = document.createElement('td');
    const view = document.createElement('button');
    view.type = 'button';
    view.textContent = 'View';
    view.setAttribute('data-instance-view', item.instance_id || '');
    actions.appendChild(view);
    const del = document.createElement('button');
    del.type = 'button';
    del.textContent = 'Delete';
    del.setAttribute('data-instance-delete', item.instance_id || '');
    actions.appendChild(del);
    tr.appendChild(actions);
    body.appendChild(tr);
  });
  table.appendChild(body);
  el.appendChild(table);
}
async function instancesLoad() {
  try {
    const response = await fetch('/api/v1/instance', { credentials: 'same-origin', headers: wireHeaders() });
    const text = await response.text();
    if (!response.ok) throw new Error('HTTP ' + response.status + ': ' + text);
    instancesRender(JSON.parse(text));
  } catch (error) {
    const el = document.getElementById('data');
    if (el) {
      el.innerHTML = '';
      const pre = document.createElement('pre'); pre.tabIndex = 0;
      pre.textContent = 'fetch error: ' + error;
      el.appendChild(pre);
    }
  }
}
async function instancesView(id) {
  const details = document.getElementById('instance-details');
  try {
    const response = await fetch('/api/v1/instance/' + encodeURIComponent(id), { credentials: 'same-origin', headers: wireHeaders() });
    const text = await response.text();
    if (!response.ok) throw new Error('HTTP ' + response.status + ': ' + text);
    let parsed;
    try { parsed = JSON.parse(text); } catch (_) { parsed = text; }
    if (details) {
      wireRenderTable(details, parsed);
      details.setAttribute('data-instance-id', id);
    }
  } catch (error) {
    if (details) details.textContent = 'view error: ' + error;
  }
}
async function instancesDelete(id) {
  if (!window.confirm(poolaiPageText('Delete instance ' + id + '?'))) return;
  const token = localStorage.getItem('poolai_token') || '';
  try {
    const response = await fetch('/api/topcoat/instances/delete', {
      method: 'POST',
      headers: { 'content-type': 'application/json', 'authorization': token ? 'Bearer ' + token : '' },
      body: JSON.stringify([id]),
    });
    const text = await response.text();
    instancesSetStatus(response.ok ? 'Instance deleted: ' + id : 'Delete failed (' + response.status + '): ' + text);
    if (response.ok) instancesLoad();
  } catch (error) {
    instancesSetStatus('Delete failed: ' + error);
  }
}
document.getElementById('data').addEventListener('click', (event) => {
  const target = event.target;
  if (!target || typeof target.getAttribute !== 'function') return;
  const viewId = target.getAttribute('data-instance-view');
  const deleteId = target.getAttribute('data-instance-delete');
  if (viewId) instancesView(viewId);
  if (deleteId) instancesDelete(deleteId);
});
document.getElementById('instance-create-form').addEventListener('submit', async (event) => {
  event.preventDefault();
  const status = document.getElementById('instance-create-status');
  const modelId = document.getElementById('instance-model-id').value.trim();
  const placementText = document.getElementById('instance-placement').value;
  if (!modelId) {
    status.textContent = 'Model ID required.';
    return;
  }
  let placement;
  try {
    placement = JSON.parse(placementText);
  } catch (error) {
    status.textContent = 'Invalid placement JSON: ' + error;
    return;
  }
  const instance = Object.assign({}, placement || {}, { model_id: modelId });
  const token = localStorage.getItem('poolai_token') || '';
  try {
    const response = await fetch('/api/topcoat/instances/create', {
      method: 'POST',
      headers: { 'content-type': 'application/json', 'authorization': token ? 'Bearer ' + token : '' },
      body: JSON.stringify([JSON.stringify({ instance: instance })]),
    });
    const text = await response.text();
    status.textContent = response.ok ? 'Instance created: ' + text : 'Create failed (' + response.status + '): ' + text;
    if (response.ok) instancesLoad();
  } catch (error) {
    status.textContent = 'Create failed: ' + error;
  }
});
document.getElementById('instance-preview-form').addEventListener('submit', async (event) => {
  event.preventDefault();
  const el = document.getElementById('placement-previews');
  const modelId = document.getElementById('preview-model-id').value.trim();
  if (!modelId) {
    el.textContent = 'Model ID required.';
    return;
  }
  try {
    const response = await fetch('/api/v1/instance/previews?model_id=' + encodeURIComponent(modelId), { credentials: 'same-origin', headers: wireHeaders() });
    const text = await response.text();
    if (!response.ok) throw new Error('HTTP ' + response.status + ': ' + text);
    const data = JSON.parse(text);
    const previews = (data && data.previews) || [];
    if (!previews.length) {
      el.textContent = 'No placement options available';
      return;
    }
    wireRenderTable(el, previews);
  } catch (error) {
    el.textContent = 'preview error: ' + error;
  }
});
document.getElementById('instance-placement').value = '{"strategy": "Single", "node_ids": ["local"]}';
instancesLoad();
setInterval(instancesLoad, 15000);
"#,
    );
    script
}

/// Admin model instances (TC-9b D2 reference): the legacy instance table
/// with row actions, create form, placement preview and details pane.
#[page("/admin/instances")]
async fn admin_instances(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head><title>("Model Instances")</title>(chrome_head())</head>
            <body>
                (chrome_bar())
                <h1>("Model Instances")</h1>
                <p>("Manage AI model instances, placement, and lifecycle.")</p>
                <section>
                    <h2>("Instances")</h2>
                    <div id="data"></div>
                    <p id="instances-status" role="status"></p>
                </section>
                <section>
                    <h2>("Instance details")</h2>
                    <div id="instance-details"></div>
                </section>
                <section>
                    <h2>("Create instance")</h2>
                    <form id="instance-create-form">
                        <label for="instance-model-id">("Model ID")</label>
                        <input id="instance-model-id" type="text" required="required" autocomplete="off">
                        <label for="instance-placement">("Placement (JSON)")</label>
                        <textarea id="instance-placement" rows="5" required="required"></textarea>
                        <button type="submit">("Create")</button>
                        <p id="instance-create-status" role="status"></p>
                    </form>
                </section>
                <section>
                    <h2>("Placement preview")</h2>
                    <form id="instance-preview-form">
                        <label for="preview-model-id">("Model ID")</label>
                        <input id="preview-model-id" type="text" autocomplete="off">
                        <button type="submit">("Preview placement")</button>
                    </form>
                    <div id="placement-previews"></div>
                </section>
                <script>(RawScript(admin_instances_script()))</script>
            </body>
        </html>
    })
}

/// Polling glue for the admin dashboard (TC-9b): every card loads its JSON
/// wire with the same Bearer token the legacy `fetchJson` sent, then refreshes.
fn admin_dashboard_script() -> String {
    r#"
function dashLoad(id, url) {
  const el = document.getElementById(id);
  if (!el) return;
  const token = localStorage.getItem('poolai_token') || '';
  fetch(url, {
    credentials: 'same-origin',
    headers: token ? { authorization: 'Bearer ' + token } : {},
  })
    .then(async (response) => {
      const text = await response.text();
      let body = text;
      try { body = JSON.stringify(JSON.parse(text), null, 2); } catch (_) {}
      const pre = document.createElement('pre'); pre.tabIndex = 0;
      pre.textContent = response.ok ? body : 'HTTP ' + response.status + ': ' + body;
      el.innerHTML = '';
      el.appendChild(pre);
    })
    .catch((error) => { el.textContent = 'fetch error: ' + error; });
}
function dashMetricsUrl() {
  const end = new Date().toISOString();
  const start = new Date(Date.now() - 60 * 60 * 1000).toISOString();
  return '/api/enterprise/monitoring/metrics?start_time=' + encodeURIComponent(start) +
    '&end_time=' + encodeURIComponent(end) + '&limit=60';
}
function dashRefreshAll() {
  dashLoad('data', '/api/v1/admin/overview');
  dashLoad('quick-stats', '/api/v1/admin/overview');
  dashLoad('active-alerts', '/api/enterprise/monitoring/alerts?acknowledged=false&limit=5');
  dashLoad('recent-activity', '/api/enterprise/audit/events?limit=10');
  dashLoad('metrics-chart', dashMetricsUrl());
  dashLoad('ratio96-store-badge', '/api/v1/ops/ratio96');
  dashLoad('gpu-limits-store-badge', '/api/v1/gpu-limits');
  dashLoad('gpu-limits-migration-badge', '/api/v1/debug/ui-migration');
}
dashRefreshAll();
setInterval(dashRefreshAll, 30000);
"#
    .to_string()
}

/// Admin dashboard (TC-9b): the legacy `/ui/admin` landing page's read-only
/// wires - overview, quick stats, alerts, recent activity, metrics, and the
/// ratio96 / GPU-limits store badges.
#[page("/admin")]
async fn admin_dashboard(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head><title>("Admin Dashboard")</title>(chrome_head())</head>
            <body>
                (chrome_bar())
                <h1>("Admin Dashboard")</h1>
                <div>
                    <h2>("System Overview")</h2>
                    <div id="data"></div>
                </div>
                <div>
                    <h2>("Quick Stats")</h2>
                    <div id="quick-stats"></div>
                </div>
                <div>
                    <h2>("Active Alerts")</h2>
                    <div id="active-alerts"></div>
                </div>
                <div>
                    <h2>("Recent Activity")</h2>
                    <div id="recent-activity"></div>
                </div>
                <div>
                    <h2>("Metrics Overview (Last Hour)")</h2>
                    <div id="metrics-chart"></div>
                </div>
                <div>
                    <h2>("Rust Ratio (Phase F)")</h2>
                    <div id="ratio96-store-badge"></div>
                </div>
                <div>
                    <h2>("GPU Limits (Phase H)")</h2>
                    <div id="gpu-limits-store-badge"></div>
                </div>
                <div>
                    <h2>("GPU Limits Migration (Phase H)")</h2>
                    <div id="gpu-limits-migration-badge"></div>
                </div>
                <script>(RawScript(admin_dashboard_script()))</script>
            </body>
        </html>
    })
}

/// Query glue for the audit logs page (TC-9b): the event list honours the
/// same level/date filters as the legacy viewer, and the store badge reads
/// the audit persistence wire. Both use the legacy Bearer token.
fn admin_audit_script() -> String {
    r#"
function auditLoad(id, url) {
  const el = document.getElementById(id);
  if (!el) return;
  const token = localStorage.getItem('poolai_token') || '';
  fetch(url, {
    credentials: 'same-origin',
    headers: token ? { authorization: 'Bearer ' + token } : {},
  })
    .then(async (response) => {
      const text = await response.text();
      let body = text;
      try { body = JSON.stringify(JSON.parse(text), null, 2); } catch (_) {}
      const pre = document.createElement('pre'); pre.tabIndex = 0;
      pre.textContent = response.ok ? body : 'HTTP ' + response.status + ': ' + body;
      el.innerHTML = '';
      el.appendChild(pre);
    })
    .catch((error) => { el.textContent = 'fetch error: ' + error; });
}
function auditQuery() {
  const params = new URLSearchParams();
  const level = document.getElementById('audit-level').value;
  const startDate = document.getElementById('audit-start-date').value;
  const endDate = document.getElementById('audit-end-date').value;
  if (level) params.append('min_level', level);
  if (startDate) params.append('start_time', startDate + 'T00:00:00Z');
  if (endDate) params.append('end_time', endDate + 'T23:59:59Z');
  params.append('limit', '100');
  auditLoad('data', '/api/enterprise/audit/events?' + params.toString());
}
document.getElementById('audit-query').addEventListener('click', auditQuery);
document.getElementById('audit-refresh').addEventListener('click', () => {
  auditLoad('audit-store-badge', '/api/enterprise/audit/store');
  auditQuery();
});
auditLoad('audit-store-badge', '/api/enterprise/audit/store');
auditQuery();
"#
    .to_string()
}

/// Audit logs viewer (TC-9b): event list with level/date filters and the
/// audit-store badge from the legacy `/ui/admin/audit` page.
#[page("/admin/audit")]
async fn admin_audit(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head><title>("Audit Logs")</title>(chrome_head())</head>
            <body>
                (chrome_bar())
                <h1>("Audit Logs")</h1>
                <h2>("Audit Events")</h2>
                <div id="audit-store-badge"></div>
                <div>
                    <label for="audit-level">("Level")</label>
                    <select id="audit-level">
                        <option value="">("All Levels")</option>
                        <option value="Info">("Info")</option>
                        <option value="Warning">("Warning")</option>
                        <option value="Error">("Error")</option>
                        <option value="Critical">("Critical")</option>
                    </select>
                    <label for="audit-start-date">("Start date")</label>
                    <input type="date" id="audit-start-date">
                    <label for="audit-end-date">("End date")</label>
                    <input type="date" id="audit-end-date">
                    <button type="button" id="audit-query">("Query")</button>
                    <button type="button" id="audit-refresh">("Refresh")</button>
                </div>
                <div id="data"></div>
                <script>(RawScript(admin_audit_script()))</script>
            </body>
        </html>
    })
}

/// List/CRUD glue for the tenant management page (TC-9b): the list and store
/// badge are read-only wires, create/edit/delete go through the guarded
/// procedures, and the usage/quota probes hit the same unauthenticated axum
/// endpoints the legacy page used.
#[cfg(feature = "enterprise")]
fn admin_tenants_script() -> String {
    r#"
function tenantToken() { return localStorage.getItem('poolai_token') || ''; }
function tenantHeaders(extra) {
  const headers = extra || {};
  const token = tenantToken();
  if (token) headers.authorization = 'Bearer ' + token;
  return headers;
}
function tenantShow(id, text) {
  const el = document.getElementById(id);
  if (el) el.textContent = text;
}
async function tenantFetch(id, url, options) {
  const opts = options || { credentials: 'same-origin', headers: tenantHeaders() };
  try {
    const response = await fetch(url, opts);
    const text = await response.text();
    if (id) tenantShow(id, response.ok ? text : 'HTTP ' + response.status + ': ' + text);
    return { ok: response.ok, text };
  } catch (error) {
    if (id) tenantShow(id, 'fetch error: ' + error);
    return { ok: false, text: String(error) };
  }
}
async function loadTenantStore() {
  await tenantFetch('tenant-store-badge', '/api/enterprise/tenants/store');
}
function tenantNumber(prefix, field) {
  const raw = document.getElementById(prefix + field).value;
  if (raw === '') return null;
  const parsed = parseInt(raw, 10);
  return Number.isNaN(parsed) ? null : parsed;
}
function tenantConfigFrom(prefix) {
  const config = {};
  [['max-workers', 'max_workers'],
   ['max-memory', 'max_memory_mb'],
   ['max-cpu', 'max_cpu_cores'],
   ['max-storage', 'max_storage_mb'],
   ['max-vm', 'max_vm_instances']].forEach(([field, key]) => {
    const value = tenantNumber(prefix, field);
    if (value !== null) config[key] = value;
  });
  config.active = document.getElementById(prefix + 'active').checked;
  return config;
}
function tenantCell(row, value) {
  const cell = document.createElement('td');
  cell.textContent = value == null ? '' : String(value);
  row.appendChild(cell);
}
function renderTenants(tenants) {
  const container = document.getElementById('data');
  if (!container) return;
  container.innerHTML = '';
  if (!tenants.length) { container.textContent = 'No tenants found'; return; }
  const table = document.createElement('table');
  const head = document.createElement('thead');
  const headRow = document.createElement('tr');
  ['Name', 'ID', 'Status', 'Resources', 'Actions'].forEach((label) => {
    const th = document.createElement('th');
    // FM-019 parity: scope=col gives the columnheader role (CI #1816).
    th.setAttribute('scope', 'col');
    th.textContent = label;
    headRow.appendChild(th);
  });
  head.appendChild(headRow);
  table.appendChild(head);
  tenants.forEach((tenant) => {
    const config = tenant.config || {};
    const usage = tenant.usage || {};
    const row = document.createElement('tr');
    tenantCell(row, tenant.name);
    tenantCell(row, tenant.id);
    tenantCell(row, config.active ? 'Active' : 'Inactive');
    tenantCell(row, 'Workers: ' + (usage.workers || 0) + '/' + (config.max_workers || '∞') +
      ', Memory: ' + (usage.memory_mb || 0) + 'MB/' + (config.max_memory_mb || '∞') + 'MB');
    const actions = document.createElement('td');
    [['edit', 'Edit'], ['usage', 'Usage'], ['quota', 'Quota'], ['delete', 'Delete']].forEach(([action, label]) => {
      const button = document.createElement('button');
      button.type = 'button';
      button.textContent = label;
      button.dataset.action = action;
      button.dataset.id = tenant.id;
      actions.appendChild(button);
    });
    row.appendChild(actions);
    table.appendChild(row);
  });
  container.appendChild(table);
}
async function loadTenants() {
  const container = document.getElementById('data');
  if (!container) return;
  try {
    const response = await fetch('/api/enterprise/tenants', { credentials: 'same-origin', headers: tenantHeaders() });
    const text = await response.text();
    if (!response.ok) { container.textContent = 'HTTP ' + response.status + ': ' + text; return; }
    const tenants = JSON.parse(text);
    renderTenants(Array.isArray(tenants) ? tenants : []);
  } catch (error) {
    container.textContent = 'fetch error: ' + error;
  }
}
async function loadTenant(id) {
  const result = await tenantFetch('tenant-edit-status', '/api/enterprise/tenants/' + encodeURIComponent(id));
  if (!result.ok) return;
  try {
    const tenant = JSON.parse(result.text);
    const config = tenant.config || {};
    document.getElementById('tenant-edit-id').value = tenant.id || '';
    ['max-workers', 'max-memory', 'max-cpu', 'max-storage', 'max-vm'].forEach((field) => {
      const key = { 'max-workers': 'max_workers', 'max-memory': 'max_memory_mb', 'max-cpu': 'max_cpu_cores', 'max-storage': 'max_storage_mb', 'max-vm': 'max_vm_instances' }[field];
      document.getElementById('tenant-edit-' + field).value = config[key] == null ? '' : config[key];
    });
    document.getElementById('tenant-edit-active').checked = !!config.active;
  } catch (error) {
    tenantShow('tenant-edit-status', 'tenant JSON: ' + error);
  }
}
async function probeTenantUsage(id) {
  await tenantFetch('tenant-probe-status', '/api/enterprise/tenants/' + encodeURIComponent(id) + '/usage');
}
async function probeTenantQuota(id) {
  await tenantFetch('tenant-probe-status', '/api/enterprise/tenants/' + encodeURIComponent(id) + '/quota', {
    method: 'POST',
    headers: tenantHeaders({ 'content-type': 'application/json' }),
    body: JSON.stringify({ workers: 1, memory_mb: 1, cpu_cores: 1 }),
  });
}
async function tenantProcedure(url, args, statusId) {
  const response = await fetch(url, {
    method: 'POST',
    headers: tenantHeaders({ 'content-type': 'application/json' }),
    body: JSON.stringify(args),
  });
  const text = await response.text();
  tenantShow(statusId, response.ok ? 'ok: ' + text : 'HTTP ' + response.status + ': ' + text);
  if (response.ok) loadTenants();
}
document.getElementById('data').addEventListener('click', (event) => {
  const button = event.target.closest('button[data-action]');
  if (!button) return;
  const id = button.dataset.id;
  const action = button.dataset.action;
  if (action === 'edit') loadTenant(id);
  else if (action === 'usage') probeTenantUsage(id);
  else if (action === 'quota') probeTenantQuota(id);
  else if (action === 'delete' && confirm(poolaiPageText('Delete tenant ' + id + '? This cannot be undone.'))) {
    tenantProcedure('/api/topcoat/tenants/delete', [id], 'tenant-probe-status');
  }
});
document.getElementById('tenant-create-form').addEventListener('submit', (event) => {
  event.preventDefault();
  const payload = {
    name: document.getElementById('tenant-create-name').value.trim(),
    config: tenantConfigFrom('tenant-create-'),
  };
  tenantProcedure('/api/topcoat/tenants/create', [JSON.stringify(payload)], 'tenant-create-status');
});
document.getElementById('tenant-edit-load').addEventListener('click', () => {
  const id = document.getElementById('tenant-edit-id').value.trim();
  if (id) loadTenant(id);
});
document.getElementById('tenant-edit-form').addEventListener('submit', (event) => {
  event.preventDefault();
  const id = document.getElementById('tenant-edit-id').value.trim();
  const payload = { config: tenantConfigFrom('tenant-edit-') };
  tenantProcedure('/api/topcoat/tenants/update', [id, JSON.stringify(payload)], 'tenant-edit-status');
});
loadTenantStore();
loadTenants();
setInterval(loadTenants, 30000);
"#
    .to_string()
}

/// Tenant management (TC-9b): the legacy `/ui/admin/tenants` page's list,
/// store badge, create/edit/delete forms and usage/quota probes.
///
/// Only compiled with the `enterprise` feature, like the legacy route.
#[cfg(feature = "enterprise")]
#[page("/admin/tenants")]
async fn admin_tenants(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head><title>("Tenant Management")</title>(chrome_head())</head>
            <body>
                (chrome_bar())
                <h1>("Tenant Management")</h1>
                <h2>("Tenants")</h2>
                <div id="tenant-store-badge"></div>
                <div id="data"></div>
                <h2>("Create tenant")</h2>
                <form id="tenant-create-form">
                    <input id="tenant-create-name" placeholder="tenant name" aria-label="tenant name" required="required">
                    <input id="tenant-create-max-workers" type="number" min="0" placeholder="max workers" aria-label="max workers">
                    <input id="tenant-create-max-memory" type="number" min="0" placeholder="max memory (MB)" aria-label="max memory (MB)">
                    <input id="tenant-create-max-cpu" type="number" min="0" placeholder="max CPU cores" aria-label="max CPU cores">
                    <input id="tenant-create-max-storage" type="number" min="0" placeholder="max storage (MB)" aria-label="max storage (MB)">
                    <input id="tenant-create-max-vm" type="number" min="0" placeholder="max VM instances" aria-label="max VM instances">
                    <label><input id="tenant-create-active" type="checkbox">("Active")</label>
                    <button type="submit">("Create")</button>
                    <p id="tenant-create-status" role="status"></p>
                </form>
                <h2>("Edit tenant")</h2>
                <form id="tenant-edit-form">
                    <input id="tenant-edit-id" placeholder="tenant id (UUID)" aria-label="tenant id (UUID)" required="required">
                    <button type="button" id="tenant-edit-load">("Load")</button>
                    <input id="tenant-edit-max-workers" type="number" min="0" placeholder="max workers" aria-label="max workers">
                    <input id="tenant-edit-max-memory" type="number" min="0" placeholder="max memory (MB)" aria-label="max memory (MB)">
                    <input id="tenant-edit-max-cpu" type="number" min="0" placeholder="max CPU cores" aria-label="max CPU cores">
                    <input id="tenant-edit-max-storage" type="number" min="0" placeholder="max storage (MB)" aria-label="max storage (MB)">
                    <input id="tenant-edit-max-vm" type="number" min="0" placeholder="max VM instances" aria-label="max VM instances">
                    <label><input id="tenant-edit-active" type="checkbox">("Active")</label>
                    <button type="submit">("Update")</button>
                    <p id="tenant-edit-status" role="status"></p>
                </form>
                <p id="tenant-probe-status" role="status"></p>
                <script>(RawScript(admin_tenants_script()))</script>
            </body>
        </html>
    })
}

/// Polling glue for the AI/ML page (TC-9b): only when the `ml` feature is
/// compiled in; otherwise the page states the API is not mounted and calls
/// nothing, exactly like the legacy page.
#[cfg(feature = "enterprise")]
fn ai_ml_script() -> String {
    if !cfg!(feature = "ml") {
        return String::new();
    }
    r#"
const aiMlSections = [
  ['Status', '/api/enterprise/ai-ml/status'],
  ['Optimization', '/api/enterprise/ai-ml/optimization'],
  ['AutoML', '/api/enterprise/ai-ml/automl'],
  ['Federated', '/api/enterprise/ai-ml/federated'],
  ['Pipelines', '/api/enterprise/ai-ml/pipeline'],
];
function aiMlRender() {
  const root = document.getElementById('data');
  if (!root) return;
  root.innerHTML = '';
  aiMlSections.forEach(([title, url]) => {
    const heading = document.createElement('h2');
    heading.textContent = title;
    const block = document.createElement('div');
    block.dataset.url = url;
    root.appendChild(heading);
    root.appendChild(block);
  });
  aiMlLoad();
}
async function aiMlLoad() {
  const token = localStorage.getItem('poolai_token') || '';
  const headers = token ? { authorization: 'Bearer ' + token } : {};
  document.querySelectorAll('#data div[data-url]').forEach(async (block) => {
    try {
      const response = await fetch(block.dataset.url, { credentials: 'same-origin', headers });
      const text = await response.text();
      block.textContent = response.ok ? text : 'HTTP ' + response.status + ': ' + text;
    } catch (error) {
      block.textContent = 'fetch error: ' + error;
    }
  });
}
aiMlRender();
setInterval(aiMlLoad, 15000);
"#
    .to_string()
}

/// AI/ML management (TC-9b): honest about the feature state, like the legacy
/// page - the API is mounted only with `enterprise` + `ml`.
#[cfg(feature = "enterprise")]
#[page("/admin/ai-ml")]
async fn admin_ai_ml(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    let hint = if cfg!(feature = "ml") {
        "Live from /api/enterprise/ai-ml (enterprise + ml build)."
    } else {
        "This build does not include the ml feature, so the AI/ML API is not mounted. Nothing is shown as live."
    };
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head><title>("AI / ML")</title>(chrome_head())</head>
            <body>
                (chrome_bar())
                <h1>("AI / ML")</h1>
                <p>(hint)</p>
                <div id="data"></div>
                <script>(RawScript(ai_ml_script()))</script>
            </body>
        </html>
    })
}

/// Telegram seats snapshot (TC-9b): the legacy read-only coordinator wire.
#[cfg(feature = "enterprise")]
#[page("/admin/telegram-seats")]
async fn admin_telegram_seats(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head><title>("Telegram seats")</title>(chrome_head())</head>
            <body>
                (chrome_bar())
                <h1>("Telegram seats")</h1>
                <p>("Read-only coordinator seat snapshot (Galaxy §3.1, PH-S505).")</p>
                <div id="data"></div>
                <script>(RawScript(wires_script(&[("data", "/api/v1/grid/telegram-seats")], 10000)))</script>
            </body>
        </html>
    })
}

/// Shared read-only wire renderer (TC-9b D1): Bearer headers, JSON fetch and
/// a safe table renderer. Arrays of objects render as a `<table>` (columns =
/// keys, cells via `textContent`), plain objects render as key/value rows,
/// everything else falls back to `<pre>`. No stylesheet dependencies and no
/// `innerHTML` from wire data.
fn wire_renderer_script() -> &'static str {
    r#"
function wireHeaders(extra) {
  const headers = extra || {};
  const token = localStorage.getItem('poolai_token') || '';
  if (token) headers.authorization = 'Bearer ' + token;
  return headers;
}
function wireCell(tag, text) {
  const el = document.createElement(tag);
  // FM-019 parity (CI #1816): a th without scope has no header role
  // (Playwright/ARIA map it to cell), so getByRole('columnheader')
  // never resolves; legacy adminEnhanceTablesA11y stamped scope=col
  // on every th and the Topcoat renderers dropped it.
  if (tag === 'th') el.setAttribute('scope', 'col');
  el.textContent = text;
  return el;
}
function wireRowHeaderCell(text) {
  const el = wireCell('th', text);
  el.setAttribute('scope', 'row');
  return el;
}
function wireValueText(value) {
  if (value === null || value === undefined) return '';
  if (typeof value === 'object') return JSON.stringify(value);
  return String(value);
}
function wireRenderTable(el, data) {
  el.innerHTML = '';
  if (Array.isArray(data)) {
    const rows = data.filter((item) => item && typeof item === 'object' && !Array.isArray(item));
    if (!rows.length) {
      if (!data.length) {
        el.appendChild(wireCell('p', 'no rows'));
        return;
      }
      const pre = document.createElement('pre'); pre.tabIndex = 0;
      pre.textContent = JSON.stringify(data, null, 2);
      el.appendChild(pre);
      return;
    }
    const columns = [];
    rows.forEach((row) => {
      Object.keys(row).forEach((key) => {
        if (columns.indexOf(key) < 0) columns.push(key);
      });
    });
    const table = document.createElement('table');
    const head = document.createElement('thead');
    const headRow = document.createElement('tr');
    columns.forEach((key) => headRow.appendChild(wireCell('th', key)));
    head.appendChild(headRow);
    table.appendChild(head);
    const body = document.createElement('tbody');
    rows.forEach((row) => {
      const tr = document.createElement('tr');
      columns.forEach((key) => tr.appendChild(wireCell('td', wireValueText(row[key]))));
      body.appendChild(tr);
    });
    table.appendChild(body);
    el.appendChild(table);
    return;
  }
  if (data && typeof data === 'object') {
    const table = document.createElement('table');
    const body = document.createElement('tbody');
    Object.keys(data).forEach((key) => {
      const tr = document.createElement('tr');
      tr.appendChild(wireRowHeaderCell(key));
      tr.appendChild(wireCell('td', wireValueText(data[key])));
      body.appendChild(tr);
    });
    table.appendChild(body);
    el.appendChild(table);
    return;
  }
  const pre = document.createElement('pre'); pre.tabIndex = 0;
  pre.textContent = JSON.stringify(data, null, 2);
  el.appendChild(pre);
}
async function wireLoadInto(id, url) {
  const el = document.getElementById(id);
  if (!el) return;
  try {
    const response = await fetch(url, { credentials: 'same-origin', headers: wireHeaders() });
    const text = await response.text();
    if (!response.ok) {
      const pre = document.createElement('pre'); pre.tabIndex = 0;
      pre.textContent = 'HTTP ' + response.status + ': ' + text;
      el.innerHTML = '';
      el.appendChild(pre);
      return;
    }
    let parsed;
    try {
      parsed = JSON.parse(text);
    } catch (_) {
      const pre = document.createElement('pre'); pre.tabIndex = 0;
      pre.textContent = text;
      el.innerHTML = '';
      el.appendChild(pre);
      return;
    }
    wireRenderTable(el, parsed);
  } catch (error) {
    el.textContent = 'fetch error: ' + error;
  }
}
"#
}

/// Read-only wire glue (TC-9b): every `(div id, url)` target is polled on an
/// interval with the legacy Bearer token.
#[cfg(feature = "enterprise")]
fn wires_script(targets: &[(&str, &str)], interval_ms: u32) -> String {
    let mut calls = String::new();
    for (id, url) in targets {
        calls.push_str(&format!("  wireLoadInto('{id}', '{url}');\n"));
    }
    let mut script = wire_renderer_script().to_string();
    script.push_str(
        r#"
function wireRefresh() {
__CALLS__
}
wireRefresh();
setInterval(wireRefresh, __INTERVAL_MS__);
"#,
    );
    script
        .replace("__CALLS__", &calls)
        .replace("__INTERVAL_MS__", &interval_ms.to_string())
}

/// Seed inventory snapshot (TC-9b): the legacy read-only coordinator stub.
#[cfg(feature = "enterprise")]
#[page("/admin/seed-inventory")]
async fn admin_seed_inventory(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head><title>("Seed inventory")</title>(chrome_head())</head>
            <body>
                (chrome_bar())
                <h1>("Seed inventory")</h1>
                <p>("Read-only coordinator seed inventory stub (Galaxy §5.5, PH-S195).")</p>
                <div id="data"></div>
                <script>(RawScript(wires_script(&[("data", "/api/v1/grid/seed-inventory")], 15000)))</script>
            </body>
        </html>
    })
}

/// List + acknowledge glue for the security advisories page (TC-9b).
#[cfg(feature = "enterprise")]
fn admin_security_advisories_script() -> String {
    let mut script = wire_renderer_script().to_string();
    script.push_str(
        r#"
function advLoad() {
  wireLoadInto('data', '/api/v1/admin/security-advisories');
}
document.getElementById('advisory-ack-form').addEventListener('submit', async (event) => {
  event.preventDefault();
  const status = document.getElementById('advisory-ack-status');
  const id = document.getElementById('advisory-ack-id').value.trim();
  try {
    const response = await fetch('/api/topcoat/advisories/acknowledge', {
      method: 'POST',
      headers: wireHeaders({ 'content-type': 'application/json' }),
      body: JSON.stringify([id]),
    });
    const text = await response.text();
    status.textContent = response.ok ? 'ok: ' + text : 'HTTP ' + response.status + ': ' + text;
    if (response.ok) advLoad();
  } catch (error) {
    status.textContent = 'fetch error: ' + error;
  }
});
advLoad();
setInterval(advLoad, 15000);
"#,
    );
    script
}

/// Shell + read wires for the legacy security management page (TC-9b D6a)
/// plus the OAuth2 write forms (TC-9b D6b): SSO/policy store badges and four
/// tabs (OAuth2, SAML, policies, secret rotation). SAML/policy writes and
/// secret rotate arrive in D6c..D6e.
#[cfg(feature = "enterprise")]
fn admin_security_script() -> String {
    let mut script = wire_renderer_script().to_string();
    script.push_str(
        r#"
function securityRenderTable(rows, columns, emptyText, actions) {
  const el = document.getElementById('security-content');
  if (!el) return;
  el.innerHTML = '';
  const list = Array.isArray(rows) ? rows : [];
  if (!list.length) {
    el.appendChild(wireCell('p', emptyText));
    return;
  }
  const table = document.createElement('table');
  const head = document.createElement('thead');
  const headRow = document.createElement('tr');
  columns.forEach((col) => headRow.appendChild(wireCell('th', col.label)));
  if (actions) headRow.appendChild(wireCell('th', 'Actions'));
  head.appendChild(headRow);
  table.appendChild(head);
  const body = document.createElement('tbody');
  list.forEach((item) => {
    const tr = document.createElement('tr');
    columns.forEach((col) => {
      const value = col.value(item);
      tr.appendChild(wireCell('td', value === null || value === undefined ? '' : String(value)));
    });
    if (actions) {
      const td = document.createElement('td');
      actions(item).forEach((spec) => {
        const button = wireCell('button', spec.label);
        button.type = 'button';
        button.dataset.securityAction = spec.action;
        button.dataset.name = item.name || '';
        button.dataset.kind = item.kind || '';
        td.appendChild(button);
      });
      tr.appendChild(td);
    }
    body.appendChild(tr);
  });
  table.appendChild(body);
  el.appendChild(table);
}
function securityToolbar(buttons) {
  const el = document.getElementById('security-content');
  if (!el) return;
  const bar = document.createElement('div');
  buttons.forEach((spec) => {
    const button = wireCell('button', spec.label);
    button.type = 'button';
    button.dataset.securityAction = spec.action;
    bar.appendChild(button);
  });
  el.appendChild(bar);
}
function securityOAuth2(rows) {
  securityRenderTable(rows, [
    { label: 'Name', value: (p) => p.name || 'unknown' },
    { label: 'Client ID', value: (p) => (p.config || {}).client_id || 'N/A' },
    { label: 'Authorization URL', value: (p) => (p.config || {}).authorization_url || 'N/A' },
    { label: 'Status', value: (p) => p.enabled ? 'Enabled' : 'Disabled' },
  ], 'No OAuth2 providers registered', (p) => [
    { label: 'Edit', action: 'oauth2-edit' },
    { label: 'Delete', action: 'oauth2-delete' },
  ]);
  securityToolbar([
    { label: 'Refresh', action: 'oauth2-refresh' },
    { label: 'Register Provider', action: 'oauth2-create' },
  ]);
}
function securitySaml(rows) {
  securityRenderTable(rows, [
    { label: 'Name', value: (p) => p.name || 'unknown' },
    { label: 'Entity ID', value: (p) => (p.config || {}).entity_id || 'N/A' },
    { label: 'SSO URL', value: (p) => (p.config || {}).sso_url || 'N/A' },
    { label: 'Status', value: (p) => p.enabled ? 'Enabled' : 'Disabled' },
  ], 'No SAML providers registered', (p) => [
    { label: 'Edit', action: 'saml-edit' },
    { label: 'Delete', action: 'saml-delete' },
  ]);
  securityToolbar([
    { label: 'Refresh', action: 'saml-refresh' },
    { label: 'Register Provider', action: 'saml-create' },
  ]);
}
function securityPolicies(rows) {
  securityRenderTable(rows, [
    { label: 'Name', value: (p) => p.name || 'unknown' },
    { label: 'Description', value: (p) => p.description || '—' },
    { label: 'MFA Required', value: (p) => p.require_mfa ? 'Yes' : 'No' },
    { label: 'Session Timeout', value: (p) => (p.session_timeout || 0) + 's' },
    { label: 'Max Failed Attempts', value: (p) => p.max_failed_attempts || 0 },
  ], 'No security policies defined', (p) => [
    { label: 'Edit', action: 'policies-edit' },
    { label: 'Delete', action: 'policies-delete' },
  ]);
  securityToolbar([
    { label: 'Refresh', action: 'policies-refresh' },
    { label: 'Create Policy', action: 'policies-create' },
  ]);
}
function securityRotation(rows) {
  securityRenderTable(rows, [
    { label: 'Kind', value: (r) => r.kind || 'unknown' },
    { label: 'Configured', value: (r) => r.configured ? 'Yes' : 'No' },
    { label: 'Last Rotated', value: (r) => r.last_rotated_unix || 'Never' },
    { label: 'Rotation Count', value: (r) => r.rotation_count || 0 },
    { label: 'Grace Active', value: (r) => r.grace_active ? 'Yes' : 'No' },
    { label: 'Hooks', value: (r) => r.hook_count || 0 },
  ], 'No rotatable secrets registered', (r) => [
    { label: 'Rotate', action: 'rotation-rotate' },
  ]);
  securityToolbar([
    { label: 'Refresh', action: 'rotation-refresh' },
  ]);
}
async function securityFetchJson(url) {
  const response = await fetch(url, { credentials: 'same-origin', headers: wireHeaders() });
  const text = await response.text();
  if (!response.ok) throw new Error('HTTP ' + response.status + ': ' + text);
  let parsed;
  try { parsed = JSON.parse(text); } catch (_) { parsed = text; }
  return parsed;
}
async function securityPost(url, args) {
  const response = await fetch(url, {
    method: 'POST',
    headers: wireHeaders({ 'content-type': 'application/json' }),
    body: JSON.stringify(args),
  });
  const text = await response.text();
  if (!response.ok) throw new Error('HTTP ' + response.status + ': ' + text);
  return text;
}
async function securityLoadJson(url, render) {
  try {
    render(await securityFetchJson(url));
  } catch (error) {
    const el = document.getElementById('security-content');
    if (el) {
      el.innerHTML = '';
      const pre = document.createElement('pre'); pre.tabIndex = 0;
      pre.textContent = 'fetch error: ' + error;
      el.appendChild(pre);
    }
  }
}
function securityOAuth2Form() { return document.getElementById('security-oauth2-form'); }
function securityOAuth2Hide() {
  const form = securityOAuth2Form();
  if (form) form.style.display = 'none';
}
function securityOAuth2Show(mode, provider) {
  const form = securityOAuth2Form();
  if (!form) return;
  document.getElementById('oauth2-mode').value = mode;
  const nameEl = document.getElementById('oauth2-name');
  nameEl.value = provider ? (provider.name || '') : '';
  nameEl.readOnly = mode === 'edit';
  const cfg = (provider && provider.config) || {};
  document.getElementById('oauth2-client-id').value = cfg.client_id || '';
  document.getElementById('oauth2-client-secret').value = cfg.client_secret || '';
  document.getElementById('oauth2-auth-url').value = cfg.authorization_url || '';
  document.getElementById('oauth2-token-url').value = cfg.token_url || '';
  document.getElementById('oauth2-redirect-uri').value = cfg.redirect_uri || '';
  document.getElementById('oauth2-scopes').value = (cfg.scopes || []).join(', ');
  document.getElementById('oauth2-enabled').checked = provider ? !!provider.enabled : true;
  document.getElementById('security-oauth2-status').textContent = '';
  form.style.display = 'block';
}
function securityParseMapping(text) {
  const mapping = {};
  (text || '').split('\n').forEach((line) => {
    const parts = line.split(':').map((s) => s.trim());
    if (parts.length === 2 && parts[0]) mapping[parts[0]] = parts[1];
  });
  return mapping;
}
function securityMappingText(mapping) {
  return Object.entries(mapping || {}).map(([k, v]) => k + ': ' + v).join('\n');
}
function securitySamlForm() { return document.getElementById('security-saml-form'); }
function securitySamlHide() {
  const form = securitySamlForm();
  if (form) form.style.display = 'none';
}
function securitySamlShow(mode, provider) {
  const form = securitySamlForm();
  if (!form) return;
  document.getElementById('saml-mode').value = mode;
  const nameEl = document.getElementById('saml-name');
  nameEl.value = provider ? (provider.name || '') : '';
  nameEl.readOnly = mode === 'edit';
  const cfg = (provider && provider.config) || {};
  document.getElementById('saml-entity-id').value = cfg.entity_id || '';
  document.getElementById('saml-sso-url').value = cfg.sso_url || '';
  document.getElementById('saml-slo-url').value = cfg.slo_url || '';
  document.getElementById('saml-certificate').value = cfg.certificate || '';
  document.getElementById('saml-attribute-mapping').value = securityMappingText(cfg.attribute_mapping);
  document.getElementById('saml-enabled').checked = provider ? !!provider.enabled : true;
  document.getElementById('security-saml-status').textContent = '';
  form.style.display = 'block';
}
function securityPolicyForm() { return document.getElementById('security-policy-form'); }
function securityPolicyHide() {
  const form = securityPolicyForm();
  if (form) form.style.display = 'none';
}
function securityPolicyShow(mode, policy) {
  const form = securityPolicyForm();
  if (!form) return;
  document.getElementById('policy-mode').value = mode;
  const nameEl = document.getElementById('policy-name');
  nameEl.value = policy ? (policy.name || '') : '';
  nameEl.readOnly = mode === 'edit';
  const p = policy || {};
  document.getElementById('policy-description').value = p.description || '';
  document.getElementById('policy-ip-ranges').value = (p.allowed_ip_ranges || []).join(', ');
  document.getElementById('policy-require-mfa').checked = !!p.require_mfa;
  document.getElementById('policy-session-timeout').value = p.session_timeout || 3600;
  document.getElementById('policy-max-failed-attempts').value = p.max_failed_attempts || 5;
  document.getElementById('security-policy-status').textContent = '';
  form.style.display = 'block';
}
function securitySetActiveTab(tab) {
  document.querySelectorAll('#admin-security-tabs [data-security-tab]').forEach((button) => {
    const active = button.getAttribute('data-security-tab') === tab;
    button.classList.toggle('active', active);
    button.setAttribute('aria-selected', active ? 'true' : 'false');
  });
  const panel = document.getElementById('security-content');
  if (panel) panel.setAttribute('aria-labelledby', 'security-tab-' + tab);
}
function securityLoadTab(tab) {
  securitySetActiveTab(tab);
  if (tab !== 'oauth2') securityOAuth2Hide();
  if (tab !== 'saml') securitySamlHide();
  if (tab !== 'policies') securityPolicyHide();
  if (tab === 'saml') {
    securityLoadJson('/api/enterprise/security/saml/providers', securitySaml);
  } else if (tab === 'policies') {
    securityLoadJson('/api/enterprise/security/policies', securityPolicies);
  } else if (tab === 'rotation') {
    securityLoadJson('/api/v1/admin/secrets/rotation', securityRotation);
  } else {
    securityLoadJson('/api/enterprise/security/oauth2/providers', securityOAuth2);
  }
}
document.getElementById('admin-security-tabs').addEventListener('click', (event) => {
  const button = event.target.closest('button[data-security-tab]');
  if (!button) return;
  securityLoadTab(button.getAttribute('data-security-tab'));
});
document.getElementById('security-content').addEventListener('click', async (event) => {
  const button = event.target.closest('button[data-security-action]');
  if (!button) return;
  const action = button.dataset.securityAction;
  const name = button.dataset.name || '';
  const pageStatus = document.getElementById('security-status');
  if (action === 'oauth2-refresh') {
    securityLoadJson('/api/enterprise/security/oauth2/providers', securityOAuth2);
  } else if (action === 'oauth2-create') {
    securityOAuth2Show('create', null);
  } else if (action === 'oauth2-edit') {
    try {
      const provider = await securityFetchJson('/api/enterprise/security/oauth2/providers/' + encodeURIComponent(name));
      securityOAuth2Show('edit', provider);
    } catch (error) {
      if (pageStatus) pageStatus.textContent = 'load failed: ' + error;
    }
  } else if (action === 'oauth2-delete') {
    if (!confirm(poolaiPageText('Delete OAuth2 provider "' + name + '"? This action cannot be undone.'))) return;
    try {
      await securityPost('/api/topcoat/security/oauth2/delete', [name]);
      if (pageStatus) pageStatus.textContent = 'OAuth2 provider deleted: ' + name;
      securityOAuth2Hide();
      securityLoadJson('/api/enterprise/security/oauth2/providers', securityOAuth2);
    } catch (error) {
      if (pageStatus) pageStatus.textContent = 'delete failed: ' + error;
    }
  } else if (action === 'saml-refresh') {
    securityLoadJson('/api/enterprise/security/saml/providers', securitySaml);
  } else if (action === 'saml-create') {
    securitySamlShow('create', null);
  } else if (action === 'saml-edit') {
    try {
      const provider = await securityFetchJson('/api/enterprise/security/saml/providers/' + encodeURIComponent(name));
      securitySamlShow('edit', provider);
    } catch (error) {
      if (pageStatus) pageStatus.textContent = 'load failed: ' + error;
    }
  } else if (action === 'saml-delete') {
    if (!confirm(poolaiPageText('Delete SAML provider "' + name + '"? This action cannot be undone.'))) return;
    try {
      await securityPost('/api/topcoat/security/saml/delete', [name]);
      if (pageStatus) pageStatus.textContent = 'SAML provider deleted: ' + name;
      securitySamlHide();
      securityLoadJson('/api/enterprise/security/saml/providers', securitySaml);
    } catch (error) {
      if (pageStatus) pageStatus.textContent = 'delete failed: ' + error;
    }
  } else if (action === 'policies-refresh') {
    securityLoadJson('/api/enterprise/security/policies', securityPolicies);
  } else if (action === 'policies-create') {
    securityPolicyShow('create', null);
  } else if (action === 'policies-edit') {
    try {
      const policy = await securityFetchJson('/api/enterprise/security/policies/' + encodeURIComponent(name));
      securityPolicyShow('edit', policy);
    } catch (error) {
      if (pageStatus) pageStatus.textContent = 'load failed: ' + error;
    }
  } else if (action === 'policies-delete') {
    if (!confirm(poolaiPageText('Delete security policy "' + name + '"? This action cannot be undone.'))) return;
    try {
      await securityPost('/api/topcoat/security/policies/delete', [name]);
      if (pageStatus) pageStatus.textContent = 'Security policy deleted: ' + name;
      securityPolicyHide();
      securityLoadJson('/api/enterprise/security/policies', securityPolicies);
    } catch (error) {
      if (pageStatus) pageStatus.textContent = 'delete failed: ' + error;
    }
  } else if (action === 'rotation-refresh') {
    securityLoadJson('/api/v1/admin/secrets/rotation', securityRotation);
  } else if (action === 'rotation-rotate') {
    const kind = button.dataset.kind || '';
    try {
      const encoded = JSON.parse(await securityPost('/api/topcoat/secrets/rotate', [kind]));
      const report = typeof encoded === 'string' ? JSON.parse(encoded) : encoded;
      if (pageStatus) pageStatus.textContent = report && report.success
        ? 'Secret rotation completed: ' + kind
        : 'Rotation finished with hook errors: ' + kind;
      securityLoadJson('/api/v1/admin/secrets/rotation', securityRotation);
    } catch (error) {
      if (pageStatus) pageStatus.textContent = 'rotation failed: ' + error;
    }
  }
});
document.getElementById('oauth2-cancel').addEventListener('click', securityOAuth2Hide);
document.getElementById('security-oauth2-form').addEventListener('submit', async (event) => {
  event.preventDefault();
  const mode = document.getElementById('oauth2-mode').value;
  const name = document.getElementById('oauth2-name').value.trim();
  const status = document.getElementById('security-oauth2-status');
  const config = {
    client_id: document.getElementById('oauth2-client-id').value,
    client_secret: document.getElementById('oauth2-client-secret').value,
    authorization_url: document.getElementById('oauth2-auth-url').value,
    token_url: document.getElementById('oauth2-token-url').value,
    redirect_uri: document.getElementById('oauth2-redirect-uri').value,
    scopes: document.getElementById('oauth2-scopes').value.split(',').map((s) => s.trim()).filter((s) => s),
  };
  const enabled = document.getElementById('oauth2-enabled').checked;
  try {
    if (mode === 'edit') {
      await securityPost('/api/topcoat/security/oauth2/update', [name, JSON.stringify({ config: config, enabled: enabled })]);
      status.textContent = 'OAuth2 provider updated.';
    } else {
      await securityPost('/api/topcoat/security/oauth2/create', [JSON.stringify({ name: name, config: config, enabled: enabled })]);
      status.textContent = 'OAuth2 provider registered.';
    }
    securityOAuth2Hide();
    securityLoadJson('/api/enterprise/security/oauth2/providers', securityOAuth2);
  } catch (error) {
    status.textContent = 'save failed: ' + error;
  }
});
document.getElementById('saml-cancel').addEventListener('click', securitySamlHide);
document.getElementById('security-saml-form').addEventListener('submit', async (event) => {
  event.preventDefault();
  const mode = document.getElementById('saml-mode').value;
  const name = document.getElementById('saml-name').value.trim();
  const status = document.getElementById('security-saml-status');
  const config = {
    entity_id: document.getElementById('saml-entity-id').value,
    sso_url: document.getElementById('saml-sso-url').value,
    slo_url: document.getElementById('saml-slo-url').value || null,
    certificate: document.getElementById('saml-certificate').value,
    attribute_mapping: securityParseMapping(document.getElementById('saml-attribute-mapping').value),
  };
  const enabled = document.getElementById('saml-enabled').checked;
  try {
    if (mode === 'edit') {
      await securityPost('/api/topcoat/security/saml/update', [name, JSON.stringify({ config: config, enabled: enabled })]);
      status.textContent = 'SAML provider updated.';
    } else {
      await securityPost('/api/topcoat/security/saml/create', [JSON.stringify({ name: name, config: config, enabled: enabled })]);
      status.textContent = 'SAML provider registered.';
    }
    securitySamlHide();
    securityLoadJson('/api/enterprise/security/saml/providers', securitySaml);
  } catch (error) {
    status.textContent = 'save failed: ' + error;
  }
});
document.getElementById('policy-cancel').addEventListener('click', securityPolicyHide);
document.getElementById('security-policy-form').addEventListener('submit', async (event) => {
  event.preventDefault();
  const mode = document.getElementById('policy-mode').value;
  const name = document.getElementById('policy-name').value.trim();
  const status = document.getElementById('security-policy-status');
  const policy = {
    name: name,
    description: document.getElementById('policy-description').value,
    allowed_ip_ranges: document.getElementById('policy-ip-ranges').value.split(',').map((s) => s.trim()).filter((s) => s),
    require_mfa: document.getElementById('policy-require-mfa').checked,
    session_timeout: parseInt(document.getElementById('policy-session-timeout').value, 10) || 0,
    max_failed_attempts: parseInt(document.getElementById('policy-max-failed-attempts').value, 10) || 0,
  };
  try {
    if (mode === 'edit') {
      await securityPost('/api/topcoat/security/policies/update', [name, JSON.stringify(policy)]);
      status.textContent = 'Security policy updated.';
    } else {
      await securityPost('/api/topcoat/security/policies/create', [JSON.stringify({ name: name, policy: policy })]);
      status.textContent = 'Security policy created.';
    }
    securityPolicyHide();
    securityLoadJson('/api/enterprise/security/policies', securityPolicies);
  } catch (error) {
    status.textContent = 'save failed: ' + error;
  }
});
wireLoadInto('sso-store-badge', '/api/enterprise/security/sso/store');
wireLoadInto('policy-store-badge', '/api/enterprise/policy/store');
securityLoadTab('oauth2');
setInterval(() => {
  wireLoadInto('sso-store-badge', '/api/enterprise/security/sso/store');
  wireLoadInto('policy-store-badge', '/api/enterprise/policy/store');
}, 30000);
"#,
    );
    script
}

/// Security management (TC-9b D6a..D6e): the legacy `/ui/admin/security`
/// shell - SSO/policy store badges and four tabs (OAuth2, SAML, policies,
/// secret rotation) reading the same enterprise wires, plus the OAuth2, SAML
/// and security policy write forms backed by the guarded
/// `/api/topcoat/security/{oauth2,saml,policies}/*` procedures, and secret
/// rotation backed by `/api/topcoat/secrets/rotate`.
#[cfg(feature = "enterprise")]
#[page("/admin/security")]
async fn admin_security(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head><title>("Security Management")</title>(chrome_head())</head>
            <body>
                (chrome_bar())
                <h1>("Security Management")</h1>
                <div>
                    <span>("SSO store")</span>
                    <div id="sso-store-badge"></div>
                </div>
                <div>
                    <span>("Policy store")</span>
                    <div id="policy-store-badge"></div>
                </div>
                <div id="admin-security-tabs" role="tablist" aria-label="Security management">
                    <button type="button" class="tab active" id="security-tab-oauth2" role="tab" aria-selected="true" aria-controls="security-content" data-security-tab="oauth2">("OAuth2 Providers")</button>
                    <button type="button" class="tab" id="security-tab-saml" role="tab" aria-selected="false" aria-controls="security-content" tabindex="-1" data-security-tab="saml">("SAML Providers")</button>
                    <button type="button" class="tab" id="security-tab-policies" role="tab" aria-selected="false" aria-controls="security-content" tabindex="-1" data-security-tab="policies">("Security Policies")</button>
                    <button type="button" class="tab" id="security-tab-rotation" role="tab" aria-selected="false" aria-controls="security-content" tabindex="-1" data-security-tab="rotation">("Secret rotation")</button>
                </div>
                <div id="security-content" role="tabpanel" aria-labelledby="security-tab-oauth2" tabindex="0"></div>
                <p id="security-status" role="status"></p>
                <form id="security-oauth2-form" style="display:none">
                    <h2>("OAuth2 provider")</h2>
                    <input type="hidden" id="oauth2-mode" value="create">
                    <label for="oauth2-name">("Name")</label>
                    <input id="oauth2-name" required="required">
                    <label for="oauth2-client-id">("Client ID")</label>
                    <input id="oauth2-client-id" required="required">
                    <label for="oauth2-client-secret">("Client secret")</label>
                    <input id="oauth2-client-secret" type="password" required="required">
                    <label for="oauth2-auth-url">("Authorization URL")</label>
                    <input id="oauth2-auth-url" required="required">
                    <label for="oauth2-token-url">("Token URL")</label>
                    <input id="oauth2-token-url" required="required">
                    <label for="oauth2-redirect-uri">("Redirect URI")</label>
                    <input id="oauth2-redirect-uri" required="required">
                    <label for="oauth2-scopes">("Scopes (comma separated)")</label>
                    <input id="oauth2-scopes">
                    <label><input id="oauth2-enabled" type="checkbox" checked="checked">("Enabled")</label>
                    <button type="submit">("Save")</button>
                    <button type="button" id="oauth2-cancel">("Cancel")</button>
                    <p id="security-oauth2-status" role="status"></p>
                </form>
                <form id="security-saml-form" style="display:none">
                    <h2>("SAML provider")</h2>
                    <input type="hidden" id="saml-mode" value="create">
                    <label for="saml-name">("Name")</label>
                    <input id="saml-name" required="required">
                    <label for="saml-entity-id">("Entity ID")</label>
                    <input id="saml-entity-id" required="required">
                    <label for="saml-sso-url">("SSO URL")</label>
                    <input id="saml-sso-url" required="required">
                    <label for="saml-slo-url">("SLO URL (optional)")</label>
                    <input id="saml-slo-url">
                    <label for="saml-certificate">("X.509 certificate")</label>
                    <textarea id="saml-certificate" required="required"></textarea>
                    <label for="saml-attribute-mapping">("Attribute mapping (key: value per line)")</label>
                    <textarea id="saml-attribute-mapping"></textarea>
                    <label><input id="saml-enabled" type="checkbox" checked="checked">("Enabled")</label>
                    <button type="submit">("Save")</button>
                    <button type="button" id="saml-cancel">("Cancel")</button>
                    <p id="security-saml-status" role="status"></p>
                </form>
                <form id="security-policy-form" style="display:none">
                    <h2>("Security policy")</h2>
                    <input type="hidden" id="policy-mode" value="create">
                    <label for="policy-name">("Name")</label>
                    <input id="policy-name" required="required">
                    <label for="policy-description">("Description")</label>
                    <textarea id="policy-description"></textarea>
                    <label for="policy-ip-ranges">("Allowed IP ranges (CIDR, comma separated)")</label>
                    <input id="policy-ip-ranges">
                    <label><input id="policy-require-mfa" type="checkbox">("Require MFA")</label>
                    <label for="policy-session-timeout">("Session timeout (seconds)")</label>
                    <input id="policy-session-timeout" type="number" min="60" value="3600" required="required">
                    <label for="policy-max-failed-attempts">("Max failed login attempts")</label>
                    <input id="policy-max-failed-attempts" type="number" min="1" value="5" required="required">
                    <button type="submit">("Save")</button>
                    <button type="button" id="policy-cancel">("Cancel")</button>
                    <p id="security-policy-status" role="status"></p>
                </form>
                <script>(RawScript(admin_security_script()))</script>
            </body>
        </html>
    })
}

/// Security advisories (TC-9b): the legacy stub list plus the acknowledge
/// action the axum handler serves under `admin:all`.
#[cfg(feature = "enterprise")]
#[page("/admin/security-advisories")]
async fn admin_security_advisories(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head><title>("Security advisories")</title>(chrome_head())</head>
            <body>
                (chrome_bar())
                <h1>("Security advisories")</h1>
                <p>("Galaxy §9.6 advisory stub list; acknowledge records audit metric (PH-S573).")</p>
                <div id="data"></div>
                <form id="advisory-ack-form">
                    <input id="advisory-ack-id" placeholder="advisory id (e.g. CVE-2026-0001)" aria-label="advisory id (e.g. CVE-2026-0001)" required="required">
                    <button type="submit">("Acknowledge")</button>
                    <p id="advisory-ack-status" role="status"></p>
                </form>
                <script>(RawScript(admin_security_advisories_script()))</script>
            </body>
        </html>
    })
}

/// Grid verification checker (TC-9b): the legacy read-only task/metrics view.
#[cfg(feature = "enterprise")]
#[page("/admin/grid-verification")]
async fn admin_grid_verification(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head><title>("Grid verification")</title>(chrome_head())</head>
            <body>
                (chrome_bar())
                <h1>("Grid verification")</h1>
                <p>("Read-only view of pending Galaxy verification checker tasks (PH-S494).")</p>
                <h2>("Checker tasks")</h2>
                <div id="data"></div>
                <h2>("Verification metrics")</h2>
                <div id="data2"></div>
                <script>(RawScript(wires_script(&[("data", "/api/v1/grid/verification-checker/tasks"), ("data2", "/api/v1/grid/verification-metrics")], 10000)))</script>
            </body>
        </html>
    })
}

/// Grid replication/pricing metrics (TC-9b): the legacy read-only counters.
#[cfg(feature = "enterprise")]
#[page("/admin/grid-replication-pricing")]
async fn admin_grid_replication_pricing(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head><title>("Grid replication/pricing")</title>(chrome_head())</head>
            <body>
                (chrome_bar())
                <h1>("Grid replication/pricing")</h1>
                <p>("Read-only Galaxy replication tier and pricing oracle counters (PH-S690/S691).")</p>
                <h2>("Replication metrics")</h2>
                <div id="data"></div>
                <h2>("Pricing metrics")</h2>
                <div id="data2"></div>
                <script>(RawScript(wires_script(&[("data", "/api/v1/grid/replication-metrics"), ("data2", "/api/v1/grid/pricing-metrics")], 15000)))</script>
            </body>
        </html>
    })
}

/// Payout batch snapshot (TC-9b): the legacy read-only batch/history and
/// settlement/trust metrics wires.
#[cfg(feature = "enterprise")]
#[page("/admin/payout-batch")]
async fn admin_payout_batch(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head><title>("Payout batch")</title>(chrome_head())</head>
            <body>
                (chrome_bar())
                <h1>("Payout batch")</h1>
                <h2>("Latest batch")</h2>
                <div id="data"></div>
                <h2>("History (last 5)")</h2>
                <div id="data2"></div>
                <h2>("Settlement metrics")</h2>
                <div id="data3"></div>
                <h2>("Trust metrics")</h2>
                <div id="data4"></div>
                <script>(RawScript(wires_script(&[("data", "/api/v1/grid/payout-batch"), ("data2", "/api/v1/grid/payout-batch/history?limit=5"), ("data3", "/api/v1/grid/settlement-metrics"), ("data4", "/api/v1/grid/trust-metrics")], 15000)))</script>
            </body>
        </html>
    })
}

/// List + upsert glue for the network profiles page (TC-9b).
#[cfg(feature = "enterprise")]
fn admin_network_profiles_script() -> String {
    r#"
function npHeaders(extra) {
  const headers = extra || {};
  const token = localStorage.getItem('poolai_token') || '';
  if (token) headers.authorization = 'Bearer ' + token;
  return headers;
}
async function npLoad() {
  const el = document.getElementById('data');
  if (!el) return;
  try {
    const listResponse = await fetch('/api/v1/grid/network-profiles', { credentials: 'same-origin', headers: npHeaders() });
    const list = await listResponse.json();
    const ids = (list && list.peer_ids) || [];
    const profiles = {};
    await Promise.all(ids.map(async (id) => {
      try {
        const response = await fetch('/api/v1/grid/network-profiles/' + encodeURIComponent(id), { credentials: 'same-origin', headers: npHeaders() });
        profiles[id] = await response.json();
      } catch (_) {
        profiles[id] = {};
      }
    }));
    const pre = document.createElement('pre'); pre.tabIndex = 0;
    pre.textContent = JSON.stringify({ peer_ids: ids, profiles }, null, 2);
    el.innerHTML = '';
    el.appendChild(pre);
  } catch (error) {
    el.textContent = 'fetch error: ' + error;
  }
}
document.getElementById('network-profile-upsert-form').addEventListener('submit', async (event) => {
  event.preventDefault();
  const status = document.getElementById('network-profile-upsert-status');
  const peerId = document.getElementById('network-profile-peer').value.trim();
  const body = {
    network_profile: {
      region: document.getElementById('network-profile-region').value.trim(),
      latency_ms_p50: Number(document.getElementById('network-profile-latency').value || '0'),
      bandwidth_mbps: Number(document.getElementById('network-profile-bandwidth').value || '0'),
      egress_policy: document.getElementById('network-profile-egress').value,
    },
  };
  if (!peerId || !body.network_profile.region) {
    status.textContent = 'Peer id and region required.';
    return;
  }
  try {
    const response = await fetch('/api/v1/grid/network-profiles/' + encodeURIComponent(peerId), {
      method: 'PUT',
      headers: npHeaders({ 'content-type': 'application/json' }),
      body: JSON.stringify(body),
    });
    const text = await response.text();
    status.textContent = response.ok ? 'Profile saved.' : 'Save failed (' + response.status + '): ' + text;
    if (response.ok) npLoad();
  } catch (error) {
    status.textContent = 'Save failed: ' + error;
  }
});
npLoad();
setInterval(npLoad, 15000);
"#
    .to_string()
}

/// Network profiles (TC-9b): the legacy persisted peer profiles + upsert.
///
/// The axum PUT route is unauthenticated today, so the form keeps calling it
/// directly - no new procedure and no invented permission (UIX-8.1/8.2).
#[cfg(feature = "enterprise")]
#[page("/admin/network-profiles")]
async fn admin_network_profiles(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head><title>("Network profiles")</title>(chrome_head())</head>
            <body>
                (chrome_bar())
                <h1>("Network profiles")</h1>
                <p>("Persisted peer profiles (Galaxy §8.1). Upsert via PUT (PH-S596).")</p>
                <form id="network-profile-upsert-form">
                    <label for="network-profile-peer">("Peer")</label>
                    <input id="network-profile-peer" type="text" required="required" autocomplete="off">
                    <label for="network-profile-region">("Region")</label>
                    <input id="network-profile-region" type="text" required="required" autocomplete="off">
                    <label for="network-profile-latency">("Latency p50")</label>
                    <input id="network-profile-latency" type="number" min="0">
                    <label for="network-profile-bandwidth">("Bandwidth Mbps")</label>
                    <input id="network-profile-bandwidth" type="number" min="0">
                    <label for="network-profile-egress">("Egress")</label>
                    <select id="network-profile-egress">
                        <option value="direct">("direct")</option>
                        <option value="lan_only">("lan_only")</option>
                        <option value="vpn_proxy">("vpn_proxy")</option>
                        <option value="white_ip">("white_ip")</option>
                    </select>
                    <button type="submit">("Save profile")</button>
                    <span id="network-profile-upsert-status" role="status"></span>
                </form>
                <div id="data"></div>
                <script>(RawScript(admin_network_profiles_script()))</script>
            </body>
        </html>
    })
}

/// Admin VM management (TC-9b): the legacy `/ui/admin/vm` page's instance
/// list and lifecycle forms. It reuses the already-guarded vm_create /
/// vm_delete / vm_action procedures (same axum bars) and the `/ui/vm` script.
#[cfg(feature = "enterprise")]
#[page("/admin/vm")]
async fn admin_vm_page(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head><title>("VM Management")</title>(chrome_head())</head>
            <body>
                (chrome_bar())
                <h1>("VM Management")</h1>
                <div id="data"></div>
                <form id="vm-create">
                    <h2>("Create VM instance")</h2>
                    <input id="vm-name" placeholder="name" aria-label="name" required="required">
                    <select id="vm-isolation" aria-label="isolation">
                        <option value="ProcessSandbox">"ProcessSandbox"</option>
                        <option value="HardwareVm">"HardwareVm"</option>
                    </select>
                    <button type="submit">("Create")</button>
                    <p id="vm-create-status" role="status"></p>
                </form>
                <form id="vm-delete">
                    <h2>("Delete VM instance")</h2>
                    <input id="vm-delete-id" placeholder="instance id (uuid)" aria-label="instance id (uuid)" required="required">
                    <button type="submit">("Delete")</button>
                    <p id="vm-delete-status" role="status"></p>
                </form>
                <form id="vm-action">
                    <h2>("VM action")</h2>
                    <input id="vm-action-id" placeholder="instance id (uuid)" aria-label="instance id (uuid)" required="required">
                    <select id="vm-action-op" aria-label="action">
                        <option value="start">"start"</option>
                        <option value="stop">"stop"</option>
                        <option value="restart">"restart"</option>
                    </select>
                    <button type="submit">("Run")</button>
                    <p id="vm-action-status" role="status"></p>
                </form>
                <script>(RawScript(vm_script()))</script>
            </body>
        </html>
    })
}

/// Monitoring glue (TC-9b): the legacy page's store badge, 24h metric
/// tables, ML pipeline panel, active alerts with Acknowledge row actions,
/// dashboards, alert rules and the two create forms, polling every 5s like
/// the legacy `poolaiStartMetricsPolling(loadMonitoring, 5000)`. The legacy
/// wasm chart/panel renderers are gone (TC-6), so metrics and ML pipelines
/// render as D1 tables; writes go through the guarded monitoring procedures
/// with the same `admin:all` / `write:monitoring` bar as the axum handlers.
#[cfg(feature = "enterprise")]
fn admin_monitoring_script() -> String {
    let mut script = wire_renderer_script().to_string();
    script.push_str(
        r#"
function monitoringSetStatus(text) {
  const status = document.getElementById('monitoring-status');
  if (status) status.textContent = text;
}
async function monitoringFetchJson(url) {
  const response = await fetch(url, { credentials: 'same-origin', headers: wireHeaders() });
  const text = await response.text();
  if (!response.ok) throw new Error('HTTP ' + response.status + ': ' + text);
  return JSON.parse(text);
}
async function monitoringLoadStore() {
  const el = document.getElementById('monitoring-store-badge');
  if (!el) return;
  try {
    const wire = await monitoringFetchJson('/api/enterprise/monitoring/store');
    const mode = String((wire && wire.mode) || 'memory').toLowerCase();
    const configured = !!(wire && wire.configured);
    const path = wire && wire.durable_path ? ' · ' + String(wire.durable_path) : '';
    el.textContent = 'Monitoring store: ' + mode + ' (' + (configured ? 'configured' : 'unconfigured') + ')' + path;
  } catch (_) {
    el.textContent = 'Monitoring store wire unavailable';
  }
}
function monitoringTable(el, columns, rows, emptyText) {
  el.innerHTML = '';
  if (!rows.length) {
    el.appendChild(wireCell('p', emptyText));
    return;
  }
  const table = document.createElement('table');
  const head = document.createElement('thead');
  const headRow = document.createElement('tr');
  columns.forEach((label) => headRow.appendChild(wireCell('th', label)));
  head.appendChild(headRow);
  table.appendChild(head);
  const body = document.createElement('tbody');
  rows.forEach((cells) => {
    const tr = document.createElement('tr');
    cells.forEach((cell) => {
      if (cell && typeof cell === 'object' && cell.nodeType) {
        tr.appendChild(cell);
      } else {
        tr.appendChild(wireCell('td', cell === null || cell === undefined ? '' : String(cell)));
      }
    });
    body.appendChild(tr);
  });
  table.appendChild(body);
  el.appendChild(table);
}
function monitoringRenderAlerts(alerts) {
  const el = document.getElementById('monitoring-alerts');
  const count = document.getElementById('monitoring-alerts-count');
  if (count) count.textContent = '(' + alerts.length + ')';
  if (!el) return;
  const rows = alerts.map((alert) => {
    const actions = document.createElement('td');
    if (!alert.acknowledged) {
      const ack = document.createElement('button');
      ack.type = 'button';
      ack.textContent = 'Acknowledge';
      ack.setAttribute('data-alert-ack', alert.id || '');
      actions.appendChild(ack);
    }
    return [
      alert.severity,
      alert.metric,
      alert.current_value,
      alert.threshold,
      alert.triggered_at,
      alert.acknowledged ? 'Acknowledged' : 'Active',
      actions,
    ];
  });
  monitoringTable(el, ['Severity', 'Metric', 'Current Value', 'Threshold', 'Triggered', 'Status', 'Actions'], rows, 'No active alerts');
}
function monitoringRenderDashboards(dashboards) {
  const el = document.getElementById('monitoring-dashboards');
  const count = document.getElementById('monitoring-dashboards-count');
  if (count) count.textContent = '(' + dashboards.length + ')';
  if (!el) return;
  const rows = dashboards.map((dashboard) => [
    dashboard.name,
    dashboard.description || '—',
    Array.isArray(dashboard.metrics) ? dashboard.metrics.join(', ') : '',
    dashboard.is_public ? 'Public' : 'Private',
    dashboard.created_at,
  ]);
  monitoringTable(el, ['Name', 'Description', 'Metrics', 'Public', 'Created'], rows, 'No dashboards created');
}
function monitoringRenderAlertRules(rules) {
  const el = document.getElementById('monitoring-alert-rules');
  const count = document.getElementById('monitoring-alert-rules-count');
  if (count) count.textContent = '(' + rules.length + ')';
  if (!el) return;
  const rows = rules.map((rule) => [
    rule.name || 'unnamed',
    rule.metric,
    rule.operator || '>',
    rule.threshold,
    rule.severity || 'WARNING',
    rule.enabled ? 'Enabled' : 'Disabled',
  ]);
  monitoringTable(el, ['Name', 'Metric', 'Operator', 'Threshold', 'Severity', 'Status'], rows, 'No alert rules');
}
async function monitoringLoadMetrics() {
  const end = new Date();
  const start = new Date(end.getTime() - 24 * 60 * 60 * 1000);
  const names = ['cpu_usage', 'memory_usage', 'request_rate'];
  await Promise.all(names.map(async (name) => {
    const el = document.getElementById('monitoring-metric-' + name);
    if (!el) return;
    const url = '/api/enterprise/monitoring/metrics?metric=' + encodeURIComponent(name) +
      '&start_time=' + encodeURIComponent(start.toISOString()) +
      '&end_time=' + encodeURIComponent(end.toISOString()) + '&limit=200';
    try {
      const data = await monitoringFetchJson(url);
      wireRenderTable(el, Array.isArray(data) ? data : []);
    } catch (error) {
      el.textContent = 'fetch error: ' + error;
    }
  }));
}
async function monitoringLoadMlPipelines() {
  const el = document.getElementById('monitoring-ml-pipelines');
  if (!el) return;
  try {
    const data = await monitoringFetchJson('/api/enterprise/ai-ml/pipeline');
    wireRenderTable(el, data);
  } catch (error) {
    el.textContent = 'ML pipeline API unavailable: ' + error;
  }
}
async function monitoringLoad() {
  try {
    const results = await Promise.all([
      monitoringFetchJson('/api/enterprise/monitoring/alerts?acknowledged=false&limit=20'),
      monitoringFetchJson('/api/enterprise/monitoring/dashboards'),
      monitoringFetchJson('/api/enterprise/monitoring/alert-rules').catch(() => []),
    ]);
    monitoringRenderAlerts(Array.isArray(results[0]) ? results[0] : []);
    monitoringRenderDashboards(Array.isArray(results[1]) ? results[1] : []);
    monitoringRenderAlertRules(Array.isArray(results[2]) ? results[2] : []);
  } catch (error) {
    monitoringSetStatus('Error loading monitoring: ' + error);
  }
  monitoringLoadMetrics();
__ML_LOAD__
}
async function monitoringProcedure(url, args, okText) {
  const token = localStorage.getItem('poolai_token') || '';
  const response = await fetch(url, {
    method: 'POST',
    headers: { 'content-type': 'application/json', 'authorization': token ? 'Bearer ' + token : '' },
    body: JSON.stringify(args),
  });
  const text = await response.text();
  monitoringSetStatus(response.ok ? okText : 'Failed (' + response.status + '): ' + text);
  if (response.ok) monitoringLoad();
  return response.ok;
}
document.getElementById('monitoring-refresh').addEventListener('click', async () => {
  monitoringLoadStore();
  await monitoringLoad();
  monitoringSetStatus('Monitoring refreshed');
});
document.getElementById('ml-demo-btn').addEventListener('click', async (event) => {
  const btn = event.currentTarget;
  btn.disabled = true;
  btn.textContent = 'Running demo…';
  try {
    await monitoringFetchJson('/api/enterprise/ai-ml/pipeline/demo');
    monitoringSetStatus('ML demo pipeline completed');
    monitoringLoad();
  } catch (error) {
    monitoringSetStatus('Error: ' + error);
  } finally {
    btn.disabled = false;
    btn.textContent = 'Run ML Demo';
  }
});
document.getElementById('monitoring-create-dashboard-btn').addEventListener('click', () => {
  document.getElementById('dashboardName').focus();
});
document.getElementById('monitoring-create-rule-btn').addEventListener('click', () => {
  document.getElementById('alertRuleName').focus();
});
document.getElementById('monitoring-alerts').addEventListener('click', (event) => {
  const target = event.target;
  if (!target || typeof target.getAttribute !== 'function') return;
  const id = target.getAttribute('data-alert-ack');
  if (id) {
    monitoringProcedure('/api/topcoat/monitoring/alerts/acknowledge', [id], 'Alert acknowledged')
      .catch((error) => monitoringSetStatus('Error: ' + error));
  }
});
document.getElementById('createDashboardForm').addEventListener('submit', async (event) => {
  event.preventDefault();
  const payload = {
    name: document.getElementById('dashboardName').value,
    description: document.getElementById('dashboardDescription').value || null,
    metrics: document.getElementById('dashboardMetrics').value.split(',').map((s) => s.trim()).filter((s) => s),
    layout: document.getElementById('dashboardLayout').value || null,
    is_public: document.getElementById('dashboardIsPublic').checked,
  };
  try {
    const ok = await monitoringProcedure(
      '/api/topcoat/monitoring/dashboards/create',
      [JSON.stringify(payload)],
      'Dashboard created successfully'
    );
    if (ok) event.target.reset();
  } catch (error) {
    monitoringSetStatus('Error: ' + error);
  }
});
document.getElementById('createAlertRuleForm').addEventListener('submit', async (event) => {
  event.preventDefault();
  const payload = {
    name: document.getElementById('alertRuleName').value,
    metric: document.getElementById('alertRuleMetric').value,
    threshold: parseFloat(document.getElementById('alertRuleThreshold').value),
    operator: document.getElementById('alertRuleOperator').value,
    severity: document.getElementById('alertRuleSeverity').value,
    enabled: document.getElementById('alertRuleEnabled').checked,
  };
  try {
    const ok = await monitoringProcedure(
      '/api/topcoat/monitoring/alert-rules/create',
      [JSON.stringify(payload)],
      'Alert rule created successfully'
    );
    if (ok) event.target.reset();
  } catch (error) {
    monitoringSetStatus('Error: ' + error);
  }
});
monitoringLoadStore();
monitoringLoad();
setInterval(monitoringLoad, 5000);
"#,
    );
    // The ML pipeline API is mounted only with `enterprise` + `ml`; without
    // `ml` the panel stays an honest unavailable note, like the legacy page.
    let ml_load = if cfg!(feature = "ml") {
        "  monitoringLoadMlPipelines();"
    } else {
        ""
    };
    script.replace("__ML_LOAD__", ml_load)
}

/// Admin monitoring dashboard (TC-9b): store badge, 24h metrics, ML
/// pipeline panel, active alerts, dashboards, alert rules and the legacy
/// create forms. Enterprise-gated like the legacy `/ui/admin/monitoring`
/// route.
#[cfg(feature = "enterprise")]
#[page("/admin/monitoring")]
async fn admin_monitoring(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    let ml_hint = if cfg!(feature = "ml") {
        "Live from /api/enterprise/ai-ml/pipeline (enterprise + ml build)."
    } else {
        "ML pipeline API unavailable. Build with enterprise + ml features to enable AI/ML pipelines."
    };
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head><title>("Monitoring Dashboard")</title>(chrome_head())</head>
            <body>
                (chrome_bar())
                <h1>("Monitoring Dashboard")</h1>
                <p>
                    <span id="monitoring-store-badge">("Loading store…")</span>
                </p>
                <p>
                    <button id="monitoring-refresh" type="button">("Refresh")</button>
                    <button id="ml-demo-btn" type="button">("Run ML Demo")</button>
                    <button id="monitoring-create-dashboard-btn" type="button">("Create Dashboard")</button>
                    <button id="monitoring-create-rule-btn" type="button">("Create Alert Rule")</button>
                </p>
                <p id="monitoring-status" role="status"></p>
                <section>
                    <h2>("Metrics Visualization (Last 24 Hours)")</h2>
                    <h3>("cpu_usage")</h3>
                    <div id="monitoring-metric-cpu_usage"></div>
                    <h3>("memory_usage")</h3>
                    <div id="monitoring-metric-memory_usage"></div>
                    <h3>("request_rate")</h3>
                    <div id="monitoring-metric-request_rate"></div>
                </section>
                <section>
                    <h2>("ML Pipeline Step Metrics")</h2>
                    <p>(ml_hint)</p>
                    <div id="monitoring-ml-pipelines"></div>
                </section>
                <section>
                    <h2>("Active Alerts") <span id="monitoring-alerts-count"></span></h2>
                    <div id="monitoring-alerts"></div>
                </section>
                <section>
                    <h2>("Dashboards") <span id="monitoring-dashboards-count"></span></h2>
                    <div id="monitoring-dashboards"></div>
                </section>
                <section>
                    <h2>("Alert Rules") <span id="monitoring-alert-rules-count"></span></h2>
                    <div id="monitoring-alert-rules"></div>
                </section>
                <section>
                    <h2>("Create Dashboard")</h2>
                    <form id="createDashboardForm">
                        <label for="dashboardName">("Dashboard Name")</label>
                        <input id="dashboardName" type="text" required="required" placeholder="My Dashboard">
                        <label for="dashboardDescription">("Description")</label>
                        <textarea id="dashboardDescription" rows="3" placeholder="Dashboard description"></textarea>
                        <label for="dashboardMetrics">("Metrics (comma-separated)")</label>
                        <input id="dashboardMetrics" type="text" required="required" placeholder="cpu_usage, memory_usage, request_rate">
                        <label for="dashboardLayout">("Layout (JSON, optional)")</label>
                        <textarea id="dashboardLayout" rows="5"></textarea>
                        <label for="dashboardIsPublic">
                            <input id="dashboardIsPublic" type="checkbox">
                            ("Public Dashboard")
                        </label>
                        <button type="submit">("Create")</button>
                    </form>
                </section>
                <section>
                    <h2>("Create Alert Rule")</h2>
                    <form id="createAlertRuleForm">
                        <label for="alertRuleName">("Rule Name")</label>
                        <input id="alertRuleName" type="text" required="required" placeholder="high-cpu-alert">
                        <label for="alertRuleMetric">("Metric Name")</label>
                        <input id="alertRuleMetric" type="text" required="required" placeholder="cpu_usage">
                        <label for="alertRuleOperator">("Operator")</label>
                        <select id="alertRuleOperator" required="required">
                            <option value=">">("Greater than (>)")</option>
                            <option value="<">("Less than (<)")</option>
                            <option value=">=">("Greater or equal (>=)")</option>
                            <option value="<=">("Less or equal (<=)")</option>
                            <option value="==">("Equal (==)")</option>
                        </select>
                        <label for="alertRuleThreshold">("Threshold")</label>
                        <input id="alertRuleThreshold" type="number" required="required" step="0.1" placeholder="90.0">
                        <label for="alertRuleSeverity">("Severity")</label>
                        <select id="alertRuleSeverity" required="required">
                            <option value="Info">("Info")</option>
                            <option value="Warning" selected="selected">("Warning")</option>
                            <option value="Error">("Error")</option>
                            <option value="Critical">("Critical")</option>
                        </select>
                        <label for="alertRuleEnabled">
                            <input id="alertRuleEnabled" type="checkbox" checked="checked">
                            ("Enabled")
                        </label>
                        <button type="submit">("Create")</button>
                    </form>
                </section>
                <script>(RawScript(admin_monitoring_script()))</script>
            </body>
        </html>
    })
}

/// Jobs glue (TC-9b): the legacy admin jobs page's store badge, job table
/// with Galaxy lease columns and Lease/Renew/Patch row actions, the create
/// form and scheduler tick, polling every 10s like the legacy
/// `setInterval(loadJobs, 10000)`. Writes go through the already-guarded
/// jobs procedures (`write:jobs` / `write:all`, the axum bar); the page
/// mirrors that bar role-aware like the legacy UIX-8.2b glue, so a Viewer
/// never sees active writes. Cells render via `textContent` (D1 style),
/// never `innerHTML` with wire data.
#[cfg(feature = "enterprise")]
fn admin_jobs_script() -> String {
    let mut script = wire_renderer_script().to_string();
    script.push_str(
        r#"
function jobsSetStatus(text) {
  const status = document.getElementById('jobs-status');
  if (status) status.textContent = text;
}
function canWriteJobs() {
  const role = String(localStorage.getItem('poolai_role') || '').toLowerCase();
  return role === 'admin' || role === 'operator';
}
function writeGuard() {
  if (canWriteJobs()) return true;
  jobsSetStatus('Requires write:jobs (operator or admin).');
  return false;
}
function applyJobsRoleAwareness() {
  const allowed = canWriteJobs();
  document.querySelectorAll('[data-jobs-write]').forEach((el) => {
    el.disabled = !allowed;
  });
  const hint = document.getElementById('jobs-write-hint');
  if (hint) {
    hint.textContent = allowed
      ? 'Signed in: jobs write allowed (write:jobs / write:all).'
      : 'Read-only: sign in as operator or admin to write jobs.';
  }
}
async function jobsFetchJson(url) {
  const response = await fetch(url, { credentials: 'same-origin', headers: wireHeaders() });
  const text = await response.text();
  if (!response.ok) throw new Error('HTTP ' + response.status + ': ' + text);
  return JSON.parse(text);
}
function jobsRenderStoreBadge(backend) {
  const el = document.getElementById('jobs-store-badge');
  if (!el) return;
  el.textContent = 'Store: ' + String(backend || 'json').toLowerCase();
  el.setAttribute('title', 'Job persistence backend');
}
function jobsLeaseState(expiresAt) {
  if (!expiresAt) return 'none';
  const expires = Date.parse(expiresAt);
  if (Number.isNaN(expires)) return 'none';
  return expires > Date.now() ? 'active' : 'expired';
}
function jobsCell(text, title) {
  const cell = wireCell('td', text === null || text === undefined || text === '' ? '—' : String(text));
  if (title) cell.setAttribute('title', title);
  return cell;
}
function jobsRender(jobs) {
  const el = document.getElementById('jobs-list');
  if (!el) return;
  el.innerHTML = '';
  if (!jobs.length) {
    el.appendChild(wireCell('p', 'No jobs yet'));
    return;
  }
  const table = document.createElement('table');
  table.setAttribute('aria-label', 'Jobs');
  const head = document.createElement('thead');
  const headRow = document.createElement('tr');
  const columns = [
    ['ID', ''],
    ['Kind', ''],
    ['Status', ''],
    ['Created', ''],
    ['Worker', ''],
    ['VM', ''],
    ['Lease owner', 'Galaxy §4.3.1: worker or peer id holding the active lease (acquire/renew CAS owner).'],
    ['Lease epoch', 'Monotonic CAS generation; PATCH, renew, and grid result must match this epoch.'],
    ['Lease state', 'Active while lease_expires_at is in the future.'],
    ['Lease expires', 'Lease expiry timestamp (Galaxy §4.3.1).'],
    ['Actions', ''],
  ];
  columns.forEach((column) => {
    const th = wireCell('th', column[0]);
    if (column[1]) th.setAttribute('title', column[1]);
    headRow.appendChild(th);
  });
  head.appendChild(headRow);
  table.appendChild(head);
  const body = document.createElement('tbody');
  jobs.forEach((job) => {
    const tr = document.createElement('tr');
    tr.appendChild(jobsCell(job.id));
    tr.appendChild(jobsCell(job.kind));
    const migrating = String(job.status || '').toLowerCase() === 'migrating';
    const statusCell = jobsCell(
      migrating ? 'Migrating' : job.status,
      migrating ? 'Galaxy re-migrate: worker handoff in progress (PH-S104).' : ''
    );
    if (migrating) statusCell.setAttribute('data-job-status', 'migrating');
    tr.appendChild(statusCell);
    tr.appendChild(jobsCell(job.created_at));
    tr.appendChild(jobsCell(job.worker_id));
    tr.appendChild(jobsCell(job.vm_id));
    tr.appendChild(jobsCell(
      job.lease_owner,
      'Galaxy §4.3.1: worker or peer id holding the active lease (acquire/renew CAS owner).'
    ));
    const epoch = job.lease_epoch;
    tr.appendChild(jobsCell(
      epoch === null || epoch === undefined ? '' : '#' + String(epoch),
      'Monotonic CAS generation; PATCH, renew, and grid result must match this epoch.'
    ));
    const leaseState = jobsLeaseState(job.lease_expires_at);
    tr.appendChild(jobsCell(
      leaseState === 'none' ? '' : leaseState === 'active' ? 'Active' : 'Expired'
    ));
    tr.appendChild(jobsCell(job.lease_expires_at));
    const actions = document.createElement('td');
    if (canWriteJobs()) {
      [['data-job-lease', 'Lease'], ['data-job-renew', 'Renew'], ['data-job-patch', 'Patch']]
        .forEach((action) => {
          const btn = document.createElement('button');
          btn.type = 'button';
          btn.textContent = action[1];
          btn.setAttribute(action[0], job.id || '');
          btn.setAttribute('data-epoch', epoch === null || epoch === undefined ? '' : String(epoch));
          btn.setAttribute('aria-label', action[1] + ' ' + String(job.id || ''));
          actions.appendChild(btn);
        });
    } else {
      actions.textContent = '—';
    }
    tr.appendChild(actions);
    body.appendChild(tr);
  });
  table.appendChild(body);
  el.appendChild(table);
}
async function loadJobs() {
  try {
    const data = await jobsFetchJson('/api/v1/jobs');
    jobsRenderStoreBadge(data && data.store_backend);
    jobsRender((data && data.jobs) || []);
  } catch (error) {
    const el = document.getElementById('jobs-list');
    if (el) el.textContent = 'Error loading jobs: ' + error;
    jobsSetStatus('Error loading jobs: ' + error);
  }
}
async function jobsProcedure(url, args) {
  const token = localStorage.getItem('poolai_token') || '';
  const response = await fetch(url, {
    method: 'POST',
    headers: { 'content-type': 'application/json', 'authorization': token ? 'Bearer ' + token : '' },
    body: JSON.stringify(args),
  });
  const text = await response.text();
  if (!response.ok) {
    jobsSetStatus('Failed (' + response.status + '): ' + text);
  }
  return { ok: response.ok, text: text };
}
document.getElementById('jobs-refresh').addEventListener('click', loadJobs);
document.getElementById('job-create-form').addEventListener('submit', async (event) => {
  event.preventDefault();
  if (!writeGuard()) return;
  const raw = document.getElementById('job-create-artifacts').value.trim();
  const payload = {
    kind: document.getElementById('job-create-kind').value,
    priority: Number(document.getElementById('job-create-priority').value || 0),
  };
  if (raw) {
    payload.input_artifact_ids = raw.split(',').map((s) => s.trim()).filter(Boolean);
  }
  try {
    const out = await jobsProcedure('/api/topcoat/jobs/create', [JSON.stringify(payload)]);
    if (out.ok) {
      jobsSetStatus('Job created: ' + out.text);
      loadJobs();
    }
  } catch (error) {
    jobsSetStatus('Error creating job: ' + error);
  }
});
document.getElementById('job-schedule-btn').addEventListener('click', async () => {
  if (!writeGuard()) return;
  try {
    const out = await jobsProcedure('/api/topcoat/jobs/schedule', []);
    if (out.ok) {
      jobsSetStatus('Scheduler tick: ' + out.text);
      loadJobs();
    }
  } catch (error) {
    jobsSetStatus('Error running scheduler: ' + error);
  }
});
document.getElementById('jobs-list').addEventListener('click', async (event) => {
  const target = event.target;
  if (!target || typeof target.getAttribute !== 'function') return;
  const leaseId = target.getAttribute('data-job-lease');
  const renewId = target.getAttribute('data-job-renew');
  const patchId = target.getAttribute('data-job-patch');
  if (!leaseId && !renewId && !patchId) return;
  if (!writeGuard()) return;
  try {
    if (leaseId) {
      const owner = document.getElementById('job-lease-owner').value.trim();
      const out = await jobsProcedure('/api/topcoat/jobs/lease', [leaseId, owner]);
      if (out.ok) {
        jobsSetStatus('Lease acquired: ' + leaseId);
        loadJobs();
      }
    } else if (renewId) {
      const epoch = target.getAttribute('data-epoch') || '';
      if (!epoch) {
        jobsSetStatus('Renew needs a lease epoch.');
        return;
      }
      const out = await jobsProcedure('/api/topcoat/jobs/lease/renew', [renewId, epoch]);
      if (out.ok) {
        jobsSetStatus('Lease renewed: ' + renewId);
        loadJobs();
      }
    } else if (patchId) {
      document.getElementById('job-patch-id').value = patchId;
      document.getElementById('job-patch-epoch').value = target.getAttribute('data-epoch') || '';
      document.getElementById('job-patch-status').focus();
      jobsSetStatus('Update job status: ' + patchId);
    }
  } catch (error) {
    jobsSetStatus('Error: ' + error);
  }
});
document.getElementById('job-patch-form').addEventListener('submit', async (event) => {
  event.preventDefault();
  if (!writeGuard()) return;
  const id = document.getElementById('job-patch-id').value.trim();
  if (!id) {
    jobsSetStatus('Patch needs a job id.');
    return;
  }
  try {
    const out = await jobsProcedure('/api/topcoat/jobs/patch', [
      id,
      document.getElementById('job-patch-status').value,
      document.getElementById('job-patch-epoch').value.trim(),
    ]);
    if (out.ok) {
      jobsSetStatus('Job updated: ' + id);
      loadJobs();
    }
  } catch (error) {
    jobsSetStatus('Error updating job: ' + error);
  }
});
applyJobsRoleAwareness();
loadJobs();
setInterval(loadJobs, 10000);
"#,
    );
    script
}

/// Admin jobs (TC-9b): the legacy `/ui/admin/jobs` page - job queue from
/// the coordinator store with the store-backend badge, Galaxy lease
/// columns, role-aware write actions (create / schedule tick / lease /
/// renew / patch through the guarded jobs procedures) and 10s polling.
/// Enterprise-gated like the legacy admin route; reads stay open and
/// writes keep the `write:jobs` / `write:all` bar, exactly as axum.
#[cfg(feature = "enterprise")]
#[page("/admin/jobs")]
async fn admin_jobs(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head><title>("Jobs")</title>(chrome_head())</head>
            <body>
                (chrome_bar())
                <h1>("Jobs")</h1>
                <span id="jobs-store-badge">("Loading store…")</span>
                <button type="button" id="jobs-refresh">("Refresh")</button>
                <p>
                    ("Job queue from the coordinator store. Backend is set at startup via ")
                    <code>("POOLAI_JOB_STORE")</code>
                    (". Lease columns show Galaxy §4.3.1 CAS state; hover owner/epoch for hints (PH-S119). Write actions call the guarded jobs procedures and require ")
                    <code>("write:jobs")</code>
                    (" / ")
                    <code>("write:all")</code>
                    (" (UIX-8.2a).")
                </p>
                <details id="jobs-write" open="open">
                    <summary>("Write actions")</summary>
                    <p id="jobs-write-hint" role="status"></p>
                    <form id="job-create-form">
                        <label for="job-create-kind">("Kind")</label>
                        <select id="job-create-kind">
                            <option value="inference">("inference")</option>
                            <option value="training">("training")</option>
                            <option value="fine_tune">("fine_tune")</option>
                            <option value="indexing">("indexing")</option>
                            <option value="embeddings">("embeddings")</option>
                            <option value="memory">("memory")</option>
                            <option value="system">("system")</option>
                        </select>
                        <label for="job-create-priority">("Priority")</label>
                        <input id="job-create-priority" type="number" min="0" max="255" value="0">
                        <label for="job-create-artifacts">("Input artifact ids (comma separated)")</label>
                        <input id="job-create-artifacts" type="text">
                        <label for="job-lease-owner">("Lease owner (optional)")</label>
                        <input id="job-lease-owner" type="text">
                        <button type="submit" data-jobs-write="data-jobs-write">("Create job")</button>
                        <button type="button" id="job-schedule-btn" data-jobs-write="data-jobs-write">("Schedule tick")</button>
                    </form>
                    <form id="job-patch-form">
                        <h2>("Update job status")</h2>
                        <label for="job-patch-id">("Job ID")</label>
                        <input id="job-patch-id" type="text">
                        <label for="job-patch-status">("Status")</label>
                        <select id="job-patch-status">
                            <option value="submitted">("submitted")</option>
                            <option value="scheduled">("scheduled")</option>
                            <option value="leased">("leased")</option>
                            <option value="migrating">("migrating")</option>
                            <option value="executing">("executing")</option>
                            <option value="verifying">("verifying")</option>
                            <option value="rewarded">("rewarded")</option>
                            <option value="completed">("completed")</option>
                            <option value="failed">("failed")</option>
                        </select>
                        <label for="job-patch-epoch">("Lease epoch")</label>
                        <input id="job-patch-epoch" type="number" min="0">
                        <button type="submit" data-jobs-write="data-jobs-write">("Save")</button>
                    </form>
                </details>
                <p id="jobs-status" role="status"></p>
                <div id="jobs-list"></div>
                <script>(RawScript(admin_jobs_script()))</script>
            </body>
        </html>
    })
}

/// Grid pricing glue (TC-9b): the legacy admin grid-pricing page's snapshot
/// form (task/model/unit, defaults `inference:text` / `default` /
/// `inference_blended_token`), the pricing snapshot table with the L1 cache
/// freshness rows, and the fee-split strip reconciled with `/metrics`.
/// Read-only like the legacy page: no writes, no procedure, reads keep the
/// legacy Bearer-if-present fetch. Cells render via `textContent` (D1
/// style), never `innerHTML` with wire data. The legacy wasm formatters
/// are gone (TC-6) and its script read `usd_micro` / `updated_at` fields
/// the wire does not carry, so the USD/time formatting mirrors
/// `poolai-ui-core::pricing` (`format_usd_micro` / `format_unix_secs`) in
/// JS over the real wire fields (`market_min_usd_micro`,
/// `poolai_quote_usd_micro`, `cached_at_secs`).
#[cfg(feature = "enterprise")]
fn admin_grid_pricing_script() -> String {
    let mut script = wire_renderer_script().to_string();
    script.push_str(
        r#"
function formatUsdMicro(usdMicro) {
  const n = Number(usdMicro);
  if (!Number.isFinite(n)) return '—';
  return (n / 1000000).toFixed(6) + ' USD';
}
function formatUnixSecs(secs) {
  const n = Number(secs);
  if (!Number.isFinite(n) || n <= 0) return '—';
  return new Date(Math.trunc(n) * 1000).toISOString().replace(/\.\d{3}Z$/, 'Z');
}
function gridPricingQueryParams() {
  const task = document.getElementById('grid-pricing-task')?.value?.trim() || '';
  const model = document.getElementById('grid-pricing-model')?.value?.trim() || '';
  const unit = document.getElementById('grid-pricing-unit')?.value || 'inference_blended_token';
  return { task, model, unit };
}
function gridPricingApiUrl() {
  const p = gridPricingQueryParams();
  const qs = new URLSearchParams({
    task_profile: p.task,
    model_profile: p.model,
    unit_key: p.unit,
  });
  return '/api/v1/grid/pricing?' + qs.toString();
}
async function gridPricingFetchJson(url) {
  const response = await fetch(url, { credentials: 'same-origin', headers: wireHeaders() });
  const text = await response.text();
  if (!response.ok) throw new Error('HTTP ' + response.status + ': ' + text);
  return JSON.parse(text);
}
function gridPricingRow(body, label, value) {
  const tr = document.createElement('tr');
  tr.appendChild(wireRowHeaderCell(label));
  tr.appendChild(wireCell('td', value === null || value === undefined || value === '' ? '—' : String(value)));
  body.appendChild(tr);
}
function renderGridPricingSnapshot(data) {
  const el = document.getElementById('grid-pricing-panel');
  if (!el) return;
  const snap = (data && data.snapshot) || {};
  const table = document.createElement('table');
  table.setAttribute('aria-label', 'Pricing snapshot');
  const body = document.createElement('tbody');
  gridPricingRow(body, 'Task profile', snap.task_profile);
  gridPricingRow(body, 'Model profile', snap.model_profile);
  gridPricingRow(body, 'Unit key', snap.unit_key);
  gridPricingRow(body, 'Market min (USD)', formatUsdMicro(snap.market_min_usd_micro));
  gridPricingRow(body, 'PoolAI quote (USD)', formatUsdMicro(snap.poolai_quote_usd_micro));
  gridPricingRow(body, 'Provider at min', snap.provider_id_at_min);
  gridPricingRow(body, 'Cached at', formatUnixSecs(snap.cached_at_secs));
  gridPricingRow(body, 'Source', data && data.source);
  gridPricingRow(body, 'Freshness', data && data.freshness);
  const l1 = data && data.l1_cache;
  if (l1 && typeof l1 === 'object') {
    gridPricingRow(body, 'Cache age (s)', l1.cache_age_secs);
    gridPricingRow(body, 'Cache TTL (s)', l1.cache_ttl_secs);
    gridPricingRow(body, 'Fresh until', formatUnixSecs(l1.cache_fresh_until_secs));
    gridPricingRow(body, 'Stale until', formatUnixSecs(l1.cache_stale_until_secs));
  }
  table.appendChild(body);
  el.innerHTML = '';
  el.appendChild(table);
}
async function loadGridPricingSnapshot() {
  const el = document.getElementById('grid-pricing-panel');
  if (el) el.textContent = 'Loading pricing…';
  try {
    const data = await gridPricingFetchJson(gridPricingApiUrl());
    renderGridPricingSnapshot(data);
  } catch (error) {
    if (el) el.textContent = 'Error loading pricing: ' + error;
  }
}
async function loadGridPricingFeeSplitStrip() {
  const el = document.getElementById('grid-pricing-fee-split-strip');
  if (!el) return;
  try {
    const metricsResp = await gridPricingFetchJson('/api/v1/grid/fee-split-metrics');
    const metrics = (metricsResp && metricsResp.metrics) || {};
    let applied = Number(metrics.fee_split_applied_total) || 0;
    if (!(applied > 0)) {
      try {
        const promResp = await fetch('/metrics', { credentials: 'same-origin', headers: wireHeaders() });
        const promText = await promResp.text();
        const m = promText.match(/galaxy_fee_split_applied_total\s+(\d+)/);
        if (m) applied = parseInt(m[1], 10) || 0;
      } catch (_) {}
    }
    const primaryBps = Number(metrics.primary_dev_fee_bps) || 0;
    const secondaryMin = Number(metrics.secondary_admin_fee_min_bps) || 0;
    const secondaryMax = Number(metrics.secondary_admin_fee_max_bps) || 0;
    const table = document.createElement('table');
    table.setAttribute('aria-label', 'Fee split');
    const body = document.createElement('tbody');
    gridPricingRow(body, 'Primary dev', primaryBps + ' bps (' + (primaryBps / 100) + '%)');
    gridPricingRow(body, 'Secondary admin', secondaryMin + '–' + secondaryMax + ' bps');
    gridPricingRow(body, 'Applied', applied);
    table.appendChild(body);
    el.innerHTML = '';
    el.appendChild(table);
    el.appendChild(wireCell('p', 'Lower secondary fee (1–5%) improves market competitiveness; higher fee reduces worker payout.'));
  } catch (error) {
    el.textContent = 'Error loading fee split metrics: ' + error;
  }
}
document.getElementById('grid-pricing-form')?.addEventListener('submit', (event) => {
  event.preventDefault();
  loadGridPricingSnapshot();
});
loadGridPricingSnapshot();
loadGridPricingFeeSplitStrip();
"#,
    );
    script
}

/// Admin grid pricing (TC-9b): the legacy `/ui/admin/grid-pricing` page -
/// read-only Galaxy pricing oracle snapshot form/table plus the fee-split
/// strip (Galaxy §1.2). Enterprise-gated like the legacy admin route;
/// reads stay open exactly as axum, there are no writes to guard.
#[cfg(feature = "enterprise")]
#[page("/admin/grid-pricing")]
async fn admin_grid_pricing(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head><title>("Grid pricing")</title>(chrome_head())</head>
            <body>
                (chrome_bar())
                <h1>("Grid pricing")</h1>
                <p>
                    ("Read-only Galaxy pricing oracle snapshot. Configure L2 fallback via ")
                    <code>("POOLAI_GALAXY_PRICING_FALLBACK_JSON")</code>
                    (" when providers are unavailable.")
                </p>
                <form id="grid-pricing-form" autocomplete="off">
                    <label for="grid-pricing-task">("Task profile")</label>
                    <input id="grid-pricing-task" type="text" name="task_profile" value="inference:text" required="required">
                    <label for="grid-pricing-model">("Model profile")</label>
                    <input id="grid-pricing-model" type="text" name="model_profile" value="default" required="required">
                    <label for="grid-pricing-unit">("Unit key")</label>
                    <select id="grid-pricing-unit" name="unit_key">
                        <option value="inference_blended_token">("inference_blended_token")</option>
                        <option value="inference_input_token">("inference_input_token")</option>
                        <option value="inference_output_token">("inference_output_token")</option>
                        <option value="gpu_second">("gpu_second")</option>
                        <option value="job_flat">("job_flat")</option>
                    </select>
                    <button type="submit" id="grid-pricing-fetch-btn">("Fetch snapshot")</button>
                </form>
                <div id="grid-pricing-panel"></div>
                <h2>("Fee split (Galaxy §1.2)")</h2>
                <p>
                    ("Read-only strip from ")
                    <code>("GET /api/v1/grid/fee-split-metrics")</code>
                    (" reconciled with ")
                    <code>("/metrics")</code>
                    (" (PH-S780…S781).")
                </p>
                <div id="grid-pricing-fee-split-strip">("Loading fee split metrics…")</div>
                <script>(RawScript(admin_grid_pricing_script()))</script>
            </body>
        </html>
    })
}

/// Updates & compatibility glue (TC-9b): the legacy admin updates-compat
/// page's four read-only metrics strips (edge verification PH-S1122…S1124,
/// prefetch PH-S750…S752, locality PH-S760…S762, governance PH-S790…S792),
/// each reconciled with its `/metrics` gauge like legacy. Read-only like
/// the legacy page: no writes, no procedure, reads keep the legacy
/// Bearer-if-present fetch. The legacy wasm strip renderers are gone
/// (TC-6; the page fell back to raw JSON text), so the metrics render as
/// key/value tables via `textContent` (D1 style), never `innerHTML` with
/// wire data, and the reconciled Prometheus gauge is appended as a row.
#[cfg(feature = "enterprise")]
fn admin_updates_compat_script() -> String {
    let mut script = wire_renderer_script().to_string();
    script.push_str(
        r#"
async function updatesCompatFetchJson(url) {
  const response = await fetch(url, { credentials: 'same-origin', headers: wireHeaders() });
  const text = await response.text();
  if (!response.ok) throw new Error('HTTP ' + response.status + ': ' + text);
  return JSON.parse(text);
}
async function updatesCompatPromGauge(name) {
  try {
    const response = await fetch('/metrics', { credentials: 'same-origin', headers: wireHeaders() });
    const promText = await response.text();
    const match = promText.match(new RegExp(name + '\\s+(\\d+)'));
    if (match) return parseInt(match[1], 10) || 0;
  } catch (_) {}
  return 0;
}
function updatesCompatStripTable(el, rows) {
  const table = document.createElement('table');
  const body = document.createElement('tbody');
  rows.forEach((row) => {
    const tr = document.createElement('tr');
    tr.appendChild(wireRowHeaderCell(row[0]));
    tr.appendChild(wireCell('td', row[1] === null || row[1] === undefined || row[1] === '' ? '—' : String(row[1])));
    body.appendChild(tr);
  });
  table.appendChild(body);
  el.innerHTML = '';
  el.appendChild(table);
}
async function loadUpdatesCompatStrip(id, url, gaugeName, extraUrl, extraKey) {
  const el = document.getElementById(id);
  if (!el) return;
  try {
    const data = await updatesCompatFetchJson(url).catch(() => ({}));
    const metrics = (data && data.metrics) || {};
    const rows = Object.keys(metrics).map((key) => [key, metrics[key]]);
    if (data && data.horizon_depth !== undefined) rows.push(['horizon_depth', data.horizon_depth]);
    if (extraUrl && extraKey) {
      const extra = await updatesCompatFetchJson(extraUrl).catch(() => ({}));
      const extraObj = (extra && extra[extraKey]) || {};
      Object.keys(extraObj).forEach((key) => rows.push([extraKey + '.' + key, extraObj[key]]));
    }
    if (gaugeName) {
      const gauge = await updatesCompatPromGauge(gaugeName);
      rows.push(['/metrics ' + gaugeName, gauge]);
    }
    if (!rows.length) {
      el.textContent = 'no metrics';
      return;
    }
    updatesCompatStripTable(el, rows);
  } catch (error) {
    el.textContent = 'Error loading metrics: ' + error;
  }
}
function loadUpdatesCompatEdgeVerificationStrip() {
  return loadUpdatesCompatStrip('updates-compat-edge-verification-strip', '/api/v1/grid/edge-verification-metrics', 'galaxy_fraud_proof_pending_total');
}
function loadUpdatesCompatPrefetchStrip() {
  return loadUpdatesCompatStrip('updates-compat-prefetch-strip', '/api/v1/grid/prefetch-metrics', 'galaxy_prefetch_pull_bytes_total');
}
function loadUpdatesCompatLocalityStrip() {
  return loadUpdatesCompatStrip('updates-compat-locality-strip', '/api/v1/grid/locality-metrics', 'galaxy_hot_promote_total');
}
function loadUpdatesCompatGovernanceStrip() {
  return loadUpdatesCompatStrip('updates-compat-governance-strip', '/api/v1/grid/governance-metrics', 'poolai_advisory_acknowledged_total', '/api/v1/grid/update-policy', 'policy');
}
loadUpdatesCompatEdgeVerificationStrip();
loadUpdatesCompatPrefetchStrip();
loadUpdatesCompatLocalityStrip();
loadUpdatesCompatGovernanceStrip();
"#,
    );
    script
}

/// Admin updates & compatibility (TC-9b): the legacy
/// `/ui/admin/updates-compat` page (PH-S93) - read-only Galaxy governance
/// pointers: protocol version, update policy env readout, signed
/// capability documents, the four metrics strips, verify-signed-release
/// quickstart and the protocol compatibility matrix link.
/// Enterprise-gated like the legacy admin route; reads stay open exactly
/// as axum, there are no writes to guard. Server values render escaped
/// (the legacy page interpolated the env manifest URL raw).
#[cfg(feature = "enterprise")]
#[page("/admin/updates-compat")]
async fn admin_updates_compat(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    use crate::grid::galaxy_capability_doc::{
        DEV_CAPABILITY_VERIFY_PK_HEX, ENV_CAPABILITY_VERIFY_PK_HEX,
    };
    use crate::grid::galaxy_update_policy::{
        release_manifest_url_from_env, update_policy_from_env, UpdatePolicyMode,
        ENV_RELEASE_MANIFEST_URL, ENV_UPDATE_POLICY,
    };
    use crate::grid::protocol_compat::{
        negotiate, CompatStatus, DEFAULT_COORDINATOR_PROTOCOL, MIN_COORDINATOR_VERSION_DOCS_URL,
    };
    let negotiation = negotiate(None);
    let coordinator_protocol = negotiation.coordinator_protocol_version;
    let (negotiation_status, negotiation_label) = match negotiation.status {
        CompatStatus::Accepted => ("accepted", "Accepted"),
        CompatStatus::UpgradeRequired => ("upgrade_required", "Upgrade required"),
        CompatStatus::Unsupported => ("unsupported", "Unsupported"),
    };
    let build_id = env!("CARGO_PKG_VERSION");
    let update_policy = match update_policy_from_env() {
        UpdatePolicyMode::Notify => "notify",
        UpdatePolicyMode::Auto => "auto",
        UpdatePolicyMode::Never => "never",
    };
    let manifest_url = release_manifest_url_from_env().unwrap_or_else(|| "—".to_string());
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head><title>("Updates & compatibility")</title>(chrome_head())</head>
            <body>
                (chrome_bar())
                <div id="updates-compat-panel">
                    <h1>("Updates & compatibility")</h1>
                    <p>("Read-only Galaxy governance pointers. Policy prose lives in docs — not duplicated here.")</p>
                    <h2>("Protocol version")</h2>
                    <p>
                        ("Coordinator wire baseline (PH-S65 ")
                        <code>("protocol_compat")</code>
                        ("). Workers send ")
                        <code>("protocol_version")</code>
                        (" on ")
                        <code>("POST /api/v1/discovery/register-remote")</code>
                        (".")
                    </p>
                    <table>
                        <tbody>
                            <tr>
                                <th scope="row">("Coordinator protocol")</th>
                                <td><code id="updates-compat-coordinator-protocol">(coordinator_protocol.as_str())</code></td>
                            </tr>
                            <tr>
                                <th scope="row">("Coordinator build")</th>
                                <td><code>(build_id)</code></td>
                            </tr>
                            <tr>
                                <th scope="row">("Env override")</th>
                                <td>
                                    <code>("POOLAI_COORDINATOR_PROTOCOL_VERSION")</code>
                                    (" (default ")
                                    (DEFAULT_COORDINATOR_PROTOCOL)
                                    (")")
                                </td>
                            </tr>
                            <tr>
                                <th scope="row">("Default negotiation (no worker version)")</th>
                                <td><span id="updates-compat-negotiation-status" data-status=(negotiation_status)>(negotiation_label)</span></td>
                            </tr>
                        </tbody>
                    </table>
                    <p>
                        ("Registration may return ")
                        <code>("compat_status")</code>
                        (" with HTTP 403/426 when the worker is outside the matrix window.")
                    </p>
                    <h2>("Update policy")</h2>
                    <p>("Runtime env readout for Galaxy §9.5 opt-in update policy (PH-S549). Policy prose lives in docs.")</p>
                    <table>
                        <tbody>
                            <tr>
                                <th scope="row">("Update policy")</th>
                                <td>
                                    <code id="updates-compat-policy-mode">(update_policy)</code>
                                    (" (")
                                    <code>(ENV_UPDATE_POLICY)</code>
                                    (")")
                                </td>
                            </tr>
                            <tr>
                                <th scope="row">("Release manifest URL")</th>
                                <td>
                                    <code id="updates-compat-manifest-url">(manifest_url.as_str())</code>
                                    (" (")
                                    <code>(ENV_RELEASE_MANIFEST_URL)</code>
                                    (")")
                                </td>
                            </tr>
                        </tbody>
                    </table>
                    <h2>("Signed capability documents")</h2>
                    <p>
                        ("Galaxy §6.6 — ")
                        <code>("telegram_edge")</code>
                        (" workers must send a signed ")
                        <code>("capability_document")</code>
                        (" on ")
                        <code>("POST /api/v1/discovery/register-remote")</code>
                        (" (PH-S740). Unsigned requests return HTTP 403 and increment ")
                        <code>("galaxy_capability_unsigned_rejected_total")</code>
                        (".")
                    </p>
                    <table>
                        <tbody>
                            <tr>
                                <th scope="row">("Dev verify public key")</th>
                                <td><code id="updates-compat-capability-pk">(DEV_CAPABILITY_VERIFY_PK_HEX)</code></td>
                            </tr>
                            <tr>
                                <th scope="row">("Env override")</th>
                                <td>
                                    <code>(ENV_CAPABILITY_VERIFY_PK_HEX)</code>
                                    (" (")
                                    <code>("POOLAI_CAPABILITY_VERIFY_KEY")</code>
                                    (" production alias)")
                                </td>
                            </tr>
                        </tbody>
                    </table>
                    <ul>
                        <li><a href="https://github.com/platinoff/poolAI/blob/main/docs/concept/POOLAI_GALAXY_GRID.md#66-untrusted-telegram_edge" target="_blank" rel="noopener noreferrer">("Galaxy §6.6 untrusted telegram_edge")</a></li>
                        <li><a href="https://github.com/platinoff/poolAI/blob/main/tests/fixtures/capability/dev_pubkey.hex" target="_blank" rel="noopener noreferrer">("Dev capability verify key fixture")</a></li>
                    </ul>
                    <h2>("Edge verification metrics")</h2>
                    <p>
                        ("Galaxy §6.6 — read-only strip from ")
                        <code>("GET /api/v1/grid/edge-verification-metrics")</code>
                        (" reconciled with ")
                        <code>("/metrics")</code>
                        (" (PH-S1122…S1124).")
                    </p>
                    <div id="updates-compat-edge-verification-strip">("Loading edge verification metrics…")</div>
                    <p><a href="https://github.com/platinoff/poolAI/blob/main/docs/concept/POOLAI_GALAXY_GRID.md#66-untrusted-telegram_edge" target="_blank" rel="noopener noreferrer">("Galaxy §6.6 edge verification")</a></p>
                    <h2>("Prefetch live pull metrics")</h2>
                    <p>
                        ("Galaxy §5.5 — read-only strip from ")
                        <code>("GET /api/v1/grid/prefetch-metrics")</code>
                        (" reconciled with ")
                        <code>("/metrics")</code>
                        (" (PH-S750…S752).")
                    </p>
                    <div id="updates-compat-prefetch-strip">("Loading prefetch metrics…")</div>
                    <p><a href="https://github.com/platinoff/poolAI/blob/main/docs/concept/POOLAI_GALAXY_GRID.md#55-task-driven-prefetch-ph-s61" target="_blank" rel="noopener noreferrer">("Galaxy §5.5 task-driven prefetch")</a></p>
                    <h2>("Locality / hot-tier metrics")</h2>
                    <p>
                        ("Galaxy §5.2–5.4 — read-only strip from ")
                        <code>("GET /api/v1/grid/locality-metrics")</code>
                        (" reconciled with ")
                        <code>("/metrics")</code>
                        (" (PH-S760…S762).")
                    </p>
                    <div id="updates-compat-locality-strip">("Loading locality metrics…")</div>
                    <p><a href="https://github.com/platinoff/poolAI/blob/main/docs/concept/POOLAI_GALAXY_GRID.md#52-locality-placement-ph-s61-canonical" target="_blank" rel="noopener noreferrer">("Galaxy §5.2 locality placement")</a></p>
                    <h2>("Governance ops metrics")</h2>
                    <p>
                        ("Galaxy §9.5–9.6 — read-only strip from ")
                        <code>("GET /api/v1/grid/governance-metrics")</code>
                        (" and ")
                        <code>("GET /api/v1/grid/update-policy")</code>
                        (" reconciled with ")
                        <code>("/metrics")</code>
                        (" (PH-S790…S792).")
                    </p>
                    <div id="updates-compat-governance-strip">("Loading governance metrics…")</div>
                    <p>
                        <a href="https://github.com/platinoff/poolAI/blob/main/docs/concept/POOLAI_GALAXY_GRID.md#95-opt-in-auto-update-policies" target="_blank" rel="noopener noreferrer">("Galaxy §9.5 update policy")</a>
                        (" · ")
                        <a href="https://github.com/platinoff/poolAI/blob/main/docs/concept/POOLAI_GALAXY_GRID.md#96-security-advisories-та-key-rotation" target="_blank" rel="noopener noreferrer">("Galaxy §9.6 advisories")</a>
                    </p>
                    <h2>("Verify signed release")</h2>
                    <p>
                        ("Operator quickstart — ")
                        <code>("poolai-verify-release")</code>
                        (" (PH-S66/S85). See SECURITY_HARDENING for the full checklist.")
                    </p>
                    <ul>
                        <li><a href="https://github.com/platinoff/poolAI/blob/main/docs/security/SECURITY_HARDENING.md" target="_blank" rel="noopener noreferrer">("SECURITY_HARDENING.md")</a></li>
                        <li><a href="https://github.com/platinoff/poolAI/blob/main/docs/security/SECURITY_HARDENING.md#operator-quickstart-verify-signed-release-ph-s71" target="_blank" rel="noopener noreferrer">("Verify-release quickstart (§ PH-S71)")</a></li>
                        <li><a href="https://github.com/platinoff/poolAI/blob/main/docs/development/RELEASE_MANIFEST_SAMPLE.md" target="_blank" rel="noopener noreferrer">("RELEASE_MANIFEST_SAMPLE.md")</a></li>
                        <li><a href="https://github.com/platinoff/poolAI/blob/main/tests/fixtures/release/dev/README.md" target="_blank" rel="noopener noreferrer">("Dev fixtures README")</a></li>
                    </ul>
                    <pre id="updates-compat-verify-cmd" tabindex="0"><code>("cargo run --bin poolai-verify-release -- \\\n  --manifest tests/fixtures/release/dev/release-manifest.json \\\n  --signature tests/fixtures/release/dev/release-manifest.json.sig \\\n  --trust-root tests/fixtures/release/dev/maintainer_keys.json")</code></pre>
                    <h2>("Protocol compatibility matrix")</h2>
                    <p>
                        ("Canonical compat matrix and negotiation rules — Galaxy §9.3. Implementation: ")
                        <code>("src/grid/protocol_compat.rs")</code>
                        (".")
                    </p>
                    <p><a href=(MIN_COORDINATOR_VERSION_DOCS_URL) target="_blank" rel="noopener noreferrer">("Galaxy §9.3 compat matrix (docs)")</a></p>
                </div>
                <script>(RawScript(admin_updates_compat_script()))</script>
            </body>
        </html>
    })
}

/// Topology glue (TC-9b): the legacy admin topology page's stats strip,
/// cluster graph (the repo-owned `topology_graph.js` paint, verbatim),
/// nodes overview and latency matrix tables, latency heatmap and the node
/// resources detail, refreshed manually and live over the metrics
/// WebSocket (`subscribe_topology`, 1s→30s reconnect backoff) exactly like
/// legacy - there is no polling interval. Read-only like legacy: no
/// writes, so no procedures and no invented permission bar; reads keep the
/// Bearer-if-present fetch. Cells render via `textContent` (D1 style),
/// never `innerHTML` with wire data; the one `innerHTML` left is the
/// server-rendered `heatmap_html` from the graph layout, as in legacy.
/// The wasm stats-strip renderer is gone (TC-6, the strip rendered empty),
/// so the strip is a key/value table; the load/latency/timestamp
/// formatters mirror `admin_ui_helpers.js` (the TC-6 JS fallback).
#[cfg(feature = "enterprise")]
fn admin_topology_script() -> String {
    let mut script = wire_renderer_script().to_string();
    script.push_str(
        r#"
let topologyNodesCache = {};
let topologyLatencyCache = {};
let topologyWs = null;
let topologyWsRetryMs = 1000;
const topologyWsMaxRetryMs = 30000;
function topologySetStatus(text) {
  const status = document.getElementById('topology-status');
  if (status) status.textContent = text;
}
function formatLoadFraction(x) {
  const n = Number(x);
  if (!isFinite(n)) return '-';
  return (n * 100).toFixed(1) + '%';
}
function formatLatencyMs(latency) {
  const n = Number(latency);
  if (!isFinite(n)) return latency + ' ms';
  return n.toFixed(2) + ' ms';
}
function formatTopologyTimestamp(iso) {
  const s = iso == null ? '' : String(iso).trim();
  if (!s) return '-';
  const d = new Date(s);
  if (isNaN(d.getTime())) return '-';
  const pad = (n) => String(n).padStart(2, '0');
  return d.getUTCFullYear() + '-' + pad(d.getUTCMonth() + 1) + '-' + pad(d.getUTCDate())
    + ' ' + pad(d.getUTCHours()) + ':' + pad(d.getUTCMinutes()) + ':' + pad(d.getUTCSeconds())
    + ' UTC';
}
async function topologyFetchJson(url) {
  const response = await fetch(url, { credentials: 'same-origin', headers: wireHeaders() });
  const text = await response.text();
  if (!response.ok) throw new Error('HTTP ' + response.status + ': ' + text);
  return JSON.parse(text);
}
function topologyRenderStatsStrip(summary) {
  const el = document.getElementById('topology-stats-strip');
  if (!el) return;
  el.innerHTML = '';
  const table = document.createElement('table');
  table.setAttribute('aria-label', 'Topology stats');
  const body = document.createElement('tbody');
  [
    ['Nodes', String(summary.node_count || 0)],
    ['Latency measurements', String(summary.latency_measurements || 0)],
    ['Last updated', formatTopologyTimestamp(summary.last_updated || '')],
  ].forEach((row) => {
    const tr = document.createElement('tr');
    tr.appendChild(wireRowHeaderCell(row[0]));
    tr.appendChild(wireCell('td', row[1]));
    body.appendChild(tr);
  });
  table.appendChild(body);
  el.appendChild(table);
}
function topologyRenderNodes() {
  const tbody = document.getElementById('topology-nodes-tbody');
  if (!tbody) return;
  tbody.innerHTML = '';
  const entries = Object.entries(topologyNodesCache);
  if (!entries.length) {
    const tr = document.createElement('tr');
    const td = wireCell('td', 'No nodes found');
    td.setAttribute('colspan', '5');
    tr.appendChild(td);
    tbody.appendChild(tr);
    return;
  }
  entries.forEach((entry) => {
    const nodeId = entry[0];
    const node = entry[1] || {};
    const tr = document.createElement('tr');
    tr.appendChild(wireCell('td', nodeId));
    tr.appendChild(wireCell('td',
      String(node.available_gpu_memory_mb ?? 0) + ' / ' + String(node.total_gpu_memory_mb ?? 0) + ' MB'));
    tr.appendChild(wireCell('td',
      String(node.available_cpu_cores ?? 0) + ' / ' + String(node.total_cpu_cores ?? 0)));
    tr.appendChild(wireCell('td', formatLoadFraction(node.current_load)));
    const actions = document.createElement('td');
    const btn = document.createElement('button');
    btn.type = 'button';
    btn.textContent = 'View Details';
    btn.setAttribute('data-topology-node', nodeId);
    btn.setAttribute('aria-label', 'View Details ' + nodeId);
    actions.appendChild(btn);
    tr.appendChild(actions);
    tbody.appendChild(tr);
  });
}
function topologyRenderLatency() {
  const tbody = document.getElementById('topology-latency-tbody');
  if (!tbody) return;
  tbody.innerHTML = '';
  const entries = Object.entries(topologyLatencyCache);
  if (!entries.length) {
    const tr = document.createElement('tr');
    const td = wireCell('td', 'No latency measurements available');
    td.setAttribute('colspan', '3');
    tr.appendChild(td);
    tbody.appendChild(tr);
    return;
  }
  entries.forEach((entry) => {
    const parts = entry[0].split(':');
    const tr = document.createElement('tr');
    tr.appendChild(wireCell('td', parts[0] || ''));
    tr.appendChild(wireCell('td', parts[1] || ''));
    tr.appendChild(wireCell('td', formatLatencyMs(entry[1])));
    tbody.appendChild(tr);
  });
}
function applyTopologyLiveUpdate(data) {
  if (!data) return;
  topologyRenderStatsStrip({
    node_count: data.node_count || 0,
    latency_measurements: data.latency_measurements || 0,
    last_updated: data.last_updated || '',
  });
  topologyNodesCache = data.nodes || {};
  topologyLatencyCache = data.latency_matrix || {};
  topologyRenderNodes();
  topologyRenderLatency();
  renderTopologyVisualizations();
}
function topologyWsUrl() {
  const token = localStorage.getItem('poolai_token');
  if (!token) return null;
  const proto = location.protocol === 'https:' ? 'wss:' : 'ws:';
  return proto + '//' + location.host + '/api/v1/ws/metrics?token=' + encodeURIComponent(token);
}
function connectTopologyWebSocket() {
  const url = topologyWsUrl();
  if (!url) return;
  if (topologyWs && (topologyWs.readyState === WebSocket.OPEN
      || topologyWs.readyState === WebSocket.CONNECTING)) {
    return;
  }
  try {
    topologyWs = new WebSocket(url);
  } catch (err) {
    console.warn('Topology WebSocket connect failed:', err);
    scheduleTopologyWsReconnect();
    return;
  }
  topologyWs.onopen = function () {
    topologyWsRetryMs = 1000;
    topologyWs.send(JSON.stringify({
      message_type: 'subscribe_topology',
      data: {},
      timestamp: Math.floor(Date.now() / 1000),
    }));
  };
  topologyWs.onmessage = function (event) {
    try {
      const msg = JSON.parse(event.data);
      if (msg && msg.message_type === 'topology_update') {
        applyTopologyLiveUpdate(msg.data);
      }
    } catch (err) {
      console.warn('Topology WebSocket message parse error:', err);
    }
  };
  topologyWs.onclose = function () {
    topologyWs = null;
    scheduleTopologyWsReconnect();
  };
  topologyWs.onerror = function () {
    if (topologyWs) topologyWs.close();
  };
}
function scheduleTopologyWsReconnect() {
  setTimeout(function () {
    connectTopologyWebSocket();
  }, topologyWsRetryMs);
  topologyWsRetryMs = Math.min(topologyWsMaxRetryMs, topologyWsRetryMs * 2);
}
async function loadTopology() {
  try {
    const data = await topologyFetchJson('/api/v1/topology');
    topologyRenderStatsStrip({
      node_count: data.node_count || 0,
      latency_measurements: data.latency_measurements || 0,
      last_updated: data.last_updated || '',
    });
    await loadTopologyNodes();
    await loadLatencyMatrix();
    renderTopologyVisualizations();
  } catch (error) {
    console.error('Error loading topology:', error);
    topologySetStatus('Error loading topology: ' + error.message);
  }
}
async function loadTopologyNodes() {
  try {
    const data = await topologyFetchJson('/api/v1/topology/nodes');
    topologyNodesCache = data.nodes || {};
    topologyRenderNodes();
  } catch (error) {
    console.error('Error loading nodes:', error);
    const tbody = document.getElementById('topology-nodes-tbody');
    if (tbody) {
      tbody.innerHTML = '';
      const tr = document.createElement('tr');
      const td = wireCell('td', 'Error loading nodes');
      td.setAttribute('colspan', '5');
      tr.appendChild(td);
      tbody.appendChild(tr);
    }
  }
}
async function loadLatencyMatrix() {
  try {
    const data = await topologyFetchJson('/api/v1/topology/latency');
    topologyLatencyCache = data.latency_matrix || {};
    topologyRenderLatency();
  } catch (error) {
    console.error('Error loading latency matrix:', error);
    const tbody = document.getElementById('topology-latency-tbody');
    if (tbody) {
      tbody.innerHTML = '';
      const tr = document.createElement('tr');
      const td = wireCell('td', 'Error loading latency matrix');
      td.setAttribute('colspan', '3');
      tr.appendChild(td);
      tbody.appendChild(tr);
    }
  }
}
async function fetchTopologyGraphLayout() {
  const wrap = document.getElementById('topology-graph-wrap');
  const width = wrap ? Math.max(320, wrap.clientWidth - 32) : 640;
  return topologyFetchJson(
    '/api/v1/topology/graph?width=' + encodeURIComponent(width) + '&height=360');
}
async function renderTopologyVisualizations() {
  if (typeof PoolAiTopologyGraph === 'undefined') return;
  const svg = document.getElementById('topology-graph-svg');
  const heatmap = document.getElementById('topology-latency-heatmap');
  try {
    const layout = await fetchTopologyGraphLayout();
    PoolAiTopologyGraph.renderLayout(svg, layout, {
      graphTitle: 'Cluster topology graph',
      emptyLabel: 'No nodes found',
      onNodeClick: function (nodeId) { viewNodeResources(nodeId); },
    });
    if (layout.heatmap_html) {
      // Server-rendered Rust HTML from the graph layout, as in legacy.
      heatmap.innerHTML = layout.heatmap_html;
    } else if (!Object.keys(topologyNodesCache).length) {
      heatmap.innerHTML = '';
      heatmap.appendChild(wireCell('p', 'No nodes found'));
    } else {
      heatmap.innerHTML = '';
    }
  } catch (error) {
    console.error('Error rendering topology graph:', error);
  }
}
async function viewNodeResources(nodeId) {
  try {
    const node = await topologyFetchJson(
      '/api/v1/topology/nodes/' + encodeURIComponent(nodeId));
    const el = document.getElementById('topology-node-detail');
    if (!el) return;
    el.innerHTML = '';
    el.appendChild(wireCell('h3', 'Node Resources: ' + nodeId));
    const table = document.createElement('table');
    table.setAttribute('aria-label', 'Node resources');
    const body = document.createElement('tbody');
    [
      ['GPU Memory:', String(node.available_gpu_memory_mb ?? 0)
        + ' / ' + String(node.total_gpu_memory_mb ?? 0) + ' MB'],
      ['CPU Cores:', String(node.available_cpu_cores ?? 0)
        + ' / ' + String(node.total_cpu_cores ?? 0)],
      ['System Memory:', String(node.available_memory_mb ?? 0)
        + ' / ' + String(node.total_memory_mb ?? 0) + ' MB'],
      ['Current Load:', formatLoadFraction(node.current_load)],
    ].forEach((row) => {
      const tr = document.createElement('tr');
      tr.appendChild(wireRowHeaderCell(row[0]));
      tr.appendChild(wireCell('td', row[1]));
      body.appendChild(tr);
    });
    table.appendChild(body);
    el.appendChild(table);
  } catch (error) {
    topologySetStatus('Error loading node resources: ' + error.message);
  }
}
document.getElementById('topology-refresh').addEventListener('click', () => {
  loadTopology();
  topologySetStatus('Topology refresh initiated');
});
document.getElementById('topology-nodes-tbody').addEventListener('click', (event) => {
  const target = event.target;
  if (!target || typeof target.getAttribute !== 'function') return;
  const nodeId = target.getAttribute('data-topology-node');
  if (nodeId) viewNodeResources(nodeId);
});
"#,
    );
    // The repo-owned SVG paint, verbatim like the legacy page embedded it.
    script.push_str(include_str!("topology_graph.js"));
    script.push_str("\nloadTopology();\nconnectTopologyWebSocket();\n");
    script
}

/// Admin topology (TC-9b): the legacy `/ui/admin/topology` page - network
/// topology stats, cluster graph, nodes overview, latency heatmap and
/// matrix, node resources detail and live WebSocket updates. Enterprise-
/// gated like the legacy admin route; read-only, no permission bar, the
/// reads keep the Bearer-if-present fetch exactly as axum.
#[cfg(feature = "enterprise")]
#[page("/admin/topology")]
async fn admin_topology(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head><title>("Topology")</title>(chrome_head())</head>
            <body>
                (chrome_bar())
                <h1>("Network Topology")</h1>
                <p>("View network topology, latency matrix, and node resources.")</p>
                <div id="topology-stats-strip" aria-live="polite"></div>
                <h2>("Cluster Graph")</h2>
                <button type="button" id="topology-refresh">("Refresh")</button>
                <div id="topology-graph-wrap">
                    <svg id="topology-graph-svg" role="img" aria-labelledby="topology-graph-title" xmlns="http://www.w3.org/2000/svg">
                        <title id="topology-graph-title">("Cluster topology graph")</title>
                    </svg>
                    <div id="topology-graph-legend">
                        ("Edge color: lower latency (greener) → higher (warmer). Node size: load.")
                    </div>
                </div>
                <h2>("Topology Overview")</h2>
                <div id="topology-nodes-list">
                    <table aria-label="Topology overview">
                        <thead>
                            <tr>
                                <th scope="col">("Node ID")</th>
                                <th scope="col">("Available GPU Memory")</th>
                                <th scope="col">("Available CPU Cores")</th>
                                <th scope="col">("Current Load")</th>
                                <th scope="col">("Actions")</th>
                            </tr>
                        </thead>
                        <tbody id="topology-nodes-tbody">
                            <tr><td colspan="5">("Loading…")</td></tr>
                        </tbody>
                    </table>
                </div>
                <div id="topology-node-detail"></div>
                <h2>("Latency Heatmap")</h2>
                <div id="topology-latency-heatmap">
                    <p>("Loading…")</p>
                </div>
                <h2>("Latency Matrix")</h2>
                <div id="topology-latency-matrix">
                    <table aria-label="Latency matrix">
                        <thead>
                            <tr>
                                <th scope="col">("From Node")</th>
                                <th scope="col">("To Node")</th>
                                <th scope="col">("Latency (ms)")</th>
                            </tr>
                        </thead>
                        <tbody id="topology-latency-tbody">
                            <tr><td colspan="3">("Loading…")</td></tr>
                        </tbody>
                    </table>
                </div>
                <p id="topology-status" role="status"></p>
                <script>(RawScript(admin_topology_script()))</script>
            </body>
        </html>
    })
}

/// Users glue (TC-9b): the legacy admin users page's table (Username / Role /
/// Status / Created / Actions), create and edit forms (inline instead of the
/// legacy modals) and delete confirm, loaded once and after every write like
/// legacy - there is no polling interval. Create goes through the existing
/// guarded `user_create` procedure (`admin:all`, the axum bar); there is no
/// Topcoat update/delete procedure and none is invented here, so edit and
/// delete keep calling the existing guarded axum endpoints
/// (`PUT`/`DELETE /api/v1/users/{id}`, auth middleware + `admin:all` in the
/// handler, exactly the legacy bar) with the Bearer token. Reads keep the
/// legacy Bearer-if-present fetch (`GET /api/v1/users[/{id}]` is open in
/// axum). The page mirrors the legacy `isAdmin()` gate role-aware
/// (`poolai_role`), so a non-admin never sees active writes; the server bar
/// stays in the procedure and the axum handlers. Cells render via
/// `textContent` (D1 style), never `innerHTML` with wire data.
#[cfg(feature = "enterprise")]
fn admin_users_script() -> String {
    let mut script = wire_renderer_script().to_string();
    script.push_str(
        r#"
function usersSetStatus(text) {
  const status = document.getElementById('users-status');
  if (status) status.textContent = text;
}
function usersIsAdmin() {
  const role = String(localStorage.getItem('poolai_role') || '').toLowerCase();
  return role === 'admin';
}
function usersWriteGuard() {
  if (usersIsAdmin()) return true;
  usersSetStatus('Insufficient permissions. Admin role required.');
  return false;
}
function applyUsersRoleAwareness() {
  const allowed = usersIsAdmin();
  document.querySelectorAll('[data-users-write]').forEach((el) => {
    el.disabled = !allowed;
  });
  const hint = document.getElementById('users-write-hint');
  if (hint) {
    hint.textContent = allowed
      ? 'Signed in as admin: user writes allowed (admin:all).'
      : 'Read-only: sign in as admin to create, edit or delete users.';
  }
}
async function usersFetchJson(url, options) {
  const opts = options || {};
  opts.credentials = 'same-origin';
  opts.headers = wireHeaders(opts.headers || {});
  const response = await fetch(url, opts);
  const text = await response.text();
  if (!response.ok) throw new Error('HTTP ' + response.status + ': ' + text);
  return text ? JSON.parse(text) : null;
}
function usersRender(users) {
  const tbody = document.getElementById('users-tbody');
  if (!tbody) return;
  tbody.innerHTML = '';
  if (!users || !users.length) {
    const tr = document.createElement('tr');
    const td = wireCell('td', 'No users found');
    td.setAttribute('colspan', '5');
    tr.appendChild(td);
    tbody.appendChild(tr);
    return;
  }
  users.forEach((user) => {
    const tr = document.createElement('tr');
    tr.appendChild(wireCell('td', user.username || user.id || ''));
    tr.appendChild(wireCell('td', user.role || 'Viewer'));
    tr.appendChild(wireCell('td', user.active !== false ? 'Active' : 'Inactive'));
    tr.appendChild(wireCell('td',
      user.created_at ? new Date(user.created_at).toLocaleDateString() : 'N/A'));
    const actions = document.createElement('td');
    const edit = document.createElement('button');
    edit.type = 'button';
    edit.textContent = 'Edit';
    edit.setAttribute('data-user-edit', user.id || '');
    edit.setAttribute('data-users-write', 'data-users-write');
    edit.setAttribute('aria-label', 'Edit ' + (user.username || user.id || ''));
    actions.appendChild(edit);
    const del = document.createElement('button');
    del.type = 'button';
    del.textContent = 'Delete';
    del.setAttribute('data-user-delete', user.id || '');
    del.setAttribute('data-users-write', 'data-users-write');
    del.setAttribute('aria-label', 'Delete ' + (user.username || user.id || ''));
    actions.appendChild(del);
    tr.appendChild(actions);
    tbody.appendChild(tr);
  });
  applyUsersRoleAwareness();
}
async function loadUsers() {
  try {
    const users = await usersFetchJson('/api/v1/users');
    usersRender(users);
  } catch (error) {
    usersSetStatus('Error loading users: ' + error.message);
  }
}
async function editUser(id) {
  if (!usersWriteGuard()) return;
  try {
    const user = await usersFetchJson('/api/v1/users/' + encodeURIComponent(id));
    document.getElementById('edit-user-id').value = user.id || '';
    document.getElementById('edit-user-username').value = user.username || '';
    document.getElementById('edit-user-role').value = user.role || 'Viewer';
    document.getElementById('edit-user-active').checked = user.active !== false;
    document.getElementById('edit-user-password').value = '';
    usersSetStatus('Editing user ' + (user.username || user.id || '') + '.');
  } catch (error) {
    usersSetStatus('Error loading user for edit: ' + error.message);
  }
}
async function deleteUser(id) {
  if (!confirm(poolaiPageText('Are you sure you want to delete this user? This action cannot be undone.'))) {
    return;
  }
  if (!usersWriteGuard()) return;
  try {
    await usersFetchJson('/api/v1/users/' + encodeURIComponent(id), { method: 'DELETE' });
    usersSetStatus('User deleted successfully');
    loadUsers();
  } catch (error) {
    usersSetStatus('Error deleting user: ' + error.message);
  }
}
document.getElementById('user-create-form').addEventListener('submit', async (event) => {
  event.preventDefault();
  if (!usersWriteGuard()) return;
  const args = [
    document.getElementById('user-username').value,
    document.getElementById('user-password').value,
    document.getElementById('user-role').value,
  ];
  try {
    const response = await fetch('/api/topcoat/users/create', {
      method: 'POST',
      credentials: 'same-origin',
      headers: wireHeaders({ 'content-type': 'application/json' }),
      body: JSON.stringify(args),
    });
    const text = await response.text();
    if (!response.ok) throw new Error('HTTP ' + response.status + ': ' + text);
    usersSetStatus('User created successfully');
    event.target.reset();
    loadUsers();
  } catch (error) {
    usersSetStatus('Error: ' + error.message);
  }
});
document.getElementById('user-edit-form').addEventListener('submit', async (event) => {
  event.preventDefault();
  if (!usersWriteGuard()) return;
  const id = document.getElementById('edit-user-id').value;
  if (!id) {
    usersSetStatus('Pick a user with Edit first.');
    return;
  }
  const payload = {
    username: document.getElementById('edit-user-username').value,
    role: document.getElementById('edit-user-role').value,
    active: document.getElementById('edit-user-active').checked,
  };
  const password = document.getElementById('edit-user-password').value;
  if (password) {
    payload.password = password;
  }
  try {
    await usersFetchJson('/api/v1/users/' + encodeURIComponent(id), {
      method: 'PUT',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify(payload),
    });
    usersSetStatus('User updated successfully');
    if (payload.username === 'admin' && password) {
      try {
        localStorage.removeItem('poolai_bootstrap_admin_show');
        localStorage.setItem('poolai_bootstrap_admin_ack', '1');
      } catch (e) {}
      var bh = document.getElementById('poolai-bootstrap-banner-host');
      if (bh) {
        bh.setAttribute('hidden', '');
        bh.innerHTML = '';
      }
    }
    event.target.reset();
    loadUsers();
  } catch (error) {
    usersSetStatus('Error: ' + error.message);
  }
});
document.getElementById('users-tbody').addEventListener('click', (event) => {
  const target = event.target;
  if (!target || typeof target.getAttribute !== 'function') return;
  const editId = target.getAttribute('data-user-edit');
  if (editId) {
    editUser(editId);
    return;
  }
  const deleteId = target.getAttribute('data-user-delete');
  if (deleteId) deleteUser(deleteId);
});
applyUsersRoleAwareness();
loadUsers();
"#,
    );
    script
}

/// Admin users (TC-9b): the legacy `/ui/admin/users` page - user table with
/// role/status/created columns and Edit/Delete row actions, create form
/// (username/password/role) and edit form (username, optional new password,
/// role, active). Enterprise-gated like the legacy admin route; create uses
/// the existing guarded `user_create` procedure, edit/delete keep the
/// guarded axum endpoints (no new procedure invented).
#[cfg(feature = "enterprise")]
#[page("/admin/users")]
async fn admin_users(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head><title>("User Management")</title>(chrome_head())</head>
            <body>
                (chrome_bar())
                <h1>("User Management")</h1>
                <p id="users-write-hint" role="status"></p>
                <h2>("Users")</h2>
                <div id="users-list">
                    <table aria-label="Users">
                        <thead>
                            <tr>
                                <th scope="col">("Username")</th>
                                <th scope="col">("Role")</th>
                                <th scope="col">("Status")</th>
                                <th scope="col">("Created")</th>
                                <th scope="col">("Actions")</th>
                            </tr>
                        </thead>
                        <tbody id="users-tbody">
                            <tr><td colspan="5">("Loading users…")</td></tr>
                        </tbody>
                    </table>
                </div>
                <form id="user-create-form">
                    <h2>("Create New User")</h2>
                    <label for="user-username">("Username")</label>
                    <input id="user-username" type="text" required="required" autocomplete="username" placeholder="newuser">
                    <label for="user-password">("Password")</label>
                    <input id="user-password" type="password" required="required" autocomplete="new-password" placeholder="Enter password">
                    <label for="user-role">("Role")</label>
                    <select id="user-role" required="required">
                        <option value="Admin">("Admin")</option>
                        <option value="Operator">("Operator")</option>
                        <option value="Viewer" selected="selected">("Viewer")</option>
                    </select>
                    <button type="submit" data-users-write="data-users-write">("Create User")</button>
                </form>
                <form id="user-edit-form">
                    <h2>("Edit User")</h2>
                    <input id="edit-user-id" type="hidden">
                    <label for="edit-user-username">("Username")</label>
                    <input id="edit-user-username" type="text" required="required" autocomplete="username">
                    <label for="edit-user-password">("New Password (leave empty to keep current)")</label>
                    <input id="edit-user-password" type="password" autocomplete="new-password" placeholder="Enter new password">
                    <label for="edit-user-role">("Role")</label>
                    <select id="edit-user-role" required="required">
                        <option value="Admin">("Admin")</option>
                        <option value="Operator">("Operator")</option>
                        <option value="Viewer">("Viewer")</option>
                    </select>
                    <label for="edit-user-active">
                        <input id="edit-user-active" type="checkbox">
                        ("Active")
                    </label>
                    <button type="submit" data-users-write="data-users-write">("Save Changes")</button>
                </form>
                <p id="users-status" role="status"></p>
                <script>(RawScript(admin_users_script()))</script>
            </body>
        </html>
    })
}

/// Config glue (TC-9b): the legacy admin config page's six tabs (General /
/// Performance / GPU / Security / Monitoring / Health), each loading
/// `GET /api/v1/config` and rendering its form with the legacy field ids,
/// names, defaults and ranges; there is no polling interval, like legacy.
/// Save re-fetches the current config, merges the tab's fields into it
/// exactly like legacy (including the `system.version` fallback and
/// `cert_path`/`key_path` nulls) and writes the whole document back. There
/// is no Topcoat config procedure and none is invented here, so the write
/// keeps calling the existing guarded axum endpoint
/// (`PUT /api/v1/config`, auth middleware + `admin:all` in the handler,
/// exactly the legacy bar) with the Bearer <redacted> The read is open in
/// axum, so it keeps the legacy Bearer-if-present fetch. The page mirrors
/// the legacy admin gate role-aware (`poolai_role`), so a non-admin never
/// sees active writes; the server bar stays in the axum handler. Form
/// values are set as DOM properties and labels via `textContent` (D1
/// style), never `innerHTML` with wire data.
#[cfg(feature = "enterprise")]
fn admin_config_script() -> String {
    let mut script = wire_renderer_script().to_string();
    script.push_str(
        r#"
function configSetStatus(text) {
  const status = document.getElementById('config-status');
  if (status) status.textContent = text;
}
function configIsAdmin() {
  const role = String(localStorage.getItem('poolai_role') || '').toLowerCase();
  return role === 'admin';
}
function configWriteGuard() {
  if (configIsAdmin()) return true;
  configSetStatus('Insufficient permissions. Admin role required.');
  return false;
}
function applyConfigRoleAwareness() {
  const allowed = configIsAdmin();
  document.querySelectorAll('[data-config-write]').forEach((el) => {
    el.disabled = !allowed;
  });
  const hint = document.getElementById('config-write-hint');
  if (hint) {
    hint.textContent = allowed
      ? 'Signed in as admin: configuration writes allowed (admin:all).'
      : 'Read-only: sign in as admin to save configuration.';
  }
}
async function configFetchJson(url, options) {
  const opts = options || {};
  opts.credentials = 'same-origin';
  opts.headers = wireHeaders(opts.headers || {});
  const response = await fetch(url, opts);
  const text = await response.text();
  if (!response.ok) throw new Error('HTTP ' + response.status + ': ' + text);
  return text ? JSON.parse(text) : null;
}
function configField(form, spec) {
  const group = document.createElement('div');
  group.className = 'form-group';
  const label = document.createElement('label');
  label.htmlFor = spec.id;
  const input = document.createElement(spec.type === 'select' ? 'select' : 'input');
  input.id = spec.id;
  input.name = spec.name;
  if (spec.type === 'select') {
    spec.options.forEach((option) => {
      const el = document.createElement('option');
      el.value = option.value;
      el.textContent = option.label;
      if (option.value === spec.value) el.selected = true;
      input.appendChild(el);
    });
  } else {
    input.type = spec.type;
    if (spec.type === 'checkbox') {
      input.checked = !!spec.value;
    } else {
      input.value = spec.value;
    }
    if (spec.min !== undefined) input.min = spec.min;
    if (spec.max !== undefined) input.max = spec.max;
    if (spec.step !== undefined) input.step = spec.step;
  }
  if (spec.required) {
    input.required = true;
    input.setAttribute('aria-required', 'true');
  }
  if (spec.type === 'checkbox') {
    label.appendChild(input);
    label.appendChild(document.createTextNode(' ' + spec.label));
    group.appendChild(label);
  } else {
    label.textContent = spec.label;
    group.appendChild(label);
    group.appendChild(input);
  }
  if (spec.hint) {
    const hint = document.createElement('small');
    hint.className = 'form-hint';
    hint.textContent = spec.hint;
    group.appendChild(hint);
  }
  form.appendChild(group);
}
function configForm(tabName, formId, fields) {
  const el = document.getElementById('config-content');
  if (!el) return;
  el.innerHTML = '';
  const form = document.createElement('form');
  form.id = formId;
  form.addEventListener('submit', (event) => handleSaveConfig(event, tabName));
  fields.forEach((spec) => configField(form, spec));
  const button = document.createElement('button');
  button.type = 'submit';
  button.className = 'btn btn-primary';
  button.setAttribute('data-config-write', 'data-config-write');
  button.textContent = 'Save Configuration';
  form.appendChild(button);
  el.appendChild(form);
  applyConfigRoleAwareness();
}
function renderGeneralConfig(config) {
  configForm('general', 'generalConfigForm', [
    { id: 'configName', name: 'name', label: 'System Name', type: 'text',
      value: (config.system && config.system.name) || '', required: true },
    { id: 'configLogLevel', name: 'log_level', label: 'Log Level', type: 'select',
      value: (config.system && config.system.log_level) || 'info', required: true,
      options: [
        { value: 'trace', label: 'Trace' },
        { value: 'debug', label: 'Debug' },
        { value: 'info', label: 'Info' },
        { value: 'warn', label: 'Warn' },
        { value: 'error', label: 'Error' },
      ] },
    { id: 'configMaxWorkers', name: 'max_workers', label: 'Max Workers', type: 'number',
      value: (config.system && config.system.max_workers) || 16, min: 1, max: 1024, required: true },
    { id: 'configQueueSize', name: 'queue_size', label: 'Queue Size', type: 'number',
      value: (config.system && config.system.queue_size) || 2000, min: 1, max: 100000, required: true },
    { id: 'configMetricsInterval', name: 'metrics_interval', label: 'Metrics Interval (seconds)',
      type: 'number', value: (config.system && config.system.metrics_interval) || 10,
      min: 1, max: 3600, required: true },
  ]);
}
function renderPerformanceConfig(config) {
  configForm('performance', 'performanceConfigForm', [
    { id: 'configPoolMaxWorkers', name: 'max_workers', label: 'Pool Max Workers', type: 'number',
      value: (config.pool && config.pool.max_workers) || 16, min: 1, max: 1024, required: true },
    { id: 'configPoolQueueSize', name: 'queue_size', label: 'Pool Queue Size', type: 'number',
      value: (config.pool && config.pool.queue_size) || 2000, min: 1, max: 100000, required: true },
    { id: 'configPoolAutoScaling', name: 'auto_scaling', label: 'Auto Scaling', type: 'checkbox',
      value: !!(config.pool && config.pool.auto_scaling) },
    { id: 'configPoolScalingThreshold', name: 'scaling_threshold', label: 'Scaling Threshold (0.0-1.0)',
      type: 'number', value: (config.pool && config.pool.scaling_threshold) || 0.8,
      min: 0, max: 1, step: 0.1, required: true },
    { id: 'configPoolRequestTimeout', name: 'request_timeout', label: 'Request Timeout (seconds)',
      type: 'number', value: (config.pool && config.pool.request_timeout) || 30,
      min: 1, max: 3600, required: true },
  ]);
}
function renderSecurityConfig(config) {
  configForm('security', 'securityConfigForm', [
    { id: 'configHttpsEnabled', name: 'enabled', label: 'Enable HTTPS', type: 'checkbox',
      value: !!(config.https && config.https.enabled) },
    { id: 'configHttpsCertPath', name: 'cert_path', label: 'Certificate Path', type: 'text',
      value: (config.https && config.https.cert_path) || '' },
    { id: 'configHttpsKeyPath', name: 'key_path', label: 'Key Path', type: 'text',
      value: (config.https && config.https.key_path) || '' },
  ]);
}
function renderMonitoringConfig(config) {
  configForm('monitoring', 'monitoringConfigForm', [
    { id: 'configMetricsIntervalMon', name: 'metrics_interval', label: 'Metrics Interval (seconds)',
      type: 'number', value: (config.monitoring && config.monitoring.metrics_interval) || 10,
      min: 1, max: 3600, required: true },
    { id: 'configAlertThreshold', name: 'alert_threshold', label: 'Alert Threshold (0.0-1.0)',
      type: 'number', value: (config.monitoring && config.monitoring.alert_threshold) || 0.8,
      min: 0, max: 1, step: 0.1, required: true },
    { id: 'configRetentionDays', name: 'retention_days', label: 'Retention Days', type: 'number',
      value: (config.monitoring && config.monitoring.retention_days) || 30,
      min: 1, max: 365, required: true },
    { id: 'configDetailedLogging', name: 'detailed_logging', label: 'Detailed Logging',
      type: 'checkbox', value: !!(config.monitoring && config.monitoring.detailed_logging) },
  ]);
}
function renderGpuConfig(config) {
  configForm('gpu', 'gpuConfigForm', [
    { id: 'configGpuEnabled', name: 'enabled', label: 'Enable GPU', type: 'checkbox',
      value: !!(config.gpu && config.gpu.enabled) },
    { id: 'configGpuMemoryLimit', name: 'memory_limit', label: 'GPU Memory Limit (MB)',
      type: 'number', value: (config.gpu && config.gpu.memory_limit) || 8192,
      min: 256, max: 131072, required: true },
    { id: 'configGpuTemperatureLimit', name: 'temperature_limit', label: 'Temperature Limit (°C)',
      type: 'number', value: (config.gpu && config.gpu.temperature_limit) || 85,
      min: 50, max: 120, required: true },
    { id: 'configGpuPowerLimit', name: 'power_limit', label: 'Power Limit (Watts)',
      type: 'number', value: (config.gpu && config.gpu.power_limit) || 200,
      min: 50, max: 1000, required: true },
    { id: 'configGpuCount', name: 'gpu_count', label: 'GPU Count', type: 'number',
      value: (config.gpu && config.gpu.gpu_count) || 1, min: 1, max: 16, required: true },
  ]);
}
function renderHealthConfig(config) {
  configForm('health', 'healthConfigForm', [
    { id: 'configExpectedWorkers', name: 'expected_workers', label: 'Expected Workers',
      type: 'number', value: (config.health && config.health.expected_workers) || 8,
      min: 1, max: 1024, required: true,
      hint: 'Number of workers expected for health checks' },
  ]);
}
function renderConfigTab(tabName, config) {
  const el = document.getElementById('config-content');
  if (!el) return;
  switch (tabName) {
    case 'general': renderGeneralConfig(config); break;
    case 'performance': renderPerformanceConfig(config); break;
    case 'security': renderSecurityConfig(config); break;
    case 'monitoring': renderMonitoringConfig(config); break;
    case 'gpu': renderGpuConfig(config); break;
    case 'health': renderHealthConfig(config); break;
    default:
      el.innerHTML = '';
      const muted = document.createElement('div');
      muted.className = 'muted';
      muted.textContent = 'Unknown tab: ' + tabName;
      el.appendChild(muted);
  }
}
async function loadConfigTab(tabName) {
  const el = document.getElementById('config-content');
  if (!el) return;
  try {
    el.textContent = 'Loading configuration…';
    const config = await configFetchJson('/api/v1/config');
    renderConfigTab(tabName, config);
  } catch (error) {
    el.textContent = 'Error loading configuration: ' + error.message;
  }
}
function showTab(tabName) {
  document.querySelectorAll('.tab').forEach((tab) => {
    const active = tab.dataset.tab === tabName;
    tab.classList.toggle('active', active);
    tab.setAttribute('aria-selected', active ? 'true' : 'false');
    tab.tabIndex = active ? 0 : -1;
  });
  const panel = document.getElementById('config-content');
  if (panel) panel.setAttribute('aria-labelledby', 'config-tab-' + tabName);
  loadConfigTab(tabName);
}
async function handleSaveConfig(event, tabName) {
  event.preventDefault();
  if (!configWriteGuard()) return;
  const form = event.target;
  const btn = form.querySelector('button[type="submit"]');
  const originalText = btn.textContent;
  btn.disabled = true;
  btn.textContent = 'Saving…';
  try {
    const currentConfig = await configFetchJson('/api/v1/config');
    const updatedConfig = Object.assign({}, currentConfig);
    if (tabName === 'general') {
      updatedConfig.system = Object.assign({}, updatedConfig.system, {
        name: document.getElementById('configName').value,
        log_level: document.getElementById('configLogLevel').value,
        max_workers: parseInt(document.getElementById('configMaxWorkers').value, 10),
        queue_size: parseInt(document.getElementById('configQueueSize').value, 10),
        metrics_interval: parseInt(document.getElementById('configMetricsInterval').value, 10),
        version: (updatedConfig.system && updatedConfig.system.version) || '0.1.0',
      });
    } else if (tabName === 'performance') {
      updatedConfig.pool = Object.assign({}, updatedConfig.pool, {
        max_workers: parseInt(document.getElementById('configPoolMaxWorkers').value, 10),
        queue_size: parseInt(document.getElementById('configPoolQueueSize').value, 10),
        auto_scaling: document.getElementById('configPoolAutoScaling').checked,
        scaling_threshold: parseFloat(document.getElementById('configPoolScalingThreshold').value),
        request_timeout: parseInt(document.getElementById('configPoolRequestTimeout').value, 10),
      });
    } else if (tabName === 'security') {
      updatedConfig.https = Object.assign({}, updatedConfig.https, {
        enabled: document.getElementById('configHttpsEnabled').checked,
        cert_path: document.getElementById('configHttpsCertPath').value || null,
        key_path: document.getElementById('configHttpsKeyPath').value || null,
      });
    } else if (tabName === 'monitoring') {
      updatedConfig.monitoring = Object.assign({}, updatedConfig.monitoring, {
        metrics_interval: parseInt(document.getElementById('configMetricsIntervalMon').value, 10),
        alert_threshold: parseFloat(document.getElementById('configAlertThreshold').value),
        retention_days: parseInt(document.getElementById('configRetentionDays').value, 10),
        detailed_logging: document.getElementById('configDetailedLogging').checked,
      });
    } else if (tabName === 'gpu') {
      updatedConfig.gpu = Object.assign({}, updatedConfig.gpu, {
        enabled: document.getElementById('configGpuEnabled').checked,
        memory_limit: parseInt(document.getElementById('configGpuMemoryLimit').value, 10),
        temperature_limit: parseInt(document.getElementById('configGpuTemperatureLimit').value, 10),
        power_limit: parseInt(document.getElementById('configGpuPowerLimit').value, 10),
        gpu_count: parseInt(document.getElementById('configGpuCount').value, 10),
      });
    } else if (tabName === 'health') {
      updatedConfig.health = Object.assign({}, updatedConfig.health, {
        expected_workers: parseInt(document.getElementById('configExpectedWorkers').value, 10),
      });
    }
    await configFetchJson('/api/v1/config', {
      method: 'PUT',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify(updatedConfig),
    });
    configSetStatus('Configuration saved successfully');
    loadConfigTab(tabName);
  } catch (error) {
    configSetStatus('Error saving configuration: ' + error.message);
  } finally {
    btn.disabled = false;
    btn.textContent = originalText;
    applyConfigRoleAwareness();
  }
}
document.querySelectorAll('.tab').forEach((tab) => {
  tab.addEventListener('click', () => showTab(tab.dataset.tab));
});
applyConfigRoleAwareness();
loadConfigTab('general');
"#,
    );
    script
}

/// Admin config (TC-9b): the legacy `/ui/admin/config` page - six tabs
/// (General / Performance / GPU / Security / Monitoring / Health) over
/// `GET /api/v1/config`, each tab's form saved by merging into the freshly
/// fetched document and writing it back through the guarded axum
/// `PUT /api/v1/config` (no new procedure invented). Enterprise-gated like
/// the legacy admin route.
#[cfg(feature = "enterprise")]
#[page("/admin/config")]
async fn admin_config(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head><title>("System Configuration")</title>(chrome_head())</head>
            <body>
                (chrome_bar())
                <h1>("System Configuration")</h1>
                <p id="config-write-hint" role="status"></p>
                <div class="admin-section">
                    <div class="admin-tabs" role="tablist" aria-label="System configuration">
                        <button type="button" class="tab active" id="config-tab-general" role="tab" aria-selected="true" aria-controls="config-content" data-tab="general">("General")</button>
                        <button type="button" class="tab" id="config-tab-performance" role="tab" aria-selected="false" aria-controls="config-content" tabindex="-1" data-tab="performance">("Performance")</button>
                        <button type="button" class="tab" id="config-tab-gpu" role="tab" aria-selected="false" aria-controls="config-content" tabindex="-1" data-tab="gpu">("GPU")</button>
                        <button type="button" class="tab" id="config-tab-security" role="tab" aria-selected="false" aria-controls="config-content" tabindex="-1" data-tab="security">("Security")</button>
                        <button type="button" class="tab" id="config-tab-monitoring" role="tab" aria-selected="false" aria-controls="config-content" tabindex="-1" data-tab="monitoring">("Monitoring")</button>
                        <button type="button" class="tab" id="config-tab-health" role="tab" aria-selected="false" aria-controls="config-content" tabindex="-1" data-tab="health">("Health")</button>
                    </div>
                    <div id="config-content" role="tabpanel" aria-labelledby="config-tab-general" tabindex="0">("Loading configuration…")</div>
                </div>
                <p id="config-status" role="status"></p>
                <script>(RawScript(admin_config_script()))</script>
            </body>
        </html>
    })
}

/// Library management glue (TC-9d): the legacy `/ui/admin/libs` list with
/// install/uninstall/update row actions and the upload form, over the same
/// `/api/v1/libraries*` wires. Writes go through the guarded axum handlers
/// (`auth_middleware` + `write:all`/`write:libs` on uninstall/update/upload;
/// install is auth-only today), so no new procedure is invented; the client
/// mirrors the legacy Admin/Operator role gate. Cells render via
/// `textContent`, never `innerHTML` from wire data.
#[cfg(feature = "enterprise")]
fn admin_libs_script() -> String {
    let mut script = wire_renderer_script().to_string();
    script.push_str(
        r#"
function libsSetStatus(text) {
  const status = document.getElementById('libs-status');
  if (status) status.textContent = text;
}
function libsCanWrite() {
  const role = String(localStorage.getItem('poolai_role') || '').toLowerCase();
  return role === 'admin' || role === 'operator';
}
function libsWriteGuard() {
  if (libsCanWrite()) return true;
  libsSetStatus('Insufficient permissions. Admin or Operator role required.');
  return false;
}
function applyLibsRoleAwareness() {
  const allowed = libsCanWrite();
  document.querySelectorAll('[data-libs-write]').forEach((el) => {
    el.disabled = !allowed;
  });
  const hint = document.getElementById('libs-write-hint');
  if (hint) {
    hint.textContent = allowed
      ? 'Signed in as admin/operator: library writes allowed.'
      : 'Read-only: sign in as admin or operator to manage libraries.';
  }
}
async function libsFetchJson(url, options) {
  const opts = options || {};
  opts.credentials = 'same-origin';
  opts.headers = wireHeaders(opts.headers || {});
  const response = await fetch(url, opts);
  const text = await response.text();
  if (!response.ok) throw new Error('HTTP ' + response.status + ': ' + text);
  return text ? JSON.parse(text) : null;
}
function libraryInstalled(lib) {
  if (lib && lib.installed === true) return true;
  return !!(lib && lib.metadata && lib.metadata.installed_at);
}
function renderLibraries(libs) {
  const el = document.getElementById('libraries-list');
  if (!el) return;
  el.innerHTML = '';
  const list = Array.isArray(libs) ? libs : [];
  if (!list.length) {
    el.appendChild(wireCell('p', 'No libraries found'));
    return;
  }
  const table = document.createElement('table');
  table.setAttribute('aria-label', 'Libraries');
  const head = document.createElement('thead');
  const headRow = document.createElement('tr');
  ['Library Name', 'Version', 'Status', 'Actions'].forEach((label) => {
    headRow.appendChild(wireCell('th', label));
  });
  head.appendChild(headRow);
  table.appendChild(head);
  const body = document.createElement('tbody');
  list.forEach((lib) => {
    const name = String((lib && (lib.name || lib.id)) || 'unknown');
    const version = String((lib && (lib.version || lib.installed_version)) || 'N/A');
    const installed = libraryInstalled(lib);
    const tr = document.createElement('tr');
    tr.appendChild(wireCell('td', name));
    tr.appendChild(wireCell('td', version));
    tr.appendChild(wireCell('td', installed ? 'Installed' : 'Not Installed'));
    const actions = document.createElement('td');
    const specs = installed
      ? [['uninstall', 'Uninstall'], ['update', 'Update']]
      : [['install', 'Install']];
    specs.forEach((spec) => {
      const button = document.createElement('button');
      button.type = 'button';
      button.textContent = spec[1];
      button.setAttribute('data-lib-name', name);
      button.setAttribute('data-lib-action', spec[0]);
      button.setAttribute('data-libs-write', '');
      button.disabled = !libsCanWrite();
      actions.appendChild(button);
    });
    tr.appendChild(actions);
    body.appendChild(tr);
  });
  table.appendChild(body);
  el.appendChild(table);
}
async function loadLibraries() {
  try {
    renderLibraries(await libsFetchJson('/api/v1/libraries'));
  } catch (error) {
    libsSetStatus('Error loading libraries: ' + error.message);
  }
}
async function installLibrary(name) {
  if (!libsWriteGuard()) return;
  const version = window.prompt(poolaiPageText('Enter version to install (leave empty for latest):'));
  if (version === null) return;
  try {
    const payload = version ? { version: version } : {};
    await libsFetchJson('/api/v1/libraries/' + encodeURIComponent(name) + '/install', {
      method: 'POST',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify(payload),
    });
    libsSetStatus('Library installation started');
    setTimeout(loadLibraries, 1000);
  } catch (error) {
    libsSetStatus('Error installing library: ' + error.message);
  }
}
async function uninstallLibrary(name) {
  if (!window.confirm(poolaiPageText('Uninstall library "' + name + '"? This action cannot be undone.'))) return;
  if (!libsWriteGuard()) return;
  try {
    await libsFetchJson('/api/v1/libraries/' + encodeURIComponent(name) + '/uninstall', {
      method: 'POST',
    });
    libsSetStatus('Library uninstalled successfully');
    loadLibraries();
  } catch (error) {
    libsSetStatus('Error: ' + error.message);
  }
}
async function updateLibrary(name) {
  if (!libsWriteGuard()) return;
  const version = window.prompt(poolaiPageText('Enter version to update to (leave empty for latest):'));
  if (version === null) return;
  try {
    const payload = version ? { version: version } : {};
    await libsFetchJson('/api/v1/libraries/' + encodeURIComponent(name) + '/update', {
      method: 'POST',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify(payload),
    });
    libsSetStatus('Library update started');
    setTimeout(loadLibraries, 1000);
  } catch (error) {
    libsSetStatus('Error updating library: ' + error.message);
  }
}
document.getElementById('libraries-list').addEventListener('click', (event) => {
  const target = event.target;
  if (!target || typeof target.getAttribute !== 'function') return;
  const name = target.getAttribute('data-lib-name');
  const action = target.getAttribute('data-lib-action');
  if (!name || !action) return;
  if (action === 'install') installLibrary(name);
  else if (action === 'uninstall') uninstallLibrary(name);
  else if (action === 'update') updateLibrary(name);
});
document.getElementById('uploadLibraryForm').addEventListener('submit', async (event) => {
  event.preventDefault();
  if (!libsWriteGuard()) return;
  const form = event.target;
  const name = document.getElementById('libraryUploadName').value;
  const version = document.getElementById('libraryUploadVersion').value;
  const file = document.getElementById('libraryUploadFile').files[0];
  if (!name || !version || !file) {
    libsSetStatus('Name, version, and file are required');
    return;
  }
  const reader = new FileReader();
  reader.onload = async () => {
    try {
      await libsFetchJson('/api/v1/libraries/upload', {
        method: 'POST',
        headers: { 'content-type': 'application/json' },
        body: JSON.stringify({ name: name, version: version, data: btoa(reader.result) }),
      });
      libsSetStatus('Library uploaded successfully');
      form.reset();
      loadLibraries();
    } catch (error) {
      libsSetStatus('Error uploading library: ' + error.message);
    }
  };
  reader.onerror = () => libsSetStatus('Error reading file');
  reader.readAsBinaryString(file);
});
applyLibsRoleAwareness();
loadLibraries();
setInterval(loadLibraries, 10000);
"#,
    );
    script
}

/// Admin library management (TC-9d): the legacy `/ui/admin/libs` page in
/// Topcoat - library table with row actions and the upload form.
/// Enterprise-gated like the legacy admin route.
#[cfg(feature = "enterprise")]
#[page("/admin/libs")]
async fn admin_libs_page(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head><title>("Library Management")</title>(chrome_head())</head>
            <body>
                (chrome_bar())
                <h1>("Library Management")</h1>
                <p id="libs-write-hint" role="status"></p>
                <section>
                    <h2>("Libraries")</h2>
                    <div id="libraries-list"></div>
                    <p id="libs-status" role="status"></p>
                </section>
                <section>
                    <h2>("Upload Library")</h2>
                    <form id="uploadLibraryForm">
                        <label for="libraryUploadName">("Library Name")</label>
                        <input id="libraryUploadName" type="text" required="required" placeholder="my-model-lib">
                        <label for="libraryUploadVersion">("Version")</label>
                        <input id="libraryUploadVersion" type="text" required="required" placeholder="1.0.0">
                        <label for="libraryUploadFile">("Library File (e.g., .zip, .tar.gz)")</label>
                        <input id="libraryUploadFile" type="file" required="required">
                        <button type="submit" data-libs-write="">("Upload")</button>
                    </form>
                </section>
                <script>(RawScript(admin_libs_script()))</script>
            </body>
        </html>
    })
}

/// RAID management glue (TC-9d): the legacy `/ui/admin/raid` cluster,
/// strategy, BurstRAID and SmallWorld cards, artifact table with snapshot
/// card, and the upload/snapshot/sync/GC/rebalance actions, over the same
/// `/api/v1/raid*` wires. Writes go through the guarded axum handlers
/// (`auth_middleware` + their permission bars), so no new procedure is
/// invented; the client mirrors the legacy Admin/Operator role gate. Cells
/// render via `textContent`, never `innerHTML` from wire data.
#[cfg(feature = "enterprise")]
fn admin_raid_script() -> String {
    let mut script = wire_renderer_script().to_string();
    script.push_str(
        r#"
function raidSetStatus(text) {
  const status = document.getElementById('raid-status');
  if (status) status.textContent = text;
}
function raidCanWrite() {
  const role = String(localStorage.getItem('poolai_role') || '').toLowerCase();
  return role === 'admin' || role === 'operator';
}
function raidWriteGuard() {
  if (raidCanWrite()) return true;
  raidSetStatus('Insufficient permissions. Admin or Operator role required.');
  return false;
}
function applyRaidRoleAwareness() {
  const allowed = raidCanWrite();
  document.querySelectorAll('[data-raid-write]').forEach((el) => {
    el.disabled = !allowed;
  });
  const hint = document.getElementById('raid-write-hint');
  if (hint) {
    hint.textContent = allowed
      ? 'Signed in as admin/operator: RAID writes allowed.'
      : 'Read-only: sign in as admin or operator to manage RAID.';
  }
}
async function raidFetchJson(url, options) {
  const opts = options || {};
  opts.credentials = 'same-origin';
  opts.headers = wireHeaders(opts.headers || {});
  const response = await fetch(url, opts);
  const text = await response.text();
  if (!response.ok) throw new Error('HTTP ' + response.status + ': ' + text);
  return text ? JSON.parse(text) : null;
}
function raidCard(id, title) {
  const card = document.createElement('div');
  card.className = 'admin-card';
  if (id) card.id = id;
  card.appendChild(wireCell('h3', title));
  return card;
}
function raidStat(card, label, value) {
  const row = document.createElement('div');
  row.className = 'stat-item';
  const name = wireCell('span', label);
  name.className = 'stat-label';
  const val = wireCell('span', value === null || value === undefined ? 'N/A' : String(value));
  val.className = 'stat-value';
  row.appendChild(name);
  row.appendChild(val);
  card.appendChild(row);
}
function raidYesNo(value) {
  return value ? 'Yes' : 'No';
}
function renderRaidAdmin(status, cluster, burstMetrics, smallworldMetrics) {
  const el = document.getElementById('raid-admin');
  if (!el) return;
  el.innerHTML = '';
  if (cluster && typeof cluster === 'object') {
    const card = raidCard('raid-cluster-status', 'Cluster status');
    const storage = cluster.storage || {};
    raidStat(card, 'Cluster:', cluster.cluster_status || 'Unknown');
    raidStat(card, 'Mode:', cluster.mode || 'Unknown');
    raidStat(card, 'Nodes:', cluster.node_count ?? 0);
    raidStat(card, 'Artifacts:', cluster.artifact_count ?? 0);
    raidStat(card, 'Storage used:', storage.usage_percent != null
      ? Number(storage.usage_percent).toFixed(1) + '%' : 'N/A');
    if (cluster.replication_status) {
      raidStat(card, 'Replication:', cluster.replication_status);
    }
    card.appendChild(wireCell('h4', 'Raft consensus'));
    const raft = cluster.raft_status;
    if (raft && typeof raft === 'object') {
      raidStat(card, 'Role:', raft.role || 'Unknown');
      raidStat(card, 'Term:', raft.term ?? 0);
      raidStat(card, 'Leader ID:', raft.leader_id != null ? String(raft.leader_id) : 'N/A');
    } else {
      card.appendChild(wireCell('p',
        'Raft not attached (build without consensus or node not initialized).'));
    }
    el.appendChild(card);
  }
  if (status && typeof status === 'object') {
    const card = raidCard('', 'RAID Strategy Status');
    raidStat(card, 'Mode:', status.mode || 'Unknown');
    raidStat(card, 'Initialized:', raidYesNo(status.initialized));
    raidStat(card, 'Active:', raidYesNo(status.active));
    raidStat(card, 'Rebalancing Enabled:', raidYesNo(status.rebalancing_enabled));
    el.appendChild(card);
  }
  const burst = raidCard('raid-burst-metrics', 'BurstRAID Metrics');
  if (!burstMetrics) {
    burst.appendChild(wireCell('p', 'BurstRAID strategy not active on this node.'));
  } else {
    const total = burstMetrics.total_artifacts ?? 0;
    const inBurst = burstMetrics.artifacts_in_burst ?? 0;
    const burstPct = total > 0 ? (inBurst / total) * 100 : 0;
    raidStat(burst, 'Total Artifacts:', total);
    raidStat(burst, 'Artifacts in Burst:', inBurst + ' (' + burstPct.toFixed(1) + '%)');
    raidStat(burst, 'Total Requests:', burstMetrics.total_requests ?? 0);
    raidStat(burst, 'Burst threshold (RPS):',
      Number(burstMetrics.burst_threshold_rps ?? 0).toFixed(2));
    raidStat(burst, 'Replication (base / max):',
      (burstMetrics.base_replication_factor ?? 0) + ' / ' +
      (burstMetrics.max_replication_factor ?? 0));
  }
  el.appendChild(burst);
  const smallworld = raidCard('raid-smallworld-metrics', 'SmallWorld Network Metrics');
  if (!smallworldMetrics) {
    smallworld.appendChild(wireCell('p', 'SmallWorld strategy not active on this node.'));
  } else {
    raidStat(smallworld, 'Total Artifacts:', smallworldMetrics.total_artifacts ?? 0);
    raidStat(smallworld, 'Total Nodes:', smallworldMetrics.total_nodes ?? 0);
    raidStat(smallworld, 'Avg Clustering Coefficient:',
      Number(smallworldMetrics.avg_clustering_coefficient ?? 0).toFixed(3));
    raidStat(smallworld, 'Target Clustering:',
      Number(smallworldMetrics.target_clustering_coefficient ?? 0).toFixed(3));
    raidStat(smallworld, 'Base replication:',
      smallworldMetrics.base_replication_factor ?? 0);
  }
  el.appendChild(smallworld);
}
function raidFormatBytes(bytes) {
  const n = Number(bytes) || 0;
  if (n < 1024) return n + ' B';
  if (n < 1024 * 1024) return (n / 1024).toFixed(1) + ' KiB';
  if (n < 1024 * 1024 * 1024) return (n / (1024 * 1024)).toFixed(1) + ' MiB';
  return (n / (1024 * 1024 * 1024)).toFixed(1) + ' GiB';
}
function renderRaidArtifacts(artifacts, snapshot) {
  const el = document.getElementById('raid-artifacts');
  if (!el) return;
  el.innerHTML = '';
  const list = Array.isArray(artifacts) ? artifacts : [];
  const card = raidCard('', 'Artifacts (' + list.length + ')');
  if (!list.length) {
    card.appendChild(wireCell('p', 'No artifacts found'));
  } else {
    const table = document.createElement('table');
    table.setAttribute('aria-label', 'Artifacts');
    const head = document.createElement('thead');
    const headRow = document.createElement('tr');
    ['ID', 'Name', 'Size', 'Actions'].forEach((label) => {
      headRow.appendChild(wireCell('th', label));
    });
    head.appendChild(headRow);
    table.appendChild(head);
    const body = document.createElement('tbody');
    list.forEach((artifact) => {
      const id = String((artifact && (artifact.id || artifact.artifact_id)) || 'unknown');
      const tr = document.createElement('tr');
      tr.appendChild(wireCell('td', id));
      tr.appendChild(wireCell('td', String((artifact && artifact.name) || 'unnamed')));
      tr.appendChild(wireCell('td', raidFormatBytes(artifact && artifact.size)));
      const actions = document.createElement('td');
      const button = document.createElement('button');
      button.type = 'button';
      button.textContent = 'Delete';
      button.setAttribute('data-artifact-delete', id);
      button.setAttribute('data-raid-write', '');
      button.disabled = !raidCanWrite();
      actions.appendChild(button);
      tr.appendChild(actions);
      body.appendChild(tr);
    });
    table.appendChild(body);
    card.appendChild(table);
  }
  el.appendChild(card);
  const snap = raidCard('', 'Current Snapshot');
  if (snapshot && typeof snapshot === 'object') {
    raidStat(snap, 'Sequence:', snapshot.sequence != null ? snapshot.sequence : 'N/A');
    raidStat(snap, 'Created:', snapshot.timestamp
      ? new Date(snapshot.timestamp).toLocaleString() : 'N/A');
    const restore = document.createElement('button');
    restore.type = 'button';
    restore.textContent = 'Restore from Snapshot';
    restore.setAttribute('data-raid-action', 'restore');
    restore.setAttribute('data-raid-write', '');
    restore.disabled = !raidCanWrite();
    snap.appendChild(restore);
  } else {
    snap.appendChild(wireCell('p', 'No snapshot available'));
  }
  el.appendChild(snap);
}
async function loadRaidData() {
  try {
    const results = await Promise.all([
      raidFetchJson('/api/v1/raid/artifacts'),
      raidFetchJson('/api/v1/raid/snapshot').catch(() => null),
      raidFetchJson('/api/v1/raid/admin/status').catch(() => null),
      raidFetchJson('/api/v1/raid/status').catch(() => null),
      raidFetchJson('/api/v1/raid/admin/metrics/burst').catch(() => null),
      raidFetchJson('/api/v1/raid/admin/metrics/smallworld').catch(() => null),
    ]);
    const statusRaw = results[2];
    const burstRaw = results[4];
    const smallworldRaw = results[5];
    const status = statusRaw && statusRaw.status != null ? statusRaw.status : statusRaw;
    const burst = burstRaw && burstRaw.metrics != null ? burstRaw.metrics : burstRaw;
    const smallworld = smallworldRaw && smallworldRaw.metrics != null
      ? smallworldRaw.metrics : smallworldRaw;
    renderRaidArtifacts(results[0], results[1]);
    renderRaidAdmin(status, results[3], burst, smallworld);
  } catch (error) {
    raidSetStatus('Error loading RAID data: ' + error.message);
  }
}
async function raidAction(url, okText, confirmText, body) {
  if (!raidWriteGuard()) return;
  if (confirmText && !window.confirm(poolaiPageText(confirmText))) return;
  try {
    const options = { method: 'POST' };
    if (body !== undefined) {
      options.headers = { 'content-type': 'application/json' };
      options.body = JSON.stringify(body);
    }
    const result = await raidFetchJson(url, options);
    raidSetStatus(typeof okText === 'function' ? okText(result) : okText);
    loadRaidData();
  } catch (error) {
    raidSetStatus('Error: ' + error.message);
  }
}
async function deleteArtifact(id) {
  if (!window.confirm(poolaiPageText('Delete artifact "' + id + '"? This action cannot be undone.'))) return;
  if (!raidWriteGuard()) return;
  try {
    await raidFetchJson('/api/v1/raid/artifacts/' + encodeURIComponent(id), {
      method: 'DELETE',
    });
    raidSetStatus('Artifact deleted successfully');
    loadRaidData();
  } catch (error) {
    raidSetStatus('Error: ' + error.message);
  }
}
document.getElementById('raid-artifacts').addEventListener('click', (event) => {
  const target = event.target;
  if (!target || typeof target.getAttribute !== 'function') return;
  const deleteId = target.getAttribute('data-artifact-delete');
  if (deleteId) deleteArtifact(deleteId);
  if (target.getAttribute('data-raid-action') === 'restore') {
    raidAction('/api/v1/raid/snapshot/restore', 'Restored from snapshot successfully',
      'Restore from snapshot? This will restore the RAID state from the latest snapshot. This action cannot be undone.');
  }
});
document.getElementById('raid-actions').addEventListener('click', (event) => {
  const target = event.target;
  if (!target || typeof target.getAttribute !== 'function') return;
  const action = target.getAttribute('data-raid-action');
  if (action === 'snapshot') {
    raidAction('/api/v1/raid/snapshot/create', 'Snapshot created successfully',
      'Create a new snapshot? This will capture the current state of all artifacts.');
  } else if (action === 'sync') {
    raidAction('/api/v1/raid/distributed/artifacts/sync', 'Artifacts sync started', null, {
      type: 'sync_artifacts',
      id: (typeof crypto !== 'undefined' && crypto.randomUUID)
        ? crypto.randomUUID() : String(Date.now()),
      timestamp: new Date().toISOString(),
      node_id: 'ui-admin',
      payload: { direction: 'bidirectional' },
    });
  } else if (action === 'gc') {
    raidAction('/api/v1/raid/gc',
      (result) => 'Garbage collection completed. Removed ' +
        ((result && result.removed_count) || 0) + ' artifacts.',
      'Run garbage collection? This will remove old artifacts that are no longer referenced.');
  } else if (action === 'rebalance') {
    raidAction('/api/v1/raid/admin/rebalance', 'Rebalancing triggered successfully',
      'Are you sure you want to trigger RAID rebalancing? This may impact system performance.');
  }
});
document.getElementById('uploadArtifactForm').addEventListener('submit', async (event) => {
  event.preventDefault();
  if (!raidWriteGuard()) return;
  const form = event.target;
  const name = document.getElementById('artifactName').value;
  const data = document.getElementById('artifactData').value;
  if (!name || !data) {
    raidSetStatus('Name and data are required');
    return;
  }
  try {
    await raidFetchJson('/api/v1/raid/artifacts', {
      method: 'POST',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify({ name: name, data: data }),
    });
    raidSetStatus('Artifact uploaded successfully');
    form.reset();
    loadRaidData();
  } catch (error) {
    raidSetStatus('Error uploading artifact: ' + error.message);
  }
});
applyRaidRoleAwareness();
loadRaidData();
setInterval(loadRaidData, 10000);
"#,
    );
    script
}

/// Admin RAID management (TC-9d): the legacy `/ui/admin/raid` page in
/// Topcoat - cluster/strategy/metrics cards, artifact table, snapshot card
/// and the upload form. Enterprise-gated like the legacy admin route.
#[cfg(feature = "enterprise")]
#[page("/admin/raid")]
async fn admin_raid_page(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head><title>("RAID Management")</title>(chrome_head())</head>
            <body>
                (chrome_bar())
                <h1>("RAID Management")</h1>
                <p id="raid-write-hint" role="status"></p>
                <section>
                    <h2>("RAID Artifacts")</h2>
                    <div id="raid-actions">
                        <button type="button" data-raid-action="snapshot" data-raid-write="">("Create Snapshot")</button>
                        <button type="button" data-raid-action="sync" data-raid-write="">("Sync Artifacts")</button>
                        <button type="button" data-raid-action="gc" data-raid-write="">("Run GC")</button>
                        <button type="button" data-raid-action="rebalance" data-raid-write="">("Rebalance")</button>
                    </div>
                    <div id="raid-admin"></div>
                    <div id="raid-artifacts"></div>
                    <p id="raid-status" role="status"></p>
                </section>
                <section>
                    <h2>("Upload Artifact")</h2>
                    <form id="uploadArtifactForm">
                        <label for="artifactName">("Artifact Name")</label>
                        <input id="artifactName" type="text" required="required" placeholder="my-artifact">
                        <label for="artifactData">("Artifact Data (Base64)")</label>
                        <textarea id="artifactData" rows="10" required="required" placeholder="Paste base64-encoded data here"></textarea>
                        <small>("Paste base64-encoded artifact data")</small>
                        <button type="submit" data-raid-write="">("Upload")</button>
                    </form>
                </section>
                <script>(RawScript(admin_raid_script()))</script>
            </body>
        </html>
    })
}

/// TC-9b: authenticate a Topcoat write with the same auth module the API
/// middleware uses (design: `TOPCOAT_WRITE_PAGES_AUTH_DESIGN_2026-12-15`).
///
/// Procedures are reachable directly and bypass page/layout guards, so the
/// guard lives in every write procedure, never in a layout: missing/invalid
/// Bearer JWT -> 401.
fn require_auth(cx: &Cx) -> topcoat::Result<Claims> {
    let headers = topcoat::router::request::headers(cx);
    let token = headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "));
    let Some(token) = token else {
        return Err(unauthorized().into());
    };
    validate_token(token).map_err(|_| topcoat::Error::from(unauthorized()))
}

/// [`require_auth`] plus the same permission strings the axum extractors use:
/// no matching permission -> 403.
fn require_write(cx: &Cx, any_of: &[&str]) -> topcoat::Result<Claims> {
    let claims = require_auth(cx)?;
    if !has_any_permission(&claims, any_of) {
        return Err(forbidden().into());
    }
    Ok(claims)
}

/// Register a memory shard through the guarded write path (TC-9b).
///
/// Same store and validation as `POST /api/v1/memory/shards`; that axum
/// handler keeps its own coverage until TC-9d. The legacy UI form allows
/// operator or admin, so the guard accepts `write:jobs` or `write:all`.
#[procedure("/api/topcoat/memory/register")]
async fn memory_register(
    cx: &Cx,
    artifact_id: String,
    version: String,
    shard_id: String,
    raid_logical_name: String,
) -> topcoat::Result<String> {
    require_write(cx, &["write:jobs", "write:all"])?;
    if artifact_id.trim().is_empty() || version.trim().is_empty() {
        return Err(topcoat::Error::msg("artifact_id and version are required"));
    }
    let shard = if !shard_id.trim().is_empty() {
        MemoryShardRef {
            shard_id: MemoryShardId::new(shard_id.trim()),
            artifact_id,
            version,
            raid_logical_name: (!raid_logical_name.trim().is_empty())
                .then(|| raid_logical_name.trim().to_string()),
            seed_hints: None,
        }
    } else if !raid_logical_name.trim().is_empty() {
        memory_shard_from_raid(raid_logical_name.trim(), artifact_id, version)
    } else {
        return Err(topcoat::Error::msg(
            "shard_id or raid_logical_name is required",
        ));
    };
    let saved = MemoryShardStore::global()
        .upsert(shard)
        .map_err(|error| topcoat::Error::msg(error.to_string()))?;
    Ok(saved.shard_id.0)
}

/// Create a reward through the guarded write path (TC-9b).
///
/// Same engine call as `POST /api/v1/rewards` (`RequireWriteAll` there), so the
/// guard requires `write:all`. Args are strings because Topcoat procedures take
/// positional request values; `base_amount` and `metadata_json` are parsed here.
#[procedure("/api/topcoat/rewards/create")]
async fn reward_create(
    cx: &Cx,
    user_id: String,
    reward_type: String,
    level: String,
    base_amount: String,
    description: String,
    metadata_json: String,
) -> topcoat::Result<String> {
    require_write(cx, &["write:all"])?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    if user_id.trim().is_empty() {
        return Err(topcoat::Error::msg("user_id is required"));
    }
    let base_amount = base_amount
        .trim()
        .parse::<f64>()
        .map_err(|_| topcoat::Error::msg("base_amount must be a number"))?;
    if !base_amount.is_finite() || base_amount < 0.0 {
        return Err(topcoat::Error::msg(
            "base_amount must be a finite non-negative number",
        ));
    }
    let reward_type = serde_json::from_value::<RewardType>(serde_json::Value::String(reward_type))
        .map_err(|_| topcoat::Error::msg("unknown reward_type"))?;
    let level = serde_json::from_value::<RewardLevel>(serde_json::Value::String(level))
        .map_err(|_| topcoat::Error::msg("unknown level"))?;
    let metadata = if metadata_json.trim().is_empty() {
        HashMap::new()
    } else {
        serde_json::from_str::<HashMap<String, String>>(&metadata_json)
            .map_err(|error| topcoat::Error::msg(format!("metadata_json: {error}")))?
    };
    let reward = RewardsService::create_reward(
        &state,
        user_id.trim().to_string(),
        reward_type,
        level,
        base_amount,
        description,
        metadata,
    )
    .await;
    Ok(reward.id)
}

/// Create a job through the guarded write path (TC-9b).
///
/// Same store, scheduler and payload as `POST /api/v1/jobs`
/// (`RequireWriteJobs` there), so the guard accepts `write:jobs` or
/// `write:all`; the payload is the same JSON body the API takes.
#[procedure("/api/topcoat/jobs/create")]
async fn job_create(cx: &Cx, payload_json: String) -> topcoat::Result<String> {
    require_write(cx, &["write:jobs", "write:all"])?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    crate::network::api::jobs::create_job_from_json(&state, &payload_json)
        .await
        .map_err(|error| topcoat::Error::msg(error.err.to_string()))
}

/// Run one scheduler tick through the guarded write path (TC-9b).
///
/// Same tick as `POST /api/v1/jobs/schedule` (`RequireWriteJobs` there).
#[procedure("/api/topcoat/jobs/schedule")]
async fn job_schedule(cx: &Cx) -> topcoat::Result<String> {
    require_write(cx, &["write:jobs", "write:all"])?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    crate::network::api::jobs::schedule_jobs_from_args(&state)
        .await
        .map_err(|error| topcoat::Error::msg(error.err.to_string()))
}

/// Create a VM instance through the guarded write path (TC-9b).
///
/// Same service call as `POST /api/v1/vm/instances` (`write:all` or
/// `write:vm` there), so the guard accepts the same permissions.
#[procedure("/api/topcoat/vm/create")]
async fn vm_create(cx: &Cx, name: String, isolation: String) -> topcoat::Result<String> {
    require_write(cx, &["write:all", "write:vm"])?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    crate::network::api::vm::create_instance_from_args(&state, name, isolation)
        .await
        .map_err(|error| topcoat::Error::msg(error.err.to_string()))
}

/// Acquire a job lease through the guarded write path (TC-9b).
///
/// Same store call as `POST /api/v1/jobs/{id}/lease` (`RequireWriteJobs`).
#[procedure("/api/topcoat/jobs/lease")]
async fn job_lease(cx: &Cx, id: String, lease_owner: String) -> topcoat::Result<String> {
    require_write(cx, &["write:jobs", "write:all"])?;
    crate::network::api::jobs::acquire_lease_from_args(id, lease_owner)
        .await
        .map_err(|error| topcoat::Error::msg(error.err.to_string()))
}

/// Renew a job lease through the guarded write path (TC-9b).
///
/// Same store call as `POST /api/v1/jobs/{id}/lease/renew`.
#[procedure("/api/topcoat/jobs/lease/renew")]
async fn job_lease_renew(cx: &Cx, id: String, lease_epoch: String) -> topcoat::Result<String> {
    require_write(cx, &["write:jobs", "write:all"])?;
    let lease_epoch = lease_epoch
        .trim()
        .parse::<u64>()
        .map_err(|_| topcoat::Error::msg("lease_epoch must be a number"))?;
    crate::network::api::jobs::renew_lease_from_args(id, lease_epoch)
        .await
        .map_err(|error| topcoat::Error::msg(error.err.to_string()))
}

/// Patch a job status through the guarded write path (TC-9b).
///
/// Same store call and lease CAS as `PATCH /api/v1/jobs/{id}`.
#[procedure("/api/topcoat/jobs/patch")]
async fn job_patch(
    cx: &Cx,
    id: String,
    job_status: String,
    lease_epoch: String,
) -> topcoat::Result<String> {
    require_write(cx, &["write:jobs", "write:all"])?;
    crate::network::api::jobs::patch_job_from_args(id, job_status, lease_epoch)
        .await
        .map_err(|error| topcoat::Error::msg(error.err.to_string()))
}

/// Store a RAID artifact through the guarded write path (TC-9b).
///
/// The API route is auth-only today, so the procedure keeps exactly that bar
/// (no invented permission); the missing server-side checks are tracked in
/// UIX-8.1/8.2.
#[procedure("/api/topcoat/raid/artifact/create")]
async fn raid_artifact_create(cx: &Cx, name: String, data: String) -> topcoat::Result<String> {
    require_auth(cx)?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    crate::network::api::raid::create_artifact_from_args(&state, name, data)
        .await
        .map_err(|error| topcoat::Error::msg(error.err.to_string()))
}

/// Delete a RAID artifact through the guarded write path (TC-9b).
///
/// The API route is auth-only today, so the procedure keeps exactly that
/// bar (no invented permission); the missing server-side checks are tracked
/// in UIX-8.1/8.2.
#[procedure("/api/topcoat/raid/artifact/delete")]
async fn raid_artifact_delete(cx: &Cx, id: String) -> topcoat::Result<String> {
    require_auth(cx)?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    crate::network::api::raid::delete_artifact_from_args(&state, id)
        .await
        .map_err(|error| topcoat::Error::msg(error.err.to_string()))
}

/// Create an instance through the guarded write path (TC-9b).
///
/// The API route is auth-only today, so the procedure keeps exactly that bar;
/// the missing server-side checks are tracked in UIX-8.1/8.2.
#[procedure("/api/topcoat/instances/create")]
async fn instance_create(cx: &Cx, payload_json: String) -> topcoat::Result<String> {
    require_auth(cx)?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    crate::network::api::instances::create_instance_from_args(&state, payload_json)
        .await
        .map_err(|error| topcoat::Error::msg(error.err.to_string()))
}

/// Delete a model instance through the guarded write path (TC-9b D2).
///
/// The API route is auth-only today (`auth_middleware`), so the procedure
/// keeps exactly that bar; the missing server-side checks are tracked in
/// UIX-8.1/8.2.
#[procedure("/api/topcoat/instances/delete")]
async fn instance_delete(cx: &Cx, id: String) -> topcoat::Result<String> {
    require_auth(cx)?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    crate::network::api::instances::delete_instance_from_args(&state, id)
        .await
        .map_err(|error| topcoat::Error::msg(error.err.to_string()))
}

/// Delete a VM instance through the guarded write path (TC-9b).
///
/// Same service call as `DELETE /api/v1/vm/instances/{id}` (`delete:all` or
/// `write:vm` there).
#[procedure("/api/topcoat/vm/delete")]
async fn vm_delete(cx: &Cx, id: String) -> topcoat::Result<String> {
    require_write(cx, &["delete:all", "write:vm"])?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    crate::network::api::vm::delete_instance_from_args(&state, id)
        .await
        .map_err(|error| topcoat::Error::msg(error.err.to_string()))
}

/// Run a VM lifecycle action through the guarded write path (TC-9b).
///
/// `action` is start, stop or restart - the same service calls as the axum
/// handlers (`write:all` or `write:vm` there).
#[procedure("/api/topcoat/vm/action")]
async fn vm_action(cx: &Cx, id: String, action: String) -> topcoat::Result<String> {
    require_write(cx, &["write:all", "write:vm"])?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    crate::network::api::vm::instance_action_from_args(&state, id, action)
        .await
        .map_err(|error| topcoat::Error::msg(error.err.to_string()))
}

/// Register a worker through the guarded write path (TC-9b).
///
/// The API route is auth-only today (`auth_middleware`; the Admin/Operator
/// check lives in page JS), so the procedure keeps exactly that bar - no
/// invented permission. The missing server-side checks are tracked in
/// UIX-8.1/8.2.
#[procedure("/api/topcoat/workers/create")]
async fn worker_create(cx: &Cx, payload_json: String) -> topcoat::Result<String> {
    require_auth(cx)?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    crate::network::api::workers::create_worker_from_json(&state, &payload_json)
        .await
        .map_err(|error| topcoat::Error::msg(error.err.to_string()))
}

/// Remove a worker through the guarded write path (TC-9b).
///
/// Same auth-only bar as `DELETE /api/v1/workers/{id}`.
#[procedure("/api/topcoat/workers/delete")]
async fn worker_delete(cx: &Cx, id: String) -> topcoat::Result<String> {
    require_auth(cx)?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    crate::network::api::workers::delete_worker_inner(&state, &id)
        .await
        .map_err(|error| topcoat::Error::msg(error.err.to_string()))?;
    Ok(id)
}

/// Install a library through the guarded write path (TC-9b).
///
/// `POST /api/v1/libraries/{name}/install` is auth-only today
/// (`auth_middleware`, no permission check), so the procedure keeps exactly
/// that bar; the missing server-side checks are tracked in UIX-8.1/8.2.
#[procedure("/api/topcoat/libs/install")]
async fn library_install(cx: &Cx, name: String, version: String) -> topcoat::Result<String> {
    require_auth(cx)?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    let version = if version.trim().is_empty() {
        "latest".to_string()
    } else {
        version
    };
    crate::network::api::libraries::install_library_from_args(&state, &name, &version)
        .await
        .map_err(|error| topcoat::Error::msg(error.err.to_string()))
}

/// Create a user through the guarded write path (TC-9b).
///
/// Same user manager and fields as `POST /api/v1/users` (`admin:all` there),
/// so the guard requires `admin:all`.
#[procedure("/api/topcoat/users/create")]
async fn user_create(
    cx: &Cx,
    username: String,
    password: String,
    role: String,
) -> topcoat::Result<String> {
    require_write(cx, &["admin:all"])?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    crate::network::api::users::create_user_from_args(&state, username, password, role)
        .await
        .map_err(|error| topcoat::Error::msg(error.err.to_string()))
}

/// Rotate a secret (TC-9b D6e).
///
/// Same `admin:all` bar, `SecretKind::parse` and `run_rotation` as
/// `POST /api/v1/admin/secrets/rotate` in `network::api::admin`, whose
/// handler checks `check_permission(&claims, "admin:all")`.
#[procedure("/api/topcoat/secrets/rotate")]
async fn secrets_rotate(cx: &Cx, kind: String) -> topcoat::Result<String> {
    require_write(cx, &["admin:all"])?;
    let parsed = crate::security::secret_rotation::SecretKind::parse(kind.trim())
        .ok_or_else(|| topcoat::Error::msg(format!("unknown secret kind: {kind}")))?;
    let report = crate::security::secret_rotation::run_rotation(parsed)
        .map_err(|error| topcoat::Error::msg(error.to_string()))?;
    serde_json::to_string(&report).map_err(|error| topcoat::Error::msg(error.to_string()))
}

/// Create a tenant through the guarded write path (TC-9b).
///
/// `POST /api/enterprise/tenants` is auth-only today (`auth_middleware`, no
/// permission check), so the procedure keeps exactly that bar; the missing
/// server-side checks are tracked in UIX-8.1/8.2.
#[cfg(feature = "enterprise")]
#[procedure("/api/topcoat/tenants/create")]
async fn tenant_create(cx: &Cx, payload_json: String) -> topcoat::Result<String> {
    require_auth(cx)?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    #[derive(serde::Deserialize)]
    struct Payload {
        name: String,
        config: crate::enterprise::multi_tenancy::TenantConfig,
    }
    let payload: Payload = serde_json::from_str(&payload_json)
        .map_err(|error| topcoat::Error::msg(format!("invalid tenant payload: {error}")))?;
    use crate::services::enterprise_service::TenantCreateError;
    let tenant = crate::services::enterprise_service::EnterpriseService::create_tenant(
        &state,
        payload.name,
        payload.config,
    )
    .await
    .map_err(|error| match error {
        TenantCreateError::Init(err) | TenantCreateError::Create(err) => {
            topcoat::Error::msg(err.to_string())
        }
    })?;
    serde_json::to_string(&tenant).map_err(|error| topcoat::Error::msg(error.to_string()))
}

/// Update a tenant through the guarded write path (TC-9b).
///
/// Same service call as `POST /api/enterprise/tenants/{id}`, whose handler
/// checks `admin:all`, so the guard requires `admin:all` too.
#[cfg(feature = "enterprise")]
#[procedure("/api/topcoat/tenants/update")]
async fn tenant_update(cx: &Cx, id: String, payload_json: String) -> topcoat::Result<String> {
    require_write(cx, &["admin:all"])?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    #[derive(serde::Deserialize)]
    struct Payload {
        config: Option<crate::enterprise::multi_tenancy::TenantConfig>,
        active: Option<bool>,
    }
    let payload: Payload = serde_json::from_str(&payload_json)
        .map_err(|error| topcoat::Error::msg(format!("invalid tenant payload: {error}")))?;
    let tenant_id = uuid::Uuid::parse_str(&id)
        .map_err(|_| topcoat::Error::msg(format!("invalid tenant id (UUID expected): {id}")))?;
    let tenant = crate::services::enterprise_service::EnterpriseService::update_tenant(
        &state,
        tenant_id,
        payload.config,
        payload.active,
    )
    .await
    .map_err(|error| topcoat::Error::msg(error.to_string()))?;
    serde_json::to_string(&tenant).map_err(|error| topcoat::Error::msg(error.to_string()))
}

/// Delete a tenant through the guarded write path (TC-9b).
///
/// Same auth-only bar as `DELETE /api/enterprise/tenants/{id}`.
#[cfg(feature = "enterprise")]
#[procedure("/api/topcoat/tenants/delete")]
async fn tenant_delete(cx: &Cx, id: String) -> topcoat::Result<String> {
    require_auth(cx)?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    let tenant_id = uuid::Uuid::parse_str(&id)
        .map_err(|_| topcoat::Error::msg(format!("invalid tenant id (UUID expected): {id}")))?;
    crate::services::enterprise_service::EnterpriseService::delete_tenant(&state, tenant_id)
        .await
        .map_err(|error| topcoat::Error::msg(error.to_string()))?;
    Ok(id)
}

/// Acknowledge a security advisory (TC-9b).
///
/// Same bar as `POST /api/v1/admin/security-advisories/{id}/acknowledge`:
/// auth middleware plus the handler's `admin:all` check.
#[cfg(feature = "enterprise")]
#[procedure("/api/topcoat/advisories/acknowledge")]
async fn advisory_acknowledge(cx: &Cx, id: String) -> topcoat::Result<String> {
    require_write(cx, &["admin:all"])?;
    let id = id.trim().to_string();
    if id.is_empty() {
        return Err(topcoat::Error::msg("advisory id must not be empty"));
    }
    let acknowledged = crate::grid::galaxy_security_advisory::acknowledge_security_advisory(&id);
    Ok(format!("{id} acknowledged={acknowledged}"))
}

/// Acknowledge a monitoring alert (TC-9b).
///
/// Same service call as
/// `POST /api/enterprise/monitoring/alerts/{id}/acknowledge`, whose handler
/// checks `admin:all` or `write:monitoring`, so the guard requires either.
#[cfg(feature = "enterprise")]
#[procedure("/api/topcoat/monitoring/alerts/acknowledge")]
async fn monitoring_alert_acknowledge(cx: &Cx, id: String) -> topcoat::Result<String> {
    require_write(cx, &["admin:all", "write:monitoring"])?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    let alert_id = uuid::Uuid::parse_str(id.trim()).map_err(|_| {
        topcoat::Error::msg(format!("invalid alert id (UUID expected): {}", id.trim()))
    })?;
    crate::services::enterprise_service::EnterpriseService::acknowledge_monitoring_alert(
        &state, alert_id,
    )
    .await
    .map_err(monitoring_error)?;
    Ok(alert_id.to_string())
}

/// Create a monitoring dashboard (TC-9b).
///
/// Same service call and payload shape as
/// `POST /api/enterprise/monitoring/dashboards` (`admin:all` or
/// `write:monitoring`).
#[cfg(feature = "enterprise")]
#[procedure("/api/topcoat/monitoring/dashboards/create")]
async fn monitoring_dashboard_create(cx: &Cx, payload_json: String) -> topcoat::Result<String> {
    require_write(cx, &["admin:all", "write:monitoring"])?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    #[derive(serde::Deserialize)]
    struct Payload {
        name: String,
        description: Option<String>,
        metrics: Vec<String>,
        layout: Option<String>,
        is_public: Option<bool>,
        tenant_id: Option<String>,
    }
    let payload: Payload = serde_json::from_str(&payload_json)
        .map_err(|error| topcoat::Error::msg(format!("invalid dashboard payload: {error}")))?;
    let input = crate::services::enterprise_service::DashboardCreateInput {
        name: payload.name,
        description: payload.description,
        metrics: payload.metrics,
        layout: payload.layout,
        is_public: payload.is_public,
        tenant_id: payload.tenant_id,
    };
    let dashboard =
        crate::services::enterprise_service::EnterpriseService::create_monitoring_dashboard(
            &state, input,
        )
        .await
        .map_err(monitoring_error)?;
    Ok(dashboard.id.to_string())
}

/// Create a monitoring alert rule (TC-9b).
///
/// Same service call and `AlertRule` payload as
/// `POST /api/enterprise/monitoring/alert-rules` (`admin:all` or
/// `write:monitoring`).
#[cfg(feature = "enterprise")]
#[procedure("/api/topcoat/monitoring/alert-rules/create")]
async fn monitoring_alert_rule_create(cx: &Cx, payload_json: String) -> topcoat::Result<String> {
    require_write(cx, &["admin:all", "write:monitoring"])?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    let rule: crate::enterprise::monitoring::AlertRule = serde_json::from_str(&payload_json)
        .map_err(|error| topcoat::Error::msg(format!("invalid alert rule payload: {error}")))?;
    let rule_name = rule.name.clone();
    crate::services::enterprise_service::EnterpriseService::create_monitoring_alert_rule(
        &state, rule,
    )
    .await
    .map_err(monitoring_error)?;
    Ok(rule_name)
}

/// Monitoring service errors as procedure errors (the axum handlers map
/// `Init` to 503 and `Operation` to 400/404/500 with the same messages).
#[cfg(feature = "enterprise")]
fn monitoring_error(
    error: crate::services::enterprise_service::EnterpriseMonitoringError,
) -> topcoat::Error {
    use crate::services::enterprise_service::EnterpriseMonitoringError;
    match error {
        EnterpriseMonitoringError::Init(inner) => {
            topcoat::Error::msg(format!("Monitoring manager not initialized: {inner}"))
        }
        EnterpriseMonitoringError::Operation(inner) => topcoat::Error::msg(inner.to_string()),
    }
}

/// Register an OAuth2 provider (TC-9b D6b).
///
/// Same service call as `POST /api/enterprise/security/oauth2/providers`,
/// whose handler checks `admin:all`, so the guard requires `admin:all` too.
/// `enabled` is accepted like the axum handler does (providers start enabled).
#[cfg(feature = "enterprise")]
#[procedure("/api/topcoat/security/oauth2/create")]
async fn oauth2_provider_create(cx: &Cx, payload_json: String) -> topcoat::Result<String> {
    require_write(cx, &["admin:all"])?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    #[derive(serde::Deserialize)]
    struct Payload {
        name: String,
        config: crate::enterprise::security::OAuth2Config,
        #[allow(dead_code)]
        enabled: Option<bool>,
    }
    let payload: Payload = serde_json::from_str(&payload_json).map_err(|error| {
        topcoat::Error::msg(format!("invalid OAuth2 provider payload: {error}"))
    })?;
    use crate::services::enterprise_service::EnterpriseSecurityError;
    crate::services::enterprise_service::EnterpriseService::register_oauth2_provider(
        &state,
        payload.name.clone(),
        payload.config,
    )
    .await
    .map_err(|error| match error {
        EnterpriseSecurityError::Init(err) | EnterpriseSecurityError::Operation(err) => {
            topcoat::Error::msg(err.to_string())
        }
    })?;
    Ok(format!("OAuth2 provider registered: {}", payload.name))
}

/// Update an OAuth2 provider (TC-9b D6b).
///
/// Same service call as `PUT /api/enterprise/security/oauth2/providers/{name}`,
/// whose handler checks `admin:all`, so the guard requires `admin:all` too.
#[cfg(feature = "enterprise")]
#[procedure("/api/topcoat/security/oauth2/update")]
async fn oauth2_provider_update(
    cx: &Cx,
    name: String,
    payload_json: String,
) -> topcoat::Result<String> {
    require_write(cx, &["admin:all"])?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    #[derive(serde::Deserialize)]
    struct Payload {
        config: Option<crate::enterprise::security::OAuth2Config>,
        enabled: Option<bool>,
    }
    let payload: Payload = serde_json::from_str(&payload_json).map_err(|error| {
        topcoat::Error::msg(format!("invalid OAuth2 provider payload: {error}"))
    })?;
    use crate::services::enterprise_service::EnterpriseSecurityError;
    crate::services::enterprise_service::EnterpriseService::update_oauth2_provider(
        &state,
        name.clone(),
        payload.config,
        payload.enabled,
    )
    .await
    .map_err(|error| match error {
        EnterpriseSecurityError::Init(err) | EnterpriseSecurityError::Operation(err) => {
            topcoat::Error::msg(err.to_string())
        }
    })?;
    Ok(format!("OAuth2 provider updated: {name}"))
}

/// Delete an OAuth2 provider (TC-9b D6b).
///
/// Same service call as `DELETE /api/enterprise/security/oauth2/providers/{name}`,
/// whose handler checks `admin:all`, so the guard requires `admin:all` too.
#[cfg(feature = "enterprise")]
#[procedure("/api/topcoat/security/oauth2/delete")]
async fn oauth2_provider_delete(cx: &Cx, name: String) -> topcoat::Result<String> {
    require_write(cx, &["admin:all"])?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    use crate::services::enterprise_service::EnterpriseSecurityError;
    crate::services::enterprise_service::EnterpriseService::delete_oauth2_provider(&state, &name)
        .await
        .map_err(|error| match error {
            EnterpriseSecurityError::Init(err) | EnterpriseSecurityError::Operation(err) => {
                topcoat::Error::msg(err.to_string())
            }
        })?;
    Ok(format!("OAuth2 provider deleted: {name}"))
}

/// Register a SAML provider (TC-9b D6c).
///
/// Same service call as `POST /api/enterprise/security/saml/providers`,
/// whose handler checks `admin:all`, so the guard requires `admin:all` too.
/// `enabled` is accepted like the axum handler does (providers start enabled).
#[cfg(feature = "enterprise")]
#[procedure("/api/topcoat/security/saml/create")]
async fn saml_provider_create(cx: &Cx, payload_json: String) -> topcoat::Result<String> {
    require_write(cx, &["admin:all"])?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    #[derive(serde::Deserialize)]
    struct Payload {
        name: String,
        config: crate::enterprise::security::SamlConfig,
        #[allow(dead_code)]
        enabled: Option<bool>,
    }
    let payload: Payload = serde_json::from_str(&payload_json)
        .map_err(|error| topcoat::Error::msg(format!("invalid SAML provider payload: {error}")))?;
    use crate::services::enterprise_service::EnterpriseSecurityError;
    crate::services::enterprise_service::EnterpriseService::register_saml_provider(
        &state,
        payload.name.clone(),
        payload.config,
    )
    .await
    .map_err(|error| match error {
        EnterpriseSecurityError::Init(err) | EnterpriseSecurityError::Operation(err) => {
            topcoat::Error::msg(err.to_string())
        }
    })?;
    Ok(format!("SAML provider registered: {}", payload.name))
}

/// Update a SAML provider (TC-9b D6c).
///
/// Same service call as `PUT /api/enterprise/security/saml/providers/{name}`,
/// whose handler checks `admin:all`, so the guard requires `admin:all` too.
#[cfg(feature = "enterprise")]
#[procedure("/api/topcoat/security/saml/update")]
async fn saml_provider_update(
    cx: &Cx,
    name: String,
    payload_json: String,
) -> topcoat::Result<String> {
    require_write(cx, &["admin:all"])?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    #[derive(serde::Deserialize)]
    struct Payload {
        config: Option<crate::enterprise::security::SamlConfig>,
        enabled: Option<bool>,
    }
    let payload: Payload = serde_json::from_str(&payload_json)
        .map_err(|error| topcoat::Error::msg(format!("invalid SAML provider payload: {error}")))?;
    use crate::services::enterprise_service::EnterpriseSecurityError;
    crate::services::enterprise_service::EnterpriseService::update_saml_provider(
        &state,
        name.clone(),
        payload.config,
        payload.enabled,
    )
    .await
    .map_err(|error| match error {
        EnterpriseSecurityError::Init(err) | EnterpriseSecurityError::Operation(err) => {
            topcoat::Error::msg(err.to_string())
        }
    })?;
    Ok(format!("SAML provider updated: {name}"))
}

/// Delete a SAML provider (TC-9b D6c).
///
/// Same service call as `DELETE /api/enterprise/security/saml/providers/{name}`,
/// whose handler checks `admin:all`, so the guard requires `admin:all` too.
#[cfg(feature = "enterprise")]
#[procedure("/api/topcoat/security/saml/delete")]
async fn saml_provider_delete(cx: &Cx, name: String) -> topcoat::Result<String> {
    require_write(cx, &["admin:all"])?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    use crate::services::enterprise_service::EnterpriseSecurityError;
    crate::services::enterprise_service::EnterpriseService::delete_saml_provider(&state, &name)
        .await
        .map_err(|error| match error {
            EnterpriseSecurityError::Init(err) | EnterpriseSecurityError::Operation(err) => {
                topcoat::Error::msg(err.to_string())
            }
        })?;
    Ok(format!("SAML provider deleted: {name}"))
}

/// Create a security policy (TC-9b D6d).
///
/// Same payload contract as `POST /api/enterprise/security/policies`
/// (`SecurityPolicyCreateRequest` carries `name` plus `policy`), whose axum
/// handler checks `admin:all`, so the guard requires `admin:all` too.
#[cfg(feature = "enterprise")]
#[procedure("/api/topcoat/security/policies/create")]
async fn security_policy_create(cx: &Cx, payload_json: String) -> topcoat::Result<String> {
    require_write(cx, &["admin:all"])?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    #[derive(serde::Deserialize)]
    struct Payload {
        #[allow(dead_code)]
        name: String,
        policy: crate::enterprise::security::SecurityPolicy,
    }
    let payload: Payload = serde_json::from_str(&payload_json).map_err(|error| {
        topcoat::Error::msg(format!("invalid security policy payload: {error}"))
    })?;
    let name = payload.policy.name.clone();
    use crate::services::enterprise_service::EnterpriseSecurityError;
    crate::services::enterprise_service::EnterpriseService::create_security_policy(
        &state,
        payload.policy,
    )
    .await
    .map_err(|error| match error {
        EnterpriseSecurityError::Init(err) | EnterpriseSecurityError::Operation(err) => {
            topcoat::Error::msg(err.to_string())
        }
    })?;
    Ok(format!("Security policy created: {name}"))
}

/// Update a security policy (TC-9b D6d).
///
/// Same flat `SecurityPolicy` body plus path name check as
/// `PUT /api/enterprise/security/policies/{name}`, whose axum handler checks
/// `admin:all`, so the guard requires `admin:all` too.
#[cfg(feature = "enterprise")]
#[procedure("/api/topcoat/security/policies/update")]
async fn security_policy_update(
    cx: &Cx,
    name: String,
    policy_json: String,
) -> topcoat::Result<String> {
    require_write(cx, &["admin:all"])?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    let policy: crate::enterprise::security::SecurityPolicy = serde_json::from_str(&policy_json)
        .map_err(|error| {
            topcoat::Error::msg(format!("invalid security policy payload: {error}"))
        })?;
    if policy.name != name {
        return Err(topcoat::Error::msg(format!(
            "policy name in body '{}' does not match path parameter '{name}'",
            policy.name
        )));
    }
    use crate::services::enterprise_service::EnterpriseSecurityError;
    crate::services::enterprise_service::EnterpriseService::update_security_policy(&state, policy)
        .await
        .map_err(|error| match error {
            EnterpriseSecurityError::Init(err) | EnterpriseSecurityError::Operation(err) => {
                topcoat::Error::msg(err.to_string())
            }
        })?;
    Ok(format!("Security policy updated: {name}"))
}

/// Delete a security policy (TC-9b D6d).
///
/// Same service call as `DELETE /api/enterprise/security/policies/{name}`,
/// whose handler checks `admin:all`, so the guard requires `admin:all` too.
#[cfg(feature = "enterprise")]
#[procedure("/api/topcoat/security/policies/delete")]
async fn security_policy_delete(cx: &Cx, name: String) -> topcoat::Result<String> {
    require_write(cx, &["admin:all"])?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    use crate::services::enterprise_service::EnterpriseSecurityError;
    crate::services::enterprise_service::EnterpriseService::delete_security_policy(&state, &name)
        .await
        .map_err(|error| match error {
            EnterpriseSecurityError::Init(err) | EnterpriseSecurityError::Operation(err) => {
                topcoat::Error::msg(err.to_string())
            }
        })?;
    Ok(format!("Security policy deleted: {name}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Serves the shell on an ephemeral loopback port with a marker axum app.
    async fn serve(state: Option<ApiContext>) -> String {
        let app =
            axum::Router::new().route("/marker", axum::routing::get(|| async { "axum-marker" }));
        let router = topcoat_router(app, state);
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            topcoat::serve(listener, router).await.unwrap();
        });
        // Give the spawned server a moment to accept.
        for _ in 0..50 {
            if tokio::net::TcpStream::connect(addr).await.is_ok() {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        }
        format!("http://{addr}")
    }

    #[tokio::test]
    async fn migrated_pages_answer_200_and_fallbacks_reach_axum() {
        let base = serve(None).await;
        let client = reqwest::Client::new();
        for path in MIGRATED_PAGES {
            let r = client
                .get(format!("{base}{path}"))
                .send()
                .await
                .unwrap_or_else(|e| panic!("{path}: {e}"));
            assert_eq!(r.status(), reqwest::StatusCode::OK, "{path}");
            let body = r.text().await.unwrap();
            // The poll pages render into a `data` div; the static help page
            // and the home/login pages have no wire to poll.
            if !matches!(*path, "/ui/help" | "/ui" | "/ui/auth" | "/ui/login") {
                assert!(body.contains("id=\"data\""), "{path} lost its data div");
            }
        }
        // Everything else still reaches the axum app through the catch-all.
        let r = client.get(format!("{base}/marker")).send().await.unwrap();
        assert_eq!(r.status(), reqwest::StatusCode::OK);
        assert_eq!(r.text().await.unwrap(), "axum-marker");
    }

    /// TC-9b script-escape repair: every ported page renders its inline
    /// script verbatim through `RawScript`. Topcoat escapes dynamic text,
    /// which corrupts JS inside a raw-text `<script>` element (`&&` becomes
    /// `&amp;&amp;`, `=>` becomes `=&gt;`), so the rendered body must carry
    /// the unescaped markers and none of the escaped forms.
    #[tokio::test]
    async fn ported_pages_render_scripts_unescaped() {
        let base = serve(None).await;
        let client = reqwest::Client::new();
        #[cfg_attr(not(feature = "enterprise"), allow(unused_mut))]
        let mut paths: Vec<&str> = vec![
            "/ui/status",
            "/ui/health",
            "/ui/metrics",
            "/ui/jobs",
            "/ui/memory",
            "/ui/discovery",
            "/ui/rewards",
            "/ui/ops",
            "/ui/instances",
            "/ui/topology",
            "/ui/grid",
            "/ui/workers",
            "/ui/libs",
            "/ui/vm",
            "/ui/raid",
            "/admin/workers",
            "/admin/instances",
            "/admin",
            "/admin/audit",
        ];
        #[cfg(feature = "enterprise")]
        paths.extend([
            "/admin/tenants",
            "/admin/telegram-seats",
            "/admin/seed-inventory",
            "/admin/security",
            "/admin/security-advisories",
            "/admin/grid-verification",
            "/admin/grid-replication-pricing",
            "/admin/payout-batch",
            "/admin/network-profiles",
            "/admin/vm",
            "/admin/libs",
            "/admin/raid",
        ]);
        // The ai-ml script is empty without the `ml` feature (honest
        // unavailable page), so it carries arrow markers only with `ml`.
        #[cfg(all(feature = "enterprise", feature = "ml"))]
        paths.push("/admin/ai-ml");
        for path in paths {
            let body = client
                .get(format!("{base}{path}"))
                .send()
                .await
                .unwrap_or_else(|e| panic!("{path}: {e}"))
                .text()
                .await
                .unwrap();
            assert!(
                body.contains("=>"),
                "{path} lost its unescaped arrow functions"
            );
            assert!(
                !body.contains("=&gt;"),
                "{path} renders escaped script text (=&gt;)"
            );
            assert!(
                !body.contains("&amp;&amp;"),
                "{path} renders escaped script text (&amp;&amp;)"
            );
        }
        // Pages whose glue uses `&&` (wire renderer / security / tenants /
        // instances / network profiles) must keep it verbatim, not only
        // avoid the escaped form.
        #[cfg_attr(not(feature = "enterprise"), allow(unused_mut))]
        let mut and_paths: Vec<&str> = vec!["/admin/instances"];
        #[cfg(feature = "enterprise")]
        and_paths.extend([
            "/admin/tenants",
            "/admin/security",
            "/admin/telegram-seats",
            "/admin/network-profiles",
        ]);
        for path in and_paths {
            let body = client
                .get(format!("{base}{path}"))
                .send()
                .await
                .unwrap_or_else(|e| panic!("{path}: {e}"))
                .text()
                .await
                .unwrap();
            assert!(body.contains("&&"), "{path} lost its unescaped &&");
        }
    }

    /// TC-9d theme/i18n parity: every Topcoat page carries the shared
    /// chrome — legacy preference keys (`poolai_theme`,
    /// `poolai_ui_lang`), the three theme toggles, the en/uk language
    /// toggle and CSS variables generated from the legacy theme
    /// tokens — so primed visual/axe preferences are really applied
    /// instead of silently rendering unstyled English.
    #[tokio::test]
    async fn every_page_carries_theme_i18n_chrome_tc9d() {
        // Token values come from the legacy constants, never a copy.
        let css = chrome_css();
        for theme in [
            &crate::ui::DARK_THEME,
            &crate::ui::LIGHT_THEME,
            &crate::ui::HIGH_CONTRAST_THEME,
        ] {
            assert!(
                css.contains(&format!("[data-poolai-theme=\"{}\"]", theme.name)),
                "chrome css lost the {} selector",
                theme.name
            );
            assert!(
                css.contains(&format!("--bg: {};", theme.background)),
                "chrome css drifted from the legacy {} background",
                theme.name
            );
            assert!(
                css.contains(&format!("--text: {};", theme.text)),
                "chrome css drifted from the legacy {} text",
                theme.name
            );
        }
        let base = serve(None).await;
        let client = reqwest::Client::new();
        #[cfg_attr(not(feature = "enterprise"), allow(unused_mut))]
        let mut paths: Vec<&str> = vec![
            "/ui",
            "/ui/auth",
            "/ui/login",
            "/ui/status",
            "/ui/health",
            "/ui/metrics",
            "/ui/jobs",
            "/ui/memory",
            "/ui/discovery",
            "/ui/rewards",
            "/ui/ops",
            "/ui/instances",
            "/ui/topology",
            "/ui/grid",
            "/ui/workers",
            "/ui/libs",
            "/ui/vm",
            "/ui/raid",
            "/ui/help",
            "/admin",
            "/admin/audit",
            "/admin/workers",
            "/admin/instances",
        ];
        #[cfg(feature = "enterprise")]
        paths.extend([
            "/admin/tenants",
            "/admin/ai-ml",
            "/admin/telegram-seats",
            "/admin/seed-inventory",
            "/admin/security",
            "/admin/security-advisories",
            "/admin/grid-verification",
            "/admin/grid-replication-pricing",
            "/admin/payout-batch",
            "/admin/network-profiles",
            "/admin/vm",
            "/admin/monitoring",
            "/admin/jobs",
            "/admin/grid-pricing",
            "/admin/updates-compat",
            "/admin/topology",
            "/admin/users",
            "/admin/config",
            "/admin/libs",
            "/admin/raid",
        ]);
        for path in paths {
            let body = client
                .get(format!("{base}{path}"))
                .send()
                .await
                .unwrap_or_else(|e| panic!("{path}: {e}"))
                .text()
                .await
                .unwrap();
            for marker in [
                "id=\"poolai-chrome\"",
                "id=\"poolai-theme-toggle\"",
                "id=\"poolai-lang-toggle\"",
                "data-theme-set=\"dark\"",
                "data-theme-set=\"light\"",
                "data-theme-set=\"high-contrast\"",
                "data-lang-set=\"en\"",
                "data-lang-set=\"uk\"",
                "poolai_theme",
                "poolai_ui_lang",
                "data-poolai-theme",
                "[data-poolai-theme=\"light\"]",
                "[data-poolai-theme=\"high-contrast\"]",
                "Високий контраст",
                "poolai:langchange",
            ] {
                assert!(body.contains(marker), "{path} lost chrome {marker}");
            }
        }
    }

    /// TC-9d body i18n slice 1: every static title/heading literal in
    /// this file has a UK row, the table is sorted and unique, and
    /// the generated chrome script carries the table plus the
    /// first-text-node rewrite (nested count spans survive).
    #[test]
    fn page_headings_i18n_table_is_complete_tc9d() {
        assert_eq!(PAGE_HEADINGS_UK.len(), 112);
        for pair in PAGE_HEADINGS_UK.windows(2) {
            assert!(
                pair[0].0 < pair[1].0,
                "table not sorted/unique at {}",
                pair[0].0
            );
        }
        for (en, uk) in PAGE_HEADINGS_UK {
            assert!(!uk.is_empty(), "{en} has empty UK");
        }
        let source = include_str!("topcoat_ui.rs");
        let body = source.split("#[cfg(test)]").next().unwrap();
        let mut checked = 0usize;
        for marker in ["<h1>(\"", "<h2>(\"", "<h3>(\"", "<title>(\""] {
            for rest in body.split(marker).skip(1) {
                let literal = rest.split('"').next().unwrap();
                assert!(
                    PAGE_HEADINGS_UK.iter().any(|(en, _)| *en == literal),
                    "heading {literal:?} missing from PAGE_HEADINGS_UK"
                );
                checked += 1;
            }
        }
        assert!(checked >= 130, "only {checked} heading literals scanned");
        let head = chrome_head().0;
        assert!(head.contains("var PAGE_UK = {"));
        assert!(head.contains("\"Admin Dashboard\":\"Панель адміністратора\""));
        assert!(head.contains("poolaiI18nOrig"));
        assert!(!head.contains("__PAGE_UK__"));
    }

    /// TC-9d body i18n slice 2: every static button/label/table-header
    /// literal and every dynamic `label:`/header-array/row-action
    /// literal in this file has a UK row (headings table counts for
    /// shared keys), the controls table is sorted, unique and does
    /// not repeat heading keys, and the chrome script carries the
    /// merged dictionary, the busy-text guard and the observer that
    /// translates dynamically rendered rows.
    #[test]
    fn page_controls_i18n_table_is_complete_tc9d() {
        assert_eq!(PAGE_CONTROLS_UK.len(), 180);
        for pair in PAGE_CONTROLS_UK.windows(2) {
            assert!(
                pair[0].0 < pair[1].0,
                "table not sorted/unique at {}",
                pair[0].0
            );
        }
        let known = |literal: &str| {
            PAGE_HEADINGS_UK.iter().any(|(en, _)| *en == literal)
                || PAGE_CONTROLS_UK.iter().any(|(en, _)| *en == literal)
        };
        for (en, uk) in PAGE_CONTROLS_UK {
            assert!(!uk.is_empty(), "{en} has empty UK");
            assert!(
                !PAGE_HEADINGS_UK.iter().any(|(h, _)| h == en),
                "{en} repeats a PAGE_HEADINGS_UK key"
            );
        }
        let source = include_str!("topcoat_ui.rs");
        let body = source.split("#[cfg(test)]").next().unwrap();
        let mut checked = 0usize;
        for line in body.lines() {
            // Static literals: <button ...>("Save"), <label ...>("Name"),
            // <th scope="col">("Actions"). Chrome-bar buttons are data-i18n.
            if line.contains("<button") || line.contains("<label") || line.contains("<th") {
                if let Some(rest) = line.split(">(").nth(1) {
                    if let Some(literal) = rest.strip_prefix('"').and_then(|r| r.split('"').next())
                    {
                        assert!(known(literal), "control {literal:?} missing UK row");
                        checked += 1;
                    }
                }
            }
            // Dynamic column/field/action specs: label: 'Name'.
            // Select options ({ value: 'info', label: 'Info' }) are
            // the next slice and excluded.
            if !line.contains("{ value:") {
                for rest in line.split("label: '").skip(1) {
                    let literal = rest.split('\'').next().unwrap();
                    assert!(known(literal), "dynamic label {literal:?} missing UK row");
                    checked += 1;
                }
            }
            // Grid-pricing key/value table headers.
            if let Some(rest) = line.split("gridPricingRow(body, '").nth(1) {
                let literal = rest.split('\'').next().unwrap();
                assert!(known(literal), "pricing header {literal:?} missing UK row");
                checked += 1;
            }
            // Monitoring header arrays.
            if let Some(rest) = line.split("monitoringTable(el, [").nth(1) {
                let array = rest.split(']').next().unwrap();
                for item in array.split('\'').skip(1).step_by(2) {
                    assert!(known(item), "monitoring header {item:?} missing UK row");
                    checked += 1;
                }
            }
        }
        assert!(checked >= 200, "only {checked} control literals scanned");
        // Checkbox labels (text after the nested <input>), header
        // arrays and row-action buttons the line scans cannot see.
        for literal in [
            "Public Dashboard",
            "Enabled",
            "Active",
            "Instance ID",
            "Strategy",
            "Nodes",
            "ID",
            "Resources",
            "Size",
            "Worker",
            "VM",
            "Lease owner",
            "Lease expires",
            "Lease state",
            "Public",
            "Metric",
            "Current Value",
            "Triggered",
            "View",
            "Usage",
            "Quota",
            "Lease",
            "Renew",
            "Patch",
            "View Details",
            "Uninstall",
            "Save Configuration",
            "Restore from Snapshot",
        ] {
            assert!(known(literal), "dynamic control {literal:?} missing UK row");
        }
        let head = chrome_head().0;
        assert!(head.contains("\"Save\":\"Зберегти\""));
        assert!(head.contains("\"Actions\":\"Дії\""));
        assert!(head.contains(
            "'h1, h2, h3, h4, title, button, label, th, option, p, td, span, div, small, a, summary, strong, b, li'"
        ));
        assert!(head.contains("MutationObserver"));
        assert!(head.contains("current !== orig"));
        assert!(!head.contains("__PAGE_UK__"));
    }

    /// TC-9d body i18n slice 3: every static `placeholder`/
    /// `aria-label` literal, every static `option` text and every
    /// config select option label in this file has a UK row
    /// (headings/controls tables count for shared keys), the attrs
    /// table is sorted, unique and repeats no earlier key, and the
    /// chrome script carries the merged dictionary plus the
    /// attribute rewrite with its orig/UK guard.
    #[test]
    fn page_attrs_i18n_table_is_complete_tc9d() {
        assert_eq!(PAGE_ATTRS_UK.len(), 84);
        for pair in PAGE_ATTRS_UK.windows(2) {
            assert!(
                pair[0].0 < pair[1].0,
                "table not sorted/unique at {}",
                pair[0].0
            );
        }
        let known = |literal: &str| {
            PAGE_HEADINGS_UK.iter().any(|(en, _)| *en == literal)
                || PAGE_CONTROLS_UK.iter().any(|(en, _)| *en == literal)
                || PAGE_ATTRS_UK.iter().any(|(en, _)| *en == literal)
        };
        for (en, uk) in PAGE_ATTRS_UK {
            assert!(!uk.is_empty(), "{en} has empty UK");
            assert!(
                !PAGE_HEADINGS_UK.iter().any(|(h, _)| h == en)
                    && !PAGE_CONTROLS_UK.iter().any(|(c, _)| c == en),
                "{en} repeats an earlier i18n key"
            );
        }
        let source = include_str!("topcoat_ui.rs");
        let body = source.split("#[cfg(test)]").next().unwrap();
        let mut checked = 0usize;
        for marker in ["placeholder=\"", "aria-label=\""] {
            for rest in body.split(marker).skip(1) {
                let literal = rest.split('"').next().unwrap();
                assert!(known(literal), "attribute {literal:?} missing UK row");
                checked += 1;
            }
        }
        for line in body.lines() {
            // Static options: <option value="x">("Text")</option> or
            // <option value="x">"Text"</option>. The value may itself
            // contain '>' (comparison operators), so anchor on the
            // text forms, not on the first '>'.
            if line.contains("<option") {
                let literal = if let Some(rest) = line.split(">(").nth(1) {
                    rest.strip_prefix('"').and_then(|r| r.split("\")").next())
                } else {
                    line.split("\">\"").nth(1).and_then(|r| r.split('"').next())
                };
                let literal = literal.expect("option literal not parsed");
                assert!(known(literal), "option {literal:?} missing UK row");
                checked += 1;
            }
            // Config select options the inline script builds:
            // { value: 'info', label: 'Info' }.
            if line.contains("{ value:") {
                for rest in line.split("label: '").skip(1) {
                    let literal = rest.split('\'').next().unwrap();
                    assert!(known(literal), "config option {literal:?} missing UK row");
                    checked += 1;
                }
            }
        }
        assert!(
            checked >= 150,
            "only {checked} attr/option literals scanned"
        );
        let head = chrome_head().0;
        assert!(head.contains("\"Enter password\":\"Введіть пароль\""));
        assert!(head.contains("\"All Levels\":\"Усі рівні\""));
        assert!(head.contains("poolaiI18nPh"));
        assert!(head.contains("poolaiI18nAria"));
        assert!(head.contains("[placeholder], [aria-label]"));
        assert!(!head.contains("__PAGE_UK__"));
    }

    /// TC-9d body i18n slice 4: every dynamic status literal the
    /// inline scripts set (status/hint/badge/empty-state text, busy
    /// button text, confirm/prompt fragments, raid card/stat labels,
    /// value words) and every remaining static body literal has a
    /// UK row, the status/wire tables are sorted, unique and repeat
    /// no earlier key, the wire keys the scripts read are covered,
    /// and the chrome script carries the merged dictionary, the
    /// prefix/suffix status dictionary, the adopt-new-status guard,
    /// characterData observation and `poolaiPageText` for dialogs.
    #[test]
    fn page_status_wire_i18n_tables_are_complete_tc9d() {
        assert_eq!(PAGE_STATUS_UK.len(), 288);
        assert_eq!(PAGE_WIRE_UK.len(), 102);
        for table in [PAGE_STATUS_UK, PAGE_WIRE_UK] {
            for pair in table.windows(2) {
                assert!(
                    pair[0].0 < pair[1].0,
                    "table not sorted/unique at {}",
                    pair[0].0
                );
            }
            for (en, uk) in table {
                assert!(!uk.is_empty(), "{en} has empty UK");
            }
        }
        for (en, _) in PAGE_STATUS_UK {
            assert!(
                !PAGE_HEADINGS_UK.iter().any(|(h, _)| h == en)
                    && !PAGE_CONTROLS_UK.iter().any(|(c, _)| c == en)
                    && !PAGE_ATTRS_UK.iter().any(|(a, _)| a == en),
                "{en} repeats an earlier i18n key"
            );
        }
        for (en, _) in PAGE_WIRE_UK {
            assert!(
                !PAGE_HEADINGS_UK.iter().any(|(h, _)| h == en)
                    && !PAGE_CONTROLS_UK.iter().any(|(c, _)| c == en)
                    && !PAGE_ATTRS_UK.iter().any(|(a, _)| a == en)
                    && !PAGE_STATUS_UK.iter().any(|(s, _)| s == en),
                "{en} repeats an earlier i18n key"
            );
        }
        let known = |literal: &str| {
            PAGE_HEADINGS_UK.iter().any(|(en, _)| *en == literal)
                || PAGE_CONTROLS_UK.iter().any(|(en, _)| *en == literal)
                || PAGE_ATTRS_UK.iter().any(|(en, _)| *en == literal)
                || PAGE_STATUS_UK.iter().any(|(en, _)| *en == literal)
                || PAGE_WIRE_UK.iter().any(|(en, _)| *en == literal)
        };
        // Identifiers and scan artifacts, not prose: the HTTP prefix,
        // the em-dash placeholder, empty/count-paren assignments, a
        // config select value, and ` + x + ` concatenation fragments
        // the line scan cannot split.
        let allow = |literal: &str| {
            matches!(literal, "" | "HTTP " | "—" | "(" | "info") || literal.starts_with(" + ")
        };
        let source = include_str!("topcoat_ui.rs");
        let body = source.split("#[cfg(test)]").next().unwrap();
        let mut checked = 0usize;
        let check = |literal: &str, checked: &mut usize| {
            assert!(
                known(literal) || allow(literal),
                "status {literal:?} missing UK row"
            );
            *checked += 1;
        };
        for line in body.lines() {
            let trimmed = line.trim_start();
            let literals: Vec<&str> = line.split('\'').skip(1).step_by(2).collect();
            // Multiline status/hint ternaries: `? 'Worker created.'`.
            if (trimmed.starts_with("? '") || trimmed.starts_with(": '")) && !literals.is_empty() {
                check(literals[0], &mut checked);
            }
            for marker in [
                "textContent = '",
                "SetStatus('",
                "setStatus('",
                "homePowerAnnounce('",
                "loginShowAlert('",
                "poolaiPageText('",
                "hint: '",
            ] {
                if let Some(rest) = line.split(marker).nth(1) {
                    check(rest.split('\'').next().unwrap(), &mut checked);
                }
            }
            // Inline status ternaries on a textContent line.
            if line.contains("textContent =") {
                for (idx, part) in line.split("? '").enumerate() {
                    if idx > 0 {
                        check(part.split('\'').next().unwrap(), &mut checked);
                    }
                }
                for (idx, part) in line.split(": '").enumerate() {
                    if idx > 0 {
                        check(part.split('\'').next().unwrap(), &mut checked);
                    }
                }
            }
            // Dynamic cells/cards: wireCell('p', 'No jobs yet'),
            // raidCard('id', 'Cluster status'), raidStat(card, 'Mode:').
            for tag in ["p", "td", "span", "h3", "h4"] {
                let marker = format!("wireCell('{tag}', '");
                if let Some(rest) = line.split(&marker).nth(1) {
                    check(rest.split('\'').next().unwrap(), &mut checked);
                }
                let marker = format!("wireCell('{tag}',");
                if let Some(rest) = line.split(&marker).nth(1) {
                    if let Some(ternary) = rest.split("? '").nth(1) {
                        check(ternary.split('\'').next().unwrap(), &mut checked);
                        if let Some(other) = ternary.split(": '").nth(1) {
                            check(other.split('\'').next().unwrap(), &mut checked);
                        }
                    }
                }
            }
            if line.contains("raidCard('") && literals.len() >= 2 {
                check(literals[1], &mut checked);
            }
            if line.contains("raidStat(") && line.contains(", '") && !literals.is_empty() {
                check(literals[0], &mut checked);
            }
            // Empty-state arguments of the table renderers.
            if let Some(rest) = line.split("], 'No").nth(1) {
                check(
                    &format!("No{}", rest.split('\'').next().unwrap()),
                    &mut checked,
                );
            }
            if line.contains("monitoringTable(el, [") {
                if let Some(rest) = line.split("rows, '").nth(1) {
                    check(rest.split('\'').next().unwrap(), &mut checked);
                }
            }
            // Form helper ok/fail texts and raid action texts.
            if (line.contains("vmForm('") || line.contains("raidForm('")) && literals.len() >= 4 {
                check(literals[2], &mut checked);
                check(literals[3], &mut checked);
            }
            if line.contains("raidAction('") {
                for literal in literals.iter().skip(1) {
                    check(literal, &mut checked);
                }
            }
            // Remaining static body text.
            for tag in [
                "p", "div", "span", "a", "summary", "strong", "small", "td", "b", "li",
            ] {
                let marker = format!("<{tag}>");
                let marker_attr = format!("<{tag} ");
                if line.contains(&marker) || line.contains(&marker_attr) {
                    if let Some(rest) = line.split(">(\"").nth(1) {
                        check(rest.split('"').next().unwrap(), &mut checked);
                    }
                }
            }
            // Value words in column specs: `p.enabled ? 'Enabled' : 'Disabled'`.
            if line.contains("value:") {
                if let Some(ternary) = line.split("? '").nth(1) {
                    check(ternary.split('\'').next().unwrap(), &mut checked);
                    if let Some(other) = ternary.split(": '").nth(1) {
                        check(other.split('\'').next().unwrap(), &mut checked);
                    }
                }
                if let Some(rest) = line.split("|| '").nth(1) {
                    check(rest.split('\'').next().unwrap(), &mut checked);
                }
            }
        }
        assert!(checked >= 400, "only {checked} status literals scanned");
        // Literals the line scans cannot see: multiline helper
        // arguments, Rust-rendered hints/labels, topology row labels,
        // jobs header tooltips and aria-label prefixes.
        for literal in [
            "Alert acknowledged",
            "Dashboard created successfully",
            "Alert rule created successfully",
            "Restore from snapshot? This will restore the RAID state from the latest snapshot. This action cannot be undone.",
            "Create a new snapshot? This will capture the current state of all artifacts.",
            "Run garbage collection? This will remove old artifacts that are no longer referenced.",
            "Are you sure you want to trigger RAID rebalancing? This may impact system performance.",
            "Garbage collection completed. Removed ",
            " artifacts.",
            "Login failed",
            "accepted",
            "tenant JSON: ",
            "Live from /api/enterprise/ai-ml (enterprise + ml build).",
            "This build does not include the ml feature, so the AI/ML API is not mounted. Nothing is shown as live.",
            "Live from /api/enterprise/ai-ml/pipeline (enterprise + ml build).",
            "ML pipeline API unavailable. Build with enterprise + ml features to enable AI/ML pipelines.",
            "Accepted",
            "Upgrade required",
            "Unsupported",
            "Latency measurements",
            "Last updated",
            "GPU Memory:",
            "CPU Cores:",
            "System Memory:",
            "Current Load:",
            "Galaxy §4.3.1: worker or peer id holding the active lease (acquire/renew CAS owner).",
            "Monotonic CAS generation; PATCH, renew, and grid result must match this epoch.",
            "Active while lease_expires_at is in the future.",
            "Lease expiry timestamp (Galaxy §4.3.1).",
            "Job persistence backend",
            "Sign in with ",
            "View Details ",
            "Optimization",
            "AutoML",
            "Pipelines",
        ] {
            assert!(known(literal), "dynamic status {literal:?} missing UK row");
        }
        // Wire keys the Topcoat scripts read from API objects; their
        // generic-table headers translate through the th rewrite.
        for key in [
            "store_backend",
            "configured",
            "mode",
            "path",
            "status",
            "created_at",
            "updated_at",
            "username",
            "role",
            "active",
            "enabled",
            "kind",
            "id",
            "instance_id",
            "model_id",
            "worker_id",
            "node_id",
            "lease_owner",
            "lease_epoch",
            "lease_expires_at",
            "current_load",
            "node_count",
            "latency_measurements",
            "last_updated",
            "horizon_depth",
            "artifact_id",
            "sequence",
            "timestamp",
            "cluster_status",
            "replication_status",
            "usage_percent",
            "total_artifacts",
            "total_requests",
            "removed_count",
            "primary_dev_fee_bps",
            "secondary_admin_fee_min_bps",
            "secondary_admin_fee_max_bps",
            "provider_id_at_min",
            "cached_at_secs",
            "freshness",
            "unit_key",
            "task_profile",
            "model_profile",
        ] {
            assert!(known(key), "wire key {key:?} missing UK row");
        }
        let head = chrome_head().0;
        assert!(head.contains("var PAGE_STATUS_UK = {"));
        assert!(head.contains("\"fetch error: \":\"помилка отримання: \""));
        assert!(head.contains("\"store_backend\":\"бекенд сховища\""));
        assert!(head.contains("\"No jobs yet\":\"Завдань ще немає\""));
        assert!(head.contains("poolaiPageText"));
        assert!(head.contains("pageTextUk"));
        assert!(head.contains("characterData"));
        assert!(head.contains("poolaiI18nTitle"));
        assert!(!head.contains("__PAGE_UK__"));
        assert!(!head.contains("__PAGE_STATUS_UK__"));
    }

    /// TC-9b: the admin dashboard page polls every overview wire the legacy
    /// dashboard loaded (read-only, token-aware).
    #[tokio::test]
    async fn admin_dashboard_polls_the_overview_wires() {
        let base = serve(None).await;
        let client = reqwest::Client::new();
        let body = client
            .get(format!("{base}/admin"))
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        for marker in [
            "/api/v1/admin/overview",
            "/api/enterprise/monitoring/alerts",
            "/api/enterprise/audit/events",
            "/api/enterprise/monitoring/metrics",
            "/api/v1/ops/ratio96",
            "/api/v1/gpu-limits",
            "/api/v1/debug/ui-migration",
            "ratio96-store-badge",
        ] {
            assert!(body.contains(marker), "dashboard lost {marker}");
        }
    }

    /// TC-9b: the audit page keeps the legacy filters and store badge wires.
    #[tokio::test]
    async fn admin_audit_page_keeps_filters_and_store_wire() {
        let base = serve(None).await;
        let client = reqwest::Client::new();
        let body = client
            .get(format!("{base}/admin/audit"))
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        for marker in [
            "/api/enterprise/audit/events",
            "min_level",
            "start_time",
            "end_time",
            "/api/enterprise/audit/store",
            "audit-store-badge",
            "audit-level",
        ] {
            assert!(body.contains(marker), "audit page lost {marker}");
        }
    }

    /// TC-9b: the tenant page keeps the legacy list/store wires and reaches
    /// the guarded action endpoints.
    #[cfg(feature = "enterprise")]
    #[tokio::test]
    async fn admin_tenants_page_keeps_legacy_wires() {
        let base = serve(None).await;
        let client = reqwest::Client::new();
        let body = client
            .get(format!("{base}/admin/tenants"))
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        for marker in [
            "/api/enterprise/tenants/store",
            "/api/enterprise/tenants",
            "/api/topcoat/tenants/create",
            "/api/topcoat/tenants/update",
            "/api/topcoat/tenants/delete",
            "tenant-store-badge",
            "tenant-create-form",
            "tenant-edit-form",
        ] {
            assert!(body.contains(marker), "tenants page lost {marker}");
        }
    }

    /// TC-9b: the AI/ML page is honest about the feature state - live wires
    /// only with `ml`, otherwise the not-mounted note and no API calls.
    #[cfg(feature = "enterprise")]
    #[tokio::test]
    async fn admin_ai_ml_page_is_honest_about_feature_state() {
        let base = serve(None).await;
        let client = reqwest::Client::new();
        let body = client
            .get(format!("{base}/admin/ai-ml"))
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        if cfg!(feature = "ml") {
            for marker in [
                "/api/enterprise/ai-ml/status",
                "/api/enterprise/ai-ml/optimization",
                "/api/enterprise/ai-ml/automl",
                "/api/enterprise/ai-ml/federated",
                "/api/enterprise/ai-ml/pipeline",
            ] {
                assert!(body.contains(marker), "ai-ml page lost {marker}");
            }
        } else {
            assert!(body.contains("does not include the ml feature"));
            // No API call wires; the i18n dictionary on every page
            // legitimately carries the hint text naming the path.
            assert!(!body.contains("aiMlSections"));
            assert!(!body.contains("'/api/enterprise/ai-ml/"));
        }
    }

    /// TC-9b: the Telegram seats page keeps the read-only seat wire.
    #[cfg(feature = "enterprise")]
    #[tokio::test]
    async fn admin_telegram_seats_page_keeps_the_seat_wire() {
        let base = serve(None).await;
        let client = reqwest::Client::new();
        let body = client
            .get(format!("{base}/admin/telegram-seats"))
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        assert!(body.contains("/api/v1/grid/telegram-seats"));
        assert!(body.contains("id=\"data\""));
    }

    /// TC-9b: the seed inventory page keeps the read-only inventory wire.
    #[cfg(feature = "enterprise")]
    #[tokio::test]
    async fn admin_seed_inventory_page_keeps_the_inventory_wire() {
        let base = serve(None).await;
        let client = reqwest::Client::new();
        let body = client
            .get(format!("{base}/admin/seed-inventory"))
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        assert!(body.contains("/api/v1/grid/seed-inventory"));
        assert!(body.contains("id=\"data\""));
    }

    /// TC-9b: the advisories page lists the stub wire and the acknowledge
    /// procedure keeps the `admin:all` bar.
    #[cfg(feature = "enterprise")]
    #[tokio::test]
    async fn admin_security_advisories_page_and_ack_bar() {
        use crate::core::user_manager::UserRole;
        use crate::network::auth::generate_token;

        let base = serve(None).await;
        let client = reqwest::Client::new();
        let body = client
            .get(format!("{base}/admin/security-advisories"))
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        assert!(body.contains("/api/v1/admin/security-advisories"));
        assert!(body.contains("/api/topcoat/advisories/acknowledge"));
        assert!(body.contains("id=\"data\""));

        let url = format!("{base}/api/topcoat/advisories/acknowledge");
        let args = serde_json::json!(["CVE-2026-0001"]).to_string();
        // No Authorization header -> 401.
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .body(args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::UNAUTHORIZED);
        // Viewer holds no admin:all -> 403.
        let viewer = generate_token("viewer", UserRole::Viewer).unwrap();
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {viewer}"))
            .body(args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::FORBIDDEN);
        // Admin -> acknowledged.
        let admin = generate_token("admin", UserRole::Admin).unwrap();
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {admin}"))
            .body(args)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::OK);
    }

    /// TC-9b: the grid verification page keeps both read-only wires.
    #[cfg(feature = "enterprise")]
    #[tokio::test]
    async fn admin_grid_verification_page_keeps_both_wires() {
        let base = serve(None).await;
        let client = reqwest::Client::new();
        let body = client
            .get(format!("{base}/admin/grid-verification"))
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        assert!(body.contains("/api/v1/grid/verification-checker/tasks"));
        assert!(body.contains("/api/v1/grid/verification-metrics"));
        assert!(body.contains("id=\"data\""));
    }

    /// TC-9b: the replication/pricing page keeps both read-only counters.
    #[cfg(feature = "enterprise")]
    #[tokio::test]
    async fn admin_grid_replication_pricing_page_keeps_both_counters() {
        let base = serve(None).await;
        let client = reqwest::Client::new();
        let body = client
            .get(format!("{base}/admin/grid-replication-pricing"))
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        assert!(body.contains("/api/v1/grid/replication-metrics"));
        assert!(body.contains("/api/v1/grid/pricing-metrics"));
        assert!(body.contains("id=\"data\""));
    }

    /// TC-9b: the payout batch page keeps the four read-only wires.
    #[cfg(feature = "enterprise")]
    #[tokio::test]
    async fn admin_payout_batch_page_keeps_four_wires() {
        let base = serve(None).await;
        let client = reqwest::Client::new();
        let body = client
            .get(format!("{base}/admin/payout-batch"))
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        for marker in [
            "/api/v1/grid/payout-batch/history?limit=5",
            "/api/v1/grid/settlement-metrics",
            "/api/v1/grid/trust-metrics",
        ] {
            assert!(body.contains(marker), "payout page lost {marker}");
        }
        assert!(body.contains("id=\"data\""));
    }

    /// TC-9b: the network profiles page keeps the list and upsert wires.
    #[cfg(feature = "enterprise")]
    #[tokio::test]
    async fn admin_network_profiles_page_keeps_list_and_upsert() {
        let base = serve(None).await;
        let client = reqwest::Client::new();
        let body = client
            .get(format!("{base}/admin/network-profiles"))
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        assert!(body.contains("/api/v1/grid/network-profiles"));
        assert!(body.contains("network-profile-upsert-form"));
        assert!(body.contains("id=\"data\""));
    }

    /// TC-9b: the admin VM page reuses the guarded VM procedures.
    #[cfg(feature = "enterprise")]
    #[tokio::test]
    async fn admin_vm_page_reuses_the_vm_procedures() {
        let base = serve(None).await;
        let client = reqwest::Client::new();
        let body = client
            .get(format!("{base}/admin/vm"))
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        for marker in [
            "/api/v1/vm/instances",
            "/api/topcoat/vm/create",
            "/api/topcoat/vm/delete",
            "/api/topcoat/vm/action",
        ] {
            assert!(body.contains(marker), "admin vm page lost {marker}");
        }
        assert!(body.contains("id=\"data\""));
    }

    /// TC-9b D6a: the admin security page keeps the two store badges, four
    /// tabs and every read-only wire from the legacy page.
    #[cfg(feature = "enterprise")]
    #[tokio::test]
    async fn admin_security_page_keeps_shell_and_read_wires() {
        let base = serve(None).await;
        let client = reqwest::Client::new();
        let body = client
            .get(format!("{base}/admin/security"))
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        for marker in [
            "/api/enterprise/security/sso/store",
            "/api/enterprise/policy/store",
            "/api/enterprise/security/oauth2/providers",
            "/api/enterprise/security/saml/providers",
            "/api/enterprise/security/policies",
            "/api/v1/admin/secrets/rotation",
            "sso-store-badge",
            "policy-store-badge",
            "data-security-tab=\"oauth2\"",
            "data-security-tab=\"saml\"",
            "data-security-tab=\"policies\"",
            "data-security-tab=\"rotation\"",
            "security-content",
            "/api/topcoat/security/oauth2/create",
            "/api/topcoat/security/oauth2/update",
            "/api/topcoat/security/oauth2/delete",
            "data-security-action",
            "security-oauth2-form",
            "oauth2-mode",
            "oauth2-client-secret",
            "oauth2-enabled",
            "/api/topcoat/security/saml/create",
            "/api/topcoat/security/saml/update",
            "/api/topcoat/security/saml/delete",
            "security-saml-form",
            "saml-mode",
            "saml-certificate",
            "saml-attribute-mapping",
            "saml-enabled",
            "/api/topcoat/security/policies/create",
            "/api/topcoat/security/policies/update",
            "/api/topcoat/security/policies/delete",
            "security-policy-form",
            "policy-mode",
            "policy-ip-ranges",
            "policy-require-mfa",
            "policy-session-timeout",
            "policy-max-failed-attempts",
            "/api/topcoat/secrets/rotate",
            "securityRotation",
            "rotation-rotate",
            "rotation-refresh",
            "dataset.kind",
        ] {
            assert!(body.contains(marker), "admin security page lost {marker}");
        }
        assert!(body.contains("wireRenderTable"));
        assert!(body.contains("wireLoadInto"));
    }

    /// TC-9b D6b: OAuth2 create/update/delete procedures keep the axum
    /// `admin:all` bar (401 without a token, 403 for viewer, admin passes)
    /// and mutate the security manager.
    #[cfg(feature = "enterprise")]
    #[tokio::test]
    async fn oauth2_procedures_keep_the_axum_bars() {
        use crate::core::user_manager::UserRole;
        use crate::network::auth::generate_token;
        use std::sync::Arc;

        let state: ApiContext = Arc::new(crate::core::state::AppState::new());
        let base = serve(Some(state.clone())).await;
        let client = reqwest::Client::new();
        let name = format!("tc9b-oauth2-{}", std::process::id());
        let create_url = format!("{base}/api/topcoat/security/oauth2/create");
        let create_args = serde_json::json!([serde_json::json!({
            "name": name.clone(),
            "config": {
                "client_id": "tc9b-client",
                "client_secret": "tc9b-secret",
                "authorization_url": "https://example.invalid/auth",
                "token_url": "https://example.invalid/token",
                "redirect_uri": "https://example.invalid/callback",
                "scopes": ["openid"]
            },
            "enabled": true
        })
        .to_string()])
        .to_string();

        // No Authorization header -> 401.
        let response = client
            .post(&create_url)
            .header("content-type", "application/json")
            .body(create_args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::UNAUTHORIZED);

        // Viewer lacks admin:all -> 403.
        let viewer = generate_token("viewer", UserRole::Viewer).unwrap();
        let response = client
            .post(&create_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {viewer}"))
            .body(create_args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::FORBIDDEN);

        // Admin registers the provider.
        let admin = generate_token("admin", UserRole::Admin).unwrap();
        let response = client
            .post(&create_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {admin}"))
            .body(create_args)
            .send()
            .await
            .unwrap();
        let code = response.status();
        let body = response.text().await.unwrap();
        assert_eq!(code, reqwest::StatusCode::OK, "body: {body}");
        let stored = state
            .security_manager
            .get_oauth2_provider(&name)
            .await
            .unwrap()
            .expect("registered provider stored");
        assert_eq!(stored.config.client_id, "tc9b-client");

        // Update: viewer 403, admin updates the flag.
        let update_url = format!("{base}/api/topcoat/security/oauth2/update");
        let update_args = serde_json::json!([
            name.clone(),
            serde_json::json!({ "enabled": false }).to_string()
        ])
        .to_string();
        let response = client
            .post(&update_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {viewer}"))
            .body(update_args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::FORBIDDEN);
        let response = client
            .post(&update_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {admin}"))
            .body(update_args)
            .send()
            .await
            .unwrap();
        let code = response.status();
        let body = response.text().await.unwrap();
        assert_eq!(code, reqwest::StatusCode::OK, "body: {body}");
        let stored = state
            .security_manager
            .get_oauth2_provider(&name)
            .await
            .unwrap()
            .expect("updated provider stored");
        assert!(!stored.enabled);

        // Delete: viewer 403, admin removes it.
        let delete_url = format!("{base}/api/topcoat/security/oauth2/delete");
        let delete_args = serde_json::json!([name.clone()]).to_string();
        let response = client
            .post(&delete_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {viewer}"))
            .body(delete_args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::FORBIDDEN);
        let response = client
            .post(&delete_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {admin}"))
            .body(delete_args)
            .send()
            .await
            .unwrap();
        let code = response.status();
        let body = response.text().await.unwrap();
        assert_eq!(code, reqwest::StatusCode::OK, "body: {body}");
        assert!(state
            .security_manager
            .get_oauth2_provider(&name)
            .await
            .unwrap()
            .is_none());
    }

    /// TC-9b D6c: SAML create/update/delete procedures keep the axum
    /// `admin:all` bar (401 without a token, 403 for viewer, admin passes)
    /// and mutate the security manager.
    #[cfg(feature = "enterprise")]
    #[tokio::test]
    async fn saml_procedures_keep_the_axum_bars() {
        use crate::core::user_manager::UserRole;
        use crate::network::auth::generate_token;
        use std::sync::Arc;

        let state: ApiContext = Arc::new(crate::core::state::AppState::new());
        let base = serve(Some(state.clone())).await;
        let client = reqwest::Client::new();
        let name = format!("tc9b-saml-{}", std::process::id());
        let create_url = format!("{base}/api/topcoat/security/saml/create");
        let create_args = serde_json::json!([serde_json::json!({
            "name": name.clone(),
            "config": {
                "entity_id": "https://idp.example.invalid/entity",
                "sso_url": "https://idp.example.invalid/sso",
                "slo_url": null,
                "certificate": "tc9b-certificate",
                "attribute_mapping": { "email": "mail" }
            },
            "enabled": true
        })
        .to_string()])
        .to_string();

        // No Authorization header -> 401.
        let response = client
            .post(&create_url)
            .header("content-type", "application/json")
            .body(create_args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::UNAUTHORIZED);

        // Viewer lacks admin:all -> 403.
        let viewer = generate_token("viewer", UserRole::Viewer).unwrap();
        let response = client
            .post(&create_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {viewer}"))
            .body(create_args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::FORBIDDEN);

        // Admin registers the provider.
        let admin = generate_token("admin", UserRole::Admin).unwrap();
        let response = client
            .post(&create_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {admin}"))
            .body(create_args)
            .send()
            .await
            .unwrap();
        let code = response.status();
        let body = response.text().await.unwrap();
        assert_eq!(code, reqwest::StatusCode::OK, "body: {body}");
        let stored = state
            .security_manager
            .get_saml_provider(&name)
            .await
            .unwrap()
            .expect("registered SAML provider stored");
        assert_eq!(
            stored.config.entity_id,
            "https://idp.example.invalid/entity"
        );
        assert_eq!(
            stored
                .config
                .attribute_mapping
                .get("email")
                .map(String::as_str),
            Some("mail")
        );

        // Update: viewer 403, admin updates the flag.
        let update_url = format!("{base}/api/topcoat/security/saml/update");
        let update_args = serde_json::json!([
            name.clone(),
            serde_json::json!({ "enabled": false }).to_string()
        ])
        .to_string();
        let response = client
            .post(&update_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {viewer}"))
            .body(update_args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::FORBIDDEN);
        let response = client
            .post(&update_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {admin}"))
            .body(update_args)
            .send()
            .await
            .unwrap();
        let code = response.status();
        let body = response.text().await.unwrap();
        assert_eq!(code, reqwest::StatusCode::OK, "body: {body}");
        let stored = state
            .security_manager
            .get_saml_provider(&name)
            .await
            .unwrap()
            .expect("updated SAML provider stored");
        assert!(!stored.enabled);

        // Delete: viewer 403, admin removes it.
        let delete_url = format!("{base}/api/topcoat/security/saml/delete");
        let delete_args = serde_json::json!([name.clone()]).to_string();
        let response = client
            .post(&delete_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {viewer}"))
            .body(delete_args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::FORBIDDEN);
        let response = client
            .post(&delete_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {admin}"))
            .body(delete_args)
            .send()
            .await
            .unwrap();
        let code = response.status();
        let body = response.text().await.unwrap();
        assert_eq!(code, reqwest::StatusCode::OK, "body: {body}");
        assert!(state
            .security_manager
            .get_saml_provider(&name)
            .await
            .unwrap()
            .is_none());
    }

    /// TC-9b D6d: security policy create/update/delete procedures keep the
    /// axum `admin:all` bar (401 without a token, 403 for viewer, admin
    /// passes), use the handler payload shapes and mutate the manager.
    #[cfg(feature = "enterprise")]
    #[tokio::test]
    async fn policies_procedures_keep_the_axum_bars() {
        use crate::core::user_manager::UserRole;
        use crate::network::auth::generate_token;
        use std::sync::Arc;

        let state: ApiContext = Arc::new(crate::core::state::AppState::new());
        let base = serve(Some(state.clone())).await;
        let client = reqwest::Client::new();
        let name = format!("tc9b-policy-{}", std::process::id());
        let create_url = format!("{base}/api/topcoat/security/policies/create");
        let create_payload = serde_json::json!({
            "name": name.clone(),
            "policy": {
                "name": name.clone(),
                "description": "TC-9b policy",
                "allowed_ip_ranges": ["10.0.0.0/8"],
                "require_mfa": false,
                "session_timeout": 3600,
                "max_failed_attempts": 5
            }
        });
        let create_args = serde_json::json!([create_payload.to_string()]).to_string();

        // No Authorization header -> 401.
        let response = client
            .post(&create_url)
            .header("content-type", "application/json")
            .body(create_args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::UNAUTHORIZED);

        // Viewer lacks admin:all -> 403.
        let viewer = generate_token("viewer", UserRole::Viewer).unwrap();
        let response = client
            .post(&create_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {viewer}"))
            .body(create_args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::FORBIDDEN);

        // Admin creates the policy (axum create shape: name + policy).
        let admin = generate_token("admin", UserRole::Admin).unwrap();
        let response = client
            .post(&create_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {admin}"))
            .body(create_args)
            .send()
            .await
            .unwrap();
        let code = response.status();
        let body = response.text().await.unwrap();
        assert_eq!(code, reqwest::StatusCode::OK, "body: {body}");
        let stored = state
            .security_manager
            .get_security_policy(&name)
            .await
            .unwrap()
            .expect("created policy stored");
        assert_eq!(stored.allowed_ip_ranges, vec!["10.0.0.0/8".to_string()]);
        assert!(!stored.require_mfa);

        // Update: viewer 403; admin flat SecurityPolicy body updates it.
        let update_url = format!("{base}/api/topcoat/security/policies/update");
        let updated = serde_json::json!({
            "name": name.clone(),
            "description": "TC-9b policy updated",
            "allowed_ip_ranges": ["192.168.1.0/24"],
            "require_mfa": true,
            "session_timeout": 1800,
            "max_failed_attempts": 3
        });
        let update_args = serde_json::json!([name.clone(), updated.to_string()]).to_string();
        let response = client
            .post(&update_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {viewer}"))
            .body(update_args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::FORBIDDEN);
        let response = client
            .post(&update_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {admin}"))
            .body(update_args)
            .send()
            .await
            .unwrap();
        let code = response.status();
        let body = response.text().await.unwrap();
        assert_eq!(code, reqwest::StatusCode::OK, "body: {body}");
        let stored = state
            .security_manager
            .get_security_policy(&name)
            .await
            .unwrap()
            .expect("updated policy stored");
        assert_eq!(stored.description, "TC-9b policy updated");
        assert!(stored.require_mfa);
        assert_eq!(stored.session_timeout, 1800);

        // Name-vs-path mismatch is rejected without mutating (axum 400 check).
        let mismatch_policy = serde_json::json!({
            "name": "other-policy",
            "description": "must not apply",
            "allowed_ip_ranges": [],
            "require_mfa": false,
            "session_timeout": 60,
            "max_failed_attempts": 1
        });
        let mismatch = serde_json::json!([name.clone(), mismatch_policy.to_string()]).to_string();
        let response = client
            .post(&update_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {admin}"))
            .body(mismatch)
            .send()
            .await
            .unwrap();
        assert!(!response.status().is_success());
        let stored = state
            .security_manager
            .get_security_policy(&name)
            .await
            .unwrap()
            .expect("policy still stored");
        assert_eq!(stored.description, "TC-9b policy updated");

        // Delete: viewer 403, admin removes it.
        let delete_url = format!("{base}/api/topcoat/security/policies/delete");
        let delete_args = serde_json::json!([name.clone()]).to_string();
        let response = client
            .post(&delete_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {viewer}"))
            .body(delete_args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::FORBIDDEN);
        let response = client
            .post(&delete_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {admin}"))
            .body(delete_args)
            .send()
            .await
            .unwrap();
        let code = response.status();
        let body = response.text().await.unwrap();
        assert_eq!(code, reqwest::StatusCode::OK, "body: {body}");
        assert!(state
            .security_manager
            .get_security_policy(&name)
            .await
            .unwrap()
            .is_none());
    }

    /// TC-9b D6e: the secret rotation procedure keeps the axum `admin:all`
    /// bar (401 without token, 403 for viewer, admin rotates), parses the
    /// same `{kind}` argument as `POST /api/v1/admin/secrets/rotate` and
    /// returns the rotation report.
    #[tokio::test]
    async fn secrets_rotate_procedure_keeps_the_axum_bar() {
        use crate::core::user_manager::UserRole;
        use crate::network::auth::generate_token;

        let base = serve(None).await;
        let client = reqwest::Client::new();
        let url = format!("{base}/api/topcoat/secrets/rotate");
        let args = serde_json::json!(["jwt"]).to_string();

        // No Authorization header -> 401.
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .body(args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::UNAUTHORIZED);

        // Viewer lacks admin:all -> 403.
        let viewer = generate_token("viewer", UserRole::Viewer).unwrap();
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {viewer}"))
            .body(args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::FORBIDDEN);

        // Unknown kind is rejected like the axum handler.
        let admin = generate_token("admin", UserRole::Admin).unwrap();
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {admin}"))
            .body(serde_json::json!(["not-a-secret"]).to_string())
            .send()
            .await
            .unwrap();
        assert!(!response.status().is_success());

        // Admin rotates the JWT secret and receives the rotation report.
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {admin}"))
            .body(args)
            .send()
            .await
            .unwrap();
        let code = response.status();
        let body = response.text().await.unwrap();
        assert_eq!(code, reqwest::StatusCode::OK, "body: {body}");
        // Topcoat serializes the String return as a JSON string; unwrap it to
        // the report object when present.
        let encoded: serde_json::Value = serde_json::from_str(&body).expect("response json");
        let report: serde_json::Value = match &encoded {
            serde_json::Value::String(inner) => {
                serde_json::from_str(inner).expect("rotation report json")
            }
            _ => encoded,
        };
        assert_eq!(report["kind"], "jwt", "raw body: {body}");
        assert_eq!(report["success"], true, "raw body: {body}");
        assert!(
            report["hooks"]
                .as_array()
                .is_some_and(|hooks| !hooks.is_empty()),
            "rotation report carries hook results: {body}"
        );
    }

    /// TC-9b D2: the admin instances page renders a table with row actions
    /// and wires create/preview/delete.
    #[tokio::test]
    async fn admin_instances_page_has_row_actions_and_wires() {
        let base = serve(None).await;
        let client = reqwest::Client::new();
        let body = client
            .get(format!("{base}/admin/instances"))
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        for marker in [
            "/api/v1/instance",
            "/api/v1/instance/previews?model_id=",
            "/api/topcoat/instances/create",
            "/api/topcoat/instances/delete",
            "data-instance-view",
            "data-instance-delete",
            "instance-create-form",
        ] {
            assert!(body.contains(marker), "admin instances page lost {marker}");
        }
        assert!(body.contains("id=\"data\""));
        assert!(body.contains("wireRenderTable"));
    }

    /// TC-9b D2: the instance delete procedure keeps the axum auth bar.
    #[tokio::test]
    async fn instance_delete_requires_auth() {
        let base = serve(None).await;
        let client = reqwest::Client::new();
        let response = client
            .post(format!("{base}/api/topcoat/instances/delete"))
            .header("content-type", "application/json")
            .body(serde_json::json!(["missing-instance"]).to_string())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::UNAUTHORIZED);
    }

    /// TC-9b D1: every read-only snapshot page renders wire data through the
    /// shared table renderer instead of dumping raw JSON into a `<pre>`.
    #[cfg(feature = "enterprise")]
    #[tokio::test]
    async fn wires_script_renders_tables_not_raw_json() {
        let base = serve(None).await;
        let client = reqwest::Client::new();
        for path in [
            "/admin/telegram-seats",
            "/admin/seed-inventory",
            "/admin/security-advisories",
            "/admin/grid-verification",
            "/admin/grid-replication-pricing",
            "/admin/payout-batch",
        ] {
            let body = client
                .get(format!("{base}{path}"))
                .send()
                .await
                .unwrap()
                .text()
                .await
                .unwrap();
            assert!(
                body.contains("wireRenderTable") && body.contains("createElement('table')"),
                "{path} does not render wire data as a table"
            );
            assert!(
                body.contains("wireCell('th'") && body.contains("wireCell('td'"),
                "{path} lost the table head/body cells"
            );
            assert!(
                !body.contains("JSON.stringify(JSON.parse(text), null, 2)"),
                "{path} still dumps raw JSON"
            );
        }
    }

    /// TC-9b: tenant procedures keep the axum bars - create/delete are
    /// auth-only, update requires `admin:all`.
    #[cfg(feature = "enterprise")]
    #[tokio::test]
    async fn tenant_procedures_keep_the_axum_bars() {
        use crate::core::user_manager::UserRole;
        use crate::network::auth::generate_token;
        use std::sync::Arc;

        let state: ApiContext = Arc::new(crate::core::state::AppState::new());
        let base = serve(Some(state.clone())).await;
        let client = reqwest::Client::new();
        let name = format!("tc9b-tenant-{}", std::process::id());
        let create_args = serde_json::json!([serde_json::json!({
            "name": name.clone(),
            "config": { "max_workers": 2, "active": true }
        })
        .to_string()])
        .to_string();
        let create_url = format!("{base}/api/topcoat/tenants/create");

        // No Authorization header -> 401.
        let response = client
            .post(&create_url)
            .header("content-type", "application/json")
            .body(create_args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::UNAUTHORIZED);

        // Auth-only bar: a viewer may create, exactly like the axum route.
        let viewer = generate_token("viewer", UserRole::Viewer).unwrap();
        let response = client
            .post(&create_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {viewer}"))
            .body(create_args)
            .send()
            .await
            .unwrap();
        let code = response.status();
        let body = response.text().await.unwrap();
        assert_eq!(code, reqwest::StatusCode::OK, "body: {body}");
        let tenants = state.tenant_manager.list_tenants().await.unwrap();
        let id = tenants
            .iter()
            .find(|tenant| tenant.name == name)
            .expect("created tenant listed")
            .id
            .to_string();

        // Update keeps the handler's admin:all check -> viewer 403.
        let update_url = format!("{base}/api/topcoat/tenants/update");
        let update_args = serde_json::json!([
            id.clone(),
            serde_json::json!({ "active": false }).to_string()
        ])
        .to_string();
        let response = client
            .post(&update_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {viewer}"))
            .body(update_args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::FORBIDDEN);

        let admin = generate_token("admin", UserRole::Admin).unwrap();
        let response = client
            .post(&update_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {admin}"))
            .body(update_args)
            .send()
            .await
            .unwrap();
        let code = response.status();
        let body = response.text().await.unwrap();
        assert_eq!(code, reqwest::StatusCode::OK, "body: {body}");

        // Delete is auth-only: the admin token passes.
        let response = client
            .post(format!("{base}/api/topcoat/tenants/delete"))
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {admin}"))
            .body(serde_json::json!([id]).to_string())
            .send()
            .await
            .unwrap();
        let code = response.status();
        let body = response.text().await.unwrap();
        assert_eq!(code, reqwest::StatusCode::OK, "body: {body}");
    }

    /// TC-9b: the write procedure fails closed (401/403) and the allowed
    /// role performs the mutation.
    #[tokio::test]
    async fn memory_register_guards_write_and_mutates() {
        use crate::core::user_manager::UserRole;
        use crate::network::auth::generate_token;

        let base = serve(None).await;
        let client = reqwest::Client::new();
        let shard_id = format!("tc9b-shard-{}", std::process::id());
        let args = format!("[\"artifact-a\",\"1.0\",\"{shard_id}\",\"\"]");
        let url = format!("{base}/api/topcoat/memory/register");

        // No Authorization header -> 401, no mutation.
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .body(args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::UNAUTHORIZED);

        // Viewer holds no write permission -> 403.
        let viewer = generate_token("viewer", UserRole::Viewer).unwrap();
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {viewer}"))
            .body(args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::FORBIDDEN);

        // Operator holds write:jobs (the legacy form allowed operator) -> stored.
        let operator = generate_token("operator", UserRole::Operator).unwrap();
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {operator}"))
            .body(args)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::OK);
        let listed = MemoryShardStore::global().list().unwrap();
        assert!(listed.iter().any(|shard| shard.shard_id.0 == shard_id));
    }

    /// TC-9b: the rewards write procedure requires `write:all`, fails closed,
    /// and the admin case reaches the real rewards engine through the context.
    #[tokio::test]
    async fn reward_create_requires_admin_and_creates() {
        use crate::core::user_manager::UserRole;
        use crate::network::auth::generate_token;
        use std::sync::Arc;

        let state: ApiContext = Arc::new(crate::core::state::AppState::new());
        let base = serve(Some(state.clone())).await;
        let client = reqwest::Client::new();
        let user_id = format!("tc9b-user-{}", std::process::id());
        let args =
            format!("[\"{user_id}\",\"Performance\",\"Gold\",\"10.0\",\"tc9b reward\",\"{{}}\"]");
        let url = format!("{base}/api/topcoat/rewards/create");

        // No Authorization header -> 401, no mutation.
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .body(args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::UNAUTHORIZED);

        // Operator holds write:jobs but not write:all -> 403.
        let operator = generate_token("operator", UserRole::Operator).unwrap();
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {operator}"))
            .body(args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::FORBIDDEN);

        // Admin holds write:all -> the reward is created in the engine.
        let admin = generate_token("admin", UserRole::Admin).unwrap();
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {admin}"))
            .body(args)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::OK);
        let created = RewardsService::user_rewards(&state, &user_id).await;
        assert_eq!(created.len(), 1);
        assert_eq!(created[0].user_id, user_id);
    }

    /// TC-9b: the jobs write procedure keeps the API guard semantics and
    /// stores the job through the shared create path.
    #[tokio::test]
    async fn job_create_guards_write_and_stores() {
        use crate::core::user_manager::UserRole;
        use crate::job::JobStore;
        use crate::network::auth::generate_token;
        use std::sync::Arc;

        let state: ApiContext = Arc::new(crate::core::state::AppState::new());
        let base = serve(Some(state)).await;
        let client = reqwest::Client::new();
        let payload = "{\"kind\":\"inference\",\"priority\":1}";
        let args = format!("[{}]", serde_json::Value::String(payload.to_string()));
        let url = format!("{base}/api/topcoat/jobs/create");

        // No Authorization header -> 401, no job.
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .body(args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::UNAUTHORIZED);

        // Viewer holds no write permission -> 403.
        let viewer = generate_token("viewer", UserRole::Viewer).unwrap();
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {viewer}"))
            .body(args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::FORBIDDEN);

        // Operator holds write:jobs -> the job lands in the shared store.
        let operator = generate_token("operator", UserRole::Operator).unwrap();
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {operator}"))
            .body(args)
            .send()
            .await
            .unwrap();
        let code = response.status();
        let body = response.text().await.unwrap();
        assert_eq!(code, reqwest::StatusCode::OK, "body: {body}");
        let id: String = serde_json::from_str(&body).unwrap_or_else(|_| body.clone());
        assert!(
            JobStore::global().get(&id).unwrap().is_some(),
            "body: {body}"
        );
    }

    /// TC-9b: the users write procedure requires admin:all and creates.
    #[tokio::test]
    async fn user_create_requires_admin_and_creates() {
        use crate::core::user_manager::UserRole;
        use crate::network::auth::generate_token;
        use std::sync::Arc;

        let state: ApiContext = Arc::new(crate::core::state::AppState::new());
        let base = serve(Some(state.clone())).await;
        let client = reqwest::Client::new();
        let username = format!("tc9b-user-{}", std::process::id());
        let args = format!("[\"{username}\",\"secret-pass\",\"Viewer\"]");
        let url = format!("{base}/api/topcoat/users/create");

        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .body(args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::UNAUTHORIZED);

        let operator = generate_token("operator", UserRole::Operator).unwrap();
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {operator}"))
            .body(args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::FORBIDDEN);

        let admin = generate_token("admin", UserRole::Admin).unwrap();
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {admin}"))
            .body(args)
            .send()
            .await
            .unwrap();
        let code = response.status();
        let body = response.text().await.unwrap();
        assert_eq!(code, reqwest::StatusCode::OK, "body: {body}");
        let stored = state
            .user_manager
            .get_user_by_username(&username)
            .await
            .unwrap();
        assert!(stored.is_some());
    }

    /// TC-9b: the workers create/delete procedures keep the API's auth-only
    /// bar (the Admin/Operator check is page JS, not server-side).
    #[tokio::test]
    async fn worker_procedures_keep_the_auth_only_bar() {
        use crate::core::user_manager::UserRole;
        use crate::network::auth::generate_token;
        use std::sync::Arc;

        let state: ApiContext = Arc::new(crate::core::state::AppState::new());
        let base = serve(Some(state)).await;
        let client = reqwest::Client::new();
        let create_url = format!("{base}/api/topcoat/workers/create");
        // Invalid id: validation runs before the pool is touched, so the
        // status shows how far the request got.
        let payload = serde_json::json!({ "worker_id": "bad id!" }).to_string();
        let args = format!("[{}]", serde_json::Value::String(payload));

        let response = client
            .post(&create_url)
            .header("content-type", "application/json")
            .body(args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::UNAUTHORIZED);

        // Auth-only: a Viewer token passes the guard and reaches the shared
        // validation (Topcoat maps procedure errors to 500, the codebase
        // convention) - it must never be 401/403 (no invented role gate).
        let viewer = generate_token("viewer", UserRole::Viewer).unwrap();
        let response = client
            .post(&create_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {viewer}"))
            .body(args)
            .send()
            .await
            .unwrap();
        let code = response.status();
        assert!(
            code != reqwest::StatusCode::UNAUTHORIZED && code != reqwest::StatusCode::FORBIDDEN,
            "auth-only bar must pass a Viewer token, got {code}"
        );

        // Delete keeps the same bar: no token 401, token never 401/403.
        let delete_url = format!("{base}/api/topcoat/workers/delete");
        let response = client
            .post(&delete_url)
            .header("content-type", "application/json")
            .body("[\"no-such-worker\"]")
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::UNAUTHORIZED);
        let response = client
            .post(&delete_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {viewer}"))
            .body("[\"no-such-worker\"]")
            .send()
            .await
            .unwrap();
        let code = response.status();
        assert!(
            code != reqwest::StatusCode::UNAUTHORIZED && code != reqwest::StatusCode::FORBIDDEN,
            "auth-only bar must pass a Viewer token, got {code}"
        );
    }

    /// TC-9b: the libs install procedure keeps the API's auth-only bar.
    #[tokio::test]
    async fn library_install_procedure_is_auth_only() {
        use crate::core::user_manager::UserRole;
        use crate::network::auth::generate_token;
        use std::sync::Arc;

        let state: ApiContext = Arc::new(crate::core::state::AppState::new());
        let base = serve(Some(state)).await;
        let client = reqwest::Client::new();
        let url = format!("{base}/api/topcoat/libs/install");

        // No Authorization header -> 401.
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .body("[\"fixture-lib\",\"latest\"]")
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::UNAUTHORIZED);

        // Auth-only bar: a Viewer token passes the guard (no library manager
        // in the bare test state, so the service fails - never 401/403).
        let viewer = generate_token("viewer", UserRole::Viewer).unwrap();
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {viewer}"))
            .body("[\"fixture-lib\",\"latest\"]")
            .send()
            .await
            .unwrap();
        let code = response.status();
        assert!(
            code != reqwest::StatusCode::UNAUTHORIZED && code != reqwest::StatusCode::FORBIDDEN,
            "auth-only bar must pass a Viewer token, got {code}"
        );
    }

    /// TC-9b: the raid artifact delete procedure keeps the API's auth-only bar.
    #[tokio::test]
    async fn raid_artifact_delete_procedure_is_auth_only() {
        use crate::core::user_manager::UserRole;
        use crate::network::auth::generate_token;
        use std::sync::Arc;

        let state: ApiContext = Arc::new(crate::core::state::AppState::new());
        let base = serve(Some(state)).await;
        let client = reqwest::Client::new();
        let url = format!("{base}/api/topcoat/raid/artifact/delete");
        let args = "[\"00000000-0000-0000-0000-000000000000\"]";

        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .body(args)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::UNAUTHORIZED);

        // Auth-only bar: the Viewer token passes the guard; the RAID service
        // outcome (no manager in the bare test state) is never 401/403.
        let viewer = generate_token("viewer", UserRole::Viewer).unwrap();
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {viewer}"))
            .body(args)
            .send()
            .await
            .unwrap();
        let code = response.status();
        assert!(
            code != reqwest::StatusCode::UNAUTHORIZED && code != reqwest::StatusCode::FORBIDDEN,
            "auth-only bar must pass a Viewer token, got {code}"
        );
    }

    /// TC-9b: the scheduler procedure keeps the jobs guard and runs a tick.
    #[tokio::test]
    async fn job_schedule_guards_write() {
        use crate::core::user_manager::UserRole;
        use crate::network::auth::generate_token;
        use std::sync::Arc;

        let state: ApiContext = Arc::new(crate::core::state::AppState::new());
        let base = serve(Some(state)).await;
        let client = reqwest::Client::new();
        let url = format!("{base}/api/topcoat/jobs/schedule");

        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .body("[]")
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::UNAUTHORIZED);

        let viewer = generate_token("viewer", UserRole::Viewer).unwrap();
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {viewer}"))
            .body("[]")
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::FORBIDDEN);

        let operator = generate_token("operator", UserRole::Operator).unwrap();
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {operator}"))
            .body("[]")
            .send()
            .await
            .unwrap();
        let code = response.status();
        let body = response.text().await.unwrap();
        assert_eq!(code, reqwest::StatusCode::OK, "body: {body}");
        assert!(body.contains("scheduled="), "body: {body}");
    }

    /// TC-9b: the VM create procedure keeps the `write:vm`/`write:all` guard
    /// and stores the instance in the attached manager.
    #[cfg(feature = "test-utils")]
    #[tokio::test]
    async fn vm_create_guards_write_and_stores() {
        use crate::core::user_manager::UserRole;
        use crate::network::auth::generate_token;
        use std::sync::Arc;

        let state: ApiContext = Arc::new(crate::core::state::AppState::new());
        let manager = Arc::new(crate::vm::VmManager::new());
        state.attach_vm_manager_for_test(manager.clone()).unwrap();
        let base = serve(Some(state)).await;
        let client = reqwest::Client::new();
        let args = "[\"tc9b-vm\",\"ProcessSandbox\"]";
        let url = format!("{base}/api/topcoat/vm/create");

        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .body(args)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::UNAUTHORIZED);

        // Operator holds write:jobs/workers/models but not write:vm -> 403.
        let operator = generate_token("operator", UserRole::Operator).unwrap();
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {operator}"))
            .body(args)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::FORBIDDEN);

        let admin = generate_token("admin", UserRole::Admin).unwrap();
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {admin}"))
            .body(args)
            .send()
            .await
            .unwrap();
        let code = response.status();
        let body = response.text().await.unwrap();
        assert_eq!(code, reqwest::StatusCode::OK, "body: {body}");
        let listed = manager.list_instances().await;
        assert!(listed.iter().any(|instance| instance.name == "tc9b-vm"));
    }

    /// TC-9b: the lease procedures keep the jobs guard and drive the store.
    #[tokio::test]
    async fn job_lease_procedures_guard_and_drive_store() {
        use crate::core::user_manager::UserRole;
        use crate::job::JobStore;
        use crate::network::auth::generate_token;
        use std::sync::Arc;

        let state: ApiContext = Arc::new(crate::core::state::AppState::new());
        let base = serve(Some(state)).await;
        let client = reqwest::Client::new();
        let operator = generate_token("operator", UserRole::Operator).unwrap();

        // Create a job through the write procedure to lease it.
        let create_url = format!("{base}/api/topcoat/jobs/create");
        let payload = "{\"kind\":\"inference\",\"priority\":1}";
        let create_args = format!("[{}]", serde_json::Value::String(payload.to_string()));
        let body = client
            .post(&create_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {operator}"))
            .body(create_args)
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        let job_id: String = serde_json::from_str(&body).unwrap_or(body);

        let lease_url = format!("{base}/api/topcoat/jobs/lease");
        let lease_args = format!("[\"{job_id}\",\"tc9b-owner\"]");

        let response = client
            .post(&lease_url)
            .header("content-type", "application/json")
            .body(lease_args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::UNAUTHORIZED);

        let viewer = generate_token("viewer", UserRole::Viewer).unwrap();
        let response = client
            .post(&lease_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {viewer}"))
            .body(lease_args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::FORBIDDEN);

        let response = client
            .post(&lease_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {operator}"))
            .body(lease_args)
            .send()
            .await
            .unwrap();
        let code = response.status();
        let body = response.text().await.unwrap();
        assert_eq!(code, reqwest::StatusCode::OK, "body: {body}");

        // Renew with the epoch the store holds after the acquire.
        let stored = JobStore::global().get(&job_id).unwrap().unwrap();
        let epoch = stored.lease_epoch.unwrap();
        let renew_url = format!("{base}/api/topcoat/jobs/lease/renew");
        let renew_args = format!("[\"{job_id}\",\"{epoch}\"]");
        let response = client
            .post(&renew_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {operator}"))
            .body(renew_args)
            .send()
            .await
            .unwrap();
        let code = response.status();
        let body = response.text().await.unwrap();
        assert_eq!(code, reqwest::StatusCode::OK, "body: {body}");
    }

    /// Creates a job through the write procedure and returns its id.
    async fn create_job(base: &str, operator: &str) -> String {
        let client = reqwest::Client::new();
        let payload = "{\"kind\":\"inference\",\"priority\":1}";
        let args = format!("[{}]", serde_json::Value::String(payload.to_string()));
        let body = client
            .post(format!("{base}/api/topcoat/jobs/create"))
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {operator}"))
            .body(args)
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        serde_json::from_str(&body).unwrap_or(body)
    }

    /// TC-9b: the patch procedure keeps the jobs guard and updates the status.
    #[tokio::test]
    async fn job_patch_guards_write_and_updates() {
        use crate::core::user_manager::UserRole;
        use crate::job::{JobStatus, JobStore};
        use crate::network::auth::generate_token;
        use std::sync::Arc;

        let state: ApiContext = Arc::new(crate::core::state::AppState::new());
        let base = serve(Some(state)).await;
        let client = reqwest::Client::new();
        let operator = generate_token("operator", UserRole::Operator).unwrap();
        let job_id = create_job(&base, &operator).await;

        let patch_url = format!("{base}/api/topcoat/jobs/patch");
        let patch_args = format!("[\"{job_id}\",\"scheduled\",\"\"]");

        let response = client
            .post(&patch_url)
            .header("content-type", "application/json")
            .body(patch_args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::UNAUTHORIZED);

        let viewer = generate_token("viewer", UserRole::Viewer).unwrap();
        let response = client
            .post(&patch_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {viewer}"))
            .body(patch_args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::FORBIDDEN);

        let response = client
            .post(&patch_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {operator}"))
            .body(patch_args)
            .send()
            .await
            .unwrap();
        let code = response.status();
        let body = response.text().await.unwrap();
        assert_eq!(code, reqwest::StatusCode::OK, "body: {body}");
        let stored = JobStore::global().get(&job_id).unwrap().unwrap();
        assert_eq!(stored.status, JobStatus::Scheduled);
    }

    /// TC-9b: raid artifact create keeps the API's auth-only bar and stores
    /// the decoded bytes in the attached manager.
    #[cfg(feature = "test-utils")]
    #[tokio::test]
    async fn raid_artifact_create_requires_auth_and_stores() {
        use crate::core::user_manager::UserRole;
        use crate::network::auth::generate_token;
        use crate::raid::{RaidConfig, RaidManager};
        use std::sync::Arc;

        let temp = tempfile::TempDir::new().unwrap();
        let mut config = RaidConfig::default_for_platform();
        config.base_path = temp.path().to_path_buf();
        let manager = Arc::new(RaidManager::new(config));
        let state: ApiContext = Arc::new(crate::core::state::AppState::new());
        state.attach_raid_manager_for_test(manager.clone()).unwrap();
        let base = serve(Some(state)).await;
        let client = reqwest::Client::new();
        let args = "[\"tc9b-artifact\",\"aGVsbG8=\"]";
        let url = format!("{base}/api/topcoat/raid/artifact/create");

        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .body(args)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::UNAUTHORIZED);

        // The API route is auth-only: any valid role passes (documented gap,
        // UIX-8.1/8.2), so the procedure must not be stricter than the API.
        let viewer = generate_token("viewer", UserRole::Viewer).unwrap();
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {viewer}"))
            .body(args)
            .send()
            .await
            .unwrap();
        let code = response.status();
        let body = response.text().await.unwrap();
        assert_eq!(code, reqwest::StatusCode::OK, "body: {body}");
        let stored = manager.list_artifacts().await;
        assert!(stored
            .iter()
            .any(|artifact| artifact.name == "tc9b-artifact"));
    }

    /// TC-9b: instance create keeps the API's auth-only bar and stores the
    /// instance in the attached manager.
    #[cfg(feature = "test-utils")]
    #[tokio::test]
    async fn instance_create_requires_auth_and_stores() {
        use crate::core::user_manager::UserRole;
        use crate::network::auth::generate_token;
        use crate::runtime::instance::InstanceManager;
        use std::sync::Arc;

        let state: ApiContext = Arc::new(crate::core::state::AppState::new());
        let manager = Arc::new(tokio::sync::RwLock::new(InstanceManager::new()));
        state
            .attach_instance_manager_for_test(manager.clone())
            .unwrap();
        let base = serve(Some(state)).await;
        let client = reqwest::Client::new();
        let payload = "{\"instance\":{\"model_id\":\"tc9b-model\"}}";
        let args = format!("[{}]", serde_json::Value::String(payload.to_string()));
        let url = format!("{base}/api/topcoat/instances/create");

        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .body(args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::UNAUTHORIZED);

        // The API route is auth-only: any valid role passes (documented gap,
        // UIX-8.1/8.2), so the procedure must not be stricter than the API.
        let viewer = generate_token("viewer", UserRole::Viewer).unwrap();
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {viewer}"))
            .body(args)
            .send()
            .await
            .unwrap();
        let code = response.status();
        let body = response.text().await.unwrap();
        assert_eq!(code, reqwest::StatusCode::OK, "body: {body}");
        let listed = manager.read().await.list_instances().await;
        assert!(listed
            .iter()
            .any(|instance| instance.model_id == "tc9b-model"));
    }

    /// TC-9b: the VM delete procedure keeps the delete:all/write:vm guard.
    #[cfg(feature = "test-utils")]
    #[tokio::test]
    async fn vm_delete_guards_write_and_removes() {
        use crate::core::user_manager::UserRole;
        use crate::network::auth::generate_token;
        use crate::vm::{VmIsolation, VmResources};
        use std::sync::Arc;

        let state: ApiContext = Arc::new(crate::core::state::AppState::new());
        let manager = Arc::new(crate::vm::VmManager::new());
        state.attach_vm_manager_for_test(manager.clone()).unwrap();
        let base = serve(Some(state)).await;
        let client = reqwest::Client::new();
        let resources = VmResources {
            cpu_cores: 1,
            memory_mb: 256,
            gpu_required: false,
            gpu_scheduling_policy: None,
        };
        let instance = manager
            .create_instance(
                "tc9b-del".to_string(),
                resources,
                VmIsolation::ProcessSandbox,
            )
            .await
            .unwrap();
        let id = instance.id.to_string();
        let args = format!("[\"{id}\"]");
        let url = format!("{base}/api/topcoat/vm/delete");

        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .body(args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::UNAUTHORIZED);

        // Operator holds no write:vm/delete:all -> 403.
        let operator = generate_token("operator", UserRole::Operator).unwrap();
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {operator}"))
            .body(args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::FORBIDDEN);

        let admin = generate_token("admin", UserRole::Admin).unwrap();
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {admin}"))
            .body(args)
            .send()
            .await
            .unwrap();
        let code = response.status();
        let body = response.text().await.unwrap();
        assert_eq!(code, reqwest::StatusCode::OK, "body: {body}");
        let listed = manager.list_instances().await;
        assert!(!listed.iter().any(|instance| instance.id.to_string() == id));
    }

    /// TC-9b: the VM action procedure keeps the write guard and starts.
    #[cfg(feature = "test-utils")]
    #[tokio::test]
    async fn vm_action_guards_write_and_starts() {
        use crate::core::user_manager::UserRole;
        use crate::network::auth::generate_token;
        use crate::vm::{VmIsolation, VmResources, VmStatus};
        use std::sync::Arc;

        let state: ApiContext = Arc::new(crate::core::state::AppState::new());
        let manager = Arc::new(crate::vm::VmManager::new());
        state.attach_vm_manager_for_test(manager.clone()).unwrap();
        let base = serve(Some(state)).await;
        let client = reqwest::Client::new();
        let resources = VmResources {
            cpu_cores: 1,
            memory_mb: 256,
            gpu_required: false,
            gpu_scheduling_policy: None,
        };
        let instance = manager
            .create_instance(
                "tc9b-act".to_string(),
                resources,
                VmIsolation::ProcessSandbox,
            )
            .await
            .unwrap();
        let id = instance.id.to_string();
        let args = format!("[\"{id}\",\"start\"]");
        let url = format!("{base}/api/topcoat/vm/action");

        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .body(args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::UNAUTHORIZED);

        let operator = generate_token("operator", UserRole::Operator).unwrap();
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {operator}"))
            .body(args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::FORBIDDEN);

        let admin = generate_token("admin", UserRole::Admin).unwrap();
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {admin}"))
            .body(args)
            .send()
            .await
            .unwrap();
        let code = response.status();
        let body = response.text().await.unwrap();
        assert_eq!(code, reqwest::StatusCode::OK, "body: {body}");
        let listed = manager.list_instances().await;
        let found = listed
            .iter()
            .find(|instance| instance.id.to_string() == id)
            .unwrap();
        assert!(matches!(found.status, VmStatus::Running));
    }

    /// TC-9b: the monitoring page keeps the legacy store badge, metric,
    /// alert, dashboard and alert-rule wires plus both create forms, and
    /// the three write procedures keep the axum `admin:all` /
    /// `write:monitoring` bar (401 without a token, 403 for viewer, admin
    /// creates and acknowledges a real triggered alert).
    #[cfg(feature = "enterprise")]
    #[tokio::test]
    async fn admin_monitoring_page_and_procedures_keep_the_axum_bars() {
        use crate::core::user_manager::UserRole;
        use crate::network::auth::generate_token;
        use std::sync::Arc;

        let state: ApiContext = Arc::new(crate::core::state::AppState::new());
        let base = serve(Some(state.clone())).await;
        let client = reqwest::Client::new();
        let body = client
            .get(format!("{base}/admin/monitoring"))
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        for marker in [
            "monitoring-store-badge",
            "/api/enterprise/monitoring/store",
            "/api/enterprise/monitoring/metrics?metric=",
            "/api/enterprise/monitoring/alerts?acknowledged=false&limit=20",
            "wire && wire.mode",
            "/api/enterprise/monitoring/dashboards",
            "/api/enterprise/monitoring/alert-rules",
            "/api/enterprise/ai-ml/pipeline/demo",
            "/api/topcoat/monitoring/alerts/acknowledge",
            "/api/topcoat/monitoring/dashboards/create",
            "/api/topcoat/monitoring/alert-rules/create",
            "createDashboardForm",
            "createAlertRuleForm",
            "ml-demo-btn",
            "data-alert-ack",
        ] {
            assert!(body.contains(marker), "monitoring page lost {marker}");
        }

        let viewer = generate_token("viewer", UserRole::Viewer).unwrap();
        let admin = generate_token("admin", UserRole::Admin).unwrap();
        let suffix = std::process::id();
        let dashboard_name = format!("tc9b-dashboard-{suffix}");
        let rule_name = format!("tc9b-rule-{suffix}");
        let metric = format!("tc9b_metric_{suffix}");

        // Dashboard create: 401 / 403 / admin ok with the legacy payload.
        let dashboard_url = format!("{base}/api/topcoat/monitoring/dashboards/create");
        let dashboard_payload = serde_json::json!({
            "name": dashboard_name,
            "description": "TC-9b dashboard",
            "metrics": ["cpu_usage", "memory_usage"],
            "layout": null,
            "is_public": true
        });
        let dashboard_args = serde_json::json!([dashboard_payload.to_string()]).to_string();
        let response = client
            .post(&dashboard_url)
            .header("content-type", "application/json")
            .body(dashboard_args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::UNAUTHORIZED);
        let response = client
            .post(&dashboard_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {viewer}"))
            .body(dashboard_args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::FORBIDDEN);
        let response = client
            .post(&dashboard_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {admin}"))
            .body(dashboard_args)
            .send()
            .await
            .unwrap();
        let code = response.status();
        let body = response.text().await.unwrap();
        assert_eq!(code, reqwest::StatusCode::OK, "body: {body}");
        let dashboards = state
            .enterprise_monitoring_manager
            .list_dashboards(None)
            .await
            .unwrap();
        let stored = dashboards
            .iter()
            .find(|dashboard| dashboard.name == dashboard_name)
            .expect("created dashboard stored");
        assert_eq!(stored.metrics, vec!["cpu_usage", "memory_usage"]);
        assert!(stored.is_public);

        // Alert rule create: viewer 403, admin ok with the legacy payload.
        let rule_url = format!("{base}/api/topcoat/monitoring/alert-rules/create");
        let rule_payload = serde_json::json!({
            "name": rule_name,
            "metric": metric,
            "threshold": 1.0,
            "operator": ">",
            "severity": "Warning",
            "enabled": true
        });
        let rule_args = serde_json::json!([rule_payload.to_string()]).to_string();
        let response = client
            .post(&rule_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {viewer}"))
            .body(rule_args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::FORBIDDEN);
        let response = client
            .post(&rule_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {admin}"))
            .body(rule_args)
            .send()
            .await
            .unwrap();
        let code = response.status();
        let body = response.text().await.unwrap();
        assert_eq!(code, reqwest::StatusCode::OK, "body: {body}");
        let rules = state
            .enterprise_monitoring_manager
            .list_alert_rules()
            .await
            .unwrap();
        assert!(rules.iter().any(|rule| rule.name == rule_name));

        // Trigger a real alert through the manager, then acknowledge it:
        // viewer 403, admin ok, acknowledged state stored.
        state
            .enterprise_monitoring_manager
            .record_metric(crate::enterprise::monitoring::MetricDataPoint {
                timestamp: crate::core::time::now(),
                metric: metric.clone(),
                value: 99.0,
                tags: std::collections::HashMap::new(),
                tenant_id: None,
            })
            .await
            .unwrap();
        let alerts = state
            .enterprise_monitoring_manager
            .get_active_alerts(None, None, Some(false))
            .await
            .unwrap();
        let alert = alerts
            .iter()
            .find(|alert| alert.metric == metric)
            .expect("rule triggered an alert");
        let ack_url = format!("{base}/api/topcoat/monitoring/alerts/acknowledge");
        let ack_args = serde_json::json!([alert.id.to_string()]).to_string();
        let response = client
            .post(&ack_url)
            .header("content-type", "application/json")
            .body(ack_args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::UNAUTHORIZED);
        let response = client
            .post(&ack_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {viewer}"))
            .body(ack_args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::FORBIDDEN);
        let response = client
            .post(&ack_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {admin}"))
            .body(ack_args)
            .send()
            .await
            .unwrap();
        let code = response.status();
        let body = response.text().await.unwrap();
        assert_eq!(code, reqwest::StatusCode::OK, "body: {body}");
        let alerts = state
            .enterprise_monitoring_manager
            .get_active_alerts(None, None, Some(true))
            .await
            .unwrap();
        assert!(alerts
            .iter()
            .any(|alert| alert.metric == metric && alert.acknowledged));

        // Invalid alert id is rejected, not acknowledged.
        let bad_args = serde_json::json!(["not-a-uuid"]).to_string();
        let response = client
            .post(&ack_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {admin}"))
            .body(bad_args)
            .send()
            .await
            .unwrap();
        assert!(!response.status().is_success());
    }

    /// TC-9b: the admin jobs page keeps the legacy store badge, lease
    /// columns, role-aware write gate and row actions, writes through the
    /// guarded jobs procedures (never the legacy write APIs), and renders
    /// its script unescaped through `RawScript`.
    #[cfg(feature = "enterprise")]
    #[tokio::test]
    async fn admin_jobs_page_keeps_legacy_wires_and_write_gate() {
        let base = serve(None).await;
        let client = reqwest::Client::new();
        let body = client
            .get(format!("{base}/admin/jobs"))
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        for marker in [
            "/api/v1/jobs",
            "store_backend",
            "jobs-store-badge",
            "jobs-list",
            "jobs-write-hint",
            "job-create-form",
            "job-create-kind",
            "job-lease-owner",
            "job-patch-form",
            "data-jobs-write",
            "data-job-lease",
            "data-job-renew",
            "data-job-patch",
            "canWriteJobs",
            "poolai_role",
            "Read-only: sign in as operator or admin to write jobs.",
            "Lease owner",
            "Lease epoch",
            "Lease state",
            "lease_expires_at",
            "Migrating",
            "/api/topcoat/jobs/create",
            "/api/topcoat/jobs/schedule",
            "/api/topcoat/jobs/lease",
            "/api/topcoat/jobs/lease/renew",
            "/api/topcoat/jobs/patch",
            "setInterval(loadJobs, 10000)",
        ] {
            assert!(body.contains(marker), "admin jobs page lost {marker}");
        }
        // Writes go through the guarded procedures, not the legacy APIs.
        assert!(!body.contains("'/api/v1/jobs/schedule'"));
        assert!(!body.contains("method: 'PATCH'"));
        // RawScript: inline JS renders verbatim, never HTML-escaped.
        assert!(body.contains("=>"), "jobs script lost unescaped =>");
        assert!(body.contains("&&"), "jobs script lost unescaped &&");
        assert!(!body.contains("=&gt;"), "jobs script is HTML-escaped");
        assert!(!body.contains("&amp;&amp;"), "jobs script is HTML-escaped");
    }

    /// TC-9b: the grid pricing page keeps the legacy snapshot form and
    /// defaults, the real pricing wire fields with the L1 freshness rows,
    /// the fee-split strip reconciled with `/metrics`, no wasm glue, and
    /// renders its script unescaped through `RawScript`.
    #[cfg(feature = "enterprise")]
    #[tokio::test]
    async fn admin_grid_pricing_page_keeps_legacy_form_and_wires() {
        let base = serve(None).await;
        let client = reqwest::Client::new();
        let body = client
            .get(format!("{base}/admin/grid-pricing"))
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        for marker in [
            "grid-pricing-form",
            "grid-pricing-task",
            "grid-pricing-model",
            "grid-pricing-unit",
            "grid-pricing-fetch-btn",
            "grid-pricing-panel",
            "grid-pricing-fee-split-strip",
            "inference:text",
            "inference_blended_token",
            "inference_input_token",
            "inference_output_token",
            "gpu_second",
            "job_flat",
            "POOLAI_GALAXY_PRICING_FALLBACK_JSON",
            "/api/v1/grid/pricing?",
            "task_profile",
            "model_profile",
            "unit_key",
            "market_min_usd_micro",
            "poolai_quote_usd_micro",
            "provider_id_at_min",
            "cached_at_secs",
            "cache_age_secs",
            "cache_ttl_secs",
            "cache_fresh_until_secs",
            "cache_stale_until_secs",
            "formatUsdMicro",
            "formatUnixSecs",
            "/api/v1/grid/fee-split-metrics",
            "fee_split_applied_total",
            "primary_dev_fee_bps",
            "secondary_admin_fee_min_bps",
            "secondary_admin_fee_max_bps",
            "galaxy_fee_split_applied_total",
            "loadGridPricingSnapshot",
            "loadGridPricingFeeSplitStrip",
        ] {
            assert!(body.contains(marker), "grid pricing page lost {marker}");
        }
        // The wasm formatters are gone (TC-6); no legacy write surface.
        assert!(!body.contains("poolaiUiWasm"));
        assert!(!body.contains("/ui/wasm/"));
        assert!(!body.contains("method: 'POST'"));
        assert!(!body.contains("method: 'PUT'"));
        assert!(!body.contains("method: 'PATCH'"));
        assert!(!body.contains("method: 'DELETE'"));
        // RawScript: inline JS renders verbatim, never HTML-escaped.
        assert!(body.contains("=>"), "grid pricing script lost unescaped =>");
        assert!(body.contains("&&"), "grid pricing script lost unescaped &&");
        assert!(
            !body.contains("=&gt;"),
            "grid pricing script is HTML-escaped"
        );
        assert!(
            !body.contains("&amp;&amp;"),
            "grid pricing script is HTML-escaped"
        );
    }

    /// TC-9b: the updates-compat page keeps the legacy server-rendered
    /// protocol/policy/capability blocks, the four metrics strips
    /// reconciled with `/metrics`, the verify-release quickstart and the
    /// matrix link, no wasm glue, and renders its script unescaped
    /// through `RawScript`.
    #[cfg(feature = "enterprise")]
    #[tokio::test]
    async fn admin_updates_compat_page_keeps_legacy_blocks_and_strips() {
        let base = serve(None).await;
        let client = reqwest::Client::new();
        let body = client
            .get(format!("{base}/admin/updates-compat"))
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        for marker in [
            "updates-compat-panel",
            "updates-compat-coordinator-protocol",
            "updates-compat-negotiation-status",
            "updates-compat-policy-mode",
            "updates-compat-manifest-url",
            "updates-compat-capability-pk",
            "updates-compat-edge-verification-strip",
            "updates-compat-prefetch-strip",
            "updates-compat-locality-strip",
            "updates-compat-governance-strip",
            "updates-compat-verify-cmd",
            "POOLAI_COORDINATOR_PROTOCOL_VERSION",
            "POOLAI_UPDATE_POLICY",
            "POOLAI_RELEASE_MANIFEST_URL",
            "POOLAI_GALAXY_CAPABILITY_VERIFY_PK_HEX",
            "POOLAI_CAPABILITY_VERIFY_KEY",
            "galaxy_capability_unsigned_rejected_total",
            "poolai-verify-release",
            "SECURITY_HARDENING.md",
            "RELEASE_MANIFEST_SAMPLE.md",
            "/api/v1/grid/edge-verification-metrics",
            "/api/v1/grid/prefetch-metrics",
            "/api/v1/grid/locality-metrics",
            "/api/v1/grid/governance-metrics",
            "/api/v1/grid/update-policy",
            "galaxy_fraud_proof_pending_total",
            "galaxy_prefetch_pull_bytes_total",
            "galaxy_hot_promote_total",
            "poolai_advisory_acknowledged_total",
            "loadUpdatesCompatEdgeVerificationStrip",
            "loadUpdatesCompatPrefetchStrip",
            "loadUpdatesCompatLocalityStrip",
            "loadUpdatesCompatGovernanceStrip",
        ] {
            assert!(body.contains(marker), "updates-compat page lost {marker}");
        }
        // The wasm strip renderers are gone (TC-6); no legacy write surface.
        assert!(!body.contains("poolaiUiWasm"));
        assert!(!body.contains("/ui/wasm/"));
        assert!(!body.contains("method: 'POST'"));
        assert!(!body.contains("method: 'PUT'"));
        assert!(!body.contains("method: 'PATCH'"));
        assert!(!body.contains("method: 'DELETE'"));
        // RawScript: inline JS renders verbatim, never HTML-escaped.
        assert!(
            body.contains("=>"),
            "updates-compat script lost unescaped =>"
        );
        assert!(
            body.contains("&&"),
            "updates-compat script lost unescaped &&"
        );
        assert!(
            !body.contains("=&gt;"),
            "updates-compat script is HTML-escaped"
        );
        assert!(
            !body.contains("&amp;&amp;"),
            "updates-compat script is HTML-escaped"
        );
    }

    /// TC-9b: the admin topology page keeps the legacy stats strip, cluster
    /// graph, nodes overview, latency heatmap/matrix, node detail and live
    /// WebSocket wires, stays read-only (no write methods, no invented
    /// permission bar), and renders its script unescaped through
    /// `RawScript`.
    #[cfg(feature = "enterprise")]
    #[tokio::test]
    async fn admin_topology_page_keeps_legacy_blocks_and_wires() {
        let base = serve(None).await;
        let client = reqwest::Client::new();
        let body = client
            .get(format!("{base}/admin/topology"))
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        for marker in [
            "Network Topology",
            "View network topology, latency matrix, and node resources.",
            "topology-stats-strip",
            "Cluster Graph",
            "topology-refresh",
            "topology-graph-wrap",
            "topology-graph-svg",
            "topology-graph-title",
            "Cluster topology graph",
            "Edge color: lower latency (greener)",
            "Topology Overview",
            "topology-nodes-list",
            "topology-nodes-tbody",
            "Node ID",
            "Available GPU Memory",
            "Available CPU Cores",
            "Current Load",
            "data-topology-node",
            "View Details",
            "topology-node-detail",
            "Node Resources",
            "Latency Heatmap",
            "topology-latency-heatmap",
            "Latency Matrix",
            "topology-latency-matrix",
            "topology-latency-tbody",
            "From Node",
            "To Node",
            "Latency (ms)",
            "No nodes found",
            "No latency measurements available",
            "topology-status",
            "/api/v1/topology'",
            "/api/v1/topology/nodes'",
            "/api/v1/topology/latency",
            "/api/v1/topology/graph?width=",
            "/api/v1/topology/nodes/' + encodeURIComponent(nodeId)",
            "/api/v1/ws/metrics?token=",
            "subscribe_topology",
            "topology_update",
            "connectTopologyWebSocket",
            "PoolAiTopologyGraph",
            "renderTopologyVisualizations",
            "fetchTopologyGraphLayout",
            "heatmap_html",
            "node_count",
            "latency_measurements",
            "last_updated",
            "available_gpu_memory_mb",
            "available_memory_mb",
            "current_load",
            "formatLoadFraction",
            "formatLatencyMs",
            "formatTopologyTimestamp",
            "loadTopology();",
        ] {
            assert!(body.contains(marker), "admin topology page lost {marker}");
        }
        // Read-only like legacy: no writes and no wasm glue.
        assert!(!body.contains("method: 'POST'"));
        assert!(!body.contains("method: 'PUT'"));
        assert!(!body.contains("method: 'PATCH'"));
        assert!(!body.contains("method: 'DELETE'"));
        assert!(!body.contains("poolaiUiWasm"));
        assert!(!body.contains("poolaiRenderTopologyStatsStrip"));
        // RawScript: inline JS renders verbatim, never HTML-escaped.
        assert!(body.contains("=>"), "topology script lost unescaped =>");
        assert!(body.contains("&&"), "topology script lost unescaped &&");
        assert!(!body.contains("=&gt;"), "topology script is HTML-escaped");
        assert!(
            !body.contains("&amp;&amp;"),
            "topology script is HTML-escaped"
        );
    }

    /// TC-9b: the admin users page keeps the legacy table, create/edit forms
    /// and delete confirm, writes create through the existing guarded
    /// procedure and edit/delete through the guarded axum endpoints (no new
    /// procedure), mirrors the legacy admin role gate, and renders its
    /// script unescaped through `RawScript`.
    #[cfg(feature = "enterprise")]
    #[tokio::test]
    async fn admin_users_page_keeps_legacy_blocks_wires_and_write_gate() {
        let base = serve(None).await;
        let client = reqwest::Client::new();
        let body = client
            .get(format!("{base}/admin/users"))
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        for marker in [
            "User Management",
            "users-write-hint",
            "users-list",
            "users-tbody",
            "Username",
            "Role",
            "Status",
            "Created",
            "Actions",
            "Loading users",
            "No users found",
            "data-user-edit",
            "data-user-delete",
            "data-users-write",
            "user-create-form",
            "Create New User",
            "user-username",
            "user-password",
            "user-role",
            "Create User",
            "user-edit-form",
            "Edit User",
            "edit-user-id",
            "edit-user-username",
            "edit-user-password",
            "New Password (leave empty to keep current)",
            "edit-user-role",
            "edit-user-active",
            "Save Changes",
            "users-status",
            "Admin",
            "Operator",
            "Viewer",
            "Active",
            "Inactive",
            "poolai_role",
            "Insufficient permissions. Admin role required.",
            "Read-only: sign in as admin to create, edit or delete users.",
            "Signed in as admin: user writes allowed (admin:all).",
            "/api/v1/users'",
            "/api/v1/users/' + encodeURIComponent(id)",
            "/api/topcoat/users/create",
            "method: 'PUT'",
            "method: 'DELETE'",
            "Are you sure you want to delete this user?",
            "User created successfully",
            "User updated successfully",
            "User deleted successfully",
            "Error loading users: ",
            "Error loading user for edit: ",
            "Error deleting user: ",
            "poolai_bootstrap_admin_ack",
            "loadUsers();",
        ] {
            assert!(body.contains(marker), "admin users page lost {marker}");
        }
        // Create never bypasses the guarded procedure with a direct POST to
        // the legacy collection, and no wasm glue survives.
        assert!(!body.contains("fetchJson('/api/v1/users', {"));
        assert!(!body.contains("poolaiUiWasm"));
        // RawScript: inline JS renders verbatim, never HTML-escaped.
        assert!(body.contains("=>"), "users script lost unescaped =>");
        assert!(body.contains("&&"), "users script lost unescaped &&");
        assert!(!body.contains("=&gt;"), "users script is HTML-escaped");
        assert!(!body.contains("&amp;&amp;"), "users script is HTML-escaped");
    }

    /// TC-9b: the admin config page keeps the legacy six tabs and forms,
    /// reads `GET /api/v1/config`, saves by merging into the freshly
    /// fetched document through the guarded axum `PUT /api/v1/config`
    /// (no new procedure), mirrors the legacy admin role gate, and
    /// renders its script unescaped through `RawScript`.
    #[cfg(feature = "enterprise")]
    #[tokio::test]
    async fn admin_config_page_keeps_legacy_tabs_wires_and_write_gate() {
        let base = serve(None).await;
        let client = reqwest::Client::new();
        let body = client
            .get(format!("{base}/admin/config"))
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        for marker in [
            "System Configuration",
            "config-write-hint",
            "config-content",
            "config-status",
            "config-tab-general",
            "config-tab-performance",
            "config-tab-gpu",
            "config-tab-security",
            "config-tab-monitoring",
            "config-tab-health",
            "data-tab=\"general\"",
            "data-tab=\"performance\"",
            "data-tab=\"gpu\"",
            "data-tab=\"security\"",
            "data-tab=\"monitoring\"",
            "data-tab=\"health\"",
            "General",
            "Performance",
            "GPU",
            "Security",
            "Monitoring",
            "Health",
            "Loading configuration",
            "generalConfigForm",
            "performanceConfigForm",
            "securityConfigForm",
            "monitoringConfigForm",
            "gpuConfigForm",
            "healthConfigForm",
            "configName",
            "System Name",
            "configLogLevel",
            "Log Level",
            "configMaxWorkers",
            "Max Workers",
            "configQueueSize",
            "Queue Size",
            "configMetricsInterval",
            "configPoolMaxWorkers",
            "Pool Max Workers",
            "configPoolQueueSize",
            "Pool Queue Size",
            "configPoolAutoScaling",
            "Auto Scaling",
            "configPoolScalingThreshold",
            "Scaling Threshold (0.0-1.0)",
            "configPoolRequestTimeout",
            "Request Timeout (seconds)",
            "configHttpsEnabled",
            "Enable HTTPS",
            "configHttpsCertPath",
            "Certificate Path",
            "configHttpsKeyPath",
            "Key Path",
            "configMetricsIntervalMon",
            "configAlertThreshold",
            "Alert Threshold (0.0-1.0)",
            "configRetentionDays",
            "Retention Days",
            "configDetailedLogging",
            "Detailed Logging",
            "configGpuEnabled",
            "Enable GPU",
            "configGpuMemoryLimit",
            "GPU Memory Limit (MB)",
            "configGpuTemperatureLimit",
            "configGpuPowerLimit",
            "Power Limit (Watts)",
            "configGpuCount",
            "GPU Count",
            "configExpectedWorkers",
            "Expected Workers",
            "Number of workers expected for health checks",
            "Save Configuration",
            "data-config-write",
            "poolai_role",
            "Insufficient permissions. Admin role required.",
            "Read-only: sign in as admin to save configuration.",
            "Signed in as admin: configuration writes allowed (admin:all).",
            "configFetchJson('/api/v1/config')",
            "method: 'PUT'",
            "Configuration saved successfully",
            "Error saving configuration: ",
            "Error loading configuration: ",
            "Unknown tab: ",
            "loadConfigTab('general');",
        ] {
            assert!(body.contains(marker), "admin config page lost {marker}");
        }
        // No invented Topcoat procedure and no wasm glue survives.
        assert!(!body.contains("/api/topcoat/config"));
        assert!(!body.contains("poolaiUiWasm"));
        // RawScript: inline JS renders verbatim, never HTML-escaped.
        assert!(body.contains("=>"), "config script lost unescaped =>");
        assert!(body.contains("&&"), "config script lost unescaped &&");
        assert!(!body.contains("=&gt;"), "config script is HTML-escaped");
        assert!(
            !body.contains("&amp;&amp;"),
            "config script is HTML-escaped"
        );
    }

    /// TC-9d: the admin libs and raid pages (the last legacy admin pages)
    /// keep their legacy tables, cards, forms and actions, read and write
    /// through the existing guarded axum `/api/v1/libraries*` and
    /// `/api/v1/raid*` wires (no new procedure), mirror the legacy
    /// Admin/Operator client gate, render cells via `textContent`, and
    /// render their scripts unescaped through `RawScript`.
    #[cfg(feature = "enterprise")]
    #[tokio::test]
    async fn admin_libs_and_raid_pages_keep_legacy_wires_and_write_gate() {
        let base = serve(None).await;
        let client = reqwest::Client::new();
        let libs_body = client
            .get(format!("{base}/admin/libs"))
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        for marker in [
            "Library Management",
            "libraries-list",
            "libs-status",
            "libs-write-hint",
            "uploadLibraryForm",
            "libraryUploadName",
            "libraryUploadVersion",
            "libraryUploadFile",
            "Upload Library",
            "data-libs-write",
            "poolai_role",
            "Insufficient permissions. Admin or Operator role required.",
            "Read-only: sign in as admin or operator to manage libraries.",
            "libsFetchJson('/api/v1/libraries')",
            "'/api/v1/libraries/' + encodeURIComponent(name) + '/install'",
            "'/api/v1/libraries/' + encodeURIComponent(name) + '/uninstall'",
            "'/api/v1/libraries/' + encodeURIComponent(name) + '/update'",
            "libsFetchJson('/api/v1/libraries/upload'",
            "data-lib-name",
            "data-lib-action",
            "No libraries found",
            "Not Installed",
            "setInterval(loadLibraries, 10000)",
        ] {
            assert!(libs_body.contains(marker), "admin libs page lost {marker}");
        }
        assert!(!libs_body.contains("/api/topcoat/libs"));
        assert!(!libs_body.contains("poolaiRenderLibsPanel"));
        assert!(libs_body.contains("=>"), "libs script lost unescaped =>");
        assert!(libs_body.contains("&&"), "libs script lost unescaped &&");
        assert!(!libs_body.contains("=&gt;"), "libs script is HTML-escaped");
        assert!(
            !libs_body.contains("&amp;&amp;"),
            "libs script is HTML-escaped"
        );

        let raid_body = client
            .get(format!("{base}/admin/raid"))
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        for marker in [
            "RAID Management",
            "raid-admin",
            "raid-artifacts",
            "raid-status",
            "raid-write-hint",
            "raid-actions",
            "raid-cluster-status",
            "raid-burst-metrics",
            "raid-smallworld-metrics",
            "uploadArtifactForm",
            "artifactName",
            "artifactData",
            "Upload Artifact",
            "Create Snapshot",
            "Sync Artifacts",
            "Run GC",
            "Rebalance",
            "data-raid-write",
            "poolai_role",
            "Insufficient permissions. Admin or Operator role required.",
            "Read-only: sign in as admin or operator to manage RAID.",
            "raidFetchJson('/api/v1/raid/artifacts')",
            "raidFetchJson('/api/v1/raid/snapshot')",
            "raidFetchJson('/api/v1/raid/admin/status')",
            "raidFetchJson('/api/v1/raid/status')",
            "raidFetchJson('/api/v1/raid/admin/metrics/burst')",
            "raidFetchJson('/api/v1/raid/admin/metrics/smallworld')",
            "'/api/v1/raid/artifacts/' + encodeURIComponent(id)",
            "raidAction('/api/v1/raid/snapshot/create'",
            "raidAction('/api/v1/raid/snapshot/restore'",
            "raidAction('/api/v1/raid/distributed/artifacts/sync'",
            "raidAction('/api/v1/raid/gc'",
            "raidAction('/api/v1/raid/admin/rebalance'",
            "data-artifact-delete",
            "No artifacts found",
            "No snapshot available",
            "BurstRAID Metrics",
            "SmallWorld Network Metrics",
            "Raft consensus",
            "setInterval(loadRaidData, 10000)",
        ] {
            assert!(raid_body.contains(marker), "admin raid page lost {marker}");
        }
        assert!(!raid_body.contains("/api/topcoat/raid"));
        assert!(!raid_body.contains("poolaiUiWasm"));
        assert!(raid_body.contains("=>"), "raid script lost unescaped =>");
        assert!(raid_body.contains("&&"), "raid script lost unescaped &&");
        assert!(!raid_body.contains("=&gt;"), "raid script is HTML-escaped");
        assert!(
            !raid_body.contains("&amp;&amp;"),
            "raid script is HTML-escaped"
        );
    }

    /// TC-9b: the home and login pages (the last legacy pages) keep their
    /// legacy blocks, client auth gate, power/login/OAuth2 wires and
    /// localStorage keys, invent no Topcoat procedure, and render their
    /// scripts unescaped through `RawScript`.
    #[tokio::test]
    async fn home_and_login_pages_keep_legacy_blocks_wires_and_auth_gate() {
        let base = serve(None).await;
        let client = reqwest::Client::new();
        let home_body = client
            .get(format!("{base}/ui"))
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        for marker in [
            "Home - PoolAI",
            "Base:",
            "/api/v1/status",
            "Pages under",
            "Open read-only dashboard",
            "PoolAI power",
            "Dev-stand shutdown/reboot (no host reboot).",
            "home-power-shutdown",
            "home-power-reboot",
            "home-power-status",
            "Quick links",
            "/ui/metrics",
            "/ui/workers",
            "/ui/libs",
            "/ui/vm",
            "/ui/raid",
            "home-admin-quick",
            "Notes",
            "Write operations are available for authenticated users with appropriate permissions.",
            "homeRequireAuth",
            "window.location.href = '/ui/auth'",
            "fetch('/api/v1/refresh'",
            "'authorization': 'Bearer ' + token",
            "fetch('/api/v1/ops/power'",
            "poolai.home.lastPower",
            "poolai.home.lastLaunch",
            "Power action failed",
        ] {
            assert!(home_body.contains(marker), "home page lost {marker}");
        }
        // The Admin quick link is enterprise-only, like legacy.
        if cfg!(feature = "enterprise") {
            assert!(home_body.contains("const homeEnterprise = true"));
            assert!(home_body.contains("link.href = '/ui/admin'"));
        } else {
            assert!(home_body.contains("const homeEnterprise = false"));
        }
        assert!(!home_body.contains("/api/topcoat/"));
        assert!(!home_body.contains("poolaiUiWasm"));
        assert!(home_body.contains("=>"), "home script lost unescaped =>");
        assert!(home_body.contains("&&"), "home script lost unescaped &&");
        assert!(!home_body.contains("=&gt;"), "home script is HTML-escaped");
        assert!(
            !home_body.contains("&amp;&amp;"),
            "home script is HTML-escaped"
        );

        // Both legacy login routes serve the same page.
        for path in ["/ui/auth", "/ui/login"] {
            let body = client
                .get(format!("{base}{path}"))
                .send()
                .await
                .unwrap()
                .text()
                .await
                .unwrap();
            for marker in [
                "Login - PoolAI",
                "Skip to main content",
                "auth_main",
                "loginForm",
                "username",
                "password",
                "loginBtn",
                "autocomplete=\"username\"",
                "autocomplete=\"current-password\"",
                "oauth2-providers",
                "Test accounts:",
                "Admin: admin / admin123",
                "Operator: operator / op123",
                "Viewer: viewer / view123",
                "fetch('/api/v1/login'",
                "poolai_token",
                "poolai_user",
                "poolai_role",
                "poolai_token_exp",
                "poolai_bootstrap_admin_show",
                "bootstrap_default_admin",
                "expires_in",
                "Logging in…",
                "Login failed",
                "checkOAuth2Callback",
                "OAuth2 authentication failed: ",
                "Failed to process OAuth2 token: ",
                "fetch('/api/enterprise/security/oauth2/providers')",
                "'/api/enterprise/auth/' + provider",
                "Or sign in with:",
                "Sign in with ' + label",
                "window.location.href = '/ui'",
            ] {
                assert!(body.contains(marker), "{path} lost {marker}");
            }
            assert!(!body.contains("/api/topcoat/"));
            assert!(!body.contains("poolaiUiWasm"));
            assert!(body.contains("=>"), "{path} script lost unescaped =>");
            assert!(body.contains("&&"), "{path} script lost unescaped &&");
            assert!(!body.contains("=&gt;"), "{path} script is HTML-escaped");
            assert!(
                !body.contains("&amp;&amp;"),
                "{path} script is HTML-escaped"
            );
        }
    }
}

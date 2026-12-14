# NETWORK — сетевой постатус и гейт `check-network`

## Постатус (решение 2026-12-15, GOAL §8)

Ноль передачи **by construction**: портированный продукт никогда не открывает
сокет и не тянет HTTP-клиент. Все сетевые зависимости — хостовые швы
(`impl Fn`/`FnMut`-параметры, которые инжектит хост); необёрнутый шов = нет
передачи. Сетевые функции очереди портируются как есть, но их сетевые вызовы
становятся швами, а не прямыми API.

## Гейт `check-network` (жёсткие врата, ПОСЛЕДНИЙ шаг `verify-all`)

Машинно-проверяемая форма постатауса. Две поверхности сканирования:

1. **`src/**/*.rs`** — прямые сетевые/трансмиграционные API, обходящие швы.
   Deny-list (после blanking комментариев/строк):
   - модули: `std::net`, `tokio::net`;
   - пути HTTP-клиентов: `reqwest::`, `hyper::`, `ureq::`, `surf::`, `isahc::`,
     `attohttpc::`, `curl::`/`curl_sys::`;
   - типы сокетов: `TcpStream`, `UdpSocket`, `TcpListener`.
2. **`Cargo.toml`** — имена HTTP-клиентских крейтов в таблицах зависимостей
   (`[dependencies]`, `[dev-dependencies]`, `[build-dependencies]`; обе формы —
   `name = ...` и подтаблица `[dependencies.name]`). Это первичная проверка
   «нет HTTP-клиента в зависимостях»; скан `src` — defense-in-depth для
   всегда доступных `std::net`/`tokio::net`.

Контракт вывода (зеркалит `check-duplicates`): stdout — по строке
`[NET] {rel}:{line}: {kind}: {detail}` на нарушение (`kind` = `api`|`dep`);
stderr — `Total network violations: {n}`; exit-коды: 0 чисто, 1 нарушения,
2 usage/self-test. CLI: `check-network [--self-test] [--root PATH] [ROOT]`.

### Noise-blanking (почему документация не триггерит)

Перед сканом комментарии (`//`, `/* */`) и строковые литералы `"` blank-ятся
пробелами (переводы строк сохраняются — номера строк точны). Поэтому проза в
doc-комментариях и упоминания паттернов в собственных константах гейта не
триггерят его — только реальный код.

**Self-reference** (quirk, записан): файл `src/tools/check_network.rs` сам
сканируется этим гейтом, а его константа `NET_NOISE_RE` содержит текст regex с
неэкранированными `"`. Raw-строка `r#"..."#` с внутренними кавычками deranges
собственный stripper (matcher проглатывает строковый литерал следующей
строки). Решение: `NET_NOISE_RE` определена как ESCAPED-строка — каждая
внутренняя кавычка экранирована `\"`, которую `\\.` потребляет, поэтому
определение blank-ится чисто и гейт не срабатывает на своих же паттернах.

### `--self-test`

Строит throwaway-проект: `src/violation.rs` (три API-паттерна), `src/clean.rs`
(комментарий/строка с упоминанием API — не триггерит), `Cargo.toml`
(`reqwest`-зависимость + закомментированный `ureq`). Утверждает: violation
детектится (все три паттерна), clean — нет, dep = ровно `[reqwest]`
(закомментированный `ureq` не считается). Exit 0 при успехе, 2 иначе.

## Инвентарь сетевых функций-трансмиссий в оригиналах `src/`

Реальные HTTP-вызовы (`fetch`/XHR) в ПРОДУКТ-коде (не тестах):

| Модуль | Файл:строка | Что тянет |
|---|---|---|
| zen/welcome | `ZenWelcome.mjs:117` | `fetch(iconURL)` — иконка |
| zen/mods | `ZenMods.mjs:344`, `:686` | `fetch(url)` — данные мода |
| zen/share | `ZenShareClient.sys.mjs:82`, `:116` | `fetch(SCHEMA_URL)`/`fetch(url)` — валидация схемы/шеринг |
| zen/live-folders | `ZenLiveFolder.sys.mjs:125` | метод `fetch(url, {...})` — live-контент |
| zen/live-folders | `providers/RssLiveFolder.sys.mjs:188` | `fetch(url)` — RSS |
| zen/live-folders | `providers/GithubLiveFolder.sys.mjs:52/125/214` | `fetch(url, {...})` — GitHub |

Не трансмиссия (URL/навигация, не HTTP): `Services.io.newURI`/`newFileURI`
(конструкция URI), `loadURI` (навигация), `ZenSpacesSync*` (использует
`Services.io.newURI` для URL, прямого fetch нет). Заглушки с именем «fetch»:
`ZenLiveFolder.sys.mjs:21-23` `fetchItems()` = `throw new Error("Unimplemented")`
(порт `fetch_items()` возвращает `Err`, не тянет).

Все четыре модуля (welcome/mods/share/live_folders) портированы в
`rewritten-rust/src/zen/`. Сетевые вызовы становятся швами — пример:
`share/lib.rs:36` `base_url(get_base_url: impl FnOnce() -> String)` (базовый URL
инжектит хост); портированный код не содержит прямых сетевых API (проверено
гейтом: 0 нарушений).

## Границы скоупа (честно)

- **`engine/`** (Glean / crash-reporter / update-URL) — ВНЕ мандата; сетевое
  решение отложено до переписывания движка (GOAL §8). НЕ сканируется.
- **Оригиналы `src/`** (JS) — не сканируются (гейт на Rust-порт).
- **Тесты `src/**/tests`** — сканируются (продукт-код); `#[tokio::test]` не
  триггерит (паттерн `tokio::net`, не `tokio`).
- **Только ПРЯМЫЕ зависимости** в `rewritten-rust/Cargo.toml` (туллинг никогда
  не шлёт `cargo tree`; транзитивный граф —_domain_ `cargo deny`).
- **`src/tools/`** сканируется; self-reference решён escaped-строкой (выше).

## Связанные врата

`verify-all` порядок: 1) `compare-progress` → 2) `audit-functions` →
3) `check-duplicates` → 4) **`check-network`** (LAST). Fail-fast: первый
ненулевой exit-код завершает пайплайн.
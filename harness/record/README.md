# harness/record — запись oracle-трасс (слой 4)

Назначение (канон INTEGRATION.md §1 решение 2): оригинальный JS
(`src/zen/` — Firefox chrome ESM) запускается на headless Firefox
ИСКЛЮЧИТЕЛЬНО как оракул эквивалентности; код портов не копируется.
Записанные факты/результаты превращаются в трассы
`harness/traces/*.json` (source = «oracle») — тот же движок
(`src/host/equivalence/` — поддерево), тот же wiring-реестр, тот же отчёт
(`agent-docs/EQUIVALENCE.md`).

Пререквизиты: playwright-cli (npm -g) + browser build
(`playwright-cli install-browser firefox`), python3.

## Пайплайн

1. Proxy: `python3 proxy_server.py 8765` — раздаёт site/ и
   /zen-mod/<Name>: оригиналы VERBATIM (read-only), только
   переприсваивание импортов chrome://browser/content/zen-components/
   → /zen-mod/ (уровень резолвинга; jar.inc.mn-маппинг по имени
   файла).
2. Браузер: `playwright-cli open --browser=firefox`.
3. Зонд: `playwright-cli run-code --filename=./probes/<probe>.js` —
   run-code файл: goto runner.html?mod=<Family>.mjs → wait
   глобалов (gZen* либо window.__mod — namespace экспортированных
   классов) → page.evaluate (моки-факты) → JSON-результат в stdout.
4. Конвертация: результат зонда → трасса JSON (один сценарий на
   файл; scenario = имя файла без расширения; js_origin — цитата
   оригинала file:line + Q-id; VERBATIM-литералы; дивергенции
   ЗАПИСЫВАЮТСЯ, НЕ чинятся).

## Файлы

- proxy_server.py — раздающий прокси (site/ + /zen-mod/).
- site/shims.js — ambient-шимы (классический скрипт ДО модуля:
  Services/ChromeUtils/Cc/Ci/gZenWorkspaces/gBrowser). Шимы НЕ
  кормят трассируемые значения — только держат граф модулей живым;
  unshimmed ES-getter бросает при доступе.
- site/runner.html — страница записи (?mod=<Name>.mjs; шимы +
  динамический import оригинала; namespace → window.__mod —
  контракт INTEGRATION-30: экспортированные классы без
  собственных глобалов, например nsZenThemePicker).
- probes/*.js — run-code зонды (по одному на порт-семью; моки-
  факты + вызов + JSON-результат).

## Extraction-запись (top-level функции)

Топ-level функции оригинала НЕ экспортируются — зонд берёт текст
модуля VERBATIM (fetch /zen-mod/), добавляет ОДНУ строку export
(binding-reachability — сам код исполняется БЕЗ изменений) и
ре-импортирует как blob-модуль (спецификаторы переводятся в
ABSOLUTE — у blob-base нет пути). Стаб Date.now — на каждую ногу.
Ограничение формата трасс: JSON не несёт NaN/Infinity — такие ноги
не representable; квирк остаётся зафиксирован тестами порта.
Пример: probes/format_relative_time.js.

## Запись методов с приватными полями (реальный конструктор)

Методы, читающие приватные поля класса (#nativeAccentColorCache),
НЕ запускаются на Object.create(prototype) — у такого инстанса
приватные поля НЕ установлены (TypeError-домен). Нога исполняется
на РЕАЛЬНОМ конструкторе (new nsZenThemePicker()): super() пуст,
регистрация observer'ов едет через shim-plumbing (Services.obs +
prefs.addObserver — батч-35 расширение: колбэки ЗАПИСЫВАЮТСЯ в
__zenObsLog, нога invalidate Q2497 достаёт свой замыкание из лога
и исполняет его; до батч-35 — noops),
gZenWorkspaces-шим берёт ранний возврат конструктора. Платформенные
факты — на стороне зонда (моки getStringPref /
InspectorUtils.colorToRGBA / getBoolPref / matchMedia /
gZenWorkspaces.workspaceElement — ответ + VERBATIM-лог + счётчик
вызовов); геттеры затеняются
data-свойствами инстанса (Object.defineProperty — plain-assignment
на аксессор — no-op sloppy mode, урок батч-30). Shim-расширения
семьи: Services.obs + prefs.addObserver/removeObserver +
getStringPref default (батч-32); запись observer-колбэков в
__zenObsLog + notifyObservers + PrivateBrowsingUtils.isWindowPrivate
(false-домен — нога invalidate доходит до isDarkMode :2357)
(батч-35). Примеры:
probes/spaces_native_accent.js, probes/spaces_picker_state.js,
probes/spaces_picker_handlers.js (handler-кит: instance-моки
методов + fake-timer + window.PanelMultiView — батч-36).

## Расширение на новую семью

1. Шимы: расширить shims.js нужными globals (новая семья чистит
   свои top-level зависимости).
2. Зонд: probes/<family>_<probe>.js (моки-факты + вызов + JSON).
3. Трассы: harness/traces/<family>_<scenario>.json (source=oracle).
4. Wiring: новый arm в equivalence/mod.rs + тело в
   equivalence/wirings/<family>.rs — форма швов из
   call-site порта (урок INTEGRATION-6), MISS-домены конвергируют
   с конвенцией адаптеров (урок 18).

## B072: семейство zen-about — manualUpdateURL (голова ранга 1, однофунционный батч)

- Состав: Q0405 `manualUpdateURL` (:145, complex 7, FFI) — голова ранга 1; правило «complex → 1 за батч» — состав только manualUpdateURL. Бэкап: /tmp/opencode/pre_B072_backup_20261214_031613 (616 записей).
- Дизайн: `pub fn manual_update_url<E>(format_url_pref: impl FnOnce(&str) -> Result<String, E>) -> String` (`src/zen/about/update_ops.rs:301`, #[must_use]): pref id "app.update.url.manual" дословно (:147) → шов Result (FFI — хост мапит throw в Err); catch → "" (:148-150). JS catch-payload `e` не используется → E payload-agnostic (Err(()) / Err(String) / Err(u32) / Err(структура) — все в "" ). Паникующий шов пропагируется — порт не catch_unwind (контракт шва: throw-маппинг на стороне хоста).
- Clippy: match Ok/Err → `.unwrap_or_default()` (линт manual_unwrap_or_default; String::default() = "" — семантика идентична catch-возврату; прецедент B067 manual_map → .map()).
- Потребители: :331 (DOWNLOAD_FAILED), :345 (INTERNAL_ERROR), :352 (MANUAL_UPDATE) — все `action: () => this.openLink(this.manualUpdateURL)`; семья open_link (B068): "" — falsy → оконный вызов блокируется guard'ом.
- Domain-пин: Ok "" проходит verbatim (catch-путь НЕ берётся — в отличие от releaseNotesURL Q0404 с его about:blank-фильтром); injection/unicode/huge — verbatim.
- Тесты: 7 (2112→2119, бинарей 340): pref pinned + Ok verbatim/Err ×4 типов payload/контракт порядок ×2 вызова/домен ×8 Ok + 2 Err vs независимый эталон/no-state ×50/потребитель-свидетель (open_link: Ok → open, "" → no-op)/adversarial verbatim + panic-контракт.
- Очередь: DONE=386/NOT_STARTED=2827, ложный DONE=0, sort 1..2827 непрерывен; 1 flip R4 test-citation (update_ops.rs:301); канонический `manual_update_url` уникален в очереди (1 строка) — collision_unconfirmed без изменений (308); метки B061..B1807 (1747; перестейдж тулзой).
- compare-progress: 2655/763/58/498/2145 (28.74%) — Δ+1 rust/+1 нормализация/−1 remaining.
- TODO: −1 строка (:1214 manual_update_url) + TODO_DONE +1 (конец).
- Цикл тест→исправление→тест (2 итерации): E0282 — Ok-only замыкания оставляют E невыводимым → turbofish ::<()> ×8 call-sites; move-захват Rc в двух замыканиях подряд → клоны c2/r2; H у copy_build_info — bool-значение (не &mut, house-style B069).

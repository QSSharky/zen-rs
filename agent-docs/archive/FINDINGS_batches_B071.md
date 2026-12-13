## B071: семейство zen-about — arch (голова ранга 1, однофунционный батч)

- Состав: Q0397 `arch` (:50, complex 7, FFI) — голова ранга 1; правило «complex → 1 за батч» — состав только arch. Бэкап: /tmp/opencode/pre_B071_backup_20261214_030259 (615 записей).
- Дизайн: `pub fn arch(get_sysinfo_arch: impl FnOnce() -> String, is_64_bit: bool) -> String` (`src/zen/about/update_ops.rs:287`, #[must_use]) — тело дословно: Services.sysinfo.get("arch") (:51) → шов (FFI — непортируемая зависимость); список семьи ["x86", "x86-64"] дословно (:52), JS Array.includes = case-sensitive exact match → Rust contains; is64Bit-чтение передано bool-значением (house-style: B069 init_updater moz_updater); метки "64-bit"/"32-bit" дословно (:53); не-семейство — passthrough (:55). Потребители: #initVersion l10n args (:81) + buildInfo (:117).
- Quirk: регистр значим — "X86"/"X86-64" НЕ входят в семью (JS includes case-sensitive) — pinned в домене; "x86-64x"/"x86-32" — passthrough.
- Stub-micro safe: тело ≈ 27 alnum-ранов (> 3), sim с оригиналом (≈26 токенов, общие arch/sysinfo/get/x86/64/bit/32) — без деградации.
- Тесты: 7 (2105→2112, бинарей 339): x86-семья ×2 значения × is_64_bit/passthrough ×6 значений/контракт (литералы+порядок+точеность семьи: "x86-64x"/"x86-32"/"X86")/домен ×18 значений × 2 vs независимый эталон (включая case-ловушки, "", unicode, injection, 10k)/no-state ×50/потребители-свидетели (:81 args + :117 шаблон)/adversarial verbatim + panic-пропагация (catch_unwind).
- Очередь: DONE=385/NOT_STARTED=2828, ложный DONE=0, sort 1..2828 непрерывен; 1 flip R4 test-citation (update_ops.rs:287); канонический `arch` уникален в очереди (1 строка) — collision_unconfirmed без изменений (308); метки B061..B1808 (1748; перестейдж тулзой).
- compare-progress: 2655/762/58/497/2146 (28.70%) — Δ+1 rust/+1 нормализация/−1 remaining.
- TODO: −1 строка (:230 arch) + TODO_DONE +1 (конец). Тесты 7/7 с первого прогона (предкомпиляционных фиксов не потребовалось).

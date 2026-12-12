import os
import re
import argparse
import json

# Конфигурация путей
ORIGINAL_SRC = "src"
REWRITTEN_SRC = "rewritten-rust/src"

# Регулярные выражения
# JS: ищет function name(), const name = () =>, методы в классах, анонимные функции,
# а также коллбэки HOF с фигурным телом: .filter(x => {…}) / .filter(function (k) {…}
# (FIX §5: 4-я альтернатива — раньше коллбэки с вложенным вызовом в области параметров
# терялись, а артефакты alt3 вида addEventListener(…, function(){…) сохранены намеренно)
JS_FUNC_RE = re.compile(r'(?:(?:async\s+)?function\s*\*?\s+([a-zA-Z0-9_]+)|(?:const|let|var)\s+([a-zA-Z0-9_]+)\s*=\s*(?:async\s*)?\(.*\)\s*=>|\b(?:async\s+)?([a-zA-Z0-9_]+)\s*\([^)]*\)\s*\{|\.\s*(filter|map|forEach|some|every|find|findIndex|findLast|findLastIndex|reduce|reduceRight|flatMap|sort)\s*\(\s*(?:(?:async\s+)?function\s*[a-zA-Z0-9_]*\s*\([^()]*\)|(?:async\s+)?\([^()]*\)\s*=>|(?:async\s+)?[a-zA-Z0-9_$]+\s*=>)\s*\{)')
# Ключевые слова JS, которые могут выглядеть как вызовы, но не являются функциями
JS_STANDARD = frozenset({'toString', 'valueOf', 'hasOwnProperty', '__proto__', 'then', 'catch', 'finally'})
JS_RESERVED = frozenset({
    'if', 'for', 'while', 'switch', 'catch', 'with', 'do', 'else', 'return', 'throw',
    'function', 'async', 'await', 'class', 'constructor', 'super', 'new', 'typeof',
    'instanceof', 'in', 'of', 'try', 'finally', 'yield', 'delete', 'void', 'case',
})

# Rust: ищет pub fn name() или fn name()
RS_FUNC_RE = re.compile(r'\b(?:pub(?:\([^)]*\))?\s+)?(?:async\s+|const\s+|unsafe\s+|extern\s+"[^"]*"\s+)*fn\s+([a-zA-Z0-9_]+)\s*\(')

def canonical_name(name):
    """Нормализация имени: camelCase -> snake_case, lower, не-alnum -> _, trim _."""
    s = re.sub(r'([a-z0-9])([A-Z])', r'\1_\2', name)
    s = re.sub(r'[^a-zA-Z0-9_]', '_', s)
    return s.lower().strip('_')

def is_comment(line):
    line = line.strip()
    return line.startswith(('#', '//', '/*', '*/', '---', '===', '>>>'))

# JS-side marker tuple WITHOUT '#': a line starting with `#` in JS is a private
# class member (`#method() {`, `#field`), i.e. code, never a comment. Blanking
# such lines hid ~810 private-method definitions from the queue (incl. the
# goal-named applyOrdering/applyRelativeOrder/applyTabs in ZenSpacesSyncApplier).
JS_COMMENT_MARKERS = ('//', '/*', '*/', '---', '===', '>>>')

def is_js_comment(line):
    return line.strip().startswith(JS_COMMENT_MARKERS)

def clean_js_text(raw):
    """Single-pass JS comment/string tokenizer; preserves line counts.

    Fixes the license-header swallow bug: the old two-step cleaning stripped
    `//.*` first, which ate the `*/` of MPL headers (their `http://mozilla.org/...`
    line), after which the DOTALL `/*...*/` regex swallowed everything from the
    header `/*` to the next surviving `*/` — dropping real function definitions
    (889 names measured on src/, incl. applyOrdering/applyTabs/applyRelativeOrder).
    Block comments are now consumed in one pass, before line comments can damage
    them; strings (incl. template literals) shield `//` and `/*` inside themselves.
    Single source of truth: audit_functions.clean_text imports this function.
    """
    out = []
    i, n = 0, len(raw)
    in_block = in_line = False
    quote = None
    while i < n:
        c = raw[i]
        if in_line:
            if c == '\n':
                out.append('\n')
                in_line = False
            i += 1
            continue
        if in_block:
            if c == '*' and i + 1 < n and raw[i + 1] == '/':
                in_block = False
                i += 2
                continue
            if c == '\n':
                out.append('\n')
            i += 1
            continue
        if quote is not None:
            out.append(c)
            if c == '\\' and i + 1 < n:
                out.append(raw[i + 1])
                i += 2
                continue
            if c == quote:
                quote = None
            i += 1
            continue
        if c == '/' and i + 1 < n and raw[i + 1] == '/':
            in_line = True
            i += 2
            continue
        if c == '/' and i + 1 < n and raw[i + 1] == '*':
            in_block = True
            i += 2
            continue
        if c in ('"', "'", '`'):
            quote = c
            out.append(c)
            i += 1
            continue
        out.append(c)
        i += 1
    return ''.join(out)

def get_functions(root_path, is_rust=False):
    functions = set()
    
    if not os.path.exists(root_path):
        print(f"Ошибка: Путь {root_path} не найден.")
        return functions
    
    for root, dirs, files in os.walk(root_path):
        dirs[:] = [d for d in dirs if d not in ('.git', 'node_modules', 'dist', 'build', '__pycache__', 'target', 'tests', 'test', '__tests__', 'agent-docs', 'engine')]
        
        for file in files:
            if is_rust:
                if file.endswith('.rs') and not file.endswith('_tests.rs') and file != 'tests.rs' and not file.startswith('test_'):
                    path = os.path.join(root, file)
                    try:
                        with open(path, 'r', encoding='utf-8', errors='ignore') as f:
                            content = f.read()
                            # Улучшенная обработка Rust: удаляем атрибуты перед поиском функций
                            content = re.sub(r'#[^\n]*\n', '', content)
                            content = '\n'.join(line for line in content.splitlines() if not is_comment(line))
                            # Ищем функции, учитывая дженерики
                            matches = RS_FUNC_RE.findall(content)
                            for m in matches:
                                if m: functions.add(m)
                    except Exception:
                        pass
            else:
                if file.endswith(('.js', '.mjs', '.ts')) and not file.endswith('.test.js') and not file.endswith('.test.ts') and '/tests/' not in os.path.join(root, file).replace('\\','/'):
                    path = os.path.join(root, file)
                    try:
                        with open(path, 'r', encoding='utf-8', errors='ignore') as f:
                            content = f.read()
                            # Single-pass tokenizer (clean_js_text): block comments before line
                            # comments, strings shield `//` and `/*`; line count preserved.
                            # is_js_comment: '#' lines are private members (code), not comments.
                            content = clean_js_text(content)
                            content = '\n'.join(line for line in content.splitlines() if not is_js_comment(line))
                            
                            matches = JS_FUNC_RE.findall(content)
                            for m in matches:
                                name = next((item for item in m if item), None)
                                if name and len(name) > 2:
                                    # Исключаем стандартные методы и ключевые слова
                                    if name not in JS_STANDARD and name not in JS_RESERVED:
                                        functions.add(name)
                    except Exception:
                        pass
                                 
    return functions
    
def main(original_src=ORIGINAL_SRC, rewritten_src=REWRITTEN_SRC, top=0, as_json=False):
    if as_json:
        pass
    else:
        print("--- Анализ прогресса переписывания ---")
    
    # Сбор данных
    original_funcs = get_functions(original_src, is_rust=False)
    rewritten_funcs = get_functions(rewritten_src, is_rust=True)
    
    total_orig = len(original_funcs)
    total_rew = len(rewritten_funcs)
    
    # Расчет прогресса
    progress = (total_rew / total_orig * 100) if total_orig > 0 else 0
    
    print(f"Общее количество функций в оригинале: {total_orig}")
    print(f"Количество функций в Rust:           {total_rew}")
    print(f"Прогресс:                            {progress:.2f}%")
    print("-" * 40)
    progress_names = ((len({canonical_name(x) for x in original_funcs} & {canonical_name(x) for x in rewritten_funcs})) / (len({canonical_name(x) for x in original_funcs}) or 1) * 100) if total_orig > 0 else 0
    print(f"Прогресс по совпадению имён:          {progress_names:.2f}%")
    
    # Попытка найти общие функции для оценки точности соответствия
    common = original_funcs.intersection(rewritten_funcs)
    print(f"Прямых совпадений имен:              {len(common)}")
    original_canon = {canonical_name(x) for x in original_funcs}
    rewritten_canon = {canonical_name(x) for x in rewritten_funcs}
    common_canon = original_canon & rewritten_canon
    print(f"Совпадений (нормализация имён):     {len(common_canon)}")
    
    if total_rew == 0 and total_orig > 0:
        print("\nВНИМАНИЕ: В Rust-проекте не найдено ни одной функции. Проверьте пути.")
    elif progress == 100:
        print("\nПОЗДРАВАЮ! Все функции из оригинала (по именам) найдены в Rust.")
    else:
        print(f"\nОсталось переписать: {max(0, len(original_canon) - len(common_canon))} функций.")
    
    missing = original_canon - rewritten_canon
    print(f"Не совпавших имен:                 {len(missing)}")
    print(f"\nСоотношение совпадений: {len(common)} / {total_orig} ({len(common)/total_orig*100 if total_orig>0 else 0:.2f}%)")
    if top:
        for name in sorted(missing)[:top]:
            print(f"  missing: {name}")

    if as_json:
        print(json.dumps({
            "original": total_orig, "rewritten": total_rew,
            "common": len(common), "common_canon": len(common_canon),
            "remaining": max(0, len(original_canon) - len(common_canon)),
            "progress": progress, "progress_names": progress_names,
            "missing_sample": sorted(missing)[:top] if top else [],
        }, ensure_ascii=False, indent=2))

if __name__ == "__main__":
    parser = argparse.ArgumentParser(description='Сравнение прогресса переписывания')
    parser.add_argument('--original', default=ORIGINAL_SRC)
    parser.add_argument('--rewritten', default=REWRITTEN_SRC)
    parser.add_argument('--top', type=int, default=0)
    parser.add_argument('--json', action='store_true')
    args = parser.parse_args()
    main(args.original, args.rewritten, args.top, args.json)

#!/bin/sh
# Fails on a `const` or `static` holding a number, string or array literal outside
# the two constants files, and on `Duration::from_*` called with a number, in non-test
# Rust under services/ and crates/. A line after `// fixed: <why>` is exempt.
# The per-file baseline is shrink-only: it may be lowered, never raised.
# Usage: scripts/check-constants.sh [--update-baseline]
cd "$(dirname "$0")/.." || exit 2

UPDATE_BASELINE=false
[ "$1" = "--update-baseline" ] && UPDATE_BASELINE=true
export UPDATE_BASELINE

python3 - <<'PY'
import os
import re
import sys
from pathlib import Path

BASELINE_FILE = "scripts/constants-baseline.txt"
EXEMPT_FILES = {
    "services/admin/src/constants.rs",
    "services/mcp-gateway/src/constants.rs",
}

FIXED_RE = re.compile(r"//\s*fixed:\s*\S")
# const or static item, e.g. pub const FOO: T = ..., also pub(crate), pub(super), pub(in path)
ITEM_RE = re.compile(r"^\s*(?:pub(?:\s*\([^)]*\))?\s+)?(?:const|static)\s+\w+\s*:")
# Numeric literal: decimal, hex, octal, binary, float, with optional underscores.
NUM_RE = re.compile(
    r"^\s*-?(?:0[xX][\da-fA-F_]+|0[oO][0-7_]+|0[bB][01_]+|\d[\d_]*(?:\.[\d_]+)?(?:[eE][+-]?[\d_]+)?)\s*$"
)
# Duration::from_* called with a numeric literal, e.g. Duration::from_secs(15)
DURATION_RE = re.compile(
    r"Duration::from_\w+\s*\(\s*"
    r"-?(?:0[xX][\da-fA-F_]+|0[oO][0-7_]+|0[bB][01_]+|\d[\d_]*(?:\.[\d_]+)?(?:[eE][+-]?[\d_]+)?)"
    r"\s*[)\n]"
)


def strip_comments(text: str) -> str:
    """Remove // and /* */ comments while preserving string literals (incl. raw strings)."""
    result = []
    i = 0
    n = len(text)
    while i < n:
        c = text[i]
        # Raw string: r"...", r#"..."#, etc.
        if c == "r" and (i == 0 or not (text[i - 1].isalnum() or text[i - 1] == "_")):
            j = i + 1
            while j < n and text[j] == "#":
                j += 1
            hashes = j - (i + 1)
            if j < n and text[j] == '"':
                result.append("r" + "#" * hashes + '"')
                i = j + 1
                close = '"' + "#" * hashes
                while i < n:
                    if text.startswith(close, i):
                        result.append(close)
                        i += len(close)
                        break
                    result.append(text[i])
                    i += 1
                continue
        # Regular/char string
        if c in ('"', "'"):
            result.append(c)
            i += 1
            while i < n:
                ch = text[i]
                if ch == "\\":
                    result.append(ch)
                    i += 1
                    if i < n:
                        result.append(text[i])
                        i += 1
                elif ch == c:
                    result.append(ch)
                    i += 1
                    break
                else:
                    result.append(ch)
                    i += 1
            continue
        # Line comment
        if text.startswith("//", i):
            j = text.find("\n", i)
            if j == -1:
                result.append(" " * (n - i))
                break
            result.append(" " * (j - i))
            i = j
            continue
        # Block comment
        if text.startswith("/*", i):
            j = text.find("*/", i)
            if j == -1:
                result.append(" " * (n - i))
                break
            for k in range(i, j + 2):
                if text[k] == "\n":
                    result.append("\n")
                else:
                    result.append(" ")
            i = j + 2
            continue
        result.append(c)
        i += 1
    return "".join(result)


def is_string_literal(s: str) -> bool:
    s = s.strip()
    if s.startswith("&"):
        s = s[1:].strip()
    return bool(s.startswith('"') or (s.startswith("r") and '"' in s))


def is_array_literal(s: str) -> bool:
    s = s.strip()
    if s.startswith("&"):
        s = s[1:].strip()
    return s.startswith("[")


def find_const_initializers(stripped_lines):
    """Yield (start_line_no, initializer) for each const/static in the file."""
    i = 0
    while i < len(stripped_lines):
        line_no, line_text = stripped_lines[i]
        if not ITEM_RE.match(line_text):
            i += 1
            continue
        # Collect lines until a top-level semicolon ends this item.
        depth = 0
        parts = []
        j = i
        end_line = -1
        while j < len(stripped_lines):
            _, ltext = stripped_lines[j]
            for ch in ltext:
                if ch in "([{":
                    depth += 1
                elif ch in ")]}":
                    depth -= 1
                elif ch == ";" and depth == 0:
                    parts.append(ltext)
                    end_line = j
                    break
            else:
                parts.append(ltext)
                j += 1
                continue
            break
        if end_line == -1:
            i += 1
            continue
        full = "\n".join(parts)
        eq = full.find("=")
        if eq != -1:
            init = full[eq + 1 :]
            if init.endswith(";"):
                init = init[:-1]
            yield line_no, init.strip()
        i = end_line + 1


def find_violations(path: str, text: str):
    raw_lines = text.splitlines()
    # Track exemptions based on raw source lines: a `// fixed:` line exempts the next line.
    exempt_next = False
    exempt_lines = set()
    for idx, raw in enumerate(raw_lines, start=1):
        if exempt_next:
            exempt_lines.add(idx)
            exempt_next = False
        if FIXED_RE.search(raw):
            exempt_lines.add(idx)
            exempt_next = True

    stripped_text = strip_comments(text)
    stripped_lines = list(enumerate(stripped_text.splitlines(), start=1))

    violations = []

    # const/static holding a literal
    for line_no, init in find_const_initializers(stripped_lines):
        if line_no in exempt_lines:
            continue
        if NUM_RE.match(init) or is_string_literal(init) or is_array_literal(init):
            violations.append((line_no, f"const/static holds a literal: {init[:60]}"))

    # Duration::from_* called with a number anywhere in the file
    for m in DURATION_RE.finditer(stripped_text):
        line_no = stripped_text[: m.start()].count("\n") + 1
        if line_no in exempt_lines:
            continue
        violations.append((line_no, f"Duration::from_* called with a number: {m.group(0).strip()[:60]}"))

    return violations


def load_baseline():
    counts = {}
    if os.path.exists(BASELINE_FILE):
        with open(BASELINE_FILE, encoding="utf-8") as f:
            for line in f:
                line = line.strip()
                if not line or line.startswith("#"):
                    continue
                parts = line.split(maxsplit=1)
                if len(parts) != 2:
                    continue
                count, file = parts
                counts[file] = int(count)
    return counts


def save_baseline(counts):
    with open(BASELINE_FILE, "w", encoding="utf-8") as f:
        for file in sorted(counts):
            f.write(f"{counts[file]} {file}\n")


def main():
    current_counts = {}
    for root in ("services", "crates"):
        for path in Path(root).rglob("*.rs"):
            rel = str(path)
            if "/tests/" in rel:
                continue
            if rel in EXEMPT_FILES:
                continue
            text = path.read_text(encoding="utf-8")
            violations = find_violations(rel, text)
            if violations:
                current_counts[rel] = len(violations)

    update = os.environ.get("UPDATE_BASELINE") == "true"
    baseline = load_baseline()

    if update:
        if not baseline:
            # Initial seed: record today's exact per-file counts.
            save_baseline(current_counts)
            print(f"Created baseline ({len(current_counts)} files, total {sum(current_counts.values())}).")
            sys.exit(0)
        # Shrink-only update: lower existing counts, drop files that are now clean.
        new_baseline = {}
        for file, count in baseline.items():
            current = current_counts.get(file, 0)
            if current > 0:
                new_baseline[file] = min(count, current)
        save_baseline(new_baseline)
        print(f"Updated shrink-only baseline ({len(new_baseline)} files, total {sum(new_baseline.values())}).")
        sys.exit(0)

    if not baseline:
        print("No baseline found; run with --update-baseline after reviewing the violations.")
        for file, count in sorted(current_counts.items()):
            print(f"{count} {file}")
        sys.exit(1)

    bad = []
    for file, current in current_counts.items():
        allowed = baseline.get(file, 0)
        if current > allowed:
            bad.append(f"{file}: {current} > baseline {allowed}")
    for file, allowed in baseline.items():
        current = current_counts.get(file, 0)
        if allowed > current:
            bad.append(f"{file}: baseline {allowed} > current {current} (shrink-only; run with --update-baseline)")

    if bad:
        print("Constants check failed:")
        for item in bad:
            print(f"  {item}")
        sys.exit(1)

    print(f"Constants check ok ({len(current_counts)} files, total {sum(current_counts.values())}).")
    sys.exit(0)


if __name__ == "__main__":
    main()
PY

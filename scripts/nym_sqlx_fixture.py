#!/usr/bin/env python3
"""Buduje pustą bazę SQLite ze migracji crates Nym.

Krata nym kompiluje zapytania przez makro `sqlx::query!`. Część z nich nie ma
aktualnych danych w dołączonym `.sqlx`, więc build offline (SQLX_OFFLINE=true)
pada na świeżym cache. Zamiast tego tworzymy bazę z migracji, które te crates
same dostarczają, i ustawiamy DATABASE_URL - makro opisuje zapytania na żywo,
bez żadnych danych w tabelach.

Użycie: python3 scripts/nym_sqlx_fixture.py [sciezka.db]
Wypisuje ścieżkę bazy (domyślnie sqlx-fixture.db w katalogu repo).
"""

import glob
import os
import re
import sqlite3
import sys

# Crates Nym dzielą część tabel (np. ecash), więc migracje mogą się nakładać.
# IF NOT EXISTS sprawia, że istniejąca tabela/indeks nie przerywa pliku.
IDEMPOTENT = [
    (re.compile(r"\bCREATE TABLE\s+", re.I), "CREATE TABLE IF NOT EXISTS "),
    (re.compile(r"\bCREATE UNIQUE INDEX\s+", re.I), "CREATE UNIQUE INDEX IF NOT EXISTS "),
    (re.compile(r"\bCREATE INDEX\s+", re.I), "CREATE INDEX IF NOT EXISTS "),
]

# (crate, katalogi migracji w kolejności aplikowania)
CRATES = [
    ("nym-bandwidth-fetcher-*", ["migrations"]),
    ("nym-client-core-gateways-storage-*", ["fs_gateways_migrations"]),
    ("nym-client-core-surb-storage-*", ["fs_surbs_migrations"]),
    ("nym-credential-storage-*", ["migrations"]),
]


def registry_src_roots():
    cargo_home = os.environ.get("CARGO_HOME") or os.path.join(os.path.expanduser("~"), ".cargo")
    return glob.glob(os.path.join(cargo_home, "registry", "src", "*"))


def find_crate(roots, pattern):
    hits = []
    for root in roots:
        hits.extend(glob.glob(os.path.join(root, pattern)))
    return sorted(hits)[-1] if hits else None


def main():
    repo = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    db_path = sys.argv[1] if len(sys.argv) > 1 else os.path.join(repo, "sqlx-fixture.db")
    if os.path.exists(db_path):
        os.remove(db_path)
    conn = sqlite3.connect(db_path)
    roots = registry_src_roots()
    applied = 0
    for pattern, dirs in CRATES:
        crate = find_crate(roots, pattern)
        if not crate:
            sys.exit(f"brak {pattern} - uruchom najpierw `cargo fetch`")
        for sub in dirs:
            for sql in sorted(glob.glob(os.path.join(crate, sub, "*.sql"))):
                with open(sql, encoding="utf-8") as fh:
                    script = fh.read()
                for pattern, replacement in IDEMPOTENT:
                    script = pattern.sub(replacement, script)
                try:
                    conn.executescript(script)
                except sqlite3.Error as err:
                    sys.exit(f"{sql}: {err}")
                applied += 1
    conn.commit()
    conn.close()
    print(db_path)
    print(f"# {applied} migracji", file=sys.stderr)


if __name__ == "__main__":
    main()

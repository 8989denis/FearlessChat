#!/usr/bin/env bash
# Regeneruje .sqlx-nym - cache zapytań sqlx zależności Nym.
#
# Nym kompiluje zapytania sqlx w trakcie builda, a dołączony cache .sqlx jest
# nieaktualny (np. INSERT do remote_gateway_details zgubił dwie kolumny).
# Ten skrypt:
#   1. buduje pustą bazę SQLite z migracji samych crate'ów Nym,
#   2. wymusza ponowną kompilację tych crate'ów,
#   3. buduje online z SQLX_OFFLINE_DIR=.sqlx-nym, co zapisuje poprawne wpisy.
#
# CI kopiuje .sqlx-nym do .sqlx tych crate'ów w rejestrze i buduje offline.
# Uwaga: cargo clean -p czyści fragment Twojego target/ - kolejny build
# odbuduje tylko te crate'y i ich zależnych.
set -euo pipefail
cd "$(dirname "$0")/.."

db="$PWD/sqlx-fixture.db"
cache="$PWD/.sqlx-nym"
PY=python3
command -v python3 >/dev/null || PY=python

"$PY" scripts/nym_sqlx_fixture.py "$db"
mkdir -p "$cache"

cargo clean -p nym-credential-storage -p nym-client-core-gateways-storage \
    -p nym-client-core-surb-storage -p nym-bandwidth-fetcher
SQLX_OFFLINE=false SQLX_OFFLINE_DIR="$cache" DATABASE_URL="sqlite://$db" \
    cargo check --features desktop

rm -f "$db"
echo "cache: $(ls "$cache" | wc -l) plików w .sqlx-nym"

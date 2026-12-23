#!/usr/bin/env bash
# Podbija wersję semver (patch | minor | major), aktualizuje Cargo.toml
# i Dioxus.toml, robi commit „chore(release): vX.Y.Z” i tag vX.Y.Z.
#
#   ./scripts/release.sh patch
#   ./scripts/release.sh minor
#   ./scripts/release.sh major
#   ./scripts/release.sh 1.4.0     # konkretna wersja
#
# Publikacja: git push origin stable --tags
set -euo pipefail
cd "$(dirname "$0")/.."

CURRENT="$(grep -m1 '^version = ' Cargo.toml | cut -d'"' -f2)"
KIND="${1:-patch}"

if [[ "$KIND" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
    NEW="$KIND"
else
    NEW="$(python3 - "$CURRENT" "$KIND" <<'PY'
import sys
major, minor, patch = (int(x) for x in sys.argv[1].split('.'))
kind = sys.argv[2]
if kind == 'major':
    major, minor, patch = major + 1, 0, 0
elif kind == 'minor':
    minor, patch = minor + 1, 0
elif kind == 'patch':
    patch += 1
else:
    sys.exit(f'nieznany typ wersji: {kind}')
print(f'{major}.{minor}.{patch}')
PY
)"
fi

echo "wersja: $CURRENT -> $NEW"

sed -i "s/^version = \"$CURRENT\"/version = \"$NEW\"/" Cargo.toml
if grep -q "^version = \"$CURRENT\"" Dioxus.toml; then
    sed -i "s/^version = \"$CURRENT\"/version = \"$NEW\"/" Dioxus.toml
fi
# Cargo.lock trzyma wersję naszego pakietu - odświeżamy ją bez sieci.
cargo update --offline -p "$(grep -m1 '^name = ' Cargo.toml | cut -d'"' -f2)" >/dev/null 2>&1 || true

git add Cargo.toml Cargo.lock Dioxus.toml
git commit -m "chore(release): v$NEW"
git tag -a "v$NEW" -m "FearlessChat v$NEW"
echo "gotowe: v$NEW (push: git push origin stable --tags)"

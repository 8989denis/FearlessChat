#!/usr/bin/env bash
# Podbija wersję i prowadzi wydanie przez PR (gałąź stable jest chroniona).
#
#   ./scripts/release.sh 0.4.0-beta.2   # konkretna wersja (także beta)
#   ./scripts/release.sh patch          # tylko dla wersji stabilnych x.y.z
#
# 1. Podbija Cargo.toml, Dioxus.toml i Cargo.lock na gałęzi chore/release-vX.
# 2. Push + PR do stable (CI musi być zielone, potem scalasz PR).
# 3. Po scaleniu: ./scripts/release.sh --tag
#    Tag vX na szczycie stable + push uruchamia workflow Release, który buduje
#    pliki (web, Linux, Windows, Android) i publikuje wydanie na GitHubie.
set -euo pipefail
cd "$(dirname "$0")/.."

if [[ "${1:-}" == "--tag" ]]; then
    git fetch -q origin stable
    VER="$(git show origin/stable:Cargo.toml | grep -m1 '^version = ' | cut -d'"' -f2)"
    if git rev-parse -q --verify "refs/tags/v$VER" >/dev/null; then
        echo "tag v$VER już istnieje" >&2
        exit 1
    fi
    git tag -a "v$VER" -m "FearlessChat v$VER" origin/stable
    git push origin "v$VER"
    echo "wypchnięto tag v$VER - workflow Release buduje wydanie"
    exit 0
fi

CURRENT="$(grep -m1 '^version = ' Cargo.toml | cut -d'"' -f2)"
KIND="${1:-patch}"

if [[ "$KIND" =~ ^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?$ ]]; then
    NEW="$KIND"
else
    if [[ "$CURRENT" == *-* ]]; then
        echo "wersja $CURRENT jest przedwydaniem (beta) - podaj pełną wersję, np. 0.4.0-beta.2" >&2
        exit 1
    fi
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

git fetch -q origin stable
git checkout -q -B "chore/release-v$NEW" origin/stable
sed -i "s/^version = \"$CURRENT\"/version = \"$NEW\"/" Cargo.toml
if grep -q "^version = \"$CURRENT\"" Dioxus.toml; then
    sed -i "s/^version = \"$CURRENT\"/version = \"$NEW\"/" Dioxus.toml
fi
# Cargo.lock trzyma wersję naszego pakietu - odświeżamy ją bez sieci.
cargo update --offline -p "$(grep -m1 '^name = ' Cargo.toml | cut -d'"' -f2)" >/dev/null 2>&1 || true

git add Cargo.toml Cargo.lock Dioxus.toml
git commit -q -m "chore(release): v$NEW"
git push -q -u origin "chore/release-v$NEW"
gh pr create --repo Secure-Your-Soul/FearlessChat --base stable \
    --title "chore(release): v$NEW" \
    --body "Podbicie wersji na v$NEW. Po scaleniu: \`./scripts/release.sh --tag\`." >/dev/null
echo "gotowe: PR dla v$NEW (po scaleniu: ./scripts/release.sh --tag)"

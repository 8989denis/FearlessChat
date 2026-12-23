#!/usr/bin/env bash
# Androida: ikona aplikacji i numer wersji.
#
# dioxus-cli 0.7.10 zawsze wpisuje do projektu Gradle domyślne ikony Dioxusa
# (android.rs zapisuje wbudowane mipmapy), a `versionCode` ma na sztywno 1.
# Ten skrypt podmienia zasoby wygenerowanego projektu i przebudowuje APK przez
# gradle (drugi, szybki przebieg), więc gotowy plik ma NASZĄ ikonę i poprawny
# versionCode z Cargo.toml.
#
# Uruchamiany automatycznie przez scripts/build.sh android.
set -euo pipefail
cd "$(dirname "$0")/.."

APP_DIR=target/dx/FearlessChat/release/android/app
RES="$APP_DIR/app/src/main/res"
SRC=assets/icons/512x512.png

if [ ! -d "$APP_DIR" ]; then
    echo "Brak wygenerowanego projektu Androida – najpierw dx build." >&2
    exit 1
fi
if ! command -v magick >/dev/null && ! command -v convert >/dev/null; then
    echo "Wymagany ImageMagick (magick/convert) do generowania ikon." >&2
    exit 1
fi

MAGICK=magick
command -v magick >/dev/null || MAGICK=convert

WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

# JAVA_HOME ze środowiska bywa przestarzały (wskazuje usunięty JDK).
if [ ! -x "${JAVA_HOME:-/nonexistent}/bin/java" ]; then
    for candidate in "$HOME/.local/share/jdk"/*/; do
        if [ -x "$candidate/bin/java" ]; then
            JAVA_HOME="$candidate"
        fi
    done
    export JAVA_HOME
fi

# Znak marki bez napisu (tarcza + sylwetka) – czytelny także przy 48 px.
$MAGICK "$SRC" -crop 310x352+101+2 +repage "$WORK/mark.png"
BG="$($MAGICK "$WORK/mark.png" -format '%[pixel:p{4,4}]' info:)"

# Legacy mipmapy + warstwy ikony adaptacyjnej (108dp).
declare -A LAUNCHER=([mdpi]=48 [hdpi]=72 [xhdpi]=96 [xxhdpi]=144 [xxxhdpi]=192)
declare -A FOREGROUND=([mdpi]=108 [hdpi]=162 [xhdpi]=216 [xxhdpi]=324 [xxxhdpi]=432)

mkdir -p "$RES/mipmap-anydpi-v26"
for density in "${!LAUNCHER[@]}"; do
    size=${LAUNCHER[$density]}
    fg=${FOREGROUND[$density]}
    mkdir -p "$RES/mipmap-$density"
    $MAGICK -size "${size}x${size}" "xc:$BG" \
        \( "$WORK/mark.png" -resize "$((size * 78 / 100))x" \) \
        -gravity center -composite "$RES/mipmap-$density/ic_launcher.webp"
    $MAGICK -size "${fg}x${fg}" xc:none \
        \( "$WORK/mark.png" -resize "$((fg * 55 / 100))x" \) \
        -gravity center -composite "$RES/mipmap-$density/ic_launcher_foreground.webp"
done

cat > "$RES/mipmap-anydpi-v26/ic_launcher.xml" <<'XML'
<?xml version="1.0" encoding="utf-8"?>
<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">
    <background android:drawable="@color/ic_launcher_background" />
    <foreground android:drawable="@mipmap/ic_launcher_foreground" />
    <monochrome android:drawable="@mipmap/ic_launcher_foreground" />
</adaptive-icon>
XML

# Kolor tła + numer wersji (versionCode rośnie z semver: MAJOR*10000+MINOR*100+PATCH).
VERSION="$(grep -m1 '^version = ' Cargo.toml | cut -d'"' -f2)"
python3 - "$RES/values/colors.xml" "$APP_DIR/app/build.gradle.kts" "$VERSION" "$BG" <<'PY'
import re, sys
colors_path, gradle_path, version, bg = sys.argv[1:5]
core = version.split('-')[0]
if core.count('.') != 2:
    sys.exit(f'zła wersja: {version}')
major, minor, patch = (int(part) for part in core.split('.'))
code = major * 10000 + minor * 100 + patch
rgb = re.findall(r'\d+', bg)[:3]
hex_color = '#%02x%02x%02x' % tuple(int(value) for value in rgb) if len(rgb) == 3 else '#0b0d12'

colors = open(colors_path).read()
if 'ic_launcher_background' not in colors:
    colors = colors.replace('</resources>', f'    <color name="ic_launcher_background">{hex_color}</color>\n</resources>')
    open(colors_path, 'w').write(colors)

gradle = open(gradle_path).read()
gradle = re.sub(r'versionCode\s*=\s*\d+', f'versionCode = {code}', gradle, count=1)
gradle = re.sub(r'versionName\s*=\s*"[^"]*"', f'versionName = "{version}"', gradle, count=1)
open(gradle_path, 'w').write(gradle)
print(f'versionCode={code} versionName={version}')
PY

# Drugi przebieg gradle: tylko przebudowa zasobów i spakowanie.
(cd "$APP_DIR" && ./gradlew -q assembleRelease)

echo "Ikona i wersja Androida zaktualizowane."

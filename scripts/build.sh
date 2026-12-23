#!/usr/bin/env bash
# Buduje FearlessChat dla wybranej platformy.
#
#   ./scripts/build.sh web            # podgląd/przeglądarka
#   ./scripts/build.sh desktop        # Linux
#   ./scripts/build.sh android        # APK arm64 (wymaga SDK/NDK)
#   ./scripts/build.sh android debug  # wersja debug
#
# Domyślnie build jest release. Ścieżki SDK można ustawić w środowisku.
set -euo pipefail
cd "$(dirname "$0")/.."

PLATFORM="${1:-web}"
MODE="${2:-release}"

if [ "$MODE" = "debug" ]; then
    MODE_FLAG=""
else
    MODE_FLAG="--release"
fi

case "$PLATFORM" in
    web)
        dx build --platform web $MODE_FLAG
        ;;
    desktop|linux)
        dx build --platform linux $MODE_FLAG
        ;;
    android)
        # Ścieżki narzędzi: ze środowiska, a gdy ich brak – typowe lokalizacje.
        if [ -z "${JAVA_HOME:-}" ] && [ -d "$HOME/.local/share/jdk" ]; then
            JAVA_HOME="$(find "$HOME/.local/share/jdk" -maxdepth 1 -mindepth 1 -type d | head -1)"
            export JAVA_HOME
        fi
        export ANDROID_HOME="${ANDROID_HOME:-$HOME/Android/Sdk}"
        if [ -z "${ANDROID_NDK_HOME:-}" ] && [ -d "$ANDROID_HOME/ndk" ]; then
            ANDROID_NDK_HOME="$(find "$ANDROID_HOME/ndk" -maxdepth 1 -mindepth 1 -type d | sort | tail -1)"
            export ANDROID_NDK_HOME
        fi
        dx build --platform android $MODE_FLAG --target aarch64-linux-android
        if [ "$MODE" != "debug" ]; then
            # dx 0.7.10 wpisuje domyślne ikony Dioxusa i versionCode=1 –
            # podmieniamy je na nasze i przebudowujemy APK.
            ./scripts/android-icons.sh
        fi
        ;;
    *)
        echo "Nieznana platforma: $PLATFORM (web | desktop | android)" >&2
        exit 1
        ;;
esac

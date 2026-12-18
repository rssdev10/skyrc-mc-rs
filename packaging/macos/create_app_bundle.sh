#!/bin/bash

# Script to create a macOS .app bundle for the charger controller.

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"
CREATE_DMG=false
BUILD_PROFILE="debug"
# Finder, Dock and disk-image name; the GUI's window title (app.title in locales/en.json).
APP_NAME="MC5000 Charger Controller"
# Menu-bar name: CFBundleName, which macOS expects to be at most 15 characters.
SHORT_NAME="MC5000 Charger"
BUNDLE_NAME="$APP_NAME.app"
DMG_NAME="MC5000Charger.dmg"
# Also names the settings folder: keep in sync with MACOS_BUNDLE_ID in charger-controller/src/config_store.rs
IDENTIFIER="com.mc5000.charger"
VERSION=""
ASSETS_DIR="$SCRIPT_DIR"
RESOURCE_DIR="$PROJECT_ROOT/img"
OUTPUT_DIR="$PROJECT_ROOT"
BINARY_PATH=""

while [[ $# -gt 0 ]]; do
    case "$1" in
        --dmg)
            CREATE_DMG=true
            shift
            ;;
        --release)
            BUILD_PROFILE="release"
            shift
            ;;
        --binary-path)
            BINARY_PATH="$2"
            shift 2
            ;;
        --output-dir)
            OUTPUT_DIR="$2"
            shift 2
            ;;
        --assets-dir)
            ASSETS_DIR="$2"
            shift 2
            ;;
        --resources-dir)
            RESOURCE_DIR="$2"
            shift 2
            ;;
        --version)
            VERSION="$2"
            shift 2
            ;;
        *)
            echo "Unknown option: $1" >&2
            exit 1
            ;;
    esac
done

if [[ -z "$VERSION" ]]; then
    # The apps' version: `version` under [workspace.package] in the workspace Cargo.toml.
    VERSION="$(awk -F'"' '/^\[/ { in_pkg = ($0 == "[workspace.package]") } in_pkg && /^version *=/ { print $2; exit }' "$PROJECT_ROOT/Cargo.toml")"
fi
# CFBundleShortVersionString must be numeric: a release tag such as v0.3.1 becomes 0.3.1.
VERSION="${VERSION#v}"
if [[ -z "$VERSION" ]]; then
    echo "Version not found: pass --version" >&2
    exit 1
fi

if [[ -z "$BINARY_PATH" ]]; then
    BINARY_PATH="$PROJECT_ROOT/target/$BUILD_PROFILE/charger-controller"
fi

INFO_TEMPLATE="$ASSETS_DIR/Info.plist.template"
ICON_SOURCE="$RESOURCE_DIR/mc5000.jpg"
APP_DIR="$OUTPUT_DIR/$BUNDLE_NAME"
DMG_PATH="$OUTPUT_DIR/$DMG_NAME"

if [[ ! -f "$BINARY_PATH" ]]; then
    echo "Binary not found: $BINARY_PATH" >&2
    exit 1
fi

if [[ ! -f "$INFO_TEMPLATE" ]]; then
    echo "Info.plist template not found: $INFO_TEMPLATE" >&2
    exit 1
fi

if [[ ! -f "$ICON_SOURCE" ]]; then
    echo "Icon source not found: $ICON_SOURCE" >&2
    exit 1
fi

mkdir -p "$OUTPUT_DIR"

echo "Creating macOS app bundle: $APP_DIR"

rm -rf "$APP_DIR"
mkdir -p "$APP_DIR/Contents/MacOS"
mkdir -p "$APP_DIR/Contents/Resources"

echo "Copying binary..."
cp "$BINARY_PATH" "$APP_DIR/Contents/MacOS/charger-controller"
chmod +x "$APP_DIR/Contents/MacOS/charger-controller"

echo "Copying resources..."
cp -R "$RESOURCE_DIR" "$APP_DIR/Contents/Resources/"

echo "Converting icon to PNG..."
sips -s format png "$ICON_SOURCE" --out "$APP_DIR/Contents/Resources/icon.png" --resampleWidth 512 > /dev/null 2>&1

echo "Creating icon set..."
ICONSET="$APP_DIR/Contents/Resources/icon.iconset"
mkdir -p "$ICONSET"

sips -z 16 16     "$APP_DIR/Contents/Resources/icon.png" --out "$ICONSET/icon_16x16.png" > /dev/null 2>&1
sips -z 32 32     "$APP_DIR/Contents/Resources/icon.png" --out "$ICONSET/icon_16x16@2x.png" > /dev/null 2>&1
sips -z 32 32     "$APP_DIR/Contents/Resources/icon.png" --out "$ICONSET/icon_32x32.png" > /dev/null 2>&1
sips -z 64 64     "$APP_DIR/Contents/Resources/icon.png" --out "$ICONSET/icon_32x32@2x.png" > /dev/null 2>&1
sips -z 128 128   "$APP_DIR/Contents/Resources/icon.png" --out "$ICONSET/icon_128x128.png" > /dev/null 2>&1
sips -z 256 256   "$APP_DIR/Contents/Resources/icon.png" --out "$ICONSET/icon_128x128@2x.png" > /dev/null 2>&1
sips -z 256 256   "$APP_DIR/Contents/Resources/icon.png" --out "$ICONSET/icon_256x256.png" > /dev/null 2>&1
sips -z 512 512   "$APP_DIR/Contents/Resources/icon.png" --out "$ICONSET/icon_256x256@2x.png" > /dev/null 2>&1
sips -z 512 512   "$APP_DIR/Contents/Resources/icon.png" --out "$ICONSET/icon_512x512.png" > /dev/null 2>&1
cp "$APP_DIR/Contents/Resources/icon.png" "$ICONSET/icon_512x512@2x.png"

echo "Converting to .icns format..."
iconutil -c icns "$ICONSET" -o "$APP_DIR/Contents/Resources/icon.icns"

rm -rf "$ICONSET"
rm "$APP_DIR/Contents/Resources/icon.png"

echo "Creating Info.plist..."
sed \
    -e "s|__APP_NAME__|$APP_NAME|g" \
    -e "s|__SHORT_NAME__|$SHORT_NAME|g" \
    -e "s|__IDENTIFIER__|$IDENTIFIER|g" \
    -e "s|__VERSION__|$VERSION|g" \
    "$INFO_TEMPLATE" > "$APP_DIR/Contents/Info.plist"

echo ""
echo "App bundle created successfully: $APP_DIR"
echo ""

if [[ "$CREATE_DMG" == true ]]; then
    echo "Creating DMG disk image..."
    rm -f "$DMG_PATH"
    # The image shows the app next to a link to /Applications, to drag it there.
    DMG_STAGE="$(mktemp -d -t mc5000-dmg)"
    trap 'rm -rf "$DMG_STAGE"' EXIT
    ditto "$APP_DIR" "$DMG_STAGE/$BUNDLE_NAME"
    ln -s /Applications "$DMG_STAGE/Applications"
    hdiutil create -volname "$APP_NAME" -srcfolder "$DMG_STAGE" -ov -format UDZO "$DMG_PATH"
    echo ""
    echo "DMG created: $DMG_PATH"
    echo ""
else
    echo "To run the app:"
    echo "  open \"$APP_DIR\""
    echo ""
    echo "To create a DMG for distribution:"
    echo "  $SCRIPT_DIR/create_app_bundle.sh --release --dmg"
    echo ""
fi

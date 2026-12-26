#!/usr/bin/env bash
# Builds the release and packs it with its licences into dist/.
# On macOS, SIGN_IDENTITY holds the name of a "Developer ID Application" certificate. Without it
# the programs get an ad-hoc signature, and macOS warns when somebody opens a downloaded copy.
set -euo pipefail
cd "$(dirname "$0")/.."

name=$(sed -n 's/^name = "\(.*\)"/\1/p' Cargo.toml | head -1)
display_name="Atlas Disk"
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
target=$(rustc -vV | sed -n 's/^host: //p')
# One Mac package runs on Apple Silicon and Intel.
mac_targets=(aarch64-apple-darwin x86_64-apple-darwin)
exe=""
case "$target" in
    *-apple-darwin) target=universal-apple-darwin ;;
    *-windows-*) exe=.exe ;;
esac
folder="$name-$version-$target"
info_plist=packaging/macos/Info.plist
features=()
if [ -f "$info_plist" ]; then
    features=(--features gui)
fi

sign() {
    if [ -n "${SIGN_IDENTITY:-}" ]; then
        codesign --force --options runtime --timestamp --sign "$SIGN_IDENTITY" "$1"
    else
        codesign --force --sign - "$1"
    fi
    codesign --verify --strict --verbose=2 "$1"
}

make_app() {
    local contents="dist/$folder/$display_name.app/Contents"
    mkdir -p "$contents/MacOS" "$contents/Resources"
    sed "s/@VERSION@/$version/g" "$info_plist" > "$contents/Info.plist"
    cp packaging/macos/icon.icns "$contents/Resources/icon.icns"
    cp THIRD_PARTY_LICENSES.txt LICENSE "$contents/Resources/"
    cp "$binary" "$contents/MacOS/$name"
}

# A user starts the program from the menu with these files in ~/.local/share.
add_menu_entry() {
    local share="dist/$folder/share"
    mkdir -p "$share/applications" "$share/icons/hicolor/scalable/apps"
    cp "packaging/linux/$name.desktop" "$share/applications/"
    cp assets/logo/logo.svg "$share/icons/hicolor/scalable/apps/$name.svg"
}

# Source paths of whoever builds the program would stay in it. The last matching rule wins.
cargo_home="${CARGO_HOME:-$HOME/.cargo}"
home_folder=$HOME
source_folder=$PWD
if [ -n "$exe" ]; then
    # The compiler and the program write paths with "\", the shell with "/".
    home_folder=$(cygpath -w "$home_folder")
    source_folder=$(cygpath -w "$source_folder")
    cargo_home=$(cygpath -w "$cargo_home")
fi
separator=$'\x1f'
rust_flags="--remap-path-prefix=$home_folder=/home"
c_flags="-ffile-prefix-map=$home_folder=/home"
for rule in "$cargo_home=/cargo" "$source_folder=/source"; do
    rust_flags+="$separator--remap-path-prefix=$rule"
    c_flags+=" -ffile-prefix-map=$rule"
done
export CARGO_ENCODED_RUSTFLAGS="$rust_flags"
# The C compiler of Windows does not know this option.
if [ -z "$exe" ]; then
    export CFLAGS="${CFLAGS:-} $c_flags" CXXFLAGS="${CXXFLAGS:-} $c_flags"
fi

out="${CARGO_TARGET_DIR:-target}"
if [ "$target" = universal-apple-darwin ]; then
    programs=()
    for mac_target in "${mac_targets[@]}"; do
        cargo build --release --locked --target "$mac_target" ${features[@]+"${features[@]}"}
        programs+=("$out/$mac_target/release/$name")
    done
    mkdir -p "$out/universal"
    binary="$out/universal/$name"
    lipo -create "${programs[@]}" -output "$binary"
else
    cargo build --release --locked ${features[@]+"${features[@]}"}
    binary="$out/release/$name$exe"
fi

private_paths=("$cargo_home" "$source_folder")
# D-Bus names in the program happen to look like a path in the home folder of root.
[ "$HOME" = /root ] || private_paths+=("$home_folder")
for path in "${private_paths[@]}"; do
    if grep -aqF -e "$path/" -e "$path\\" "$binary"; then
        echo "error: $binary contains the path $path/" >&2
        exit 1
    fi
done

rm -rf "dist/$folder"
mkdir -p "dist/$folder/assets/logo" "dist/$folder/docs"
cp "$binary" LICENSE THIRD_PARTY_LICENSES.txt README*.md CHANGELOG.md SECURITY.md "dist/$folder/"
mkdir -p "dist/$folder/docs"
cp docs/usage*.md "dist/$folder/docs/"
cp assets/logo/logo.svg "dist/$folder/assets/logo/"
cp docs/*.png "dist/$folder/docs/"

if [ "$(uname)" = Darwin ]; then
    sign "dist/$folder/$name"
    if [ -f "$info_plist" ]; then
        make_app
        plutil -lint "dist/$folder/$display_name.app/Contents/Info.plist"
        sign "dist/$folder/$display_name.app"
    fi
    archive="$folder.zip"
    rm -f "dist/$archive"
    ditto -c -k --keepParent "dist/$folder" "dist/$archive"
elif [ -n "$exe" ]; then
    archive="$folder.zip"
    rm -f "dist/$archive"
    (cd dist && 7z a -bso0 "$archive" "$folder")
else
    add_menu_entry
    archive="$folder.tar.gz"
    tar -C dist -czf "dist/$archive" "$folder"
fi
"dist/$folder/$name$exe" --version
echo "dist/$archive"

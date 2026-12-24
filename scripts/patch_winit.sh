#!/usr/bin/env bash
# patch_winit.sh: winit as the Mac App Store takes it, for package_macos.sh.
#
# Copies the winit that Cargo.lock names to target/patched, applies
# patches/winit-<version>-app-store.patch to the copy (the patch says why), and
# prints the copy's path. Cargo builds with it instead when given
#
#   cargo build --config "paths=[\"$(./scripts/patch_winit.sh)\"]"
#
# which leaves Cargo.toml and Cargo.lock as they are. The patch must not change
# winit's dependencies: Cargo doesn't resolve them again for such an override.

set -euo pipefail

cd "$(dirname "$0")/.."

# "<version> <directory>" of the winit in Cargo.lock, downloaded if need be.
read -r version source < <(cargo metadata --locked --format-version 1 | python3 -c '
import json, os, sys
found = [p for p in json.load(sys.stdin)["packages"] if p["name"] == "winit"]
if len(found) != 1:
    sys.exit(f"error: expected one winit in Cargo.lock, found {len(found)}")
print(found[0]["version"], os.path.dirname(found[0]["manifest_path"]))
')

patch_file="$PWD/patches/winit-$version-app-store.patch"
if [[ ! -f "$patch_file" ]]; then
  echo "error: Cargo.lock has winit $version, but there is no $patch_file." >&2
  echo "       Does that winit still use private APIs? If not, delete the old patch," >&2
  echo "       this script and its use in package_macos.sh. If so, port the patch." >&2
  exit 1
fi

patched="$PWD/target/patched/winit-$version"
rm -rf "$patched"
mkdir -p "$(dirname "$patched")"
cp -R "$source" "$patched"
chmod -R u+w "$patched"
# -F 0: a hunk that only nearly fits is an error
patch -d "$patched" -p1 -F 0 -s < "$patch_file" >&2

echo "$patched"

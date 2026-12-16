#!/usr/bin/env bash
# Stage the TextureWaraq Nightly-only handoff for the Arch packager.
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
source_tree="$1"
work="$2"
destination="$3"
basename="$4"
stage="$work/$basename"

mkdir -p "$work"
cp -R "$source_tree" "$stage"
# The Nightly package is GUI-only: texturewaraq-cli would read and rewrite Stable's
# Documents/TextureWaraq brushes, which a private profile cannot redirect.
rm -f "$stage/bin/texturewaraq-cli"
mkdir "$stage/bin/.texturewaraq-nightly"
mv "$stage/bin/texturewaraq" "$stage/bin/.texturewaraq-nightly/texturewaraq"
cp "$here/nightly-arch-launch.sh" "$stage/bin/texturewaraq"
chmod 755 "$stage/bin/texturewaraq"
tar -C "$work" -czf "$destination/$basename.tar.gz" "$basename"
echo "wrote $destination/$basename.tar.gz"

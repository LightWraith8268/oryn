#!/usr/bin/env bash
# Stage the Oryn Deck Nightly-only handoff for the Arch packager.
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
source_tree="$1"
work="$2"
destination="$3"
basename="$4"
stage="$work/$basename"

mkdir -p "$work"
cp -R "$source_tree" "$stage"
mkdir "$stage/bin/.oryndeck-nightly"
mv "$stage/bin/oryn-deck" "$stage/bin/.oryndeck-nightly/oryn-deck-bin"
cp "$here/nightly-package-launch.sh" "$stage/bin/oryn-deck"
chmod 755 "$stage/bin/oryn-deck"
tar -C "$work" -czf "$destination/$basename.tar.gz" "$basename"
echo "wrote $destination/$basename.tar.gz"

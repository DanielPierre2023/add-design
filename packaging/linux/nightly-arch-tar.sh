#!/usr/bin/env bash
# Stage the ADD Design Nightly-only handoff for the Arch packager.
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
source_tree="$1"
work="$2"
destination="$3"
basename="$4"
stage="$work/$basename"

mkdir -p "$work"
cp -R "$source_tree" "$stage"
mkdir "$stage/bin/.designcraft-nightly"
mv "$stage/bin/add-design" "$stage/bin/.designcraft-nightly/add-design"
cp "$here/nightly-arch-launch.sh" "$stage/bin/add-design"
chmod 755 "$stage/bin/add-design"
tar -C "$work" -czf "$destination/$basename.tar.gz" "$basename"
echo "wrote $destination/$basename.tar.gz"

#!/usr/bin/env sh
# Builds the custom Iosevka web fonts for the mdBook site and copies them to
# book/theme/fonts. Needs git and Node.js >= 18. Unhinted, so ttfautohint is
# not needed.
#
#   tools/fonts/build.sh [work-dir]
#
# The work dir (default: a temp dir) holds the Iosevka checkout and its npm
# dependencies; it is not removed so later builds are faster.
set -eu

VERSION=v34.9.2
JOBS=${JOBS:-2} # each build job peaks above 1 GB of RAM

here=$(cd "$(dirname "$0")" && pwd)
fonts="$here/../../book/theme/fonts"
work=${1:-"${TMPDIR:-/tmp}/iosevka-build"}

mkdir -p "$work"
if [ ! -d "$work/src" ]; then
    git clone --depth 1 --branch "$VERSION" https://github.com/be5invis/Iosevka.git "$work/src"
fi
cd "$work/src"
[ -d node_modules ] || npm ci

cp "$here/private-build-plans.toml" private-build-plans.toml
npm run build -- --jCmd="$JOBS" woff2-unhinted::IosevkaAoc woff2-unhinted::IosevkaAocWide

cp dist/IosevkaAoc/WOFF2-Unhinted/IosevkaAoc-Regular.woff2 "$fonts/iosevka-regular.woff2"
cp dist/IosevkaAoc/WOFF2-Unhinted/IosevkaAoc-Italic.woff2 "$fonts/iosevka-italic.woff2"
cp dist/IosevkaAoc/WOFF2-Unhinted/IosevkaAoc-Bold.woff2 "$fonts/iosevka-bold.woff2"
cp dist/IosevkaAoc/WOFF2-Unhinted/IosevkaAoc-BoldItalic.woff2 "$fonts/iosevka-bolditalic.woff2"
cp dist/IosevkaAocWide/WOFF2-Unhinted/IosevkaAocWide-ExtendedExtraLight.woff2 "$fonts/iosevka-extended-extralight.woff2"
ls -l "$fonts"/*.woff2

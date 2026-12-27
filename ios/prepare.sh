#!/bin/sh
# Copies web/ (both games, as they are) into the app and stamps the version, as pages.yml does for the live site.
set -e
cd "$(dirname "$0")"
rm -rf build/web && mkdir -p build && cp -R ../web build/web
V="${1:-dev}"
sed "s/const VERSION = \"dev\";/const VERSION = \"$V\";/" ../web/2/index.html > build/web/2/index.html
grep -q "const VERSION = \"$V\";" build/web/2/index.html

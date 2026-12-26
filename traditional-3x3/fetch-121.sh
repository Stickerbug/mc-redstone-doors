#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
mkdir -p work/mc121
cd work/mc121
sha=59353fb40c36d304f2035d51e7d6e6baa98dc05c
if ! echo "$sha  server.jar" | sha1sum -c --status 2>/dev/null; then
    curl -fsSL --retry 3 "https://piston-data.mojang.com/v1/objects/$sha/server.jar" -o server.jar
fi
echo "$sha  server.jar" | sha1sum -c -

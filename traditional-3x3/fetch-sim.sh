#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
hash=f0f452eba450a2b64aa259b4f1cf39c0595ecc0a
if [ ! -e ref/rs ]; then
    git clone --filter=blob:none --no-checkout https://github.com/vjeux/redstonepedia.git ref/rs
    git -C ref/rs sparse-checkout init --no-cone
    git -C ref/rs sparse-checkout set --no-cone '/Cargo.toml' '/crates/redsim/' '/LICENSE' '/designs/farms/prices.tsv'
    git -C ref/rs checkout --detach "$hash"
fi
test "$(git -C ref/rs rev-parse HEAD)" = "$hash"
test -f ref/rs/designs/farms/prices.tsv
cargo build --locked --release --manifest-path optic/Cargo.toml

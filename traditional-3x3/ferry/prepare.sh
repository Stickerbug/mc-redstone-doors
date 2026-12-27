#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"/..
base=ref/rs
hash=f0f452eba450a2b64aa259b4f1cf39c0595ecc0a
if [[ ! -f "$base/crates/redsim/Cargo.toml" ]]; then
    bash fetch-sim.sh
fi
test "$(git -C "$base" rev-parse HEAD)" = "$hash"
dest=work/ferry-redsim
if [[ ! -d "$dest" ]]; then
    mkdir -p work
    tmp=$(mktemp -d work/ferry.XXXXXXXX)
    mkdir -p "$tmp"/{crates,designs/farms}
    cp -R "$base"/crates/redsim "$tmp"/crates/
    cp "$base"/{Cargo.toml,LICENSE} "$tmp"/
    cp "$base"/designs/farms/prices.tsv "$tmp"/designs/farms/
    patch --batch -p1 -d "$tmp" < ferry/sim.patch
    sha256sum ferry/sim.patch > "$tmp"/patched.sha256
    mv "$tmp" "$dest"
fi
sha256sum -c "$dest/patched.sha256"
cargo build --locked --offline --release --manifest-path ferry/Cargo.toml

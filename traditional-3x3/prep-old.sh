#!/usr/bin/env bash
set -eu
mkdir -p work/legacy/crates
cp ref/rs/Cargo.toml work/legacy/
cp -R ref/rs/crates/redsim work/legacy/crates/
ln -sfn "$PWD/ref/rs/designs" work/legacy/designs
src=work/legacy/crates/redsim/src/redstone/attach.rs
sed -i '/w.set_block_and_update(pos, with_lit(s, \(false\|true\)));/a\                notify_neighbors(w, \&s, pos); // emulate earlier torch block notifications' "$src"
sed 's#../ref/rs/crates/redsim#crates/redsim#;s/name="optic"/name="legacy"/' optic/Cargo.toml >work/legacy/crates/search.tmp
mkdir -p work/legacy/crates/search
sed 's#path="crates/redsim#path="../redsim#' work/legacy/crates/search.tmp >work/legacy/crates/search/Cargo.toml
ln -sfn "$PWD/optic/src" work/legacy/crates/search/src

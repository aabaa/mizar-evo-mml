#!/usr/bin/env bash
# Run from a checkout containing this report. Everything generated stays in scratch.
set -euo pipefail
processor=$(realpath "${1:?supply the processor checkout}")
vampire=$(realpath "${2:?supply the Vampire 4.9 executable}")
MIZAR_SAT_CHECK_CADICAL=$(realpath "${3:?supply the CaDiCaL 3.0.0 executable}")
export MIZAR_SAT_CHECK_CADICAL
here=$(cd "$(dirname "$0")" && pwd)
repo=$(realpath "$here/../..")
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
mkdir processor
git -C "$processor" archive a061ec62442d4eabe783db3c5fba76be05819ca8 | tar xf - -C processor
base=processor/tests/fixtures/x-base2026
echo "6e88a02c464f7a0d9455853f566837dd19cb975d1ffa13cb7d44a2a9f9834cce  $base/pin.json" | sha256sum -c
echo "5981a51bd130df2239ca66040e84593e65c5db8c806b26c44700c142f78c1f27  $base/foundation/src/subset.miz" | sha256sum -c
echo "ce3b39047565a3980e3d490315ff129f0eca5f8fbd40eeb0d6850122eb295b54  $vampire" | sha256sum -c
echo "f28d79f766384944f45a195326b675aed768867ea464c4f573b0cddf7f7f65a8  $MIZAR_SAT_CHECK_CADICAL" | sha256sum -c
mkdir -p processor/.tools/provers/vampire-4.9 processor/crates/mizar-test/examples
echo "67d93876ed6c0e59b3f78eec60e98d17f25cafe4e54c7c156270a4ee1f28493c  $repo/mathematics/set_theory/inclusion/subset_refl.miz" | sha256sum -c
echo "85e755614211d4bf6a8fe1127171619fdbe85a9694fd80b7bfee1ccd877a9fee  $repo/mathematics/set_theory/inclusion/subset_trans.miz" | sha256sum -c
cp "$vampire" processor/.tools/provers/vampire-4.9/vampire
cp "$here/probe.rs" processor/crates/mizar-test/examples/r7.rs
export CARGO_TARGET_DIR="$work/target" CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0
(cd processor && cargo build --offline --locked -j 4 -p mizar-test --example r7 -p mizar-driver --bin cargo-mizar)
mkdir -p mml/src
touch mml/src/lib.rs
cat > mml/Cargo.toml <<'TOML'
[package]
name = "mml"
version = "0.1.0"
edition = "2024"
license = "MIT"

[package.metadata.mizar]
edition = "2026"
toolchain = "=0.1.0"

[dependencies]
base = { path = "../processor/tests/fixtures/x-base2026/foundation", version = "=0.1.0" }
TOML
(cd mml && cargo generate-lockfile --offline)
names=$(python3 "$here/cases.py" "$repo")
(cd mml && "$CARGO_TARGET_DIR/debug/examples/r7" $names)
# Single top-level module per command. Only import clients depend on Base.
for dir in plain linked; do
    mkdir -p "$dir/src"
    touch "$dir/src/lib.rs"
done
cp mml/Cargo.toml mml/Cargo.lock linked/
sed '/^\[dependencies\]/,$d' mml/Cargo.toml > plain/Cargo.toml
(cd plain && cargo generate-lockfile --offline)
for name in $names; do
    input="mml/src/set_theory/inclusion/$name.miz"
    dir=plain
    if grep -q '^import base.subset;' "$input"; then dir=linked; fi
    cp "$input" "$dir/src/attempt.miz"
    printf '%s ' "$name"
    rc=0
    (cd "$dir" && "$CARGO_TARGET_DIR/debug/cargo-mizar" mizar verify --locked --offline --message-format json) || rc=$?
    echo "exit=$rc"
    if (( rc > 1 )); then exit "$rc"; fi
done

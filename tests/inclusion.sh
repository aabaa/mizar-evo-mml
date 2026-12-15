#!/usr/bin/env bash
# Reproduce the Issue #3 pilot in a disposable processor export.
set -euo pipefail
processor=$(realpath "${1:?pass the path to a mizar-evo checkout}")
cadical=$(realpath "${MIZAR_SAT_CHECK_CADICAL:?set the path to the pinned CaDiCaL}")
repo=$(cd "$(dirname "$0")/.." && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
mkdir processor
git -C "$processor" archive 605bc144904599b4e6d060f5b9f67861cf863134 | tar xf - -C processor
base=processor/tests/fixtures/x-base2026
echo "6e88a02c464f7a0d9455853f566837dd19cb975d1ffa13cb7d44a2a9f9834cce  $base/pin.json" | sha256sum -c
echo "5981a51bd130df2239ca66040e84593e65c5db8c806b26c44700c142f78c1f27  $base/foundation/src/subset.miz" | sha256sum -c
vampire=.tools/provers/vampire-4.9/vampire
mkdir -p "processor/$(dirname "$vampire")" processor/crates/mizar-test/examples
cp "$processor/$vampire" "processor/$vampire"
echo "ce3b39047565a3980e3d490315ff129f0eca5f8fbd40eeb0d6850122eb295b54  processor/$vampire" | sha256sum -c
cp "$repo/tests/inclusion.rs" processor/crates/mizar-test/examples/
export CARGO_TARGET_DIR="$PWD/target" CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0
(cd processor && cargo build --offline --locked -j 2 -p mizar-test --example inclusion)

dir=mml/src/set_theory/inclusion
mkdir -p "$dir"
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
cp "$repo"/mathematics/set_theory/inclusion/*.miz "$dir/"
sed 's/ & Y c= Z//' "$dir/subset_trans.miz" > "$dir/missing_second.miz"
# Change the quantified antecedent and its matching proof assumption together.
sed 's/ & X c= Y//' "$dir/subset_chain.miz" > "$dir/missing_middle.miz"

# Separate local M-DEF probes. No generated module is imported by a pilot source.
for name in subset_refl proper; do
    { cat "$base/foundation/src/subset.miz"
      sed '/^import base\.subset;$/d' "$dir/$name.miz"
    } > "$dir/local_$name.miz"
done
sed 's/holds A c= A/holds not A c= A/' "$dir/local_subset_refl.miz" > "$dir/local_not_refl.miz"
sed 's/A c= B & not B c= A;/A c= B;/' "$dir/local_proper.miz" > "$dir/local_non_strict.miz"
cd mml
cargo generate-lockfile --offline
MIZAR_SAT_CHECK_CADICAL="$cadical" "$CARGO_TARGET_DIR/debug/examples/inclusion"

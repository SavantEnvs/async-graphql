#!/usr/bin/env bash
#
# mayhem/build.sh — build this repo's cargo-fuzz target(s) as sanitized libFuzzer
# binaries (OSS-Fuzz Rust path: cargo-fuzz + ASan via RUSTFLAGS). EDIT per repo.
#
# Runs inside the commit image (RUST mayhem/Dockerfile) as `mayhem` in /mayhem.
# The Rust toolchain + cargo registry live at $CARGO_HOME=/opt/toolchains/rust/cargo
# (pinned by the Dockerfile ENV — absolute, $HOME-independent).
#
# AIR-GAPPED CONTRACT (SPEC §6.5): the PATCH tier re-runs THIS script OFFLINE.
#   - This FIRST build (in CI, online) populates the cargo registry under $CARGO_HOME.
#   - The PATCH re-run resolves crates from that cache. The rlenv runtime exports
#     CARGO_NET_OFFLINE=true for the re-run so cargo won't try to refresh the
#     crates.io index over the (absent) network — so do NOT hard-code `--offline`
#     here (it would break this first, online build).
#   - For a FULLY self-contained image (no runtime flag needed) instead vendor:
#       cargo vendor --versioned-dirs vendor   # commit vendor/ + a .cargo/config.toml
#     with [source.crates-io] replace-with = "vendored-sources".
set -euo pipefail

# clang rejects SOURCE_DATE_EPOCH='' — must be unset or a valid integer.
[ -n "${SOURCE_DATE_EPOCH:-}" ] || unset SOURCE_DATE_EPOCH

: "${MAYHEM_JOBS:=$(nproc)}"
# cargo-fuzz has no --jobs flag; cargo reads parallelism from CARGO_BUILD_JOBS.
export CARGO_BUILD_JOBS="$MAYHEM_JOBS"

cd "$SRC"

# OSS-Fuzz Rust libFuzzer+ASan flags. cargo-fuzz sets the ASan flag itself, but we
# pin it explicitly. --cfg fuzzing matches libfuzzer-sys; force-frame-pointers aids
# ASan backtraces. The rlenv PATCH tier prepends `-C debuginfo=2`; we don't fight it.
# DWARF <= 3 (SPEC 6.2 item 10): rustc defaults to DWARF 4+, pin it with -Zdwarf-version.
: "${RUST_DEBUG_FLAGS:=-C debuginfo=2 -Zdwarf-version=3}"
# The first CU in .debug_info must be DWARF<=3, but rustc's precompiled ASan runtime is DWARF 5 and links
# first: prepend a tiny DWARF-3 object through a linker wrapper.
mkdir -p "$SRC/mayhem/fuzz/target"
export MAYHEM_DWARF_ANCHOR="$SRC/mayhem/fuzz/target/dwarf3_anchor.o"
clang -gdwarf-3 -c "$SRC/mayhem/dwarf3_anchor.c" -o "$MAYHEM_DWARF_ANCHOR"
# Leak detection off at build time (SPEC 6.2 item 15), compiled from mayhem/lsan_off.c, linked into each binary.
export MAYHEM_LSAN_OFF="$SRC/mayhem/fuzz/target/lsan_off.o"
clang $SANITIZER_FLAGS -gdwarf-3 -c "$SRC/mayhem/lsan_off.c" -o "$MAYHEM_LSAN_OFF"
export RUSTFLAGS="${RUSTFLAGS:-} -C linker=$SRC/mayhem/cc-anchor.sh --cfg fuzzing -Zsanitizer=address -Cforce-frame-pointers $RUST_DEBUG_FLAGS"

# EDIT: the cargo-fuzz crate directory. Use upstream's own fuzz/ when it builds on
# the pinned nightly; otherwise add an ADDITIVE mayhem/fuzz/ crate (leaves upstream
# untouched) and point --fuzz-dir at it.
FUZZ_DIR="mayhem/fuzz"
TRIPLE="x86_64-unknown-linux-gnu"

# Discover every target from the crate's fuzz_targets/ dir (one binary per target).
FUZZ_TARGETS=()
for f in "$FUZZ_DIR"/fuzz_targets/*.rs; do
  FUZZ_TARGETS+=("$(basename "${f%.*}")")
done
[ "${#FUZZ_TARGETS[@]}" -gt 0 ] || { echo "ERROR: no fuzz targets under $FUZZ_DIR/fuzz_targets/" >&2; exit 1; }

# libfuzzer-sys compiles libFuzzer's C++ with the cc crate (clang-21 -> DWARF 5 by default): pin it to 3 too.
export CFLAGS="${CFLAGS:-} -gdwarf-3" CXXFLAGS="${CXXFLAGS:-} -gdwarf-3"

echo "=== cargo fuzz build (image nightly, ASan via RUSTFLAGS) ==="
echo "RUSTFLAGS=$RUSTFLAGS"
# $SANITIZER_FLAGS holds clang flags that rustc ignores; Rust gets ASan (halting) from RUSTFLAGS above.
echo "SANITIZER_FLAGS (clang only, unused by rustc)=${SANITIZER_FLAGS-}"
echo "targets: ${FUZZ_TARGETS[*]}"

# Use the image's DEFAULT toolchain (the Dockerfile pinned it). A `+toolchain`
# override would make rustup try to install another channel into the locked /opt/rust.
for t in "${FUZZ_TARGETS[@]}"; do
  echo "--- building fuzz target: $t ---"
  cargo fuzz build --fuzz-dir "$FUZZ_DIR" -O --debug-assertions "$t"
  bin="$SRC/$FUZZ_DIR/target/$TRIPLE/release/$t"
  [ -x "$bin" ] || { echo "ERROR: expected fuzz binary not found at $bin" >&2; exit 1; }
  cp "$bin" "/mayhem/$t"
  echo "built /mayhem/$t"
done

# Build the project's TEST suite with the project's NORMAL flags (no sanitizer, no fuzz cfg), in the
# root workspace, so mayhem/test.sh only RUNS it. Separate target dir state: RUSTFLAGS is reset.
RUSTFLAGS="" cargo test --no-run -p async-graphql-parser -p async-graphql-value
echo "build.sh complete"

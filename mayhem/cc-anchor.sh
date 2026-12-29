#!/usr/bin/env bash
# rustc linker wrapper: the DWARF-3 anchor object goes first, the LSan-off hook rides along.
exec clang "${MAYHEM_DWARF_ANCHOR:?}" "${MAYHEM_LSAN_OFF:?}" "$@"

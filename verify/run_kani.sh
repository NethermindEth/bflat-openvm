#!/usr/bin/env bash
# Kani proofs of the guest support library's own unsafe code (verify/kani/): the __sync_* builtins of
# src/accel-rs/src/sync.rs and the IO interface of src/accel-rs/src/io.rs. The run fails unless every harness is
# verified.
#
# Usage: verify/run_kani.sh
#   Needs cargo kani (cargo install --locked kani-verifier && cargo kani setup).

set -euo pipefail

cd "$(dirname "$0")/kani"
out=$(cargo kani 2>&1) || { echo "${out}" | grep -E "VERIFICATION|Failed Checks|error" | head -40; exit 1; }
echo "${out}" | grep -E "^Complete -"
echo "${out}" | grep -q "0 failures" || exit 1

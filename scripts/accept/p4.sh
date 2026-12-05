#!/usr/bin/env bash
# P4 gate (SPEC phase 4): the source checks (P4-1, P4-2, P4-5: scripts/accept/p4_static.py), then the
# tests: mlircontext's (P4-3: use-def under 10000 random changes on ThreadSingle and ThreadMulti, lend
# and fork / absorb as in place), mlirformat's registries (P4-2 sizes, P4-4 some dialects, a dialect
# behind its feature), the test dialect composed (P4-4), and P1 not falling back (P4-6:
# scripts/accept/p1.sh). Tests run one target at a time, in release, in their own target directory.
set -u
cd "$(dirname "$0")/../.."
target="${P4_TARGET_DIR:-target/p4}"
fail=0
python3 scripts/accept/p4_static.py || fail=1
for t in "-p mlircontext@0.1.7" "-p mlirformat --test registries" "-p mlirformat --test ops" "-p mlirformat --test test_dialect"; do
    echo "== cargo test --release $t"
    CARGO_TARGET_DIR="$target" cargo test --release $t 2>&1 | grep -a "test result\|FAILED\|panicked" || fail=1
    [ "${PIPESTATUS[0]}" = 0 ] || fail=1
done
[ -x scripts/accept/p1.sh ] && { CARGO_TARGET_DIR="$target" bash scripts/accept/p1.sh || fail=1; }
[ "$fail" = 0 ] && echo "P4: ok" || echo "P4: FAIL"
exit "$fail"

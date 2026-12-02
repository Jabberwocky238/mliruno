#!/usr/bin/env bash
# Regression gate R, run by every milestone gate: the workspace builds without warnings, the
# passes fixtures hold their floor, the machine-code tests pass, the generated tables are current.
set -u
ROOT=$(cd "$(dirname "$0")/../.." && pwd); cd "$ROOT"
export PATH=$HOME/.cargo/bin:$PATH
PY=${PY:-python3.13}
fail=0
step() { local name=$1; shift; if "$@" > "target/accept/r.$name.log" 2>&1; then echo "ok   R $name"; else echo "FAIL R $name (target/accept/r.$name.log)"; fail=1; fi; }
mkdir -p target/accept
warnings() { cargo check --workspace --all-targets --message-format short 2>&1 | tee /dev/stderr | grep -E "^(warning|error)|: (warning|error)" && return 1 || return 0; }
step check warnings
step passes cargo test -p mlirtarget --release --test passes
step machine_code env LLVM_MC=$HOME/llvm-project/build/bin/llvm-mc cargo test -p mlirllvm --features all-targets --test machine_code
step registry-pass sh -c "cd crates/mlirpass && $PY scripts/registry.py --check"
step registry-llvm sh -c "cd crates/mlirpass && $PY scripts/registry.py --crate ../mlirllvm --check"
step registry-target sh -c "cd crates/mlirpass && $PY scripts/registry.py --crate ../mlirtarget --check"
step isel $PY crates/mlirllvm/scripts/isel.py --llvm $HOME/llvm-project --tblgen $HOME/llvm-project/build/bin/llvm-tblgen --check
exit $fail

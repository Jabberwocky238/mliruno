#!/usr/bin/env bash
# SPEC phase 1 acceptance: one `ok` / `FAIL` line per item, with its numbers.
# Exit status 0 if and only if every item passes.
#
#   scripts/accept/p1.sh            every item
#   scripts/accept/p1.sh P1-4 P1-8  only these
#
# MLIR_OPT: mlir-opt 23.1.5 for P1-12 (default ~/llvm-project/build-mlir/bin/mlir-opt).
# P1-3 needs RESTRUCTURE_BASE: the commit before the code was moved.
set -u
cd "$(dirname "$0")/../.."
ROOT=$PWD
LOG=$ROOT/target/accept
mkdir -p "$LOG"
export MLIR_OPT=${MLIR_OPT:-$HOME/llvm-project/build-mlir/bin/mlir-opt}
DIALECTS="acc affine amdgpu arith arm_neon arm_sme arm_sve async bufferization builtin cf complex emitc func gpu index irdl linalg llvm math memref ml_program mpi nvgpu nvvm omp pdl pdl_interp ptr quant rocdl scf shape shard smt sparse_tensor spirv tensor tosa transform ub vcix vector wasmssa x86 xegpu xevm"
FAILED=0
WANT=("$@")

want() {
  [ ${#WANT[@]} -eq 0 ] && return 0
  local w
  for w in "${WANT[@]}"; do [ "$w" = "$1" ] && return 0; done
  return 1
}

# result <item> <status> <numbers...>
result() {
  local item=$1 st=$2
  shift 2
  if [ "$st" -eq 0 ]; then echo "ok   $item $*"; else echo "FAIL $item $*"; FAILED=1; fi
}

# zero warnings and errors in a cargo log
clean() { ! grep -qE '^(warning|error)(\[|:)' "$1"; }

if want P1-1; then
  python3 scripts/accept/p1_struct.py P1-1 > "$LOG/p1-1.txt" 2>&1; st=$?
  result P1-1 $st "$(tail -1 "$LOG/p1-1.txt")"
fi

if want P1-2; then
  python3 scripts/accept/p1_struct.py P1-2 > "$LOG/p1-2.txt" 2>&1; st=$?
  cargo test -p mlirformat --test ui > "$LOG/p1-2-ui.txt" 2>&1 || st=1
  result P1-2 $st "$(tail -1 "$LOG/p1-2.txt")"
fi

if want P1-3; then
  st=0; n=0
  if [ -z "${RESTRUCTURE_BASE:-}" ] || [ ! -d scripts/restructure ]; then
    st=1
  else
    for s in scripts/restructure/*.py; do
      n=$((n + 1))
      python3 "$s" --check "$RESTRUCTURE_BASE" >> "$LOG/p1-3.txt" 2>&1 || st=1
    done
  fi
  result P1-3 $st "scripts checked: $n"
fi

corpus() {
  if [ ! -f "$LOG/corpus.log" ]; then
    cargo test --release -p mlirformat --test corpus -- --test-threads 4 > "$LOG/corpus.log" 2>&1
  fi
  grep -q "test $1 ... ok" "$LOG/corpus.log"
}
rm -f "$LOG/corpus.log"
if want P1-4; then corpus p1_4_generic_form_bytes; result P1-4 $? "$(grep -m1 '^P1-4' "$LOG/corpus.log")"; fi
if want P1-5; then corpus p1_5_custom_form_bytes; result P1-5 $? "$(grep -m1 '^P1-5' "$LOG/corpus.log")"; fi
if want P1-6; then
  corpus p1_6_rejections; st=$?
  base=$(sed -n 's/^- P1-6 verify 基线：\([0-9]*\).*/\1/p' SPEC.md)
  got=$(sed -n 's/^P1-6 verify-stage rejections refused here: \([0-9]*\).*/\1/p' "$LOG/corpus.log")
  { [ -n "$base" ] && [ -n "$got" ] && [ "$got" -ge "$base" ]; } || st=1
  result P1-6 $st "$(grep -m1 '^P1-6 parse' "$LOG/corpus.log"); verify $got (baseline $base)"
fi
if want P1-7; then
  st=0
  python3 scripts/accept/excluded.py --check > /dev/null || st=1
  corpus p1_7_exclusion_list || st=1
  grep -rnE 'unregistered op' crates/mlirformat/tests --include=*.rs | grep -vE '^\S+:\s*//' | grep -E 'starts_with|contains|==' > "$LOG/p1-7.txt" && st=1
  result P1-7 $st "$(grep -m1 '^P1-7' "$LOG/corpus.log")"
fi

if want P1-8; then
  st=0
  cargo check -p mlirformat --all-targets > "$LOG/p1-8-check.txt" 2>&1 || st=1
  clean "$LOG/p1-8-check.txt" || st=1
  cargo clippy -p mlirformat --all-targets > "$LOG/p1-8-clippy.txt" 2>&1 || st=1
  clean "$LOG/p1-8-clippy.txt" || st=1
  bad=0
  for d in $DIALECTS; do
    [ "$d" = builtin ] && continue
    cargo check -p mlirformat --no-default-features --features "std,dialect.$d" > "$LOG/p1-8-$d.txt" 2>&1 && clean "$LOG/p1-8-$d.txt" || bad=$((bad + 1))
  done
  cargo check -p mlirformat --no-default-features --features std > "$LOG/p1-8-std.txt" 2>&1 && clean "$LOG/p1-8-std.txt" || bad=$((bad + 1))
  [ $bad -eq 0 ] || st=1
  cargo test -p mlirformat --test features > "$LOG/p1-8-features.txt" 2>&1 || st=1
  grep -q 'mlirpass' crates/mlirformat/Cargo.toml && st=1
  grep -q 'mlirformat/dialect\.' crates/mlirpass/Cargo.toml && st=1
  (cd crates/mlirformat/tests/nostd && cargo build --no-default-features) > "$LOG/p1-8-nostd.txt" 2>&1 || st=1
  # no glsl / nir dialect anywhere in the repository
  git grep -n -E '"(glsl|nir)\.|\b(GlslDialect|NirDialect|dialect\.glsl|dialect\.nir|target\.glsl)\b' -- ':!SPEC.md' > "$LOG/p1-8-glsl-nir.txt" && st=1
  result P1-8 $st "single-dialect builds failing: $bad"
fi

if want P1-9; then
  st=0
  cargo check --workspace --all-targets > "$LOG/p1-9-check.txt" 2>&1 || st=1
  clean "$LOG/p1-9-check.txt" || st=1
  cargo test --release -p mlirtarget --test passes -- --nocapture > "$LOG/p1-9-passes.txt" 2>&1 || st=1
  exact=$(awk '$1 == "total" { print $2 }' "$LOG/p1-9-passes.txt" | tail -1)
  base=$(sed -n 's/^- P1-9 passes exact 基线：\([0-9]*\).*/\1/p' SPEC.md)
  { [ -n "$exact" ] && [ -n "$base" ] && [ "$exact" -ge "$base" ]; } || st=1
  cargo test -p mlirllvm --features all-targets --test machine_code > "$LOG/p1-9-mc.txt" 2>&1 || st=1
  result P1-9 $st "passes exact $exact (baseline $base)"
fi

if want P1-10 || want P1-11; then
  cargo test -p mlirformat --lib > "$LOG/p1-10-unit.txt" 2>&1; ust=$?
fi
if want P1-10; then
  st=$ust
  cargo test -p mlirformat --test cases > "$LOG/p1-10-cases.txt" 2>&1 || st=1
  python3 scripts/accept/coverage.py op > "$LOG/p1-10-cov.txt" 2>&1 || st=1
  result P1-10 $st "$(grep -m1 '^cases' "$LOG/p1-10-cases.txt") $(tail -1 "$LOG/p1-10-cov.txt")"
fi
if want P1-11; then
  st=$ust
  python3 scripts/accept/coverage.py dialect > "$LOG/p1-11-cov.txt" 2>&1 || st=1
  result P1-11 $st "$(tail -1 "$LOG/p1-11-cov.txt")"
fi

if want P1-12; then
  python3 scripts/accept/unit_ref.py > "$LOG/p1-12.txt" 2>&1; st=$?
  result P1-12 $st "$(tail -1 "$LOG/p1-12.txt")"
fi

if want P1-13; then
  python3 scripts/accept/p1_struct.py P1-13 > "$LOG/p1-13.txt" 2>&1; st=$?
  cargo test --release -p mlirformat --test executors > "$LOG/p1-13-exec.txt" 2>&1 || st=1
  result P1-13 $st "$(tail -1 "$LOG/p1-13.txt")"
fi

exit $FAILED
